use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use ultron_connector::command_runner::{AbortPolicyMode, CommandRunner, ExecutableCommand};
use ultron_connector::consent::{CapabilityKey, ConsentDecision, ConsentMatrix};
use ultron_connector::registry::{SenseContext, SenseIdentity, SenseOwner};
use ultron_organ_common::OrganBridgeLink;
use ultron_organ_manipulator::trajectory::{Point2D, WorkspaceBounds2D, min_jerk_scalar, plan_min_jerk_path};
use ultron_organ_manipulator::{ActuatorBackend, ManipulatorOrgan, MotorPriority, MotorQueue, QueuedMove};

static SEQ: AtomicU64 = AtomicU64::new(1);
struct TempDir(PathBuf);
impl TempDir {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("ultron_manip_{}_{}_{}", tag, std::process::id(), SEQ.fetch_add(1, Ordering::Relaxed)));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

struct KinematicPlant {
    pose: Point2D,
    jammed: bool,
    window: String,
    read_calls: Cell<usize>,
}
impl ActuatorBackend for KinematicPlant {
    fn read_pose(&self) -> Result<Point2D, String> {
        self.read_calls.set(self.read_calls.get() + 1);
        Ok(self.pose)
    }
    fn move_to_waypoint(&mut self, p: Point2D) -> Result<(), String> {
        if !self.jammed {
            self.pose = p;
        }
        Ok(())
    }
    fn active_window_title(&self) -> Option<String> {
        Some(self.window.clone())
    }
}

