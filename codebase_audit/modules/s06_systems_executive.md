# Slice `s06_systems_executive` — Executive Orchestrator (chunked)

**Files in slice:** 36 | **Lines:** 11029 | **Verified edges:** 687 | **Dead callables:** 113

**Canon anchor:** Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) — `01 §2; 04 §1-4`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/executive/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/executive/arbitrator.py` | 132 | 1 | 0 | 2 | 7 | 2 | AST_FULL_SCAN |
| 3 | `systems/executive/capability.py` | 44 | 2 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 4 | `systems/executive/clock.py` | 115 | 1 | 0 | 2 | 6 | 0 | AST_FULL_SCAN |
| 5 | `systems/executive/cognitive_orchestrator.py` | 457 | 2 | 0 | 44 | 8 | 21 | AST_FULL_SCAN |
| 6 | `systems/executive/compatibility.py` | 61 | 1 | 0 | 2 | 4 | 3 | AST_FULL_SCAN |
| 7 | `systems/executive/config.py` | 86 | 1 | 0 | 0 | 29 | 0 | AST_FULL_SCAN |
| 8 | `systems/executive/connector_device_adapter.py` | 358 | 1 | 0 | 28 | 8 | 6 | AST_FULL_SCAN |
| 9 | `systems/executive/decision_engine.py` | 29 | 1 | 0 | 1 | 0 | 0 | AST_FULL_SCAN |
| 10 | `systems/executive/device_adapters.py` | 140 | 5 | 0 | 7 | 0 | 0 | AST_FULL_SCAN |
| 11 | `systems/executive/diagnostics.py` | 157 | 2 | 0 | 1 | 5 | 5 | AST_FULL_SCAN |
| 12 | `systems/executive/discovery.py` | 136 | 1 | 0 | 0 | 3 | 6 | AST_FULL_SCAN |
| 13 | `systems/executive/environment_simulator.py` | 114 | 2 | 0 | 0 | 5 | 0 | AST_FULL_SCAN |
| 14 | `systems/executive/event_bus.py` | 153 | 2 | 0 | 6 | 12 | 5 | AST_FULL_SCAN |
| 15 | `systems/executive/executive.py` | 6588 | 5 | 1 | 519 | 243 | 287 | AST_FULL_SCAN |
| 16 | `systems/executive/feature_flags.py` | 28 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 17 | `systems/executive/hooks.py` | 64 | 1 | 0 | 1 | 10 | 1 | AST_FULL_SCAN |
| 18 | `systems/executive/lifecycle_manager.py` | 53 | 1 | 0 | 3 | 3 | 1 | AST_FULL_SCAN |
| 19 | `systems/executive/lock_manager.py` | 116 | 3 | 0 | 6 | 6 | 0 | AST_FULL_SCAN |
| 20 | `systems/executive/manifest.py` | 54 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 21 | `systems/executive/profiler.py` | 174 | 1 | 0 | 0 | 17 | 7 | AST_FULL_SCAN |
| 22 | `systems/executive/resolver.py` | 45 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 23 | `systems/executive/resource/__init__.py` | 25 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 24 | `systems/executive/resource/evidence.py` | 54 | 1 | 0 | 0 | 2 | 4 | AST_FULL_SCAN |
| 25 | `systems/executive/resource/health.py` | 81 | 2 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 26 | `systems/executive/resource/leak_detection.py` | 118 | 1 | 0 | 4 | 7 | 2 | AST_FULL_SCAN |
| 27 | `systems/executive/resource/leak_source.py` | 65 | 1 | 0 | 0 | 1 | 1 | AST_FULL_SCAN |
| 28 | `systems/executive/resource/recovery.py` | 201 | 3 | 0 | 3 | 10 | 5 | AST_FULL_SCAN |
| 29 | `systems/executive/resource/self_monitor.py` | 40 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 30 | `systems/executive/resource/telemetry.py` | 121 | 1 | 0 | 0 | 5 | 9 | AST_FULL_SCAN |
| 31 | `systems/executive/resource_clamp_mixin.py` | 29 | 1 | 0 | 2 | 1 | 1 | AST_FULL_SCAN |
| 32 | `systems/executive/resource_manager.py` | 243 | 1 | 0 | 24 | 11 | 7 | AST_FULL_SCAN |
| 33 | `systems/executive/scheduler.py` | 176 | 2 | 0 | 6 | 10 | 6 | AST_FULL_SCAN |
| 34 | `systems/executive/snapshot.py` | 147 | 2 | 0 | 0 | 7 | 1 | AST_FULL_SCAN |
| 35 | `systems/executive/supervisor.py` | 549 | 3 | 0 | 24 | 28 | 28 | AST_FULL_SCAN |
| 36 | `systems/executive/validator.py` | 75 | 1 | 0 | 2 | 4 | 0 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_EXEC -.-> nSG_COGNITION
  nSG_EXEC --> nSG_COGNITION
  nSG_EXEC -.-> nSG_CONNECTOR
  nSG_EXEC -.-> nSG_CONTRACTS
  nSG_EXEC -.-> nSG_MEMORY_STORES
  nSG_EXEC -.-> nSG_ROOT_BOOT
  nSG_EXEC --> nSG_ROOT_BOOT
  nSG_EXEC -.-> nSG_RUNTIME
  nSG_EXEC --> nSG_RUNTIME
```


---

## `systems/executive/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/__init__.py:1-1` (verified length 1 lines, 50 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/executive/arbitrator.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/arbitrator.py:1-132` (verified length 132 lines, 5440 bytes).
- Classes: `Arbitrator` L8-130 (bases: object, 5 methods).
- Owned state: instance attributes `Arbitrator._faults` L15
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x5 (e.g. `Arbitrator.__init__`); `systems/executive/arbitrator.py` x2 (e.g. `Arbitrator._record_fault`).

Outgoing callees/channels: `CALL Arbitrator._record_fault` x2.

Evidence lines: `systems/executive/arbitrator.py:81 -> systems/executive/arbitrator.py:Arbitrator._record_fault`, `systems/executive/arbitrator.py:97 -> systems/executive/arbitrator.py:Arbitrator._record_fault`.

```mermaid
flowchart LR
  nArbitrator["Arbitrator (L8-130)"]
  nArbitrator_evaluate_behavior_tiers -.->|"_record_fault"| t_nArbitratorArbitrator__record_fault["Arbitrator._record_fault @systems/executive/arbitrator.py"]
  i_nArbitrator_evaluate_behavior_tierssystems_executive_arbitrat["Arbitrator.evaluate_behavior_tiers"] --> nsystems_executive_arbitrator_py
  i_nArbitrator_evaluate_behavior_tierssystems_executive_arbitrat["Arbitrator.evaluate_behavior_tiers"] --> nsystems_executive_arbitrator_py
  i_nExecutive___init__systems_executive_executive_py_293____syst["Executive.__init__"] --> nsystems_executive_arbitrator_py
  i_nExecutive___init__systems_executive_executive_py_293____syst["Executive.__init__"] --> nsystems_executive_arbitrator_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2898["Executive._run_cycle_core"] --> nsystems_executive_arbitrator_py
  i_nExecutive__formulate_autonomous_candidatessystems_executive_["Executive._formulate_autonomous_candidates"] --> nsystems_executive_arbitrator_py
  i_nExecutive_request_decisionsystems_executive_executive_py_455["Executive.request_decision"] --> nsystems_executive_arbitrator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `Arbitrator.evaluate_behavior_tiers` L81 -> `Arbitrator._record_fault` [CALL/CONDITIONAL]
1. `Arbitrator.evaluate_behavior_tiers` L97 -> `Arbitrator._record_fault` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (lines 75, 91)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Arbitrator service resolves conflicts between competing actions or goals, and acts as the BehaviorRouter across Tier 1 (Compiled Procedure Graph), Tier 2 (Subcortical Retry), Tier 3 (Executive Replan)*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/executive/arbitrator.py:75, 91 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 75,91).
- Dead callables in this file: `Arbitrator.get_faults` L29.
- 2 conditional wire(s) fire only under feature/config guards: Arbitrator._record_fault, Arbitrator._record_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/capability.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/capability.py:1-44` (verified length 44 lines, 1416 bytes).
- Classes: `CapabilityMetadata` L6-14 (bases: object, 0 methods); `CapabilityRegistry` L16-44 (bases: object, 5 methods).
- Owned state: instance attributes `CapabilityRegistry._lock` L22, `CapabilityRegistry._capabilities` L23
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x3 (e.g. `CapabilityRegistry`).

```mermaid
flowchart LR
  nCapabilityMetadata["CapabilityMetadata (L6-14)"]
  nCapabilityRegistry["CapabilityRegistry (L16-44)"]
  i_nExecutive___init__systems_executive_executive_py_335____syst["Executive.__init__"] --> nsystems_executive_capability_py
  i_nExecutive_register_subsystemsystems_executive_executive_py_9["Executive.register_subsystem"] --> nsystems_executive_capability_py
  i_nExecutive_register_subsystemsystems_executive_executive_py_9["Executive.register_subsystem"] --> nsystems_executive_capability_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Exposes and indexes the registered capabilities of cognitive subsystems,  skill plugins, and body adapters.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `CapabilityRegistry.has_capability` L30, `CapabilityRegistry.get_capability` L36, `CapabilityRegistry.list_capabilities` L41.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/clock.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/clock.py:1-115` (verified length 115 lines, 4195 bytes).
- Classes: `GlobalClock` L5-115 (bases: object, 13 methods).
- Owned state: instance attributes `GlobalClock._lock` L12, `GlobalClock._boot_time_utc` L15, `GlobalClock._is_replay` L18, `GlobalClock._replay_time` L19, `GlobalClock._simulation_multiplier` L20, `GlobalClock._sim_time_offset` L21, `GlobalClock._last_sim_update_mono` L22, `GlobalClock._logical_tick` L25, `GlobalClock._cycle_start_mono` L28, `GlobalClock._turn_start_mono` L29
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x4 (e.g. `GlobalClock.__init__`); `systems/executive/clock.py` x2 (e.g. `GlobalClock.get_simulation_time`).

Outgoing callees/channels: `CALL GlobalClock.get_simulation_time` x1; `CALL GlobalClock.get_monotonic_time` x1.

Evidence lines: `systems/executive/clock.py:79 -> systems/executive/clock.py:GlobalClock.get_simulation_time`, `systems/executive/clock.py:115 -> systems/executive/clock.py:GlobalClock.get_monotonic_time`.

```mermaid
flowchart LR
  nGlobalClock["GlobalClock (L5-115)"]
  nGlobalClock_set_simulation_speed -->|"get_simulation_time"| t_nGlobalClockGlobalClock_get_simulation_time["GlobalClock.get_simulation_time @systems/executive/clock.py"]
  nGlobalClock_monotonic_time -->|"get_monotonic_time"| t_nGlobalClockGlobalClock_get_monotonic_time["GlobalClock.get_monotonic_time @systems/executive/clock.py"]
  i_nGlobalClock_set_simulation_speedsystems_executive_clock_py_7["GlobalClock.set_simulation_speed"] --> nsystems_executive_clock_py
  i_nGlobalClock_monotonic_timesystems_executive_clock_py_115____["GlobalClock.monotonic_time"] --> nsystems_executive_clock_py
  i_nExecutive___init__systems_executive_executive_py_330____syst["Executive.__init__"] --> nsystems_executive_clock_py
  i_nExecutive___init__systems_executive_executive_py_330____syst["Executive.__init__"] --> nsystems_executive_clock_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2358["Executive._run_cycle_core"] --> nsystems_executive_clock_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2359["Executive._run_cycle_core"] --> nsystems_executive_clock_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GlobalClock.set_simulation_speed` L79 -> `GlobalClock.get_simulation_time` [CALL/LIVE_WIRED]
