# Slice `s18_connector_body_adapters` — Connector Adapters, Actuators & Platform Bridges

**Files in slice:** 62 | **Lines:** 5041 | **Verified edges:** 257 | **Dead callables:** 130

**Canon anchor:** Laws 1, 2, 20 (boundary honesty, no mock data) — `05 §2.3-2.4 ActionIntent/Outcome`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `Connector/actuators/__init__.py` | 34 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `Connector/actuators/actuator_manager.py` | 3 | 0 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 3 | `Connector/actuators/base.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 4 | `Connector/actuators/capability_registry.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 5 | `Connector/actuators/execution_journal.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 6 | `Connector/actuators/interfaces.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 7 | `Connector/actuators/keyboard.py` | 3 | 0 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 8 | `Connector/actuators/motor_queue.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 9 | `Connector/actuators/mouse.py` | 3 | 0 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 10 | `Connector/actuators/screen.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 11 | `Connector/actuators/session.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 12 | `Connector/actuators/speaker.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 13 | `Connector/actuators/touch.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 14 | `Connector/actuators/trajectory_engine.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 15 | `Connector/actuators/verification_engine.py` | 94 | 1 | 0 | 4 | 1 | 0 | AST_FULL_SCAN |
| 16 | `Connector/adapters/__init__.py` | 19 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 17 | `Connector/adapters/android_connector_adapter.py` | 204 | 1 | 0 | 13 | 1 | 0 | AST_FULL_SCAN |
| 18 | `Connector/adapters/audio.py` | 397 | 1 | 0 | 21 | 9 | 12 | AST_FULL_SCAN |
| 19 | `Connector/adapters/audio_connector_adapter.py` | 95 | 1 | 0 | 14 | 11 | 2 | AST_FULL_SCAN |
| 20 | `Connector/adapters/base.py` | 303 | 2 | 0 | 7 | 3 | 3 | AST_FULL_SCAN |
| 21 | `Connector/adapters/camera.py` | 318 | 1 | 0 | 19 | 10 | 9 | AST_FULL_SCAN |
| 22 | `Connector/adapters/clipboard.py` | 119 | 1 | 0 | 1 | 0 | 1 | AST_FULL_SCAN |
| 23 | `Connector/adapters/dispatcher.py` | 60 | 2 | 0 | 4 | 4 | 2 | AST_FULL_SCAN |
| 24 | `Connector/adapters/file_system.py` | 128 | 1 | 0 | 1 | 0 | 2 | AST_FULL_SCAN |
| 25 | `Connector/adapters/input_hooks.py` | 130 | 1 | 0 | 1 | 0 | 5 | AST_FULL_SCAN |
| 26 | `Connector/adapters/screen.py` | 471 | 11 | 0 | 17 | 18 | 7 | AST_FULL_SCAN |
| 27 | `Connector/adapters/window_state.py` | 135 | 1 | 0 | 1 | 0 | 1 | AST_FULL_SCAN |
| 28 | `Connector/diagnostics/crash_report.py` | 25 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 29 | `Connector/diagnostics/health_report.py` | 24 | 1 | 0 | 1 | 3 | 2 | AST_FULL_SCAN |
| 30 | `Connector/diagnostics/latency_report.py` | 21 | 1 | 0 | 1 | 3 | 0 | AST_FULL_SCAN |
| 31 | `Connector/diagnostics/performance_report.py` | 23 | 1 | 0 | 1 | 3 | 1 | AST_FULL_SCAN |
| 32 | `Connector/drivers/base.py` | 44 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 33 | `Connector/verification/__init__.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 34 | `Connector/verification/connector_actuator_validation.py` | 60 | 1 | 0 | 4 | 0 | 1 | AST_FULL_SCAN |
| 35 | `Connector/verification/connector_adapter_validation.py` | 67 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 36 | `Connector/verification/connector_api_validation.py` | 63 | 1 | 0 | 1 | 0 | 2 | AST_FULL_SCAN |
| 37 | `Connector/verification/connector_architecture_validation.py` | 95 | 3 | 0 | 5 | 0 | 2 | AST_FULL_SCAN |
| 38 | `Connector/verification/connector_boundary_validation.py` | 93 | 1 | 0 | 1 | 0 | 3 | AST_FULL_SCAN |
| 39 | `Connector/verification/connector_capability_validation.py` | 80 | 1 | 0 | 8 | 0 | 0 | AST_FULL_SCAN |
| 40 | `Connector/verification/connector_command_router_validation.py` | 85 | 1 | 0 | 9 | 0 | 2 | AST_FULL_SCAN |
| 41 | `Connector/verification/connector_compatibility_validation.py` | 61 | 1 | 0 | 4 | 0 | 1 | AST_FULL_SCAN |
| 42 | `Connector/verification/connector_constitution_validation.py` | 68 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 43 | `Connector/verification/connector_device_validation.py` | 74 | 1 | 0 | 8 | 0 | 0 | AST_FULL_SCAN |
| 44 | `Connector/verification/connector_driver_validation.py` | 63 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 45 | `Connector/verification/connector_event_bus_validation.py` | 94 | 1 | 0 | 19 | 0 | 1 | AST_FULL_SCAN |
| 46 | `Connector/verification/connector_freeze_validation.py` | 103 | 1 | 0 | 4 | 0 | 5 | AST_FULL_SCAN |
| 47 | `Connector/verification/connector_multi_body_validation.py` | 79 | 1 | 0 | 6 | 0 | 4 | AST_FULL_SCAN |
| 48 | `Connector/verification/connector_organ_memory_validation.py` | 82 | 1 | 0 | 4 | 0 | 3 | AST_FULL_SCAN |
| 49 | `Connector/verification/connector_performance_validation.py` | 99 | 1 | 0 | 16 | 0 | 3 | AST_FULL_SCAN |
| 50 | `Connector/verification/connector_recovery_validation.py` | 71 | 1 | 0 | 6 | 0 | 2 | AST_FULL_SCAN |
| 51 | `Connector/verification/connector_release_certification.py` | 43 | 0 | 1 | 1 | 0 | 0 | AST_FULL_SCAN |
| 52 | `Connector/verification/connector_security_validation.py` | 64 | 1 | 0 | 6 | 0 | 0 | AST_FULL_SCAN |
| 53 | `Connector/verification/connector_sensor_validation.py` | 120 | 2 | 0 | 5 | 1 | 1 | AST_FULL_SCAN |
| 54 | `Connector/verification/connector_stress_validation.py` | 78 | 1 | 0 | 8 | 0 | 1 | AST_FULL_SCAN |
| 55 | `Connector/verification/connector_thread_safety_validation.py` | 141 | 1 | 0 | 20 | 0 | 6 | AST_FULL_SCAN |
| 56 | `Connector/verification/connector_time_sync_validation.py` | 71 | 1 | 0 | 7 | 0 | 0 | AST_FULL_SCAN |
| 57 | `Connector/verification/connector_watchdog_validation.py` | 79 | 1 | 0 | 5 | 0 | 2 | AST_FULL_SCAN |
| 58 | `Connector/verification/core/__init__.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 59 | `Connector/verification/core/base_test.py` | 114 | 1 | 0 | 4 | 3 | 8 | AST_FULL_SCAN |
| 60 | `Connector/verification/core/registry.py` | 16 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 61 | `Connector/verification/core/result.py` | 14 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 62 | `Connector/verification/core/runner.py` | 275 | 1 | 0 | 1 | 1 | 25 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_CONNECTOR -.-> nSG_COGNITION
  nSG_CONNECTOR -.-> nSG_RUNTIME
  nSG_CONNECTOR --> nSG_RUNTIME
