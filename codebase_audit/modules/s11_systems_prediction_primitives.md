# Slice `s11_systems_prediction_primitives` — Prediction + Primitives

**Files in slice:** 28 | **Lines:** 2959 | **Verified edges:** 130 | **Dead callables:** 77

**Canon anchor:** Laws 8, 18 (continuous prediction, horizon decay) — `04 §1 prediction`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/prediction/__init__.py` | 29 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/prediction/budget_manager.py` | 21 | 1 | 0 | 2 | 1 | 0 | AST_FULL_SCAN |
| 3 | `systems/prediction/cache.py` | 53 | 1 | 0 | 2 | 5 | 0 | AST_FULL_SCAN |
| 4 | `systems/prediction/confidence_engine.py` | 24 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 5 | `systems/prediction/episodic_simulator.py` | 235 | 3 | 0 | 1 | 4 | 2 | AST_FULL_SCAN |
| 6 | `systems/prediction/exceptions.py` | 11 | 3 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 7 | `systems/prediction/history.py` | 33 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 8 | `systems/prediction/hooks_registry.py` | 73 | 1 | 0 | 0 | 2 | 12 | AST_FULL_SCAN |
| 9 | `systems/prediction/interfaces.py` | 225 | 13 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 10 | `systems/prediction/models.py` | 235 | 17 | 0 | 1 | 60 | 0 | AST_FULL_SCAN |
| 11 | `systems/prediction/pipeline.py` | 118 | 1 | 0 | 7 | 2 | 4 | AST_FULL_SCAN |
| 12 | `systems/prediction/predictors/__init__.py` | 4 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 13 | `systems/prediction/predictors/base.py` | 5 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 14 | `systems/prediction/predictors/device.py` | 59 | 1 | 0 | 5 | 1 | 1 | AST_FULL_SCAN |
| 15 | `systems/prediction/predictors/environment.py` | 50 | 1 | 0 | 5 | 1 | 0 | AST_FULL_SCAN |
| 16 | `systems/prediction/predictors/human.py` | 555 | 4 | 2 | 17 | 14 | 0 | AST_FULL_SCAN |
| 17 | `systems/prediction/predictors/motion.py` | 135 | 1 | 0 | 6 | 2 | 0 | AST_FULL_SCAN |
| 18 | `systems/prediction/predictors/registry.py` | 27 | 1 | 0 | 0 | 10 | 0 | AST_FULL_SCAN |
| 19 | `systems/prediction/predictors/relationship.py` | 122 | 1 | 0 | 6 | 2 | 0 | AST_FULL_SCAN |
| 20 | `systems/prediction/predictors/state.py` | 86 | 1 | 0 | 5 | 2 | 0 | AST_FULL_SCAN |
| 21 | `systems/prediction/queue_manager.py` | 137 | 1 | 0 | 4 | 4 | 9 | AST_FULL_SCAN |
| 22 | `systems/prediction/statistics.py` | 67 | 1 | 0 | 2 | 2 | 0 | AST_FULL_SCAN |
| 23 | `systems/prediction/system.py` | 432 | 1 | 0 | 66 | 11 | 12 | AST_FULL_SCAN |
| 24 | `systems/prediction/theory_of_mind/__init__.py` | 10 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 25 | `systems/prediction/theory_of_mind/belief_tracker.py` | 60 | 2 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 26 | `systems/prediction/timeline_builder.py` | 24 | 1 | 0 | 1 | 1 | 0 | AST_FULL_SCAN |
| 27 | `systems/prediction/validation_engine.py` | 113 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 28 | `systems/primitives/__init__.py` | 16 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
```


---

## `systems/prediction/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/__init__.py:1-29` (verified length 29 lines, 1598 bytes).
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
- [INFERRED] The file is a systems module wired through 32 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/prediction/budget_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/budget_manager.py:1-21` (verified length 21 lines, 1021 bytes).
- Classes: `PredictionBudgetManager` L6-21 (bases: IPredictionBudgetManager, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x1 (e.g. `PredictionBudgetManager`).

Outgoing callees/channels: `CALL PredictionBudgetExceededError` x2.

Evidence lines: `systems/prediction/budget_manager.py:13 -> systems/prediction/exceptions.py:PredictionBudgetExceededError`, `systems/prediction/budget_manager.py:19 -> systems/prediction/exceptions.py:PredictionBudgetExceededError`.

```mermaid
flowchart LR
  nPredictionBudgetManager["PredictionBudgetManager (L6-21)"]
  nPredictionBudgetManager_check_budget -->|"PredictionBudgetExceededError"| t_nPredictionBudgetExceededErrorPredictionBudgetExceededError["PredictionBudgetExceededError @systems/prediction/exceptions.py"]
  i_nPredictionSystem_initializesystems_prediction_system_py_89__["PredictionSystem.initialize"] --> nsystems_prediction_budget_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PredictionBudgetManager.check_budget` L13 -> `PredictionBudgetExceededError` [CALL/LIVE_WIRED]
1. `PredictionBudgetManager.check_budget` L19 -> `PredictionBudgetExceededError` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Resource budget manager assessing execution limits on latency, CPU and memory.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PredictionBudgetManager.check_budget` L8.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/cache.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/cache.py:1-53` (verified length 53 lines, 2636 bytes).
- Classes: `PredictionCache` L6-53 (bases: IPredictionCache, 5 methods).
- Owned state: instance attributes `PredictionCache._max_size` L9, `PredictionCache._cache` L10, `PredictionCache._access_order` L11, `PredictionCache._lock` L12
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x3 (e.g. `PredictionCache.__init__`); `systems/prediction/cache.py` x2 (e.g. `PredictionCache._generate_key`).

Outgoing callees/channels: `CALL PredictionCache._generate_key` x2.

Evidence lines: `systems/prediction/cache.py:26 -> systems/prediction/cache.py:PredictionCache._generate_key`, `systems/prediction/cache.py:38 -> systems/prediction/cache.py:PredictionCache._generate_key`.

```mermaid
flowchart LR
  nPredictionCache["PredictionCache (L6-53)"]
  nPredictionCache_get -->|"_generate_key"| t_nPredictionCachePredictionCache__generate_key["PredictionCache._generate_key @systems/prediction/cache.py"]
  nPredictionCache_set -->|"_generate_key"| t_nPredictionCachePredictionCache__generate_key["PredictionCache._generate_key @systems/prediction/cache.py"]
  i_nPredictionCache_getsystems_prediction_cache_py_26____systems["PredictionCache.get"] --> nsystems_prediction_cache_py
  i_nPredictionCache_setsystems_prediction_cache_py_38____systems["PredictionCache.set"] --> nsystems_prediction_cache_py
  i_nPredictionSystem_initializesystems_prediction_system_py_86__["PredictionSystem.initialize"] --> nsystems_prediction_cache_py
  i_nPredictionSystem_initializesystems_prediction_system_py_86__["PredictionSystem.initialize"] --> nsystems_prediction_cache_py
  i_nPredictionSystem_shutdownsystems_prediction_system_py_154___["PredictionSystem.shutdown"] --> nsystems_prediction_cache_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PredictionCache.get` L26 -> `PredictionCache._generate_key` [CALL/LIVE_WIRED]
1. `PredictionCache.set` L38 -> `PredictionCache._generate_key` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe, size-bounded query cache implementing LRU replacement logic.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PredictionCache.get` L23, `PredictionCache.set` L35.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/confidence_engine.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/confidence_engine.py:1-24` (verified length 24 lines, 1008 bytes).
- Classes: `ConfidenceEngine` L5-24 (bases: IConfidenceEngine, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x2 (e.g. `ConfidenceEngine`).

```mermaid
flowchart LR
  nConfidenceEngine["ConfidenceEngine (L5-24)"]
  i_nPredictionSystem___init__systems_prediction_system_py_44____["PredictionSystem.__init__"] --> nsystems_prediction_confidence_engine_py
  i_nPredictionSystem__build_empty_fallback_resultsystems_predict["PredictionSystem._build_empty_fallback_result"] --> nsystems_prediction_confidence_engine_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Fuses evidence confidence and decays probabilities over future timelines.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/prediction/episodic_simulator.py`

### Q1. WHAT IS IT?

Module docstring: *EpisodicSimulator — Multi-Step Future Scenario Simulator ======================================================== Simulates cohesive, temporal episodic scenarios projecting future world states (S_{t+1*

- Path: `systems/prediction/episodic_simulator.py:1-235` (verified length 235 lines, 9789 bytes).
- Classes: `SimulatedEpisodeStep` L33-41 (bases: object, 0 methods); `SimulatedEpisode` L45-60 (bases: object, 1 methods); `EpisodicSimulator` L63-235 (bases: object, 4 methods).
- Owned state: instance attributes `EpisodicSimulator.registry` L74, `EpisodicSimulator.world_model` L75, `EpisodicSimulator.decay_rate` L76, `EpisodicSimulator.max_horizon_steps` L84
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x3 (e.g. `EpisodicSimulator.__init__`); `systems/prediction/episodic_simulator.py` x1 (e.g. `EpisodicSimulator.compute_adaptive_horizon`).

Outgoing callees/channels: `CALL EpisodicSimulator.compute_adaptive_horizon` x1.

Evidence lines: `systems/prediction/episodic_simulator.py:127 -> systems/prediction/episodic_simulator.py:EpisodicSimulator.compute_adaptive_horizon`.

```mermaid
flowchart LR
  nSimulatedEpisodeStep["SimulatedEpisodeStep (L33-41)"]
  nSimulatedEpisode["SimulatedEpisode (L45-60)"]
  nEpisodicSimulator["EpisodicSimulator (L63-235)"]
  nEpisodicSimulator_simulate_episode -->|"compute_adaptive_horizon"| t_nEpisodicSimulatorEpisodicSimulator_compute_adaptive_horizon["EpisodicSimulator.compute_adaptive_horizon @systems/prediction/episodic_simulator.py"]
  i_nEpisodicSimulator_simulate_episodesystems_prediction_episodi["EpisodicSimulator.simulate_episode"] --> nsystems_prediction_episodic_simulator_py
  i_nPredictionSystem_initializesystems_prediction_system_py_118_["PredictionSystem.initialize"] --> nsystems_prediction_episodic_simulator_py
  i_nPredictionSystem_initializesystems_prediction_system_py_118_["PredictionSystem.initialize"] --> nsystems_prediction_episodic_simulator_py
  i_nPredictionSystem_predictsystems_prediction_system_py_297____["PredictionSystem.predict"] --> nsystems_prediction_episodic_simulator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EpisodicSimulator.simulate_episode` L127 -> `EpisodicSimulator.compute_adaptive_horizon` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 122)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *EpisodicSimulator — Multi-Step Future Scenario Simulator ======================================================== Simulates cohesive, temporal episodic scenarios projecting future world states (S_{t+1*.
- [INFERRED] Class-level contract: *A single discrete temporal step in the projected episodic trajectory.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/prediction/episodic_simulator.py:122 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/prediction/episodic_simulator.py:122 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 122); BROAD_EXCEPT(x1 @ 122).
- Dead callables in this file: `SimulatedEpisode.get_final_state` L56, `EpisodicSimulator.tune_simulator` L81.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/exceptions.py:1-11` (verified length 11 lines, 398 bytes).
- Classes: `PredictionError` L1-3 (bases: Exception, 0 methods); `PredictionBudgetExceededError` L5-7 (bases: PredictionError, 0 methods); `PredictionTimeoutError` L9-11 (bases: PredictionError, 0 methods).
- Owned state: module-level definitions only (3 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/budget_manager.py` x2 (e.g. `PredictionBudgetExceededError`).

```mermaid
flowchart LR
  nPredictionError["PredictionError (L1-3)"]
  nPredictionBudgetExceededError["PredictionBudgetExceededError (L5-7)"]
  nPredictionTimeoutError["PredictionTimeoutError (L9-11)"]
  i_nPredictionBudgetManager_check_budgetsystems_prediction_budge["PredictionBudgetManager.check_budget"] --> nsystems_prediction_exceptions_py
  i_nPredictionBudgetManager_check_budgetsystems_prediction_budge["PredictionBudgetManager.check_budget"] --> nsystems_prediction_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception for all Prediction Engine operations.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/prediction/history.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/history.py:1-33` (verified length 33 lines, 1364 bytes).
- Classes: `PredictionHistory` L6-33 (bases: IPredictionHistory, 4 methods).
- Owned state: instance attributes `PredictionHistory._capacity` L9, `PredictionHistory._results` L10, `PredictionHistory._sessions` L11, `PredictionHistory._lock` L12
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x2 (e.g. `PredictionHistory.__init__`).

```mermaid
flowchart LR
  nPredictionHistory["PredictionHistory (L6-33)"]
  i_nPredictionSystem_initializesystems_prediction_system_py_87__["PredictionSystem.initialize"] --> nsystems_prediction_history_py
  i_nPredictionSystem_initializesystems_prediction_system_py_87__["PredictionSystem.initialize"] --> nsystems_prediction_history_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe circular ring buffer keeping a maximum of 100 recent entries.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PredictionHistory.append` L14, `PredictionHistory.get_recent` L27, `PredictionHistory.get_recent_sessions` L31.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/hooks_registry.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/hooks_registry.py:1-73` (verified length 73 lines, 3086 bytes).
- Classes: `PredictionHooksRegistry` L5-73 (bases: IPredictionHooksRegistry, 13 methods).
- Owned state: instance attributes `PredictionHooksRegistry.before_prediction_callbacks` L8, `PredictionHooksRegistry.after_prediction_callbacks` L9, `PredictionHooksRegistry.before_candidate_callbacks` L10, `PredictionHooksRegistry.after_candidate_callbacks` L11, `PredictionHooksRegistry.before_validation_callbacks` L12, `PredictionHooksRegistry.after_validation_callbacks` L13
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x2 (e.g. `PredictionHooksRegistry.__init__`).

```mermaid
flowchart LR
  nPredictionHooksRegistry["PredictionHooksRegistry (L5-73)"]
  i_nPredictionSystem___init__systems_prediction_system_py_37____["PredictionSystem.__init__"] --> nsystems_prediction_hooks_registry_py
  i_nPredictionSystem___init__systems_prediction_system_py_37____["PredictionSystem.__init__"] --> nsystems_prediction_hooks_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 12 handler(s) degrade silently (lines 37, 44, 51, 58, 65, 72)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Registry coordinating before/after lifecycle triggers across the prediction cycle.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 12 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x6** at systems/prediction/hooks_registry.py:37, 44, 51, 58, 65, 72 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x6** at systems/prediction/hooks_registry.py:37, 44, 51, 58, 65, 72 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x6 @ 37,44,51,58,65,72); BROAD_EXCEPT(x6 @ 37,44,51,58,65,72).
- Dead callables in this file: `PredictionHooksRegistry.register_before_prediction` L15, `PredictionHooksRegistry.register_after_prediction` L18, `PredictionHooksRegistry.register_before_candidate` L21, `PredictionHooksRegistry.register_after_candidate` L24, `PredictionHooksRegistry.register_before_validation` L27, `PredictionHooksRegistry.register_after_validation` L30, `PredictionHooksRegistry.trigger_before_prediction` L33, `PredictionHooksRegistry.trigger_after_prediction` L40, `PredictionHooksRegistry.trigger_before_candidate` L47, `PredictionHooksRegistry.trigger_after_candidate` L54.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 12 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/interfaces.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/interfaces.py:1-225` (verified length 225 lines, 7862 bytes).
- Classes: `IPredictor` L16-27 (bases: ABC, 2 methods); `IPredictorRegistry` L29-49 (bases: ABC, 4 methods); `IPredictionHook` L51-60 (bases: ABC, 2 methods); `IPredictionHooksRegistry` L62-86 (bases: ABC, 6 methods); `IPredictionPipeline` L88-93 (bases: ABC, 1 methods); `IPredictionQueueManager` L95-110 (bases: ABC, 3 methods); `IPredictionSystem` L114-163 (bases: CanonicalIPredictionSystem,ABC, 9 methods); `ITimelineBuilder` L165-170 (bases: ABC, 1 methods); `IConfidenceEngine` L172-177 (bases: ABC, 1 methods); `IValidationEngine` L179-184 (bases: ABC, 1 methods); `IPredictionCache` L186-201 (bases: ABC, 3 methods); `IPredictionHistory` L203-218 (bases: ABC, 3 methods).
- Owned state: module-level definitions only (13 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIPredictor["IPredictor (L16-27)"]
  nIPredictorRegistry["IPredictorRegistry (L29-49)"]
  nIPredictionHook["IPredictionHook (L51-60)"]
  nIPredictionHooksRegistry["IPredictionHooksRegistry (L62-86)"]
  nIPredictionPipeline["IPredictionPipeline (L88-93)"]
  nIPredictionQueueManager["IPredictionQueueManager (L95-110)"]
  nIPredictionSystem["IPredictionSystem (L114-163)"]
  nITimelineBuilder["ITimelineBuilder (L165-170)"]
  nIConfidenceEngine["IConfidenceEngine (L172-177)"]
  nIValidationEngine["IValidationEngine (L179-184)"]
  nIPredictionCache["IPredictionCache (L186-201)"]
  nIPredictionHistory["IPredictionHistory (L203-218)"]
  nIPredictionBudgetManager["IPredictionBudgetManager (L220-225)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract Base Class for all pluggable prediction modules.*.
- [INFERRED] The file is a systems module wired through 10 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/prediction/models.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/models.py:1-235` (verified length 235 lines, 8331 bytes).
- Classes: `PredictionState` L8-16 (bases: Enum, 0 methods); `PredictionBudget` L19-30 (bases: object, 0 methods); `PredictionConstraints` L33-40 (bases: object, 0 methods); `PredictionOptions` L43-50 (bases: object, 0 methods); `PredictionSeed` L53-58 (bases: object, 0 methods); `PredictionConfig` L61-74 (bases: object, 0 methods); `PredictionContext` L77-85 (bases: object, 0 methods); `PredictionRequest` L88-98 (bases: object, 0 methods); `PredictionConfidence` L101-108 (bases: object, 0 methods); `PredictionEvent` L111-120 (bases: object, 0 methods); `PredictionTimeline` L123-134 (bases: object, 1 methods); `PredictionExplanation` L137-143 (bases: object, 0 methods).
- Owned state: module-level definitions only (17 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 60, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x14 (e.g. `PredictionConfig`); `systems/prediction/pipeline.py` x7 (e.g. `PredictionExplanation`); `systems/prediction/predictors/human.py` x6 (e.g. `PredictionEvent`); `systems/prediction/predictors/device.py` x5 (e.g. `PredictionEvent`); `systems/prediction/predictors/environment.py` x5 (e.g. `PredictionEvent`); `systems/prediction/predictors/motion.py` x5 (e.g. `PredictionEvent`); `systems/prediction/predictors/relationship.py` x5 (e.g. `PredictionEvent`); `systems/prediction/predictors/state.py` x5 (e.g. `PredictionEvent`); `systems/executive/executive.py` x3 (e.g. `PredictionResult`); `systems/prediction/statistics.py` x2 (e.g. `PredictionStatistics`).

Outgoing callees/channels: `CALL RankedAlternative` x1.

Evidence lines: `systems/prediction/models.py:202 -> models/cycle_models.py:RankedAlternative`.

```mermaid
flowchart LR
  nPredictionState["PredictionState (L8-16)"]
  nPredictionBudget["PredictionBudget (L19-30)"]
  nPredictionConstraints["PredictionConstraints (L33-40)"]
  nPredictionOptions["PredictionOptions (L43-50)"]
  nPredictionSeed["PredictionSeed (L53-58)"]
  nPredictionConfig["PredictionConfig (L61-74)"]
  nPredictionContext["PredictionContext (L77-85)"]
  nPredictionRequest["PredictionRequest (L88-98)"]
  nPredictionConfidence["PredictionConfidence (L101-108)"]
  nPredictionEvent["PredictionEvent (L111-120)"]
  nPredictionTimeline["PredictionTimeline (L123-134)"]
  nPredictionExplanation["PredictionExplanation (L137-143)"]
  nPredictionCandidate["PredictionCandidate (L146-155)"]
  nPredictionMetadata["PredictionMetadata (L158-165)"]
  nPredictionResult_ranked_alternatives -->|"RankedAlternative"| t_nRankedAlternativeRankedAlternative["RankedAlternative @models/cycle_models.py"]
  i_nCognitiveOrchestrator_run_oncesystems_executive_cognitive_or["CognitiveOrchestrator.run_once"] --> nsystems_prediction_models_py
  i_nExecutive___init__systems_executive_executive_py_525____syst["Executive.__init__"] --> nsystems_prediction_models_py
  i_nExecutive_request_decisionsystems_executive_executive_py_452["Executive.request_decision"] --> nsystems_prediction_models_py
  i_nExecutive_request_decisionsystems_executive_executive_py_452["Executive.request_decision"] --> nsystems_prediction_models_py
  i_nPredictionPipeline_execute_pipelinesystems_prediction_pipeli["PredictionPipeline.execute_pipeline"] --> nsystems_prediction_models_py
  i_nPredictionPipeline_execute_pipelinesystems_prediction_pipeli["PredictionPipeline.execute_pipeline"] --> nsystems_prediction_models_py
  i_nPredictionPipeline_execute_pipelinesystems_prediction_pipeli["PredictionPipeline.execute_pipeline"] --> nsystems_prediction_models_py
  i_nPredictionPipeline_execute_pipelinesystems_prediction_pipeli["PredictionPipeline.execute_pipeline"] --> nsystems_prediction_models_py
  i_nPredictionPipeline_execute_pipelinesystems_prediction_pipeli["PredictionPipeline.execute_pipeline"] --> nsystems_prediction_models_py
  i_nPredictionPipeline_execute_pipelinesystems_prediction_pipeli["PredictionPipeline.execute_pipeline"] --> nsystems_prediction_models_py
  i_nPredictionPipeline_execute_pipelinesystems_prediction_pipeli["PredictionPipeline.execute_pipeline"] --> nsystems_prediction_models_py
  i_nDevicePredictor_predict_candidatessystems_prediction_predict["DevicePredictor.predict_candidates"] --> nsystems_prediction_models_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PredictionResult.ranked_alternatives` L202 -> `RankedAlternative` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Allocated computational resources for a single prediction run.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 60 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PredictionTimeline.with_horizon` L131, `PredictionResult.ranked_alternatives` L199, `PredictionResult.dominant_possibility` L210, `PredictionSession.cancel` L233.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/pipeline.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/pipeline.py:1-118` (verified length 118 lines, 5722 bytes).
- Classes: `PredictionPipeline` L11-118 (bases: IPredictionPipeline, 2 methods).
- Owned state: instance attributes `PredictionPipeline._timeline_builder` L14, `PredictionPipeline._confidence_engine` L15, `PredictionPipeline._budget_manager` L16, `PredictionPipeline._hooks_registry` L17
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x2 (e.g. `PredictionPipeline.__init__`).

Outgoing callees/channels: `CALL PredictionExplanation` x2; `CALL PredictionCandidate` x1; `CALL PredictionTimeline` x1; `CALL PredictionConfidence` x1; `CALL PredictionMetadata` x1; `CALL PredictionResult` x1.

Evidence lines: `systems/prediction/pipeline.py:77 -> systems/prediction/models.py:PredictionExplanation`, `systems/prediction/pipeline.py:85 -> systems/prediction/models.py:PredictionCandidate`, `systems/prediction/pipeline.py:89 -> systems/prediction/models.py:PredictionTimeline`, `systems/prediction/pipeline.py:90 -> systems/prediction/models.py:PredictionConfidence`, `systems/prediction/pipeline.py:91 -> systems/prediction/models.py:PredictionExplanation`, `systems/prediction/pipeline.py:96 -> systems/prediction/models.py:PredictionMetadata`, `systems/prediction/pipeline.py:106 -> systems/prediction/models.py:PredictionResult`.

```mermaid
flowchart LR
  nPredictionPipeline["PredictionPipeline (L11-118)"]
  nPredictionPipeline_execute_pipeline -.->|"PredictionExplanation"| t_nPredictionExplanationPredictionExplanation["PredictionExplanation @systems/prediction/models.py"]
  nPredictionPipeline_execute_pipeline -.->|"PredictionCandidate"| t_nPredictionCandidatePredictionCandidate["PredictionCandidate @systems/prediction/models.py"]
  nPredictionPipeline_execute_pipeline -.->|"PredictionTimeline"| t_nPredictionTimelinePredictionTimeline["PredictionTimeline @systems/prediction/models.py"]
  nPredictionPipeline_execute_pipeline -.->|"PredictionConfidence"| t_nPredictionConfidencePredictionConfidence["PredictionConfidence @systems/prediction/models.py"]
  nPredictionPipeline_execute_pipeline -->|"PredictionMetadata"| t_nPredictionMetadataPredictionMetadata["PredictionMetadata @systems/prediction/models.py"]
  nPredictionPipeline_execute_pipeline -->|"PredictionResult"| t_nPredictionResultPredictionResult["PredictionResult @systems/prediction/models.py"]
  i_nPredictionSystem_initializesystems_prediction_system_py_92__["PredictionSystem.initialize"] --> nsystems_prediction_pipeline_py
  i_nPredictionSystem_initializesystems_prediction_system_py_92__["PredictionSystem.initialize"] --> nsystems_prediction_pipeline_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PredictionPipeline.execute_pipeline` L77 -> `PredictionExplanation` [CALL/CONDITIONAL]
1. `PredictionPipeline.execute_pipeline` L85 -> `PredictionCandidate` [CALL/CONDITIONAL]
1. `PredictionPipeline.execute_pipeline` L89 -> `PredictionTimeline` [CALL/CONDITIONAL]
1. `PredictionPipeline.execute_pipeline` L90 -> `PredictionConfidence` [CALL/CONDITIONAL]
1. `PredictionPipeline.execute_pipeline` L91 -> `PredictionExplanation` [CALL/CONDITIONAL]
1. `PredictionPipeline.execute_pipeline` L96 -> `PredictionMetadata` [CALL/LIVE_WIRED]
1. `PredictionPipeline.execute_pipeline` L106 -> `PredictionResult` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 57, 80)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Executes prediction algorithms, calculates timelines and confidence decay, and handles budget fallbacks.*.
- [INFERRED] The file is a systems module wired through 9 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 7 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x2** at systems/prediction/pipeline.py:57, 80 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x2** at systems/prediction/pipeline.py:57, 80 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x2 @ 57,80); BROAD_EXCEPT(x2 @ 57,80).
- Dead callables in this file: `PredictionPipeline.execute_pipeline` L19.
- 5 conditional wire(s) fire only under feature/config guards: PredictionExplanation, PredictionCandidate, PredictionTimeline, PredictionConfidence, PredictionExplanation.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/predictors/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/predictors/__init__.py:1-4` (verified length 4 lines, 180 bytes).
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
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/prediction/predictors/base.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/predictors/base.py:1-5` (verified length 5 lines, 156 bytes).
- Classes: `BasePredictor` L3-5 (bases: IPredictor, 0 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBasePredictor["BasePredictor (L3-5)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract base class for all pluggable predictors.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/prediction/predictors/device.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/predictors/device.py:1-59` (verified length 59 lines, 2068 bytes).
- Classes: `DevicePredictor` L9-59 (bases: BasePredictor, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x1 (e.g. `DevicePredictor`).

Outgoing callees/channels: `CALL PredictionEvent` x1; `CALL PredictionTimeline` x1; `CALL PredictionExplanation` x1; `CALL PredictionCandidate` x1; `CALL PredictionConfidence` x1.

Evidence lines: `systems/prediction/predictors/device.py:26 -> systems/prediction/models.py:PredictionEvent`, `systems/prediction/predictors/device.py:36 -> systems/prediction/models.py:PredictionTimeline`, `systems/prediction/predictors/device.py:41 -> systems/prediction/models.py:PredictionExplanation`, `systems/prediction/predictors/device.py:46 -> systems/prediction/models.py:PredictionCandidate`, `systems/prediction/predictors/device.py:51 -> systems/prediction/models.py:PredictionConfidence`.

```mermaid
flowchart LR
  nDevicePredictor["DevicePredictor (L9-59)"]
  nDevicePredictor_predict_candidates -->|"PredictionEvent"| t_nPredictionEventPredictionEvent["PredictionEvent @systems/prediction/models.py"]
  nDevicePredictor_predict_candidates -->|"PredictionTimeline"| t_nPredictionTimelinePredictionTimeline["PredictionTimeline @systems/prediction/models.py"]
  nDevicePredictor_predict_candidates -->|"PredictionExplanation"| t_nPredictionExplanationPredictionExplanation["PredictionExplanation @systems/prediction/models.py"]
  nDevicePredictor_predict_candidates -->|"PredictionCandidate"| t_nPredictionCandidatePredictionCandidate["PredictionCandidate @systems/prediction/models.py"]
  nDevicePredictor_predict_candidates -->|"PredictionConfidence"| t_nPredictionConfidencePredictionConfidence["PredictionConfidence @systems/prediction/models.py"]
  i_nPredictionSystem_initializesystems_prediction_system_py_113_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_device_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DevicePredictor.predict_candidates` L26 -> `PredictionEvent` [CALL/LIVE_WIRED]
1. `DevicePredictor.predict_candidates` L36 -> `PredictionTimeline` [CALL/LIVE_WIRED]
1. `DevicePredictor.predict_candidates` L41 -> `PredictionExplanation` [CALL/LIVE_WIRED]
1. `DevicePredictor.predict_candidates` L46 -> `PredictionCandidate` [CALL/LIVE_WIRED]
1. `DevicePredictor.predict_candidates` L51 -> `PredictionConfidence` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 21)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Predicts device capacity, CPU load limits, and system resources allocations (RC-14 FIX).*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 5 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/prediction/predictors/device.py:21 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 21).
- Dead callables in this file: `DevicePredictor.predictor_name` L12, `DevicePredictor.predict_candidates` L15.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/predictors/environment.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/predictors/environment.py:1-50` (verified length 50 lines, 1817 bytes).
- Classes: `EnvironmentPredictor` L9-50 (bases: BasePredictor, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x1 (e.g. `EnvironmentPredictor`).

Outgoing callees/channels: `CALL PredictionEvent` x1; `CALL PredictionTimeline` x1; `CALL PredictionExplanation` x1; `CALL PredictionCandidate` x1; `CALL PredictionConfidence` x1.

Evidence lines: `systems/prediction/predictors/environment.py:17 -> systems/prediction/models.py:PredictionEvent`, `systems/prediction/predictors/environment.py:27 -> systems/prediction/models.py:PredictionTimeline`, `systems/prediction/predictors/environment.py:32 -> systems/prediction/models.py:PredictionExplanation`, `systems/prediction/predictors/environment.py:37 -> systems/prediction/models.py:PredictionCandidate`, `systems/prediction/predictors/environment.py:42 -> systems/prediction/models.py:PredictionConfidence`.

```mermaid
flowchart LR
  nEnvironmentPredictor["EnvironmentPredictor (L9-50)"]
  nEnvironmentPredictor_predict_candidates -->|"PredictionEvent"| t_nPredictionEventPredictionEvent["PredictionEvent @systems/prediction/models.py"]
  nEnvironmentPredictor_predict_candidates -->|"PredictionTimeline"| t_nPredictionTimelinePredictionTimeline["PredictionTimeline @systems/prediction/models.py"]
  nEnvironmentPredictor_predict_candidates -->|"PredictionExplanation"| t_nPredictionExplanationPredictionExplanation["PredictionExplanation @systems/prediction/models.py"]
  nEnvironmentPredictor_predict_candidates -->|"PredictionCandidate"| t_nPredictionCandidatePredictionCandidate["PredictionCandidate @systems/prediction/models.py"]
  nEnvironmentPredictor_predict_candidates -->|"PredictionConfidence"| t_nPredictionConfidencePredictionConfidence["PredictionConfidence @systems/prediction/models.py"]
  i_nPredictionSystem_initializesystems_prediction_system_py_110_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_environment_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EnvironmentPredictor.predict_candidates` L17 -> `PredictionEvent` [CALL/LIVE_WIRED]
1. `EnvironmentPredictor.predict_candidates` L27 -> `PredictionTimeline` [CALL/LIVE_WIRED]
1. `EnvironmentPredictor.predict_candidates` L32 -> `PredictionExplanation` [CALL/LIVE_WIRED]
1. `EnvironmentPredictor.predict_candidates` L37 -> `PredictionCandidate` [CALL/LIVE_WIRED]
1. `EnvironmentPredictor.predict_candidates` L42 -> `PredictionConfidence` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Predicts shifts in global environmental parameters (e.g*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `EnvironmentPredictor.predictor_name` L12, `EnvironmentPredictor.predict_candidates` L15.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/predictors/human.py`

### Q1. WHAT IS IT?

Module docstring: *HumanPredictor — Behavioral Pattern Prediction for Human Agents  Human Analogy: Jaise ek experienced manager apne team member ke baare mein predict karta hai:   "Ye banda jab 2 din se quiet hai → kuch*

- Path: `systems/prediction/predictors/human.py:1-555` (verified length 555 lines, 25140 bytes).
- Classes: `EngagementState` L49-55 (bases: str,Enum, 0 methods); `AgentInteraction` L62-67 (bases: object, 0 methods); `AgentBehaviorModel` L73-289 (bases: object, 16 methods); `HumanPredictor` L366-553 (bases: BasePredictor, 8 methods).
- Module functions: `_get_or_create_model()` L300, `register_state_intent()` L345.
- Owned state: instance attributes `AgentBehaviorModel.agent_id` L112, `AgentBehaviorModel._history` L113, `AgentBehaviorModel._belief_state` L114, `AgentBehaviorModel._lock` L115, `AgentBehaviorModel._created_at` L116
- Concurrency evidence: none detected
- In-edges: 14, out-edges: 17.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/predictors/human.py` x11 (e.g. `AgentBehaviorModel.get_belief`); `systems/self_modification/evolution_engine.py` x2 (e.g. `EngagementState`); `systems/prediction/system.py` x1 (e.g. `HumanPredictor`).

Outgoing callees/channels: `CALL _get_or_create_model` x2; `CALL PredictionEvent` x2; `CALL AgentBehaviorModel.get_belief` x1; `CALL AgentBehaviorModel.record` x1; `CALL AgentBehaviorModel.silence_duration` x1; `CALL AgentBehaviorModel.recent_latency` x1; `CALL AgentBehaviorModel.error_rate` x1; `CALL AgentBehaviorModel.interaction_frequency` x1; `CALL AgentBehaviorModel.latency_trend` x1; `CALL AgentBehaviorModel.__init__` x1; `CALL register_state_intent` x1; `CALL PredictionTimeline` x1.

Evidence lines: `systems/prediction/predictors/human.py:138 -> systems/prediction/predictors/human.py:AgentBehaviorModel.get_belief`, `systems/prediction/predictors/human.py:185 -> systems/prediction/predictors/human.py:AgentBehaviorModel.record`, `systems/prediction/predictors/human.py:264 -> systems/prediction/predictors/human.py:AgentBehaviorModel.silence_duration`, `systems/prediction/predictors/human.py:268 -> systems/prediction/predictors/human.py:AgentBehaviorModel.recent_latency`, `systems/prediction/predictors/human.py:269 -> systems/prediction/predictors/human.py:AgentBehaviorModel.error_rate`, `systems/prediction/predictors/human.py:270 -> systems/prediction/predictors/human.py:AgentBehaviorModel.interaction_frequency`, `systems/prediction/predictors/human.py:271 -> systems/prediction/predictors/human.py:AgentBehaviorModel.latency_trend`, `systems/prediction/predictors/human.py:306 -> systems/prediction/predictors/human.py:AgentBehaviorModel.__init__`.

```mermaid
flowchart LR
  nEngagementState["EngagementState (L49-55)"]
  nAgentInteraction["AgentInteraction (L62-67)"]
  nAgentBehaviorModel["AgentBehaviorModel (L73-289)"]
  nHumanPredictor["HumanPredictor (L366-553)"]
  n_get_or_create_model(["_get_or_create_model() L300"])
  nregister_state_intent(["register_state_intent() L345"])
  nAgentBehaviorModel_infer_false_belief -->|"get_belief"| t_nAgentBehaviorModelAgentBehaviorModel_get_belief["AgentBehaviorModel.get_belief @systems/prediction/predictors/human.py"]
  nAgentBehaviorModel_record_from_entity -->|"record"| t_nAgentBehaviorModelAgentBehaviorModel_record["AgentBehaviorModel.record @systems/prediction/predictors/human.py"]
  nAgentBehaviorModel_infer_engagement_state -->|"silence_duration"| t_nAgentBehaviorModelAgentBehaviorModel_silence_duration["AgentBehaviorModel.silence_duration @systems/prediction/predictors/human.py"]
  nAgentBehaviorModel_infer_engagement_state -->|"recent_latency"| t_nAgentBehaviorModelAgentBehaviorModel_recent_latency["AgentBehaviorModel.recent_latency @systems/prediction/predictors/human.py"]
  nAgentBehaviorModel_infer_engagement_state -->|"error_rate"| t_nAgentBehaviorModelAgentBehaviorModel_error_rate["AgentBehaviorModel.error_rate @systems/prediction/predictors/human.py"]
  nAgentBehaviorModel_infer_engagement_state -->|"interaction_frequency"| t_nAgentBehaviorModelAgentBehaviorModel_interaction_frequency["AgentBehaviorModel.interaction_frequency @systems/prediction/predictors/human.py"]
  nAgentBehaviorModel_infer_engagement_state -->|"latency_trend"| t_nAgentBehaviorModelAgentBehaviorModel_latency_trend["AgentBehaviorModel.latency_trend @systems/prediction/predictors/human.py"]
  n_get_or_create_model -.->|"__init__"| t_nAgentBehaviorModelAgentBehaviorModel___init__["AgentBehaviorModel.__init__ @systems/prediction/predictors/human.py"]
  nHumanPredictor_register_state_intent -->|"register_state_intent"| t_nregister_state_intentregister_state_intent["register_state_intent @systems/prediction/predictors/human.py"]
  nHumanPredictor_predict_candidates -->|"_get_or_create_model"| t_n_get_or_create_model_get_or_create_model["_get_or_create_model @systems/prediction/predictors/human.py"]
  nHumanPredictor_predict_candidates -->|"PredictionEvent"| t_nPredictionEventPredictionEvent["PredictionEvent @systems/prediction/models.py"]
  nHumanPredictor_predict_candidates -->|"PredictionTimeline"| t_nPredictionTimelinePredictionTimeline["PredictionTimeline @systems/prediction/models.py"]
  nHumanPredictor_predict_candidates -->|"PredictionConfidence"| t_nPredictionConfidencePredictionConfidence["PredictionConfidence @systems/prediction/models.py"]
  nHumanPredictor_predict_candidates -->|"PredictionExplanation"| t_nPredictionExplanationPredictionExplanation["PredictionExplanation @systems/prediction/models.py"]
  nHumanPredictor_predict_candidates -->|"PredictionCandidate"| t_nPredictionCandidatePredictionCandidate["PredictionCandidate @systems/prediction/models.py"]
  nHumanPredictor_update_agent_belief -->|"_get_or_create_model"| t_n_get_or_create_model_get_or_create_model["_get_or_create_model @systems/prediction/predictors/human.py"]
  i_nAgentBehaviorModel_infer_false_beliefsystems_prediction_pred["AgentBehaviorModel.infer_false_belief"] --> nsystems_prediction_predictors_human_py
  i_nAgentBehaviorModel_record_from_entitysystems_prediction_pred["AgentBehaviorModel.record_from_entity"] --> nsystems_prediction_predictors_human_py
  i_nAgentBehaviorModel_infer_engagement_statesystems_prediction_["AgentBehaviorModel.infer_engagement_state"] --> nsystems_prediction_predictors_human_py
  i_nAgentBehaviorModel_infer_engagement_statesystems_prediction_["AgentBehaviorModel.infer_engagement_state"] --> nsystems_prediction_predictors_human_py
  i_nAgentBehaviorModel_infer_engagement_statesystems_prediction_["AgentBehaviorModel.infer_engagement_state"] --> nsystems_prediction_predictors_human_py
  i_nAgentBehaviorModel_infer_engagement_statesystems_prediction_["AgentBehaviorModel.infer_engagement_state"] --> nsystems_prediction_predictors_human_py
  i_nAgentBehaviorModel_infer_engagement_statesystems_prediction_["AgentBehaviorModel.infer_engagement_state"] --> nsystems_prediction_predictors_human_py
  i_n_get_or_create_modelsystems_prediction_predictors_human_py_3["_get_or_create_model"] --> n_get_or_create_model
  i_nHumanPredictor_register_state_intentsystems_prediction_predi["HumanPredictor.register_state_intent"] --> nregister_state_intent
  i_nHumanPredictor_predict_candidatessystems_prediction_predicto["HumanPredictor.predict_candidates"] --> nsystems_prediction_predictors_human_py
  i_nHumanPredictor_update_agent_beliefsystems_prediction_predict["HumanPredictor.update_agent_belief"] --> nsystems_prediction_predictors_human_py
  i_nPredictionSystem_initializesystems_prediction_system_py_111_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_human_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AgentBehaviorModel.infer_false_belief` L138 -> `AgentBehaviorModel.get_belief` [CALL/LIVE_WIRED]
1. `AgentBehaviorModel.record_from_entity` L185 -> `AgentBehaviorModel.record` [CALL/LIVE_WIRED]
1. `AgentBehaviorModel.infer_engagement_state` L264 -> `AgentBehaviorModel.silence_duration` [CALL/LIVE_WIRED]
1. `AgentBehaviorModel.infer_engagement_state` L268 -> `AgentBehaviorModel.recent_latency` [CALL/LIVE_WIRED]
1. `AgentBehaviorModel.infer_engagement_state` L269 -> `AgentBehaviorModel.error_rate` [CALL/LIVE_WIRED]
1. `AgentBehaviorModel.infer_engagement_state` L270 -> `AgentBehaviorModel.interaction_frequency` [CALL/LIVE_WIRED]
1. `AgentBehaviorModel.infer_engagement_state` L271 -> `AgentBehaviorModel.latency_trend` [CALL/LIVE_WIRED]
1. `_get_or_create_model` L306 -> `AgentBehaviorModel.__init__` [CALL/CONDITIONAL]
1. `HumanPredictor.register_state_intent` L413 -> `register_state_intent` [CALL/LIVE_WIRED]
1. `HumanPredictor.predict_candidates` L434 -> `_get_or_create_model` [CALL/LIVE_WIRED]
1. `HumanPredictor.predict_candidates` L465 -> `PredictionEvent` [CALL/LIVE_WIRED]
1. `HumanPredictor.predict_candidates` L478 -> `PredictionEvent` [CALL/LIVE_WIRED]
1. `HumanPredictor.predict_candidates` L493 -> `PredictionTimeline` [CALL/LIVE_WIRED]
1. `HumanPredictor.predict_candidates` L497 -> `PredictionConfidence` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *HumanPredictor — Behavioral Pattern Prediction for Human Agents  Human Analogy: Jaise ek experienced manager apne team member ke baare mein predict karta hai:   "Ye banda jab 2 din se quiet hai → kuch*.
- [INFERRED] Class-level contract: *Tracks behavioral history for a single human agent.  Human Analogy: Jaise ek manager apne team member ki "file" rakhta hai: - Kitna jaldi respond karta hai? - Kab se chup hai? - Kya overloaded signs d*.
- [INFERRED] The file is a systems module wired through 9 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 17 verified out-edge(s) and 14 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AgentBehaviorModel.tune_latency_thresholds` L94, `AgentBehaviorModel.update_belief` L118, `AgentBehaviorModel.infer_false_belief` L133, `AgentBehaviorModel.identify_knowledge_asymmetries` L149, `AgentBehaviorModel.record_from_entity` L175, `AgentBehaviorModel.observation_count` L188, `AgentBehaviorModel.avg_latency` L192, `AgentBehaviorModel.infer_engagement_state` L249, `HumanPredictor.tune_calibration_weights` L400, `HumanPredictor.register_state_intent` L405.
- 1 conditional wire(s) fire only under feature/config guards: AgentBehaviorModel.__init__.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 16 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/predictors/motion.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/predictors/motion.py:1-135` (verified length 135 lines, 5813 bytes).
- Classes: `MotionPredictor` L11-135 (bases: BasePredictor, 4 methods).
- Owned state: instance attributes `MotionPredictor.time_offsets` L19, `MotionPredictor.base_confidence` L20, `MotionPredictor.decay_rate` L21
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x2 (e.g. `MotionPredictor.__init__`).

Outgoing callees/channels: `CALL SpatialState` x1; `CALL PredictionEvent` x1; `CALL PredictionTimeline` x1; `CALL PredictionExplanation` x1; `CALL PredictionCandidate` x1; `CALL PredictionConfidence` x1.

Evidence lines: `systems/prediction/predictors/motion.py:87 -> models/cycle_models.py:SpatialState`, `systems/prediction/predictors/motion.py:101 -> systems/prediction/models.py:PredictionEvent`, `systems/prediction/predictors/motion.py:113 -> systems/prediction/models.py:PredictionTimeline`, `systems/prediction/predictors/motion.py:119 -> systems/prediction/models.py:PredictionExplanation`, `systems/prediction/predictors/motion.py:125 -> systems/prediction/models.py:PredictionCandidate`, `systems/prediction/predictors/motion.py:130 -> systems/prediction/models.py:PredictionConfidence`.

```mermaid
flowchart LR
  nMotionPredictor["MotionPredictor (L11-135)"]
  nMotionPredictor_predict_candidates -->|"SpatialState"| t_nSpatialStateSpatialState["SpatialState @models/cycle_models.py"]
  nMotionPredictor_predict_candidates -->|"PredictionEvent"| t_nPredictionEventPredictionEvent["PredictionEvent @systems/prediction/models.py"]
  nMotionPredictor_predict_candidates -->|"PredictionTimeline"| t_nPredictionTimelinePredictionTimeline["PredictionTimeline @systems/prediction/models.py"]
  nMotionPredictor_predict_candidates -->|"PredictionExplanation"| t_nPredictionExplanationPredictionExplanation["PredictionExplanation @systems/prediction/models.py"]
  nMotionPredictor_predict_candidates -->|"PredictionCandidate"| t_nPredictionCandidatePredictionCandidate["PredictionCandidate @systems/prediction/models.py"]
  nMotionPredictor_predict_candidates -->|"PredictionConfidence"| t_nPredictionConfidencePredictionConfidence["PredictionConfidence @systems/prediction/models.py"]
  i_nPredictionSystem_initializesystems_prediction_system_py_107_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_motion_py
  i_nPredictionSystem_initializesystems_prediction_system_py_107_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_motion_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MotionPredictor.predict_candidates` L87 -> `SpatialState` [CALL/LIVE_WIRED]
1. `MotionPredictor.predict_candidates` L101 -> `PredictionEvent` [CALL/LIVE_WIRED]
1. `MotionPredictor.predict_candidates` L113 -> `PredictionTimeline` [CALL/LIVE_WIRED]
1. `MotionPredictor.predict_candidates` L119 -> `PredictionExplanation` [CALL/LIVE_WIRED]
1. `MotionPredictor.predict_candidates` L125 -> `PredictionCandidate` [CALL/LIVE_WIRED]
1. `MotionPredictor.predict_candidates` L130 -> `PredictionConfidence` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Predicts future physical coordinates of entities using linear kinematics.*.
- [INFERRED] The file is a systems module wired through 9 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `MotionPredictor.tune_parameters` L23, `MotionPredictor.predictor_name` L38, `MotionPredictor.predict_candidates` L41.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/predictors/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/predictors/registry.py:1-27` (verified length 27 lines, 996 bytes).
- Classes: `PredictorRegistry` L5-27 (bases: IPredictorRegistry, 5 methods).
- Owned state: instance attributes `PredictorRegistry._predictors` L8, `PredictorRegistry._lock` L9
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x10 (e.g. `PredictorRegistry.__init__`).

```mermaid
flowchart LR
  nPredictorRegistry["PredictorRegistry (L5-27)"]
  i_nPredictionSystem___init__systems_prediction_system_py_36____["PredictionSystem.__init__"] --> nsystems_prediction_predictors_registry_py
  i_nPredictionSystem___init__systems_prediction_system_py_36____["PredictionSystem.__init__"] --> nsystems_prediction_predictors_registry_py
  i_nPredictionSystem_initializesystems_prediction_system_py_107_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_registry_py
  i_nPredictionSystem_initializesystems_prediction_system_py_108_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_registry_py
  i_nPredictionSystem_initializesystems_prediction_system_py_109_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_registry_py
  i_nPredictionSystem_initializesystems_prediction_system_py_110_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_registry_py
  i_nPredictionSystem_initializesystems_prediction_system_py_112_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_registry_py
  i_nPredictionSystem_initializesystems_prediction_system_py_113_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_registry_py
  i_nPredictionSystem__execute_pipeline_syncsystems_prediction_sy["PredictionSystem._execute_pipeline_sync"] --> nsystems_prediction_predictors_registry_py
  i_nPredictionSystem__build_empty_fallback_resultsystems_predict["PredictionSystem._build_empty_fallback_result"] --> nsystems_prediction_predictors_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe registry for managing pluggable prediction modules.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PredictorRegistry.unregister_predictor` L16.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/predictors/relationship.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/predictors/relationship.py:1-122` (verified length 122 lines, 5454 bytes).
- Classes: `RelationshipPredictor` L11-122 (bases: BasePredictor, 4 methods).
- Owned state: instance attributes `RelationshipPredictor.distance_threshold` L19, `RelationshipPredictor.base_confidence` L20, `RelationshipPredictor.decay_rate` L21
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x2 (e.g. `RelationshipPredictor.__init__`).

Outgoing callees/channels: `CALL Relationship` x1; `CALL PredictionEvent` x1; `CALL PredictionTimeline` x1; `CALL PredictionExplanation` x1; `CALL PredictionCandidate` x1; `CALL PredictionConfidence` x1.

Evidence lines: `systems/prediction/predictors/relationship.py:74 -> models/cycle_models.py:Relationship`, `systems/prediction/predictors/relationship.py:88 -> systems/prediction/models.py:PredictionEvent`, `systems/prediction/predictors/relationship.py:100 -> systems/prediction/models.py:PredictionTimeline`, `systems/prediction/predictors/relationship.py:106 -> systems/prediction/models.py:PredictionExplanation`, `systems/prediction/predictors/relationship.py:112 -> systems/prediction/models.py:PredictionCandidate`, `systems/prediction/predictors/relationship.py:117 -> systems/prediction/models.py:PredictionConfidence`.

```mermaid
flowchart LR
  nRelationshipPredictor["RelationshipPredictor (L11-122)"]
  nRelationshipPredictor_predict_candidates -->|"Relationship"| t_nRelationshipRelationship["Relationship @models/cycle_models.py"]
  nRelationshipPredictor_predict_candidates -->|"PredictionEvent"| t_nPredictionEventPredictionEvent["PredictionEvent @systems/prediction/models.py"]
  nRelationshipPredictor_predict_candidates -->|"PredictionTimeline"| t_nPredictionTimelinePredictionTimeline["PredictionTimeline @systems/prediction/models.py"]
  nRelationshipPredictor_predict_candidates -->|"PredictionExplanation"| t_nPredictionExplanationPredictionExplanation["PredictionExplanation @systems/prediction/models.py"]
  nRelationshipPredictor_predict_candidates -->|"PredictionCandidate"| t_nPredictionCandidatePredictionCandidate["PredictionCandidate @systems/prediction/models.py"]
  nRelationshipPredictor_predict_candidates -->|"PredictionConfidence"| t_nPredictionConfidencePredictionConfidence["PredictionConfidence @systems/prediction/models.py"]
  i_nPredictionSystem_initializesystems_prediction_system_py_108_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_relationship_py
  i_nPredictionSystem_initializesystems_prediction_system_py_108_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_relationship_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RelationshipPredictor.predict_candidates` L74 -> `Relationship` [CALL/LIVE_WIRED]
1. `RelationshipPredictor.predict_candidates` L88 -> `PredictionEvent` [CALL/LIVE_WIRED]
1. `RelationshipPredictor.predict_candidates` L100 -> `PredictionTimeline` [CALL/LIVE_WIRED]
1. `RelationshipPredictor.predict_candidates` L106 -> `PredictionExplanation` [CALL/LIVE_WIRED]
1. `RelationshipPredictor.predict_candidates` L112 -> `PredictionCandidate` [CALL/LIVE_WIRED]
1. `RelationshipPredictor.predict_candidates` L117 -> `PredictionConfidence` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Predicts changes in graph relationship edges based on spatial proximity transitions.*.
- [INFERRED] The file is a systems module wired through 9 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `RelationshipPredictor.tune_parameters` L23, `RelationshipPredictor.predictor_name` L38, `RelationshipPredictor.predict_candidates` L41.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/predictors/state.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/predictors/state.py:1-86` (verified length 86 lines, 3508 bytes).
- Classes: `StatePredictor` L9-86 (bases: BasePredictor, 4 methods).
- Owned state: instance attributes `StatePredictor.horizon_seconds` L17, `StatePredictor.decay_rate` L18, `StatePredictor.base_confidence` L19
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x2 (e.g. `StatePredictor.__init__`).

Outgoing callees/channels: `CALL PredictionEvent` x1; `CALL PredictionTimeline` x1; `CALL PredictionExplanation` x1; `CALL PredictionCandidate` x1; `CALL PredictionConfidence` x1.

Evidence lines: `systems/prediction/predictors/state.py:52 -> systems/prediction/models.py:PredictionEvent`, `systems/prediction/predictors/state.py:64 -> systems/prediction/models.py:PredictionTimeline`, `systems/prediction/predictors/state.py:70 -> systems/prediction/models.py:PredictionExplanation`, `systems/prediction/predictors/state.py:76 -> systems/prediction/models.py:PredictionCandidate`, `systems/prediction/predictors/state.py:81 -> systems/prediction/models.py:PredictionConfidence`.

```mermaid
flowchart LR
  nStatePredictor["StatePredictor (L9-86)"]
  nStatePredictor_predict_candidates -->|"PredictionEvent"| t_nPredictionEventPredictionEvent["PredictionEvent @systems/prediction/models.py"]
  nStatePredictor_predict_candidates -->|"PredictionTimeline"| t_nPredictionTimelinePredictionTimeline["PredictionTimeline @systems/prediction/models.py"]
  nStatePredictor_predict_candidates -->|"PredictionExplanation"| t_nPredictionExplanationPredictionExplanation["PredictionExplanation @systems/prediction/models.py"]
  nStatePredictor_predict_candidates -->|"PredictionCandidate"| t_nPredictionCandidatePredictionCandidate["PredictionCandidate @systems/prediction/models.py"]
  nStatePredictor_predict_candidates -->|"PredictionConfidence"| t_nPredictionConfidencePredictionConfidence["PredictionConfidence @systems/prediction/models.py"]
  i_nPredictionSystem_initializesystems_prediction_system_py_109_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_state_py
  i_nPredictionSystem_initializesystems_prediction_system_py_109_["PredictionSystem.initialize"] --> nsystems_prediction_predictors_state_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `StatePredictor.predict_candidates` L52 -> `PredictionEvent` [CALL/LIVE_WIRED]
1. `StatePredictor.predict_candidates` L64 -> `PredictionTimeline` [CALL/LIVE_WIRED]
1. `StatePredictor.predict_candidates` L70 -> `PredictionExplanation` [CALL/LIVE_WIRED]
1. `StatePredictor.predict_candidates` L76 -> `PredictionCandidate` [CALL/LIVE_WIRED]
1. `StatePredictor.predict_candidates` L81 -> `PredictionConfidence` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Predicts changes in logical entity attributes using Markov transition models.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `StatePredictor.tune_parameters` L21, `StatePredictor.predictor_name` L36, `StatePredictor.predict_candidates` L39.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/queue_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/queue_manager.py:1-137` (verified length 137 lines, 5380 bytes).
- Classes: `PredictionQueueManager` L10-137 (bases: IPredictionQueueManager, 8 methods).
- Owned state: instance attributes `PredictionQueueManager._config` L13, `PredictionQueueManager._pipeline_runner` L14, `PredictionQueueManager._queue` L15, `PredictionQueueManager._workers` L16, `PredictionQueueManager._running` L17, `PredictionQueueManager._lock` L18, `PredictionQueueManager.pending_results` L21, `PredictionQueueManager.sessions` L23
- Concurrency evidence: SLEEP, WHILE_TRUE, WHILE_TRUE_LOOP
- In-edges: 4, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x4 (e.g. `PredictionQueueManager.__init__`).

Outgoing callees/channels: `QUEUE_PUT Queue.put_nowait` x1; `CALL PredictionSession` x1; `QUEUE_PUT Queue.put` x1; `QUEUE_GET Queue.get` x1.

Evidence lines: `systems/prediction/queue_manager.py:42 -> external:Queue.put_nowait`, `systems/prediction/queue_manager.py:60 -> systems/prediction/models.py:PredictionSession`, `systems/prediction/queue_manager.py:71 -> external:Queue.put`, `systems/prediction/queue_manager.py:92 -> external:Queue.get`.

```mermaid
flowchart LR
  nPredictionQueueManager["PredictionQueueManager (L10-137)"]
  nPredictionQueueManager_shutdown_workers -.->|"QUEUE_PUT"| t_nQueueQueue_put_nowait[["Queue.put_nowait"]]
  nPredictionQueueManager_enqueue_request -->|"PredictionSession"| t_nPredictionSessionPredictionSession["PredictionSession @systems/prediction/models.py"]
  nPredictionQueueManager_enqueue_request -.->|"QUEUE_PUT"| t_nQueueQueue_put[["Queue.put"]]
  nPredictionQueueManager__worker_loop -.->|"QUEUE_GET"| t_nQueueQueue_get[["Queue.get"]]
  i_nPredictionSystem_initializesystems_prediction_system_py_100_["PredictionSystem.initialize"] --> nsystems_prediction_queue_manager_py
  i_nPredictionSystem_initializesystems_prediction_system_py_100_["PredictionSystem.initialize"] --> nsystems_prediction_queue_manager_py
  i_nPredictionSystem_initializesystems_prediction_system_py_104_["PredictionSystem.initialize"] --> nsystems_prediction_queue_manager_py
  i_nPredictionSystem_shutdownsystems_prediction_system_py_151___["PredictionSystem.shutdown"] --> nsystems_prediction_queue_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PredictionQueueManager.shutdown_workers` L42 -> `Queue.put_nowait` [QUEUE_PUT/CONDITIONAL]
1. `PredictionQueueManager.enqueue_request` L60 -> `PredictionSession` [CALL/LIVE_WIRED]
1. `PredictionQueueManager.enqueue_request` L71 -> `Queue.put` [QUEUE_PUT/CONDITIONAL]
1. `PredictionQueueManager._worker_loop` L92 -> `Queue.get` [QUEUE_GET/CONDITIONAL]

Error path: 6 handler(s) degrade silently (lines 43, 48, 110, 123)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages asynchronous worker thread pools and request buffering.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] Its 6 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at systems/prediction/queue_manager.py:43, 48, 123, 110 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at systems/prediction/queue_manager.py:43, 48 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **WHILE_TRUE x1** at systems/prediction/queue_manager.py:87 — unbounded loop (Law 4 / 05 §3.4)
- **SLEEP x1** at systems/prediction/queue_manager.py:124 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **WHILE_TRUE_LOOP x1** at systems/prediction/queue_manager.py:87 — unbounded loop inside a function (canon)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 43,48,123,110); SILENT_EXCEPT_PASS(x2 @ 43,48); WHILE_TRUE(x1 @ 87); SLEEP(x1 @ 124); WHILE_TRUE_LOOP(x1 @ 87).
- Dead callables in this file: `PredictionQueueManager.enqueue_request` L52, `PredictionQueueManager.remove_session` L80, `PredictionQueueManager._worker_loop` L86, `PredictionQueueManager.process_queue` L126, `PredictionQueueManager.get_queue_status` L130.
- 3 conditional wire(s) fire only under feature/config guards: Queue.put_nowait, Queue.put, Queue.get.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/statistics.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/statistics.py:1-67` (verified length 67 lines, 2839 bytes).
- Classes: `StatisticsTracker` L5-67 (bases: object, 3 methods).
- Owned state: instance attributes `StatisticsTracker._lock` L8, `StatisticsTracker._latencies` L9, `StatisticsTracker._prediction_count` L10, `StatisticsTracker._failure_count` L11, `StatisticsTracker._budget_exceeded_count` L12, `StatisticsTracker._cache_miss_count` L13, `StatisticsTracker._cache_hit_count` L14, `StatisticsTracker._fallback_count` L15, `StatisticsTracker._timeout_count` L16, `StatisticsTracker._hypotheses_counts` L17, `StatisticsTracker._depth_counts` L18
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x2 (e.g. `StatisticsTracker.__init__`).

Outgoing callees/channels: `CALL PredictionStatistics` x2.

Evidence lines: `systems/prediction/statistics.py:43 -> systems/prediction/models.py:PredictionStatistics`, `systems/prediction/statistics.py:54 -> systems/prediction/models.py:PredictionStatistics`.

```mermaid
flowchart LR
  nStatisticsTracker["StatisticsTracker (L5-67)"]
  nStatisticsTracker_get_statistics -->|"PredictionStatistics"| t_nPredictionStatisticsPredictionStatistics["PredictionStatistics @systems/prediction/models.py"]
  i_nPredictionSystem_initializesystems_prediction_system_py_88__["PredictionSystem.initialize"] --> nsystems_prediction_statistics_py
  i_nPredictionSystem_initializesystems_prediction_system_py_88__["PredictionSystem.initialize"] --> nsystems_prediction_statistics_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `StatisticsTracker.get_statistics` L43 -> `PredictionStatistics` [CALL/LIVE_WIRED]
1. `StatisticsTracker.get_statistics` L54 -> `PredictionStatistics` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe performance statistics calculator for P95 and worst case latencies.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `StatisticsTracker.record_run` L20, `StatisticsTracker.get_statistics` L40.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/system.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/system.py:1-432` (verified length 432 lines, 20147 bytes).
- Classes: `PredictionSystem` L32-432 (bases: IPredictionSystem, 15 methods).
- Owned state: instance attributes `PredictionSystem._config` L35, `PredictionSystem._registry` L36, `PredictionSystem._hooks` L37, `PredictionSystem._cache` L39, `PredictionSystem._history` L40, `PredictionSystem._stats` L41, `PredictionSystem._budget_manager` L42, `PredictionSystem._timeline_builder` L43, `PredictionSystem._confidence_engine` L44, `PredictionSystem._queue_manager` L46, `PredictionSystem._pipeline` L47, `PredictionSystem.causal_engine` L48 (+8 more)
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 66.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x7 (e.g. `PredictionSystem.initialize`); `systems/brain_builder.py` x2 (e.g. `PredictionSystem.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `PredictionSystem.__init__`).

