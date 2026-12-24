# Slice `s04_systems_attention_causal_common` — Attention + Causal Reasoning + Common

**Files in slice:** 19 | **Lines:** 2985 | **Verified edges:** 143 | **Dead callables:** 51

**Canon anchor:** Laws 13, 14, 15 (attention arbitration, causality, error) — `02 §3 attention drivers; 03 §3 knowledge units`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/attention/__init__.py` | 7 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/attention/engines/biasing.py` | 72 | 3 | 0 | 0 | 3 | 2 | AST_FULL_SCAN |
| 3 | `systems/attention/engines/novelty.py` | 28 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 4 | `systems/attention/engines/priority.py` | 36 | 1 | 0 | 0 | 1 | 2 | AST_FULL_SCAN |
| 5 | `systems/attention/engines/saliency.py` | 14 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 6 | `systems/attention/exceptions.py` | 24 | 5 | 0 | 0 | 5 | 0 | AST_FULL_SCAN |
| 7 | `systems/attention/pipeline/budget.py` | 56 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 8 | `systems/attention/pipeline/decay.py` | 10 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 9 | `systems/attention/pipeline/interrupt.py` | 43 | 1 | 0 | 1 | 9 | 0 | AST_FULL_SCAN |
| 10 | `systems/attention/pipeline/metrics.py` | 100 | 1 | 0 | 1 | 11 | 0 | AST_FULL_SCAN |
| 11 | `systems/attention/pipeline/scheduler.py` | 25 | 1 | 0 | 0 | 5 | 0 | AST_FULL_SCAN |
| 12 | `systems/attention/pipeline/strategy.py` | 36 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 13 | `systems/attention/system.py` | 723 | 1 | 0 | 65 | 14 | 14 | AST_FULL_SCAN |
| 14 | `systems/causal_reasoning/__init__.py` | 35 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 15 | `systems/causal_reasoning/engine.py` | 1034 | 2 | 1 | 42 | 21 | 6 | AST_FULL_SCAN |
| 16 | `systems/causal_reasoning/graph.py` | 459 | 1 | 0 | 34 | 38 | 14 | AST_FULL_SCAN |
| 17 | `systems/causal_reasoning/models.py` | 219 | 10 | 0 | 0 | 12 | 4 | AST_FULL_SCAN |
| 18 | `systems/common/__init__.py` | 7 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 19 | `systems/common/resource_estimators.py` | 57 | 1 | 0 | 0 | 10 | 2 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_COGNITION -.-> nSG_CONTRACTS
```


---

## `systems/attention/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Attention System package initializer. Exports the primary AttentionSystem for external imports.*

- Path: `systems/attention/__init__.py:1-7` (verified length 7 lines, 188 bytes).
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