1. `GlobalClock.monotonic_time` L115 -> `GlobalClock.get_monotonic_time` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Canonical, deterministic, timezone-independent timing model for the Brain. Manages seven distinct clock domains: Wall Clock (UTC), Monotonic Clock,  Cycle Clock, Turn Clock, Replay Clock, Simulation C*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GlobalClock.get_utc_time` L31, `GlobalClock.get_logical_time` L48, `GlobalClock.set_simulation_speed` L75, `GlobalClock.set_replay_mode` L82, `GlobalClock.get_cycle_elapsed` L94, `GlobalClock.start_turn` L101, `GlobalClock.get_turn_elapsed` L106, `GlobalClock.monotonic_time` L113.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 8 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/cognitive_orchestrator.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/cognitive_orchestrator.py:1-457` (verified length 457 lines, 20317 bytes).
- Classes: `EmergencyStopException` L20-22 (bases: Exception, 0 methods); `CognitiveOrchestrator` L24-457 (bases: object, 11 methods).
- Owned state: instance attributes `CognitiveOrchestrator.brain` L33, `CognitiveOrchestrator.executive` L34, `CognitiveOrchestrator.environment` L35, `CognitiveOrchestrator.profiler` L36, `CognitiveOrchestrator.state` L38, `CognitiveOrchestrator.active_trace_id` L39, `CognitiveOrchestrator.cycle_logs` L40, `CognitiveOrchestrator.replay_data` L41, `CognitiveOrchestrator.interrupt_queue` L47, `CognitiveOrchestrator.is_running` L49, `CognitiveOrchestrator.continuous_thread` L50, `CognitiveOrchestrator._lock` L51 (+3 more)
- Concurrency evidence: SLEEP
- In-edges: 8, out-edges: 44.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/cognitive_orchestrator.py` x8 (e.g. `CognitiveOrchestrator._check_and_handle_interrupts`).

Outgoing callees/channels: `CALL CognitiveProfiler.start_stage` x6; `CALL CognitiveProfiler.end_stage` x6; `QUEUE_PUT Queue.put` x3; `CALL CognitiveOrchestrator._check_and_handle_interrupts` x3; `QUEUE_GET Queue.get` x2; `CALL CognitiveState` x2; `CALL CognitiveInfo` x2; `CALL CognitiveOrchestrator._handle_error_recovery` x2; `CALL Brain.get_executive` x1; `CALL EnvironmentSimulator.__init__` x1; `CALL EnvironmentSimulator` x1; `CALL CognitiveProfiler.__init__` x1.

Evidence lines: `systems/executive/cognitive_orchestrator.py:34 -> brain.py:Brain.get_executive`, `systems/executive/cognitive_orchestrator.py:35 -> systems/executive/environment_simulator.py:EnvironmentSimulator.__init__`, `systems/executive/cognitive_orchestrator.py:35 -> systems/executive/environment_simulator.py:EnvironmentSimulator`, `systems/executive/cognitive_orchestrator.py:36 -> systems/executive/profiler.py:CognitiveProfiler.__init__`, `systems/executive/cognitive_orchestrator.py:36 -> systems/executive/profiler.py:CognitiveProfiler`, `systems/executive/cognitive_orchestrator.py:61 -> external:Queue.put`, `systems/executive/cognitive_orchestrator.py:76 -> external:Queue.get`, `systems/executive/cognitive_orchestrator.py:99 -> systems/goal/factory.py:GoalNodeFactory.create_interrupt_goal`.

```mermaid
flowchart LR
  nEmergencyStopException["EmergencyStopException (L20-22)"]
  nCognitiveOrchestrator["CognitiveOrchestrator (L24-457)"]
  nCognitiveOrchestrator___init__ -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nCognitiveOrchestrator___init__ -->|"__init__"| t_nEnvironmentSimulatorEnvironmentSimulator___init__["EnvironmentSimulator.__init__ @systems/executive/environment_simulator.py"]
  nCognitiveOrchestrator___init__ -->|"EnvironmentSimulator"| t_nEnvironmentSimulatorEnvironmentSimulator["EnvironmentSimulator @systems/executive/environment_simulator.py"]
  nCognitiveOrchestrator___init__ -->|"__init__"| t_nCognitiveProfilerCognitiveProfiler___init__["CognitiveProfiler.__init__ @systems/executive/profiler.py"]
  nCognitiveOrchestrator___init__ -->|"CognitiveProfiler"| t_nCognitiveProfilerCognitiveProfiler["CognitiveProfiler @systems/executive/profiler.py"]
  nCognitiveOrchestrator_inject_interrupt -->|"QUEUE_PUT"| t_nQueueQueue_put[["Queue.put"]]
  nCognitiveOrchestrator__check_and_handle_interrupts -->|"QUEUE_GET"| t_nQueueQueue_get[["Queue.get"]]
  nCognitiveOrchestrator__check_and_handle_interrupts -.->|"create_interrupt_goal"| t_nGoalNodeFactoryGoalNodeFactory_create_interrupt_goal["GoalNodeFactory.create_interrupt_goal @systems/goal/factory.py"]
  nCognitiveOrchestrator__check_and_handle_interrupts -->|"QUEUE_PUT"| t_nQueueQueue_put[["Queue.put"]]
  nCognitiveOrchestrator__verify_hard_invariants -.->|"CognitiveState"| t_nCognitiveStateCognitiveState["CognitiveState @models/cycle_models.py"]
  nCognitiveOrchestrator__verify_soft_invariants -->|"get_statistics"| t_nCognitiveProfilerCognitiveProfiler_get_statistics["CognitiveProfiler.get_statistics @systems/executive/profiler.py"]
  nCognitiveOrchestrator_run_once -->|"start_cycle"| t_nCognitiveProfilerCognitiveProfiler_start_cycle["CognitiveProfiler.start_cycle @systems/executive/profiler.py"]
  nCognitiveOrchestrator_run_once -->|"get_current_snapshot"| t_nEnvironmentSimulatorEnvironmentSimulator_get_current_snapsho["EnvironmentSimulator.get_current_snapshot @systems/executive/environment_simulator.py"]
  nCognitiveOrchestrator_run_once -.->|"start_stage"| t_nCognitiveProfilerCognitiveProfiler_start_stage["CognitiveProfiler.start_stage @systems/executive/profiler.py"]
  nCognitiveOrchestrator_run_once -.->|"QUEUE_GET"| t_nQueueQueue_get[["Queue.get"]]
  nCognitiveOrchestrator_run_once -.->|"QUEUE_PUT"| t_nQueueQueue_put[["Queue.put"]]
  nCognitiveOrchestrator_run_once -.->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
  nCognitiveOrchestrator_run_once -.->|"_check_and_handle_interrupts"| t_nCognitiveOrchestratorCognitiveOrchestrator__check_and_handle["CognitiveOrchestrator._check_and_handle_interrupts @systems/executive/cognitive_orchestrator.py"]
  nCognitiveOrchestrator_run_once -.->|"end_stage"| t_nCognitiveProfilerCognitiveProfiler_end_stage["CognitiveProfiler.end_stage @systems/executive/profiler.py"]
  nCognitiveOrchestrator_run_once -.->|"_verify_hard_invariants"| t_nCognitiveOrchestratorCognitiveOrchestrator__verify_hard_inva["CognitiveOrchestrator._verify_hard_invariants @systems/executive/cognitive_orchestrator.py"]
  nCognitiveOrchestrator_run_once -.->|"_verify_soft_invariants"| t_nCognitiveOrchestratorCognitiveOrchestrator__verify_soft_inva["CognitiveOrchestrator._verify_soft_invariants @systems/executive/cognitive_orchestrator.py"]
  nCognitiveOrchestrator_run_once -.->|"mutate_on_action"| t_nEnvironmentSimulatorEnvironmentSimulator_mutate_on_action["EnvironmentSimulator.mutate_on_action @systems/executive/environment_simulator.py"]
  nCognitiveOrchestrator_run_once -.->|"ObservedOutcome"| t_nObservedOutcomeObservedOutcome["ObservedOutcome @models/cycle_models.py"]
  nCognitiveOrchestrator_run_once -.->|"PredictionResult"| t_nPredictionResultPredictionResult["PredictionResult @systems/prediction/models.py"]
  nCognitiveOrchestrator_run_once -.->|"end_cycle"| t_nCognitiveProfilerCognitiveProfiler_end_cycle["CognitiveProfiler.end_cycle @systems/executive/profiler.py"]
  nCognitiveOrchestrator_run_once -.->|"_handle_error_recovery"| t_nCognitiveOrchestratorCognitiveOrchestrator__handle_error_rec["CognitiveOrchestrator._handle_error_recovery @systems/executive/cognitive_orchestrator.py"]
  nCognitiveOrchestrator__handle_error_recovery -.->|"CognitiveState"| t_nCognitiveStateCognitiveState["CognitiveState @models/cycle_models.py"]
  nCognitiveOrchestrator_run_continuous -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nCognitiveOrchestrator__loop_runner -.->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
  nCognitiveOrchestrator__loop_runner -.->|"run_once"| t_nCognitiveOrchestratorCognitiveOrchestrator_run_once["CognitiveOrchestrator.run_once @systems/executive/cognitive_orchestrator.py"]
  nCognitiveOrchestrator_replay_cycle -->|"set_snapshot"| t_nEnvironmentSimulatorEnvironmentSimulator_set_snapshot["EnvironmentSimulator.set_snapshot @systems/executive/environment_simulator.py"]
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_cognitive_orchestrator_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_cognitive_orchestrator_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_cognitive_orchestrator_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_cognitive_orchestrator_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_cognitive_orchestrator_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_cognitive_orchestrator_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_cognitive_orchestrator_py
  i_nCognitiveOrchestrator__loop_runnersystems_executive_cognitiv["CognitiveOrchestrator._loop_runner"] --> nsystems_executive_cognitive_orchestrator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CognitiveOrchestrator.__init__` L34 -> `Brain.get_executive` [CALL/LIVE_WIRED]
1. `CognitiveOrchestrator.__init__` L35 -> `EnvironmentSimulator.__init__` [CALL/LIVE_WIRED]
1. `CognitiveOrchestrator.__init__` L35 -> `EnvironmentSimulator` [CALL/LIVE_WIRED]
1. `CognitiveOrchestrator.__init__` L36 -> `CognitiveProfiler.__init__` [CALL/LIVE_WIRED]
1. `CognitiveOrchestrator.__init__` L36 -> `CognitiveProfiler` [CALL/LIVE_WIRED]
1. `CognitiveOrchestrator.inject_interrupt` L61 -> `Queue.put` [QUEUE_PUT/LIVE_WIRED]
1. `CognitiveOrchestrator._check_and_handle_interrupts` L76 -> `Queue.get` [QUEUE_GET/LIVE_WIRED]
1. `CognitiveOrchestrator._check_and_handle_interrupts` L99 -> `GoalNodeFactory.create_interrupt_goal` [CALL/CONDITIONAL]
1. `CognitiveOrchestrator._check_and_handle_interrupts` L126 -> `Queue.put` [QUEUE_PUT/LIVE_WIRED]
1. `CognitiveOrchestrator._verify_hard_invariants` L159 -> `CognitiveState` [CALL/CONDITIONAL]
1. `CognitiveOrchestrator._verify_soft_invariants` L188 -> `CognitiveProfiler.get_statistics` [CALL/LIVE_WIRED]
1. `CognitiveOrchestrator.run_once` L200 -> `CognitiveProfiler.start_cycle` [CALL/LIVE_WIRED]
1. `CognitiveOrchestrator.run_once` L209 -> `EnvironmentSimulator.get_current_snapshot` [CALL/LIVE_WIRED]
1. `CognitiveOrchestrator.run_once` L214 -> `CognitiveProfiler.start_stage` [CALL/CONDITIONAL]

Error path: 18 handler(s) degrade silently (lines 91, 111, 150, 160, 179, 323, 358, 384, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Exception raised for immediate emergency stop preemption.*.
- [INFERRED] The file is a systems module wired through 16 in-scope import(s).
- [INFERRED] Its 18 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 44 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x12** at systems/executive/cognitive_orchestrator.py:91, 111, 160, 150, 179, 358 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x4** at systems/executive/cognitive_orchestrator.py:179, 384, 392, 413 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **DEFAULT_ZERO x2** at systems/executive/cognitive_orchestrator.py:189, 347 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SWALLOWED_RETURN_DEFAULT x2** at systems/executive/cognitive_orchestrator.py:358, 455 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **SLEEP x1** at systems/executive/cognitive_orchestrator.py:427 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x12 @ 91,111,160,150,179,358,323,384,392,413,425,455); SILENT_EXCEPT_PASS(x4 @ 179,384,392,413); DEFAULT_ZERO(x2 @ 189,347); SWALLOWED_RETURN_DEFAULT(x2 @ 358,455); SLEEP(x1 @ 427).
- Dead callables in this file: `CognitiveOrchestrator.inject_interrupt` L58, `CognitiveOrchestrator.run_continuous` L397, `CognitiveOrchestrator.stop_continuous` L406, `CognitiveOrchestrator._loop_runner` L416, `CognitiveOrchestrator.replay_cycle` L429.
- 31 conditional wire(s) fire only under feature/config guards: GoalNodeFactory.create_interrupt_goal, CognitiveState, CognitiveProfiler.start_stage, Queue.get, Queue.put.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `systems/executive/compatibility.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/compatibility.py:1-61` (verified length 61 lines, 2835 bytes).
- Classes: `CompatibilityEngine` L5-61 (bases: object, 3 methods).
- Owned state: instance attributes `CompatibilityEngine._lock` L11, `CompatibilityEngine._manifest` L12, `CompatibilityEngine._whitelisted_base_packages` L14
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/compatibility.py` x2 (e.g. `CompatibilityEngine._is_package_allowed`); `systems/executive/executive.py` x2 (e.g. `CompatibilityEngine.__init__`).

Outgoing callees/channels: `CALL CompatibilityEngine._is_package_allowed` x2.

Evidence lines: `systems/executive/compatibility.py:43 -> systems/executive/compatibility.py:CompatibilityEngine._is_package_allowed`, `systems/executive/compatibility.py:47 -> systems/executive/compatibility.py:CompatibilityEngine._is_package_allowed`.

```mermaid
flowchart LR
  nCompatibilityEngine["CompatibilityEngine (L5-61)"]
  nCompatibilityEngine_verify_module -->|"_is_package_allowed"| t_nCompatibilityEngineCompatibilityEngine__is_package_allowed["CompatibilityEngine._is_package_allowed @systems/executive/compatibility.py"]
  i_nCompatibilityEngine_verify_modulesystems_executive_compatibi["CompatibilityEngine.verify_module"] --> nsystems_executive_compatibility_py
  i_nCompatibilityEngine_verify_modulesystems_executive_compatibi["CompatibilityEngine.verify_module"] --> nsystems_executive_compatibility_py
  i_nExecutive___init__systems_executive_executive_py_337____syst["Executive.__init__"] --> nsystems_executive_compatibility_py
  i_nExecutive___init__systems_executive_executive_py_337____syst["Executive.__init__"] --> nsystems_executive_compatibility_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CompatibilityEngine.verify_module` L43 -> `CompatibilityEngine._is_package_allowed` [CALL/LIVE_WIRED]
1. `CompatibilityEngine.verify_module` L47 -> `CompatibilityEngine._is_package_allowed` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 27)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Assures integration compatibility of dynamic skills, adapters, and plugins before loading. Performs static AST checks on API, Schema, Whitelists, Versions, Freezes, and Security boundaries.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **STUB_MARKER x1** at systems/executive/compatibility.py:50 — explicit stub/placeholder marker in source (03 §4.3 (incomplete implementation on a live path))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/executive/compatibility.py:27 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **BROAD_EXCEPT x1** at systems/executive/compatibility.py:27 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: STUB_MARKER(x1 @ 50); SWALLOWED_RETURN_DEFAULT(x1 @ 27); BROAD_EXCEPT(x1 @ 27).
- Dead callables in this file: `CompatibilityEngine.verify_module` L18.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/config.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/config.py:1-86` (verified length 86 lines, 3111 bytes).
- Classes: `ConfigurationManager` L5-86 (bases: object, 7 methods).
- Owned state: instance attributes `ConfigurationManager._lock` L11, `ConfigurationManager._manifest` L12, `ConfigurationManager._defaults` L15, `ConfigurationManager._runtime` L31, `ConfigurationManager._session` L32, `ConfigurationManager._emergency` L33
- Concurrency evidence: none detected
- In-edges: 29, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x29 (e.g. `ConfigurationManager.__init__`).

```mermaid
flowchart LR
  nConfigurationManager["ConfigurationManager (L5-86)"]
  i_nExecutive___init__systems_executive_executive_py_333____syst["Executive.__init__"] --> nsystems_executive_config_py
  i_nExecutive___init__systems_executive_executive_py_333____syst["Executive.__init__"] --> nsystems_executive_config_py
  i_nExecutive_get_configsystems_executive_executive_py_758____sy["Executive.get_config"] --> nsystems_executive_config_py
  i_nExecutive_apply_overridesystems_executive_executive_py_773__["Executive.apply_override"] --> nsystems_executive_config_py
  i_nExecutive_apply_overridesystems_executive_executive_py_775__["Executive.apply_override"] --> nsystems_executive_config_py
  i_nExecutive_apply_overridesystems_executive_executive_py_777__["Executive.apply_override"] --> nsystems_executive_config_py
  i_nExecutive__execute_with_timeoutsystems_executive_executive_p["Executive._execute_with_timeout"] --> nsystems_executive_config_py
  i_nExecutive__execute_with_timeoutsystems_executive_executive_p["Executive._execute_with_timeout"] --> nsystems_executive_config_py
  i_nExecutive__execute_with_timeoutsystems_executive_executive_p["Executive._execute_with_timeout"] --> nsystems_executive_config_py
  i_nExecutive__handle_subsystem_failure_circuitsystems_executive["Executive._handle_subsystem_failure_circuit"] --> nsystems_executive_config_py
  i_nExecutive__perform_runtime_health_checksystems_executive_exe["Executive._perform_runtime_health_check"] --> nsystems_executive_config_py
  i_nExecutive__perform_runtime_health_checksystems_executive_exe["Executive._perform_runtime_health_check"] --> nsystems_executive_config_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Centrally manages configuration parameters of the Brain across the five precedence layers: Default ➔ Manifest ➔ Runtime ➔ Session ➔ Emergency.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 29 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConfigurationManager.clear_session` L78, `ConfigurationManager.clear_emergency` L83.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/connector_device_adapter.py`

### Q1. WHAT IS IT?

Module docstring: *ConnectorDeviceAdapter — Real Brain -> Connector Action Bridge.  WHY THIS FILE EXISTS:   BaseDeviceAdapter.execute_action() previously returned a fake   {"status": "executed"} regardless of action_com*

