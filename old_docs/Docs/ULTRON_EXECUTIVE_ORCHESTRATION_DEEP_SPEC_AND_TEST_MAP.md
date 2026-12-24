# ULTRON: EXECUTIVE ORCHESTRATION DEEP SPECIFICATION & LIVE TEST MAP
**Version:** 1.0.0-CANONICAL-SOVEREIGN  
**Status:** AUTHORITATIVE ARCHITECTURAL SPECIFICATION & LIVE TEST HARNESS GUIDE  
**Target Subsystem:** `systems/executive/` (Executive & Cognitive Orchestration Core)  
**Permanent Invariant:** 100% Real Runtime Boot, Physical Organs Mounted (`camera`, `microphone`, `screen`), Live Sensory Ingress, Zero Synthetic Mocks, Single Authority (LAW-001).

---

## 1. Executive Sovereignty & Control Percentage Breakdown

The Executive is the sole authoritative sovereign of the Ultron AGI Brain. It possesses absolute control over decision validity, lifecycle transitions, physical actuator dispatch, and resource bounds.

```
┌────────────────────────────────────────────────────────────────────────┐
│                      EXECUTIVE SOVEREIGN MATRIX                        │
├──────────────────────────────┬───────────┬─────────────────────────────┤
│ Dimension                    │ Control % │ Enforcement Mechanism       │
├──────────────────────────────┼───────────┼─────────────────────────────┤
│ Decision Validity & Dispatch │ 100%      │ LAW-001 Single Authority    │
│ Subsystem Lifecycle & Health │ 100%      │ Circuit Breaker & Watchdog  │
│ Physical Motors & Actuators  │ 100%      │ Article XXII Dormant Lock   │
│ Cognitive Clock & Pacing     │ 100%      │ Homeostatic Dynamic Clock   │
│ Resource & Memory Clamping   │ 100%      │ Global Resource Manager     │
│ Ingress & Saliency Gating    │ 100%      │ Unified Trigger Bus & Attn  │
│ Domain Computation Algorithms│   0%      │ Delegated to Subordinates   │
├──────────────────────────────┼───────────┼─────────────────────────────┤
│ NET BRAIN SOVEREIGNTY        │ 100%      │ Absolute Sovereign Monopoly │
└──────────────────────────────┴───────────┴─────────────────────────────┘
```

---

## 2. The 6 Architectural Pillars of the Executive

`systems/executive/` comprises **27 specialized modules** and **72 executive methods** grouped into 6 architectural pillars:

```
┌────────────────────────────────────────────────────────────────────────┐
│                        THE 6 EXECUTIVE PILLARS                         │
│                                                                        │
│  1. Cognitive Orchestration      2. Biological Homeostasis             │
│     - 16-stage pipeline             - Fatigue, focus, stress dynamics  │
│     - Parallel LTM + World Model    - Dynamic clock (10ms to 5000ms)   │
│     - Multi-modal sensory fusion    - 7-source Unified Trigger Bus     │
│                                                                        │
│  3. Supervision & Resilience     4. Scheduling & Arbitration           │
│     - Circuit breaker (CLOSED/OPEN) - Starvation-prevention scheduler  │
│     - Subsystem isolation & timeout - Multi-candidate utility ranker   │
│     - Auto-recovery budget (3x)     - Creator Intent P0 Preemption     │
│                                                                        │
│  5. Constitutional Validation    6. Global Resource Governance         │
│     - Article XXII Dormant lock     - Bounded RAM (50MB–100MB limits)  │
│     - Safety & ethics filter        - Cognitive Blackboard sync        │
│     - Cryptographic token gates     - AGIMetrics live telemetry        │
└────────────────────────────────────────────────────────────────────────┘
```