#[test]
fn test_min_jerk_exact_step_cap_bounds_errors_privacy_queue_and_estop() {
    assert!((min_jerk_scalar(0.0) - 0.0).abs() < 1e-12);
    assert!((min_jerk_scalar(0.5) - 0.5).abs() < 1e-12);
    assert!((min_jerk_scalar(1.0) - 1.0).abs() < 1e-12);

    // Invalid bounds / NaN return Err instead of panicking!
    let bad_bounds = WorkspaceBounds2D { min_x: 100.0, min_y: 0.0, max_x: 50.0, max_y: 100.0 };
    assert!(plan_min_jerk_path(Point2D { x: 0.0, y: 0.0 }, Point2D { x: 10.0, y: 10.0 }, bad_bounds, 10.0).is_err());
    let bounds = WorkspaceBounds2D { min_x: 0.0, min_y: 0.0, max_x: 1920.0, max_y: 1080.0 };
    assert!(plan_min_jerk_path(Point2D { x: f64::NAN, y: 0.0 }, Point2D { x: 10.0, y: 10.0 }, bounds, 10.0).is_err());

    // Peak-velocity compliance: previously jumped 73.02 px with max_step_px=40; now STRICTLY <= 40.0!
    let start = Point2D { x: 0.0, y: 0.0 };
    let path = plan_min_jerk_path(start, Point2D { x: 200.0, y: 0.0 }, bounds, 40.0).unwrap();
    let mut prev = start;
    for wp in &path {
        let step = ((wp.x - prev.x).powi(2) + (wp.y - prev.y).powi(2)).sqrt();
        assert!(step <= 40.001, "step {} exceeded max_step_px 40.0!", step);
        prev = *wp;
    }

    let dir = TempDir::new("wal");
    let mut runner = CommandRunner::new(dir.0.join("intent_wal.bin")).unwrap();
    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::MouseKeyboard, ConsentDecision::Allow);
    let link = OrganBridgeLink::new(
        SenseIdentity::new("lap_1", SenseOwner::SelfOwned, SenseContext::Office, None),
        "manipulator", "sid:viraj", consent, None, "CPU",
    );
    let manip = ManipulatorOrgan::new(link, bounds);
    let cmd = |id: &str| ExecutableCommand {
        intent_id: id.into(),
        actuator_id: "cursor".into(),
        capability: CapabilityKey::MouseKeyboard,
        coordination_group_id: None,
        allow_irreversible: false,
        is_irreversible: false,
        human_confirmed: false,
        effort_ratio: 0.2,
        max_effort_ratio: 0.8,
        max_duration_ms: 1000,
        abort_on_reflex: true,
        abort_policy: AbortPolicyMode::HaltImmediately,
    };

    // Priority MotorQueue ordering + cancel.
    let mut mq = MotorQueue::new();
    mq.push(QueuedMove { cmd: cmd("n"), target: start, priority: MotorPriority::Normal }).unwrap();
    mq.push(QueuedMove { cmd: cmd("s"), target: start, priority: MotorPriority::Safety }).unwrap();
    mq.push(QueuedMove { cmd: cmd("h"), target: start, priority: MotorPriority::High }).unwrap();
    assert!(mq.cancel_intent("h"));
    assert_eq!(mq.pop_next().unwrap().cmd.intent_id, "s");
    assert_eq!(mq.pop_next().unwrap().cmd.intent_id, "n");

    // 1. Working plant -> ObservedEffect!
    let mut plant = KinematicPlant { pose: Point2D { x: 10.0, y: 10.0 }, jammed: false, window: "Editor".into(), read_calls: Cell::new(0) };
    let (out1, steps1) = manip.execute_move(&mut runner, &cmd("m1"), &mut plant, Point2D { x: 210.0, y: 110.0 }).unwrap();
    assert_eq!(out1.execution_status, "ObservedEffect");
    assert!(steps1 >= 2);

    // 2. Banking window blocks actuation BEFORE move!
    let mut bank = KinematicPlant { pose: Point2D { x: 10.0, y: 10.0 }, jammed: false, window: "HDFC NetBanking".into(), read_calls: Cell::new(0) };
    let (out_b, steps_b) = manip.execute_move(&mut runner, &cmd("mbank"), &mut bank, Point2D { x: 100.0, y: 100.0 }).unwrap();
    assert_eq!(out_b.execution_status, "RejectedPrecondition");
    assert_eq!(steps_b, 0);
    assert_eq!(bank.read_calls.get(), 0);

    // 3. Jammed plant -> NoObservableChange!
    let mut jammed = KinematicPlant { pose: Point2D { x: 10.0, y: 10.0 }, jammed: true, window: "Editor".into(), read_calls: Cell::new(0) };
    let (out2, _) = manip.execute_move(&mut runner, &cmd("m2"), &mut jammed, Point2D { x: 200.0, y: 200.0 }).unwrap();
    assert_eq!(out2.execution_status, "NoObservableChange");

    // 4. E-stop rejects WITHOUT calling `read_pose()`!
    runner.trigger_e_stop();
    let reads_before = plant.read_calls.get();
    let (out3, steps3) = manip.execute_move(&mut runner, &cmd("m3"), &mut plant, Point2D { x: 500.0, y: 500.0 }).unwrap();
    assert_eq!(out3.execution_status, "LocalReflexOverride");
    assert_eq!(plant.read_calls.get(), reads_before);
    assert_eq!(steps3, 0);
}

