# Slice `s07_systems_goal_identity` — Goal + Identity

**Files in slice:** 75 | **Lines:** 5757 | **Verified edges:** 380 | **Dead callables:** 110

**Canon anchor:** Laws 5, 8, 9, 17 (goal lifecycle, self continuity) — `04 §2 goals; 01 §4 Self vs Identity`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/goal/__init__.py` | 50 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/goal/arbiter.py` | 30 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 3 | `systems/goal/budget.py` | 35 | 1 | 0 | 2 | 4 | 0 | AST_FULL_SCAN |
| 4 | `systems/goal/config.py` | 12 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 5 | `systems/goal/exceptions.py` | 19 | 5 | 0 | 0 | 6 | 0 | AST_FULL_SCAN |
| 6 | `systems/goal/factory.py` | 92 | 1 | 1 | 4 | 2 | 0 | AST_FULL_SCAN |
| 7 | `systems/goal/hierarchy.py` | 57 | 1 | 0 | 8 | 6 | 0 | AST_FULL_SCAN |
| 8 | `systems/goal/history.py` | 45 | 1 | 0 | 2 | 3 | 0 | AST_FULL_SCAN |
| 9 | `systems/goal/hooks.py` | 37 | 1 | 0 | 0 | 5 | 2 | AST_FULL_SCAN |
| 10 | `systems/goal/interfaces.py` | 69 | 6 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 11 | `systems/goal/manager/__init__.py` | 11 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 12 | `systems/goal/manager/activation_manager.py` | 27 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 13 | `systems/goal/manager/completion_manager.py` | 66 | 1 | 0 | 5 | 4 | 0 | AST_FULL_SCAN |
| 14 | `systems/goal/manager/lifecycle_manager.py` | 54 | 1 | 0 | 5 | 2 | 0 | AST_FULL_SCAN |
| 15 | `systems/goal/manager/transition_manager.py` | 60 | 1 | 0 | 2 | 3 | 0 | AST_FULL_SCAN |
| 16 | `systems/goal/models.py` | 240 | 17 | 0 | 1 | 46 | 0 | AST_FULL_SCAN |
| 17 | `systems/goal/persistence/__init__.py` | 6 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 18 | `systems/goal/persistence/goal_store.py` | 453 | 1 | 0 | 34 | 23 | 5 | AST_FULL_SCAN |
| 19 | `systems/goal/planner/__init__.py` | 11 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 20 | `systems/goal/planner/cbr_engine.py` | 233 | 2 | 0 | 20 | 18 | 8 | AST_FULL_SCAN |
| 21 | `systems/goal/planner/constraint_builder.py` | 29 | 1 | 0 | 1 | 0 | 0 | AST_FULL_SCAN |
| 22 | `systems/goal/planner/decomposition.py` | 180 | 1 | 0 | 7 | 6 | 4 | AST_FULL_SCAN |
| 23 | `systems/goal/planner/htn_planner.py` | 282 | 3 | 0 | 12 | 9 | 4 | AST_FULL_SCAN |
| 24 | `systems/goal/planner/planner.py` | 25 | 1 | 0 | 4 | 2 | 0 | AST_FULL_SCAN |
| 25 | `systems/goal/planner/primitive_registry.py` | 214 | 2 | 0 | 1 | 1 | 0 | AST_FULL_SCAN |
| 26 | `systems/goal/planner/template_expander.py` | 72 | 1 | 0 | 4 | 1 | 0 | AST_FULL_SCAN |
| 27 | `systems/goal/prioritizer/__init__.py` | 11 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 28 | `systems/goal/prioritizer/fusion.py` | 21 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 29 | `systems/goal/prioritizer/prioritizer.py` | 34 | 1 | 0 | 4 | 3 | 0 | AST_FULL_SCAN |
| 30 | `systems/goal/prioritizer/scorer.py` | 44 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 31 | `systems/goal/registry/__init__.py` | 11 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 32 | `systems/goal/registry/indexes.py` | 51 | 1 | 0 | 0 | 6 | 0 | AST_FULL_SCAN |
| 33 | `systems/goal/registry/persistence.py` | 133 | 1 | 0 | 6 | 0 | 1 | AST_FULL_SCAN |
| 34 | `systems/goal/registry/registry.py` | 152 | 1 | 0 | 13 | 14 | 0 | AST_FULL_SCAN |
| 35 | `systems/goal/registry/snapshots.py` | 47 | 1 | 0 | 2 | 1 | 0 | AST_FULL_SCAN |
| 36 | `systems/goal/stack.py` | 116 | 2 | 0 | 1 | 3 | 0 | AST_FULL_SCAN |
| 37 | `systems/goal/statistics.py` | 76 | 1 | 0 | 1 | 4 | 0 | AST_FULL_SCAN |
| 38 | `systems/goal/system.py` | 486 | 1 | 0 | 77 | 9 | 18 | AST_FULL_SCAN |
| 39 | `systems/goal/tracker/__init__.py` | 11 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 40 | `systems/goal/tracker/distance.py` | 18 | 1 | 0 | 1 | 1 | 0 | AST_FULL_SCAN |
| 41 | `systems/goal/tracker/milestones.py` | 38 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 42 | `systems/goal/tracker/progress.py` | 10 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 43 | `systems/goal/tracker/tracker.py` | 29 | 1 | 0 | 4 | 2 | 0 | AST_FULL_SCAN |
| 44 | `systems/identity/__init__.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 45 | `systems/identity/beliefs/resolver.py` | 13 | 1 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 46 | `systems/identity/budget/manager.py` | 32 | 1 | 0 | 1 | 4 | 0 | AST_FULL_SCAN |
| 47 | `systems/identity/config.py` | 44 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 48 | `systems/identity/config_loader.py` | 37 | 1 | 0 | 2 | 1 | 0 | AST_FULL_SCAN |
| 49 | `systems/identity/consistency/engine.py` | 50 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 50 | `systems/identity/constants/metadata.py` | 16 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 51 | `systems/identity/core/creator_authenticator.py` | 114 | 1 | 0 | 1 | 9 | 3 | AST_FULL_SCAN |
| 52 | `systems/identity/core/identity_core.py` | 17 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 53 | `systems/identity/evolution/manager.py` | 28 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 54 | `systems/identity/exceptions.py` | 19 | 5 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 55 | `systems/identity/health/monitor.py` | 39 | 1 | 0 | 1 | 5 | 2 | AST_FULL_SCAN |
| 56 | `systems/identity/history/backend.py` | 30 | 1 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 57 | `systems/identity/hooks/registry.py` | 33 | 1 | 0 | 0 | 4 | 2 | AST_FULL_SCAN |
| 58 | `systems/identity/interfaces.py` | 48 | 7 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 59 | `systems/identity/models.py` | 126 | 14 | 0 | 0 | 33 | 0 | AST_FULL_SCAN |
| 60 | `systems/identity/preferences/manager.py` | 21 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 61 | `systems/identity/registry.py` | 32 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 62 | `systems/identity/relationships/manager.py` | 20 | 1 | 0 | 3 | 3 | 0 | AST_FULL_SCAN |
| 63 | `systems/identity/replay/manager.py` | 68 | 1 | 0 | 3 | 0 | 1 | AST_FULL_SCAN |
| 64 | `systems/identity/roles/manager.py` | 17 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 65 | `systems/identity/self_store.py` | 475 | 1 | 3 | 48 | 36 | 27 | AST_FULL_SCAN |
| 66 | `systems/identity/serialization/__init__.py` | 4 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 67 | `systems/identity/serialization/deserializer.py` | 69 | 1 | 0 | 7 | 0 | 0 | AST_FULL_SCAN |
| 68 | `systems/identity/serialization/serializer.py` | 58 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 69 | `systems/identity/statistics/tracker.py` | 63 | 1 | 0 | 1 | 8 | 0 | AST_FULL_SCAN |
| 70 | `systems/identity/system.py` | 487 | 1 | 0 | 86 | 5 | 7 | AST_FULL_SCAN |
| 71 | `systems/identity/traits/manager.py` | 28 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 72 | `systems/identity/trust/manager.py` | 13 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 73 | `systems/identity/validation/belief_validator.py` | 20 | 1 | 0 | 2 | 3 | 0 | AST_FULL_SCAN |
| 74 | `systems/identity/validation/continuity_validator.py` | 21 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 75 | `systems/identity/validation/drift_validator.py` | 15 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_MEMORY_STORES -.-> nSG_CONNECTOR
```


---

## `systems/goal/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/__init__.py:1-50` (verified length 50 lines, 1432 bytes).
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
- [INFERRED] The file is a systems module wired through 31 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/arbiter.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/arbiter.py:1-30` (verified length 30 lines, 1306 bytes).
- Classes: `GoalArbiter` L5-30 (bases: IGoalArbiter, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x2 (e.g. `GoalArbiter`).

```mermaid
flowchart LR
  nGoalArbiter["GoalArbiter (L5-30)"]
  i_nGoalSystem___init__systems_goal_system_py_81____systems_goal["GoalSystem.__init__"] --> nsystems_goal_arbiter_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_301____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_arbiter_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Arbitrates resource and logical conflicts between competing active goals. Resolves contentions by prioritizing higher fused-score goals and withholding resources from lower ones.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/budget.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/budget.py:1-35` (verified length 35 lines, 1517 bytes).
- Classes: `GoalBudgetManager` L4-35 (bases: object, 4 methods).
- Owned state: instance attributes `GoalBudgetManager.start_time` L10, `GoalBudgetManager.max_latency_ms` L11, `GoalBudgetManager.max_recursion_depth` L12
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x4 (e.g. `GoalBudgetManager.__init__`).

Outgoing callees/channels: `CALL GoalBudgetExceededError` x2.

Evidence lines: `systems/goal/budget.py:24 -> systems/goal/exceptions.py:GoalBudgetExceededError`, `systems/goal/budget.py:32 -> systems/goal/exceptions.py:GoalBudgetExceededError`.

```mermaid
flowchart LR
  nGoalBudgetManager["GoalBudgetManager (L4-35)"]
  nGoalBudgetManager_check_time -->|"GoalBudgetExceededError"| t_nGoalBudgetExceededErrorGoalBudgetExceededError["GoalBudgetExceededError @systems/goal/exceptions.py"]
  nGoalBudgetManager_verify_depth -->|"GoalBudgetExceededError"| t_nGoalBudgetExceededErrorGoalBudgetExceededError["GoalBudgetExceededError @systems/goal/exceptions.py"]
  i_nGoalSystem___init__systems_goal_system_py_68____systems_goal["GoalSystem.__init__"] --> nsystems_goal_budget_py
  i_nGoalSystem___init__systems_goal_system_py_68____systems_goal["GoalSystem.__init__"] --> nsystems_goal_budget_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_233____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_budget_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_266____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_budget_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalBudgetManager.check_time` L24 -> `GoalBudgetExceededError` [CALL/LIVE_WIRED]
1. `GoalBudgetManager.verify_depth` L32 -> `GoalBudgetExceededError` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monitors computational resource usage (latency, memory limits, recursion depth) within the Goal System execution cycle.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalBudgetManager.verify_depth` L29.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/config.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/config.py:1-12` (verified length 12 lines, 359 bytes).
- Classes: `GoalConfig` L4-12 (bases: object, 0 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x1 (e.g. `GoalConfig`).

```mermaid
flowchart LR
  nGoalConfig["GoalConfig (L4-12)"]
  i_nGoalSystem___init__systems_goal_system_py_67____systems_goal["GoalSystem.__init__"] --> nsystems_goal_config_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem-wide limits and execution configuration parameters.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/exceptions.py:1-19` (verified length 19 lines, 605 bytes).
- Classes: `GoalError` L1-3 (bases: Exception, 0 methods); `GoalValidationError` L5-7 (bases: GoalError, 0 methods); `GoalConflictError` L9-11 (bases: GoalError, 0 methods); `GoalHierarchyError` L13-15 (bases: GoalError, 0 methods); `GoalBudgetExceededError` L17-19 (bases: GoalError, 0 methods).
- Owned state: module-level definitions only (5 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/hierarchy.py` x3 (e.g. `GoalHierarchyError`); `systems/goal/budget.py` x2 (e.g. `GoalBudgetExceededError`); `systems/goal/manager/transition_manager.py` x1 (e.g. `GoalValidationError`).

```mermaid
flowchart LR
  nGoalError["GoalError (L1-3)"]
  nGoalValidationError["GoalValidationError (L5-7)"]
  nGoalConflictError["GoalConflictError (L9-11)"]
  nGoalHierarchyError["GoalHierarchyError (L13-15)"]
  nGoalBudgetExceededError["GoalBudgetExceededError (L17-19)"]
  i_nGoalBudgetManager_check_timesystems_goal_budget_py_24____sys["GoalBudgetManager.check_time"] --> nsystems_goal_exceptions_py
  i_nGoalBudgetManager_verify_depthsystems_goal_budget_py_32____s["GoalBudgetManager.verify_depth"] --> nsystems_goal_exceptions_py
  i_nGoalHierarchy_validate_insertionsystems_goal_hierarchy_py_18["GoalHierarchy.validate_insertion"] --> nsystems_goal_exceptions_py
  i_nGoalHierarchy_validate_insertionsystems_goal_hierarchy_py_24["GoalHierarchy.validate_insertion"] --> nsystems_goal_exceptions_py
  i_nGoalHierarchy_validate_insertionsystems_goal_hierarchy_py_30["GoalHierarchy.validate_insertion"] --> nsystems_goal_exceptions_py
  i_nGoalTransitionManager__validate_transitionsystems_goal_manag["GoalTransitionManager._validate_transition"] --> nsystems_goal_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception for all goal subsystem errors.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/factory.py`

### Q1. WHAT IS IT?

Module docstring: *GoalNodeFactory — Dynamic Goal Construction Engine. Creates typed canonical GoalNodes dynamically from (Observation, Intent, Priority) without hardcoded prompt templates or static strings.*