- [INFERRED] Stated intent: *Attention System package initializer. Exports the primary AttentionSystem for external imports.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/engines/biasing.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/engines/biasing.py:1-72` (verified length 72 lines, 2576 bytes).
- Classes: `GoalBiasEngine` L6-38 (bases: object, 1 methods); `IdentityBiasEngine` L41-56 (bases: object, 1 methods); `ContextFilter` L59-72 (bases: object, 1 methods).
- Owned state: module-level definitions only (3 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x3 (e.g. `GoalBiasEngine.score`).

```mermaid
flowchart LR
  nGoalBiasEngine["GoalBiasEngine (L6-38)"]
  nIdentityBiasEngine["IdentityBiasEngine (L41-56)"]
  nContextFilter["ContextFilter (L59-72)"]
  i_nAttentionSystem_tasksystems_attention_system_py_340____syste["AttentionSystem.task"] --> nsystems_attention_engines_biasing_py
  i_nAttentionSystem_tasksystems_attention_system_py_342____syste["AttentionSystem.task"] --> nsystems_attention_engines_biasing_py
  i_nAttentionSystem_tasksystems_attention_system_py_344____syste["AttentionSystem.task"] --> nsystems_attention_engines_biasing_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at systems/attention/engines/biasing.py:27, 38 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 27,38).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/engines/novelty.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/engines/novelty.py:1-28` (verified length 28 lines, 1020 bytes).
- Classes: `NoveltyDetector` L6-28 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x1 (e.g. `NoveltyDetector.score`).

```mermaid
flowchart LR
  nNoveltyDetector["NoveltyDetector (L6-28)"]
  i_nAttentionSystem_tasksystems_attention_system_py_336____syste["AttentionSystem.task"] --> nsystems_attention_engines_novelty_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/engines/priority.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/engines/priority.py:1-36` (verified length 36 lines, 1321 bytes).
- Classes: `PriorityEngine` L4-36 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x1 (e.g. `PriorityEngine.score`).

```mermaid
flowchart LR
  nPriorityEngine["PriorityEngine (L4-36)"]
  i_nAttentionSystem_tasksystems_attention_system_py_338____syste["AttentionSystem.task"] --> nsystems_attention_engines_priority_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (lines 24, 33)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x2** at systems/attention/engines/priority.py:24, 33 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x2 @ 24,33).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/engines/saliency.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/engines/saliency.py:1-14` (verified length 14 lines, 480 bytes).
- Classes: `SaliencyEngine` L4-14 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x1 (e.g. `SaliencyEngine.score`).

```mermaid
flowchart LR
  nSaliencyEngine["SaliencyEngine (L4-14)"]
  i_nAttentionSystem_tasksystems_attention_system_py_320____syste["AttentionSystem.task"] --> nsystems_attention_engines_saliency_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/exceptions.py:1-24` (verified length 24 lines, 684 bytes).
- Classes: `AttentionError` L1-3 (bases: Exception, 0 methods); `BudgetOverflowError` L6-8 (bases: AttentionError, 0 methods); `InterruptConflictError` L11-13 (bases: AttentionError, 0 methods); `InvalidContextError` L16-18 (bases: AttentionError, 0 methods); `AttentionPipelineError` L21-23 (bases: AttentionError, 0 methods).
- Owned state: module-level definitions only (5 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x4 (e.g. `InvalidContextError`); `systems/attention/pipeline/interrupt.py` x1 (e.g. `InterruptConflictError`).

```mermaid
flowchart LR
  nAttentionError["AttentionError (L1-3)"]
  nBudgetOverflowError["BudgetOverflowError (L6-8)"]
  nInterruptConflictError["InterruptConflictError (L11-13)"]
  nInvalidContextError["InvalidContextError (L16-18)"]
  nAttentionPipelineError["AttentionPipelineError (L21-23)"]
  i_nInterruptManager_push_checkpointsystems_attention_pipeline_i["InterruptManager.push_checkpoint"] --> nsystems_attention_exceptions_py
  i_nAttentionSystem_focussystems_attention_system_py_272____syst["AttentionSystem.focus"] --> nsystems_attention_exceptions_py
  i_nAttentionSystem_focussystems_attention_system_py_274____syst["AttentionSystem.focus"] --> nsystems_attention_exceptions_py
  i_nAttentionSystem_focussystems_attention_system_py_466____syst["AttentionSystem.focus"] --> nsystems_attention_exceptions_py
  i_nAttentionSystem_focussystems_attention_system_py_651____syst["AttentionSystem.focus"] --> nsystems_attention_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception class for all errors in the Attention System.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/pipeline/budget.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/pipeline/budget.py:1-56` (verified length 56 lines, 2018 bytes).
- Classes: `AttentionBudgetManager` L5-55 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x2 (e.g. `AttentionBudgetManager.calculate_starvation_boost`).

```mermaid
flowchart LR
  nAttentionBudgetManager["AttentionBudgetManager (L5-55)"]
  i_nAttentionSystem_focussystems_attention_system_py_381____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_budget_py
  i_nAttentionSystem_focussystems_attention_system_py_483____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_budget_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/pipeline/decay.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/pipeline/decay.py:1-10` (verified length 10 lines, 301 bytes).
- Classes: `AttentionDecayEngine` L3-10 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x1 (e.g. `AttentionDecayEngine.decay_score`).

```mermaid
flowchart LR
  nAttentionDecayEngine["AttentionDecayEngine (L3-10)"]
  i_nAttentionSystem_focussystems_attention_system_py_505____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_decay_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/pipeline/interrupt.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/pipeline/interrupt.py:1-43` (verified length 43 lines, 1515 bytes).
- Classes: `InterruptManager` L6-43 (bases: object, 6 methods).
- Owned state: instance attributes `InterruptManager._lock` L8, `InterruptManager._max_depth` L9, `InterruptManager._checkpoint_stack` L10
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x9 (e.g. `InterruptManager.__init__`).

Outgoing callees/channels: `CALL InterruptConflictError` x1.

Evidence lines: `systems/attention/pipeline/interrupt.py:19 -> systems/attention/exceptions.py:InterruptConflictError`.

```mermaid
flowchart LR
  nInterruptManager["InterruptManager (L6-43)"]
  nInterruptManager_push_checkpoint -->|"InterruptConflictError"| t_nInterruptConflictErrorInterruptConflictError["InterruptConflictError @systems/attention/exceptions.py"]
  i_nAttentionSystem___init__systems_attention_system_py_59____sy["AttentionSystem.__init__"] --> nsystems_attention_pipeline_interrupt_py
  i_nAttentionSystem___init__systems_attention_system_py_59____sy["AttentionSystem.__init__"] --> nsystems_attention_pipeline_interrupt_py
  i_nAttentionSystem_initializesystems_attention_system_py_127___["AttentionSystem.initialize"] --> nsystems_attention_pipeline_interrupt_py
  i_nAttentionSystem_resetsystems_attention_system_py_167____syst["AttentionSystem.reset"] --> nsystems_attention_pipeline_interrupt_py
  i_nAttentionSystem_focussystems_attention_system_py_286____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_interrupt_py
  i_nAttentionSystem_focussystems_attention_system_py_442____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_interrupt_py
  i_nAttentionSystem_focussystems_attention_system_py_462____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_interrupt_py
  i_nAttentionSystem_focussystems_attention_system_py_644____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_interrupt_py
  i_nAttentionSystem_focussystems_attention_system_py_646____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_interrupt_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `InterruptManager.push_checkpoint` L19 -> `InterruptConflictError` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `InterruptManager.stack_depth` L37.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/attention/pipeline/metrics.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/pipeline/metrics.py:1-100` (verified length 100 lines, 3957 bytes).
- Classes: `MetricsCollector` L5-99 (bases: object, 5 methods).
- Owned state: instance attributes `MetricsCollector._lock` L7, `MetricsCollector._cycle_latencies` L8, `MetricsCollector._average_latency` L9, `MetricsCollector._peak_latency` L10, `MetricsCollector._budget_utilization` L11, `MetricsCollector._interrupt_latency` L12, `MetricsCollector._switch_frequency` L13, `MetricsCollector._starvation_incidents` L14, `MetricsCollector._interrupt_count` L15, `MetricsCollector._cycle_count` L16, `MetricsCollector._switch_count` L17, `MetricsCollector._budget_usage` L18 (+1 more)
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x11 (e.g. `MetricsCollector.__init__`).

Outgoing callees/channels: `CALL AttentionMetrics` x1.

Evidence lines: `systems/attention/pipeline/metrics.py:71 -> models/cycle_models.py:AttentionMetrics`.

```mermaid
flowchart LR
  nMetricsCollector["MetricsCollector (L5-99)"]
  nMetricsCollector_get_snapshot -->|"AttentionMetrics"| t_nAttentionMetricsAttentionMetrics["AttentionMetrics @models/cycle_models.py"]
  i_nAttentionSystem___init__systems_attention_system_py_57____sy["AttentionSystem.__init__"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem___init__systems_attention_system_py_57____sy["AttentionSystem.__init__"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem_initializesystems_attention_system_py_126___["AttentionSystem.initialize"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem_resetsystems_attention_system_py_168____syst["AttentionSystem.reset"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem_export_debug_snapshotsystems_attention_syste["AttentionSystem.export_debug_snapshot"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem_focussystems_attention_system_py_287____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem_focussystems_attention_system_py_439____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem_focussystems_attention_system_py_581____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem_focussystems_attention_system_py_590____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem_focussystems_attention_system_py_647____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_metrics_py
  i_nAttentionSystem_get_health_statussystems_attention_system_py["AttentionSystem.get_health_status"] --> nsystems_attention_pipeline_metrics_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MetricsCollector.get_snapshot` L71 -> `AttentionMetrics` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/pipeline/scheduler.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/pipeline/scheduler.py:1-25` (verified length 25 lines, 921 bytes).
- Classes: `ParallelScheduler` L5-25 (bases: IScheduler, 3 methods).
- Owned state: instance attributes `ParallelScheduler._executor` L7, `ParallelScheduler._is_shutdown` L11
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x5 (e.g. `ParallelScheduler.shutdown`).

```mermaid
flowchart LR
  nParallelScheduler["ParallelScheduler (L5-25)"]
  i_nAttentionSystem_initializesystems_attention_system_py_120___["AttentionSystem.initialize"] --> nsystems_attention_pipeline_scheduler_py
  i_nAttentionSystem_initializesystems_attention_system_py_137___["AttentionSystem.initialize"] --> nsystems_attention_pipeline_scheduler_py
  i_nAttentionSystem_initializesystems_attention_system_py_137___["AttentionSystem.initialize"] --> nsystems_attention_pipeline_scheduler_py
  i_nAttentionSystem_shutdownsystems_attention_system_py_151____s["AttentionSystem.shutdown"] --> nsystems_attention_pipeline_scheduler_py
  i_nAttentionSystem_focussystems_attention_system_py_361____syst["AttentionSystem.focus"] --> nsystems_attention_pipeline_scheduler_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/attention/pipeline/strategy.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/pipeline/strategy.py:1-36` (verified length 36 lines, 1356 bytes).
- Classes: `WinnerTakeAllStrategy` L6-36 (bases: IFocusSelectionStrategy, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x1 (e.g. `WinnerTakeAllStrategy`).

```mermaid
flowchart LR
  nWinnerTakeAllStrategy["WinnerTakeAllStrategy (L6-36)"]
  i_nAttentionSystem___init__systems_attention_system_py_58____sy["AttentionSystem.__init__"] --> nsystems_attention_pipeline_strategy_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `WinnerTakeAllStrategy.select` L7.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/attention/system.py`

### Q1. WHAT IS IT?

- Path: `systems/attention/system.py:1-723` (verified length 723 lines, 36516 bytes).
- Classes: `AttentionSystem` L31-723 (bases: IAttentionSystem, 19 methods).
- Owned state: instance attributes `AttentionSystem._lock` L38, `AttentionSystem._state` L39, `AttentionSystem._config` L40, `AttentionSystem._debug_mode` L43, `AttentionSystem._ltm` L46, `AttentionSystem._active_focus_ids` L48, `AttentionSystem._active_focus_scores` L49, `AttentionSystem._novelty_seen_history` L52, `AttentionSystem._starvation_counters` L53, `AttentionSystem._scheduler` L56, `AttentionSystem._metrics_collector` L57, `AttentionSystem._strategy` L58 (+16 more)
- Concurrency evidence: none detected
- In-edges: 14, out-edges: 65.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/attention/system.py` x10 (e.g. `AttentionSystem._transition_to`); `systems/brain_builder.py` x2 (e.g. `AttentionSystem.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `AttentionSystem.__init__`).

Outgoing callees/channels: `CALL AttentionSystem._execute_hook_isolated` x6; `CALL MetricsCollector.get_snapshot` x5; `CALL AttentionSystem._transition_to` x4; `CALL AttentionConfig` x3; `CALL InterruptManager.clear` x3; `CALL InvalidContextError` x3; `CALL InvalidLifecycleTransitionError` x2; `CALL ParallelScheduler.shutdown` x2; `CALL MetricsCollector.reset` x2; `CALL InterruptManager.push_checkpoint` x2; `CALL MetricsCollector.__init__` x1; `CALL MetricsCollector` x1.

Evidence lines: `systems/attention/system.py:40 -> models/cycle_models.py:AttentionConfig`, `systems/attention/system.py:57 -> systems/attention/pipeline/metrics.py:MetricsCollector.__init__`, `systems/attention/system.py:57 -> systems/attention/pipeline/metrics.py:MetricsCollector`, `systems/attention/system.py:58 -> systems/attention/pipeline/strategy.py:WinnerTakeAllStrategy`, `systems/attention/system.py:59 -> systems/attention/pipeline/interrupt.py:InterruptManager.__init__`, `systems/attention/system.py:59 -> systems/attention/pipeline/interrupt.py:InterruptManager`, `systems/attention/system.py:75 -> models/cycle_models.py:AttentionPolicy`, `systems/attention/system.py:104 -> interfaces/system_interfaces.py:InvalidLifecycleTransitionError`.

```mermaid
flowchart LR
  nAttentionSystem["AttentionSystem (L31-723)"]
  nAttentionSystem___init__ -->|"AttentionConfig"| t_nAttentionConfigAttentionConfig["AttentionConfig @models/cycle_models.py"]
  nAttentionSystem___init__ -->|"__init__"| t_nMetricsCollectorMetricsCollector___init__["MetricsCollector.__init__ @systems/attention/pipeline/metrics.py"]
  nAttentionSystem___init__ -->|"MetricsCollector"| t_nMetricsCollectorMetricsCollector["MetricsCollector @systems/attention/pipeline/metrics.py"]
  nAttentionSystem___init__ -->|"WinnerTakeAllStrategy"| t_nWinnerTakeAllStrategyWinnerTakeAllStrategy["WinnerTakeAllStrategy @systems/attention/pipeline/strategy.py"]
  nAttentionSystem___init__ -->|"__init__"| t_nInterruptManagerInterruptManager___init__["InterruptManager.__init__ @systems/attention/pipeline/interrupt.py"]
  nAttentionSystem___init__ -->|"InterruptManager"| t_nInterruptManagerInterruptManager["InterruptManager @systems/attention/pipeline/interrupt.py"]
  nAttentionSystem___init__ -->|"AttentionPolicy"| t_nAttentionPolicyAttentionPolicy["AttentionPolicy @models/cycle_models.py"]
  nAttentionSystem__transition_to -->|"InvalidLifecycleTransitionError"| t_nInvalidLifecycleTransitionErrorInvalidLifecycleTransitionErr["InvalidLifecycleTransitionError @interfaces/system_interfaces.py"]
  nAttentionSystem_initialize -->|"InvalidLifecycleTransitionError"| t_nInvalidLifecycleTransitionErrorInvalidLifecycleTransitionErr["InvalidLifecycleTransitionError @interfaces/system_interfaces.py"]
  nAttentionSystem_initialize -->|"_transition_to"| t_nAttentionSystemAttentionSystem__transition_to["AttentionSystem._transition_to @systems/attention/system.py"]
  nAttentionSystem_initialize -.->|"shutdown"| t_nParallelSchedulerParallelScheduler_shutdown["ParallelScheduler.shutdown @systems/attention/pipeline/scheduler.py"]
  nAttentionSystem_initialize -->|"reset"| t_nMetricsCollectorMetricsCollector_reset["MetricsCollector.reset @systems/attention/pipeline/metrics.py"]
  nAttentionSystem_initialize -->|"clear"| t_nInterruptManagerInterruptManager_clear["InterruptManager.clear @systems/attention/pipeline/interrupt.py"]
  nAttentionSystem_initialize -->|"__init__"| t_nParallelSchedulerParallelScheduler___init__["ParallelScheduler.__init__ @systems/attention/pipeline/scheduler.py"]
  nAttentionSystem_initialize -->|"ParallelScheduler"| t_nParallelSchedulerParallelScheduler["ParallelScheduler @systems/attention/pipeline/scheduler.py"]
  nAttentionSystem_shutdown -->|"_transition_to"| t_nAttentionSystemAttentionSystem__transition_to["AttentionSystem._transition_to @systems/attention/system.py"]
  nAttentionSystem_shutdown -->|"shutdown"| t_nParallelSchedulerParallelScheduler_shutdown["ParallelScheduler.shutdown @systems/attention/pipeline/scheduler.py"]
  nAttentionSystem_reset -->|"clear"| t_nInterruptManagerInterruptManager_clear["InterruptManager.clear @systems/attention/pipeline/interrupt.py"]
  nAttentionSystem_reset -->|"reset"| t_nMetricsCollectorMetricsCollector_reset["MetricsCollector.reset @systems/attention/pipeline/metrics.py"]
  nAttentionSystem_reset -->|"AttentionConfig"| t_nAttentionConfigAttentionConfig["AttentionConfig @models/cycle_models.py"]
  nAttentionSystem_reset -->|"AttentionBudget"| t_nAttentionBudgetAttentionBudget["AttentionBudget @models/cycle_models.py"]
  nAttentionSystem_update_budget -->|"AttentionConfig"| t_nAttentionConfigAttentionConfig["AttentionConfig @models/cycle_models.py"]
  nAttentionSystem_get_state -->|"AttentionState"| t_nAttentionStateAttentionState["AttentionState @models/cycle_models.py"]
  nAttentionSystem_export_debug_snapshot -->|"get_snapshot"| t_nMetricsCollectorMetricsCollector_get_snapshot["MetricsCollector.get_snapshot @systems/attention/pipeline/metrics.py"]
  nAttentionSystem_focus -->|"_execute_hook_isolated"| t_nAttentionSystemAttentionSystem__execute_hook_isolated["AttentionSystem._execute_hook_isolated @systems/attention/system.py"]
  nAttentionSystem_focus -->|"InvalidContextError"| t_nInvalidContextErrorInvalidContextError["InvalidContextError @systems/attention/exceptions.py"]
  nAttentionSystem_focus -->|"get_stack_snapshot"| t_nInterruptManagerInterruptManager_get_stack_snapshot["InterruptManager.get_stack_snapshot @systems/attention/pipeline/interrupt.py"]
  nAttentionSystem_focus -->|"get_snapshot"| t_nMetricsCollectorMetricsCollector_get_snapshot["MetricsCollector.get_snapshot @systems/attention/pipeline/metrics.py"]
  nAttentionSystem_task -.->|"score"| t_nSaliencyEngineSaliencyEngine_score["SaliencyEngine.score @systems/attention/engines/saliency.py"]
  nAttentionSystem_task -.->|"score"| t_nNoveltyDetectorNoveltyDetector_score["NoveltyDetector.score @systems/attention/engines/novelty.py"]
  nAttentionSystem_task -.->|"score"| t_nPriorityEnginePriorityEngine_score["PriorityEngine.score @systems/attention/engines/priority.py"]
  nAttentionSystem_task -.->|"score"| t_nGoalBiasEngineGoalBiasEngine_score["GoalBiasEngine.score @systems/attention/engines/biasing.py"]
  nAttentionSystem_task -.->|"score"| t_nIdentityBiasEngineIdentityBiasEngine_score["IdentityBiasEngine.score @systems/attention/engines/biasing.py"]
  nAttentionSystem_task -.->|"score"| t_nContextFilterContextFilter_score["ContextFilter.score @systems/attention/engines/biasing.py"]
  nAttentionSystem_focus -.->|"schedule"| t_nParallelSchedulerParallelScheduler_schedule["ParallelScheduler.schedule @systems/attention/pipeline/scheduler.py"]
  nAttentionSystem_focus -.->|"calculate_starvation_boost"| t_nAttentionBudgetManagerAttentionBudgetManager_calculate_starv["AttentionBudgetManager.calculate_starvation_boost @systems/attention/pipeline/budget.py"]
  nAttentionSystem_focus -.->|"AttentionCandidate"| t_nAttentionCandidateAttentionCandidate["AttentionCandidate @models/cycle_models.py"]
  nAttentionSystem_focus -.->|"AttentionCheckpoint"| t_nAttentionCheckpointAttentionCheckpoint["AttentionCheckpoint @models/cycle_models.py"]
  nAttentionSystem_focus -.->|"push_checkpoint"| t_nInterruptManagerInterruptManager_push_checkpoint["InterruptManager.push_checkpoint @systems/attention/pipeline/interrupt.py"]
  nAttentionSystem_focus -.->|"InterruptEvent"| t_nInterruptEventInterruptEvent["InterruptEvent @models/cycle_models.py"]
  nAttentionSystem_focus -.->|"pop_checkpoint"| t_nInterruptManagerInterruptManager_pop_checkpoint["InterruptManager.pop_checkpoint @systems/attention/pipeline/interrupt.py"]
  nAttentionSystem_focus -.->|"enforce_effort_limit"| t_nAttentionBudgetManagerAttentionBudgetManager_enforce_effort_["AttentionBudgetManager.enforce_effort_limit @systems/attention/pipeline/budget.py"]
  nAttentionSystem_focus -.->|"select"| t_nIFocusSelectionStrategyIFocusSelectionStrategy_select["IFocusSelectionStrategy.select @interfaces/system_interfaces.py"]
  nAttentionSystem_focus -.->|"decay_score"| t_nAttentionDecayEngineAttentionDecayEngine_decay_score["AttentionDecayEngine.decay_score @systems/attention/pipeline/decay.py"]
  nAttentionSystem_focus -.->|"record_cycle"| t_nMetricsCollectorMetricsCollector_record_cycle["MetricsCollector.record_cycle @systems/attention/pipeline/metrics.py"]
  nAttentionSystem_focus -.->|"AttentionDecision"| t_nAttentionDecisionAttentionDecision["AttentionDecision @models/cycle_models.py"]
  nAttentionSystem_focus -.->|"AttentionTrace"| t_nAttentionTraceAttentionTrace["AttentionTrace @models/cycle_models.py"]
  nAttentionSystem_focus -.->|"FocusedInformation"| t_nFocusedInformationFocusedInformation["FocusedInformation @models/cycle_models.py"]
  nAttentionSystem_focus -.->|"clear"| t_nInterruptManagerInterruptManager_clear["InterruptManager.clear @systems/attention/pipeline/interrupt.py"]
  nAttentionSystem_focus -.->|"restore"| t_nMetricsCollectorMetricsCollector_restore["MetricsCollector.restore @systems/attention/pipeline/metrics.py"]
  nAttentionSystem_focus -.->|"AttentionPipelineError"| t_nAttentionPipelineErrorAttentionPipelineError["AttentionPipelineError @systems/attention/exceptions.py"]
  nAttentionSystem_get_health_status -->|"get_snapshot"| t_nMetricsCollectorMetricsCollector_get_snapshot["MetricsCollector.get_snapshot @systems/attention/pipeline/metrics.py"]
  nAttentionSystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  i_nSubsystemResolver_get_attention_systemsystems_brain_builder_["SubsystemResolver.get_attention_system"] --> nsystems_attention_system_py
  i_nSubsystemResolver_get_attention_systemsystems_brain_builder_["SubsystemResolver.get_attention_system"] --> nsystems_attention_system_py
  i_nAttentionSystem_initializesystems_attention_system_py_115___["AttentionSystem.initialize"] --> nsystems_attention_system_py
  i_nAttentionSystem_initializesystems_attention_system_py_139___["AttentionSystem.initialize"] --> nsystems_attention_system_py
  i_nAttentionSystem_shutdownsystems_attention_system_py_148____s["AttentionSystem.shutdown"] --> nsystems_attention_system_py
  i_nAttentionSystem_shutdownsystems_attention_system_py_154____s["AttentionSystem.shutdown"] --> nsystems_attention_system_py
  i_nAttentionSystem_focussystems_attention_system_py_265____syst["AttentionSystem.focus"] --> nsystems_attention_system_py
  i_nAttentionSystem_focussystems_attention_system_py_452____syst["AttentionSystem.focus"] --> nsystems_attention_system_py
  i_nAttentionSystem_focussystems_attention_system_py_456____syst["AttentionSystem.focus"] --> nsystems_attention_system_py
  i_nAttentionSystem_focussystems_attention_system_py_479____syst["AttentionSystem.focus"] --> nsystems_attention_system_py
  i_nAttentionSystem_focussystems_attention_system_py_606____syst["AttentionSystem.focus"] --> nsystems_attention_system_py
  i_nAttentionSystem_focussystems_attention_system_py_633____syst["AttentionSystem.focus"] --> nsystems_attention_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AttentionSystem.__init__` L40 -> `AttentionConfig` [CALL/LIVE_WIRED]
1. `AttentionSystem.__init__` L57 -> `MetricsCollector.__init__` [CALL/LIVE_WIRED]
1. `AttentionSystem.__init__` L57 -> `MetricsCollector` [CALL/LIVE_WIRED]
1. `AttentionSystem.__init__` L58 -> `WinnerTakeAllStrategy` [CALL/LIVE_WIRED]
1. `AttentionSystem.__init__` L59 -> `InterruptManager.__init__` [CALL/LIVE_WIRED]
1. `AttentionSystem.__init__` L59 -> `InterruptManager` [CALL/LIVE_WIRED]
1. `AttentionSystem.__init__` L75 -> `AttentionPolicy` [CALL/LIVE_WIRED]
1. `AttentionSystem._transition_to` L104 -> `InvalidLifecycleTransitionError` [CALL/LIVE_WIRED]
1. `AttentionSystem.initialize` L113 -> `InvalidLifecycleTransitionError` [CALL/LIVE_WIRED]
1. `AttentionSystem.initialize` L115 -> `AttentionSystem._transition_to` [CALL/LIVE_WIRED]
1. `AttentionSystem.initialize` L120 -> `ParallelScheduler.shutdown` [CALL/CONDITIONAL]
1. `AttentionSystem.initialize` L126 -> `MetricsCollector.reset` [CALL/LIVE_WIRED]
1. `AttentionSystem.initialize` L127 -> `InterruptManager.clear` [CALL/LIVE_WIRED]
1. `AttentionSystem.initialize` L137 -> `ParallelScheduler.__init__` [CALL/LIVE_WIRED]

Error path: 11 handler(s) degrade silently (lines 121, 250, 334, 637, 673)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Concrete implementation of the Attention System (Phase 4). Orchestrates filters, scoring, bias engines, decay, budgets, and interrupts. Enforces P0 lifecycle state machine, determinism, and boundaries*.
- [INFERRED] The file is a systems module wired through 36 in-scope import(s).
- [INFERRED] Its 11 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 65 verified out-edge(s) and 14 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- Violations found in this file:
- **BROAD_EXCEPT x7** at systems/attention/system.py:121, 250, 637, 334, 334, 334 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x4** at systems/attention/system.py:334, 334, 334, 673 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **DEFAULT_ZERO x3** at systems/attention/system.py:385, 405, 572 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x7 @ 121,250,637,334,334,334,673); SILENT_EXCEPT_PASS(x4 @ 334,334,334,673); DEFAULT_ZERO(x3 @ 385,405,572).
- Dead callables in this file: `AttentionSystem.name` L85, `AttentionSystem.state` L89, `AttentionSystem.initialize` L109, `AttentionSystem.reset` L157, `AttentionSystem.update_budget` L186, `AttentionSystem.get_state` L207, `AttentionSystem.register_hooks` L216, `AttentionSystem.export_debug_snapshot` L233, `AttentionSystem.focus` L253, `AttentionSystem.get_health_status` L655.
- 33 conditional wire(s) fire only under feature/config guards: ParallelScheduler.shutdown, SaliencyEngine.score, NoveltyDetector.score, PriorityEngine.score, GoalBiasEngine.score.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 15 dead callable(s) sit inside an otherwise live module.


---

## `systems/causal_reasoning/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Causal Reasoning System — Package Init  Exports:   CausalReasoningEngine  — Main engine (observe, predict, explain, learn)   CausalGraph            — Internal graph (direct access if needed)   CausalL*

- Path: `systems/causal_reasoning/__init__.py:1-35` (verified length 35 lines, 1047 bytes).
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

- [INFERRED] Stated intent: *Causal Reasoning System — Package Init  Exports:   CausalReasoningEngine  — Main engine (observe, predict, explain, learn)   CausalGraph            — Internal graph (direct access if needed)   CausalL*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/causal_reasoning/engine.py`

### Q1. WHAT IS IT?

Module docstring: *engine.py — CausalReasoningEngine (The Brain's "Agar-Toh" Machine)  Human Analogy: Jaise ek experienced doctor sochta hai: "Agar patient ko fever hai (cause) toh infection ho sakti hai (effect 1, 0.80*

- Path: `systems/causal_reasoning/engine.py:1-1034` (verified length 1034 lines, 47982 bytes).
- Classes: `_CoOccurrenceTracker` L95-183 (bases: object, 4 methods); `CausalReasoningEngine` L186-1033 (bases: ICognitiveSystem, 27 methods).
- Module functions: `register_bootstrap_link()` L75.
- Owned state: instance attributes `_CoOccurrenceTracker.min_evidence` L116, `_CoOccurrenceTracker.lift_threshold` L117, `_CoOccurrenceTracker._cycle_history` L118, `_CoOccurrenceTracker._cause_counts` L119, `_CoOccurrenceTracker._effect_counts` L120, `_CoOccurrenceTracker._pair_counts` L121, `_CoOccurrenceTracker._total_cycles` L122, `_CoOccurrenceTracker._discovered_links` L123, `_CoOccurrenceTracker._lock` L124, `CausalReasoningEngine._graph` L207, `CausalReasoningEngine._discovery_tracker` L208, `CausalReasoningEngine.preference_threshold` L209 (+7 more)
- Concurrency evidence: none detected
- In-edges: 21, out-edges: 42.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/causal_reasoning/engine.py` x15 (e.g. `_CoOccurrenceTracker.__init__`); `systems/brain_builder.py` x2 (e.g. `CausalReasoningEngine.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `CausalReasoningEngine.__init__`); `systems/executive/executive.py` x1 (e.g. `CausalReasoningEngine.__init__`); `systems/self_modification/evolution_engine.py` x1 (e.g. `register_bootstrap_link`).

Outgoing callees/channels: `CALL CausalGraph.observe_causation` x5; `CALL CausalReasoningEngine.observe_outcome` x5; `CALL CausalGraph.get_link` x3; `CALL CausalGraph.get_effects` x3; `CALL CausalReasoningEngine.predict_effects` x3; `CALL CausalGraph.load_links_from_sqlite` x2; `CALL CausalReasoningEngine.get_graph_stats` x2; `CALL CausalGraph.get_causes` x2; `CALL CausalGraph.do_surgery` x2; `CALL CausalGraph.__init__` x1; `CALL CausalGraph` x1; `CALL _CoOccurrenceTracker.__init__` x1.

Evidence lines: `systems/causal_reasoning/engine.py:207 -> systems/causal_reasoning/graph.py:CausalGraph.__init__`, `systems/causal_reasoning/engine.py:207 -> systems/causal_reasoning/graph.py:CausalGraph`, `systems/causal_reasoning/engine.py:208 -> systems/causal_reasoning/engine.py:_CoOccurrenceTracker.__init__`, `systems/causal_reasoning/engine.py:216 -> systems/causal_reasoning/graph.py:CausalGraph.load_links_from_sqlite`, `systems/causal_reasoning/engine.py:218 -> systems/causal_reasoning/engine.py:CausalReasoningEngine._seed_prior_knowledge`, `systems/causal_reasoning/engine.py:222 -> systems/causal_reasoning/graph.py:CausalGraph.total_link_count`, `systems/causal_reasoning/engine.py:251 -> systems/causal_reasoning/engine.py:_CoOccurrenceTracker.tune_thresholds`, `systems/causal_reasoning/engine.py:262 -> systems/causal_reasoning/graph.py:CausalGraph.load_links_from_sqlite`.

```mermaid
flowchart LR
  n_CoOccurrenceTracker["_CoOccurrenceTracker (L95-183)"]
  nCausalReasoningEngine["CausalReasoningEngine (L186-1033)"]
  nregister_bootstrap_link(["register_bootstrap_link() L75"])
  nCausalReasoningEngine___init__ -->|"__init__"| t_nCausalGraphCausalGraph___init__["CausalGraph.__init__ @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine___init__ -->|"CausalGraph"| t_nCausalGraphCausalGraph["CausalGraph @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine___init__ -->|"__init__"| t_n_CoOccurrenceTracker_CoOccurrenceTracker___init__["_CoOccurrenceTracker.__init__ @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine___init__ -->|"load_links_from_sqlite"| t_nCausalGraphCausalGraph_load_links_from_sqlite["CausalGraph.load_links_from_sqlite @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine___init__ -->|"_seed_prior_knowledge"| t_nCausalReasoningEngineCausalReasoningEngine__seed_prior_knowl["CausalReasoningEngine._seed_prior_knowledge @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine___init__ -->|"total_link_count"| t_nCausalGraphCausalGraph_total_link_count["CausalGraph.total_link_count @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_tune_reasoning_thresholds -.->|"tune_thresholds"| t_n_CoOccurrenceTracker_CoOccurrenceTracker_tune_thresholds["_CoOccurrenceTracker.tune_thresholds @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine_initialize -->|"load_links_from_sqlite"| t_nCausalGraphCausalGraph_load_links_from_sqlite["CausalGraph.load_links_from_sqlite @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nCausalReasoningEngine_get_health_status -->|"get_graph_stats"| t_nCausalReasoningEngineCausalReasoningEngine_get_graph_stats["CausalReasoningEngine.get_graph_stats @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine__seed_prior_knowledge -->|"observe_causation"| t_nCausalGraphCausalGraph_observe_causation["CausalGraph.observe_causation @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_observe_outcome -->|"observe_causation"| t_nCausalGraphCausalGraph_observe_causation["CausalGraph.observe_causation @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_observe_outcome -->|"record_cycle_events"| t_n_CoOccurrenceTracker_CoOccurrenceTracker_record_cycle_events["_CoOccurrenceTracker.record_cycle_events @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine_infer_transitive_link -->|"get_link"| t_nCausalGraphCausalGraph_get_link["CausalGraph.get_link @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_infer_transitive_link -->|"CausalLink"| t_nCausalLinkCausalLink["CausalLink @systems/causal_reasoning/models.py"]
  nCausalReasoningEngine_get_link -->|"get_link"| t_nCausalGraphCausalGraph_get_link["CausalGraph.get_link @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_predict_effects -->|"get_effects"| t_nCausalGraphCausalGraph_get_effects["CausalGraph.get_effects @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_predict_effects -->|"find_causal_chains"| t_nCausalGraphCausalGraph_find_causal_chains["CausalGraph.find_causal_chains @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_predict_effects -->|"CausalPrediction"| t_nCausalPredictionCausalPrediction["CausalPrediction @systems/causal_reasoning/models.py"]
  nCausalReasoningEngine_explain_cause -->|"get_causes"| t_nCausalGraphCausalGraph_get_causes["CausalGraph.get_causes @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_learn_from_prediction_error -->|"observe_causation"| t_nCausalGraphCausalGraph_observe_causation["CausalGraph.observe_causation @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_observe_action_outcome -->|"observe_outcome"| t_nCausalReasoningEngineCausalReasoningEngine_observe_outcome["CausalReasoningEngine.observe_outcome @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine_simulate_counterfactual -->|"predict_effects"| t_nCausalReasoningEngineCausalReasoningEngine_predict_effects["CausalReasoningEngine.predict_effects @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine_simulate_counterfactual -->|"CounterfactualResult"| t_nCounterfactualResultCounterfactualResult["CounterfactualResult @systems/causal_reasoning/models.py"]
  nCausalReasoningEngine_simulate_trajectory -->|"predict_effects"| t_nCausalReasoningEngineCausalReasoningEngine_predict_effects["CausalReasoningEngine.predict_effects @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine_get_graph_stats -->|"stats"| t_nCausalGraphCausalGraph_stats["CausalGraph.stats @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_run_maintenance -->|"apply_time_decay"| t_nCausalGraphCausalGraph_apply_time_decay["CausalGraph.apply_time_decay @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_run_maintenance -->|"get_graph_stats"| t_nCausalReasoningEngineCausalReasoningEngine_get_graph_stats["CausalReasoningEngine.get_graph_stats @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine_intervene -->|"get_causes"| t_nCausalGraphCausalGraph_get_causes["CausalGraph.get_causes @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_intervene -->|"do_surgery"| t_nCausalGraphCausalGraph_do_surgery["CausalGraph.do_surgery @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_deduce_transitive -->|"get_effects"| t_nCausalGraphCausalGraph_get_effects["CausalGraph.get_effects @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_synthesize_compound_rule -->|"deduce_transitive"| t_nCausalReasoningEngineCausalReasoningEngine_deduce_transitive["CausalReasoningEngine.deduce_transitive @systems/causal_reasoning/engine.py"]
  nCausalReasoningEngine_evaluate_observation -->|"get_effects"| t_nCausalGraphCausalGraph_get_effects["CausalGraph.get_effects @systems/causal_reasoning/graph.py"]
  nCausalReasoningEngine_evaluate_do_calculus -->|"do_surgery"| t_nCausalGraphCausalGraph_do_surgery["CausalGraph.do_surgery @systems/causal_reasoning/graph.py"]
  i_nSubsystemResolver_get_causal_reasoning_systemsystems_brain_b["SubsystemResolver.get_causal_reasoning_system"] --> nsystems_causal_reasoning_engine_py
  i_nSubsystemResolver_get_causal_reasoning_systemsystems_brain_b["SubsystemResolver.get_causal_reasoning_system"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine___init__systems_causal_reasoning_engin["CausalReasoningEngine.__init__"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine___init__systems_causal_reasoning_engin["CausalReasoningEngine.__init__"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine_tune_reasoning_thresholdssystems_causa["CausalReasoningEngine.tune_reasoning_thresholds"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine_get_health_statussystems_causal_reason["CausalReasoningEngine.get_health_status"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine_observe_outcomesystems_causal_reasonin["CausalReasoningEngine.observe_outcome"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine_observe_action_outcomesystems_causal_r["CausalReasoningEngine.observe_action_outcome"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine_observe_action_outcomesystems_causal_r["CausalReasoningEngine.observe_action_outcome"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine_observe_action_outcomesystems_causal_r["CausalReasoningEngine.observe_action_outcome"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine_observe_action_outcomesystems_causal_r["CausalReasoningEngine.observe_action_outcome"] --> nsystems_causal_reasoning_engine_py
  i_nCausalReasoningEngine_observe_action_outcomesystems_causal_r["CausalReasoningEngine.observe_action_outcome"] --> nsystems_causal_reasoning_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CausalReasoningEngine.__init__` L207 -> `CausalGraph.__init__` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.__init__` L207 -> `CausalGraph` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.__init__` L208 -> `_CoOccurrenceTracker.__init__` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.__init__` L216 -> `CausalGraph.load_links_from_sqlite` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.__init__` L218 -> `CausalReasoningEngine._seed_prior_knowledge` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.__init__` L222 -> `CausalGraph.total_link_count` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.tune_reasoning_thresholds` L251 -> `_CoOccurrenceTracker.tune_thresholds` [CALL/CONDITIONAL]
1. `CausalReasoningEngine.initialize` L262 -> `CausalGraph.load_links_from_sqlite` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.get_health_status` L277 -> `HealthStatus` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.get_health_status` L284 -> `CausalReasoningEngine.get_graph_stats` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine._seed_prior_knowledge` L293 -> `CausalGraph.observe_causation` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.observe_outcome` L336 -> `CausalGraph.observe_causation` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.observe_outcome` L349 -> `_CoOccurrenceTracker.record_cycle_events` [CALL/LIVE_WIRED]
1. `CausalReasoningEngine.observe_outcome` L351 -> `CausalGraph.observe_causation` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 274)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *engine.py — CausalReasoningEngine (The Brain's "Agar-Toh" Machine)  Human Analogy: Jaise ek experienced doctor sochta hai: "Agar patient ko fever hai (cause) toh infection ho sakti hai (effect 1, 0.80*.
- [INFERRED] Class-level contract: *Tracks event co-occurrences across a rolling window of cognitive cycles for automatic causal link discovery.  Mathematics:   P(B\|A) = count(A → B) / count(A)   P(B)   = count(B) / total_cycles   Lift*.
- [INFERRED] The file is a systems module wired through 13 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 42 verified out-edge(s) and 21 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- Violations found in this file:
- **DEFAULT_ZERO x5** at systems/causal_reasoning/engine.py:428, 960, 997, 1017, 1018 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **BROAD_EXCEPT x1** at systems/causal_reasoning/engine.py:274 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x5 @ 428,960,997,1017,1018); BROAD_EXCEPT(x1 @ 274).
- Dead callables in this file: `_CoOccurrenceTracker.total_discovered` L181, `CausalReasoningEngine.tune_reasoning_thresholds` L225, `CausalReasoningEngine.name` L254, `CausalReasoningEngine.graph` L258, `CausalReasoningEngine.initialize` L261, `CausalReasoningEngine.get_health_status` L269, `CausalReasoningEngine.infer_transitive_link` L368, `CausalReasoningEngine.get_link` L401, `CausalReasoningEngine.explain_cause` L479, `CausalReasoningEngine.learn_from_prediction_error` L503.
- 1 conditional wire(s) fire only under feature/config guards: _CoOccurrenceTracker.tune_thresholds.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 21 dead callable(s) sit inside an otherwise live module.


---

## `systems/causal_reasoning/graph.py`

### Q1. WHAT IS IT?

Module docstring: *graph.py — Causal Graph (The Brain's Cause-Effect Knowledge Store)  Human Analogy: Insaan ke dimag mein ek invisible network hota hai jo sab cheezon ke cause-effect relationships track karta hai. "Baa*

- Path: `systems/causal_reasoning/graph.py:1-459` (verified length 459 lines, 19613 bytes).
- Classes: `CausalGraph` L24-458 (bases: object, 20 methods).
- Owned state: instance attributes `CausalGraph.decay_threshold` L44, `CausalGraph._db_path` L45, `CausalGraph._adjacency` L47, `CausalGraph._reverse` L49, `CausalGraph._link_index` L51, `CausalGraph._lock` L52, `CausalGraph._total_links` L53; SQLite handles ['self._db_path = os.path.join(data_dir, "causal_memory.db")', 'with sqlite3.connect(self._db_path) as conn:']
- Concurrency evidence: none detected
- In-edges: 38, out-edges: 34.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/causal_reasoning/engine.py` x23 (e.g. `CausalGraph.__init__`); `systems/causal_reasoning/graph.py` x15 (e.g. `CausalGraph._insert_link_unlocked`).

Outgoing callees/channels: `DB_CONNECT sqlite3.connect` x4; `CALL CausalLink.key` x3; `CALL CausalGraph.save_link_to_sqlite` x3; `CALL CausalGraph.delete_link_from_sqlite` x3; `DB_WRITE sqlite3.Cursor.execute` x3; `DB_COMMIT sqlite3.Connection.commit` x3; `CALL CausalGraph._init_sqlite` x3; `CALL CausalLink` x3; `CALL CausalGraph._insert_link_unlocked` x2; `CALL CausalGraph._prune_weakest` x1; `DB_READ sqlite3.Cursor.execute` x1; `CALL CausalRelationType` x1.

Evidence lines: `systems/causal_reasoning/graph.py:74 -> systems/causal_reasoning/graph.py:CausalGraph._insert_link_unlocked`, `systems/causal_reasoning/graph.py:83 -> systems/causal_reasoning/models.py:CausalLink.key`, `systems/causal_reasoning/graph.py:89 -> systems/causal_reasoning/graph.py:CausalGraph.save_link_to_sqlite`, `systems/causal_reasoning/graph.py:94 -> systems/causal_reasoning/graph.py:CausalGraph._prune_weakest`, `systems/causal_reasoning/graph.py:105 -> systems/causal_reasoning/graph.py:CausalGraph.delete_link_from_sqlite`, `systems/causal_reasoning/graph.py:111 -> systems/causal_reasoning/graph.py:CausalGraph.save_link_to_sqlite`, `systems/causal_reasoning/graph.py:127 -> external:sqlite3.connect`, `systems/causal_reasoning/graph.py:128 -> external:sqlite3.Cursor.execute`.

```mermaid
flowchart LR
  nCausalGraph["CausalGraph (L24-458)"]
  nCausalGraph_add_link -->|"_insert_link_unlocked"| t_nCausalGraphCausalGraph__insert_link_unlocked["CausalGraph._insert_link_unlocked @systems/causal_reasoning/graph.py"]
  nCausalGraph__insert_link_unlocked -->|"key"| t_nCausalLinkCausalLink_key["CausalLink.key @systems/causal_reasoning/models.py"]
  nCausalGraph__insert_link_unlocked -->|"save_link_to_sqlite"| t_nCausalGraphCausalGraph_save_link_to_sqlite["CausalGraph.save_link_to_sqlite @systems/causal_reasoning/graph.py"]
  nCausalGraph__insert_link_unlocked -->|"_prune_weakest"| t_nCausalGraphCausalGraph__prune_weakest["CausalGraph._prune_weakest @systems/causal_reasoning/graph.py"]
  nCausalGraph__insert_link_unlocked -->|"delete_link_from_sqlite"| t_nCausalGraphCausalGraph_delete_link_from_sqlite["CausalGraph.delete_link_from_sqlite @systems/causal_reasoning/graph.py"]
  nCausalGraph__init_sqlite -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nCausalGraph__init_sqlite -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nCausalGraph__init_sqlite -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nCausalGraph_save_link_to_sqlite -->|"_init_sqlite"| t_nCausalGraphCausalGraph__init_sqlite["CausalGraph._init_sqlite @systems/causal_reasoning/graph.py"]
  nCausalGraph_save_link_to_sqlite -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nCausalGraph_save_link_to_sqlite -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nCausalGraph_save_link_to_sqlite -.->|"key"| t_nCausalLinkCausalLink_key["CausalLink.key @systems/causal_reasoning/models.py"]
  nCausalGraph_save_link_to_sqlite -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nCausalGraph_load_links_from_sqlite -->|"_init_sqlite"| t_nCausalGraphCausalGraph__init_sqlite["CausalGraph._init_sqlite @systems/causal_reasoning/graph.py"]
  nCausalGraph_load_links_from_sqlite -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nCausalGraph_load_links_from_sqlite -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nCausalGraph_load_links_from_sqlite -.->|"CausalRelationType"| t_nCausalRelationTypeCausalRelationType["CausalRelationType @systems/causal_reasoning/models.py"]
  nCausalGraph_load_links_from_sqlite -.->|"CausalLink"| t_nCausalLinkCausalLink["CausalLink @systems/causal_reasoning/models.py"]
  nCausalGraph_load_links_from_sqlite -.->|"key"| t_nCausalLinkCausalLink_key["CausalLink.key @systems/causal_reasoning/models.py"]
  nCausalGraph_observe_causation -->|"save_link_to_sqlite"| t_nCausalGraphCausalGraph_save_link_to_sqlite["CausalGraph.save_link_to_sqlite @systems/causal_reasoning/graph.py"]
  nCausalGraph_observe_causation -->|"CausalLink"| t_nCausalLinkCausalLink["CausalLink @systems/causal_reasoning/models.py"]
  nCausalGraph_observe_causation -->|"_insert_link_unlocked"| t_nCausalGraphCausalGraph__insert_link_unlocked["CausalGraph._insert_link_unlocked @systems/causal_reasoning/graph.py"]
  nCausalGraph_find_causal_chains -->|"get_effects"| t_nCausalGraphCausalGraph_get_effects["CausalGraph.get_effects @systems/causal_reasoning/graph.py"]
  nCausalGraph_find_causal_chains -->|"CausalChain"| t_nCausalChainCausalChain["CausalChain @systems/causal_reasoning/models.py"]
  nCausalGraph_delete_link_from_sqlite -->|"_init_sqlite"| t_nCausalGraphCausalGraph__init_sqlite["CausalGraph._init_sqlite @systems/causal_reasoning/graph.py"]
  nCausalGraph_delete_link_from_sqlite -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nCausalGraph_delete_link_from_sqlite -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nCausalGraph_delete_link_from_sqlite -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nCausalGraph__prune_weakest -->|"delete_link_from_sqlite"| t_nCausalGraphCausalGraph_delete_link_from_sqlite["CausalGraph.delete_link_from_sqlite @systems/causal_reasoning/graph.py"]
  nCausalGraph_apply_time_decay -->|"delete_link_from_sqlite"| t_nCausalGraphCausalGraph_delete_link_from_sqlite["CausalGraph.delete_link_from_sqlite @systems/causal_reasoning/graph.py"]
  nCausalGraph_decay_links -->|"apply_time_decay"| t_nCausalGraphCausalGraph_apply_time_decay["CausalGraph.apply_time_decay @systems/causal_reasoning/graph.py"]
  nCausalGraph_do_surgery -->|"__init__"| t_nCausalGraphCausalGraph___init__["CausalGraph.__init__ @systems/causal_reasoning/graph.py"]
  nCausalGraph_do_surgery -->|"CausalLink"| t_nCausalLinkCausalLink["CausalLink @systems/causal_reasoning/models.py"]
  i_nCausalReasoningEngine___init__systems_causal_reasoning_engin["CausalReasoningEngine.__init__"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine___init__systems_causal_reasoning_engin["CausalReasoningEngine.__init__"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine___init__systems_causal_reasoning_engin["CausalReasoningEngine.__init__"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine___init__systems_causal_reasoning_engin["CausalReasoningEngine.__init__"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine_initializesystems_causal_reasoning_eng["CausalReasoningEngine.initialize"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine__seed_prior_knowledgesystems_causal_re["CausalReasoningEngine._seed_prior_knowledge"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine_observe_outcomesystems_causal_reasonin["CausalReasoningEngine.observe_outcome"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine_observe_outcomesystems_causal_reasonin["CausalReasoningEngine.observe_outcome"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine_infer_transitive_linksystems_causal_re["CausalReasoningEngine.infer_transitive_link"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine_infer_transitive_linksystems_causal_re["CausalReasoningEngine.infer_transitive_link"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine_get_linksystems_causal_reasoning_engin["CausalReasoningEngine.get_link"] --> nsystems_causal_reasoning_graph_py
  i_nCausalReasoningEngine_predict_effectssystems_causal_reasonin["CausalReasoningEngine.predict_effects"] --> nsystems_causal_reasoning_graph_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CausalGraph.add_link` L74 -> `CausalGraph._insert_link_unlocked` [CALL/LIVE_WIRED]
1. `CausalGraph._insert_link_unlocked` L83 -> `CausalLink.key` [CALL/LIVE_WIRED]
1. `CausalGraph._insert_link_unlocked` L89 -> `CausalGraph.save_link_to_sqlite` [CALL/LIVE_WIRED]
1. `CausalGraph._insert_link_unlocked` L94 -> `CausalGraph._prune_weakest` [CALL/LIVE_WIRED]
1. `CausalGraph._insert_link_unlocked` L105 -> `CausalGraph.delete_link_from_sqlite` [CALL/LIVE_WIRED]
1. `CausalGraph._insert_link_unlocked` L111 -> `CausalGraph.save_link_to_sqlite` [CALL/LIVE_WIRED]
1. `CausalGraph._init_sqlite` L127 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `CausalGraph._init_sqlite` L128 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `CausalGraph._init_sqlite` L141 -> `sqlite3.Connection.commit` [DB_COMMIT/CONDITIONAL]
1. `CausalGraph.save_link_to_sqlite` L148 -> `CausalGraph._init_sqlite` [CALL/LIVE_WIRED]
1. `CausalGraph.save_link_to_sqlite` L151 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `CausalGraph.save_link_to_sqlite` L152 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `CausalGraph.save_link_to_sqlite` L163 -> `CausalLink.key` [CALL/CONDITIONAL]
1. `CausalGraph.save_link_to_sqlite` L167 -> `sqlite3.Connection.commit` [DB_COMMIT/CONDITIONAL]

Error path: 9 handler(s) degrade silently (lines 142, 168, 186, 211, 369)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *graph.py — Causal Graph (The Brain's Cause-Effect Knowledge Store)  Human Analogy: Insaan ke dimag mein ek invisible network hota hai jo sab cheezon ke cause-effect relationships track karta hai*.
- [INFERRED] Class-level contract: *Directed weighted graph of cause→effect relationships.  Design:   - adjacency[cause] = [CausalLink, ...] — outgoing causal edges   - reverse_adjacency[effect] = [cause, ...] — for "what caused this?" *.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 9 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 34 verified out-edge(s) and 38 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at systems/causal_reasoning/graph.py:142, 168, 211, 186, 369 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x4** at systems/causal_reasoning/graph.py:142, 168, 211, 369 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SQLITE_HANDLE(x5 @ 122,127,151,178,366); BROAD_EXCEPT(x5 @ 142,168,211,186,369); SILENT_EXCEPT_PASS(x4 @ 142,168,211,369).
- Dead callables in this file: `CausalGraph.tune_decay_threshold` L55, `CausalGraph.add_link` L64, `CausalGraph.get_all_labels` L348, `CausalGraph.decay_links` L416.
- 7 conditional wire(s) fire only under feature/config guards: sqlite3.Connection.commit, CausalLink.key, sqlite3.Connection.commit, CausalRelationType, CausalLink.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/causal_reasoning/models.py`

### Q1. WHAT IS IT?

Module docstring: *models.py — Causal Reasoning Data Models  All data structures for the Causal Reasoning Engine. Human Analogy: Jaise log "agar baarish hogi toh sadak geeli hogi" kehte hain — yahi causal structure: CAU*

- Path: `systems/causal_reasoning/models.py:1-219` (verified length 219 lines, 8619 bytes).
- Classes: `CausalStrengthEnum` L17-31 (bases: str,Enum, 1 methods); `CausalRelationType` L34-42 (bases: str,Enum, 0 methods); `CausalLink` L46-91 (bases: object, 4 methods); `CausalChain` L95-123 (bases: object, 4 methods); `CausalPrediction` L127-138 (bases: object, 0 methods); `CausalQuery` L142-147 (bases: object, 0 methods); `CounterfactualResult` L151-171 (bases: object, 0 methods); `Intervention` L175-181 (bases: object, 0 methods); `ExogenousVariable` L185-203 (bases: object, 1 methods); `StructuralEquation` L207-218 (bases: object, 1 methods).
- Owned state: instance attributes `CausalLink.last_activated` L76, `CausalLink.strength` L79, `CausalLink.confidence` L80, `CausalChain.total_strength` L111
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/causal_reasoning/graph.py` x8 (e.g. `CausalLink.key`); `systems/causal_reasoning/engine.py` x3 (e.g. `CausalLink`); `systems/self_modification/evolution_engine.py` x1 (e.g. `CausalRelationType`).

```mermaid
flowchart LR
  nCausalStrengthEnum["CausalStrengthEnum (L17-31)"]
  nCausalRelationType["CausalRelationType (L34-42)"]
  nCausalLink["CausalLink (L46-91)"]
  nCausalChain["CausalChain (L95-123)"]
  nCausalPrediction["CausalPrediction (L127-138)"]
  nCausalQuery["CausalQuery (L142-147)"]
  nCounterfactualResult["CounterfactualResult (L151-171)"]
  nIntervention["Intervention (L175-181)"]
  nExogenousVariable["ExogenousVariable (L185-203)"]
  nStructuralEquation["StructuralEquation (L207-218)"]
  i_nCausalReasoningEngine_infer_transitive_linksystems_causal_re["CausalReasoningEngine.infer_transitive_link"] --> nsystems_causal_reasoning_models_py
  i_nCausalReasoningEngine_predict_effectssystems_causal_reasonin["CausalReasoningEngine.predict_effects"] --> nsystems_causal_reasoning_models_py
  i_nCausalReasoningEngine_simulate_counterfactualsystems_causal_["CausalReasoningEngine.simulate_counterfactual"] --> nsystems_causal_reasoning_models_py
  i_nCausalGraph__insert_link_unlockedsystems_causal_reasoning_gr["CausalGraph._insert_link_unlocked"] --> nsystems_causal_reasoning_models_py
  i_nCausalGraph_save_link_to_sqlitesystems_causal_reasoning_grap["CausalGraph.save_link_to_sqlite"] --> nsystems_causal_reasoning_models_py
  i_nCausalGraph_load_links_from_sqlitesystems_causal_reasoning_g["CausalGraph.load_links_from_sqlite"] --> nsystems_causal_reasoning_models_py
  i_nCausalGraph_load_links_from_sqlitesystems_causal_reasoning_g["CausalGraph.load_links_from_sqlite"] --> nsystems_causal_reasoning_models_py
  i_nCausalGraph_load_links_from_sqlitesystems_causal_reasoning_g["CausalGraph.load_links_from_sqlite"] --> nsystems_causal_reasoning_models_py
  i_nCausalGraph_observe_causationsystems_causal_reasoning_graph_["CausalGraph.observe_causation"] --> nsystems_causal_reasoning_models_py
  i_nCausalGraph_find_causal_chainssystems_causal_reasoning_graph["CausalGraph.find_causal_chains"] --> nsystems_causal_reasoning_models_py
  i_nCausalGraph_do_surgerysystems_causal_reasoning_graph_py_448_["CausalGraph.do_surgery"] --> nsystems_causal_reasoning_models_py
  i_nExperienceEvolutionEngine_hydrate_subsystemssystems_self_mod["ExperienceEvolutionEngine.hydrate_subsystems"] --> nsystems_causal_reasoning_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *models.py — Causal Reasoning Data Models  All data structures for the Causal Reasoning Engine. Human Analogy: Jaise log "agar baarish hogi toh sadak geeli hogi" kehte hain — yahi causal structure: CAU*.
- [INFERRED] Class-level contract: *How reliably does the cause produce the effect?*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- Violations found in this file:
- **RANDOM_SYNTHETIC x2** at systems/causal_reasoning/models.py:197, 202 — generates synthetic values instead of reporting UNKNOWN (05 §3.6 zero mock fallbacks) (05 §3.6 (zero silent mock fallbacks))
- **DEFAULT_ZERO x2** at systems/causal_reasoning/models.py:199, 203 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: RANDOM_SYNTHETIC(x2 @ 197,202); DEFAULT_ZERO(x2 @ 199,203).
- Dead callables in this file: `CausalStrengthEnum.from_strength` L26, `CausalLink.strength_enum` L67, `CausalLink.reinforce` L70, `CausalLink.decay` L82, `CausalChain.root_cause` L114, `CausalChain.final_effect` L118, `CausalChain.length` L122, `ExogenousVariable.sample` L193, `StructuralEquation.evaluate` L216.

### Q7. CLEAN REDESIGN DISPOSITION

**REPLACE_FROM_FIRST_PRINCIPLES** — the file fabricates values or leaves contract paths unimplemented, so patching it would preserve the deception.


---

## `systems/common/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Cognitive Brain Engine — Systems Common Subsystem Package (v1.0)*

- Path: `systems/common/__init__.py:1-7` (verified length 7 lines, 183 bytes).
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

- [INFERRED] Stated intent: *Cognitive Brain Engine — Systems Common Subsystem Package (v1.0)*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/common/resource_estimators.py`

### Q1. WHAT IS IT?

Module docstring: *Cognitive Brain Engine — Shared System Resource Estimators (v1.0)  Canonical shared resource estimation utilities satisfying ADR-005 Anti-God-Folder criteria: 1. Stable domain concept (Process RSS mem*

- Path: `systems/common/resource_estimators.py:1-57` (verified length 57 lines, 2488 bytes).
- Classes: `RSSMemoryEstimator` L13-55 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/budget/manager.py` x1 (e.g. `RSSMemoryEstimator.estimate_rss`); `systems/decision/health/monitor.py` x1 (e.g. `RSSMemoryEstimator.estimate_rss`); `systems/learning/budget/budget_manager.py` x1 (e.g. `RSSMemoryEstimator.get_rss_bytes`); `systems/long_term_memory/system.py` x1 (e.g. `RSSMemoryEstimator.get_rss_bytes`); `systems/metacognition/engine.py` x1 (e.g. `RSSMemoryEstimator.get_rss_bytes`); `systems/perception/system.py` x1 (e.g. `RSSMemoryEstimator.get_rss_bytes`); `systems/prediction/system.py` x1 (e.g. `RSSMemoryEstimator.get_rss_bytes`); `systems/value/budget/budget_manager.py` x1 (e.g. `RSSMemoryEstimator.get_rss_bytes`); `systems/working_memory/system.py` x1 (e.g. `RSSMemoryEstimator.get_rss_bytes`); `systems/world_model/system.py` x1 (e.g. `RSSMemoryEstimator.get_rss_bytes`).

```mermaid
flowchart LR
  nRSSMemoryEstimator["RSSMemoryEstimator (L13-55)"]
  i_nDecisionBudgetManager_check_limitssystems_decision_budget_ma["DecisionBudgetManager.check_limits"] --> nsystems_common_resource_estimators_py
  i_nDecisionHealthMonitor_get_healthsystems_decision_health_moni["DecisionHealthMonitor.get_health"] --> nsystems_common_resource_estimators_py
  i_nLearningBudgetManager_estimate_ram_usagesystems_learning_bud["LearningBudgetManager.estimate_ram_usage"] --> nsystems_common_resource_estimators_py
  i_nLongTermMemorySystem_get_health_statussystems_long_term_memo["LongTermMemorySystem.get_health_status"] --> nsystems_common_resource_estimators_py
  i_nMetacognitionEngine_get_health_statussystems_metacognition_e["MetacognitionEngine.get_health_status"] --> nsystems_common_resource_estimators_py
  i_nPerceptionSystem_get_health_statussystems_perception_system_["PerceptionSystem.get_health_status"] --> nsystems_common_resource_estimators_py
  i_nPredictionSystem_get_health_statussystems_prediction_system_["PredictionSystem.get_health_status"] --> nsystems_common_resource_estimators_py
  i_nValueBudgetManager_estimate_ram_usagesystems_value_budget_bu["ValueBudgetManager.estimate_ram_usage"] --> nsystems_common_resource_estimators_py
  i_nWorkingMemorySystem_get_health_statussystems_working_memory_["WorkingMemorySystem.get_health_status"] --> nsystems_common_resource_estimators_py
  i_nWorldModelSystem_get_health_statussystems_world_model_system["WorldModelSystem.get_health_status"] --> nsystems_common_resource_estimators_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (line 48)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Cognitive Brain Engine — Shared System Resource Estimators (v1.0)  Canonical shared resource estimation utilities satisfying ADR-005 Anti-God-Folder criteria: 1*.
- [INFERRED] Class-level contract: *Cross-platform process Resident Set Size (RSS) memory estimator using native Win32/Linux OS APIs.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a learned salience model over World state, versus scored heuristic weights.
- Canon anchor: Laws 13, 14, 15 (attention arbitration, causality, error) (`02 §3 attention drivers; 03 §3 knowledge units`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/common/resource_estimators.py:48 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/common/resource_estimators.py:48 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 48); BROAD_EXCEPT(x1 @ 48).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.