#[test]
fn test_universal_ndof_manipulator_drives_6dof_arm_and_custom_primitives_without_desktop_hardcoding() {
    use std::collections::BTreeMap;
    use std::sync::atomic::AtomicBool;
    use ultron_organ_manipulator::trajectory::AxisBound;
    use ultron_organ_manipulator::{
        ActuationRequest, ActuationVerification, PrimitiveSpec, UniversalActuatorBackend,
    };

    struct SixDofArmBackend {
        joints: Vec<f64>,
        gripper_closed: bool,
        axes: Vec<AxisBound>,
        prims: Vec<PrimitiveSpec>,
    }
    impl UniversalActuatorBackend for SixDofArmBackend {
        fn advertised_primitives(&self) -> &[PrimitiveSpec] {
            &self.prims
        }
        fn axes(&self) -> &[AxisBound] {
            &self.axes
        }
        fn read_axes(&self) -> Result<Vec<f64>, String> {
            Ok(self.joints.clone())
        }
        fn move_to_axes(&mut self, waypoint: &[f64]) -> Result<(), String> {
            self.joints = waypoint.to_vec();
            Ok(())
        }
        fn invoke_primitive(
            &mut self,
            req: &ActuationRequest,
            _e_stop: &AtomicBool,
        ) -> Result<(), String> {
            if req.primitive_name == "close_gripper" {
                self.gripper_closed = true;
            }
            Ok(())
        }
        fn verify_effect(&self, req: &ActuationRequest) -> Option<ActuationVerification> {
            if req.primitive_name == "close_gripper" && !self.gripper_closed {
                return None;
            }
            Some(ActuationVerification {
                post_state_ref: format!(
                    "joints:{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}:grip={}",
                    self.joints[0],
                    self.joints[1],
                    self.joints[2],
                    self.joints[3],
                    self.joints[4],
                    self.joints[5],
                    self.gripper_closed
                ),
                observed_effects_json: format!("{{\"gripper_closed\":{}}}", self.gripper_closed),
            })
        }
        fn active_privacy_label(&self) -> Option<String> {
            None
        }
    }

    let axes: Vec<AxisBound> = (0..6)
        .map(|j| AxisBound {
            name: format!("j{}", j),
            min: -3.14,
            max: 3.14,
            max_step: 0.35,
            tolerance: 0.01,
        })
        .collect();
    let mut arm = SixDofArmBackend {
        joints: vec![0.0; 6],
        gripper_closed: false,
        axes,
        prims: vec![
            PrimitiveSpec {
                primitive_name: "move_joints".into(),
                actuator_id: "arm_6dof".into(),
                capability: CapabilityKey::MouseKeyboard,
                reversibility: "Reversible",
                nominal_effort: 0.3,
                uses_trajectory_axes: true,
            },
            PrimitiveSpec {
                primitive_name: "close_gripper".into(),
                actuator_id: "arm_6dof".into(),
                capability: CapabilityKey::MouseKeyboard,
                reversibility: "PartiallyReversible",
                nominal_effort: 0.2,
                uses_trajectory_axes: false,
            },
        ],
    };

    let dir = TempDir::new("ndof6");
    let mut runner = CommandRunner::new(dir.0.join("intent_wal.bin")).unwrap();
    let mut consent = ConsentMatrix::default();
    consent.set(CapabilityKey::MouseKeyboard, ConsentDecision::Allow);
    let manip = ManipulatorOrgan::new_universal(OrganBridgeLink::new(
        SenseIdentity::new("robot_arm_1", SenseOwner::SelfOwned, SenseContext::Industrial, None),
        "manipulator",
        "sid:arm",
        consent,
        None,
        "CPU",
    ));

    let goal_joints = vec![1.2, -0.8, 0.5, -1.5, 0.4, 2.1];
    let (out_move, _eff_move) = manip
        .execute_universal(
            &mut runner,
            "int-arm-1",
            None,
            false,
            false,
            false,
            0.8,
            2000,
            true,
            AbortPolicyMode::PauseAndReport,
            &mut arm,
            &ActuationRequest {
                primitive_name: "move_joints".into(),
                target_axes: Some(goal_joints.clone()),
                parameters: BTreeMap::new(),
            },
        )
        .unwrap();
    assert_eq!(out_move.execution_status, "ObservedEffect");
    for (a, b) in arm.joints.iter().zip(goal_joints.iter()) {
        assert!((a - b).abs() <= 1e-6);
    }

    let (out_grip, eff_grip) = manip
        .execute_universal(
            &mut runner,
            "int-arm-2",
            None,
            false,
            false,
            false,
            0.8,
            2000,
            true,
            AbortPolicyMode::PauseAndReport,
            &mut arm,
            &ActuationRequest {
                primitive_name: "close_gripper".into(),
                target_axes: None,
                parameters: BTreeMap::new(),
            },
        )
        .unwrap();
    assert_eq!(out_grip.execution_status, "ObservedEffect");
    assert!(arm.gripper_closed);
    assert!(eff_grip.contains("\"gripper_closed\":true"));

    // Unadvertised primitive rejected dynamically!
    assert!(
        manip
            .execute_universal(
                &mut runner,
                "int-arm-bad",
                None,
                false,
                false,
                false,
                0.8,
                2000,
                true,
                AbortPolicyMode::PauseAndReport,
                &mut arm,
                &ActuationRequest {
                    primitive_name: "fire_laser".into(),
                    target_axes: None,
                    parameters: BTreeMap::new(),
                },
            )
            .is_err()
    );
}
