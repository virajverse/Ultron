# Slice `s00_root_entrypoints_calldag` — Root Test Scripts (call-graph context only)

**Files in slice:** 5 | **Lines:** 325 | **Verified edges:** 13 | **Dead callables:** 2

**Canon anchor:** Laws 4, 9 (call-graph context only) — `05 §4.1 causal provenance of the boot/route path`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `test_executive_holistic_routing.py` | 49 | 0 | 1 | 2 | 0 | 18 | AST_FULL_SCAN |
| 2 | `test_executive_implicit_routing.py` | 81 | 0 | 1 | 2 | 0 | 32 | AST_FULL_SCAN |
| 3 | `test_language_strength.py` | 75 | 0 | 1 | 2 | 1 | 22 | AST_FULL_SCAN |
| 4 | `test_wake_and_route.py` | 55 | 0 | 1 | 5 | 1 | 19 | AST_FULL_SCAN |
| 5 | `test_zero_hint.py` | 65 | 0 | 1 | 2 | 1 | 20 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_ROOT_BOOT --> nSG_COGNITION
```


---

## `test_executive_holistic_routing.py`

### Q1. WHAT IS IT?

- Path: `test_executive_holistic_routing.py:1-49` (verified length 49 lines, 1536 bytes).
- Module functions: `run_executive_forensic()` L12.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL BrainBuilder.build_brain` x1; `CALL CognitiveInfo` x1.

Evidence lines: `test_executive_holistic_routing.py:18 -> systems/language/backup/brain_builder_pre_root_cause_fix.py:BrainBuilder.build_brain`, `test_executive_holistic_routing.py:24 -> models/cycle_models.py:CognitiveInfo`.

```mermaid
flowchart LR
  nrun_executive_forensic(["run_executive_forensic() L12"])
  nrun_executive_forensic -->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  nrun_executive_forensic -->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `run_executive_forensic` L18 -> `BrainBuilder.build_brain` [CALL/LIVE_WIRED]
1. `run_executive_forensic` L24 -> `CognitiveInfo` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 30)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a test_executive_holistic_routing.py module wired through 2 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: instrumented integration tests over the real boot path, versus root-level ad-hoc scripts.
- Canon anchor: Laws 4, 9 (call-graph context only) (`05 §4.1 causal provenance of the boot/route path`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at test_executive_holistic_routing.py:30 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x17 @ 13,14,15,17,22,26,31,33,34,35,38,39,40,41,43,45,46); BROAD_EXCEPT(x1 @ 30).
- Dead callables in this file: `run_executive_forensic` L12.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `test_executive_implicit_routing.py`

### Q1. WHAT IS IT?

- Path: `test_executive_implicit_routing.py:1-81` (verified length 81 lines, 2725 bytes).
- Module functions: `run_executive_forensic()` L13.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL BrainBuilder.build_brain` x1; `CALL CognitiveInfo` x1.

Evidence lines: `test_executive_implicit_routing.py:19 -> systems/language/backup/brain_builder_pre_root_cause_fix.py:BrainBuilder.build_brain`, `test_executive_implicit_routing.py:28 -> models/cycle_models.py:CognitiveInfo`.

```mermaid
flowchart LR
  nrun_executive_forensic(["run_executive_forensic() L13"])
  nrun_executive_forensic -->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  nrun_executive_forensic -->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `run_executive_forensic` L19 -> `BrainBuilder.build_brain` [CALL/LIVE_WIRED]
1. `run_executive_forensic` L28 -> `CognitiveInfo` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 34)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a test_executive_implicit_routing.py module wired through 4 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: instrumented integration tests over the real boot path, versus root-level ad-hoc scripts.
- Canon anchor: Laws 4, 9 (call-graph context only) (`05 §4.1 causal provenance of the boot/route path`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at test_executive_implicit_routing.py:34 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x31 @ 14,15,16,18,26,30,35,37,38,39,42,43,44,45,47,50,51,52,56,59,60,61,62,63,66,67,68); BROAD_EXCEPT(x1 @ 34).
- Dead callables in this file: `run_executive_forensic` L13.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `test_language_strength.py`

### Q1. WHAT IS IT?

- Path: `test_language_strength.py:1-75` (verified length 75 lines, 2715 bytes).
- Module functions: `test_language_strength()` L11.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `test_language_strength.py` x1 (e.g. `test_language_strength`).

Outgoing callees/channels: `CALL BrainBuilder.build_brain` x1; `CALL test_language_strength` x1.

Evidence lines: `test_language_strength.py:17 -> systems/language/backup/brain_builder_pre_root_cause_fix.py:BrainBuilder.build_brain`, `test_language_strength.py:75 -> test_language_strength.py:test_language_strength`.

```mermaid
flowchart LR
  ntest_language_strength(["test_language_strength() L11"])
  ntest_language_strength -->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  n_module_ -->|"test_language_strength"| t_ntest_language_strengthtest_language_strength["test_language_strength @test_language_strength.py"]
  i_n_module_test_language_strength_py_75____test_language_streng["<module>"] --> ntest_language_strength_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `test_language_strength` L17 -> `BrainBuilder.build_brain` [CALL/LIVE_WIRED]