Outgoing callees/channels: `CALL PredictorRegistry.register_predictor` x6; `CALL PredictionSystem._build_empty_fallback_result` x3; `CALL PredictionSystem.initialize` x2; `CALL PredictionSystem.get_session` x2; `CALL PredictionConfidence` x2; `CALL PredictionResult` x2; `CALL PredictionConfig` x1; `CALL PredictorRegistry.__init__` x1; `CALL PredictorRegistry` x1; `CALL PredictionHooksRegistry.__init__` x1; `CALL PredictionHooksRegistry` x1; `CALL TimelineBuilder` x1.

Evidence lines: `systems/prediction/system.py:35 -> systems/prediction/models.py:PredictionConfig`, `systems/prediction/system.py:36 -> systems/prediction/predictors/registry.py:PredictorRegistry.__init__`, `systems/prediction/system.py:36 -> systems/prediction/predictors/registry.py:PredictorRegistry`, `systems/prediction/system.py:37 -> systems/prediction/hooks_registry.py:PredictionHooksRegistry.__init__`, `systems/prediction/system.py:37 -> systems/prediction/hooks_registry.py:PredictionHooksRegistry`, `systems/prediction/system.py:43 -> systems/prediction/timeline_builder.py:TimelineBuilder`, `systems/prediction/system.py:44 -> systems/prediction/confidence_engine.py:ConfidenceEngine`, `systems/prediction/system.py:86 -> systems/prediction/cache.py:PredictionCache.__init__`.