- Path: `systems/executive/connector_device_adapter.py:1-358` (verified length 358 lines, 18818 bytes).
- Classes: `ConnectorDeviceAdapter` L77-358 (bases: BaseDeviceAdapter, 4 methods).
- Owned state: instance attributes `ConnectorDeviceAdapter._ACTION_MAP` L100, `ConnectorDeviceAdapter._actuator_manager` L101, `ConnectorDeviceAdapter._mouth_organ` L102
- Concurrency evidence: GLOBAL_MUTABLE
- In-edges: 8, out-edges: 28.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x4 (e.g. `ConnectorDeviceAdapter.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x4 (e.g. `ConnectorDeviceAdapter.__init__`).

Outgoing callees/channels: `CALL ObservedOutcome` x11; `CALL ActuatorManager.register_actuator` x2; `CALL AudioConnectorAdapter.__init__` x1; `CALL AudioConnectorAdapter` x1; `CALL AudioConnectorAdapter.speak` x1; `CALL AudioConnectorAdapter.speak_text` x1; `CALL get_active_remote_motor_device_id` x1; `CALL dispatch_remote_command` x1; `CALL ActuatorManager.__init__` x1; `CALL ActuatorManager` x1; `CALL MouseActuator.__init__` x1; `CALL MouseActuator` x1.

Evidence lines: `systems/executive/connector_device_adapter.py:139 -> models/cycle_models.py:ObservedOutcome`, `systems/executive/connector_device_adapter.py:149 -> Connector/adapters/audio_connector_adapter.py:AudioConnectorAdapter.__init__`, `systems/executive/connector_device_adapter.py:149 -> Connector/adapters/audio_connector_adapter.py:AudioConnectorAdapter`, `systems/executive/connector_device_adapter.py:154 -> models/cycle_models.py:ObservedOutcome`, `systems/executive/connector_device_adapter.py:162 -> Connector/adapters/audio_connector_adapter.py:AudioConnectorAdapter.speak`, `systems/executive/connector_device_adapter.py:169 -> Connector/adapters/audio_connector_adapter.py:AudioConnectorAdapter.speak_text`, `systems/executive/connector_device_adapter.py:178 -> models/cycle_models.py:ObservedOutcome`, `systems/executive/connector_device_adapter.py:190 -> models/cycle_models.py:ObservedOutcome`.

```mermaid
flowchart LR
  nConnectorDeviceAdapter["ConnectorDeviceAdapter (L77-358)"]
  nConnectorDeviceAdapter_execute_action -->|"ObservedOutcome"| t_nObservedOutcomeObservedOutcome["ObservedOutcome @models/cycle_models.py"]
  nConnectorDeviceAdapter_execute_action -.->|"__init__"| t_nAudioConnectorAdapterAudioConnectorAdapter___init__["AudioConnectorAdapter.__init__ @Connector/adapters/audio_connector_adapter.py"]
  nConnectorDeviceAdapter_execute_action -.->|"AudioConnectorAdapter"| t_nAudioConnectorAdapterAudioConnectorAdapter["AudioConnectorAdapter @Connector/adapters/audio_connector_adapter.py"]
  nConnectorDeviceAdapter_execute_action -.->|"speak"| t_nAudioConnectorAdapterAudioConnectorAdapter_speak["AudioConnectorAdapter.speak @Connector/adapters/audio_connector_adapter.py"]
  nConnectorDeviceAdapter_execute_action -.->|"speak_text"| t_nAudioConnectorAdapterAudioConnectorAdapter_speak_text["AudioConnectorAdapter.speak_text @Connector/adapters/audio_connector_adapter.py"]
  nConnectorDeviceAdapter_execute_action -.->|"get_active_remote_motor_device_id"| t_nget_active_remote_motor_device_idget_active_remote_motor_dev["get_active_remote_motor_device_id @Runtime/network/ws_server.py"]
  nConnectorDeviceAdapter_execute_action -.->|"dispatch_remote_command"| t_ndispatch_remote_commanddispatch_remote_command["dispatch_remote_command @Runtime/network/ws_server.py"]
  nConnectorDeviceAdapter_execute_action -.->|"__init__"| t_nActuatorManagerActuatorManager___init__["ActuatorManager.__init__ @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nConnectorDeviceAdapter_execute_action -.->|"ActuatorManager"| t_nActuatorManagerActuatorManager["ActuatorManager @Connector/actuators/actuator_manager.py"]
  nConnectorDeviceAdapter_execute_action -.->|"register_actuator"| t_nActuatorManagerActuatorManager_register_actuator["ActuatorManager.register_actuator @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nConnectorDeviceAdapter_execute_action -.->|"__init__"| t_nMouseActuatorMouseActuator___init__["MouseActuator.__init__ @Runtime/organs/manipulator/actuators/mouse.py"]
  nConnectorDeviceAdapter_execute_action -.->|"MouseActuator"| t_nMouseActuatorMouseActuator["MouseActuator @Connector/actuators/mouse.py"]
  nConnectorDeviceAdapter_execute_action -.->|"__init__"| t_nKeyboardActuatorKeyboardActuator___init__["KeyboardActuator.__init__ @Runtime/organs/manipulator/actuators/keyboard.py"]
  nConnectorDeviceAdapter_execute_action -.->|"KeyboardActuator"| t_nKeyboardActuatorKeyboardActuator["KeyboardActuator @Connector/actuators/keyboard.py"]
  nConnectorDeviceAdapter_execute_action -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @models/manipulator_models.py"]
  nConnectorDeviceAdapter_execute_action -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @models/manipulator_models.py"]
  nConnectorDeviceAdapter_execute_action -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @models/manipulator_models.py"]
  i_nBrainBuilder_build_brainsystems_brain_builder_py_243____syst["BrainBuilder.build_brain"] --> nsystems_executive_connector_device_adapter_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_243____syst["BrainBuilder.build_brain"] --> nsystems_executive_connector_device_adapter_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_248____syst["BrainBuilder.build_brain"] --> nsystems_executive_connector_device_adapter_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_261____syst["BrainBuilder.build_brain"] --> nsystems_executive_connector_device_adapter_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nsystems_executive_connector_device_adapter_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nsystems_executive_connector_device_adapter_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nsystems_executive_connector_device_adapter_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nsystems_executive_connector_device_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorDeviceAdapter.execute_action` L139 -> `ObservedOutcome` [CALL/LIVE_WIRED]
1. `ConnectorDeviceAdapter.execute_action` L149 -> `AudioConnectorAdapter.__init__` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L149 -> `AudioConnectorAdapter` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L154 -> `ObservedOutcome` [CALL/LIVE_WIRED]
1. `ConnectorDeviceAdapter.execute_action` L162 -> `AudioConnectorAdapter.speak` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L169 -> `AudioConnectorAdapter.speak_text` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L178 -> `ObservedOutcome` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L190 -> `ObservedOutcome` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L200 -> `ObservedOutcome` [CALL/LIVE_WIRED]
1. `ConnectorDeviceAdapter.execute_action` L214 -> `get_active_remote_motor_device_id` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L218 -> `dispatch_remote_command` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L234 -> `ObservedOutcome` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L248 -> `ObservedOutcome` [CALL/CONDITIONAL]
1. `ConnectorDeviceAdapter.execute_action` L267 -> `ObservedOutcome` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 150, 188, 260, 289, 351)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ConnectorDeviceAdapter — Real Brain -> Connector Action Bridge.  WHY THIS FILE EXISTS:   BaseDeviceAdapter.execute_action() previously returned a fake   {"status": "executed"} regardless of action_com*.
- [INFERRED] Class-level contract: *Real device adapter that routes Brain decisions to OS-level actuators*.
- [INFERRED] The file is a systems module wired through 14 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 28 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at systems/executive/connector_device_adapter.py:351, 188, 260, 289, 150 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **GLOBAL_MUTABLE x1** at systems/executive/connector_device_adapter.py:70 — mutable module-level global shared across threads (Law 12 (single coherent World, no hidden mutable state))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x5 @ 351,188,260,289,150); GLOBAL_MUTABLE(x1 @ 70).
- Dead callables in this file: `ConnectorDeviceAdapter.execute_action` L119.
- 20 conditional wire(s) fire only under feature/config guards: AudioConnectorAdapter.__init__, AudioConnectorAdapter, AudioConnectorAdapter.speak, AudioConnectorAdapter.speak_text, ObservedOutcome.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/decision_engine.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/decision_engine.py:1-29` (verified length 29 lines, 1175 bytes).
- Classes: `DecisionEngine` L5-29 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL CandidateDecision` x1.

Evidence lines: `systems/executive/decision_engine.py:21 -> models/cycle_models.py:CandidateDecision`.

```mermaid
flowchart LR
  nDecisionEngine["DecisionEngine (L5-29)"]
  nDecisionEngine_generate_candidates -->|"CandidateDecision"| t_nCandidateDecisionCandidateDecision["CandidateDecision @models/cycle_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionEngine.generate_candidates` L21 -> `CandidateDecision` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *DecisionEngine evaluates situations and generates CandidateDecisions.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionEngine.generate_candidates` L9.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/device_adapters.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/device_adapters.py:1-140` (verified length 140 lines, 4751 bytes).
- Classes: `BaseDeviceAdapter` L11-110 (bases: IDeviceAdapter, 10 methods); `LaptopAdapter` L113-115 (bases: BaseDeviceAdapter, 1 methods); `PhoneAdapter` L118-120 (bases: BaseDeviceAdapter, 1 methods); `WatchAdapter` L123-125 (bases: BaseDeviceAdapter, 1 methods); `RobotAdapter` L128-140 (bases: BaseDeviceAdapter, 1 methods).
- Owned state: instance attributes `BaseDeviceAdapter._device_id` L13, `BaseDeviceAdapter._device_name` L14, `BaseDeviceAdapter._device_type` L15, `BaseDeviceAdapter._is_online` L16, `BaseDeviceAdapter._capabilities` L17, `RobotAdapter._capabilities` L131
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL BodyCapabilities` x2; `CALL SensorCapabilities` x1; `CALL SensorMetadata` x1; `CALL SensorTimeSync` x1; `CALL SensorReading` x1; `CALL ObservedOutcome` x1.

Evidence lines: `systems/executive/device_adapters.py:17 -> models/cycle_models.py:BodyCapabilities`, `systems/executive/device_adapters.py:55 -> models/cycle_models.py:SensorCapabilities`, `systems/executive/device_adapters.py:73 -> models/cycle_models.py:SensorMetadata`, `systems/executive/device_adapters.py:83 -> models/cycle_models.py:SensorTimeSync`, `systems/executive/device_adapters.py:90 -> models/cycle_models.py:SensorReading`, `systems/executive/device_adapters.py:101 -> models/cycle_models.py:ObservedOutcome`, `systems/executive/device_adapters.py:131 -> models/cycle_models.py:BodyCapabilities`.

```mermaid
flowchart LR
  nBaseDeviceAdapter["BaseDeviceAdapter (L11-110)"]
  nLaptopAdapter["LaptopAdapter (L113-115)"]
  nPhoneAdapter["PhoneAdapter (L118-120)"]
  nWatchAdapter["WatchAdapter (L123-125)"]
  nRobotAdapter["RobotAdapter (L128-140)"]
  nBaseDeviceAdapter___init__ -->|"BodyCapabilities"| t_nBodyCapabilitiesBodyCapabilities["BodyCapabilities @models/cycle_models.py"]
  nBaseDeviceAdapter_capture_sensor_reading -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
  nBaseDeviceAdapter_capture_sensor_reading -->|"SensorMetadata"| t_nSensorMetadataSensorMetadata["SensorMetadata @models/cycle_models.py"]
  nBaseDeviceAdapter_capture_sensor_reading -->|"SensorTimeSync"| t_nSensorTimeSyncSensorTimeSync["SensorTimeSync @models/cycle_models.py"]
  nBaseDeviceAdapter_capture_sensor_reading -->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  nBaseDeviceAdapter_execute_action -->|"ObservedOutcome"| t_nObservedOutcomeObservedOutcome["ObservedOutcome @models/cycle_models.py"]
  nRobotAdapter___init__ -->|"BodyCapabilities"| t_nBodyCapabilitiesBodyCapabilities["BodyCapabilities @models/cycle_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BaseDeviceAdapter.__init__` L17 -> `BodyCapabilities` [CALL/LIVE_WIRED]
1. `BaseDeviceAdapter.capture_sensor_reading` L55 -> `SensorCapabilities` [CALL/LIVE_WIRED]
1. `BaseDeviceAdapter.capture_sensor_reading` L73 -> `SensorMetadata` [CALL/LIVE_WIRED]
1. `BaseDeviceAdapter.capture_sensor_reading` L83 -> `SensorTimeSync` [CALL/LIVE_WIRED]
1. `BaseDeviceAdapter.capture_sensor_reading` L90 -> `SensorReading` [CALL/LIVE_WIRED]
1. `BaseDeviceAdapter.execute_action` L101 -> `ObservedOutcome` [CALL/LIVE_WIRED]
1. `RobotAdapter.__init__` L131 -> `BodyCapabilities` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 9 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 7 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `BaseDeviceAdapter.device_id` L29, `BaseDeviceAdapter.device_name` L33, `BaseDeviceAdapter.device_type` L37, `BaseDeviceAdapter.capabilities` L41, `BaseDeviceAdapter.is_online` L45, `BaseDeviceAdapter.simulate_disconnection` L48, `BaseDeviceAdapter.simulate_reconnection` L51, `BaseDeviceAdapter.capture_sensor_reading` L54, `BaseDeviceAdapter.execute_action` L97.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 9 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/diagnostics.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/diagnostics.py:1-157` (verified length 157 lines, 6860 bytes).
- Classes: `BrainDiagnostics` L4-44 (bases: object, 2 methods); `AGIMetricsDashboard` L47-157 (bases: object, 12 methods).
- Owned state: instance attributes `BrainDiagnostics._lock` L9, `AGIMetricsDashboard._lock` L62, `AGIMetricsDashboard._episodes_learned` L63, `AGIMetricsDashboard._skills_compiled` L64, `AGIMetricsDashboard._total_predictions` L65, `AGIMetricsDashboard._accurate_predictions` L66, `AGIMetricsDashboard._total_planning_ms` L67, `AGIMetricsDashboard._total_planning_count` L68, `AGIMetricsDashboard._subcortical_retries` L69, `AGIMetricsDashboard._subcortical_successes` L70, `AGIMetricsDashboard._tier1_bypasses` L71, `AGIMetricsDashboard._tier4_llm_calls` L72 (+4 more)
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x4 (e.g. `BrainDiagnostics.__init__`); `systems/executive/diagnostics.py` x1 (e.g. `AGIMetricsDashboard.get_dashboard_summary`).

Outgoing callees/channels: `CALL AGIMetricsDashboard.get_dashboard_summary` x1.

Evidence lines: `systems/executive/diagnostics.py:147 -> systems/executive/diagnostics.py:AGIMetricsDashboard.get_dashboard_summary`.

```mermaid
flowchart LR
  nBrainDiagnostics["BrainDiagnostics (L4-44)"]
  nAGIMetricsDashboard["AGIMetricsDashboard (L47-157)"]
  nAGIMetricsDashboard_print_dashboard -->|"get_dashboard_summary"| t_nAGIMetricsDashboardAGIMetricsDashboard_get_dashboard_summary["AGIMetricsDashboard.get_dashboard_summary @systems/executive/diagnostics.py"]
  i_nAGIMetricsDashboard_print_dashboardsystems_executive_diagnos["AGIMetricsDashboard.print_dashboard"] --> nsystems_executive_diagnostics_py
  i_nExecutive___init__systems_executive_executive_py_341____syst["Executive.__init__"] --> nsystems_executive_diagnostics_py
  i_nExecutive___init__systems_executive_executive_py_341____syst["Executive.__init__"] --> nsystems_executive_diagnostics_py
  i_nExecutive___init__systems_executive_executive_py_351____syst["Executive.__init__"] --> nsystems_executive_diagnostics_py
  i_nExecutive___init__systems_executive_executive_py_351____syst["Executive.__init__"] --> nsystems_executive_diagnostics_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AGIMetricsDashboard.print_dashboard` L147 -> `AGIMetricsDashboard.get_dashboard_summary` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Compiles global telemetry, health, and status metrics of the integrated Brain runtime.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x5 @ 148,149,150,153,154).
- Dead callables in this file: `BrainDiagnostics.compile_diagnostics` L11, `AGIMetricsDashboard.record_episode` L78, `AGIMetricsDashboard.record_skill_compiled` L82, `AGIMetricsDashboard.record_prediction` L86, `AGIMetricsDashboard.record_planning_latency` L92, `AGIMetricsDashboard.record_subcortical_retry` L97, `AGIMetricsDashboard.record_execution_tier` L103, `AGIMetricsDashboard.record_habit_activation` L110, `AGIMetricsDashboard.record_reflection_improvement` L114, `AGIMetricsDashboard.record_novel_concept` L118.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 11 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/discovery.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/discovery.py:1-136` (verified length 136 lines, 6759 bytes).
- Classes: `ServiceDiscovery` L7-135 (bases: object, 9 methods).
- Owned state: instance attributes `ServiceDiscovery._lock` L13, `ServiceDiscovery._services` L14, `ServiceDiscovery._enabled_status` L15, `ServiceDiscovery._health_status` L16, `ServiceDiscovery._degraded_counts` L17
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x3 (e.g. `ServiceDiscovery.__init__`).

```mermaid
flowchart LR
  nServiceDiscovery["ServiceDiscovery (L7-135)"]
  i_nExecutive___init__systems_executive_executive_py_336____syst["Executive.__init__"] --> nsystems_executive_discovery_py
  i_nExecutive___init__systems_executive_executive_py_336____syst["Executive.__init__"] --> nsystems_executive_discovery_py
  i_nExecutive_register_subsystemsystems_executive_executive_py_9["Executive.register_subsystem"] --> nsystems_executive_discovery_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 6 handler(s) degrade silently (lines 43, 49, 55, 114, 120, 126)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinates register, lookup, status tracking, and runtime enabling/disabling of internal subsystems and peripheral adapters.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 6 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at systems/executive/discovery.py:43, 49, 55, 114, 120, 126 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 43,49,55,114,120,126).
- Dead callables in this file: `ServiceDiscovery.get_degraded_count` L19, `ServiceDiscovery.unregister` L65, `ServiceDiscovery.discover` L72, `ServiceDiscovery.enable` L79, `ServiceDiscovery.disable` L85, `ServiceDiscovery.list_services` L91, `ServiceDiscovery.get_health` L96.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/environment_simulator.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/environment_simulator.py:1-114` (verified length 114 lines, 4652 bytes).
- Classes: `EnvironmentSnapshot` L7-20 (bases: object, 0 methods); `EnvironmentSimulator` L23-114 (bases: object, 4 methods).
- Owned state: instance attributes `EnvironmentSimulator.simulation_mode` L30, `EnvironmentSimulator._current_snapshot` L32
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/cognitive_orchestrator.py` x5 (e.g. `EnvironmentSimulator.__init__`).

```mermaid
flowchart LR
  nEnvironmentSnapshot["EnvironmentSnapshot (L7-20)"]
  nEnvironmentSimulator["EnvironmentSimulator (L23-114)"]
  i_nCognitiveOrchestrator___init__systems_executive_cognitive_or["CognitiveOrchestrator.__init__"] --> nsystems_executive_environment_simulator_py
  i_nCognitiveOrchestrator___init__systems_executive_cognitive_or["CognitiveOrchestrator.__init__"] --> nsystems_executive_environment_simulator_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_environment_simulator_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_environment_simulator_py
  i_nCognitiveOrchestrator_replay_cyclesystems_executive_cognitiv["CognitiveOrchestrator.replay_cycle"] --> nsystems_executive_environment_simulator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *An immutable state representation of the virtual environment. Supports timeline replay and regression debugging.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/executive/event_bus.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/event_bus.py:1-153` (verified length 153 lines, 6011 bytes).
- Classes: `EventPriority` L9-14 (bases: object, 0 methods); `EventBus` L17-149 (bases: object, 9 methods).
- Owned state: instance attributes `EventBus._subscriptions` L24, `EventBus._lock` L25, `EventBus._queue` L26, `EventBus._counter` L27, `EventBus._running` L28, `EventBus.backpressure_limit` L29, `EventBus._dropped_count` L30, `EventBus._worker_thread` L31
- Concurrency evidence: SLEEP
- In-edges: 12, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x11 (e.g. `EventBus.__init__`); `systems/executive/event_bus.py` x1 (e.g. `EventBus.clear`).

Outgoing callees/channels: `THREAD_START Thread.start` x1; `QUEUE_GET Queue.get_nowait` x1; `QUEUE_PUT Queue.put_nowait` x1; `QUEUE_PUT Queue.put` x1; `QUEUE_GET Queue.get` x1; `CALL EventBus.clear` x1.

Evidence lines: `systems/executive/event_bus.py:32 -> external:Thread.start`, `systems/executive/event_bus.py:92 -> external:Queue.get_nowait`, `systems/executive/event_bus.py:103 -> external:Queue.put_nowait`, `systems/executive/event_bus.py:112 -> external:Queue.put`, `systems/executive/event_bus.py:118 -> external:Queue.get`, `systems/executive/event_bus.py:149 -> systems/executive/event_bus.py:EventBus.clear`.

```mermaid
flowchart LR
  nEventPriority["EventPriority (L9-14)"]
  nEventBus["EventBus (L17-149)"]
  nEventBus___init__ -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nEventBus_publish -.->|"QUEUE_GET"| t_nQueueQueue_get_nowait[["Queue.get_nowait"]]
  nEventBus_publish -->|"QUEUE_PUT"| t_nQueueQueue_put_nowait[["Queue.put_nowait"]]
  nEventBus_publish -->|"QUEUE_PUT"| t_nQueueQueue_put[["Queue.put"]]
  nEventBus__process_queue -.->|"QUEUE_GET"| t_nQueueQueue_get[["Queue.get"]]
  nEventBus_shutdown -->|"clear"| t_nEventBusEventBus_clear["EventBus.clear @systems/executive/event_bus.py"]
  i_nEventBus_shutdownsystems_executive_event_bus_py_149____syste["EventBus.shutdown"] --> nsystems_executive_event_bus_py
  i_nExecutive___init__systems_executive_executive_py_296____syst["Executive.__init__"] --> nsystems_executive_event_bus_py
  i_nExecutive___init__systems_executive_executive_py_296____syst["Executive.__init__"] --> nsystems_executive_event_bus_py
  i_nExecutive___init__systems_executive_executive_py_352____syst["Executive.__init__"] --> nsystems_executive_event_bus_py
  i_nExecutive__handle_subsystem_failuresystems_executive_executi["Executive._handle_subsystem_failure"] --> nsystems_executive_event_bus_py
  i_nExecutive__handle_subsystem_failuresystems_executive_executi["Executive._handle_subsystem_failure"] --> nsystems_executive_event_bus_py
  i_nExecutive__handle_subsystem_recoverysystems_executive_execut["Executive._handle_subsystem_recovery"] --> nsystems_executive_event_bus_py
  i_nExecutive_execute_replaysystems_executive_executive_py_4316_["Executive.execute_replay"] --> nsystems_executive_event_bus_py
  i_nExecutive_execute_replaysystems_executive_executive_py_4321_["Executive.execute_replay"] --> nsystems_executive_event_bus_py
  i_nExecutive_get_healthsystems_executive_executive_py_4373____s["Executive.get_health"] --> nsystems_executive_event_bus_py
  i_nExecutive_get_healthsystems_executive_executive_py_4377____s["Executive.get_health"] --> nsystems_executive_event_bus_py
  i_nExecutive_shutdownsystems_executive_executive_py_6558____sys["Executive.shutdown"] --> nsystems_executive_event_bus_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EventBus.__init__` L32 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `EventBus.publish` L92 -> `Queue.get_nowait` [QUEUE_GET/CONDITIONAL]
1. `EventBus.publish` L103 -> `Queue.put_nowait` [QUEUE_PUT/LIVE_WIRED]
1. `EventBus.publish` L112 -> `Queue.put` [QUEUE_PUT/LIVE_WIRED]
1. `EventBus._process_queue` L118 -> `Queue.get` [QUEUE_GET/CONDITIONAL]
1. `EventBus.shutdown` L149 -> `EventBus.clear` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 58, 119, 131, 147)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Asynchronous Integration Event Bus. Distributes system-wide announcements asynchronously to registered subscribers.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 6 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x2** at systems/executive/event_bus.py:58, 119 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x2** at systems/executive/event_bus.py:131, 147 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SLEEP x1** at systems/executive/event_bus.py:76 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x2 @ 58,119); BROAD_EXCEPT(x2 @ 131,147); SLEEP(x1 @ 76).
- Dead callables in this file: `EventBus.dropped_count` L35, `EventBus.get_dropped_count` L39, `EventBus.subscribe` L43, `EventBus.unsubscribe` L52, `EventBus._process_queue` L114.
- 2 conditional wire(s) fire only under feature/config guards: Queue.get_nowait, Queue.get.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `systems/executive/executive.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/executive.py:1-6588` (verified length 6588 lines, 334070 bytes).
- Classes: `CognitiveTrigger` L118-126 (bases: object, 2 methods); `UnifiedCognitiveTriggerBus` L129-158 (bases: object, 4 methods); `HomeostasisEngine` L161-219 (bases: object, 5 methods); `HomeostaticCognitiveClock` L222-242 (bases: object, 2 methods); `Executive` L245-6588 (bases: IExecutive, 93 methods).
- Module functions: `accepts_cycle_context()` L91.
- Owned state: instance attributes `CognitiveTrigger.trigger_type` L120, `CognitiveTrigger.payload` L121, `CognitiveTrigger.priority` L122, `CognitiveTrigger.timestamp` L123, `UnifiedCognitiveTriggerBus._queue` L136, `UnifiedCognitiveTriggerBus._bus_lock` L137, `UnifiedCognitiveTriggerBus._cond` L138, `HomeostasisEngine.fatigue` L167, `HomeostasisEngine.focus` L168, `HomeostasisEngine.stress` L169, `HomeostasisEngine.cognitive_load` L170, `HomeostasisEngine.prediction_error` L171 (+127 more); SQLite handles ['cbr_db = getattr(cbr_eng, "_db_path", None) or "systems/goal/data/cbr_cases.db"']
- Concurrency evidence: SLEEP
- In-edges: 243, out-edges: 519.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x234 (e.g. `CognitiveTrigger.__init__`); `systems/brain_builder.py` x3 (e.g. `Executive.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x3 (e.g. `Executive.__init__`); `systems/language/registry.py` x3 (e.g. `Executive._hydrate_language_from_ltm`).

Outgoing callees/channels: `CALL Executive._transition_to` x30; `CALL Executive._call_subsystem` x27; `CALL ConfigurationManager.get` x22; `CALL Executive._execute_with_timeout` x22; `CALL Executive.register_subsystem` x18; `CALL Executive._build_stage_trace` x16; `CALL MeaningRepresentation` x15; `EVENT_BUS_PUBLISH EventBus.publish` x11; `CALL Mind.transition_to` x10; `CALL LifecycleHooks.trigger` x7; `CALL EventBus.publish` x7; `CALL UserMessage` x7.

Evidence lines: `systems/executive/executive.py:141 -> systems/executive/executive.py:CognitiveTrigger.__init__`, `systems/executive/executive.py:143 -> external:Queue.put`, `systems/executive/executive.py:151 -> external:Queue.get`, `systems/executive/executive.py:231 -> systems/executive/executive.py:HomeostasisEngine.get_state_snapshot`, `systems/executive/executive.py:289 -> models/telemetry_models.py:ExecutiveTelemetry`, `systems/executive/executive.py:292 -> systems/executive/scheduler.py:StarvationPreventionScheduler.__init__`, `systems/executive/executive.py:292 -> systems/executive/scheduler.py:StarvationPreventionScheduler`, `systems/executive/executive.py:293 -> systems/executive/arbitrator.py:Arbitrator.__init__`.

Event publications: `SubsystemFailed` L1321, `SubsystemDegraded` L1333, `SubsystemRecovered` L1344, `current_decision` L1998, `homeostasis_snapshot` L2218, `current_observation` L2255, `ReplayStarted` L4316, `ReplayStepExecuted` L4321, `SubsystemDegraded` L4373, `SubsystemDegraded` L4377, `chat` L4964.

```mermaid
flowchart LR
  nCognitiveTrigger["CognitiveTrigger (L118-126)"]
  nUnifiedCognitiveTriggerBus["UnifiedCognitiveTriggerBus (L129-158)"]
  nHomeostasisEngine["HomeostasisEngine (L161-219)"]
  nHomeostaticCognitiveClock["HomeostaticCognitiveClock (L222-242)"]
  nExecutive["Executive (L245-6588)"]
  naccepts_cycle_context(["accepts_cycle_context() L91"])
  nUnifiedCognitiveTriggerBus_push_trigger -->|"__init__"| t_nCognitiveTriggerCognitiveTrigger___init__["CognitiveTrigger.__init__ @systems/executive/executive.py"]
  nUnifiedCognitiveTriggerBus_push_trigger -->|"QUEUE_PUT"| t_nQueueQueue_put[["Queue.put"]]
  nUnifiedCognitiveTriggerBus_pop_trigger -->|"QUEUE_GET"| t_nQueueQueue_get[["Queue.get"]]
  nHomeostaticCognitiveClock_compute_interval_sec -->|"get_state_snapshot"| t_nHomeostasisEngineHomeostasisEngine_get_state_snapshot["HomeostasisEngine.get_state_snapshot @systems/executive/executive.py"]
  nExecutive___init__ -->|"ExecutiveTelemetry"| t_nExecutiveTelemetryExecutiveTelemetry["ExecutiveTelemetry @models/telemetry_models.py"]
  nExecutive___init__ -->|"__init__"| t_nStarvationPreventionSchedulerStarvationPreventionScheduler__["StarvationPreventionScheduler.__init__ @systems/executive/scheduler.py"]
  nExecutive___init__ -->|"StarvationPreventionScheduler"| t_nStarvationPreventionSchedulerStarvationPreventionScheduler["StarvationPreventionScheduler @systems/executive/scheduler.py"]
  nExecutive___init__ -->|"__init__"| t_nArbitratorArbitrator___init__["Arbitrator.__init__ @systems/executive/arbitrator.py"]
  nExecutive___init__ -->|"Arbitrator"| t_nArbitratorArbitrator["Arbitrator @systems/executive/arbitrator.py"]
  nExecutive___init__ -->|"Validator"| t_nValidatorValidator["Validator @systems/executive/validator.py"]
  nExecutive___init__ -->|"__init__"| t_nEventBusEventBus___init__["EventBus.__init__ @systems/executive/event_bus.py"]
  nExecutive___init__ -->|"EventBus"| t_nEventBusEventBus["EventBus @systems/executive/event_bus.py"]
  nExecutive___init__ -->|"__init__"| t_nBrainManifestBrainManifest___init__["BrainManifest.__init__ @systems/executive/manifest.py"]
  nExecutive___init__ -->|"BrainManifest"| t_nBrainManifestBrainManifest["BrainManifest @systems/executive/manifest.py"]
  nExecutive___init__ -->|"__init__"| t_nGlobalClockGlobalClock___init__["GlobalClock.__init__ @systems/executive/clock.py"]
  nExecutive___init__ -->|"GlobalClock"| t_nGlobalClockGlobalClock["GlobalClock @systems/executive/clock.py"]
  nExecutive___init__ -->|"__init__"| t_nConfigurationManagerConfigurationManager___init__["ConfigurationManager.__init__ @systems/executive/config.py"]
  nExecutive___init__ -->|"ConfigurationManager"| t_nConfigurationManagerConfigurationManager["ConfigurationManager @systems/executive/config.py"]
  nExecutive___init__ -->|"__init__"| t_nDependencyResolverDependencyResolver___init__["DependencyResolver.__init__ @systems/executive/resolver.py"]
  nExecutive___init__ -->|"DependencyResolver"| t_nDependencyResolverDependencyResolver["DependencyResolver @systems/executive/resolver.py"]
  nExecutive___init__ -->|"__init__"| t_nCapabilityRegistryCapabilityRegistry___init__["CapabilityRegistry.__init__ @Runtime/core/registry/capability_registry.py"]
  nExecutive___init__ -->|"CapabilityRegistry"| t_nCapabilityRegistryCapabilityRegistry["CapabilityRegistry @systems/executive/capability.py"]
  nExecutive___init__ -->|"__init__"| t_nServiceDiscoveryServiceDiscovery___init__["ServiceDiscovery.__init__ @systems/executive/discovery.py"]
  nExecutive___init__ -->|"ServiceDiscovery"| t_nServiceDiscoveryServiceDiscovery["ServiceDiscovery @systems/executive/discovery.py"]
  nExecutive___init__ -->|"__init__"| t_nCompatibilityEngineCompatibilityEngine___init__["CompatibilityEngine.__init__ @systems/executive/compatibility.py"]
  nExecutive___init__ -->|"CompatibilityEngine"| t_nCompatibilityEngineCompatibilityEngine["CompatibilityEngine @systems/executive/compatibility.py"]
  nExecutive___init__ -->|"__init__"| t_nGlobalResourceManagerGlobalResourceManager___init__["GlobalResourceManager.__init__ @systems/executive/resource_manager.py"]
  nExecutive___init__ -->|"GlobalResourceManager"| t_nGlobalResourceManagerGlobalResourceManager["GlobalResourceManager @systems/executive/resource_manager.py"]
  nExecutive___init__ -->|"__init__"| t_nFeatureFlagsFeatureFlags___init__["FeatureFlags.__init__ @systems/executive/feature_flags.py"]
  nExecutive___init__ -->|"FeatureFlags"| t_nFeatureFlagsFeatureFlags["FeatureFlags @systems/executive/feature_flags.py"]
  nExecutive___init__ -->|"__init__"| t_nLifecycleHooksLifecycleHooks___init__["LifecycleHooks.__init__ @systems/executive/hooks.py"]
  nExecutive___init__ -->|"LifecycleHooks"| t_nLifecycleHooksLifecycleHooks["LifecycleHooks @systems/executive/hooks.py"]
  nExecutive___init__ -->|"__init__"| t_nBrainDiagnosticsBrainDiagnostics___init__["BrainDiagnostics.__init__ @systems/executive/diagnostics.py"]
  nExecutive___init__ -->|"BrainDiagnostics"| t_nBrainDiagnosticsBrainDiagnostics["BrainDiagnostics @systems/executive/diagnostics.py"]
  nExecutive___init__ -->|"__init__"| t_nBrainSnapshotBrainSnapshot___init__["BrainSnapshot.__init__ @systems/executive/snapshot.py"]
  nExecutive___init__ -->|"BrainSnapshot"| t_nBrainSnapshotBrainSnapshot["BrainSnapshot @systems/executive/snapshot.py"]
  nExecutive___init__ -->|"__init__"| t_nCognitiveBlackboardCognitiveBlackboard___init__["CognitiveBlackboard.__init__ @systems/executive/snapshot.py"]
  nExecutive___init__ -->|"CognitiveBlackboard"| t_nCognitiveBlackboardCognitiveBlackboard["CognitiveBlackboard @systems/executive/snapshot.py"]
  nExecutive___init__ -->|"__init__"| t_nAGIMetricsDashboardAGIMetricsDashboard___init__["AGIMetricsDashboard.__init__ @systems/executive/diagnostics.py"]
  nExecutive___init__ -->|"AGIMetricsDashboard"| t_nAGIMetricsDashboardAGIMetricsDashboard["AGIMetricsDashboard @systems/executive/diagnostics.py"]
  nExecutive___init__ -->|"ExecutiveEventBus"| t_nExecutiveEventBusExecutiveEventBus["ExecutiveEventBus @systems/executive/event_bus.py"]
  nExecutive___init__ -->|"__init__"| t_nMaintenancePolicyManagerMaintenancePolicyManager___init__["MaintenancePolicyManager.__init__ @systems/maintenance/policy.py"]
  nExecutive___init__ -->|"__init__"| t_nForgettingEngineForgettingEngine___init__["ForgettingEngine.__init__ @systems/maintenance/forgetting.py"]
  nExecutive___init__ -->|"__init__"| t_nReflectionEngineReflectionEngine___init__["ReflectionEngine.__init__ @systems/maintenance/reflection.py"]
  nExecutive___init__ -->|"__init__"| t_nDreamEngineDreamEngine___init__["DreamEngine.__init__ @systems/maintenance/dream_engine.py"]
  nExecutive___init__ -->|"__init__"| t_nKnowledgeCompressionPipelineKnowledgeCompressionPipeline___i["KnowledgeCompressionPipeline.__init__ @systems/maintenance/compression.py"]
  nExecutive___init__ -->|"__init__"| t_nCuriosityEngineCuriosityEngine___init__["CuriosityEngine.__init__ @systems/maintenance/curiosity.py"]
  nExecutive___init__ -->|"__init__"| t_nMorningPlannerMorningPlanner___init__["MorningPlanner.__init__ @systems/maintenance/morning_planner.py"]
  nExecutive___init__ -->|"__init__"| t_nHomeostasisEngineHomeostasisEngine___init__["HomeostasisEngine.__init__ @systems/executive/executive.py"]
  nExecutive___init__ -->|"__init__"| t_nHomeostaticCognitiveClockHomeostaticCognitiveClock___init__["HomeostaticCognitiveClock.__init__ @systems/executive/executive.py"]
  nExecutive___init__ -->|"__init__"| t_nUnifiedCognitiveTriggerBusUnifiedCognitiveTriggerBus___init_["UnifiedCognitiveTriggerBus.__init__ @systems/executive/executive.py"]
  nExecutive___init__ -.->|"__init__"| t_nMetacognitionPolicyAdapterMetacognitionPolicyAdapter___init_["MetacognitionPolicyAdapter.__init__ @systems/metacognition/policy_adapter.py"]
  nExecutive___init__ -.->|"MetacognitionPolicyAdapter"| t_nMetacognitionPolicyAdapterMetacognitionPolicyAdapter["MetacognitionPolicyAdapter @systems/metacognition/policy_adapter.py"]
  nExecutive___init__ -->|"__init__"| t_nLifecycleManagerLifecycleManager___init__["LifecycleManager.__init__ @systems/executive/lifecycle_manager.py"]
  nExecutive___init__ -->|"LifecycleManager"| t_nLifecycleManagerLifecycleManager["LifecycleManager @systems/executive/lifecycle_manager.py"]
  nExecutive___init__ -->|"register_subsystem"| t_nExecutiveExecutive_register_subsystem["Executive.register_subsystem @systems/executive/executive.py"]
  nExecutive___init__ -.->|"__init__"| t_nCausalReasoningEngineCausalReasoningEngine___init__["CausalReasoningEngine.__init__ @systems/causal_reasoning/engine.py"]
  nExecutive___init__ -.->|"__init__"| t_nMetacognitionEngineMetacognitionEngine___init__["MetacognitionEngine.__init__ @systems/metacognition/engine.py"]
  nExecutive___init__ -.->|"initialize"| t_nMetacognitionEngineMetacognitionEngine_initialize["MetacognitionEngine.initialize @systems/metacognition/engine.py"]
  nExecutive___init__ -.->|"__init__"| t_nEmotionSystemEmotionSystem___init__["EmotionSystem.__init__ @systems/emotion/system.py"]
  nExecutive___init__ -.->|"initialize"| t_nEmotionSystemEmotionSystem_initialize["EmotionSystem.initialize @systems/emotion/system.py"]
  i_nBrainBuilder_build_brainsystems_brain_builder_py_213____syst["BrainBuilder.build_brain"] --> nsystems_executive_executive_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_213____syst["BrainBuilder.build_brain"] --> nsystems_executive_executive_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_266____syst["BrainBuilder.build_brain"] --> nsystems_executive_executive_py
  i_nUnifiedCognitiveTriggerBus_push_triggersystems_executive_exe["UnifiedCognitiveTriggerBus.push_trigger"] --> nsystems_executive_executive_py
  i_nHomeostaticCognitiveClock_compute_interval_secsystems_execut["HomeostaticCognitiveClock.compute_interval_sec"] --> nsystems_executive_executive_py
  i_nExecutive___init__systems_executive_executive_py_405____syst["Executive.__init__"] --> nsystems_executive_executive_py
  i_nExecutive___init__systems_executive_executive_py_406____syst["Executive.__init__"] --> nsystems_executive_executive_py
  i_nExecutive___init__systems_executive_executive_py_407____syst["Executive.__init__"] --> nsystems_executive_executive_py
  i_nExecutive___init__systems_executive_executive_py_468____syst["Executive.__init__"] --> nsystems_executive_executive_py
  i_nExecutive___init__systems_executive_executive_py_469____syst["Executive.__init__"] --> nsystems_executive_executive_py
  i_nExecutive___init__systems_executive_executive_py_470____syst["Executive.__init__"] --> nsystems_executive_executive_py
  i_nExecutive___init__systems_executive_executive_py_471____syst["Executive.__init__"] --> nsystems_executive_executive_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `UnifiedCognitiveTriggerBus.push_trigger` L141 -> `CognitiveTrigger.__init__` [CALL/LIVE_WIRED]
1. `UnifiedCognitiveTriggerBus.push_trigger` L143 -> `Queue.put` [QUEUE_PUT/LIVE_WIRED]
1. `UnifiedCognitiveTriggerBus.pop_trigger` L151 -> `Queue.get` [QUEUE_GET/LIVE_WIRED]
1. `HomeostaticCognitiveClock.compute_interval_sec` L231 -> `HomeostasisEngine.get_state_snapshot` [CALL/LIVE_WIRED]
1. `Executive.__init__` L289 -> `ExecutiveTelemetry` [CALL/LIVE_WIRED]
1. `Executive.__init__` L292 -> `StarvationPreventionScheduler.__init__` [CALL/LIVE_WIRED]
1. `Executive.__init__` L292 -> `StarvationPreventionScheduler` [CALL/LIVE_WIRED]
1. `Executive.__init__` L293 -> `Arbitrator.__init__` [CALL/LIVE_WIRED]
1. `Executive.__init__` L293 -> `Arbitrator` [CALL/LIVE_WIRED]
1. `Executive.__init__` L295 -> `Validator` [CALL/LIVE_WIRED]
1. `Executive.__init__` L296 -> `EventBus.__init__` [CALL/LIVE_WIRED]
1. `Executive.__init__` L296 -> `EventBus` [CALL/LIVE_WIRED]
1. `Executive.__init__` L329 -> `BrainManifest.__init__` [CALL/LIVE_WIRED]
1. `Executive.__init__` L329 -> `BrainManifest` [CALL/LIVE_WIRED]

Error path: 264 handler(s) degrade silently (lines 381, 417, 489, 499, 509, 518, 603, 612, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe priority queue accepting cognitive triggers from 7 sources. Notifies background autonomous loop when events arrive.*.
- [INFERRED] The file is a systems module wired through 133 in-scope import(s).
- [INFERRED] Its 264 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 519 verified out-edge(s) and 243 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x171** at systems/executive/executive.py:381, 417, 518, 489, 499, 509 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x90** at systems/executive/executive.py:603, 626, 636, 612, 685, 723 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **DEFAULT_ZERO x16** at systems/executive/executive.py:1174, 2104, 2223, 2932, 2933, 2934 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SLEEP x4** at systems/executive/executive.py:1894, 2096, 4066, 4082 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **SWALLOWED_RETURN_DEFAULT x3** at systems/executive/executive.py:3296, 5058, 5337 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x171 @ 381,417,518,489,499,509,603,626,636,612,685,709,723,816,831,853,859,934,1143,966); SILENT_EXCEPT_PASS(x90 @ 603,626,636,612,685,723,816,831,853,859,1407,1415,1436,1582,1587,1593,1628,1829,); DEFAULT_ZERO(x16 @ 1174,2104,2223,2932,2933,2934,4559,4560,4561,4999,5363,5545,5966,6051,6241,6243); SLEEP(x4 @ 1894,2096,4066,4082); SWALLOWED_RETURN_DEFAULT(x3 @ 3296,5058,5337); PRINT_DEBUG(x2 @ 4074,4926); SQLITE_HANDLE(x1 @ 5999).
- Dead callables in this file: `UnifiedCognitiveTriggerBus.qsize` L156, `Executive.name` L556, `Executive.state` L560, `Executive.state` L566, `Executive.get_config` L754, `Executive.apply_override` L769, `Executive.switch_active_device` L799, `Executive.get_subsystem` L940, `Executive._watchdog_loop` L1444, `Executive.inject_interrupt` L1821.
- 319 conditional wire(s) fire only under feature/config guards: MetacognitionPolicyAdapter.__init__, MetacognitionPolicyAdapter, Executive.register_subsystem, Executive.register_subsystem, CausalReasoningEngine.__init__.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `systems/executive/feature_flags.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/feature_flags.py:1-28` (verified length 28 lines, 852 bytes).
- Classes: `FeatureFlags` L4-28 (bases: object, 3 methods).
- Owned state: instance attributes `FeatureFlags._lock` L9, `FeatureFlags._flags` L10
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x3 (e.g. `FeatureFlags.__init__`).

```mermaid
flowchart LR
  nFeatureFlags["FeatureFlags (L4-28)"]
  i_nExecutive___init__systems_executive_executive_py_339____syst["Executive.__init__"] --> nsystems_executive_feature_flags_py
  i_nExecutive___init__systems_executive_executive_py_339____syst["Executive.__init__"] --> nsystems_executive_feature_flags_py
  i_nExecutive__trigger_stability_escalationsystems_executive_exe["Executive._trigger_stability_escalation"] --> nsystems_executive_feature_flags_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe runtime activation registry for optional cognitive stages or subsystems.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `FeatureFlags.is_enabled` L25.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/hooks.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/hooks.py:1-64` (verified length 64 lines, 2363 bytes).
- Classes: `LifecycleHooks` L8-63 (bases: object, 5 methods).
- Owned state: instance attributes `LifecycleHooks._lock` L14, `LifecycleHooks._hooks` L15, `LifecycleHooks._faults` L24
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x9 (e.g. `LifecycleHooks.__init__`); `systems/executive/hooks.py` x1 (e.g. `LifecycleHooks._record_fault`).

Outgoing callees/channels: `CALL LifecycleHooks._record_fault` x1.

Evidence lines: `systems/executive/hooks.py:63 -> systems/executive/hooks.py:LifecycleHooks._record_fault`.

```mermaid
flowchart LR
  nLifecycleHooks["LifecycleHooks (L8-63)"]
  nLifecycleHooks_trigger -.->|"_record_fault"| t_nLifecycleHooksLifecycleHooks__record_fault["LifecycleHooks._record_fault @systems/executive/hooks.py"]
  i_nExecutive___init__systems_executive_executive_py_340____syst["Executive.__init__"] --> nsystems_executive_hooks_py
  i_nExecutive___init__systems_executive_executive_py_340____syst["Executive.__init__"] --> nsystems_executive_hooks_py
  i_nExecutive_initializesystems_executive_executive_py_954____sy["Executive.initialize"] --> nsystems_executive_hooks_py
  i_nExecutive_initializesystems_executive_executive_py_1148____s["Executive.initialize"] --> nsystems_executive_hooks_py
  i_nExecutive__perform_runtime_health_checksystems_executive_exe["Executive._perform_runtime_health_check"] --> nsystems_executive_hooks_py
  i_nExecutive__trigger_stability_escalationsystems_executive_exe["Executive._trigger_stability_escalation"] --> nsystems_executive_hooks_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2354["Executive._run_cycle_core"] --> nsystems_executive_hooks_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_3232["Executive._run_cycle_core"] --> nsystems_executive_hooks_py
  i_nExecutive_shutdownsystems_executive_executive_py_6494____sys["Executive.shutdown"] --> nsystems_executive_hooks_py
  i_nLifecycleHooks_triggersystems_executive_hooks_py_63____syste["LifecycleHooks.trigger"] --> nsystems_executive_hooks_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LifecycleHooks.trigger` L63 -> `LifecycleHooks._record_fault` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 60)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Observer-pattern lifecycle hooks manager for cycle tracing, logging,  and diagnostic intercept actions.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/executive/hooks.py:60 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 60).
- Dead callables in this file: `LifecycleHooks.get_faults` L40, `LifecycleHooks.register_hook` L45.
- 1 conditional wire(s) fire only under feature/config guards: LifecycleHooks._record_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/lifecycle_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/lifecycle_manager.py:1-53` (verified length 53 lines, 3411 bytes).
- Classes: `LifecycleManager` L9-53 (bases: object, 3 methods).
- Owned state: instance attributes `LifecycleManager.state` L15, `LifecycleManager.event_bus` L16, `LifecycleManager._history` L17
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x3 (e.g. `LifecycleManager.__init__`).

Outgoing callees/channels: `EVENT_BUS_PUBLISH EventBus.publish` x2; `CALL InvalidLifecycleTransitionError` x1.

Evidence lines: `systems/executive/lifecycle_manager.py:38 -> interfaces/system_interfaces.py:InvalidLifecycleTransitionError`, `systems/executive/lifecycle_manager.py:46 -> Connector/connector_event_bus.py:EventBus.publish`, `systems/executive/lifecycle_manager.py:48 -> Connector/connector_event_bus.py:EventBus.publish`.

Event publications: `BrainStateChanged` L46, `ExecutiveBootCompleted` L48.

```mermaid
flowchart LR
  nLifecycleManager["LifecycleManager (L9-53)"]
  nLifecycleManager_transition_to -->|"InvalidLifecycleTransitionError"| t_nInvalidLifecycleTransitionErrorInvalidLifecycleTransitionErr["InvalidLifecycleTransitionError @interfaces/system_interfaces.py"]
  nLifecycleManager_transition_to -->|"EVENT_BUS_PUBLISH"| t_nEventBusEventBus_publish[["EventBus.publish"]]
  i_nExecutive___init__systems_executive_executive_py_440____syst["Executive.__init__"] --> nsystems_executive_lifecycle_manager_py
  i_nExecutive___init__systems_executive_executive_py_440____syst["Executive.__init__"] --> nsystems_executive_lifecycle_manager_py
  i_nExecutive__transition_tosystems_executive_executive_py_574__["Executive._transition_to"] --> nsystems_executive_lifecycle_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LifecycleManager.transition_to` L38 -> `InvalidLifecycleTransitionError` [CALL/LIVE_WIRED]
1. `LifecycleManager.transition_to` L46 -> `EventBus.publish` [EVENT_BUS_PUBLISH/LIVE_WIRED]
1. `LifecycleManager.transition_to` L48 -> `EventBus.publish` [EVENT_BUS_PUBLISH/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 49)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *LifecycleManager manages the state machine transitions, boot validation, and shutdown coordination for the Brain/Executive.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/executive/lifecycle_manager.py:49 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 49).
- Dead callables in this file: `LifecycleManager.get_history` L52.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/lock_manager.py`

### Q1. WHAT IS IT?

Module docstring: *==========================================================================  UNIVERSE #1 BRAIN — THREAD LOCK STACK MANAGER & DEADLOCK GUARD =============================================================*

- Path: `systems/executive/lock_manager.py:1-116` (verified length 116 lines, 4178 bytes).
- Classes: `ArchitectureViolationError` L27-29 (bases: Exception, 0 methods); `LockHierarchyEnum` L32-41 (bases: object, 0 methods); `LockManager` L57-116 (bases: object, 5 methods).
- Owned state: module-level definitions only (3 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/lock_manager.py` x6 (e.g. `LockManager._get_holding_stack`).

Outgoing callees/channels: `CALL LockManager._get_holding_stack` x3; `CALL LockManager.verify_acquisition` x1; `CALL LockManager.push_lock` x1; `CALL LockManager.pop_lock` x1.

Evidence lines: `systems/executive/lock_manager.py:76 -> systems/executive/lock_manager.py:LockManager._get_holding_stack`, `systems/executive/lock_manager.py:92 -> systems/executive/lock_manager.py:LockManager._get_holding_stack`, `systems/executive/lock_manager.py:96 -> systems/executive/lock_manager.py:LockManager._get_holding_stack`, `systems/executive/lock_manager.py:109 -> systems/executive/lock_manager.py:LockManager.verify_acquisition`, `systems/executive/lock_manager.py:111 -> systems/executive/lock_manager.py:LockManager.push_lock`, `systems/executive/lock_manager.py:115 -> systems/executive/lock_manager.py:LockManager.pop_lock`.

```mermaid
flowchart LR
  nArchitectureViolationError["ArchitectureViolationError (L27-29)"]
  nLockHierarchyEnum["LockHierarchyEnum (L32-41)"]
  nLockManager["LockManager (L57-116)"]
  nLockManager_verify_acquisition -->|"_get_holding_stack"| t_nLockManagerLockManager__get_holding_stack["LockManager._get_holding_stack @systems/executive/lock_manager.py"]
  nLockManager_push_lock -->|"_get_holding_stack"| t_nLockManagerLockManager__get_holding_stack["LockManager._get_holding_stack @systems/executive/lock_manager.py"]
  nLockManager_pop_lock -->|"_get_holding_stack"| t_nLockManagerLockManager__get_holding_stack["LockManager._get_holding_stack @systems/executive/lock_manager.py"]
  nLockManager_acquire_scoped -->|"verify_acquisition"| t_nLockManagerLockManager_verify_acquisition["LockManager.verify_acquisition @systems/executive/lock_manager.py"]
  nLockManager_acquire_scoped -->|"push_lock"| t_nLockManagerLockManager_push_lock["LockManager.push_lock @systems/executive/lock_manager.py"]
  nLockManager_acquire_scoped -.->|"pop_lock"| t_nLockManagerLockManager_pop_lock["LockManager.pop_lock @systems/executive/lock_manager.py"]
  i_nLockManager_verify_acquisitionsystems_executive_lock_manager["LockManager.verify_acquisition"] --> nsystems_executive_lock_manager_py
  i_nLockManager_push_locksystems_executive_lock_manager_py_92___["LockManager.push_lock"] --> nsystems_executive_lock_manager_py
  i_nLockManager_pop_locksystems_executive_lock_manager_py_96____["LockManager.pop_lock"] --> nsystems_executive_lock_manager_py
  i_nLockManager_acquire_scopedsystems_executive_lock_manager_py_["LockManager.acquire_scoped"] --> nsystems_executive_lock_manager_py
  i_nLockManager_acquire_scopedsystems_executive_lock_manager_py_["LockManager.acquire_scoped"] --> nsystems_executive_lock_manager_py
  i_nLockManager_acquire_scopedsystems_executive_lock_manager_py_["LockManager.acquire_scoped"] --> nsystems_executive_lock_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LockManager.verify_acquisition` L76 -> `LockManager._get_holding_stack` [CALL/LIVE_WIRED]
1. `LockManager.push_lock` L92 -> `LockManager._get_holding_stack` [CALL/LIVE_WIRED]
1. `LockManager.pop_lock` L96 -> `LockManager._get_holding_stack` [CALL/LIVE_WIRED]
1. `LockManager.acquire_scoped` L109 -> `LockManager.verify_acquisition` [CALL/LIVE_WIRED]
1. `LockManager.acquire_scoped` L111 -> `LockManager.push_lock` [CALL/LIVE_WIRED]
1. `LockManager.acquire_scoped` L115 -> `LockManager.pop_lock` [CALL/CONDITIONAL]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *==========================================================================  UNIVERSE #1 BRAIN — THREAD LOCK STACK MANAGER & DEADLOCK GUARD =============================================================*.
- [INFERRED] Class-level contract: *Raised when a thread attempts out-of-order lock acquisition violating lock hierarchy.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LockManager.acquire_scoped` L102.
- 1 conditional wire(s) fire only under feature/config guards: LockManager.pop_lock.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/manifest.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/manifest.py:1-54` (verified length 54 lines, 1604 bytes).
- Classes: `BrainManifest` L5-54 (bases: object, 8 methods).
- Owned state: instance attributes `BrainManifest._brain_id` L11, `BrainManifest._brain_version` L12, `BrainManifest._schema_version` L13, `BrainManifest._compatibility_version` L14, `BrainManifest._freeze_id` L15, `BrainManifest._build_timestamp` L17
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x2 (e.g. `BrainManifest.__init__`).

```mermaid
flowchart LR
  nBrainManifest["BrainManifest (L5-54)"]
  i_nExecutive___init__systems_executive_executive_py_329____syst["Executive.__init__"] --> nsystems_executive_manifest_py
  i_nExecutive___init__systems_executive_executive_py_329____syst["Executive.__init__"] --> nsystems_executive_manifest_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Immutable specification metadata, identity, and compatibility metrics of the Cognitive Brain Engine.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `BrainManifest.brain_id` L20, `BrainManifest.brain_version` L24, `BrainManifest.schema_version` L28, `BrainManifest.compatibility_version` L32, `BrainManifest.build_timestamp` L36, `BrainManifest.freeze_id` L40, `BrainManifest.verify_integrity` L43.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/profiler.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/profiler.py:1-174` (verified length 174 lines, 6863 bytes).
- Classes: `CognitiveProfiler` L7-174 (bases: object, 7 methods).
- Owned state: instance attributes `CognitiveProfiler.records` L14, `CognitiveProfiler._lock` L15, `CognitiveProfiler._current_cycle_id` L18, `CognitiveProfiler._cycle_start_time` L19, `CognitiveProfiler._stage_starts` L20, `CognitiveProfiler._stage_latencies` L21
- Concurrency evidence: none detected
- In-edges: 17, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/cognitive_orchestrator.py` x17 (e.g. `CognitiveProfiler.__init__`).

```mermaid
flowchart LR
  nCognitiveProfiler["CognitiveProfiler (L7-174)"]
  i_nCognitiveOrchestrator___init__systems_executive_cognitive_or["CognitiveOrchestrator.__init__"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator___init__systems_executive_cognitive_or["CognitiveOrchestrator.__init__"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator__verify_soft_invariantssystems_executi["CognitiveOrchestrator._verify_soft_invariants"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_profiler_py
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_executive_profiler_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 7 handler(s) degrade silently (lines 64, 84, 90, 97)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Read-only observer to monitor cycle latencies and resource metrics. Computes aggregates: mean, median, p95, and max. Does not influence scheduling or subsystem logic.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 17 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at systems/executive/profiler.py:64, 84, 90, 97 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x3** at systems/executive/profiler.py:84, 90, 97 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 64,84,90,97); SILENT_EXCEPT_PASS(x3 @ 84,90,97).
- Dead callables in this file: `CognitiveProfiler.record_idle_time` L41.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `systems/executive/resolver.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/resolver.py:1-45` (verified length 45 lines, 1822 bytes).
- Classes: `DependencyResolver` L4-45 (bases: object, 2 methods).
- Owned state: instance attributes `DependencyResolver._lock` L10
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x3 (e.g. `DependencyResolver.__init__`).

```mermaid
flowchart LR
  nDependencyResolver["DependencyResolver (L4-45)"]
  i_nExecutive___init__systems_executive_executive_py_334____syst["Executive.__init__"] --> nsystems_executive_resolver_py
  i_nExecutive___init__systems_executive_executive_py_334____syst["Executive.__init__"] --> nsystems_executive_resolver_py
  i_nExecutive_initializesystems_executive_executive_py_1026____s["Executive.initialize"] --> nsystems_executive_resolver_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Performs topological DAG sorts to resolve and validate subsystem boot sequences, raising circular dependency errors and sorting mandatory/optional nodes.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/executive/resource/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Executive Resource Management & Self-Healing Guardian Package Modular internal sub-components for GlobalResourceManager*

- Path: `systems/executive/resource/__init__.py:1-25` (verified length 25 lines, 700 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  %% no callable definitions in this file
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Executive Resource Management & Self-Healing Guardian Package Modular internal sub-components for GlobalResourceManager*.
- [INFERRED] The file is a systems module wired through 10 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/executive/resource/evidence.py`

### Q1. WHAT IS IT?

Module docstring: *Cryptographic Evidence Logger for Self-Healing Resource Manager Generates Trace ID, timestamp, reason, observed telemetry, trend analysis, recovery actions, memory delta, and SHA-256 evidence hash.*

- Path: `systems/executive/resource/evidence.py:1-54` (verified length 54 lines, 2044 bytes).
- Classes: `EvidenceLogger` L12-54 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/resource_manager.py` x2 (e.g. `EvidenceLogger`).

```mermaid
flowchart LR
  nEvidenceLogger["EvidenceLogger (L12-54)"]
  i_nGlobalResourceManager___init__systems_executive_resource_man["GlobalResourceManager.__init__"] --> nsystems_executive_resource_evidence_py
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_evidence_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Cryptographic Evidence Logger for Self-Healing Resource Manager Generates Trace ID, timestamp, reason, observed telemetry, trend analysis, recovery actions, memory delta, and SHA-256 evidence hash.*.
- [INFERRED] Class-level contract: *Generates cryptographic SHA-256 evidence records for self-healing resource events.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **DEFAULT_ZERO x4** at systems/executive/resource/evidence.py:32, 33, 35, 37 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x4 @ 32,33,35,37).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/executive/resource/health.py`

### Q1. WHAT IS IT?

Module docstring: *Health Scorer & Predictive Resource Monitor Calculates Memory Health %, Leak Risk %, Fragmentation %, Pressure %, and predicts Time-to-OOM.*

- Path: `systems/executive/resource/health.py:1-81` (verified length 81 lines, 2853 bytes).
- Classes: `HealthScorer` L9-53 (bases: object, 1 methods); `ResourcePredictor` L56-81 (bases: object, 1 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/resource_manager.py` x2 (e.g. `HealthScorer.calculate_health_score`).

```mermaid
flowchart LR
  nHealthScorer["HealthScorer (L9-53)"]
  nResourcePredictor["ResourcePredictor (L56-81)"]
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_health_py
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_health_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Health Scorer & Predictive Resource Monitor Calculates Memory Health %, Leak Risk %, Fragmentation %, Pressure %, and predicts Time-to-OOM.*.
- [INFERRED] Class-level contract: *Calculates holistic memory health score and fragmentation metrics.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/executive/resource/leak_detection.py`

### Q1. WHAT IS IT?

Module docstring: *5-Condition Leak Detection Policy Engine & Rolling Trend Analyzer Enforces strict 5-condition leak detection policy: 1. Pressure > Adaptive Threshold 2. Continuous RSS growth over rolling windows (1m,*

- Path: `systems/executive/resource/leak_detection.py:1-118` (verified length 118 lines, 4456 bytes).
- Classes: `LeakDetector` L17-118 (bases: object, 4 methods).
- Owned state: instance attributes `LeakDetector._telemetry_history` L21, `LeakDetector._max_history` L22
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/resource/leak_detection.py` x4 (e.g. `LeakDetector.add_telemetry`); `systems/executive/resource_manager.py` x3 (e.g. `LeakDetector.__init__`).

Outgoing callees/channels: `CALL LeakDetector.calculate_growth_slope_mb_per_min` x3; `CALL LeakDetector.add_telemetry` x1.

Evidence lines: `systems/executive/resource/leak_detection.py:56 -> systems/executive/resource/leak_detection.py:LeakDetector.add_telemetry`, `systems/executive/resource/leak_detection.py:65 -> systems/executive/resource/leak_detection.py:LeakDetector.calculate_growth_slope_mb_per_min`, `systems/executive/resource/leak_detection.py:66 -> systems/executive/resource/leak_detection.py:LeakDetector.calculate_growth_slope_mb_per_min`, `systems/executive/resource/leak_detection.py:67 -> systems/executive/resource/leak_detection.py:LeakDetector.calculate_growth_slope_mb_per_min`.

```mermaid
flowchart LR
  nLeakDetector["LeakDetector (L17-118)"]
  nLeakDetector_evaluate_leak_policy -->|"add_telemetry"| t_nLeakDetectorLeakDetector_add_telemetry["LeakDetector.add_telemetry @systems/executive/resource/leak_detection.py"]
  nLeakDetector_evaluate_leak_policy -->|"calculate_growth_slope_mb_per_min"| t_nLeakDetectorLeakDetector_calculate_growth_slope_mb_per_min["LeakDetector.calculate_growth_slope_mb_per_min @systems/executive/resource/leak_detection.py"]
  i_nLeakDetector_evaluate_leak_policysystems_executive_resource_["LeakDetector.evaluate_leak_policy"] --> nsystems_executive_resource_leak_detection_py
  i_nLeakDetector_evaluate_leak_policysystems_executive_resource_["LeakDetector.evaluate_leak_policy"] --> nsystems_executive_resource_leak_detection_py
  i_nLeakDetector_evaluate_leak_policysystems_executive_resource_["LeakDetector.evaluate_leak_policy"] --> nsystems_executive_resource_leak_detection_py
  i_nLeakDetector_evaluate_leak_policysystems_executive_resource_["LeakDetector.evaluate_leak_policy"] --> nsystems_executive_resource_leak_detection_py
  i_nGlobalResourceManager___init__systems_executive_resource_man["GlobalResourceManager.__init__"] --> nsystems_executive_resource_leak_detection_py
  i_nGlobalResourceManager___init__systems_executive_resource_man["GlobalResourceManager.__init__"] --> nsystems_executive_resource_leak_detection_py
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_leak_detection_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LeakDetector.evaluate_leak_policy` L56 -> `LeakDetector.add_telemetry` [CALL/LIVE_WIRED]
1. `LeakDetector.evaluate_leak_policy` L65 -> `LeakDetector.calculate_growth_slope_mb_per_min` [CALL/LIVE_WIRED]
1. `LeakDetector.evaluate_leak_policy` L66 -> `LeakDetector.calculate_growth_slope_mb_per_min` [CALL/LIVE_WIRED]
1. `LeakDetector.evaluate_leak_policy` L67 -> `LeakDetector.calculate_growth_slope_mb_per_min` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 83)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *5-Condition Leak Detection Policy Engine & Rolling Trend Analyzer Enforces strict 5-condition leak detection policy: 1*.
- [INFERRED] Class-level contract: *Evaluates rolling memory growth slopes and enforces 5-condition leak policy.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **DEFAULT_ZERO x1** at systems/executive/resource/leak_detection.py:58 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **BROAD_EXCEPT x1** at systems/executive/resource/leak_detection.py:83 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x1 @ 58); BROAD_EXCEPT(x1 @ 83).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/executive/resource/leak_source.py`

### Q1. WHAT IS IT?

Module docstring: *Leak Source Attribution Analyzer Identifies exact memory footprint and leak contribution score per subsystem: Embedding Cache, Working Memory, YOLO Tensors, Planner Cache, SQLite connections, ThreadPo*

- Path: `systems/executive/resource/leak_source.py:1-65` (verified length 65 lines, 2725 bytes).
- Classes: `LeakSourceAnalyzer` L10-65 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/resource_manager.py` x1 (e.g. `LeakSourceAnalyzer.analyze_leak_sources`).

```mermaid
flowchart LR
  nLeakSourceAnalyzer["LeakSourceAnalyzer (L10-65)"]
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_leak_source_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Leak Source Attribution Analyzer Identifies exact memory footprint and leak contribution score per subsystem: Embedding Cache, Working Memory, YOLO Tensors, Planner Cache, SQLite connections, ThreadPo*.
- [INFERRED] Class-level contract: *Attributes memory usage and isolates culprit subsystems during memory pressure.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **DEFAULT_ZERO x1** at systems/executive/resource/leak_source.py:25 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x1 @ 25).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/executive/resource/recovery.py`

### Q1. WHAT IS IT?

Module docstring: *Recovery Planner, Executor, and Hourly Budget Controller Executes 8-level ordered priority recovery sequence: Priority 1: Temporary embedding query cache Priority 2: Planner search tree cache Priority*

- Path: `systems/executive/resource/recovery.py:1-201` (verified length 201 lines, 8293 bytes).
- Classes: `BudgetController` L22-64 (bases: object, 3 methods); `RecoveryPlanner` L67-108 (bases: object, 3 methods); `RecoveryExecutor` L111-201 (bases: object, 1 methods).
- Owned state: instance attributes `BudgetController.max_recoveries_per_hour` L26, `BudgetController.max_reclaimed_mb_per_hour` L27, `BudgetController._recovery_history` L28, `RecoveryPlanner._level_confidence` L82
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/resource_manager.py` x7 (e.g. `BudgetController.__init__`); `systems/executive/resource/recovery.py` x3 (e.g. `BudgetController.can_execute_recovery`).

Outgoing callees/channels: `CALL BudgetController.can_execute_recovery` x1; `CALL RecoveryPlanner.update_confidence_learning` x1; `CALL BudgetController.record_recovery` x1.

Evidence lines: `systems/executive/resource/recovery.py:126 -> systems/executive/resource/recovery.py:BudgetController.can_execute_recovery`, `systems/executive/resource/recovery.py:186 -> systems/executive/resource/recovery.py:RecoveryPlanner.update_confidence_learning`, `systems/executive/resource/recovery.py:187 -> systems/executive/resource/recovery.py:BudgetController.record_recovery`.

```mermaid
flowchart LR
  nBudgetController["BudgetController (L22-64)"]
  nRecoveryPlanner["RecoveryPlanner (L67-108)"]
  nRecoveryExecutor["RecoveryExecutor (L111-201)"]
  nRecoveryExecutor_execute_recovery -->|"can_execute_recovery"| t_nBudgetControllerBudgetController_can_execute_recovery["BudgetController.can_execute_recovery @systems/executive/resource/recovery.py"]
  nRecoveryExecutor_execute_recovery -->|"update_confidence_learning"| t_nRecoveryPlannerRecoveryPlanner_update_confidence_learning["RecoveryPlanner.update_confidence_learning @systems/executive/resource/recovery.py"]
  nRecoveryExecutor_execute_recovery -->|"record_recovery"| t_nBudgetControllerBudgetController_record_recovery["BudgetController.record_recovery @systems/executive/resource/recovery.py"]
  i_nRecoveryExecutor_execute_recoverysystems_executive_resource_["RecoveryExecutor.execute_recovery"] --> nsystems_executive_resource_recovery_py
  i_nRecoveryExecutor_execute_recoverysystems_executive_resource_["RecoveryExecutor.execute_recovery"] --> nsystems_executive_resource_recovery_py
  i_nRecoveryExecutor_execute_recoverysystems_executive_resource_["RecoveryExecutor.execute_recovery"] --> nsystems_executive_resource_recovery_py
  i_nGlobalResourceManager___init__systems_executive_resource_man["GlobalResourceManager.__init__"] --> nsystems_executive_resource_recovery_py
  i_nGlobalResourceManager___init__systems_executive_resource_man["GlobalResourceManager.__init__"] --> nsystems_executive_resource_recovery_py
  i_nGlobalResourceManager___init__systems_executive_resource_man["GlobalResourceManager.__init__"] --> nsystems_executive_resource_recovery_py
  i_nGlobalResourceManager___init__systems_executive_resource_man["GlobalResourceManager.__init__"] --> nsystems_executive_resource_recovery_py
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_recovery_py
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_recovery_py
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_recovery_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RecoveryExecutor.execute_recovery` L126 -> `BudgetController.can_execute_recovery` [CALL/LIVE_WIRED]
1. `RecoveryExecutor.execute_recovery` L186 -> `RecoveryPlanner.update_confidence_learning` [CALL/LIVE_WIRED]
1. `RecoveryExecutor.execute_recovery` L187 -> `BudgetController.record_recovery` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 157, 180)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Recovery Planner, Executor, and Hourly Budget Controller Executes 8-level ordered priority recovery sequence: Priority 1: Temporary embedding query cache Priority 2: Planner search tree cache Priority*.
- [INFERRED] Class-level contract: *Controls maximum recovery attempts and MB reclaimed budget per hour.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at systems/executive/resource/recovery.py:36, 86 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **BROAD_EXCEPT x2** at systems/executive/resource/recovery.py:180, 157 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at systems/executive/resource/recovery.py:157 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 36,86); BROAD_EXCEPT(x2 @ 180,157); SILENT_EXCEPT_PASS(x1 @ 157).

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `systems/executive/resource/self_monitor.py`

### Q1. WHAT IS IT?

Module docstring: *Self-Monitoring Engine for GlobalResourceManager Ensures GlobalResourceManager itself creates zero memory leaks, thread bloat, or excessive CPU overhead.*

- Path: `systems/executive/resource/self_monitor.py:1-40` (verified length 40 lines, 1560 bytes).
- Classes: `SelfMonitor` L12-40 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/resource_manager.py` x1 (e.g. `SelfMonitor.audit_resource_manager_health`).

```mermaid
flowchart LR
  nSelfMonitor["SelfMonitor (L12-40)"]
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_self_monitor_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Self-Monitoring Engine for GlobalResourceManager Ensures GlobalResourceManager itself creates zero memory leaks, thread bloat, or excessive CPU overhead.*.
- [INFERRED] Class-level contract: *Monitors GlobalResourceManager's internal data structures and memory footprint.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/executive/resource/telemetry.py`

### Q1. WHAT IS IT?

Module docstring: *Real Runtime Telemetry Collector for Executive Resource Manager Collects Process RSS, USS, VMS, Python objects, thread counts, bounded queues, CUDA VRAM, WM size, LTM cache, active tensors, and GC sta*

- Path: `systems/executive/resource/telemetry.py:1-121` (verified length 121 lines, 4600 bytes).
- Classes: `TelemetryCollector` L16-121 (bases: object, 3 methods).
- Owned state: instance attributes `TelemetryCollector._lock` L20, `TelemetryCollector._queue_sizes` L21, `TelemetryCollector._network_bytes_sent` L22, `TelemetryCollector._network_bytes_recv` L23
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/resource_manager.py` x5 (e.g. `TelemetryCollector.__init__`).

```mermaid
flowchart LR
  nTelemetryCollector["TelemetryCollector (L16-121)"]
  i_nGlobalResourceManager___init__systems_executive_resource_man["GlobalResourceManager.__init__"] --> nsystems_executive_resource_telemetry_py
  i_nGlobalResourceManager___init__systems_executive_resource_man["GlobalResourceManager.__init__"] --> nsystems_executive_resource_telemetry_py
  i_nGlobalResourceManager_track_queue_sizesystems_executive_reso["GlobalResourceManager.track_queue_size"] --> nsystems_executive_resource_telemetry_py
  i_nGlobalResourceManager_get_resource_statussystems_executive_r["GlobalResourceManager.get_resource_status"] --> nsystems_executive_resource_telemetry_py
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_telemetry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 9 handler(s) degrade silently (lines 50, 54, 69, 71, 82, 99)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Real Runtime Telemetry Collector for Executive Resource Manager Collects Process RSS, USS, VMS, Python objects, thread counts, bounded queues, CUDA VRAM, WM size, LTM cache, active tensors, and GC sta*.
- [INFERRED] Class-level contract: *Collects real physical host and process runtime resource telemetry.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 9 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at systems/executive/resource/telemetry.py:54, 71, 82, 99, 50, 69 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x3** at systems/executive/resource/telemetry.py:71, 82, 69 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 54,71,82,99,50,69); SILENT_EXCEPT_PASS(x3 @ 71,82,69).

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `systems/executive/resource_clamp_mixin.py`

### Q1. WHAT IS IT?

Module docstring: *ResourceClampMixin — Constitutional Clamp Integration ====================================================== Mixin for subsystems to enforce hard bounds on config changes. Uses systems.self_modificati*

- Path: `systems/executive/resource_clamp_mixin.py:1-29` (verified length 29 lines, 1252 bytes).
- Classes: `ResourceClampMixin` L10-29 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/resource_clamp_mixin.py` x1 (e.g. `ResourceClampMixin._clamp_config`).

Outgoing callees/channels: `CALL clamp_config` x1; `CALL ResourceClampMixin._clamp_config` x1.

Evidence lines: `systems/executive/resource_clamp_mixin.py:20 -> systems/self_modification/constitutional_clamps.py:clamp_config`, `systems/executive/resource_clamp_mixin.py:27 -> systems/executive/resource_clamp_mixin.py:ResourceClampMixin._clamp_config`.

```mermaid
flowchart LR
  nResourceClampMixin["ResourceClampMixin (L10-29)"]
  nResourceClampMixin__clamp_config -.->|"clamp_config"| t_nclamp_configclamp_config["clamp_config @systems/self_modification/constitutional_clamps.py"]
  nResourceClampMixin_apply_clamped_config -->|"_clamp_config"| t_nResourceClampMixinResourceClampMixin__clamp_config["ResourceClampMixin._clamp_config @systems/executive/resource_clamp_mixin.py"]
  i_nResourceClampMixin_apply_clamped_configsystems_executive_res["ResourceClampMixin.apply_clamped_config"] --> nsystems_executive_resource_clamp_mixin_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ResourceClampMixin._clamp_config` L20 -> `clamp_config` [CALL/CONDITIONAL]
1. `ResourceClampMixin.apply_clamped_config` L27 -> `ResourceClampMixin._clamp_config` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 21)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ResourceClampMixin — Constitutional Clamp Integration ====================================================== Mixin for subsystems to enforce hard bounds on config changes. Uses systems.self_modificati*.
- [INFERRED] Class-level contract: *Applies constitutional clamps to any subsystem configuration.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/executive/resource_clamp_mixin.py:21 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 21).
- Dead callables in this file: `ResourceClampMixin.apply_clamped_config` L25.
- 1 conditional wire(s) fire only under feature/config guards: clamp_config.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/resource_manager.py`

### Q1. WHAT IS IT?

Module docstring: *GCCB v3.1 Authoritative Production Global Resource Manager & Self-Healing Guardian Engine Architecture:   Centralized resource allocation, continuous telemetry observation, 5-condition leak detection,*

- Path: `systems/executive/resource_manager.py:1-243` (verified length 243 lines, 10353 bytes).
- Classes: `GlobalResourceManager` L25-243 (bases: object, 7 methods).
- Owned state: instance attributes `GlobalResourceManager._lock` L31, `GlobalResourceManager._ram_history` L32, `GlobalResourceManager._thread_history` L33, `GlobalResourceManager._queue_sizes` L34, `GlobalResourceManager._network_bytes_sent` L35, `GlobalResourceManager._network_bytes_recv` L36, `GlobalResourceManager.telemetry_collector` L39, `GlobalResourceManager.leak_detector` L40, `GlobalResourceManager.budget_controller` L41, `GlobalResourceManager.recovery_planner` L42, `GlobalResourceManager.evidence_logger` L43; SQLite handles ['for db_file in ("long_term_memory.db", "goal_history.db"):']
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 24.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x7 (e.g. `GlobalResourceManager.__init__`); `systems/executive/resource_manager.py` x3 (e.g. `GlobalResourceManager.get_auto_detected_ram_limit_mb`); `systems/value/budget/budget_manager.py` x1 (e.g. `GlobalResourceManager.get_auto_detected_ram_limit_mb`).

Outgoing callees/channels: `CALL TelemetryCollector.collect_telemetry` x2; `CALL GlobalResourceManager.get_auto_detected_ram_limit_mb` x2; `CALL TelemetryCollector.__init__` x1; `CALL TelemetryCollector` x1; `CALL LeakDetector.__init__` x1; `CALL LeakDetector` x1; `CALL BudgetController.__init__` x1; `CALL BudgetController` x1; `CALL RecoveryPlanner.__init__` x1; `CALL RecoveryPlanner` x1; `CALL EvidenceLogger` x1; `CALL TelemetryCollector.track_queue_size` x1.

Evidence lines: `systems/executive/resource_manager.py:39 -> systems/executive/resource/telemetry.py:TelemetryCollector.__init__`, `systems/executive/resource_manager.py:39 -> systems/executive/resource/telemetry.py:TelemetryCollector`, `systems/executive/resource_manager.py:40 -> systems/executive/resource/leak_detection.py:LeakDetector.__init__`, `systems/executive/resource_manager.py:40 -> systems/executive/resource/leak_detection.py:LeakDetector`, `systems/executive/resource_manager.py:41 -> systems/executive/resource/recovery.py:BudgetController.__init__`, `systems/executive/resource_manager.py:41 -> systems/executive/resource/recovery.py:BudgetController`, `systems/executive/resource_manager.py:42 -> systems/executive/resource/recovery.py:RecoveryPlanner.__init__`, `systems/executive/resource_manager.py:42 -> systems/executive/resource/recovery.py:RecoveryPlanner`.

```mermaid
flowchart LR
  nGlobalResourceManager["GlobalResourceManager (L25-243)"]
  nGlobalResourceManager___init__ -->|"__init__"| t_nTelemetryCollectorTelemetryCollector___init__["TelemetryCollector.__init__ @systems/executive/resource/telemetry.py"]
  nGlobalResourceManager___init__ -->|"TelemetryCollector"| t_nTelemetryCollectorTelemetryCollector["TelemetryCollector @systems/executive/resource/telemetry.py"]
  nGlobalResourceManager___init__ -->|"__init__"| t_nLeakDetectorLeakDetector___init__["LeakDetector.__init__ @systems/executive/resource/leak_detection.py"]
  nGlobalResourceManager___init__ -->|"LeakDetector"| t_nLeakDetectorLeakDetector["LeakDetector @systems/executive/resource/leak_detection.py"]
  nGlobalResourceManager___init__ -->|"__init__"| t_nBudgetControllerBudgetController___init__["BudgetController.__init__ @systems/executive/resource/recovery.py"]
  nGlobalResourceManager___init__ -->|"BudgetController"| t_nBudgetControllerBudgetController["BudgetController @systems/executive/resource/recovery.py"]
  nGlobalResourceManager___init__ -->|"__init__"| t_nRecoveryPlannerRecoveryPlanner___init__["RecoveryPlanner.__init__ @systems/executive/resource/recovery.py"]
  nGlobalResourceManager___init__ -->|"RecoveryPlanner"| t_nRecoveryPlannerRecoveryPlanner["RecoveryPlanner @systems/executive/resource/recovery.py"]
  nGlobalResourceManager___init__ -->|"EvidenceLogger"| t_nEvidenceLoggerEvidenceLogger["EvidenceLogger @systems/executive/resource/evidence.py"]
  nGlobalResourceManager_track_queue_size -->|"track_queue_size"| t_nTelemetryCollectorTelemetryCollector_track_queue_size["TelemetryCollector.track_queue_size @systems/executive/resource/telemetry.py"]
  nGlobalResourceManager_get_resource_status -->|"collect_telemetry"| t_nTelemetryCollectorTelemetryCollector_collect_telemetry["TelemetryCollector.collect_telemetry @systems/executive/resource/telemetry.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"collect_telemetry"| t_nTelemetryCollectorTelemetryCollector_collect_telemetry["TelemetryCollector.collect_telemetry @systems/executive/resource/telemetry.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"get_auto_detected_ram_limit_mb"| t_nGlobalResourceManagerGlobalResourceManager_get_auto_detected["GlobalResourceManager.get_auto_detected_ram_limit_mb @systems/executive/resource_manager.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"evaluate_leak_policy"| t_nLeakDetectorLeakDetector_evaluate_leak_policy["LeakDetector.evaluate_leak_policy @systems/executive/resource/leak_detection.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"analyze_leak_sources"| t_nLeakSourceAnalyzerLeakSourceAnalyzer_analyze_leak_sources["LeakSourceAnalyzer.analyze_leak_sources @systems/executive/resource/leak_source.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"calculate_health_score"| t_nHealthScorerHealthScorer_calculate_health_score["HealthScorer.calculate_health_score @systems/executive/resource/health.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"predict_time_to_oom"| t_nResourcePredictorResourcePredictor_predict_time_to_oom["ResourcePredictor.predict_time_to_oom @systems/executive/resource/health.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"determine_target_level"| t_nRecoveryPlannerRecoveryPlanner_determine_target_level["RecoveryPlanner.determine_target_level @systems/executive/resource/recovery.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"execute_recovery"| t_nRecoveryExecutorRecoveryExecutor_execute_recovery["RecoveryExecutor.execute_recovery @systems/executive/resource/recovery.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"audit_resource_manager_health"| t_nSelfMonitorSelfMonitor_audit_resource_manager_health["SelfMonitor.audit_resource_manager_health @systems/executive/resource/self_monitor.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"generate_evidence_record"| t_nEvidenceLoggerEvidenceLogger_generate_evidence_record["EvidenceLogger.generate_evidence_record @systems/executive/resource/evidence.py"]
  nGlobalResourceManager_observe_cognitive_cycle -->|"can_execute_recovery"| t_nBudgetControllerBudgetController_can_execute_recovery["BudgetController.can_execute_recovery @systems/executive/resource/recovery.py"]
  nGlobalResourceManager_check_limits -->|"get_auto_detected_ram_limit_mb"| t_nGlobalResourceManagerGlobalResourceManager_get_auto_detected["GlobalResourceManager.get_auto_detected_ram_limit_mb @systems/executive/resource_manager.py"]
  nGlobalResourceManager_check_limits -->|"get_resource_status"| t_nGlobalResourceManagerGlobalResourceManager_get_resource_stat["GlobalResourceManager.get_resource_status @systems/executive/resource_manager.py"]
  i_nExecutive___init__systems_executive_executive_py_338____syst["Executive.__init__"] --> nsystems_executive_resource_manager_py
  i_nExecutive___init__systems_executive_executive_py_338____syst["Executive.__init__"] --> nsystems_executive_resource_manager_py
  i_nExecutive__perform_runtime_health_checksystems_executive_exe["Executive._perform_runtime_health_check"] --> nsystems_executive_resource_manager_py
  i_nExecutive__perform_runtime_health_checksystems_executive_exe["Executive._perform_runtime_health_check"] --> nsystems_executive_resource_manager_py
  i_nExecutive__perform_runtime_health_checksystems_executive_exe["Executive._perform_runtime_health_check"] --> nsystems_executive_resource_manager_py
  i_nExecutive__run_watchdog_checkssystems_executive_executive_py["Executive._run_watchdog_checks"] --> nsystems_executive_resource_manager_py
  i_nExecutive__run_watchdog_checkssystems_executive_executive_py["Executive._run_watchdog_checks"] --> nsystems_executive_resource_manager_py
  i_nGlobalResourceManager_observe_cognitive_cyclesystems_executi["GlobalResourceManager.observe_cognitive_cycle"] --> nsystems_executive_resource_manager_py
  i_nGlobalResourceManager_check_limitssystems_executive_resource["GlobalResourceManager.check_limits"] --> nsystems_executive_resource_manager_py
  i_nGlobalResourceManager_check_limitssystems_executive_resource["GlobalResourceManager.check_limits"] --> nsystems_executive_resource_manager_py
  i_nValueBudgetManager___init__systems_value_budget_budget_manag["ValueBudgetManager.__init__"] --> nsystems_executive_resource_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GlobalResourceManager.__init__` L39 -> `TelemetryCollector.__init__` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.__init__` L39 -> `TelemetryCollector` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.__init__` L40 -> `LeakDetector.__init__` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.__init__` L40 -> `LeakDetector` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.__init__` L41 -> `BudgetController.__init__` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.__init__` L41 -> `BudgetController` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.__init__` L42 -> `RecoveryPlanner.__init__` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.__init__` L42 -> `RecoveryPlanner` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.__init__` L43 -> `EvidenceLogger` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.track_queue_size` L49 -> `TelemetryCollector.track_queue_size` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.get_resource_status` L80 -> `TelemetryCollector.collect_telemetry` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.observe_cognitive_cycle` L129 -> `TelemetryCollector.collect_telemetry` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.observe_cognitive_cycle` L130 -> `GlobalResourceManager.get_auto_detected_ram_limit_mb` [CALL/LIVE_WIRED]
1. `GlobalResourceManager.observe_cognitive_cycle` L147 -> `LeakDetector.evaluate_leak_policy` [CALL/LIVE_WIRED]

Error path: 6 handler(s) degrade silently (lines 68, 74, 100, 141)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *GCCB v3.1 Authoritative Production Global Resource Manager & Self-Healing Guardian Engine Architecture:   Centralized resource allocation, continuous telemetry observation, 5-condition leak detection,*.
- [INFERRED] Class-level contract: *Centralized resource allocation, monitoring, predictive leak detection, and self-healing recovery. Tracks CPU, RAM, VRAM, Threads, Queues, Storage, and Network.*.
- [INFERRED] The file is a systems module wired through 10 in-scope import(s).
- [INFERRED] Its 6 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 24 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/executive/resource_manager.py:74, 100, 141 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at systems/executive/resource_manager.py:68, 100 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/executive/resource_manager.py:74 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 74,100,141); SILENT_EXCEPT_PASS(x2 @ 68,100); SQLITE_HANDLE(x1 @ 96); SWALLOWED_RETURN_DEFAULT(x1 @ 74).
- Dead callables in this file: `GlobalResourceManager.track_network_traffic` L51, `GlobalResourceManager.observe_cognitive_cycle` L117.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `systems/executive/scheduler.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/scheduler.py:1-176` (verified length 176 lines, 7561 bytes).
- Classes: `Scheduler` L6-70 (bases: object, 4 methods); `StarvationPreventionScheduler` L73-176 (bases: Scheduler, 6 methods).
- Owned state: instance attributes `StarvationPreventionScheduler._starvation_counters` L81
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/scheduler.py` x6 (e.g. `StarvationPreventionScheduler.evaluate_fairness_score`); `systems/executive/executive.py` x4 (e.g. `StarvationPreventionScheduler.__init__`).

Outgoing callees/channels: `CALL StarvationPreventionScheduler.evaluate_fairness_score` x2; `CALL StarvationPreventionScheduler.record_task_executed` x2; `CALL StarvationPreventionScheduler.record_task_skipped` x2.

Evidence lines: `systems/executive/scheduler.py:114 -> systems/executive/scheduler.py:StarvationPreventionScheduler.evaluate_fairness_score`, `systems/executive/scheduler.py:130 -> systems/executive/scheduler.py:StarvationPreventionScheduler.record_task_executed`, `systems/executive/scheduler.py:133 -> systems/executive/scheduler.py:StarvationPreventionScheduler.record_task_skipped`, `systems/executive/scheduler.py:157 -> systems/executive/scheduler.py:StarvationPreventionScheduler.evaluate_fairness_score`, `systems/executive/scheduler.py:172 -> systems/executive/scheduler.py:StarvationPreventionScheduler.record_task_executed`, `systems/executive/scheduler.py:174 -> systems/executive/scheduler.py:StarvationPreventionScheduler.record_task_skipped`.

```mermaid
flowchart LR
  nScheduler["Scheduler (L6-70)"]
  nStarvationPreventionScheduler["StarvationPreventionScheduler (L73-176)"]
  nStarvationPreventionScheduler_schedule_fair -->|"evaluate_fairness_score"| t_nStarvationPreventionSchedulerStarvationPreventionScheduler_e["StarvationPreventionScheduler.evaluate_fairness_score @systems/executive/scheduler.py"]
  nStarvationPreventionScheduler_schedule_fair -->|"record_task_executed"| t_nStarvationPreventionSchedulerStarvationPreventionScheduler_r["StarvationPreventionScheduler.record_task_executed @systems/executive/scheduler.py"]
  nStarvationPreventionScheduler_schedule_fair -->|"record_task_skipped"| t_nStarvationPreventionSchedulerStarvationPreventionScheduler_r["StarvationPreventionScheduler.record_task_skipped @systems/executive/scheduler.py"]
  nStarvationPreventionScheduler_schedule_task -->|"evaluate_fairness_score"| t_nStarvationPreventionSchedulerStarvationPreventionScheduler_e["StarvationPreventionScheduler.evaluate_fairness_score @systems/executive/scheduler.py"]
  nStarvationPreventionScheduler_schedule_task -->|"record_task_executed"| t_nStarvationPreventionSchedulerStarvationPreventionScheduler_r["StarvationPreventionScheduler.record_task_executed @systems/executive/scheduler.py"]
  nStarvationPreventionScheduler_schedule_task -->|"record_task_skipped"| t_nStarvationPreventionSchedulerStarvationPreventionScheduler_r["StarvationPreventionScheduler.record_task_skipped @systems/executive/scheduler.py"]
  i_nExecutive___init__systems_executive_executive_py_292____syst["Executive.__init__"] --> nsystems_executive_scheduler_py
  i_nExecutive___init__systems_executive_executive_py_292____syst["Executive.__init__"] --> nsystems_executive_scheduler_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2884["Executive._run_cycle_core"] --> nsystems_executive_scheduler_py
  i_nExecutive_request_decisionsystems_executive_executive_py_454["Executive.request_decision"] --> nsystems_executive_scheduler_py
  i_nStarvationPreventionScheduler_schedule_fairsystems_executive["StarvationPreventionScheduler.schedule_fair"] --> nsystems_executive_scheduler_py
  i_nStarvationPreventionScheduler_schedule_fairsystems_executive["StarvationPreventionScheduler.schedule_fair"] --> nsystems_executive_scheduler_py
  i_nStarvationPreventionScheduler_schedule_fairsystems_executive["StarvationPreventionScheduler.schedule_fair"] --> nsystems_executive_scheduler_py
  i_nStarvationPreventionScheduler_schedule_tasksystems_executive["StarvationPreventionScheduler.schedule_task"] --> nsystems_executive_scheduler_py
  i_nStarvationPreventionScheduler_schedule_tasksystems_executive["StarvationPreventionScheduler.schedule_task"] --> nsystems_executive_scheduler_py
  i_nStarvationPreventionScheduler_schedule_tasksystems_executive["StarvationPreventionScheduler.schedule_task"] --> nsystems_executive_scheduler_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `StarvationPreventionScheduler.schedule_fair` L114 -> `StarvationPreventionScheduler.evaluate_fairness_score` [CALL/LIVE_WIRED]
1. `StarvationPreventionScheduler.schedule_fair` L130 -> `StarvationPreventionScheduler.record_task_executed` [CALL/LIVE_WIRED]
1. `StarvationPreventionScheduler.schedule_fair` L133 -> `StarvationPreventionScheduler.record_task_skipped` [CALL/LIVE_WIRED]
1. `StarvationPreventionScheduler.schedule_task` L157 -> `StarvationPreventionScheduler.evaluate_fairness_score` [CALL/LIVE_WIRED]
1. `StarvationPreventionScheduler.schedule_task` L172 -> `StarvationPreventionScheduler.record_task_executed` [CALL/LIVE_WIRED]
1. `StarvationPreventionScheduler.schedule_task` L174 -> `StarvationPreventionScheduler.record_task_skipped` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Scheduler service manages cognitive task prioritization and resource allocation. Governs execution tasks using three strategies: sequential, parallel, and conditional scheduling.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **DEFAULT_ZERO x6** at systems/executive/scheduler.py:117, 118, 119, 153, 154, 155 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x6 @ 117,118,119,153,154,155).
- Dead callables in this file: `Scheduler.schedule_task` L11, `Scheduler.execute_sequential` L24, `Scheduler.execute_parallel` L33, `Scheduler.execute_conditional` L59, `StarvationPreventionScheduler.schedule_fair` L104.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/snapshot.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/snapshot.py:1-147` (verified length 147 lines, 6398 bytes).
- Classes: `BrainSnapshot` L5-101 (bases: object, 6 methods); `CognitiveBlackboard` L104-146 (bases: object, 5 methods).
- Owned state: instance attributes `BrainSnapshot._lock` L11, `CognitiveBlackboard._lock` L113, `CognitiveBlackboard._slots` L114, `CognitiveBlackboard._last_published_timestamp` L121
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x7 (e.g. `BrainSnapshot.__init__`).

```mermaid
flowchart LR
  nBrainSnapshot["BrainSnapshot (L5-101)"]
  nCognitiveBlackboard["CognitiveBlackboard (L104-146)"]
  i_nExecutive___init__systems_executive_executive_py_342____syst["Executive.__init__"] --> nsystems_executive_snapshot_py
  i_nExecutive___init__systems_executive_executive_py_342____syst["Executive.__init__"] --> nsystems_executive_snapshot_py
  i_nExecutive___init__systems_executive_executive_py_349____syst["Executive.__init__"] --> nsystems_executive_snapshot_py
  i_nExecutive___init__systems_executive_executive_py_349____syst["Executive.__init__"] --> nsystems_executive_snapshot_py
  i_nExecutive__handle_living_interruptsystems_executive_executiv["Executive._handle_living_interrupt"] --> nsystems_executive_snapshot_py
  i_nExecutive__run_autonomous_living_ticksystems_executive_execu["Executive._run_autonomous_living_tick"] --> nsystems_executive_snapshot_py
  i_nExecutive__run_autonomous_living_ticksystems_executive_execu["Executive._run_autonomous_living_tick"] --> nsystems_executive_snapshot_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Enables capturing, cloning, verifying, diffing, and restoring state checkpoints  of the Brain's cognitive working context, goals tracker, and identity signature.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **DEFAULT_ZERO x1** at systems/executive/snapshot.py:88 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x1 @ 88).
