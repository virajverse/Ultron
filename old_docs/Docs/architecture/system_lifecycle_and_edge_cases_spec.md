# Universe #1 Brain — Subsystem Lifecycle, Edge Cases & Cognitive Architecture Spec (v1.0)

> [!IMPORTANT]
> **Zero-Assumption Code Alignment:**
> Every answer in this document is derived directly from verified source code in `brain.py`, `systems/executive/executive.py`, `systems/perception/system.py`, `systems/learning/system.py`, `Runtime/managers/organ_manager.py`, and `Connector/body_manager.py`.

---

## 1. Brain Lifecycle & Subsystem Initialization Order

Subsystems initialize in **Topological Dependency Order** (`systems/executive/resolver.py`) to ensure foundational modules exist before dependent modules boot:

```mermaid
flowchart TD
    Boot["1. Brain Boot Triggered"] --> S1["language (No dependencies)"]
    S1 --> S2["identity (Self identity authority)"]
    S2 --> S3["decision (Decision engine)"]
    S3 --> S4["learning (Experience learning)"]
    S4 --> S5["value (Safety & ethical evaluation)"]
    S5 --> S6["goal (Goal hierarchy evaluation)"]
    S6 --> S7["prediction (Candidate future projector)"]
    S7 --> S8["world_model (Reality state graph)"]
    S8 --> S9["perception (Sensory ingestion & fusion)"]
    S9 --> S10["attention (Salience filtering)"]
    S10 --> S11["long_term_memory (Episodic/Semantic store)"]
    S11 --> S12["working_memory (Active working handles)"]
    S12 --> Ready["2. System State -> ONLINE"]
```

> [!NOTE]
> **Teardown Sequence:** When shutting down, `Executive` tears down subsystems in exact **reverse boot order** (`reversed(boot_order)`).

---

## 2. Consciousness Loop & Execution Frequency

- **Hybrid Architecture:** Combining discrete sensory-motor cycle ticks (`Executive.orchestrate_cycle()`) with asynchronous event-driven interrupts (`ExecutiveEventBus`).
- **Baseline Cycle Latency Target:** Managed by `DecisionBudgetManager` (`systems/decision/budget/manager.py`), with target cycle tick latency budgets set between **50ms and 100ms per cycle**.
- **Asynchronous Event wakers:** High-priority sensory events (e.g. unexpected visual motion or user voice input) trigger instant cycle wakers via `ExecutiveEventBus`.

---

## 3. Time Ownership & Clock Synchronization

- **Time Owner:** **Shared System UTC Monotonic Clock** (`time.time()` / `time.monotonic()`).
- **Time Synchronization DTOs:**
  - `SensorTimeSync` (`models/cycle_models.py`): Synchronizes hardware clock drift between physical drivers, Connector adapters, Runtime organs, and Brain memories.
  - Every `ObservationPacket`, `MotorActionToken`, and `EpisodicMemoryRecord` carries an explicit high-precision Unix timestamp.

---

## 4. Self vs. Executive Focus State

- **`Self` (`self.py`):** Owns permanent entity identity (`self_id`, `name`, `core_values`, `soul_hash`).
- **`Executive` (`systems/executive/executive.py`):** Owns **Active Body Focus State** (`Executive.switch_active_device(device_id)`). `Executive` maintains which connected physical body (`Laptop`, `Mobile`, `Robot`, `Drone` in `Connector/body_manager.py`) currently holds active executive attention.

---

## 5. Failure Recovery (Organ-Level Circuit Breaker)

- **Isolated Recovery Strategy:** `Runtime` uses organ-level circuit breakers (`OrganManager.set_organ_status()`).
- **Organ Crash Handling:** If `Eye Organ` crashes, `OrganManager` transitions `Eye` to `OFFLINE` or `DEGRADED`. `Ear Organ` and `Manipulator Organ` remain `ONLINE`.
- **System Integrity:** The entire `Runtime` does **NOT** reboot. `Executive`'s circuit breaker (`_handle_subsystem_failure()`) attempts isolated organ/adapter restarts without interrupting active cognitive memory.

---

## 6. Learning Boundary & Commit Point

- **Commit Point:** **Post-Execution Verification Commit Point**.
  ```
  Decision ──► Runtime Execute ──► Connector Verify ──► MotorFeedback ──► Executive.process_post_action() ──► LearningSystem.learn()
  ```
- Learning is committed ONLY AFTER `Connector` returns `MotorFeedback` confirming whether the action succeeded, failed, or timed out. Pre-execution learning does not commit to long-term memory.

---

## 7. Perception Fusion & Conflict Resolution

When multi-modal inputs conflict (e.g. Camera detects "cup" vs. Microphone detects "glass"):

1. **Primary Sensor Fusion:** `PerceptionSystem` (`systems/perception/system.py`) computes weighted confidence scores based on sensor health states.
2. **Semantic Context Resolution:** If confidence scores remain ambiguous, `WorldModelSystem` (`systems/world_model/system.py`) queries environmental spatial context to resolve entity identity.
3. **Executive Arbitration:** `Executive` arbitrator applies fallback safety rules to resolve remaining ambiguity.

---

## 8. System States & Degradation Modes

System states are governed by `SystemStateEnum` (`models/cognitive_state.py`) and `degradation_state` (`systems/decision/budget/manager.py`):

- **`INITIALIZING`:** Boot & topological dependency resolution.
- **`ONLINE` / `ACTIVE`:** Normal operational cycle processing.
- **`IDLE`:** Low-power sensory monitoring mode (no active motor execution).
- **`DEGRADED`:** Resource limit exceeded or subsystem failure; non-critical subsystems paused to prevent crashes.
- **`SHUTDOWN`:** Safe teardown sequence.

---

## 9. Goal Ownership

- **Brain Only Concept:** Goals belong **exclusively to `Brain`** (`systems/goal/system.py`).
- **Runtime/Connector Isolation:** `Runtime` and `Connector` have **ZERO knowledge of high-level goals**. They process only low-level primitive motor commands (`ManipulatorCommand`) without knowing the cognitive intention or goal behind them.