```mermaid
flowchart LR
  nPredictionSystem["PredictionSystem (L32-432)"]
  nPredictionSystem___init__ -->|"PredictionConfig"| t_nPredictionConfigPredictionConfig["PredictionConfig @systems/prediction/models.py"]
  nPredictionSystem___init__ -->|"__init__"| t_nPredictorRegistryPredictorRegistry___init__["PredictorRegistry.__init__ @systems/prediction/predictors/registry.py"]
  nPredictionSystem___init__ -->|"PredictorRegistry"| t_nPredictorRegistryPredictorRegistry["PredictorRegistry @systems/prediction/predictors/registry.py"]
  nPredictionSystem___init__ -->|"__init__"| t_nPredictionHooksRegistryPredictionHooksRegistry___init__["PredictionHooksRegistry.__init__ @systems/prediction/hooks_registry.py"]
  nPredictionSystem___init__ -->|"PredictionHooksRegistry"| t_nPredictionHooksRegistryPredictionHooksRegistry["PredictionHooksRegistry @systems/prediction/hooks_registry.py"]
  nPredictionSystem___init__ -->|"TimelineBuilder"| t_nTimelineBuilderTimelineBuilder["TimelineBuilder @systems/prediction/timeline_builder.py"]
  nPredictionSystem___init__ -->|"ConfidenceEngine"| t_nConfidenceEngineConfidenceEngine["ConfidenceEngine @systems/prediction/confidence_engine.py"]
  nPredictionSystem_initialize -->|"__init__"| t_nPredictionCachePredictionCache___init__["PredictionCache.__init__ @systems/prediction/cache.py"]
  nPredictionSystem_initialize -->|"PredictionCache"| t_nPredictionCachePredictionCache["PredictionCache @systems/prediction/cache.py"]
  nPredictionSystem_initialize -->|"__init__"| t_nPredictionHistoryPredictionHistory___init__["PredictionHistory.__init__ @systems/prediction/history.py"]
  nPredictionSystem_initialize -->|"PredictionHistory"| t_nPredictionHistoryPredictionHistory["PredictionHistory @systems/prediction/history.py"]
  nPredictionSystem_initialize -->|"__init__"| t_nStatisticsTrackerStatisticsTracker___init__["StatisticsTracker.__init__ @systems/prediction/statistics.py"]
  nPredictionSystem_initialize -->|"StatisticsTracker"| t_nStatisticsTrackerStatisticsTracker["StatisticsTracker @systems/prediction/statistics.py"]
  nPredictionSystem_initialize -->|"PredictionBudgetManager"| t_nPredictionBudgetManagerPredictionBudgetManager["PredictionBudgetManager @systems/prediction/budget_manager.py"]
  nPredictionSystem_initialize -->|"__init__"| t_nPredictionPipelinePredictionPipeline___init__["PredictionPipeline.__init__ @systems/prediction/pipeline.py"]
  nPredictionSystem_initialize -->|"PredictionPipeline"| t_nPredictionPipelinePredictionPipeline["PredictionPipeline @systems/prediction/pipeline.py"]
  nPredictionSystem_initialize -->|"__init__"| t_nPredictionQueueManagerPredictionQueueManager___init__["PredictionQueueManager.__init__ @systems/prediction/queue_manager.py"]
  nPredictionSystem_initialize -->|"PredictionQueueManager"| t_nPredictionQueueManagerPredictionQueueManager["PredictionQueueManager @systems/prediction/queue_manager.py"]
  nPredictionSystem_initialize -->|"initialize_workers"| t_nPredictionQueueManagerPredictionQueueManager_initialize_work["PredictionQueueManager.initialize_workers @systems/prediction/queue_manager.py"]
  nPredictionSystem_initialize -->|"register_predictor"| t_nPredictorRegistryPredictorRegistry_register_predictor["PredictorRegistry.register_predictor @systems/prediction/predictors/registry.py"]
  nPredictionSystem_initialize -->|"__init__"| t_nMotionPredictorMotionPredictor___init__["MotionPredictor.__init__ @systems/prediction/predictors/motion.py"]
  nPredictionSystem_initialize -->|"MotionPredictor"| t_nMotionPredictorMotionPredictor["MotionPredictor @systems/prediction/predictors/motion.py"]
  nPredictionSystem_initialize -->|"__init__"| t_nRelationshipPredictorRelationshipPredictor___init__["RelationshipPredictor.__init__ @systems/prediction/predictors/relationship.py"]
  nPredictionSystem_initialize -->|"RelationshipPredictor"| t_nRelationshipPredictorRelationshipPredictor["RelationshipPredictor @systems/prediction/predictors/relationship.py"]
  nPredictionSystem_initialize -->|"__init__"| t_nStatePredictorStatePredictor___init__["StatePredictor.__init__ @systems/prediction/predictors/state.py"]
  nPredictionSystem_initialize -->|"StatePredictor"| t_nStatePredictorStatePredictor["StatePredictor @systems/prediction/predictors/state.py"]
  nPredictionSystem_initialize -->|"EnvironmentPredictor"| t_nEnvironmentPredictorEnvironmentPredictor["EnvironmentPredictor @systems/prediction/predictors/environment.py"]
  nPredictionSystem_initialize -->|"HumanPredictor"| t_nHumanPredictorHumanPredictor["HumanPredictor @systems/prediction/predictors/human.py"]
  nPredictionSystem_initialize -->|"DevicePredictor"| t_nDevicePredictorDevicePredictor["DevicePredictor @systems/prediction/predictors/device.py"]
  nPredictionSystem_initialize -.->|"__init__"| t_nEpisodicSimulatorEpisodicSimulator___init__["EpisodicSimulator.__init__ @systems/prediction/episodic_simulator.py"]
  nPredictionSystem_initialize -.->|"EpisodicSimulator"| t_nEpisodicSimulatorEpisodicSimulator["EpisodicSimulator @systems/prediction/episodic_simulator.py"]
  nPredictionSystem_initialize -.->|"__init__"| t_nHumanBeliefTrackerHumanBeliefTracker___init__["HumanBeliefTracker.__init__ @systems/prediction/theory_of_mind/belief_tracker.py"]
  nPredictionSystem_initialize -.->|"HumanBeliefTracker"| t_nHumanBeliefTrackerHumanBeliefTracker["HumanBeliefTracker @systems/prediction/theory_of_mind/belief_tracker.py"]
  nPredictionSystem_tune_simulator -->|"initialize"| t_nPredictionSystemPredictionSystem_initialize["PredictionSystem.initialize @systems/prediction/system.py"]
  nPredictionSystem_shutdown -->|"shutdown_workers"| t_nPredictionQueueManagerPredictionQueueManager_shutdown_worker["PredictionQueueManager.shutdown_workers @systems/prediction/queue_manager.py"]
  nPredictionSystem_shutdown -->|"invalidate_all"| t_nPredictionCachePredictionCache_invalidate_all["PredictionCache.invalidate_all @systems/prediction/cache.py"]
  nPredictionSystem__execute_pipeline_sync -->|"get_all_predictors"| t_nPredictorRegistryPredictorRegistry_get_all_predictors["PredictorRegistry.get_all_predictors @systems/prediction/predictors/registry.py"]
  nPredictionSystem_predict -->|"initialize"| t_nPredictionSystemPredictionSystem_initialize["PredictionSystem.initialize @systems/prediction/system.py"]
  nPredictionSystem_predict -->|"PredictionBudget"| t_nPredictionBudgetPredictionBudget["PredictionBudget @systems/prediction/models.py"]
  nPredictionSystem_predict -->|"PredictionContext"| t_nPredictionContextPredictionContext["PredictionContext @systems/prediction/models.py"]
  nPredictionSystem_predict -->|"PredictionRequest"| t_nPredictionRequestPredictionRequest["PredictionRequest @systems/prediction/models.py"]
  nPredictionSystem_predict -->|"PredictionSeed"| t_nPredictionSeedPredictionSeed["PredictionSeed @systems/prediction/models.py"]
  nPredictionSystem_predict -->|"get_session"| t_nPredictionSystemPredictionSystem_get_session["PredictionSystem.get_session @systems/prediction/system.py"]
  nPredictionSystem_predict -.->|"_build_empty_fallback_result"| t_nPredictionSystemPredictionSystem__build_empty_fallback_resul["PredictionSystem._build_empty_fallback_result @systems/prediction/system.py"]
  nPredictionSystem_predict -.->|"PredictionConfidence"| t_nPredictionConfidencePredictionConfidence["PredictionConfidence @systems/prediction/models.py"]
  nPredictionSystem_predict -.->|"simulate_episode"| t_nEpisodicSimulatorEpisodicSimulator_simulate_episode["EpisodicSimulator.simulate_episode @systems/prediction/episodic_simulator.py"]
  nPredictionSystem_predict -.->|"PredictionResult"| t_nPredictionResultPredictionResult["PredictionResult @systems/prediction/models.py"]
  nPredictionSystem_predict -.->|"PredictionMetadata"| t_nPredictionMetadataPredictionMetadata["PredictionMetadata @systems/prediction/models.py"]
  nPredictionSystem_start_session -->|"PredictionSession"| t_nPredictionSessionPredictionSession["PredictionSession @systems/prediction/models.py"]
  nPredictionSystem__build_empty_fallback_result -->|"get_predictor"| t_nPredictorRegistryPredictorRegistry_get_predictor["PredictorRegistry.get_predictor @systems/prediction/predictors/registry.py"]
  nPredictionSystem__build_empty_fallback_result -.->|"calculate_confidence"| t_nConfidenceEngineConfidenceEngine_calculate_confidence["ConfidenceEngine.calculate_confidence @systems/prediction/confidence_engine.py"]
  nPredictionSystem__build_empty_fallback_result -->|"PredictionCandidate"| t_nPredictionCandidatePredictionCandidate["PredictionCandidate @systems/prediction/models.py"]
  nPredictionSystem__build_empty_fallback_result -->|"PredictionTimeline"| t_nPredictionTimelinePredictionTimeline["PredictionTimeline @systems/prediction/models.py"]
  nPredictionSystem__build_empty_fallback_result -->|"PredictionConfidence"| t_nPredictionConfidencePredictionConfidence["PredictionConfidence @systems/prediction/models.py"]
  nPredictionSystem__build_empty_fallback_result -->|"PredictionExplanation"| t_nPredictionExplanationPredictionExplanation["PredictionExplanation @systems/prediction/models.py"]
  nPredictionSystem__build_empty_fallback_result -->|"PredictionResult"| t_nPredictionResultPredictionResult["PredictionResult @systems/prediction/models.py"]
  nPredictionSystem_get_health_status -.->|"get_rss_bytes"| t_nRSSMemoryEstimatorRSSMemoryEstimator_get_rss_bytes["RSSMemoryEstimator.get_rss_bytes @systems/common/resource_estimators.py"]
  nPredictionSystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  i_nSubsystemResolver_get_prediction_systemsystems_brain_builder["SubsystemResolver.get_prediction_system"] --> nsystems_prediction_system_py
  i_nSubsystemResolver_get_prediction_systemsystems_brain_builder["SubsystemResolver.get_prediction_system"] --> nsystems_prediction_system_py
  i_nSubsystemResolver_get_prediction_systemsystems_language_back["SubsystemResolver.get_prediction_system"] --> nsystems_prediction_system_py
  i_nSubsystemResolver_get_prediction_systemsystems_language_back["SubsystemResolver.get_prediction_system"] --> nsystems_prediction_system_py
  i_nPredictionSystem_tune_simulatorsystems_prediction_system_py_["PredictionSystem.tune_simulator"] --> nsystems_prediction_system_py
  i_nPredictionSystem_predictsystems_prediction_system_py_173____["PredictionSystem.predict"] --> nsystems_prediction_system_py
  i_nPredictionSystem_predictsystems_prediction_system_py_211____["PredictionSystem.predict"] --> nsystems_prediction_system_py
  i_nPredictionSystem_predictsystems_prediction_system_py_235____["PredictionSystem.predict"] --> nsystems_prediction_system_py
  i_nPredictionSystem_predictsystems_prediction_system_py_242____["PredictionSystem.predict"] --> nsystems_prediction_system_py
  i_nPredictionSystem_predictsystems_prediction_system_py_245____["PredictionSystem.predict"] --> nsystems_prediction_system_py
  i_nPredictionSystem_predictsystems_prediction_system_py_337____["PredictionSystem.predict"] --> nsystems_prediction_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PredictionSystem.__init__` L35 -> `PredictionConfig` [CALL/LIVE_WIRED]