- Dead callables in this file: `BrainSnapshot.capture` L13, `BrainSnapshot.restore` L49, `BrainSnapshot.clone` L72, `BrainSnapshot.verify` L77, `BrainSnapshot.diff` L83, `CognitiveBlackboard.read` L132, `CognitiveBlackboard.get_current_state_snapshot` L137, `CognitiveBlackboard.clear` L142.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 8 dead callable(s) sit inside an otherwise live module.


---

## `systems/executive/supervisor.py`

### Q1. WHAT IS IT?

Module docstring: *==========================================================================  UNIVERSE #1 BRAIN — PERSISTENT LIFECYCLE SUPERVISOR ========================================================================*

- Path: `systems/executive/supervisor.py:1-549` (verified length 549 lines, 26349 bytes).
- Classes: `SeverityEnum` L31-35 (bases: object, 0 methods); `DiagnosticReport` L39-46 (bases: object, 0 methods); `LifecycleSupervisor` L49-548 (bases: object, 16 methods).
- Owned state: instance attributes `LifecycleSupervisor.brain` L56, `LifecycleSupervisor.base_dir` L57, `LifecycleSupervisor._lock` L58, `LifecycleSupervisor._monitoring_active` L59, `LifecycleSupervisor._monitor_thread` L60, `LifecycleSupervisor.file_hashes` L63, `LifecycleSupervisor.watch_directories` L64, `LifecycleSupervisor.approval_callback` L71, `LifecycleSupervisor.diagnostic_history` L72
- Concurrency evidence: SLEEP
- In-edges: 28, out-edges: 24.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/supervisor.py` x20 (e.g. `LifecycleSupervisor._scan_file_hashes`); `boot_manager.py` x4 (e.g. `LifecycleSupervisor.__init__`); `run_ultron.py` x4 (e.g. `LifecycleSupervisor.__init__`).

Outgoing callees/channels: `CALL LifecycleSupervisor._is_brain_shutting_down` x8; `CALL LifecycleSupervisor._process_diagnostic_report` x2; `CALL LifecycleSupervisor._scan_file_hashes` x1; `THREAD_START Thread.start` x1; `CALL LifecycleSupervisor.detect_code_changes` x1; `CALL LifecycleSupervisor._handle_detected_changes` x1; `CALL LifecycleSupervisor.classify_change_impact` x1; `CALL LifecycleSupervisor._cli_approval_interlock` x1; `CALL LifecycleSupervisor._execute_controlled_remediation` x1; `CALL LifecycleSupervisor._execute_surgical_reload` x1; `CALL LifecycleSupervisor._create_subsystem_instance` x1; `CALL LifecycleSupervisor._rewire_sinks_if_needed` x1.

Evidence lines: `systems/executive/supervisor.py:86 -> systems/executive/supervisor.py:LifecycleSupervisor._scan_file_hashes`, `systems/executive/supervisor.py:94 -> external:Thread.start`, `systems/executive/supervisor.py:122 -> systems/executive/supervisor.py:LifecycleSupervisor._is_brain_shutting_down`, `systems/executive/supervisor.py:126 -> systems/executive/supervisor.py:LifecycleSupervisor.detect_code_changes`, `systems/executive/supervisor.py:127 -> systems/executive/supervisor.py:LifecycleSupervisor._is_brain_shutting_down`, `systems/executive/supervisor.py:128 -> systems/executive/supervisor.py:LifecycleSupervisor._handle_detected_changes`, `systems/executive/supervisor.py:131 -> systems/executive/supervisor.py:LifecycleSupervisor._is_brain_shutting_down`, `systems/executive/supervisor.py:133 -> systems/executive/supervisor.py:LifecycleSupervisor._is_brain_shutting_down`.

```mermaid
flowchart LR
  nSeverityEnum["SeverityEnum (L31-35)"]
  nDiagnosticReport["DiagnosticReport (L39-46)"]
  nLifecycleSupervisor["LifecycleSupervisor (L49-548)"]
  nLifecycleSupervisor_start_monitoring -->|"_scan_file_hashes"| t_nLifecycleSupervisorLifecycleSupervisor__scan_file_hashes["LifecycleSupervisor._scan_file_hashes @systems/executive/supervisor.py"]
  nLifecycleSupervisor_start_monitoring -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nLifecycleSupervisor__monitoring_loop -.->|"_is_brain_shutting_down"| t_nLifecycleSupervisorLifecycleSupervisor__is_brain_shutting_do["LifecycleSupervisor._is_brain_shutting_down @systems/executive/supervisor.py"]
  nLifecycleSupervisor__monitoring_loop -.->|"detect_code_changes"| t_nLifecycleSupervisorLifecycleSupervisor_detect_code_changes["LifecycleSupervisor.detect_code_changes @systems/executive/supervisor.py"]
  nLifecycleSupervisor__monitoring_loop -.->|"_handle_detected_changes"| t_nLifecycleSupervisorLifecycleSupervisor__handle_detected_chan["LifecycleSupervisor._handle_detected_changes @systems/executive/supervisor.py"]
  nLifecycleSupervisor__monitoring_loop -.->|"_process_diagnostic_report"| t_nLifecycleSupervisorLifecycleSupervisor__process_diagnostic_r["LifecycleSupervisor._process_diagnostic_report @systems/executive/supervisor.py"]
  nLifecycleSupervisor__handle_detected_changes -->|"_is_brain_shutting_down"| t_nLifecycleSupervisorLifecycleSupervisor__is_brain_shutting_do["LifecycleSupervisor._is_brain_shutting_down @systems/executive/supervisor.py"]
  nLifecycleSupervisor__handle_detected_changes -->|"classify_change_impact"| t_nLifecycleSupervisorLifecycleSupervisor_classify_change_impac["LifecycleSupervisor.classify_change_impact @systems/executive/supervisor.py"]
  nLifecycleSupervisor__handle_detected_changes -->|"_process_diagnostic_report"| t_nLifecycleSupervisorLifecycleSupervisor__process_diagnostic_r["LifecycleSupervisor._process_diagnostic_report @systems/executive/supervisor.py"]
  nLifecycleSupervisor__process_diagnostic_report -->|"_is_brain_shutting_down"| t_nLifecycleSupervisorLifecycleSupervisor__is_brain_shutting_do["LifecycleSupervisor._is_brain_shutting_down @systems/executive/supervisor.py"]
  nLifecycleSupervisor__process_diagnostic_report -->|"_cli_approval_interlock"| t_nLifecycleSupervisorLifecycleSupervisor__cli_approval_interlo["LifecycleSupervisor._cli_approval_interlock @systems/executive/supervisor.py"]
  nLifecycleSupervisor__process_diagnostic_report -->|"_execute_controlled_remediation"| t_nLifecycleSupervisorLifecycleSupervisor__execute_controlled_r["LifecycleSupervisor._execute_controlled_remediation @systems/executive/supervisor.py"]
  nLifecycleSupervisor__execute_controlled_remediation -->|"_execute_surgical_reload"| t_nLifecycleSupervisorLifecycleSupervisor__execute_surgical_rel["LifecycleSupervisor._execute_surgical_reload @systems/executive/supervisor.py"]
  nLifecycleSupervisor__execute_surgical_reload -.->|"_create_subsystem_instance"| t_nLifecycleSupervisorLifecycleSupervisor__create_subsystem_ins["LifecycleSupervisor._create_subsystem_instance @systems/executive/supervisor.py"]
  nLifecycleSupervisor__execute_surgical_reload -.->|"_rewire_sinks_if_needed"| t_nLifecycleSupervisorLifecycleSupervisor__rewire_sinks_if_need["LifecycleSupervisor._rewire_sinks_if_needed @systems/executive/supervisor.py"]
  nLifecycleSupervisor__execute_surgical_reload -->|"_notify_ultron_awareness"| t_nLifecycleSupervisorLifecycleSupervisor__notify_ultron_awaren["LifecycleSupervisor._notify_ultron_awareness @systems/executive/supervisor.py"]
  nLifecycleSupervisor__create_subsystem_instance -->|"create_system"| t_nLearningFactoryLearningFactory_create_system["LearningFactory.create_system @systems/learning/factory.py"]
  nLifecycleSupervisor__create_subsystem_instance -->|"create_system"| t_nLanguageFactoryLanguageFactory_create_system["LanguageFactory.create_system @systems/language/factory.py"]
  nLifecycleSupervisor__create_subsystem_instance -->|"LanguageConfig"| t_nLanguageConfigLanguageConfig["LanguageConfig @systems/language/config.py"]
  i_nBootManager__phase7_enter_alive_state_and_supervisor_handove["BootManager._phase7_enter_alive_state_and_supervisor_handover"] --> nsystems_executive_supervisor_py
  i_nBootManager__phase7_enter_alive_state_and_supervisor_handove["BootManager._phase7_enter_alive_state_and_supervisor_handover"] --> nsystems_executive_supervisor_py
  i_nBootManager__phase7_enter_alive_state_and_supervisor_handove["BootManager._phase7_enter_alive_state_and_supervisor_handover"] --> nsystems_executive_supervisor_py
  i_nBootManager_cleanupboot_manager_py_801____systems_executive_["BootManager.cleanup"] --> nsystems_executive_supervisor_py
  i_nUltronRuntime_bootrun_ultron_py_428____systems_executive_sup["UltronRuntime.boot"] --> nsystems_executive_supervisor_py
  i_nUltronRuntime_bootrun_ultron_py_428____systems_executive_sup["UltronRuntime.boot"] --> nsystems_executive_supervisor_py
  i_nUltronRuntime_bootrun_ultron_py_429____systems_executive_sup["UltronRuntime.boot"] --> nsystems_executive_supervisor_py
  i_nUltronRuntime_shutdownrun_ultron_py_575____systems_executive["UltronRuntime.shutdown"] --> nsystems_executive_supervisor_py
  i_nLifecycleSupervisor_start_monitoringsystems_executive_superv["LifecycleSupervisor.start_monitoring"] --> nsystems_executive_supervisor_py
  i_nLifecycleSupervisor__monitoring_loopsystems_executive_superv["LifecycleSupervisor._monitoring_loop"] --> nsystems_executive_supervisor_py
  i_nLifecycleSupervisor__monitoring_loopsystems_executive_superv["LifecycleSupervisor._monitoring_loop"] --> nsystems_executive_supervisor_py
  i_nLifecycleSupervisor__monitoring_loopsystems_executive_superv["LifecycleSupervisor._monitoring_loop"] --> nsystems_executive_supervisor_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LifecycleSupervisor.start_monitoring` L86 -> `LifecycleSupervisor._scan_file_hashes` [CALL/LIVE_WIRED]
1. `LifecycleSupervisor.start_monitoring` L94 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `LifecycleSupervisor._monitoring_loop` L122 -> `LifecycleSupervisor._is_brain_shutting_down` [CALL/CONDITIONAL]
1. `LifecycleSupervisor._monitoring_loop` L126 -> `LifecycleSupervisor.detect_code_changes` [CALL/CONDITIONAL]
1. `LifecycleSupervisor._monitoring_loop` L127 -> `LifecycleSupervisor._is_brain_shutting_down` [CALL/CONDITIONAL]
1. `LifecycleSupervisor._monitoring_loop` L128 -> `LifecycleSupervisor._handle_detected_changes` [CALL/CONDITIONAL]
1. `LifecycleSupervisor._monitoring_loop` L131 -> `LifecycleSupervisor._is_brain_shutting_down` [CALL/CONDITIONAL]
1. `LifecycleSupervisor._monitoring_loop` L133 -> `LifecycleSupervisor._is_brain_shutting_down` [CALL/CONDITIONAL]
1. `LifecycleSupervisor._monitoring_loop` L142 -> `LifecycleSupervisor._process_diagnostic_report` [CALL/CONDITIONAL]
1. `LifecycleSupervisor._monitoring_loop` L145 -> `LifecycleSupervisor._is_brain_shutting_down` [CALL/CONDITIONAL]
1. `LifecycleSupervisor._monitoring_loop` L151 -> `LifecycleSupervisor._is_brain_shutting_down` [CALL/LIVE_WIRED]
1. `LifecycleSupervisor._handle_detected_changes` L244 -> `LifecycleSupervisor._is_brain_shutting_down` [CALL/LIVE_WIRED]
1. `LifecycleSupervisor._handle_detected_changes` L246 -> `LifecycleSupervisor.classify_change_impact` [CALL/LIVE_WIRED]
1. `LifecycleSupervisor._handle_detected_changes` L267 -> `LifecycleSupervisor._process_diagnostic_report` [CALL/LIVE_WIRED]

Error path: 16 handler(s) degrade silently (lines 144, 172, 200, 316, 391, 418, 425, 433, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *==========================================================================  UNIVERSE #1 BRAIN — PERSISTENT LIFECYCLE SUPERVISOR ========================================================================*.
- [INFERRED] Class-level contract: *Persistent post-boot Lifecycle Supervisor. Monitors code integrity, cognitive health, and state continuity.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 16 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 24 verified out-edge(s) and 28 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- Violations found in this file:
- **BROAD_EXCEPT x10** at systems/executive/supervisor.py:144, 172, 200, 316, 391, 418 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x4** at systems/executive/supervisor.py:316, 418, 425, 433 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **SILENT_EXCEPT_PASS x2** at systems/executive/supervisor.py:172, 200 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SLEEP x1** at systems/executive/supervisor.py:152 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x11 @ 275,276,277,278,279,280,281,282,299,302,446); BROAD_EXCEPT(x10 @ 144,172,200,316,391,418,425,433,440,547); SWALLOWED_RETURN_DEFAULT(x4 @ 316,418,425,433); SILENT_EXCEPT_PASS(x2 @ 172,200); SLEEP(x1 @ 152).
- Dead callables in this file: `LifecycleSupervisor._monitoring_loop` L118.
- 10 conditional wire(s) fire only under feature/config guards: LifecycleSupervisor._is_brain_shutting_down, LifecycleSupervisor.detect_code_changes, LifecycleSupervisor._is_brain_shutting_down, LifecycleSupervisor._handle_detected_changes, LifecycleSupervisor._is_brain_shutting_down.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `systems/executive/validator.py`

### Q1. WHAT IS IT?

- Path: `systems/executive/validator.py:1-75` (verified length 75 lines, 3172 bytes).
- Classes: `Validator` L6-74 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x3 (e.g. `Validator`); `systems/executive/validator.py` x1 (e.g. `Validator._is_destructive_action`).

Outgoing callees/channels: `CALL Validator._is_destructive_action` x1; `CALL ApprovedDecision` x1.

Evidence lines: `systems/executive/validator.py:20 -> systems/executive/validator.py:Validator._is_destructive_action`, `systems/executive/validator.py:28 -> models/cycle_models.py:ApprovedDecision`.

```mermaid
flowchart LR
  nValidator["Validator (L6-74)"]
  nValidator_validate_decision -->|"_is_destructive_action"| t_nValidatorValidator__is_destructive_action["Validator._is_destructive_action @systems/executive/validator.py"]
  nValidator_validate_decision -->|"ApprovedDecision"| t_nApprovedDecisionApprovedDecision["ApprovedDecision @models/cycle_models.py"]
  i_nExecutive___init__systems_executive_executive_py_295____syst["Executive.__init__"] --> nsystems_executive_validator_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2937["Executive._run_cycle_core"] --> nsystems_executive_validator_py
  i_nExecutive_request_decisionsystems_executive_executive_py_456["Executive.request_decision"] --> nsystems_executive_validator_py
  i_nValidator_validate_decisionsystems_executive_validator_py_20["Validator.validate_decision"] --> nsystems_executive_validator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `Validator.validate_decision` L20 -> `Validator._is_destructive_action` [CALL/LIVE_WIRED]