### Pillar 1: Canonical 16-Stage Cognitive Cycle (`run_cycle`)
1. **Stage 1**: Sensory Ingestion & Multi-Modal Fusion (`perception.perceive`).
2. **Stage 1.5**: Intent Parsing & Dynamic Goal Injection (`language.parse_structured_intent` $\rightarrow$ `goals.registry.add_goal`).
3. **Stage 2**: Saliency & Attention Filter (`attention.focus`).
4. **Stage 3**: Ingress Understanding (`perception.understand`).
5. **Stage 4**: Working Memory State Update (`working_memory.update_state`).
6. **Stages 5 & 6/7 (Parallel)**:
   - **LTM Engine**: Episodic & case retrieval from `ltm_memory.db`.
   - **World Model & Prediction**: Spatial graph synchronization (`world_memory.db`) & kinematic/theory-of-mind forecasting.
7. **Stage 8**: Goal Alignment & Conflict Resolution (`goals.evaluate_goals`).
8. **Stage 9**: Multi-Criteria Value & Risk Scoring (`values.evaluate_values`).
9. **Causal Anticipation**: Pearl's level 1-3 counterfactual check on candidate actions (`causal_memory.db`).
10. **Safety Validation**: Constitutional threshold check (`validator.validate_decision`).
11. **Stage 10**: Decision Arbitration & Selection (`arbitrator.arbitrate` & `decision_engine`).
12. **Stages 11–16**: Action dispatch, outcome monitoring, surprise calculation, and experiential staging in `learning_evidence.db`.

### Pillar 2: Living Mind & Biological Homeostasis Engine
* **`HomeostasisEngine`**: Regulates internal biological metrics:
  - `fatigue` ($0.0 \rightarrow 1.0$): Accumulates with workload, resets in sleep.
  - `focus` ($0.2 \rightarrow 1.0$): Sharpens on sensory novelty or high prediction error.
  - `stress` ($0.0 \rightarrow 1.0$): Increases on goal failure or physical error.
  - `sleep_need` ($0.0 \rightarrow 1.0$): Function of fatigue and hours awake.
* **`HomeostaticCognitiveClock`**: Dynamically adjusts tick frequency:
  $$\Delta t = f(\text{Urgency}, \text{Novelty}, \text{Focus}, \text{Fatigue}) \in [10\text{ ms}, 5000\text{ ms}]$$
* **`UnifiedCognitiveTriggerBus`**: Thread-safe priority queue accepting 7 trigger types:
  `TIMER`, `SENSOR_EVENT`, `GOAL_CHANGED`, `MEMORY_CHANGED`, `PREDICTION_FAILED`, `EXTERNAL_EVENT`, `SLEEP_FINISHED`.

### Pillar 3: Supervisor, Circuit Breaker & Fault Recovery
* **`_execute_with_timeout`**: Strict time budget on every subsystem call (prevents deadlocks).
* **Circuit Breakers**: States `CLOSED` $\rightarrow$ `OPEN` $\rightarrow$ `HALF_OPEN`. If a subsystem hangs or fails 3 consecutive times, it is isolated to protect Brain integrity while degraded fallbacks engage.
* **Watchdog Thread**: Runs independent health checks every 30 seconds.

### Pillar 4: Task Scheduling & Arbitration
* **`Scheduler` & `StarvationPreventionScheduler`**: Ensures low-priority background cognitive tasks are not permanently starved by ongoing sensory processing.
* **Creator P0 Preemption**: Commands from Creator Viraj preempt all lower-priority background tasks immediately.

### Pillar 5: Constitutional Validator & Actuator Interlock
* **`Validator`**: Rejects decisions violating safety, ethics, or resource constraints.
* **`ConnectorDeviceAdapter`**: Implements **Article XXII Dormant Interlock**. Physical mouse and keyboard injection are hard-locked unless the cryptographic wake token is authorized.

### Pillar 6: Global Resource Management & Diagnostics
* **`GlobalResourceManager`**: Clamps RAM, CPU time, and thread budgets.
* **`CognitiveBlackboard`**: Thread-safe shared blackboard for inter-subsystem data sharing.
* **`AGIMetricsDashboard`**: Live telemetry and performance tracking.