1. `PredictionSystem.__init__` L36 -> `PredictorRegistry.__init__` [CALL/LIVE_WIRED]
1. `PredictionSystem.__init__` L36 -> `PredictorRegistry` [CALL/LIVE_WIRED]
1. `PredictionSystem.__init__` L37 -> `PredictionHooksRegistry.__init__` [CALL/LIVE_WIRED]
1. `PredictionSystem.__init__` L37 -> `PredictionHooksRegistry` [CALL/LIVE_WIRED]
1. `PredictionSystem.__init__` L43 -> `TimelineBuilder` [CALL/LIVE_WIRED]
1. `PredictionSystem.__init__` L44 -> `ConfidenceEngine` [CALL/LIVE_WIRED]
1. `PredictionSystem.initialize` L86 -> `PredictionCache.__init__` [CALL/LIVE_WIRED]
1. `PredictionSystem.initialize` L86 -> `PredictionCache` [CALL/LIVE_WIRED]
1. `PredictionSystem.initialize` L87 -> `PredictionHistory.__init__` [CALL/LIVE_WIRED]
1. `PredictionSystem.initialize` L87 -> `PredictionHistory` [CALL/LIVE_WIRED]
1. `PredictionSystem.initialize` L88 -> `StatisticsTracker.__init__` [CALL/LIVE_WIRED]
1. `PredictionSystem.initialize` L88 -> `StatisticsTracker` [CALL/LIVE_WIRED]
1. `PredictionSystem.initialize` L89 -> `PredictionBudgetManager` [CALL/LIVE_WIRED]

