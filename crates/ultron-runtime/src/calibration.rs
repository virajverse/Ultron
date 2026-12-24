//! Cross-body 3D coordinate-frame calibration (`T_body_to_world`) (`ultron-runtime`).
//!
//! - Pure Rust (`std` only), zero external crates, `#![forbid(unsafe_code)]`.
//! - Stores per-body similarity/rigid transforms `(translation, R_xyz/RPY, uniform scale)`.
//! - Includes exact **Horn (1987) quaternion closed-form 3D alignment** solver over 4x4
//!   Jacobi eigendecomposition so two cameras observing the same landmarks automatically
//!   solve `T_body_to_world` with sub-millimeter error!
//! - Transforms inbound `SignalPayload::Geometry` coordinates & FULL extents into the
//!   unified World frame before `BrainKernel` sees them.

use std::collections::BTreeMap;

use ultron_contracts::{ObservationEnvelope, SignalPayload};

use crate::json::{json_escape, json_num};

#[derive(Clone, Debug, PartialEq)]
pub struct RigidTransform3D {
    pub translation: [f64; 3],
    /// 3x3 proper orthonormal rotation matrix (row-major).
    pub rotation: [[f64; 3]; 3],
    /// Positive uniform scale factor (`1.0` for rigid meter-to-meter frames).
    pub scale: f64,
    /// Optional Euler angles metadata (degrees, roll/pitch/yaw).
    pub rpy_deg: [f64; 3],
    pub residual_rmse: f64,
}

impl Default for RigidTransform3D {
    fn default() -> Self {
        Self::identity()
    }
}

impl RigidTransform3D {
    pub fn identity() -> Self {
        Self {
            translation: [0.0, 0.0, 0.0],
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            scale: 1.0,
            rpy_deg: [0.0, 0.0, 0.0],
            residual_rmse: 0.0,
        }
    }

    pub fn from_rpy_translation(
        translation: [f64; 3],
        rpy_deg: [f64; 3],
        scale: f64,
    ) -> Result<Self, String> {
        if !scale.is_finite() || scale <= 0.0 {
            return Err("scale must be finite and > 0".to_string());
        }
        if translation.iter().any(|v| !v.is_finite()) || rpy_deg.iter().any(|v| !v.is_finite()) {
            return Err("translation and rotation_rpy_deg must be finite".to_string());
        }
        let rotation = rpy_deg_to_matrix(rpy_deg);
        Ok(Self {
            translation,
            rotation,
            scale,
            rpy_deg,
            residual_rmse: 0.0,
        })
    }

    pub fn apply_point(&self, p: [f64; 3]) -> [f64; 3] {
        let sx = p[0] * self.scale;
        let sy = p[1] * self.scale;
        let sz = p[2] * self.scale;
        let r = &self.rotation;
        [
            r[0][0] * sx + r[0][1] * sy + r[0][2] * sz + self.translation[0],
            r[1][0] * sx + r[1][1] * sy + r[1][2] * sz + self.translation[1],
            r[2][0] * sx + r[2][1] * sy + r[2][2] * sz + self.translation[2],
        ]
    }

    pub fn apply_extents(&self, ext: [f64; 3]) -> [f64; 3] {
        [
            (ext[0] * self.scale).abs(),
            (ext[1] * self.scale).abs(),
            (ext[2] * self.scale).abs(),
        ]
    }

    pub fn to_json(&self, body_id: &str) -> String {
        format!(
            "{{\"body_id\":{},\"translation\":[{},{},{}],\"rotation_rpy_deg\":[{},{},{}],\"scale\":{},\"residual_rmse\":{}}}",
            json_escape(body_id),
            json_num(self.translation[0]),
            json_num(self.translation[1]),
            json_num(self.translation[2]),
            json_num(self.rpy_deg[0]),
            json_num(self.rpy_deg[1]),
            json_num(self.rpy_deg[2]),
            json_num(self.scale),
            json_num(self.residual_rmse),
        )
    }
}