```


---

## `Connector/actuators/__init__.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/__init__.py:1-34` (verified length 34 lines, 1933 bytes).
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
- [INFERRED] The file is a Connector module wired through 16 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/actuator_manager.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/actuator_manager.py:1-3` (verified length 3 lines, 113 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `ultron_cli.py` x1 (e.g. `ActuatorManager`); `systems/brain_builder.py` x1 (e.g. `ActuatorManager`); `systems/executive/connector_device_adapter.py` x1 (e.g. `ActuatorManager`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `ActuatorManager`).

```mermaid
flowchart LR
  %% no callable definitions in this file
  i_nUltronConsole___init__ultron_cli_py_80____Connector_actuator["UltronConsole.__init__"] --> nConnector_actuators_actuator_manager_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_256____Conn["BrainBuilder.build_brain"] --> nConnector_actuators_actuator_manager_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nConnector_actuators_actuator_manager_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nConnector_actuators_actuator_manager_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/base.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/base.py:1-3` (verified length 3 lines, 109 bytes).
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
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/capability_registry.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/capability_registry.py:1-3` (verified length 3 lines, 122 bytes).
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
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/execution_journal.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/execution_journal.py:1-3` (verified length 3 lines, 106 bytes).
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
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/interfaces.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/interfaces.py:1-3` (verified length 3 lines, 147 bytes).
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
- [INFERRED] The file is a Connector module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/keyboard.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/keyboard.py:1-3` (verified length 3 lines, 121 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x1 (e.g. `KeyboardActuator`); `systems/executive/connector_device_adapter.py` x1 (e.g. `KeyboardActuator`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `KeyboardActuator`).

```mermaid
flowchart LR
  %% no callable definitions in this file
  i_nBrainBuilder_build_brainsystems_brain_builder_py_260____Conn["BrainBuilder.build_brain"] --> nConnector_actuators_keyboard_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nConnector_actuators_keyboard_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nConnector_actuators_keyboard_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/motor_queue.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/motor_queue.py:1-3` (verified length 3 lines, 98 bytes).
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
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/mouse.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/mouse.py:1-3` (verified length 3 lines, 115 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x1 (e.g. `MouseActuator`); `systems/executive/connector_device_adapter.py` x1 (e.g. `MouseActuator`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `MouseActuator`).

```mermaid
flowchart LR
  %% no callable definitions in this file
  i_nBrainBuilder_build_brainsystems_brain_builder_py_259____Conn["BrainBuilder.build_brain"] --> nConnector_actuators_mouse_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nConnector_actuators_mouse_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nConnector_actuators_mouse_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/screen.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/screen.py:1-3` (verified length 3 lines, 101 bytes).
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
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/session.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/session.py:1-3` (verified length 3 lines, 160 bytes).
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
- [INFERRED] The file is a Connector module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/speaker.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/speaker.py:1-3` (verified length 3 lines, 104 bytes).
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
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/touch.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/touch.py:1-3` (verified length 3 lines, 98 bytes).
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
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/trajectory_engine.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/trajectory_engine.py:1-3` (verified length 3 lines, 106 bytes).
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
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/actuators/verification_engine.py`

### Q1. WHAT IS IT?

- Path: `Connector/actuators/verification_engine.py:1-94` (verified length 94 lines, 3204 bytes).
- Classes: `VerificationEngine` L15-94 (bases: object, 3 methods).
- Owned state: instance attributes `VerificationEngine.tolerance` L23
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x1 (e.g. `VerificationEngine.__init__`).

Outgoing callees/channels: `CALL VerificationResult` x3; `CALL VerificationEngine._compute_euclidean_delta` x1.

Evidence lines: `Connector/actuators/verification_engine.py:35 -> models/manipulator_models.py:VerificationResult`, `Connector/actuators/verification_engine.py:46 -> models/manipulator_models.py:VerificationResult`, `Connector/actuators/verification_engine.py:60 -> Runtime/organs/manipulator/verification_engine.py:VerificationEngine._compute_euclidean_delta`, `Connector/actuators/verification_engine.py:70 -> models/manipulator_models.py:VerificationResult`.

```mermaid
flowchart LR
  nVerificationEngine["VerificationEngine (L15-94)"]
  nVerificationEngine_verify_execution -->|"VerificationResult"| t_nVerificationResultVerificationResult["VerificationResult @models/manipulator_models.py"]
  nVerificationEngine_verify_execution -->|"_compute_euclidean_delta"| t_nVerificationEngineVerificationEngine__compute_euclidean_delt["VerificationEngine._compute_euclidean_delta @Runtime/organs/manipulator/verification_engine.py"]
  i_nManipulatorForensicEngine__audit_p7_verification_engineRunti["ManipulatorForensicEngine._audit_p7_verification_engine"] --> nConnector_actuators_verification_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `VerificationEngine.verify_execution` L35 -> `VerificationResult` [CALL/LIVE_WIRED]
1. `VerificationEngine.verify_execution` L46 -> `VerificationResult` [CALL/LIVE_WIRED]
1. `VerificationEngine.verify_execution` L60 -> `VerificationEngine._compute_euclidean_delta` [CALL/LIVE_WIRED]
1. `VerificationEngine.verify_execution` L70 -> `VerificationResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Closed-Loop Verification Engine for the Manipulator Organ. Evaluates motor feedback, evidence sources, and positional error deltas to assert whether reality confirmed execution success.*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/adapters/__init__.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/__init__.py:1-19` (verified length 19 lines, 666 bytes).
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
- [INFERRED] The file is a Connector module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/adapters/android_connector_adapter.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/android_connector_adapter.py:1-204` (verified length 204 lines, 8868 bytes).
- Classes: `AndroidConnectorAdapter` L16-204 (bases: object, 5 methods).
- Owned state: instance attributes `AndroidConnectorAdapter.body_manager` L33, `AndroidConnectorAdapter.scanner` L34, `AndroidConnectorAdapter.negotiator` L35, `AndroidConnectorAdapter.active_sessions` L36
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 13.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/adapters/android_connector_adapter.py` x1 (e.g. `AndroidConnectorAdapter.compute_capability_score`).

Outgoing callees/channels: `CALL BodyManager.__init__` x1; `CALL BodyManager` x1; `CALL BrainCompatibilityScanner.__init__` x1; `CALL BrainCompatibilityScanner` x1; `CALL CapabilityNegotiator.__init__` x1; `CALL CapabilityNegotiator` x1; `CALL AndroidConnectorAdapter.compute_capability_score` x1; `CALL AndroidBody.__init__` x1; `CALL AndroidBody` x1; `CALL AndroidBody.update_capability_mode` x1; `CALL AndroidDriver.__init__` x1; `CALL AndroidDriver` x1.

Evidence lines: `Connector/adapters/android_connector_adapter.py:33 -> Connector/body_manager.py:BodyManager.__init__`, `Connector/adapters/android_connector_adapter.py:33 -> Connector/body_manager.py:BodyManager`, `Connector/adapters/android_connector_adapter.py:34 -> Connector/compatibility.py:BrainCompatibilityScanner.__init__`, `Connector/adapters/android_connector_adapter.py:34 -> Connector/compatibility.py:BrainCompatibilityScanner`, `Connector/adapters/android_connector_adapter.py:35 -> Connector/capability_negotiation.py:CapabilityNegotiator.__init__`, `Connector/adapters/android_connector_adapter.py:35 -> Connector/capability_negotiation.py:CapabilityNegotiator`, `Connector/adapters/android_connector_adapter.py:101 -> Connector/adapters/android_connector_adapter.py:AndroidConnectorAdapter.compute_capability_score`, `Connector/adapters/android_connector_adapter.py:112 -> Runtime/bodies/android_body.py:AndroidBody.__init__`.

```mermaid
flowchart LR
  nAndroidConnectorAdapter["AndroidConnectorAdapter (L16-204)"]
  nAndroidConnectorAdapter___init__ -->|"__init__"| t_nBodyManagerBodyManager___init__["BodyManager.__init__ @Connector/body_manager.py"]
  nAndroidConnectorAdapter___init__ -->|"BodyManager"| t_nBodyManagerBodyManager["BodyManager @Connector/body_manager.py"]
  nAndroidConnectorAdapter___init__ -->|"__init__"| t_nBrainCompatibilityScannerBrainCompatibilityScanner___init__["BrainCompatibilityScanner.__init__ @Connector/compatibility.py"]
  nAndroidConnectorAdapter___init__ -->|"BrainCompatibilityScanner"| t_nBrainCompatibilityScannerBrainCompatibilityScanner["BrainCompatibilityScanner @Connector/compatibility.py"]
  nAndroidConnectorAdapter___init__ -->|"__init__"| t_nCapabilityNegotiatorCapabilityNegotiator___init__["CapabilityNegotiator.__init__ @Connector/capability_negotiation.py"]
  nAndroidConnectorAdapter___init__ -->|"CapabilityNegotiator"| t_nCapabilityNegotiatorCapabilityNegotiator["CapabilityNegotiator @Connector/capability_negotiation.py"]
  nAndroidConnectorAdapter_process_device_hello -->|"compute_capability_score"| t_nAndroidConnectorAdapterAndroidConnectorAdapter_compute_capab["AndroidConnectorAdapter.compute_capability_score @Connector/adapters/android_connector_adapter.py"]
  nAndroidConnectorAdapter_process_device_hello -->|"__init__"| t_nAndroidBodyAndroidBody___init__["AndroidBody.__init__ @Runtime/bodies/android_body.py"]
  nAndroidConnectorAdapter_process_device_hello -->|"AndroidBody"| t_nAndroidBodyAndroidBody["AndroidBody @Runtime/bodies/android_body.py"]
  nAndroidConnectorAdapter_process_device_hello -->|"update_capability_mode"| t_nAndroidBodyAndroidBody_update_capability_mode["AndroidBody.update_capability_mode @Runtime/bodies/android_body.py"]
  nAndroidConnectorAdapter_process_device_hello -->|"__init__"| t_nAndroidDriverAndroidDriver___init__["AndroidDriver.__init__ @Runtime/drivers/android_driver.py"]
  nAndroidConnectorAdapter_process_device_hello -->|"AndroidDriver"| t_nAndroidDriverAndroidDriver["AndroidDriver @Runtime/drivers/android_driver.py"]
  nAndroidConnectorAdapter_process_device_hello -->|"open"| t_nAndroidDriverAndroidDriver_open["AndroidDriver.open @Runtime/drivers/android_driver.py"]
  i_nAndroidConnectorAdapter_process_device_helloConnector_adapte["AndroidConnectorAdapter.process_device_hello"] --> nConnector_adapters_android_connector_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AndroidConnectorAdapter.__init__` L33 -> `BodyManager.__init__` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.__init__` L33 -> `BodyManager` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.__init__` L34 -> `BrainCompatibilityScanner.__init__` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.__init__` L34 -> `BrainCompatibilityScanner` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.__init__` L35 -> `CapabilityNegotiator.__init__` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.__init__` L35 -> `CapabilityNegotiator` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.process_device_hello` L101 -> `AndroidConnectorAdapter.compute_capability_score` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.process_device_hello` L112 -> `AndroidBody.__init__` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.process_device_hello` L112 -> `AndroidBody` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.process_device_hello` L118 -> `AndroidBody.update_capability_mode` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.process_device_hello` L125 -> `AndroidDriver.__init__` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.process_device_hello` L125 -> `AndroidDriver` [CALL/LIVE_WIRED]
1. `AndroidConnectorAdapter.process_device_hello` L129 -> `AndroidDriver.open` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Server-side Android Platform Connector Adapter for Cognitive Brain Engine. Insulates Brain Core from Android SDK specifics. Implements: - Capability Score Calculation Matrix: LOW, BALANCED, HIGH, ULTR*.
- [INFERRED] The file is a Connector module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 13 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AndroidConnectorAdapter.process_device_hello` L83, `AndroidConnectorAdapter.route_sensory_frame` L151, `AndroidConnectorAdapter.dispatch_manipulator_command` L170.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Connector/adapters/audio.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/audio.py:1-397` (verified length 397 lines, 16012 bytes).
- Classes: `AudioAdapter` L16-397 (bases: BaseSensorAdapter, 11 methods).
- Owned state: instance attributes `AudioAdapter._lifecycle_state` L59, `AudioAdapter.ear` L61, `AudioAdapter.mic_profile` L70, `AudioAdapter.clipping_count` L79, `AudioAdapter.noise_floor_db` L80, `AudioAdapter._cached_capabilities` L82, `AudioAdapter._listening_running` L89, `AudioAdapter._listening_thread` L90, `AudioAdapter._stt_adapter` L91, `AudioAdapter._speech_callback` L92, `AudioAdapter._reason` L115
- Concurrency evidence: SLEEP
- In-edges: 9, out-edges: 21.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/api.py` x3 (e.g. `AudioAdapter.__init__`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x3 (e.g. `AudioAdapter.__init__`); `Connector/adapters/audio.py` x3 (e.g. `AudioAdapter.stop_listening`).

Outgoing callees/channels: `CALL LiveMicrophoneState` x2; `CALL RawAudioPayload` x2; `CALL SensorCapabilities` x1; `CALL AudioInputDriver.__init__` x1; `CALL AudioInputDriver` x1; `CALL Ear.__init__` x1; `CALL Ear` x1; `CALL MicrophoneProfile` x1; `CALL Ear.initialize` x1; `CALL WhisperSTTAdapter.__init__` x1; `CALL WhisperSTTAdapter` x1; `THREAD_START Thread.start` x1.

Evidence lines: `Connector/adapters/audio.py:30 -> models/cycle_models.py:SensorCapabilities`, `Connector/adapters/audio.py:46 -> Runtime/drivers/audio_driver.py:AudioInputDriver.__init__`, `Connector/adapters/audio.py:46 -> Runtime/drivers/audio_driver.py:AudioInputDriver`, `Connector/adapters/audio.py:65 -> Runtime/organs/ear/system.py:Ear.__init__`, `Connector/adapters/audio.py:65 -> Runtime/organs/ear/system.py:Ear`, `Connector/adapters/audio.py:70 -> models/ear_models.py:MicrophoneProfile`, `Connector/adapters/audio.py:101 -> Runtime/organs/ear/system.py:Ear.initialize`, `Connector/adapters/audio.py:133 -> Runtime/organs/ear/stt_adapter.py:WhisperSTTAdapter.__init__`.

```mermaid
flowchart LR
  nAudioAdapter["AudioAdapter (L16-397)"]
  nAudioAdapter___init__ -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
  nAudioAdapter___init__ -->|"__init__"| t_nAudioInputDriverAudioInputDriver___init__["AudioInputDriver.__init__ @Runtime/drivers/audio_driver.py"]
  nAudioAdapter___init__ -->|"AudioInputDriver"| t_nAudioInputDriverAudioInputDriver["AudioInputDriver @Runtime/drivers/audio_driver.py"]
  nAudioAdapter___init__ -.->|"__init__"| t_nEarEar___init__["Ear.__init__ @Runtime/organs/ear/system.py"]
  nAudioAdapter___init__ -.->|"Ear"| t_nEarEar["Ear @Runtime/organs/ear/system.py"]
  nAudioAdapter___init__ -->|"MicrophoneProfile"| t_nMicrophoneProfileMicrophoneProfile["MicrophoneProfile @models/ear_models.py"]
  nAudioAdapter_initialize -->|"initialize"| t_nEarEar_initialize["Ear.initialize @Runtime/organs/ear/system.py"]
  nAudioAdapter_start_listening -.->|"__init__"| t_nWhisperSTTAdapterWhisperSTTAdapter___init__["WhisperSTTAdapter.__init__ @Runtime/organs/ear/stt_adapter.py"]
  nAudioAdapter_start_listening -.->|"WhisperSTTAdapter"| t_nWhisperSTTAdapterWhisperSTTAdapter["WhisperSTTAdapter @Runtime/organs/ear/stt_adapter.py"]
  nAudioAdapter_start_listening -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nAudioAdapter__speech_listener_loop -.->|"transcribe"| t_nWhisperSTTAdapterWhisperSTTAdapter_transcribe["WhisperSTTAdapter.transcribe @Runtime/organs/ear/stt_adapter.py"]
  nAudioAdapter_shutdown -->|"stop_listening"| t_nAudioAdapterAudioAdapter_stop_listening["AudioAdapter.stop_listening @Connector/adapters/audio.py"]
  nAudioAdapter_shutdown -->|"shutdown"| t_nEarEar_shutdown["Ear.shutdown @Runtime/organs/ear/system.py"]
  nAudioAdapter_read -->|"capture"| t_nAudioAdapterAudioAdapter_capture["AudioAdapter.capture @Connector/adapters/audio.py"]
  nAudioAdapter_capture -.->|"_get_dispatch_payload"| t_nAudioAdapterAudioAdapter__get_dispatch_payload["AudioAdapter._get_dispatch_payload @Connector/adapters/audio.py"]
  nAudioAdapter_capture -.->|"process_measurement_stream"| t_nEarEar_process_measurement_stream["Ear.process_measurement_stream @Runtime/organs/ear/system.py"]
  nAudioAdapter__capture_physical -->|"AudioPayload"| t_nAudioPayloadAudioPayload["AudioPayload @models/cycle_models.py"]
  nAudioAdapter__build_payload_from_pcm -->|"LiveMicrophoneState"| t_nLiveMicrophoneStateLiveMicrophoneState["LiveMicrophoneState @models/ear_models.py"]
  nAudioAdapter__build_payload_from_pcm -->|"RawAudioPayload"| t_nRawAudioPayloadRawAudioPayload["RawAudioPayload @models/ear_models.py"]
  nAudioAdapter__get_dispatch_payload -->|"LiveMicrophoneState"| t_nLiveMicrophoneStateLiveMicrophoneState["LiveMicrophoneState @models/ear_models.py"]
  nAudioAdapter__get_dispatch_payload -->|"RawAudioPayload"| t_nRawAudioPayloadRawAudioPayload["RawAudioPayload @models/ear_models.py"]
  i_nmount_organsRuntime_api_py_108____Connector_adapters_audio_p["mount_organs"] --> nConnector_adapters_audio_py
  i_nmount_organsRuntime_api_py_108____Connector_adapters_audio_p["mount_organs"] --> nConnector_adapters_audio_py
  i_nmount_organsRuntime_api_py_113____Connector_adapters_audio_p["mount_organs"] --> nConnector_adapters_audio_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_audio_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_audio_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_audio_py
  i_nAudioAdapter_shutdownConnector_adapters_audio_py_202____Conn["AudioAdapter.shutdown"] --> nConnector_adapters_audio_py
  i_nAudioAdapter_readConnector_adapters_audio_py_212____Connecto["AudioAdapter.read"] --> nConnector_adapters_audio_py
  i_nAudioAdapter_captureConnector_adapters_audio_py_226____Conne["AudioAdapter.capture"] --> nConnector_adapters_audio_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AudioAdapter.__init__` L30 -> `SensorCapabilities` [CALL/LIVE_WIRED]
1. `AudioAdapter.__init__` L46 -> `AudioInputDriver.__init__` [CALL/LIVE_WIRED]
1. `AudioAdapter.__init__` L46 -> `AudioInputDriver` [CALL/LIVE_WIRED]
1. `AudioAdapter.__init__` L65 -> `Ear.__init__` [CALL/CONDITIONAL]
1. `AudioAdapter.__init__` L65 -> `Ear` [CALL/CONDITIONAL]
1. `AudioAdapter.__init__` L70 -> `MicrophoneProfile` [CALL/LIVE_WIRED]
1. `AudioAdapter.initialize` L101 -> `Ear.initialize` [CALL/LIVE_WIRED]
1. `AudioAdapter.start_listening` L133 -> `WhisperSTTAdapter.__init__` [CALL/CONDITIONAL]
1. `AudioAdapter.start_listening` L133 -> `WhisperSTTAdapter` [CALL/CONDITIONAL]
1. `AudioAdapter.start_listening` L141 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `AudioAdapter._speech_listener_loop` L185 -> `WhisperSTTAdapter.transcribe` [CALL/CONDITIONAL]
1. `AudioAdapter.shutdown` L202 -> `AudioAdapter.stop_listening` [CALL/LIVE_WIRED]
1. `AudioAdapter.shutdown` L206 -> `Ear.shutdown` [CALL/LIVE_WIRED]
1. `AudioAdapter.read` L212 -> `AudioAdapter.capture` [CALL/LIVE_WIRED]

Error path: 6 handler(s) degrade silently (lines 66, 108, 134, 198, 229)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Adapter for Physical Microphone inputs. Grabs PCM audio bytes from microphone device streams using native AudioDriver. Does NOT contain or run STT, VAD, or other cognitive models internally.*.
- [INFERRED] The file is a Connector module wired through 17 in-scope import(s).
- [INFERRED] Its 6 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 21 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at Connector/adapters/audio.py:66, 108, 134, 198, 229 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SLEEP x4** at Connector/adapters/audio.py:98, 162, 196, 199 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **SILENT_EXCEPT_PASS x1** at Connector/adapters/audio.py:229 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x5 @ 66,108,134,198,229); SLEEP(x4 @ 98,162,196,199); PRINT_DEBUG(x2 @ 67,135); SILENT_EXCEPT_PASS(x1 @ 229).
- Dead callables in this file: `AudioAdapter.start_listening` L117, `AudioAdapter._speech_listener_loop` L151, `AudioAdapter.read` L210, `AudioAdapter._capture_physical` L234, `AudioAdapter._build_payload_from_pcm` L302.
- 7 conditional wire(s) fire only under feature/config guards: Ear.__init__, Ear, WhisperSTTAdapter.__init__, WhisperSTTAdapter, WhisperSTTAdapter.transcribe.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Connector/adapters/audio_connector_adapter.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/audio_connector_adapter.py:1-95` (verified length 95 lines, 4387 bytes).
- Classes: `AudioConnectorAdapter` L9-95 (bases: object, 10 methods).
- Owned state: instance attributes `AudioConnectorAdapter.driver` L15, `AudioConnectorAdapter.is_connected` L21, `AudioConnectorAdapter.active_transport` L22
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 14.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/connector_device_adapter.py` x4 (e.g. `AudioConnectorAdapter.__init__`); `Connector/adapters/audio_connector_adapter.py` x3 (e.g. `AudioConnectorAdapter.route_vocal_acoustics_packet`); `systems/brain_builder.py` x2 (e.g. `AudioConnectorAdapter.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `AudioConnectorAdapter.__init__`).

Outgoing callees/channels: `CALL AudioDriver.purge_audio` x3; `CALL AudioDriver.__init__` x1; `CALL AudioDriver` x1; `CALL AudioDriver.open` x1; `CALL PlaybackFeedback` x1; `CALL AudioDriver.dispatch_vocal_acoustics_wave` x1; `CALL AudioConnectorAdapter.route_vocal_acoustics_packet` x1; `CALL AudioDriver.speak_text_physical` x1; `CALL AudioConnectorAdapter.speak_text` x1; `CALL AudioConnectorAdapter.evaluate_vocal_transport_capability` x1; `CALL AudioDriver.cancel` x1; `CALL AudioDriver.close` x1.

Evidence lines: `Connector/adapters/audio_connector_adapter.py:15 -> Runtime/drivers/audio_driver.py:AudioDriver.__init__`, `Connector/adapters/audio_connector_adapter.py:15 -> Runtime/drivers/audio_driver.py:AudioDriver`, `Connector/adapters/audio_connector_adapter.py:18 -> Runtime/drivers/audio_driver.py:AudioDriver.open`, `Connector/adapters/audio_connector_adapter.py:31 -> Runtime/organs/mouth/mouth_models.py:PlaybackFeedback`, `Connector/adapters/audio_connector_adapter.py:39 -> Runtime/drivers/audio_driver.py:AudioDriver.dispatch_vocal_acoustics_wave`, `Connector/adapters/audio_connector_adapter.py:43 -> Connector/adapters/audio_connector_adapter.py:AudioConnectorAdapter.route_vocal_acoustics_packet`, `Connector/adapters/audio_connector_adapter.py:54 -> Runtime/drivers/audio_driver.py:AudioDriver.speak_text_physical`, `Connector/adapters/audio_connector_adapter.py:59 -> Connector/adapters/audio_connector_adapter.py:AudioConnectorAdapter.speak_text`.

```mermaid
flowchart LR
  nAudioConnectorAdapter["AudioConnectorAdapter (L9-95)"]
  nAudioConnectorAdapter___init__ -->|"__init__"| t_nAudioDriverAudioDriver___init__["AudioDriver.__init__ @Runtime/drivers/audio_driver.py"]
  nAudioConnectorAdapter___init__ -->|"AudioDriver"| t_nAudioDriverAudioDriver["AudioDriver @Runtime/drivers/audio_driver.py"]
  nAudioConnectorAdapter___init__ -.->|"open"| t_nAudioDriverAudioDriver_open["AudioDriver.open @Runtime/drivers/audio_driver.py"]
  nAudioConnectorAdapter_route_vocal_acoustics_packet -->|"PlaybackFeedback"| t_nPlaybackFeedbackPlaybackFeedback["PlaybackFeedback @Runtime/organs/mouth/mouth_models.py"]
  nAudioConnectorAdapter_route_vocal_acoustics_packet -->|"dispatch_vocal_acoustics_wave"| t_nAudioDriverAudioDriver_dispatch_vocal_acoustics_wave["AudioDriver.dispatch_vocal_acoustics_wave @Runtime/drivers/audio_driver.py"]
  nAudioConnectorAdapter_send_speech_packet -->|"route_vocal_acoustics_packet"| t_nAudioConnectorAdapterAudioConnectorAdapter_route_vocal_acous["AudioConnectorAdapter.route_vocal_acoustics_packet @Connector/adapters/audio_connector_adapter.py"]
  nAudioConnectorAdapter_speak_text -.->|"speak_text_physical"| t_nAudioDriverAudioDriver_speak_text_physical["AudioDriver.speak_text_physical @Runtime/drivers/audio_driver.py"]
  nAudioConnectorAdapter_speak -->|"speak_text"| t_nAudioConnectorAdapterAudioConnectorAdapter_speak_text["AudioConnectorAdapter.speak_text @Connector/adapters/audio_connector_adapter.py"]
  nAudioConnectorAdapter_check_audio_transport -->|"evaluate_vocal_transport_capability"| t_nAudioConnectorAdapterAudioConnectorAdapter_evaluate_vocal_tr["AudioConnectorAdapter.evaluate_vocal_transport_capability @Connector/adapters/audio_connector_adapter.py"]
  nAudioConnectorAdapter_cancel -.->|"cancel"| t_nAudioDriverAudioDriver_cancel["AudioDriver.cancel @Runtime/drivers/audio_driver.py"]
  nAudioConnectorAdapter_cancel -.->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioConnectorAdapter_purge_audio -.->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioConnectorAdapter_close -.->|"close"| t_nAudioDriverAudioDriver_close["AudioDriver.close @Runtime/drivers/audio_driver.py"]
  nAudioConnectorAdapter_close -.->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  i_nBrainBuilder_build_brainsystems_brain_builder_py_247____Conn["BrainBuilder.build_brain"] --> nConnector_adapters_audio_connector_adapter_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_247____Conn["BrainBuilder.build_brain"] --> nConnector_adapters_audio_connector_adapter_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nConnector_adapters_audio_connector_adapter_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nConnector_adapters_audio_connector_adapter_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nConnector_adapters_audio_connector_adapter_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nConnector_adapters_audio_connector_adapter_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nConnector_adapters_audio_connector_adapter_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nConnector_adapters_audio_connector_adapter_py
  i_nAudioConnectorAdapter_send_speech_packetConnector_adapters_a["AudioConnectorAdapter.send_speech_packet"] --> nConnector_adapters_audio_connector_adapter_py
  i_nAudioConnectorAdapter_speakConnector_adapters_audio_connecto["AudioConnectorAdapter.speak"] --> nConnector_adapters_audio_connector_adapter_py
  i_nAudioConnectorAdapter_check_audio_transportConnector_adapter["AudioConnectorAdapter.check_audio_transport"] --> nConnector_adapters_audio_connector_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AudioConnectorAdapter.__init__` L15 -> `AudioDriver.__init__` [CALL/LIVE_WIRED]
1. `AudioConnectorAdapter.__init__` L15 -> `AudioDriver` [CALL/LIVE_WIRED]
1. `AudioConnectorAdapter.__init__` L18 -> `AudioDriver.open` [CALL/CONDITIONAL]
1. `AudioConnectorAdapter.route_vocal_acoustics_packet` L31 -> `PlaybackFeedback` [CALL/LIVE_WIRED]
1. `AudioConnectorAdapter.route_vocal_acoustics_packet` L39 -> `AudioDriver.dispatch_vocal_acoustics_wave` [CALL/LIVE_WIRED]
1. `AudioConnectorAdapter.send_speech_packet` L43 -> `AudioConnectorAdapter.route_vocal_acoustics_packet` [CALL/LIVE_WIRED]
1. `AudioConnectorAdapter.speak_text` L54 -> `AudioDriver.speak_text_physical` [CALL/CONDITIONAL]
1. `AudioConnectorAdapter.speak` L59 -> `AudioConnectorAdapter.speak_text` [CALL/LIVE_WIRED]
1. `AudioConnectorAdapter.check_audio_transport` L74 -> `AudioConnectorAdapter.evaluate_vocal_transport_capability` [CALL/LIVE_WIRED]
1. `AudioConnectorAdapter.cancel` L79 -> `AudioDriver.cancel` [CALL/CONDITIONAL]
1. `AudioConnectorAdapter.cancel` L81 -> `AudioDriver.purge_audio` [CALL/CONDITIONAL]
1. `AudioConnectorAdapter.purge_audio` L88 -> `AudioDriver.purge_audio` [CALL/CONDITIONAL]
1. `AudioConnectorAdapter.close` L93 -> `AudioDriver.close` [CALL/CONDITIONAL]
1. `AudioConnectorAdapter.close` L95 -> `AudioDriver.purge_audio` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (line 19)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Production AudioConnectorAdapter routing vocal audio PCM streams across transports (Laptop/Android 5G/Bluetooth). Option A Canonical Architecture: Mouth -> AudioConnectorAdapter -> AudioDriver -> Hard*.
- [INFERRED] The file is a Connector module wired through 3 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 14 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at Connector/adapters/audio_connector_adapter.py:19 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at Connector/adapters/audio_connector_adapter.py:19 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 19); BROAD_EXCEPT(x1 @ 19).
- Dead callables in this file: `AudioConnectorAdapter.send_speech_packet` L41, `AudioConnectorAdapter.check_audio_transport` L72, `AudioConnectorAdapter.cancel` L76, `AudioConnectorAdapter.purge_audio` L85, `AudioConnectorAdapter.close` L90.
- 7 conditional wire(s) fire only under feature/config guards: AudioDriver.open, AudioDriver.speak_text_physical, AudioDriver.cancel, AudioDriver.purge_audio, AudioDriver.purge_audio.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Connector/adapters/base.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/base.py:1-303` (verified length 303 lines, 12411 bytes).
- Classes: `ObservationSource` L19-23 (bases: object, 0 methods); `BaseSensorAdapter` L26-302 (bases: ISensorAdapter,ABC, 17 methods).
- Owned state: instance attributes `BaseSensorAdapter._sensor_id` L44, `BaseSensorAdapter._sensor_type` L51, `BaseSensorAdapter._organ_domain` L53, `BaseSensorAdapter._physical_sensor` L54, `BaseSensorAdapter._dispatcher` L55, `BaseSensorAdapter._capabilities` L56, `BaseSensorAdapter._config` L57, `BaseSensorAdapter._driver` L58, `BaseSensorAdapter._lock` L60, `BaseSensorAdapter._health_state` L61, `BaseSensorAdapter._lifecycle_state` L62, `BaseSensorAdapter._quality_score` L63 (+11 more)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/adapters/base.py` x3 (e.g. `BaseSensorAdapter._capture_physical`).