- Path: `systems/goal/factory.py:1-92` (verified length 92 lines, 2911 bytes).
- Classes: `GoalNodeFactory` L13-81 (bases: object, 2 methods).
- Module functions: `create_interrupt_goal()` L84.
- Owned state: module-level definitions only (1 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/cognitive_orchestrator.py` x1 (e.g. `GoalNodeFactory.create_interrupt_goal`); `systems/executive/executive.py` x1 (e.g. `GoalNodeFactory.create_interrupt_goal`).

Outgoing callees/channels: `CALL TruthMetadata` x2; `CALL GoalNode` x2.

Evidence lines: `systems/goal/factory.py:40 -> models/knowledge_rep.py:TruthMetadata`, `systems/goal/factory.py:46 -> models/knowledge_rep.py:GoalNode`, `systems/goal/factory.py:66 -> models/knowledge_rep.py:TruthMetadata`, `systems/goal/factory.py:71 -> models/knowledge_rep.py:GoalNode`.

```mermaid
flowchart LR
  nGoalNodeFactory["GoalNodeFactory (L13-81)"]
  ncreate_interrupt_goal(["create_interrupt_goal() L84"])
  nGoalNodeFactory_create_interrupt_goal -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nGoalNodeFactory_create_interrupt_goal -->|"GoalNode"| t_nGoalNodeGoalNode["GoalNode @models/knowledge_rep.py"]
  nGoalNodeFactory_create_dynamic_goal -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nGoalNodeFactory_create_dynamic_goal -->|"GoalNode"| t_nGoalNodeGoalNode["GoalNode @models/knowledge_rep.py"]
  i_nCognitiveOrchestrator__check_and_handle_interruptssystems_ex["CognitiveOrchestrator._check_and_handle_interrupts"] --> nsystems_goal_factory_py
  i_nExecutive__handle_living_interruptsystems_executive_executiv["Executive._handle_living_interrupt"] --> nsystems_goal_factory_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalNodeFactory.create_interrupt_goal` L40 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `GoalNodeFactory.create_interrupt_goal` L46 -> `GoalNode` [CALL/LIVE_WIRED]
1. `GoalNodeFactory.create_dynamic_goal` L66 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `GoalNodeFactory.create_dynamic_goal` L71 -> `GoalNode` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *GoalNodeFactory — Dynamic Goal Construction Engine. Creates typed canonical GoalNodes dynamically from (Observation, Intent, Priority) without hardcoded prompt templates or static strings.*.
- [INFERRED] Class-level contract: *Constructs dynamic canonical GoalNode objects from live cognitive inputs. Strict Rule 10 Compliance: No hardcoded string templates or canned goals.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalNodeFactory.create_dynamic_goal` L59, `create_interrupt_goal` L84.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/hierarchy.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/hierarchy.py:1-57` (verified length 57 lines, 2563 bytes).
- Classes: `GoalHierarchy` L7-57 (bases: IGoalHierarchy, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/hierarchy.py` x5 (e.g. `GoalHierarchy._locate_node`); `systems/goal/system.py` x1 (e.g. `GoalHierarchy`).

Outgoing callees/channels: `CALL GoalHierarchy._locate_node` x4; `CALL GoalHierarchyError` x3; `CALL GoalHierarchy.is_ancestor` x1.

Evidence lines: `systems/goal/hierarchy.py:18 -> systems/goal/exceptions.py:GoalHierarchyError`, `systems/goal/hierarchy.py:22 -> systems/goal/hierarchy.py:GoalHierarchy._locate_node`, `systems/goal/hierarchy.py:24 -> systems/goal/exceptions.py:GoalHierarchyError`, `systems/goal/hierarchy.py:29 -> systems/goal/hierarchy.py:GoalHierarchy.is_ancestor`, `systems/goal/hierarchy.py:30 -> systems/goal/exceptions.py:GoalHierarchyError`, `systems/goal/hierarchy.py:37 -> systems/goal/hierarchy.py:GoalHierarchy._locate_node`, `systems/goal/hierarchy.py:42 -> systems/goal/hierarchy.py:GoalHierarchy._locate_node`, `systems/goal/hierarchy.py:46 -> systems/goal/hierarchy.py:GoalHierarchy._locate_node`.

```mermaid
flowchart LR
  nGoalHierarchy["GoalHierarchy (L7-57)"]
  nGoalHierarchy_validate_insertion -->|"GoalHierarchyError"| t_nGoalHierarchyErrorGoalHierarchyError["GoalHierarchyError @systems/goal/exceptions.py"]
  nGoalHierarchy_validate_insertion -->|"_locate_node"| t_nGoalHierarchyGoalHierarchy__locate_node["GoalHierarchy._locate_node @systems/goal/hierarchy.py"]
  nGoalHierarchy_validate_insertion -->|"is_ancestor"| t_nGoalHierarchyGoalHierarchy_is_ancestor["GoalHierarchy.is_ancestor @systems/goal/hierarchy.py"]
  nGoalHierarchy_get_depth -->|"_locate_node"| t_nGoalHierarchyGoalHierarchy__locate_node["GoalHierarchy._locate_node @systems/goal/hierarchy.py"]
  nGoalHierarchy_is_ancestor -->|"_locate_node"| t_nGoalHierarchyGoalHierarchy__locate_node["GoalHierarchy._locate_node @systems/goal/hierarchy.py"]
  i_nGoalHierarchy_validate_insertionsystems_goal_hierarchy_py_22["GoalHierarchy.validate_insertion"] --> nsystems_goal_hierarchy_py
  i_nGoalHierarchy_validate_insertionsystems_goal_hierarchy_py_29["GoalHierarchy.validate_insertion"] --> nsystems_goal_hierarchy_py
  i_nGoalHierarchy_get_depthsystems_goal_hierarchy_py_37____syste["GoalHierarchy.get_depth"] --> nsystems_goal_hierarchy_py
  i_nGoalHierarchy_is_ancestorsystems_goal_hierarchy_py_42____sys["GoalHierarchy.is_ancestor"] --> nsystems_goal_hierarchy_py
  i_nGoalHierarchy_is_ancestorsystems_goal_hierarchy_py_46____sys["GoalHierarchy.is_ancestor"] --> nsystems_goal_hierarchy_py
  i_nGoalSystem___init__systems_goal_system_py_79____systems_goal["GoalSystem.__init__"] --> nsystems_goal_hierarchy_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalHierarchy.validate_insertion` L18 -> `GoalHierarchyError` [CALL/LIVE_WIRED]
1. `GoalHierarchy.validate_insertion` L22 -> `GoalHierarchy._locate_node` [CALL/LIVE_WIRED]
1. `GoalHierarchy.validate_insertion` L24 -> `GoalHierarchyError` [CALL/LIVE_WIRED]
1. `GoalHierarchy.validate_insertion` L29 -> `GoalHierarchy.is_ancestor` [CALL/LIVE_WIRED]
1. `GoalHierarchy.validate_insertion` L30 -> `GoalHierarchyError` [CALL/LIVE_WIRED]
1. `GoalHierarchy.get_depth` L37 -> `GoalHierarchy._locate_node` [CALL/LIVE_WIRED]
1. `GoalHierarchy.is_ancestor` L42 -> `GoalHierarchy._locate_node` [CALL/LIVE_WIRED]
1. `GoalHierarchy.is_ancestor` L46 -> `GoalHierarchy._locate_node` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinates structural relationship checks (cycle checking, ancestor tracing, and depth validation) within the Goal Forest snapshots.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 8 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalHierarchy.validate_insertion` L12, `GoalHierarchy.get_depth` L35.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/history.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/history.py:1-45` (verified length 45 lines, 1801 bytes).
- Classes: `GoalHistoryTracker` L6-45 (bases: object, 3 methods).
- Owned state: instance attributes `GoalHistoryTracker.capacity` L12, `GoalHistoryTracker._lock` L13, `GoalHistoryTracker._history` L14, `GoalHistoryTracker._insertion_order` L15
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x3 (e.g. `GoalHistoryTracker.__init__`).

Outgoing callees/channels: `CALL GoalHistory` x2.

Evidence lines: `systems/goal/history.py:26 -> systems/goal/models.py:GoalHistory`, `systems/goal/history.py:36 -> systems/goal/models.py:GoalHistory`.

```mermaid
flowchart LR
  nGoalHistoryTracker["GoalHistoryTracker (L6-45)"]
  nGoalHistoryTracker_record_transition -->|"GoalHistory"| t_nGoalHistoryGoalHistory["GoalHistory @systems/goal/models.py"]
  i_nGoalSystem___init__systems_goal_system_py_71____systems_goal["GoalSystem.__init__"] --> nsystems_goal_history_py
  i_nGoalSystem___init__systems_goal_system_py_71____systems_goal["GoalSystem.__init__"] --> nsystems_goal_history_py
  i_nGoalSystem__log_history_on_transitionsystems_goal_system_py_["GoalSystem._log_history_on_transition"] --> nsystems_goal_history_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalHistoryTracker.record_transition` L26 -> `GoalHistory` [CALL/LIVE_WIRED]
1. `GoalHistoryTracker.record_transition` L36 -> `GoalHistory` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe bounded ring buffer capturing history transition sequences across the active goal forest.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalHistoryTracker.get_history` L42.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/hooks.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/hooks.py:1-37` (verified length 37 lines, 1604 bytes).
- Classes: `GoalHooksRegistry` L7-37 (bases: object, 5 methods).
- Owned state: instance attributes `GoalHooksRegistry._pre_hooks` L12, `GoalHooksRegistry._post_hooks` L13
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x5 (e.g. `GoalHooksRegistry.__init__`).

```mermaid
flowchart LR
  nGoalHooksRegistry["GoalHooksRegistry (L7-37)"]
  i_nGoalSystem___init__systems_goal_system_py_70____systems_goal["GoalSystem.__init__"] --> nsystems_goal_hooks_py
  i_nGoalSystem___init__systems_goal_system_py_70____systems_goal["GoalSystem.__init__"] --> nsystems_goal_hooks_py
  i_nGoalSystem___init__systems_goal_system_py_96____systems_goal["GoalSystem.__init__"] --> nsystems_goal_hooks_py
  i_nGoalSystem___init__systems_goal_system_py_97____systems_goal["GoalSystem.__init__"] --> nsystems_goal_hooks_py
  i_nGoalSystem___init__systems_goal_system_py_98____systems_goal["GoalSystem.__init__"] --> nsystems_goal_hooks_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (lines 28, 36)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages registration and execution of pre- and post-state transition hooks.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/goal/hooks.py:28, 36 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 28,36).
- Dead callables in this file: `GoalHooksRegistry.register_pre_transition` L15, `GoalHooksRegistry.trigger_pre_transition` L23, `GoalHooksRegistry.trigger_post_transition` L31.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/interfaces.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/interfaces.py:1-69` (verified length 69 lines, 2037 bytes).
- Classes: `IGoalRegistry` L9-28 (bases: ABC, 5 methods); `IGoalHierarchy` L30-41 (bases: ABC, 3 methods); `IGoalPrioritizer` L43-46 (bases: ABC, 1 methods); `IGoalArbiter` L48-51 (bases: ABC, 1 methods); `IGoalTracker` L53-56 (bases: ABC, 1 methods); `IGoalManager` L58-69 (bases: ABC, 3 methods).
- Owned state: module-level definitions only (6 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIGoalRegistry["IGoalRegistry (L9-28)"]
  nIGoalHierarchy["IGoalHierarchy (L30-41)"]
  nIGoalPrioritizer["IGoalPrioritizer (L43-46)"]
  nIGoalArbiter["IGoalArbiter (L48-51)"]
  nIGoalTracker["IGoalTracker (L53-56)"]
  nIGoalManager["IGoalManager (L58-69)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 9 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/manager/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/manager/__init__.py:1-11` (verified length 11 lines, 424 bytes).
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
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/manager/activation_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/manager/activation_manager.py:1-27` (verified length 27 lines, 1125 bytes).
- Classes: `GoalActivationManager` L5-26 (bases: object, 5 methods).
- Owned state: instance attributes `GoalActivationManager.transition_mgr` L10
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x3 (e.g. `GoalActivationManager.__init__`).

```mermaid
flowchart LR
  nGoalActivationManager["GoalActivationManager (L5-26)"]
  i_nGoalSystem___init__systems_goal_system_py_88____systems_goal["GoalSystem.__init__"] --> nsystems_goal_manager_activation_manager_py
  i_nGoalSystem___init__systems_goal_system_py_88____systems_goal["GoalSystem.__init__"] --> nsystems_goal_manager_activation_manager_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_307____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_manager_activation_manager_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Handles Executive-directed goal activations, suspensions, and resumptions.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalActivationManager.enqueue` L12, `GoalActivationManager.activate` L16, `GoalActivationManager.resume` L24.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/manager/completion_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/manager/completion_manager.py:1-66` (verified length 66 lines, 2951 bytes).
- Classes: `GoalCompletionManager` L6-65 (bases: object, 6 methods).
- Owned state: instance attributes `GoalCompletionManager.transition_mgr` L12, `GoalCompletionManager.statistics` L13
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x4 (e.g. `GoalCompletionManager.__init__`).

Outgoing callees/channels: `CALL GoalResult` x5.

Evidence lines: `systems/goal/manager/completion_manager.py:17 -> systems/goal/models.py:GoalResult`, `systems/goal/manager/completion_manager.py:27 -> systems/goal/models.py:GoalResult`, `systems/goal/manager/completion_manager.py:37 -> systems/goal/models.py:GoalResult`, `systems/goal/manager/completion_manager.py:48 -> systems/goal/models.py:GoalResult`, `systems/goal/manager/completion_manager.py:59 -> systems/goal/models.py:GoalResult`.

```mermaid
flowchart LR
  nGoalCompletionManager["GoalCompletionManager (L6-65)"]
  nGoalCompletionManager_complete_success -->|"GoalResult"| t_nGoalResultGoalResult["GoalResult @systems/goal/models.py"]
  nGoalCompletionManager_complete_failure -->|"GoalResult"| t_nGoalResultGoalResult["GoalResult @systems/goal/models.py"]
  nGoalCompletionManager_cancel -->|"GoalResult"| t_nGoalResultGoalResult["GoalResult @systems/goal/models.py"]
  nGoalCompletionManager_expire -->|"GoalResult"| t_nGoalResultGoalResult["GoalResult @systems/goal/models.py"]
  nGoalCompletionManager_abort -->|"GoalResult"| t_nGoalResultGoalResult["GoalResult @systems/goal/models.py"]
  i_nGoalSystem___init__systems_goal_system_py_89____systems_goal["GoalSystem.__init__"] --> nsystems_goal_manager_completion_manager_py
  i_nGoalSystem___init__systems_goal_system_py_89____systems_goal["GoalSystem.__init__"] --> nsystems_goal_manager_completion_manager_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_274____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_manager_completion_manager_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_279____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_manager_completion_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalCompletionManager.complete_success` L17 -> `GoalResult` [CALL/LIVE_WIRED]
1. `GoalCompletionManager.complete_failure` L27 -> `GoalResult` [CALL/LIVE_WIRED]
1. `GoalCompletionManager.cancel` L37 -> `GoalResult` [CALL/LIVE_WIRED]
1. `GoalCompletionManager.expire` L48 -> `GoalResult` [CALL/LIVE_WIRED]
1. `GoalCompletionManager.abort` L59 -> `GoalResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinates goal final outcomes, mapping results to COMPLETED, FAILED, CANCELLED, EXPIRED, or ABORTED status and updating statistics.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalCompletionManager.complete_failure` L25, `GoalCompletionManager.cancel` L35, `GoalCompletionManager.abort` L57.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/manager/lifecycle_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/manager/lifecycle_manager.py:1-54` (verified length 54 lines, 2127 bytes).
- Classes: `GoalLifecycleManager` L6-53 (bases: object, 3 methods).
- Owned state: instance attributes `GoalLifecycleManager.registry` L12, `GoalLifecycleManager.hierarchy` L13
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x2 (e.g. `GoalLifecycleManager.__init__`).

Outgoing callees/channels: `CALL Goal` x1; `CALL GoalPriority` x1; `CALL GoalConstraint` x1; `CALL GoalContext` x1; `CALL GoalCandidate` x1.

Evidence lines: `systems/goal/manager/lifecycle_manager.py:27 -> systems/goal/models.py:Goal`, `systems/goal/manager/lifecycle_manager.py:35 -> systems/goal/models.py:GoalPriority`, `systems/goal/manager/lifecycle_manager.py:36 -> systems/goal/models.py:GoalConstraint`, `systems/goal/manager/lifecycle_manager.py:37 -> systems/goal/models.py:GoalContext`, `systems/goal/manager/lifecycle_manager.py:41 -> systems/goal/models.py:GoalCandidate`.

```mermaid
flowchart LR
  nGoalLifecycleManager["GoalLifecycleManager (L6-53)"]
  nGoalLifecycleManager_create_candidate -->|"Goal"| t_nGoalGoal["Goal @systems/goal/models.py"]
  nGoalLifecycleManager_create_candidate -->|"GoalPriority"| t_nGoalPriorityGoalPriority["GoalPriority @systems/goal/models.py"]
  nGoalLifecycleManager_create_candidate -->|"GoalConstraint"| t_nGoalConstraintGoalConstraint["GoalConstraint @systems/goal/models.py"]
  nGoalLifecycleManager_create_candidate -->|"GoalContext"| t_nGoalContextGoalContext["GoalContext @systems/goal/models.py"]
  nGoalLifecycleManager_create_candidate -->|"GoalCandidate"| t_nGoalCandidateGoalCandidate["GoalCandidate @systems/goal/models.py"]
  i_nGoalSystem___init__systems_goal_system_py_87____systems_goal["GoalSystem.__init__"] --> nsystems_goal_manager_lifecycle_manager_py
  i_nGoalSystem___init__systems_goal_system_py_87____systems_goal["GoalSystem.__init__"] --> nsystems_goal_manager_lifecycle_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalLifecycleManager.create_candidate` L27 -> `Goal` [CALL/LIVE_WIRED]
1. `GoalLifecycleManager.create_candidate` L35 -> `GoalPriority` [CALL/LIVE_WIRED]
1. `GoalLifecycleManager.create_candidate` L36 -> `GoalConstraint` [CALL/LIVE_WIRED]
1. `GoalLifecycleManager.create_candidate` L37 -> `GoalContext` [CALL/LIVE_WIRED]
1. `GoalLifecycleManager.create_candidate` L41 -> `GoalCandidate` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Handles initialization of GoalCandidate objectives and coordinates initial registry insertion and structural validations.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalLifecycleManager.create_candidate` L15, `GoalLifecycleManager.register_goal` L43.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/manager/transition_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/manager/transition_manager.py:1-60` (verified length 60 lines, 2608 bytes).
- Classes: `GoalTransitionManager` L8-59 (bases: object, 3 methods).
- Owned state: instance attributes `GoalTransitionManager.registry` L14, `GoalTransitionManager.hooks` L15
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x2 (e.g. `GoalTransitionManager.__init__`); `systems/goal/manager/transition_manager.py` x1 (e.g. `GoalTransitionManager._validate_transition`).

Outgoing callees/channels: `CALL GoalTransitionManager._validate_transition` x1; `CALL GoalValidationError` x1.

Evidence lines: `systems/goal/manager/transition_manager.py:24 -> systems/goal/manager/transition_manager.py:GoalTransitionManager._validate_transition`, `systems/goal/manager/transition_manager.py:57 -> systems/goal/exceptions.py:GoalValidationError`.

```mermaid
flowchart LR
  nGoalTransitionManager["GoalTransitionManager (L8-59)"]
  nGoalTransitionManager_transition_to -->|"_validate_transition"| t_nGoalTransitionManagerGoalTransitionManager__validate_transit["GoalTransitionManager._validate_transition @systems/goal/manager/transition_manager.py"]
  nGoalTransitionManager__validate_transition -->|"GoalValidationError"| t_nGoalValidationErrorGoalValidationError["GoalValidationError @systems/goal/exceptions.py"]
  i_nGoalTransitionManager_transition_tosystems_goal_manager_tran["GoalTransitionManager.transition_to"] --> nsystems_goal_manager_transition_manager_py
  i_nGoalSystem___init__systems_goal_system_py_86____systems_goal["GoalSystem.__init__"] --> nsystems_goal_manager_transition_manager_py
  i_nGoalSystem___init__systems_goal_system_py_86____systems_goal["GoalSystem.__init__"] --> nsystems_goal_manager_transition_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalTransitionManager.transition_to` L24 -> `GoalTransitionManager._validate_transition` [CALL/LIVE_WIRED]
1. `GoalTransitionManager._validate_transition` L57 -> `GoalValidationError` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Governs state transitions of the Goal status machine, validating allowed hops and triggering registered cognitive hooks.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalTransitionManager.transition_to` L17.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/models.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/models.py:1-240` (verified length 240 lines, 9248 bytes).
- Classes: `GoalStatus` L7-18 (bases: Enum, 0 methods); `ConflictResolutionStrategy` L20-24 (bases: Enum, 0 methods); `GoalBudget` L27-31 (bases: object, 0 methods); `GoalConstraint` L34-40 (bases: object, 0 methods); `GoalPriority` L43-116 (bases: object, 1 methods); `GoalContext` L119-123 (bases: object, 0 methods); `GoalProgress` L126-131 (bases: object, 0 methods); `GoalResult` L134-139 (bases: object, 0 methods); `Goal` L142-167 (bases: object, 1 methods); `GoalHierarchyNode` L170-177 (bases: object, 0 methods); `GoalTree` L180-186 (bases: object, 0 methods); `GoalCandidate` L189-192 (bases: object, 0 methods).
- Owned state: module-level definitions only (17 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 46, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/registry/persistence.py` x6 (e.g. `GoalPriority`); `systems/goal/system.py` x6 (e.g. `Goal`); `systems/goal/manager/completion_manager.py` x5 (e.g. `GoalResult`); `systems/goal/manager/lifecycle_manager.py` x5 (e.g. `Goal`); `systems/goal/planner/template_expander.py` x4 (e.g. `Goal`); `systems/goal/registry/registry.py` x4 (e.g. `GoalHierarchyNode`); `systems/goal/planner/decomposition.py` x3 (e.g. `GoalConstraint`); `systems/maintenance/curiosity.py` x3 (e.g. `GoalPriority`); `systems/executive/executive.py` x2 (e.g. `Goal`); `systems/goal/history.py` x2 (e.g. `GoalHistory`).

Outgoing callees/channels: `CALL PriorityFuser.fuse_scores` x1.

Evidence lines: `systems/goal/models.py:105 -> systems/goal/prioritizer/fusion.py:PriorityFuser.fuse_scores`.

```mermaid
flowchart LR
  nGoalStatus["GoalStatus (L7-18)"]
  nConflictResolutionStrategy["ConflictResolutionStrategy (L20-24)"]
  nGoalBudget["GoalBudget (L27-31)"]
  nGoalConstraint["GoalConstraint (L34-40)"]
  nGoalPriority["GoalPriority (L43-116)"]
  nGoalContext["GoalContext (L119-123)"]
  nGoalProgress["GoalProgress (L126-131)"]
  nGoalResult["GoalResult (L134-139)"]
  nGoal["Goal (L142-167)"]
  nGoalHierarchyNode["GoalHierarchyNode (L170-177)"]
  nGoalTree["GoalTree (L180-186)"]
  nGoalCandidate["GoalCandidate (L189-192)"]
  nGoalSet["GoalSet (L195-201)"]
  nGoalPriorityList["GoalPriorityList (L204-207)"]
  nGoalPriority_recompute_fused -->|"fuse_scores"| t_nPriorityFuserPriorityFuser_fuse_scores["PriorityFuser.fuse_scores @systems/goal/prioritizer/fusion.py"]
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2479["Executive._run_cycle_core"] --> nsystems_goal_models_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2484["Executive._run_cycle_core"] --> nsystems_goal_models_py
  i_nGoalHistoryTracker_record_transitionsystems_goal_history_py_["GoalHistoryTracker.record_transition"] --> nsystems_goal_models_py
  i_nGoalHistoryTracker_record_transitionsystems_goal_history_py_["GoalHistoryTracker.record_transition"] --> nsystems_goal_models_py
  i_nGoalCompletionManager_complete_successsystems_goal_manager_c["GoalCompletionManager.complete_success"] --> nsystems_goal_models_py
  i_nGoalCompletionManager_complete_failuresystems_goal_manager_c["GoalCompletionManager.complete_failure"] --> nsystems_goal_models_py
  i_nGoalCompletionManager_cancelsystems_goal_manager_completion_["GoalCompletionManager.cancel"] --> nsystems_goal_models_py
  i_nGoalCompletionManager_expiresystems_goal_manager_completion_["GoalCompletionManager.expire"] --> nsystems_goal_models_py
  i_nGoalCompletionManager_abortsystems_goal_manager_completion_m["GoalCompletionManager.abort"] --> nsystems_goal_models_py
  i_nGoalLifecycleManager_create_candidatesystems_goal_manager_li["GoalLifecycleManager.create_candidate"] --> nsystems_goal_models_py
  i_nGoalLifecycleManager_create_candidatesystems_goal_manager_li["GoalLifecycleManager.create_candidate"] --> nsystems_goal_models_py
  i_nGoalLifecycleManager_create_candidatesystems_goal_manager_li["GoalLifecycleManager.create_candidate"] --> nsystems_goal_models_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalPriority.recompute_fused` L105 -> `PriorityFuser.fuse_scores` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Core representation of an agent's objective, including creator, session, and version context.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 46 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalPriority.recompute_fused` L56, `Goal.with_priority` L164.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/persistence/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Goal Persistence — Package Init*

- Path: `systems/goal/persistence/__init__.py:1-6` (verified length 6 lines, 147 bytes).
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

- [INFERRED] Stated intent: *Goal Persistence — Package Init*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/persistence/goal_store.py`

### Q1. WHAT IS IT?

Module docstring: *Goal Persistence Store — SQLite-backed durable goal storage.  WHY SQLITE (not JSON):   1. ACID Transactions  — crash mid-write = no corruption, auto rollback   2. Concurrent Access  — thread-safe read*

- Path: `systems/goal/persistence/goal_store.py:1-453` (verified length 453 lines, 19146 bytes).
- Classes: `GoalPersistenceStore` L53-453 (bases: object, 17 methods).
- Owned state: instance attributes `GoalPersistenceStore._db_path` L112, `GoalPersistenceStore._conn` L114, `GoalPersistenceStore._lock` L115, `GoalPersistenceStore._initialized` L116; SQLite handles ['def __init__(self, db_path: str = "data/goals.db") -> None:', 'self._conn = sqlite3.connect(']
- Concurrency evidence: none detected
- In-edges: 23, out-edges: 34.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/persistence/goal_store.py` x14 (e.g. `GoalPersistenceStore._count_all`); `systems/goal/system.py` x9 (e.g. `GoalPersistenceStore.__init__`).

Outgoing callees/channels: `CALL GoalPersistenceStore._ensure_init` x11; `DB_READ sqlite3.Cursor.execute` x10; `DB_WRITE sqlite3.Cursor.execute` x6; `DB_COMMIT sqlite3.Connection.commit` x3; `DB_CONNECT sqlite3.connect` x1; `CALL GoalPersistenceStore._count_all` x1; `CALL GoalPersistenceStore._goal_to_metadata` x1; `CALL GoalPersistenceStore.initialize` x1.

Evidence lines: `systems/goal/persistence/goal_store.py:133 -> external:sqlite3.connect`, `systems/goal/persistence/goal_store.py:140 -> external:sqlite3.Cursor.execute`, `systems/goal/persistence/goal_store.py:141 -> external:sqlite3.Cursor.execute`, `systems/goal/persistence/goal_store.py:142 -> external:sqlite3.Cursor.execute`, `systems/goal/persistence/goal_store.py:148 -> external:sqlite3.Cursor.execute`, `systems/goal/persistence/goal_store.py:152 -> external:sqlite3.Connection.commit`, `systems/goal/persistence/goal_store.py:157 -> systems/goal/persistence/goal_store.py:GoalPersistenceStore._count_all`, `systems/goal/persistence/goal_store.py:164 -> external:sqlite3.Cursor.execute`.

```mermaid
flowchart LR
  nGoalPersistenceStore["GoalPersistenceStore (L53-453)"]
  nGoalPersistenceStore_initialize -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nGoalPersistenceStore_initialize -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_initialize -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nGoalPersistenceStore_initialize -->|"_count_all"| t_nGoalPersistenceStoreGoalPersistenceStore__count_all["GoalPersistenceStore._count_all @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_shutdown -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_upsert -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_upsert -->|"_goal_to_metadata"| t_nGoalPersistenceStoreGoalPersistenceStore__goal_to_metadata["GoalPersistenceStore._goal_to_metadata @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_upsert -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_update_status -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_update_status -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_update_progress -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_update_progress -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_update_progress -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nGoalPersistenceStore_delete -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_delete -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_delete -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nGoalPersistenceStore_load_active_goals -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_get_by_id -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_get_by_id -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_get_by_status -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_get_by_status -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_get_children -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_get_children -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_get_status_log -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_get_status_log -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore_archive_old_terminals -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_get_stats -->|"_ensure_init"| t_nGoalPersistenceStoreGoalPersistenceStore__ensure_init["GoalPersistenceStore._ensure_init @systems/goal/persistence/goal_store.py"]
  nGoalPersistenceStore_get_stats -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore__count_all -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nGoalPersistenceStore__ensure_init -->|"initialize"| t_nGoalPersistenceStoreGoalPersistenceStore_initialize["GoalPersistenceStore.initialize @systems/goal/persistence/goal_store.py"]
  i_nGoalPersistenceStore_initializesystems_goal_persistence_goal["GoalPersistenceStore.initialize"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_upsertsystems_goal_persistence_goal_sto["GoalPersistenceStore.upsert"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_upsertsystems_goal_persistence_goal_sto["GoalPersistenceStore.upsert"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_update_statussystems_goal_persistence_g["GoalPersistenceStore.update_status"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_update_progresssystems_goal_persistence["GoalPersistenceStore.update_progress"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_deletesystems_goal_persistence_goal_sto["GoalPersistenceStore.delete"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_load_active_goalssystems_goal_persisten["GoalPersistenceStore.load_active_goals"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_get_by_idsystems_goal_persistence_goal_["GoalPersistenceStore.get_by_id"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_get_by_statussystems_goal_persistence_g["GoalPersistenceStore.get_by_status"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_get_childrensystems_goal_persistence_go["GoalPersistenceStore.get_children"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_get_status_logsystems_goal_persistence_["GoalPersistenceStore.get_status_log"] --> nsystems_goal_persistence_goal_store_py
  i_nGoalPersistenceStore_archive_old_terminalssystems_goal_persi["GoalPersistenceStore.archive_old_terminals"] --> nsystems_goal_persistence_goal_store_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalPersistenceStore.initialize` L133 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `GoalPersistenceStore.initialize` L140 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `GoalPersistenceStore.initialize` L141 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `GoalPersistenceStore.initialize` L142 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `GoalPersistenceStore.initialize` L148 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `GoalPersistenceStore.initialize` L152 -> `sqlite3.Connection.commit` [DB_COMMIT/LIVE_WIRED]
1. `GoalPersistenceStore.initialize` L157 -> `GoalPersistenceStore._count_all` [CALL/LIVE_WIRED]
1. `GoalPersistenceStore.shutdown` L164 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `GoalPersistenceStore.upsert` L184 -> `GoalPersistenceStore._ensure_init` [CALL/LIVE_WIRED]
1. `GoalPersistenceStore.upsert` L186 -> `GoalPersistenceStore._goal_to_metadata` [CALL/LIVE_WIRED]
1. `GoalPersistenceStore.upsert` L194 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `GoalPersistenceStore.update_status` L248 -> `GoalPersistenceStore._ensure_init` [CALL/LIVE_WIRED]
1. `GoalPersistenceStore.update_status` L254 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `GoalPersistenceStore.update_status` L258 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 227, 272, 388)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Goal Persistence Store — SQLite-backed durable goal storage.  WHY SQLITE (not JSON):   1*.
- [INFERRED] Class-level contract: *SQLite-backed durable store for Goal objects.  Thread Safety:   - check_same_thread=False + RLock pattern   - All writes go through _execute_write() with exclusive lock   - All reads go through _execu*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 34 verified out-edge(s) and 23 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/goal/persistence/goal_store.py:227, 272, 388 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 227,272,388); SQLITE_HANDLE(x2 @ 111,133).
- Dead callables in this file: `GoalPersistenceStore.update_progress` L277, `GoalPersistenceStore.delete` L287, `GoalPersistenceStore.get_by_id` L323, `GoalPersistenceStore.get_by_status` L332, `GoalPersistenceStore.get_children` L342, `GoalPersistenceStore.get_status_log` L352, `GoalPersistenceStore.archive_old_terminals` L362, `GoalPersistenceStore.get_stats` L400.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 8 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/planner/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/planner/__init__.py:1-11` (verified length 11 lines, 374 bytes).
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
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/planner/cbr_engine.py`

### Q1. WHAT IS IT?

Module docstring: *cbr_engine.py — Case-Based Reasoning (CBR) Experience Subsystem for Ultron  Responsibilities:   1. Durable Case Storage (SQLite DB: systems/goal/data/cbr_cases.db)   2. Hybrid Vector & Structural Case*

- Path: `systems/goal/planner/cbr_engine.py:1-233` (verified length 233 lines, 9924 bytes).
- Classes: `CBRCase` L21-33 (bases: object, 0 methods); `CBREngine` L36-233 (bases: object, 8 methods).
- Owned state: instance attributes `CBREngine._db_path` L49, `CBREngine._conn` L50, `CBREngine._fast_model` L51, `CBREngine._faults` L52; SQLite handles ['db_path = os.path.join(data_dir, "cbr_cases.db")', 'return sqlite3.connect(self._db_path)', 'self._conn = sqlite3.connect(":memory:", check_same_thread=False)']
- Concurrency evidence: none detected
- In-edges: 18, out-edges: 20.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/planner/cbr_engine.py` x9 (e.g. `CBREngine._initialize_db`); `systems/executive/executive.py` x4 (e.g. `CBREngine.__init__`); `systems/goal/planner/htn_planner.py` x3 (e.g. `CBREngine.__init__`); `systems/goal/system.py` x2 (e.g. `CBREngine.__init__`).

Outgoing callees/channels: `CALL CBREngine._get_connection` x3; `DB_WRITE sqlite3.Cursor.execute` x3; `CALL CBREngine._record_fault` x3; `DB_CONNECT sqlite3.connect` x2; `DB_READ sqlite3.Cursor.execute` x2; `DB_COMMIT sqlite3.Connection.commit` x2; `CALL CBREngine._get_fast_model` x2; `CALL CBREngine._initialize_db` x1; `CALL FastSemanticModel.__init__` x1; `CALL FastSemanticModel` x1.

Evidence lines: `systems/goal/planner/cbr_engine.py:53 -> systems/goal/planner/cbr_engine.py:CBREngine._initialize_db`, `systems/goal/planner/cbr_engine.py:68 -> systems/language/pipeline/fast_semantic_model.py:FastSemanticModel.__init__`, `systems/goal/planner/cbr_engine.py:68 -> systems/language/pipeline/fast_semantic_model.py:FastSemanticModel`, `systems/goal/planner/cbr_engine.py:76 -> external:sqlite3.connect`, `systems/goal/planner/cbr_engine.py:78 -> external:sqlite3.connect`, `systems/goal/planner/cbr_engine.py:82 -> systems/goal/planner/cbr_engine.py:CBREngine._get_connection`, `systems/goal/planner/cbr_engine.py:83 -> external:sqlite3.Cursor.execute`, `systems/goal/planner/cbr_engine.py:101 -> external:sqlite3.Cursor.execute`.

```mermaid
flowchart LR
  nCBRCase["CBRCase (L21-33)"]
  nCBREngine["CBREngine (L36-233)"]
  nCBREngine___init__ -->|"_initialize_db"| t_nCBREngineCBREngine__initialize_db["CBREngine._initialize_db @systems/goal/planner/cbr_engine.py"]
  nCBREngine__get_fast_model -.->|"__init__"| t_nFastSemanticModelFastSemanticModel___init__["FastSemanticModel.__init__ @systems/language/pipeline/fast_semantic_model.py"]
  nCBREngine__get_fast_model -.->|"FastSemanticModel"| t_nFastSemanticModelFastSemanticModel["FastSemanticModel @systems/language/pipeline/fast_semantic_model.py"]
  nCBREngine__get_connection -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nCBREngine__initialize_db -.->|"_get_connection"| t_nCBREngineCBREngine__get_connection["CBREngine._get_connection @systems/goal/planner/cbr_engine.py"]
  nCBREngine__initialize_db -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nCBREngine__initialize_db -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nCBREngine__initialize_db -.->|"_record_fault"| t_nCBREngineCBREngine__record_fault["CBREngine._record_fault @systems/goal/planner/cbr_engine.py"]
  nCBREngine_retrieve_similar_cases -->|"_get_fast_model"| t_nCBREngineCBREngine__get_fast_model["CBREngine._get_fast_model @systems/goal/planner/cbr_engine.py"]
  nCBREngine_retrieve_similar_cases -.->|"_get_connection"| t_nCBREngineCBREngine__get_connection["CBREngine._get_connection @systems/goal/planner/cbr_engine.py"]
  nCBREngine_retrieve_similar_cases -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nCBREngine_retrieve_similar_cases -.->|"_record_fault"| t_nCBREngineCBREngine__record_fault["CBREngine._record_fault @systems/goal/planner/cbr_engine.py"]
  nCBREngine_promote_case -.->|"_get_fast_model"| t_nCBREngineCBREngine__get_fast_model["CBREngine._get_fast_model @systems/goal/planner/cbr_engine.py"]
  nCBREngine_promote_case -.->|"_get_connection"| t_nCBREngineCBREngine__get_connection["CBREngine._get_connection @systems/goal/planner/cbr_engine.py"]
  nCBREngine_promote_case -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nCBREngine_promote_case -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nCBREngine_promote_case -.->|"_record_fault"| t_nCBREngineCBREngine__record_fault["CBREngine._record_fault @systems/goal/planner/cbr_engine.py"]
  i_nExecutive__resolve_cbr_enginesystems_executive_executive_py_["Executive._resolve_cbr_engine"] --> nsystems_goal_planner_cbr_engine_py
  i_nExecutive__resolve_cbr_enginesystems_executive_executive_py_["Executive._resolve_cbr_engine"] --> nsystems_goal_planner_cbr_engine_py
  i_nExecutive_process_post_actionsystems_executive_executive_py_["Executive.process_post_action"] --> nsystems_goal_planner_cbr_engine_py
  i_nExecutive__record_task_step_and_promote_cbrsystems_executive["Executive._record_task_step_and_promote_cbr"] --> nsystems_goal_planner_cbr_engine_py
  i_nCBREngine___init__systems_goal_planner_cbr_engine_py_53____s["CBREngine.__init__"] --> nsystems_goal_planner_cbr_engine_py
  i_nCBREngine__initialize_dbsystems_goal_planner_cbr_engine_py_8["CBREngine._initialize_db"] --> nsystems_goal_planner_cbr_engine_py
  i_nCBREngine__initialize_dbsystems_goal_planner_cbr_engine_py_1["CBREngine._initialize_db"] --> nsystems_goal_planner_cbr_engine_py
  i_nCBREngine_retrieve_similar_casessystems_goal_planner_cbr_eng["CBREngine.retrieve_similar_cases"] --> nsystems_goal_planner_cbr_engine_py
  i_nCBREngine_retrieve_similar_casessystems_goal_planner_cbr_eng["CBREngine.retrieve_similar_cases"] --> nsystems_goal_planner_cbr_engine_py
  i_nCBREngine_retrieve_similar_casessystems_goal_planner_cbr_eng["CBREngine.retrieve_similar_cases"] --> nsystems_goal_planner_cbr_engine_py
  i_nCBREngine_promote_casesystems_goal_planner_cbr_engine_py_199["CBREngine.promote_case"] --> nsystems_goal_planner_cbr_engine_py
  i_nCBREngine_promote_casesystems_goal_planner_cbr_engine_py_204["CBREngine.promote_case"] --> nsystems_goal_planner_cbr_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CBREngine.__init__` L53 -> `CBREngine._initialize_db` [CALL/LIVE_WIRED]
1. `CBREngine._get_fast_model` L68 -> `FastSemanticModel.__init__` [CALL/CONDITIONAL]
1. `CBREngine._get_fast_model` L68 -> `FastSemanticModel` [CALL/CONDITIONAL]
1. `CBREngine._get_connection` L76 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `CBREngine._get_connection` L78 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `CBREngine._initialize_db` L82 -> `CBREngine._get_connection` [CALL/CONDITIONAL]
1. `CBREngine._initialize_db` L83 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `CBREngine._initialize_db` L101 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `CBREngine._initialize_db` L104 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `CBREngine._initialize_db` L105 -> `sqlite3.Connection.commit` [DB_COMMIT/CONDITIONAL]
1. `CBREngine._initialize_db` L111 -> `CBREngine._record_fault` [CALL/CONDITIONAL]
1. `CBREngine.retrieve_similar_cases` L125 -> `CBREngine._get_fast_model` [CALL/LIVE_WIRED]
1. `CBREngine.retrieve_similar_cases` L128 -> `CBREngine._get_connection` [CALL/CONDITIONAL]
1. `CBREngine.retrieve_similar_cases` L130 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 69, 108, 176, 229)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *cbr_engine.py — Case-Based Reasoning (CBR) Experience Subsystem for Ultron  Responsibilities:   1*.
- [INFERRED] Class-level contract: *Case-Based Reasoning (CBR) Subsystem. Retrieves structurally and vector-similar historical execution cases, adapts them to current context, and promotes successful executions into reusable blueprints.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 20 verified out-edge(s) and 18 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at systems/goal/planner/cbr_engine.py:69, 108, 176, 229 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/goal/planner/cbr_engine.py:229 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 69,108,176,229); SQLITE_HANDLE(x3 @ 48,76,78); SWALLOWED_RETURN_DEFAULT(x1 @ 229).
- Dead callables in this file: `CBREngine.retrieve_similar_cases` L113, `CBREngine.adapt_case` L184, `CBREngine.promote_case` L196.
- 11 conditional wire(s) fire only under feature/config guards: FastSemanticModel.__init__, FastSemanticModel, CBREngine._get_connection, sqlite3.Connection.commit, CBREngine._record_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/planner/constraint_builder.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/planner/constraint_builder.py:1-29` (verified length 29 lines, 1053 bytes).
- Classes: `GoalConstraintBuilder` L6-29 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL GoalConstraint` x1.

Evidence lines: `systems/goal/planner/constraint_builder.py:23 -> systems/goal/models.py:GoalConstraint`.

```mermaid
flowchart LR
  nGoalConstraintBuilder["GoalConstraintBuilder (L6-29)"]
  nGoalConstraintBuilder_build_constraints -->|"GoalConstraint"| t_nGoalConstraintGoalConstraint["GoalConstraint @systems/goal/models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalConstraintBuilder.build_constraints` L23 -> `GoalConstraint` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Compiles deadline targets, execution timers, and device lists into constraints.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalConstraintBuilder.build_constraints` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/planner/decomposition.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/planner/decomposition.py:1-180` (verified length 180 lines, 9124 bytes).
- Classes: `GoalDecomposer` L7-180 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/planner/planner.py` x3 (e.g. `GoalDecomposer.get_planner`); `systems/goal/planner/decomposition.py` x2 (e.g. `GoalDecomposer.deduce_intent_name`); `systems/goal/system.py` x1 (e.g. `GoalDecomposer.decompose`).

Outgoing callees/channels: `CALL HTNPlanner.__init__` x1; `CALL HTNPlanner` x1; `CALL GoalDecomposer.deduce_intent_name` x1; `CALL GoalDecomposer.get_planner` x1; `CALL GoalConstraint` x1; `CALL Goal` x1; `CALL GoalCandidate` x1.

Evidence lines: `systems/goal/planner/decomposition.py:17 -> systems/goal/planner/htn_planner.py:HTNPlanner.__init__`, `systems/goal/planner/decomposition.py:17 -> systems/goal/planner/htn_planner.py:HTNPlanner`, `systems/goal/planner/decomposition.py:61 -> systems/goal/planner/decomposition.py:GoalDecomposer.deduce_intent_name`, `systems/goal/planner/decomposition.py:63 -> systems/goal/planner/decomposition.py:GoalDecomposer.get_planner`, `systems/goal/planner/decomposition.py:149 -> systems/goal/models.py:GoalConstraint`, `systems/goal/planner/decomposition.py:154 -> systems/goal/models.py:Goal`, `systems/goal/planner/decomposition.py:178 -> systems/goal/models.py:GoalCandidate`.

```mermaid
flowchart LR
  nGoalDecomposer["GoalDecomposer (L7-180)"]
  nGoalDecomposer_get_planner -->|"__init__"| t_nHTNPlannerHTNPlanner___init__["HTNPlanner.__init__ @systems/goal/planner/htn_planner.py"]
  nGoalDecomposer_get_planner -->|"HTNPlanner"| t_nHTNPlannerHTNPlanner["HTNPlanner @systems/goal/planner/htn_planner.py"]
  nGoalDecomposer_decompose -->|"deduce_intent_name"| t_nGoalDecomposerGoalDecomposer_deduce_intent_name["GoalDecomposer.deduce_intent_name @systems/goal/planner/decomposition.py"]
  nGoalDecomposer_decompose -->|"get_planner"| t_nGoalDecomposerGoalDecomposer_get_planner["GoalDecomposer.get_planner @systems/goal/planner/decomposition.py"]
  nGoalDecomposer_decompose -->|"GoalConstraint"| t_nGoalConstraintGoalConstraint["GoalConstraint @systems/goal/models.py"]
  nGoalDecomposer_decompose -->|"Goal"| t_nGoalGoal["Goal @systems/goal/models.py"]
  nGoalDecomposer_decompose -->|"GoalCandidate"| t_nGoalCandidateGoalCandidate["GoalCandidate @systems/goal/models.py"]
  i_nGoalDecomposer_decomposesystems_goal_planner_decomposition_p["GoalDecomposer.decompose"] --> nsystems_goal_planner_decomposition_py
  i_nGoalDecomposer_decomposesystems_goal_planner_decomposition_p["GoalDecomposer.decompose"] --> nsystems_goal_planner_decomposition_py
  i_nGoalPlanner___init__systems_goal_planner_planner_py_15____sy["GoalPlanner.__init__"] --> nsystems_goal_planner_decomposition_py
  i_nGoalPlanner_propose_subgoalssystems_goal_planner_planner_py_["GoalPlanner.propose_subgoals"] --> nsystems_goal_planner_decomposition_py
  i_nGoalPlanner_propose_subgoalssystems_goal_planner_planner_py_["GoalPlanner.propose_subgoals"] --> nsystems_goal_planner_decomposition_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_335____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_planner_decomposition_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalDecomposer.get_planner` L17 -> `HTNPlanner.__init__` [CALL/LIVE_WIRED]
1. `GoalDecomposer.get_planner` L17 -> `HTNPlanner` [CALL/LIVE_WIRED]
1. `GoalDecomposer.decompose` L61 -> `GoalDecomposer.deduce_intent_name` [CALL/LIVE_WIRED]
1. `GoalDecomposer.decompose` L63 -> `GoalDecomposer.get_planner` [CALL/LIVE_WIRED]
1. `GoalDecomposer.decompose` L149 -> `GoalConstraint` [CALL/LIVE_WIRED]
1. `GoalDecomposer.decompose` L154 -> `Goal` [CALL/LIVE_WIRED]
1. `GoalDecomposer.decompose` L178 -> `GoalCandidate` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 40, 129, 137)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Decomposes parent objectives into sub-milestones using Hierarchical Task Network (HTN) expansion, CBR case blueprints, and precondition dependency chaining.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 7 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x3** at systems/goal/planner/decomposition.py:40, 129, 137 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/goal/planner/decomposition.py:40 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x3 @ 40,129,137); BROAD_EXCEPT(x1 @ 40).
- Dead callables in this file: `GoalDecomposer.register_intent_rule` L25.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/planner/htn_planner.py`

### Q1. WHAT IS IT?

Module docstring: *htn_planner.py — Hierarchical Task Network (HTN) & Meta-Planner for Ultron  Responsibilities:   1. HTN Method Tree Expansion & Precondition Verification   2. Integration with CBREngine for Structural *

- Path: `systems/goal/planner/htn_planner.py:1-282` (verified length 282 lines, 12857 bytes).
- Classes: `HTNMethod` L20-25 (bases: object, 0 methods); `CandidatePlan` L29-38 (bases: object, 0 methods); `HTNPlanner` L41-282 (bases: object, 9 methods).
- Owned state: instance attributes `HTNPlanner.cbr_engine` L85, `HTNPlanner._custom_methods` L86; SQLite handles ['db_path = os.path.normpath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "Runtime", "core", "evolution_store.db"))', 'with sqlite3.connect(db_path) as conn:']
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 12.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/planner/htn_planner.py` x7 (e.g. `HTNPlanner._ensure_hydrated`); `systems/goal/planner/decomposition.py` x2 (e.g. `HTNPlanner.__init__`).

Outgoing callees/channels: `CALL HTNPlanner._ensure_hydrated` x2; `CALL HTNPlanner.learn_method_from_case` x2; `DB_CONNECT sqlite3.connect` x1; `DB_READ sqlite3.Cursor.execute` x1; `CALL CBREngine.__init__` x1; `CALL CBREngine` x1; `CALL HTNPlanner.add_custom_method` x1; `CALL CBRCase` x1; `CALL HTNPlanner.get_method` x1; `CALL HTNPlanner._synthesize_open_world_plan` x1.

Evidence lines: `systems/goal/planner/htn_planner.py:58 -> external:sqlite3.connect`, `systems/goal/planner/htn_planner.py:59 -> external:sqlite3.Cursor.execute`, `systems/goal/planner/htn_planner.py:80 -> systems/goal/planner/htn_planner.py:HTNPlanner._ensure_hydrated`, `systems/goal/planner/htn_planner.py:84 -> systems/goal/planner/htn_planner.py:HTNPlanner._ensure_hydrated`, `systems/goal/planner/htn_planner.py:85 -> systems/goal/planner/cbr_engine.py:CBREngine.__init__`, `systems/goal/planner/htn_planner.py:85 -> systems/goal/planner/cbr_engine.py:CBREngine`, `systems/goal/planner/htn_planner.py:103 -> systems/goal/planner/htn_planner.py:HTNPlanner.add_custom_method`, `systems/goal/planner/htn_planner.py:122 -> systems/goal/planner/cbr_engine.py:CBRCase`.

```mermaid
flowchart LR
  nHTNMethod["HTNMethod (L20-25)"]
  nCandidatePlan["CandidatePlan (L29-38)"]
  nHTNPlanner["HTNPlanner (L41-282)"]
  nHTNPlanner__ensure_hydrated -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nHTNPlanner__ensure_hydrated -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nHTNPlanner_register_method -->|"_ensure_hydrated"| t_nHTNPlannerHTNPlanner__ensure_hydrated["HTNPlanner._ensure_hydrated @systems/goal/planner/htn_planner.py"]
  nHTNPlanner___init__ -->|"_ensure_hydrated"| t_nHTNPlannerHTNPlanner__ensure_hydrated["HTNPlanner._ensure_hydrated @systems/goal/planner/htn_planner.py"]
  nHTNPlanner___init__ -->|"__init__"| t_nCBREngineCBREngine___init__["CBREngine.__init__ @systems/goal/planner/cbr_engine.py"]
  nHTNPlanner___init__ -->|"CBREngine"| t_nCBREngineCBREngine["CBREngine @systems/goal/planner/cbr_engine.py"]
  nHTNPlanner_learn_method_from_case -->|"add_custom_method"| t_nHTNPlannerHTNPlanner_add_custom_method["HTNPlanner.add_custom_method @systems/goal/planner/htn_planner.py"]
  nHTNPlanner_record_execution_trace -->|"CBRCase"| t_nCBRCaseCBRCase["CBRCase @systems/goal/planner/cbr_engine.py"]
  nHTNPlanner_record_execution_trace -->|"learn_method_from_case"| t_nHTNPlannerHTNPlanner_learn_method_from_case["HTNPlanner.learn_method_from_case @systems/goal/planner/htn_planner.py"]
  nHTNPlanner_get_method -.->|"learn_method_from_case"| t_nHTNPlannerHTNPlanner_learn_method_from_case["HTNPlanner.learn_method_from_case @systems/goal/planner/htn_planner.py"]
  nHTNPlanner_generate_candidate_plans -->|"get_method"| t_nHTNPlannerHTNPlanner_get_method["HTNPlanner.get_method @systems/goal/planner/htn_planner.py"]
  nHTNPlanner_generate_candidate_plans -->|"_synthesize_open_world_plan"| t_nHTNPlannerHTNPlanner__synthesize_open_world_plan["HTNPlanner._synthesize_open_world_plan @systems/goal/planner/htn_planner.py"]
  i_nGoalDecomposer_get_plannersystems_goal_planner_decomposition["GoalDecomposer.get_planner"] --> nsystems_goal_planner_htn_planner_py
  i_nGoalDecomposer_get_plannersystems_goal_planner_decomposition["GoalDecomposer.get_planner"] --> nsystems_goal_planner_htn_planner_py
  i_nHTNPlanner_register_methodsystems_goal_planner_htn_planner_p["HTNPlanner.register_method"] --> nsystems_goal_planner_htn_planner_py
  i_nHTNPlanner___init__systems_goal_planner_htn_planner_py_84___["HTNPlanner.__init__"] --> nsystems_goal_planner_htn_planner_py
  i_nHTNPlanner_learn_method_from_casesystems_goal_planner_htn_pl["HTNPlanner.learn_method_from_case"] --> nsystems_goal_planner_htn_planner_py
  i_nHTNPlanner_record_execution_tracesystems_goal_planner_htn_pl["HTNPlanner.record_execution_trace"] --> nsystems_goal_planner_htn_planner_py
  i_nHTNPlanner_get_methodsystems_goal_planner_htn_planner_py_151["HTNPlanner.get_method"] --> nsystems_goal_planner_htn_planner_py
  i_nHTNPlanner_generate_candidate_planssystems_goal_planner_htn_["HTNPlanner.generate_candidate_plans"] --> nsystems_goal_planner_htn_planner_py
  i_nHTNPlanner_generate_candidate_planssystems_goal_planner_htn_["HTNPlanner.generate_candidate_plans"] --> nsystems_goal_planner_htn_planner_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `HTNPlanner._ensure_hydrated` L58 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `HTNPlanner._ensure_hydrated` L59 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `HTNPlanner.register_method` L80 -> `HTNPlanner._ensure_hydrated` [CALL/LIVE_WIRED]
1. `HTNPlanner.__init__` L84 -> `HTNPlanner._ensure_hydrated` [CALL/LIVE_WIRED]
1. `HTNPlanner.__init__` L85 -> `CBREngine.__init__` [CALL/LIVE_WIRED]
1. `HTNPlanner.__init__` L85 -> `CBREngine` [CALL/LIVE_WIRED]
1. `HTNPlanner.learn_method_from_case` L103 -> `HTNPlanner.add_custom_method` [CALL/LIVE_WIRED]
1. `HTNPlanner.record_execution_trace` L122 -> `CBRCase` [CALL/LIVE_WIRED]
1. `HTNPlanner.record_execution_trace` L136 -> `HTNPlanner.learn_method_from_case` [CALL/LIVE_WIRED]
1. `HTNPlanner.get_method` L151 -> `HTNPlanner.learn_method_from_case` [CALL/CONDITIONAL]
1. `HTNPlanner.generate_candidate_plans` L170 -> `HTNPlanner.get_method` [CALL/LIVE_WIRED]
1. `HTNPlanner.generate_candidate_plans` L204 -> `HTNPlanner._synthesize_open_world_plan` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 74)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *htn_planner.py — Hierarchical Task Network (HTN) & Meta-Planner for Ultron  Responsibilities:   1*.
- [INFERRED] Class-level contract: *Hierarchical Task Network (HTN) & Meta-Planner. Decomposes high-level intent goals into verified atomic primitive chains. Hydrates foundational HTN methods from persistent evolution_store.db / ltm_mem*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 12 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/goal/planner/htn_planner.py:74 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/goal/planner/htn_planner.py:74 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SQLITE_HANDLE(x2 @ 56,58); SILENT_EXCEPT_PASS(x1 @ 74); BROAD_EXCEPT(x1 @ 74).
- Dead callables in this file: `HTNPlanner.register_method` L78, `HTNPlanner.record_execution_trace` L106, `HTNPlanner.generate_candidate_plans` L155.
- 1 conditional wire(s) fire only under feature/config guards: HTNPlanner.learn_method_from_case.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/planner/planner.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/planner/planner.py:1-25` (verified length 25 lines, 1281 bytes).
- Classes: `GoalPlanner` L7-25 (bases: object, 3 methods).
- Owned state: instance attributes `GoalPlanner.cbr_engine` L13
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x2 (e.g. `GoalPlanner.__init__`).

Outgoing callees/channels: `CALL GoalDecomposer.get_planner` x2; `CALL GoalDecomposer.decompose` x1; `CALL GoalTemplateExpander.expand_template` x1.

Evidence lines: `systems/goal/planner/planner.py:15 -> systems/goal/planner/decomposition.py:GoalDecomposer.get_planner`, `systems/goal/planner/planner.py:20 -> systems/goal/planner/decomposition.py:GoalDecomposer.get_planner`, `systems/goal/planner/planner.py:21 -> systems/goal/planner/decomposition.py:GoalDecomposer.decompose`, `systems/goal/planner/planner.py:25 -> systems/goal/planner/template_expander.py:GoalTemplateExpander.expand_template`.

```mermaid
flowchart LR
  nGoalPlanner["GoalPlanner (L7-25)"]
  nGoalPlanner___init__ -->|"get_planner"| t_nGoalDecomposerGoalDecomposer_get_planner["GoalDecomposer.get_planner @systems/goal/planner/decomposition.py"]
  nGoalPlanner_propose_subgoals -->|"get_planner"| t_nGoalDecomposerGoalDecomposer_get_planner["GoalDecomposer.get_planner @systems/goal/planner/decomposition.py"]
  nGoalPlanner_propose_subgoals -->|"decompose"| t_nGoalDecomposerGoalDecomposer_decompose["GoalDecomposer.decompose @systems/goal/planner/decomposition.py"]
  nGoalPlanner_create_from_template -->|"expand_template"| t_nGoalTemplateExpanderGoalTemplateExpander_expand_template["GoalTemplateExpander.expand_template @systems/goal/planner/template_expander.py"]
  i_nGoalSystem___init__systems_goal_system_py_82____systems_goal["GoalSystem.__init__"] --> nsystems_goal_planner_planner_py
  i_nGoalSystem___init__systems_goal_system_py_82____systems_goal["GoalSystem.__init__"] --> nsystems_goal_planner_planner_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalPlanner.__init__` L15 -> `GoalDecomposer.get_planner` [CALL/LIVE_WIRED]
1. `GoalPlanner.propose_subgoals` L20 -> `GoalDecomposer.get_planner` [CALL/LIVE_WIRED]
1. `GoalPlanner.propose_subgoals` L21 -> `GoalDecomposer.decompose` [CALL/LIVE_WIRED]
1. `GoalPlanner.create_from_template` L25 -> `GoalTemplateExpander.expand_template` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinates objective proposal and template expansion. Enforces the split: Planner proposes, Executive approves, Decision Engine selects.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalPlanner.propose_subgoals` L17, `GoalPlanner.create_from_template` L23.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/planner/primitive_registry.py`

### Q1. WHAT IS IT?

Module docstring: *primitive_registry.py — Atomic Executable Primitives Registry for Ultron  Defines 14 atomic primitives with typed precondition, postcondition, effect, and risk schemas:   ACQUIRE, LOCATE, READ, WRITE,*

- Path: `systems/goal/planner/primitive_registry.py:1-214` (verified length 214 lines, 8951 bytes).
- Classes: `AtomicPrimitive` L14-25 (bases: object, 0 methods); `PrimitiveRegistry` L28-214 (bases: object, 2 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/planner/primitive_registry.py` x1 (e.g. `PrimitiveRegistry.get_primitive`).

Outgoing callees/channels: `CALL PrimitiveRegistry.get_primitive` x1.

Evidence lines: `systems/goal/planner/primitive_registry.py:211 -> systems/goal/planner/primitive_registry.py:PrimitiveRegistry.get_primitive`.

```mermaid
flowchart LR
  nAtomicPrimitive["AtomicPrimitive (L14-25)"]
  nPrimitiveRegistry["PrimitiveRegistry (L28-214)"]
  nPrimitiveRegistry_validate_preconditions -->|"get_primitive"| t_nPrimitiveRegistryPrimitiveRegistry_get_primitive["PrimitiveRegistry.get_primitive @systems/goal/planner/primitive_registry.py"]
  i_nPrimitiveRegistry_validate_preconditionssystems_goal_planner["PrimitiveRegistry.validate_preconditions"] --> nsystems_goal_planner_primitive_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PrimitiveRegistry.validate_preconditions` L211 -> `PrimitiveRegistry.get_primitive` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *primitive_registry.py — Atomic Executable Primitives Registry for Ultron  Defines 14 atomic primitives with typed precondition, postcondition, effect, and risk schemas:   ACQUIRE, LOCATE, READ, WRITE,*.
- [INFERRED] Class-level contract: *Registry of canonical Atomic Executable Primitives. Enforces contract validation before execution by Executive/Decision Engine.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PrimitiveRegistry.validate_preconditions` L210.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/planner/template_expander.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/planner/template_expander.py:1-72` (verified length 72 lines, 2539 bytes).
- Classes: `GoalTemplateExpander` L5-71 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/planner/planner.py` x1 (e.g. `GoalTemplateExpander.expand_template`).

Outgoing callees/channels: `CALL Goal` x2; `CALL GoalPriority` x2.

Evidence lines: `systems/goal/planner/template_expander.py:50 -> systems/goal/models.py:Goal`, `systems/goal/planner/template_expander.py:55 -> systems/goal/models.py:GoalPriority`, `systems/goal/planner/template_expander.py:65 -> systems/goal/models.py:Goal`, `systems/goal/planner/template_expander.py:70 -> systems/goal/models.py:GoalPriority`.

```mermaid
flowchart LR
  nGoalTemplateExpander["GoalTemplateExpander (L5-71)"]
  nGoalTemplateExpander_expand_template -->|"Goal"| t_nGoalGoal["Goal @systems/goal/models.py"]
  nGoalTemplateExpander_expand_template -->|"GoalPriority"| t_nGoalPriorityGoalPriority["GoalPriority @systems/goal/models.py"]
  i_nGoalPlanner_create_from_templatesystems_goal_planner_planner["GoalPlanner.create_from_template"] --> nsystems_goal_planner_template_expander_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalTemplateExpander.expand_template` L50 -> `Goal` [CALL/LIVE_WIRED]
1. `GoalTemplateExpander.expand_template` L55 -> `GoalPriority` [CALL/LIVE_WIRED]
1. `GoalTemplateExpander.expand_template` L65 -> `Goal` [CALL/LIVE_WIRED]
1. `GoalTemplateExpander.expand_template` L70 -> `GoalPriority` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Expands blueprint template names into fully-formed Goal structures.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalTemplateExpander.register_template` L22.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/prioritizer/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/prioritizer/__init__.py:1-11` (verified length 11 lines, 363 bytes).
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
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/prioritizer/fusion.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/prioritizer/fusion.py:1-21` (verified length 21 lines, 922 bytes).
- Classes: `PriorityFuser` L4-21 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/models.py` x1 (e.g. `PriorityFuser.fuse_scores`); `systems/goal/prioritizer/prioritizer.py` x1 (e.g. `PriorityFuser.fuse_scores`).

```mermaid
flowchart LR
  nPriorityFuser["PriorityFuser (L4-21)"]
  i_nGoalPriority_recompute_fusedsystems_goal_models_py_105____sy["GoalPriority.recompute_fused"] --> nsystems_goal_prioritizer_fusion_py
  i_nGoalPrioritizer_calculate_prioritysystems_goal_prioritizer_p["GoalPrioritizer.calculate_priority"] --> nsystems_goal_prioritizer_fusion_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Fuses multiple priority dimensions and penalty attributes into a normalized scalar score in [0.0, 1.0].*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/prioritizer/prioritizer.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/prioritizer/prioritizer.py:1-34` (verified length 34 lines, 1521 bytes).
- Classes: `GoalPrioritizer` L10-34 (bases: IGoalPrioritizer, 2 methods).
- Owned state: instance attributes `GoalPrioritizer.weights` L16
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x3 (e.g. `GoalPrioritizer.__init__`).

Outgoing callees/channels: `CALL UrgencyImportanceScorer.calculate_urgency` x1; `CALL UrgencyImportanceScorer.calculate_wm_bias` x1; `CALL GoalPriority` x1; `CALL PriorityFuser.fuse_scores` x1.

Evidence lines: `systems/goal/prioritizer/prioritizer.py:20 -> systems/goal/prioritizer/scorer.py:UrgencyImportanceScorer.calculate_urgency`, `systems/goal/prioritizer/prioritizer.py:21 -> systems/goal/prioritizer/scorer.py:UrgencyImportanceScorer.calculate_wm_bias`, `systems/goal/prioritizer/prioritizer.py:23 -> systems/goal/models.py:GoalPriority`, `systems/goal/prioritizer/prioritizer.py:33 -> systems/goal/prioritizer/fusion.py:PriorityFuser.fuse_scores`.

```mermaid
flowchart LR
  nGoalPrioritizer["GoalPrioritizer (L10-34)"]
  nGoalPrioritizer_calculate_priority -->|"calculate_urgency"| t_nUrgencyImportanceScorerUrgencyImportanceScorer_calculate_urg["UrgencyImportanceScorer.calculate_urgency @systems/goal/prioritizer/scorer.py"]
  nGoalPrioritizer_calculate_priority -->|"calculate_wm_bias"| t_nUrgencyImportanceScorerUrgencyImportanceScorer_calculate_wm_["UrgencyImportanceScorer.calculate_wm_bias @systems/goal/prioritizer/scorer.py"]
  nGoalPrioritizer_calculate_priority -->|"GoalPriority"| t_nGoalPriorityGoalPriority["GoalPriority @systems/goal/models.py"]
  nGoalPrioritizer_calculate_priority -->|"fuse_scores"| t_nPriorityFuserPriorityFuser_fuse_scores["PriorityFuser.fuse_scores @systems/goal/prioritizer/fusion.py"]
  i_nGoalSystem___init__systems_goal_system_py_80____systems_goal["GoalSystem.__init__"] --> nsystems_goal_prioritizer_prioritizer_py
  i_nGoalSystem___init__systems_goal_system_py_80____systems_goal["GoalSystem.__init__"] --> nsystems_goal_prioritizer_prioritizer_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_289____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_prioritizer_prioritizer_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalPrioritizer.calculate_priority` L20 -> `UrgencyImportanceScorer.calculate_urgency` [CALL/LIVE_WIRED]
1. `GoalPrioritizer.calculate_priority` L21 -> `UrgencyImportanceScorer.calculate_wm_bias` [CALL/LIVE_WIRED]
1. `GoalPrioritizer.calculate_priority` L23 -> `GoalPriority` [CALL/LIVE_WIRED]
1. `GoalPrioritizer.calculate_priority` L33 -> `PriorityFuser.fuse_scores` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Prioritizer implementation that orchestrates scoring components and computes fused goal priority scores.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/prioritizer/scorer.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/prioritizer/scorer.py:1-44` (verified length 44 lines, 1508 bytes).
- Classes: `UrgencyImportanceScorer` L6-44 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/prioritizer/prioritizer.py` x2 (e.g. `UrgencyImportanceScorer.calculate_urgency`).

```mermaid
flowchart LR
  nUrgencyImportanceScorer["UrgencyImportanceScorer (L6-44)"]
  i_nGoalPrioritizer_calculate_prioritysystems_goal_prioritizer_p["GoalPrioritizer.calculate_priority"] --> nsystems_goal_prioritizer_scorer_py
  i_nGoalPrioritizer_calculate_prioritysystems_goal_prioritizer_p["GoalPrioritizer.calculate_priority"] --> nsystems_goal_prioritizer_scorer_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Evaluates urgency and Working Memory bias scores. Urgency dynamically scales based on temporal deadlines and duration caps.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/registry/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/registry/__init__.py:1-11` (verified length 11 lines, 352 bytes).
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
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/registry/indexes.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/registry/indexes.py:1-51` (verified length 51 lines, 1916 bytes).
- Classes: `RegistryIndexes` L5-51 (bases: object, 3 methods).
- Owned state: instance attributes `RegistryIndexes.by_id` L11, `RegistryIndexes.by_session` L12, `RegistryIndexes.by_creator` L13, `RegistryIndexes.active_goals` L14
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/registry/registry.py` x6 (e.g. `RegistryIndexes.__init__`).

```mermaid
flowchart LR
  nRegistryIndexes["RegistryIndexes (L5-51)"]
  i_nGoalRegistry___init__systems_goal_registry_registry_py_17___["GoalRegistry.__init__"] --> nsystems_goal_registry_indexes_py
  i_nGoalRegistry___init__systems_goal_registry_registry_py_17___["GoalRegistry.__init__"] --> nsystems_goal_registry_indexes_py
  i_nGoalRegistry_add_goalsystems_goal_registry_registry_py_45___["GoalRegistry.add_goal"] --> nsystems_goal_registry_indexes_py
  i_nGoalRegistry_add_goalsystems_goal_registry_registry_py_54___["GoalRegistry.add_goal"] --> nsystems_goal_registry_indexes_py
  i_nGoalRegistry_update_goalsystems_goal_registry_registry_py_82["GoalRegistry.update_goal"] --> nsystems_goal_registry_indexes_py
  i_nGoalRegistry_remove_goalsystems_goal_registry_registry_py_90["GoalRegistry.remove_goal"] --> nsystems_goal_registry_indexes_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages indexing references for fast multi-dimensional lookups. Tracks goals by ID, SessionID, CreatorID, and ACTIVE state.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/registry/persistence.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/registry/persistence.py:1-133` (verified length 133 lines, 6149 bytes).
- Classes: `RegistryPersistence` L7-133 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL GoalPriority` x1; `CALL GoalConstraint` x1; `CALL GoalContext` x1; `CALL GoalProgress` x1; `CALL GoalResult` x1; `CALL Goal` x1.

Evidence lines: `systems/goal/registry/persistence.py:69 -> systems/goal/models.py:GoalPriority`, `systems/goal/registry/persistence.py:81 -> systems/goal/models.py:GoalConstraint`, `systems/goal/registry/persistence.py:91 -> systems/goal/models.py:GoalContext`, `systems/goal/registry/persistence.py:99 -> systems/goal/models.py:GoalProgress`, `systems/goal/registry/persistence.py:110 -> systems/goal/models.py:GoalResult`, `systems/goal/registry/persistence.py:118 -> systems/goal/models.py:Goal`.

```mermaid
flowchart LR
  nRegistryPersistence["RegistryPersistence (L7-133)"]
  nRegistryPersistence_deserialize_goal -->|"GoalPriority"| t_nGoalPriorityGoalPriority["GoalPriority @systems/goal/models.py"]
  nRegistryPersistence_deserialize_goal -->|"GoalConstraint"| t_nGoalConstraintGoalConstraint["GoalConstraint @systems/goal/models.py"]
  nRegistryPersistence_deserialize_goal -->|"GoalContext"| t_nGoalContextGoalContext["GoalContext @systems/goal/models.py"]
  nRegistryPersistence_deserialize_goal -->|"GoalProgress"| t_nGoalProgressGoalProgress["GoalProgress @systems/goal/models.py"]
  nRegistryPersistence_deserialize_goal -->|"GoalResult"| t_nGoalResultGoalResult["GoalResult @systems/goal/models.py"]
  nRegistryPersistence_deserialize_goal -->|"Goal"| t_nGoalGoal["Goal @systems/goal/models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RegistryPersistence.deserialize_goal` L69 -> `GoalPriority` [CALL/LIVE_WIRED]
1. `RegistryPersistence.deserialize_goal` L81 -> `GoalConstraint` [CALL/LIVE_WIRED]
1. `RegistryPersistence.deserialize_goal` L91 -> `GoalContext` [CALL/LIVE_WIRED]
1. `RegistryPersistence.deserialize_goal` L99 -> `GoalProgress` [CALL/LIVE_WIRED]
1. `RegistryPersistence.deserialize_goal` L110 -> `GoalResult` [CALL/LIVE_WIRED]
1. `RegistryPersistence.deserialize_goal` L118 -> `Goal` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Serializes and deserializes Goal structures to and from dictionary representations to support logging and cross-device synchronization boundaries.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **DEFAULT_ZERO x1** at systems/goal/registry/persistence.py:76 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x1 @ 76).
- Dead callables in this file: `RegistryPersistence.serialize_goal` L13, `RegistryPersistence.deserialize_goal` L66.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/registry/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/registry/registry.py:1-152` (verified length 152 lines, 6486 bytes).
- Classes: `GoalRegistry` L9-151 (bases: IGoalRegistry, 10 methods).
- Owned state: instance attributes `GoalRegistry._lock` L15, `GoalRegistry._nodes` L16, `GoalRegistry._indexes` L17, `GoalRegistry._version_id` L18
- Concurrency evidence: none detected
- In-edges: 14, out-edges: 13.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x12 (e.g. `GoalRegistry.__init__`); `systems/goal/registry/registry.py` x2 (e.g. `GoalRegistry.prune_terminal_goals`).

Outgoing callees/channels: `CALL GoalHierarchyNode` x4; `CALL RegistryIndexes.index_goal` x3; `CALL RegistryIndexes.__init__` x1; `CALL RegistryIndexes` x1; `CALL GoalRegistry.prune_terminal_goals` x1; `CALL RegistryIndexes.deindex_goal` x1; `CALL RegistrySnapshots.create_forest_snapshot` x1; `CALL GoalRegistry.remove_goal` x1.

Evidence lines: `systems/goal/registry/registry.py:17 -> systems/goal/registry/indexes.py:RegistryIndexes.__init__`, `systems/goal/registry/registry.py:17 -> systems/goal/registry/indexes.py:RegistryIndexes`, `systems/goal/registry/registry.py:25 -> systems/goal/registry/registry.py:GoalRegistry.prune_terminal_goals`, `systems/goal/registry/registry.py:38 -> systems/goal/models.py:GoalHierarchyNode`, `systems/goal/registry/registry.py:45 -> systems/goal/registry/indexes.py:RegistryIndexes.index_goal`, `systems/goal/registry/registry.py:47 -> systems/goal/models.py:GoalHierarchyNode`, `systems/goal/registry/registry.py:54 -> systems/goal/registry/indexes.py:RegistryIndexes.index_goal`, `systems/goal/registry/registry.py:75 -> systems/goal/models.py:GoalHierarchyNode`.

```mermaid
flowchart LR
  nGoalRegistry["GoalRegistry (L9-151)"]
  nGoalRegistry___init__ -->|"__init__"| t_nRegistryIndexesRegistryIndexes___init__["RegistryIndexes.__init__ @systems/goal/registry/indexes.py"]
  nGoalRegistry___init__ -->|"RegistryIndexes"| t_nRegistryIndexesRegistryIndexes["RegistryIndexes @systems/goal/registry/indexes.py"]
  nGoalRegistry_add_goal -->|"prune_terminal_goals"| t_nGoalRegistryGoalRegistry_prune_terminal_goals["GoalRegistry.prune_terminal_goals @systems/goal/registry/registry.py"]
  nGoalRegistry_add_goal -->|"GoalHierarchyNode"| t_nGoalHierarchyNodeGoalHierarchyNode["GoalHierarchyNode @systems/goal/models.py"]
  nGoalRegistry_add_goal -->|"index_goal"| t_nRegistryIndexesRegistryIndexes_index_goal["RegistryIndexes.index_goal @systems/goal/registry/indexes.py"]
  nGoalRegistry_update_goal -->|"GoalHierarchyNode"| t_nGoalHierarchyNodeGoalHierarchyNode["GoalHierarchyNode @systems/goal/models.py"]
  nGoalRegistry_update_goal -->|"index_goal"| t_nRegistryIndexesRegistryIndexes_index_goal["RegistryIndexes.index_goal @systems/goal/registry/indexes.py"]
  nGoalRegistry_remove_goal -->|"deindex_goal"| t_nRegistryIndexesRegistryIndexes_deindex_goal["RegistryIndexes.deindex_goal @systems/goal/registry/indexes.py"]
  nGoalRegistry_remove_goal -->|"GoalHierarchyNode"| t_nGoalHierarchyNodeGoalHierarchyNode["GoalHierarchyNode @systems/goal/models.py"]
  nGoalRegistry_get_forest_snapshot -->|"create_forest_snapshot"| t_nRegistrySnapshotsRegistrySnapshots_create_forest_snapshot["RegistrySnapshots.create_forest_snapshot @systems/goal/registry/snapshots.py"]
  nGoalRegistry_prune_terminal_goals -->|"remove_goal"| t_nGoalRegistryGoalRegistry_remove_goal["GoalRegistry.remove_goal @systems/goal/registry/registry.py"]
  i_nGoalRegistry_add_goalsystems_goal_registry_registry_py_25___["GoalRegistry.add_goal"] --> nsystems_goal_registry_registry_py
  i_nGoalRegistry_prune_terminal_goalssystems_goal_registry_regis["GoalRegistry.prune_terminal_goals"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem___init__systems_goal_system_py_78____systems_goal["GoalSystem.__init__"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem___init__systems_goal_system_py_78____systems_goal["GoalSystem.__init__"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem_initializesystems_goal_system_py_157____systems_g["GoalSystem.initialize"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem__seed_survival_goals_if_emptysystems_goal_system_["GoalSystem._seed_survival_goals_if_empty"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem__seed_survival_goals_if_emptysystems_goal_system_["GoalSystem._seed_survival_goals_if_empty"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem__seed_survival_goals_if_emptysystems_goal_system_["GoalSystem._seed_survival_goals_if_empty"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_246____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_296____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_300____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_registry_registry_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_309____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_registry_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalRegistry.__init__` L17 -> `RegistryIndexes.__init__` [CALL/LIVE_WIRED]
1. `GoalRegistry.__init__` L17 -> `RegistryIndexes` [CALL/LIVE_WIRED]
1. `GoalRegistry.add_goal` L25 -> `GoalRegistry.prune_terminal_goals` [CALL/LIVE_WIRED]
1. `GoalRegistry.add_goal` L38 -> `GoalHierarchyNode` [CALL/LIVE_WIRED]
1. `GoalRegistry.add_goal` L45 -> `RegistryIndexes.index_goal` [CALL/LIVE_WIRED]
1. `GoalRegistry.add_goal` L47 -> `GoalHierarchyNode` [CALL/LIVE_WIRED]
1. `GoalRegistry.add_goal` L54 -> `RegistryIndexes.index_goal` [CALL/LIVE_WIRED]
1. `GoalRegistry.update_goal` L75 -> `GoalHierarchyNode` [CALL/LIVE_WIRED]
1. `GoalRegistry.update_goal` L82 -> `RegistryIndexes.index_goal` [CALL/LIVE_WIRED]
1. `GoalRegistry.remove_goal` L90 -> `RegistryIndexes.deindex_goal` [CALL/LIVE_WIRED]
1. `GoalRegistry.remove_goal` L96 -> `GoalHierarchyNode` [CALL/LIVE_WIRED]
1. `GoalRegistry.get_forest_snapshot` L108 -> `RegistrySnapshots.create_forest_snapshot` [CALL/LIVE_WIRED]
1. `GoalRegistry.prune_terminal_goals` L150 -> `GoalRegistry.remove_goal` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe in-memory database of goals, structured as a Forest of disjoint trees. Provides RLock synchronization for concurrent reads/writes and snapshots.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 13 verified out-edge(s) and 14 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalRegistry.get_goal` L57, `GoalRegistry.get_node` L63, `GoalRegistry.get_goals_by_session` L110.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/registry/snapshots.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/registry/snapshots.py:1-47` (verified length 47 lines, 1730 bytes).
- Classes: `RegistrySnapshots` L5-47 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/registry/registry.py` x1 (e.g. `RegistrySnapshots.create_forest_snapshot`).

Outgoing callees/channels: `CALL GoalTree` x1; `CALL GoalSet` x1.

Evidence lines: `systems/goal/registry/snapshots.py:34 -> systems/goal/models.py:GoalTree`, `systems/goal/registry/snapshots.py:47 -> systems/goal/models.py:GoalSet`.

```mermaid
flowchart LR
  nRegistrySnapshots["RegistrySnapshots (L5-47)"]
  nRegistrySnapshots_create_forest_snapshot -->|"GoalTree"| t_nGoalTreeGoalTree["GoalTree @systems/goal/models.py"]
  nRegistrySnapshots_create_forest_snapshot -->|"GoalSet"| t_nGoalSetGoalSet["GoalSet @systems/goal/models.py"]
  i_nGoalRegistry_get_forest_snapshotsystems_goal_registry_regist["GoalRegistry.get_forest_snapshot"] --> nsystems_goal_registry_snapshots_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RegistrySnapshots.create_forest_snapshot` L34 -> `GoalTree` [CALL/LIVE_WIRED]
1. `RegistrySnapshots.create_forest_snapshot` L47 -> `GoalSet` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Compiles read-only snapshots of the Goal Forest (GoalSet) by tracing root nodes and traversing child dependencies.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/stack.py`

### Q1. WHAT IS IT?

Module docstring: *GoalStack — Hierarchical Nested Goal Stack for Executive Continuity & State Orchestration. Supports multi-level interrupt preemption (Phone → Notification → Alarm → Emergency) with configurable max st*

- Path: `systems/goal/stack.py:1-116` (verified length 116 lines, 4389 bytes).
- Classes: `GoalStackOverflowError` L16-18 (bases: Exception, 0 methods); `GoalStack` L21-116 (bases: object, 12 methods).
- Owned state: instance attributes `GoalStack.max_stack_depth` L30, `GoalStack._stack` L31, `GoalStack._lock` L32
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x2 (e.g. `GoalStack.__init__`); `systems/goal/stack.py` x1 (e.g. `GoalStack.push_temporary_goal`).

Outgoing callees/channels: `CALL GoalStack.push_temporary_goal` x1.

Evidence lines: `systems/goal/stack.py:50 -> systems/goal/stack.py:GoalStack.push_temporary_goal`.

```mermaid
flowchart LR
  nGoalStackOverflowError["GoalStackOverflowError (L16-18)"]
  nGoalStack["GoalStack (L21-116)"]
  nGoalStack_push_goal -->|"push_temporary_goal"| t_nGoalStackGoalStack_push_temporary_goal["GoalStack.push_temporary_goal @systems/goal/stack.py"]
  i_nGoalStack_push_goalsystems_goal_stack_py_50____systems_goal_["GoalStack.push_goal"] --> nsystems_goal_stack_py
  i_nGoalSystem___init__systems_goal_system_py_74____systems_goal["GoalSystem.__init__"] --> nsystems_goal_stack_py
  i_nGoalSystem___init__systems_goal_system_py_74____systems_goal["GoalSystem.__init__"] --> nsystems_goal_stack_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalStack.push_goal` L50 -> `GoalStack.push_temporary_goal` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *GoalStack — Hierarchical Nested Goal Stack for Executive Continuity & State Orchestration. Supports multi-level interrupt preemption (Phone → Notification → Alarm → Emergency) with configurable max st*.
- [INFERRED] Class-level contract: *Raised when interrupt nesting exceeds max_stack_depth.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalStack.push_goal` L48, `GoalStack.pop_goal` L52, `GoalStack.peek_active_goal` L64, `GoalStack.get_stack_references` L71, `GoalStack.get_all_goals` L76, `GoalStack.depth` L82, `GoalStack.get_current_depth` L86, `GoalStack.clear` L90, `GoalStack.export_state` L94, `GoalStack.import_state` L112.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 10 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/statistics.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/statistics.py:1-76` (verified length 76 lines, 3046 bytes).
- Classes: `GoalStatisticsTracker` L5-76 (bases: object, 12 methods).
- Owned state: instance attributes `GoalStatisticsTracker._lock` L11, `GoalStatisticsTracker._stats` L12, `GoalStatisticsTracker._arbitration_latencies` L13
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x4 (e.g. `GoalStatisticsTracker.__init__`).

Outgoing callees/channels: `CALL GoalStatistics` x1.

Evidence lines: `systems/goal/statistics.py:12 -> systems/goal/models.py:GoalStatistics`.

```mermaid
flowchart LR
  nGoalStatisticsTracker["GoalStatisticsTracker (L5-76)"]
  nGoalStatisticsTracker___init__ -->|"GoalStatistics"| t_nGoalStatisticsGoalStatistics["GoalStatistics @systems/goal/models.py"]
  i_nGoalSystem___init__systems_goal_system_py_69____systems_goal["GoalSystem.__init__"] --> nsystems_goal_statistics_py
  i_nGoalSystem___init__systems_goal_system_py_69____systems_goal["GoalSystem.__init__"] --> nsystems_goal_statistics_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_247____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_statistics_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_313____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_statistics_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalStatisticsTracker.__init__` L12 -> `GoalStatistics` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe statistics tracker managing operational metrics and latencies for the Goal System.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GoalStatisticsTracker.get_stats` L15, `GoalStatisticsTracker.increment_created` L20, `GoalStatisticsTracker.increment_completed` L24, `GoalStatisticsTracker.increment_failed` L28, `GoalStatisticsTracker.increment_cancelled` L32, `GoalStatisticsTracker.increment_expired` L36, `GoalStatisticsTracker.increment_aborted` L40, `GoalStatisticsTracker.increment_budget_exceeded` L44, `GoalStatisticsTracker.increment_conflict` L48.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 9 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/system.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/system.py:1-486` (verified length 486 lines, 23175 bytes).
- Classes: `GoalSystem` L34-486 (bases: IGoalSystem, 14 methods).
- Owned state: instance attributes `GoalSystem.world_model` L64, `GoalSystem.working_memory` L65, `GoalSystem.cbr_engine` L66, `GoalSystem.config` L67, `GoalSystem.budget_manager` L68, `GoalSystem.statistics_tracker` L69, `GoalSystem.hooks_registry` L70, `GoalSystem.history_tracker` L71, `GoalSystem.goal_stack` L74, `GoalSystem.registry` L78, `GoalSystem.hierarchy` L79, `GoalSystem.prioritizer` L80 (+11 more); SQLite handles ['def __init__(self, world_model: Optional[Any] = None, db_path: str = "data/goals.db", working_memory: Optional[Any] = None, cbr_db_path: Optional[str] = None) -', 'if db_path == "data/goals.db":', 'subsystem_goal_db = os.path.join(os.path.dirname(__file__), "data", "goals.db")']
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 77.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x4 (e.g. `GoalSystem.__init__`); `systems/goal/system.py` x3 (e.g. `GoalSystem._seed_survival_goals_if_empty`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `GoalSystem.__init__`).

Outgoing callees/channels: `CALL GoalRegistry.get_active_goals` x4; `CALL GoalHooksRegistry.register_post_transition` x3; `CALL Goal` x3; `CALL GoalPriority` x3; `CALL GoalRegistry.add_goal` x3; `CALL GoalPersistenceStore.upsert` x3; `CALL GoalSystem._record_store_fault` x2; `CALL GoalRegistry.update_goal` x2; `CALL CBREngine.__init__` x1; `CALL CBREngine` x1; `CALL GoalConfig` x1; `CALL GoalBudgetManager.__init__` x1.

Evidence lines: `systems/goal/system.py:66 -> systems/goal/planner/cbr_engine.py:CBREngine.__init__`, `systems/goal/system.py:66 -> systems/goal/planner/cbr_engine.py:CBREngine`, `systems/goal/system.py:67 -> systems/goal/config.py:GoalConfig`, `systems/goal/system.py:68 -> systems/goal/budget.py:GoalBudgetManager.__init__`, `systems/goal/system.py:68 -> systems/goal/budget.py:GoalBudgetManager`, `systems/goal/system.py:69 -> systems/goal/statistics.py:GoalStatisticsTracker.__init__`, `systems/goal/system.py:69 -> systems/goal/statistics.py:GoalStatisticsTracker`, `systems/goal/system.py:70 -> systems/goal/hooks.py:GoalHooksRegistry.__init__`.

```mermaid
flowchart LR
  nGoalSystem["GoalSystem (L34-486)"]
  nGoalSystem___init__ -->|"__init__"| t_nCBREngineCBREngine___init__["CBREngine.__init__ @systems/goal/planner/cbr_engine.py"]
  nGoalSystem___init__ -->|"CBREngine"| t_nCBREngineCBREngine["CBREngine @systems/goal/planner/cbr_engine.py"]
  nGoalSystem___init__ -->|"GoalConfig"| t_nGoalConfigGoalConfig["GoalConfig @systems/goal/config.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalBudgetManagerGoalBudgetManager___init__["GoalBudgetManager.__init__ @systems/goal/budget.py"]
  nGoalSystem___init__ -->|"GoalBudgetManager"| t_nGoalBudgetManagerGoalBudgetManager["GoalBudgetManager @systems/goal/budget.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalStatisticsTrackerGoalStatisticsTracker___init__["GoalStatisticsTracker.__init__ @systems/goal/statistics.py"]
  nGoalSystem___init__ -->|"GoalStatisticsTracker"| t_nGoalStatisticsTrackerGoalStatisticsTracker["GoalStatisticsTracker @systems/goal/statistics.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalHooksRegistryGoalHooksRegistry___init__["GoalHooksRegistry.__init__ @systems/goal/hooks.py"]
  nGoalSystem___init__ -->|"GoalHooksRegistry"| t_nGoalHooksRegistryGoalHooksRegistry["GoalHooksRegistry @systems/goal/hooks.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalHistoryTrackerGoalHistoryTracker___init__["GoalHistoryTracker.__init__ @systems/goal/history.py"]
  nGoalSystem___init__ -->|"GoalHistoryTracker"| t_nGoalHistoryTrackerGoalHistoryTracker["GoalHistoryTracker @systems/goal/history.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalStackGoalStack___init__["GoalStack.__init__ @systems/goal/stack.py"]
  nGoalSystem___init__ -->|"GoalStack"| t_nGoalStackGoalStack["GoalStack @systems/goal/stack.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalRegistryGoalRegistry___init__["GoalRegistry.__init__ @systems/goal/registry/registry.py"]
  nGoalSystem___init__ -->|"GoalRegistry"| t_nGoalRegistryGoalRegistry["GoalRegistry @systems/goal/registry/registry.py"]
  nGoalSystem___init__ -->|"GoalHierarchy"| t_nGoalHierarchyGoalHierarchy["GoalHierarchy @systems/goal/hierarchy.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalPrioritizerGoalPrioritizer___init__["GoalPrioritizer.__init__ @systems/goal/prioritizer/prioritizer.py"]
  nGoalSystem___init__ -->|"GoalPrioritizer"| t_nGoalPrioritizerGoalPrioritizer["GoalPrioritizer @systems/goal/prioritizer/prioritizer.py"]
  nGoalSystem___init__ -->|"GoalArbiter"| t_nGoalArbiterGoalArbiter["GoalArbiter @systems/goal/arbiter.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalPlannerGoalPlanner___init__["GoalPlanner.__init__ @systems/goal/planner/planner.py"]
  nGoalSystem___init__ -->|"GoalPlanner"| t_nGoalPlannerGoalPlanner["GoalPlanner @systems/goal/planner/planner.py"]
  nGoalSystem___init__ -->|"GoalProgressTracker"| t_nGoalProgressTrackerGoalProgressTracker["GoalProgressTracker @systems/goal/tracker/tracker.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalTransitionManagerGoalTransitionManager___init__["GoalTransitionManager.__init__ @systems/goal/manager/transition_manager.py"]
  nGoalSystem___init__ -->|"GoalTransitionManager"| t_nGoalTransitionManagerGoalTransitionManager["GoalTransitionManager @systems/goal/manager/transition_manager.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalLifecycleManagerGoalLifecycleManager___init__["GoalLifecycleManager.__init__ @systems/goal/manager/lifecycle_manager.py"]
  nGoalSystem___init__ -->|"GoalLifecycleManager"| t_nGoalLifecycleManagerGoalLifecycleManager["GoalLifecycleManager @systems/goal/manager/lifecycle_manager.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalActivationManagerGoalActivationManager___init__["GoalActivationManager.__init__ @systems/goal/manager/activation_manager.py"]
  nGoalSystem___init__ -->|"GoalActivationManager"| t_nGoalActivationManagerGoalActivationManager["GoalActivationManager @systems/goal/manager/activation_manager.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalCompletionManagerGoalCompletionManager___init__["GoalCompletionManager.__init__ @systems/goal/manager/completion_manager.py"]
  nGoalSystem___init__ -->|"GoalCompletionManager"| t_nGoalCompletionManagerGoalCompletionManager["GoalCompletionManager @systems/goal/manager/completion_manager.py"]
  nGoalSystem___init__ -->|"__init__"| t_nGoalPersistenceStoreGoalPersistenceStore___init__["GoalPersistenceStore.__init__ @systems/goal/persistence/goal_store.py"]
  nGoalSystem___init__ -->|"GoalPersistenceStore"| t_nGoalPersistenceStoreGoalPersistenceStore["GoalPersistenceStore @systems/goal/persistence/goal_store.py"]
  nGoalSystem___init__ -->|"register_post_transition"| t_nGoalHooksRegistryGoalHooksRegistry_register_post_transition["GoalHooksRegistry.register_post_transition @systems/goal/hooks.py"]
  nGoalSystem_initialize -->|"initialize"| t_nGoalPersistenceStoreGoalPersistenceStore_initialize["GoalPersistenceStore.initialize @systems/goal/persistence/goal_store.py"]
  nGoalSystem_initialize -->|"load_active_goals"| t_nGoalPersistenceStoreGoalPersistenceStore_load_active_goals["GoalPersistenceStore.load_active_goals @systems/goal/persistence/goal_store.py"]
  nGoalSystem_initialize -.->|"Goal"| t_nGoalGoal["Goal @systems/goal/models.py"]
  nGoalSystem_initialize -.->|"GoalPriority"| t_nGoalPriorityGoalPriority["GoalPriority @systems/goal/models.py"]
  nGoalSystem_initialize -.->|"add_goal"| t_nGoalRegistryGoalRegistry_add_goal["GoalRegistry.add_goal @systems/goal/registry/registry.py"]
  nGoalSystem_initialize -->|"_seed_survival_goals_if_empty"| t_nGoalSystemGoalSystem__seed_survival_goals_if_empty["GoalSystem._seed_survival_goals_if_empty @systems/goal/system.py"]
  nGoalSystem__seed_survival_goals_if_empty -->|"get_active_goals"| t_nGoalRegistryGoalRegistry_get_active_goals["GoalRegistry.get_active_goals @systems/goal/registry/registry.py"]
  nGoalSystem__seed_survival_goals_if_empty -.->|"Goal"| t_nGoalGoal["Goal @systems/goal/models.py"]
  nGoalSystem__seed_survival_goals_if_empty -.->|"GoalPriority"| t_nGoalPriorityGoalPriority["GoalPriority @systems/goal/models.py"]
  nGoalSystem__seed_survival_goals_if_empty -.->|"add_goal"| t_nGoalRegistryGoalRegistry_add_goal["GoalRegistry.add_goal @systems/goal/registry/registry.py"]
  nGoalSystem__seed_survival_goals_if_empty -.->|"upsert"| t_nGoalPersistenceStoreGoalPersistenceStore_upsert["GoalPersistenceStore.upsert @systems/goal/persistence/goal_store.py"]
  nGoalSystem_evaluate_goals -->|"start_cycle"| t_nGoalBudgetManagerGoalBudgetManager_start_cycle["GoalBudgetManager.start_cycle @systems/goal/budget.py"]
  nGoalSystem_evaluate_goals -.->|"_record_store_fault"| t_nGoalSystemGoalSystem__record_store_fault["GoalSystem._record_store_fault @systems/goal/system.py"]
  nGoalSystem_evaluate_goals -->|"get_active_goals"| t_nGoalRegistryGoalRegistry_get_active_goals["GoalRegistry.get_active_goals @systems/goal/registry/registry.py"]
  nGoalSystem_evaluate_goals -->|"update_active_count"| t_nGoalStatisticsTrackerGoalStatisticsTracker_update_active_cou["GoalStatisticsTracker.update_active_count @systems/goal/statistics.py"]
  nGoalSystem_evaluate_goals -->|"check_time"| t_nGoalBudgetManagerGoalBudgetManager_check_time["GoalBudgetManager.check_time @systems/goal/budget.py"]
  nGoalSystem_evaluate_goals -->|"track_progress"| t_nGoalProgressTrackerGoalProgressTracker_track_progress["GoalProgressTracker.track_progress @systems/goal/tracker/tracker.py"]
  nGoalSystem_evaluate_goals -->|"expire"| t_nGoalCompletionManagerGoalCompletionManager_expire["GoalCompletionManager.expire @systems/goal/manager/completion_manager.py"]
  nGoalSystem_evaluate_goals -->|"complete_success"| t_nGoalCompletionManagerGoalCompletionManager_complete_success["GoalCompletionManager.complete_success @systems/goal/manager/completion_manager.py"]
  nGoalSystem_evaluate_goals -->|"calculate_priority"| t_nGoalPrioritizerGoalPrioritizer_calculate_priority["GoalPrioritizer.calculate_priority @systems/goal/prioritizer/prioritizer.py"]
  nGoalSystem_evaluate_goals -->|"update_goal"| t_nGoalRegistryGoalRegistry_update_goal["GoalRegistry.update_goal @systems/goal/registry/registry.py"]
  nGoalSystem_evaluate_goals -->|"get_forest_snapshot"| t_nGoalRegistryGoalRegistry_get_forest_snapshot["GoalRegistry.get_forest_snapshot @systems/goal/registry/registry.py"]
  nGoalSystem_evaluate_goals -->|"arbitrate_conflicts"| t_nGoalArbiterGoalArbiter_arbitrate_conflicts["GoalArbiter.arbitrate_conflicts @systems/goal/arbiter.py"]
  nGoalSystem_evaluate_goals -->|"suspend"| t_nGoalActivationManagerGoalActivationManager_suspend["GoalActivationManager.suspend @systems/goal/manager/activation_manager.py"]
  nGoalSystem_evaluate_goals -->|"record_arbitration_latency"| t_nGoalStatisticsTrackerGoalStatisticsTracker_record_arbitratio["GoalStatisticsTracker.record_arbitration_latency @systems/goal/statistics.py"]
  nGoalSystem_evaluate_goals -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nGoalSystem_evaluate_goals -.->|"decompose"| t_nGoalDecomposerGoalDecomposer_decompose["GoalDecomposer.decompose @systems/goal/planner/decomposition.py"]
  nGoalSystem_evaluate_goals -->|"CanonicalGoalNode"| t_nCanonicalGoalNodeCanonicalGoalNode["CanonicalGoalNode @models/knowledge_rep.py"]
  nGoalSystem_evaluate_goals -->|"GoalEvaluationResult"| t_nGoalEvaluationResultGoalEvaluationResult["GoalEvaluationResult @models/cycle_models.py"]
  nGoalSystem__log_history_on_transition -->|"record_transition"| t_nGoalHistoryTrackerGoalHistoryTracker_record_transition["GoalHistoryTracker.record_transition @systems/goal/history.py"]
  nGoalSystem__persist_status_on_transition -.->|"update_status"| t_nGoalPersistenceStoreGoalPersistenceStore_update_status["GoalPersistenceStore.update_status @systems/goal/persistence/goal_store.py"]
  nGoalSystem__persist_status_on_transition -.->|"upsert"| t_nGoalPersistenceStoreGoalPersistenceStore_upsert["GoalPersistenceStore.upsert @systems/goal/persistence/goal_store.py"]
  nGoalSystem__persist_status_on_transition -.->|"_record_store_fault"| t_nGoalSystemGoalSystem__record_store_fault["GoalSystem._record_store_fault @systems/goal/system.py"]
  nGoalSystem_propose_curiosity_goal -->|"Goal"| t_nGoalGoal["Goal @systems/goal/models.py"]
  nGoalSystem_propose_curiosity_goal -->|"GoalPriority"| t_nGoalPriorityGoalPriority["GoalPriority @systems/goal/models.py"]
  nGoalSystem_propose_curiosity_goal -->|"add_goal"| t_nGoalRegistryGoalRegistry_add_goal["GoalRegistry.add_goal @systems/goal/registry/registry.py"]
  nGoalSystem_propose_curiosity_goal -->|"upsert"| t_nGoalPersistenceStoreGoalPersistenceStore_upsert["GoalPersistenceStore.upsert @systems/goal/persistence/goal_store.py"]
  nGoalSystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nGoalSystem_get_health_status -->|"get_active_goals"| t_nGoalRegistryGoalRegistry_get_active_goals["GoalRegistry.get_active_goals @systems/goal/registry/registry.py"]
  nGoalSystem_shutdown -.->|"shutdown"| t_nGoalPersistenceStoreGoalPersistenceStore_shutdown["GoalPersistenceStore.shutdown @systems/goal/persistence/goal_store.py"]
  i_nSubsystemResolver_get_goals_systemsystems_brain_builder_py_9["SubsystemResolver.get_goals_system"] --> nsystems_goal_system_py
  i_nSubsystemResolver_get_goals_systemsystems_brain_builder_py_9["SubsystemResolver.get_goals_system"] --> nsystems_goal_system_py
  i_nSubsystemResolver_get_goals_systemsystems_brain_builder_py_9["SubsystemResolver.get_goals_system"] --> nsystems_goal_system_py
  i_nSubsystemResolver_get_goals_systemsystems_brain_builder_py_9["SubsystemResolver.get_goals_system"] --> nsystems_goal_system_py
  i_nGoalSystem_initializesystems_goal_system_py_172____systems_g["GoalSystem.initialize"] --> nsystems_goal_system_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_242____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_system_py
  i_nGoalSystem__persist_status_on_transitionsystems_goal_system_["GoalSystem._persist_status_on_transition"] --> nsystems_goal_system_py
  i_nSubsystemResolver_get_goals_systemsystems_language_backup_br["SubsystemResolver.get_goals_system"] --> nsystems_goal_system_py
  i_nSubsystemResolver_get_goals_systemsystems_language_backup_br["SubsystemResolver.get_goals_system"] --> nsystems_goal_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalSystem.__init__` L66 -> `CBREngine.__init__` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L66 -> `CBREngine` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L67 -> `GoalConfig` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L68 -> `GoalBudgetManager.__init__` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L68 -> `GoalBudgetManager` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L69 -> `GoalStatisticsTracker.__init__` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L69 -> `GoalStatisticsTracker` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L70 -> `GoalHooksRegistry.__init__` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L70 -> `GoalHooksRegistry` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L71 -> `GoalHistoryTracker.__init__` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L71 -> `GoalHistoryTracker` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L74 -> `GoalStack.__init__` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L74 -> `GoalStack` [CALL/LIVE_WIRED]
1. `GoalSystem.__init__` L78 -> `GoalRegistry.__init__` [CALL/LIVE_WIRED]

Error path: 13 handler(s) degrade silently (lines 159, 210, 240, 287, 343, 390, 413, 459, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Main system orchestrator for the Phase 8 Goal System. Exposes high-level intent APIs to the Executive and coordinates internal managers.*.
- [INFERRED] The file is a systems module wired through 31 in-scope import(s).
- [INFERRED] Its 13 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 77 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **BROAD_EXCEPT x10** at systems/goal/system.py:159, 210, 240, 287, 343, 390 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x3** at systems/goal/system.py:287, 343, 485 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **DEFAULT_ZERO x2** at systems/goal/system.py:151, 153 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x10 @ 159,210,240,287,343,390,413,459,463,485); SQLITE_HANDLE(x3 @ 59,60,61); SILENT_EXCEPT_PASS(x3 @ 287,343,485); DEFAULT_ZERO(x2 @ 151,153).
- Dead callables in this file: `GoalSystem.name` L112, `GoalSystem.initialize` L115, `GoalSystem.register_default_goal` L178, `GoalSystem.evaluate_goals` L219, `GoalSystem._log_history_on_transition` L366, `GoalSystem._persist_status_on_transition` L370, `GoalSystem._unlock_working_memory_on_transition` L399, `GoalSystem.set_working_memory` L417, `GoalSystem.propose_curiosity_goal` L421, `GoalSystem.get_health_status` L442.
- 13 conditional wire(s) fire only under feature/config guards: Goal, GoalPriority, GoalRegistry.add_goal, Goal, GoalPriority.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 10 dead callable(s) sit inside an otherwise live module.


---

## `systems/goal/tracker/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/tracker/__init__.py:1-11` (verified length 11 lines, 384 bytes).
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
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/tracker/distance.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/tracker/distance.py:1-18` (verified length 18 lines, 724 bytes).
- Classes: `ErrorDistanceCalculator` L5-18 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/tracker/tracker.py` x1 (e.g. `ErrorDistanceCalculator.calculate_distance`).

Outgoing callees/channels: `CALL MilestoneEvaluator.evaluate_conditions` x1.

Evidence lines: `systems/goal/tracker/distance.py:16 -> systems/goal/tracker/milestones.py:MilestoneEvaluator.evaluate_conditions`.

```mermaid
flowchart LR
  nErrorDistanceCalculator["ErrorDistanceCalculator (L5-18)"]
  nErrorDistanceCalculator_calculate_distance -->|"evaluate_conditions"| t_nMilestoneEvaluatorMilestoneEvaluator_evaluate_conditions["MilestoneEvaluator.evaluate_conditions @systems/goal/tracker/milestones.py"]
  i_nGoalProgressTracker_track_progresssystems_goal_tracker_track["GoalProgressTracker.track_progress"] --> nsystems_goal_tracker_distance_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ErrorDistanceCalculator.calculate_distance` L16 -> `MilestoneEvaluator.evaluate_conditions` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Calculates error distances (discrepancy) between the desired goal state and current perceived reality.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/tracker/milestones.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/tracker/milestones.py:1-38` (verified length 38 lines, 1393 bytes).
- Classes: `MilestoneEvaluator` L4-38 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/tracker/distance.py` x1 (e.g. `MilestoneEvaluator.evaluate_conditions`); `systems/goal/tracker/tracker.py` x1 (e.g. `MilestoneEvaluator.evaluate_conditions`).

```mermaid
flowchart LR
  nMilestoneEvaluator["MilestoneEvaluator (L4-38)"]
  i_nErrorDistanceCalculator_calculate_distancesystems_goal_track["ErrorDistanceCalculator.calculate_distance"] --> nsystems_goal_tracker_milestones_py
  i_nGoalProgressTracker_track_progresssystems_goal_tracker_track["GoalProgressTracker.track_progress"] --> nsystems_goal_tracker_milestones_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Compares goal context target IDs and relationships against World Model snapshots to count completed milestones.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/tracker/progress.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/tracker/progress.py:1-10` (verified length 10 lines, 376 bytes).
- Classes: `GoalProgressCalculator` L1-10 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/tracker/tracker.py` x1 (e.g. `GoalProgressCalculator.calculate_percent`).

```mermaid
flowchart LR
  nGoalProgressCalculator["GoalProgressCalculator (L1-10)"]
  i_nGoalProgressTracker_track_progresssystems_goal_tracker_track["GoalProgressTracker.track_progress"] --> nsystems_goal_tracker_progress_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Utility methods for progress scaling calculations.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/goal/tracker/tracker.py`

### Q1. WHAT IS IT?

- Path: `systems/goal/tracker/tracker.py:1-29` (verified length 29 lines, 1281 bytes).
- Classes: `GoalProgressTracker` L9-29 (bases: IGoalTracker, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/goal/system.py` x2 (e.g. `GoalProgressTracker`).

Outgoing callees/channels: `CALL MilestoneEvaluator.evaluate_conditions` x1; `CALL GoalProgressCalculator.calculate_percent` x1; `CALL ErrorDistanceCalculator.calculate_distance` x1; `CALL GoalProgress` x1.

Evidence lines: `systems/goal/tracker/tracker.py:19 -> systems/goal/tracker/milestones.py:MilestoneEvaluator.evaluate_conditions`, `systems/goal/tracker/tracker.py:20 -> systems/goal/tracker/progress.py:GoalProgressCalculator.calculate_percent`, `systems/goal/tracker/tracker.py:21 -> systems/goal/tracker/distance.py:ErrorDistanceCalculator.calculate_distance`, `systems/goal/tracker/tracker.py:23 -> systems/goal/models.py:GoalProgress`.

```mermaid
flowchart LR
  nGoalProgressTracker["GoalProgressTracker (L9-29)"]
  nGoalProgressTracker_track_progress -->|"evaluate_conditions"| t_nMilestoneEvaluatorMilestoneEvaluator_evaluate_conditions["MilestoneEvaluator.evaluate_conditions @systems/goal/tracker/milestones.py"]
  nGoalProgressTracker_track_progress -->|"calculate_percent"| t_nGoalProgressCalculatorGoalProgressCalculator_calculate_perce["GoalProgressCalculator.calculate_percent @systems/goal/tracker/progress.py"]
  nGoalProgressTracker_track_progress -->|"calculate_distance"| t_nErrorDistanceCalculatorErrorDistanceCalculator_calculate_dis["ErrorDistanceCalculator.calculate_distance @systems/goal/tracker/distance.py"]
  nGoalProgressTracker_track_progress -->|"GoalProgress"| t_nGoalProgressGoalProgress["GoalProgress @systems/goal/models.py"]
  i_nGoalSystem___init__systems_goal_system_py_83____systems_goal["GoalSystem.__init__"] --> nsystems_goal_tracker_tracker_py
  i_nGoalSystem_evaluate_goalssystems_goal_system_py_269____syste["GoalSystem.evaluate_goals"] --> nsystems_goal_tracker_tracker_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GoalProgressTracker.track_progress` L19 -> `MilestoneEvaluator.evaluate_conditions` [CALL/LIVE_WIRED]
1. `GoalProgressTracker.track_progress` L20 -> `GoalProgressCalculator.calculate_percent` [CALL/LIVE_WIRED]
1. `GoalProgressTracker.track_progress` L21 -> `ErrorDistanceCalculator.calculate_distance` [CALL/LIVE_WIRED]
1. `GoalProgressTracker.track_progress` L23 -> `GoalProgress` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Tracks and compiles goal progress by combining milestone status, percentage complete, and target error vectors.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/__init__.py:1-3` (verified length 3 lines, 81 bytes).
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

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/beliefs/resolver.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/beliefs/resolver.py:1-13` (verified length 13 lines, 645 bytes).
- Classes: `BeliefResolver` L4-13 (bases: IBeliefResolver, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x2 (e.g. `BeliefResolver`); `systems/identity/validation/belief_validator.py` x2 (e.g. `BeliefResolver`).

```mermaid
flowchart LR
  nBeliefResolver["BeliefResolver (L4-13)"]
  i_nIdentitySystem___init__systems_identity_system_py_81____syst["IdentitySystem.__init__"] --> nsystems_identity_beliefs_resolver_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_34["IdentitySystem.execute_pipeline"] --> nsystems_identity_beliefs_resolver_py
  i_nIdentityBeliefValidator___init__systems_identity_validation_["IdentityBeliefValidator.__init__"] --> nsystems_identity_beliefs_resolver_py
  i_nIdentityBeliefValidator_validate_beliefs_updatessystems_iden["IdentityBeliefValidator.validate_beliefs_updates"] --> nsystems_identity_beliefs_resolver_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Validates proposed belief weight variations against immutable constraints.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/budget/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/budget/manager.py:1-32` (verified length 32 lines, 1098 bytes).
- Classes: `IdentityBudgetManager` L5-32 (bases: object, 3 methods).
- Owned state: instance attributes `IdentityBudgetManager._config` L8
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x3 (e.g. `IdentityBudgetManager.__init__`); `systems/identity/budget/manager.py` x1 (e.g. `IdentityBudgetManager.estimate_ram_bytes`).

Outgoing callees/channels: `CALL IdentityBudgetManager.estimate_ram_bytes` x1.

Evidence lines: `systems/identity/budget/manager.py:18 -> systems/identity/budget/manager.py:IdentityBudgetManager.estimate_ram_bytes`.

```mermaid
flowchart LR
  nIdentityBudgetManager["IdentityBudgetManager (L5-32)"]
  nIdentityBudgetManager_evaluate_limits -->|"estimate_ram_bytes"| t_nIdentityBudgetManagerIdentityBudgetManager_estimate_ram_byte["IdentityBudgetManager.estimate_ram_bytes @systems/identity/budget/manager.py"]
  i_nIdentityBudgetManager_evaluate_limitssystems_identity_budget["IdentityBudgetManager.evaluate_limits"] --> nsystems_identity_budget_manager_py
  i_nIdentitySystem___init__systems_identity_system_py_74____syst["IdentitySystem.__init__"] --> nsystems_identity_budget_manager_py
  i_nIdentitySystem___init__systems_identity_system_py_74____syst["IdentitySystem.__init__"] --> nsystems_identity_budget_manager_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_44["IdentitySystem.execute_pipeline"] --> nsystems_identity_budget_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IdentityBudgetManager.evaluate_limits` L18 -> `IdentityBudgetManager.estimate_ram_bytes` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monitors CPU cycle time, RAM footprint, and returns degradation state suggestions.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/config.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/config.py:1-44` (verified length 44 lines, 1829 bytes).
- Classes: `IdentityConfig` L5-43 (bases: object, 2 methods).
- Owned state: instance attributes `IdentityConfig.max_drift_per_cycle` L34, `IdentityConfig.max_cumulative_drift` L36, `IdentityConfig.min_continuity_score` L39
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/config_loader.py` x2 (e.g. `IdentityConfig`).

```mermaid
flowchart LR
  nIdentityConfig["IdentityConfig (L5-43)"]
  i_nIdentityConfigLoader_load_configsystems_identity_config_load["IdentityConfigLoader.load_config"] --> nsystems_identity_config_py
  i_nIdentityConfigLoader_load_configsystems_identity_config_load["IdentityConfigLoader.load_config"] --> nsystems_identity_config_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Settings configuration for the Identity System.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityConfig.adapt_drift_limits` L23, `IdentityConfig.update_trait` L41.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/config_loader.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/config_loader.py:1-37` (verified length 37 lines, 1417 bytes).
- Classes: `IdentityConfigLoader` L4-37 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x1 (e.g. `IdentityConfigLoader.load_config`).

Outgoing callees/channels: `CALL IdentityConfig` x2.

Evidence lines: `systems/identity/config_loader.py:15 -> systems/identity/config.py:IdentityConfig`, `systems/identity/config_loader.py:37 -> systems/identity/config.py:IdentityConfig`.

```mermaid
flowchart LR
  nIdentityConfigLoader["IdentityConfigLoader (L4-37)"]
  nIdentityConfigLoader_load_config -->|"IdentityConfig"| t_nIdentityConfigIdentityConfig["IdentityConfig @systems/identity/config.py"]
  i_nIdentitySystem___init__systems_identity_system_py_68____syst["IdentitySystem.__init__"] --> nsystems_identity_config_loader_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IdentityConfigLoader.load_config` L15 -> `IdentityConfig` [CALL/LIVE_WIRED]
1. `IdentityConfigLoader.load_config` L37 -> `IdentityConfig` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Loads configuration options following the default -> runtime -> session -> emergency hierarchy.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/consistency/engine.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/consistency/engine.py:1-50` (verified length 50 lines, 2123 bytes).
- Classes: `ConsistencyEngine` L5-50 (bases: IIdentityConsistencyEngine, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x2 (e.g. `ConsistencyEngine`).

Outgoing callees/channels: `CALL IdentityConsistency` x1.

Evidence lines: `systems/identity/consistency/engine.py:46 -> systems/identity/models.py:IdentityConsistency`.

```mermaid
flowchart LR
  nConsistencyEngine["ConsistencyEngine (L5-50)"]
  nConsistencyEngine_evaluate_drift -->|"IdentityConsistency"| t_nIdentityConsistencyIdentityConsistency["IdentityConsistency @systems/identity/models.py"]
  i_nIdentitySystem___init__systems_identity_system_py_80____syst["IdentitySystem.__init__"] --> nsystems_identity_consistency_engine_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_36["IdentitySystem.execute_pipeline"] --> nsystems_identity_consistency_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConsistencyEngine.evaluate_drift` L46 -> `IdentityConsistency` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Consistency Engine measuring semantic distance drift score across execution cycles.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/constants/metadata.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/constants/metadata.py:1-16` (verified length 16 lines, 444 bytes).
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

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/core/creator_authenticator.py`

### Q1. WHAT IS IT?

Module docstring: *CreatorAuthenticator — Production-grade HMAC-SHA256 credential verification.  Authenticates incoming creator commands using a shared HMAC secret stored in the environment variable ULTRON_CREATOR_HMAC_*

- Path: `systems/identity/core/creator_authenticator.py:1-114` (verified length 114 lines, 4249 bytes).
- Classes: `CreatorAuthenticator` L34-114 (bases: object, 4 methods).
- Owned state: instance attributes `CreatorAuthenticator._secret` L41
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/relationships/manager.py` x3 (e.g. `CreatorAuthenticator.__init__`); `systems/identity/system.py` x3 (e.g. `CreatorAuthenticator.__init__`); `Runtime/network/ws_server.py` x2 (e.g. `CreatorAuthenticator.__init__`); `systems/identity/core/creator_authenticator.py` x1 (e.g. `CreatorAuthenticator._load_secret`).

Outgoing callees/channels: `CALL CreatorAuthenticator._load_secret` x1.

Evidence lines: `systems/identity/core/creator_authenticator.py:41 -> systems/identity/core/creator_authenticator.py:CreatorAuthenticator._load_secret`.

```mermaid
flowchart LR
  nCreatorAuthenticator["CreatorAuthenticator (L34-114)"]
  nCreatorAuthenticator___init__ -->|"_load_secret"| t_nCreatorAuthenticatorCreatorAuthenticator__load_secret["CreatorAuthenticator._load_secret @systems/identity/core/creator_authenticator.py"]
  i_nCreatorAuthenticator___init__systems_identity_core_creator_a["CreatorAuthenticator.__init__"] --> nsystems_identity_core_creator_authenticator_py
  i_nRelationshipManager___init__systems_identity_relationships_m["RelationshipManager.__init__"] --> nsystems_identity_core_creator_authenticator_py
  i_nRelationshipManager___init__systems_identity_relationships_m["RelationshipManager.__init__"] --> nsystems_identity_core_creator_authenticator_py
  i_nRelationshipManager_verify_creatorsystems_identity_relations["RelationshipManager.verify_creator"] --> nsystems_identity_core_creator_authenticator_py
  i_nIdentitySystem___init__systems_identity_system_py_79____syst["IdentitySystem.__init__"] --> nsystems_identity_core_creator_authenticator_py
  i_nIdentitySystem___init__systems_identity_system_py_79____syst["IdentitySystem.__init__"] --> nsystems_identity_core_creator_authenticator_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_40["IdentitySystem.execute_pipeline"] --> nsystems_identity_core_creator_authenticator_py
  i_nhandle_api_keys_updateRuntime_network_ws_server_py_171____sy["handle_api_keys_update"] --> nsystems_identity_core_creator_authenticator_py
  i_nhandle_api_keys_updateRuntime_network_ws_server_py_171____sy["handle_api_keys_update"] --> nsystems_identity_core_creator_authenticator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CreatorAuthenticator.__init__` L41 -> `CreatorAuthenticator._load_secret` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 65, 98)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *CreatorAuthenticator — Production-grade HMAC-SHA256 credential verification.  Authenticates incoming creator commands using a shared HMAC secret stored in the environment variable ULTRON_CREATOR_HMAC_*.
- [INFERRED] Class-level contract: *Validates the credentials token of incoming creator commands via HMAC-SHA256. The shared secret is loaded once from environment or config file at init time.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/identity/core/creator_authenticator.py:65, 98 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/identity/core/creator_authenticator.py:98 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 65,98); SWALLOWED_RETURN_DEFAULT(x1 @ 98).
- Dead callables in this file: `CreatorAuthenticator.generate_token` L102.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/core/identity_core.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/core/identity_core.py:1-17` (verified length 17 lines, 560 bytes).
- Classes: `IdentityCore` L4-17 (bases: object, 3 methods).
- Owned state: instance attributes `IdentityCore._lock` L7, `IdentityCore._profile` L8
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x3 (e.g. `IdentityCore.__init__`).

```mermaid
flowchart LR
  nIdentityCore["IdentityCore (L4-17)"]
  i_nIdentitySystem___init__systems_identity_system_py_203____sys["IdentitySystem.__init__"] --> nsystems_identity_core_identity_core_py
  i_nIdentitySystem___init__systems_identity_system_py_203____sys["IdentitySystem.__init__"] --> nsystems_identity_core_identity_core_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_42["IdentitySystem.execute_pipeline"] --> nsystems_identity_core_identity_core_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Internal repository of the active Self profile snapshots.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityCore.profile` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/evolution/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/evolution/manager.py:1-28` (verified length 28 lines, 1495 bytes).
- Classes: `EvolutionManager` L4-28 (bases: object, 2 methods).
- Owned state: instance attributes `EvolutionManager._max_cycle_drift` L7
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x2 (e.g. `EvolutionManager.__init__`).

```mermaid
flowchart LR
  nEvolutionManager["EvolutionManager (L4-28)"]
  i_nIdentitySystem___init__systems_identity_system_py_87____syst["IdentitySystem.__init__"] --> nsystems_identity_evolution_manager_py
  i_nIdentitySystem___init__systems_identity_system_py_87____syst["IdentitySystem.__init__"] --> nsystems_identity_evolution_manager_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Non-mutative proposal evaluator validating update metrics before commit approval.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `EvolutionManager.validate_evolution_proposal` L9.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/exceptions.py:1-19` (verified length 19 lines, 659 bytes).
- Classes: `IdentityError` L1-3 (bases: Exception, 0 methods); `IdentityDriftViolationError` L5-7 (bases: IdentityError, 0 methods); `AuthenticationFailedError` L9-11 (bases: IdentityError, 0 methods); `LockStateError` L13-15 (bases: IdentityError, 0 methods); `BeliefViolationError` L17-19 (bases: IdentityError, 0 methods).
- Owned state: module-level definitions only (5 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x4 (e.g. `BeliefViolationError`).

```mermaid
flowchart LR
  nIdentityError["IdentityError (L1-3)"]
  nIdentityDriftViolationError["IdentityDriftViolationError (L5-7)"]
  nAuthenticationFailedError["AuthenticationFailedError (L9-11)"]
  nLockStateError["LockStateError (L13-15)"]
  nBeliefViolationError["BeliefViolationError (L17-19)"]
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_36["IdentitySystem.execute_pipeline"] --> nsystems_identity_exceptions_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_37["IdentitySystem.execute_pipeline"] --> nsystems_identity_exceptions_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_38["IdentitySystem.execute_pipeline"] --> nsystems_identity_exceptions_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_40["IdentitySystem.execute_pipeline"] --> nsystems_identity_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception for all Identity subsystem errors.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/health/monitor.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/health/monitor.py:1-39` (verified length 39 lines, 1487 bytes).
- Classes: `IdentityHealthMonitor` L6-39 (bases: object, 3 methods).
- Owned state: instance attributes `IdentityHealthMonitor._tracker` L9, `IdentityHealthMonitor._lock` L10, `IdentityHealthMonitor._health_status` L11, `IdentityHealthMonitor._degradation_state` L12
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x5 (e.g. `IdentityHealthMonitor.__init__`).

Outgoing callees/channels: `CALL IdentityHealth` x1.

Evidence lines: `systems/identity/health/monitor.py:33 -> systems/identity/models.py:IdentityHealth`.

```mermaid
flowchart LR
  nIdentityHealthMonitor["IdentityHealthMonitor (L6-39)"]
  nIdentityHealthMonitor_get_health_report -->|"IdentityHealth"| t_nIdentityHealthIdentityHealth["IdentityHealth @systems/identity/models.py"]
  i_nIdentitySystem___init__systems_identity_system_py_73____syst["IdentitySystem.__init__"] --> nsystems_identity_health_monitor_py
  i_nIdentitySystem___init__systems_identity_system_py_73____syst["IdentitySystem.__init__"] --> nsystems_identity_health_monitor_py
  i_nIdentitySystem_initializesystems_identity_system_py_212____s["IdentitySystem.initialize"] --> nsystems_identity_health_monitor_py
  i_nIdentitySystem_get_health_statussystems_identity_system_py_2["IdentitySystem.get_health_status"] --> nsystems_identity_health_monitor_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_44["IdentitySystem.execute_pipeline"] --> nsystems_identity_health_monitor_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IdentityHealthMonitor.get_health_report` L33 -> `IdentityHealth` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 25, 29)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monitors real-time operational health and telemetry reports.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/identity/health/monitor.py:25, 29 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 25,29).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/history/backend.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/history/backend.py:1-30` (verified length 30 lines, 1015 bytes).
- Classes: `IdentityHistoryBackend` L6-30 (bases: object, 5 methods).
- Owned state: instance attributes `IdentityHistoryBackend._lock` L9, `IdentityHistoryBackend._capacity` L10, `IdentityHistoryBackend._buffer` L11
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x4 (e.g. `IdentityHistoryBackend.__init__`).

```mermaid
flowchart LR
  nIdentityHistoryBackend["IdentityHistoryBackend (L6-30)"]
  i_nIdentitySystem___init__systems_identity_system_py_75____syst["IdentitySystem.__init__"] --> nsystems_identity_history_backend_py
  i_nIdentitySystem___init__systems_identity_system_py_75____syst["IdentitySystem.__init__"] --> nsystems_identity_history_backend_py
  i_nIdentitySystem_shutdownsystems_identity_system_py_216____sys["IdentitySystem.shutdown"] --> nsystems_identity_history_backend_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_45["IdentitySystem.execute_pipeline"] --> nsystems_identity_history_backend_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Memory-bounded ring buffer backend for persisting identity state snapshots.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityHistoryBackend.fetch_snapshot` L17, `IdentityHistoryBackend.get_all_snapshots` L24.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/hooks/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/hooks/registry.py:1-33` (verified length 33 lines, 1292 bytes).
- Classes: `IdentityHooksRegistry` L5-33 (bases: object, 3 methods).
- Owned state: instance attributes `IdentityHooksRegistry._lock` L8, `IdentityHooksRegistry._hooks` L10
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x4 (e.g. `IdentityHooksRegistry.__init__`).

```mermaid
flowchart LR
  nIdentityHooksRegistry["IdentityHooksRegistry (L5-33)"]
  i_nIdentitySystem___init__systems_identity_system_py_76____syst["IdentitySystem.__init__"] --> nsystems_identity_hooks_registry_py
  i_nIdentitySystem___init__systems_identity_system_py_76____syst["IdentitySystem.__init__"] --> nsystems_identity_hooks_registry_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_39["IdentitySystem.execute_pipeline"] --> nsystems_identity_hooks_registry_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_46["IdentitySystem.execute_pipeline"] --> nsystems_identity_hooks_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (line 31)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages system callbacks/hooks thread-safely using Copy-on-Write logic.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/identity/hooks/registry.py:31 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/identity/hooks/registry.py:31 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 31); BROAD_EXCEPT(x1 @ 31).
- Dead callables in this file: `IdentityHooksRegistry.register` L15.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/interfaces.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/interfaces.py:1-48` (verified length 48 lines, 1646 bytes).
- Classes: `IIdentityConsistencyEngine` L10-18 (bases: ABC, 1 methods); `IBeliefResolver` L20-23 (bases: ABC, 1 methods); `ITraitManager` L25-28 (bases: ABC, 1 methods); `IPreferenceManager` L30-33 (bases: ABC, 1 methods); `IRelationshipManager` L35-38 (bases: ABC, 1 methods); `IRoleManager` L40-43 (bases: ABC, 1 methods); `ITrustManager` L45-48 (bases: ABC, 1 methods).
- Owned state: module-level definitions only (7 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIIdentityConsistencyEngine["IIdentityConsistencyEngine (L10-18)"]
  nIBeliefResolver["IBeliefResolver (L20-23)"]
  nITraitManager["ITraitManager (L25-28)"]
  nIPreferenceManager["IPreferenceManager (L30-33)"]
  nIRelationshipManager["IRelationshipManager (L35-38)"]
  nIRoleManager["IRoleManager (L40-43)"]
  nITrustManager["ITrustManager (L45-48)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 12 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/models.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/models.py:1-126` (verified length 126 lines, 3288 bytes).
- Classes: `IdentityLockState` L6-9 (bases: Enum, 0 methods); `IdentityInput` L12-18 (bases: object, 0 methods); `IdentityTrait` L21-25 (bases: object, 0 methods); `IdentityBelief` L28-32 (bases: object, 0 methods); `IdentityPreference` L35-43 (bases: object, 1 methods); `RelationshipProfile` L46-51 (bases: object, 0 methods); `RoleProfile` L54-58 (bases: object, 0 methods); `TrustProfile` L61-64 (bases: object, 0 methods); `IdentityProfile` L67-76 (bases: object, 0 methods); `IdentitySnapshot` L79-91 (bases: object, 0 methods); `IdentityConsistency` L94-97 (bases: object, 0 methods); `IdentityStatistics` L100-110 (bases: object, 0 methods).
- Owned state: module-level definitions only (14 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 33, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x19 (e.g. `IdentityTrait`); `systems/identity/serialization/deserializer.py` x7 (e.g. `IdentityTrait`); `systems/identity/consistency/engine.py` x1 (e.g. `IdentityConsistency`); `systems/identity/health/monitor.py` x1 (e.g. `IdentityHealth`); `systems/identity/preferences/manager.py` x1 (e.g. `IdentityPreference`); `systems/identity/roles/manager.py` x1 (e.g. `RoleProfile`); `systems/identity/statistics/tracker.py` x1 (e.g. `IdentityStatistics`); `systems/identity/traits/manager.py` x1 (e.g. `IdentityTrait`); `systems/self_modification/evolution_engine.py` x1 (e.g. `IdentityTrait`).

```mermaid
flowchart LR
  nIdentityLockState["IdentityLockState (L6-9)"]
  nIdentityInput["IdentityInput (L12-18)"]
  nIdentityTrait["IdentityTrait (L21-25)"]
  nIdentityBelief["IdentityBelief (L28-32)"]
  nIdentityPreference["IdentityPreference (L35-43)"]
  nRelationshipProfile["RelationshipProfile (L46-51)"]
  nRoleProfile["RoleProfile (L54-58)"]
  nTrustProfile["TrustProfile (L61-64)"]
  nIdentityProfile["IdentityProfile (L67-76)"]
  nIdentitySnapshot["IdentitySnapshot (L79-91)"]
  nIdentityConsistency["IdentityConsistency (L94-97)"]
  nIdentityStatistics["IdentityStatistics (L100-110)"]
  nIdentityHealth["IdentityHealth (L113-118)"]
  nIdentityResult["IdentityResult (L121-126)"]
  i_nConsistencyEngine_evaluate_driftsystems_identity_consistency["ConsistencyEngine.evaluate_drift"] --> nsystems_identity_models_py
  i_nIdentityHealthMonitor_get_health_reportsystems_identity_heal["IdentityHealthMonitor.get_health_report"] --> nsystems_identity_models_py
  i_nPreferenceManager_calculate_preferencessystems_identity_pref["PreferenceManager.calculate_preferences"] --> nsystems_identity_models_py
  i_nRoleManager_resolve_rolesystems_identity_roles_manager_py_11["RoleManager.resolve_role"] --> nsystems_identity_models_py
  i_nIdentityDeserializer_deserialize_profilesystems_identity_ser["IdentityDeserializer.deserialize_profile"] --> nsystems_identity_models_py
  i_nIdentityDeserializer_deserialize_profilesystems_identity_ser["IdentityDeserializer.deserialize_profile"] --> nsystems_identity_models_py
  i_nIdentityDeserializer_deserialize_profilesystems_identity_ser["IdentityDeserializer.deserialize_profile"] --> nsystems_identity_models_py
  i_nIdentityDeserializer_deserialize_profilesystems_identity_ser["IdentityDeserializer.deserialize_profile"] --> nsystems_identity_models_py
  i_nIdentityDeserializer_deserialize_profilesystems_identity_ser["IdentityDeserializer.deserialize_profile"] --> nsystems_identity_models_py
  i_nIdentityDeserializer_deserialize_profilesystems_identity_ser["IdentityDeserializer.deserialize_profile"] --> nsystems_identity_models_py
  i_nIdentityDeserializer_deserialize_profilesystems_identity_ser["IdentityDeserializer.deserialize_profile"] --> nsystems_identity_models_py
  i_nIdentityStatisticsTracker_compile_statisticssystems_identity["IdentityStatisticsTracker.compile_statistics"] --> nsystems_identity_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 33 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityPreference.value` L42.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/preferences/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/preferences/manager.py:1-21` (verified length 21 lines, 1024 bytes).
- Classes: `PreferenceManager` L5-21 (bases: IPreferenceManager, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x2 (e.g. `PreferenceManager`).

Outgoing callees/channels: `CALL IdentityPreference` x1.

Evidence lines: `systems/identity/preferences/manager.py:15 -> systems/identity/models.py:IdentityPreference`.

```mermaid
flowchart LR
  nPreferenceManager["PreferenceManager (L5-21)"]
  nPreferenceManager_calculate_preferences -->|"IdentityPreference"| t_nIdentityPreferenceIdentityPreference["IdentityPreference @systems/identity/models.py"]
  i_nIdentitySystem___init__systems_identity_system_py_83____syst["IdentitySystem.__init__"] --> nsystems_identity_preferences_manager_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_33["IdentitySystem.execute_pipeline"] --> nsystems_identity_preferences_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PreferenceManager.calculate_preferences` L15 -> `IdentityPreference` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Calculates context-dependent dynamic preference weights.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/registry.py:1-32` (verified length 32 lines, 1227 bytes).
- Classes: `IdentityRegistry` L6-32 (bases: object, 5 methods).
- Owned state: instance attributes `IdentityRegistry._lock` L9, `IdentityRegistry._lock_state` L10, `IdentityRegistry._capabilities` L11
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x3 (e.g. `IdentityRegistry.__init__`).

```mermaid
flowchart LR
  nIdentityRegistry["IdentityRegistry (L6-32)"]
  i_nIdentitySystem___init__systems_identity_system_py_69____syst["IdentitySystem.__init__"] --> nsystems_identity_registry_py
  i_nIdentitySystem___init__systems_identity_system_py_69____syst["IdentitySystem.__init__"] --> nsystems_identity_registry_py
  i_nIdentitySystem___init__systems_identity_system_py_204____sys["IdentitySystem.__init__"] --> nsystems_identity_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Core Registry tracking versions, capabilities, and locks states of the Identity System.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityRegistry.lock_state` L14, `IdentityRegistry.get_capabilities` L22, `IdentityRegistry.get_version_info` L26.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/relationships/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/relationships/manager.py:1-20` (verified length 20 lines, 1023 bytes).
- Classes: `RelationshipManager` L6-20 (bases: IRelationshipManager, 3 methods).
- Owned state: instance attributes `RelationshipManager.authenticator` L9
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x3 (e.g. `RelationshipManager.__init__`).

Outgoing callees/channels: `CALL CreatorAuthenticator.__init__` x1; `CALL CreatorAuthenticator` x1; `CALL CreatorAuthenticator.authenticate` x1.

Evidence lines: `systems/identity/relationships/manager.py:9 -> systems/identity/core/creator_authenticator.py:CreatorAuthenticator.__init__`, `systems/identity/relationships/manager.py:9 -> systems/identity/core/creator_authenticator.py:CreatorAuthenticator`, `systems/identity/relationships/manager.py:13 -> systems/identity/core/creator_authenticator.py:CreatorAuthenticator.authenticate`.

```mermaid
flowchart LR
  nRelationshipManager["RelationshipManager (L6-20)"]
  nRelationshipManager___init__ -->|"__init__"| t_nCreatorAuthenticatorCreatorAuthenticator___init__["CreatorAuthenticator.__init__ @systems/identity/core/creator_authenticator.py"]
  nRelationshipManager___init__ -->|"CreatorAuthenticator"| t_nCreatorAuthenticatorCreatorAuthenticator["CreatorAuthenticator @systems/identity/core/creator_authenticator.py"]
  nRelationshipManager_verify_creator -->|"authenticate"| t_nCreatorAuthenticatorCreatorAuthenticator_authenticate["CreatorAuthenticator.authenticate @systems/identity/core/creator_authenticator.py"]
  i_nIdentitySystem___init__systems_identity_system_py_85____syst["IdentitySystem.__init__"] --> nsystems_identity_relationships_manager_py
  i_nIdentitySystem___init__systems_identity_system_py_85____syst["IdentitySystem.__init__"] --> nsystems_identity_relationships_manager_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_35["IdentitySystem.execute_pipeline"] --> nsystems_identity_relationships_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RelationshipManager.__init__` L9 -> `CreatorAuthenticator.__init__` [CALL/LIVE_WIRED]
1. `RelationshipManager.__init__` L9 -> `CreatorAuthenticator` [CALL/LIVE_WIRED]
1. `RelationshipManager.verify_creator` L13 -> `CreatorAuthenticator.authenticate` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages verified entity relationships and protects immutable creator records.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `RelationshipManager.verify_creator` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/replay/manager.py`

### Q1. WHAT IS IT?

Module docstring: *ReplayManager — Production Identity Replay Engine.  Replays recorded IdentityInput sequences through the IdentitySystem pipeline to validate consistency, detect regressions, and verify state invariant*

- Path: `systems/identity/replay/manager.py:1-68` (verified length 68 lines, 2468 bytes).
- Classes: `ReplayManager` L20-68 (bases: object, 4 methods).
- Owned state: instance attributes `ReplayManager._replay_log` L27
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL IdentitySystem.__init__` x1; `CALL IdentitySystem` x1; `CALL IdentitySystem.execute_pipeline` x1.

Evidence lines: `systems/identity/replay/manager.py:43 -> Connector/identity_system.py:IdentitySystem.__init__`, `systems/identity/replay/manager.py:43 -> systems/identity/system.py:IdentitySystem`, `systems/identity/replay/manager.py:44 -> systems/identity/system.py:IdentitySystem.execute_pipeline`.

```mermaid
flowchart LR
  nReplayManager["ReplayManager (L20-68)"]
  nReplayManager_run_replay -.->|"__init__"| t_nIdentitySystemIdentitySystem___init__["IdentitySystem.__init__ @Connector/identity_system.py"]
  nReplayManager_run_replay -.->|"IdentitySystem"| t_nIdentitySystemIdentitySystem["IdentitySystem @systems/identity/system.py"]
  nReplayManager_run_replay -.->|"execute_pipeline"| t_nIdentitySystemIdentitySystem_execute_pipeline["IdentitySystem.execute_pipeline @systems/identity/system.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ReplayManager.run_replay` L43 -> `IdentitySystem.__init__` [CALL/CONDITIONAL]
1. `ReplayManager.run_replay` L43 -> `IdentitySystem` [CALL/CONDITIONAL]
1. `ReplayManager.run_replay` L44 -> `IdentitySystem.execute_pipeline` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 45)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ReplayManager — Production Identity Replay Engine.  Replays recorded IdentityInput sequences through the IdentitySystem pipeline to validate consistency, detect regressions, and verify state invariant*.
- [INFERRED] Class-level contract: *Identity Replay Engine — validates Identity pipeline consistency by re-running recorded IdentityInput events and comparing outputs.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/identity/replay/manager.py:45 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 45).
- Dead callables in this file: `ReplayManager.run_replay` L29, `ReplayManager.get_replay_log` L62, `ReplayManager.clear_log` L66.
- 3 conditional wire(s) fire only under feature/config guards: IdentitySystem.__init__, IdentitySystem, IdentitySystem.execute_pipeline.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/roles/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/roles/manager.py:1-17` (verified length 17 lines, 817 bytes).
- Classes: `RoleManager` L5-17 (bases: IRoleManager, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x2 (e.g. `RoleManager`).

Outgoing callees/channels: `CALL RoleProfile` x1.

Evidence lines: `systems/identity/roles/manager.py:11 -> systems/identity/models.py:RoleProfile`.

```mermaid
flowchart LR
  nRoleManager["RoleManager (L5-17)"]
  nRoleManager_resolve_role -->|"RoleProfile"| t_nRoleProfileRoleProfile["RoleProfile @systems/identity/models.py"]
  i_nIdentitySystem___init__systems_identity_system_py_84____syst["IdentitySystem.__init__"] --> nsystems_identity_roles_manager_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_34["IdentitySystem.execute_pipeline"] --> nsystems_identity_roles_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RoleManager.resolve_role` L11 -> `RoleProfile` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Asserts constraints and boundary policies mapping the active system role.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/self_store.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/self_store.py:1-475` (verified length 475 lines, 21436 bytes).
- Classes: `SelfStore` L55-474 (bases: object, 20 methods).
- Module functions: `_stringify_keys()` L21, `_serialize_payload()` L35, `_deserialize_payload()` L47.
- Owned state: instance attributes `SelfStore.db_path` L62, `SelfStore._lock` L63; SQLite handles ['_DB_PATH: pathlib.Path = _PROJECT_ROOT / "Runtime" / "core" / "self_identity.db"', 'conn = sqlite3.connect(str(self.db_path), timeout=10.0, check_same_thread=False)']
- Concurrency evidence: none detected
- In-edges: 36, out-edges: 48.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/self_store.py` x25 (e.g. `SelfStore._init_db`); `self.py` x11 (e.g. `SelfStore.__init__`).

Outgoing callees/channels: `CALL SelfStore._get_connection` x17; `DB_READ sqlite3.Cursor.execute` x12; `DB_WRITE sqlite3.Cursor.execute` x10; `CALL _serialize_payload` x3; `CALL _deserialize_payload` x2; `CALL SelfStore._init_db` x1; `DB_CONNECT sqlite3.connect` x1; `CALL SelfStore._migrate_from_legacy_json` x1; `CALL SelfStore.save_identity` x1.

Evidence lines: `systems/identity/self_store.py:64 -> systems/identity/self_store.py:SelfStore._init_db`, `systems/identity/self_store.py:68 -> external:sqlite3.connect`, `systems/identity/self_store.py:69 -> external:sqlite3.Cursor.execute`, `systems/identity/self_store.py:70 -> external:sqlite3.Cursor.execute`, `systems/identity/self_store.py:77 -> systems/identity/self_store.py:SelfStore._get_connection`, `systems/identity/self_store.py:139 -> systems/identity/self_store.py:SelfStore._migrate_from_legacy_json`, `systems/identity/self_store.py:147 -> systems/identity/self_store.py:SelfStore._get_connection`, `systems/identity/self_store.py:149 -> external:sqlite3.Cursor.execute`.

```mermaid
flowchart LR
  nSelfStore["SelfStore (L55-474)"]
  n_stringify_keys(["_stringify_keys() L21"])
  n_serialize_payload(["_serialize_payload() L35"])
  n_deserialize_payload(["_deserialize_payload() L47"])
  nSelfStore___init__ -->|"_init_db"| t_nSelfStoreSelfStore__init_db["SelfStore._init_db @systems/identity/self_store.py"]
  nSelfStore__get_connection -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nSelfStore__get_connection -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore__init_db -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore__init_db -.->|"_migrate_from_legacy_json"| t_nSelfStoreSelfStore__migrate_from_legacy_json["SelfStore._migrate_from_legacy_json @systems/identity/self_store.py"]
  nSelfStore_save_dynamic_trait -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_save_dynamic_trait -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_load_dynamic_traits -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_load_dynamic_traits -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore__migrate_from_legacy_json -.->|"save_identity"| t_nSelfStoreSelfStore_save_identity["SelfStore.save_identity @systems/identity/self_store.py"]
  nSelfStore_load_primary_identity -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_load_primary_identity -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_load_identity -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_load_identity -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_save_identity -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_save_identity -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_record_boot -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_record_boot -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_get_boot_history -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_get_boot_history -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_load_experiences -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_load_experiences -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_load_experiences -.->|"_deserialize_payload"| t_n_deserialize_payload_deserialize_payload["_deserialize_payload @systems/identity/self_store.py"]
  nSelfStore_append_experiences -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_append_experiences -.->|"_serialize_payload"| t_n_serialize_payload_serialize_payload["_serialize_payload @systems/identity/self_store.py"]
  nSelfStore_append_experiences -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_load_goals -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_load_goals -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_load_goals -.->|"_deserialize_payload"| t_n_deserialize_payload_deserialize_payload["_deserialize_payload @systems/identity/self_store.py"]
  nSelfStore_sync_goals -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_sync_goals -.->|"_serialize_payload"| t_n_serialize_payload_serialize_payload["_serialize_payload @systems/identity/self_store.py"]
  nSelfStore_sync_goals -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_clear_goals -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_clear_goals -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_get_bootstrap_version -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_get_bootstrap_version -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_set_bootstrap_version -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_set_bootstrap_version -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_save_capability -->|"_serialize_payload"| t_n_serialize_payload_serialize_payload["_serialize_payload @systems/identity/self_store.py"]
  nSelfStore_save_capability -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_save_capability -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSelfStore_get_capabilities -.->|"_get_connection"| t_nSelfStoreSelfStore__get_connection["SelfStore._get_connection @systems/identity/self_store.py"]
  nSelfStore_get_capabilities -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  i_nSelf___init__self_py_33____systems_identity_self_store_py_Se["Self.__init__"] --> nsystems_identity_self_store_py
  i_nSelf___init__self_py_33____systems_identity_self_store_py_Se["Self.__init__"] --> nsystems_identity_self_store_py
  i_nSelf___init__self_py_37____systems_identity_self_store_py_Se["Self.__init__"] --> nsystems_identity_self_store_py
  i_nSelf___init__self_py_64____systems_identity_self_store_py_Se["Self.__init__"] --> nsystems_identity_self_store_py
  i_nSelf___init__self_py_65____systems_identity_self_store_py_Se["Self.__init__"] --> nsystems_identity_self_store_py
  i_nSelf___init__self_py_70____systems_identity_self_store_py_Se["Self.__init__"] --> nsystems_identity_self_store_py
  i_nSelf_update_identityself_py_104____systems_identity_self_sto["Self.update_identity"] --> nsystems_identity_self_store_py
  i_nSelf_sync_goalsself_py_133____systems_identity_self_store_py["Self.sync_goals"] --> nsystems_identity_self_store_py
  i_nSelf_clear_goalsself_py_139____systems_identity_self_store_p["Self.clear_goals"] --> nsystems_identity_self_store_py
  i_nSelf__load_identity_from_diskself_py_159____systems_identity["Self._load_identity_from_disk"] --> nsystems_identity_self_store_py
  i_nSelf__save_to_diskself_py_188____systems_identity_self_store["Self._save_to_disk"] --> nsystems_identity_self_store_py
  i_nSelfStore___init__systems_identity_self_store_py_64____syste["SelfStore.__init__"] --> nsystems_identity_self_store_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SelfStore.__init__` L64 -> `SelfStore._init_db` [CALL/LIVE_WIRED]
1. `SelfStore._get_connection` L68 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `SelfStore._get_connection` L69 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SelfStore._get_connection` L70 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SelfStore._init_db` L77 -> `SelfStore._get_connection` [CALL/CONDITIONAL]
1. `SelfStore._init_db` L139 -> `SelfStore._migrate_from_legacy_json` [CALL/CONDITIONAL]
1. `SelfStore.save_dynamic_trait` L147 -> `SelfStore._get_connection` [CALL/CONDITIONAL]
1. `SelfStore.save_dynamic_trait` L149 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SelfStore.load_dynamic_traits` L166 -> `SelfStore._get_connection` [CALL/CONDITIONAL]
1. `SelfStore.load_dynamic_traits` L167 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SelfStore._migrate_from_legacy_json` L184 -> `SelfStore.save_identity` [CALL/CONDITIONAL]
1. `SelfStore.load_primary_identity` L204 -> `SelfStore._get_connection` [CALL/CONDITIONAL]
1. `SelfStore.load_primary_identity` L206 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SelfStore.load_identity` L222 -> `SelfStore._get_connection` [CALL/CONDITIONAL]

Error path: 25 handler(s) degrade silently (lines 42, 51, 140, 158, 171, 195, 214, 233, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *SQLite persistence engine for Self. Manages identity, experiences, goals, and boot history in self_identity.db. Guarantees ACID transactions, thread safety, and Reality Preservation.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 25 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 48 verified out-edge(s) and 36 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **BROAD_EXCEPT x20** at systems/identity/self_store.py:42, 51, 140, 158, 171, 195 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x5** at systems/identity/self_store.py:158, 214, 233, 255, 420 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x20 @ 42,51,140,158,171,195,214,233,255,271,287,306,340,358,394,405,420,439,459,472); SWALLOWED_RETURN_DEFAULT(x5 @ 158,214,233,255,420); SQLITE_HANDLE(x2 @ 17,68).
- Dead callables in this file: `SelfStore.save_dynamic_trait` L143, `SelfStore.load_dynamic_traits` L162, `SelfStore.get_boot_history` L274, `SelfStore.get_bootstrap_version` L410, `SelfStore.set_bootstrap_version` L424, `SelfStore.save_capability` L442, `SelfStore.get_capabilities` L462, `_stringify_keys` L21.
- 23 conditional wire(s) fire only under feature/config guards: SelfStore._get_connection, SelfStore._migrate_from_legacy_json, SelfStore._get_connection, SelfStore._get_connection, SelfStore.save_identity.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 8 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/serialization/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/serialization/__init__.py:1-4` (verified length 4 lines, 208 bytes).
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

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/serialization/deserializer.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/serialization/deserializer.py:1-69` (verified length 69 lines, 2660 bytes).
- Classes: `IdentityDeserializer` L8-69 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL IdentityTrait` x1; `CALL IdentityPreference` x1; `CALL IdentityBelief` x1; `CALL RoleProfile` x1; `CALL RelationshipProfile` x1; `CALL TrustProfile` x1; `CALL IdentityProfile` x1.

Evidence lines: `systems/identity/serialization/deserializer.py:13 -> systems/identity/models.py:IdentityTrait`, `systems/identity/serialization/deserializer.py:21 -> systems/identity/models.py:IdentityPreference`, `systems/identity/serialization/deserializer.py:29 -> systems/identity/models.py:IdentityBelief`, `systems/identity/serialization/deserializer.py:37 -> systems/identity/models.py:RoleProfile`, `systems/identity/serialization/deserializer.py:45 -> systems/identity/models.py:RelationshipProfile`, `systems/identity/serialization/deserializer.py:54 -> systems/identity/models.py:TrustProfile`, `systems/identity/serialization/deserializer.py:59 -> systems/identity/models.py:IdentityProfile`.

```mermaid
flowchart LR
  nIdentityDeserializer["IdentityDeserializer (L8-69)"]
  nIdentityDeserializer_deserialize_profile -->|"IdentityTrait"| t_nIdentityTraitIdentityTrait["IdentityTrait @systems/identity/models.py"]
  nIdentityDeserializer_deserialize_profile -->|"IdentityPreference"| t_nIdentityPreferenceIdentityPreference["IdentityPreference @systems/identity/models.py"]
  nIdentityDeserializer_deserialize_profile -->|"IdentityBelief"| t_nIdentityBeliefIdentityBelief["IdentityBelief @systems/identity/models.py"]
  nIdentityDeserializer_deserialize_profile -->|"RoleProfile"| t_nRoleProfileRoleProfile["RoleProfile @systems/identity/models.py"]
  nIdentityDeserializer_deserialize_profile -->|"RelationshipProfile"| t_nRelationshipProfileRelationshipProfile["RelationshipProfile @systems/identity/models.py"]
  nIdentityDeserializer_deserialize_profile -->|"TrustProfile"| t_nTrustProfileTrustProfile["TrustProfile @systems/identity/models.py"]
  nIdentityDeserializer_deserialize_profile -->|"IdentityProfile"| t_nIdentityProfileIdentityProfile["IdentityProfile @systems/identity/models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IdentityDeserializer.deserialize_profile` L13 -> `IdentityTrait` [CALL/LIVE_WIRED]
1. `IdentityDeserializer.deserialize_profile` L21 -> `IdentityPreference` [CALL/LIVE_WIRED]
1. `IdentityDeserializer.deserialize_profile` L29 -> `IdentityBelief` [CALL/LIVE_WIRED]
1. `IdentityDeserializer.deserialize_profile` L37 -> `RoleProfile` [CALL/LIVE_WIRED]
1. `IdentityDeserializer.deserialize_profile` L45 -> `RelationshipProfile` [CALL/LIVE_WIRED]
1. `IdentityDeserializer.deserialize_profile` L54 -> `TrustProfile` [CALL/LIVE_WIRED]
1. `IdentityDeserializer.deserialize_profile` L59 -> `IdentityProfile` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Deserializes dictionary formats back into canonical models.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 7 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityDeserializer.deserialize_profile` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/serialization/serializer.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/serialization/serializer.py:1-58` (verified length 58 lines, 2352 bytes).
- Classes: `IdentitySerializer` L4-58 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x1 (e.g. `IdentitySerializer.serialize_profile`).

```mermaid
flowchart LR
  nIdentitySerializer["IdentitySerializer (L4-58)"]
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_42["IdentitySystem.execute_pipeline"] --> nsystems_identity_serialization_serializer_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Serializes canonical models to dictionary formats for storage or CBOR/JSON conversion.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/statistics/tracker.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/statistics/tracker.py:1-63` (verified length 63 lines, 2355 bytes).
- Classes: `IdentityStatisticsTracker` L5-63 (bases: object, 9 methods).
- Owned state: instance attributes `IdentityStatisticsTracker._lock` L8, `IdentityStatisticsTracker._drift_count` L9, `IdentityStatisticsTracker._belief_conflict_count` L10, `IdentityStatisticsTracker._trust_change_count` L11, `IdentityStatisticsTracker._relationship_update_count` L12, `IdentityStatisticsTracker._latency_sum` L13, `IdentityStatisticsTracker._validation_count` L14, `IdentityStatisticsTracker._replay_count` L15, `IdentityStatisticsTracker._drift_violations` L16
- Concurrency evidence: none detected
- In-edges: 8, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x8 (e.g. `IdentityStatisticsTracker.__init__`).

Outgoing callees/channels: `CALL IdentityStatistics` x1.

Evidence lines: `systems/identity/statistics/tracker.py:52 -> systems/identity/models.py:IdentityStatistics`.

```mermaid
flowchart LR
  nIdentityStatisticsTracker["IdentityStatisticsTracker (L5-63)"]
  nIdentityStatisticsTracker_compile_statistics -->|"IdentityStatistics"| t_nIdentityStatisticsIdentityStatistics["IdentityStatistics @systems/identity/models.py"]
  i_nIdentitySystem___init__systems_identity_system_py_72____syst["IdentitySystem.__init__"] --> nsystems_identity_statistics_tracker_py
  i_nIdentitySystem___init__systems_identity_system_py_72____syst["IdentitySystem.__init__"] --> nsystems_identity_statistics_tracker_py
  i_nIdentitySystem_get_health_statussystems_identity_system_py_2["IdentitySystem.get_health_status"] --> nsystems_identity_statistics_tracker_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_32["IdentitySystem.execute_pipeline"] --> nsystems_identity_statistics_tracker_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_36["IdentitySystem.execute_pipeline"] --> nsystems_identity_statistics_tracker_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_37["IdentitySystem.execute_pipeline"] --> nsystems_identity_statistics_tracker_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_43["IdentitySystem.execute_pipeline"] --> nsystems_identity_statistics_tracker_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_47["IdentitySystem.execute_pipeline"] --> nsystems_identity_statistics_tracker_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IdentityStatisticsTracker.compile_statistics` L52 -> `IdentityStatistics` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe collector for operations and diagnostic telemetry metrics.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityStatisticsTracker.record_drift` L18, `IdentityStatisticsTracker.record_trust_change` L26, `IdentityStatisticsTracker.record_relationship_update` L30.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/system.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/system.py:1-487` (verified length 487 lines, 22893 bytes).
- Classes: `IdentitySystem` L53-487 (bases: IIdentitySystem, 8 methods).
- Owned state: instance attributes `IdentitySystem._name` L62, `IdentitySystem._lock` L63, `IdentitySystem.self_ref` L64, `IdentitySystem._profile_path` L65, `IdentitySystem.config` L68, `IdentitySystem.registry` L69, `IdentitySystem.statistics_tracker` L72, `IdentitySystem.health_monitor` L73, `IdentitySystem.budget_manager` L74, `IdentitySystem.history_backend` L75, `IdentitySystem.hooks_registry` L76, `IdentitySystem.authenticator` L79 (+12 more)
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 86.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/replay/manager.py` x2 (e.g. `IdentitySystem`); `systems/brain_builder.py` x1 (e.g. `IdentitySystem`); `systems/identity/system.py` x1 (e.g. `IdentitySystem.execute_pipeline`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `IdentitySystem`).

Outgoing callees/channels: `CALL IdentityBelief` x4; `CALL IdentityPreference` x3; `CALL IdentityResult` x3; `CALL RoleProfile` x2; `CALL IdentityProfile` x2; `CALL IdentityHealthMonitor.update_state` x2; `CALL IdentityDriftViolationError` x2; `CALL IdentityHooksRegistry.trigger` x2; `CALL IdentityStatisticsTracker.record_validation` x2; `CALL IdentityConfigLoader.load_config` x1; `CALL IdentityRegistry.__init__` x1; `CALL IdentityRegistry` x1.

Evidence lines: `systems/identity/system.py:68 -> systems/identity/config_loader.py:IdentityConfigLoader.load_config`, `systems/identity/system.py:69 -> systems/identity/registry.py:IdentityRegistry.__init__`, `systems/identity/system.py:69 -> systems/identity/registry.py:IdentityRegistry`, `systems/identity/system.py:72 -> systems/identity/statistics/tracker.py:IdentityStatisticsTracker.__init__`, `systems/identity/system.py:72 -> systems/identity/statistics/tracker.py:IdentityStatisticsTracker`, `systems/identity/system.py:73 -> systems/identity/health/monitor.py:IdentityHealthMonitor.__init__`, `systems/identity/system.py:73 -> systems/identity/health/monitor.py:IdentityHealthMonitor`, `systems/identity/system.py:74 -> systems/identity/budget/manager.py:IdentityBudgetManager.__init__`.

```mermaid
flowchart LR
  nIdentitySystem["IdentitySystem (L53-487)"]
  nIdentitySystem___init__ -->|"load_config"| t_nIdentityConfigLoaderIdentityConfigLoader_load_config["IdentityConfigLoader.load_config @systems/identity/config_loader.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityRegistryIdentityRegistry___init__["IdentityRegistry.__init__ @systems/identity/registry.py"]
  nIdentitySystem___init__ -->|"IdentityRegistry"| t_nIdentityRegistryIdentityRegistry["IdentityRegistry @systems/identity/registry.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityStatisticsTrackerIdentityStatisticsTracker___init__["IdentityStatisticsTracker.__init__ @systems/identity/statistics/tracker.py"]
  nIdentitySystem___init__ -->|"IdentityStatisticsTracker"| t_nIdentityStatisticsTrackerIdentityStatisticsTracker["IdentityStatisticsTracker @systems/identity/statistics/tracker.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityHealthMonitorIdentityHealthMonitor___init__["IdentityHealthMonitor.__init__ @systems/identity/health/monitor.py"]
  nIdentitySystem___init__ -->|"IdentityHealthMonitor"| t_nIdentityHealthMonitorIdentityHealthMonitor["IdentityHealthMonitor @systems/identity/health/monitor.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityBudgetManagerIdentityBudgetManager___init__["IdentityBudgetManager.__init__ @systems/identity/budget/manager.py"]
  nIdentitySystem___init__ -->|"IdentityBudgetManager"| t_nIdentityBudgetManagerIdentityBudgetManager["IdentityBudgetManager @systems/identity/budget/manager.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityHistoryBackendIdentityHistoryBackend___init__["IdentityHistoryBackend.__init__ @systems/identity/history/backend.py"]
  nIdentitySystem___init__ -->|"IdentityHistoryBackend"| t_nIdentityHistoryBackendIdentityHistoryBackend["IdentityHistoryBackend @systems/identity/history/backend.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityHooksRegistryIdentityHooksRegistry___init__["IdentityHooksRegistry.__init__ @systems/identity/hooks/registry.py"]
  nIdentitySystem___init__ -->|"IdentityHooksRegistry"| t_nIdentityHooksRegistryIdentityHooksRegistry["IdentityHooksRegistry @systems/identity/hooks/registry.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nCreatorAuthenticatorCreatorAuthenticator___init__["CreatorAuthenticator.__init__ @systems/identity/core/creator_authenticator.py"]
  nIdentitySystem___init__ -->|"CreatorAuthenticator"| t_nCreatorAuthenticatorCreatorAuthenticator["CreatorAuthenticator @systems/identity/core/creator_authenticator.py"]
  nIdentitySystem___init__ -->|"ConsistencyEngine"| t_nConsistencyEngineConsistencyEngine["ConsistencyEngine @systems/identity/consistency/engine.py"]
  nIdentitySystem___init__ -->|"BeliefResolver"| t_nBeliefResolverBeliefResolver["BeliefResolver @systems/identity/beliefs/resolver.py"]
  nIdentitySystem___init__ -->|"TraitManager"| t_nTraitManagerTraitManager["TraitManager @systems/identity/traits/manager.py"]
  nIdentitySystem___init__ -->|"PreferenceManager"| t_nPreferenceManagerPreferenceManager["PreferenceManager @systems/identity/preferences/manager.py"]
  nIdentitySystem___init__ -->|"RoleManager"| t_nRoleManagerRoleManager["RoleManager @systems/identity/roles/manager.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nRelationshipManagerRelationshipManager___init__["RelationshipManager.__init__ @systems/identity/relationships/manager.py"]
  nIdentitySystem___init__ -->|"RelationshipManager"| t_nRelationshipManagerRelationshipManager["RelationshipManager @systems/identity/relationships/manager.py"]
  nIdentitySystem___init__ -->|"TrustManager"| t_nTrustManagerTrustManager["TrustManager @systems/identity/trust/manager.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nEvolutionManagerEvolutionManager___init__["EvolutionManager.__init__ @systems/identity/evolution/manager.py"]
  nIdentitySystem___init__ -->|"EvolutionManager"| t_nEvolutionManagerEvolutionManager["EvolutionManager @systems/identity/evolution/manager.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityContinuityValidatorIdentityContinuityValidator___ini["IdentityContinuityValidator.__init__ @systems/identity/validation/continuity_validator.py"]
  nIdentitySystem___init__ -->|"IdentityContinuityValidator"| t_nIdentityContinuityValidatorIdentityContinuityValidator["IdentityContinuityValidator @systems/identity/validation/continuity_validator.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityDriftValidatorIdentityDriftValidator___init__["IdentityDriftValidator.__init__ @systems/identity/validation/drift_validator.py"]
  nIdentitySystem___init__ -->|"IdentityDriftValidator"| t_nIdentityDriftValidatorIdentityDriftValidator["IdentityDriftValidator @systems/identity/validation/drift_validator.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityBeliefValidatorIdentityBeliefValidator___init__["IdentityBeliefValidator.__init__ @systems/identity/validation/belief_validator.py"]
  nIdentitySystem___init__ -->|"IdentityBeliefValidator"| t_nIdentityBeliefValidatorIdentityBeliefValidator["IdentityBeliefValidator @systems/identity/validation/belief_validator.py"]
  nIdentitySystem___init__ -->|"IdentityTrait"| t_nIdentityTraitIdentityTrait["IdentityTrait @systems/identity/models.py"]
  nIdentitySystem___init__ -->|"IdentityPreference"| t_nIdentityPreferenceIdentityPreference["IdentityPreference @systems/identity/models.py"]
  nIdentitySystem___init__ -->|"IdentityBelief"| t_nIdentityBeliefIdentityBelief["IdentityBelief @systems/identity/models.py"]
  nIdentitySystem___init__ -->|"RoleProfile"| t_nRoleProfileRoleProfile["RoleProfile @systems/identity/models.py"]
  nIdentitySystem___init__ -->|"IdentityProfile"| t_nIdentityProfileIdentityProfile["IdentityProfile @systems/identity/models.py"]
  nIdentitySystem___init__ -->|"TrustProfile"| t_nTrustProfileTrustProfile["TrustProfile @systems/identity/models.py"]
  nIdentitySystem___init__ -->|"__init__"| t_nIdentityCoreIdentityCore___init__["IdentityCore.__init__ @systems/identity/core/identity_core.py"]
  nIdentitySystem___init__ -->|"IdentityCore"| t_nIdentityCoreIdentityCore["IdentityCore @systems/identity/core/identity_core.py"]
  nIdentitySystem___init__ -->|"set_lock_state"| t_nIdentityRegistryIdentityRegistry_set_lock_state["IdentityRegistry.set_lock_state @systems/identity/registry.py"]
  nIdentitySystem_initialize -->|"update_state"| t_nIdentityHealthMonitorIdentityHealthMonitor_update_state["IdentityHealthMonitor.update_state @systems/identity/health/monitor.py"]
  nIdentitySystem_shutdown -->|"clear"| t_nIdentityHistoryBackendIdentityHistoryBackend_clear["IdentityHistoryBackend.clear @systems/identity/history/backend.py"]
  nIdentitySystem_get_health_status -->|"get_health_report"| t_nIdentityHealthMonitorIdentityHealthMonitor_get_health_report["IdentityHealthMonitor.get_health_report @systems/identity/health/monitor.py"]
  nIdentitySystem_get_health_status -->|"compile_statistics"| t_nIdentityStatisticsTrackerIdentityStatisticsTracker_compile_s["IdentityStatisticsTracker.compile_statistics @systems/identity/statistics/tracker.py"]
  nIdentitySystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nIdentitySystem_verify_and_update -->|"IdentityInput"| t_nIdentityInputIdentityInput["IdentityInput @systems/identity/models.py"]
  nIdentitySystem_verify_and_update -->|"execute_pipeline"| t_nIdentitySystemIdentitySystem_execute_pipeline["IdentitySystem.execute_pipeline @systems/identity/system.py"]
  nIdentitySystem_verify_and_update -->|"SelfState"| t_nSelfStateSelfState["SelfState @models/cycle_models.py"]
  nIdentitySystem_execute_pipeline -.->|"record_replay"| t_nIdentityStatisticsTrackerIdentityStatisticsTracker_record_re["IdentityStatisticsTracker.record_replay @systems/identity/statistics/tracker.py"]
  nIdentitySystem_execute_pipeline -.->|"resolve_traits"| t_nTraitManagerTraitManager_resolve_traits["TraitManager.resolve_traits @systems/identity/traits/manager.py"]
  nIdentitySystem_execute_pipeline -.->|"calculate_preferences"| t_nPreferenceManagerPreferenceManager_calculate_preferences["PreferenceManager.calculate_preferences @systems/identity/preferences/manager.py"]
  nIdentitySystem_execute_pipeline -.->|"validate_belief"| t_nBeliefResolverBeliefResolver_validate_belief["BeliefResolver.validate_belief @systems/identity/beliefs/resolver.py"]
  nIdentitySystem_execute_pipeline -.->|"IdentityBelief"| t_nIdentityBeliefIdentityBelief["IdentityBelief @systems/identity/models.py"]
  nIdentitySystem_execute_pipeline -.->|"resolve_role"| t_nRoleManagerRoleManager_resolve_role["RoleManager.resolve_role @systems/identity/roles/manager.py"]
  nIdentitySystem_execute_pipeline -.->|"validate_creator_immutability"| t_nRelationshipManagerRelationshipManager_validate_creator_immu["RelationshipManager.validate_creator_immutability @systems/identity/relationships/manager.py"]
  nIdentitySystem_execute_pipeline -.->|"evaluate_drift"| t_nConsistencyEngineConsistencyEngine_evaluate_drift["ConsistencyEngine.evaluate_drift @systems/identity/consistency/engine.py"]
  nIdentitySystem_execute_pipeline -.->|"validate_beliefs_updates"| t_nIdentityBeliefValidatorIdentityBeliefValidator_validate_beli["IdentityBeliefValidator.validate_beliefs_updates @systems/identity/validation/belief_validator.py"]
  nIdentitySystem_execute_pipeline -.->|"record_belief_conflict"| t_nIdentityStatisticsTrackerIdentityStatisticsTracker_record_be["IdentityStatisticsTracker.record_belief_conflict @systems/identity/statistics/tracker.py"]
  nIdentitySystem_execute_pipeline -.->|"BeliefViolationError"| t_nBeliefViolationErrorBeliefViolationError["BeliefViolationError @systems/identity/exceptions.py"]
  nIdentitySystem_execute_pipeline -.->|"validate_drift"| t_nIdentityDriftValidatorIdentityDriftValidator_validate_drift["IdentityDriftValidator.validate_drift @systems/identity/validation/drift_validator.py"]
  nIdentitySystem_execute_pipeline -.->|"record_drift_violation"| t_nIdentityStatisticsTrackerIdentityStatisticsTracker_record_dr["IdentityStatisticsTracker.record_drift_violation @systems/identity/statistics/tracker.py"]
  nIdentitySystem_execute_pipeline -.->|"IdentityDriftViolationError"| t_nIdentityDriftViolationErrorIdentityDriftViolationError["IdentityDriftViolationError @systems/identity/exceptions.py"]
  nIdentitySystem_execute_pipeline -.->|"validate_continuity"| t_nIdentityContinuityValidatorIdentityContinuityValidator_valid["IdentityContinuityValidator.validate_continuity @systems/identity/validation/continuity_validator.py"]
  nIdentitySystem_execute_pipeline -.->|"IdentityResult"| t_nIdentityResultIdentityResult["IdentityResult @systems/identity/models.py"]
  nIdentitySystem_execute_pipeline -.->|"trigger"| t_nIdentityHooksRegistryIdentityHooksRegistry_trigger["IdentityHooksRegistry.trigger @systems/identity/hooks/registry.py"]
  nIdentitySystem_execute_pipeline -.->|"authenticate"| t_nCreatorAuthenticatorCreatorAuthenticator_authenticate["CreatorAuthenticator.authenticate @systems/identity/core/creator_authenticator.py"]
  nIdentitySystem_execute_pipeline -.->|"LockStateError"| t_nLockStateErrorLockStateError["LockStateError @systems/identity/exceptions.py"]
  nIdentitySystem_execute_pipeline -.->|"IdentityProfile"| t_nIdentityProfileIdentityProfile["IdentityProfile @systems/identity/models.py"]
  nIdentitySystem_execute_pipeline -.->|"update_profile"| t_nIdentityCoreIdentityCore_update_profile["IdentityCore.update_profile @systems/identity/core/identity_core.py"]
  nIdentitySystem_execute_pipeline -.->|"serialize_profile"| t_nIdentitySerializerIdentitySerializer_serialize_profile["IdentitySerializer.serialize_profile @systems/identity/serialization/serializer.py"]
  nIdentitySystem_execute_pipeline -.->|"record_validation"| t_nIdentityStatisticsTrackerIdentityStatisticsTracker_record_va["IdentityStatisticsTracker.record_validation @systems/identity/statistics/tracker.py"]
  nIdentitySystem_execute_pipeline -.->|"evaluate_limits"| t_nIdentityBudgetManagerIdentityBudgetManager_evaluate_limits["IdentityBudgetManager.evaluate_limits @systems/identity/budget/manager.py"]
  nIdentitySystem_execute_pipeline -.->|"update_state"| t_nIdentityHealthMonitorIdentityHealthMonitor_update_state["IdentityHealthMonitor.update_state @systems/identity/health/monitor.py"]
  nIdentitySystem_execute_pipeline -.->|"IdentitySnapshot"| t_nIdentitySnapshotIdentitySnapshot["IdentitySnapshot @systems/identity/models.py"]
  i_nSubsystemResolver_get_identity_systemsystems_brain_builder_p["SubsystemResolver.get_identity_system"] --> nsystems_identity_system_py
  i_nReplayManager_run_replaysystems_identity_replay_manager_py_4["ReplayManager.run_replay"] --> nsystems_identity_system_py
  i_nReplayManager_run_replaysystems_identity_replay_manager_py_4["ReplayManager.run_replay"] --> nsystems_identity_system_py
  i_nIdentitySystem_verify_and_updatesystems_identity_system_py_3["IdentitySystem.verify_and_update"] --> nsystems_identity_system_py
  i_nSubsystemResolver_get_identity_systemsystems_language_backup["SubsystemResolver.get_identity_system"] --> nsystems_identity_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IdentitySystem.__init__` L68 -> `IdentityConfigLoader.load_config` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L69 -> `IdentityRegistry.__init__` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L69 -> `IdentityRegistry` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L72 -> `IdentityStatisticsTracker.__init__` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L72 -> `IdentityStatisticsTracker` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L73 -> `IdentityHealthMonitor.__init__` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L73 -> `IdentityHealthMonitor` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L74 -> `IdentityBudgetManager.__init__` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L74 -> `IdentityBudgetManager` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L75 -> `IdentityHistoryBackend.__init__` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L75 -> `IdentityHistoryBackend` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L76 -> `IdentityHooksRegistry.__init__` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L76 -> `IdentityHooksRegistry` [CALL/LIVE_WIRED]
1. `IdentitySystem.__init__` L79 -> `CreatorAuthenticator.__init__` [CALL/LIVE_WIRED]

Error path: 7 handler(s) degrade silently (lines 112, 122, 144, 292, 433, 472)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Main Orchestrator executing the 10-stage Identity verification pipeline.*.
- [INFERRED] The file is a systems module wired through 47 in-scope import(s).
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 86 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at systems/identity/system.py:112, 122, 144, 292, 472, 433 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at systems/identity/system.py:144 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 112,122,144,292,472,433); SILENT_EXCEPT_PASS(x1 @ 144).
- Dead callables in this file: `IdentitySystem.name` L207, `IdentitySystem.initialize` L210, `IdentitySystem.get_health_status` L218, `IdentitySystem.audit_decision` L238, `IdentitySystem.verify_and_update` L278.
- 33 conditional wire(s) fire only under feature/config guards: IdentityStatisticsTracker.record_replay, TraitManager.resolve_traits, PreferenceManager.calculate_preferences, BeliefResolver.validate_belief, IdentityBelief.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/traits/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/traits/manager.py:1-28` (verified length 28 lines, 1324 bytes).
- Classes: `TraitManager` L5-28 (bases: ITraitManager, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x2 (e.g. `TraitManager`).

Outgoing callees/channels: `CALL IdentityTrait` x1.

Evidence lines: `systems/identity/traits/manager.py:22 -> systems/identity/models.py:IdentityTrait`.

```mermaid
flowchart LR
  nTraitManager["TraitManager (L5-28)"]
  nTraitManager_resolve_traits -->|"IdentityTrait"| t_nIdentityTraitIdentityTrait["IdentityTrait @systems/identity/models.py"]
  i_nIdentitySystem___init__systems_identity_system_py_82____syst["IdentitySystem.__init__"] --> nsystems_identity_traits_manager_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_33["IdentitySystem.execute_pipeline"] --> nsystems_identity_traits_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TraitManager.resolve_traits` L22 -> `IdentityTrait` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Resolves traits matrices over cycles.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/trust/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/trust/manager.py:1-13` (verified length 13 lines, 600 bytes).
- Classes: `TrustManager` L5-13 (bases: ITrustManager, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x1 (e.g. `TrustManager`).

```mermaid
flowchart LR
  nTrustManager["TrustManager (L5-13)"]
  i_nIdentitySystem___init__systems_identity_system_py_86____syst["IdentitySystem.__init__"] --> nsystems_identity_trust_manager_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Evaluates dynamic trust parameters and credentials clearance levels.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `TrustManager.evaluate_trust` L7.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/validation/belief_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/validation/belief_validator.py:1-20` (verified length 20 lines, 765 bytes).
- Classes: `IdentityBeliefValidator` L5-20 (bases: object, 2 methods).
- Owned state: instance attributes `IdentityBeliefValidator._resolver` L8
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x3 (e.g. `IdentityBeliefValidator.__init__`).

Outgoing callees/channels: `CALL BeliefResolver` x1; `CALL BeliefResolver.validate_belief` x1.

Evidence lines: `systems/identity/validation/belief_validator.py:8 -> systems/identity/beliefs/resolver.py:BeliefResolver`, `systems/identity/validation/belief_validator.py:18 -> systems/identity/beliefs/resolver.py:BeliefResolver.validate_belief`.

```mermaid
flowchart LR
  nIdentityBeliefValidator["IdentityBeliefValidator (L5-20)"]
  nIdentityBeliefValidator___init__ -->|"BeliefResolver"| t_nBeliefResolverBeliefResolver["BeliefResolver @systems/identity/beliefs/resolver.py"]
  nIdentityBeliefValidator_validate_beliefs_updates -->|"validate_belief"| t_nBeliefResolverBeliefResolver_validate_belief["BeliefResolver.validate_belief @systems/identity/beliefs/resolver.py"]
  i_nIdentitySystem___init__systems_identity_system_py_92____syst["IdentitySystem.__init__"] --> nsystems_identity_validation_belief_validator_py
  i_nIdentitySystem___init__systems_identity_system_py_92____syst["IdentitySystem.__init__"] --> nsystems_identity_validation_belief_validator_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_36["IdentitySystem.execute_pipeline"] --> nsystems_identity_validation_belief_validator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IdentityBeliefValidator.__init__` L8 -> `BeliefResolver` [CALL/LIVE_WIRED]
1. `IdentityBeliefValidator.validate_beliefs_updates` L18 -> `BeliefResolver.validate_belief` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Verifies proposed belief adjustments against immutable invariants.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/identity/validation/continuity_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/validation/continuity_validator.py:1-21` (verified length 21 lines, 888 bytes).
- Classes: `IdentityContinuityValidator` L3-21 (bases: object, 3 methods).
- Owned state: instance attributes `IdentityContinuityValidator._min_continuity_score` L6
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x3 (e.g. `IdentityContinuityValidator.__init__`).

```mermaid
flowchart LR
  nIdentityContinuityValidator["IdentityContinuityValidator (L3-21)"]
  i_nIdentitySystem___init__systems_identity_system_py_90____syst["IdentitySystem.__init__"] --> nsystems_identity_validation_continuity_validator_py
  i_nIdentitySystem___init__systems_identity_system_py_90____syst["IdentitySystem.__init__"] --> nsystems_identity_validation_continuity_validator_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_38["IdentitySystem.execute_pipeline"] --> nsystems_identity_validation_continuity_validator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Verifies self-continuity integrity signatures and identity uniqueness.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityContinuityValidator.set_min_continuity_score` L19.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/identity/validation/drift_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/identity/validation/drift_validator.py:1-15` (verified length 15 lines, 703 bytes).
- Classes: `IdentityDriftValidator` L4-15 (bases: object, 3 methods).
- Owned state: instance attributes `IdentityDriftValidator._max_drift_per_cycle` L7
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/identity/system.py` x3 (e.g. `IdentityDriftValidator.__init__`).

```mermaid
flowchart LR
  nIdentityDriftValidator["IdentityDriftValidator (L4-15)"]
  i_nIdentitySystem___init__systems_identity_system_py_91____syst["IdentitySystem.__init__"] --> nsystems_identity_validation_drift_validator_py
  i_nIdentitySystem___init__systems_identity_system_py_91____syst["IdentitySystem.__init__"] --> nsystems_identity_validation_drift_validator_py
  i_nIdentitySystem_execute_pipelinesystems_identity_system_py_37["IdentitySystem.execute_pipeline"] --> nsystems_identity_validation_drift_validator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Verifies that execution cycle drift scores remain within permitted bounds.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: goals as first-class World nodes with causal grounding, versus a separate goal store with status strings.
- Canon anchor: Laws 5, 8, 9, 17 (goal lifecycle, self continuity) (`04 §2 goals; 01 §4 Self vs Identity`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentityDriftValidator.set_max_drift` L13.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## Non-Python in-scope assets (C++ cores, YAML/JSON contracts)

These files are inside the mandated scope (`.cpp`, `.h`, core `.yaml/.json`). They carry no Python call graph, so wiring is proven by name reference from source instead.

### `systems/identity/storage/identity_profile.json`

**Q1. WHAT IS IT?** `systems/identity/storage/identity_profile.json:1-81` (2545 bytes, 81 lines). Declaration count: 62. Top declarations: key `self_id` L2, key `identity_signature` L3, key `name` L4, key `traits` L5, key `openness` L6, key `trait_id` L7, key `name` L8, key `value` L9, key `allowed_variance` L10, key `conscientiousness` L12, key `trait_id` L13, key `name` L14.

**Q2. HOW IS IT WIRED?** Referenced by name at `systems/identity/system.py:65`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["systems/identity/storage/identity_profile.json"]
  f -->|read| c["systems/identity/system.py"]
```