/// Solves optimal `T_body_to_world` mapping `src` (body frame) -> `dst` (world frame)
/// using Horn's (1987) closed-form unit-quaternion method via 4x4 Jacobi eigendecomposition.
pub fn solve_from_correspondences(
    pairs: &[([f64; 3], [f64; 3])],
    estimate_scale: bool,
) -> Result<RigidTransform3D, String> {
    if pairs.is_empty() {
        return Err("at least 1 correspondence pair required".to_string());
    }
    for (s, d) in pairs {
        if s.iter().any(|v| !v.is_finite()) || d.iter().any(|v| !v.is_finite()) {
            return Err("correspondence points must be finite".to_string());
        }
    }
    if pairs.len() == 1 {
        let (s, d) = pairs[0];
        return Ok(RigidTransform3D {
            translation: [d[0] - s[0], d[1] - s[1], d[2] - s[2]],
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            scale: 1.0,
            rpy_deg: [0.0, 0.0, 0.0],
            residual_rmse: 0.0,
        });
    }

    let n = pairs.len() as f64;
    let mut cs = [0.0f64; 3];
    let mut cd = [0.0f64; 3];
    for (s, d) in pairs {
        for i in 0..3 {
            cs[i] += s[i] / n;
            cd[i] += d[i] / n;
        }
    }

    // Centered cross-covariance M = sum (s_i - cs) * (d_i - cd)^T
    let mut m = [[0.0f64; 3]; 3];
    let mut src_var = 0.0f64;
    let mut dst_var = 0.0f64;
    for (s, d) in pairs {
        let sc = [s[0] - cs[0], s[1] - cs[1], s[2] - cs[2]];
        let dc = [d[0] - cd[0], d[1] - cd[1], d[2] - cd[2]];
        src_var += sc[0] * sc[0] + sc[1] * sc[1] + sc[2] * sc[2];
        dst_var += dc[0] * dc[0] + dc[1] * dc[1] + dc[2] * dc[2];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] += sc[r] * dc[c];
            }
        }
    }
    if src_var <= 1e-12 {
        return Err("degenerate source correspondences (zero spread)".to_string());
    }

    let sxx = m[0][0];
    let sxy = m[0][1];
    let sxz = m[0][2];
    let syx = m[1][0];
    let syy = m[1][1];
    let syz = m[1][2];
    let szx = m[2][0];
    let szy = m[2][1];
    let szz = m[2][2];

    // Horn's 4x4 symmetric Davenport N-matrix.
    let n_mat = [
        [sxx + syy + szz, syz - szy, szx - sxz, sxy - syx],
        [syz - szy, sxx - syy - szz, sxy + syx, szx + sxz],
        [szx - sxz, sxy + syx, -sxx + syy - szz, syz + szy],
        [sxy - syx, szx + sxz, syz + szy, -sxx - syy + szz],
    ];
    let q = dominant_eigenvector_4x4(n_mat);
    let rotation = quat_to_matrix(q);

    let scale = if estimate_scale && dst_var > 1e-12 {
        let mut numer = 0.0f64;
        for (s, d) in pairs {
            let sc = [s[0] - cs[0], s[1] - cs[1], s[2] - cs[2]];
            let dc = [d[0] - cd[0], d[1] - cd[1], d[2] - cd[2]];
            let rs = [
                rotation[0][0] * sc[0] + rotation[0][1] * sc[1] + rotation[0][2] * sc[2],
                rotation[1][0] * sc[0] + rotation[1][1] * sc[1] + rotation[1][2] * sc[2],
                rotation[2][0] * sc[0] + rotation[2][1] * sc[1] + rotation[2][2] * sc[2],
            ];
            numer += rs[0] * dc[0] + rs[1] * dc[1] + rs[2] * dc[2];
        }
        (numer / src_var).max(1e-6)
    } else {
        1.0
    };

    let rcs = [
        rotation[0][0] * cs[0] + rotation[0][1] * cs[1] + rotation[0][2] * cs[2],
        rotation[1][0] * cs[0] + rotation[1][1] * cs[1] + rotation[1][2] * cs[2],
        rotation[2][0] * cs[0] + rotation[2][1] * cs[1] + rotation[2][2] * cs[2],
    ];
    let translation = [
        cd[0] - scale * rcs[0],
        cd[1] - scale * rcs[1],
        cd[2] - scale * rcs[2],
    ];

    let rpy_deg = matrix_to_rpy_deg(rotation);
    let mut tf = RigidTransform3D {
        translation,
        rotation,
        scale,
        rpy_deg,
        residual_rmse: 0.0,
    };
    let mut se = 0.0f64;
    for (s, d) in pairs {
        let p = tf.apply_point(*s);
        let dx = p[0] - d[0];
        let dy = p[1] - d[1];
        let dz = p[2] - d[2];
        se += dx * dx + dy * dy + dz * dz;
    }
    tf.residual_rmse = (se / n).sqrt();
    Ok(tf)
}

#[derive(Clone, Debug, Default)]
pub struct BodyCalibrationRegistry {
    transforms: BTreeMap<String, RigidTransform3D>,
}