Error path: 12 handler(s) degrade silently (lines 123, 131, 275, 291, 299, 379, 417, 421)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *The central orchestrator of the Phase 7 Prediction Engine Subsystem.*.
- [INFERRED] The file is a systems module wired through 39 in-scope import(s).
- [INFERRED] Its 12 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 66 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- Violations found in this file:
- **BROAD_EXCEPT x8** at systems/prediction/system.py:123, 131, 299, 275, 291, 379 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x4** at systems/prediction/system.py:299, 275, 291, 379 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x8 @ 123,131,299,275,291,379,417,421); SILENT_EXCEPT_PASS(x4 @ 299,275,291,379).
- Dead callables in this file: `PredictionSystem.name` L58, `PredictionSystem.get_thread_budget` L61, `PredictionSystem.registry` L66, `PredictionSystem.hooks` L70, `PredictionSystem.queue_manager` L74, `PredictionSystem.tune_simulator` L136, `PredictionSystem._execute_pipeline_sync` L158, `PredictionSystem.predict` L167, `PredictionSystem.start_session` L348, `PredictionSystem.get_health_status` L399.
- 14 conditional wire(s) fire only under feature/config guards: EpisodicSimulator.__init__, EpisodicSimulator, HumanBeliefTracker.__init__, HumanBeliefTracker, PredictionSystem._build_empty_fallback_result.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 10 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/theory_of_mind/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Theory of Mind Module — Social Cognition & Empathy Architecture ==============================================================*

