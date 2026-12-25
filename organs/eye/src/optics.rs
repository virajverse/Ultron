//! Camera pinhole optics, damped Newton-Raphson Brown-Conrady undistortion,
//! bounded stereo metric depth, and `TfTree` world-frame projection (`docs/07 §5`).

use ultron_connector::tf_tree::TfTree;

#[derive(Clone, Debug, PartialEq)]
pub struct CameraIntrinsics {
    pub fx: f64,
    pub fy: f64,
    pub cx: f64,
    pub cy: f64,
    pub k1: f64,
    pub k2: f64,
    pub p1: f64,
    pub p2: f64,
    /// `None` on mono webcams -> metric depth strictly returns `None`.
    pub stereo_baseline_m: Option<f64>,
    pub disparity_offset_px: f64,
    pub min_disparity_px: f64,
}

impl CameraIntrinsics {
    pub fn pinhole(fx: f64, fy: f64, cx: f64, cy: f64) -> Self {
        Self {
            fx,
            fy,
            cx,
            cy,
            k1: 0.0,
            k2: 0.0,
            p1: 0.0,
            p2: 0.0,
            stereo_baseline_m: None,
            disparity_offset_px: 0.0,
            min_disparity_px: 0.25,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        let all_finite = [self.fx, self.fy, self.cx, self.cy, self.k1, self.k2, self.p1, self.p2]
            .iter()
            .all(|v| v.is_finite());
        if !all_finite || self.fx <= 0.0 || self.fy <= 0.0 {
            return Err("invalid camera intrinsics (non-finite or non-positive focal length)".to_string());
        }
        Ok(())
    }

    /// Convergence-checked Brown-Conrady undistortion returning normalized `(x, y)`.
    pub fn undistort_normalized(&self, u: f64, v: f64) -> Result<(f64, f64), String> {
        self.validate()?;
        if !u.is_finite() || !v.is_finite() {
            return Err("non-finite pixel coordinate".to_string());
        }
        let xd = (u - self.cx) / self.fx;
        let yd = (v - self.cy) / self.fy;
        let (mut x, mut y) = (xd, yd);
        for _ in 0..16 {
            let r2 = x * x + y * y;
            let r4 = r2 * r2;
            let radial = 1.0 + self.k1 * r2 + self.k2 * r4;
            let dx = 2.0 * self.p1 * x * y + self.p2 * (r2 + 2.0 * x * x);
            let dy = self.p1 * (r2 + 2.0 * y * y) + 2.0 * self.p2 * x * y;
            let fx_err = x * radial + dx - xd;
            let fy_err = y * radial + dy - yd;
            if fx_err.abs() < 1e-10 && fy_err.abs() < 1e-10 {
                return Ok((x, y));
            }
            // Damped Jacobian approximation (stable even on wide-angle lenses).
            let dr_dr2 = self.k1 + 2.0 * self.k2 * r2;
            let j00 = radial + 2.0 * x * x * dr_dr2 + 2.0 * self.p1 * y + 6.0 * self.p2 * x;
            let j01 = 2.0 * x * y * dr_dr2 + 2.0 * self.p1 * x + 2.0 * self.p2 * y;
            let j10 = j01;
            let j11 = radial + 2.0 * y * y * dr_dr2 + 2.0 * self.p1 * x + 6.0 * self.p2 * y;
            let det = j00 * j11 - j01 * j10;
            if !det.is_finite() || det.abs() < 1e-9 {
                return Err("Brown-Conrady Jacobian singular".to_string());
            }
            let step_x = (j11 * fx_err - j01 * fy_err) / det;
            let step_y = (-j10 * fx_err + j00 * fy_err) / det;
            x -= step_x.clamp(-0.5, 0.5);
            y -= step_y.clamp(-0.5, 0.5);
            if !x.is_finite() || !y.is_finite() {
                return Err("Brown-Conrady undistortion diverged".to_string());
            }
        }
        Err("Brown-Conrady undistortion failed to converge".to_string())
    }

    pub fn pixel_to_unit_ray(&self, u: f64, v: f64) -> Result<[f64; 3], String> {
        let (x, y) = self.undistort_normalized(u, v)?;
        let norm = (x * x + y * y + 1.0).sqrt();
        Ok([x / norm, y / norm, 1.0 / norm])
    }

    /// Bounded stereo metric depth in meters (`Z = fx * baseline / (disparity + doffs)`).
    pub fn stereo_depth_m(&self, disparity_px: f64) -> Option<f64> {
        let baseline = self.stereo_baseline_m?;
        let d_eff = disparity_px + self.disparity_offset_px;
        if !baseline.is_finite()
            || baseline <= 0.0
            || !self.fx.is_finite()
            || self.fx <= 0.0
            || !d_eff.is_finite()
            || d_eff < self.min_disparity_px.max(1e-3)
        {
            return None;
        }
        let z = self.fx * baseline / d_eff;
        if z.is_finite() && z > 0.0 {
            Some(z)
        } else {
            None
        }
    }

    pub fn pixel_to_world_point(
        &self,
        u: f64,
        v: f64,
        depth_m: f64,
        camera_frame: &str,
        world_frame: &str,
        tf_tree: &TfTree,
        capture_unix_ns: u64,
    ) -> Result<[f64; 3], String> {
        if !depth_m.is_finite() || depth_m <= 0.0 {
            return Err("invalid metric depth".to_string());
        }
        let (x, y) = self.undistort_normalized(u, v)?;
        let cam_pt = [x * depth_m, y * depth_m, depth_m];
        tf_tree.transform_point_to(camera_frame, world_frame, cam_pt, capture_unix_ns)
    }
}
