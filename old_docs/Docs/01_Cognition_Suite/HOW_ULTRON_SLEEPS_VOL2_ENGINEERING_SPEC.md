# Universe #1 Brain Architecture Document — Volume 2
# Technical Engineering Specification: Universe #1 Brain Maintenance & Sleep System

**Document ID:** U1-SPEC-MAINTENANCE-VOL2  
**Status:** Architecture Engineering Specification (Refactored & Enhanced)  
**System:** Universe #1 Brain Core Framework (`Runtime/maintenance/`)  
**Target:** Software Engineers, Cognitive System Architects, & Core Runtime Developers  

---

# Executive Summary

Volume 1 established the biological and cognitive foundations of sleep. This Volume provides the **concrete software engineering specification** for the **Universe #1 Brain Maintenance & Sleep System**.

In Universe #1 Brain, Maintenance is an umbrella runtime layer located in `Runtime/maintenance/`. It encompasses **Sleep**, **Hibernation**, **Disaster Recovery**, **System Repair**, **Backup**, and **Hardware Diagnostics**.

The Sleep System operates as an active, deterministic, multi-phase cognitive maintenance layer managed through 18 specialized engineering engines, incorporating supervisory gating, adaptive cycle durations, organ-level state control, multi-device body tracking, and post-sleep diagnostic reporting.

---

# 1. Architectural System Overview (`Runtime/maintenance/`)

```
                                +----------------------------------+
                                |      EXECUTIVE / SYSTEM CLOCK    |
                                +----------------------------------+
                                                 |
                                                 v
                                +----------------------------------+
                                |         SLEEP SUPERVISOR         |
                                |  CanSleep? Inhibitory Guard      |
                                |  Checks: Emergency/Meeting/Tasks |
                                +----------------------------------+
                                                 | (If Approved)
                                                 v
                                +----------------------------------+
                                |          SLEEP SCHEDULER         |
                                |  Calculates SleepScore Formula   |
                                +----------------------------------+
                                                 |
                                                 v
                                +----------------------------------+
                                |  6-LEVEL SLEEP STATE MACHINE     |
                                |  AWAKE -> MICRO -> LIGHT -> DEEP |
                                |  -> DREAM -> MAINTENANCE/EMERG   |
                                +----------------------------------+
          /                                      |                                      \
         v                                       v                                       v
+------------------+                   +-------------------+                   +-------------------+
|  ORGAN SLEEP     |                   | COGNITIVE ENGINES |                   | MULTI-DEVICE SYNC |
| - Eye Gating     |                   | - Reflection      |                   | - Per-Device      |
| - Ear Filtering  |                   | - Forgetting      |                   |   Sleep States    |
| - Mouth Muting   |                   | - Dream Sandbox   |                   | - Phone/Laptop/   |
| - Actuator Lock  |                   | - Compression     |                   |   Robot Mapping   |
+------------------+                   | - Curiosity       |                   +-------------------+
                                       | - Morning Planner |
                                       +-------------------+
                                                 |
                                                 v
                                +----------------------------------+
                                |    WAKE & SLEEP REPORT SYSTEM    |
                                | - 5-Stage Wake Protocol          |
                                | - Post-Sleep Diagnostic Report   |
                                +----------------------------------+
```

---

# 2. Module 1: Sleep Supervisor (`SleepSupervisor`)
### Inhibitory Gating & Permission Authority

The `SleepScheduler` calculates whether sleep is *desired*, but the **`SleepSupervisor`** decides whether sleep is **permitted**.

```python
class SleepSupervisor:
    """
    Independent inhibitory guard protecting the system against dangerous or inappropriate sleep.
    Determines: CAN SLEEP NOW? (YES / NO / DELAY).
    """
    def can_sleep(self, context: SystemContext) -> SleepPermissionResult:
        # 1. Active User Interaction / Meeting Guard
        if context.is_user_actively_interacting or context.in_active_meeting:
            return SleepPermissionResult(allowed=False, reason="ACTIVE_USER_INTERACTION")

        # 2. Emergency Override Guard
        if context.has_active_emergency_event or context.system_health == "RED":
            return SleepPermissionResult(allowed=False, reason="ACTIVE_EMERGENCY_STATE")

        # 3. High-Priority Unfinished Execution Tasks Guard
        if context.active_high_priority_tasks_count > 0:
            return SleepPermissionResult(allowed=False, action="DELAY", delay_seconds=300.0, reason="CRITICAL_TASKS_PENDING")

        return SleepPermissionResult(allowed=True, reason="ALL_GUARDS_CLEAR")
```

---

# 3. Module 2: Sleep Trigger & Adaptive Scheduling System (`SleepScheduler`)

The `SleepScheduler` continuously calculates the **`SleepScore`** and computes **Adaptive Sleep Durations** dynamically.

## 3.1 Mathematical Sleep Score Formula

$$\text{SleepScore} = w_1 F_{\text{phys}} + w_2 L_{\text{ment}} + w_3 Q_{\text{mem}} + w_4 Q_{\text{lrn}} + w_5 T_{\text{sys}} + w_6 S_{\text{sched}} - w_7 E_{\text{emerg}}$$