Outgoing callees/channels: `CALL OrganDomain` x1; `CALL BaseSensorAdapter._capture_physical` x1; `CALL BaseSensorAdapter._get_dispatch_payload` x1; `CALL BaseSensorAdapter._calculate_payload_difference` x1; `CALL SensorTimeSync` x1; `CALL SensorMetadata` x1; `CALL SensorReading` x1.

Evidence lines: `Connector/adapters/base.py:47 -> models/cycle_models.py:OrganDomain`, `Connector/adapters/base.py:159 -> Connector/adapters/base.py:BaseSensorAdapter._capture_physical`, `Connector/adapters/base.py:162 -> Connector/adapters/base.py:BaseSensorAdapter._get_dispatch_payload`, `Connector/adapters/base.py:179 -> Connector/adapters/base.py:BaseSensorAdapter._calculate_payload_difference`, `Connector/adapters/base.py:248 -> models/cycle_models.py:SensorTimeSync`, `Connector/adapters/base.py:258 -> models/cycle_models.py:SensorMetadata`, `Connector/adapters/base.py:277 -> models/cycle_models.py:SensorReading`.

```mermaid
flowchart LR
  nObservationSource["ObservationSource (L19-23)"]
  nBaseSensorAdapter["BaseSensorAdapter (L26-302)"]
  nBaseSensorAdapter___init__ -.->|"OrganDomain"| t_nOrganDomainOrganDomain["OrganDomain @models/cycle_models.py"]
  nBaseSensorAdapter_capture -.->|"_capture_physical"| t_nBaseSensorAdapterBaseSensorAdapter__capture_physical["BaseSensorAdapter._capture_physical @Connector/adapters/base.py"]
  nBaseSensorAdapter_capture -.->|"_get_dispatch_payload"| t_nBaseSensorAdapterBaseSensorAdapter__get_dispatch_payload["BaseSensorAdapter._get_dispatch_payload @Connector/adapters/base.py"]
  nBaseSensorAdapter_capture -->|"_calculate_payload_difference"| t_nBaseSensorAdapterBaseSensorAdapter__calculate_payload_differ["BaseSensorAdapter._calculate_payload_difference @Connector/adapters/base.py"]
  nBaseSensorAdapter_capture -->|"SensorTimeSync"| t_nSensorTimeSyncSensorTimeSync["SensorTimeSync @models/cycle_models.py"]
  nBaseSensorAdapter_capture -->|"SensorMetadata"| t_nSensorMetadataSensorMetadata["SensorMetadata @models/cycle_models.py"]
  nBaseSensorAdapter_capture -->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  i_nBaseSensorAdapter_captureConnector_adapters_base_py_159____C["BaseSensorAdapter.capture"] --> nConnector_adapters_base_py
  i_nBaseSensorAdapter_captureConnector_adapters_base_py_162____C["BaseSensorAdapter.capture"] --> nConnector_adapters_base_py
  i_nBaseSensorAdapter_captureConnector_adapters_base_py_179____C["BaseSensorAdapter.capture"] --> nConnector_adapters_base_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BaseSensorAdapter.__init__` L47 -> `OrganDomain` [CALL/CONDITIONAL]
1. `BaseSensorAdapter.capture` L159 -> `BaseSensorAdapter._capture_physical` [CALL/CONDITIONAL]
1. `BaseSensorAdapter.capture` L162 -> `BaseSensorAdapter._get_dispatch_payload` [CALL/CONDITIONAL]
1. `BaseSensorAdapter.capture` L179 -> `BaseSensorAdapter._calculate_payload_difference` [CALL/LIVE_WIRED]
1. `BaseSensorAdapter.capture` L248 -> `SensorTimeSync` [CALL/LIVE_WIRED]
1. `BaseSensorAdapter.capture` L258 -> `SensorMetadata` [CALL/LIVE_WIRED]
1. `BaseSensorAdapter.capture` L277 -> `SensorReading` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 141, 167)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base class for all sensory hardware/software adapters. Interfaces with low-level Drivers (separating physical calls from semantic maps). Implements 10-state lifecycle engine, facts envelope parameters*.
- [INFERRED] The file is a Connector module wired through 12 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 7 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Connector/adapters/base.py:141, 167 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Connector/adapters/base.py:141 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 141,167); SILENT_EXCEPT_PASS(x1 @ 141).
- 3 conditional wire(s) fire only under feature/config guards: OrganDomain, BaseSensorAdapter._capture_physical, BaseSensorAdapter._get_dispatch_payload.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/adapters/camera.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/camera.py:1-318` (verified length 318 lines, 13563 bytes).
- Classes: `CameraAdapter` L18-318 (bases: BaseSensorAdapter, 9 methods).
- Owned state: instance attributes `CameraAdapter._memory_manager` L60, `CameraAdapter._lifecycle_state` L61, `CameraAdapter._cached_capabilities` L62, `CameraAdapter.eye` L68, `CameraAdapter._reason` L125
- Concurrency evidence: SLEEP
- In-edges: 10, out-edges: 19.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/api.py` x3 (e.g. `CameraAdapter.__init__`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x3 (e.g. `CameraAdapter.__init__`); `observatory/backend/server.py` x3 (e.g. `CameraAdapter.__init__`); `Connector/adapters/camera.py` x1 (e.g. `CameraAdapter._get_dispatch_payload`).

Outgoing callees/channels: `CALL Eye.__init__` x2; `CALL Eye` x2; `CALL SensorCapabilities` x1; `CALL CameraDriver.__init__` x1; `CALL CameraDriver` x1; `CALL OrganMemoryManager.__init__` x1; `CALL OrganMemoryManager` x1; `CALL OrganMemoryManager.load_profile` x1; `CALL OrganMemoryManager.save_profile` x1; `CALL Eye.initialize` x1; `CALL Eye.shutdown` x1; `CALL CameraAdapter.capture` x1.

Evidence lines: `Connector/adapters/camera.py:26 -> models/cycle_models.py:SensorCapabilities`, `Connector/adapters/camera.py:48 -> Runtime/drivers/camera_driver.py:CameraDriver.__init__`, `Connector/adapters/camera.py:48 -> Runtime/drivers/camera_driver.py:CameraDriver`, `Connector/adapters/camera.py:60 -> Connector/organ_memory.py:OrganMemoryManager.__init__`, `Connector/adapters/camera.py:60 -> Connector/organ_memory.py:OrganMemoryManager`, `Connector/adapters/camera.py:72 -> Runtime/organs/eye/system.py:Eye.__init__`, `Connector/adapters/camera.py:72 -> Runtime/organs/eye/system.py:Eye`, `Connector/adapters/camera.py:81 -> Connector/organ_memory.py:OrganMemoryManager.load_profile`.

```mermaid
flowchart LR
  nCameraAdapter["CameraAdapter (L18-318)"]
  nCameraAdapter___init__ -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
  nCameraAdapter___init__ -->|"__init__"| t_nCameraDriverCameraDriver___init__["CameraDriver.__init__ @Runtime/drivers/camera_driver.py"]
  nCameraAdapter___init__ -->|"CameraDriver"| t_nCameraDriverCameraDriver["CameraDriver @Runtime/drivers/camera_driver.py"]
  nCameraAdapter___init__ -->|"__init__"| t_nOrganMemoryManagerOrganMemoryManager___init__["OrganMemoryManager.__init__ @Connector/organ_memory.py"]
  nCameraAdapter___init__ -->|"OrganMemoryManager"| t_nOrganMemoryManagerOrganMemoryManager["OrganMemoryManager @Connector/organ_memory.py"]
  nCameraAdapter___init__ -.->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nCameraAdapter___init__ -.->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nCameraAdapter_initialize -->|"load_profile"| t_nOrganMemoryManagerOrganMemoryManager_load_profile["OrganMemoryManager.load_profile @Connector/organ_memory.py"]
  nCameraAdapter_initialize -->|"save_profile"| t_nOrganMemoryManagerOrganMemoryManager_save_profile["OrganMemoryManager.save_profile @Connector/organ_memory.py"]
  nCameraAdapter_initialize -->|"initialize"| t_nEyeEye_initialize["Eye.initialize @Runtime/organs/eye/system.py"]
  nCameraAdapter_shutdown -->|"shutdown"| t_nEyeEye_shutdown["Eye.shutdown @Runtime/organs/eye/system.py"]
  nCameraAdapter_read -->|"capture"| t_nCameraAdapterCameraAdapter_capture["CameraAdapter.capture @Runtime/core/adapters/camera_adapter.py"]
  nCameraAdapter_capture -.->|"_get_dispatch_payload"| t_nCameraAdapterCameraAdapter__get_dispatch_payload["CameraAdapter._get_dispatch_payload @Connector/adapters/camera.py"]
  nCameraAdapter_capture -.->|"process_measurement_stream"| t_nEyeEye_process_measurement_stream["Eye.process_measurement_stream @Runtime/organs/eye/system.py"]
  nCameraAdapter_capture -.->|"get_correlated_observation_packet"| t_nEyeEye_get_correlated_observation_packet["Eye.get_correlated_observation_packet @Runtime/organs/eye/system.py"]
  nCameraAdapter__capture_physical -->|"CameraPayload"| t_nCameraPayloadCameraPayload["CameraPayload @models/cycle_models.py"]
  nCameraAdapter__extract_observations_from_frame -->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nCameraAdapter__extract_observations_from_frame -->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nCameraAdapter__extract_observations_from_frame -->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/eye/models/eye_models.py"]
  i_nmount_organsRuntime_api_py_87____Connector_adapters_camera_p["mount_organs"] --> nConnector_adapters_camera_py
  i_nmount_organsRuntime_api_py_87____Connector_adapters_camera_p["mount_organs"] --> nConnector_adapters_camera_py
  i_nmount_organsRuntime_api_py_92____Connector_adapters_camera_p["mount_organs"] --> nConnector_adapters_camera_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_camera_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_camera_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_camera_py
  i_nCameraAdapter_captureConnector_adapters_camera_py_162____Con["CameraAdapter.capture"] --> nConnector_adapters_camera_py
  i_nVisualObservatoryServer__start_live_camera_subsystemobservat["VisualObservatoryServer._start_live_camera_subsystem"] --> nConnector_adapters_camera_py
  i_nVisualObservatoryServer__start_live_camera_subsystemobservat["VisualObservatoryServer._start_live_camera_subsystem"] --> nConnector_adapters_camera_py
  i_nVisualObservatoryServer__on_shutdownobservatory_backend_serv["VisualObservatoryServer._on_shutdown"] --> nConnector_adapters_camera_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CameraAdapter.__init__` L26 -> `SensorCapabilities` [CALL/LIVE_WIRED]
1. `CameraAdapter.__init__` L48 -> `CameraDriver.__init__` [CALL/LIVE_WIRED]
1. `CameraAdapter.__init__` L48 -> `CameraDriver` [CALL/LIVE_WIRED]
1. `CameraAdapter.__init__` L60 -> `OrganMemoryManager.__init__` [CALL/LIVE_WIRED]
1. `CameraAdapter.__init__` L60 -> `OrganMemoryManager` [CALL/LIVE_WIRED]
1. `CameraAdapter.__init__` L72 -> `Eye.__init__` [CALL/CONDITIONAL]
1. `CameraAdapter.__init__` L72 -> `Eye` [CALL/CONDITIONAL]
1. `CameraAdapter.initialize` L81 -> `OrganMemoryManager.load_profile` [CALL/LIVE_WIRED]
1. `CameraAdapter.initialize` L91 -> `OrganMemoryManager.save_profile` [CALL/LIVE_WIRED]
1. `CameraAdapter.initialize` L131 -> `Eye.initialize` [CALL/LIVE_WIRED]
1. `CameraAdapter.shutdown` L139 -> `Eye.shutdown` [CALL/LIVE_WIRED]
1. `CameraAdapter.read` L143 -> `CameraAdapter.capture` [CALL/LIVE_WIRED]
1. `CameraAdapter.capture` L162 -> `CameraAdapter._get_dispatch_payload` [CALL/CONDITIONAL]
1. `CameraAdapter.capture` L165 -> `Eye.process_measurement_stream` [CALL/CONDITIONAL]

Error path: 7 handler(s) degrade silently (lines 73, 120, 122, 179, 237)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Adapter for Physical Webcam / USB Camera streams. Coordinates local video stream acquisitions, queries OrganMemory for configurations. Does NOT contain or run ML models (YOLO, OCR, MediaPipe) internal*.
- [INFERRED] The file is a Connector module wired through 15 in-scope import(s).
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 19 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at Connector/adapters/camera.py:73, 122, 120, 179, 237 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at Connector/adapters/camera.py:120, 237 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SLEEP x1** at Connector/adapters/camera.py:88 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **DEFAULT_ZERO x1** at Connector/adapters/camera.py:168 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x5 @ 73,122,120,179,237); SILENT_EXCEPT_PASS(x2 @ 120,237); SLEEP(x1 @ 88); DEFAULT_ZERO(x1 @ 168).
- Dead callables in this file: `CameraAdapter.read` L141, `CameraAdapter._capture_physical` L184, `CameraAdapter._extract_observations_from_frame` L299.
- 5 conditional wire(s) fire only under feature/config guards: Eye.__init__, Eye, CameraAdapter._get_dispatch_payload, Eye.process_measurement_stream, Eye.get_correlated_observation_packet.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Connector/adapters/clipboard.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/clipboard.py:1-119` (verified length 119 lines, 3938 bytes).
- Classes: `ClipboardAdapter` L11-118 (bases: BaseSensorAdapter, 4 methods).
- Owned state: instance attributes `ClipboardAdapter._lifecycle_state` L35, `ClipboardAdapter._reason` L43
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL SensorCapabilities` x1.

Evidence lines: `Connector/adapters/clipboard.py:18 -> models/cycle_models.py:SensorCapabilities`.

```mermaid
flowchart LR
  nClipboardAdapter["ClipboardAdapter (L11-118)"]
  nClipboardAdapter___init__ -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ClipboardAdapter.__init__` L18 -> `SensorCapabilities` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 99)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Adapter for OS Clipboard monitors. Pulls text/files currently active in system buffers.*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/adapters/clipboard.py:99 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 99).
- Dead callables in this file: `ClipboardAdapter.initialize` L33, `ClipboardAdapter._capture_physical` L49.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Connector/adapters/dispatcher.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/dispatcher.py:1-60` (verified length 60 lines, 2763 bytes).
- Classes: `ISensoryDispatcher` L5-9 (bases: ABC, 1 methods); `EventBusSensoryDispatcher` L12-60 (bases: ISensoryDispatcher, 2 methods).
- Owned state: instance attributes `EventBusSensoryDispatcher.event_bus` L24
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/api.py` x2 (e.g. `EventBusSensoryDispatcher.__init__`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x2 (e.g. `EventBusSensoryDispatcher.__init__`).

Outgoing callees/channels: `CALL ConnectorEventBus.get_instance` x1; `CALL SensorTimeSync` x1; `CALL SensorMetadata` x1; `CALL SensorReading` x1.

Evidence lines: `Connector/adapters/dispatcher.py:21 -> Connector/connector_event_bus.py:ConnectorEventBus.get_instance`, `Connector/adapters/dispatcher.py:33 -> models/cycle_models.py:SensorTimeSync`, `Connector/adapters/dispatcher.py:42 -> models/cycle_models.py:SensorMetadata`, `Connector/adapters/dispatcher.py:51 -> models/cycle_models.py:SensorReading`.

```mermaid
flowchart LR
  nISensoryDispatcher["ISensoryDispatcher (L5-9)"]
  nEventBusSensoryDispatcher["EventBusSensoryDispatcher (L12-60)"]
  nEventBusSensoryDispatcher___init__ -.->|"get_instance"| t_nConnectorEventBusConnectorEventBus_get_instance["ConnectorEventBus.get_instance @Connector/connector_event_bus.py"]
  nEventBusSensoryDispatcher_dispatch -.->|"SensorTimeSync"| t_nSensorTimeSyncSensorTimeSync["SensorTimeSync @models/cycle_models.py"]
  nEventBusSensoryDispatcher_dispatch -.->|"SensorMetadata"| t_nSensorMetadataSensorMetadata["SensorMetadata @models/cycle_models.py"]
  nEventBusSensoryDispatcher_dispatch -.->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  i_nmount_organsRuntime_api_py_69____Connector_adapters_dispatch["mount_organs"] --> nConnector_adapters_dispatcher_py
  i_nmount_organsRuntime_api_py_69____Connector_adapters_dispatch["mount_organs"] --> nConnector_adapters_dispatcher_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_dispatcher_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_dispatcher_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EventBusSensoryDispatcher.__init__` L21 -> `ConnectorEventBus.get_instance` [CALL/CONDITIONAL]
1. `EventBusSensoryDispatcher.dispatch` L33 -> `SensorTimeSync` [CALL/CONDITIONAL]
1. `EventBusSensoryDispatcher.dispatch` L42 -> `SensorMetadata` [CALL/CONDITIONAL]
1. `EventBusSensoryDispatcher.dispatch` L51 -> `SensorReading` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (lines 22, 58)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Concrete sensory dispatcher that routes hardware sensor payloads directly to the ConnectorEventBus. Completes the hardware pipeline: Organ -> Dispatcher -> Connector -> Executive -> Perception.*.
- [INFERRED] The file is a Connector module wired through 6 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Connector/adapters/dispatcher.py:22, 58 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 22,58).
- Dead callables in this file: `EventBusSensoryDispatcher.dispatch` L26.
- 4 conditional wire(s) fire only under feature/config guards: ConnectorEventBus.get_instance, SensorTimeSync, SensorMetadata, SensorReading.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Connector/adapters/file_system.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/file_system.py:1-128` (verified length 128 lines, 4664 bytes).
- Classes: `FileSystemWatcherAdapter` L11-127 (bases: BaseSensorAdapter, 4 methods).
- Owned state: instance attributes `FileSystemWatcherAdapter._observer` L32, `FileSystemWatcherAdapter._event_buffer` L33, `FileSystemWatcherAdapter._lifecycle_state` L37, `FileSystemWatcherAdapter.adapter` L47, `FileSystemWatcherAdapter._reason` L65
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL SensorCapabilities` x1.

Evidence lines: `Connector/adapters/file_system.py:18 -> models/cycle_models.py:SensorCapabilities`.

```mermaid
flowchart LR
  nFileSystemWatcherAdapter["FileSystemWatcherAdapter (L11-127)"]
  nFileSystemWatcherAdapter___init__ -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `FileSystemWatcherAdapter.__init__` L18 -> `SensorCapabilities` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 73)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Adapter for File System Activity watchers. Monitors a directory folder for file creation/modification events.*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at Connector/adapters/file_system.py:73 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at Connector/adapters/file_system.py:73 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 73); BROAD_EXCEPT(x1 @ 73).
- Dead callables in this file: `FileSystemWatcherAdapter.initialize` L35, `FileSystemWatcherAdapter._capture_physical` L78.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Connector/adapters/input_hooks.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/input_hooks.py:1-130` (verified length 130 lines, 4644 bytes).
- Classes: `InputHooksAdapter` L11-129 (bases: BaseSensorAdapter, 4 methods).
- Owned state: instance attributes `InputHooksAdapter._listener_keyboard` L32, `InputHooksAdapter._listener_mouse` L33, `InputHooksAdapter._event_buffer` L34, `InputHooksAdapter._lifecycle_state` L38, `InputHooksAdapter._reason` L61
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL SensorCapabilities` x1.

Evidence lines: `Connector/adapters/input_hooks.py:18 -> models/cycle_models.py:SensorCapabilities`.

```mermaid
flowchart LR
  nInputHooksAdapter["InputHooksAdapter (L11-129)"]
  nInputHooksAdapter___init__ -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `InputHooksAdapter.__init__` L18 -> `SensorCapabilities` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 68, 75)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Adapter for Keyboard/Mouse input activity monitors. Tracks raw user interaction events without blocking OS events.*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x2** at Connector/adapters/input_hooks.py:68, 75 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x2** at Connector/adapters/input_hooks.py:68, 75 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **STUB_MARKER x1** at Connector/adapters/input_hooks.py:61 — explicit stub/placeholder marker in source (03 §4.3 (incomplete implementation on a live path))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x2 @ 68,75); BROAD_EXCEPT(x2 @ 68,75); STUB_MARKER(x1 @ 61).
