//! `ultron-organ-manipulator` — Bounded Priority `MotorQueue`, Exact Minimum-Jerk Trajectory
//! Planner, Privacy/E-Stop/Deadline Enforcement strictly inside `CommandRunner`, and Mandatory
//! Independent Pose Readback.

#![forbid(unsafe_code)]

pub mod trajectory;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ultron_connector::command_runner::{
    AbortPolicyMode, CommandExecutionOutcome, CommandRunner, ExecutableCommand,
};
use ultron_connector::consent::CapabilityKey;
use ultron_organ_common::OrganBridgeLink;

use crate::trajectory::{
    AxisBound, Point2D, WorkspaceBounds2D, plan_min_jerk_nd, plan_min_jerk_path,
};

pub const MAX_MOTOR_QUEUE: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MotorPriority {
    Normal,
    High,
    Safety,
}

#[derive(Clone, Debug)]
pub struct QueuedMove {
    pub cmd: ExecutableCommand,
    pub target: Point2D,
    pub priority: MotorPriority,
}

/// Real bounded priority queue supporting per-intent cancellation and E-stop flush.
#[derive(Default)]
pub struct MotorQueue {
    high: VecDeque<QueuedMove>,
    normal: VecDeque<QueuedMove>,
    safety: VecDeque<QueuedMove>,
}

impl MotorQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.safety.len() + self.high.len() + self.normal.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn push(&mut self, item: QueuedMove) -> Result<(), String> {
        if self.len() >= MAX_MOTOR_QUEUE {
            return Err("motor queue full".to_string());
        }
        match item.priority {
            MotorPriority::Safety => self.safety.push_back(item),
            MotorPriority::High => self.high.push_back(item),
            MotorPriority::Normal => self.normal.push_back(item),
        }
        Ok(())
    }

    pub fn pop_next(&mut self) -> Option<QueuedMove> {
        self.safety
            .pop_front()
            .or_else(|| self.high.pop_front())
            .or_else(|| self.normal.pop_front())
    }

    pub fn cancel_intent(&mut self, intent_id: &str) -> bool {
        let before = self.len();
        self.safety.retain(|m| m.cmd.intent_id != intent_id);
        self.high.retain(|m| m.cmd.intent_id != intent_id);
        self.normal.retain(|m| m.cmd.intent_id != intent_id);
        self.len() < before
    }

    pub fn flush_all(&mut self) {
        self.safety.clear();
        self.high.clear();
        self.normal.clear();
    }
}

/// Declarative primitive descriptor advertised dynamically by any `UniversalActuatorBackend`
/// (desktop, robotic arm, gimbal, mobile touch, valve, etc. — zero hardcoded primitive switch!).
#[derive(Clone, Debug, PartialEq)]
pub struct PrimitiveSpec {
    pub primitive_name: String,
    pub actuator_id: String,
    pub capability: CapabilityKey,
    pub reversibility: &'static str,
    pub nominal_effort: f64,
    pub uses_trajectory_axes: bool,
}

/// Hardware-agnostic actuation envelope passed into `UniversalActuatorBackend`.
#[derive(Clone, Debug, PartialEq)]
pub struct ActuationRequest {
    pub primitive_name: String,
    pub target_axes: Option<Vec<f64>>,
    pub parameters: BTreeMap<String, String>,
}

/// Independent post-action reality verification returned by `UniversalActuatorBackend::verify_effect`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActuationVerification {
    pub post_state_ref: String,
    pub observed_effects_json: String,
}

/// Universal N-DoF capability-driven actuator trait: new bodies/actuators plug in by
/// advertising their own `PrimitiveSpec`s and `AxisBound`s without changing `ManipulatorOrgan`!
pub trait UniversalActuatorBackend {
    fn advertised_primitives(&self) -> &[PrimitiveSpec];
    fn axes(&self) -> &[AxisBound];
    fn validate_request(&self, _req: &ActuationRequest) -> Result<(), String> {
        Ok(())
    }
    fn read_axes(&self) -> Result<Vec<f64>, String>;
    fn move_to_axes(&mut self, waypoint: &[f64]) -> Result<(), String>;
    fn invoke_primitive(
        &mut self,
        req: &ActuationRequest,
        e_stop: &AtomicBool,
    ) -> Result<(), String>;
    fn verify_effect(&self, req: &ActuationRequest) -> Option<ActuationVerification>;
    fn active_privacy_label(&self) -> Option<String>;
}

/// Hardware/OS 2D actuator adapter (preserved for 2-axis backends).
pub trait ActuatorBackend {
    fn read_pose(&self) -> Result<Point2D, String>;
    fn move_to_waypoint(&mut self, p: Point2D) -> Result<(), String>;
    fn active_window_title(&self) -> Option<String>;
}

