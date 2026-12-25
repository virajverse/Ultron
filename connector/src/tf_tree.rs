//! Timestamped Kinematic `TF` Transform Tree (`docs/07 §4.4`).
//! Transforms observations from moving/articulated mounts (e.g. `world -> base -> neck -> eye_l`)
//! into the canonical `world` frame using quaternion + translation interpolation at `capture_unix_ns`.

use std::collections::{BTreeMap, VecDeque};

const MAX_TF_HISTORY: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose3D {
    pub translation: [f64; 3],
    /// Unit quaternion `(x, y, z, w)`.
    pub rotation: [f64; 4],
}

impl Pose3D {
    pub const IDENTITY: Self = Self {
        translation: [0.0, 0.0, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
    };

    pub fn normalize(mut self) -> Self {
        let [x, y, z, w] = self.rotation;
        let norm = (x * x + y * y + z * z + w * w).sqrt();
        if norm.is_finite() && norm > 1e-12 {
            self.rotation = [x / norm, y / norm, z / norm, w / norm];
        } else {
            self.rotation = [0.0, 0.0, 0.0, 1.0];
        }
        self
    }

    pub fn rotate_vec(&self, v: [f64; 3]) -> [f64; 3] {
        let [qx, qy, qz, qw] = self.rotation;
        let [vx, vy, vz] = v;
        // t = 2 * cross(q.xyz, v)
        let tx = 2.0 * (qy * vz - qz * vy);
        let ty = 2.0 * (qz * vx - qx * vz);
        let tz = 2.0 * (qx * vy - qy * vx);
        [
            vx + qw * tx + (qy * tz - qz * ty),
            vy + qw * ty + (qz * tx - qx * tz),
            vz + qw * tz + (qx * ty - qy * tx),
        ]
    }

    pub fn transform_point(&self, p: [f64; 3]) -> [f64; 3] {
        let r = self.rotate_vec(p);
        [
            r[0] + self.translation[0],
            r[1] + self.translation[1],
            r[2] + self.translation[2],
        ]
    }

    /// Composes `parent_T_child * child_T_grandchild`.
    pub fn compose(&self, rhs: &Pose3D) -> Pose3D {
        let t = self.transform_point(rhs.translation);
        let [ax, ay, az, aw] = self.rotation;
        let [bx, by, bz, bw] = rhs.rotation;
        let q = [
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        ];
        Pose3D {
            translation: t,
            rotation: q,
        }
        .normalize()
    }

    pub fn slerp(a: &Pose3D, b: &Pose3D, alpha: f64) -> Pose3D {
        let t = alpha.clamp(0.0, 1.0);
        let translation = [
            a.translation[0] + (b.translation[0] - a.translation[0]) * t,
            a.translation[1] + (b.translation[1] - a.translation[1]) * t,
            a.translation[2] + (b.translation[2] - a.translation[2]) * t,
        ];
        let [mut bx, mut by, mut bz, mut bw] = b.rotation;
        let [ax, ay, az, aw] = a.rotation;
        let mut dot = ax * bx + ay * by + az * bz + aw * bw;
        if dot < 0.0 {
            dot = -dot;
            bx = -bx;
            by = -by;
            bz = -bz;
            bw = -bw;
        }
        let rotation = if dot > 0.9995 {
            [
                ax + (bx - ax) * t,
                ay + (by - ay) * t,
                az + (bz - az) * t,
                aw + (bw - aw) * t,
            ]
        } else {
            let theta = dot.clamp(-1.0, 1.0).acos();
            let sin_t = theta.sin();
            let w0 = ((1.0 - t) * theta).sin() / sin_t;
            let w1 = (t * theta).sin() / sin_t;
            [
                w0 * ax + w1 * bx,
                w0 * ay + w1 * by,
                w0 * az + w1 * bz,
                w0 * aw + w1 * bw,
            ]
        };
        Pose3D {
            translation,
            rotation,
        }
        .normalize()
    }
}

#[derive(Clone, Debug)]
struct EdgeBuffer {
    parent_frame: String,
    samples: VecDeque<(u64, Pose3D)>,
}

#[derive(Clone, Debug, Default)]
pub struct TfTree {
    edges: BTreeMap<String, EdgeBuffer>,
}

impl TfTree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_transform(
        &mut self,
        parent_frame: impl Into<String>,
        child_frame: impl Into<String>,
        timestamp_ns: u64,
        pose: Pose3D,
    ) {
        let parent = parent_frame.into();
        let child = child_frame.into();
        let norm = pose.normalize();
        let buf = self.edges.entry(child).or_insert_with(|| EdgeBuffer {
            parent_frame: parent.clone(),
            samples: VecDeque::new(),
        });
        if buf.parent_frame != parent {
            buf.parent_frame = parent;
            buf.samples.clear();
        }
        if let Some(existing) = buf.samples.iter_mut().find(|(t, _)| *t == timestamp_ns) {
            existing.1 = norm;
            return;
        }
        // Keep sorted by timestamp.
        let pos = buf.samples.iter().position(|(t, _)| *t > timestamp_ns);
        match pos {
            Some(idx) => buf.samples.insert(idx, (timestamp_ns, norm)),
            None => buf.samples.push_back((timestamp_ns, norm)),
        }
        if buf.samples.len() > MAX_TF_HISTORY {
            buf.samples.pop_front();
        }
    }

    fn sample_edge(&self, child: &str, timestamp_ns: u64) -> Option<(&str, Pose3D)> {
        let buf = self.edges.get(child)?;
        let first = buf.samples.front()?;
        if buf.samples.len() == 1 || timestamp_ns <= first.0 {
            return Some((&buf.parent_frame, first.1));
        }
        let last = buf.samples.back()?;
        if timestamp_ns >= last.0 {
            return Some((&buf.parent_frame, last.1));
        }
        for w in 0..buf.samples.len() - 1 {
            let (t0, p0) = buf.samples[w];
            let (t1, p1) = buf.samples[w + 1];
            if timestamp_ns >= t0 && timestamp_ns <= t1 {
                let alpha = (timestamp_ns - t0) as f64 / (t1 - t0).max(1) as f64;
                return Some((&buf.parent_frame, Pose3D::slerp(&p0, &p1, alpha)));
            }
        }
        Some((&buf.parent_frame, last.1))
    }

    /// Walks parent chain from `frame_id` up to `target_root` (max depth 16 prevents cycles).
    pub fn transform_point_to(
        &self,
        frame_id: &str,
        target_root: &str,
        point: [f64; 3],
        timestamp_ns: u64,
    ) -> Result<[f64; 3], String> {
        let mut cur = frame_id;
        let mut acc = Pose3D::IDENTITY;
        for _ in 0..16 {
            if cur == target_root {
                return Ok(acc.transform_point(point));
            }
            let (parent, pose) = self
                .sample_edge(cur, timestamp_ns)
                .ok_or_else(|| format!("missing TF edge for frame '{}'", cur))?;
            acc = pose.compose(&acc);
            cur = parent;
        }
        Err(format!(
            "TF chain cycle or depth > 16 resolving '{}' -> '{}'",
            frame_id, target_root
        ))
    }
}