- Dead callables in this file: `InputHooksAdapter.initialize` L36, `InputHooksAdapter._capture_physical` L80.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Connector/adapters/screen.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/screen.py:1-471` (verified length 471 lines, 17450 bytes).
- Classes: `PixelFormat` L24-29 (bases: Enum, 0 methods); `CaptureType` L32-37 (bases: Enum, 0 methods); `ScreenFrame` L41-48 (bases: object, 0 methods); `CursorState` L52-56 (bases: object, 0 methods); `CaptureRegion` L60-65 (bases: object, 0 methods); `DisplayProfile` L69-77 (bases: object, 0 methods); `LiveDisplayState` L81-93 (bases: object, 0 methods); `ClockSync` L97-100 (bases: object, 0 methods); `RawScreenPayload` L104-125 (bases: object, 0 methods); `IScreenDriver` L132-179 (bases: BaseDriver,ABC, 10 methods); `ScreenAdapter` L189-470 (bases: BaseSensorAdapter, 8 methods).
- Owned state: instance attributes `IScreenDriver._is_initialized` L143, `ScreenAdapter.eye` L226, `ScreenAdapter._latest_delta` L233, `ScreenAdapter._cached_capabilities` L234, `ScreenAdapter._lifecycle_state` L251, `ScreenAdapter._reason` L278
- Concurrency evidence: none detected
- In-edges: 18, out-edges: 17.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/adapters/screen.py` x7 (e.g. `IScreenDriver.initialize`); `Runtime/api.py` x4 (e.g. `ScreenAdapter.__init__`); `Runtime/drivers/screen/pil_driver.py` x4 (e.g. `ScreenFrame`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x3 (e.g. `ScreenAdapter.__init__`).

Outgoing callees/channels: `CALL Eye.initialize` x2; `CALL ScreenAdapter._get_dispatch_payload` x2; `CALL IScreenDriver.initialize` x1; `CALL IScreenDriver.shutdown` x1; `CALL IScreenDriver.capture` x1; `CALL SensorCapabilities` x1; `CALL PILImageGrabDriver.__init__` x1; `CALL PILImageGrabDriver` x1; `CALL Eye.__init__` x1; `CALL Eye` x1; `CALL ScreenAdapter.capture` x1; `CALL ScreenAdapter._capture_physical` x1.

Evidence lines: `Connector/adapters/screen.py:141 -> Connector/adapters/screen.py:IScreenDriver.initialize`, `Connector/adapters/screen.py:146 -> Connector/adapters/screen.py:IScreenDriver.shutdown`, `Connector/adapters/screen.py:151 -> Connector/adapters/screen.py:IScreenDriver.capture`, `Connector/adapters/screen.py:197 -> models/cycle_models.py:SensorCapabilities`, `Connector/adapters/screen.py:213 -> Runtime/drivers/screen/pil_driver.py:PILImageGrabDriver.__init__`, `Connector/adapters/screen.py:213 -> Runtime/drivers/screen/pil_driver.py:PILImageGrabDriver`, `Connector/adapters/screen.py:230 -> Runtime/organs/eye/system.py:Eye.__init__`, `Connector/adapters/screen.py:230 -> Runtime/organs/eye/system.py:Eye`.

```mermaid
flowchart LR
  nPixelFormat["PixelFormat (L24-29)"]
  nCaptureType["CaptureType (L32-37)"]
  nScreenFrame["ScreenFrame (L41-48)"]
  nCursorState["CursorState (L52-56)"]
  nCaptureRegion["CaptureRegion (L60-65)"]
  nDisplayProfile["DisplayProfile (L69-77)"]
  nLiveDisplayState["LiveDisplayState (L81-93)"]
  nClockSync["ClockSync (L97-100)"]
  nRawScreenPayload["RawScreenPayload (L104-125)"]
  nIScreenDriver["IScreenDriver (L132-179)"]
  nScreenAdapter["ScreenAdapter (L189-470)"]
  nIScreenDriver_open -->|"initialize"| t_nIScreenDriverIScreenDriver_initialize["IScreenDriver.initialize @Connector/adapters/screen.py"]
  nIScreenDriver_close -->|"shutdown"| t_nIScreenDriverIScreenDriver_shutdown["IScreenDriver.shutdown @Connector/adapters/screen.py"]
  nIScreenDriver_read -->|"capture"| t_nIScreenDriverIScreenDriver_capture["IScreenDriver.capture @Connector/adapters/screen.py"]
  nScreenAdapter___init__ -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
  nScreenAdapter___init__ -->|"__init__"| t_nPILImageGrabDriverPILImageGrabDriver___init__["PILImageGrabDriver.__init__ @Runtime/drivers/screen/pil_driver.py"]
  nScreenAdapter___init__ -->|"PILImageGrabDriver"| t_nPILImageGrabDriverPILImageGrabDriver["PILImageGrabDriver @Runtime/drivers/screen/pil_driver.py"]
  nScreenAdapter___init__ -.->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nScreenAdapter___init__ -.->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nScreenAdapter_connect_eye -.->|"initialize"| t_nEyeEye_initialize["Eye.initialize @Runtime/organs/eye/system.py"]
  nScreenAdapter_initialize -.->|"initialize"| t_nEyeEye_initialize["Eye.initialize @Runtime/organs/eye/system.py"]
  nScreenAdapter_read -->|"capture"| t_nScreenAdapterScreenAdapter_capture["ScreenAdapter.capture @Connector/adapters/screen.py"]
  nScreenAdapter_capture -->|"_capture_physical"| t_nScreenAdapterScreenAdapter__capture_physical["ScreenAdapter._capture_physical @Connector/adapters/screen.py"]
  nScreenAdapter_capture -->|"_get_dispatch_payload"| t_nScreenAdapterScreenAdapter__get_dispatch_payload["ScreenAdapter._get_dispatch_payload @Connector/adapters/screen.py"]
  nScreenAdapter_capture -.->|"process_measurement_stream"| t_nEyeEye_process_measurement_stream["Eye.process_measurement_stream @Runtime/organs/eye/system.py"]
  nScreenAdapter_capture -.->|"get_correlated_observation_packet"| t_nEyeEye_get_correlated_observation_packet["Eye.get_correlated_observation_packet @Runtime/organs/eye/system.py"]
  nScreenAdapter__capture_physical -->|"ScreenPayload"| t_nScreenPayloadScreenPayload["ScreenPayload @models/cycle_models.py"]
  i_nmount_organsRuntime_api_py_128____Connector_adapters_screen_["mount_organs"] --> nConnector_adapters_screen_py
  i_nmount_organsRuntime_api_py_128____Connector_adapters_screen_["mount_organs"] --> nConnector_adapters_screen_py
  i_nmount_organsRuntime_api_py_134____Connector_adapters_screen_["mount_organs"] --> nConnector_adapters_screen_py
  i_nmount_organsRuntime_api_py_145____Connector_adapters_screen_["mount_organs"] --> nConnector_adapters_screen_py
  i_nPILImageGrabDriver_captureRuntime_drivers_screen_pil_driver_["PILImageGrabDriver.capture"] --> nConnector_adapters_screen_py
  i_nPILImageGrabDriver_get_display_profileRuntime_drivers_screen["PILImageGrabDriver.get_display_profile"] --> nConnector_adapters_screen_py
  i_nPILImageGrabDriver_get_live_stateRuntime_drivers_screen_pil_["PILImageGrabDriver.get_live_state"] --> nConnector_adapters_screen_py
  i_nPILImageGrabDriver_get_live_stateRuntime_drivers_screen_pil_["PILImageGrabDriver.get_live_state"] --> nConnector_adapters_screen_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_screen_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_screen_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nConnector_adapters_screen_py
  i_nIScreenDriver_openConnector_adapters_screen_py_141____Connec["IScreenDriver.open"] --> nConnector_adapters_screen_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IScreenDriver.open` L141 -> `IScreenDriver.initialize` [CALL/LIVE_WIRED]
1. `IScreenDriver.close` L146 -> `IScreenDriver.shutdown` [CALL/LIVE_WIRED]
1. `IScreenDriver.read` L151 -> `IScreenDriver.capture` [CALL/LIVE_WIRED]
1. `ScreenAdapter.__init__` L197 -> `SensorCapabilities` [CALL/LIVE_WIRED]
1. `ScreenAdapter.__init__` L213 -> `PILImageGrabDriver.__init__` [CALL/LIVE_WIRED]
1. `ScreenAdapter.__init__` L213 -> `PILImageGrabDriver` [CALL/LIVE_WIRED]
1. `ScreenAdapter.__init__` L230 -> `Eye.__init__` [CALL/CONDITIONAL]
1. `ScreenAdapter.__init__` L230 -> `Eye` [CALL/CONDITIONAL]
1. `ScreenAdapter.connect_eye` L245 -> `Eye.initialize` [CALL/CONDITIONAL]
1. `ScreenAdapter.initialize` L254 -> `Eye.initialize` [CALL/CONDITIONAL]
1. `ScreenAdapter.read` L288 -> `ScreenAdapter.capture` [CALL/LIVE_WIRED]
1. `ScreenAdapter.capture` L299 -> `ScreenAdapter._capture_physical` [CALL/LIVE_WIRED]
1. `ScreenAdapter.capture` L300 -> `ScreenAdapter._get_dispatch_payload` [CALL/LIVE_WIRED]
1. `ScreenAdapter.capture` L328 -> `ScreenAdapter._get_dispatch_payload` [CALL/CONDITIONAL]

Error path: 7 handler(s) degrade silently (lines 231, 246, 255, 269, 271, 344)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Raw block representation returned directly by IScreenDriver.*.
- [INFERRED] The file is a Connector module wired through 15 in-scope import(s).
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 17 verified out-edge(s) and 18 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at Connector/adapters/screen.py:231, 246, 255, 271, 269, 344 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Connector/adapters/screen.py:269 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 231,246,255,271,269,344); SILENT_EXCEPT_PASS(x1 @ 269).
- Dead callables in this file: `ScreenAdapter.read` L286.
- 7 conditional wire(s) fire only under feature/config guards: Eye.__init__, Eye, Eye.initialize, Eye.initialize, ScreenAdapter._get_dispatch_payload.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Connector/adapters/window_state.py`

### Q1. WHAT IS IT?

- Path: `Connector/adapters/window_state.py:1-135` (verified length 135 lines, 4778 bytes).
- Classes: `WindowStateAdapter` L11-134 (bases: BaseSensorAdapter, 4 methods).
- Owned state: instance attributes `WindowStateAdapter._lifecycle_state` L35, `WindowStateAdapter._reason` L49
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL SensorCapabilities` x1.

Evidence lines: `Connector/adapters/window_state.py:18 -> models/cycle_models.py:SensorCapabilities`.

```mermaid
flowchart LR
  nWindowStateAdapter["WindowStateAdapter (L11-134)"]
  nWindowStateAdapter___init__ -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `WindowStateAdapter.__init__` L18 -> `SensorCapabilities` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 115)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Adapter for Active OS GUI Window state trackers. Resolves window process titles, titles, and boundaries.*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/adapters/window_state.py:115 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 115).
- Dead callables in this file: `WindowStateAdapter.initialize` L33, `WindowStateAdapter._capture_physical` L55.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Connector/diagnostics/crash_report.py`

### Q1. WHAT IS IT?

- Path: `Connector/diagnostics/crash_report.py:1-25` (verified length 25 lines, 842 bytes).
- Classes: `CrashReport` L4-25 (bases: object, 3 methods).
- Owned state: instance attributes `CrashReport._crashes` L9
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nCrashReport["CrashReport (L4-25)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Logs and indexes exception stack traces occurring within raw hardware drivers.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `CrashReport.record_crash` L11, `CrashReport.generate` L20.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Connector/diagnostics/health_report.py`

### Q1. WHAT IS IT?

- Path: `Connector/diagnostics/health_report.py:1-24` (verified length 24 lines, 848 bytes).
- Classes: `HealthReport` L4-24 (bases: object, 2 methods).
- Owned state: instance attributes `HealthReport.health_manager` L9
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_performance_validation.py` x3 (e.g. `HealthReport.__init__`).

Outgoing callees/channels: `CALL HealthManager.get_health_telemetry` x1.

Evidence lines: `Connector/diagnostics/health_report.py:12 -> Connector/health_manager.py:HealthManager.get_health_telemetry`.

```mermaid
flowchart LR
  nHealthReport["HealthReport (L4-24)"]
  nHealthReport_generate -->|"get_health_telemetry"| t_nHealthManagerHealthManager_get_health_telemetry["HealthManager.get_health_telemetry @Connector/health_manager.py"]
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_diagnostics_health_report_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_diagnostics_health_report_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_diagnostics_health_report_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `HealthReport.generate` L12 -> `HealthManager.get_health_telemetry` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Compiles battery, temperature, load profiles into standard diagnosis schemas.*.
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at Connector/diagnostics/health_report.py:15, 17 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 15,17).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/diagnostics/latency_report.py`

### Q1. WHAT IS IT?

- Path: `Connector/diagnostics/latency_report.py:1-21` (verified length 21 lines, 789 bytes).
- Classes: `LatencyReport` L4-21 (bases: object, 2 methods).
- Owned state: instance attributes `LatencyReport.telemetry_manager` L9
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_performance_validation.py` x3 (e.g. `LatencyReport.__init__`).

Outgoing callees/channels: `CALL TelemetryManager.get_all_metrics` x1.

Evidence lines: `Connector/diagnostics/latency_report.py:12 -> Connector/telemetry_manager.py:TelemetryManager.get_all_metrics`.

```mermaid
flowchart LR
  nLatencyReport["LatencyReport (L4-21)"]
  nLatencyReport_generate -->|"get_all_metrics"| t_nTelemetryManagerTelemetryManager_get_all_metrics["TelemetryManager.get_all_metrics @Connector/telemetry_manager.py"]
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_diagnostics_latency_report_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_diagnostics_latency_report_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_diagnostics_latency_report_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LatencyReport.generate` L12 -> `TelemetryManager.get_all_metrics` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Compiles data transit latency statistics.*.
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/diagnostics/performance_report.py`

### Q1. WHAT IS IT?

- Path: `Connector/diagnostics/performance_report.py:1-23` (verified length 23 lines, 864 bytes).
- Classes: `PerformanceReport` L4-23 (bases: object, 2 methods).
- Owned state: instance attributes `PerformanceReport.telemetry_manager` L9
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_performance_validation.py` x3 (e.g. `PerformanceReport.__init__`).

Outgoing callees/channels: `CALL TelemetryManager.get_all_metrics` x1.

Evidence lines: `Connector/diagnostics/performance_report.py:12 -> Connector/telemetry_manager.py:TelemetryManager.get_all_metrics`.

