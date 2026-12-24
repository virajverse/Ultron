# Slice `s05_systems_decision_emotion` — Decision + Emotion

**Files in slice:** 48 | **Lines:** 4043 | **Verified edges:** 183 | **Dead callables:** 78

**Canon anchor:** Laws 8, 9, 18 (decision inside World, bounded deliberation) — `04 §3-4 value, commitment regimes`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/decision/__init__.py` | 14 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/decision/abstractions/__init__.py` | 13 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 3 | `systems/decision/abstractions/budget_manager.py` | 9 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 4 | `systems/decision/abstractions/history_backend.py` | 14 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 5 | `systems/decision/abstractions/hook_registry.py` | 10 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 6 | `systems/decision/abstractions/statistics.py` | 9 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 7 | `systems/decision/analysis/candidate_generator.py` | 123 | 1 | 0 | 4 | 0 | 0 | AST_FULL_SCAN |
| 8 | `systems/decision/analysis/confidence_calculator.py` | 62 | 3 | 0 | 1 | 4 | 0 | AST_FULL_SCAN |
| 9 | `systems/decision/analysis/explanation_generator.py` | 86 | 1 | 0 | 3 | 0 | 0 | AST_FULL_SCAN |
| 10 | `systems/decision/analysis/opportunity_analyzer.py` | 26 | 1 | 0 | 0 | 2 | 1 | AST_FULL_SCAN |
| 11 | `systems/decision/analysis/risk_analyzer.py` | 50 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 12 | `systems/decision/analysis/tradeoff_analyzer.py` | 23 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 13 | `systems/decision/budget/manager.py` | 82 | 2 | 0 | 1 | 0 | 0 | AST_FULL_SCAN |
| 14 | `systems/decision/config.py` | 24 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 15 | `systems/decision/config_loader.py` | 106 | 1 | 0 | 2 | 0 | 1 | AST_FULL_SCAN |
| 16 | `systems/decision/evidence/__init__.py` | 4 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 17 | `systems/decision/evidence/learned_evidence_resolver.py` | 319 | 1 | 0 | 12 | 5 | 7 | AST_FULL_SCAN |
| 18 | `systems/decision/exceptions.py` | 41 | 10 | 0 | 0 | 9 | 0 | AST_FULL_SCAN |
| 19 | `systems/decision/factory.py` | 90 | 1 | 0 | 2 | 14 | 0 | AST_FULL_SCAN |
| 20 | `systems/decision/health/monitor.py` | 65 | 1 | 0 | 8 | 0 | 0 | AST_FULL_SCAN |
| 21 | `systems/decision/history/backend.py` | 276 | 4 | 0 | 23 | 2 | 11 | AST_FULL_SCAN |
| 22 | `systems/decision/hooks/registry.py` | 70 | 1 | 0 | 2 | 2 | 1 | AST_FULL_SCAN |
| 23 | `systems/decision/interfaces.py` | 115 | 12 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 24 | `systems/decision/mapper.py` | 29 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 25 | `systems/decision/metrics/metrics.py` | 40 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 26 | `systems/decision/metrics/telemetry.py` | 31 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 27 | `systems/decision/models.py` | 279 | 13 | 1 | 13 | 62 | 0 | AST_FULL_SCAN |
| 28 | `systems/decision/ranking/ranker.py` | 104 | 1 | 0 | 4 | 2 | 2 | AST_FULL_SCAN |
| 29 | `systems/decision/ranking/scorer.py` | 100 | 1 | 0 | 17 | 0 | 0 | AST_FULL_SCAN |
| 30 | `systems/decision/ranking/tie_breaker.py` | 22 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 31 | `systems/decision/registry.py` | 51 | 1 | 0 | 2 | 2 | 0 | AST_FULL_SCAN |
| 32 | `systems/decision/replay.py` | 78 | 1 | 0 | 6 | 0 | 0 | AST_FULL_SCAN |
| 33 | `systems/decision/serialization/deserializer.py` | 87 | 1 | 2 | 6 | 7 | 0 | AST_FULL_SCAN |
| 34 | `systems/decision/serialization/migration.py` | 34 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 35 | `systems/decision/serialization/serializer.py` | 64 | 1 | 1 | 0 | 4 | 0 | AST_FULL_SCAN |
| 36 | `systems/decision/statistics/tracker.py` | 80 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 37 | `systems/decision/system.py` | 397 | 1 | 0 | 32 | 4 | 2 | AST_FULL_SCAN |
| 38 | `systems/decision/validation/constraint_validator.py` | 43 | 1 | 0 | 0 | 4 | 1 | AST_FULL_SCAN |
| 39 | `systems/decision/validation/policy_validator.py` | 41 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 40 | `systems/decision/validation/validators.py` | 62 | 1 | 0 | 7 | 0 | 0 | AST_FULL_SCAN |
| 41 | `systems/emotion/__init__.py` | 18 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 42 | `systems/emotion/config.py` | 80 | 1 | 0 | 3 | 1 | 0 | AST_FULL_SCAN |
| 43 | `systems/emotion/core/empathy_mirror.py` | 193 | 1 | 0 | 8 | 6 | 7 | AST_FULL_SCAN |
| 44 | `systems/emotion/core/plutchik_wheel.py` | 108 | 1 | 0 | 1 | 6 | 3 | AST_FULL_SCAN |
| 45 | `systems/emotion/core/vocal_affect_mapper.py` | 49 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 46 | `systems/emotion/interfaces.py` | 37 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 47 | `systems/emotion/models.py` | 118 | 6 | 0 | 0 | 13 | 0 | AST_FULL_SCAN |
| 48 | `systems/emotion/system.py` | 267 | 1 | 0 | 24 | 6 | 10 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
```


---

## `systems/decision/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/__init__.py:1-14` (verified length 14 lines, 382 bytes).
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
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/abstractions/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/abstractions/__init__.py:1-13` (verified length 13 lines, 435 bytes).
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

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/abstractions/budget_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/abstractions/budget_manager.py:1-9` (verified length 9 lines, 337 bytes).
- Classes: `BaseBudgetManager` L6-9 (bases: IDecisionBudgetManager, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBaseBudgetManager["BaseBudgetManager (L6-9)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract base class for all Decision budget managers.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/abstractions/history_backend.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/abstractions/history_backend.py:1-14` (verified length 14 lines, 561 bytes).
- Classes: `BaseHistoryBackend` L8-14 (bases: IDecisionHistoryBackend, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBaseHistoryBackend["BaseHistoryBackend (L8-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract base class for all Decision history backends.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/abstractions/hook_registry.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/abstractions/hook_registry.py:1-10` (verified length 10 lines, 340 bytes).
- Classes: `BaseHooks` L7-10 (bases: IDecisionHooks, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBaseHooks["BaseHooks (L7-10)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract base class for all Decision hook registries.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/abstractions/statistics.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/abstractions/statistics.py:1-9` (verified length 9 lines, 344 bytes).
- Classes: `BaseStatistics` L6-9 (bases: IDecisionStatistics, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBaseStatistics["BaseStatistics (L6-9)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract base class for all Decision statistics trackers.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/analysis/candidate_generator.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/analysis/candidate_generator.py:1-123` (verified length 123 lines, 5826 bytes).
- Classes: `CandidateGenerator` L9-123 (bases: ICandidateGenerator, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL DecisionCandidate` x2; `CALL ImmutableDict.__init__` x1; `CALL ImmutableDict` x1.

Evidence lines: `systems/decision/analysis/candidate_generator.py:95 -> systems/decision/models.py:DecisionCandidate`, `systems/decision/analysis/candidate_generator.py:112 -> systems/decision/models.py:DecisionCandidate`, `systems/decision/analysis/candidate_generator.py:116 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/analysis/candidate_generator.py:116 -> systems/decision/models.py:ImmutableDict`.

```mermaid
flowchart LR
  nCandidateGenerator["CandidateGenerator (L9-123)"]
  nCandidateGenerator_generate_candidates -->|"DecisionCandidate"| t_nDecisionCandidateDecisionCandidate["DecisionCandidate @systems/decision/models.py"]
  nCandidateGenerator_generate_candidates -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nCandidateGenerator_generate_candidates -->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CandidateGenerator.generate_candidates` L95 -> `DecisionCandidate` [CALL/LIVE_WIRED]
1. `CandidateGenerator.generate_candidates` L112 -> `DecisionCandidate` [CALL/LIVE_WIRED]
1. `CandidateGenerator.generate_candidates` L116 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `CandidateGenerator.generate_candidates` L116 -> `ImmutableDict` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Parses DecisionInput, normalizes equivalents, filters duplicate intents, and returns a cleaned list of DecisionCandidates.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `CandidateGenerator.generate_candidates` L14.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/analysis/confidence_calculator.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/analysis/confidence_calculator.py:1-62` (verified length 62 lines, 2457 bytes).
- Classes: `ConfidenceStrategy` L9-14 (bases: ABC, 1 methods); `GeometricConfidenceStrategy` L16-39 (bases: ConfidenceStrategy, 1 methods); `DecisionConfidenceCalculator` L41-62 (bases: IConfidenceCalculator, 2 methods).
- Owned state: instance attributes `DecisionConfidenceCalculator.strategy` L47
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/ranking/scorer.py` x3 (e.g. `DecisionConfidenceCalculator.__init__`); `systems/decision/analysis/confidence_calculator.py` x1 (e.g. `ConfidenceStrategy.fuse_confidence`).

Outgoing callees/channels: `CALL ConfidenceStrategy.fuse_confidence` x1.

Evidence lines: `systems/decision/analysis/confidence_calculator.py:62 -> systems/decision/analysis/confidence_calculator.py:ConfidenceStrategy.fuse_confidence`.

```mermaid
flowchart LR
  nConfidenceStrategy["ConfidenceStrategy (L9-14)"]
  nGeometricConfidenceStrategy["GeometricConfidenceStrategy (L16-39)"]
  nDecisionConfidenceCalculator["DecisionConfidenceCalculator (L41-62)"]
  nDecisionConfidenceCalculator_calculate_confidence -->|"fuse_confidence"| t_nConfidenceStrategyConfidenceStrategy_fuse_confidence["ConfidenceStrategy.fuse_confidence @systems/decision/analysis/confidence_calculator.py"]
  i_nDecisionConfidenceCalculator_calculate_confidencesystems_dec["DecisionConfidenceCalculator.calculate_confidence"] --> nsystems_decision_analysis_confidence_calculator_py
  i_nCandidateScorer___init__systems_decision_ranking_scorer_py_2["CandidateScorer.__init__"] --> nsystems_decision_analysis_confidence_calculator_py
  i_nCandidateScorer___init__systems_decision_ranking_scorer_py_2["CandidateScorer.__init__"] --> nsystems_decision_analysis_confidence_calculator_py
  i_nCandidateScorer_score_candidatesystems_decision_ranking_scor["CandidateScorer.score_candidate"] --> nsystems_decision_analysis_confidence_calculator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionConfidenceCalculator.calculate_confidence` L62 -> `ConfidenceStrategy.fuse_confidence` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract interface defining standard methods for fusing decision confidence factors.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GeometricConfidenceStrategy.fuse_confidence` L21.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/analysis/explanation_generator.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/analysis/explanation_generator.py:1-86` (verified length 86 lines, 3699 bytes).
- Classes: `ExplanationGenerator` L6-83 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL DecisionExplanation` x1; `CALL ImmutableDict.__init__` x1; `CALL ImmutableDict` x1.

Evidence lines: `systems/decision/analysis/explanation_generator.py:69 -> systems/decision/models.py:DecisionExplanation`, `systems/decision/analysis/explanation_generator.py:73 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/analysis/explanation_generator.py:73 -> systems/decision/models.py:ImmutableDict`.

```mermaid
flowchart LR
  nExplanationGenerator["ExplanationGenerator (L6-83)"]
  nExplanationGenerator_generate_explanations -->|"DecisionExplanation"| t_nDecisionExplanationDecisionExplanation["DecisionExplanation @systems/decision/models.py"]
  nExplanationGenerator_generate_explanations -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nExplanationGenerator_generate_explanations -->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ExplanationGenerator.generate_explanations` L69 -> `DecisionExplanation` [CALL/LIVE_WIRED]
1. `ExplanationGenerator.generate_explanations` L73 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `ExplanationGenerator.generate_explanations` L73 -> `ImmutableDict` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Constructs DecisionExplanation summaries capturing reason codes, evidence, and traces. Runs strictly after selection to optimize computational resources.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ExplanationGenerator.generate_explanations` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/analysis/opportunity_analyzer.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/analysis/opportunity_analyzer.py:1-26` (verified length 26 lines, 1317 bytes).
- Classes: `OpportunityAnalyzer` L5-26 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/ranking/scorer.py` x2 (e.g. `OpportunityAnalyzer`).

```mermaid
flowchart LR
  nOpportunityAnalyzer["OpportunityAnalyzer (L5-26)"]
  i_nCandidateScorer___init__systems_decision_ranking_scorer_py_1["CandidateScorer.__init__"] --> nsystems_decision_analysis_opportunity_analyzer_py
  i_nCandidateScorer_score_candidatesystems_decision_ranking_scor["CandidateScorer.score_candidate"] --> nsystems_decision_analysis_opportunity_analyzer_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 1 handler(s) degrade silently (line 23)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Evaluates potential utility opportunities and payoff levels of actions. Strictly isolated: must not import RiskAnalyzer.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/decision/analysis/opportunity_analyzer.py:23 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 23).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/analysis/risk_analyzer.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/analysis/risk_analyzer.py:1-50` (verified length 50 lines, 2143 bytes).
- Classes: `RiskAnalyzer` L6-50 (bases: IRiskAnalyzer, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/ranking/scorer.py` x2 (e.g. `RiskAnalyzer.__init__`); `systems/value/factory.py` x1 (e.g. `RiskAnalyzer.__init__`).

```mermaid
flowchart LR
  nRiskAnalyzer["RiskAnalyzer (L6-50)"]
  i_nCandidateScorer___init__systems_decision_ranking_scorer_py_1["CandidateScorer.__init__"] --> nsystems_decision_analysis_risk_analyzer_py
  i_nCandidateScorer___init__systems_decision_ranking_scorer_py_1["CandidateScorer.__init__"] --> nsystems_decision_analysis_risk_analyzer_py
  i_nValueFactory_create_default_registrysystems_value_factory_py["ValueFactory.create_default_registry"] --> nsystems_decision_analysis_risk_analyzer_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Calculates threat indices based on candidate parameters and context. Strictly isolated: must not import OpportunityAnalyzer.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/analysis/tradeoff_analyzer.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/analysis/tradeoff_analyzer.py:1-23` (verified length 23 lines, 923 bytes).
- Classes: `TradeoffAnalyzer` L6-23 (bases: ITradeoffAnalyzer, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/ranking/scorer.py` x2 (e.g. `TradeoffAnalyzer`).

```mermaid
flowchart LR
  nTradeoffAnalyzer["TradeoffAnalyzer (L6-23)"]
  i_nCandidateScorer___init__systems_decision_ranking_scorer_py_2["CandidateScorer.__init__"] --> nsystems_decision_analysis_tradeoff_analyzer_py
  i_nCandidateScorer_score_candidatesystems_decision_ranking_scor["CandidateScorer.score_candidate"] --> nsystems_decision_analysis_tradeoff_analyzer_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Combines independent risk and opportunity outputs to calculate tradeoff margins. Consumes precalculated scores without directly coupling risk/opportunity modules.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/budget/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/budget/manager.py:1-82` (verified length 82 lines, 2963 bytes).
- Classes: `RecursiveMemoryEstimator` L12-42 (bases: object, 1 methods); `DecisionBudgetManager` L46-82 (bases: BaseBudgetManager, 2 methods).
- Owned state: instance attributes `DecisionBudgetManager.config` L52, `DecisionBudgetManager.degradation_state` L53
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL RSSMemoryEstimator.estimate_rss` x1.

Evidence lines: `systems/decision/budget/manager.py:60 -> systems/common/resource_estimators.py:RSSMemoryEstimator.estimate_rss`.

```mermaid
flowchart LR
  nRecursiveMemoryEstimator["RecursiveMemoryEstimator (L12-42)"]
  nDecisionBudgetManager["DecisionBudgetManager (L46-82)"]
  nDecisionBudgetManager_check_limits -->|"estimate_rss"| t_nRSSMemoryEstimatorRSSMemoryEstimator_estimate_rss["RSSMemoryEstimator.estimate_rss @systems/common/resource_estimators.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionBudgetManager.check_limits` L60 -> `RSSMemoryEstimator.estimate_rss` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Recursively inspects a Python object to calculate its deep heap allocation size, preventing infinite loops by tracking object identity mappings.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionBudgetManager.check_limits` L55.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/config.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/config.py:1-24` (verified length 24 lines, 1123 bytes).
- Classes: `DecisionConfig` L5-24 (bases: object, 0 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/config_loader.py` x2 (e.g. `DecisionConfig`); `systems/decision/system.py` x1 (e.g. `DecisionConfig`).

```mermaid
flowchart LR
  nDecisionConfig["DecisionConfig (L5-24)"]
  i_nDecisionConfigLoader_load_configsystems_decision_config_load["DecisionConfigLoader.load_config"] --> nsystems_decision_config_py
  i_nDecisionConfigLoader_load_configsystems_decision_config_load["DecisionConfigLoader.load_config"] --> nsystems_decision_config_py
  i_nDecisionEngine___init__systems_decision_system_py_38____syst["DecisionEngine.__init__"] --> nsystems_decision_config_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/config_loader.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/config_loader.py:1-106` (verified length 106 lines, 4070 bytes).
- Classes: `DecisionConfigLoader` L13-105 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL DecisionConfig` x2.

Evidence lines: `systems/decision/config_loader.py:47 -> systems/decision/config.py:DecisionConfig`, `systems/decision/config_loader.py:105 -> systems/decision/config.py:DecisionConfig`.

```mermaid
flowchart LR
  nDecisionConfigLoader["DecisionConfigLoader (L13-105)"]
  nDecisionConfigLoader_load_config -->|"DecisionConfig"| t_nDecisionConfigDecisionConfig["DecisionConfig @systems/decision/config.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionConfigLoader.load_config` L47 -> `DecisionConfig` [CALL/LIVE_WIRED]
1. `DecisionConfigLoader.load_config` L105 -> `DecisionConfig` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 62)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Layered config loader for DecisionConfig. Applies overrides in hierarchical order: Default -> File -> Runtime -> Session -> Emergency. Maintains last-known-good configuration to prevent safety boundar*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/decision/config_loader.py:62 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 62).
- Dead callables in this file: `DecisionConfigLoader.get_faults` L23, `DecisionConfigLoader.get_last_known_good_config` L28, `DecisionConfigLoader.clear_faults` L33, `DecisionConfigLoader.load_config` L38.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/evidence/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/evidence/__init__.py:1-4` (verified length 4 lines, 167 bytes).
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

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/evidence/learned_evidence_resolver.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/evidence/learned_evidence_resolver.py:1-319` (verified length 319 lines, 16879 bytes).
- Classes: `LearnedEvidenceResolver` L17-319 (bases: object, 4 methods).
- Owned state: instance attributes `LearnedEvidenceResolver._causal_engine` L47, `LearnedEvidenceResolver._value_system` L48, `LearnedEvidenceResolver._ltm_system` L49, `LearnedEvidenceResolver._skill_engine` L50, `LearnedEvidenceResolver.max_penalty` L51, `LearnedEvidenceResolver.max_bonus` L52, `LearnedEvidenceResolver.confidence_threshold` L53, `LearnedEvidenceResolver.streak_multiplier` L54, `LearnedEvidenceResolver._last_known_failure_streaks` L55, `LearnedEvidenceResolver._last_known_failure_rates` L56, `LearnedEvidenceResolver._faults` L57
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 12.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x3 (e.g. `LearnedEvidenceResolver.__init__`); `systems/decision/evidence/learned_evidence_resolver.py` x2 (e.g. `LearnedEvidenceResolver._resolve_action_evidence`).

Outgoing callees/channels: `CALL ImmutableDict.__init__` x4; `CALL ImmutableDict` x4; `CALL LearnedEvidenceResolver._resolve_action_evidence` x1; `CALL LearnedEvidenceSnapshot` x1; `CALL LearnedEvidenceResolver._record_fault` x1; `CALL ActionLearnedEvidence` x1.

Evidence lines: `systems/decision/evidence/learned_evidence_resolver.py:98 -> systems/decision/evidence/learned_evidence_resolver.py:LearnedEvidenceResolver._resolve_action_evidence`, `systems/decision/evidence/learned_evidence_resolver.py:110 -> systems/decision/models.py:LearnedEvidenceSnapshot`, `systems/decision/evidence/learned_evidence_resolver.py:113 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/evidence/learned_evidence_resolver.py:113 -> systems/decision/models.py:ImmutableDict`, `systems/decision/evidence/learned_evidence_resolver.py:114 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/evidence/learned_evidence_resolver.py:114 -> systems/decision/models.py:ImmutableDict`, `systems/decision/evidence/learned_evidence_resolver.py:116 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/evidence/learned_evidence_resolver.py:116 -> systems/decision/models.py:ImmutableDict`.

```mermaid
flowchart LR
  nLearnedEvidenceResolver["LearnedEvidenceResolver (L17-319)"]
  nLearnedEvidenceResolver_resolve_snapshot -->|"_resolve_action_evidence"| t_nLearnedEvidenceResolverLearnedEvidenceResolver__resolve_acti["LearnedEvidenceResolver._resolve_action_evidence @systems/decision/evidence/learned_evidence_resolver.py"]
  nLearnedEvidenceResolver_resolve_snapshot -->|"LearnedEvidenceSnapshot"| t_nLearnedEvidenceSnapshotLearnedEvidenceSnapshot["LearnedEvidenceSnapshot @systems/decision/models.py"]
  nLearnedEvidenceResolver_resolve_snapshot -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nLearnedEvidenceResolver_resolve_snapshot -->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
  nLearnedEvidenceResolver__resolve_action_evidence -.->|"_record_fault"| t_nLearnedEvidenceResolverLearnedEvidenceResolver__record_fault["LearnedEvidenceResolver._record_fault @systems/decision/evidence/learned_evidence_resolver.py"]
  nLearnedEvidenceResolver__resolve_action_evidence -->|"ActionLearnedEvidence"| t_nActionLearnedEvidenceActionLearnedEvidence["ActionLearnedEvidence @systems/decision/models.py"]
  nLearnedEvidenceResolver__resolve_action_evidence -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nLearnedEvidenceResolver__resolve_action_evidence -->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
  i_nLearnedEvidenceResolver_resolve_snapshotsystems_decision_evi["LearnedEvidenceResolver.resolve_snapshot"] --> nsystems_decision_evidence_learned_evidence_resolver_py
  i_nLearnedEvidenceResolver__resolve_action_evidencesystems_deci["LearnedEvidenceResolver._resolve_action_evidence"] --> nsystems_decision_evidence_learned_evidence_resolver_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2982["Executive._run_cycle_core"] --> nsystems_decision_evidence_learned_evidence_resolver_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2982["Executive._run_cycle_core"] --> nsystems_decision_evidence_learned_evidence_resolver_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_3003["Executive._run_cycle_core"] --> nsystems_decision_evidence_learned_evidence_resolver_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearnedEvidenceResolver.resolve_snapshot` L98 -> `LearnedEvidenceResolver._resolve_action_evidence` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver.resolve_snapshot` L110 -> `LearnedEvidenceSnapshot` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver.resolve_snapshot` L113 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver.resolve_snapshot` L113 -> `ImmutableDict` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver.resolve_snapshot` L114 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver.resolve_snapshot` L114 -> `ImmutableDict` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver.resolve_snapshot` L116 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver.resolve_snapshot` L116 -> `ImmutableDict` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver._resolve_action_evidence` L184 -> `LearnedEvidenceResolver._record_fault` [CALL/CONDITIONAL]
1. `LearnedEvidenceResolver._resolve_action_evidence` L300 -> `ActionLearnedEvidence` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver._resolve_action_evidence` L315 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `LearnedEvidenceResolver._resolve_action_evidence` L315 -> `ImmutableDict` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 90, 163, 182, 229)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Evidence-Consumption Boundary for the Decision Engine.  Responsibilities:   1*.
- [INFERRED] The file is a systems module wired through 10 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 12 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at systems/decision/evidence/learned_evidence_resolver.py:90, 182, 163, 229 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x3** at systems/decision/evidence/learned_evidence_resolver.py:168, 219, 224 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 90,182,163,229); DEFAULT_ZERO(x3 @ 168,219,224).
- 1 conditional wire(s) fire only under feature/config guards: LearnedEvidenceResolver._record_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/exceptions.py:1-41` (verified length 41 lines, 1221 bytes).
- Classes: `DecisionError` L3-5 (bases: Exception, 0 methods); `CandidateError` L7-9 (bases: DecisionError, 0 methods); `ConstraintError` L11-13 (bases: DecisionError, 0 methods); `RiskError` L15-17 (bases: DecisionError, 0 methods); `ConfidenceError` L19-21 (bases: DecisionError, 0 methods); `PolicyError` L23-25 (bases: DecisionError, 0 methods); `TimeoutError` L27-29 (bases: DecisionError, 0 methods); `ReplayError` L31-33 (bases: DecisionError, 0 methods); `ValidationError` L35-37 (bases: DecisionError, 0 methods); `InternalError` L39-41 (bases: DecisionError, 0 methods).
- Owned state: module-level definitions only (10 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/validation/validators.py` x7 (e.g. `ValidationError`); `systems/decision/registry.py` x2 (e.g. `InternalError`).

```mermaid
flowchart LR
  nDecisionError["DecisionError (L3-5)"]
  nCandidateError["CandidateError (L7-9)"]
  nConstraintError["ConstraintError (L11-13)"]
  nRiskError["RiskError (L15-17)"]
  nConfidenceError["ConfidenceError (L19-21)"]
  nPolicyError["PolicyError (L23-25)"]
  nTimeoutError["TimeoutError (L27-29)"]
  nReplayError["ReplayError (L31-33)"]
  nValidationError["ValidationError (L35-37)"]
  nInternalError["InternalError (L39-41)"]
  i_nDecisionComponentRegistry_registersystems_decision_registry_["DecisionComponentRegistry.register"] --> nsystems_decision_exceptions_py
  i_nDecisionComponentRegistry_clearsystems_decision_registry_py_["DecisionComponentRegistry.clear"] --> nsystems_decision_exceptions_py
  i_nDecisionValidator_validate_schemasystems_decision_validation["DecisionValidator.validate_schema"] --> nsystems_decision_exceptions_py
  i_nDecisionValidator_validate_schemasystems_decision_validation["DecisionValidator.validate_schema"] --> nsystems_decision_exceptions_py
  i_nDecisionValidator_validate_schemasystems_decision_validation["DecisionValidator.validate_schema"] --> nsystems_decision_exceptions_py
  i_nDecisionValidator_validate_cross_fieldssystems_decision_vali["DecisionValidator.validate_cross_fields"] --> nsystems_decision_exceptions_py
  i_nDecisionValidator_validate_cross_fieldssystems_decision_vali["DecisionValidator.validate_cross_fields"] --> nsystems_decision_exceptions_py
  i_nDecisionValidator_validate_cross_fieldssystems_decision_vali["DecisionValidator.validate_cross_fields"] --> nsystems_decision_exceptions_py
  i_nDecisionValidator_validate_cross_fieldssystems_decision_vali["DecisionValidator.validate_cross_fields"] --> nsystems_decision_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception for all Decision Engine errors.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/factory.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/factory.py:1-90` (verified length 90 lines, 4958 bytes).
- Classes: `DecisionComponentFactory` L10-90 (bases: object, 6 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 14, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/system.py` x14 (e.g. `DecisionComponentFactory.register_defaults`).

Outgoing callees/channels: `CALL DecisionComponentRegistry.__init__` x1; `CALL DecisionComponentRegistry` x1.

Evidence lines: `systems/decision/factory.py:8 -> systems/decision/registry.py:DecisionComponentRegistry.__init__`, `systems/decision/factory.py:8 -> systems/decision/registry.py:DecisionComponentRegistry`.

```mermaid
flowchart LR
  nDecisionComponentFactory["DecisionComponentFactory (L10-90)"]
  n_module_ -->|"__init__"| t_nDecisionComponentRegistryDecisionComponentRegistry___init__["DecisionComponentRegistry.__init__ @systems/decision/registry.py"]
  n_module_ -->|"DecisionComponentRegistry"| t_nDecisionComponentRegistryDecisionComponentRegistry["DecisionComponentRegistry @systems/decision/registry.py"]
  i_nDecisionEngine___init__systems_decision_system_py_37____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_43____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_44____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_45____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_46____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_47____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_49____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_52____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_55____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_56____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_57____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
  i_nDecisionEngine___init__systems_decision_system_py_58____syst["DecisionEngine.__init__"] --> nsystems_decision_factory_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `<module>` L8 -> `DecisionComponentRegistry.__init__` [CALL/LIVE_WIRED]
1. `<module>` L8 -> `DecisionComponentRegistry` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Dependency assembler for the Decision Engine, resolving and instantiating registered classes conforming to manifests, configurations, and overrides.*.
- [INFERRED] The file is a systems module wired through 22 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 14 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionComponentFactory.get_registry` L16, `DecisionComponentFactory.create_custom` L27, `DecisionComponentFactory.create_from_manifest` L32, `DecisionComponentFactory.create_from_config` L42.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/health/monitor.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/health/monitor.py:1-65` (verified length 65 lines, 2467 bytes).
- Classes: `DecisionHealthMonitor` L10-65 (bases: object, 2 methods).
- Owned state: instance attributes `DecisionHealthMonitor.config` L23, `DecisionHealthMonitor.tracker` L24, `DecisionHealthMonitor.budget_manager` L25, `DecisionHealthMonitor.metrics` L26, `DecisionHealthMonitor.telemetry` L27
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL RSSMemoryEstimator.estimate_rss` x1; `CALL DecisionMetrics.get_summary` x1; `CALL DecisionTelemetry.get_summary` x1; `CALL DecisionStatisticsTracker.get_worst_latency` x1; `CALL DecisionHealth` x1; `CALL DecisionStatisticsTracker.get_average_latency` x1; `CALL ImmutableDict.__init__` x1; `CALL ImmutableDict` x1.

Evidence lines: `systems/decision/health/monitor.py:42 -> systems/common/resource_estimators.py:RSSMemoryEstimator.estimate_rss`, `systems/decision/health/monitor.py:47 -> systems/decision/metrics/metrics.py:DecisionMetrics.get_summary`, `systems/decision/health/monitor.py:48 -> systems/decision/metrics/telemetry.py:DecisionTelemetry.get_summary`, `systems/decision/health/monitor.py:53 -> systems/decision/statistics/tracker.py:DecisionStatisticsTracker.get_worst_latency`, `systems/decision/health/monitor.py:56 -> systems/decision/models.py:DecisionHealth`, `systems/decision/health/monitor.py:61 -> systems/decision/statistics/tracker.py:DecisionStatisticsTracker.get_average_latency`, `systems/decision/health/monitor.py:64 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/health/monitor.py:64 -> systems/decision/models.py:ImmutableDict`.

```mermaid
flowchart LR
  nDecisionHealthMonitor["DecisionHealthMonitor (L10-65)"]
  nDecisionHealthMonitor_get_health -->|"estimate_rss"| t_nRSSMemoryEstimatorRSSMemoryEstimator_estimate_rss["RSSMemoryEstimator.estimate_rss @systems/common/resource_estimators.py"]
  nDecisionHealthMonitor_get_health -->|"get_summary"| t_nDecisionMetricsDecisionMetrics_get_summary["DecisionMetrics.get_summary @systems/decision/metrics/metrics.py"]
  nDecisionHealthMonitor_get_health -->|"get_summary"| t_nDecisionTelemetryDecisionTelemetry_get_summary["DecisionTelemetry.get_summary @systems/decision/metrics/telemetry.py"]
  nDecisionHealthMonitor_get_health -->|"get_worst_latency"| t_nDecisionStatisticsTrackerDecisionStatisticsTracker_get_worst["DecisionStatisticsTracker.get_worst_latency @systems/decision/statistics/tracker.py"]
  nDecisionHealthMonitor_get_health -->|"DecisionHealth"| t_nDecisionHealthDecisionHealth["DecisionHealth @systems/decision/models.py"]
  nDecisionHealthMonitor_get_health -->|"get_average_latency"| t_nDecisionStatisticsTrackerDecisionStatisticsTracker_get_avera["DecisionStatisticsTracker.get_average_latency @systems/decision/statistics/tracker.py"]
  nDecisionHealthMonitor_get_health -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nDecisionHealthMonitor_get_health -->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionHealthMonitor.get_health` L42 -> `RSSMemoryEstimator.estimate_rss` [CALL/LIVE_WIRED]
1. `DecisionHealthMonitor.get_health` L47 -> `DecisionMetrics.get_summary` [CALL/LIVE_WIRED]
1. `DecisionHealthMonitor.get_health` L48 -> `DecisionTelemetry.get_summary` [CALL/LIVE_WIRED]
1. `DecisionHealthMonitor.get_health` L53 -> `DecisionStatisticsTracker.get_worst_latency` [CALL/LIVE_WIRED]
1. `DecisionHealthMonitor.get_health` L56 -> `DecisionHealth` [CALL/LIVE_WIRED]
1. `DecisionHealthMonitor.get_health` L61 -> `DecisionStatisticsTracker.get_average_latency` [CALL/LIVE_WIRED]
1. `DecisionHealthMonitor.get_health` L64 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `DecisionHealthMonitor.get_health` L64 -> `ImmutableDict` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Consolidates budget tracker limits, execution metrics, and uptime telemetry to compile the standard diagnostic health schema.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 8 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionHealthMonitor.get_health` L29.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/history/backend.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/history/backend.py:1-276` (verified length 276 lines, 11611 bytes).
- Classes: `LocalMemoryHistoryBackend` L21-49 (bases: BaseHistoryBackend, 3 methods); `SQLiteHistoryBackend` L51-147 (bases: BaseHistoryBackend, 4 methods); `EventBusHistoryBackend` L149-201 (bases: BaseHistoryBackend, 5 methods); `CloudHistoryBackend` L204-276 (bases: BaseHistoryBackend, 5 methods).
- Owned state: instance attributes `LocalMemoryHistoryBackend.config` L27, `LocalMemoryHistoryBackend._lock` L28, `LocalMemoryHistoryBackend._buffer` L29, `LocalMemoryHistoryBackend._data` L30, `SQLiteHistoryBackend.config` L58, `SQLiteHistoryBackend.db_path` L62, `SQLiteHistoryBackend._lock` L69, `SQLiteHistoryBackend._conn` L70, `EventBusHistoryBackend.config` L157, `EventBusHistoryBackend._lock` L158, `EventBusHistoryBackend._buffer` L159, `EventBusHistoryBackend._data` L160 (+9 more); SQLite handles ['self._conn = sqlite3.connect(self.db_path, check_same_thread=False)', 'subsystem_db = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "data", "decision_history.db")']
- Concurrency evidence: SLEEP, WHILE_TRUE, WHILE_TRUE_LOOP
- In-edges: 2, out-edges: 23.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/history/backend.py` x2 (e.g. `SQLiteHistoryBackend._init_db`).

Outgoing callees/channels: `DB_WRITE sqlite3.Cursor.execute` x6; `CALL ImmutableDict.__init__` x2; `CALL ImmutableDict` x2; `DB_READ sqlite3.Cursor.execute` x2; `DB_COMMIT sqlite3.Connection.commit` x2; `CALL DecisionSerializer.serialize_to_json` x2; `DB_CONNECT sqlite3.connect` x1; `CALL SQLiteHistoryBackend._init_db` x1; `CALL DecisionDeserializer.deserialize_from_json` x1; `QUEUE_PUT Queue.put_nowait` x1; `QUEUE_GET Queue.get_nowait` x1; `THREAD_START Thread.start` x1.

Evidence lines: `systems/decision/history/backend.py:43 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/history/backend.py:43 -> systems/decision/models.py:ImmutableDict`, `systems/decision/history/backend.py:70 -> external:sqlite3.connect`, `systems/decision/history/backend.py:71 -> systems/decision/history/backend.py:SQLiteHistoryBackend._init_db`, `systems/decision/history/backend.py:77 -> external:sqlite3.Cursor.execute`, `systems/decision/history/backend.py:87 -> external:sqlite3.Cursor.execute`, `systems/decision/history/backend.py:91 -> external:sqlite3.Cursor.execute`, `systems/decision/history/backend.py:98 -> external:sqlite3.Cursor.execute`.

```mermaid
flowchart LR
  nLocalMemoryHistoryBackend["LocalMemoryHistoryBackend (L21-49)"]
  nSQLiteHistoryBackend["SQLiteHistoryBackend (L51-147)"]
  nEventBusHistoryBackend["EventBusHistoryBackend (L149-201)"]
  nCloudHistoryBackend["CloudHistoryBackend (L204-276)"]
  nLocalMemoryHistoryBackend_save_result -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nLocalMemoryHistoryBackend_save_result -->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
  nSQLiteHistoryBackend___init__ -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nSQLiteHistoryBackend___init__ -->|"_init_db"| t_nSQLiteHistoryBackendSQLiteHistoryBackend__init_db["SQLiteHistoryBackend._init_db @systems/decision/history/backend.py"]
  nSQLiteHistoryBackend__init_db -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteHistoryBackend__init_db -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nSQLiteHistoryBackend_save_result -->|"serialize_to_json"| t_nDecisionSerializerDecisionSerializer_serialize_to_json["DecisionSerializer.serialize_to_json @systems/decision/serialization/serializer.py"]
  nSQLiteHistoryBackend_save_result -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteHistoryBackend_save_result -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nSQLiteHistoryBackend_fetch_result -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteHistoryBackend_fetch_result -->|"deserialize_from_json"| t_nDecisionDeserializerDecisionDeserializer_deserialize_from_js["DecisionDeserializer.deserialize_from_json @systems/decision/serialization/deserializer.py"]
  nSQLiteHistoryBackend_fetch_result -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nSQLiteHistoryBackend_fetch_result -->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
  nEventBusHistoryBackend_save_result -.->|"QUEUE_PUT"| t_nQueueQueue_put_nowait[["Queue.put_nowait"]]
  nEventBusHistoryBackend_drain_events -.->|"QUEUE_GET"| t_nQueueQueue_get_nowait[["Queue.get_nowait"]]
  nCloudHistoryBackend___init__ -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nCloudHistoryBackend__flush_loop -->|"_flush_batch"| t_nCloudHistoryBackendCloudHistoryBackend__flush_batch["CloudHistoryBackend._flush_batch @systems/decision/history/backend.py"]
  nCloudHistoryBackend__flush_batch -.->|"serialize_to_json"| t_nDecisionSerializerDecisionSerializer_serialize_to_json["DecisionSerializer.serialize_to_json @systems/decision/serialization/serializer.py"]
  i_nSQLiteHistoryBackend___init__systems_decision_history_backen["SQLiteHistoryBackend.__init__"] --> nsystems_decision_history_backend_py
  i_nCloudHistoryBackend__flush_loopsystems_decision_history_back["CloudHistoryBackend._flush_loop"] --> nsystems_decision_history_backend_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LocalMemoryHistoryBackend.save_result` L43 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `LocalMemoryHistoryBackend.save_result` L43 -> `ImmutableDict` [CALL/LIVE_WIRED]
1. `SQLiteHistoryBackend.__init__` L70 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `SQLiteHistoryBackend.__init__` L71 -> `SQLiteHistoryBackend._init_db` [CALL/LIVE_WIRED]
1. `SQLiteHistoryBackend._init_db` L77 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteHistoryBackend._init_db` L87 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteHistoryBackend._init_db` L91 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteHistoryBackend._init_db` L98 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SQLiteHistoryBackend._init_db` L101 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteHistoryBackend._init_db` L102 -> `sqlite3.Connection.commit` [DB_COMMIT/LIVE_WIRED]
1. `SQLiteHistoryBackend.save_result` L108 -> `DecisionSerializer.serialize_to_json` [CALL/LIVE_WIRED]
1. `SQLiteHistoryBackend.save_result` L113 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteHistoryBackend.save_result` L119 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteHistoryBackend.save_result` L125 -> `sqlite3.Connection.commit` [DB_COMMIT/LIVE_WIRED]

Error path: 6 handler(s) degrade silently (lines 67, 88, 180, 186, 273)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *In-memory history backend implementing a thread-safe ring-buffer with bounds dictated by the active DecisionConfig limits.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] Its 6 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 23 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x3** at systems/decision/history/backend.py:67, 88, 180 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x3** at systems/decision/history/backend.py:67, 186, 273 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **WHILE_TRUE x1** at systems/decision/history/backend.py:251 — unbounded loop (Law 4 / 05 §3.4)
- **SLEEP x1** at systems/decision/history/backend.py:252 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **WHILE_TRUE_LOOP x1** at systems/decision/history/backend.py:251 — unbounded loop inside a function (canon)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x3 @ 67,88,180); BROAD_EXCEPT(x3 @ 67,186,273); SQLITE_HANDLE(x2 @ 60,70); WHILE_TRUE(x1 @ 251); SLEEP(x1 @ 252); WHILE_TRUE_LOOP(x1 @ 251).
- Dead callables in this file: `LocalMemoryHistoryBackend.save_result` L32, `LocalMemoryHistoryBackend.fetch_result` L47, `SQLiteHistoryBackend.save_result` L104, `SQLiteHistoryBackend.fetch_result` L127, `EventBusHistoryBackend.subscribe` L165, `EventBusHistoryBackend.save_result` L170, `EventBusHistoryBackend.fetch_result` L189, `EventBusHistoryBackend.drain_events` L193, `CloudHistoryBackend.save_result` L235, `CloudHistoryBackend.fetch_result` L245.
- 3 conditional wire(s) fire only under feature/config guards: Queue.put_nowait, Queue.get_nowait, DecisionSerializer.serialize_to_json.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 11 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/hooks/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/hooks/registry.py:1-70` (verified length 70 lines, 2878 bytes).
- Classes: `DecisionHookRegistry` L9-69 (bases: BaseHooks, 6 methods).
- Owned state: instance attributes `DecisionHookRegistry._lock` L15, `DecisionHookRegistry._hooks` L17, `DecisionHookRegistry._faults` L18
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/hooks/registry.py` x2 (e.g. `DecisionHookRegistry.get_hooks`).

Outgoing callees/channels: `CALL DecisionHookRegistry.get_hooks` x1; `CALL DecisionHookRegistry._record_fault` x1.

Evidence lines: `systems/decision/hooks/registry.py:61 -> systems/decision/hooks/registry.py:DecisionHookRegistry.get_hooks`, `systems/decision/hooks/registry.py:69 -> systems/decision/hooks/registry.py:DecisionHookRegistry._record_fault`.

```mermaid
flowchart LR
  nDecisionHookRegistry["DecisionHookRegistry (L9-69)"]
  nDecisionHookRegistry_trigger_hooks -->|"get_hooks"| t_nDecisionHookRegistryDecisionHookRegistry_get_hooks["DecisionHookRegistry.get_hooks @systems/decision/hooks/registry.py"]
  nDecisionHookRegistry_trigger_hooks -.->|"_record_fault"| t_nDecisionHookRegistryDecisionHookRegistry__record_fault["DecisionHookRegistry._record_fault @systems/decision/hooks/registry.py"]
  i_nDecisionHookRegistry_trigger_hookssystems_decision_hooks_reg["DecisionHookRegistry.trigger_hooks"] --> nsystems_decision_hooks_registry_py
  i_nDecisionHookRegistry_trigger_hookssystems_decision_hooks_reg["DecisionHookRegistry.trigger_hooks"] --> nsystems_decision_hooks_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionHookRegistry.trigger_hooks` L61 -> `DecisionHookRegistry.get_hooks` [CALL/LIVE_WIRED]
1. `DecisionHookRegistry.trigger_hooks` L69 -> `DecisionHookRegistry._record_fault` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 65)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe Copy-on-Write hook registry for Decision pipeline callbacks. Guarantees prioritized execution and exception containment.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/decision/hooks/registry.py:65 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 65).
- Dead callables in this file: `DecisionHookRegistry.get_faults` L34, `DecisionHookRegistry.register` L39, `DecisionHookRegistry.trigger_hooks` L55.
- 1 conditional wire(s) fire only under feature/config guards: DecisionHookRegistry._record_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/interfaces.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/interfaces.py:1-115` (verified length 115 lines, 4165 bytes).
- Classes: `IDecisionEngine` L13-44 (bases: CanonicalIDecisionEngine,ABC, 3 methods); `ICandidateGenerator` L46-50 (bases: ABC, 1 methods); `IRiskAnalyzer` L52-56 (bases: ABC, 1 methods); `ITradeoffAnalyzer` L58-62 (bases: ABC, 1 methods); `IConstraintValidator` L64-68 (bases: ABC, 1 methods); `IPolicyValidator` L70-74 (bases: ABC, 1 methods); `IConfidenceCalculator` L76-80 (bases: ABC, 1 methods); `ITieBreaker` L82-86 (bases: ABC, 1 methods); `IDecisionHistoryBackend` L88-97 (bases: ABC, 2 methods); `IDecisionBudgetManager` L99-103 (bases: ABC, 1 methods); `IDecisionStatistics` L105-109 (bases: ABC, 1 methods); `IDecisionHooks` L111-115 (bases: ABC, 1 methods).
- Owned state: module-level definitions only (12 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/replay.py` x1 (e.g. `IDecisionHistoryBackend.fetch_result`).

```mermaid
flowchart LR
  nIDecisionEngine["IDecisionEngine (L13-44)"]
  nICandidateGenerator["ICandidateGenerator (L46-50)"]
  nIRiskAnalyzer["IRiskAnalyzer (L52-56)"]
  nITradeoffAnalyzer["ITradeoffAnalyzer (L58-62)"]
  nIConstraintValidator["IConstraintValidator (L64-68)"]
  nIPolicyValidator["IPolicyValidator (L70-74)"]
  nIConfidenceCalculator["IConfidenceCalculator (L76-80)"]
  nITieBreaker["ITieBreaker (L82-86)"]
  nIDecisionHistoryBackend["IDecisionHistoryBackend (L88-97)"]
  nIDecisionBudgetManager["IDecisionBudgetManager (L99-103)"]
  nIDecisionStatistics["IDecisionStatistics (L105-109)"]
  nIDecisionHooks["IDecisionHooks (L111-115)"]
  i_nDecisionReplayEngine_replay_decisionsystems_decision_replay_["DecisionReplayEngine.replay_decision"] --> nsystems_decision_interfaces_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Main system orchestrator for the Phase 11 Decision Engine. Exposes the required metadata contract*.
- [INFERRED] The file is a systems module wired through 10 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/mapper.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/mapper.py:1-29` (verified length 29 lines, 1377 bytes).
- Classes: `DecisionMapper` L4-29 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x2 (e.g. `DecisionMapper.to_canonical_approved_decision`).

Outgoing callees/channels: `CALL CanonicalApprovedDecision` x1.

Evidence lines: `systems/decision/mapper.py:24 -> models/cycle_models.py:CanonicalApprovedDecision`.

```mermaid
flowchart LR
  nDecisionMapper["DecisionMapper (L4-29)"]
  nDecisionMapper_to_canonical_approved_decision -->|"CanonicalApprovedDecision"| t_nCanonicalApprovedDecisionCanonicalApprovedDecision["CanonicalApprovedDecision @models/cycle_models.py"]
  i_nExecutive__run_cycle_coresystems_executive_executive_py_3047["Executive._run_cycle_core"] --> nsystems_decision_mapper_py
  i_nExecutive_request_decisionsystems_executive_executive_py_459["Executive.request_decision"] --> nsystems_decision_mapper_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionMapper.to_canonical_approved_decision` L24 -> `CanonicalApprovedDecision` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/metrics/metrics.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/metrics/metrics.py:1-40` (verified length 40 lines, 1405 bytes).
- Classes: `DecisionMetrics` L6-40 (bases: object, 4 methods).
- Owned state: instance attributes `DecisionMetrics._lock` L12, `DecisionMetrics.cache_hits` L13, `DecisionMetrics.cache_misses` L14, `DecisionMetrics.exception_counts` L15
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/health/monitor.py` x1 (e.g. `DecisionMetrics.get_summary`).

```mermaid
flowchart LR
  nDecisionMetrics["DecisionMetrics (L6-40)"]
  i_nDecisionHealthMonitor_get_healthsystems_decision_health_moni["DecisionHealthMonitor.get_health"] --> nsystems_decision_metrics_metrics_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Tracks low-level execution metrics such as query cache hits, misses, and subsystem-level exceptions.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionMetrics.record_cache_lookup` L17, `DecisionMetrics.record_exception` L25.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/metrics/telemetry.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/metrics/telemetry.py:1-31` (verified length 31 lines, 1010 bytes).
- Classes: `DecisionTelemetry` L6-31 (bases: object, 4 methods).
- Owned state: instance attributes `DecisionTelemetry.boot_timestamp` L11, `DecisionTelemetry.sync_active` L12, `DecisionTelemetry.last_sync_timestamp` L13
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/health/monitor.py` x1 (e.g. `DecisionTelemetry.get_summary`); `systems/decision/metrics/telemetry.py` x1 (e.g. `DecisionTelemetry.get_uptime`).

Outgoing callees/channels: `CALL DecisionTelemetry.get_uptime` x1.

Evidence lines: `systems/decision/metrics/telemetry.py:28 -> systems/decision/metrics/telemetry.py:DecisionTelemetry.get_uptime`.

```mermaid
flowchart LR
  nDecisionTelemetry["DecisionTelemetry (L6-31)"]
  nDecisionTelemetry_get_summary -->|"get_uptime"| t_nDecisionTelemetryDecisionTelemetry_get_uptime["DecisionTelemetry.get_uptime @systems/decision/metrics/telemetry.py"]
  i_nDecisionHealthMonitor_get_healthsystems_decision_health_moni["DecisionHealthMonitor.get_health"] --> nsystems_decision_metrics_telemetry_py
  i_nDecisionTelemetry_get_summarysystems_decision_metrics_teleme["DecisionTelemetry.get_summary"] --> nsystems_decision_metrics_telemetry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionTelemetry.get_summary` L28 -> `DecisionTelemetry.get_uptime` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem telemetry tracker monitoring uptime and network sync status indicators.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionTelemetry.set_sync_state` L19.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/models.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/models.py:1-279` (verified length 279 lines, 9281 bytes).
- Classes: `ImmutableDict` L8-43 (bases: Mapping, 7 methods); `ActionLearnedEvidence` L56-76 (bases: object, 1 methods); `LearnedEvidenceSnapshot` L79-90 (bases: object, 1 methods); `DecisionInput` L93-111 (bases: object, 1 methods); `DecisionContext` L114-128 (bases: object, 1 methods); `DecisionCandidate` L131-145 (bases: object, 1 methods); `DecisionScore` L148-164 (bases: object, 1 methods); `DecisionExplanation` L167-184 (bases: object, 1 methods); `ApprovedDecision` L187-202 (bases: object, 1 methods); `RejectedDecision` L205-220 (bases: object, 1 methods); `DecisionStatistics` L223-240 (bases: object, 1 methods); `DecisionHealth` L243-258 (bases: object, 1 methods).
- Module functions: `make_immutable()` L45.
- Owned state: instance attributes `ImmutableDict._data` L14, `ImmutableDict._hash` L15
- Concurrency evidence: none detected
- In-edges: 62, out-edges: 13.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/models.py` x13 (e.g. `ImmutableDict.__init__`); `systems/decision/system.py` x13 (e.g. `DecisionInput`); `systems/decision/evidence/learned_evidence_resolver.py` x10 (e.g. `LearnedEvidenceSnapshot`); `systems/executive/executive.py` x5 (e.g. `DecisionCandidate`); `systems/decision/analysis/candidate_generator.py` x4 (e.g. `DecisionCandidate`); `systems/decision/history/backend.py` x4 (e.g. `ImmutableDict.__init__`); `systems/decision/analysis/explanation_generator.py` x3 (e.g. `DecisionExplanation`); `systems/decision/health/monitor.py` x3 (e.g. `DecisionHealth`); `systems/decision/replay.py` x3 (e.g. `DecisionContext`); `systems/decision/ranking/scorer.py` x2 (e.g. `DecisionScore`).

Outgoing callees/channels: `CALL make_immutable` x12; `CALL ImmutableDict.__init__` x1.

Evidence lines: `systems/decision/models.py:48 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/models.py:76 -> systems/decision/models.py:make_immutable`, `systems/decision/models.py:90 -> systems/decision/models.py:make_immutable`, `systems/decision/models.py:111 -> systems/decision/models.py:make_immutable`, `systems/decision/models.py:128 -> systems/decision/models.py:make_immutable`, `systems/decision/models.py:145 -> systems/decision/models.py:make_immutable`, `systems/decision/models.py:164 -> systems/decision/models.py:make_immutable`, `systems/decision/models.py:184 -> systems/decision/models.py:make_immutable`.

```mermaid
flowchart LR
  nImmutableDict["ImmutableDict (L8-43)"]
  nActionLearnedEvidence["ActionLearnedEvidence (L56-76)"]
  nLearnedEvidenceSnapshot["LearnedEvidenceSnapshot (L79-90)"]
  nDecisionInput["DecisionInput (L93-111)"]
  nDecisionContext["DecisionContext (L114-128)"]
  nDecisionCandidate["DecisionCandidate (L131-145)"]
  nDecisionScore["DecisionScore (L148-164)"]
  nDecisionExplanation["DecisionExplanation (L167-184)"]
  nApprovedDecision["ApprovedDecision (L187-202)"]
  nRejectedDecision["RejectedDecision (L205-220)"]
  nDecisionStatistics["DecisionStatistics (L223-240)"]
  nDecisionHealth["DecisionHealth (L243-258)"]
  nDecisionResult["DecisionResult (L261-279)"]
  nmake_immutable(["make_immutable() L45"])
  nmake_immutable -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nActionLearnedEvidence___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nLearnedEvidenceSnapshot___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nDecisionInput___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nDecisionContext___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nDecisionCandidate___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nDecisionScore___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nDecisionExplanation___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nApprovedDecision___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nRejectedDecision___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nDecisionStatistics___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nDecisionHealth___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  nDecisionResult___post_init__ -->|"make_immutable"| t_nmake_immutablemake_immutable["make_immutable @systems/decision/models.py"]
  i_nCandidateGenerator_generate_candidatessystems_decision_analy["CandidateGenerator.generate_candidates"] --> nsystems_decision_models_py
  i_nCandidateGenerator_generate_candidatessystems_decision_analy["CandidateGenerator.generate_candidates"] --> nsystems_decision_models_py
  i_nCandidateGenerator_generate_candidatessystems_decision_analy["CandidateGenerator.generate_candidates"] --> nsystems_decision_models_py
  i_nCandidateGenerator_generate_candidatessystems_decision_analy["CandidateGenerator.generate_candidates"] --> nsystems_decision_models_py
  i_nExplanationGenerator_generate_explanationssystems_decision_a["ExplanationGenerator.generate_explanations"] --> nsystems_decision_models_py
  i_nExplanationGenerator_generate_explanationssystems_decision_a["ExplanationGenerator.generate_explanations"] --> nsystems_decision_models_py
  i_nExplanationGenerator_generate_explanationssystems_decision_a["ExplanationGenerator.generate_explanations"] --> nsystems_decision_models_py
  i_nLearnedEvidenceResolver_resolve_snapshotsystems_decision_evi["LearnedEvidenceResolver.resolve_snapshot"] --> nsystems_decision_models_py
  i_nLearnedEvidenceResolver_resolve_snapshotsystems_decision_evi["LearnedEvidenceResolver.resolve_snapshot"] --> nsystems_decision_models_py
  i_nLearnedEvidenceResolver_resolve_snapshotsystems_decision_evi["LearnedEvidenceResolver.resolve_snapshot"] --> nsystems_decision_models_py
  i_nLearnedEvidenceResolver_resolve_snapshotsystems_decision_evi["LearnedEvidenceResolver.resolve_snapshot"] --> nsystems_decision_models_py
  i_nLearnedEvidenceResolver_resolve_snapshotsystems_decision_evi["LearnedEvidenceResolver.resolve_snapshot"] --> nsystems_decision_models_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `make_immutable` L48 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `ActionLearnedEvidence.__post_init__` L76 -> `make_immutable` [CALL/LIVE_WIRED]
1. `LearnedEvidenceSnapshot.__post_init__` L90 -> `make_immutable` [CALL/LIVE_WIRED]
1. `DecisionInput.__post_init__` L111 -> `make_immutable` [CALL/LIVE_WIRED]
1. `DecisionContext.__post_init__` L128 -> `make_immutable` [CALL/LIVE_WIRED]
1. `DecisionCandidate.__post_init__` L145 -> `make_immutable` [CALL/LIVE_WIRED]
1. `DecisionScore.__post_init__` L164 -> `make_immutable` [CALL/LIVE_WIRED]
1. `DecisionExplanation.__post_init__` L184 -> `make_immutable` [CALL/LIVE_WIRED]
1. `ApprovedDecision.__post_init__` L202 -> `make_immutable` [CALL/LIVE_WIRED]
1. `RejectedDecision.__post_init__` L220 -> `make_immutable` [CALL/LIVE_WIRED]
1. `DecisionStatistics.__post_init__` L240 -> `make_immutable` [CALL/LIVE_WIRED]
1. `DecisionHealth.__post_init__` L258 -> `make_immutable` [CALL/LIVE_WIRED]
1. `DecisionResult.__post_init__` L279 -> `make_immutable` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *An immutable read-only dictionary mapping that implements custom __eq__ and stable __hash__ for deterministic replay and validation.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 13 verified out-edge(s) and 62 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/ranking/ranker.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/ranking/ranker.py:1-104` (verified length 104 lines, 5122 bytes).
- Classes: `CandidateRanker` L9-104 (bases: object, 4 methods).
- Owned state: instance attributes `CandidateRanker.tie_breaker` L17, `CandidateRanker._faults` L18
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/ranking/ranker.py` x2 (e.g. `CandidateRanker._record_fault`).

Outgoing callees/channels: `CALL TieBreaker` x1; `CALL CandidateRanker._record_fault` x1; `CALL CandidateRanker._compute_explore_value` x1; `CALL TieBreaker.resolve_tie` x1.

Evidence lines: `systems/decision/ranking/ranker.py:17 -> systems/decision/ranking/tie_breaker.py:TieBreaker`, `systems/decision/ranking/ranker.py:70 -> systems/decision/ranking/ranker.py:CandidateRanker._record_fault`, `systems/decision/ranking/ranker.py:87 -> systems/decision/ranking/ranker.py:CandidateRanker._compute_explore_value`, `systems/decision/ranking/ranker.py:101 -> systems/decision/ranking/tie_breaker.py:TieBreaker.resolve_tie`.

```mermaid
flowchart LR
  nCandidateRanker["CandidateRanker (L9-104)"]
  nCandidateRanker___init__ -->|"TieBreaker"| t_nTieBreakerTieBreaker["TieBreaker @systems/decision/ranking/tie_breaker.py"]
  nCandidateRanker__compute_explore_value -.->|"_record_fault"| t_nCandidateRankerCandidateRanker__record_fault["CandidateRanker._record_fault @systems/decision/ranking/ranker.py"]
  nCandidateRanker_get_selection_score -->|"_compute_explore_value"| t_nCandidateRankerCandidateRanker__compute_explore_value["CandidateRanker._compute_explore_value @systems/decision/ranking/ranker.py"]
  nCandidateRanker_compare -->|"resolve_tie"| t_nTieBreakerTieBreaker_resolve_tie["TieBreaker.resolve_tie @systems/decision/ranking/tie_breaker.py"]
  i_nCandidateRanker__compute_explore_valuesystems_decision_ranki["CandidateRanker._compute_explore_value"] --> nsystems_decision_ranking_ranker_py
  i_nCandidateRanker_get_selection_scoresystems_decision_ranking_["CandidateRanker.get_selection_score"] --> nsystems_decision_ranking_ranker_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CandidateRanker.__init__` L17 -> `TieBreaker` [CALL/LIVE_WIRED]
1. `CandidateRanker._compute_explore_value` L70 -> `CandidateRanker._record_fault` [CALL/CONDITIONAL]
1. `CandidateRanker.get_selection_score` L87 -> `CandidateRanker._compute_explore_value` [CALL/LIVE_WIRED]
1. `CandidateRanker.compare` L101 -> `TieBreaker.resolve_tie` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 67)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Ranks candidate actions based on Decision Policy Selection Scores. Cleanly separates Exploit Score (objective utility + learned evidence) from Epistemic Explore Value (uncertainty / novelty under acti*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **SWALLOWED_RETURN_DEFAULT x1** at systems/decision/ranking/ranker.py:67 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **BROAD_EXCEPT x1** at systems/decision/ranking/ranker.py:67 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SWALLOWED_RETURN_DEFAULT(x1 @ 67); BROAD_EXCEPT(x1 @ 67).
- Dead callables in this file: `CandidateRanker.rank_candidates` L74.
- 1 conditional wire(s) fire only under feature/config guards: CandidateRanker._record_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/ranking/scorer.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/ranking/scorer.py:1-100` (verified length 100 lines, 4806 bytes).
- Classes: `CandidateScorer` L12-100 (bases: object, 2 methods).
- Owned state: instance attributes `CandidateScorer.risk_analyzer` L18, `CandidateScorer.opportunity_analyzer` L19, `CandidateScorer.tradeoff_analyzer` L20, `CandidateScorer.confidence_calculator` L21, `CandidateScorer.constraint_validator` L22, `CandidateScorer.policy_validator` L23
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 17.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL DecisionScore` x2; `CALL RiskAnalyzer.__init__` x1; `CALL RiskAnalyzer` x1; `CALL OpportunityAnalyzer` x1; `CALL TradeoffAnalyzer` x1; `CALL DecisionConfidenceCalculator.__init__` x1; `CALL DecisionConfidenceCalculator` x1; `CALL ConstraintValidator.__init__` x1; `CALL ConstraintValidator` x1; `CALL PolicyValidator` x1; `CALL ConstraintValidator.validate_constraints` x1; `CALL PolicyValidator.validate_policy` x1.

Evidence lines: `systems/decision/ranking/scorer.py:18 -> systems/decision/analysis/risk_analyzer.py:RiskAnalyzer.__init__`, `systems/decision/ranking/scorer.py:18 -> systems/decision/analysis/risk_analyzer.py:RiskAnalyzer`, `systems/decision/ranking/scorer.py:19 -> systems/decision/analysis/opportunity_analyzer.py:OpportunityAnalyzer`, `systems/decision/ranking/scorer.py:20 -> systems/decision/analysis/tradeoff_analyzer.py:TradeoffAnalyzer`, `systems/decision/ranking/scorer.py:21 -> systems/decision/analysis/confidence_calculator.py:DecisionConfidenceCalculator.__init__`, `systems/decision/ranking/scorer.py:21 -> systems/decision/analysis/confidence_calculator.py:DecisionConfidenceCalculator`, `systems/decision/ranking/scorer.py:22 -> systems/decision/validation/constraint_validator.py:ConstraintValidator.__init__`, `systems/decision/ranking/scorer.py:22 -> systems/decision/validation/constraint_validator.py:ConstraintValidator`.

```mermaid
flowchart LR
  nCandidateScorer["CandidateScorer (L12-100)"]
  nCandidateScorer___init__ -->|"__init__"| t_nRiskAnalyzerRiskAnalyzer___init__["RiskAnalyzer.__init__ @systems/decision/analysis/risk_analyzer.py"]
  nCandidateScorer___init__ -->|"RiskAnalyzer"| t_nRiskAnalyzerRiskAnalyzer["RiskAnalyzer @systems/decision/analysis/risk_analyzer.py"]
  nCandidateScorer___init__ -->|"OpportunityAnalyzer"| t_nOpportunityAnalyzerOpportunityAnalyzer["OpportunityAnalyzer @systems/decision/analysis/opportunity_analyzer.py"]
  nCandidateScorer___init__ -->|"TradeoffAnalyzer"| t_nTradeoffAnalyzerTradeoffAnalyzer["TradeoffAnalyzer @systems/decision/analysis/tradeoff_analyzer.py"]
  nCandidateScorer___init__ -->|"__init__"| t_nDecisionConfidenceCalculatorDecisionConfidenceCalculator___i["DecisionConfidenceCalculator.__init__ @systems/decision/analysis/confidence_calculator.py"]
  nCandidateScorer___init__ -->|"DecisionConfidenceCalculator"| t_nDecisionConfidenceCalculatorDecisionConfidenceCalculator["DecisionConfidenceCalculator @systems/decision/analysis/confidence_calculator.py"]
  nCandidateScorer___init__ -->|"__init__"| t_nConstraintValidatorConstraintValidator___init__["ConstraintValidator.__init__ @systems/decision/validation/constraint_validator.py"]
  nCandidateScorer___init__ -->|"ConstraintValidator"| t_nConstraintValidatorConstraintValidator["ConstraintValidator @systems/decision/validation/constraint_validator.py"]
  nCandidateScorer___init__ -->|"PolicyValidator"| t_nPolicyValidatorPolicyValidator["PolicyValidator @systems/decision/validation/policy_validator.py"]
  nCandidateScorer_score_candidate -->|"validate_constraints"| t_nConstraintValidatorConstraintValidator_validate_constraints["ConstraintValidator.validate_constraints @systems/decision/validation/constraint_validator.py"]
  nCandidateScorer_score_candidate -->|"validate_policy"| t_nPolicyValidatorPolicyValidator_validate_policy["PolicyValidator.validate_policy @systems/decision/validation/policy_validator.py"]
  nCandidateScorer_score_candidate -->|"analyze_risk"| t_nRiskAnalyzerRiskAnalyzer_analyze_risk["RiskAnalyzer.analyze_risk @systems/value/risk/analyzer.py"]
  nCandidateScorer_score_candidate -->|"analyze_opportunity"| t_nOpportunityAnalyzerOpportunityAnalyzer_analyze_opportunity["OpportunityAnalyzer.analyze_opportunity @systems/decision/analysis/opportunity_analyzer.py"]
  nCandidateScorer_score_candidate -->|"DecisionScore"| t_nDecisionScoreDecisionScore["DecisionScore @systems/decision/models.py"]
  nCandidateScorer_score_candidate -->|"evaluate_tradeoff"| t_nTradeoffAnalyzerTradeoffAnalyzer_evaluate_tradeoff["TradeoffAnalyzer.evaluate_tradeoff @systems/decision/analysis/tradeoff_analyzer.py"]
  nCandidateScorer_score_candidate -->|"calculate_confidence"| t_nDecisionConfidenceCalculatorDecisionConfidenceCalculator_cal["DecisionConfidenceCalculator.calculate_confidence @systems/decision/analysis/confidence_calculator.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CandidateScorer.__init__` L18 -> `RiskAnalyzer.__init__` [CALL/LIVE_WIRED]
1. `CandidateScorer.__init__` L18 -> `RiskAnalyzer` [CALL/LIVE_WIRED]
1. `CandidateScorer.__init__` L19 -> `OpportunityAnalyzer` [CALL/LIVE_WIRED]
1. `CandidateScorer.__init__` L20 -> `TradeoffAnalyzer` [CALL/LIVE_WIRED]
1. `CandidateScorer.__init__` L21 -> `DecisionConfidenceCalculator.__init__` [CALL/LIVE_WIRED]
1. `CandidateScorer.__init__` L21 -> `DecisionConfidenceCalculator` [CALL/LIVE_WIRED]
1. `CandidateScorer.__init__` L22 -> `ConstraintValidator.__init__` [CALL/LIVE_WIRED]
1. `CandidateScorer.__init__` L22 -> `ConstraintValidator` [CALL/LIVE_WIRED]
1. `CandidateScorer.__init__` L23 -> `PolicyValidator` [CALL/LIVE_WIRED]
1. `CandidateScorer.score_candidate` L33 -> `ConstraintValidator.validate_constraints` [CALL/LIVE_WIRED]
1. `CandidateScorer.score_candidate` L34 -> `PolicyValidator.validate_policy` [CALL/LIVE_WIRED]
1. `CandidateScorer.score_candidate` L36 -> `RiskAnalyzer.analyze_risk` [CALL/LIVE_WIRED]
1. `CandidateScorer.score_candidate` L37 -> `OpportunityAnalyzer.analyze_opportunity` [CALL/LIVE_WIRED]
1. `CandidateScorer.score_candidate` L40 -> `DecisionScore` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Orchestrates the independent risk, opportunity, tradeoff, confidence, and validation sub-stages to construct a comprehensive DecisionScore for a candidate.*.
- [INFERRED] The file is a systems module wired through 10 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 17 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `CandidateScorer.score_candidate` L25.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/ranking/tie_breaker.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/ranking/tie_breaker.py:1-22` (verified length 22 lines, 885 bytes).
- Classes: `TieBreaker` L7-22 (bases: ITieBreaker, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/ranking/ranker.py` x2 (e.g. `TieBreaker`).

```mermaid
flowchart LR
  nTieBreaker["TieBreaker (L7-22)"]
  i_nCandidateRanker___init__systems_decision_ranking_ranker_py_1["CandidateRanker.__init__"] --> nsystems_decision_ranking_tie_breaker_py
  i_nCandidateRanker_comparesystems_decision_ranking_ranker_py_10["CandidateRanker.compare"] --> nsystems_decision_ranking_tie_breaker_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Deterministic tie resolution engine for the Decision Engine. Employs candidate actions and UUID hashes to resolve ties.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/registry.py:1-51` (verified length 51 lines, 1930 bytes).
- Classes: `DecisionComponentRegistry` L7-51 (bases: object, 7 methods).
- Owned state: instance attributes `DecisionComponentRegistry._lock` L13, `DecisionComponentRegistry._registry` L14, `DecisionComponentRegistry._is_frozen` L15
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/factory.py` x2 (e.g. `DecisionComponentRegistry.__init__`).

Outgoing callees/channels: `CALL InternalError` x2.

Evidence lines: `systems/decision/registry.py:21 -> systems/decision/exceptions.py:InternalError`, `systems/decision/registry.py:50 -> systems/decision/exceptions.py:InternalError`.

```mermaid
flowchart LR
  nDecisionComponentRegistry["DecisionComponentRegistry (L7-51)"]
  nDecisionComponentRegistry_register -->|"InternalError"| t_nInternalErrorInternalError["InternalError @systems/decision/exceptions.py"]
  nDecisionComponentRegistry_clear -->|"InternalError"| t_nInternalErrorInternalError["InternalError @systems/decision/exceptions.py"]
  i_n_module_systems_decision_factory_py_8____systems_decision_re["<module>"] --> nsystems_decision_registry_py
  i_n_module_systems_decision_factory_py_8____systems_decision_re["<module>"] --> nsystems_decision_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionComponentRegistry.register` L21 -> `InternalError` [CALL/LIVE_WIRED]
1. `DecisionComponentRegistry.clear` L50 -> `InternalError` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe pluggable component registry for the Decision Engine. Implements dynamic class mapping with freeze-state lock enforcement.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionComponentRegistry.register` L17, `DecisionComponentRegistry.get` L24, `DecisionComponentRegistry.freeze` L31, `DecisionComponentRegistry.unfreeze` L36, `DecisionComponentRegistry.is_frozen` L41, `DecisionComponentRegistry.clear` L46.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 6 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/replay.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/replay.py:1-78` (verified length 78 lines, 4035 bytes).
- Classes: `DecisionReplayEngine` L10-78 (bases: object, 2 methods).
- Owned state: instance attributes `DecisionReplayEngine.engine` L16
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL DecisionDeserializer.deserialize_from_json` x2; `CALL IDecisionHistoryBackend.fetch_result` x1; `CALL DecisionContext` x1; `CALL ImmutableDict.__init__` x1; `CALL ImmutableDict` x1.

Evidence lines: `systems/decision/replay.py:21 -> systems/decision/interfaces.py:IDecisionHistoryBackend.fetch_result`, `systems/decision/replay.py:37 -> systems/decision/serialization/deserializer.py:DecisionDeserializer.deserialize_from_json`, `systems/decision/replay.py:38 -> systems/decision/serialization/deserializer.py:DecisionDeserializer.deserialize_from_json`, `systems/decision/replay.py:51 -> systems/decision/models.py:DecisionContext`, `systems/decision/replay.py:60 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/replay.py:60 -> systems/decision/models.py:ImmutableDict`.

```mermaid
flowchart LR
  nDecisionReplayEngine["DecisionReplayEngine (L10-78)"]
  nDecisionReplayEngine_replay_decision -->|"fetch_result"| t_nIDecisionHistoryBackendIDecisionHistoryBackend_fetch_result["IDecisionHistoryBackend.fetch_result @systems/decision/interfaces.py"]
  nDecisionReplayEngine_replay_decision -->|"deserialize_from_json"| t_nDecisionDeserializerDecisionDeserializer_deserialize_from_js["DecisionDeserializer.deserialize_from_json @systems/decision/serialization/deserializer.py"]
  nDecisionReplayEngine_replay_decision -.->|"DecisionContext"| t_nDecisionContextDecisionContext["DecisionContext @systems/decision/models.py"]
  nDecisionReplayEngine_replay_decision -.->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nDecisionReplayEngine_replay_decision -.->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionReplayEngine.replay_decision` L21 -> `IDecisionHistoryBackend.fetch_result` [CALL/LIVE_WIRED]
1. `DecisionReplayEngine.replay_decision` L37 -> `DecisionDeserializer.deserialize_from_json` [CALL/LIVE_WIRED]
1. `DecisionReplayEngine.replay_decision` L38 -> `DecisionDeserializer.deserialize_from_json` [CALL/LIVE_WIRED]
1. `DecisionReplayEngine.replay_decision` L51 -> `DecisionContext` [CALL/CONDITIONAL]
1. `DecisionReplayEngine.replay_decision` L60 -> `ImmutableDict.__init__` [CALL/CONDITIONAL]
1. `DecisionReplayEngine.replay_decision` L60 -> `ImmutableDict` [CALL/CONDITIONAL]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Reruns past Decision cycle executions in a read-only sandboxed replay container. Intercepts dynamic calls to guarantee 100% determinism.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionReplayEngine.replay_decision` L18.
- 3 conditional wire(s) fire only under feature/config guards: DecisionContext, ImmutableDict.__init__, ImmutableDict.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/serialization/deserializer.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/serialization/deserializer.py:1-87` (verified length 87 lines, 3149 bytes).
- Classes: `DecisionDeserializer` L67-87 (bases: object, 3 methods).
- Module functions: `parse_field_val()` L10, `from_dict()` L44.
- Owned state: module-level definitions only (1 classes, 2 functions)
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/serialization/deserializer.py` x4 (e.g. `from_dict`); `systems/decision/replay.py` x2 (e.g. `DecisionDeserializer.deserialize_from_json`); `systems/decision/history/backend.py` x1 (e.g. `DecisionDeserializer.deserialize_from_json`).

Outgoing callees/channels: `CALL from_dict` x3; `CALL ImmutableDict.__init__` x1; `CALL ImmutableDict` x1; `CALL parse_field_val` x1.

Evidence lines: `systems/decision/serialization/deserializer.py:32 -> systems/decision/models.py:ImmutableDict.__init__`, `systems/decision/serialization/deserializer.py:32 -> systems/decision/models.py:ImmutableDict`, `systems/decision/serialization/deserializer.py:40 -> systems/decision/serialization/deserializer.py:from_dict`, `systems/decision/serialization/deserializer.py:56 -> systems/decision/serialization/deserializer.py:parse_field_val`, `systems/decision/serialization/deserializer.py:75 -> systems/decision/serialization/deserializer.py:from_dict`, `systems/decision/serialization/deserializer.py:81 -> systems/decision/serialization/deserializer.py:from_dict`.

```mermaid
flowchart LR
  nDecisionDeserializer["DecisionDeserializer (L67-87)"]
  nparse_field_val(["parse_field_val() L10"])
  nfrom_dict(["from_dict() L44"])
  nparse_field_val -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nparse_field_val -->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
  nparse_field_val -->|"from_dict"| t_nfrom_dictfrom_dict["from_dict @systems/decision/serialization/deserializer.py"]
  nfrom_dict -->|"parse_field_val"| t_nparse_field_valparse_field_val["parse_field_val @systems/decision/serialization/deserializer.py"]
  nDecisionDeserializer_deserialize_from_dict -->|"from_dict"| t_nfrom_dictfrom_dict["from_dict @systems/decision/serialization/deserializer.py"]
  nDecisionDeserializer_deserialize_from_json -->|"from_dict"| t_nfrom_dictfrom_dict["from_dict @systems/decision/serialization/deserializer.py"]
  i_nSQLiteHistoryBackend_fetch_resultsystems_decision_history_ba["SQLiteHistoryBackend.fetch_result"] --> nsystems_decision_serialization_deserializer_py
  i_nDecisionReplayEngine_replay_decisionsystems_decision_replay_["DecisionReplayEngine.replay_decision"] --> nsystems_decision_serialization_deserializer_py
  i_nDecisionReplayEngine_replay_decisionsystems_decision_replay_["DecisionReplayEngine.replay_decision"] --> nsystems_decision_serialization_deserializer_py
  i_nparse_field_valsystems_decision_serialization_deserializer_p["parse_field_val"] --> nparse_field_val
  i_nfrom_dictsystems_decision_serialization_deserializer_py_56__["from_dict"] --> nfrom_dict
  i_nDecisionDeserializer_deserialize_from_dictsystems_decision_s["DecisionDeserializer.deserialize_from_dict"] --> nsystems_decision_serialization_deserializer_py
  i_nDecisionDeserializer_deserialize_from_jsonsystems_decision_s["DecisionDeserializer.deserialize_from_json"] --> nsystems_decision_serialization_deserializer_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `parse_field_val` L32 -> `ImmutableDict.__init__` [CALL/LIVE_WIRED]
1. `parse_field_val` L32 -> `ImmutableDict` [CALL/LIVE_WIRED]
1. `parse_field_val` L40 -> `from_dict` [CALL/LIVE_WIRED]
1. `from_dict` L56 -> `parse_field_val` [CALL/LIVE_WIRED]
1. `DecisionDeserializer.deserialize_from_dict` L75 -> `from_dict` [CALL/LIVE_WIRED]
1. `DecisionDeserializer.deserialize_from_json` L81 -> `from_dict` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Deserializes Decision Engine canonical models from dict, JSON, and raw bytes. Ignores unknown attributes and maps default values for version compatibility.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionDeserializer.deserialize_from_dict` L73, `DecisionDeserializer.deserialize_from_bytes` L84.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/serialization/migration.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/serialization/migration.py:1-34` (verified length 34 lines, 1262 bytes).
- Classes: `DecisionSchemaMigrator` L5-34 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nDecisionSchemaMigrator["DecisionSchemaMigrator (L5-34)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Schema migration utility for the Decision Engine data payloads. Translates legacy serializations forward to align with the current Schema Version (1).*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionSchemaMigrator.migrate_payload` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `systems/decision/serialization/serializer.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/serialization/serializer.py:1-64` (verified length 64 lines, 2672 bytes).
- Classes: `DecisionSerializer` L35-64 (bases: object, 4 methods).
- Module functions: `to_dict()` L11.
- Owned state: module-level definitions only (1 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/history/backend.py` x2 (e.g. `DecisionSerializer.serialize_to_json`); `systems/decision/system.py` x2 (e.g. `DecisionSerializer.serialize_to_json`).

```mermaid
flowchart LR
  nDecisionSerializer["DecisionSerializer (L35-64)"]
  nto_dict(["to_dict() L11"])
  i_nSQLiteHistoryBackend_save_resultsystems_decision_history_bac["SQLiteHistoryBackend.save_result"] --> nsystems_decision_serialization_serializer_py
  i_nCloudHistoryBackend__flush_batchsystems_decision_history_bac["CloudHistoryBackend._flush_batch"] --> nsystems_decision_serialization_serializer_py
  i_nDecisionEngine_decidesystems_decision_system_py_362____syste["DecisionEngine.decide"] --> nsystems_decision_serialization_serializer_py
  i_nDecisionEngine_decidesystems_decision_system_py_363____syste["DecisionEngine.decide"] --> nsystems_decision_serialization_serializer_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Handles deterministic serialization of Decision Engine canonical models to dict, JSON, and raw bytes, as well as generating stable SHA-256 hashes.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionSerializer.serialize_to_dict` L41, `DecisionSerializer.serialize_to_bytes` L55, `DecisionSerializer.generate_stable_hash` L61.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/statistics/tracker.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/statistics/tracker.py:1-80` (verified length 80 lines, 3074 bytes).
- Classes: `DecisionStatisticsTracker` L7-80 (bases: BaseStatistics, 8 methods).
- Owned state: instance attributes `DecisionStatisticsTracker._lock` L13, `DecisionStatisticsTracker._latencies` L14, `DecisionStatisticsTracker._confidences` L15, `DecisionStatisticsTracker._risks` L16, `DecisionStatisticsTracker._latency_sum` L18, `DecisionStatisticsTracker._confidence_sum` L19, `DecisionStatisticsTracker._risk_sum` L20, `DecisionStatisticsTracker.policy_violations` L22, `DecisionStatisticsTracker.total_processed` L23, `DecisionStatisticsTracker.approved_count` L24, `DecisionStatisticsTracker.rejected_count` L25
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/health/monitor.py` x2 (e.g. `DecisionStatisticsTracker.get_worst_latency`).

```mermaid
flowchart LR
  nDecisionStatisticsTracker["DecisionStatisticsTracker (L7-80)"]
  i_nDecisionHealthMonitor_get_healthsystems_decision_health_moni["DecisionHealthMonitor.get_health"] --> nsystems_decision_statistics_tracker_py
  i_nDecisionHealthMonitor_get_healthsystems_decision_health_moni["DecisionHealthMonitor.get_health"] --> nsystems_decision_statistics_tracker_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe tracker computing O(1) rolling averages of execution latency, confidence metrics, and risk metrics using collections.deque.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionStatisticsTracker.record_metrics` L27, `DecisionStatisticsTracker.record_decision_flow` L36, `DecisionStatisticsTracker.increment_policy_violations` L54, `DecisionStatisticsTracker.get_average_confidence` L65, `DecisionStatisticsTracker.get_average_risk` L71.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/system.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/system.py:1-397` (verified length 397 lines, 18324 bytes).
- Classes: `DecisionEngine` L18-397 (bases: IDecisionEngine, 6 methods).
- Owned state: instance attributes `DecisionEngine.config` L38, `DecisionEngine.exploration_rate` L39, `DecisionEngine.verification_strictness` L40, `DecisionEngine.history_backend` L43, `DecisionEngine.tracker` L44, `DecisionEngine.metrics` L45, `DecisionEngine.telemetry` L46, `DecisionEngine.budget_manager` L47, `DecisionEngine.health_monitor` L49, `DecisionEngine.hooks` L52, `DecisionEngine.generator` L55, `DecisionEngine.evidence_resolver` L56 (+4 more)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 32.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x2 (e.g. `DecisionEngine.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `DecisionEngine.__init__`).

Outgoing callees/channels: `CALL DecisionComponentFactory.create_default` x13; `CALL ImmutableDict.__init__` x3; `CALL ImmutableDict` x3; `CALL DecisionExplanation` x2; `CALL DecisionSerializer.serialize_to_json` x2; `CALL DecisionComponentFactory.register_defaults` x1; `CALL DecisionConfig` x1; `CALL CandidateDecision` x1; `CALL DecisionInput` x1; `CALL ApprovedDecision` x1; `CALL RejectedDecision` x1; `CALL DecisionStatistics` x1.

Evidence lines: `systems/decision/system.py:37 -> systems/decision/factory.py:DecisionComponentFactory.register_defaults`, `systems/decision/system.py:38 -> systems/decision/config.py:DecisionConfig`, `systems/decision/system.py:43 -> systems/decision/factory.py:DecisionComponentFactory.create_default`, `systems/decision/system.py:44 -> systems/decision/factory.py:DecisionComponentFactory.create_default`, `systems/decision/system.py:45 -> systems/decision/factory.py:DecisionComponentFactory.create_default`, `systems/decision/system.py:46 -> systems/decision/factory.py:DecisionComponentFactory.create_default`, `systems/decision/system.py:47 -> systems/decision/factory.py:DecisionComponentFactory.create_default`, `systems/decision/system.py:49 -> systems/decision/factory.py:DecisionComponentFactory.create_default`.

```mermaid
flowchart LR
  nDecisionEngine["DecisionEngine (L18-397)"]
  nDecisionEngine___init__ -->|"register_defaults"| t_nDecisionComponentFactoryDecisionComponentFactory_register_de["DecisionComponentFactory.register_defaults @systems/decision/factory.py"]
  nDecisionEngine___init__ -->|"DecisionConfig"| t_nDecisionConfigDecisionConfig["DecisionConfig @systems/decision/config.py"]
  nDecisionEngine___init__ -->|"create_default"| t_nDecisionComponentFactoryDecisionComponentFactory_create_defa["DecisionComponentFactory.create_default @systems/decision/factory.py"]
  nDecisionEngine_generate_candidates -->|"CandidateDecision"| t_nCandidateDecisionCandidateDecision["CandidateDecision @models/cycle_models.py"]
  nDecisionEngine_decide -.->|"DecisionInput"| t_nDecisionInputDecisionInput["DecisionInput @systems/decision/models.py"]
  nDecisionEngine_decide -->|"ApprovedDecision"| t_nApprovedDecisionApprovedDecision["ApprovedDecision @systems/decision/models.py"]
  nDecisionEngine_decide -->|"DecisionExplanation"| t_nDecisionExplanationDecisionExplanation["DecisionExplanation @systems/decision/models.py"]
  nDecisionEngine_decide -->|"__init__"| t_nImmutableDictImmutableDict___init__["ImmutableDict.__init__ @systems/decision/models.py"]
  nDecisionEngine_decide -->|"ImmutableDict"| t_nImmutableDictImmutableDict["ImmutableDict @systems/decision/models.py"]
  nDecisionEngine_decide -->|"RejectedDecision"| t_nRejectedDecisionRejectedDecision["RejectedDecision @systems/decision/models.py"]
  nDecisionEngine_decide -->|"DecisionStatistics"| t_nDecisionStatisticsDecisionStatistics["DecisionStatistics @systems/decision/models.py"]
  nDecisionEngine_decide -->|"DecisionResult"| t_nDecisionResultDecisionResult["DecisionResult @systems/decision/models.py"]
  nDecisionEngine_decide -->|"serialize_to_json"| t_nDecisionSerializerDecisionSerializer_serialize_to_json["DecisionSerializer.serialize_to_json @systems/decision/serialization/serializer.py"]
  nDecisionEngine_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  i_nSubsystemResolver_get_decision_enginesystems_brain_builder_p["SubsystemResolver.get_decision_engine"] --> nsystems_decision_system_py
  i_nSubsystemResolver_get_decision_enginesystems_brain_builder_p["SubsystemResolver.get_decision_engine"] --> nsystems_decision_system_py
  i_nSubsystemResolver_get_decision_enginesystems_language_backup["SubsystemResolver.get_decision_engine"] --> nsystems_decision_system_py
  i_nSubsystemResolver_get_decision_enginesystems_language_backup["SubsystemResolver.get_decision_engine"] --> nsystems_decision_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionEngine.__init__` L37 -> `DecisionComponentFactory.register_defaults` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L38 -> `DecisionConfig` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L43 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L44 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L45 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L46 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L47 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L49 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L52 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L55 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L56 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L57 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L58 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]
1. `DecisionEngine.__init__` L59 -> `DecisionComponentFactory.create_default` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 90, 185)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Main system orchestrator for the Phase 11 Decision Engine. Executes a 15-stage sequential read-only pipeline.*.
- [INFERRED] The file is a systems module wired through 18 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 32 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/decision/system.py:90, 185 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 90,185).
- Dead callables in this file: `DecisionEngine.name` L63, `DecisionEngine.initialize` L66, `DecisionEngine.generate_candidates` L100, `DecisionEngine.decide` L119, `DecisionEngine.get_health_status` L372.
- 1 conditional wire(s) fire only under feature/config guards: DecisionInput.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/decision/validation/constraint_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/validation/constraint_validator.py:1-43` (verified length 43 lines, 1918 bytes).
- Classes: `ConstraintValidator` L6-43 (bases: IConstraintValidator, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/ranking/scorer.py` x3 (e.g. `ConstraintValidator.__init__`); `systems/value/factory.py` x1 (e.g. `ConstraintValidator.__init__`).

```mermaid
flowchart LR
  nConstraintValidator["ConstraintValidator (L6-43)"]
  i_nCandidateScorer___init__systems_decision_ranking_scorer_py_2["CandidateScorer.__init__"] --> nsystems_decision_validation_constraint_validator_py
  i_nCandidateScorer___init__systems_decision_ranking_scorer_py_2["CandidateScorer.__init__"] --> nsystems_decision_validation_constraint_validator_py
  i_nCandidateScorer_score_candidatesystems_decision_ranking_scor["CandidateScorer.score_candidate"] --> nsystems_decision_validation_constraint_validator_py
  i_nValueFactory_create_default_registrysystems_value_factory_py["ValueFactory.create_default_registry"] --> nsystems_decision_validation_constraint_validator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 1 handler(s) degrade silently (line 21)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Verifies if a candidate action satisfies context safety constraints, deadlines, and boundary parameters.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **SWALLOWED_RETURN_DEFAULT x1** at systems/decision/validation/constraint_validator.py:21 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SWALLOWED_RETURN_DEFAULT(x1 @ 21).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/validation/policy_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/validation/policy_validator.py:1-41` (verified length 41 lines, 1835 bytes).
- Classes: `PolicyValidator` L6-41 (bases: IPolicyValidator, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/decision/ranking/scorer.py` x2 (e.g. `PolicyValidator`).

```mermaid
flowchart LR
  nPolicyValidator["PolicyValidator (L6-41)"]
  i_nCandidateScorer___init__systems_decision_ranking_scorer_py_2["CandidateScorer.__init__"] --> nsystems_decision_validation_policy_validator_py
  i_nCandidateScorer_score_candidatesystems_decision_ranking_scor["CandidateScorer.score_candidate"] --> nsystems_decision_validation_policy_validator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Compares candidate actions against behavioral policy guidelines, enforcing isolation scopes and priority overrides.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/decision/validation/validators.py`

### Q1. WHAT IS IT?

- Path: `systems/decision/validation/validators.py:1-62` (verified length 62 lines, 2973 bytes).
- Classes: `DecisionValidator` L9-62 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL ValidationError` x7.

Evidence lines: `systems/decision/validation/validators.py:33 -> systems/decision/exceptions.py:ValidationError`, `systems/decision/validation/validators.py:37 -> systems/decision/exceptions.py:ValidationError`, `systems/decision/validation/validators.py:40 -> systems/decision/exceptions.py:ValidationError`, `systems/decision/validation/validators.py:50 -> systems/decision/exceptions.py:ValidationError`, `systems/decision/validation/validators.py:54 -> systems/decision/exceptions.py:ValidationError`, `systems/decision/validation/validators.py:58 -> systems/decision/exceptions.py:ValidationError`, `systems/decision/validation/validators.py:62 -> systems/decision/exceptions.py:ValidationError`.

```mermaid
flowchart LR
  nDecisionValidator["DecisionValidator (L9-62)"]
  nDecisionValidator_validate_schema -.->|"ValidationError"| t_nValidationErrorValidationError["ValidationError @systems/decision/exceptions.py"]
  nDecisionValidator_validate_cross_fields -->|"ValidationError"| t_nValidationErrorValidationError["ValidationError @systems/decision/exceptions.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DecisionValidator.validate_schema` L33 -> `ValidationError` [CALL/CONDITIONAL]
1. `DecisionValidator.validate_schema` L37 -> `ValidationError` [CALL/LIVE_WIRED]
1. `DecisionValidator.validate_schema` L40 -> `ValidationError` [CALL/CONDITIONAL]
1. `DecisionValidator.validate_cross_fields` L50 -> `ValidationError` [CALL/LIVE_WIRED]
1. `DecisionValidator.validate_cross_fields` L54 -> `ValidationError` [CALL/LIVE_WIRED]
1. `DecisionValidator.validate_cross_fields` L58 -> `ValidationError` [CALL/LIVE_WIRED]
1. `DecisionValidator.validate_cross_fields` L62 -> `ValidationError` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Validation service for the Decision Engine, executing structural range validations and cross-field consistency checks.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 7 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DecisionValidator.validate_uuid` L15, `DecisionValidator.validate_range` L25, `DecisionValidator.validate_schema` L30, `DecisionValidator.validate_cross_fields` L43.
- 2 conditional wire(s) fire only under feature/config guards: ValidationError, ValidationError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/emotion/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Phase 18 Subsystem: Emotion & Affective Intelligence System.*

- Path: `systems/emotion/__init__.py:1-18` (verified length 18 lines, 513 bytes).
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

- [INFERRED] Stated intent: *Phase 18 Subsystem: Emotion & Affective Intelligence System.*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/emotion/config.py`

### Q1. WHAT IS IT?

- Path: `systems/emotion/config.py:1-80` (verified length 80 lines, 3449 bytes).
- Classes: `EmotionConfig` L6-80 (bases: object, 5 methods).
- Owned state: instance attributes `EmotionConfig.baseline_pad` L42, `EmotionConfig.baseline_drives` L49, `EmotionConfig.default_personality` L51, `EmotionConfig.empathy_sensitivity` L74, `EmotionConfig.threat_arousal_threshold` L76, `EmotionConfig.pad_decay_rate` L78, `EmotionConfig.drive_decay_rate` L80
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/emotion/system.py` x1 (e.g. `EmotionConfig`).

Outgoing callees/channels: `CALL PADState` x2; `CALL DriveState` x1.

Evidence lines: `systems/emotion/config.py:10 -> systems/emotion/models.py:PADState`, `systems/emotion/config.py:11 -> systems/emotion/models.py:DriveState`, `systems/emotion/config.py:47 -> systems/emotion/models.py:PADState`.

```mermaid
flowchart LR
  nEmotionConfig["EmotionConfig (L6-80)"]
  n_module_ -->|"PADState"| t_nPADStatePADState["PADState @systems/emotion/models.py"]
  n_module_ -->|"DriveState"| t_nDriveStateDriveState["DriveState @systems/emotion/models.py"]
  nEmotionConfig_adapt_baselines -->|"PADState"| t_nPADStatePADState["PADState @systems/emotion/models.py"]
  i_nEmotionSystem___init__systems_emotion_system_py_37____system["EmotionSystem.__init__"] --> nsystems_emotion_config_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `<module>` L10 -> `PADState` [CALL/LIVE_WIRED]
1. `<module>` L11 -> `DriveState` [CALL/LIVE_WIRED]
1. `EmotionConfig.adapt_baselines` L47 -> `PADState` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Configuration parameters for the Emotion Subsystem.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `EmotionConfig.adapt_baselines` L30, `EmotionConfig.baseline_pleasure` L54, `EmotionConfig.baseline_arousal` L58, `EmotionConfig.baseline_dominance` L62, `EmotionConfig.adapt_parameters` L65.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/emotion/core/empathy_mirror.py`

### Q1. WHAT IS IT?

- Path: `systems/emotion/core/empathy_mirror.py:1-193` (verified length 193 lines, 8428 bytes).
- Classes: `EmpathyMirrorEngine` L4-193 (bases: object, 7 methods).
- Owned state: instance attributes `EmpathyMirrorEngine.negative_keywords` L19, `EmpathyMirrorEngine.positive_keywords` L20, `EmpathyMirrorEngine.keyword_weights` L21, `EmpathyMirrorEngine.pos_base` L22, `EmpathyMirrorEngine.pos_scale` L23, `EmpathyMirrorEngine.neg_base` L24, `EmpathyMirrorEngine.neg_scale` L25, `EmpathyMirrorEngine._fast_model` L26; SQLite handles ['db_path = os.path.normpath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "Runtime", "core", "evolution_store.db"))', 'with sqlite3.connect(db_path) as conn:']
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/emotion/system.py` x4 (e.g. `EmpathyMirrorEngine.__init__`); `systems/emotion/core/empathy_mirror.py` x2 (e.g. `EmpathyMirrorEngine._hydrate_from_db`).

Outgoing callees/channels: `CALL EmpathyMirrorEngine._hydrate_from_db` x1; `DB_CONNECT sqlite3.connect` x1; `DB_READ sqlite3.Cursor.execute` x1; `CALL FastSemanticModel.__init__` x1; `CALL FastSemanticModel` x1; `CALL EmpathyMirrorEngine._get_fast_model` x1; `CALL EmpathySignal` x1; `CALL PADState` x1.

Evidence lines: `systems/emotion/core/empathy_mirror.py:18 -> systems/emotion/core/empathy_mirror.py:EmpathyMirrorEngine._hydrate_from_db`, `systems/emotion/core/empathy_mirror.py:36 -> external:sqlite3.connect`, `systems/emotion/core/empathy_mirror.py:37 -> external:sqlite3.Cursor.execute`, `systems/emotion/core/empathy_mirror.py:54 -> systems/language/pipeline/fast_semantic_model.py:FastSemanticModel.__init__`, `systems/emotion/core/empathy_mirror.py:54 -> systems/language/pipeline/fast_semantic_model.py:FastSemanticModel`, `systems/emotion/core/empathy_mirror.py:143 -> systems/emotion/core/empathy_mirror.py:EmpathyMirrorEngine._get_fast_model`, `systems/emotion/core/empathy_mirror.py:161 -> systems/emotion/models.py:EmpathySignal`, `systems/emotion/core/empathy_mirror.py:189 -> systems/emotion/models.py:PADState`.

```mermaid
flowchart LR
  nEmpathyMirrorEngine["EmpathyMirrorEngine (L4-193)"]
  nEmpathyMirrorEngine___init__ -->|"_hydrate_from_db"| t_nEmpathyMirrorEngineEmpathyMirrorEngine__hydrate_from_db["EmpathyMirrorEngine._hydrate_from_db @systems/emotion/core/empathy_mirror.py"]
  nEmpathyMirrorEngine__hydrate_from_db -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nEmpathyMirrorEngine__hydrate_from_db -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nEmpathyMirrorEngine__get_fast_model -.->|"__init__"| t_nFastSemanticModelFastSemanticModel___init__["FastSemanticModel.__init__ @systems/language/pipeline/fast_semantic_model.py"]
  nEmpathyMirrorEngine__get_fast_model -.->|"FastSemanticModel"| t_nFastSemanticModelFastSemanticModel["FastSemanticModel @systems/language/pipeline/fast_semantic_model.py"]
  nEmpathyMirrorEngine_detect_user_affect -->|"_get_fast_model"| t_nEmpathyMirrorEngineEmpathyMirrorEngine__get_fast_model["EmpathyMirrorEngine._get_fast_model @systems/emotion/core/empathy_mirror.py"]
  nEmpathyMirrorEngine_detect_user_affect -->|"EmpathySignal"| t_nEmpathySignalEmpathySignal["EmpathySignal @systems/emotion/models.py"]
  nEmpathyMirrorEngine_calculate_mirrored_pad -->|"PADState"| t_nPADStatePADState["PADState @systems/emotion/models.py"]
  i_nEmpathyMirrorEngine___init__systems_emotion_core_empathy_mir["EmpathyMirrorEngine.__init__"] --> nsystems_emotion_core_empathy_mirror_py
  i_nEmpathyMirrorEngine_detect_user_affectsystems_emotion_core_e["EmpathyMirrorEngine.detect_user_affect"] --> nsystems_emotion_core_empathy_mirror_py
  i_nEmotionSystem___init__systems_emotion_system_py_46____system["EmotionSystem.__init__"] --> nsystems_emotion_core_empathy_mirror_py
  i_nEmotionSystem___init__systems_emotion_system_py_46____system["EmotionSystem.__init__"] --> nsystems_emotion_core_empathy_mirror_py
  i_nEmotionSystem_perceive_affectsystems_emotion_system_py_170__["EmotionSystem.perceive_affect"] --> nsystems_emotion_core_empathy_mirror_py
  i_nEmotionSystem_perceive_affectsystems_emotion_system_py_174__["EmotionSystem.perceive_affect"] --> nsystems_emotion_core_empathy_mirror_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EmpathyMirrorEngine.__init__` L18 -> `EmpathyMirrorEngine._hydrate_from_db` [CALL/LIVE_WIRED]
1. `EmpathyMirrorEngine._hydrate_from_db` L36 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `EmpathyMirrorEngine._hydrate_from_db` L37 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `EmpathyMirrorEngine._get_fast_model` L54 -> `FastSemanticModel.__init__` [CALL/CONDITIONAL]
1. `EmpathyMirrorEngine._get_fast_model` L54 -> `FastSemanticModel` [CALL/CONDITIONAL]
1. `EmpathyMirrorEngine.detect_user_affect` L143 -> `EmpathyMirrorEngine._get_fast_model` [CALL/LIVE_WIRED]
1. `EmpathyMirrorEngine.detect_user_affect` L161 -> `EmpathySignal` [CALL/LIVE_WIRED]
1. `EmpathyMirrorEngine.calculate_mirrored_pad` L189 -> `PADState` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 47, 55, 101, 109)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Real-time Empathy Mirroring Engine. Detects user emotion from text/voice/face and mirrors sympathy into internal Brain PAD state. Hydrates affective lexicon dynamically from persistent evolution_store*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 8 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x3** at systems/emotion/core/empathy_mirror.py:47, 101, 109 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x2** at systems/emotion/core/empathy_mirror.py:47, 55 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x3 @ 47,101,109); SQLITE_HANDLE(x2 @ 34,36); BROAD_EXCEPT(x2 @ 47,55).
- Dead callables in this file: `EmpathyMirrorEngine.register_keyword` L59, `EmpathyMirrorEngine.tune_sentiment_formula` L70.
- 2 conditional wire(s) fire only under feature/config guards: FastSemanticModel.__init__, FastSemanticModel.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/emotion/core/plutchik_wheel.py`

### Q1. WHAT IS IT?

- Path: `systems/emotion/core/plutchik_wheel.py:1-108` (verified length 108 lines, 4646 bytes).
- Classes: `PlutchikWheelEngine` L5-108 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/emotion/system.py` x5 (e.g. `PlutchikWheelEngine.map_pad_to_primary_emotion`); `systems/emotion/core/plutchik_wheel.py` x1 (e.g. `PlutchikWheelEngine.map_pad_to_primary_emotion`).

Outgoing callees/channels: `CALL PlutchikWheelEngine.map_pad_to_primary_emotion` x1.

Evidence lines: `systems/emotion/core/plutchik_wheel.py:107 -> systems/emotion/core/plutchik_wheel.py:PlutchikWheelEngine.map_pad_to_primary_emotion`.

```mermaid
flowchart LR
  nPlutchikWheelEngine["PlutchikWheelEngine (L5-108)"]
  nPlutchikWheelEngine_derive_secondary_feelings -->|"map_pad_to_primary_emotion"| t_nPlutchikWheelEnginePlutchikWheelEngine_map_pad_to_primary_em["PlutchikWheelEngine.map_pad_to_primary_emotion @systems/emotion/core/plutchik_wheel.py"]
  i_nPlutchikWheelEngine_derive_secondary_feelingssystems_emotion["PlutchikWheelEngine.derive_secondary_feelings"] --> nsystems_emotion_core_plutchik_wheel_py
  i_nEmotionSystem_save_state_to_disksystems_emotion_system_py_67["EmotionSystem.save_state_to_disk"] --> nsystems_emotion_core_plutchik_wheel_py
  i_nEmotionSystem_get_health_statussystems_emotion_system_py_129["EmotionSystem.get_health_status"] --> nsystems_emotion_core_plutchik_wheel_py
  i_nEmotionSystem_evaluate_affective_biassystems_emotion_system_["EmotionSystem.evaluate_affective_bias"] --> nsystems_emotion_core_plutchik_wheel_py
  i_nEmotionSystem_evaluate_affective_biassystems_emotion_system_["EmotionSystem.evaluate_affective_bias"] --> nsystems_emotion_core_plutchik_wheel_py
  i_nEmotionSystem_get_vocal_affect_paramssystems_emotion_system_["EmotionSystem.get_vocal_affect_params"] --> nsystems_emotion_core_plutchik_wheel_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PlutchikWheelEngine.derive_secondary_feelings` L107 -> `PlutchikWheelEngine.map_pad_to_primary_emotion` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Algorithmic mapping engine connecting 3D PAD Affect Space to Plutchik's 8 Primary Human Emotions and Complex Secondary Affects.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **DEFAULT_ZERO x3** at systems/emotion/core/plutchik_wheel.py:75, 76, 77 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x3 @ 75,76,77).
- Dead callables in this file: `PlutchikWheelEngine.tune_thresholds` L20.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/emotion/core/vocal_affect_mapper.py`

### Q1. WHAT IS IT?

- Path: `systems/emotion/core/vocal_affect_mapper.py:1-49` (verified length 49 lines, 1994 bytes).
- Classes: `VocalAffectMapper` L4-49 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/emotion/system.py` x1 (e.g. `VocalAffectMapper.map_pad_to_vocal_params`).

```mermaid
flowchart LR
  nVocalAffectMapper["VocalAffectMapper (L4-49)"]
  i_nEmotionSystem_get_vocal_affect_paramssystems_emotion_system_["EmotionSystem.get_vocal_affect_params"] --> nsystems_emotion_core_vocal_affect_mapper_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Maps internal PAD state and dominant mood to human-like TTS speech parameters: pitch, tempo, volume, and conversational pause duration.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/emotion/interfaces.py`

### Q1. WHAT IS IT?

- Path: `systems/emotion/interfaces.py:1-37` (verified length 37 lines, 1280 bytes).
- Classes: `IEmotionSystem` L6-37 (bases: ICognitiveSystem, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIEmotionSystem["IEmotionSystem (L6-37)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract Base Class for Phase 18 Emotion & Affective Intelligence System.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/emotion/models.py`

### Q1. WHAT IS IT?

- Path: `systems/emotion/models.py:1-118` (verified length 118 lines, 4093 bytes).
- Classes: `PADState` L7-31 (bases: object, 2 methods); `DriveState` L35-55 (bases: object, 1 methods); `PersonalityProfile` L59-82 (bases: object, 1 methods); `EmpathySignal` L86-94 (bases: object, 0 methods); `AffectiveContext` L98-106 (bases: object, 0 methods); `EmotionalTag` L110-118 (bases: object, 0 methods).
- Owned state: module-level definitions only (6 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 13, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/emotion/system.py` x6 (e.g. `PADState`); `systems/emotion/config.py` x3 (e.g. `PADState`); `systems/emotion/core/empathy_mirror.py` x2 (e.g. `EmpathySignal`); `systems/self_modification/evolution_engine.py` x2 (e.g. `PADState`).

```mermaid
flowchart LR
  nPADState["PADState (L7-31)"]
  nDriveState["DriveState (L35-55)"]
  nPersonalityProfile["PersonalityProfile (L59-82)"]
  nEmpathySignal["EmpathySignal (L86-94)"]
  nAffectiveContext["AffectiveContext (L98-106)"]
  nEmotionalTag["EmotionalTag (L110-118)"]
  i_n_module_systems_emotion_config_py_10____systems_emotion_mode["<module>"] --> nsystems_emotion_models_py
  i_n_module_systems_emotion_config_py_11____systems_emotion_mode["<module>"] --> nsystems_emotion_models_py
  i_nEmotionConfig_adapt_baselinessystems_emotion_config_py_47___["EmotionConfig.adapt_baselines"] --> nsystems_emotion_models_py
  i_nEmpathyMirrorEngine_detect_user_affectsystems_emotion_core_e["EmpathyMirrorEngine.detect_user_affect"] --> nsystems_emotion_models_py
  i_nEmpathyMirrorEngine_calculate_mirrored_padsystems_emotion_co["EmpathyMirrorEngine.calculate_mirrored_pad"] --> nsystems_emotion_models_py
  i_nEmotionSystem_load_state_from_disksystems_emotion_system_py_["EmotionSystem.load_state_from_disk"] --> nsystems_emotion_models_py
  i_nEmotionSystem_evaluate_affective_biassystems_emotion_system_["EmotionSystem.evaluate_affective_bias"] --> nsystems_emotion_models_py
  i_nEmotionSystem_update_homeostasissystems_emotion_system_py_23["EmotionSystem.update_homeostasis"] --> nsystems_emotion_models_py
  i_nEmotionSystem_update_homeostasissystems_emotion_system_py_23["EmotionSystem.update_homeostasis"] --> nsystems_emotion_models_py
  i_nEmotionSystem_update_homeostasissystems_emotion_system_py_24["EmotionSystem.update_homeostasis"] --> nsystems_emotion_models_py
  i_nEmotionSystem_update_homeostasissystems_emotion_system_py_25["EmotionSystem.update_homeostasis"] --> nsystems_emotion_models_py
  i_nExperienceEvolutionEngine_hydrate_subsystemssystems_self_mod["ExperienceEvolutionEngine.hydrate_subsystems"] --> nsystems_emotion_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *3-Dimensional PAD (Pleasure-Arousal-Dominance) Affect Vector. - valence: [-1.0 ..*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 13 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PADState.evolve` L24, `DriveState.evolve` L44, `PersonalityProfile.evolve` L70.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/emotion/system.py`

### Q1. WHAT IS IT?

- Path: `systems/emotion/system.py:1-267` (verified length 267 lines, 12663 bytes).
- Classes: `EmotionSystem` L19-267 (bases: IEmotionSystem, 11 methods).
- Owned state: instance attributes `EmotionSystem._lock` L36, `EmotionSystem.config` L37, `EmotionSystem.personality` L38, `EmotionSystem.current_pad` L40, `EmotionSystem.current_drives` L41, `EmotionSystem.last_empathy_signal` L42, `EmotionSystem.failed_action_count` L43, `EmotionSystem._state` L45, `EmotionSystem.empathy_engine` L46
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 24.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x2 (e.g. `EmotionSystem.__init__`); `systems/executive/executive.py` x2 (e.g. `EmotionSystem.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `EmotionSystem.__init__`).

Outgoing callees/channels: `CALL PlutchikWheelEngine.map_pad_to_primary_emotion` x4; `CALL PADState` x4; `CALL ExperienceEvolutionStore.__init__` x2; `CALL ExperienceEvolutionStore` x2; `CALL EmotionConfig` x1; `CALL EmpathyMirrorEngine.__init__` x1; `CALL EmpathyMirrorEngine` x1; `CALL ExperienceEvolutionStore.commit_mood_trajectory` x1; `CALL ExperienceEvolutionStore.load_latest_mood` x1; `CALL HealthStatus` x1; `CALL EmpathyMirrorEngine.detect_user_affect` x1; `CALL EmpathyMirrorEngine.calculate_mirrored_pad` x1.

Evidence lines: `systems/emotion/system.py:37 -> systems/emotion/config.py:EmotionConfig`, `systems/emotion/system.py:46 -> systems/emotion/core/empathy_mirror.py:EmpathyMirrorEngine.__init__`, `systems/emotion/system.py:46 -> systems/emotion/core/empathy_mirror.py:EmpathyMirrorEngine`, `systems/emotion/system.py:67 -> systems/emotion/core/plutchik_wheel.py:PlutchikWheelEngine.map_pad_to_primary_emotion`, `systems/emotion/system.py:86 -> systems/self_modification/evolution_engine.py:ExperienceEvolutionStore.__init__`, `systems/emotion/system.py:86 -> systems/self_modification/evolution_engine.py:ExperienceEvolutionStore`, `systems/emotion/system.py:90 -> systems/self_modification/evolution_engine.py:ExperienceEvolutionStore.commit_mood_trajectory`, `systems/emotion/system.py:102 -> systems/self_modification/evolution_engine.py:ExperienceEvolutionStore.__init__`.

```mermaid
flowchart LR
  nEmotionSystem["EmotionSystem (L19-267)"]
  nEmotionSystem___init__ -->|"EmotionConfig"| t_nEmotionConfigEmotionConfig["EmotionConfig @systems/emotion/config.py"]
  nEmotionSystem___init__ -->|"__init__"| t_nEmpathyMirrorEngineEmpathyMirrorEngine___init__["EmpathyMirrorEngine.__init__ @systems/emotion/core/empathy_mirror.py"]
  nEmotionSystem___init__ -->|"EmpathyMirrorEngine"| t_nEmpathyMirrorEngineEmpathyMirrorEngine["EmpathyMirrorEngine @systems/emotion/core/empathy_mirror.py"]
  nEmotionSystem_save_state_to_disk -.->|"map_pad_to_primary_emotion"| t_nPlutchikWheelEnginePlutchikWheelEngine_map_pad_to_primary_em["PlutchikWheelEngine.map_pad_to_primary_emotion @systems/emotion/core/plutchik_wheel.py"]
  nEmotionSystem_save_state_to_disk -.->|"__init__"| t_nExperienceEvolutionStoreExperienceEvolutionStore___init__["ExperienceEvolutionStore.__init__ @systems/self_modification/evolution_engine.py"]
  nEmotionSystem_save_state_to_disk -.->|"ExperienceEvolutionStore"| t_nExperienceEvolutionStoreExperienceEvolutionStore["ExperienceEvolutionStore @systems/self_modification/evolution_engine.py"]
  nEmotionSystem_save_state_to_disk -.->|"commit_mood_trajectory"| t_nExperienceEvolutionStoreExperienceEvolutionStore_commit_mood["ExperienceEvolutionStore.commit_mood_trajectory @systems/self_modification/evolution_engine.py"]
  nEmotionSystem_load_state_from_disk -.->|"__init__"| t_nExperienceEvolutionStoreExperienceEvolutionStore___init__["ExperienceEvolutionStore.__init__ @systems/self_modification/evolution_engine.py"]
  nEmotionSystem_load_state_from_disk -.->|"ExperienceEvolutionStore"| t_nExperienceEvolutionStoreExperienceEvolutionStore["ExperienceEvolutionStore @systems/self_modification/evolution_engine.py"]
  nEmotionSystem_load_state_from_disk -.->|"load_latest_mood"| t_nExperienceEvolutionStoreExperienceEvolutionStore_load_latest["ExperienceEvolutionStore.load_latest_mood @systems/self_modification/evolution_engine.py"]
  nEmotionSystem_load_state_from_disk -.->|"PADState"| t_nPADStatePADState["PADState @systems/emotion/models.py"]
  nEmotionSystem_get_health_status -->|"map_pad_to_primary_emotion"| t_nPlutchikWheelEnginePlutchikWheelEngine_map_pad_to_primary_em["PlutchikWheelEngine.map_pad_to_primary_emotion @systems/emotion/core/plutchik_wheel.py"]
  nEmotionSystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nEmotionSystem_perceive_affect -->|"detect_user_affect"| t_nEmpathyMirrorEngineEmpathyMirrorEngine_detect_user_affect["EmpathyMirrorEngine.detect_user_affect @systems/emotion/core/empathy_mirror.py"]
  nEmotionSystem_perceive_affect -->|"calculate_mirrored_pad"| t_nEmpathyMirrorEngineEmpathyMirrorEngine_calculate_mirrored_pa["EmpathyMirrorEngine.calculate_mirrored_pad @systems/emotion/core/empathy_mirror.py"]
  nEmotionSystem_evaluate_affective_bias -->|"map_pad_to_primary_emotion"| t_nPlutchikWheelEnginePlutchikWheelEngine_map_pad_to_primary_em["PlutchikWheelEngine.map_pad_to_primary_emotion @systems/emotion/core/plutchik_wheel.py"]
  nEmotionSystem_evaluate_affective_bias -->|"derive_secondary_feelings"| t_nPlutchikWheelEnginePlutchikWheelEngine_derive_secondary_feel["PlutchikWheelEngine.derive_secondary_feelings @systems/emotion/core/plutchik_wheel.py"]
  nEmotionSystem_evaluate_affective_bias -->|"AffectiveContext"| t_nAffectiveContextAffectiveContext["AffectiveContext @systems/emotion/models.py"]
  nEmotionSystem_update_homeostasis -->|"PADState"| t_nPADStatePADState["PADState @systems/emotion/models.py"]
  nEmotionSystem_update_homeostasis -->|"DriveState"| t_nDriveStateDriveState["DriveState @systems/emotion/models.py"]
  nEmotionSystem_get_vocal_affect_params -->|"map_pad_to_primary_emotion"| t_nPlutchikWheelEnginePlutchikWheelEngine_map_pad_to_primary_em["PlutchikWheelEngine.map_pad_to_primary_emotion @systems/emotion/core/plutchik_wheel.py"]
  nEmotionSystem_get_vocal_affect_params -->|"map_pad_to_vocal_params"| t_nVocalAffectMapperVocalAffectMapper_map_pad_to_vocal_params["VocalAffectMapper.map_pad_to_vocal_params @systems/emotion/core/vocal_affect_mapper.py"]
  i_nSubsystemResolver_get_emotion_systemsystems_brain_builder_py["SubsystemResolver.get_emotion_system"] --> nsystems_emotion_system_py
  i_nSubsystemResolver_get_emotion_systemsystems_brain_builder_py["SubsystemResolver.get_emotion_system"] --> nsystems_emotion_system_py
  i_nExecutive___init__systems_executive_executive_py_506____syst["Executive.__init__"] --> nsystems_emotion_system_py
  i_nExecutive___init__systems_executive_executive_py_507____syst["Executive.__init__"] --> nsystems_emotion_system_py
  i_nSubsystemResolver_get_emotion_systemsystems_language_backup_["SubsystemResolver.get_emotion_system"] --> nsystems_emotion_system_py
  i_nSubsystemResolver_get_emotion_systemsystems_language_backup_["SubsystemResolver.get_emotion_system"] --> nsystems_emotion_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EmotionSystem.__init__` L37 -> `EmotionConfig` [CALL/LIVE_WIRED]
1. `EmotionSystem.__init__` L46 -> `EmpathyMirrorEngine.__init__` [CALL/LIVE_WIRED]
1. `EmotionSystem.__init__` L46 -> `EmpathyMirrorEngine` [CALL/LIVE_WIRED]
1. `EmotionSystem.save_state_to_disk` L67 -> `PlutchikWheelEngine.map_pad_to_primary_emotion` [CALL/CONDITIONAL]
1. `EmotionSystem.save_state_to_disk` L86 -> `ExperienceEvolutionStore.__init__` [CALL/CONDITIONAL]
1. `EmotionSystem.save_state_to_disk` L86 -> `ExperienceEvolutionStore` [CALL/CONDITIONAL]
1. `EmotionSystem.save_state_to_disk` L90 -> `ExperienceEvolutionStore.commit_mood_trajectory` [CALL/CONDITIONAL]
1. `EmotionSystem.load_state_from_disk` L102 -> `ExperienceEvolutionStore.__init__` [CALL/CONDITIONAL]
1. `EmotionSystem.load_state_from_disk` L102 -> `ExperienceEvolutionStore` [CALL/CONDITIONAL]
1. `EmotionSystem.load_state_from_disk` L107 -> `ExperienceEvolutionStore.load_latest_mood` [CALL/CONDITIONAL]
1. `EmotionSystem.load_state_from_disk` L109 -> `PADState` [CALL/CONDITIONAL]
1. `EmotionSystem.get_health_status` L129 -> `PlutchikWheelEngine.map_pad_to_primary_emotion` [CALL/LIVE_WIRED]
1. `EmotionSystem.get_health_status` L141 -> `HealthStatus` [CALL/LIVE_WIRED]
1. `EmotionSystem.perceive_affect` L170 -> `EmpathyMirrorEngine.detect_user_affect` [CALL/LIVE_WIRED]

Error path: 8 handler(s) degrade silently (lines 87, 91, 103, 120, 123, 134, 138)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Phase 18 Emotion & Affective Intelligence Subsystem. Orchestrates PAD affect dynamics, empathy mirroring, cognitive biasing, and homeostasis.*.
- [INFERRED] The file is a systems module wired through 13 in-scope import(s).
- [INFERRED] Its 8 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 24 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: utility maximisation over simulated rollouts, versus rule-ordered decision tables.
- Canon anchor: Laws 8, 9, 18 (decision inside World, bounded deliberation) (`04 §3-4 value, commitment regimes`).
- Violations found in this file:
- **BROAD_EXCEPT x7** at systems/emotion/system.py:91, 87, 103, 123, 120, 134 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x2** at systems/emotion/system.py:110, 111 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SILENT_EXCEPT_PASS x1** at systems/emotion/system.py:120 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x7 @ 91,87,103,123,120,134,138); DEFAULT_ZERO(x2 @ 110,111); SILENT_EXCEPT_PASS(x1 @ 120).
- Dead callables in this file: `EmotionSystem.name` L49, `EmotionSystem.save_state_to_disk` L62, `EmotionSystem.load_state_from_disk` L94, `EmotionSystem.get_health_status` L127, `EmotionSystem.perceive_affect` L159, `EmotionSystem.evaluate_affective_bias` L179, `EmotionSystem.update_homeostasis` L217, `EmotionSystem.get_vocal_affect_params` L264.
- 8 conditional wire(s) fire only under feature/config guards: PlutchikWheelEngine.map_pad_to_primary_emotion, ExperienceEvolutionStore.__init__, ExperienceEvolutionStore, ExperienceEvolutionStore.commit_mood_trajectory, ExperienceEvolutionStore.__init__.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 8 dead callable(s) sit inside an otherwise live module.

