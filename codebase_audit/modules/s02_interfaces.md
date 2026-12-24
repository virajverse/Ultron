# Slice `s02_interfaces` — Interface Contracts

**Files in slice:** 4 | **Lines:** 783 | **Verified edges:** 1 | **Dead callables:** 2

**Canon anchor:** Laws 12, 13, 20 (coherent contracts, implementation independence) — `05 §2 boundary envelopes`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `interfaces/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `interfaces/brain_interfaces.py` | 80 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 3 | `interfaces/manipulator_interfaces.py` | 87 | 4 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 4 | `interfaces/system_interfaces.py` | 615 | 39 | 0 | 1 | 34 | 1 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
```


---

## `interfaces/__init__.py`

### Q1. WHAT IS IT?

- Path: `interfaces/__init__.py:1-1` (verified length 1 lines, 28 bytes).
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
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: an explicit port/adapter interface with runtime conformance tests, versus abstract-base-class typing alone.
- Canon anchor: Laws 12, 13, 20 (coherent contracts, implementation independence) (`05 §2 boundary envelopes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `interfaces/brain_interfaces.py`

### Q1. WHAT IS IT?

- Path: `interfaces/brain_interfaces.py:1-80` (verified length 80 lines, 2453 bytes).
- Classes: `IBrainPublicInterface` L16-79 (bases: ABC, 12 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIBrainPublicInterface["IBrainPublicInterface (L16-79)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Public Brain Interface as specified in Document 06.*.
- [INFERRED] The file is a interfaces module wired through 11 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: an explicit port/adapter interface with runtime conformance tests, versus abstract-base-class typing alone.
- Canon anchor: Laws 12, 13, 20 (coherent contracts, implementation independence) (`05 §2 boundary envelopes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `interfaces/manipulator_interfaces.py`

### Q1. WHAT IS IT?

Module docstring: *Canonical interfaces for Manipulator Organ and Actuator systems. Zero Runtime dependencies — pure abstract contracts.*

- Path: `interfaces/manipulator_interfaces.py:1-87` (verified length 87 lines, 2416 bytes).
- Classes: `IManipulatorOrgan` L10-36 (bases: ABC, 5 methods); `ITrajectoryEngine` L39-51 (bases: ABC, 1 methods); `IActuatorAdapter` L54-65 (bases: ABC, 2 methods); `IActuatorManager` L68-79 (bases: ABC, 2 methods).
- Owned state: module-level definitions only (4 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIManipulatorOrgan["IManipulatorOrgan (L10-36)"]
  nITrajectoryEngine["ITrajectoryEngine (L39-51)"]
  nIActuatorAdapter["IActuatorAdapter (L54-65)"]
  nIActuatorManager["IActuatorManager (L68-79)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Canonical interfaces for Manipulator Organ and Actuator systems. Zero Runtime dependencies — pure abstract contracts.*.
- [INFERRED] Class-level contract: *Primary control and execution interface for the Manipulator Organ.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: an explicit port/adapter interface with runtime conformance tests, versus abstract-base-class typing alone.
- Canon anchor: Laws 12, 13, 20 (coherent contracts, implementation independence) (`05 §2 boundary envelopes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `interfaces/system_interfaces.py`

### Q1. WHAT IS IT?

- Path: `interfaces/system_interfaces.py:1-615` (verified length 615 lines, 18801 bytes).
- Classes: `InvalidLifecycleTransitionError` L28-30 (bases: Exception, 0 methods); `IClockProvider` L33-37 (bases: ABC, 1 methods); `ICognitiveSystem` L40-92 (bases: ABC, 8 methods); `IPerceptionSystem` L94-116 (bases: ICognitiveSystem, 5 methods); `IAttentionSystem` L118-154 (bases: ICognitiveSystem, 6 methods); `IFocusSelectionStrategy` L157-164 (bases: ABC, 1 methods); `IScheduler` L167-174 (bases: ABC, 2 methods); `IWorkingMemorySystem` L177-195 (bases: ICognitiveSystem, 4 methods); `ILongTermMemorySystem` L197-204 (bases: ICognitiveSystem, 2 methods); `IWorldModelSystem` L206-217 (bases: ICognitiveSystem, 3 methods); `IPredictionSystem` L219-222 (bases: ICognitiveSystem, 1 methods); `IGoalSystem` L224-227 (bases: ICognitiveSystem, 1 methods).
- Owned state: module-level definitions only (39 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 34, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/perception/system.py` x19 (e.g. `InvalidLifecycleTransitionError`); `systems/attention/system.py` x3 (e.g. `InvalidLifecycleTransitionError`); `systems/perception/pipeline/builder.py` x3 (e.g. `IObjectBuilder.build_object`); `systems/perception/pipeline/vision.py` x3 (e.g. `IDetectorRegistry.get_detector`); `systems/executive/executive.py` x2 (e.g. `InvalidLifecycleTransitionError`); `interfaces/system_interfaces.py` x1 (e.g. `ICognitiveSystem.get_health_status`); `systems/executive/lifecycle_manager.py` x1 (e.g. `InvalidLifecycleTransitionError`); `systems/long_term_memory/system.py` x1 (e.g. `InvalidLifecycleTransitionError`); `Runtime/core/state_machine.py` x1 (e.g. `InvalidLifecycleTransitionError`).

Outgoing callees/channels: `CALL ICognitiveSystem.get_health_status` x1.

Evidence lines: `interfaces/system_interfaces.py:79 -> interfaces/system_interfaces.py:ICognitiveSystem.get_health_status`.

```mermaid
flowchart LR
  nInvalidLifecycleTransitionError["InvalidLifecycleTransitionError (L28-30)"]
  nIClockProvider["IClockProvider (L33-37)"]
  nICognitiveSystem["ICognitiveSystem (L40-92)"]
  nIPerceptionSystem["IPerceptionSystem (L94-116)"]
  nIAttentionSystem["IAttentionSystem (L118-154)"]
  nIFocusSelectionStrategy["IFocusSelectionStrategy (L157-164)"]
  nIScheduler["IScheduler (L167-174)"]
  nIWorkingMemorySystem["IWorkingMemorySystem (L177-195)"]
  nILongTermMemorySystem["ILongTermMemorySystem (L197-204)"]
  nIWorldModelSystem["IWorldModelSystem (L206-217)"]
  nIPredictionSystem["IPredictionSystem (L219-222)"]
  nIGoalSystem["IGoalSystem (L224-227)"]
  nIValueSystem["IValueSystem (L229-245)"]
  nILearningSystem["ILearningSystem (L247-266)"]
  nICognitiveSystem_get_resource_status -.->|"get_health_status"| t_nICognitiveSystemICognitiveSystem_get_health_status["ICognitiveSystem.get_health_status @interfaces/system_interfaces.py"]
  i_nICognitiveSystem_get_resource_statusinterfaces_system_interf["ICognitiveSystem.get_resource_status"] --> ninterfaces_system_interfaces_py
  i_nAttentionSystem__transition_tosystems_attention_system_py_10["AttentionSystem._transition_to"] --> ninterfaces_system_interfaces_py
  i_nAttentionSystem_initializesystems_attention_system_py_113___["AttentionSystem.initialize"] --> ninterfaces_system_interfaces_py
  i_nAttentionSystem_focussystems_attention_system_py_489____inte["AttentionSystem.focus"] --> ninterfaces_system_interfaces_py
  i_nExecutive_register_subsystemsystems_executive_executive_py_8["Executive.register_subsystem"] --> ninterfaces_system_interfaces_py
  i_nExecutive_register_subsystemsystems_executive_executive_py_9["Executive.register_subsystem"] --> ninterfaces_system_interfaces_py
  i_nLifecycleManager_transition_tosystems_executive_lifecycle_ma["LifecycleManager.transition_to"] --> ninterfaces_system_interfaces_py
  i_nLongTermMemorySystem__transition_tosystems_long_term_memory_["LongTermMemorySystem._transition_to"] --> ninterfaces_system_interfaces_py
  i_nSceneBuilder_construct_scenesystems_perception_pipeline_buil["SceneBuilder.construct_scene"] --> ninterfaces_system_interfaces_py
  i_nSceneBuilder_construct_scenesystems_perception_pipeline_buil["SceneBuilder.construct_scene"] --> ninterfaces_system_interfaces_py
  i_nSceneBuilder_construct_scenesystems_perception_pipeline_buil["SceneBuilder.construct_scene"] --> ninterfaces_system_interfaces_py
  i_nVisionPipeline_process_framesystems_perception_pipeline_visi["VisionPipeline.process_frame"] --> ninterfaces_system_interfaces_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ICognitiveSystem.get_resource_status` L79 -> `ICognitiveSystem.get_health_status` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 86)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Raised when a subsystem performs an illegal state transition.*.
- [INFERRED] The file is a interfaces module wired through 66 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 34 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: an explicit port/adapter interface with runtime conformance tests, versus abstract-base-class typing alone.
- Canon anchor: Laws 12, 13, 20 (coherent contracts, implementation independence) (`05 §2 boundary envelopes`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at interfaces/system_interfaces.py:86 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 86).
- Dead callables in this file: `IWorkingMemorySystem.get_summary` L186, `IWorkingMemorySystem.get_active_items` L192.
- 1 conditional wire(s) fire only under feature/config guards: ICognitiveSystem.get_health_status.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.