```mermaid
flowchart LR
  nPerformanceReport["PerformanceReport (L4-23)"]
  nPerformanceReport_generate -->|"get_all_metrics"| t_nTelemetryManagerTelemetryManager_get_all_metrics["TelemetryManager.get_all_metrics @Connector/telemetry_manager.py"]
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_diagnostics_performance_report_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_diagnostics_performance_report_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_diagnostics_performance_report_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PerformanceReport.generate` L12 -> `TelemetryManager.get_all_metrics` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Compiles packet loss, drop rates, and FPS performance details.*.
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **DEFAULT_ZERO x1** at Connector/diagnostics/performance_report.py:15 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x1 @ 15).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/drivers/base.py`

### Q1. WHAT IS IT?

Module docstring: *Connector Base Driver Interface Contract.*

- Path: `Connector/drivers/base.py:1-44` (verified length 44 lines, 1160 bytes).
- Classes: `BaseDriver` L9-42 (bases: ABC, 6 methods).
- Owned state: instance attributes `BaseDriver.driver_id` L14, `BaseDriver.config` L15, `BaseDriver._lock` L16, `BaseDriver._is_initialized` L17
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBaseDriver["BaseDriver (L9-42)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Connector Base Driver Interface Contract.*.
- [INFERRED] Class-level contract: *Abstract Base Driver contract dealing directly with OS APIs and hardware registers.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/verification/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Connector verification subsystem.*

- Path: `Connector/verification/__init__.py:1-3` (verified length 3 lines, 42 bytes).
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

- [INFERRED] Stated intent: *Connector verification subsystem.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/verification/connector_actuator_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_actuator_validation.py:1-60` (verified length 60 lines, 2443 bytes).
- Classes: `ConnectorActuatorValidation` L7-60 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 0, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL CommandRouter.__init__` x1; `CALL CommandRouter` x1; `CALL CommandRouter.register_command_handler` x1; `CALL CommandRouter.route_command` x1.

Evidence lines: `Connector/verification/connector_actuator_validation.py:21 -> Connector/command_router.py:CommandRouter.__init__`, `Connector/verification/connector_actuator_validation.py:21 -> Connector/command_router.py:CommandRouter`, `Connector/verification/connector_actuator_validation.py:30 -> Connector/command_router.py:CommandRouter.register_command_handler`, `Connector/verification/connector_actuator_validation.py:33 -> Connector/command_router.py:CommandRouter.route_command`.

```mermaid
flowchart LR
  nConnectorActuatorValidation["ConnectorActuatorValidation (L7-60)"]
  nConnectorActuatorValidation_run -->|"__init__"| t_nCommandRouterCommandRouter___init__["CommandRouter.__init__ @Connector/command_router.py"]
  nConnectorActuatorValidation_run -->|"CommandRouter"| t_nCommandRouterCommandRouter["CommandRouter @Connector/command_router.py"]
  nConnectorActuatorValidation_run -->|"register_command_handler"| t_nCommandRouterCommandRouter_register_command_handler["CommandRouter.register_command_handler @Connector/command_router.py"]
  nConnectorActuatorValidation_run -->|"route_command"| t_nCommandRouterCommandRouter_route_command["CommandRouter.route_command @Connector/command_router.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorActuatorValidation.run` L21 -> `CommandRouter.__init__` [CALL/LIVE_WIRED]
1. `ConnectorActuatorValidation.run` L21 -> `CommandRouter` [CALL/LIVE_WIRED]
1. `ConnectorActuatorValidation.run` L30 -> `CommandRouter.register_command_handler` [CALL/LIVE_WIRED]
1. `ConnectorActuatorValidation.run` L33 -> `CommandRouter.route_command` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **SLEEP x1** at Connector/verification/connector_actuator_validation.py:27 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SLEEP(x1 @ 27).
- Dead callables in this file: `ConnectorActuatorValidation.name` L9, `ConnectorActuatorValidation.description` L13, `ConnectorActuatorValidation.verify` L49, `ConnectorActuatorValidation.score` L57.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_adapter_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_adapter_validation.py:1-67` (verified length 67 lines, 3314 bytes).
- Classes: `ConnectorAdapterValidation` L7-67 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nConnectorAdapterValidation["ConnectorAdapterValidation (L7-67)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 1 handler(s) degrade silently (line 53)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 2 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/verification/connector_adapter_validation.py:53 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 53).
- Dead callables in this file: `ConnectorAdapterValidation.name` L9, `ConnectorAdapterValidation.description` L13, `ConnectorAdapterValidation.verify` L59, `ConnectorAdapterValidation.score` L63.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Connector/verification/connector_api_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_api_validation.py:1-63` (verified length 63 lines, 2953 bytes).
- Classes: `ConnectorApiValidation` L5-63 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL IdentitySystem.generate_fingerprint` x1.

Evidence lines: `Connector/verification/connector_api_validation.py:47 -> Connector/identity_system.py:IdentitySystem.generate_fingerprint`.

```mermaid
flowchart LR
  nConnectorApiValidation["ConnectorApiValidation (L5-63)"]
  nConnectorApiValidation_run -.->|"generate_fingerprint"| t_nIdentitySystemIdentitySystem_generate_fingerprint["IdentitySystem.generate_fingerprint @Connector/identity_system.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorApiValidation.run` L47 -> `IdentitySystem.generate_fingerprint` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (lines 40, 50)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 3 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Connector/verification/connector_api_validation.py:50, 40 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 50,40).
- Dead callables in this file: `ConnectorApiValidation.name` L7, `ConnectorApiValidation.description` L11, `ConnectorApiValidation.verify` L54, `ConnectorApiValidation.score` L60.
- 1 conditional wire(s) fire only under feature/config guards: IdentitySystem.generate_fingerprint.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_architecture_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_architecture_validation.py:1-95` (verified length 95 lines, 4176 bytes).
- Classes: `TestDriver` L8-16 (bases: BaseDriver, 4 methods); `TestAdapter` L18-28 (bases: BaseSensorAdapter, 4 methods); `ConnectorArchitectureValidation` L31-95 (bases: BaseConnectorVerification, 5 methods).
- Owned state: instance attributes `TestDriver._is_initialized` L10
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL SensorCapabilities` x1; `CALL BodyManager.__init__` x1; `CALL BodyManager` x1; `CALL BodyManager.register_body` x1; `CALL BodyManager.get_body` x1.

Evidence lines: `Connector/verification/connector_architecture_validation.py:58 -> models/cycle_models.py:SensorCapabilities`, `Connector/verification/connector_architecture_validation.py:75 -> Connector/body_manager.py:BodyManager.__init__`, `Connector/verification/connector_architecture_validation.py:75 -> Connector/body_manager.py:BodyManager`, `Connector/verification/connector_architecture_validation.py:78 -> Connector/body_manager.py:BodyManager.register_body`, `Connector/verification/connector_architecture_validation.py:79 -> Runtime/managers/body_manager.py:BodyManager.get_body`.

```mermaid
flowchart LR
  nTestDriver["TestDriver (L8-16)"]
  nTestAdapter["TestAdapter (L18-28)"]
  nConnectorArchitectureValidation["ConnectorArchitectureValidation (L31-95)"]
  nConnectorArchitectureValidation_run -.->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
  nConnectorArchitectureValidation_run -.->|"__init__"| t_nBodyManagerBodyManager___init__["BodyManager.__init__ @Connector/body_manager.py"]
  nConnectorArchitectureValidation_run -.->|"BodyManager"| t_nBodyManagerBodyManager["BodyManager @Connector/body_manager.py"]
  nConnectorArchitectureValidation_run -.->|"register_body"| t_nBodyManagerBodyManager_register_body["BodyManager.register_body @Connector/body_manager.py"]
  nConnectorArchitectureValidation_run -.->|"get_body"| t_nBodyManagerBodyManager_get_body["BodyManager.get_body @Runtime/managers/body_manager.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorArchitectureValidation.run` L58 -> `SensorCapabilities` [CALL/CONDITIONAL]
1. `ConnectorArchitectureValidation.run` L75 -> `BodyManager.__init__` [CALL/CONDITIONAL]
1. `ConnectorArchitectureValidation.run` L75 -> `BodyManager` [CALL/CONDITIONAL]
1. `ConnectorArchitectureValidation.run` L78 -> `BodyManager.register_body` [CALL/CONDITIONAL]
1. `ConnectorArchitectureValidation.run` L79 -> `BodyManager.get_body` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (lines 69, 83)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 6 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 5 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Connector/verification/connector_architecture_validation.py:69, 83 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 69,83).
- Dead callables in this file: `TestDriver.open` L9, `TestDriver.read` L11, `TestDriver.write` L13, `TestDriver.close` L15, `TestAdapter._capture_physical` L19, `TestAdapter._capture_simulation` L23, `TestAdapter.initialize` L25, `ConnectorArchitectureValidation.name` L33, `ConnectorArchitectureValidation.description` L37, `ConnectorArchitectureValidation.verify` L86.
- 5 conditional wire(s) fire only under feature/config guards: SensorCapabilities, BodyManager.__init__, BodyManager, BodyManager.register_body, BodyManager.get_body.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 11 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_boundary_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_boundary_validation.py:1-93` (verified length 93 lines, 4500 bytes).
- Classes: `ConnectorBoundaryValidation` L7-93 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL BrainBuilder.build_brain` x1.

Evidence lines: `Connector/verification/connector_boundary_validation.py:54 -> systems/language/backup/brain_builder_pre_root_cause_fix.py:BrainBuilder.build_brain`.

```mermaid
flowchart LR
  nConnectorBoundaryValidation["ConnectorBoundaryValidation (L7-93)"]
  nConnectorBoundaryValidation_run -.->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorBoundaryValidation.run` L54 -> `BrainBuilder.build_brain` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 45, 82)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 3 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Connector/verification/connector_boundary_validation.py:82, 45 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Connector/verification/connector_boundary_validation.py:45 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 82,45); SILENT_EXCEPT_PASS(x1 @ 45).
- Dead callables in this file: `ConnectorBoundaryValidation.name` L9, `ConnectorBoundaryValidation.description` L13, `ConnectorBoundaryValidation.verify` L85, `ConnectorBoundaryValidation.score` L89.
- 1 conditional wire(s) fire only under feature/config guards: BrainBuilder.build_brain.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_capability_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_capability_validation.py:1-80` (verified length 80 lines, 3882 bytes).
- Classes: `ConnectorCapabilityValidation` L6-80 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL CapabilityNegotiator.reserve_capacity` x2; `CALL CapabilityNegotiator.negotiate_fps` x2; `CALL CapabilityNegotiator.__init__` x1; `CALL CapabilityNegotiator` x1; `CALL CapabilityNegotiator.register_capacity` x1; `CALL CapabilityNegotiator.release_capacity` x1.

Evidence lines: `Connector/verification/connector_capability_validation.py:21 -> Connector/capability_negotiation.py:CapabilityNegotiator.__init__`, `Connector/verification/connector_capability_validation.py:21 -> Connector/capability_negotiation.py:CapabilityNegotiator`, `Connector/verification/connector_capability_validation.py:26 -> Connector/capability_negotiation.py:CapabilityNegotiator.register_capacity`, `Connector/verification/connector_capability_validation.py:35 -> Connector/capability_negotiation.py:CapabilityNegotiator.reserve_capacity`, `Connector/verification/connector_capability_validation.py:43 -> Connector/capability_negotiation.py:CapabilityNegotiator.reserve_capacity`, `Connector/verification/connector_capability_validation.py:48 -> Connector/capability_negotiation.py:CapabilityNegotiator.release_capacity`, `Connector/verification/connector_capability_validation.py:57 -> Connector/capability_negotiation.py:CapabilityNegotiator.negotiate_fps`, `Connector/verification/connector_capability_validation.py:59 -> Connector/capability_negotiation.py:CapabilityNegotiator.negotiate_fps`.

```mermaid
flowchart LR
  nConnectorCapabilityValidation["ConnectorCapabilityValidation (L6-80)"]
  nConnectorCapabilityValidation_run -->|"__init__"| t_nCapabilityNegotiatorCapabilityNegotiator___init__["CapabilityNegotiator.__init__ @Connector/capability_negotiation.py"]
  nConnectorCapabilityValidation_run -->|"CapabilityNegotiator"| t_nCapabilityNegotiatorCapabilityNegotiator["CapabilityNegotiator @Connector/capability_negotiation.py"]
  nConnectorCapabilityValidation_run -->|"register_capacity"| t_nCapabilityNegotiatorCapabilityNegotiator_register_capacity["CapabilityNegotiator.register_capacity @Connector/capability_negotiation.py"]
  nConnectorCapabilityValidation_run -->|"reserve_capacity"| t_nCapabilityNegotiatorCapabilityNegotiator_reserve_capacity["CapabilityNegotiator.reserve_capacity @Connector/capability_negotiation.py"]
  nConnectorCapabilityValidation_run -->|"release_capacity"| t_nCapabilityNegotiatorCapabilityNegotiator_release_capacity["CapabilityNegotiator.release_capacity @Connector/capability_negotiation.py"]
  nConnectorCapabilityValidation_run -->|"negotiate_fps"| t_nCapabilityNegotiatorCapabilityNegotiator_negotiate_fps["CapabilityNegotiator.negotiate_fps @Connector/capability_negotiation.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorCapabilityValidation.run` L21 -> `CapabilityNegotiator.__init__` [CALL/LIVE_WIRED]