impl BodyCalibrationRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_transform(&mut self, body_id: &str, tf: RigidTransform3D) {
        self.transforms.insert(body_id.to_string(), tf);
    }

    pub fn get(&self, body_id: &str) -> Option<&RigidTransform3D> {
        self.transforms.get(body_id)
    }

    pub fn len(&self) -> usize {
        self.transforms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.transforms.is_empty()
    }

    /// Transforms `SignalPayload::Geometry` into the unified World coordinate frame in place.
    pub fn transform_observation(&self, obs: &mut ObservationEnvelope) -> bool {
        let Some(tf) = self.transforms.get(obs.body_identity.as_str()) else {
            return false;
        };
        if let SignalPayload::Geometry {
            coordinates,
            extents,
            ..
        } = &mut obs.raw_difference_payload
        {
            if coordinates.len() >= 3 {
                let mapped = tf.apply_point([coordinates[0], coordinates[1], coordinates[2]]);
                coordinates[0] = mapped[0];
                coordinates[1] = mapped[1];
                coordinates[2] = mapped[2];
            }
            if extents.len() >= 3 {
                let mapped_ext = tf.apply_extents([extents[0], extents[1], extents[2]]);
                extents[0] = mapped_ext[0];
                extents[1] = mapped_ext[1];
                extents[2] = mapped_ext[2];
            }
            return true;
        }
        false
    }

    pub fn list_json(&self) -> String {
        let items: Vec<String> = self
            .transforms
            .iter()
            .map(|(bid, tf)| tf.to_json(bid))
            .collect();
        format!("{{\"calibrations\":[{}]}}", items.join(","))
    }
}

fn rpy_deg_to_matrix(rpy_deg: [f64; 3]) -> [[f64; 3]; 3] {
    let (r, p, y) = (
        rpy_deg[0].to_radians(),
        rpy_deg[1].to_radians(),
        rpy_deg[2].to_radians(),
    );
    let (sr, cr) = r.sin_cos();
    let (sp, cp) = p.sin_cos();
    let (sy, cy) = y.sin_cos();
    // Intrinsic Z-Y-X (`R = Rz(yaw) * Ry(pitch) * Rx(roll)`)
    [
        [cy * cp, cy * sp * sr - sy * cr, cy * sp * cr + sy * sr],
        [sy * cp, sy * sp * sr + cy * cr, sy * sp * cr - cy * sr],
        [-sp, cp * sr, cp * cr],
    ]
}

fn matrix_to_rpy_deg(r: [[f64; 3]; 3]) -> [f64; 3] {
    let sp = (-r[2][0]).clamp(-1.0, 1.0);
    let pitch = sp.asin();
    let (roll, yaw) = if sp.abs() < 0.99999 {
        (r[2][1].atan2(r[2][2]), r[1][0].atan2(r[0][0]))
    } else {
        (0.0, (-r[0][1]).atan2(r[1][1]))
    };
    [roll.to_degrees(), pitch.to_degrees(), yaw.to_degrees()]
}

fn quat_to_matrix(q: [f64; 4]) -> [[f64; 3]; 3] {
    let norm = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3])
        .sqrt()
        .max(1e-12);
    let (w, x, y, z) = (q[0] / norm, q[1] / norm, q[2] / norm, q[3] / norm);
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
        ],
        [
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
        ],
        [
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

/// Jacobi symmetric eigensolver returning the normalized eigenvector of the largest eigenvalue.
fn dominant_eigenvector_4x4(mut a: [[f64; 4]; 4]) -> [f64; 4] {
    let mut v = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    for _ in 0..64 {
        let mut p = 0usize;
        let mut q = 1usize;
        let mut max_off = 0.0f64;
        for i in 0..4 {
            for j in (i + 1)..4 {
                let val = a[i][j].abs();
                if val > max_off {
                    max_off = val;
                    p = i;
                    q = j;
                }
            }
        }
        if max_off < 1e-13 {
            break;
        }
        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];
        let phi = 0.5 * (2.0 * apq).atan2(aqq - app);
        let (s, c) = phi.sin_cos();

        for i in 0..4 {
            if i != p && i != q {
                let aip = a[i][p];
                let aiq = a[i][q];
                a[i][p] = c * aip - s * aiq;
                a[p][i] = a[i][p];
                a[i][q] = s * aip + c * aiq;
                a[q][i] = a[i][q];
            }
        }
        a[p][p] = c * c * app - 2.0 * s * c * apq + s * s * aqq;
        a[q][q] = s * s * app + 2.0 * s * c * apq + c * c * aqq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;

        for i in 0..4 {
            let vip = v[i][p];
            let viq = v[i][q];
            v[i][p] = c * vip - s * viq;
            v[i][q] = s * vip + c * viq;
        }
    }
    let mut best_col = 0usize;
    let mut best_val = a[0][0];
    for i in 1..4 {
        if a[i][i] > best_val {
            best_val = a[i][i];
            best_col = i;
        }
    }
    [v[0][best_col], v[1][best_col], v[2][best_col], v[3][best_col]]
}
