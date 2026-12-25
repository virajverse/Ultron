//! `ultron-organ-manipulator` — Bounded Priority `MotorQueue`, Exact Minimum-Jerk Trajectory
//! Planner, Privacy/E-Stop/Deadline Enforcement strictly inside `CommandRunner`, and Mandatory
//! Independent Pose Readback.

#![forbid(unsafe_code)]

pub mod trajectory;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ultron_connector::command_runner::{CommandExecutionOutcome, CommandRunner, ExecutableCommand};
use ultron_organ_common::OrganBridgeLink;

use crate::trajectory::{Point2D, WorkspaceBounds2D, plan_min_jerk_path};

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

/// Hardware/OS actuator adapter (Win32 `SendInput`/UIA, Android Accessibility, Blender bones,
/// or robot servo controller). Always paired with real independent readback!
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