1. `ConnectorCapabilityValidation.run` L21 -> `CapabilityNegotiator` [CALL/LIVE_WIRED]
1. `ConnectorCapabilityValidation.run` L26 -> `CapabilityNegotiator.register_capacity` [CALL/LIVE_WIRED]
1. `ConnectorCapabilityValidation.run` L35 -> `CapabilityNegotiator.reserve_capacity` [CALL/LIVE_WIRED]
1. `ConnectorCapabilityValidation.run` L43 -> `CapabilityNegotiator.reserve_capacity` [CALL/LIVE_WIRED]
1. `ConnectorCapabilityValidation.run` L48 -> `CapabilityNegotiator.release_capacity` [CALL/LIVE_WIRED]
1. `ConnectorCapabilityValidation.run` L57 -> `CapabilityNegotiator.negotiate_fps` [CALL/LIVE_WIRED]
1. `ConnectorCapabilityValidation.run` L59 -> `CapabilityNegotiator.negotiate_fps` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 8 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConnectorCapabilityValidation.name` L8, `ConnectorCapabilityValidation.description` L12, `ConnectorCapabilityValidation.verify` L67, `ConnectorCapabilityValidation.score` L77.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_command_router_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_command_router_validation.py:1-85` (verified length 85 lines, 3962 bytes).
- Classes: `ConnectorCommandRouterValidation` L7-85 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 0, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL CommandRouter.route_command` x4; `CALL CommandRouter.register_command_handler` x3; `CALL CommandRouter.__init__` x1; `CALL CommandRouter` x1.

Evidence lines: `Connector/verification/connector_command_router_validation.py:22 -> Connector/command_router.py:CommandRouter.__init__`, `Connector/verification/connector_command_router_validation.py:22 -> Connector/command_router.py:CommandRouter`, `Connector/verification/connector_command_router_validation.py:29 -> Connector/command_router.py:CommandRouter.register_command_handler`, `Connector/verification/connector_command_router_validation.py:32 -> Connector/command_router.py:CommandRouter.route_command`, `Connector/verification/connector_command_router_validation.py:44 -> Connector/command_router.py:CommandRouter.register_command_handler`, `Connector/verification/connector_command_router_validation.py:47 -> Connector/command_router.py:CommandRouter.route_command`, `Connector/verification/connector_command_router_validation.py:57 -> Connector/command_router.py:CommandRouter.register_command_handler`, `Connector/verification/connector_command_router_validation.py:60 -> Connector/command_router.py:CommandRouter.route_command`.

```mermaid
flowchart LR
  nConnectorCommandRouterValidation["ConnectorCommandRouterValidation (L7-85)"]
  nConnectorCommandRouterValidation_run -->|"__init__"| t_nCommandRouterCommandRouter___init__["CommandRouter.__init__ @Connector/command_router.py"]
  nConnectorCommandRouterValidation_run -->|"CommandRouter"| t_nCommandRouterCommandRouter["CommandRouter @Connector/command_router.py"]
  nConnectorCommandRouterValidation_run -->|"register_command_handler"| t_nCommandRouterCommandRouter_register_command_handler["CommandRouter.register_command_handler @Connector/command_router.py"]
  nConnectorCommandRouterValidation_run -->|"route_command"| t_nCommandRouterCommandRouter_route_command["CommandRouter.route_command @Connector/command_router.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorCommandRouterValidation.run` L22 -> `CommandRouter.__init__` [CALL/LIVE_WIRED]
1. `ConnectorCommandRouterValidation.run` L22 -> `CommandRouter` [CALL/LIVE_WIRED]
1. `ConnectorCommandRouterValidation.run` L29 -> `CommandRouter.register_command_handler` [CALL/LIVE_WIRED]
1. `ConnectorCommandRouterValidation.run` L32 -> `CommandRouter.route_command` [CALL/LIVE_WIRED]
1. `ConnectorCommandRouterValidation.run` L44 -> `CommandRouter.register_command_handler` [CALL/LIVE_WIRED]
1. `ConnectorCommandRouterValidation.run` L47 -> `CommandRouter.route_command` [CALL/LIVE_WIRED]
1. `ConnectorCommandRouterValidation.run` L57 -> `CommandRouter.register_command_handler` [CALL/LIVE_WIRED]
1. `ConnectorCommandRouterValidation.run` L60 -> `CommandRouter.route_command` [CALL/LIVE_WIRED]
1. `ConnectorCommandRouterValidation.run` L66 -> `CommandRouter.route_command` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 9 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **SLEEP x2** at Connector/verification/connector_command_router_validation.py:26, 54 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SLEEP(x2 @ 26,54).
- Dead callables in this file: `ConnectorCommandRouterValidation.name` L9, `ConnectorCommandRouterValidation.description` L13, `ConnectorCommandRouterValidation.verify` L71, `ConnectorCommandRouterValidation.score` L81.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_compatibility_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_compatibility_validation.py:1-61` (verified length 61 lines, 2873 bytes).
- Classes: `ConnectorCompatibilityValidation` L7-61 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL BrainCompatibilityScanner.__init__` x1; `CALL BrainCompatibilityScanner` x1; `CALL SensorCapabilities` x1; `CALL BrainCompatibilityScanner.scan_and_optimize` x1.

Evidence lines: `Connector/verification/connector_compatibility_validation.py:20 -> Connector/compatibility.py:BrainCompatibilityScanner.__init__`, `Connector/verification/connector_compatibility_validation.py:20 -> Connector/compatibility.py:BrainCompatibilityScanner`, `Connector/verification/connector_compatibility_validation.py:25 -> models/cycle_models.py:SensorCapabilities`, `Connector/verification/connector_compatibility_validation.py:33 -> Connector/compatibility.py:BrainCompatibilityScanner.scan_and_optimize`.

```mermaid
flowchart LR
  nConnectorCompatibilityValidation["ConnectorCompatibilityValidation (L7-61)"]
  nConnectorCompatibilityValidation_run -->|"__init__"| t_nBrainCompatibilityScannerBrainCompatibilityScanner___init__["BrainCompatibilityScanner.__init__ @Connector/compatibility.py"]
  nConnectorCompatibilityValidation_run -->|"BrainCompatibilityScanner"| t_nBrainCompatibilityScannerBrainCompatibilityScanner["BrainCompatibilityScanner @Connector/compatibility.py"]
  nConnectorCompatibilityValidation_run -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
  nConnectorCompatibilityValidation_run -.->|"scan_and_optimize"| t_nBrainCompatibilityScannerBrainCompatibilityScanner_scan_and_["BrainCompatibilityScanner.scan_and_optimize @Connector/compatibility.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorCompatibilityValidation.run` L20 -> `BrainCompatibilityScanner.__init__` [CALL/LIVE_WIRED]
1. `ConnectorCompatibilityValidation.run` L20 -> `BrainCompatibilityScanner` [CALL/LIVE_WIRED]
1. `ConnectorCompatibilityValidation.run` L25 -> `SensorCapabilities` [CALL/LIVE_WIRED]
1. `ConnectorCompatibilityValidation.run` L33 -> `BrainCompatibilityScanner.scan_and_optimize` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 49)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/verification/connector_compatibility_validation.py:49 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 49).
- Dead callables in this file: `ConnectorCompatibilityValidation.name` L9, `ConnectorCompatibilityValidation.description` L13, `ConnectorCompatibilityValidation.verify` L52, `ConnectorCompatibilityValidation.score` L58.
- 1 conditional wire(s) fire only under feature/config guards: BrainCompatibilityScanner.scan_and_optimize.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_constitution_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_constitution_validation.py:1-68` (verified length 68 lines, 3346 bytes).
- Classes: `ConnectorConstitutionValidation` L6-68 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nConnectorConstitutionValidation["ConnectorConstitutionValidation (L6-68)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 1 handler(s) degrade silently (line 52)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 2 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/verification/connector_constitution_validation.py:52 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 52).
- Dead callables in this file: `ConnectorConstitutionValidation.name` L8, `ConnectorConstitutionValidation.description` L12, `ConnectorConstitutionValidation.verify` L58, `ConnectorConstitutionValidation.score` L64.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Connector/verification/connector_device_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_device_validation.py:1-74` (verified length 74 lines, 2876 bytes).
- Classes: `ConnectorDeviceValidation` L7-74 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL BodyManager.get_body` x2; `CALL BodyManager.__init__` x1; `CALL BodyManager` x1; `CALL BodyManager.register_body` x1; `CALL BodyManager.list_bodies` x1; `CALL BodyManager.update_body_status` x1; `CALL BodyManager.remove_body` x1.

Evidence lines: `Connector/verification/connector_device_validation.py:24 -> Connector/body_manager.py:BodyManager.__init__`, `Connector/verification/connector_device_validation.py:24 -> Connector/body_manager.py:BodyManager`, `Connector/verification/connector_device_validation.py:39 -> Connector/body_manager.py:BodyManager.register_body`, `Connector/verification/connector_device_validation.py:43 -> Runtime/managers/body_manager.py:BodyManager.list_bodies`, `Connector/verification/connector_device_validation.py:52 -> Connector/body_manager.py:BodyManager.update_body_status`, `Connector/verification/connector_device_validation.py:53 -> Runtime/managers/body_manager.py:BodyManager.get_body`, `Connector/verification/connector_device_validation.py:59 -> Connector/body_manager.py:BodyManager.remove_body`, `Connector/verification/connector_device_validation.py:60 -> Runtime/managers/body_manager.py:BodyManager.get_body`.

```mermaid
flowchart LR
  nConnectorDeviceValidation["ConnectorDeviceValidation (L7-74)"]
  nConnectorDeviceValidation_run -->|"__init__"| t_nBodyManagerBodyManager___init__["BodyManager.__init__ @Connector/body_manager.py"]
  nConnectorDeviceValidation_run -->|"BodyManager"| t_nBodyManagerBodyManager["BodyManager @Connector/body_manager.py"]
  nConnectorDeviceValidation_run -->|"register_body"| t_nBodyManagerBodyManager_register_body["BodyManager.register_body @Connector/body_manager.py"]
  nConnectorDeviceValidation_run -->|"list_bodies"| t_nBodyManagerBodyManager_list_bodies["BodyManager.list_bodies @Runtime/managers/body_manager.py"]
  nConnectorDeviceValidation_run -->|"update_body_status"| t_nBodyManagerBodyManager_update_body_status["BodyManager.update_body_status @Connector/body_manager.py"]
  nConnectorDeviceValidation_run -->|"get_body"| t_nBodyManagerBodyManager_get_body["BodyManager.get_body @Runtime/managers/body_manager.py"]
  nConnectorDeviceValidation_run -->|"remove_body"| t_nBodyManagerBodyManager_remove_body["BodyManager.remove_body @Connector/body_manager.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorDeviceValidation.run` L24 -> `BodyManager.__init__` [CALL/LIVE_WIRED]
1. `ConnectorDeviceValidation.run` L24 -> `BodyManager` [CALL/LIVE_WIRED]
1. `ConnectorDeviceValidation.run` L39 -> `BodyManager.register_body` [CALL/LIVE_WIRED]
1. `ConnectorDeviceValidation.run` L43 -> `BodyManager.list_bodies` [CALL/LIVE_WIRED]
1. `ConnectorDeviceValidation.run` L52 -> `BodyManager.update_body_status` [CALL/LIVE_WIRED]
1. `ConnectorDeviceValidation.run` L53 -> `BodyManager.get_body` [CALL/LIVE_WIRED]
1. `ConnectorDeviceValidation.run` L59 -> `BodyManager.remove_body` [CALL/LIVE_WIRED]
1. `ConnectorDeviceValidation.run` L60 -> `BodyManager.get_body` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 8 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConnectorDeviceValidation.name` L9, `ConnectorDeviceValidation.description` L13, `ConnectorDeviceValidation.verify` L66, `ConnectorDeviceValidation.score` L71.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_driver_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_driver_validation.py:1-63` (verified length 63 lines, 3095 bytes).
- Classes: `ConnectorDriverValidation` L7-63 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nConnectorDriverValidation["ConnectorDriverValidation (L7-63)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 1 handler(s) degrade silently (line 49)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 2 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/verification/connector_driver_validation.py:49 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 49).
- Dead callables in this file: `ConnectorDriverValidation.name` L9, `ConnectorDriverValidation.description` L13, `ConnectorDriverValidation.verify` L55, `ConnectorDriverValidation.score` L59.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Connector/verification/connector_event_bus_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_event_bus_validation.py:1-94` (verified length 94 lines, 3745 bytes).
- Classes: `ConnectorEventBusValidation` L7-94 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 19.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL ConnectorEventBus.subscribe` x4; `EVENT_BUS_PUBLISH EventBus.publish` x4; `CALL ConnectorEventBus.publish` x4; `CALL ConnectorEventBus.unsubscribe` x2; `CALL ConnectorEventBus.__init__` x1; `CALL ConnectorEventBus` x1; `CALL SensorReading` x1; `CALL SensorTimeSync` x1; `CALL SensorMetadata` x1.

Evidence lines: `Connector/verification/connector_event_bus_validation.py:22 -> Connector/connector_event_bus.py:ConnectorEventBus.__init__`, `Connector/verification/connector_event_bus_validation.py:22 -> Connector/connector_event_bus.py:ConnectorEventBus`, `Connector/verification/connector_event_bus_validation.py:25 -> models/cycle_models.py:SensorReading`, `Connector/verification/connector_event_bus_validation.py:26 -> models/cycle_models.py:SensorTimeSync`, `Connector/verification/connector_event_bus_validation.py:27 -> models/cycle_models.py:SensorMetadata`, `Connector/verification/connector_event_bus_validation.py:39 -> Connector/connector_event_bus.py:ConnectorEventBus.subscribe`, `Connector/verification/connector_event_bus_validation.py:40 -> Connector/connector_event_bus.py:EventBus.publish`, `Connector/verification/connector_event_bus_validation.py:40 -> Connector/connector_event_bus.py:ConnectorEventBus.publish`.

Event subscriptions: `vision_topic` L39, `*` L48, `vision_topic` L69, `vision_topic` L70.

Event publications: `vision_topic` L40, `vision_topic` L49, `vision_topic` L59, `vision_topic` L74.

```mermaid
flowchart LR
  nConnectorEventBusValidation["ConnectorEventBusValidation (L7-94)"]
  nConnectorEventBusValidation_run -->|"__init__"| t_nConnectorEventBusConnectorEventBus___init__["ConnectorEventBus.__init__ @Connector/connector_event_bus.py"]
  nConnectorEventBusValidation_run -->|"ConnectorEventBus"| t_nConnectorEventBusConnectorEventBus["ConnectorEventBus @Connector/connector_event_bus.py"]
  nConnectorEventBusValidation_run -->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  nConnectorEventBusValidation_run -->|"SensorTimeSync"| t_nSensorTimeSyncSensorTimeSync["SensorTimeSync @models/cycle_models.py"]
  nConnectorEventBusValidation_run -->|"SensorMetadata"| t_nSensorMetadataSensorMetadata["SensorMetadata @models/cycle_models.py"]
  nConnectorEventBusValidation_run -->|"subscribe"| t_nConnectorEventBusConnectorEventBus_subscribe["ConnectorEventBus.subscribe @Connector/connector_event_bus.py"]
  nConnectorEventBusValidation_run -->|"EVENT_BUS_PUBLISH"| t_nEventBusEventBus_publish[["EventBus.publish"]]
  nConnectorEventBusValidation_run -->|"publish"| t_nConnectorEventBusConnectorEventBus_publish["ConnectorEventBus.publish @Connector/connector_event_bus.py"]
  nConnectorEventBusValidation_run -->|"unsubscribe"| t_nConnectorEventBusConnectorEventBus_unsubscribe["ConnectorEventBus.unsubscribe @Connector/connector_event_bus.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorEventBusValidation.run` L22 -> `ConnectorEventBus.__init__` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L22 -> `ConnectorEventBus` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L25 -> `SensorReading` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L26 -> `SensorTimeSync` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L27 -> `SensorMetadata` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L39 -> `ConnectorEventBus.subscribe` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L40 -> `EventBus.publish` [EVENT_BUS_PUBLISH/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L40 -> `ConnectorEventBus.publish` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L48 -> `ConnectorEventBus.subscribe` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L49 -> `EventBus.publish` [EVENT_BUS_PUBLISH/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L49 -> `ConnectorEventBus.publish` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L57 -> `ConnectorEventBus.unsubscribe` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L58 -> `ConnectorEventBus.unsubscribe` [CALL/LIVE_WIRED]
1. `ConnectorEventBusValidation.run` L59 -> `EventBus.publish` [EVENT_BUS_PUBLISH/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 78)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 7 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 19 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/verification/connector_event_bus_validation.py:78 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 78).
- Dead callables in this file: `ConnectorEventBusValidation.name` L9, `ConnectorEventBusValidation.description` L13, `ConnectorEventBusValidation.verify` L81, `ConnectorEventBusValidation.score` L91.
- 1 conditional wire(s) fire only under feature/config guards: ConnectorEventBus.publish.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_freeze_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_freeze_validation.py:1-103` (verified length 103 lines, 5231 bytes).
- Classes: `ConnectorFreezeValidation` L7-103 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL ConnectorVersionManager.is_compatible` x2; `CALL ConnectorVersionManager.__init__` x1; `CALL ConnectorVersionManager` x1.

Evidence lines: `Connector/verification/connector_freeze_validation.py:79 -> Connector/version_manager.py:ConnectorVersionManager.__init__`, `Connector/verification/connector_freeze_validation.py:79 -> Connector/version_manager.py:ConnectorVersionManager`, `Connector/verification/connector_freeze_validation.py:80 -> Connector/version_manager.py:ConnectorVersionManager.is_compatible`, `Connector/verification/connector_freeze_validation.py:80 -> Connector/version_manager.py:ConnectorVersionManager.is_compatible`.

```mermaid
flowchart LR
  nConnectorFreezeValidation["ConnectorFreezeValidation (L7-103)"]
  nConnectorFreezeValidation_run -.->|"__init__"| t_nConnectorVersionManagerConnectorVersionManager___init__["ConnectorVersionManager.__init__ @Connector/version_manager.py"]
  nConnectorFreezeValidation_run -.->|"ConnectorVersionManager"| t_nConnectorVersionManagerConnectorVersionManager["ConnectorVersionManager @Connector/version_manager.py"]
  nConnectorFreezeValidation_run -.->|"is_compatible"| t_nConnectorVersionManagerConnectorVersionManager_is_compatible["ConnectorVersionManager.is_compatible @Connector/version_manager.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorFreezeValidation.run` L79 -> `ConnectorVersionManager.__init__` [CALL/CONDITIONAL]
1. `ConnectorFreezeValidation.run` L79 -> `ConnectorVersionManager` [CALL/CONDITIONAL]
1. `ConnectorFreezeValidation.run` L80 -> `ConnectorVersionManager.is_compatible` [CALL/CONDITIONAL]
1. `ConnectorFreezeValidation.run` L80 -> `ConnectorVersionManager.is_compatible` [CALL/CONDITIONAL]

Error path: 5 handler(s) degrade silently (lines 41, 54, 72, 85)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 7 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at Connector/verification/connector_freeze_validation.py:41, 54, 85, 72 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Connector/verification/connector_freeze_validation.py:72 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 41,54,85,72); SILENT_EXCEPT_PASS(x1 @ 72).
- Dead callables in this file: `ConnectorFreezeValidation.name` L9, `ConnectorFreezeValidation.description` L13, `ConnectorFreezeValidation.verify` L89, `ConnectorFreezeValidation.score` L99.
- 4 conditional wire(s) fire only under feature/config guards: ConnectorVersionManager.__init__, ConnectorVersionManager, ConnectorVersionManager.is_compatible, ConnectorVersionManager.is_compatible.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_multi_body_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_multi_body_validation.py:1-79` (verified length 79 lines, 2689 bytes).
- Classes: `ConnectorMultiBodyValidation` L9-79 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 0, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL BodyManager.__init__` x1; `CALL BodyManager` x1; `CALL BodyManager.register_body` x1; `CALL BodyManager.update_body_status` x1; `CALL BodyManager.get_body` x1; `CALL BodyManager.remove_body` x1.

Evidence lines: `Connector/verification/connector_multi_body_validation.py:21 -> Connector/body_manager.py:BodyManager.__init__`, `Connector/verification/connector_multi_body_validation.py:21 -> Connector/body_manager.py:BodyManager`, `Connector/verification/connector_multi_body_validation.py:38 -> Connector/body_manager.py:BodyManager.register_body`, `Connector/verification/connector_multi_body_validation.py:42 -> Connector/body_manager.py:BodyManager.update_body_status`, `Connector/verification/connector_multi_body_validation.py:46 -> Runtime/managers/body_manager.py:BodyManager.get_body`, `Connector/verification/connector_multi_body_validation.py:51 -> Connector/body_manager.py:BodyManager.remove_body`.

```mermaid
flowchart LR
  nConnectorMultiBodyValidation["ConnectorMultiBodyValidation (L9-79)"]
  nConnectorMultiBodyValidation_run -->|"__init__"| t_nBodyManagerBodyManager___init__["BodyManager.__init__ @Connector/body_manager.py"]
  nConnectorMultiBodyValidation_run -->|"BodyManager"| t_nBodyManagerBodyManager["BodyManager @Connector/body_manager.py"]
  nConnectorMultiBodyValidation_worker_body -.->|"register_body"| t_nBodyManagerBodyManager_register_body["BodyManager.register_body @Connector/body_manager.py"]
  nConnectorMultiBodyValidation_worker_body -.->|"update_body_status"| t_nBodyManagerBodyManager_update_body_status["BodyManager.update_body_status @Connector/body_manager.py"]
  nConnectorMultiBodyValidation_worker_body -.->|"get_body"| t_nBodyManagerBodyManager_get_body["BodyManager.get_body @Runtime/managers/body_manager.py"]
  nConnectorMultiBodyValidation_worker_body -.->|"remove_body"| t_nBodyManagerBodyManager_remove_body["BodyManager.remove_body @Connector/body_manager.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorMultiBodyValidation.run` L21 -> `BodyManager.__init__` [CALL/LIVE_WIRED]
1. `ConnectorMultiBodyValidation.run` L21 -> `BodyManager` [CALL/LIVE_WIRED]
1. `ConnectorMultiBodyValidation.worker_body` L38 -> `BodyManager.register_body` [CALL/CONDITIONAL]
1. `ConnectorMultiBodyValidation.worker_body` L42 -> `BodyManager.update_body_status` [CALL/CONDITIONAL]
1. `ConnectorMultiBodyValidation.worker_body` L46 -> `BodyManager.get_body` [CALL/CONDITIONAL]
1. `ConnectorMultiBodyValidation.worker_body` L51 -> `BodyManager.remove_body` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (line 52)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 3 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 6 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **SLEEP x2** at Connector/verification/connector_multi_body_validation.py:39, 43 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **BROAD_EXCEPT x2** at Connector/verification/connector_multi_body_validation.py:52, 52 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SLEEP(x2 @ 39,43); BROAD_EXCEPT(x2 @ 52,52).
- Dead callables in this file: `ConnectorMultiBodyValidation.name` L11, `ConnectorMultiBodyValidation.description` L15, `ConnectorMultiBodyValidation.verify` L72, `ConnectorMultiBodyValidation.score` L76.
- 4 conditional wire(s) fire only under feature/config guards: BodyManager.register_body, BodyManager.update_body_status, BodyManager.get_body, BodyManager.remove_body.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_organ_memory_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_organ_memory_validation.py:1-82` (verified length 82 lines, 3477 bytes).
- Classes: `ConnectorOrganMemoryValidation` L8-82 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL OrganMemoryManager.__init__` x1; `CALL OrganMemoryManager` x1; `CALL OrganMemoryManager.save_profile` x1; `CALL OrganMemoryManager.load_profile` x1.

Evidence lines: `Connector/verification/connector_organ_memory_validation.py:22 -> Connector/organ_memory.py:OrganMemoryManager.__init__`, `Connector/verification/connector_organ_memory_validation.py:22 -> Connector/organ_memory.py:OrganMemoryManager`, `Connector/verification/connector_organ_memory_validation.py:40 -> Connector/organ_memory.py:OrganMemoryManager.save_profile`, `Connector/verification/connector_organ_memory_validation.py:43 -> Connector/organ_memory.py:OrganMemoryManager.load_profile`.

```mermaid
flowchart LR
  nConnectorOrganMemoryValidation["ConnectorOrganMemoryValidation (L8-82)"]
  nConnectorOrganMemoryValidation_run -->|"__init__"| t_nOrganMemoryManagerOrganMemoryManager___init__["OrganMemoryManager.__init__ @Connector/organ_memory.py"]
  nConnectorOrganMemoryValidation_run -->|"OrganMemoryManager"| t_nOrganMemoryManagerOrganMemoryManager["OrganMemoryManager @Connector/organ_memory.py"]
  nConnectorOrganMemoryValidation_run -.->|"save_profile"| t_nOrganMemoryManagerOrganMemoryManager_save_profile["OrganMemoryManager.save_profile @Connector/organ_memory.py"]
  nConnectorOrganMemoryValidation_run -.->|"load_profile"| t_nOrganMemoryManagerOrganMemoryManager_load_profile["OrganMemoryManager.load_profile @Connector/organ_memory.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorOrganMemoryValidation.run` L22 -> `OrganMemoryManager.__init__` [CALL/LIVE_WIRED]
1. `ConnectorOrganMemoryValidation.run` L22 -> `OrganMemoryManager` [CALL/LIVE_WIRED]
1. `ConnectorOrganMemoryValidation.run` L40 -> `OrganMemoryManager.save_profile` [CALL/CONDITIONAL]
1. `ConnectorOrganMemoryValidation.run` L43 -> `OrganMemoryManager.load_profile` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 64, 70)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 3 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Connector/verification/connector_organ_memory_validation.py:64, 70 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Connector/verification/connector_organ_memory_validation.py:70 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 64,70); SILENT_EXCEPT_PASS(x1 @ 70).
- Dead callables in this file: `ConnectorOrganMemoryValidation.name` L10, `ConnectorOrganMemoryValidation.description` L14, `ConnectorOrganMemoryValidation.verify` L73, `ConnectorOrganMemoryValidation.score` L79.
- 2 conditional wire(s) fire only under feature/config guards: OrganMemoryManager.save_profile, OrganMemoryManager.load_profile.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_performance_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_performance_validation.py:1-99` (verified length 99 lines, 4262 bytes).
- Classes: `ConnectorPerformanceValidation` L16-99 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 16.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL TelemetryManager.record_metrics` x2; `CALL HealthManager.__init__` x1; `CALL HealthManager` x1; `CALL TelemetryManager.__init__` x1; `CALL TelemetryManager` x1; `CALL HealthReport.__init__` x1; `CALL HealthReport` x1; `CALL PerformanceReport.__init__` x1; `CALL PerformanceReport` x1; `CALL LatencyReport.__init__` x1; `CALL LatencyReport` x1; `CALL HealthReport.generate` x1.

Evidence lines: `Connector/verification/connector_performance_validation.py:30 -> Connector/health_manager.py:HealthManager.__init__`, `Connector/verification/connector_performance_validation.py:30 -> Connector/health_manager.py:HealthManager`, `Connector/verification/connector_performance_validation.py:31 -> Connector/telemetry_manager.py:TelemetryManager.__init__`, `Connector/verification/connector_performance_validation.py:31 -> Connector/telemetry_manager.py:TelemetryManager`, `Connector/verification/connector_performance_validation.py:35 -> Connector/diagnostics/health_report.py:HealthReport.__init__`, `Connector/verification/connector_performance_validation.py:35 -> Connector/diagnostics/health_report.py:HealthReport`, `Connector/verification/connector_performance_validation.py:36 -> Connector/diagnostics/performance_report.py:PerformanceReport.__init__`, `Connector/verification/connector_performance_validation.py:36 -> Connector/diagnostics/performance_report.py:PerformanceReport`.

```mermaid
flowchart LR
  nConnectorPerformanceValidation["ConnectorPerformanceValidation (L16-99)"]
  nConnectorPerformanceValidation_run -->|"__init__"| t_nHealthManagerHealthManager___init__["HealthManager.__init__ @Connector/health_manager.py"]
  nConnectorPerformanceValidation_run -->|"HealthManager"| t_nHealthManagerHealthManager["HealthManager @Connector/health_manager.py"]
  nConnectorPerformanceValidation_run -->|"__init__"| t_nTelemetryManagerTelemetryManager___init__["TelemetryManager.__init__ @Connector/telemetry_manager.py"]
  nConnectorPerformanceValidation_run -->|"TelemetryManager"| t_nTelemetryManagerTelemetryManager["TelemetryManager @Connector/telemetry_manager.py"]
  nConnectorPerformanceValidation_run -.->|"__init__"| t_nHealthReportHealthReport___init__["HealthReport.__init__ @Connector/diagnostics/health_report.py"]
  nConnectorPerformanceValidation_run -.->|"HealthReport"| t_nHealthReportHealthReport["HealthReport @Connector/diagnostics/health_report.py"]
  nConnectorPerformanceValidation_run -.->|"__init__"| t_nPerformanceReportPerformanceReport___init__["PerformanceReport.__init__ @Connector/diagnostics/performance_report.py"]
  nConnectorPerformanceValidation_run -.->|"PerformanceReport"| t_nPerformanceReportPerformanceReport["PerformanceReport @Connector/diagnostics/performance_report.py"]
  nConnectorPerformanceValidation_run -.->|"__init__"| t_nLatencyReportLatencyReport___init__["LatencyReport.__init__ @Connector/diagnostics/latency_report.py"]
  nConnectorPerformanceValidation_run -.->|"LatencyReport"| t_nLatencyReportLatencyReport["LatencyReport @Connector/diagnostics/latency_report.py"]
  nConnectorPerformanceValidation_run -.->|"generate"| t_nHealthReportHealthReport_generate["HealthReport.generate @Connector/diagnostics/health_report.py"]
  nConnectorPerformanceValidation_run -.->|"generate"| t_nPerformanceReportPerformanceReport_generate["PerformanceReport.generate @Connector/diagnostics/performance_report.py"]
  nConnectorPerformanceValidation_run -.->|"generate"| t_nLatencyReportLatencyReport_generate["LatencyReport.generate @Connector/diagnostics/latency_report.py"]
  nConnectorPerformanceValidation_run -.->|"record_metrics"| t_nTelemetryManagerTelemetryManager_record_metrics["TelemetryManager.record_metrics @Connector/telemetry_manager.py"]
  nConnectorPerformanceValidation_run -.->|"get_all_metrics"| t_nTelemetryManagerTelemetryManager_get_all_metrics["TelemetryManager.get_all_metrics @Connector/telemetry_manager.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorPerformanceValidation.run` L30 -> `HealthManager.__init__` [CALL/LIVE_WIRED]