- Path: `systems/prediction/theory_of_mind/__init__.py:1-10` (verified length 10 lines, 303 bytes).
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

- [INFERRED] Stated intent: *Theory of Mind Module — Social Cognition & Empathy Architecture ==============================================================*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/prediction/theory_of_mind/belief_tracker.py`

### Q1. WHAT IS IT?

Module docstring: *HumanBeliefTracker — Theory of Mind Wrapper ============================================ Wraps existing HumanPredictor belief methods for ToM interface. Uses ZERO new logic — only exposes existing _be*

- Path: `systems/prediction/theory_of_mind/belief_tracker.py:1-60` (verified length 60 lines, 2539 bytes).
- Classes: `BeliefDiscrepancy` L12-16 (bases: object, 0 methods); `HumanBeliefTracker` L18-60 (bases: object, 4 methods).
- Owned state: instance attributes `HumanBeliefTracker.predictor` L22, `HumanBeliefTracker._primary_user_id` L23
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x2 (e.g. `HumanBeliefTracker.__init__`).

```mermaid
flowchart LR
  nBeliefDiscrepancy["BeliefDiscrepancy (L12-16)"]
  nHumanBeliefTracker["HumanBeliefTracker (L18-60)"]
  i_nPredictionSystem_initializesystems_prediction_system_py_130_["PredictionSystem.initialize"] --> nsystems_prediction_theory_of_mind_belief_tracker_py
  i_nPredictionSystem_initializesystems_prediction_system_py_130_["PredictionSystem.initialize"] --> nsystems_prediction_theory_of_mind_belief_tracker_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *HumanBeliefTracker — Theory of Mind Wrapper ============================================ Wraps existing HumanPredictor belief methods for ToM interface. Uses ZERO new logic — only exposes existing _be*.