## 3.2 Adaptive Sleep Duration Calculation
Sleep length is not fixed to 8 hours. It is computed dynamically based on system backlog:

$$\text{SleepDurationSeconds} = \text{BaseDuration} \times \left(1.0 + 0.3 \frac{Q_{\text{mem}}}{\text{Cap}_{\text{mem}}} + 0.4 \frac{\text{PredictionError}}{\text{MaxError}} + 0.3 \frac{Q_{\text{reflection}}}{\text{Cap}_{\text{refl}}}\right)$$

- High prediction errors or large memory queues automatically scale up `DEEP_SLEEP` and `DREAM_SLEEP` durations.

---

# 4. Module 3: Multi-Level Sleep State Machine

The Brain implements 6 distinct sleep levels managed by `SleepStateMachine`:

```
AWAKE  ──► MICRO_SLEEP ──► LIGHT_SLEEP ──► DEEP_SLEEP ──► DREAM_SLEEP
  ▲                                                             │
  └────────────────── WAKE_UP PROTOCOL ◄────────────────────────┘
```

1. **`MICRO_SLEEP` (0.5s - 5s):** Idle bursts between cycles.
2. **`LIGHT_SLEEP` (1m - 15m):** Queue flushes & light deduplication.
3. **`DEEP_SLEEP` (30m - 4h):** Full compression, pruning, world model repair, rule synthesis.
4. **`DREAM_SLEEP` (15m - 45m):** Sandbox scenario replay & counterfactual testing.
5. **`MAINTENANCE_SLEEP`:** Vacuum SQLite, hardware cooling, RAM defragmentation.
6. **`EMERGENCY_SLEEP`:** Freeze state snapshot, rollback, and safe reboot.

---

# 5. Module 4: Organ Sleep & Body State Mapping

Sensory organs (`Runtime/organs/`) execute individual sleep configurations while maintaining safety pass-throughs.

```python
@dataclass(frozen=True)
class OrganSleepConfig:
    organ_name: str
    capture_active: bool
    high_power_models_active: bool
    emergency_pass_through: bool
    sample_rate_hz: float
```

| Organ | Wake Mode | Sleep Mode Behavior | Emergency Pass-Through Filter |
| :--- | :--- | :--- | :--- |
| **Eye** (`retina`/`optics`) | 30 FPS YOLOv8 + Pose | Capture **OFF**. Motion detector 1 Hz. | Rapid brightness shift, motion delta. |
| **Ear** (`cochlea`/`stt`) | Continuous STT | Speech recognition **OFF**. Energy monitor 5 Hz. | Loud noise (>85dB), glass break, distress voice. |
| **Mouth** (`vocalizer`) | Active Speech | Output **MUTED**. Queue locked. | Emergency alarm synthesis only. |
| **Manipulator** (`action`) | Active Control | Actuators **LOCKED (0 velocity)**. | Collision / Emergency physical stop. |

---

# 6. Module 5: Multi-Device Body Sleep Mapping (`DeviceSleepMap`)

Unlike biological brains, Universe #1 Brain operates across a distributed topology of physical bodies and peripherals.

```python
@dataclass
class DeviceSleepState:
    device_id: UUID
    device_name: str         # "Android_Phone", "Laptop_Core", "Robotic_Arm"
    is_body_sleeping: bool
    organ_sleep_states: Dict[str, OrganSleepConfig]
    local_telemetry_rate_hz: float
```

- **Example Scenario:**  
  - `Android_Phone` = **SLEEP** (User asleep in bed)
  - `Laptop_Core` = **MAINTENANCE_SLEEP** (Running deep compression & re-indexing)
  - `Robotic_Arm` = **AWAKE / STANDBY** (Home security monitoring)

The Brain maintains global awareness of which body parts are sleeping vs awake.

---

# 7. Module 6: Nervous System Interrupt & Background Queue

## 7.1 Emergency Interruption Protocol
The Connector Layer (`Connector/`) handles instant sleep breaking:
- **Emergency Priority Packet ($\ge \text{CRITICAL}$):** Interrupts sleep state within $< 50\text{ ms}$.

## 7.2 Background Event Buffer Queue (`BackgroundEventQueue`)
Non-emergency incoming events (e.g. routine background emails, ambient temperature readings, non-urgent chat messages) received during sleep are **buffered in `BackgroundEventQueue`** and flushed to Perception upon waking.

---

# 8. Module 7: Dream Engine (`DreamEngine`)
### Counterfactual Simulation Sandbox

The `DreamEngine` executes during `DREAM_SLEEP` inside an isolated sandbox, ensuring **live state is never modified directly**.

```python
class DreamEngine:
    def run_simulation_cycle(self, episode: ExperienceNode) -> DreamResult:
        # 1. Clone episode state into isolated Replay Sandbox
        # 2. Mutate decision vectors ("What if I had chosen Action B?")
        # 3. Simulate outcome using WorldModel graph
        # 4. Synthesize synthetic learning proposals
        # 5. Output DreamResult for morning integration
```

---

# 9. Module 8: Reflection Engine (`ReflectionEngine`)
### Meta-Cognitive Self-Correction