1. `ConnectorPerformanceValidation.run` L30 -> `HealthManager` [CALL/LIVE_WIRED]
1. `ConnectorPerformanceValidation.run` L31 -> `TelemetryManager.__init__` [CALL/LIVE_WIRED]
1. `ConnectorPerformanceValidation.run` L31 -> `TelemetryManager` [CALL/LIVE_WIRED]
1. `ConnectorPerformanceValidation.run` L35 -> `HealthReport.__init__` [CALL/CONDITIONAL]
1. `ConnectorPerformanceValidation.run` L35 -> `HealthReport` [CALL/CONDITIONAL]
1. `ConnectorPerformanceValidation.run` L36 -> `PerformanceReport.__init__` [CALL/CONDITIONAL]
1. `ConnectorPerformanceValidation.run` L36 -> `PerformanceReport` [CALL/CONDITIONAL]
1. `ConnectorPerformanceValidation.run` L37 -> `LatencyReport.__init__` [CALL/CONDITIONAL]
1. `ConnectorPerformanceValidation.run` L37 -> `LatencyReport` [CALL/CONDITIONAL]
1. `ConnectorPerformanceValidation.run` L39 -> `HealthReport.generate` [CALL/CONDITIONAL]
1. `ConnectorPerformanceValidation.run` L40 -> `PerformanceReport.generate` [CALL/CONDITIONAL]
1. `ConnectorPerformanceValidation.run` L41 -> `LatencyReport.generate` [CALL/CONDITIONAL]
1. `ConnectorPerformanceValidation.run` L74 -> `TelemetryManager.record_metrics` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 48, 68, 86)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 7 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 16 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Connector/verification/connector_performance_validation.py:48, 68, 86 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 48,68,86).
- Dead callables in this file: `ConnectorPerformanceValidation.name` L18, `ConnectorPerformanceValidation.description` L22, `ConnectorPerformanceValidation.verify` L89, `ConnectorPerformanceValidation.score` L95.
- 12 conditional wire(s) fire only under feature/config guards: HealthReport.__init__, HealthReport, PerformanceReport.__init__, PerformanceReport, LatencyReport.__init__.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_recovery_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_recovery_validation.py:1-71` (verified length 71 lines, 2778 bytes).
- Classes: `ConnectorRecoveryValidation` L8-71 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 0, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL ConnectorWatchdog.__init__` x1; `CALL ConnectorWatchdog` x1; `CALL ConnectorWatchdog.register_adapter` x1; `CALL ConnectorWatchdog.start` x1; `CALL ConnectorWatchdog.ping` x1; `CALL ConnectorWatchdog.stop` x1.

Evidence lines: `Connector/verification/connector_recovery_validation.py:33 -> Connector/watchdog.py:ConnectorWatchdog.__init__`, `Connector/verification/connector_recovery_validation.py:33 -> Connector/watchdog.py:ConnectorWatchdog`, `Connector/verification/connector_recovery_validation.py:34 -> Connector/watchdog.py:ConnectorWatchdog.register_adapter`, `Connector/verification/connector_recovery_validation.py:36 -> Connector/watchdog.py:ConnectorWatchdog.start`, `Connector/verification/connector_recovery_validation.py:39 -> Connector/watchdog.py:ConnectorWatchdog.ping`, `Connector/verification/connector_recovery_validation.py:46 -> Connector/watchdog.py:ConnectorWatchdog.stop`.

```mermaid
flowchart LR
  nConnectorRecoveryValidation["ConnectorRecoveryValidation (L8-71)"]
  nConnectorRecoveryValidation_run -->|"__init__"| t_nConnectorWatchdogConnectorWatchdog___init__["ConnectorWatchdog.__init__ @Connector/watchdog.py"]
  nConnectorRecoveryValidation_run -->|"ConnectorWatchdog"| t_nConnectorWatchdogConnectorWatchdog["ConnectorWatchdog @Connector/watchdog.py"]
  nConnectorRecoveryValidation_run -->|"register_adapter"| t_nConnectorWatchdogConnectorWatchdog_register_adapter["ConnectorWatchdog.register_adapter @Connector/watchdog.py"]
  nConnectorRecoveryValidation_run -->|"start"| t_nConnectorWatchdogConnectorWatchdog_start["ConnectorWatchdog.start @Connector/watchdog.py"]
  nConnectorRecoveryValidation_run -->|"ping"| t_nConnectorWatchdogConnectorWatchdog_ping["ConnectorWatchdog.ping @Connector/watchdog.py"]
  nConnectorRecoveryValidation_run -->|"stop"| t_nConnectorWatchdogConnectorWatchdog_stop["ConnectorWatchdog.stop @Connector/watchdog.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorRecoveryValidation.run` L33 -> `ConnectorWatchdog.__init__` [CALL/LIVE_WIRED]
1. `ConnectorRecoveryValidation.run` L33 -> `ConnectorWatchdog` [CALL/LIVE_WIRED]
1. `ConnectorRecoveryValidation.run` L34 -> `ConnectorWatchdog.register_adapter` [CALL/LIVE_WIRED]
1. `ConnectorRecoveryValidation.run` L36 -> `ConnectorWatchdog.start` [CALL/LIVE_WIRED]
1. `ConnectorRecoveryValidation.run` L39 -> `ConnectorWatchdog.ping` [CALL/LIVE_WIRED]
1. `ConnectorRecoveryValidation.run` L46 -> `ConnectorWatchdog.stop` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **SLEEP x2** at Connector/verification/connector_recovery_validation.py:40, 43 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SLEEP(x2 @ 40,43).
- Dead callables in this file: `ConnectorRecoveryValidation.name` L10, `ConnectorRecoveryValidation.description` L14, `ConnectorRecoveryValidation.verify` L60, `ConnectorRecoveryValidation.score` L68.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_release_certification.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_release_certification.py:1-43` (verified length 43 lines, 2615 bytes).
- Module functions: `main()` L39.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL MasterConnectorRunner.run_all` x1.

Evidence lines: `Connector/verification/connector_release_certification.py:40 -> Connector/verification/core/runner.py:MasterConnectorRunner.run_all`.

```mermaid
flowchart LR
  nmain(["main() L39"])
  nmain -->|"run_all"| t_nMasterConnectorRunnerMasterConnectorRunner_run_all["MasterConnectorRunner.run_all @Connector/verification/core/runner.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `main` L40 -> `MasterConnectorRunner.run_all` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 24 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/verification/connector_security_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_security_validation.py:1-64` (verified length 64 lines, 2565 bytes).
- Classes: `ConnectorSecurityValidation` L7-64 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL DefaultSecurityProvider.__init__` x1; `CALL DefaultSecurityProvider` x1; `CALL DefaultSecurityProvider.authenticate_body` x1; `CALL DefaultSecurityProvider.authorize_organ` x1; `CALL DefaultSecurityProvider.encrypt_payload` x1; `CALL DefaultSecurityProvider.decrypt_payload` x1.

Evidence lines: `Connector/verification/connector_security_validation.py:21 -> Connector/security.py:DefaultSecurityProvider.__init__`, `Connector/verification/connector_security_validation.py:21 -> Connector/security.py:DefaultSecurityProvider`, `Connector/verification/connector_security_validation.py:27 -> Connector/security.py:DefaultSecurityProvider.authenticate_body`, `Connector/verification/connector_security_validation.py:35 -> Connector/security.py:DefaultSecurityProvider.authorize_organ`, `Connector/verification/connector_security_validation.py:44 -> Connector/security.py:DefaultSecurityProvider.encrypt_payload`, `Connector/verification/connector_security_validation.py:45 -> Connector/security.py:DefaultSecurityProvider.decrypt_payload`.

```mermaid
flowchart LR
  nConnectorSecurityValidation["ConnectorSecurityValidation (L7-64)"]
  nConnectorSecurityValidation_run -->|"__init__"| t_nDefaultSecurityProviderDefaultSecurityProvider___init__["DefaultSecurityProvider.__init__ @Connector/security.py"]
  nConnectorSecurityValidation_run -->|"DefaultSecurityProvider"| t_nDefaultSecurityProviderDefaultSecurityProvider["DefaultSecurityProvider @Connector/security.py"]
  nConnectorSecurityValidation_run -->|"authenticate_body"| t_nDefaultSecurityProviderDefaultSecurityProvider_authenticate_["DefaultSecurityProvider.authenticate_body @Connector/security.py"]
  nConnectorSecurityValidation_run -->|"authorize_organ"| t_nDefaultSecurityProviderDefaultSecurityProvider_authorize_org["DefaultSecurityProvider.authorize_organ @Connector/security.py"]
  nConnectorSecurityValidation_run -->|"encrypt_payload"| t_nDefaultSecurityProviderDefaultSecurityProvider_encrypt_paylo["DefaultSecurityProvider.encrypt_payload @Connector/security.py"]
  nConnectorSecurityValidation_run -->|"decrypt_payload"| t_nDefaultSecurityProviderDefaultSecurityProvider_decrypt_paylo["DefaultSecurityProvider.decrypt_payload @Connector/security.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorSecurityValidation.run` L21 -> `DefaultSecurityProvider.__init__` [CALL/LIVE_WIRED]
1. `ConnectorSecurityValidation.run` L21 -> `DefaultSecurityProvider` [CALL/LIVE_WIRED]
1. `ConnectorSecurityValidation.run` L27 -> `DefaultSecurityProvider.authenticate_body` [CALL/LIVE_WIRED]
1. `ConnectorSecurityValidation.run` L35 -> `DefaultSecurityProvider.authorize_organ` [CALL/LIVE_WIRED]
1. `ConnectorSecurityValidation.run` L44 -> `DefaultSecurityProvider.encrypt_payload` [CALL/LIVE_WIRED]
1. `ConnectorSecurityValidation.run` L45 -> `DefaultSecurityProvider.decrypt_payload` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConnectorSecurityValidation.name` L9, `ConnectorSecurityValidation.description` L13, `ConnectorSecurityValidation.verify` L53, `ConnectorSecurityValidation.score` L61.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_sensor_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_sensor_validation.py:1-120` (verified length 120 lines, 4830 bytes).
- Classes: `MockSensor` L10-51 (bases: BaseSensorAdapter, 4 methods); `ConnectorSensorValidation` L55-120 (bases: BaseConnectorVerification, 5 methods).
- Owned state: instance attributes `MockSensor.lifecycle_state` L26
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_sensor_validation.py` x1 (e.g. `MockSensor.__init__`).

Outgoing callees/channels: `CALL SensorCapabilities` x1; `CALL SensorMetadata` x1; `CALL SensorTimeSync` x1; `CALL SensorReading` x1; `CALL MockSensor.__init__` x1.

Evidence lines: `Connector/verification/connector_sensor_validation.py:12 -> models/cycle_models.py:SensorCapabilities`, `Connector/verification/connector_sensor_validation.py:29 -> models/cycle_models.py:SensorMetadata`, `Connector/verification/connector_sensor_validation.py:39 -> models/cycle_models.py:SensorTimeSync`, `Connector/verification/connector_sensor_validation.py:44 -> models/cycle_models.py:SensorReading`, `Connector/verification/connector_sensor_validation.py:70 -> Connector/verification/connector_sensor_validation.py:MockSensor.__init__`.

```mermaid
flowchart LR
  nMockSensor["MockSensor (L10-51)"]
  nConnectorSensorValidation["ConnectorSensorValidation (L55-120)"]
  nMockSensor___init__ -->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
  nMockSensor_capture -->|"SensorMetadata"| t_nSensorMetadataSensorMetadata["SensorMetadata @models/cycle_models.py"]
  nMockSensor_capture -->|"SensorTimeSync"| t_nSensorTimeSyncSensorTimeSync["SensorTimeSync @models/cycle_models.py"]
  nMockSensor_capture -->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  nConnectorSensorValidation_run -.->|"__init__"| t_nMockSensorMockSensor___init__["MockSensor.__init__ @Connector/verification/connector_sensor_validation.py"]
  i_nConnectorSensorValidation_runConnector_verification_connecto["ConnectorSensorValidation.run"] --> nConnector_verification_connector_sensor_validation_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MockSensor.__init__` L12 -> `SensorCapabilities` [CALL/LIVE_WIRED]
1. `MockSensor.capture` L29 -> `SensorMetadata` [CALL/LIVE_WIRED]
1. `MockSensor.capture` L39 -> `SensorTimeSync` [CALL/LIVE_WIRED]
1. `MockSensor.capture` L44 -> `SensorReading` [CALL/LIVE_WIRED]
1. `ConnectorSensorValidation.run` L70 -> `MockSensor.__init__` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 106)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 9 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 5 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/verification/connector_sensor_validation.py:106 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 106).
- Dead callables in this file: `MockSensor.initialize` L25, `MockSensor.capture` L28, `ConnectorSensorValidation.name` L57, `ConnectorSensorValidation.description` L61, `ConnectorSensorValidation.verify` L109, `ConnectorSensorValidation.score` L117.
- 1 conditional wire(s) fire only under feature/config guards: MockSensor.__init__.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 6 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_stress_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_stress_validation.py:1-78` (verified length 78 lines, 3013 bytes).
- Classes: `ConnectorStressValidation` L9-78 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL ConnectorEventBus.__init__` x1; `CALL ConnectorEventBus` x1; `CALL SensorReading` x1; `CALL SensorTimeSync` x1; `CALL SensorMetadata` x1; `CALL ConnectorEventBus.subscribe` x1; `EVENT_BUS_PUBLISH EventBus.publish` x1; `CALL ConnectorEventBus.publish` x1.

Evidence lines: `Connector/verification/connector_stress_validation.py:33 -> Connector/connector_event_bus.py:ConnectorEventBus.__init__`, `Connector/verification/connector_stress_validation.py:33 -> Connector/connector_event_bus.py:ConnectorEventBus`, `Connector/verification/connector_stress_validation.py:34 -> models/cycle_models.py:SensorReading`, `Connector/verification/connector_stress_validation.py:35 -> models/cycle_models.py:SensorTimeSync`, `Connector/verification/connector_stress_validation.py:36 -> models/cycle_models.py:SensorMetadata`, `Connector/verification/connector_stress_validation.py:47 -> Connector/connector_event_bus.py:ConnectorEventBus.subscribe`, `Connector/verification/connector_stress_validation.py:52 -> Connector/connector_event_bus.py:EventBus.publish`, `Connector/verification/connector_stress_validation.py:52 -> Connector/connector_event_bus.py:ConnectorEventBus.publish`.

Event subscriptions: `stress_topic` L47.

Event publications: `stress_topic` L52.

```mermaid
flowchart LR
  nConnectorStressValidation["ConnectorStressValidation (L9-78)"]
  nConnectorStressValidation_run -->|"__init__"| t_nConnectorEventBusConnectorEventBus___init__["ConnectorEventBus.__init__ @Connector/connector_event_bus.py"]
  nConnectorStressValidation_run -->|"ConnectorEventBus"| t_nConnectorEventBusConnectorEventBus["ConnectorEventBus @Connector/connector_event_bus.py"]
  nConnectorStressValidation_run -->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  nConnectorStressValidation_run -->|"SensorTimeSync"| t_nSensorTimeSyncSensorTimeSync["SensorTimeSync @models/cycle_models.py"]
  nConnectorStressValidation_run -->|"SensorMetadata"| t_nSensorMetadataSensorMetadata["SensorMetadata @models/cycle_models.py"]
  nConnectorStressValidation_run -->|"subscribe"| t_nConnectorEventBusConnectorEventBus_subscribe["ConnectorEventBus.subscribe @Connector/connector_event_bus.py"]
  nConnectorStressValidation_publisher -->|"EVENT_BUS_PUBLISH"| t_nEventBusEventBus_publish[["EventBus.publish"]]
  nConnectorStressValidation_publisher -->|"publish"| t_nConnectorEventBusConnectorEventBus_publish["ConnectorEventBus.publish @Connector/connector_event_bus.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorStressValidation.run` L33 -> `ConnectorEventBus.__init__` [CALL/LIVE_WIRED]
1. `ConnectorStressValidation.run` L33 -> `ConnectorEventBus` [CALL/LIVE_WIRED]
1. `ConnectorStressValidation.run` L34 -> `SensorReading` [CALL/LIVE_WIRED]
1. `ConnectorStressValidation.run` L35 -> `SensorTimeSync` [CALL/LIVE_WIRED]
1. `ConnectorStressValidation.run` L36 -> `SensorMetadata` [CALL/LIVE_WIRED]
1. `ConnectorStressValidation.run` L47 -> `ConnectorEventBus.subscribe` [CALL/LIVE_WIRED]
1. `ConnectorStressValidation.publisher` L52 -> `EventBus.publish` [EVENT_BUS_PUBLISH/LIVE_WIRED]
1. `ConnectorStressValidation.publisher` L52 -> `ConnectorEventBus.publish` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 29)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 7 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 8 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/verification/connector_stress_validation.py:29 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 29).
- Dead callables in this file: `ConnectorStressValidation.name` L11, `ConnectorStressValidation.description` L15, `ConnectorStressValidation.verify` L69, `ConnectorStressValidation.score` L75.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_thread_safety_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_thread_safety_validation.py:1-141` (verified length 141 lines, 5664 bytes).
- Classes: `ConnectorThreadSafetyValidation` L12-141 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 0, out-edges: 20.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL ConnectorEventBus.__init__` x1; `CALL ConnectorEventBus` x1; `CALL SensorReading` x1; `CALL SensorTimeSync` x1; `CALL SensorMetadata` x1; `CALL ConnectorEventBus.subscribe` x1; `CALL ConnectorEventBus.unsubscribe` x1; `EVENT_BUS_PUBLISH EventBus.publish` x1; `CALL ConnectorEventBus.publish` x1; `CALL BodyManager.__init__` x1; `CALL BodyManager` x1; `CALL BodyManager.register_body` x1.

Evidence lines: `Connector/verification/connector_thread_safety_validation.py:39 -> Connector/connector_event_bus.py:ConnectorEventBus.__init__`, `Connector/verification/connector_thread_safety_validation.py:39 -> Connector/connector_event_bus.py:ConnectorEventBus`, `Connector/verification/connector_thread_safety_validation.py:40 -> models/cycle_models.py:SensorReading`, `Connector/verification/connector_thread_safety_validation.py:41 -> models/cycle_models.py:SensorTimeSync`, `Connector/verification/connector_thread_safety_validation.py:42 -> models/cycle_models.py:SensorMetadata`, `Connector/verification/connector_thread_safety_validation.py:49 -> Connector/connector_event_bus.py:ConnectorEventBus.subscribe`, `Connector/verification/connector_thread_safety_validation.py:51 -> Connector/connector_event_bus.py:ConnectorEventBus.unsubscribe`, `Connector/verification/connector_thread_safety_validation.py:55 -> Connector/connector_event_bus.py:EventBus.publish`.

Event subscriptions: `topic_A` L49.

Event publications: `topic_A` L55.