- [INFERRED] Class-level contract: *Exposes HumanPredictor's existing belief tracking as Theory of Mind interface.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `HumanBeliefTracker.update_observed_human_attention` L25, `HumanBeliefTracker.identify_knowledge_asymmetries` L36, `HumanBeliefTracker.infer_false_belief` L54.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/timeline_builder.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/timeline_builder.py:1-24` (verified length 24 lines, 980 bytes).
- Classes: `TimelineBuilder` L6-24 (bases: ITimelineBuilder, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/prediction/system.py` x1 (e.g. `TimelineBuilder`).

Outgoing callees/channels: `CALL PredictionTimeline` x1.

Evidence lines: `systems/prediction/timeline_builder.py:20 -> systems/prediction/models.py:PredictionTimeline`.

```mermaid
flowchart LR
  nTimelineBuilder["TimelineBuilder (L6-24)"]
  nTimelineBuilder_build_timeline -->|"PredictionTimeline"| t_nPredictionTimelinePredictionTimeline["PredictionTimeline @systems/prediction/models.py"]
  i_nPredictionSystem___init__systems_prediction_system_py_43____["PredictionSystem.__init__"] --> nsystems_prediction_timeline_builder_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TimelineBuilder.build_timeline` L20 -> `PredictionTimeline` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Sorts and compiles predicted events into ordered future timelines.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `TimelineBuilder.build_timeline` L8.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/prediction/validation_engine.py`

### Q1. WHAT IS IT?

- Path: `systems/prediction/validation_engine.py:1-113` (verified length 113 lines, 5073 bytes).
- Classes: `ValidationEngine` L7-113 (bases: IValidationEngine, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nValidationEngine["ValidationEngine (L7-113)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Calculates accuracy, FP/FN rates, ECE calibration error, and spatial drift errors.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ValidationEngine.validate_historical_prediction` L9.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `systems/primitives/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *systems.primitives — Canonical Atomic Executable Primitives package for Ultron cognitive architecture.  Defines the contract-validated atomic primitive actions (ACQUIRE, LOCATE, READ, WRITE, TRANSFORM*

- Path: `systems/primitives/__init__.py:1-16` (verified length 16 lines, 463 bytes).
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

- [INFERRED] Stated intent: *systems.primitives — Canonical Atomic Executable Primitives package for Ultron cognitive architecture.  Defines the contract-validated atomic primitive actions (ACQUIRE, LOCATE, READ, WRITE, TRANSFORM*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: one rollout engine over World causal edges, versus per-domain predictor classes.
- Canon anchor: Laws 8, 18 (continuous prediction, horizon decay) (`04 §1 prediction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.