`ReflectionEngine` is an **independent cognitive module** separated from basic learning:
1. Reviews daily prediction failures ($> 25\%$ error delta).
2. Performs root-cause failure analysis.
3. Formulates new `RuleNode` items (e.g., *"When battery < 15%, do not start high-latency tasks"*).
4. Injects rules into LTM Procedural Store.

---

# 10. Module 9: Forgetting Engine (`ForgettingEngine`)
### Memory Pruning & Garbage Collection

- **Duplicate Merging:** Merges duplicate entity nodes into single canonical nodes.
- **Transient Decay:** Purges nodes with `importance_score < 0.2` unaccessed for 14 sleep cycles.
- **Contradiction Invalidation:** Archives `CONTRADICTED` propositions to historical tombstones.

---

# 11. Module 10: Knowledge Compression Pipeline

$$\text{1,000 Raw Observations} \longrightarrow \text{100 Rules} \longrightarrow \text{20 Concepts} \longrightarrow \text{5 Principles} \longrightarrow \text{1 Universal Law}$$

Progressively compresses specific perceptual logs into high-level domain-invariant axioms.

---

# 12. Module 11: Personality & Identity Stabilization

Validates daily identity changes during `DEEP_SLEEP`:
- Enforces Gradual Growth Constraint: Cumulative daily confidence delta $> 0.95$ triggers identity shift rejection and flags inconsistency (`is_consistent = False`).
- Persists clean `SelfState` snapshots to disk.

---

# 13. Module 12: World Model Repair & Calibration

- Cleans up orphan graph nodes.
- Recalibrates spatial coordinate frames.
- Updates entity belief confidence timelines.
- Generates immutable baseline `WorldSnapshot` for the next day.

---

# 14. Module 13: Curiosity & Inquiry Generation (`CuriosityEngine`)

- Identifies low-confidence or incomplete nodes in the World Model graph.
- Formulates research questions.
- Seeds low-urgency background `GoalNode`s into `GoalRegistry` for tomorrow.

---

# 15. Module 14: Autonomous Morning Planner (`MorningPlanner`)

- Audits active, pending, and expired goals.
- Assigns compute, memory, and organ budgets.
- Synthesizes a daily `PlanNode` agenda before the wake cycle begins.

---

# 16. Module 15: Post-Sleep Diagnostic Report (`SleepReport`)

Upon waking, the Brain generates a structured diagnostic telemetry report:

```python
@dataclass(frozen=True)
class SleepReport:
    sleep_cycle_id: UUID
    start_timestamp: float
    end_timestamp: float
    total_sleep_duration_seconds: float
    sleep_level_breakdown: Dict[str, float]  # Time spent in Light, Deep, Dream, etc.
    memories_consolidated: int
    memories_pruned: int
    rules_synthesized: int
    dreams_simulated: int
    identity_delta_accumulated: float
    compression_ratio: float
    curiosity_goals_generated: int
    device_states_synced: List[str]
    diagnostic_warnings: List[str]
```

This report is published to the System Diagnostics log and dashboard.

---

# 17. Module 16: System Diagnostics & Health Audit

Verifies SQLite database integrity, checks open driver descriptors, resets subsystem circuit breakers to `CLOSED`, and validates operational budgets before waking.

---

# 18. Module 17: Wake-Up Protocol (`WakeProtocol`)

Executes 5-stage deterministic arousal:
1. **Restore Self:** Load persistent `SelfState` from disk.
2. **Restore World:** Load baseline `WorldSnapshot` into `CoreGraph`.
3. **Restore Goals & Flush Queue:** Load `GoalTree`, inject Morning Agenda, and flush `BackgroundEventQueue` into Perception.
4. **Unfreeze Organs:** Restore organ power states and re-enable active capture.
5. **Set Ready State:** Set `Executive.state = SystemStateEnum.READY`.

---

# 19. Target Package Architecture (`Runtime/maintenance/`)

To support future expansion (Sleep, Hibernate, Shutdown, Hardware Repair, Backup, Disaster Recovery), the code will live in `Runtime/maintenance/`:

```
Runtime/
└── maintenance/
    ├── __init__.py
    ├── supervisor.py         ← SleepSupervisor (Inhibitory Gating)
    ├── scheduler.py          ← SleepScheduler (SleepScore & Adaptive Duration)
    ├── state_machine.py       ← 6-Level Sleep State Machine
    ├── organ_sleep.py        ← Organ Sleep Controllers
    ├── device_sleep.py       ← Multi-Device Body Sleep Map
    ├── background_queue.py   ← Background Event Buffer Queue
    ├── dream_engine.py       ← Counterfactual Sandbox Simulator
    ├── reflection.py         ← Independent Reflection Engine
    ├── forgetting.py         ← Forgetting & Pruning Engine
    ├── compression.py        ← Knowledge Compression Pipeline
    ├── curiosity.py          ← Inquiry & Curiosity Generator
    ├── morning_planner.py    ← Autonomous Morning Agenda Planner
    ├── report.py             ← Post-Sleep SleepReport Generator
    └── wake_protocol.py      ← Emergency Interruption & Wake Bootstrap
```