```mermaid
flowchart LR
  nConnectorThreadSafetyValidation["ConnectorThreadSafetyValidation (L12-141)"]
  nConnectorThreadSafetyValidation_run -.->|"__init__"| t_nConnectorEventBusConnectorEventBus___init__["ConnectorEventBus.__init__ @Connector/connector_event_bus.py"]
  nConnectorThreadSafetyValidation_run -.->|"ConnectorEventBus"| t_nConnectorEventBusConnectorEventBus["ConnectorEventBus @Connector/connector_event_bus.py"]
  nConnectorThreadSafetyValidation_run -.->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  nConnectorThreadSafetyValidation_run -.->|"SensorTimeSync"| t_nSensorTimeSyncSensorTimeSync["SensorTimeSync @models/cycle_models.py"]
  nConnectorThreadSafetyValidation_run -.->|"SensorMetadata"| t_nSensorMetadataSensorMetadata["SensorMetadata @models/cycle_models.py"]
  nConnectorThreadSafetyValidation_subscriber_thread -.->|"subscribe"| t_nConnectorEventBusConnectorEventBus_subscribe["ConnectorEventBus.subscribe @Connector/connector_event_bus.py"]
  nConnectorThreadSafetyValidation_subscriber_thread -.->|"unsubscribe"| t_nConnectorEventBusConnectorEventBus_unsubscribe["ConnectorEventBus.unsubscribe @Connector/connector_event_bus.py"]
  nConnectorThreadSafetyValidation_publisher_thread -->|"EVENT_BUS_PUBLISH"| t_nEventBusEventBus_publish[["EventBus.publish"]]
  nConnectorThreadSafetyValidation_publisher_thread -.->|"publish"| t_nConnectorEventBusConnectorEventBus_publish["ConnectorEventBus.publish @Connector/connector_event_bus.py"]
  nConnectorThreadSafetyValidation_run -.->|"__init__"| t_nBodyManagerBodyManager___init__["BodyManager.__init__ @Connector/body_manager.py"]
  nConnectorThreadSafetyValidation_run -.->|"BodyManager"| t_nBodyManagerBodyManager["BodyManager @Connector/body_manager.py"]
  nConnectorThreadSafetyValidation_body_writer_thread -.->|"register_body"| t_nBodyManagerBodyManager_register_body["BodyManager.register_body @Connector/body_manager.py"]
  nConnectorThreadSafetyValidation_body_writer_thread -.->|"update_body_status"| t_nBodyManagerBodyManager_update_body_status["BodyManager.update_body_status @Connector/body_manager.py"]
  nConnectorThreadSafetyValidation_body_writer_thread -.->|"list_bodies"| t_nBodyManagerBodyManager_list_bodies["BodyManager.list_bodies @Runtime/managers/body_manager.py"]
  nConnectorThreadSafetyValidation_body_remover_thread -.->|"remove_body"| t_nBodyManagerBodyManager_remove_body["BodyManager.remove_body @Connector/body_manager.py"]
  nConnectorThreadSafetyValidation_run -.->|"__init__"| t_nTimeSyncManagerTimeSyncManager___init__["TimeSyncManager.__init__ @Connector/time_sync_manager.py"]
  nConnectorThreadSafetyValidation_run -.->|"TimeSyncManager"| t_nTimeSyncManagerTimeSyncManager["TimeSyncManager @Connector/time_sync_manager.py"]
  nConnectorThreadSafetyValidation_time_sync_thread -.->|"update_offset"| t_nTimeSyncManagerTimeSyncManager_update_offset["TimeSyncManager.update_offset @Connector/time_sync_manager.py"]
  nConnectorThreadSafetyValidation_time_sync_thread -.->|"get_offset"| t_nTimeSyncManagerTimeSyncManager_get_offset["TimeSyncManager.get_offset @Connector/time_sync_manager.py"]
  nConnectorThreadSafetyValidation_time_sync_thread -.->|"align_timestamp"| t_nTimeSyncManagerTimeSyncManager_align_timestamp["TimeSyncManager.align_timestamp @Connector/time_sync_manager.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorThreadSafetyValidation.run` L39 -> `ConnectorEventBus.__init__` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.run` L39 -> `ConnectorEventBus` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.run` L40 -> `SensorReading` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.run` L41 -> `SensorTimeSync` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.run` L42 -> `SensorMetadata` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.subscriber_thread` L49 -> `ConnectorEventBus.subscribe` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.subscriber_thread` L51 -> `ConnectorEventBus.unsubscribe` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.publisher_thread` L55 -> `EventBus.publish` [EVENT_BUS_PUBLISH/LIVE_WIRED]
1. `ConnectorThreadSafetyValidation.publisher_thread` L55 -> `ConnectorEventBus.publish` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.run` L77 -> `BodyManager.__init__` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.run` L77 -> `BodyManager` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.body_writer_thread` L82 -> `BodyManager.register_body` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.body_writer_thread` L83 -> `BodyManager.update_body_status` [CALL/CONDITIONAL]
1. `ConnectorThreadSafetyValidation.body_writer_thread` L84 -> `BodyManager.list_bodies` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 71, 103, 125)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 9 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 20 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **SLEEP x3** at Connector/verification/connector_thread_safety_validation.py:50, 56, 89 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **BROAD_EXCEPT x3** at Connector/verification/connector_thread_safety_validation.py:71, 103, 125 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SLEEP(x3 @ 50,56,89); BROAD_EXCEPT(x3 @ 71,103,125).
- Dead callables in this file: `ConnectorThreadSafetyValidation.name` L14, `ConnectorThreadSafetyValidation.description` L18, `ConnectorThreadSafetyValidation.verify` L129, `ConnectorThreadSafetyValidation.score` L137.
- 19 conditional wire(s) fire only under feature/config guards: ConnectorEventBus.__init__, ConnectorEventBus, SensorReading, SensorTimeSync, SensorMetadata.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_time_sync_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_time_sync_validation.py:1-71` (verified length 71 lines, 3274 bytes).
- Classes: `ConnectorTimeSyncValidation` L7-71 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL TimeSyncManager.update_offset` x2; `CALL TimeSyncManager.get_offset` x2; `CALL TimeSyncManager.__init__` x1; `CALL TimeSyncManager` x1; `CALL TimeSyncManager.align_timestamp` x1.

Evidence lines: `Connector/verification/connector_time_sync_validation.py:21 -> Connector/time_sync_manager.py:TimeSyncManager.__init__`, `Connector/verification/connector_time_sync_validation.py:21 -> Connector/time_sync_manager.py:TimeSyncManager`, `Connector/verification/connector_time_sync_validation.py:26 -> Connector/time_sync_manager.py:TimeSyncManager.update_offset`, `Connector/verification/connector_time_sync_validation.py:27 -> Connector/time_sync_manager.py:TimeSyncManager.get_offset`, `Connector/verification/connector_time_sync_validation.py:35 -> Connector/time_sync_manager.py:TimeSyncManager.update_offset`, `Connector/verification/connector_time_sync_validation.py:37 -> Connector/time_sync_manager.py:TimeSyncManager.get_offset`, `Connector/verification/connector_time_sync_validation.py:47 -> Connector/time_sync_manager.py:TimeSyncManager.align_timestamp`.

```mermaid
flowchart LR
  nConnectorTimeSyncValidation["ConnectorTimeSyncValidation (L7-71)"]
  nConnectorTimeSyncValidation_run -->|"__init__"| t_nTimeSyncManagerTimeSyncManager___init__["TimeSyncManager.__init__ @Connector/time_sync_manager.py"]
  nConnectorTimeSyncValidation_run -->|"TimeSyncManager"| t_nTimeSyncManagerTimeSyncManager["TimeSyncManager @Connector/time_sync_manager.py"]
  nConnectorTimeSyncValidation_run -->|"update_offset"| t_nTimeSyncManagerTimeSyncManager_update_offset["TimeSyncManager.update_offset @Connector/time_sync_manager.py"]
  nConnectorTimeSyncValidation_run -->|"get_offset"| t_nTimeSyncManagerTimeSyncManager_get_offset["TimeSyncManager.get_offset @Connector/time_sync_manager.py"]
  nConnectorTimeSyncValidation_run -->|"align_timestamp"| t_nTimeSyncManagerTimeSyncManager_align_timestamp["TimeSyncManager.align_timestamp @Connector/time_sync_manager.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorTimeSyncValidation.run` L21 -> `TimeSyncManager.__init__` [CALL/LIVE_WIRED]
1. `ConnectorTimeSyncValidation.run` L21 -> `TimeSyncManager` [CALL/LIVE_WIRED]
1. `ConnectorTimeSyncValidation.run` L26 -> `TimeSyncManager.update_offset` [CALL/LIVE_WIRED]
1. `ConnectorTimeSyncValidation.run` L27 -> `TimeSyncManager.get_offset` [CALL/LIVE_WIRED]
1. `ConnectorTimeSyncValidation.run` L35 -> `TimeSyncManager.update_offset` [CALL/LIVE_WIRED]
1. `ConnectorTimeSyncValidation.run` L37 -> `TimeSyncManager.get_offset` [CALL/LIVE_WIRED]
1. `ConnectorTimeSyncValidation.run` L47 -> `TimeSyncManager.align_timestamp` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 7 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConnectorTimeSyncValidation.name` L9, `ConnectorTimeSyncValidation.description` L13, `ConnectorTimeSyncValidation.verify` L60, `ConnectorTimeSyncValidation.score` L68.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/connector_watchdog_validation.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/connector_watchdog_validation.py:1-79` (verified length 79 lines, 3489 bytes).
- Classes: `ConnectorWatchdogValidation` L8-79 (bases: BaseConnectorVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 0, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL ConnectorWatchdog.__init__` x1; `CALL ConnectorWatchdog` x1; `CALL ConnectorWatchdog.register_adapter` x1; `CALL ConnectorWatchdog.start` x1; `CALL ConnectorWatchdog.stop` x1.

Evidence lines: `Connector/verification/connector_watchdog_validation.py:32 -> Connector/watchdog.py:ConnectorWatchdog.__init__`, `Connector/verification/connector_watchdog_validation.py:32 -> Connector/watchdog.py:ConnectorWatchdog`, `Connector/verification/connector_watchdog_validation.py:33 -> Connector/watchdog.py:ConnectorWatchdog.register_adapter`, `Connector/verification/connector_watchdog_validation.py:35 -> Connector/watchdog.py:ConnectorWatchdog.start`, `Connector/verification/connector_watchdog_validation.py:38 -> Connector/watchdog.py:ConnectorWatchdog.stop`.

```mermaid
flowchart LR
  nConnectorWatchdogValidation["ConnectorWatchdogValidation (L8-79)"]
  nConnectorWatchdogValidation_run -->|"__init__"| t_nConnectorWatchdogConnectorWatchdog___init__["ConnectorWatchdog.__init__ @Connector/watchdog.py"]
  nConnectorWatchdogValidation_run -->|"ConnectorWatchdog"| t_nConnectorWatchdogConnectorWatchdog["ConnectorWatchdog @Connector/watchdog.py"]
  nConnectorWatchdogValidation_run -->|"register_adapter"| t_nConnectorWatchdogConnectorWatchdog_register_adapter["ConnectorWatchdog.register_adapter @Connector/watchdog.py"]
  nConnectorWatchdogValidation_run -->|"start"| t_nConnectorWatchdogConnectorWatchdog_start["ConnectorWatchdog.start @Connector/watchdog.py"]
  nConnectorWatchdogValidation_run -->|"stop"| t_nConnectorWatchdogConnectorWatchdog_stop["ConnectorWatchdog.stop @Connector/watchdog.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorWatchdogValidation.run` L32 -> `ConnectorWatchdog.__init__` [CALL/LIVE_WIRED]
1. `ConnectorWatchdogValidation.run` L32 -> `ConnectorWatchdog` [CALL/LIVE_WIRED]
1. `ConnectorWatchdogValidation.run` L33 -> `ConnectorWatchdog.register_adapter` [CALL/LIVE_WIRED]
1. `ConnectorWatchdogValidation.run` L35 -> `ConnectorWatchdog.start` [CALL/LIVE_WIRED]
1. `ConnectorWatchdogValidation.run` L38 -> `ConnectorWatchdog.stop` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 63)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 4 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 5 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **SLEEP x1** at Connector/verification/connector_watchdog_validation.py:37 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **BROAD_EXCEPT x1** at Connector/verification/connector_watchdog_validation.py:63 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SLEEP(x1 @ 37); BROAD_EXCEPT(x1 @ 63).
- Dead callables in this file: `ConnectorWatchdogValidation.name` L10, `ConnectorWatchdogValidation.description` L14, `ConnectorWatchdogValidation.verify` L69, `ConnectorWatchdogValidation.score` L75.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/core/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Core modules for the Connector verification framework.*

- Path: `Connector/verification/core/__init__.py:1-3` (verified length 3 lines, 63 bytes).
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

- [INFERRED] Stated intent: *Core modules for the Connector verification framework.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/verification/core/base_test.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/core/base_test.py:1-114` (verified length 114 lines, 3455 bytes).
- Classes: `BaseConnectorVerification` L8-114 (bases: ABC, 8 methods).
- Owned state: instance attributes `BaseConnectorVerification.errors` L10, `BaseConnectorVerification.warnings` L11, `BaseConnectorVerification.metrics` L12, `BaseConnectorVerification.evidence` L13, `BaseConnectorVerification.score_value` L14
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/core/base_test.py` x3 (e.g. `BaseConnectorVerification.run`).

Outgoing callees/channels: `CALL BaseConnectorVerification.run` x1; `CALL BaseConnectorVerification.verify` x1; `CALL BaseConnectorVerification.score` x1; `CALL ConnectorVerificationResult` x1.

Evidence lines: `Connector/verification/core/base_test.py:57 -> Connector/verification/core/base_test.py:BaseConnectorVerification.run`, `Connector/verification/core/base_test.py:65 -> Connector/verification/core/base_test.py:BaseConnectorVerification.verify`, `Connector/verification/core/base_test.py:74 -> Connector/verification/core/base_test.py:BaseConnectorVerification.score`, `Connector/verification/core/base_test.py:85 -> Connector/verification/core/result.py:ConnectorVerificationResult`.

```mermaid
flowchart LR
  nBaseConnectorVerification["BaseConnectorVerification (L8-114)"]
  nBaseConnectorVerification_execute -.->|"run"| t_nBaseConnectorVerificationBaseConnectorVerification_run["BaseConnectorVerification.run @Connector/verification/core/base_test.py"]
  nBaseConnectorVerification_execute -.->|"verify"| t_nBaseConnectorVerificationBaseConnectorVerification_verify["BaseConnectorVerification.verify @Connector/verification/core/base_test.py"]
  nBaseConnectorVerification_execute -.->|"score"| t_nBaseConnectorVerificationBaseConnectorVerification_score["BaseConnectorVerification.score @Connector/verification/core/base_test.py"]
  nBaseConnectorVerification_execute -->|"ConnectorVerificationResult"| t_nConnectorVerificationResultConnectorVerificationResult["ConnectorVerificationResult @Connector/verification/core/result.py"]
  i_nBaseConnectorVerification_executeConnector_verification_core["BaseConnectorVerification.execute"] --> nConnector_verification_core_base_test_py
  i_nBaseConnectorVerification_executeConnector_verification_core["BaseConnectorVerification.execute"] --> nConnector_verification_core_base_test_py
  i_nBaseConnectorVerification_executeConnector_verification_core["BaseConnectorVerification.execute"] --> nConnector_verification_core_base_test_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BaseConnectorVerification.execute` L57 -> `BaseConnectorVerification.run` [CALL/CONDITIONAL]
1. `BaseConnectorVerification.execute` L65 -> `BaseConnectorVerification.verify` [CALL/CONDITIONAL]
1. `BaseConnectorVerification.execute` L74 -> `BaseConnectorVerification.score` [CALL/CONDITIONAL]
1. `BaseConnectorVerification.execute` L85 -> `ConnectorVerificationResult` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 58, 66, 75)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Connector/verification/core/base_test.py:58, 75, 66 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x5 @ 106,108,110,112,114); BROAD_EXCEPT(x3 @ 58,75,66).
- 3 conditional wire(s) fire only under feature/config guards: BaseConnectorVerification.run, BaseConnectorVerification.verify, BaseConnectorVerification.score.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/verification/core/registry.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/core/registry.py:1-16` (verified length 16 lines, 498 bytes).
- Classes: `ConnectorVerificationRegistry` L3-16 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/core/runner.py` x1 (e.g. `ConnectorVerificationRegistry.get_all_tests`).

```mermaid
flowchart LR
  nConnectorVerificationRegistry["ConnectorVerificationRegistry (L3-16)"]
  i_nMasterConnectorRunner_run_allConnector_verification_core_run["MasterConnectorRunner.run_all"] --> nConnector_verification_core_registry_py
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

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConnectorVerificationRegistry.register` L7.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Connector/verification/core/result.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/core/result.py:1-14` (verified length 14 lines, 517 bytes).
- Classes: `ConnectorVerificationResult` L5-14 (bases: object, 0 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/core/base_test.py` x1 (e.g. `ConnectorVerificationResult`).

```mermaid
flowchart LR
  nConnectorVerificationResult["ConnectorVerificationResult (L5-14)"]
  i_nBaseConnectorVerification_executeConnector_verification_core["BaseConnectorVerification.execute"] --> nConnector_verification_core_result_py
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

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/verification/core/runner.py`

### Q1. WHAT IS IT?

- Path: `Connector/verification/core/runner.py:1-275` (verified length 275 lines, 11251 bytes).
- Classes: `MasterConnectorRunner` L11-275 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_release_certification.py` x1 (e.g. `MasterConnectorRunner.run_all`).

Outgoing callees/channels: `CALL ConnectorVerificationRegistry.get_all_tests` x1.

Evidence lines: `Connector/verification/core/runner.py:85 -> Connector/verification/core/registry.py:ConnectorVerificationRegistry.get_all_tests`.

```mermaid
flowchart LR
  nMasterConnectorRunner["MasterConnectorRunner (L11-275)"]
  nMasterConnectorRunner_run_all -->|"get_all_tests"| t_nConnectorVerificationRegistryConnectorVerificationRegistry_g["ConnectorVerificationRegistry.get_all_tests @Connector/verification/core/registry.py"]
  i_nmainConnector_verification_connector_release_certification_p["main"] --> nConnector_verification_core_runner_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MasterConnectorRunner.run_all` L85 -> `ConnectorVerificationRegistry.get_all_tests` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Connector module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: typed body contracts validated at the boundary, versus per-platform adapter code.
- Canon anchor: Laws 1, 2, 20 (boundary honesty, no mock data) (`05 §2.3-2.4 ActionIntent/Outcome`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x25 @ 80,81,82,99,103,110,116,118,130,137,138,139,169,171,187,190,192,194,197,198,199,).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## Non-Python in-scope assets (C++ cores, YAML/JSON contracts)

These files are inside the mandated scope (`.cpp`, `.h`, core `.yaml/.json`). They carry no Python call graph, so wiring is proven by name reference from source instead.

### `Connector/adapters/cpp/include/input_hooks.h`

**Q1. WHAT IS IT?** `Connector/adapters/cpp/include/input_hooks.h:1-13` (332 bytes, 13 lines). Declaration count: 1. Top declarations: define `INPUT_HOOKS_H` L2.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 1 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 2, 20 — body honesty (`05 §2`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Connector/adapters/cpp/include/input_hooks.h"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Connector/adapters/cpp/src/input_hooks.cpp`

**Q1. WHAT IS IT?** `Connector/adapters/cpp/src/input_hooks.cpp:1-147` (4679 bytes, 147 lines). Declaration count: 11. Top declarations: include `windows.h` L2, include `thread` L3, include `mutex` L4, include `vector` L5, include `string` L6, include `iostream` L7, include `algorithm` L8, class `InputEvent` L12, function `LowLevelKeyboardProc` L28, function `LowLevelMouseProc` L45, function `HookThreadLoop` L70.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 11 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 2, 20 — body honesty (`05 §2`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Connector/adapters/cpp/src/input_hooks.cpp"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Connector/android_companion_project/assets/behavior-report.json`

**Q1. WHAT IS IT?** `Connector/android_companion_project/assets/behavior-report.json:1-5` (155 bytes, 5 lines). Declaration count: 3. Top declarations: key `backgroundServiceCount` L2, key `networkUsagePattern` L3, key `dataCollectionPolicy` L4.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 2, 20 — body honesty (`05 §2`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Connector/android_companion_project/assets/behavior-report.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Connector/android_companion_project/assets/permissions.json`

**Q1. WHAT IS IT?** `Connector/android_companion_project/assets/permissions.json:1-7` (308 bytes, 7 lines). Declaration count: 5. Top declarations: key `CAMERA` L2, key `MICROPHONE` L3, key `LOCATION_FINE` L4, key `ACCESSIBILITY_SERVICE` L5, key `DEVICE_ADMIN` L6.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 2, 20 — body honesty (`05 §2`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Connector/android_companion_project/assets/permissions.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