---

## 3. Live Sensory Ingress Flow: From Physical Organs to Cognition

Every test must adhere to the live physical ingress pipeline:

```
[Physical Reality: Host Room Environment]
      │ (Real Photons, Real Soundwaves, Real Display Pixels)
      ▼
┌────────────────────────────────────────────────────────┐
│                   PHYSICAL ORGANS                      │
│   • CameraAdapter (Integrated Webcam / drv_cam_001)    │
│   • AudioAdapter (Realtek Microphone / drv_audio_001)  │
│   • ScreenAdapter (Desktop Display / screen_0)         │
└───────────────────────────┬────────────────────────────┘
                            │ Raw Sensor Readings
                            ▼
┌────────────────────────────────────────────────────────┐
│                   CONNECTOR LAYER                      │
│   • ConnectorEventBus (Singleton Event Broker)         │
│   • ConnectorStreamBridge (Zero-drop event forwarding) │
└───────────────────────────┬────────────────────────────┘
                            │ Real-time Event Signals
                            ▼
┌────────────────────────────────────────────────────────┐
│                  EXECUTIVE SUBSYSTEM                   │
│   • UnifiedCognitiveTriggerBus (Ingress Priority Queue)│
│   • HomeostaticCognitiveClock (Dynamic Pacing)         │
│   • Cognitive Cycle Orchestrator (Stages 1-16)         │
└───────────────────────────┬────────────────────────────┘
                            │ Ingest Frame
                            ▼
┌────────────────────────────────────────────────────────┐
│                 PERCEPTION & WORLD MODEL               │
│   • PerceptionSystem (Multi-Modal Fusion & Saliency)   │
│   • WorldModel (1,300+ Grounded Active Entities Graph) │
└───────────────────────────┘
```

---

## 4. The 6-Step Live Reality Test Harness Matrix

All tests run against a **fully booted Brain** with **mounted physical organs** and **live sensory signals**:

| Live Test Script | Focus Subsystem | What is Tested Under Live Sensory Signals? |
| :--- | :--- | :--- |
| **`test_live_executive_authority.py`** | LAW-001 Single Authority | Live camera/mic running; verifies only Executive can approve and dispatch actions; subordinate rogue dispatch rejected. |
| **`test_live_executive_homeostasis.py`** | Homeostasis & Dynamic Clock | Continuous sensory ingress pushes real cognitive load; verifies dynamic scaling of tick interval ($10\text{ ms} \leftrightarrow 5000\text{ ms}$) and fatigue accumulation. |
| **`test_live_executive_trigger_bus.py`** | 7-Source Trigger Bus | Real-time auditory/visual changes trigger autonomous cycles via `UnifiedCognitiveTriggerBus` priority queue. |
| **`test_live_executive_circuit_breaker.py`**| Resilience & Circuit Breaker | Simulates a hung/crashing subsystem under live sensory load; verifies circuit transitions to `OPEN` and Brain stays 100% operational. |
| **`test_live_executive_arbitration.py`** | Arbitration & Preemption | Autonomous background loops running; Creator Viraj issues a live order; verifies instant P0 preemption and anti-starvation. |
| **`test_live_executive_actuator_guard.py`**| Actuator Interlock | Audits Article XXII Dormant Gate on OS mouse/keyboard actuators under live desktop perception. |

---

## 5. Execution & Verification Rules
1. **Clean Hardware Unmount**: Every test must unmount `camera`, `microphone`, and `screen` cleanly upon completion.
2. **Instant Terminal Return**: Standalone test scripts must flush buffers and call `os._exit(code)` to release non-daemon audio/video threads without terminal hangs.
3. **Comprehensive Audit Logs**: Output detailed JSON and markdown audit logs into `reports/` for forensic review.