1. `Validator.validate_decision` L28 -> `ApprovedDecision` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Validator service enforces safety constraints and Brain Rules on decisions.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a single event-driven scheduler with priority queues, versus the current tick loop with nested subsystem calls.
- Canon anchor: Laws 4, 8, 9, 12, 13, 18 (continuous loop, arbitration) (`01 §2; 04 §1-4`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## Non-Python in-scope assets (C++ cores, YAML/JSON contracts)

These files are inside the mandated scope (`.cpp`, `.h`, core `.yaml/.json`). They carry no Python call graph, so wiring is proven by name reference from source instead.

### `systems/executive/data/persistent_session.json`

**Q1. WHAT IS IT?** `systems/executive/data/persistent_session.json:1-1` (88 bytes, 1 lines). Declaration count: 0. No class/function/key declaration matched, so the file is data or a header body.

**Q2. HOW IS IT WIRED?** Referenced by name at `run_ultron.py:107`, `run_ultron.py:109`, `run_ultron.py:134`, `run_ultron.py:193`, `run_ultron.py:198`, `systems/executive/executive.py:4716`, `systems/executive/executive.py:4722`, `systems/executive/executive.py:4723`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["systems/executive/data/persistent_session.json"]
  f -->|read| c["run_ultron.py"]
```

### `systems/executive/data/runtime_session.json`

**Q1. WHAT IS IT?** `systems/executive/data/runtime_session.json:1-11` (391 bytes, 11 lines). Declaration count: 9. Top declarations: key `session_id` L2, key `startup_time` L3, key `last_heartbeat` L4, key `shutdown_state` L5, key `shutdown_time` L6, key `previous_session_id` L7, key `previous_heartbeat` L8, key `offline_interval` L9, key `previous_shutdown_state` L10.

**Q2. HOW IS IT WIRED?** Referenced by name at `run_ultron.py:106`, `run_ultron.py:108`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["systems/executive/data/runtime_session.json"]
  f -->|read| c["run_ultron.py"]
```