pub struct ManipulatorOrgan {
    pub link: OrganBridgeLink,
    pub bounds: WorkspaceBounds2D,
    pub max_step_px: f64,
    pub arrival_tolerance_px: f64,
}

impl ManipulatorOrgan {
    pub fn new(link: OrganBridgeLink, bounds: WorkspaceBounds2D) -> Self {
        Self {
            link,
            bounds,
            max_step_px: 24.0,
            arrival_tolerance_px: 3.0,
        }
    }

    pub fn new_universal(link: OrganBridgeLink) -> Self {
        Self {
            link,
            bounds: WorkspaceBounds2D {
                min_x: 0.0,
                min_y: 0.0,
                max_x: 0.0,
                max_y: 0.0,
            },
            max_step_px: 24.0,
            arrival_tolerance_px: 3.0,
        }
    }

    /// Executes ANY primitive dynamically advertised by `backend.advertised_primitives()`
    /// across arbitrary N-DoF axes, strictly inside `CommandRunner::execute_in_context`!
    #[allow(clippy::too_many_arguments)]
    pub fn execute_universal<B: UniversalActuatorBackend>(
        &self,
        runner: &mut CommandRunner,
        intent_id: &str,
        coordination_group_id: Option<String>,
        allow_irreversible: bool,
        is_irreversible: bool,
        human_confirmed: bool,
        max_effort_ratio: f64,
        max_duration_ms: u64,
        abort_on_reflex: bool,
        abort_policy: AbortPolicyMode,
        backend: &mut B,
        req: &ActuationRequest,
    ) -> Result<(CommandExecutionOutcome, String), String> {
        let spec = backend
            .advertised_primitives()
            .iter()
            .find(|p| p.primitive_name == req.primitive_name)
            .cloned()
            .ok_or_else(|| format!("unsupported_primitive:{}", req.primitive_name))?;
        backend.validate_request(req)?;

        let axes_cfg = backend.axes().to_vec();
        if spec.uses_trajectory_axes && req.target_axes.is_none() {
            return Err("missing_target_axes".to_string());
        }
        if let Some(ref goal_axes) = req.target_axes {
            if goal_axes.len() != axes_cfg.len() {
                return Err(format!(
                    "target_axes_dim_mismatch(got={},expected={})",
                    goal_axes.len(),
                    axes_cfg.len()
                ));
            }
            for (idx, ax) in axes_cfg.iter().enumerate() {
                ax.validate()?;
                if !ax.contains(goal_axes[idx]) {
                    return Err(format!(
                        "axis '{}' target {:.2} outside bounds [{:.2}..={:.2}]",
                        ax.name, goal_axes[idx], ax.min, ax.max
                    ));
                }
            }
        }

        let cmd = ExecutableCommand {
            intent_id: intent_id.to_string(),
            actuator_id: spec.actuator_id.clone(),
            capability: spec.capability,
            coordination_group_id,
            allow_irreversible,
            is_irreversible,
            human_confirmed,
            effort_ratio: spec.nominal_effort,
            max_effort_ratio,
            max_duration_ms,
            abort_on_reflex,
            abort_policy,
        };

        let active_label = backend.active_privacy_label();
        let backend_cell = RefCell::new(backend);
        let effects_cell = RefCell::new(String::from("{}"));
        let executed_steps = Cell::new(0usize);

        let outcome = runner.execute_in_context(
            &cmd,
            &self.link.consent,
            self.link.identity.context,
            active_label.as_deref(),
            |e_stop: &AtomicBool| {
                let mut b = backend_cell
                    .try_borrow_mut()
                    .map_err(|_| "actuator backend borrow conflict".to_string())?;
                let deadline = if cmd.max_duration_ms > 0 {
                    Some(Instant::now() + Duration::from_millis(cmd.max_duration_ms))
                } else {
                    None
                };
                if let Some(ref goal_axes) = req.target_axes {
                    if !axes_cfg.is_empty() {
                        let start = b.read_axes()?;
                        let waypoints = plan_min_jerk_nd(&start, goal_axes, &axes_cfg)?;
                        for wp in &waypoints {
                            if e_stop.load(Ordering::Acquire) {
                                return Ok(());
                            }
                            if deadline.is_some_and(|dl| Instant::now() > dl) {
                                return Ok(());
                            }
                            let live_lbl = b.active_privacy_label();
                            if ultron_connector::consent::is_sensitive_window_title(
                                live_lbl.as_deref(),
                            ) && !cmd.human_confirmed
                            {
                                return Err("privacy_masked_mid_trajectory".to_string());
                            }
                            b.move_to_axes(wp)?;
                            executed_steps.set(executed_steps.get() + 1);
                        }
                    }
                }
                if e_stop.load(Ordering::Acquire) {
                    return Ok(());
                }
                if deadline.is_some_and(|dl| Instant::now() > dl) {
                    return Ok(());
                }
                b.invoke_primitive(req, e_stop)
            },
            || {
                let b = backend_cell.try_borrow().ok()?;
                if let Some(ref goal_axes) = req.target_axes {
                    if !axes_cfg.is_empty() {
                        let actual = b.read_axes().ok()?;
                        if actual.len() != axes_cfg.len() {
                            return None;
                        }
                        for (idx, ax) in axes_cfg.iter().enumerate() {
                            if (actual[idx] - goal_axes[idx]).abs() > ax.tolerance {
                                return None;
                            }
                        }
                    }
                }
                let ver = b.verify_effect(req)?;
                if let Ok(mut ef) = effects_cell.try_borrow_mut() {
                    if ver.observed_effects_json.trim().is_empty() || ver.observed_effects_json == "{}" {
                        *ef = format!("{{\"steps_executed\":{}}}", executed_steps.get());
                    } else {
                        *ef = ver.observed_effects_json;
                    }
                }
                Some(ver.post_state_ref)
            },
        )?;
        let effects_json = effects_cell.into_inner();
        Ok((outcome, effects_json))
    }