1. `<module>` L75 -> `test_language_strength` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 66)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a test_language_strength.py module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: instrumented integration tests over the real boot path, versus root-level ad-hoc scripts.
- Canon anchor: Laws 4, 9 (call-graph context only) (`05 §4.1 causal provenance of the boot/route path`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at test_language_strength.py:66 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x21 @ 12,13,14,16,39,40,41,47,48,52,53,54,55,56,58,61,64,67,69,71,72); BROAD_EXCEPT(x1 @ 66).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `test_wake_and_route.py`

### Q1. WHAT IS IT?

- Path: `test_wake_and_route.py:1-55` (verified length 55 lines, 1678 bytes).
- Module functions: `run_test()` L12.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `test_wake_and_route.py` x1 (e.g. `run_test`).

Outgoing callees/channels: `CALL BootManager.__init__` x1; `CALL BootManager` x1; `CALL BootManager.run` x1; `CALL CognitiveInfo` x1; `CALL run_test` x1.

Evidence lines: `test_wake_and_route.py:18 -> boot_manager.py:BootManager.__init__`, `test_wake_and_route.py:18 -> boot_manager.py:BootManager`, `test_wake_and_route.py:19 -> boot_manager.py:BootManager.run`, `test_wake_and_route.py:30 -> models/cycle_models.py:CognitiveInfo`, `test_wake_and_route.py:55 -> test_wake_and_route.py:run_test`.

```mermaid
flowchart LR
  nrun_test(["run_test() L12"])
  nrun_test -->|"__init__"| t_nBootManagerBootManager___init__["BootManager.__init__ @boot_manager.py"]
  nrun_test -->|"BootManager"| t_nBootManagerBootManager["BootManager @boot_manager.py"]
  nrun_test -->|"run"| t_nBootManagerBootManager_run["BootManager.run @boot_manager.py"]
  nrun_test -->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
  n_module_ -->|"run_test"| t_nrun_testrun_test["run_test @test_wake_and_route.py"]
  i_n_module_test_wake_and_route_py_55____test_wake_and_route_py_["<module>"] --> ntest_wake_and_route_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `run_test` L18 -> `BootManager.__init__` [CALL/LIVE_WIRED]
1. `run_test` L18 -> `BootManager` [CALL/LIVE_WIRED]
1. `run_test` L19 -> `BootManager.run` [CALL/LIVE_WIRED]
1. `run_test` L30 -> `CognitiveInfo` [CALL/LIVE_WIRED]
1. `<module>` L55 -> `run_test` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 36)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a test_wake_and_route.py module wired through 2 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 5 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: instrumented integration tests over the real boot path, versus root-level ad-hoc scripts.
- Canon anchor: Laws 4, 9 (call-graph context only) (`05 §4.1 causal provenance of the boot/route path`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at test_wake_and_route.py:36 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x18 @ 13,14,15,17,22,28,32,37,39,40,41,44,45,46,47,49,51,52); BROAD_EXCEPT(x1 @ 36).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `test_zero_hint.py`

### Q1. WHAT IS IT?

- Path: `test_zero_hint.py:1-65` (verified length 65 lines, 2143 bytes).
- Module functions: `run_zero_hint_test()` L11.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `test_zero_hint.py` x1 (e.g. `run_zero_hint_test`).

Outgoing callees/channels: `CALL BrainBuilder.build_brain` x1; `CALL run_zero_hint_test` x1.

Evidence lines: `test_zero_hint.py:17 -> systems/language/backup/brain_builder_pre_root_cause_fix.py:BrainBuilder.build_brain`, `test_zero_hint.py:65 -> test_zero_hint.py:run_zero_hint_test`.

```mermaid
flowchart LR
  nrun_zero_hint_test(["run_zero_hint_test() L11"])
  nrun_zero_hint_test -->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  n_module_ -->|"run_zero_hint_test"| t_nrun_zero_hint_testrun_zero_hint_test["run_zero_hint_test @test_zero_hint.py"]
  i_n_module_test_zero_hint_py_65____test_zero_hint_py_run_zero_h["<module>"] --> ntest_zero_hint_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `run_zero_hint_test` L17 -> `BrainBuilder.build_brain` [CALL/LIVE_WIRED]
1. `<module>` L65 -> `run_zero_hint_test` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 56)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a test_zero_hint.py module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: instrumented integration tests over the real boot path, versus root-level ad-hoc scripts.
- Canon anchor: Laws 4, 9 (call-graph context only) (`05 §4.1 causal provenance of the boot/route path`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at test_zero_hint.py:56 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x19 @ 12,13,14,16,33,34,35,41,42,46,47,48,49,51,54,57,59,61,62); BROAD_EXCEPT(x1 @ 56).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.

