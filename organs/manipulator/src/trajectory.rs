//! Minimum-Jerk Trajectory Planner (Flash & Hogan 5th-order polynomial) with exact peak-velocity
//! step-limit compliance (`s'(0.5) = 1.875`) and finite workspace bounds validation (`docs/07 §5`).

pub const MAX_TRAJECTORY_STEPS: usize = 2048;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkspaceBounds2D {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl WorkspaceBounds2D {
    pub fn validate(&self) -> Result<(), String> {
        let all_fin = [self.min_x, self.min_y, self.max_x, self.max_y]
            .iter()
            .all(|v| v.is_finite());
        if !all_fin || self.min_x > self.max_x || self.min_y > self.max_y {
            return Err("invalid WorkspaceBounds2D (non-finite or min > max)".to_string());
        }
        Ok(())
    }

    pub fn clamp(&self, p: Point2D) -> Result<Point2D, String> {
        self.validate()?;
        if !p.is_finite() {
            return Err("non-finite trajectory point".to_string());
        }
        Ok(Point2D {
            x: p.x.clamp(self.min_x, self.max_x),
            y: p.y.clamp(self.min_y, self.max_y),
        })
    }
}

/// Evaluates `s(tau) = 10*tau^3 - 15*tau^4 + 6*tau^5` for `tau in [0, 1]`.
/// Peak derivative `s'(0.5) = 15/8 = 1.875`.
pub fn min_jerk_scalar(tau: f64) -> f64 {
    let t = tau.clamp(0.0, 1.0);
    let t3 = t * t * t;
    t3 * (10.0 + t * (-15.0 + 6.0 * t))
}

/// Generates a bounded minimum-jerk waypoint path whose EVERY consecutive step is strictly
/// `<= max_step_px` (accounting for the exact `1.875` midpoint peak velocity!).
pub fn plan_min_jerk_path(
    start: Point2D,
    goal: Point2D,
    bounds: WorkspaceBounds2D,
    max_step_px: f64,
) -> Result<Vec<Point2D>, String> {
    if !max_step_px.is_finite() || max_step_px <= 0.0 {
        return Err("max_step_px must be finite and positive".to_string());
    }
    let s = bounds.clamp(start)?;
    let g = bounds.clamp(goal)?;
    let dx = g.x - s.x;
    let dy = g.y - s.y;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 1e-6 {
        return Ok(vec![g]);
    }
    let peak_step_factor = 1.875;
    let steps_f = (peak_step_factor * dist / max_step_px).ceil().max(2.0);
    if steps_f > MAX_TRAJECTORY_STEPS as f64 {
        return Err(format!(
            "trajectory requires {} steps (exceeds MAX_TRAJECTORY_STEPS {})",
            steps_f as usize, MAX_TRAJECTORY_STEPS
        ));
    }
    let steps = steps_f as usize;
    let mut path = Vec::with_capacity(steps);
    for i in 1..=steps {
        let tau = i as f64 / steps as f64;
        let alpha = min_jerk_scalar(tau);
        path.push(bounds.clamp(Point2D {
            x: s.x + dx * alpha,
            y: s.y + dy * alpha,
        })?);
    }
    Ok(path)
}