    /// Executes a smooth minimum-jerk move strictly INSIDE `CommandRunner::execute_in_context`:
    /// - Active-window privacy check happens BEFORE touching `move_to_waypoint`!
    /// - `read_pose()` runs inside the locked/authorized closure (never before E-stop/consent!).
    /// - Enforces `max_duration_ms` deadline and `e_stop` at every waypoint!
    pub fn execute_move<B: ActuatorBackend>(
        &self,
        runner: &mut CommandRunner,
        cmd: &ExecutableCommand,
        backend: &mut B,
        target: Point2D,
    ) -> Result<(CommandExecutionOutcome, usize), String> {
        let active_title = backend.active_window_title();
        // Reject out-of-bounds Brain targets outright instead of silently clamping and claiming
        // ObservedEffect against a rewritten goal (`docs/05 §2.3-2.4`)!
        if !target.x.is_finite()
            || !target.y.is_finite()
            || target.x < self.bounds.min_x
            || target.x > self.bounds.max_x
            || target.y < self.bounds.min_y
            || target.y > self.bounds.max_y
        {
            return Err(format!(
                "target ({:.1},{:.1}) outside workspace bounds [{:.1}..={:.1}, {:.1}..={:.1}]",
                target.x,
                target.y,
                self.bounds.min_x,
                self.bounds.max_x,
                self.bounds.min_y,
                self.bounds.max_y
            ));
        }
        let goal = target;
        let tol = self.arrival_tolerance_px;
        let max_step = self.max_step_px;
        let bounds = self.bounds;
        let mut executed_steps = 0usize;
        let backend_cell = RefCell::new(backend);

        let outcome = runner.execute_in_context(
            cmd,
            &self.link.consent,
            self.link.identity.context,
            active_title.as_deref(),
            |e_stop: &AtomicBool| {
                let mut b = backend_cell
                    .try_borrow_mut()
                    .map_err(|_| "actuator backend borrow conflict".to_string())?;
                let start = b.read_pose()?;
                let waypoints = plan_min_jerk_path(start, goal, bounds, max_step)?;
                let deadline = if cmd.max_duration_ms > 0 {
                    Some(Instant::now() + Duration::from_millis(cmd.max_duration_ms))
                } else {
                    None
                };
                for wp in &waypoints {
                    if e_stop.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    if deadline.is_some_and(|dl| Instant::now() > dl) {
                        return Ok(()); // `CommandRunner` emits `Timeout`!
                    }
                    // Re-check active window mid-trajectory so switching to a banking/password app halts immediately!
                    let live_title = b.active_window_title();
                    if ultron_connector::consent::is_sensitive_window_title(live_title.as_deref())
                        && !cmd.human_confirmed
                    {
                        return Err("privacy_masked_mid_trajectory".to_string());
                    }
                    b.move_to_waypoint(*wp)?;
                    executed_steps += 1;
                }
                Ok(())
            },
            || {
                let b = backend_cell.try_borrow().ok()?;
                let actual = b.read_pose().ok()?;
                let err = ((actual.x - goal.x).powi(2) + (actual.y - goal.y).powi(2)).sqrt();
                if err <= tol {
                    Some(format!("pose:{:.1},{:.1}:err={:.2}", actual.x, actual.y, err))
                } else {
                    None
                }
            },
        )?;
        Ok((outcome, executed_steps))
    }
}
