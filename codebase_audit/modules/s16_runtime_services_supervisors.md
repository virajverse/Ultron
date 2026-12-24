# Slice `s16_runtime_services_supervisors` — Runtime Services, Verification & Supervisors

**Files in slice:** 60 | **Lines:** 10850 | **Verified edges:** 1176 | **Dead callables:** 249

**Canon anchor:** Laws 4, 15 (fault isolation, error as information) — `05 §3.4 circuit isolation`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `Runtime/bodies/__init__.py` | 6 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `Runtime/bodies/android_body.py` | 75 | 1 | 0 | 0 | 5 | 0 | AST_FULL_SCAN |
| 3 | `Runtime/bodies/base_body.py` | 118 | 3 | 0 | 2 | 3 | 0 | AST_FULL_SCAN |
| 4 | `Runtime/bodies/laptop_body.py` | 18 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 5 | `Runtime/connector/__init__.py` | 17 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 6 | `Runtime/connector/runtime_connector_bridge.py` | 233 | 1 | 1 | 7 | 16 | 6 | AST_FULL_SCAN |
| 7 | `Runtime/drivers/__init__.py` | 17 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 8 | `Runtime/drivers/android_driver.py` | 150 | 1 | 0 | 5 | 6 | 0 | AST_FULL_SCAN |
| 9 | `Runtime/drivers/audio_driver.py` | 327 | 2 | 0 | 20 | 38 | 16 | AST_FULL_SCAN |
| 10 | `Runtime/drivers/base.py` | 39 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 11 | `Runtime/drivers/camera_driver.py` | 71 | 1 | 0 | 0 | 11 | 6 | AST_FULL_SCAN |
| 12 | `Runtime/drivers/input_driver.py` | 31 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 13 | `Runtime/drivers/screen/__init__.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 14 | `Runtime/drivers/screen/pil_driver.py` | 275 | 1 | 2 | 9 | 15 | 22 | AST_FULL_SCAN |
| 15 | `Runtime/maintenance/__init__.py` | 26 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 16 | `Runtime/maintenance/background_queue.py` | 41 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 17 | `Runtime/maintenance/device_sleep.py` | 44 | 1 | 0 | 2 | 0 | 0 | AST_FULL_SCAN |
| 18 | `Runtime/maintenance/organ_sleep.py` | 69 | 1 | 0 | 4 | 0 | 0 | AST_FULL_SCAN |
| 19 | `Runtime/maintenance/report.py` | 76 | 1 | 0 | 1 | 0 | 0 | AST_FULL_SCAN |
| 20 | `Runtime/maintenance/scheduler.py` | 88 | 1 | 0 | 1 | 0 | 0 | AST_FULL_SCAN |
| 21 | `Runtime/maintenance/state_machine.py` | 78 | 1 | 0 | 0 | 5 | 2 | AST_FULL_SCAN |
| 22 | `Runtime/maintenance/supervisor.py` | 84 | 1 | 0 | 5 | 0 | 0 | AST_FULL_SCAN |
| 23 | `Runtime/maintenance/wake_protocol.py` | 85 | 1 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 24 | `Runtime/managers/adapter_manager.py` | 26 | 1 | 0 | 1 | 0 | 0 | AST_FULL_SCAN |
| 25 | `Runtime/managers/body_manager.py` | 81 | 1 | 0 | 3 | 12 | 1 | AST_FULL_SCAN |
| 26 | `Runtime/managers/organ_manager.py` | 62 | 1 | 0 | 1 | 7 | 0 | AST_FULL_SCAN |
| 27 | `Runtime/network/ws_server.py` | 1219 | 0 | 27 | 84 | 57 | 69 | AST_FULL_SCAN |
| 28 | `Runtime/platform/android_api.py` | 121 | 1 | 0 | 0 | 4 | 2 | AST_FULL_SCAN |
| 29 | `Runtime/platform/docker_api.py` | 28 | 1 | 0 | 0 | 3 | 2 | AST_FULL_SCAN |
| 30 | `Runtime/platform/ios_api.py` | 17 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 31 | `Runtime/platform/linux_api.py` | 31 | 1 | 0 | 0 | 2 | 2 | AST_FULL_SCAN |
| 32 | `Runtime/platform/macos_api.py` | 26 | 1 | 0 | 0 | 3 | 3 | AST_FULL_SCAN |
| 33 | `Runtime/platform/ros_api.py` | 19 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 34 | `Runtime/platform/windows_api.py` | 56 | 1 | 0 | 0 | 3 | 9 | AST_FULL_SCAN |
| 35 | `Runtime/protocol/protocol_handler.py` | 145 | 1 | 0 | 1 | 14 | 0 | AST_FULL_SCAN |
| 36 | `Runtime/runtime_verification/__init__.py` | 7 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 37 | `Runtime/runtime_verification/base_test.py` | 110 | 2 | 0 | 3 | 3 | 2 | AST_FULL_SCAN |
| 38 | `Runtime/runtime_verification/docs_verification.py` | 85 | 0 | 0 | 0 | 0 | 19 | AST_FULL_SCAN |
| 39 | `Runtime/runtime_verification/registry.py` | 15 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 40 | `Runtime/runtime_verification/runner.py` | 242 | 2 | 0 | 1 | 1 | 26 | AST_FULL_SCAN |
| 41 | `Runtime/runtime_verification/runtime_freeze_validation.py` | 101 | 0 | 1 | 3 | 1 | 7 | AST_FULL_SCAN |
| 42 | `Runtime/runtime_verification/test_adapter_manager.py` | 277 | 4 | 0 | 22 | 8 | 3 | AST_FULL_SCAN |
| 43 | `Runtime/runtime_verification/test_device_discovery.py` | 158 | 1 | 0 | 22 | 15 | 4 | AST_FULL_SCAN |
| 44 | `Runtime/runtime_verification/test_device_manager.py` | 427 | 7 | 0 | 47 | 13 | 1 | AST_FULL_SCAN |
| 45 | `Runtime/runtime_verification/test_eye_organ_forensics.py` | 711 | 1 | 0 | 122 | 0 | 11 | AST_FULL_SCAN |
| 46 | `Runtime/runtime_verification/test_foundation.py` | 386 | 5 | 0 | 6 | 0 | 8 | AST_FULL_SCAN |
| 47 | `Runtime/runtime_verification/test_identity.py` | 281 | 4 | 0 | 12 | 0 | 4 | AST_FULL_SCAN |
| 48 | `Runtime/runtime_verification/test_reality_preservation.py` | 244 | 1 | 0 | 21 | 0 | 2 | AST_FULL_SCAN |
| 49 | `Runtime/services/diagnostics.py` | 114 | 1 | 0 | 2 | 7 | 5 | AST_FULL_SCAN |
| 50 | `Runtime/services/telemetry.py` | 33 | 1 | 0 | 3 | 7 | 0 | AST_FULL_SCAN |
| 51 | `Runtime/services/update_manager.py` | 33 | 1 | 0 | 1 | 0 | 3 | AST_FULL_SCAN |
| 52 | `Runtime/tools/boundary_concurrency_forensic_engine.py` | 388 | 2 | 0 | 36 | 2 | 65 | AST_FULL_SCAN |
| 53 | `Runtime/tools/build_checksum_manifest.py` | 58 | 0 | 2 | 2 | 3 | 7 | AST_FULL_SCAN |
| 54 | `Runtime/tools/ear_forensic_engine.py` | 565 | 2 | 0 | 126 | 7 | 26 | AST_FULL_SCAN |
| 55 | `Runtime/tools/eye_forensic_engine.py` | 574 | 2 | 0 | 114 | 2 | 42 | AST_FULL_SCAN |
| 56 | `Runtime/tools/manipulator_all_actions_proof.py` | 282 | 0 | 6 | 85 | 55 | 21 | AST_FULL_SCAN |
| 57 | `Runtime/tools/manipulator_forensic_engine.py` | 694 | 2 | 0 | 120 | 2 | 44 | AST_FULL_SCAN |
| 58 | `Runtime/tools/motor_action_proof.py` | 130 | 0 | 4 | 9 | 2 | 21 | AST_FULL_SCAN |
| 59 | `Runtime/tools/mouth_forensic_engine.py` | 472 | 2 | 0 | 121 | 2 | 20 | AST_FULL_SCAN |
| 60 | `Runtime/tools/runtime_forensic_engine.py` | 661 | 2 | 0 | 152 | 233 | 22 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_RUNTIME -.-> nSG_CONNECTOR
  nSG_RUNTIME --> nSG_CONNECTOR
  nSG_RUNTIME -.-> nSG_MEMORY_STORES
```


---

## `Runtime/bodies/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/bodies/__init__.py:1-6` (verified length 6 lines, 202 bytes).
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
- [INFERRED] The file is a Runtime module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/bodies/android_body.py`

### Q1. WHAT IS IT?

- Path: `Runtime/bodies/android_body.py:1-75` (verified length 75 lines, 3672 bytes).
- Classes: `AndroidBody` L7-75 (bases: BaseBody, 3 methods).
- Owned state: instance attributes `AndroidBody.device_name` L46, `AndroidBody.instance_index` L47
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/adapters/android_connector_adapter.py` x3 (e.g. `AndroidBody.__init__`); `Runtime/network/ws_server.py` x2 (e.g. `AndroidBody.__init__`).

```mermaid
flowchart LR
  nAndroidBody["AndroidBody (L7-75)"]
  i_n_register_device_in_runtimeRuntime_network_ws_server_py_473_["_register_device_in_runtime"] --> nRuntime_bodies_android_body_py
  i_n_register_device_in_runtimeRuntime_network_ws_server_py_473_["_register_device_in_runtime"] --> nRuntime_bodies_android_body_py
  i_nAndroidConnectorAdapter_process_device_helloConnector_adapte["AndroidConnectorAdapter.process_device_hello"] --> nRuntime_bodies_android_body_py
  i_nAndroidConnectorAdapter_process_device_helloConnector_adapte["AndroidConnectorAdapter.process_device_hello"] --> nRuntime_bodies_android_body_py
  i_nAndroidConnectorAdapter_process_device_helloConnector_adapte["AndroidConnectorAdapter.process_device_hello"] --> nRuntime_bodies_android_body_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Logical representation of an Android device in Cognitive Brain Engine Runtime. Enforces Canonical Format: Android Body #<Index> (<DeviceName>) Separates Immutable BodyIdentity from Dynamic BodyTelemet*.
- [INFERRED] The file is a Runtime module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AndroidBody.update_telemetry` L68.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/bodies/base_body.py`

### Q1. WHAT IS IT?

- Path: `Runtime/bodies/base_body.py:1-118` (verified length 118 lines, 3990 bytes).
- Classes: `BodyIdentity` L7-27 (bases: object, 1 methods); `BodyTelemetry` L30-60 (bases: object, 1 methods); `BaseBody` L62-118 (bases: dict, 5 methods).
- Owned state: instance attributes `BaseBody.identity` L82, `BaseBody.telemetry` L92
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/bodies/base_body.py` x2 (e.g. `BodyIdentity.to_dict`); `Runtime/managers/body_manager.py` x1 (e.g. `BaseBody.__init__`).

Outgoing callees/channels: `CALL BodyIdentity.to_dict` x1; `CALL BodyTelemetry.to_dict` x1.

Evidence lines: `Runtime/bodies/base_body.py:101 -> Runtime/bodies/base_body.py:BodyIdentity.to_dict`, `Runtime/bodies/base_body.py:102 -> Runtime/bodies/base_body.py:BodyTelemetry.to_dict`.

```mermaid
flowchart LR
  nBodyIdentity["BodyIdentity (L7-27)"]
  nBodyTelemetry["BodyTelemetry (L30-60)"]
  nBaseBody["BaseBody (L62-118)"]
  nBaseBody___init__ -->|"to_dict"| t_nBodyIdentityBodyIdentity_to_dict["BodyIdentity.to_dict @Runtime/bodies/base_body.py"]
  nBaseBody___init__ -->|"to_dict"| t_nBodyTelemetryBodyTelemetry_to_dict["BodyTelemetry.to_dict @Runtime/bodies/base_body.py"]
  i_nBaseBody___init__Runtime_bodies_base_body_py_101____Runtime_["BaseBody.__init__"] --> nRuntime_bodies_base_body_py
  i_nBaseBody___init__Runtime_bodies_base_body_py_102____Runtime_["BaseBody.__init__"] --> nRuntime_bodies_base_body_py
  i_nBodyManager_instantiate_bodyRuntime_managers_body_manager_py["BodyManager.instantiate_body"] --> nRuntime_bodies_base_body_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BaseBody.__init__` L101 -> `BodyIdentity.to_dict` [CALL/LIVE_WIRED]
1. `BaseBody.__init__` L102 -> `BodyTelemetry.to_dict` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Immutable Lifetime Identity of a Body Instance. This object NEVER mutates throughout the lifetime of the Body.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `BaseBody.body_id` L105, `BaseBody.body_type` L109, `BaseBody.limits` L113, `BaseBody.mandatory_organs` L117.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/bodies/laptop_body.py`

### Q1. WHAT IS IT?

- Path: `Runtime/bodies/laptop_body.py:1-18` (verified length 18 lines, 849 bytes).
- Classes: `LaptopBody` L4-18 (bases: BaseBody, 1 methods).
- Owned state: instance attributes `LaptopBody.screen_resolution` L16, `LaptopBody.webcam_device_index` L17, `LaptopBody.support_native_win32_hooks` L18
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/network/ws_server.py` x2 (e.g. `LaptopBody.__init__`); `Runtime/managers/body_manager.py` x1 (e.g. `LaptopBody.__init__`).

```mermaid
flowchart LR
  nLaptopBody["LaptopBody (L4-18)"]
  i_nBodyManager_instantiate_bodyRuntime_managers_body_manager_py["BodyManager.instantiate_body"] --> nRuntime_bodies_laptop_body_py
  i_n_register_device_in_runtimeRuntime_network_ws_server_py_486_["_register_device_in_runtime"] --> nRuntime_bodies_laptop_body_py
  i_n_register_device_in_runtimeRuntime_network_ws_server_py_486_["_register_device_in_runtime"] --> nRuntime_bodies_laptop_body_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Logical representation of a Laptop device (Windows/Linux/macOS workstation).*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/connector/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Runtime ↔ Connector Bridge =========================== This package provides the Runtime-side integration bridge between the Runtime infrastructure layer and the Connector nervous system.  Responsibil*

- Path: `Runtime/connector/__init__.py:1-17` (verified length 17 lines, 658 bytes).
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

- [INFERRED] Stated intent: *Runtime ↔ Connector Bridge =========================== This package provides the Runtime-side integration bridge between the Runtime infrastructure layer and the Connector nervous system.  Responsibil*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/connector/runtime_connector_bridge.py`

### Q1. WHAT IS IT?

Module docstring: *RuntimeConnectorBridge ======================= Runtime-side bridge that wires the Connector EventBus (hardware sensor interrupts) and the Runtime ResourceMonitor (passive system telemetry) directly in*

- Path: `Runtime/connector/runtime_connector_bridge.py:1-233` (verified length 233 lines, 9392 bytes).
- Classes: `RuntimeConnectorBridge` L36-191 (bases: object, 7 methods).
- Module functions: `stream_bridge_factory()` L196.
- Owned state: instance attributes `RuntimeConnectorBridge._event_bus` L55, `RuntimeConnectorBridge._heartbeat_interval_sec` L56, `RuntimeConnectorBridge._trigger_bus` L57, `RuntimeConnectorBridge._running` L59, `RuntimeConnectorBridge._stop_event` L60, `RuntimeConnectorBridge._passive_thread` L61, `RuntimeConnectorBridge._lock` L62
- Concurrency evidence: none detected
- In-edges: 16, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `boot_manager.py` x5 (e.g. `RuntimeConnectorBridge.__init__`); `run_ultron.py` x5 (e.g. `RuntimeConnectorBridge.__init__`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x5 (e.g. `RuntimeConnectorBridge.__init__`); `Runtime/connector/runtime_connector_bridge.py` x1 (e.g. `RuntimeConnectorBridge.__init__`).

Outgoing callees/channels: `CALL SensorBridgeGuard.register_bridge` x1; `THREAD_START Thread.start` x1; `CALL SensorBridgeGuard.unregister_bridge` x1; `CALL SensorBridgeGuard.is_bridge_active` x1; `CALL ResourceMonitor.take_snapshot` x1; `CALL ConnectorEventBus.get_instance` x1; `CALL RuntimeConnectorBridge.__init__` x1.

Evidence lines: `Runtime/connector/runtime_connector_bridge.py:87 -> Connector/bridge_guard.py:SensorBridgeGuard.register_bridge`, `Runtime/connector/runtime_connector_bridge.py:99 -> external:Thread.start`, `Runtime/connector/runtime_connector_bridge.py:117 -> Connector/bridge_guard.py:SensorBridgeGuard.unregister_bridge`, `Runtime/connector/runtime_connector_bridge.py:138 -> Connector/bridge_guard.py:SensorBridgeGuard.is_bridge_active`, `Runtime/connector/runtime_connector_bridge.py:171 -> Runtime/core/resource_monitor.py:ResourceMonitor.take_snapshot`, `Runtime/connector/runtime_connector_bridge.py:219 -> Connector/connector_event_bus.py:ConnectorEventBus.get_instance`, `Runtime/connector/runtime_connector_bridge.py:224 -> Runtime/connector/runtime_connector_bridge.py:RuntimeConnectorBridge.__init__`.

Event subscriptions: `*` L67.

```mermaid
flowchart LR
  nRuntimeConnectorBridge["RuntimeConnectorBridge (L36-191)"]
  nstream_bridge_factory(["stream_bridge_factory() L196"])
  nRuntimeConnectorBridge_start -->|"register_bridge"| t_nSensorBridgeGuardSensorBridgeGuard_register_bridge["SensorBridgeGuard.register_bridge @Connector/bridge_guard.py"]
  nRuntimeConnectorBridge_start -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nRuntimeConnectorBridge_stop -->|"unregister_bridge"| t_nSensorBridgeGuardSensorBridgeGuard_unregister_bridge["SensorBridgeGuard.unregister_bridge @Connector/bridge_guard.py"]
  nRuntimeConnectorBridge__on_active_sensor_event -->|"is_bridge_active"| t_nSensorBridgeGuardSensorBridgeGuard_is_bridge_active["SensorBridgeGuard.is_bridge_active @Connector/bridge_guard.py"]
  nRuntimeConnectorBridge__passive_loop -.->|"take_snapshot"| t_nResourceMonitorResourceMonitor_take_snapshot["ResourceMonitor.take_snapshot @Runtime/core/resource_monitor.py"]
  nstream_bridge_factory -.->|"get_instance"| t_nConnectorEventBusConnectorEventBus_get_instance["ConnectorEventBus.get_instance @Connector/connector_event_bus.py"]
  nstream_bridge_factory -->|"__init__"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge___init__["RuntimeConnectorBridge.__init__ @Runtime/connector/runtime_connector_bridge.py"]
  i_nBootManager__phase7_enter_alive_state_and_supervisor_handove["BootManager._phase7_enter_alive_state_and_supervisor_handover"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nBootManager__phase7_enter_alive_state_and_supervisor_handove["BootManager._phase7_enter_alive_state_and_supervisor_handover"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nBootManager__phase7_enter_alive_state_and_supervisor_handove["BootManager._phase7_enter_alive_state_and_supervisor_handover"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nBootManager__phase7_enter_alive_state_and_supervisor_handove["BootManager._phase7_enter_alive_state_and_supervisor_handover"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nBootManager_cleanupboot_manager_py_808____Runtime_connector_["BootManager.cleanup"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nUltronRuntime_bootrun_ultron_py_370____Runtime_connector_run["UltronRuntime.boot"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nUltronRuntime_bootrun_ultron_py_370____Runtime_connector_run["UltronRuntime.boot"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nUltronRuntime_bootrun_ultron_py_372____Runtime_connector_run["UltronRuntime.boot"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nUltronRuntime_bootrun_ultron_py_373____Runtime_connector_run["UltronRuntime.boot"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nUltronRuntime_shutdownrun_ultron_py_559____Runtime_connector["UltronRuntime.shutdown"] --> nRuntime_connector_runtime_connector_bridge_py
  i_nstream_bridge_factoryRuntime_connector_runtime_connector_bri["stream_bridge_factory"] --> nstream_bridge_factory
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_connector_runtime_connector_bridge_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RuntimeConnectorBridge.start` L87 -> `SensorBridgeGuard.register_bridge` [CALL/LIVE_WIRED]
1. `RuntimeConnectorBridge.start` L99 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `RuntimeConnectorBridge.stop` L117 -> `SensorBridgeGuard.unregister_bridge` [CALL/LIVE_WIRED]
1. `RuntimeConnectorBridge._on_active_sensor_event` L138 -> `SensorBridgeGuard.is_bridge_active` [CALL/LIVE_WIRED]
1. `RuntimeConnectorBridge._passive_loop` L171 -> `ResourceMonitor.take_snapshot` [CALL/CONDITIONAL]
1. `stream_bridge_factory` L219 -> `ConnectorEventBus.get_instance` [CALL/CONDITIONAL]
1. `stream_bridge_factory` L224 -> `RuntimeConnectorBridge.__init__` [CALL/LIVE_WIRED]

Error path: 6 handler(s) degrade silently (lines 69, 115, 160, 187, 220)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *RuntimeConnectorBridge ======================= Runtime-side bridge that wires the Connector EventBus (hardware sensor interrupts) and the Runtime ResourceMonitor (passive system telemetry) directly in*.
- [INFERRED] Class-level contract: *Bridges the Connector EventBus (active hardware interrupts) and Runtime ResourceMonitor (passive telemetry) into the Executive UnifiedCognitiveTriggerBus.  Lifecycle:     bridge = RuntimeConnectorBrid*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] Its 6 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 7 verified out-edge(s) and 16 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at Runtime/connector/runtime_connector_bridge.py:69, 115, 160, 187, 220 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Runtime/connector/runtime_connector_bridge.py:115 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x5 @ 69,115,160,187,220); SILENT_EXCEPT_PASS(x1 @ 115).
- Dead callables in this file: `RuntimeConnectorBridge.is_running` L121, `RuntimeConnectorBridge._on_active_sensor_event` L127, `RuntimeConnectorBridge._passive_loop` L163, `stream_bridge_factory` L196.
- 2 conditional wire(s) fire only under feature/config guards: ResourceMonitor.take_snapshot, ConnectorEventBus.get_instance.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/drivers/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/drivers/__init__.py:1-17` (verified length 17 lines, 571 bytes).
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
- [INFERRED] The file is a Runtime module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/drivers/android_driver.py`

### Q1. WHAT IS IT?

- Path: `Runtime/drivers/android_driver.py:1-150` (verified length 150 lines, 6290 bytes).
- Classes: `AndroidDriver` L11-150 (bases: BaseDriver, 8 methods).
- Owned state: instance attributes `AndroidDriver.device_serial` L24, `AndroidDriver.active_channel` L25, `AndroidDriver.network_transport` L26, `AndroidDriver.stealth_payment_mode` L27, `AndroidDriver.connected_at` L28, `AndroidDriver._command_queue` L29, `AndroidDriver._telemetry_cache` L30, `AndroidDriver._is_initialized` L45
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/adapters/android_connector_adapter.py` x3 (e.g. `AndroidDriver.__init__`); `Runtime/core/driver_manager.py` x2 (e.g. `AndroidDriver.__init__`); `Runtime/drivers/android_driver.py` x1 (e.g. `AndroidDriver.execute_financial_stealth_preflight`).

Outgoing callees/channels: `CALL AndroidAPI.resolve_active_network_transport` x2; `CALL AndroidAPI.query_motherboard_hardware_signature` x1; `CALL AndroidAPI.evaluate_financial_shield_protocol` x1; `CALL AndroidDriver.execute_financial_stealth_preflight` x1.

Evidence lines: `Runtime/drivers/android_driver.py:39 -> Runtime/platform/android_api.py:AndroidAPI.query_motherboard_hardware_signature`, `Runtime/drivers/android_driver.py:50 -> Runtime/platform/android_api.py:AndroidAPI.evaluate_financial_shield_protocol`, `Runtime/drivers/android_driver.py:96 -> Runtime/platform/android_api.py:AndroidAPI.resolve_active_network_transport`, `Runtime/drivers/android_driver.py:116 -> Runtime/drivers/android_driver.py:AndroidDriver.execute_financial_stealth_preflight`, `Runtime/drivers/android_driver.py:135 -> Runtime/platform/android_api.py:AndroidAPI.resolve_active_network_transport`.

```mermaid
flowchart LR
  nAndroidDriver["AndroidDriver (L11-150)"]
  nAndroidDriver_open -->|"query_motherboard_hardware_signature"| t_nAndroidAPIAndroidAPI_query_motherboard_hardware_signature["AndroidAPI.query_motherboard_hardware_signature @Runtime/platform/android_api.py"]
  nAndroidDriver_execute_financial_stealth_preflight -->|"evaluate_financial_shield_protocol"| t_nAndroidAPIAndroidAPI_evaluate_financial_shield_protocol["AndroidAPI.evaluate_financial_shield_protocol @Runtime/platform/android_api.py"]
  nAndroidDriver_pull_sensory_telemetry -->|"resolve_active_network_transport"| t_nAndroidAPIAndroidAPI_resolve_active_network_transport["AndroidAPI.resolve_active_network_transport @Runtime/platform/android_api.py"]
  nAndroidDriver_dispatch_motor_command -->|"execute_financial_stealth_preflight"| t_nAndroidDriverAndroidDriver_execute_financial_stealth_preflig["AndroidDriver.execute_financial_stealth_preflight @Runtime/drivers/android_driver.py"]
  nAndroidDriver_synchronize_telemetry_cache -->|"resolve_active_network_transport"| t_nAndroidAPIAndroidAPI_resolve_active_network_transport["AndroidAPI.resolve_active_network_transport @Runtime/platform/android_api.py"]
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_android_driver_py
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_android_driver_py
  i_nAndroidDriver_dispatch_motor_commandRuntime_drivers_android_["AndroidDriver.dispatch_motor_command"] --> nRuntime_drivers_android_driver_py
  i_nAndroidConnectorAdapter_process_device_helloConnector_adapte["AndroidConnectorAdapter.process_device_hello"] --> nRuntime_drivers_android_driver_py
  i_nAndroidConnectorAdapter_process_device_helloConnector_adapte["AndroidConnectorAdapter.process_device_hello"] --> nRuntime_drivers_android_driver_py
  i_nAndroidConnectorAdapter_process_device_helloConnector_adapte["AndroidConnectorAdapter.process_device_hello"] --> nRuntime_drivers_android_driver_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AndroidDriver.open` L39 -> `AndroidAPI.query_motherboard_hardware_signature` [CALL/LIVE_WIRED]
1. `AndroidDriver.execute_financial_stealth_preflight` L50 -> `AndroidAPI.evaluate_financial_shield_protocol` [CALL/LIVE_WIRED]
1. `AndroidDriver.pull_sensory_telemetry` L96 -> `AndroidAPI.resolve_active_network_transport` [CALL/LIVE_WIRED]
1. `AndroidDriver.dispatch_motor_command` L116 -> `AndroidDriver.execute_financial_stealth_preflight` [CALL/LIVE_WIRED]
1. `AndroidDriver.synchronize_telemetry_cache` L135 -> `AndroidAPI.resolve_active_network_transport` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Android Hardware & OS Driver owned authoritatively by Runtime. Features: - Multi-Channel Execution Engine (WebSocket/WebRTC Gateway + Wireless ADB / Tailscale P2P) - Global Anywhere Connectivity - Pay*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AndroidDriver.execute_kinetic_vector_swipe` L71, `AndroidDriver.pull_sensory_telemetry` L91, `AndroidDriver.dispatch_motor_command` L107, `AndroidDriver.synchronize_telemetry_cache` L132, `AndroidDriver.close` L137.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/drivers/audio_driver.py`

### Q1. WHAT IS IT?

- Path: `Runtime/drivers/audio_driver.py:1-327` (verified length 327 lines, 13306 bytes).
- Classes: `AudioDriver` L27-242 (bases: ISpeakerDriver,BaseDriver, 15 methods); `AudioInputDriver` L245-327 (bases: BaseDriver, 8 methods).
- Owned state: instance attributes `AudioDriver.device_name` L35, `AudioDriver.is_hardware_open` L36, `AudioDriver.is_muted` L37, `AudioDriver.total_frames_played` L38, `AudioDriver.default_neural_voice` L39, `AudioDriver.active_playback_process` L40, `AudioDriver._is_initialized` L45, `AudioInputDriver.device_name` L252, `AudioInputDriver.sample_rate` L253, `AudioInputDriver.channels` L254, `AudioInputDriver.is_hardware_open` L255, `AudioInputDriver._stream` L256 (+3 more)
- Concurrency evidence: SLEEP
- In-edges: 38, out-edges: 20.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/drivers/audio_driver.py` x13 (e.g. `AudioDriver.purge_audio`); `Connector/adapters/audio_connector_adapter.py` x10 (e.g. `AudioDriver.__init__`); `Runtime/tools/ear_forensic_engine.py` x6 (e.g. `AudioInputDriver.__init__`); `Runtime/core/driver_manager.py` x4 (e.g. `AudioDriver.__init__`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x3 (e.g. `AudioInputDriver.__init__`); `Connector/adapters/audio.py` x2 (e.g. `AudioInputDriver.__init__`).

Outgoing callees/channels: `CALL AudioDriver.purge_audio` x9; `CALL PlaybackFeedback` x4; `CALL BaseDriver.__init__` x2; `CALL AudioDriver.speak_text_physical` x2; `CALL AudioDriver.dispatch_vocal_acoustics_wave` x1; `CALL AudioDriver.execute_vocal_stream_flush` x1; `THREAD_START Thread.start` x1.

Evidence lines: `Runtime/drivers/audio_driver.py:34 -> Runtime/drivers/base.py:BaseDriver.__init__`, `Runtime/drivers/audio_driver.py:47 -> Runtime/drivers/audio_driver.py:AudioDriver.purge_audio`, `Runtime/drivers/audio_driver.py:70 -> Runtime/drivers/audio_driver.py:AudioDriver.dispatch_vocal_acoustics_wave`, `Runtime/drivers/audio_driver.py:77 -> Runtime/organs/mouth/mouth_models.py:PlaybackFeedback`, `Runtime/drivers/audio_driver.py:85 -> Runtime/drivers/audio_driver.py:AudioDriver.purge_audio`, `Runtime/drivers/audio_driver.py:86 -> Runtime/organs/mouth/mouth_models.py:PlaybackFeedback`, `Runtime/drivers/audio_driver.py:105 -> Runtime/drivers/audio_driver.py:AudioDriver.purge_audio`, `Runtime/drivers/audio_driver.py:113 -> Runtime/organs/mouth/mouth_models.py:PlaybackFeedback`.

```mermaid
flowchart LR
  nAudioDriver["AudioDriver (L27-242)"]
  nAudioInputDriver["AudioInputDriver (L245-327)"]
  nAudioDriver___init__ -->|"__init__"| t_nBaseDriverBaseDriver___init__["BaseDriver.__init__ @Runtime/drivers/base.py"]
  nAudioDriver_open -->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioDriver_play_pcm_stream -->|"dispatch_vocal_acoustics_wave"| t_nAudioDriverAudioDriver_dispatch_vocal_acoustics_wave["AudioDriver.dispatch_vocal_acoustics_wave @Runtime/drivers/audio_driver.py"]
  nAudioDriver_dispatch_vocal_acoustics_wave -->|"PlaybackFeedback"| t_nPlaybackFeedbackPlaybackFeedback["PlaybackFeedback @Runtime/organs/mouth/mouth_models.py"]
  nAudioDriver_dispatch_vocal_acoustics_wave -->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioDriver_dispatch_vocal_acoustics_wave -.->|"speak_text_physical"| t_nAudioDriverAudioDriver_speak_text_physical["AudioDriver.speak_text_physical @Runtime/drivers/audio_driver.py"]
  nAudioDriver_speak_text_physical -->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioDriver_cancel -->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioDriver_execute_vocal_stream_flush -->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioDriver_stop_audio -->|"execute_vocal_stream_flush"| t_nAudioDriverAudioDriver_execute_vocal_stream_flush["AudioDriver.execute_vocal_stream_flush @Runtime/drivers/audio_driver.py"]
  nAudioDriver_pause -->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioDriver_flush_queue -->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioDriver_write -->|"speak_text_physical"| t_nAudioDriverAudioDriver_speak_text_physical["AudioDriver.speak_text_physical @Runtime/drivers/audio_driver.py"]
  nAudioDriver_close -->|"purge_audio"| t_nAudioDriverAudioDriver_purge_audio["AudioDriver.purge_audio @Runtime/drivers/audio_driver.py"]
  nAudioInputDriver___init__ -->|"__init__"| t_nBaseDriverBaseDriver___init__["BaseDriver.__init__ @Runtime/drivers/base.py"]
  nAudioInputDriver_open -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_audio_driver_py
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_audio_driver_py
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_audio_driver_py
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_audio_driver_py
  i_nAudioDriver_openRuntime_drivers_audio_driver_py_47____Runtim["AudioDriver.open"] --> nRuntime_drivers_audio_driver_py
  i_nAudioDriver_play_pcm_streamRuntime_drivers_audio_driver_py_7["AudioDriver.play_pcm_stream"] --> nRuntime_drivers_audio_driver_py
  i_nAudioDriver_dispatch_vocal_acoustics_waveRuntime_drivers_aud["AudioDriver.dispatch_vocal_acoustics_wave"] --> nRuntime_drivers_audio_driver_py
  i_nAudioDriver_dispatch_vocal_acoustics_waveRuntime_drivers_aud["AudioDriver.dispatch_vocal_acoustics_wave"] --> nRuntime_drivers_audio_driver_py
  i_nAudioDriver_dispatch_vocal_acoustics_waveRuntime_drivers_aud["AudioDriver.dispatch_vocal_acoustics_wave"] --> nRuntime_drivers_audio_driver_py
  i_nAudioDriver_speak_text_physicalRuntime_drivers_audio_driver_["AudioDriver.speak_text_physical"] --> nRuntime_drivers_audio_driver_py
  i_nAudioDriver_cancelRuntime_drivers_audio_driver_py_205____Run["AudioDriver.cancel"] --> nRuntime_drivers_audio_driver_py
  i_nAudioDriver_execute_vocal_stream_flushRuntime_drivers_audio_["AudioDriver.execute_vocal_stream_flush"] --> nRuntime_drivers_audio_driver_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AudioDriver.__init__` L34 -> `BaseDriver.__init__` [CALL/LIVE_WIRED]
1. `AudioDriver.open` L47 -> `AudioDriver.purge_audio` [CALL/LIVE_WIRED]
1. `AudioDriver.play_pcm_stream` L70 -> `AudioDriver.dispatch_vocal_acoustics_wave` [CALL/LIVE_WIRED]
1. `AudioDriver.dispatch_vocal_acoustics_wave` L77 -> `PlaybackFeedback` [CALL/LIVE_WIRED]
1. `AudioDriver.dispatch_vocal_acoustics_wave` L85 -> `AudioDriver.purge_audio` [CALL/LIVE_WIRED]
1. `AudioDriver.dispatch_vocal_acoustics_wave` L86 -> `PlaybackFeedback` [CALL/LIVE_WIRED]
1. `AudioDriver.dispatch_vocal_acoustics_wave` L105 -> `AudioDriver.purge_audio` [CALL/CONDITIONAL]
1. `AudioDriver.dispatch_vocal_acoustics_wave` L113 -> `PlaybackFeedback` [CALL/CONDITIONAL]
1. `AudioDriver.dispatch_vocal_acoustics_wave` L123 -> `AudioDriver.speak_text_physical` [CALL/CONDITIONAL]
1. `AudioDriver.dispatch_vocal_acoustics_wave` L126 -> `PlaybackFeedback` [CALL/LIVE_WIRED]
1. `AudioDriver.speak_text_physical` L152 -> `AudioDriver.purge_audio` [CALL/LIVE_WIRED]
1. `AudioDriver.cancel` L205 -> `AudioDriver.purge_audio` [CALL/LIVE_WIRED]
1. `AudioDriver.execute_vocal_stream_flush` L210 -> `AudioDriver.purge_audio` [CALL/LIVE_WIRED]
1. `AudioDriver.stop_audio` L215 -> `AudioDriver.execute_vocal_stream_flush` [CALL/LIVE_WIRED]

Error path: 11 handler(s) degrade silently (lines 57, 65, 119, 185, 200, 273, 290, 318)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Production Speaker Audio Driver owned by the Runtime Physical Layer. Primary Engine: Edge-TTS High-Definition Human Neural Voice. Fallback Engine: Local Windows System.Speech SAPI5.*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] Its 11 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 20 verified out-edge(s) and 38 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x8** at Runtime/drivers/audio_driver.py:57, 65, 119, 200, 185, 273 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SLEEP x2** at Runtime/drivers/audio_driver.py:291, 294 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **SILENT_EXCEPT_PASS x2** at Runtime/drivers/audio_driver.py:65, 318 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **NOT_IMPLEMENTED x2** at Runtime/drivers/audio_driver.py:231, 308 — declares an unimplemented contract path (03 §4.3)
- **SHELL_TRUE x1** at Runtime/drivers/audio_driver.py:55 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))
- **SWALLOWED_RETURN_DEFAULT x1** at Runtime/drivers/audio_driver.py:200 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x8 @ 57,65,119,200,185,273,290,318); SLEEP(x2 @ 291,294); SILENT_EXCEPT_PASS(x2 @ 65,318); NOT_IMPLEMENTED(x2 @ 231,308); SHELL_TRUE(x1 @ 55); SWALLOWED_RETURN_DEFAULT(x1 @ 200).
- Dead callables in this file: `AudioDriver.play_pcm_stream` L68, `AudioDriver.stop_audio` L214, `AudioDriver.pause` L217, `AudioDriver.resume` L222, `AudioDriver.flush_queue` L226, `AudioDriver.read` L230, `AudioDriver.write` L233, `AudioInputDriver._read_loop` L279, `AudioInputDriver.write` L307, `AudioInputDriver.get_dropped_samples` L326.
- 3 conditional wire(s) fire only under feature/config guards: AudioDriver.purge_audio, PlaybackFeedback, AudioDriver.speak_text_physical.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/drivers/base.py`

### Q1. WHAT IS IT?

- Path: `Runtime/drivers/base.py:1-39` (verified length 39 lines, 1147 bytes).
- Classes: `BaseDriver` L5-39 (bases: ABC, 6 methods).
- Owned state: instance attributes `BaseDriver.driver_id` L11, `BaseDriver.config` L12, `BaseDriver._lock` L13, `BaseDriver._is_initialized` L14
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/drivers/audio_driver.py` x2 (e.g. `BaseDriver.__init__`).

```mermaid
flowchart LR
  nBaseDriver["BaseDriver (L5-39)"]
  i_nAudioDriver___init__Runtime_drivers_audio_driver_py_34____Ru["AudioDriver.__init__"] --> nRuntime_drivers_base_py
  i_nAudioInputDriver___init__Runtime_drivers_audio_driver_py_251["AudioInputDriver.__init__"] --> nRuntime_drivers_base_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract Base Driver dealing directly with OS APIs and hardware registers. Owned authoritatively by the Runtime Physical Body & Platform layer.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/drivers/camera_driver.py`

### Q1. WHAT IS IT?

- Path: `Runtime/drivers/camera_driver.py:1-71` (verified length 71 lines, 2804 bytes).
- Classes: `CameraDriver` L4-71 (bases: BaseDriver, 6 methods).
- Owned state: instance attributes `CameraDriver._cap` L11, `CameraDriver._is_initialized` L33
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `observatory/backend/server.py` x7 (e.g. `CameraDriver.__init__`); `Runtime/core/driver_manager.py` x2 (e.g. `CameraDriver.__init__`); `Connector/adapters/camera.py` x2 (e.g. `CameraDriver.__init__`).

```mermaid
flowchart LR
  nCameraDriver["CameraDriver (L4-71)"]
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_camera_driver_py
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_camera_driver_py
  i_nCameraAdapter___init__Connector_adapters_camera_py_48____Run["CameraAdapter.__init__"] --> nRuntime_drivers_camera_driver_py
  i_nCameraAdapter___init__Connector_adapters_camera_py_48____Run["CameraAdapter.__init__"] --> nRuntime_drivers_camera_driver_py
  i_nVisualObservatoryServer__start_live_camera_subsystemobservat["VisualObservatoryServer._start_live_camera_subsystem"] --> nRuntime_drivers_camera_driver_py
  i_nVisualObservatoryServer__start_live_camera_subsystemobservat["VisualObservatoryServer._start_live_camera_subsystem"] --> nRuntime_drivers_camera_driver_py
  i_nVisualObservatoryServer__start_live_camera_subsystemobservat["VisualObservatoryServer._start_live_camera_subsystem"] --> nRuntime_drivers_camera_driver_py
  i_nVisualObservatoryServer__start_live_camera_subsystemobservat["VisualObservatoryServer._start_live_camera_subsystem"] --> nRuntime_drivers_camera_driver_py
  i_nVisualObservatoryServer__start_live_camera_subsystemobservat["VisualObservatoryServer._start_live_camera_subsystem"] --> nRuntime_drivers_camera_driver_py
  i_nVisualObservatoryServer__start_live_camera_subsystemobservat["VisualObservatoryServer._start_live_camera_subsystem"] --> nRuntime_drivers_camera_driver_py
  i_nVisualObservatoryServer__on_shutdownobservatory_backend_serv["VisualObservatoryServer._on_shutdown"] --> nRuntime_drivers_camera_driver_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 5 handler(s) degrade silently (lines 31, 34, 68)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Native OpenCV Camera driver owned by the Runtime Physical Layer. Acquires real-time physical video frames with buffer size 1 for zero-latency.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/drivers/camera_driver.py:34, 31, 68 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at Runtime/drivers/camera_driver.py:31, 68 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **NOT_IMPLEMENTED x1** at Runtime/drivers/camera_driver.py:61 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 34,31,68); SILENT_EXCEPT_PASS(x2 @ 31,68); NOT_IMPLEMENTED(x1 @ 61).
- Dead callables in this file: `CameraDriver.read` L38, `CameraDriver.read_raw_frame` L49, `CameraDriver.write` L59.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/drivers/input_driver.py`

### Q1. WHAT IS IT?

- Path: `Runtime/drivers/input_driver.py:1-31` (verified length 31 lines, 1042 bytes).
- Classes: `InputDriver` L4-31 (bases: BaseDriver, 5 methods).
- Owned state: instance attributes `InputDriver._hooks_active` L10, `InputDriver._is_initialized` L15
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/driver_manager.py` x2 (e.g. `InputDriver.__init__`).

```mermaid
flowchart LR
  nInputDriver["InputDriver (L4-31)"]
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_input_driver_py
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_input_driver_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Driver managing keyboard and mouse hooks and emulation owned by Runtime.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `InputDriver.open` L12, `InputDriver.read` L17, `InputDriver.write` L24, `InputDriver.close` L28.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/drivers/screen/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/drivers/screen/__init__.py:1-3` (verified length 3 lines, 159 bytes).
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
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/drivers/screen/pil_driver.py`

### Q1. WHAT IS IT?

- Path: `Runtime/drivers/screen/pil_driver.py:1-275` (verified length 275 lines, 10405 bytes).
- Classes: `PILImageGrabDriver` L91-275 (bases: BaseDriver, 10 methods).
- Module functions: `get_windows_display_metrics()` L6, `_attach_interactive_desktop_win32()` L78.
- Owned state: instance attributes `PILImageGrabDriver._frame_drop_count` L98, `PILImageGrabDriver._capture_errors` L99, `PILImageGrabDriver._last_width` L100, `PILImageGrabDriver._last_height` L101, `PILImageGrabDriver._is_initialized` L112, `PILImageGrabDriver.pixels` L210, `PILImageGrabDriver.width` L211, `PILImageGrabDriver.height` L212, `PILImageGrabDriver.stride` L213, `PILImageGrabDriver.pixel_format` L214, `PILImageGrabDriver.driver_timestamp` L215
- Concurrency evidence: none detected
- In-edges: 15, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/drivers/screen/pil_driver.py` x5 (e.g. `PILImageGrabDriver.open`); `Runtime/api.py` x3 (e.g. `PILImageGrabDriver.__init__`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x3 (e.g. `PILImageGrabDriver.__init__`); `Runtime/core/driver_manager.py` x2 (e.g. `PILImageGrabDriver.__init__`); `Connector/adapters/screen.py` x2 (e.g. `PILImageGrabDriver.__init__`).

Outgoing callees/channels: `CALL get_windows_display_metrics` x2; `CALL PILImageGrabDriver.open` x1; `CALL PILImageGrabDriver.read` x1; `CALL ScreenFrame` x1; `CALL DisplayProfile` x1; `CALL CursorState` x1; `CALL LiveDisplayState` x1; `CALL PILImageGrabDriver.close` x1.

Evidence lines: `Runtime/drivers/screen/pil_driver.py:115 -> Runtime/drivers/screen/pil_driver.py:PILImageGrabDriver.open`, `Runtime/drivers/screen/pil_driver.py:196 -> Runtime/drivers/screen/pil_driver.py:PILImageGrabDriver.read`, `Runtime/drivers/screen/pil_driver.py:199 -> Connector/adapters/screen.py:ScreenFrame`, `Runtime/drivers/screen/pil_driver.py:219 -> Runtime/drivers/screen/pil_driver.py:get_windows_display_metrics`, `Runtime/drivers/screen/pil_driver.py:222 -> Connector/adapters/screen.py:DisplayProfile`, `Runtime/drivers/screen/pil_driver.py:239 -> Runtime/drivers/screen/pil_driver.py:get_windows_display_metrics`, `Runtime/drivers/screen/pil_driver.py:242 -> Connector/adapters/screen.py:CursorState`, `Runtime/drivers/screen/pil_driver.py:248 -> Connector/adapters/screen.py:LiveDisplayState`.

```mermaid
flowchart LR
  nPILImageGrabDriver["PILImageGrabDriver (L91-275)"]
  nget_windows_display_metrics(["get_windows_display_metrics() L6"])
  n_attach_interactive_desktop_win32(["_attach_interactive_desktop_win32() L78"])
  nPILImageGrabDriver_initialize -->|"open"| t_nPILImageGrabDriverPILImageGrabDriver_open["PILImageGrabDriver.open @Runtime/drivers/screen/pil_driver.py"]
  nPILImageGrabDriver_capture -->|"read"| t_nPILImageGrabDriverPILImageGrabDriver_read["PILImageGrabDriver.read @Runtime/drivers/screen/pil_driver.py"]
  nPILImageGrabDriver_capture -.->|"ScreenFrame"| t_nScreenFrameScreenFrame["ScreenFrame @Connector/adapters/screen.py"]
  nPILImageGrabDriver_get_display_profile -->|"get_windows_display_metrics"| t_nget_windows_display_metricsget_windows_display_metrics["get_windows_display_metrics @Runtime/drivers/screen/pil_driver.py"]
  nPILImageGrabDriver_get_display_profile -.->|"DisplayProfile"| t_nDisplayProfileDisplayProfile["DisplayProfile @Connector/adapters/screen.py"]
  nPILImageGrabDriver_get_live_state -->|"get_windows_display_metrics"| t_nget_windows_display_metricsget_windows_display_metrics["get_windows_display_metrics @Runtime/drivers/screen/pil_driver.py"]
  nPILImageGrabDriver_get_live_state -.->|"CursorState"| t_nCursorStateCursorState["CursorState @Connector/adapters/screen.py"]
  nPILImageGrabDriver_get_live_state -.->|"LiveDisplayState"| t_nLiveDisplayStateLiveDisplayState["LiveDisplayState @Connector/adapters/screen.py"]
  nPILImageGrabDriver_shutdown -->|"close"| t_nPILImageGrabDriverPILImageGrabDriver_close["PILImageGrabDriver.close @Runtime/drivers/screen/pil_driver.py"]
  i_nmount_organsRuntime_api_py_126____Runtime_drivers_screen_pil["mount_organs"] --> nRuntime_drivers_screen_pil_driver_py
  i_nmount_organsRuntime_api_py_126____Runtime_drivers_screen_pil["mount_organs"] --> nRuntime_drivers_screen_pil_driver_py
  i_nmount_organsRuntime_api_py_127____Runtime_drivers_screen_pil["mount_organs"] --> nRuntime_drivers_screen_pil_driver_py
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_screen_pil_driver_py
  i_nDriverManager_instantiate_driverRuntime_core_driver_manager_["DriverManager.instantiate_driver"] --> nRuntime_drivers_screen_pil_driver_py
  i_nPILImageGrabDriver_initializeRuntime_drivers_screen_pil_driv["PILImageGrabDriver.initialize"] --> nRuntime_drivers_screen_pil_driver_py
  i_nPILImageGrabDriver_captureRuntime_drivers_screen_pil_driver_["PILImageGrabDriver.capture"] --> nRuntime_drivers_screen_pil_driver_py
  i_nPILImageGrabDriver_get_display_profileRuntime_drivers_screen["PILImageGrabDriver.get_display_profile"] --> nRuntime_drivers_screen_pil_driver_py
  i_nPILImageGrabDriver_get_live_stateRuntime_drivers_screen_pil_["PILImageGrabDriver.get_live_state"] --> nRuntime_drivers_screen_pil_driver_py
  i_nPILImageGrabDriver_shutdownRuntime_drivers_screen_pil_driver["PILImageGrabDriver.shutdown"] --> nRuntime_drivers_screen_pil_driver_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_drivers_screen_pil_driver_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_drivers_screen_pil_driver_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PILImageGrabDriver.initialize` L115 -> `PILImageGrabDriver.open` [CALL/LIVE_WIRED]
1. `PILImageGrabDriver.capture` L196 -> `PILImageGrabDriver.read` [CALL/LIVE_WIRED]
1. `PILImageGrabDriver.capture` L199 -> `ScreenFrame` [CALL/CONDITIONAL]
1. `PILImageGrabDriver.get_display_profile` L219 -> `get_windows_display_metrics` [CALL/LIVE_WIRED]
1. `PILImageGrabDriver.get_display_profile` L222 -> `DisplayProfile` [CALL/CONDITIONAL]
1. `PILImageGrabDriver.get_live_state` L239 -> `get_windows_display_metrics` [CALL/LIVE_WIRED]
1. `PILImageGrabDriver.get_live_state` L242 -> `CursorState` [CALL/CONDITIONAL]
1. `PILImageGrabDriver.get_live_state` L248 -> `LiveDisplayState` [CALL/CONDITIONAL]
1. `PILImageGrabDriver.shutdown` L275 -> `PILImageGrabDriver.close` [CALL/LIVE_WIRED]

Error path: 21 handler(s) degrade silently (lines 27, 40, 46, 49, 59, 72, 87, 110, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Physical Desktop Display Framebuffer Capture Driver owned by Runtime. Uses PIL ImageGrab with automatic fallback to native Windows GDI BitBlt.*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] Its 21 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 9 verified out-edge(s) and 15 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x13** at Runtime/drivers/screen/pil_driver.py:27, 40, 46, 59, 72, 49 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x8** at Runtime/drivers/screen/pil_driver.py:27, 40, 59, 72, 49, 87 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **NOT_IMPLEMENTED x1** at Runtime/drivers/screen/pil_driver.py:268 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x13 @ 27,40,46,59,72,49,87,110,131,192,207,232,262); SILENT_EXCEPT_PASS(x8 @ 27,40,59,72,49,87,110,192); NOT_IMPLEMENTED(x1 @ 268).
- Dead callables in this file: `PILImageGrabDriver.initialize` L114, `PILImageGrabDriver.capture` L195, `PILImageGrabDriver.get_display_profile` L218, `PILImageGrabDriver.get_live_state` L238, `PILImageGrabDriver.write` L267, `_attach_interactive_desktop_win32` L78.
- 4 conditional wire(s) fire only under feature/config guards: ScreenFrame, DisplayProfile, CursorState, LiveDisplayState.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/maintenance/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Cognitive Brain Engine Hardware Runtime Maintenance Package. Provides SleepSupervisor, SleepScheduler, SleepStateMachine, OrganSleepController, DeviceSleepManager, BackgroundEventQueue, SleepReportGen*

- Path: `Runtime/maintenance/__init__.py:1-26` (verified length 26 lines, 1038 bytes).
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

- [INFERRED] Stated intent: *Cognitive Brain Engine Hardware Runtime Maintenance Package. Provides SleepSupervisor, SleepScheduler, SleepStateMachine, OrganSleepController, DeviceSleepManager, BackgroundEventQueue, SleepReportGen*.
- [INFERRED] The file is a Runtime module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/maintenance/background_queue.py`

### Q1. WHAT IS IT?

- Path: `Runtime/maintenance/background_queue.py:1-41` (verified length 41 lines, 1456 bytes).
- Classes: `BackgroundEventQueue` L8-41 (bases: object, 4 methods).
- Owned state: instance attributes `BackgroundEventQueue.capacity` L14, `BackgroundEventQueue._queue` L15, `BackgroundEventQueue._lock` L16
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBackgroundEventQueue["BackgroundEventQueue (L8-41)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Buffers non-emergency incoming events received during Sleep states. Flushes buffered events to Perception upon waking up.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `BackgroundEventQueue.enqueue` L18, `BackgroundEventQueue.flush` L29, `BackgroundEventQueue.size` L39.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/maintenance/device_sleep.py`

### Q1. WHAT IS IT?

- Path: `Runtime/maintenance/device_sleep.py:1-44` (verified length 44 lines, 1908 bytes).
- Classes: `DeviceSleepManager` L8-44 (bases: object, 4 methods).
- Owned state: instance attributes `DeviceSleepManager._device_states` L14
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL DeviceSleepState` x2.

Evidence lines: `Runtime/maintenance/device_sleep.py:17 -> Runtime/lifecycle/sleep_models.py:DeviceSleepState`, `Runtime/maintenance/device_sleep.py:32 -> Runtime/lifecycle/sleep_models.py:DeviceSleepState`.

```mermaid
flowchart LR
  nDeviceSleepManager["DeviceSleepManager (L8-44)"]
  nDeviceSleepManager_register_device -->|"DeviceSleepState"| t_nDeviceSleepStateDeviceSleepState["DeviceSleepState @Runtime/lifecycle/sleep_models.py"]
  nDeviceSleepManager_set_device_sleep_state -->|"DeviceSleepState"| t_nDeviceSleepStateDeviceSleepState["DeviceSleepState @Runtime/lifecycle/sleep_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DeviceSleepManager.register_device` L17 -> `DeviceSleepState` [CALL/LIVE_WIRED]
1. `DeviceSleepManager.set_device_sleep_state` L32 -> `DeviceSleepState` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Tracks and manages multi-device body sleep states across distributed device endpoints. Allows tracking Phone in Sleep while Robot remains Awake.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DeviceSleepManager.register_device` L16, `DeviceSleepManager.set_device_sleep_state` L27, `DeviceSleepManager.get_all_device_states` L43.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/maintenance/organ_sleep.py`

### Q1. WHAT IS IT?

- Path: `Runtime/maintenance/organ_sleep.py:1-69` (verified length 69 lines, 2934 bytes).
- Classes: `OrganSleepController` L7-69 (bases: object, 4 methods).
- Owned state: instance attributes `OrganSleepController._configs` L12
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL OrganSleepConfig` x4.

Evidence lines: `Runtime/maintenance/organ_sleep.py:13 -> Runtime/lifecycle/sleep_models.py:OrganSleepConfig`, `Runtime/maintenance/organ_sleep.py:20 -> Runtime/lifecycle/sleep_models.py:OrganSleepConfig`, `Runtime/maintenance/organ_sleep.py:27 -> Runtime/lifecycle/sleep_models.py:OrganSleepConfig`, `Runtime/maintenance/organ_sleep.py:34 -> Runtime/lifecycle/sleep_models.py:OrganSleepConfig`.

```mermaid
flowchart LR
  nOrganSleepController["OrganSleepController (L7-69)"]
  nOrganSleepController___init__ -->|"OrganSleepConfig"| t_nOrganSleepConfigOrganSleepConfig["OrganSleepConfig @Runtime/lifecycle/sleep_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `OrganSleepController.__init__` L13 -> `OrganSleepConfig` [CALL/LIVE_WIRED]
1. `OrganSleepController.__init__` L20 -> `OrganSleepConfig` [CALL/LIVE_WIRED]
1. `OrganSleepController.__init__` L27 -> `OrganSleepConfig` [CALL/LIVE_WIRED]
1. `OrganSleepController.__init__` L34 -> `OrganSleepConfig` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages organ-specific sleep behaviors and emergency pass-through filters.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `OrganSleepController.get_organ_sleep_config` L43, `OrganSleepController.apply_organ_sleep_modes` L46, `OrganSleepController.wake_organs` L60.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/maintenance/report.py`

### Q1. WHAT IS IT?

- Path: `Runtime/maintenance/report.py:1-76` (verified length 76 lines, 3145 bytes).
- Classes: `SleepReportGenerator` L9-76 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL SleepReport` x1.

Evidence lines: `Runtime/maintenance/report.py:50 -> Runtime/lifecycle/sleep_models.py:SleepReport`.

```mermaid
flowchart LR
  nSleepReportGenerator["SleepReportGenerator (L9-76)"]
  nSleepReportGenerator_generate_report -->|"SleepReport"| t_nSleepReportSleepReport["SleepReport @Runtime/lifecycle/sleep_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SleepReportGenerator.generate_report` L50 -> `SleepReport` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Produces structured post-sleep telemetry reports.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SleepReportGenerator.generate_report` L13.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/maintenance/scheduler.py`

### Q1. WHAT IS IT?

- Path: `Runtime/maintenance/scheduler.py:1-88` (verified length 88 lines, 3356 bytes).
- Classes: `SleepScheduler` L8-88 (bases: object, 3 methods).
- Owned state: instance attributes `SleepScheduler.config` L14, `SleepScheduler.w_phys` L16, `SleepScheduler.w_ment` L17, `SleepScheduler.w_mem` L18, `SleepScheduler.w_lrn` L19, `SleepScheduler.w_temp` L20, `SleepScheduler.w_sched` L21, `SleepScheduler.w_emerg` L22
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL SleepScore` x1.

Evidence lines: `Runtime/maintenance/scheduler.py:54 -> Runtime/lifecycle/sleep_models.py:SleepScore`.

```mermaid
flowchart LR
  nSleepScheduler["SleepScheduler (L8-88)"]
  nSleepScheduler_calculate_sleep_score -->|"SleepScore"| t_nSleepScoreSleepScore["SleepScore @Runtime/lifecycle/sleep_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SleepScheduler.calculate_sleep_score` L54 -> `SleepScore` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Calculates composite SleepScore and Adaptive Sleep Duration based on physical fatigue, mental load, memory consolidation backlog, learning proposal queues, and thermal limits.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SleepScheduler.calculate_sleep_score` L24, `SleepScheduler.calculate_adaptive_sleep_duration` L66.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/maintenance/state_machine.py`

### Q1. WHAT IS IT?

- Path: `Runtime/maintenance/state_machine.py:1-78` (verified length 78 lines, 3387 bytes).
- Classes: `SleepStateMachine` L9-78 (bases: object, 4 methods).
- Owned state: instance attributes `SleepStateMachine._lock` L39, `SleepStateMachine._current_state` L40, `SleepStateMachine._last_transition_time` L41, `SleepStateMachine._state_durations` L42
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/runtime_forensic_engine.py` x5 (e.g. `SleepStateMachine.__init__`).

```mermaid
flowchart LR
  nSleepStateMachine["SleepStateMachine (L9-78)"]
  i_nRuntimeForensicEngine__verify_p10_sleep_and_wakeRuntime_tool["RuntimeForensicEngine._verify_p10_sleep_and_wake"] --> nRuntime_maintenance_state_machine_py
  i_nRuntimeForensicEngine__verify_p10_sleep_and_wakeRuntime_tool["RuntimeForensicEngine._verify_p10_sleep_and_wake"] --> nRuntime_maintenance_state_machine_py
  i_nRuntimeForensicEngine__verify_p10_sleep_and_wakeRuntime_tool["RuntimeForensicEngine._verify_p10_sleep_and_wake"] --> nRuntime_maintenance_state_machine_py
  i_nRuntimeForensicEngine__verify_p10_sleep_and_wakeRuntime_tool["RuntimeForensicEngine._verify_p10_sleep_and_wake"] --> nRuntime_maintenance_state_machine_py
  i_nRuntimeForensicEngine__verify_p10_sleep_and_wakeRuntime_tool["RuntimeForensicEngine._verify_p10_sleep_and_wake"] --> nRuntime_maintenance_state_machine_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages transitions across the 6 Sleep levels and enforces thread-safe isolation locks.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at Runtime/maintenance/state_machine.py:65, 77 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 65,77).
- Dead callables in this file: `SleepStateMachine.current_state` L45, `SleepStateMachine.get_state_durations_breakdown` L72.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/maintenance/supervisor.py`

### Q1. WHAT IS IT?

- Path: `Runtime/maintenance/supervisor.py:1-84` (verified length 84 lines, 3393 bytes).
- Classes: `SleepSupervisor` L8-84 (bases: object, 6 methods).
- Owned state: instance attributes `SleepSupervisor.config` L14, `SleepSupervisor._user_interacting` L15, `SleepSupervisor._active_meeting` L16, `SleepSupervisor._emergency_active` L17, `SleepSupervisor._pending_high_priority_tasks` L18
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL SleepPermissionResult` x5.

Evidence lines: `Runtime/maintenance/supervisor.py:41 -> Runtime/lifecycle/sleep_models.py:SleepPermissionResult`, `Runtime/maintenance/supervisor.py:51 -> Runtime/lifecycle/sleep_models.py:SleepPermissionResult`, `Runtime/maintenance/supervisor.py:60 -> Runtime/lifecycle/sleep_models.py:SleepPermissionResult`, `Runtime/maintenance/supervisor.py:72 -> Runtime/lifecycle/sleep_models.py:SleepPermissionResult`, `Runtime/maintenance/supervisor.py:79 -> Runtime/lifecycle/sleep_models.py:SleepPermissionResult`.

```mermaid
flowchart LR
  nSleepSupervisor["SleepSupervisor (L8-84)"]
  nSleepSupervisor_can_sleep -->|"SleepPermissionResult"| t_nSleepPermissionResultSleepPermissionResult["SleepPermissionResult @Runtime/lifecycle/sleep_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SleepSupervisor.can_sleep` L41 -> `SleepPermissionResult` [CALL/LIVE_WIRED]
1. `SleepSupervisor.can_sleep` L51 -> `SleepPermissionResult` [CALL/LIVE_WIRED]
1. `SleepSupervisor.can_sleep` L60 -> `SleepPermissionResult` [CALL/LIVE_WIRED]
1. `SleepSupervisor.can_sleep` L72 -> `SleepPermissionResult` [CALL/LIVE_WIRED]
1. `SleepSupervisor.can_sleep` L79 -> `SleepPermissionResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Independent inhibitory guard protecting the Brain against dangerous or inappropriate sleep. Determines whether sleep is permitted, delayed, or denied.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SleepSupervisor.set_user_interaction_state` L20, `SleepSupervisor.set_meeting_state` L23, `SleepSupervisor.set_emergency_state` L26, `SleepSupervisor.set_pending_tasks_count` L29, `SleepSupervisor.can_sleep` L32.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/maintenance/wake_protocol.py`

### Q1. WHAT IS IT?

- Path: `Runtime/maintenance/wake_protocol.py:1-85` (verified length 85 lines, 3680 bytes).
- Classes: `WakeProtocol` L8-85 (bases: object, 3 methods).
- Owned state: instance attributes `WakeProtocol.executive` L27, `WakeProtocol.identity_system` L28, `WakeProtocol.world_model` L29, `WakeProtocol.goal_system` L30, `WakeProtocol.organ_controller` L31, `WakeProtocol.background_queue` L32
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/runtime_forensic_engine.py` x4 (e.g. `WakeProtocol.__init__`).

```mermaid
flowchart LR
  nWakeProtocol["WakeProtocol (L8-85)"]
  i_nRuntimeForensicEngine__verify_p10_sleep_and_wakeRuntime_tool["RuntimeForensicEngine._verify_p10_sleep_and_wake"] --> nRuntime_maintenance_wake_protocol_py
  i_nRuntimeForensicEngine__verify_p10_sleep_and_wakeRuntime_tool["RuntimeForensicEngine._verify_p10_sleep_and_wake"] --> nRuntime_maintenance_wake_protocol_py
  i_nRuntimeForensicEngine__verify_p10_sleep_and_wakeRuntime_tool["RuntimeForensicEngine._verify_p10_sleep_and_wake"] --> nRuntime_maintenance_wake_protocol_py
  i_nRuntimeForensicEngine__verify_p10_sleep_and_wakeRuntime_tool["RuntimeForensicEngine._verify_p10_sleep_and_wake"] --> nRuntime_maintenance_wake_protocol_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Executes 5-stage deterministic arousal and emergency interrupts (<50ms). Stages: 1*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/managers/adapter_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/managers/adapter_manager.py:1-26` (verified length 26 lines, 1059 bytes).
- Classes: `AdapterManager` L7-26 (bases: object, 2 methods).
- Owned state: instance attributes `AdapterManager.context` L13
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1.

Evidence lines: `Runtime/managers/adapter_manager.py:13 -> Runtime/core/context.py:RuntimeContext.get_instance`.

```mermaid
flowchart LR
  nAdapterManager["AdapterManager (L7-26)"]
  nAdapterManager___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AdapterManager.__init__` L13 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *AdapterManager wraps raw driver interfaces inside normalized adapters, coordinating the binding mappings as defined in managers/adapter_manager.md specification.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AdapterManager.bind_adapter` L15.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/managers/body_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/managers/body_manager.py:1-81` (verified length 81 lines, 3652 bytes).
- Classes: `BodyManager` L8-80 (bases: object, 5 methods).
- Owned state: instance attributes `BodyManager.context` L14, `BodyManager._bodies` L15, `BodyManager.body_cache` L16
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_device_validation.py` x3 (e.g. `BodyManager.list_bodies`); `Runtime/core/bootstrap.py` x2 (e.g. `BodyManager`); `Runtime/core/device_manager.py` x2 (e.g. `BodyManager`); `Runtime/tools/runtime_forensic_engine.py` x2 (e.g. `BodyManager`); `Connector/verification/connector_architecture_validation.py` x1 (e.g. `BodyManager.get_body`); `Connector/verification/connector_multi_body_validation.py` x1 (e.g. `BodyManager.get_body`); `Connector/verification/connector_thread_safety_validation.py` x1 (e.g. `BodyManager.list_bodies`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1; `CALL LaptopBody.__init__` x1; `CALL BaseBody.__init__` x1.

Evidence lines: `Runtime/managers/body_manager.py:14 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/managers/body_manager.py:48 -> Runtime/bodies/laptop_body.py:LaptopBody.__init__`, `Runtime/managers/body_manager.py:50 -> Runtime/bodies/base_body.py:BaseBody.__init__`.

```mermaid
flowchart LR
  nBodyManager["BodyManager (L8-80)"]
  nBodyManager___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nBodyManager_instantiate_body -->|"__init__"| t_nLaptopBodyLaptopBody___init__["LaptopBody.__init__ @Runtime/bodies/laptop_body.py"]
  nBodyManager_instantiate_body -->|"__init__"| t_nBaseBodyBaseBody___init__["BaseBody.__init__ @Runtime/bodies/base_body.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_240____Runtime_ma["bootstrap_runtime"] --> nRuntime_managers_body_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_241____Runtime_ma["bootstrap_runtime"] --> nRuntime_managers_body_manager_py
  i_nDeviceManager_bootstrap_all_available_devicesRuntime_core_de["DeviceManager.bootstrap_all_available_devices"] --> nRuntime_managers_body_manager_py
  i_nDeviceManager_bootstrap_all_available_devicesRuntime_core_de["DeviceManager.bootstrap_all_available_devices"] --> nRuntime_managers_body_manager_py
  i_nRuntimeForensicEngine__verify_p5_bodies_and_organsRuntime_to["RuntimeForensicEngine._verify_p5_bodies_and_organs"] --> nRuntime_managers_body_manager_py
  i_nRuntimeForensicEngine__verify_p5_bodies_and_organsRuntime_to["RuntimeForensicEngine._verify_p5_bodies_and_organs"] --> nRuntime_managers_body_manager_py
  i_nConnectorArchitectureValidation_runConnector_verification_co["ConnectorArchitectureValidation.run"] --> nRuntime_managers_body_manager_py
  i_nConnectorDeviceValidation_runConnector_verification_connecto["ConnectorDeviceValidation.run"] --> nRuntime_managers_body_manager_py
  i_nConnectorDeviceValidation_runConnector_verification_connecto["ConnectorDeviceValidation.run"] --> nRuntime_managers_body_manager_py
  i_nConnectorDeviceValidation_runConnector_verification_connecto["ConnectorDeviceValidation.run"] --> nRuntime_managers_body_manager_py
  i_nConnectorMultiBodyValidation_worker_bodyConnector_verificati["ConnectorMultiBodyValidation.worker_body"] --> nRuntime_managers_body_manager_py
  i_nConnectorThreadSafetyValidation_body_writer_threadConnector_["ConnectorThreadSafetyValidation.body_writer_thread"] --> nRuntime_managers_body_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BodyManager.__init__` L14 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `BodyManager.instantiate_body` L48 -> `LaptopBody.__init__` [CALL/LIVE_WIRED]
1. `BodyManager.instantiate_body` L50 -> `BaseBody.__init__` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 42)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *BodyManager coordinates the instantiation and registration of the logical Body structures representing the client device as defined in managers/body_manager.md specification.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/managers/body_manager.py:42 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 42).
- Dead callables in this file: `BodyManager.get_body_capabilities` L74.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/managers/organ_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/managers/organ_manager.py:1-62` (verified length 62 lines, 2579 bytes).
- Classes: `OrganManager` L8-62 (bases: object, 4 methods).
- Owned state: instance attributes `OrganManager.context` L14, `OrganManager.organ_statuses` L15
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/runtime_forensic_engine.py` x4 (e.g. `OrganManager.__init__`); `Runtime/core/bootstrap.py` x3 (e.g. `OrganManager.__init__`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1.

Evidence lines: `Runtime/managers/organ_manager.py:14 -> Runtime/core/context.py:RuntimeContext.get_instance`.

```mermaid
flowchart LR
  nOrganManager["OrganManager (L8-62)"]
  nOrganManager___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_524____Runtime_ma["bootstrap_runtime"] --> nRuntime_managers_organ_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_524____Runtime_ma["bootstrap_runtime"] --> nRuntime_managers_organ_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_525____Runtime_ma["bootstrap_runtime"] --> nRuntime_managers_organ_manager_py
  i_nRuntimeForensicEngine__verify_p5_bodies_and_organsRuntime_to["RuntimeForensicEngine._verify_p5_bodies_and_organs"] --> nRuntime_managers_organ_manager_py
  i_nRuntimeForensicEngine__verify_p5_bodies_and_organsRuntime_to["RuntimeForensicEngine._verify_p5_bodies_and_organs"] --> nRuntime_managers_organ_manager_py
  i_nRuntimeForensicEngine__verify_p5_bodies_and_organsRuntime_to["RuntimeForensicEngine._verify_p5_bodies_and_organs"] --> nRuntime_managers_organ_manager_py
  i_nRuntimeForensicEngine__verify_p5_bodies_and_organsRuntime_to["RuntimeForensicEngine._verify_p5_bodies_and_organs"] --> nRuntime_managers_organ_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `OrganManager.__init__` L14 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *OrganManager coordinates the lifecycle and registration of local sensory organs (Eye, Ear, Mouth, Hand) as defined in managers/organ_manager.md specification.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `OrganManager.set_organ_status` L58.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/network/ws_server.py`

### Q1. WHAT IS IT?

Module docstring: *==========================================================================  COGNITIVE BRAIN ENGINE — PRODUCTION ENCRYPTED WEBSOCKET NETWORK GATEWAY ====================================================*

- Path: `Runtime/network/ws_server.py:1-1219` (verified length 1219 lines, 52815 bytes).
- Module functions: `_set_session_aes_key()` L77, `_get_session_aes_key()` L82, `_clear_session_aes_key()` L87, `send_secure_ws()` L93, `decrypt_incoming()` L106, `_resolve_api_keys_path()` L118, `handle_get_api_keys()` L133, `handle_api_keys_update()` L151, `handle_message()` L235, `handshake()` L250, `_recv_exact()` L294, `decode_frame()` L305, `send_ws_message()` L348, `broadcast()` L371.
- Owned state: module-level definitions only (0 classes, 27 functions)
- Concurrency evidence: SLEEP, WHILE_TRUE, WHILE_TRUE_LOOP
- In-edges: 57, out-edges: 84.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/network/ws_server.py` x54 (e.g. `_get_session_aes_key`); `systems/executive/connector_device_adapter.py` x2 (e.g. `get_active_remote_motor_device_id`); `run_ultron.py` x1 (e.g. `stop_websocket_server`).

Outgoing callees/channels: `CALL send_secure_ws` x20; `CALL RuntimeContext.get_instance` x6; `CALL _recv_exact` x5; `CALL broadcast` x4; `CALL send_ws_message` x3; `CALL _get_session_aes_key` x2; `CALL _resolve_api_keys_path` x2; `CALL decrypt_incoming` x2; `CALL handle_api_keys_update` x2; `CALL handle_get_api_keys` x2; `IPC_RECV socket.recv` x2; `IPC_SEND socket.sendall` x2.

Evidence lines: `Runtime/network/ws_server.py:94 -> Runtime/network/ws_server.py:_get_session_aes_key`, `Runtime/network/ws_server.py:97 -> Runtime/protocol/protocol_handler.py:ProtocolHandler.encrypt_payload`, `Runtime/network/ws_server.py:99 -> Runtime/network/ws_server.py:send_ws_message`, `Runtime/network/ws_server.py:103 -> Runtime/network/ws_server.py:send_ws_message`, `Runtime/network/ws_server.py:110 -> Runtime/network/ws_server.py:_get_session_aes_key`, `Runtime/network/ws_server.py:112 -> Runtime/protocol/protocol_handler.py:ProtocolHandler.decrypt_payload`, `Runtime/network/ws_server.py:136 -> Runtime/network/ws_server.py:_resolve_api_keys_path`, `Runtime/network/ws_server.py:142 -> Runtime/network/ws_server.py:send_secure_ws`.

Event subscriptions: `chat` L1124, `speech` L1125, `telemetry` L1126, `vitals` L1127.

```mermaid
flowchart LR
  n_set_session_aes_key(["_set_session_aes_key() L77"])
  n_get_session_aes_key(["_get_session_aes_key() L82"])
  n_clear_session_aes_key(["_clear_session_aes_key() L87"])
  nsend_secure_ws(["send_secure_ws() L93"])
  ndecrypt_incoming(["decrypt_incoming() L106"])
  n_resolve_api_keys_path(["_resolve_api_keys_path() L118"])
  nhandle_get_api_keys(["handle_get_api_keys() L133"])
  nhandle_api_keys_update(["handle_api_keys_update() L151"])
  nhandle_message(["handle_message() L235"])
  nhandshake(["handshake() L250"])
  n_recv_exact(["_recv_exact() L294"])
  ndecode_frame(["decode_frame() L305"])
  nsend_ws_message(["send_ws_message() L348"])
  nbroadcast(["broadcast() L371"])
  nsend_secure_ws -->|"_get_session_aes_key"| t_n_get_session_aes_key_get_session_aes_key["_get_session_aes_key @Runtime/network/ws_server.py"]
  nsend_secure_ws -.->|"encrypt_payload"| t_nProtocolHandlerProtocolHandler_encrypt_payload["ProtocolHandler.encrypt_payload @Runtime/protocol/protocol_handler.py"]
  nsend_secure_ws -.->|"send_ws_message"| t_nsend_ws_messagesend_ws_message["send_ws_message @Runtime/network/ws_server.py"]
  ndecrypt_incoming -.->|"_get_session_aes_key"| t_n_get_session_aes_key_get_session_aes_key["_get_session_aes_key @Runtime/network/ws_server.py"]
  ndecrypt_incoming -.->|"decrypt_payload"| t_nProtocolHandlerProtocolHandler_decrypt_payload["ProtocolHandler.decrypt_payload @Runtime/protocol/protocol_handler.py"]
  nhandle_get_api_keys -.->|"_resolve_api_keys_path"| t_n_resolve_api_keys_path_resolve_api_keys_path["_resolve_api_keys_path @Runtime/network/ws_server.py"]
  nhandle_get_api_keys -.->|"send_secure_ws"| t_nsend_secure_wssend_secure_ws["send_secure_ws @Runtime/network/ws_server.py"]
  nhandle_api_keys_update -.->|"__init__"| t_nCreatorAuthenticatorCreatorAuthenticator___init__["CreatorAuthenticator.__init__ @systems/identity/core/creator_authenticator.py"]
  nhandle_api_keys_update -.->|"CreatorAuthenticator"| t_nCreatorAuthenticatorCreatorAuthenticator["CreatorAuthenticator @systems/identity/core/creator_authenticator.py"]
  nhandle_api_keys_update -->|"send_secure_ws"| t_nsend_secure_wssend_secure_ws["send_secure_ws @Runtime/network/ws_server.py"]
  nhandle_api_keys_update -.->|"_resolve_api_keys_path"| t_n_resolve_api_keys_path_resolve_api_keys_path["_resolve_api_keys_path @Runtime/network/ws_server.py"]
  nhandle_message -->|"decrypt_incoming"| t_ndecrypt_incomingdecrypt_incoming["decrypt_incoming @Runtime/network/ws_server.py"]
  nhandle_message -->|"handle_api_keys_update"| t_nhandle_api_keys_updatehandle_api_keys_update["handle_api_keys_update @Runtime/network/ws_server.py"]
  nhandle_message -->|"handle_get_api_keys"| t_nhandle_get_api_keyshandle_get_api_keys["handle_get_api_keys @Runtime/network/ws_server.py"]
  nhandshake -.->|"IPC_RECV"| t_nsocketsocket_recv[["socket.recv"]]
  nhandshake -.->|"IPC_SEND"| t_nsocketsocket_sendall[["socket.sendall"]]
  n_recv_exact -->|"IPC_RECV"| t_nsocketsocket_recv[["socket.recv"]]
  ndecode_frame -.->|"_recv_exact"| t_n_recv_exact_recv_exact["_recv_exact @Runtime/network/ws_server.py"]
  nsend_ws_message -.->|"IPC_SEND"| t_nsocketsocket_sendall[["socket.sendall"]]
  nbroadcast -.->|"send_ws_message"| t_nsend_ws_messagesend_ws_message["send_ws_message @Runtime/network/ws_server.py"]
  nbroadcast -->|"_clear_session_aes_key"| t_n_clear_session_aes_key_clear_session_aes_key["_clear_session_aes_key @Runtime/network/ws_server.py"]
  n_register_device_in_runtime -.->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  n_register_device_in_runtime -.->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  n_register_device_in_runtime -.->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  n_register_device_in_runtime -.->|"create_adapter"| t_nAdapterFactoryAdapterFactory_create_adapter["AdapterFactory.create_adapter @Runtime/core/adapters/adapter_factory.py"]
  n_register_device_in_runtime -.->|"__init__"| t_nAndroidBodyAndroidBody___init__["AndroidBody.__init__ @Runtime/bodies/android_body.py"]
  n_register_device_in_runtime -.->|"AndroidBody"| t_nAndroidBodyAndroidBody["AndroidBody @Runtime/bodies/android_body.py"]
  n_register_device_in_runtime -.->|"__init__"| t_nLaptopBodyLaptopBody___init__["LaptopBody.__init__ @Runtime/bodies/laptop_body.py"]
  n_register_device_in_runtime -.->|"LaptopBody"| t_nLaptopBodyLaptopBody["LaptopBody @Runtime/bodies/laptop_body.py"]
  n_unregister_device_from_runtime -.->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  n_remote_frame_worker_loop -.->|"_route_remote_screen_frame"| t_n_route_remote_screen_frame_route_remote_screen_frame["_route_remote_screen_frame @Runtime/network/ws_server.py"]
  n_get_remote_eye_organ -.->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  n_get_remote_eye_organ -.->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  n_get_remote_eye_organ -.->|"initialize"| t_nEyeEye_initialize["Eye.initialize @Runtime/organs/eye/system.py"]
  n_route_remote_screen_frame -->|"_get_remote_eye_organ"| t_n_get_remote_eye_organ_get_remote_eye_organ["_get_remote_eye_organ @Runtime/network/ws_server.py"]
  n_route_remote_screen_frame -.->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  n_route_remote_screen_frame -.->|"SensorTimeSync"| t_nSensorTimeSyncSensorTimeSync["SensorTimeSync @models/cycle_models.py"]
  n_route_remote_screen_frame -.->|"SensorMetadata"| t_nSensorMetadataSensorMetadata["SensorMetadata @models/cycle_models.py"]
  n_route_remote_screen_frame -.->|"SensorCapabilities"| t_nSensorCapabilitiesSensorCapabilities["SensorCapabilities @models/cycle_models.py"]
  n_route_remote_screen_frame -.->|"get_instance"| t_nConnectorEventBusConnectorEventBus_get_instance["ConnectorEventBus.get_instance @Connector/connector_event_bus.py"]
  nhandle_client -->|"handshake"| t_nhandshakehandshake["handshake @Runtime/network/ws_server.py"]
  nhandle_client -->|"send_secure_ws"| t_nsend_secure_wssend_secure_ws["send_secure_ws @Runtime/network/ws_server.py"]
  nhandle_client -->|"decode_frame"| t_ndecode_framedecode_frame["decode_frame @Runtime/network/ws_server.py"]
  nhandle_client -.->|"decrypt_incoming"| t_ndecrypt_incomingdecrypt_incoming["decrypt_incoming @Runtime/network/ws_server.py"]
  nhandle_client -.->|"_register_device_in_runtime"| t_n_register_device_in_runtime_register_device_in_runtime["_register_device_in_runtime @Runtime/network/ws_server.py"]
  nhandle_client -.->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nhandle_client -.->|"_route_remote_screen_frame"| t_n_route_remote_screen_frame_route_remote_screen_frame["_route_remote_screen_frame @Runtime/network/ws_server.py"]
  nhandle_client -.->|"_enqueue_remote_screen_frame"| t_n_enqueue_remote_screen_frame_enqueue_remote_screen_frame["_enqueue_remote_screen_frame @Runtime/network/ws_server.py"]
  nhandle_client -.->|"handle_get_api_keys"| t_nhandle_get_api_keyshandle_get_api_keys["handle_get_api_keys @Runtime/network/ws_server.py"]
  nhandle_client -.->|"handle_api_keys_update"| t_nhandle_api_keys_updatehandle_api_keys_update["handle_api_keys_update @Runtime/network/ws_server.py"]
  nhandle_client -->|"_unregister_device_from_runtime"| t_n_unregister_device_from_runtime_unregister_device_from_runti["_unregister_device_from_runtime @Runtime/network/ws_server.py"]
  nhandle_client -->|"_clear_session_aes_key"| t_n_clear_session_aes_key_clear_session_aes_key["_clear_session_aes_key @Runtime/network/ws_server.py"]
  nsend_to_device -.->|"send_secure_ws"| t_nsend_secure_wssend_secure_ws["send_secure_ws @Runtime/network/ws_server.py"]
  ndispatch_remote_command -.->|"send_to_device"| t_nsend_to_devicesend_to_device["send_to_device @Runtime/network/ws_server.py"]
  n_setup_connector_eventbus_bridge -.->|"get_instance"| t_nConnectorEventBusConnectorEventBus_get_instance["ConnectorEventBus.get_instance @Connector/connector_event_bus.py"]
  n_on_connector_event -.->|"broadcast"| t_nbroadcastbroadcast["broadcast @Runtime/network/ws_server.py"]
  i_nUltronRuntime_shutdownrun_ultron_py_567____Runtime_network_w["UltronRuntime.shutdown"] --> nRuntime_network_ws_server_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nRuntime_network_ws_server_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nRuntime_network_ws_server_py
  i_nsend_secure_wsRuntime_network_ws_server_py_94____Runtime_net["send_secure_ws"] --> nsend_secure_ws
  i_nsend_secure_wsRuntime_network_ws_server_py_99____Runtime_net["send_secure_ws"] --> nsend_secure_ws
  i_nsend_secure_wsRuntime_network_ws_server_py_103____Runtime_ne["send_secure_ws"] --> nsend_secure_ws
  i_ndecrypt_incomingRuntime_network_ws_server_py_110____Runtime_["decrypt_incoming"] --> ndecrypt_incoming
  i_nhandle_get_api_keysRuntime_network_ws_server_py_136____Runti["handle_get_api_keys"] --> nhandle_get_api_keys
  i_nhandle_get_api_keysRuntime_network_ws_server_py_142____Runti["handle_get_api_keys"] --> nhandle_get_api_keys
  i_nhandle_get_api_keysRuntime_network_ws_server_py_148____Runti["handle_get_api_keys"] --> nhandle_get_api_keys
  i_nhandle_api_keys_updateRuntime_network_ws_server_py_191____Ru["handle_api_keys_update"] --> nhandle_api_keys_update
  i_nhandle_api_keys_updateRuntime_network_ws_server_py_201____Ru["handle_api_keys_update"] --> nhandle_api_keys_update
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `send_secure_ws` L94 -> `_get_session_aes_key` [CALL/LIVE_WIRED]
1. `send_secure_ws` L97 -> `ProtocolHandler.encrypt_payload` [CALL/CONDITIONAL]
1. `send_secure_ws` L99 -> `send_ws_message` [CALL/CONDITIONAL]
1. `send_secure_ws` L103 -> `send_ws_message` [CALL/LIVE_WIRED]
1. `decrypt_incoming` L110 -> `_get_session_aes_key` [CALL/CONDITIONAL]
1. `decrypt_incoming` L112 -> `ProtocolHandler.decrypt_payload` [CALL/CONDITIONAL]
1. `handle_get_api_keys` L136 -> `_resolve_api_keys_path` [CALL/CONDITIONAL]
1. `handle_get_api_keys` L142 -> `send_secure_ws` [CALL/CONDITIONAL]
1. `handle_get_api_keys` L148 -> `send_secure_ws` [CALL/CONDITIONAL]
1. `handle_api_keys_update` L171 -> `CreatorAuthenticator.__init__` [CALL/CONDITIONAL]
1. `handle_api_keys_update` L171 -> `CreatorAuthenticator` [CALL/CONDITIONAL]
1. `handle_api_keys_update` L191 -> `send_secure_ws` [CALL/LIVE_WIRED]
1. `handle_api_keys_update` L201 -> `_resolve_api_keys_path` [CALL/CONDITIONAL]
1. `handle_api_keys_update` L220 -> `send_secure_ws` [CALL/CONDITIONAL]

Error path: 60 handler(s) degrade silently (lines 101, 114, 147, 177, 217, 230, 289, 344, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *==========================================================================  COGNITIVE BRAIN ENGINE — PRODUCTION ENCRYPTED WEBSOCKET NETWORK GATEWAY ====================================================*.
- [INFERRED] The file is a Runtime module wired through 25 in-scope import(s).
- [INFERRED] Its 60 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 84 verified out-edge(s) and 57 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x41** at Runtime/network/ws_server.py:101, 114, 147, 230, 177, 289 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x12** at Runtime/network/ws_server.py:217, 367, 602, 1007, 709, 1074 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x7** at Runtime/network/ws_server.py:114, 230, 289, 344, 501, 566 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **WHILE_TRUE x3** at Runtime/network/ws_server.py:528, 530, 723 — unbounded loop (Law 4 / 05 §3.4)
- **WHILE_TRUE_LOOP x3** at Runtime/network/ws_server.py:528, 530, 723 — unbounded loop inside a function (canon)
- **DEFAULT_ZERO x2** at Runtime/network/ws_server.py:797, 799 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SLEEP x1** at Runtime/network/ws_server.py:1175 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x41 @ 101,114,147,230,177,289,344,367,377,501,480,493,515,540,566,584,602,690,629,1007); SILENT_EXCEPT_PASS(x12 @ 217,367,602,1007,709,1074,1140,1147,1216,1167,1197,1197); SWALLOWED_RETURN_DEFAULT(x7 @ 114,230,289,344,501,566,1032); WHILE_TRUE(x3 @ 528,530,723); WHILE_TRUE_LOOP(x3 @ 528,530,723); DEFAULT_ZERO(x2 @ 797,799); SLEEP(x1 @ 1175).
- Dead callables in this file: `_set_session_aes_key` L77, `handle_message` L235, `_remote_frame_worker_loop` L526, `handle_client` L699, `start_websocket_server` L1153.
- 69 conditional wire(s) fire only under feature/config guards: ProtocolHandler.encrypt_payload, send_ws_message, _get_session_aes_key, ProtocolHandler.decrypt_payload, _resolve_api_keys_path.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/platform/android_api.py`

### Q1. WHAT IS IT?

- Path: `Runtime/platform/android_api.py:1-121` (verified length 121 lines, 5856 bytes).
- Classes: `AndroidAPI` L21-121 (bases: object, 7 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/drivers/android_driver.py` x4 (e.g. `AndroidAPI.query_motherboard_hardware_signature`).

```mermaid
flowchart LR
  nAndroidAPI["AndroidAPI (L21-121)"]
  i_nAndroidDriver_openRuntime_drivers_android_driver_py_39____Ru["AndroidDriver.open"] --> nRuntime_platform_android_api_py
  i_nAndroidDriver_execute_financial_stealth_preflightRuntime_dri["AndroidDriver.execute_financial_stealth_preflight"] --> nRuntime_platform_android_api_py
  i_nAndroidDriver_pull_sensory_telemetryRuntime_drivers_android_["AndroidDriver.pull_sensory_telemetry"] --> nRuntime_platform_android_api_py
  i_nAndroidDriver_synchronize_telemetry_cacheRuntime_drivers_and["AndroidDriver.synchronize_telemetry_cache"] --> nRuntime_platform_android_api_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (lines 52, 71)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Production Platform API bridge for Android devices in Cognitive Brain Engine. Features customized Universe-aligned API signatures with backward-compatible aliases. Implements Reality Preservation Prin*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/platform/android_api.py:52, 71 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 52,71).
- Dead callables in this file: `AndroidAPI.inspect_sandbox_stealth_state` L57, `AndroidAPI.audit_sensory_optics_auth` L76, `AndroidAPI.audit_sensory_acoustics_auth` L83, `AndroidAPI.audit_sensory_navigation_auth` L90.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/platform/docker_api.py`

### Q1. WHAT IS IT?

- Path: `Runtime/platform/docker_api.py:1-28` (verified length 28 lines, 1031 bytes).
- Classes: `DockerAPI` L4-28 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x2 (e.g. `DockerAPI.check_camera_permission`); `Runtime/runtime_verification/test_reality_preservation.py` x1 (e.g. `DockerAPI.get_motherboard_uuid`).

```mermaid
flowchart LR
  nDockerAPI["DockerAPI (L4-28)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_281____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_docker_api_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_282____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_docker_api_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_platform_docker_api_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (line 16)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at Runtime/platform/docker_api.py:16 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at Runtime/platform/docker_api.py:16 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 16); BROAD_EXCEPT(x1 @ 16).

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/platform/ios_api.py`

### Q1. WHAT IS IT?

- Path: `Runtime/platform/ios_api.py:1-17` (verified length 17 lines, 513 bytes).
- Classes: `IOSAPI` L3-17 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x2 (e.g. `IOSAPI.check_camera_permission`); `Runtime/runtime_verification/test_reality_preservation.py` x1 (e.g. `IOSAPI.get_motherboard_uuid`).

```mermaid
flowchart LR
  nIOSAPI["IOSAPI (L3-17)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_277____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_ios_api_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_278____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_ios_api_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_platform_ios_api_py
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

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/platform/linux_api.py`

### Q1. WHAT IS IT?

- Path: `Runtime/platform/linux_api.py:1-31` (verified length 31 lines, 1169 bytes).
- Classes: `LinuxAPI` L4-31 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x2 (e.g. `LinuxAPI.check_camera_permission`).

```mermaid
flowchart LR
  nLinuxAPI["LinuxAPI (L4-31)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_265____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_linux_api_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_266____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_linux_api_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (line 13)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at Runtime/platform/linux_api.py:13 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at Runtime/platform/linux_api.py:13 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 13); BROAD_EXCEPT(x1 @ 13).
- Dead callables in this file: `LinuxAPI.get_motherboard_uuid` L6.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/platform/macos_api.py`

### Q1. WHAT IS IT?

- Path: `Runtime/platform/macos_api.py:1-26` (verified length 26 lines, 844 bytes).
- Classes: `MacOSAPI` L5-26 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x2 (e.g. `MacOSAPI.check_camera_permission`); `Runtime/runtime_verification/test_reality_preservation.py` x1 (e.g. `MacOSAPI.get_motherboard_uuid`).

```mermaid
flowchart LR
  nMacOSAPI["MacOSAPI (L5-26)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_269____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_macos_api_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_270____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_macos_api_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_platform_macos_api_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (line 14)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **SHELL_TRUE x1** at Runtime/platform/macos_api.py:11 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))
- **SILENT_EXCEPT_PASS x1** at Runtime/platform/macos_api.py:14 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at Runtime/platform/macos_api.py:14 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SHELL_TRUE(x1 @ 11); SILENT_EXCEPT_PASS(x1 @ 14); BROAD_EXCEPT(x1 @ 14).

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/platform/ros_api.py`

### Q1. WHAT IS IT?

- Path: `Runtime/platform/ros_api.py:1-19` (verified length 19 lines, 641 bytes).
- Classes: `RosAPI` L4-19 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x2 (e.g. `RosAPI.check_camera_permission`); `Runtime/runtime_verification/test_reality_preservation.py` x1 (e.g. `RosAPI.get_motherboard_uuid`).

```mermaid
flowchart LR
  nRosAPI["RosAPI (L4-19)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_285____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_ros_api_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_286____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_ros_api_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_platform_ros_api_py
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

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/platform/windows_api.py`

### Q1. WHAT IS IT?

- Path: `Runtime/platform/windows_api.py:1-56` (verified length 56 lines, 2161 bytes).
- Classes: `WindowsAPI` L6-56 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x2 (e.g. `WindowsAPI.check_camera_permission`); `Runtime/runtime_verification/test_reality_preservation.py` x1 (e.g. `WindowsAPI.get_motherboard_uuid`).

```mermaid
flowchart LR
  nWindowsAPI["WindowsAPI (L6-56)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_261____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_windows_api_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_262____Runtime_pl["bootstrap_runtime"] --> nRuntime_platform_windows_api_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_platform_windows_api_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 7 handler(s) degrade silently (lines 17, 28, 42, 55)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at Runtime/platform/windows_api.py:28, 17, 42, 55 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SHELL_TRUE x2** at Runtime/platform/windows_api.py:14, 20 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))
- **SWALLOWED_RETURN_DEFAULT x2** at Runtime/platform/windows_api.py:42, 55 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **SILENT_EXCEPT_PASS x1** at Runtime/platform/windows_api.py:28 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 28,17,42,55); SHELL_TRUE(x2 @ 14,20); SWALLOWED_RETURN_DEFAULT(x2 @ 42,55); SILENT_EXCEPT_PASS(x1 @ 28).

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/protocol/protocol_handler.py`

### Q1. WHAT IS IT?

- Path: `Runtime/protocol/protocol_handler.py:1-145` (verified length 145 lines, 5958 bytes).
- Classes: `ProtocolHandler` L9-145 (bases: object, 6 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 14, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/runtime_forensic_engine.py` x6 (e.g. `ProtocolHandler.generate_key_pair`); `Runtime/core/bootstrap.py` x5 (e.g. `ProtocolHandler.validate_payload`); `Runtime/network/ws_server.py` x2 (e.g. `ProtocolHandler.encrypt_payload`); `Runtime/protocol/protocol_handler.py` x1 (e.g. `ProtocolHandler._validate_against_schema`).

Outgoing callees/channels: `CALL ProtocolHandler._validate_against_schema` x1.

Evidence lines: `Runtime/protocol/protocol_handler.py:98 -> Runtime/protocol/protocol_handler.py:ProtocolHandler._validate_against_schema`.

```mermaid
flowchart LR
  nProtocolHandler["ProtocolHandler (L9-145)"]
  nProtocolHandler_validate_payload -->|"_validate_against_schema"| t_nProtocolHandlerProtocolHandler__validate_against_schema["ProtocolHandler._validate_against_schema @Runtime/protocol/protocol_handler.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_575____Runtime_pr["bootstrap_runtime"] --> nRuntime_protocol_protocol_handler_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_591____Runtime_pr["bootstrap_runtime"] --> nRuntime_protocol_protocol_handler_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_595____Runtime_pr["bootstrap_runtime"] --> nRuntime_protocol_protocol_handler_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_598____Runtime_pr["bootstrap_runtime"] --> nRuntime_protocol_protocol_handler_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_624____Runtime_pr["bootstrap_runtime"] --> nRuntime_protocol_protocol_handler_py
  i_nsend_secure_wsRuntime_network_ws_server_py_97____Runtime_pro["send_secure_ws"] --> nRuntime_protocol_protocol_handler_py
  i_ndecrypt_incomingRuntime_network_ws_server_py_112____Runtime_["decrypt_incoming"] --> nRuntime_protocol_protocol_handler_py
  i_nProtocolHandler_validate_payloadRuntime_protocol_protocol_ha["ProtocolHandler.validate_payload"] --> nRuntime_protocol_protocol_handler_py
  i_nRuntimeForensicEngine__verify_p6_protocol_and_cryptoRuntime_["RuntimeForensicEngine._verify_p6_protocol_and_crypto"] --> nRuntime_protocol_protocol_handler_py
  i_nRuntimeForensicEngine__verify_p6_protocol_and_cryptoRuntime_["RuntimeForensicEngine._verify_p6_protocol_and_crypto"] --> nRuntime_protocol_protocol_handler_py
  i_nRuntimeForensicEngine__verify_p6_protocol_and_cryptoRuntime_["RuntimeForensicEngine._verify_p6_protocol_and_crypto"] --> nRuntime_protocol_protocol_handler_py
  i_nRuntimeForensicEngine__verify_p6_protocol_and_cryptoRuntime_["RuntimeForensicEngine._verify_p6_protocol_and_crypto"] --> nRuntime_protocol_protocol_handler_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ProtocolHandler.validate_payload` L98 -> `ProtocolHandler._validate_against_schema` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 14 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/runtime_verification/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/__init__.py:1-7` (verified length 7 lines, 423 bytes).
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
- [INFERRED] The file is a Runtime module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/runtime_verification/base_test.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/base_test.py:1-110` (verified length 110 lines, 3412 bytes).
- Classes: `RuntimeVerificationResult` L8-18 (bases: object, 0 methods); `BaseRuntimeVerification` L20-110 (bases: ABC, 8 methods).
- Owned state: instance attributes `BaseRuntimeVerification.errors` L23, `BaseRuntimeVerification.warnings` L24, `BaseRuntimeVerification.evidence` L25, `BaseRuntimeVerification.metrics` L26, `BaseRuntimeVerification.score_value` L27
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/base_test.py` x3 (e.g. `BaseRuntimeVerification.run`).

Outgoing callees/channels: `CALL BaseRuntimeVerification.run` x1; `CALL BaseRuntimeVerification.verify` x1; `CALL BaseRuntimeVerification.score` x1.

Evidence lines: `Runtime/runtime_verification/base_test.py:70 -> Runtime/runtime_verification/base_test.py:BaseRuntimeVerification.run`, `Runtime/runtime_verification/base_test.py:72 -> Runtime/runtime_verification/base_test.py:BaseRuntimeVerification.verify`, `Runtime/runtime_verification/base_test.py:84 -> Runtime/runtime_verification/base_test.py:BaseRuntimeVerification.score`.

```mermaid
flowchart LR
  nRuntimeVerificationResult["RuntimeVerificationResult (L8-18)"]
  nBaseRuntimeVerification["BaseRuntimeVerification (L20-110)"]
  nBaseRuntimeVerification_execute -.->|"run"| t_nBaseRuntimeVerificationBaseRuntimeVerification_run["BaseRuntimeVerification.run @Runtime/runtime_verification/base_test.py"]
  nBaseRuntimeVerification_execute -.->|"verify"| t_nBaseRuntimeVerificationBaseRuntimeVerification_verify["BaseRuntimeVerification.verify @Runtime/runtime_verification/base_test.py"]
  nBaseRuntimeVerification_execute -.->|"score"| t_nBaseRuntimeVerificationBaseRuntimeVerification_score["BaseRuntimeVerification.score @Runtime/runtime_verification/base_test.py"]
  i_nBaseRuntimeVerification_executeRuntime_runtime_verification_["BaseRuntimeVerification.execute"] --> nRuntime_runtime_verification_base_test_py
  i_nBaseRuntimeVerification_executeRuntime_runtime_verification_["BaseRuntimeVerification.execute"] --> nRuntime_runtime_verification_base_test_py
  i_nBaseRuntimeVerification_executeRuntime_runtime_verification_["BaseRuntimeVerification.execute"] --> nRuntime_runtime_verification_base_test_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BaseRuntimeVerification.execute` L70 -> `BaseRuntimeVerification.run` [CALL/CONDITIONAL]
1. `BaseRuntimeVerification.execute` L72 -> `BaseRuntimeVerification.verify` [CALL/CONDITIONAL]
1. `BaseRuntimeVerification.execute` L84 -> `BaseRuntimeVerification.score` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (lines 73, 85)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract base class for all registered Runtime verification test checks.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/runtime_verification/base_test.py:73, 85 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 73,85).
- 3 conditional wire(s) fire only under feature/config guards: BaseRuntimeVerification.run, BaseRuntimeVerification.verify, BaseRuntimeVerification.score.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/runtime_verification/docs_verification.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/docs_verification.py:1-85` (verified length 85 lines, 3083 bytes).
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

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **STUB_MARKER x4** at Runtime/runtime_verification/docs_verification.py:22, 23, 49, 67 — explicit stub/placeholder marker in source (03 §4.3 (incomplete implementation on a live path))
- **HARDCODED_WIN_PATH x1** at Runtime/runtime_verification/docs_verification.py:4 — hardcodes a Windows path, breaking Law 20 hardware independence (Law 20 (implementation independence))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x14 @ 25,26,27,66,67,68,71,72,74,76,78,80,83,84); STUB_MARKER(x4 @ 22,23,49,67); HARDCODED_WIN_PATH(x1 @ 4).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/runtime_verification/registry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/registry.py:1-15` (verified length 15 lines, 440 bytes).
- Classes: `VerificationRegistry` L3-15 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/runner.py` x1 (e.g. `VerificationRegistry.get_all_tests`).

```mermaid
flowchart LR
  nVerificationRegistry["VerificationRegistry (L3-15)"]
  i_nMasterRuntimeVerificationRunner_run_all_checksRuntime_runtim["MasterRuntimeVerificationRunner.run_all_checks"] --> nRuntime_runtime_verification_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Registry to dynamically register and discover verification tests.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `VerificationRegistry.register` L8.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/runtime_verification/runner.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/runner.py:1-242` (verified length 242 lines, 10840 bytes).
- Classes: `TerminalColor` L11-27 (bases: object, 1 methods); `MasterRuntimeVerificationRunner` L29-239 (bases: object, 1 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/runtime_freeze_validation.py` x1 (e.g. `MasterRuntimeVerificationRunner.run_all_checks`).

Outgoing callees/channels: `CALL VerificationRegistry.get_all_tests` x1.

Evidence lines: `Runtime/runtime_verification/runner.py:66 -> Runtime/runtime_verification/registry.py:VerificationRegistry.get_all_tests`.

```mermaid
flowchart LR
  nTerminalColor["TerminalColor (L11-27)"]
  nMasterRuntimeVerificationRunner["MasterRuntimeVerificationRunner (L29-239)"]
  nMasterRuntimeVerificationRunner_run_all_checks -->|"get_all_tests"| t_nVerificationRegistryVerificationRegistry_get_all_tests["VerificationRegistry.get_all_tests @Runtime/runtime_verification/registry.py"]
  i_nverify_freeze_contractsRuntime_runtime_verification_runtime_["verify_freeze_contracts"] --> nRuntime_runtime_verification_runner_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MasterRuntimeVerificationRunner.run_all_checks` L66 -> `VerificationRegistry.get_all_tests` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x26 @ 60,61,62,63,76,92,95,112,114,116,118,120,122,124,125,134,139,141,142,143,147,148).
- Dead callables in this file: `TerminalColor.colorize` L20.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/runtime_verification/runtime_freeze_validation.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/runtime_freeze_validation.py:1-101` (verified length 101 lines, 4606 bytes).
- Module functions: `verify_freeze_contracts()` L27.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/runtime_freeze_validation.py` x1 (e.g. `verify_freeze_contracts`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1; `CALL MasterRuntimeVerificationRunner.run_all_checks` x1; `CALL verify_freeze_contracts` x1.

Evidence lines: `Runtime/runtime_verification/runtime_freeze_validation.py:65 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/runtime_verification/runtime_freeze_validation.py:95 -> Runtime/runtime_verification/runner.py:MasterRuntimeVerificationRunner.run_all_checks`, `Runtime/runtime_verification/runtime_freeze_validation.py:101 -> Runtime/runtime_verification/runtime_freeze_validation.py:verify_freeze_contracts`.

```mermaid
flowchart LR
  nverify_freeze_contracts(["verify_freeze_contracts() L27"])
  nverify_freeze_contracts -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nverify_freeze_contracts -->|"run_all_checks"| t_nMasterRuntimeVerificationRunnerMasterRuntimeVerificationRunn["MasterRuntimeVerificationRunner.run_all_checks @Runtime/runtime_verification/runner.py"]
  n_module_ -->|"verify_freeze_contracts"| t_nverify_freeze_contractsverify_freeze_contracts["verify_freeze_contracts @Runtime/runtime_verification/runtime_freeze_validation.py"]
  i_n_module_Runtime_runtime_verification_runtime_freeze_validati["<module>"] --> nRuntime_runtime_verification_runtime_freeze_validation_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `verify_freeze_contracts` L65 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `verify_freeze_contracts` L95 -> `MasterRuntimeVerificationRunner.run_all_checks` [CALL/LIVE_WIRED]
1. `<module>` L101 -> `verify_freeze_contracts` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 19 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x7 @ 28,29,30,86,88,91,94).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/runtime_verification/test_adapter_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/test_adapter_manager.py:1-277` (verified length 277 lines, 11205 bytes).
- Classes: `AdapterBuilderTest` L22-76 (bases: BaseRuntimeVerification, 6 methods); `AdapterRegistryTest` L80-163 (bases: BaseRuntimeVerification, 6 methods); `AdapterHealthTest` L167-226 (bases: BaseRuntimeVerification, 6 methods); `PluginAdapterCompatibilityTest` L230-277 (bases: BaseRuntimeVerification, 6 methods).
- Owned state: module-level definitions only (4 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 8, out-edges: 22.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_adapter_manager.py` x8 (e.g. `AdapterBuilderTest.add_evidence`).

Outgoing callees/channels: `CALL AdapterBuilderTest.add_evidence` x3; `CALL RawDevice` x3; `CALL DeviceBuilder.build` x3; `CALL AdapterRegistryTest.add_evidence` x3; `CALL RuntimeContext.get_instance` x2; `CALL AdapterFactory.create_adapter` x2; `CALL AdapterBuilder.build_adapter_info` x1; `CALL AdapterManager.__init__` x1; `CALL AdapterManager` x1; `CALL AdapterManager.register_adapter` x1; `CALL AdapterHealthTest.add_evidence` x1; `CALL PluginAdapterCompatibilityTest.add_evidence` x1.

Evidence lines: `Runtime/runtime_verification/test_adapter_manager.py:38 -> Runtime/runtime_verification/test_adapter_manager.py:AdapterBuilderTest.add_evidence`, `Runtime/runtime_verification/test_adapter_manager.py:39 -> Runtime/core/device.py:RawDevice`, `Runtime/runtime_verification/test_adapter_manager.py:49 -> Runtime/core/device_builder.py:DeviceBuilder.build`, `Runtime/runtime_verification/test_adapter_manager.py:51 -> Runtime/core/adapters/adapter_builder.py:AdapterBuilder.build_adapter_info`, `Runtime/runtime_verification/test_adapter_manager.py:68 -> Runtime/runtime_verification/test_adapter_manager.py:AdapterBuilderTest.add_evidence`, `Runtime/runtime_verification/test_adapter_manager.py:69 -> Runtime/runtime_verification/test_adapter_manager.py:AdapterBuilderTest.add_evidence`, `Runtime/runtime_verification/test_adapter_manager.py:96 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/runtime_verification/test_adapter_manager.py:100 -> Runtime/core/adapters/adapter_manager.py:AdapterManager.__init__`.

```mermaid
flowchart LR
  nAdapterBuilderTest["AdapterBuilderTest (L22-76)"]
  nAdapterRegistryTest["AdapterRegistryTest (L80-163)"]
  nAdapterHealthTest["AdapterHealthTest (L167-226)"]
  nPluginAdapterCompatibilityTest["PluginAdapterCompatibilityTest (L230-277)"]
  nAdapterBuilderTest_run -->|"add_evidence"| t_nAdapterBuilderTestAdapterBuilderTest_add_evidence["AdapterBuilderTest.add_evidence @Runtime/runtime_verification/test_adapter_manager.py"]
  nAdapterBuilderTest_run -->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nAdapterBuilderTest_run -->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nAdapterBuilderTest_run -->|"build_adapter_info"| t_nAdapterBuilderAdapterBuilder_build_adapter_info["AdapterBuilder.build_adapter_info @Runtime/core/adapters/adapter_builder.py"]
  nAdapterRegistryTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nAdapterRegistryTest_run -->|"__init__"| t_nAdapterManagerAdapterManager___init__["AdapterManager.__init__ @Runtime/core/adapters/adapter_manager.py"]
  nAdapterRegistryTest_run -->|"AdapterManager"| t_nAdapterManagerAdapterManager["AdapterManager @Runtime/core/adapters/adapter_manager.py"]
  nAdapterRegistryTest_run -->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nAdapterRegistryTest_run -->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nAdapterRegistryTest_run -->|"create_adapter"| t_nAdapterFactoryAdapterFactory_create_adapter["AdapterFactory.create_adapter @Runtime/core/adapters/adapter_factory.py"]
  nAdapterRegistryTest_run -->|"add_evidence"| t_nAdapterRegistryTestAdapterRegistryTest_add_evidence["AdapterRegistryTest.add_evidence @Runtime/runtime_verification/test_adapter_manager.py"]
  nAdapterRegistryTest_run -->|"register_adapter"| t_nAdapterManagerAdapterManager_register_adapter["AdapterManager.register_adapter @Runtime/core/adapters/adapter_manager.py"]
  nAdapterHealthTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nAdapterHealthTest_run -->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nAdapterHealthTest_run -->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nAdapterHealthTest_run -->|"create_adapter"| t_nAdapterFactoryAdapterFactory_create_adapter["AdapterFactory.create_adapter @Runtime/core/adapters/adapter_factory.py"]
  nAdapterHealthTest_run -.->|"add_evidence"| t_nAdapterHealthTestAdapterHealthTest_add_evidence["AdapterHealthTest.add_evidence @Runtime/runtime_verification/test_adapter_manager.py"]
  nPluginAdapterCompatibilityTest_run -.->|"add_evidence"| t_nPluginAdapterCompatibilityTestPluginAdapterCompatibilityTest["PluginAdapterCompatibilityTest.add_evidence @Runtime/runtime_verification/test_adapter_manager.py"]
  i_nAdapterBuilderTest_runRuntime_runtime_verification_test_adap["AdapterBuilderTest.run"] --> nRuntime_runtime_verification_test_adapter_manager_py
  i_nAdapterBuilderTest_runRuntime_runtime_verification_test_adap["AdapterBuilderTest.run"] --> nRuntime_runtime_verification_test_adapter_manager_py
  i_nAdapterBuilderTest_runRuntime_runtime_verification_test_adap["AdapterBuilderTest.run"] --> nRuntime_runtime_verification_test_adapter_manager_py
  i_nAdapterRegistryTest_runRuntime_runtime_verification_test_ada["AdapterRegistryTest.run"] --> nRuntime_runtime_verification_test_adapter_manager_py
  i_nAdapterRegistryTest_runRuntime_runtime_verification_test_ada["AdapterRegistryTest.run"] --> nRuntime_runtime_verification_test_adapter_manager_py
  i_nAdapterRegistryTest_runRuntime_runtime_verification_test_ada["AdapterRegistryTest.run"] --> nRuntime_runtime_verification_test_adapter_manager_py
  i_nAdapterHealthTest_runRuntime_runtime_verification_test_adapt["AdapterHealthTest.run"] --> nRuntime_runtime_verification_test_adapter_manager_py
  i_nPluginAdapterCompatibilityTest_runRuntime_runtime_verificati["PluginAdapterCompatibilityTest.run"] --> nRuntime_runtime_verification_test_adapter_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AdapterBuilderTest.run` L38 -> `AdapterBuilderTest.add_evidence` [CALL/LIVE_WIRED]
1. `AdapterBuilderTest.run` L39 -> `RawDevice` [CALL/LIVE_WIRED]
1. `AdapterBuilderTest.run` L49 -> `DeviceBuilder.build` [CALL/LIVE_WIRED]
1. `AdapterBuilderTest.run` L51 -> `AdapterBuilder.build_adapter_info` [CALL/LIVE_WIRED]
1. `AdapterBuilderTest.run` L68 -> `AdapterBuilderTest.add_evidence` [CALL/LIVE_WIRED]
1. `AdapterBuilderTest.run` L69 -> `AdapterBuilderTest.add_evidence` [CALL/LIVE_WIRED]
1. `AdapterRegistryTest.run` L96 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `AdapterRegistryTest.run` L100 -> `AdapterManager.__init__` [CALL/LIVE_WIRED]
1. `AdapterRegistryTest.run` L100 -> `AdapterManager` [CALL/LIVE_WIRED]
1. `AdapterRegistryTest.run` L103 -> `RawDevice` [CALL/LIVE_WIRED]
1. `AdapterRegistryTest.run` L107 -> `DeviceBuilder.build` [CALL/LIVE_WIRED]
1. `AdapterRegistryTest.run` L108 -> `AdapterFactory.create_adapter` [CALL/LIVE_WIRED]
1. `AdapterRegistryTest.run` L111 -> `AdapterRegistryTest.add_evidence` [CALL/LIVE_WIRED]
1. `AdapterRegistryTest.run` L113 -> `AdapterManager.register_adapter` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 125, 138, 269)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Verifies Level 15 Adapter Builder mappings and boundaries.*.
- [INFERRED] The file is a Runtime module wired through 16 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 22 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/runtime_verification/test_adapter_manager.py:138, 269 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Runtime/runtime_verification/test_adapter_manager.py:125 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 138,269); SILENT_EXCEPT_PASS(x1 @ 125).
- Dead callables in this file: `AdapterBuilderTest.name` L26, `AdapterBuilderTest.description` L30, `AdapterBuilderTest.level` L34, `AdapterBuilderTest.verify` L71, `AdapterRegistryTest.name` L84, `AdapterRegistryTest.description` L88, `AdapterRegistryTest.level` L92, `AdapterRegistryTest.verify` L158, `AdapterHealthTest.name` L171, `AdapterHealthTest.description` L175.
- 3 conditional wire(s) fire only under feature/config guards: AdapterRegistryTest.add_evidence, AdapterHealthTest.add_evidence, PluginAdapterCompatibilityTest.add_evidence.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/runtime_verification/test_device_discovery.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/test_device_discovery.py:1-158` (verified length 158 lines, 8513 bytes).
- Classes: `DeviceDiscoveryVerificationTest` L13-158 (bases: BaseRuntimeVerification, 6 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 15, out-edges: 22.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_device_discovery.py` x15 (e.g. `DeviceDiscoveryVerificationTest.add_evidence`).

Outgoing callees/channels: `CALL DeviceDiscoveryVerificationTest.add_evidence` x15; `CALL bootstrap_runtime` x5; `CALL RuntimeContext.get_instance` x1; `CALL CapabilityInfo` x1.

Evidence lines: `Runtime/runtime_verification/test_device_discovery.py:29 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/runtime_verification/test_device_discovery.py:32 -> Runtime/runtime_verification/test_device_discovery.py:DeviceDiscoveryVerificationTest.add_evidence`, `Runtime/runtime_verification/test_device_discovery.py:35 -> Runtime/core/bootstrap.py:bootstrap_runtime`, `Runtime/runtime_verification/test_device_discovery.py:39 -> Runtime/runtime_verification/test_device_discovery.py:DeviceDiscoveryVerificationTest.add_evidence`, `Runtime/runtime_verification/test_device_discovery.py:54 -> Runtime/runtime_verification/test_device_discovery.py:DeviceDiscoveryVerificationTest.add_evidence`, `Runtime/runtime_verification/test_device_discovery.py:55 -> Runtime/runtime_verification/test_device_discovery.py:DeviceDiscoveryVerificationTest.add_evidence`, `Runtime/runtime_verification/test_device_discovery.py:56 -> Runtime/runtime_verification/test_device_discovery.py:DeviceDiscoveryVerificationTest.add_evidence`, `Runtime/runtime_verification/test_device_discovery.py:59 -> Runtime/runtime_verification/test_device_discovery.py:DeviceDiscoveryVerificationTest.add_evidence`.

```mermaid
flowchart LR
  nDeviceDiscoveryVerificationTest["DeviceDiscoveryVerificationTest (L13-158)"]
  nDeviceDiscoveryVerificationTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDeviceDiscoveryVerificationTest_run -->|"add_evidence"| t_nDeviceDiscoveryVerificationTestDeviceDiscoveryVerificationTe["DeviceDiscoveryVerificationTest.add_evidence @Runtime/runtime_verification/test_device_discovery.py"]
  nDeviceDiscoveryVerificationTest_run -.->|"bootstrap_runtime"| t_nbootstrap_runtimebootstrap_runtime["bootstrap_runtime @Runtime/core/bootstrap.py"]
  nDeviceDiscoveryVerificationTest_run -.->|"CapabilityInfo"| t_nCapabilityInfoCapabilityInfo["CapabilityInfo @Runtime/core/models.py"]
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_runtime_verification_test_device_discovery_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DeviceDiscoveryVerificationTest.run` L29 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DeviceDiscoveryVerificationTest.run` L32 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/LIVE_WIRED]
1. `DeviceDiscoveryVerificationTest.run` L35 -> `bootstrap_runtime` [CALL/CONDITIONAL]
1. `DeviceDiscoveryVerificationTest.run` L39 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/CONDITIONAL]
1. `DeviceDiscoveryVerificationTest.run` L54 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/LIVE_WIRED]
1. `DeviceDiscoveryVerificationTest.run` L55 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/LIVE_WIRED]
1. `DeviceDiscoveryVerificationTest.run` L56 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/LIVE_WIRED]
1. `DeviceDiscoveryVerificationTest.run` L59 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/LIVE_WIRED]
1. `DeviceDiscoveryVerificationTest.run` L61 -> `CapabilityInfo` [CALL/CONDITIONAL]
1. `DeviceDiscoveryVerificationTest.run` L66 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/CONDITIONAL]
1. `DeviceDiscoveryVerificationTest.run` L76 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/CONDITIONAL]
1. `DeviceDiscoveryVerificationTest.run` L81 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/LIVE_WIRED]
1. `DeviceDiscoveryVerificationTest.run` L100 -> `bootstrap_runtime` [CALL/CONDITIONAL]
1. `DeviceDiscoveryVerificationTest.run` L114 -> `DeviceDiscoveryVerificationTest.add_evidence` [CALL/CONDITIONAL]

Error path: 4 handler(s) degrade silently (lines 40, 67, 77, 116)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Verifies platform environment resolution, hardware discovery scanners, and profile resolvers.*.
- [INFERRED] The file is a Runtime module wired through 12 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 22 verified out-edge(s) and 15 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at Runtime/runtime_verification/test_device_discovery.py:40, 67, 77, 116 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 40,67,77,116).
- Dead callables in this file: `DeviceDiscoveryVerificationTest.name` L17, `DeviceDiscoveryVerificationTest.description` L21, `DeviceDiscoveryVerificationTest.level` L25, `DeviceDiscoveryVerificationTest.verify` L153.
- 8 conditional wire(s) fire only under feature/config guards: bootstrap_runtime, DeviceDiscoveryVerificationTest.add_evidence, CapabilityInfo, DeviceDiscoveryVerificationTest.add_evidence, DeviceDiscoveryVerificationTest.add_evidence.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/runtime_verification/test_device_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/test_device_manager.py:1-427` (verified length 427 lines, 16051 bytes).
- Classes: `DeviceCoordinatorTest` L23-81 (bases: BaseRuntimeVerification, 6 methods); `DriverManagerTest` L85-157 (bases: BaseRuntimeVerification, 6 methods); `RegistryIntegrityTest` L161-226 (bases: BaseRuntimeVerification, 6 methods); `HotPlugWatcherTest` L230-294 (bases: BaseRuntimeVerification, 6 methods); `CapabilityConsistencyTest` L298-333 (bases: BaseRuntimeVerification, 6 methods); `RuntimeEventsTest` L337-386 (bases: BaseRuntimeVerification, 6 methods); `PluginCompatibilityTest` L390-427 (bases: BaseRuntimeVerification, 6 methods).
- Owned state: module-level definitions only (7 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 13, out-edges: 47.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_device_manager.py` x13 (e.g. `DeviceCoordinatorTest.add_evidence`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x5; `CALL RawDevice` x4; `CALL DeviceBuilder.build` x4; `CALL RegistryIntegrityTest.add_evidence` x3; `CALL DeviceCoordinatorTest.add_evidence` x2; `CALL DeviceManager.__init__` x2; `CALL DeviceManager` x2; `CALL DeviceManager.register_device` x2; `CALL DeviceManager.get_device` x2; `CALL DriverManager.validate_driver` x2; `CALL HotPlugWatcherTest.add_evidence` x2; `CALL CapabilityConsistencyTest.add_evidence` x2.

Evidence lines: `Runtime/runtime_verification/test_device_manager.py:39 -> Runtime/runtime_verification/test_device_manager.py:DeviceCoordinatorTest.add_evidence`, `Runtime/runtime_verification/test_device_manager.py:40 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/runtime_verification/test_device_manager.py:43 -> Runtime/core/device_manager.py:DeviceManager.__init__`, `Runtime/runtime_verification/test_device_manager.py:43 -> Runtime/core/device_manager.py:DeviceManager`, `Runtime/runtime_verification/test_device_manager.py:45 -> Runtime/core/device.py:RawDevice`, `Runtime/runtime_verification/test_device_manager.py:56 -> Runtime/core/device_builder.py:DeviceBuilder.build`, `Runtime/runtime_verification/test_device_manager.py:57 -> Runtime/core/device_manager.py:DeviceManager.register_device`, `Runtime/runtime_verification/test_device_manager.py:60 -> Runtime/core/device_manager.py:DeviceManager.get_device`.

```mermaid
flowchart LR
  nDeviceCoordinatorTest["DeviceCoordinatorTest (L23-81)"]
  nDriverManagerTest["DriverManagerTest (L85-157)"]
  nRegistryIntegrityTest["RegistryIntegrityTest (L161-226)"]
  nHotPlugWatcherTest["HotPlugWatcherTest (L230-294)"]
  nCapabilityConsistencyTest["CapabilityConsistencyTest (L298-333)"]
  nRuntimeEventsTest["RuntimeEventsTest (L337-386)"]
  nPluginCompatibilityTest["PluginCompatibilityTest (L390-427)"]
  nDeviceCoordinatorTest_run -->|"add_evidence"| t_nDeviceCoordinatorTestDeviceCoordinatorTest_add_evidence["DeviceCoordinatorTest.add_evidence @Runtime/runtime_verification/test_device_manager.py"]
  nDeviceCoordinatorTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDeviceCoordinatorTest_run -->|"__init__"| t_nDeviceManagerDeviceManager___init__["DeviceManager.__init__ @Runtime/core/device_manager.py"]
  nDeviceCoordinatorTest_run -->|"DeviceManager"| t_nDeviceManagerDeviceManager["DeviceManager @Runtime/core/device_manager.py"]
  nDeviceCoordinatorTest_run -->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nDeviceCoordinatorTest_run -->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nDeviceCoordinatorTest_run -->|"register_device"| t_nDeviceManagerDeviceManager_register_device["DeviceManager.register_device @Runtime/core/device_manager.py"]
  nDeviceCoordinatorTest_run -->|"get_device"| t_nDeviceManagerDeviceManager_get_device["DeviceManager.get_device @Runtime/core/device_manager.py"]
  nDeviceCoordinatorTest_run -->|"find_by_type"| t_nDeviceManagerDeviceManager_find_by_type["DeviceManager.find_by_type @Runtime/core/device_manager.py"]
  nDeviceCoordinatorTest_run -->|"find_by_vendor"| t_nDeviceManagerDeviceManager_find_by_vendor["DeviceManager.find_by_vendor @Runtime/core/device_manager.py"]
  nDriverManagerTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDriverManagerTest_run -->|"__init__"| t_nDriverManagerDriverManager___init__["DriverManager.__init__ @Runtime/core/driver_manager.py"]
  nDriverManagerTest_run -->|"DriverManager"| t_nDriverManagerDriverManager["DriverManager @Runtime/core/driver_manager.py"]
  nDriverManagerTest_run -->|"Driver"| t_nDriverDriver["Driver @Runtime/core/driver.py"]
  nDriverManagerTest_run -->|"register_driver"| t_nDriverManagerDriverManager_register_driver["DriverManager.register_driver @Runtime/core/driver_manager.py"]
  nDriverManagerTest_run -->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nDriverManagerTest_run -->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nDriverManagerTest_run -->|"resolve_and_match"| t_nDriverManagerDriverManager_resolve_and_match["DriverManager.resolve_and_match @Runtime/core/driver_manager.py"]
  nDriverManagerTest_run -->|"validate_driver"| t_nDriverManagerDriverManager_validate_driver["DriverManager.validate_driver @Runtime/core/driver_manager.py"]
  nDriverManagerTest_run -->|"add_evidence"| t_nDriverManagerTestDriverManagerTest_add_evidence["DriverManagerTest.add_evidence @Runtime/runtime_verification/test_device_manager.py"]
  nRegistryIntegrityTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nRegistryIntegrityTest_run -->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nRegistryIntegrityTest_run -->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nRegistryIntegrityTest_run -->|"add_evidence"| t_nRegistryIntegrityTestRegistryIntegrityTest_add_evidence["RegistryIntegrityTest.add_evidence @Runtime/runtime_verification/test_device_manager.py"]
  nHotPlugWatcherTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nHotPlugWatcherTest_run -->|"__init__"| t_nDeviceManagerDeviceManager___init__["DeviceManager.__init__ @Runtime/core/device_manager.py"]
  nHotPlugWatcherTest_run -->|"DeviceManager"| t_nDeviceManagerDeviceManager["DeviceManager @Runtime/core/device_manager.py"]
  nHotPlugWatcherTest_run -->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nHotPlugWatcherTest_run -->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nHotPlugWatcherTest_run -->|"register_device"| t_nDeviceManagerDeviceManager_register_device["DeviceManager.register_device @Runtime/core/device_manager.py"]
  nHotPlugWatcherTest_run -->|"add_evidence"| t_nHotPlugWatcherTestHotPlugWatcherTest_add_evidence["HotPlugWatcherTest.add_evidence @Runtime/runtime_verification/test_device_manager.py"]
  nHotPlugWatcherTest_run -->|"trigger_hotplug_event"| t_nDeviceWatcherDeviceWatcher_trigger_hotplug_event["DeviceWatcher.trigger_hotplug_event @Runtime/core/device_watcher.py"]
  nHotPlugWatcherTest_run -->|"get_device"| t_nDeviceManagerDeviceManager_get_device["DeviceManager.get_device @Runtime/core/device_manager.py"]
  nCapabilityConsistencyTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nCapabilityConsistencyTest_run -->|"bootstrap_runtime"| t_nbootstrap_runtimebootstrap_runtime["bootstrap_runtime @Runtime/core/bootstrap.py"]
  nCapabilityConsistencyTest_run -->|"add_evidence"| t_nCapabilityConsistencyTestCapabilityConsistencyTest_add_evide["CapabilityConsistencyTest.add_evidence @Runtime/runtime_verification/test_device_manager.py"]
  nRuntimeEventsTest_run -->|"RuntimeEvent"| t_nRuntimeEventRuntimeEvent["RuntimeEvent @Runtime/core/events/models.py"]
  nRuntimeEventsTest_run -->|"add_evidence"| t_nRuntimeEventsTestRuntimeEventsTest_add_evidence["RuntimeEventsTest.add_evidence @Runtime/runtime_verification/test_device_manager.py"]
  nPluginCompatibilityTest_run -->|"add_evidence"| t_nPluginCompatibilityTestPluginCompatibilityTest_add_evidence["PluginCompatibilityTest.add_evidence @Runtime/runtime_verification/test_device_manager.py"]
  i_nDeviceCoordinatorTest_runRuntime_runtime_verification_test_d["DeviceCoordinatorTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nDeviceCoordinatorTest_runRuntime_runtime_verification_test_d["DeviceCoordinatorTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nDriverManagerTest_runRuntime_runtime_verification_test_devic["DriverManagerTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nRegistryIntegrityTest_runRuntime_runtime_verification_test_d["RegistryIntegrityTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nRegistryIntegrityTest_runRuntime_runtime_verification_test_d["RegistryIntegrityTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nRegistryIntegrityTest_runRuntime_runtime_verification_test_d["RegistryIntegrityTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nHotPlugWatcherTest_runRuntime_runtime_verification_test_devi["HotPlugWatcherTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nHotPlugWatcherTest_runRuntime_runtime_verification_test_devi["HotPlugWatcherTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nCapabilityConsistencyTest_runRuntime_runtime_verification_te["CapabilityConsistencyTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nCapabilityConsistencyTest_runRuntime_runtime_verification_te["CapabilityConsistencyTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nRuntimeEventsTest_runRuntime_runtime_verification_test_devic["RuntimeEventsTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
  i_nRuntimeEventsTest_runRuntime_runtime_verification_test_devic["RuntimeEventsTest.run"] --> nRuntime_runtime_verification_test_device_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DeviceCoordinatorTest.run` L39 -> `DeviceCoordinatorTest.add_evidence` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L40 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L43 -> `DeviceManager.__init__` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L43 -> `DeviceManager` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L45 -> `RawDevice` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L56 -> `DeviceBuilder.build` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L57 -> `DeviceManager.register_device` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L60 -> `DeviceManager.get_device` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L66 -> `DeviceManager.find_by_type` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L70 -> `DeviceManager.find_by_vendor` [CALL/LIVE_WIRED]
1. `DeviceCoordinatorTest.run` L74 -> `DeviceCoordinatorTest.add_evidence` [CALL/LIVE_WIRED]
1. `DriverManagerTest.run` L101 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DriverManagerTest.run` L104 -> `DriverManager.__init__` [CALL/LIVE_WIRED]
1. `DriverManagerTest.run` L104 -> `DriverManager` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 204)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Verifies Level 7 Device Coordinator registrations and lookup indices.*.
- [INFERRED] The file is a Runtime module wired through 22 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 47 verified out-edge(s) and 13 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at Runtime/runtime_verification/test_device_manager.py:204 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 204).
- Dead callables in this file: `DeviceCoordinatorTest.name` L27, `DeviceCoordinatorTest.description` L31, `DeviceCoordinatorTest.level` L35, `DeviceCoordinatorTest.verify` L76, `DriverManagerTest.name` L89, `DriverManagerTest.description` L93, `DriverManagerTest.level` L97, `DriverManagerTest.verify` L152, `RegistryIntegrityTest.name` L165, `RegistryIntegrityTest.description` L169.
- 1 conditional wire(s) fire only under feature/config guards: RegistryIntegrityTest.add_evidence.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/runtime_verification/test_eye_organ_forensics.py`

### Q1. WHAT IS IT?

Module docstring: *ULTRON Runtime Eye Organ — Forensic Architectural Test Suite ============================================================= Architectural Verification Matrix covering all 24 required categories: 1. Con*

- Path: `Runtime/runtime_verification/test_eye_organ_forensics.py:1-711` (verified length 711 lines, 34185 bytes).
- Classes: `TestEyeOrganArchitecturalForensics` L81-707 (bases: unittest.TestCase, 24 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 0, out-edges: 122.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL Eye.shutdown` x11; `CALL Eye.__init__` x9; `CALL Eye` x9; `CALL VisualEntity` x7; `CALL Eye.initialize` x6; `CALL Eye.process_measurement_stream` x6; `CALL SpatialObservation` x5; `CALL AppearanceBundle` x5; `CALL ClockSync` x4; `CALL MotionEstimate` x4; `CALL LiveCameraState` x3; `CALL EyeDiagnostics` x3.

Evidence lines: `Runtime/runtime_verification/test_eye_organ_forensics.py:95 -> Runtime/organs/eye/system.py:Eye.__init__`, `Runtime/runtime_verification/test_eye_organ_forensics.py:95 -> Runtime/organs/eye/system.py:Eye`, `Runtime/runtime_verification/test_eye_organ_forensics.py:108 -> Runtime/organs/eye/system.py:Eye.shutdown`, `Runtime/runtime_verification/test_eye_organ_forensics.py:119 -> Runtime/organs/eye/system.py:Eye.__init__`, `Runtime/runtime_verification/test_eye_organ_forensics.py:119 -> Runtime/organs/eye/system.py:Eye`, `Runtime/runtime_verification/test_eye_organ_forensics.py:129 -> Runtime/organs/eye/models/eye_models.py:ClockSync`, `Runtime/runtime_verification/test_eye_organ_forensics.py:135 -> Runtime/organs/eye/system.py:Eye.shutdown`, `Runtime/runtime_verification/test_eye_organ_forensics.py:146 -> Runtime/organs/eye/models/eye_models.py:ClockSync`.

```mermaid
flowchart LR
  nTestEyeOrganArchitecturalForensics["TestEyeOrganArchitecturalForensics (L81-707)"]
  nTestEyeOrganArchitecturalForensics_test_01_eye_construction_ -->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_01_eye_construction_ -->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_01_eye_construction_ -.->|"shutdown"| t_nEyeEye_shutdown["Eye.shutdown @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_02_eye_interface_con -->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_02_eye_interface_con -->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_02_eye_interface_con -.->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_02_eye_interface_con -.->|"shutdown"| t_nEyeEye_shutdown["Eye.shutdown @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_03_data_shape_and_ty -->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_03_data_shape_and_ty -->|"LiveCameraState"| t_nLiveCameraStateLiveCameraState["LiveCameraState @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_03_data_shape_and_ty -->|"EyeDiagnostics"| t_nEyeDiagnosticsEyeDiagnostics["EyeDiagnostics @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_03_data_shape_and_ty -->|"ConfidenceDistribution"| t_nConfidenceDistributionConfidenceDistribution["ConfidenceDistribution @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_03_data_shape_and_ty -->|"ObservationPacket"| t_nObservationPacketObservationPacket["ObservationPacket @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_03_data_shape_and_ty -->|"RetinalDescriptorBundle"| t_nRetinalDescriptorBundleRetinalDescriptorBundle["RetinalDescriptorBundle @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_04_input_validation_ -->|"extract_region_descriptors"| t_nRetinalFeatureExtractorRetinalFeatureExtractor_extract_regio["RetinalFeatureExtractor.extract_region_descriptors @Runtime/organs/eye/retina.py"]
  nTestEyeOrganArchitecturalForensics_test_05_normal_runtime_pi -->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_05_normal_runtime_pi -->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_05_normal_runtime_pi -->|"initialize"| t_nEyeEye_initialize["Eye.initialize @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_05_normal_runtime_pi -.->|"process_measurement_stream"| t_nEyeEye_process_measurement_stream["Eye.process_measurement_stream @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_05_normal_runtime_pi -.->|"get_latest_observation"| t_nEyeEye_get_latest_observation["Eye.get_latest_observation @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_05_normal_runtime_pi -.->|"shutdown"| t_nEyeEye_shutdown["Eye.shutdown @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_06_failure_path_grac -->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_06_failure_path_grac -->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_06_failure_path_grac -->|"initialize"| t_nEyeEye_initialize["Eye.initialize @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_06_failure_path_grac -.->|"process_measurement_stream"| t_nEyeEye_process_measurement_stream["Eye.process_measurement_stream @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_06_failure_path_grac -.->|"get_latest_observation"| t_nEyeEye_get_latest_observation["Eye.get_latest_observation @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_06_failure_path_grac -.->|"shutdown"| t_nEyeEye_shutdown["Eye.shutdown @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_07_missing_input_and -->|"extract_frame_descriptors"| t_nRetinalFeatureExtractorRetinalFeatureExtractor_extract_frame["RetinalFeatureExtractor.extract_frame_descriptors @Runtime/organs/eye/retina.py"]
  nTestEyeOrganArchitecturalForensics_test_08_invalid_input_zer -->|"__init__"| t_nRetinaProcessorWrapperRetinaProcessorWrapper___init__["RetinaProcessorWrapper.__init__ @Runtime/organs/eye/retina.py"]
  nTestEyeOrganArchitecturalForensics_test_08_invalid_input_zer -->|"RetinaProcessorWrapper"| t_nRetinaProcessorWrapperRetinaProcessorWrapper["RetinaProcessorWrapper @Runtime/organs/eye/retina.py"]
  nTestEyeOrganArchitecturalForensics_test_08_invalid_input_zer -->|"_ensure_bgr_buffer"| t_nRetinaProcessorWrapperRetinaProcessorWrapper__ensure_bgr_buf["RetinaProcessorWrapper._ensure_bgr_buffer @Runtime/organs/eye/retina.py"]
  nTestEyeOrganArchitecturalForensics_test_09_stale_input_tempo -->|"__init__"| t_nAsyncTeacherManagerAsyncTeacherManager___init__["AsyncTeacherManager.__init__ @Runtime/organs/eye/detection_adapter.py"]
  nTestEyeOrganArchitecturalForensics_test_09_stale_input_tempo -->|"AsyncTeacherManager"| t_nAsyncTeacherManagerAsyncTeacherManager["AsyncTeacherManager @Runtime/organs/eye/detection_adapter.py"]
  nTestEyeOrganArchitecturalForensics_test_09_stale_input_tempo -->|"TeacherEvidence"| t_nTeacherEvidenceTeacherEvidence["TeacherEvidence @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_09_stale_input_tempo -->|"fetch_completed_evidence"| t_nAsyncTeacherManagerAsyncTeacherManager_fetch_completed_evide["AsyncTeacherManager.fetch_completed_evidence @Runtime/organs/eye/detection_adapter.py"]
  nTestEyeOrganArchitecturalForensics_test_10_queue_overflow_dr -->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_10_queue_overflow_dr -->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_10_queue_overflow_dr -.->|"process_measurement_stream"| t_nEyeEye_process_measurement_stream["Eye.process_measurement_stream @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_10_queue_overflow_dr -.->|"shutdown"| t_nEyeEye_shutdown["Eye.shutdown @Runtime/organs/eye/system.py"]
  nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over -->|"__init__"| t_nPhysicsEngineWrapperPhysicsEngineWrapper___init__["PhysicsEngineWrapper.__init__ @Runtime/organs/eye/estimation.py"]
  nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over -->|"PhysicsEngineWrapper"| t_nPhysicsEngineWrapperPhysicsEngineWrapper["PhysicsEngineWrapper @Runtime/organs/eye/estimation.py"]
  nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over -->|"validate_physics"| t_nPhysicsEngineWrapperPhysicsEngineWrapper_validate_physics["PhysicsEngineWrapper.validate_physics @Runtime/organs/eye/estimation.py"]
  nTestEyeOrganArchitecturalForensics_test_12_bayesian_existenc -->|"__init__"| t_nVisualPersistenceBufferVisualPersistenceBuffer___init__["VisualPersistenceBuffer.__init__ @Runtime/organs/eye/representation.py"]
  nTestEyeOrganArchitecturalForensics_test_12_bayesian_existenc -->|"VisualPersistenceBuffer"| t_nVisualPersistenceBufferVisualPersistenceBuffer["VisualPersistenceBuffer @Runtime/organs/eye/representation.py"]
  nTestEyeOrganArchitecturalForensics_test_12_bayesian_existenc -->|"RawObservation"| t_nRawObservationRawObservation["RawObservation @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_12_bayesian_existenc -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_12_bayesian_existenc -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_12_bayesian_existenc -->|"track"| t_nVisualPersistenceBufferVisualPersistenceBuffer_track["VisualPersistenceBuffer.track @Runtime/organs/eye/representation.py"]
  nTestEyeOrganArchitecturalForensics_test_13_calibration_diagn -->|"__init__"| t_nCalibrationEngineWrapperCalibrationEngineWrapper___init__["CalibrationEngineWrapper.__init__ @Runtime/organs/eye/optics.py"]
  nTestEyeOrganArchitecturalForensics_test_13_calibration_diagn -->|"CalibrationEngineWrapper"| t_nCalibrationEngineWrapperCalibrationEngineWrapper["CalibrationEngineWrapper @Runtime/organs/eye/optics.py"]
  nTestEyeOrganArchitecturalForensics_test_13_calibration_diagn -->|"EyeDiagnostics"| t_nEyeDiagnosticsEyeDiagnostics["EyeDiagnostics @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_13_calibration_diagn -->|"ConfidenceDistribution"| t_nConfidenceDistributionConfidenceDistribution["ConfidenceDistribution @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_13_calibration_diagn -->|"LiveCameraState"| t_nLiveCameraStateLiveCameraState["LiveCameraState @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_13_calibration_diagn -->|"calibrate"| t_nCalibrationEngineWrapperCalibrationEngineWrapper_calibrate["CalibrationEngineWrapper.calibrate @Runtime/organs/eye/optics.py"]
  nTestEyeOrganArchitecturalForensics_test_14_evidence_and_prov -->|"TeacherEvidence"| t_nTeacherEvidenceTeacherEvidence["TeacherEvidence @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_14_evidence_and_prov -->|"CandidateHypothesis"| t_nCandidateHypothesisCandidateHypothesis["CandidateHypothesis @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci -->|"__init__"| t_nPhysicsEngineWrapperPhysicsEngineWrapper___init__["PhysicsEngineWrapper.__init__ @Runtime/organs/eye/estimation.py"]
  nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci -->|"PhysicsEngineWrapper"| t_nPhysicsEngineWrapperPhysicsEngineWrapper["PhysicsEngineWrapper @Runtime/organs/eye/estimation.py"]
  nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci -->|"validate_physics"| t_nPhysicsEngineWrapperPhysicsEngineWrapper_validate_physics["PhysicsEngineWrapper.validate_physics @Runtime/organs/eye/estimation.py"]
  nTestEyeOrganArchitecturalForensics_test_16_visual_entity_lif -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_16_visual_entity_lif -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_16_visual_entity_lif -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nTestEyeOrganArchitecturalForensics_test_16_visual_entity_lif -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TestEyeOrganArchitecturalForensics.test_01_eye_construction_and_subsystem_instantiation` L95 -> `Eye.__init__` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_01_eye_construction_and_subsystem_instantiation` L95 -> `Eye` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_01_eye_construction_and_subsystem_instantiation` L108 -> `Eye.shutdown` [CALL/CONDITIONAL]
1. `TestEyeOrganArchitecturalForensics.test_02_eye_interface_contracts` L119 -> `Eye.__init__` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_02_eye_interface_contracts` L119 -> `Eye` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_02_eye_interface_contracts` L129 -> `ClockSync` [CALL/CONDITIONAL]
1. `TestEyeOrganArchitecturalForensics.test_02_eye_interface_contracts` L135 -> `Eye.shutdown` [CALL/CONDITIONAL]
1. `TestEyeOrganArchitecturalForensics.test_03_data_shape_and_type_immutability_contracts` L146 -> `ClockSync` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_03_data_shape_and_type_immutability_contracts` L147 -> `LiveCameraState` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_03_data_shape_and_type_immutability_contracts` L148 -> `EyeDiagnostics` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_03_data_shape_and_type_immutability_contracts` L148 -> `ConfidenceDistribution` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_03_data_shape_and_type_immutability_contracts` L149 -> `ObservationPacket` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_03_data_shape_and_type_immutability_contracts` L163 -> `RetinalDescriptorBundle` [CALL/LIVE_WIRED]
1. `TestEyeOrganArchitecturalForensics.test_04_input_validation_and_coordinate_bounds` L178 -> `RetinalFeatureExtractor.extract_region_descriptors` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 632, 655)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ULTRON Runtime Eye Organ — Forensic Architectural Test Suite ============================================================= Architectural Verification Matrix covering all 24 required categories: 1*.
- [INFERRED] Class-level contract: *Forensic Verification Test Suite for the ULTRON Runtime Eye Organ.*.
- [INFERRED] The file is a Runtime module wired through 47 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 122 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **SLEEP x3** at Runtime/runtime_verification/test_eye_organ_forensics.py:241, 654, 668 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **BROAD_EXCEPT x3** at Runtime/runtime_verification/test_eye_organ_forensics.py:632, 655, 655 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **RANDOM_SYNTHETIC x1** at Runtime/runtime_verification/test_eye_organ_forensics.py:702 — generates synthetic values instead of reporting UNKNOWN (05 §3.6 zero mock fallbacks) (05 §3.6 (zero silent mock fallbacks))
- **SILENT_EXCEPT_PASS x1** at Runtime/runtime_verification/test_eye_organ_forensics.py:632 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SLEEP(x3 @ 241,654,668); MODEL_WEIGHTS(x3 @ 302,311,443); BROAD_EXCEPT(x3 @ 632,655,655); RANDOM_SYNTHETIC(x1 @ 702); SILENT_EXCEPT_PASS(x1 @ 632).
- Dead callables in this file: `TestEyeOrganArchitecturalForensics.test_01_eye_construction_and_subsystem_instantiation` L89, `TestEyeOrganArchitecturalForensics.test_02_eye_interface_contracts` L113, `TestEyeOrganArchitecturalForensics.test_03_data_shape_and_type_immutability_contracts` L140, `TestEyeOrganArchitecturalForensics.test_04_input_validation_and_coordinate_bounds` L170, `TestEyeOrganArchitecturalForensics.test_05_normal_runtime_pipeline_execution` L195, `TestEyeOrganArchitecturalForensics.test_06_failure_path_graceful_degradation` L226, `TestEyeOrganArchitecturalForensics.test_07_missing_input_and_none_semantics` L257, `TestEyeOrganArchitecturalForensics.test_08_invalid_input_zero_size_handling` L273, `TestEyeOrganArchitecturalForensics.test_09_stale_input_temporal_aging_and_firewall` L291, `TestEyeOrganArchitecturalForensics.test_10_queue_overflow_drop_oldest_policy` L324.
- 30 conditional wire(s) fire only under feature/config guards: Eye.shutdown, ClockSync, Eye.shutdown, Eye.process_measurement_stream, Eye.get_latest_observation.

### Q7. CLEAN REDESIGN DISPOSITION

**REPLACE_FROM_FIRST_PRINCIPLES** — the file fabricates values or leaves contract paths unimplemented, so patching it would preserve the deception.


---

## `Runtime/runtime_verification/test_foundation.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/test_foundation.py:1-386` (verified length 386 lines, 16601 bytes).
- Classes: `DirectoryComplianceTest` L25-73 (bases: BaseRuntimeVerification, 5 methods); `ImportSandboxTest` L77-138 (bases: BaseRuntimeVerification, 5 methods); `LifecycleAndExceptionsTest` L142-209 (bases: BaseRuntimeVerification, 5 methods); `ConfigRecoveryTest` L213-289 (bases: BaseRuntimeVerification, 5 methods); `IntegrityAndEnvTest` L293-386 (bases: BaseRuntimeVerification, 5 methods).
- Owned state: module-level definitions only (5 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x2; `CALL load_configuration` x2; `CALL bootstrap_runtime` x2.

Evidence lines: `Runtime/runtime_verification/test_foundation.py:157 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/runtime_verification/test_foundation.py:236 -> Runtime/core/config.py:load_configuration`, `Runtime/runtime_verification/test_foundation.py:251 -> Runtime/core/config.py:load_configuration`, `Runtime/runtime_verification/test_foundation.py:308 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/runtime_verification/test_foundation.py:315 -> Runtime/core/bootstrap.py:bootstrap_runtime`, `Runtime/runtime_verification/test_foundation.py:369 -> Runtime/core/bootstrap.py:bootstrap_runtime`.

```mermaid
flowchart LR
  nDirectoryComplianceTest["DirectoryComplianceTest (L25-73)"]
  nImportSandboxTest["ImportSandboxTest (L77-138)"]
  nLifecycleAndExceptionsTest["LifecycleAndExceptionsTest (L142-209)"]
  nConfigRecoveryTest["ConfigRecoveryTest (L213-289)"]
  nIntegrityAndEnvTest["IntegrityAndEnvTest (L293-386)"]
  nLifecycleAndExceptionsTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nConfigRecoveryTest_run -.->|"load_configuration"| t_nload_configurationload_configuration["load_configuration @Runtime/core/config.py"]
  nIntegrityAndEnvTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nIntegrityAndEnvTest_run -.->|"bootstrap_runtime"| t_nbootstrap_runtimebootstrap_runtime["bootstrap_runtime @Runtime/core/bootstrap.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LifecycleAndExceptionsTest.run` L157 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `ConfigRecoveryTest.run` L236 -> `load_configuration` [CALL/CONDITIONAL]
1. `ConfigRecoveryTest.run` L251 -> `load_configuration` [CALL/CONDITIONAL]
1. `IntegrityAndEnvTest.run` L308 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `IntegrityAndEnvTest.run` L315 -> `bootstrap_runtime` [CALL/CONDITIONAL]
1. `IntegrityAndEnvTest.run` L369 -> `bootstrap_runtime` [CALL/CONDITIONAL]

Error path: 8 handler(s) degrade silently (lines 111, 175, 186, 201, 242, 280, 317, 373)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 20 in-scope import(s).
- [INFERRED] Its 8 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 6 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x8** at Runtime/runtime_verification/test_foundation.py:111, 175, 186, 201, 242, 280 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x8 @ 111,175,186,201,242,280,317,373).
- Dead callables in this file: `DirectoryComplianceTest.name` L27, `DirectoryComplianceTest.description` L31, `DirectoryComplianceTest.level` L35, `DirectoryComplianceTest.verify` L71, `ImportSandboxTest.name` L79, `ImportSandboxTest.description` L83, `ImportSandboxTest.level` L87, `ImportSandboxTest.verify` L136, `LifecycleAndExceptionsTest.name` L144, `LifecycleAndExceptionsTest.description` L148.
- 4 conditional wire(s) fire only under feature/config guards: load_configuration, load_configuration, bootstrap_runtime, bootstrap_runtime.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 20 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/runtime_verification/test_identity.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/test_identity.py:1-281` (verified length 281 lines, 12102 bytes).
- Classes: `IdentityAuthorityTest` L18-67 (bases: BaseRuntimeVerification, 5 methods); `IdentityPersistenceTest` L71-131 (bases: BaseRuntimeVerification, 5 methods); `IdentitySalvageTest` L135-228 (bases: BaseRuntimeVerification, 5 methods); `VirtualizationEnvironmentTest` L232-281 (bases: BaseRuntimeVerification, 5 methods).
- Owned state: module-level definitions only (4 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 12.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL IdentityManager.resolve` x5; `CALL IdentityResolver.resolve_device_identity` x2; `CALL RuntimeContext.get_instance` x2; `CALL load_configuration` x1; `CALL PlatformResolver.detect_virtualization` x1; `CALL bootstrap_runtime` x1.

Evidence lines: `Runtime/runtime_verification/test_identity.py:36 -> Runtime/core/identity.py:IdentityManager.resolve`, `Runtime/runtime_verification/test_identity.py:50 -> Runtime/core/identity.py:IdentityResolver.resolve_device_identity`, `Runtime/runtime_verification/test_identity.py:58 -> Runtime/core/identity.py:IdentityResolver.resolve_device_identity`, `Runtime/runtime_verification/test_identity.py:98 -> Runtime/core/identity.py:IdentityManager.resolve`, `Runtime/runtime_verification/test_identity.py:104 -> Runtime/core/identity.py:IdentityManager.resolve`, `Runtime/runtime_verification/test_identity.py:114 -> Runtime/core/identity.py:IdentityManager.resolve`, `Runtime/runtime_verification/test_identity.py:177 -> Runtime/core/config.py:load_configuration`, `Runtime/runtime_verification/test_identity.py:205 -> Runtime/core/context.py:RuntimeContext.get_instance`.

```mermaid
flowchart LR
  nIdentityAuthorityTest["IdentityAuthorityTest (L18-67)"]
  nIdentityPersistenceTest["IdentityPersistenceTest (L71-131)"]
  nIdentitySalvageTest["IdentitySalvageTest (L135-228)"]
  nVirtualizationEnvironmentTest["VirtualizationEnvironmentTest (L232-281)"]
  nIdentityAuthorityTest_run -->|"resolve"| t_nIdentityManagerIdentityManager_resolve["IdentityManager.resolve @Runtime/core/identity.py"]
  nIdentityAuthorityTest_run -->|"resolve_device_identity"| t_nIdentityResolverIdentityResolver_resolve_device_identity["IdentityResolver.resolve_device_identity @Runtime/core/identity.py"]
  nIdentityPersistenceTest_run -.->|"resolve"| t_nIdentityManagerIdentityManager_resolve["IdentityManager.resolve @Runtime/core/identity.py"]
  nIdentitySalvageTest_run -.->|"load_configuration"| t_nload_configurationload_configuration["load_configuration @Runtime/core/config.py"]
  nIdentitySalvageTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nIdentitySalvageTest_run -->|"resolve"| t_nIdentityManagerIdentityManager_resolve["IdentityManager.resolve @Runtime/core/identity.py"]
  nVirtualizationEnvironmentTest_run -->|"detect_virtualization"| t_nPlatformResolverPlatformResolver_detect_virtualization["PlatformResolver.detect_virtualization @Runtime/core/identity.py"]
  nVirtualizationEnvironmentTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nVirtualizationEnvironmentTest_run -.->|"bootstrap_runtime"| t_nbootstrap_runtimebootstrap_runtime["bootstrap_runtime @Runtime/core/bootstrap.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IdentityAuthorityTest.run` L36 -> `IdentityManager.resolve` [CALL/LIVE_WIRED]
1. `IdentityAuthorityTest.run` L50 -> `IdentityResolver.resolve_device_identity` [CALL/LIVE_WIRED]
1. `IdentityAuthorityTest.run` L58 -> `IdentityResolver.resolve_device_identity` [CALL/LIVE_WIRED]
1. `IdentityPersistenceTest.run` L98 -> `IdentityManager.resolve` [CALL/CONDITIONAL]
1. `IdentityPersistenceTest.run` L104 -> `IdentityManager.resolve` [CALL/CONDITIONAL]
1. `IdentityPersistenceTest.run` L114 -> `IdentityManager.resolve` [CALL/CONDITIONAL]
1. `IdentitySalvageTest.run` L177 -> `load_configuration` [CALL/CONDITIONAL]
1. `IdentitySalvageTest.run` L205 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `IdentitySalvageTest.run` L208 -> `IdentityManager.resolve` [CALL/LIVE_WIRED]
1. `VirtualizationEnvironmentTest.run` L247 -> `PlatformResolver.detect_virtualization` [CALL/LIVE_WIRED]
1. `VirtualizationEnvironmentTest.run` L257 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `VirtualizationEnvironmentTest.run` L264 -> `bootstrap_runtime` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 194, 274)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 12 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 12 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/runtime_verification/test_identity.py:194, 274 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **STUB_MARKER x1** at Runtime/runtime_verification/test_identity.py:181 — explicit stub/placeholder marker in source (03 §4.3 (incomplete implementation on a live path))
- **SILENT_EXCEPT_PASS x1** at Runtime/runtime_verification/test_identity.py:194 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 194,274); STUB_MARKER(x1 @ 181); SILENT_EXCEPT_PASS(x1 @ 194).
- Dead callables in this file: `IdentityAuthorityTest.name` L20, `IdentityAuthorityTest.description` L24, `IdentityAuthorityTest.level` L28, `IdentityAuthorityTest.verify` L65, `IdentityPersistenceTest.name` L73, `IdentityPersistenceTest.description` L77, `IdentityPersistenceTest.level` L81, `IdentityPersistenceTest.verify` L129, `IdentitySalvageTest.name` L137, `IdentitySalvageTest.description` L141.
- 5 conditional wire(s) fire only under feature/config guards: IdentityManager.resolve, IdentityManager.resolve, IdentityManager.resolve, load_configuration, bootstrap_runtime.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/runtime_verification/test_reality_preservation.py`

### Q1. WHAT IS IT?

- Path: `Runtime/runtime_verification/test_reality_preservation.py:1-244` (verified length 244 lines, 10550 bytes).
- Classes: `RealityPreservationVerificationTest` L21-244 (bases: BaseRuntimeVerification, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 0, out-edges: 21.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1; `CALL WindowsAPI.get_motherboard_uuid` x1; `CALL MacOSAPI.get_motherboard_uuid` x1; `CALL IOSAPI.get_motherboard_uuid` x1; `CALL DockerAPI.get_motherboard_uuid` x1; `CALL RosAPI.get_motherboard_uuid` x1; `CALL HardwareInfo` x1; `CALL bootstrap_runtime` x1; `CALL AcousticLocalizationEngine.__init__` x1; `CALL AcousticLocalizationEngine` x1; `CALL LiveMicrophoneState` x1; `CALL AudioFrame` x1.

Evidence lines: `Runtime/runtime_verification/test_reality_preservation.py:37 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/runtime_verification/test_reality_preservation.py:46 -> Runtime/platform/windows_api.py:WindowsAPI.get_motherboard_uuid`, `Runtime/runtime_verification/test_reality_preservation.py:47 -> Runtime/platform/macos_api.py:MacOSAPI.get_motherboard_uuid`, `Runtime/runtime_verification/test_reality_preservation.py:56 -> Runtime/platform/ios_api.py:IOSAPI.get_motherboard_uuid`, `Runtime/runtime_verification/test_reality_preservation.py:57 -> Runtime/platform/docker_api.py:DockerAPI.get_motherboard_uuid`, `Runtime/runtime_verification/test_reality_preservation.py:58 -> Runtime/platform/ros_api.py:RosAPI.get_motherboard_uuid`, `Runtime/runtime_verification/test_reality_preservation.py:82 -> Runtime/core/models.py:HardwareInfo`, `Runtime/runtime_verification/test_reality_preservation.py:98 -> Runtime/core/bootstrap.py:bootstrap_runtime`.

```mermaid
flowchart LR
  nRealityPreservationVerificationTest["RealityPreservationVerificationTest (L21-244)"]
  nRealityPreservationVerificationTest_run -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nRealityPreservationVerificationTest_run -->|"get_motherboard_uuid"| t_nWindowsAPIWindowsAPI_get_motherboard_uuid["WindowsAPI.get_motherboard_uuid @Runtime/platform/windows_api.py"]
  nRealityPreservationVerificationTest_run -->|"get_motherboard_uuid"| t_nMacOSAPIMacOSAPI_get_motherboard_uuid["MacOSAPI.get_motherboard_uuid @Runtime/platform/macos_api.py"]
  nRealityPreservationVerificationTest_run -->|"get_motherboard_uuid"| t_nIOSAPIIOSAPI_get_motherboard_uuid["IOSAPI.get_motherboard_uuid @Runtime/platform/ios_api.py"]
  nRealityPreservationVerificationTest_run -->|"get_motherboard_uuid"| t_nDockerAPIDockerAPI_get_motherboard_uuid["DockerAPI.get_motherboard_uuid @Runtime/platform/docker_api.py"]
  nRealityPreservationVerificationTest_run -->|"get_motherboard_uuid"| t_nRosAPIRosAPI_get_motherboard_uuid["RosAPI.get_motherboard_uuid @Runtime/platform/ros_api.py"]
  nRealityPreservationVerificationTest_run -->|"HardwareInfo"| t_nHardwareInfoHardwareInfo["HardwareInfo @Runtime/core/models.py"]
  nRealityPreservationVerificationTest_run -.->|"bootstrap_runtime"| t_nbootstrap_runtimebootstrap_runtime["bootstrap_runtime @Runtime/core/bootstrap.py"]
  nRealityPreservationVerificationTest_run -->|"__init__"| t_nAcousticLocalizationEngineAcousticLocalizationEngine___init_["AcousticLocalizationEngine.__init__ @Runtime/organs/ear/localization.py"]
  nRealityPreservationVerificationTest_run -->|"AcousticLocalizationEngine"| t_nAcousticLocalizationEngineAcousticLocalizationEngine["AcousticLocalizationEngine @Runtime/organs/ear/localization.py"]
  nRealityPreservationVerificationTest_run -->|"LiveMicrophoneState"| t_nLiveMicrophoneStateLiveMicrophoneState["LiveMicrophoneState @Runtime/organs/ear/ear_models.py"]
  nRealityPreservationVerificationTest_run -->|"AudioFrame"| t_nAudioFrameAudioFrame["AudioFrame @Runtime/organs/ear/ear_models.py"]
  nRealityPreservationVerificationTest_run -->|"CochleaPayload"| t_nCochleaPayloadCochleaPayload["CochleaPayload @Runtime/organs/ear/ear_models.py"]
  nRealityPreservationVerificationTest_run -->|"localize"| t_nAcousticLocalizationEngineAcousticLocalizationEngine_localiz["AcousticLocalizationEngine.localize @Runtime/organs/ear/localization.py"]
  nRealityPreservationVerificationTest_run -->|"MicrophoneProfile"| t_nMicrophoneProfileMicrophoneProfile["MicrophoneProfile @Runtime/organs/ear/ear_models.py"]
  nRealityPreservationVerificationTest_run -->|"RawAudioPayload"| t_nRawAudioPayloadRawAudioPayload["RawAudioPayload @Runtime/organs/ear/ear_models.py"]
  nRealityPreservationVerificationTest_run -->|"__init__"| t_nEarEar___init__["Ear.__init__ @Runtime/organs/ear/system.py"]
  nRealityPreservationVerificationTest_run -->|"Ear"| t_nEarEar["Ear @Runtime/organs/ear/system.py"]
  nRealityPreservationVerificationTest_run -.->|"initialize"| t_nEarEar_initialize["Ear.initialize @Runtime/organs/ear/system.py"]
  nRealityPreservationVerificationTest_run -.->|"process_measurement_stream"| t_nEarEar_process_measurement_stream["Ear.process_measurement_stream @Runtime/organs/ear/system.py"]
  nRealityPreservationVerificationTest_run -.->|"shutdown"| t_nEarEar_shutdown["Ear.shutdown @Runtime/organs/ear/system.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RealityPreservationVerificationTest.run` L37 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L46 -> `WindowsAPI.get_motherboard_uuid` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L47 -> `MacOSAPI.get_motherboard_uuid` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L56 -> `IOSAPI.get_motherboard_uuid` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L57 -> `DockerAPI.get_motherboard_uuid` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L58 -> `RosAPI.get_motherboard_uuid` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L82 -> `HardwareInfo` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L98 -> `bootstrap_runtime` [CALL/CONDITIONAL]
1. `RealityPreservationVerificationTest.run` L126 -> `AcousticLocalizationEngine.__init__` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L126 -> `AcousticLocalizationEngine` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L129 -> `LiveMicrophoneState` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L143 -> `AudioFrame` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L157 -> `CochleaPayload` [CALL/LIVE_WIRED]
1. `RealityPreservationVerificationTest.run` L166 -> `AcousticLocalizationEngine.localize` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 118)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Verifies that Runtime and Semantic Preservation Principles are strictly enforced.*.
- [INFERRED] The file is a Runtime module wired through 21 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 21 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **SLEEP x1** at Runtime/runtime_verification/test_reality_preservation.py:215 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **BROAD_EXCEPT x1** at Runtime/runtime_verification/test_reality_preservation.py:118 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SLEEP(x1 @ 215); BROAD_EXCEPT(x1 @ 118).
- Dead callables in this file: `RealityPreservationVerificationTest.name` L25, `RealityPreservationVerificationTest.description` L29, `RealityPreservationVerificationTest.level` L33, `RealityPreservationVerificationTest.verify` L242.
- 4 conditional wire(s) fire only under feature/config guards: bootstrap_runtime, Ear.initialize, Ear.process_measurement_stream, Ear.shutdown.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/services/diagnostics.py`

### Q1. WHAT IS IT?

- Path: `Runtime/services/diagnostics.py:1-114` (verified length 114 lines, 4893 bytes).
- Classes: `DiagnosticsService` L11-114 (bases: object, 3 methods).
- Owned state: instance attributes `DiagnosticsService.context` L20
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/service.py` x3 (e.g. `DiagnosticsService.__init__`); `Runtime/tools/runtime_forensic_engine.py` x3 (e.g. `DiagnosticsService.__init__`); `Runtime/services/diagnostics.py` x1 (e.g. `DiagnosticsService.prune_diagnostics_reports`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1; `CALL DiagnosticsService.prune_diagnostics_reports` x1.

Evidence lines: `Runtime/services/diagnostics.py:20 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/services/diagnostics.py:112 -> Runtime/services/diagnostics.py:DiagnosticsService.prune_diagnostics_reports`.

```mermaid
flowchart LR
  nDiagnosticsService["DiagnosticsService (L11-114)"]
  nDiagnosticsService___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDiagnosticsService_compile_diagnostics_report -->|"prune_diagnostics_reports"| t_nDiagnosticsServiceDiagnosticsService_prune_diagnostics_repor["DiagnosticsService.prune_diagnostics_reports @Runtime/services/diagnostics.py"]
  i_nrun_service_loopRuntime_core_service_py_327____Runtime_servi["run_service_loop"] --> nRuntime_services_diagnostics_py
  i_nrun_service_loopRuntime_core_service_py_327____Runtime_servi["run_service_loop"] --> nRuntime_services_diagnostics_py
  i_nrun_service_loopRuntime_core_service_py_328____Runtime_servi["run_service_loop"] --> nRuntime_services_diagnostics_py
  i_nDiagnosticsService_compile_diagnostics_reportRuntime_service["DiagnosticsService.compile_diagnostics_report"] --> nRuntime_services_diagnostics_py
  i_nRuntimeForensicEngine__verify_p7_services_and_telemetryRunti["RuntimeForensicEngine._verify_p7_services_and_telemetry"] --> nRuntime_services_diagnostics_py
  i_nRuntimeForensicEngine__verify_p7_services_and_telemetryRunti["RuntimeForensicEngine._verify_p7_services_and_telemetry"] --> nRuntime_services_diagnostics_py
  i_nRuntimeForensicEngine__verify_p7_services_and_telemetryRunti["RuntimeForensicEngine._verify_p7_services_and_telemetry"] --> nRuntime_services_diagnostics_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DiagnosticsService.__init__` L20 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DiagnosticsService.compile_diagnostics_report` L112 -> `DiagnosticsService.prune_diagnostics_reports` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 55, 71, 104)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *DiagnosticsService logs system call metrics, exceptions, and stack traces to local files and remote diagnostics servers as defined in specs/diagnostics.md. Enforces a strict rolling retention policy: *.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/services/diagnostics.py:55, 71 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at Runtime/services/diagnostics.py:71, 104 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x1** at Runtime/services/diagnostics.py:55 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 55,71); SILENT_EXCEPT_PASS(x2 @ 71,104); SWALLOWED_RETURN_DEFAULT(x1 @ 55).

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/services/telemetry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/services/telemetry.py:1-33` (verified length 33 lines, 1424 bytes).
- Classes: `TelemetryService` L9-33 (bases: object, 3 methods).
- Owned state: instance attributes `TelemetryService.context` L15
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/service.py` x3 (e.g. `TelemetryService.__init__`); `Runtime/tools/runtime_forensic_engine.py` x3 (e.g. `TelemetryService.__init__`); `Runtime/services/telemetry.py` x1 (e.g. `TelemetryService.compile_telemetry_payload`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1; `CALL ResourceMonitor.take_snapshot` x1; `CALL TelemetryService.compile_telemetry_payload` x1.

Evidence lines: `Runtime/services/telemetry.py:15 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/services/telemetry.py:19 -> Runtime/core/resource_monitor.py:ResourceMonitor.take_snapshot`, `Runtime/services/telemetry.py:32 -> Runtime/services/telemetry.py:TelemetryService.compile_telemetry_payload`.

```mermaid
flowchart LR
  nTelemetryService["TelemetryService (L9-33)"]
  nTelemetryService___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nTelemetryService_compile_telemetry_payload -->|"take_snapshot"| t_nResourceMonitorResourceMonitor_take_snapshot["ResourceMonitor.take_snapshot @Runtime/core/resource_monitor.py"]
  nTelemetryService_dispatch_telemetry -->|"compile_telemetry_payload"| t_nTelemetryServiceTelemetryService_compile_telemetry_payload["TelemetryService.compile_telemetry_payload @Runtime/services/telemetry.py"]
  i_n_heartbeat_loopRuntime_core_service_py_92____Runtime_service["_heartbeat_loop"] --> nRuntime_services_telemetry_py
  i_n_heartbeat_loopRuntime_core_service_py_92____Runtime_service["_heartbeat_loop"] --> nRuntime_services_telemetry_py
  i_n_heartbeat_loopRuntime_core_service_py_99____Runtime_service["_heartbeat_loop"] --> nRuntime_services_telemetry_py
  i_nTelemetryService_dispatch_telemetryRuntime_services_telemetr["TelemetryService.dispatch_telemetry"] --> nRuntime_services_telemetry_py
  i_nRuntimeForensicEngine__verify_p7_services_and_telemetryRunti["RuntimeForensicEngine._verify_p7_services_and_telemetry"] --> nRuntime_services_telemetry_py
  i_nRuntimeForensicEngine__verify_p7_services_and_telemetryRunti["RuntimeForensicEngine._verify_p7_services_and_telemetry"] --> nRuntime_services_telemetry_py
  i_nRuntimeForensicEngine__verify_p7_services_and_telemetryRunti["RuntimeForensicEngine._verify_p7_services_and_telemetry"] --> nRuntime_services_telemetry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TelemetryService.__init__` L15 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `TelemetryService.compile_telemetry_payload` L19 -> `ResourceMonitor.take_snapshot` [CALL/LIVE_WIRED]
1. `TelemetryService.dispatch_telemetry` L32 -> `TelemetryService.compile_telemetry_payload` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *TelemetryService gathers and transmits process resource metrics (CPU, RAM, RSS) to diagnostics and network endpoints as defined in specs/telemetry.md.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/services/update_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/services/update_manager.py:1-33` (verified length 33 lines, 1442 bytes).
- Classes: `UpdateManager` L7-33 (bases: object, 3 methods).
- Owned state: instance attributes `UpdateManager.context` L16
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1.

Evidence lines: `Runtime/services/update_manager.py:16 -> Runtime/core/context.py:RuntimeContext.get_instance`.

```mermaid
flowchart LR
  nUpdateManager["UpdateManager (L7-33)"]
  nUpdateManager___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `UpdateManager.__init__` L16 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 31)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *[STATUS: DORMANT] Preserved for future remote firmware/release updates*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **SWALLOWED_RETURN_DEFAULT x1** at Runtime/services/update_manager.py:31 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **BROAD_EXCEPT x1** at Runtime/services/update_manager.py:31 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: HARDCODED_PORT(x1 @ 18); SWALLOWED_RETURN_DEFAULT(x1 @ 31); BROAD_EXCEPT(x1 @ 31).
- Dead callables in this file: `UpdateManager.check_and_download_update` L18, `UpdateManager.verify_signature` L23.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/tools/boundary_concurrency_forensic_engine.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================    ULTRON RUNTIME -> CONNECTOR SIMULTANEOUS MULTI-ORGAN FORENSIC ENGINE ===============================================*

- Path: `Runtime/tools/boundary_concurrency_forensic_engine.py:1-388` (verified length 388 lines, 17959 bytes).
- Classes: `BoundaryPacketRecord` L44-50 (bases: object, 0 methods); `BoundaryConcurrencyForensicEngine` L53-376 (bases: object, 4 methods).
- Owned state: instance attributes `BoundaryConcurrencyForensicEngine.run_duration_sec` L59, `BoundaryConcurrencyForensicEngine.packets_captured` L60, `BoundaryConcurrencyForensicEngine.packets_by_domain` L61, `BoundaryConcurrencyForensicEngine.bytes_by_domain` L62, `BoundaryConcurrencyForensicEngine._lock` L63, `BoundaryConcurrencyForensicEngine._is_running` L64, `BoundaryConcurrencyForensicEngine.triggers` L178
- Concurrency evidence: SLEEP
- In-edges: 2, out-edges: 36.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/boundary_concurrency_forensic_engine.py` x2 (e.g. `BoundaryConcurrencyForensicEngine._evaluate_and_print_results`).

Outgoing callees/channels: `CALL ConnectorEventBus.get_instance` x1; `CALL EventBusSensoryDispatcher.__init__` x1; `CALL EventBusSensoryDispatcher` x1; `CALL MouthOrganSystem` x1; `CALL MouthSystem.initialize` x1; `CALL ManipulatorOrganSystem.__init__` x1; `CALL ManipulatorOrganSystem` x1; `CALL ManipulatorOrganSystem.initialize` x1; `CALL ManipulatorOrganSystem.wakeup` x1; `CALL CameraAdapter.__init__` x1; `CALL CameraAdapter` x1; `CALL CameraAdapter.initialize` x1.

Evidence lines: `Runtime/tools/boundary_concurrency_forensic_engine.py:115 -> Connector/connector_event_bus.py:ConnectorEventBus.get_instance`, `Runtime/tools/boundary_concurrency_forensic_engine.py:117 -> Connector/adapters/dispatcher.py:EventBusSensoryDispatcher.__init__`, `Runtime/tools/boundary_concurrency_forensic_engine.py:117 -> Connector/adapters/dispatcher.py:EventBusSensoryDispatcher`, `Runtime/tools/boundary_concurrency_forensic_engine.py:121 -> Runtime/organs/mouth/system.py:MouthOrganSystem`, `Runtime/tools/boundary_concurrency_forensic_engine.py:122 -> Runtime/organs/mouth/system.py:MouthSystem.initialize`, `Runtime/tools/boundary_concurrency_forensic_engine.py:123 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem.__init__`, `Runtime/tools/boundary_concurrency_forensic_engine.py:123 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem`, `Runtime/tools/boundary_concurrency_forensic_engine.py:124 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem.initialize`.

Event subscriptions: `*` L116.

```mermaid
flowchart LR
  nBoundaryPacketRecord["BoundaryPacketRecord (L44-50)"]
  nBoundaryConcurrencyForensicEngine["BoundaryConcurrencyForensicEngine (L53-376)"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"get_instance"| t_nConnectorEventBusConnectorEventBus_get_instance["ConnectorEventBus.get_instance @Connector/connector_event_bus.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"__init__"| t_nEventBusSensoryDispatcherEventBusSensoryDispatcher___init__["EventBusSensoryDispatcher.__init__ @Connector/adapters/dispatcher.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"EventBusSensoryDispatcher"| t_nEventBusSensoryDispatcherEventBusSensoryDispatcher["EventBusSensoryDispatcher @Connector/adapters/dispatcher.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"MouthOrganSystem"| t_nMouthOrganSystemMouthOrganSystem["MouthOrganSystem @Runtime/organs/mouth/system.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"initialize"| t_nMouthSystemMouthSystem_initialize["MouthSystem.initialize @Runtime/organs/mouth/system.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"__init__"| t_nManipulatorOrganSystemManipulatorOrganSystem___init__["ManipulatorOrganSystem.__init__ @Runtime/organs/manipulator/system.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"ManipulatorOrganSystem"| t_nManipulatorOrganSystemManipulatorOrganSystem["ManipulatorOrganSystem @Runtime/organs/manipulator/system.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"initialize"| t_nManipulatorOrganSystemManipulatorOrganSystem_initialize["ManipulatorOrganSystem.initialize @Runtime/organs/manipulator/system.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"wakeup"| t_nManipulatorOrganSystemManipulatorOrganSystem_wakeup["ManipulatorOrganSystem.wakeup @Runtime/organs/manipulator/system.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"__init__"| t_nCameraAdapterCameraAdapter___init__["CameraAdapter.__init__ @Connector/adapters/camera.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"CameraAdapter"| t_nCameraAdapterCameraAdapter["CameraAdapter @Connector/adapters/camera.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"initialize"| t_nCameraAdapterCameraAdapter_initialize["CameraAdapter.initialize @Connector/adapters/camera.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"__init__"| t_nAudioInputDriverAudioInputDriver___init__["AudioInputDriver.__init__ @Runtime/drivers/audio_driver.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"AudioInputDriver"| t_nAudioInputDriverAudioInputDriver["AudioInputDriver @Runtime/drivers/audio_driver.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"open"| t_nAudioInputDriverAudioInputDriver_open["AudioInputDriver.open @Runtime/drivers/audio_driver.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"__init__"| t_nAudioAdapterAudioAdapter___init__["AudioAdapter.__init__ @Connector/adapters/audio.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"AudioAdapter"| t_nAudioAdapterAudioAdapter["AudioAdapter @Connector/adapters/audio.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"initialize"| t_nAudioAdapterAudioAdapter_initialize["AudioAdapter.initialize @Connector/adapters/audio.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"__init__"| t_nPILImageGrabDriverPILImageGrabDriver___init__["PILImageGrabDriver.__init__ @Runtime/drivers/screen/pil_driver.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"PILImageGrabDriver"| t_nPILImageGrabDriverPILImageGrabDriver["PILImageGrabDriver @Runtime/drivers/screen/pil_driver.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"open"| t_nPILImageGrabDriverPILImageGrabDriver_open["PILImageGrabDriver.open @Runtime/drivers/screen/pil_driver.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"__init__"| t_nScreenAdapterScreenAdapter___init__["ScreenAdapter.__init__ @Connector/adapters/screen.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"ScreenAdapter"| t_nScreenAdapterScreenAdapter["ScreenAdapter @Connector/adapters/screen.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -.->|"initialize"| t_nScreenAdapterScreenAdapter_initialize["ScreenAdapter.initialize @Connector/adapters/screen.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"__init__"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge___init__["RuntimeConnectorBridge.__init__ @Runtime/connector/runtime_connector_bridge.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"RuntimeConnectorBridge"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge["RuntimeConnectorBridge @Runtime/connector/runtime_connector_bridge.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"attach_trigger_bus"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge_attach_trigger_["RuntimeConnectorBridge.attach_trigger_bus @Runtime/connector/runtime_connector_bridge.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"start"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge_start["RuntimeConnectorBridge.start @Runtime/connector/runtime_connector_bridge.py"]
  nBoundaryConcurrencyForensicEngine_mouth_vocal_worker -->|"VocalUtterancePacket"| t_nVocalUtterancePacketVocalUtterancePacket["VocalUtterancePacket @Runtime/organs/mouth/mouth_models.py"]
  nBoundaryConcurrencyForensicEngine_mouth_vocal_worker -.->|"speak"| t_nMouthSystemMouthSystem_speak["MouthSystem.speak @Runtime/organs/mouth/system.py"]
  nBoundaryConcurrencyForensicEngine_manipulator_motor_worker -.->|"execute_decision"| t_nManipulatorOrganSystemManipulatorOrganSystem_execute_decisio["ManipulatorOrganSystem.execute_decision @Runtime/organs/manipulator/system.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"stop"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge_stop["RuntimeConnectorBridge.stop @Runtime/connector/runtime_connector_bridge.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"shutdown"| t_nMouthSystemMouthSystem_shutdown["MouthSystem.shutdown @Runtime/organs/mouth/system.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"shutdown"| t_nManipulatorOrganSystemManipulatorOrganSystem_shutdown["ManipulatorOrganSystem.shutdown @Runtime/organs/manipulator/system.py"]
  nBoundaryConcurrencyForensicEngine_run_concurrent_live_test -->|"_evaluate_and_print_results"| t_nBoundaryConcurrencyForensicEngineBoundaryConcurrencyForensic["BoundaryConcurrencyForensicEngine._evaluate_and_print_results @Runtime/tools/boundary_concurrency_forensic_engine.py"]
  n_module_ -->|"__init__"| t_nBoundaryConcurrencyForensicEngineBoundaryConcurrencyForensic["BoundaryConcurrencyForensicEngine.__init__ @Runtime/tools/boundary_concurrency_forensic_engine.py"]
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_tools_boundary_concurrency_forensic_engine_py
  i_n_module_Runtime_tools_boundary_concurrency_forensic_engine_p["<module>"] --> nRuntime_tools_boundary_concurrency_forensic_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L115 -> `ConnectorEventBus.get_instance` [CALL/LIVE_WIRED]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L117 -> `EventBusSensoryDispatcher.__init__` [CALL/LIVE_WIRED]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L117 -> `EventBusSensoryDispatcher` [CALL/LIVE_WIRED]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L121 -> `MouthOrganSystem` [CALL/LIVE_WIRED]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L122 -> `MouthSystem.initialize` [CALL/LIVE_WIRED]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L123 -> `ManipulatorOrganSystem.__init__` [CALL/LIVE_WIRED]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L123 -> `ManipulatorOrganSystem` [CALL/LIVE_WIRED]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L124 -> `ManipulatorOrganSystem.initialize` [CALL/LIVE_WIRED]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L125 -> `ManipulatorOrganSystem.wakeup` [CALL/LIVE_WIRED]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L138 -> `CameraAdapter.__init__` [CALL/CONDITIONAL]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L138 -> `CameraAdapter` [CALL/CONDITIONAL]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L143 -> `CameraAdapter.initialize` [CALL/CONDITIONAL]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L148 -> `AudioInputDriver.__init__` [CALL/CONDITIONAL]
1. `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L148 -> `AudioInputDriver` [CALL/CONDITIONAL]

Error path: 23 handler(s) degrade silently (lines 172, 204, 216, 228, 246, 268, 298)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================    ULTRON RUNTIME -> CONNECTOR SIMULTANEOUS MULTI-ORGAN FORENSIC ENGINE ===============================================*.
- [INFERRED] Class-level contract: *Forensic engine capturing live simultaneous streams across the Runtime <-> Connector boundary.*.
- [INFERRED] The file is a Runtime module wired through 17 in-scope import(s).
- [INFERRED] Its 23 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 36 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x12** at Runtime/tools/boundary_concurrency_forensic_engine.py:172, 298, 204, 216, 228, 246 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x11** at Runtime/tools/boundary_concurrency_forensic_engine.py:298, 204, 216, 228, 246, 268 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SLEEP x6** at Runtime/tools/boundary_concurrency_forensic_engine.py:206, 218, 230, 248, 270, 285 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **DEFAULT_ZERO x1** at Runtime/tools/boundary_concurrency_forensic_engine.py:88 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x35 @ 109,110,111,112,118,126,129,171,173,186,280,302,311,312,313,314,315,337,339,340,); BROAD_EXCEPT(x12 @ 172,298,204,216,228,246,268,204,216,228,246,268); SILENT_EXCEPT_PASS(x11 @ 298,204,216,228,246,268,204,216,228,246,268); SLEEP(x6 @ 206,218,230,248,270,285); DEFAULT_ZERO(x1 @ 88).
- Dead callables in this file: `BoundaryConcurrencyForensicEngine._on_boundary_packet` L66, `BoundaryConcurrencyForensicEngine.run_concurrent_live_test` L108.
- 17 conditional wire(s) fire only under feature/config guards: CameraAdapter.__init__, CameraAdapter, CameraAdapter.initialize, AudioInputDriver.__init__, AudioInputDriver.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/tools/build_checksum_manifest.py`

### Q1. WHAT IS IT?

- Path: `Runtime/tools/build_checksum_manifest.py:1-58` (verified length 58 lines, 2359 bytes).
- Module functions: `calculate_sha512()` L6, `rebuild_manifest()` L14.
- Owned state: SQLite handle(s) ['if file == "checksum_manifest.json" or "__pycache__" in root or file.endswith(".db") or file.startswith("identity_store.json") or file.endswith(".migrated"):']
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/build_checksum_manifest.py` x2 (e.g. `calculate_sha512`); `Runtime/core/bootstrap.py` x1 (e.g. `calculate_sha512`).

Outgoing callees/channels: `CALL calculate_sha512` x1; `CALL rebuild_manifest` x1.

Evidence lines: `Runtime/tools/build_checksum_manifest.py:39 -> Runtime/tools/build_checksum_manifest.py:calculate_sha512`, `Runtime/tools/build_checksum_manifest.py:58 -> Runtime/tools/build_checksum_manifest.py:rebuild_manifest`.

```mermaid
flowchart LR
  ncalculate_sha512(["calculate_sha512() L6"])
  nrebuild_manifest(["rebuild_manifest() L14"])
  nrebuild_manifest -.->|"calculate_sha512"| t_ncalculate_sha512calculate_sha512["calculate_sha512 @Runtime/tools/build_checksum_manifest.py"]
  n_module_ -->|"rebuild_manifest"| t_nrebuild_manifestrebuild_manifest["rebuild_manifest @Runtime/tools/build_checksum_manifest.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_113____Runtime_to["bootstrap_runtime"] --> nRuntime_tools_build_checksum_manifest_py
  i_nrebuild_manifestRuntime_tools_build_checksum_manifest_py_39_["rebuild_manifest"] --> nrebuild_manifest
  i_n_module_Runtime_tools_build_checksum_manifest_py_58____Runti["<module>"] --> nRuntime_tools_build_checksum_manifest_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `rebuild_manifest` L39 -> `calculate_sha512` [CALL/CONDITIONAL]
1. `<module>` L58 -> `rebuild_manifest` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 40, 54)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/tools/build_checksum_manifest.py:54, 40 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x4 @ 41,52,53,55); BROAD_EXCEPT(x2 @ 54,40); SQLITE_HANDLE(x1 @ 31).
- 1 conditional wire(s) fire only under feature/config guards: calculate_sha512.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/tools/ear_forensic_engine.py`

### Q1. WHAT IS IT?

Module docstring: *ULTRON RUNTIME EAR ORGAN ARCHITECTURAL FORENSIC ENGINE ====================================================== Dynamic Forensic Execution Engine for the Runtime Ear Subsystem. Executes real production *

- Path: `Runtime/tools/ear_forensic_engine.py:1-565` (verified length 565 lines, 29648 bytes).
- Classes: `ForensicEvidence` L66-97 (bases: object, 7 methods); `EarForensicEngine` L100-559 (bases: object, 13 methods).
- Owned state: instance attributes `ForensicEvidence.pillar_id` L68, `ForensicEvidence.title` L69, `ForensicEvidence.logs` L70, `ForensicEvidence.metrics` L71, `ForensicEvidence.errors` L72, `ForensicEvidence.passed` L73, `ForensicEvidence.start_time` L74, `ForensicEvidence.end_time` L75, `EarForensicEngine.ear_dir` L102, `EarForensicEngine.evidence` L103
- Concurrency evidence: SLEEP
- In-edges: 7, out-edges: 126.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/ear_forensic_engine.py` x3 (e.g. `ForensicEvidence.__init__`); `Runtime/tools/eye_forensic_engine.py` x1 (e.g. `ForensicEvidence.__init__`); `Runtime/tools/manipulator_forensic_engine.py` x1 (e.g. `ForensicEvidence.__init__`); `Runtime/tools/mouth_forensic_engine.py` x1 (e.g. `ForensicEvidence.__init__`); `Runtime/tools/runtime_forensic_engine.py` x1 (e.g. `ForensicEvidence.__init__`).

Outgoing callees/channels: `CALL ForensicEvidence.error` x25; `CALL ForensicEvidence.log` x21; `CALL LiveMicrophoneState` x5; `CALL AcousticEntity` x4; `CALL MotionEstimate` x4; `CALL AudioFrame` x3; `CALL AcousticFingerprint` x3; `CALL AcousticConfidenceMap` x3; `CALL AcousticEntityTracker.track` x3; `CALL MicrophoneProfile` x3; `CALL RawAudioPayload` x3; `CALL Ear.__init__` x3.

Evidence lines: `Runtime/tools/ear_forensic_engine.py:126 -> Runtime/tools/ear_forensic_engine.py:ForensicEvidence.__init__`, `Runtime/tools/ear_forensic_engine.py:142 -> Runtime/tools/ear_forensic_engine.py:EarForensicEngine._print_verdict_summary`, `Runtime/tools/ear_forensic_engine.py:151 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`, `Runtime/tools/ear_forensic_engine.py:164 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/ear_forensic_engine.py:169 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/ear_forensic_engine.py:171 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`, `Runtime/tools/ear_forensic_engine.py:177 -> Runtime/organs/ear/cochlea.py:CochlearProcessorWrapper.__init__`, `Runtime/tools/ear_forensic_engine.py:177 -> Runtime/organs/ear/cochlea.py:CochlearProcessorWrapper`.

```mermaid
flowchart LR
  nForensicEvidence["ForensicEvidence (L66-97)"]
  nEarForensicEngine["EarForensicEngine (L100-559)"]
  nEarForensicEngine_run_all_pillars -->|"__init__"| t_nForensicEvidenceForensicEvidence___init__["ForensicEvidence.__init__ @Runtime/tools/ear_forensic_engine.py"]
  nEarForensicEngine_run_all_pillars -->|"_print_verdict_summary"| t_nEarForensicEngineEarForensicEngine__print_verdict_summary["EarForensicEngine._print_verdict_summary @Runtime/tools/ear_forensic_engine.py"]
  nEarForensicEngine__verify_p1_boundaries -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p1_boundaries -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p2_cochlea -->|"__init__"| t_nCochlearProcessorWrapperCochlearProcessorWrapper___init__["CochlearProcessorWrapper.__init__ @Runtime/organs/ear/cochlea.py"]
  nEarForensicEngine__verify_p2_cochlea -->|"CochlearProcessorWrapper"| t_nCochlearProcessorWrapperCochlearProcessorWrapper["CochlearProcessorWrapper @Runtime/organs/ear/cochlea.py"]
  nEarForensicEngine__verify_p2_cochlea -->|"LiveMicrophoneState"| t_nLiveMicrophoneStateLiveMicrophoneState["LiveMicrophoneState @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p2_cochlea -->|"AudioFrame"| t_nAudioFrameAudioFrame["AudioFrame @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p2_cochlea -->|"process_cochlea"| t_nCochlearProcessorWrapperCochlearProcessorWrapper_process_coc["CochlearProcessorWrapper.process_cochlea @Runtime/organs/ear/cochlea.py"]
  nEarForensicEngine__verify_p2_cochlea -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p2_cochlea -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p3_localization -->|"__init__"| t_nAcousticLocalizationEngineAcousticLocalizationEngine___init_["AcousticLocalizationEngine.__init__ @Runtime/organs/ear/localization.py"]
  nEarForensicEngine__verify_p3_localization -->|"AcousticLocalizationEngine"| t_nAcousticLocalizationEngineAcousticLocalizationEngine["AcousticLocalizationEngine @Runtime/organs/ear/localization.py"]
  nEarForensicEngine__verify_p3_localization -->|"LiveMicrophoneState"| t_nLiveMicrophoneStateLiveMicrophoneState["LiveMicrophoneState @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p3_localization -->|"AudioFrame"| t_nAudioFrameAudioFrame["AudioFrame @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p3_localization -->|"CochleaPayload"| t_nCochleaPayloadCochleaPayload["CochleaPayload @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p3_localization -->|"localize"| t_nAcousticLocalizationEngineAcousticLocalizationEngine_localiz["AcousticLocalizationEngine.localize @Runtime/organs/ear/localization.py"]
  nEarForensicEngine__verify_p3_localization -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p3_localization -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p4_tracking -->|"__init__"| t_nAcousticEntityTrackerAcousticEntityTracker___init__["AcousticEntityTracker.__init__ @Runtime/organs/ear/acoustic_entity_tracker.py"]
  nEarForensicEngine__verify_p4_tracking -->|"AcousticEntityTracker"| t_nAcousticEntityTrackerAcousticEntityTracker["AcousticEntityTracker @Runtime/organs/ear/acoustic_entity_tracker.py"]
  nEarForensicEngine__verify_p4_tracking -->|"AcousticFingerprint"| t_nAcousticFingerprintAcousticFingerprint["AcousticFingerprint @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p4_tracking -->|"AcousticConfidenceMap"| t_nAcousticConfidenceMapAcousticConfidenceMap["AcousticConfidenceMap @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p4_tracking -->|"AcousticEntity"| t_nAcousticEntityAcousticEntity["AcousticEntity @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p4_tracking -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p4_tracking -->|"track"| t_nAcousticEntityTrackerAcousticEntityTracker_track["AcousticEntityTracker.track @Runtime/organs/ear/acoustic_entity_tracker.py"]
  nEarForensicEngine__verify_p4_tracking -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p4_tracking -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p5_physics -->|"__init__"| t_nAudioPhysicsEngineAudioPhysicsEngine___init__["AudioPhysicsEngine.__init__ @Runtime/organs/ear/physics.py"]
  nEarForensicEngine__verify_p5_physics -->|"AudioPhysicsEngine"| t_nAudioPhysicsEngineAudioPhysicsEngine["AudioPhysicsEngine @Runtime/organs/ear/physics.py"]
  nEarForensicEngine__verify_p5_physics -->|"AcousticEntity"| t_nAcousticEntityAcousticEntity["AcousticEntity @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p5_physics -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p5_physics -->|"AcousticConfidenceMap"| t_nAcousticConfidenceMapAcousticConfidenceMap["AcousticConfidenceMap @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p5_physics -->|"AcousticFingerprint"| t_nAcousticFingerprintAcousticFingerprint["AcousticFingerprint @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p5_physics -->|"validate_physics"| t_nAudioPhysicsEngineAudioPhysicsEngine_validate_physics["AudioPhysicsEngine.validate_physics @Runtime/organs/ear/physics.py"]
  nEarForensicEngine__verify_p5_physics -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p5_physics -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p6_calibration -->|"__init__"| t_nAuditoryCalibrationEngineAuditoryCalibrationEngine___init__["AuditoryCalibrationEngine.__init__ @Runtime/organs/ear/calibration.py"]
  nEarForensicEngine__verify_p6_calibration -->|"AuditoryCalibrationEngine"| t_nAuditoryCalibrationEngineAuditoryCalibrationEngine["AuditoryCalibrationEngine @Runtime/organs/ear/calibration.py"]
  nEarForensicEngine__verify_p6_calibration -->|"EarDiagnostics"| t_nEarDiagnosticsEarDiagnostics["EarDiagnostics @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p6_calibration -->|"calibrate"| t_nAuditoryCalibrationEngineAuditoryCalibrationEngine_calibrate["AuditoryCalibrationEngine.calibrate @Runtime/organs/ear/calibration.py"]
  nEarForensicEngine__verify_p6_calibration -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p6_calibration -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p7_stt -->|"__init__"| t_nWhisperSTTAdapterWhisperSTTAdapter___init__["WhisperSTTAdapter.__init__ @Runtime/organs/ear/stt_adapter.py"]
  nEarForensicEngine__verify_p7_stt -->|"WhisperSTTAdapter"| t_nWhisperSTTAdapterWhisperSTTAdapter["WhisperSTTAdapter @Runtime/organs/ear/stt_adapter.py"]
  nEarForensicEngine__verify_p7_stt -->|"transcribe"| t_nWhisperSTTAdapterWhisperSTTAdapter_transcribe["WhisperSTTAdapter.transcribe @Runtime/organs/ear/stt_adapter.py"]
  nEarForensicEngine__verify_p7_stt -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p7_stt -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEarForensicEngine__verify_p8_failure_injection -->|"MicrophoneProfile"| t_nMicrophoneProfileMicrophoneProfile["MicrophoneProfile @Runtime/organs/ear/ear_models.py"]
  nEarForensicEngine__verify_p8_failure_injection -->|"LiveMicrophoneState"| t_nLiveMicrophoneStateLiveMicrophoneState["LiveMicrophoneState @Runtime/organs/ear/ear_models.py"]
  i_nEarForensicEngine_run_all_pillarsRuntime_tools_ear_forensic_["EarForensicEngine.run_all_pillars"] --> nRuntime_tools_ear_forensic_engine_py
  i_nEarForensicEngine_run_all_pillarsRuntime_tools_ear_forensic_["EarForensicEngine.run_all_pillars"] --> nRuntime_tools_ear_forensic_engine_py
  i_n_module_Runtime_tools_ear_forensic_engine_py_563____Runtime_["<module>"] --> nRuntime_tools_ear_forensic_engine_py
  i_nEyeForensicEngine_run_all_pillarsRuntime_tools_eye_forensic_["EyeForensicEngine.run_all_pillars"] --> nRuntime_tools_ear_forensic_engine_py
  i_nManipulatorForensicEngine_run_all_auditsRuntime_tools_manipu["ManipulatorForensicEngine.run_all_audits"] --> nRuntime_tools_ear_forensic_engine_py
  i_nMouthForensicEngine_run_all_pillarsRuntime_tools_mouth_foren["MouthForensicEngine.run_all_pillars"] --> nRuntime_tools_ear_forensic_engine_py
  i_nRuntimeForensicEngine_run_all_pillarsRuntime_tools_runtime_f["RuntimeForensicEngine.run_all_pillars"] --> nRuntime_tools_ear_forensic_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EarForensicEngine.run_all_pillars` L126 -> `ForensicEvidence.__init__` [CALL/LIVE_WIRED]
1. `EarForensicEngine.run_all_pillars` L142 -> `EarForensicEngine._print_verdict_summary` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p1_boundaries` L151 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p1_boundaries` L164 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p1_boundaries` L169 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p1_boundaries` L171 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p2_cochlea` L177 -> `CochlearProcessorWrapper.__init__` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p2_cochlea` L177 -> `CochlearProcessorWrapper` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p2_cochlea` L184 -> `LiveMicrophoneState` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p2_cochlea` L189 -> `AudioFrame` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p2_cochlea` L196 -> `CochlearProcessorWrapper.process_cochlea` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p2_cochlea` L199 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p2_cochlea` L201 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `EarForensicEngine._verify_p2_cochlea` L203 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 132, 534)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ULTRON RUNTIME EAR ORGAN ARCHITECTURAL FORENSIC ENGINE ====================================================== Dynamic Forensic Execution Engine for the Runtime Ear Subsystem. Executes real production *.
- [INFERRED] The file is a Runtime module wired through 29 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 126 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **SLEEP x4** at Runtime/tools/ear_forensic_engine.py:401, 445, 487, 525 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **BROAD_EXCEPT x2** at Runtime/tools/ear_forensic_engine.py:132, 534 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x1** at Runtime/tools/ear_forensic_engine.py:456 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x19 @ 85,93,106,107,108,109,128,140,541,542,543,550,552,553,554,555,556,558,559); SLEEP(x4 @ 401,445,487,525); BROAD_EXCEPT(x2 @ 132,534); DEFAULT_ZERO(x1 @ 456).
- Dead callables in this file: `ForensicEvidence.duration_ms` L96, `EarForensicEngine.run_all_pillars` L105, `EarForensicEngine._verify_p1_boundaries` L148, `EarForensicEngine._verify_p2_cochlea` L176, `EarForensicEngine._verify_p3_localization` L212, `EarForensicEngine._verify_p4_tracking` L255, `EarForensicEngine._verify_p5_physics` L303, `EarForensicEngine._verify_p6_calibration` L337, `EarForensicEngine._verify_p7_stt` L360, `EarForensicEngine._verify_p8_failure_injection` L380.
- 19 conditional wire(s) fire only under feature/config guards: AudioInputDriver.__init__, AudioInputDriver, AudioInputDriver.open, AudioInputDriver.read, AudioInputDriver.close.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 12 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/tools/eye_forensic_engine.py`

### Q1. WHAT IS IT?

Module docstring: *ULTRON Runtime Eye Organ — Architectural Forensic Verification Engine ====================================================================== This standalone forensic engine performs deep, reality-pres*

- Path: `Runtime/tools/eye_forensic_engine.py:1-574` (verified length 574 lines, 29372 bytes).
- Classes: `ForensicEvidence` L75-106 (bases: object, 7 methods); `EyeForensicEngine` L109-568 (bases: object, 13 methods).
- Owned state: instance attributes `ForensicEvidence.pillar_id` L77, `ForensicEvidence.title` L78, `ForensicEvidence.logs` L79, `ForensicEvidence.metrics` L80, `ForensicEvidence.errors` L81, `ForensicEvidence.passed` L82, `ForensicEvidence.start_time` L83, `ForensicEvidence.end_time` L84, `EyeForensicEngine.eye_dir` L111, `EyeForensicEngine.evidence` L112
- Concurrency evidence: SLEEP
- In-edges: 2, out-edges: 114.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/eye_forensic_engine.py` x2 (e.g. `EyeForensicEngine._print_verdict_summary`).

Outgoing callees/channels: `CALL ForensicEvidence.error` x21; `CALL ForensicEvidence.log` x20; `CALL SpatialObservation` x5; `CALL AppearanceBundle` x5; `CALL ClockSync` x3; `CALL ByteTrackReIDAdapter.track` x3; `CALL MotionEstimate` x3; `CALL VisualEntity` x3; `CALL LiveCameraState` x3; `CALL RawObservation` x2; `CALL PhysicsEngineWrapper.validate_physics` x2; `CALL CalibrationEngineWrapper.calibrate` x2.

Evidence lines: `Runtime/tools/eye_forensic_engine.py:135 -> Runtime/tools/ear_forensic_engine.py:ForensicEvidence.__init__`, `Runtime/tools/eye_forensic_engine.py:151 -> Runtime/tools/eye_forensic_engine.py:EyeForensicEngine._print_verdict_summary`, `Runtime/tools/eye_forensic_engine.py:166 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`, `Runtime/tools/eye_forensic_engine.py:177 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/eye_forensic_engine.py:182 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/eye_forensic_engine.py:185 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`, `Runtime/tools/eye_forensic_engine.py:215 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/eye_forensic_engine.py:217 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`.

```mermaid
flowchart LR
  nForensicEvidence["ForensicEvidence (L75-106)"]
  nEyeForensicEngine["EyeForensicEngine (L109-568)"]
  nEyeForensicEngine_run_all_pillars -->|"__init__"| t_nForensicEvidenceForensicEvidence___init__["ForensicEvidence.__init__ @Runtime/tools/ear_forensic_engine.py"]
  nEyeForensicEngine_run_all_pillars -->|"_print_verdict_summary"| t_nEyeForensicEngineEyeForensicEngine__print_verdict_summary["EyeForensicEngine._print_verdict_summary @Runtime/tools/eye_forensic_engine.py"]
  nEyeForensicEngine__verify_p1_boundaries -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p1_boundaries -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p2_retina -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p2_retina -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p2_retina -->|"__init__"| t_nRetinaProcessorWrapperRetinaProcessorWrapper___init__["RetinaProcessorWrapper.__init__ @Runtime/organs/eye/retina.py"]
  nEyeForensicEngine__verify_p2_retina -->|"RetinaProcessorWrapper"| t_nRetinaProcessorWrapperRetinaProcessorWrapper["RetinaProcessorWrapper @Runtime/organs/eye/retina.py"]
  nEyeForensicEngine__verify_p2_retina -->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p2_retina -->|"preprocess"| t_nRetinaProcessorWrapperRetinaProcessorWrapper_preprocess["RetinaProcessorWrapper.preprocess @Runtime/organs/eye/retina.py"]
  nEyeForensicEngine__verify_p2_retina -->|"get_telemetry"| t_nRetinaProcessorWrapperRetinaProcessorWrapper_get_telemetry["RetinaProcessorWrapper.get_telemetry @Runtime/organs/eye/retina.py"]
  nEyeForensicEngine__verify_p3_descriptors -->|"RetinalFeatureExtractor"| t_nRetinalFeatureExtractorRetinalFeatureExtractor["RetinalFeatureExtractor @Runtime/organs/eye/retina.py"]
  nEyeForensicEngine__verify_p3_descriptors -->|"extract_frame_descriptors"| t_nRetinalFeatureExtractorRetinalFeatureExtractor_extract_frame["RetinalFeatureExtractor.extract_frame_descriptors @Runtime/organs/eye/retina.py"]
  nEyeForensicEngine__verify_p3_descriptors -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p3_descriptors -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p4_async_teachers -->|"__init__"| t_nAsyncTeacherManagerAsyncTeacherManager___init__["AsyncTeacherManager.__init__ @Runtime/organs/eye/detection_adapter.py"]
  nEyeForensicEngine__verify_p4_async_teachers -->|"AsyncTeacherManager"| t_nAsyncTeacherManagerAsyncTeacherManager["AsyncTeacherManager @Runtime/organs/eye/detection_adapter.py"]
  nEyeForensicEngine__verify_p4_async_teachers -->|"start"| t_nAsyncTeacherManagerAsyncTeacherManager_start["AsyncTeacherManager.start @Runtime/organs/eye/detection_adapter.py"]
  nEyeForensicEngine__verify_p4_async_teachers -->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p4_async_teachers -->|"RetinaPayload"| t_nRetinaPayloadRetinaPayload["RetinaPayload @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p4_async_teachers -->|"submit_frame"| t_nAsyncTeacherManagerAsyncTeacherManager_submit_frame["AsyncTeacherManager.submit_frame @Runtime/organs/eye/detection_adapter.py"]
  nEyeForensicEngine__verify_p4_async_teachers -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p4_async_teachers -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p4_async_teachers -->|"stop"| t_nAsyncTeacherManagerAsyncTeacherManager_stop["AsyncTeacherManager.stop @Runtime/organs/eye/detection_adapter.py"]
  nEyeForensicEngine__verify_p5_depth -->|"DepthAnythingAdapter"| t_nDepthAnythingAdapterDepthAnythingAdapter["DepthAnythingAdapter @Runtime/organs/eye/depth_adapter.py"]
  nEyeForensicEngine__verify_p5_depth -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p5_depth -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p6_tracking -->|"__init__"| t_nByteTrackReIDAdapterByteTrackReIDAdapter___init__["ByteTrackReIDAdapter.__init__ @Runtime/organs/eye/tracking_adapter.py"]
  nEyeForensicEngine__verify_p6_tracking -->|"ByteTrackReIDAdapter"| t_nByteTrackReIDAdapterByteTrackReIDAdapter["ByteTrackReIDAdapter @Runtime/organs/eye/tracking_adapter.py"]
  nEyeForensicEngine__verify_p6_tracking -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p6_tracking -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p6_tracking -->|"RawObservation"| t_nRawObservationRawObservation["RawObservation @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p6_tracking -->|"track"| t_nByteTrackReIDAdapterByteTrackReIDAdapter_track["ByteTrackReIDAdapter.track @Runtime/organs/eye/tracking_adapter.py"]
  nEyeForensicEngine__verify_p6_tracking -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p6_tracking -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p7_physics -->|"__init__"| t_nPhysicsEngineWrapperPhysicsEngineWrapper___init__["PhysicsEngineWrapper.__init__ @Runtime/organs/eye/estimation.py"]
  nEyeForensicEngine__verify_p7_physics -->|"PhysicsEngineWrapper"| t_nPhysicsEngineWrapperPhysicsEngineWrapper["PhysicsEngineWrapper @Runtime/organs/eye/estimation.py"]
  nEyeForensicEngine__verify_p7_physics -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p7_physics -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p7_physics -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p7_physics -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p7_physics -->|"validate_physics"| t_nPhysicsEngineWrapperPhysicsEngineWrapper_validate_physics["PhysicsEngineWrapper.validate_physics @Runtime/organs/eye/estimation.py"]
  nEyeForensicEngine__verify_p7_physics -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p7_physics -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nEyeForensicEngine__verify_p8_calibration_logging -->|"__init__"| t_nCalibrationEngineWrapperCalibrationEngineWrapper___init__["CalibrationEngineWrapper.__init__ @Runtime/organs/eye/optics.py"]
  nEyeForensicEngine__verify_p8_calibration_logging -->|"CalibrationEngineWrapper"| t_nCalibrationEngineWrapperCalibrationEngineWrapper["CalibrationEngineWrapper @Runtime/organs/eye/optics.py"]
  nEyeForensicEngine__verify_p8_calibration_logging -->|"EyeDiagnostics"| t_nEyeDiagnosticsEyeDiagnostics["EyeDiagnostics @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p8_calibration_logging -->|"ConfidenceDistribution"| t_nConfidenceDistributionConfidenceDistribution["ConfidenceDistribution @Runtime/organs/eye/models/eye_models.py"]
  nEyeForensicEngine__verify_p8_calibration_logging -->|"calibrate"| t_nCalibrationEngineWrapperCalibrationEngineWrapper_calibrate["CalibrationEngineWrapper.calibrate @Runtime/organs/eye/optics.py"]
  nEyeForensicEngine__verify_p8_calibration_logging -->|"LiveCameraState"| t_nLiveCameraStateLiveCameraState["LiveCameraState @Runtime/organs/eye/models/eye_models.py"]
  i_nEyeForensicEngine_run_all_pillarsRuntime_tools_eye_forensic_["EyeForensicEngine.run_all_pillars"] --> nRuntime_tools_eye_forensic_engine_py
  i_n_module_Runtime_tools_eye_forensic_engine_py_572____Runtime_["<module>"] --> nRuntime_tools_eye_forensic_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EyeForensicEngine.run_all_pillars` L135 -> `ForensicEvidence.__init__` [CALL/LIVE_WIRED]
1. `EyeForensicEngine.run_all_pillars` L151 -> `EyeForensicEngine._print_verdict_summary` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p1_boundaries` L166 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p1_boundaries` L177 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p1_boundaries` L182 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p1_boundaries` L185 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p2_retina` L215 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p2_retina` L217 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p2_retina` L228 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p2_retina` L230 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p2_retina` L251 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p2_retina` L253 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p2_retina` L256 -> `RetinaProcessorWrapper.__init__` [CALL/LIVE_WIRED]
1. `EyeForensicEngine._verify_p2_retina` L256 -> `RetinaProcessorWrapper` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 141, 463)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ULTRON Runtime Eye Organ — Architectural Forensic Verification Engine ====================================================================== This standalone forensic engine performs deep, reality-pres*.
- [INFERRED] The file is a Runtime module wired through 42 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 114 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **RANDOM_SYNTHETIC x16** at Runtime/tools/eye_forensic_engine.py:220, 223, 224, 234, 240, 241 — generates synthetic values instead of reporting UNKNOWN (05 §3.6 zero mock fallbacks) (05 §3.6 (zero silent mock fallbacks))
- **SLEEP x4** at Runtime/tools/eye_forensic_engine.py:454, 488, 533, 536 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **BROAD_EXCEPT x2** at Runtime/tools/eye_forensic_engine.py:141, 463 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Runtime/tools/eye_forensic_engine.py:463 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x19 @ 94,102,115,116,117,118,137,149,550,551,552,559,561,562,563,564,565,567,568); RANDOM_SYNTHETIC(x16 @ 220,223,224,234,240,241,275,279,307,335,336,361,402,414,437,438); SLEEP(x4 @ 454,488,533,536); BROAD_EXCEPT(x2 @ 141,463); SILENT_EXCEPT_PASS(x1 @ 463).
- Dead callables in this file: `ForensicEvidence.duration_ms` L105, `EyeForensicEngine.run_all_pillars` L114, `EyeForensicEngine._verify_p1_boundaries` L157, `EyeForensicEngine._verify_p2_retina` L190, `EyeForensicEngine._verify_p3_descriptors` L269, `EyeForensicEngine._verify_p4_async_teachers` L299, `EyeForensicEngine._verify_p5_depth` L330, `EyeForensicEngine._verify_p6_tracking` L355, `EyeForensicEngine._verify_p7_physics` L397, `EyeForensicEngine._verify_p8_calibration_logging` L431.

### Q7. CLEAN REDESIGN DISPOSITION

**REPLACE_FROM_FIRST_PRINCIPLES** — the file fabricates values or leaves contract paths unimplemented, so patching it would preserve the deception.


---

## `Runtime/tools/manipulator_all_actions_proof.py`

### Q1. WHAT IS IT?

Module docstring: *Comprehensive Manipulator All-Action Proof Engine Tests EVERY actuator and EVERY PrimitiveType supported by the Manipulator organ. Shows before/after evidence for physical (OS-dispatched) actions.*

- Path: `Runtime/tools/manipulator_all_actions_proof.py:1-282` (verified length 282 lines, 15919 bytes).
- Module functions: `_attach_desktop()` L17, `get_cursor_pos()` L27, `record()` L39, `make_decision()` L57, `wait_queue()` L69, `run_all_actions()` L80.
- Owned state: module-level definitions only (0 classes, 6 functions)
- Concurrency evidence: SLEEP
- In-edges: 55, out-edges: 85.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_all_actions_proof.py` x55 (e.g. `make_decision`).

Outgoing callees/channels: `CALL ManipulatorOrganSystem.execute_decision` x18; `CALL make_decision` x18; `CALL wait_queue` x18; `CALL record` x18; `CALL ManipulatorOrganSystem.__init__` x1; `CALL ManipulatorOrganSystem` x1; `CALL TouchActuator.__init__` x1; `CALL TouchActuator` x1; `CALL ScreenActuator.__init__` x1; `CALL ScreenActuator` x1; `CALL SpeakerActuator.__init__` x1; `CALL SpeakerActuator` x1.

Evidence lines: `Runtime/tools/manipulator_all_actions_proof.py:81 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem.__init__`, `Runtime/tools/manipulator_all_actions_proof.py:81 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem`, `Runtime/tools/manipulator_all_actions_proof.py:84 -> Runtime/organs/manipulator/actuators/touch.py:TouchActuator.__init__`, `Runtime/tools/manipulator_all_actions_proof.py:84 -> Runtime/organs/manipulator/actuators/touch.py:TouchActuator`, `Runtime/tools/manipulator_all_actions_proof.py:85 -> Runtime/organs/manipulator/actuators/screen.py:ScreenActuator.__init__`, `Runtime/tools/manipulator_all_actions_proof.py:85 -> Runtime/organs/manipulator/actuators/screen.py:ScreenActuator`, `Runtime/tools/manipulator_all_actions_proof.py:86 -> Runtime/organs/manipulator/actuators/speaker.py:SpeakerActuator.__init__`, `Runtime/tools/manipulator_all_actions_proof.py:86 -> Runtime/organs/manipulator/actuators/speaker.py:SpeakerActuator`.

```mermaid
flowchart LR
  n_attach_desktop(["_attach_desktop() L17"])
  nget_cursor_pos(["get_cursor_pos() L27"])
  nrecord(["record() L39"])
  nmake_decision(["make_decision() L57"])
  nwait_queue(["wait_queue() L69"])
  nrun_all_actions(["run_all_actions() L80"])
  nrun_all_actions -->|"__init__"| t_nManipulatorOrganSystemManipulatorOrganSystem___init__["ManipulatorOrganSystem.__init__ @Runtime/organs/manipulator/system.py"]
  nrun_all_actions -->|"ManipulatorOrganSystem"| t_nManipulatorOrganSystemManipulatorOrganSystem["ManipulatorOrganSystem @Runtime/organs/manipulator/system.py"]
  nrun_all_actions -->|"__init__"| t_nTouchActuatorTouchActuator___init__["TouchActuator.__init__ @Runtime/organs/manipulator/actuators/touch.py"]
  nrun_all_actions -->|"TouchActuator"| t_nTouchActuatorTouchActuator["TouchActuator @Runtime/organs/manipulator/actuators/touch.py"]
  nrun_all_actions -->|"__init__"| t_nScreenActuatorScreenActuator___init__["ScreenActuator.__init__ @Runtime/organs/manipulator/actuators/screen.py"]
  nrun_all_actions -->|"ScreenActuator"| t_nScreenActuatorScreenActuator["ScreenActuator @Runtime/organs/manipulator/actuators/screen.py"]
  nrun_all_actions -->|"__init__"| t_nSpeakerActuatorSpeakerActuator___init__["SpeakerActuator.__init__ @Runtime/organs/manipulator/actuators/speaker.py"]
  nrun_all_actions -->|"SpeakerActuator"| t_nSpeakerActuatorSpeakerActuator["SpeakerActuator @Runtime/organs/manipulator/actuators/speaker.py"]
  nrun_all_actions -->|"initialize"| t_nManipulatorOrganSystemManipulatorOrganSystem_initialize["ManipulatorOrganSystem.initialize @Runtime/organs/manipulator/system.py"]
  nrun_all_actions -->|"wakeup"| t_nManipulatorOrganSystemManipulatorOrganSystem_wakeup["ManipulatorOrganSystem.wakeup @Runtime/organs/manipulator/system.py"]
  nrun_all_actions -->|"execute_decision"| t_nManipulatorOrganSystemManipulatorOrganSystem_execute_decisio["ManipulatorOrganSystem.execute_decision @Runtime/organs/manipulator/system.py"]
  nrun_all_actions -->|"make_decision"| t_nmake_decisionmake_decision["make_decision @Runtime/tools/manipulator_all_actions_proof.py"]
  nrun_all_actions -->|"wait_queue"| t_nwait_queuewait_queue["wait_queue @Runtime/tools/manipulator_all_actions_proof.py"]
  nrun_all_actions -->|"record"| t_nrecordrecord["record @Runtime/tools/manipulator_all_actions_proof.py"]
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nrun_all_actions
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `run_all_actions` L81 -> `ManipulatorOrganSystem.__init__` [CALL/LIVE_WIRED]
1. `run_all_actions` L81 -> `ManipulatorOrganSystem` [CALL/LIVE_WIRED]
1. `run_all_actions` L84 -> `TouchActuator.__init__` [CALL/LIVE_WIRED]
1. `run_all_actions` L84 -> `TouchActuator` [CALL/LIVE_WIRED]
1. `run_all_actions` L85 -> `ScreenActuator.__init__` [CALL/LIVE_WIRED]
1. `run_all_actions` L85 -> `ScreenActuator` [CALL/LIVE_WIRED]
1. `run_all_actions` L86 -> `SpeakerActuator.__init__` [CALL/LIVE_WIRED]
1. `run_all_actions` L86 -> `SpeakerActuator` [CALL/LIVE_WIRED]
1. `run_all_actions` L91 -> `ManipulatorOrganSystem.initialize` [CALL/LIVE_WIRED]
1. `run_all_actions` L92 -> `ManipulatorOrganSystem.wakeup` [CALL/LIVE_WIRED]
1. `run_all_actions` L102 -> `ManipulatorOrganSystem.execute_decision` [CALL/LIVE_WIRED]
1. `run_all_actions` L102 -> `make_decision` [CALL/LIVE_WIRED]
1. `run_all_actions` L103 -> `wait_queue` [CALL/LIVE_WIRED]
1. `run_all_actions` L106 -> `record` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 24)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Comprehensive Manipulator All-Action Proof Engine Tests EVERY actuator and EVERY PrimitiveType supported by the Manipulator organ. Shows before/after evidence for physical (OS-dispatched) actions.*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 85 verified out-edge(s) and 55 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **SLEEP x1** at Runtime/tools/manipulator_all_actions_proof.py:76 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **SILENT_EXCEPT_PASS x1** at Runtime/tools/manipulator_all_actions_proof.py:24 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at Runtime/tools/manipulator_all_actions_proof.py:24 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x18 @ 53,94,95,96,97,98,256,257,258,259,260,261,262,265,269,271,273,274); SLEEP(x1 @ 76); SILENT_EXCEPT_PASS(x1 @ 24); BROAD_EXCEPT(x1 @ 24).
- Dead callables in this file: `_attach_desktop` L17, `get_cursor_pos` L27.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/tools/manipulator_forensic_engine.py`

### Q1. WHAT IS IT?

Module docstring: *Universal Manipulator Organ Architectural Forensic Engine. Performs live, 100% dynamic, zero-mock forensic investigation of Runtime/organs/manipulator/. Authoritative forensic test suite for Ultron Ru*

- Path: `Runtime/tools/manipulator_forensic_engine.py:1-694` (verified length 694 lines, 30924 bytes).
- Classes: `ForensicEvidence` L58-64 (bases: object, 0 methods); `ManipulatorForensicEngine` L67-688 (bases: object, 13 methods).
- Owned state: instance attributes `ManipulatorForensicEngine.evidence` L75, `ManipulatorForensicEngine.start_time` L76, `ManipulatorForensicEngine.decision_id` L207, `ManipulatorForensicEngine.session_id` L208, `ManipulatorForensicEngine.action_type` L209, `ManipulatorForensicEngine.target_coordinates` L210, `ManipulatorForensicEngine.parameters` L211, `ManipulatorForensicEngine.priority` L212, `ManipulatorForensicEngine.target_actuator_id` L213
- Concurrency evidence: SLEEP
- In-edges: 2, out-edges: 120.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x2 (e.g. `ManipulatorForensicEngine._print_verdict_summary`).

Outgoing callees/channels: `CALL MotorQueue.enqueue` x8; `CALL MotorActionToken` x7; `CALL ManipulatorCommand` x6; `CALL MovementPrimitive` x5; `CALL MotorQueue.dequeue` x5; `CALL CapabilityRegistry.supports_primitive` x5; `CALL MotorQueue.size` x4; `CALL ActuatorManager.lock_actuator` x4; `CALL MotorFeedback` x4; `CALL VerificationEngine.verify_execution` x4; `CALL ActionMapper.map_decision_to_command` x3; `CALL ActuatorManager.register_actuator` x3.

Evidence lines: `Runtime/tools/manipulator_forensic_engine.py:102 -> Runtime/tools/ear_forensic_engine.py:ForensicEvidence.__init__`, `Runtime/tools/manipulator_forensic_engine.py:115 -> Runtime/tools/manipulator_forensic_engine.py:ManipulatorForensicEngine._print_verdict_summary`, `Runtime/tools/manipulator_forensic_engine.py:162 -> Runtime/organs/manipulator/manipulator_models.py:MotorActionToken`, `Runtime/tools/manipulator_forensic_engine.py:173 -> Runtime/organs/manipulator/manipulator_models.py:MovementPrimitive`, `Runtime/tools/manipulator_forensic_engine.py:184 -> Runtime/organs/manipulator/manipulator_models.py:ManipulatorCommand`, `Runtime/tools/manipulator_forensic_engine.py:217 -> Runtime/organs/manipulator/action_mapper.py:ActionMapper.map_decision_to_command`, `Runtime/tools/manipulator_forensic_engine.py:228 -> Runtime/organs/manipulator/action_mapper.py:ActionMapper.map_decision_to_command`, `Runtime/tools/manipulator_forensic_engine.py:235 -> Runtime/organs/manipulator/action_mapper.py:ActionMapper.map_decision_to_command`.

```mermaid
flowchart LR
  nForensicEvidence["ForensicEvidence (L58-64)"]
  nManipulatorForensicEngine["ManipulatorForensicEngine (L67-688)"]
  nManipulatorForensicEngine_run_all_audits -->|"__init__"| t_nForensicEvidenceForensicEvidence___init__["ForensicEvidence.__init__ @Runtime/tools/ear_forensic_engine.py"]
  nManipulatorForensicEngine_run_all_audits -->|"_print_verdict_summary"| t_nManipulatorForensicEngineManipulatorForensicEngine__print_ve["ManipulatorForensicEngine._print_verdict_summary @Runtime/tools/manipulator_forensic_engine.py"]
  nManipulatorForensicEngine__audit_p2_motor_models_contracts -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p2_motor_models_contracts -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p2_motor_models_contracts -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p3_action_mapper -->|"map_decision_to_command"| t_nActionMapperActionMapper_map_decision_to_command["ActionMapper.map_decision_to_command @Runtime/organs/manipulator/action_mapper.py"]
  nManipulatorForensicEngine__audit_p4_trajectory_engine -->|"TrajectoryEngine"| t_nTrajectoryEngineTrajectoryEngine["TrajectoryEngine @Runtime/organs/manipulator/trajectory_engine.py"]
  nManipulatorForensicEngine__audit_p4_trajectory_engine -->|"generate_trajectory"| t_nTrajectoryEngineTrajectoryEngine_generate_trajectory["TrajectoryEngine.generate_trajectory @Runtime/organs/manipulator/trajectory_engine.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"__init__"| t_nMotorQueueMotorQueue___init__["MotorQueue.__init__ @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"MotorQueue"| t_nMotorQueueMotorQueue["MotorQueue @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"enqueue"| t_nMotorQueueMotorQueue_enqueue["MotorQueue.enqueue @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"dequeue"| t_nMotorQueueMotorQueue_dequeue["MotorQueue.dequeue @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"size"| t_nMotorQueueMotorQueue_size["MotorQueue.size @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"trigger_emergency_stop"| t_nMotorQueueMotorQueue_trigger_emergency_stop["MotorQueue.trigger_emergency_stop @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nManipulatorForensicEngine__audit_p5_motor_queue -->|"clear_emergency"| t_nMotorQueueMotorQueue_clear_emergency["MotorQueue.clear_emergency @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"__init__"| t_nCapabilityRegistryCapabilityRegistry___init__["CapabilityRegistry.__init__ @Runtime/core/registry/capability_registry.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"CapabilityRegistry"| t_nCapabilityRegistryCapabilityRegistry["CapabilityRegistry @Runtime/organs/manipulator/actuators/capability_registry.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"__init__"| t_nActuatorManagerActuatorManager___init__["ActuatorManager.__init__ @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"ActuatorManager"| t_nActuatorManagerActuatorManager["ActuatorManager @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"__init__"| t_nMouseActuatorMouseActuator___init__["MouseActuator.__init__ @Runtime/organs/manipulator/actuators/mouse.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"MouseActuator"| t_nMouseActuatorMouseActuator["MouseActuator @Runtime/organs/manipulator/actuators/mouse.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"__init__"| t_nKeyboardActuatorKeyboardActuator___init__["KeyboardActuator.__init__ @Runtime/organs/manipulator/actuators/keyboard.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"KeyboardActuator"| t_nKeyboardActuatorKeyboardActuator["KeyboardActuator @Runtime/organs/manipulator/actuators/keyboard.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"__init__"| t_nTouchActuatorTouchActuator___init__["TouchActuator.__init__ @Runtime/organs/manipulator/actuators/touch.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"TouchActuator"| t_nTouchActuatorTouchActuator["TouchActuator @Runtime/organs/manipulator/actuators/touch.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"register_actuator"| t_nActuatorManagerActuatorManager_register_actuator["ActuatorManager.register_actuator @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"supports_primitive"| t_nCapabilityRegistryCapabilityRegistry_supports_primitive["CapabilityRegistry.supports_primitive @Runtime/organs/manipulator/actuators/capability_registry.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"lock_actuator"| t_nActuatorManagerActuatorManager_lock_actuator["ActuatorManager.lock_actuator @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"unlock_actuator"| t_nActuatorManagerActuatorManager_unlock_actuator["ActuatorManager.unlock_actuator @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"register_calibration_profile"| t_nActuatorManagerActuatorManager_register_calibration_profile["ActuatorManager.register_calibration_profile @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nManipulatorForensicEngine__audit_p6_actuator_manager_locking -->|"get_calibration_profile"| t_nActuatorManagerActuatorManager_get_calibration_profile["ActuatorManager.get_calibration_profile @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nManipulatorForensicEngine__audit_p7_verification_engine -->|"__init__"| t_nVerificationEngineVerificationEngine___init__["VerificationEngine.__init__ @Connector/actuators/verification_engine.py"]
  nManipulatorForensicEngine__audit_p7_verification_engine -->|"VerificationEngine"| t_nVerificationEngineVerificationEngine["VerificationEngine @Runtime/organs/manipulator/verification_engine.py"]
  nManipulatorForensicEngine__audit_p7_verification_engine -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p7_verification_engine -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p7_verification_engine -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p7_verification_engine -->|"MotorFeedback"| t_nMotorFeedbackMotorFeedback["MotorFeedback @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorForensicEngine__audit_p7_verification_engine -->|"verify_execution"| t_nVerificationEngineVerificationEngine_verify_execution["VerificationEngine.verify_execution @Runtime/organs/manipulator/verification_engine.py"]
  i_nManipulatorForensicEngine_run_all_auditsRuntime_tools_manipu["ManipulatorForensicEngine.run_all_audits"] --> nRuntime_tools_manipulator_forensic_engine_py
  i_n_module_Runtime_tools_manipulator_forensic_engine_py_692____["<module>"] --> nRuntime_tools_manipulator_forensic_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ManipulatorForensicEngine.run_all_audits` L102 -> `ForensicEvidence.__init__` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine.run_all_audits` L115 -> `ManipulatorForensicEngine._print_verdict_summary` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p2_motor_models_contracts` L162 -> `MotorActionToken` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p2_motor_models_contracts` L173 -> `MovementPrimitive` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p2_motor_models_contracts` L184 -> `ManipulatorCommand` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p3_action_mapper` L217 -> `ActionMapper.map_decision_to_command` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p3_action_mapper` L228 -> `ActionMapper.map_decision_to_command` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p3_action_mapper` L235 -> `ActionMapper.map_decision_to_command` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p4_trajectory_engine` L247 -> `TrajectoryEngine` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p4_trajectory_engine` L255 -> `TrajectoryEngine.generate_trajectory` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p4_trajectory_engine` L268 -> `TrajectoryEngine.generate_trajectory` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p5_motor_queue` L281 -> `MotorQueue.__init__` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p5_motor_queue` L281 -> `MotorQueue` [CALL/LIVE_WIRED]
1. `ManipulatorForensicEngine._audit_p5_motor_queue` L283 -> `MotorActionToken` [CALL/LIVE_WIRED]

Error path: 7 handler(s) degrade silently (lines 107, 169, 629, 642)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Universal Manipulator Organ Architectural Forensic Engine. Performs live, 100% dynamic, zero-mock forensic investigation of Runtime/organs/manipulator/. Authoritative forensic test suite for Ultron Ru*.
- [INFERRED] Class-level contract: *10-Pillar Dynamic Forensic Verification Engine for the Manipulator Organ. Zero mocks, 100% production objects, dynamic arbitrary parameters, and real hardware execution validation.*.
- [INFERRED] The file is a Runtime module wired through 28 in-scope import(s).
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 120 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at Runtime/tools/manipulator_forensic_engine.py:107, 169, 629, 642 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SLEEP x3** at Runtime/tools/manipulator_forensic_engine.py:548, 577, 596 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **SILENT_EXCEPT_PASS x3** at Runtime/tools/manipulator_forensic_engine.py:169, 629, 642 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x34 @ 79,80,81,82,100,106,112,135,144,193,239,272,327,389,462,523,552,561,582,604,610,); BROAD_EXCEPT(x4 @ 107,169,629,642); SLEEP(x3 @ 548,577,596); SILENT_EXCEPT_PASS(x3 @ 169,629,642).
- Dead callables in this file: `ManipulatorForensicEngine.run_all_audits` L78, `ManipulatorForensicEngine._audit_p1_source_tree_inventory` L121, `ManipulatorForensicEngine._audit_p2_motor_models_contracts` L153, `ManipulatorForensicEngine._audit_p3_action_mapper` L201, `ManipulatorForensicEngine._audit_p4_trajectory_engine` L245, `ManipulatorForensicEngine._audit_p5_motor_queue` L279, `ManipulatorForensicEngine._audit_p6_actuator_manager_locking` L333, `ManipulatorForensicEngine._audit_p7_verification_engine` L395, `ManipulatorForensicEngine._audit_p8_execution_journal_session` L468, `ManipulatorForensicEngine._audit_p9_full_production_system_lifecycle` L529.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/tools/motor_action_proof.py`

### Q1. WHAT IS IT?

- Path: `Runtime/tools/motor_action_proof.py:1-130` (verified length 130 lines, 4445 bytes).
- Module functions: `_attach_desktop()` L7, `get_cursor_pos()` L21, `screenshot_cursor_circled()` L30, `run_motor_proof()` L60.
- Owned state: module-level definitions only (0 classes, 4 functions)
- Concurrency evidence: SLEEP
- In-edges: 2, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/motor_action_proof.py` x2 (e.g. `screenshot_cursor_circled`).

Outgoing callees/channels: `CALL ManipulatorOrganSystem.__init__` x1; `CALL ManipulatorOrganSystem` x1; `CALL ManipulatorOrganSystem.initialize` x1; `CALL ManipulatorOrganSystem.wakeup` x1; `CALL ManipulatorOrganSystem.execute_decision` x1; `CALL screenshot_cursor_circled` x1; `CALL ManipulatorOrganSystem.get_session_journal` x1; `CALL ManipulatorOrganSystem.shutdown` x1; `CALL run_motor_proof` x1.

Evidence lines: `Runtime/tools/motor_action_proof.py:65 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem.__init__`, `Runtime/tools/motor_action_proof.py:65 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem`, `Runtime/tools/motor_action_proof.py:66 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem.initialize`, `Runtime/tools/motor_action_proof.py:67 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem.wakeup`, `Runtime/tools/motor_action_proof.py:91 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem.execute_decision`, `Runtime/tools/motor_action_proof.py:101 -> Runtime/tools/motor_action_proof.py:screenshot_cursor_circled`, `Runtime/tools/motor_action_proof.py:114 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem.get_session_journal`, `Runtime/tools/motor_action_proof.py:124 -> Runtime/organs/manipulator/system.py:ManipulatorOrganSystem.shutdown`.

```mermaid
flowchart LR
  n_attach_desktop(["_attach_desktop() L7"])
  nget_cursor_pos(["get_cursor_pos() L21"])
  nscreenshot_cursor_circled(["screenshot_cursor_circled() L30"])
  nrun_motor_proof(["run_motor_proof() L60"])
  nrun_motor_proof -->|"__init__"| t_nManipulatorOrganSystemManipulatorOrganSystem___init__["ManipulatorOrganSystem.__init__ @Runtime/organs/manipulator/system.py"]
  nrun_motor_proof -->|"ManipulatorOrganSystem"| t_nManipulatorOrganSystemManipulatorOrganSystem["ManipulatorOrganSystem @Runtime/organs/manipulator/system.py"]
  nrun_motor_proof -->|"initialize"| t_nManipulatorOrganSystemManipulatorOrganSystem_initialize["ManipulatorOrganSystem.initialize @Runtime/organs/manipulator/system.py"]
  nrun_motor_proof -->|"wakeup"| t_nManipulatorOrganSystemManipulatorOrganSystem_wakeup["ManipulatorOrganSystem.wakeup @Runtime/organs/manipulator/system.py"]
  nrun_motor_proof -->|"execute_decision"| t_nManipulatorOrganSystemManipulatorOrganSystem_execute_decisio["ManipulatorOrganSystem.execute_decision @Runtime/organs/manipulator/system.py"]
  nrun_motor_proof -->|"screenshot_cursor_circled"| t_nscreenshot_cursor_circledscreenshot_cursor_circled["screenshot_cursor_circled @Runtime/tools/motor_action_proof.py"]
  nrun_motor_proof -->|"get_session_journal"| t_nManipulatorOrganSystemManipulatorOrganSystem_get_session_jou["ManipulatorOrganSystem.get_session_journal @Runtime/organs/manipulator/system.py"]
  nrun_motor_proof -->|"shutdown"| t_nManipulatorOrganSystemManipulatorOrganSystem_shutdown["ManipulatorOrganSystem.shutdown @Runtime/organs/manipulator/system.py"]
  n_module_ -->|"run_motor_proof"| t_nrun_motor_proofrun_motor_proof["run_motor_proof @Runtime/tools/motor_action_proof.py"]
  i_nrun_motor_proofRuntime_tools_motor_action_proof_py_101____Ru["run_motor_proof"] --> nrun_motor_proof
  i_n_module_Runtime_tools_motor_action_proof_py_129____Runtime_t["<module>"] --> nRuntime_tools_motor_action_proof_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `run_motor_proof` L65 -> `ManipulatorOrganSystem.__init__` [CALL/LIVE_WIRED]
1. `run_motor_proof` L65 -> `ManipulatorOrganSystem` [CALL/LIVE_WIRED]
1. `run_motor_proof` L66 -> `ManipulatorOrganSystem.initialize` [CALL/LIVE_WIRED]
1. `run_motor_proof` L67 -> `ManipulatorOrganSystem.wakeup` [CALL/LIVE_WIRED]
1. `run_motor_proof` L91 -> `ManipulatorOrganSystem.execute_decision` [CALL/LIVE_WIRED]
1. `run_motor_proof` L101 -> `screenshot_cursor_circled` [CALL/LIVE_WIRED]
1. `run_motor_proof` L114 -> `ManipulatorOrganSystem.get_session_journal` [CALL/LIVE_WIRED]
1. `run_motor_proof` L124 -> `ManipulatorOrganSystem.shutdown` [CALL/LIVE_WIRED]
1. `<module>` L129 -> `run_motor_proof` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 17, 55)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 9 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/tools/motor_action_proof.py:17, 55 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SLEEP x1** at Runtime/tools/motor_action_proof.py:94 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **SILENT_EXCEPT_PASS x1** at Runtime/tools/motor_action_proof.py:17 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x17 @ 56,61,62,63,79,80,104,105,106,107,112,113,115,118,119,121,122); BROAD_EXCEPT(x2 @ 17,55); SLEEP(x1 @ 94); SILENT_EXCEPT_PASS(x1 @ 17).
- Dead callables in this file: `_attach_desktop` L7, `get_cursor_pos` L21.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/tools/mouth_forensic_engine.py`

### Q1. WHAT IS IT?

Module docstring: *ULTRON RUNTIME MOUTH ORGAN ARCHITECTURAL FORENSIC ENGINE ========================================================= Dynamic Forensic Execution Engine for the Runtime Mouth Subsystem. Executes real prod*

- Path: `Runtime/tools/mouth_forensic_engine.py:1-472` (verified length 472 lines, 21746 bytes).
- Classes: `ForensicEvidence` L58-89 (bases: object, 7 methods); `MouthForensicEngine` L92-466 (bases: object, 12 methods).
- Owned state: instance attributes `ForensicEvidence.pillar_id` L60, `ForensicEvidence.title` L61, `ForensicEvidence.logs` L62, `ForensicEvidence.metrics` L63, `ForensicEvidence.errors` L64, `ForensicEvidence.passed` L65, `ForensicEvidence.start_time` L66, `ForensicEvidence.end_time` L67, `MouthForensicEngine.mouth_dir` L94, `MouthForensicEngine.evidence` L95
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 121.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/mouth_forensic_engine.py` x2 (e.g. `MouthForensicEngine._print_verdict_summary`).

Outgoing callees/channels: `CALL ForensicEvidence.error` x32; `CALL ForensicEvidence.log` x28; `CALL VocalUtterancePacket` x4; `CALL MouthCommunicationMemoryStore.get_snapshot` x4; `CALL MouthSystem.__init__` x4; `CALL MouthSystem` x4; `CALL MouthSystem.initialize` x4; `CALL SpeakerDispatcher.__init__` x3; `CALL SpeakerDispatcher` x3; `CALL SpeakerDispatcher.play_pcm_stream` x3; `CALL SpeakerDispatcher.open` x2; `CALL VocalStreamFrame` x2.

Evidence lines: `Runtime/tools/mouth_forensic_engine.py:117 -> Runtime/tools/ear_forensic_engine.py:ForensicEvidence.__init__`, `Runtime/tools/mouth_forensic_engine.py:133 -> Runtime/tools/mouth_forensic_engine.py:MouthForensicEngine._print_verdict_summary`, `Runtime/tools/mouth_forensic_engine.py:143 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`, `Runtime/tools/mouth_forensic_engine.py:156 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/mouth_forensic_engine.py:161 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/mouth_forensic_engine.py:163 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`, `Runtime/tools/mouth_forensic_engine.py:169 -> Runtime/organs/mouth/vocalizer.py:VocalizerEngine.__init__`, `Runtime/tools/mouth_forensic_engine.py:169 -> Runtime/organs/mouth/vocalizer.py:VocalizerEngine`.

```mermaid
flowchart LR
  nForensicEvidence["ForensicEvidence (L58-89)"]
  nMouthForensicEngine["MouthForensicEngine (L92-466)"]
  nMouthForensicEngine_run_all_pillars -->|"__init__"| t_nForensicEvidenceForensicEvidence___init__["ForensicEvidence.__init__ @Runtime/tools/ear_forensic_engine.py"]
  nMouthForensicEngine_run_all_pillars -->|"_print_verdict_summary"| t_nMouthForensicEngineMouthForensicEngine__print_verdict_summar["MouthForensicEngine._print_verdict_summary @Runtime/tools/mouth_forensic_engine.py"]
  nMouthForensicEngine__verify_p1_boundaries -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p1_boundaries -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p2_synthesis -->|"__init__"| t_nVocalizerEngineVocalizerEngine___init__["VocalizerEngine.__init__ @Runtime/organs/mouth/vocalizer.py"]
  nMouthForensicEngine__verify_p2_synthesis -->|"VocalizerEngine"| t_nVocalizerEngineVocalizerEngine["VocalizerEngine @Runtime/organs/mouth/vocalizer.py"]
  nMouthForensicEngine__verify_p2_synthesis -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p2_synthesis -->|"VocalUtterancePacket"| t_nVocalUtterancePacketVocalUtterancePacket["VocalUtterancePacket @Runtime/organs/mouth/mouth_models.py"]
  nMouthForensicEngine__verify_p2_synthesis -->|"VoiceProfile"| t_nVoiceProfileVoiceProfile["VoiceProfile @Runtime/organs/mouth/mouth_models.py"]
  nMouthForensicEngine__verify_p2_synthesis -->|"synthesize_speech_stream"| t_nVocalizerEngineVocalizerEngine_synthesize_speech_stream["VocalizerEngine.synthesize_speech_stream @Runtime/organs/mouth/vocalizer.py"]
  nMouthForensicEngine__verify_p2_synthesis -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"__init__"| t_nSpeakerDispatcherSpeakerDispatcher___init__["SpeakerDispatcher.__init__ @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"SpeakerDispatcher"| t_nSpeakerDispatcherSpeakerDispatcher["SpeakerDispatcher @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"open"| t_nSpeakerDispatcherSpeakerDispatcher_open["SpeakerDispatcher.open @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"VocalStreamFrame"| t_nVocalStreamFrameVocalStreamFrame["VocalStreamFrame @Runtime/organs/mouth/mouth_models.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"play_pcm_stream"| t_nSpeakerDispatcherSpeakerDispatcher_play_pcm_stream["SpeakerDispatcher.play_pcm_stream @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"pause"| t_nSpeakerDispatcherSpeakerDispatcher_pause["SpeakerDispatcher.pause @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"resume"| t_nSpeakerDispatcherSpeakerDispatcher_resume["SpeakerDispatcher.resume @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthForensicEngine__verify_p3_dispatcher -->|"close"| t_nSpeakerDispatcherSpeakerDispatcher_close["SpeakerDispatcher.close @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthForensicEngine__verify_p4_memory -->|"__init__"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore__["MouthCommunicationMemoryStore.__init__ @Runtime/organs/mouth/communication_memory.py"]
  nMouthForensicEngine__verify_p4_memory -->|"MouthCommunicationMemoryStore"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore["MouthCommunicationMemoryStore @Runtime/organs/mouth/communication_memory.py"]
  nMouthForensicEngine__verify_p4_memory -->|"get_snapshot"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_g["MouthCommunicationMemoryStore.get_snapshot @Runtime/organs/mouth/communication_memory.py"]
  nMouthForensicEngine__verify_p4_memory -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p4_memory -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p4_memory -->|"VocalUtterancePacket"| t_nVocalUtterancePacketVocalUtterancePacket["VocalUtterancePacket @Runtime/organs/mouth/mouth_models.py"]
  nMouthForensicEngine__verify_p4_memory -->|"start_utterance"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_s["MouthCommunicationMemoryStore.start_utterance @Runtime/organs/mouth/communication_memory.py"]
  nMouthForensicEngine__verify_p4_memory -->|"complete_utterance"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_c["MouthCommunicationMemoryStore.complete_utterance @Runtime/organs/mouth/communication_memory.py"]
  nMouthForensicEngine_worker -->|"VocalUtterancePacket"| t_nVocalUtterancePacketVocalUtterancePacket["VocalUtterancePacket @Runtime/organs/mouth/mouth_models.py"]
  nMouthForensicEngine_worker -->|"start_utterance"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_s["MouthCommunicationMemoryStore.start_utterance @Runtime/organs/mouth/communication_memory.py"]
  nMouthForensicEngine_worker -->|"get_snapshot"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_g["MouthCommunicationMemoryStore.get_snapshot @Runtime/organs/mouth/communication_memory.py"]
  nMouthForensicEngine_worker -->|"complete_utterance"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_c["MouthCommunicationMemoryStore.complete_utterance @Runtime/organs/mouth/communication_memory.py"]
  nMouthForensicEngine__verify_p5_interrupt_reflex -->|"__init__"| t_nMouthSystemMouthSystem___init__["MouthSystem.__init__ @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p5_interrupt_reflex -->|"MouthSystem"| t_nMouthSystemMouthSystem["MouthSystem @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p5_interrupt_reflex -->|"initialize"| t_nMouthSystemMouthSystem_initialize["MouthSystem.initialize @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p5_interrupt_reflex -->|"VocalUtterancePacket"| t_nVocalUtterancePacketVocalUtterancePacket["VocalUtterancePacket @Runtime/organs/mouth/mouth_models.py"]
  nMouthForensicEngine__verify_p5_interrupt_reflex -->|"cancel"| t_nMouthSystemMouthSystem_cancel["MouthSystem.cancel @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p5_interrupt_reflex -->|"get_communication_memory"| t_nMouthSystemMouthSystem_get_communication_memory["MouthSystem.get_communication_memory @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p5_interrupt_reflex -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p5_interrupt_reflex -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p6_hardware_auth -->|"__init__"| t_nMouthSystemMouthSystem___init__["MouthSystem.__init__ @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p6_hardware_auth -->|"MouthSystem"| t_nMouthSystemMouthSystem["MouthSystem @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p6_hardware_auth -->|"audit_vocal_hardware_auth"| t_nMouthSystemMouthSystem_audit_vocal_hardware_auth["MouthSystem.audit_vocal_hardware_auth @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p6_hardware_auth -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p6_hardware_auth -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nMouthForensicEngine__verify_p6_hardware_auth -->|"initialize"| t_nMouthSystemMouthSystem_initialize["MouthSystem.initialize @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p6_hardware_auth -->|"check_speaker_permission"| t_nMouthSystemMouthSystem_check_speaker_permission["MouthSystem.check_speaker_permission @Runtime/organs/mouth/system.py"]
  nMouthForensicEngine__verify_p7_diagnostics -->|"__init__"| t_nMouthSystemMouthSystem___init__["MouthSystem.__init__ @Runtime/organs/mouth/system.py"]
  i_nMouthForensicEngine_run_all_pillarsRuntime_tools_mouth_foren["MouthForensicEngine.run_all_pillars"] --> nRuntime_tools_mouth_forensic_engine_py
  i_n_module_Runtime_tools_mouth_forensic_engine_py_470____Runtim["<module>"] --> nRuntime_tools_mouth_forensic_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MouthForensicEngine.run_all_pillars` L117 -> `ForensicEvidence.__init__` [CALL/LIVE_WIRED]
1. `MouthForensicEngine.run_all_pillars` L133 -> `MouthForensicEngine._print_verdict_summary` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p1_boundaries` L143 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p1_boundaries` L156 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p1_boundaries` L161 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p1_boundaries` L163 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p2_synthesis` L169 -> `VocalizerEngine.__init__` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p2_synthesis` L169 -> `VocalizerEngine` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p2_synthesis` L170 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p2_synthesis` L173 -> `VocalUtterancePacket` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p2_synthesis` L175 -> `VoiceProfile` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p2_synthesis` L178 -> `VocalizerEngine.synthesize_speech_stream` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p2_synthesis` L181 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `MouthForensicEngine._verify_p2_synthesis` L183 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 123)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ULTRON RUNTIME MOUTH ORGAN ARCHITECTURAL FORENSIC ENGINE ========================================================= Dynamic Forensic Execution Engine for the Runtime Mouth Subsystem. Executes real prod*.
- [INFERRED] The file is a Runtime module wired through 13 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 121 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/tools/mouth_forensic_engine.py:123 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x19 @ 77,85,98,99,100,101,119,131,448,449,450,457,459,460,461,462,463,465,466); BROAD_EXCEPT(x1 @ 123).
- Dead callables in this file: `ForensicEvidence.duration_ms` L88, `MouthForensicEngine.run_all_pillars` L97, `MouthForensicEngine._verify_p1_boundaries` L139, `MouthForensicEngine._verify_p2_synthesis` L168, `MouthForensicEngine._verify_p3_dispatcher` L203, `MouthForensicEngine._verify_p4_memory` L254, `MouthForensicEngine._verify_p5_interrupt_reflex` L298, `MouthForensicEngine._verify_p6_hardware_auth` L324, `MouthForensicEngine._verify_p7_diagnostics` L353, `MouthForensicEngine._verify_p8_failure_injection` L384.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 11 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/tools/runtime_forensic_engine.py`

### Q1. WHAT IS IT?

Module docstring: *ULTRON Runtime Architectural Forensic Execution Engine ====================================================== Autonomous forensic engine designed to discover, initialize, execute, observe, stress, and*

- Path: `Runtime/tools/runtime_forensic_engine.py:1-661` (verified length 661 lines, 32772 bytes).
- Classes: `ForensicEvidence` L81-101 (bases: object, 4 methods); `RuntimeForensicEngine` L104-655 (bases: object, 14 methods).
- Owned state: instance attributes `ForensicEvidence.pillar_id` L83, `ForensicEvidence.title` L84, `ForensicEvidence.passed` L85, `ForensicEvidence.findings` L86, `ForensicEvidence.errors` L87, `ForensicEvidence.metrics` L88, `ForensicEvidence.duration_ms` L89, `RuntimeForensicEngine.evidences` L108, `RuntimeForensicEngine.runtime_root` L109
- Concurrency evidence: none detected
- In-edges: 233, out-edges: 152.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/runtime_forensic_engine.py` x86 (e.g. `RuntimeForensicEngine._generate_forensic_summary`); `Runtime/tools/mouth_forensic_engine.py` x60 (e.g. `ForensicEvidence.log`); `Runtime/tools/ear_forensic_engine.py` x46 (e.g. `ForensicEvidence.log`); `Runtime/tools/eye_forensic_engine.py` x41 (e.g. `ForensicEvidence.log`).

Outgoing callees/channels: `CALL ForensicEvidence.log` x42; `CALL ForensicEvidence.error` x37; `CALL RuntimeContext.get_instance` x8; `CALL ForensicEvidence.record_metric` x5; `CALL RawDevice` x3; `CALL DeviceBuilder.build` x3; `CALL SleepStateMachine.transition_to` x3; `CALL ProtocolHandler.generate_key_pair` x2; `CALL ProtocolHandler.agree_session_key` x2; `CALL DeviceWatcher.trigger_hotplug_event` x2; `CALL DeviceManager.get_device` x2; `CALL ForensicEvidence.__init__` x1.

Evidence lines: `Runtime/tools/runtime_forensic_engine.py:134 -> Runtime/tools/ear_forensic_engine.py:ForensicEvidence.__init__`, `Runtime/tools/runtime_forensic_engine.py:147 -> Runtime/tools/runtime_forensic_engine.py:RuntimeForensicEngine._generate_forensic_summary`, `Runtime/tools/runtime_forensic_engine.py:157 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`, `Runtime/tools/runtime_forensic_engine.py:162 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/runtime_forensic_engine.py:164 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`, `Runtime/tools/runtime_forensic_engine.py:183 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/runtime_forensic_engine.py:196 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.error`, `Runtime/tools/runtime_forensic_engine.py:198 -> Runtime/tools/runtime_forensic_engine.py:ForensicEvidence.log`.

```mermaid
flowchart LR
  nForensicEvidence["ForensicEvidence (L81-101)"]
  nRuntimeForensicEngine["RuntimeForensicEngine (L104-655)"]
  nRuntimeForensicEngine_run_all_pillars -->|"__init__"| t_nForensicEvidenceForensicEvidence___init__["ForensicEvidence.__init__ @Runtime/tools/ear_forensic_engine.py"]
  nRuntimeForensicEngine_run_all_pillars -->|"_generate_forensic_summary"| t_nRuntimeForensicEngineRuntimeForensicEngine__generate_forensi["RuntimeForensicEngine._generate_forensic_summary @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p1_discovery_and_boundaries -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p1_discovery_and_boundaries -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p2_boot_and_hardware -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nRuntimeForensicEngine__verify_p2_boot_and_hardware -->|"bootstrap_runtime"| t_nbootstrap_runtimebootstrap_runtime["bootstrap_runtime @Runtime/core/bootstrap.py"]
  nRuntimeForensicEngine__verify_p2_boot_and_hardware -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p2_boot_and_hardware -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p2_boot_and_hardware -->|"record_metric"| t_nForensicEvidenceForensicEvidence_record_metric["ForensicEvidence.record_metric @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p3_registries_and_transactions -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nRuntimeForensicEngine__verify_p3_registries_and_transactions -.->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p3_registries_and_transactions -.->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p3_registries_and_transactions -->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nRuntimeForensicEngine__verify_p3_registries_and_transactions -->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"__init__"| t_nDriverManagerDriverManager___init__["DriverManager.__init__ @Runtime/core/driver_manager.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"DriverManager"| t_nDriverManagerDriverManager["DriverManager @Runtime/core/driver_manager.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"Driver"| t_nDriverDriver["Driver @Runtime/core/driver.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"register_driver"| t_nDriverManagerDriverManager_register_driver["DriverManager.register_driver @Runtime/core/driver_manager.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"resolve_and_match"| t_nDriverManagerDriverManager_resolve_and_match["DriverManager.resolve_and_match @Runtime/core/driver_manager.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p4_drivers_and_adapters -->|"create_adapter"| t_nAdapterFactoryAdapterFactory_create_adapter["AdapterFactory.create_adapter @Runtime/core/adapters/adapter_factory.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"__init__"| t_nBodyManagerBodyManager___init__["BodyManager.__init__ @Connector/body_manager.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"BodyManager"| t_nBodyManagerBodyManager["BodyManager @Runtime/managers/body_manager.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"__init__"| t_nOrganManagerOrganManager___init__["OrganManager.__init__ @Runtime/managers/organ_manager.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"OrganManager"| t_nOrganManagerOrganManager["OrganManager @Runtime/managers/organ_manager.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"instantiate_body"| t_nBodyManagerBodyManager_instantiate_body["BodyManager.instantiate_body @Runtime/managers/body_manager.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"register_organs"| t_nOrganManagerOrganManager_register_organs["OrganManager.register_organs @Runtime/managers/organ_manager.py"]
  nRuntimeForensicEngine__verify_p5_bodies_and_organs -->|"get_organ_status"| t_nOrganManagerOrganManager_get_organ_status["OrganManager.get_organ_status @Runtime/managers/organ_manager.py"]
  nRuntimeForensicEngine__verify_p6_protocol_and_crypto -->|"generate_key_pair"| t_nProtocolHandlerProtocolHandler_generate_key_pair["ProtocolHandler.generate_key_pair @Runtime/protocol/protocol_handler.py"]
  nRuntimeForensicEngine__verify_p6_protocol_and_crypto -->|"error"| t_nForensicEvidenceForensicEvidence_error["ForensicEvidence.error @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p6_protocol_and_crypto -->|"log"| t_nForensicEvidenceForensicEvidence_log["ForensicEvidence.log @Runtime/tools/runtime_forensic_engine.py"]
  nRuntimeForensicEngine__verify_p6_protocol_and_crypto -->|"agree_session_key"| t_nProtocolHandlerProtocolHandler_agree_session_key["ProtocolHandler.agree_session_key @Runtime/protocol/protocol_handler.py"]
  nRuntimeForensicEngine__verify_p6_protocol_and_crypto -->|"encrypt_payload"| t_nProtocolHandlerProtocolHandler_encrypt_payload["ProtocolHandler.encrypt_payload @Runtime/protocol/protocol_handler.py"]
  nRuntimeForensicEngine__verify_p6_protocol_and_crypto -->|"decrypt_payload"| t_nProtocolHandlerProtocolHandler_decrypt_payload["ProtocolHandler.decrypt_payload @Runtime/protocol/protocol_handler.py"]
  nRuntimeForensicEngine__verify_p7_services_and_telemetry -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nRuntimeForensicEngine__verify_p7_services_and_telemetry -->|"__init__"| t_nDiagnosticsServiceDiagnosticsService___init__["DiagnosticsService.__init__ @Runtime/services/diagnostics.py"]
  i_nEarForensicEngine__verify_p1_boundariesRuntime_tools_ear_for["EarForensicEngine._verify_p1_boundaries"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p1_boundariesRuntime_tools_ear_for["EarForensicEngine._verify_p1_boundaries"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p1_boundariesRuntime_tools_ear_for["EarForensicEngine._verify_p1_boundaries"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p1_boundariesRuntime_tools_ear_for["EarForensicEngine._verify_p1_boundaries"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p2_cochleaRuntime_tools_ear_forens["EarForensicEngine._verify_p2_cochlea"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p2_cochleaRuntime_tools_ear_forens["EarForensicEngine._verify_p2_cochlea"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p2_cochleaRuntime_tools_ear_forens["EarForensicEngine._verify_p2_cochlea"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p2_cochleaRuntime_tools_ear_forens["EarForensicEngine._verify_p2_cochlea"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p2_cochleaRuntime_tools_ear_forens["EarForensicEngine._verify_p2_cochlea"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p3_localizationRuntime_tools_ear_f["EarForensicEngine._verify_p3_localization"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p3_localizationRuntime_tools_ear_f["EarForensicEngine._verify_p3_localization"] --> nRuntime_tools_runtime_forensic_engine_py
  i_nEarForensicEngine__verify_p3_localizationRuntime_tools_ear_f["EarForensicEngine._verify_p3_localization"] --> nRuntime_tools_runtime_forensic_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RuntimeForensicEngine.run_all_pillars` L134 -> `ForensicEvidence.__init__` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine.run_all_pillars` L147 -> `RuntimeForensicEngine._generate_forensic_summary` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p1_discovery_and_boundaries` L157 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p1_discovery_and_boundaries` L162 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p1_discovery_and_boundaries` L164 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p1_discovery_and_boundaries` L183 -> `ForensicEvidence.error` [CALL/CONDITIONAL]
1. `RuntimeForensicEngine._verify_p1_discovery_and_boundaries` L196 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p1_discovery_and_boundaries` L198 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p2_boot_and_hardware` L204 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p2_boot_and_hardware` L209 -> `bootstrap_runtime` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p2_boot_and_hardware` L213 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p2_boot_and_hardware` L216 -> `ForensicEvidence.log` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p2_boot_and_hardware` L217 -> `ForensicEvidence.record_metric` [CALL/LIVE_WIRED]
1. `RuntimeForensicEngine._verify_p2_boot_and_hardware` L221 -> `ForensicEvidence.error` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 138, 182, 289)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ULTRON Runtime Architectural Forensic Execution Engine ====================================================== Autonomous forensic engine designed to discover, initialize, execute, observe, stress, and*.
- [INFERRED] Class-level contract: *Executes live architectural verification across the 11 pillars of the Runtime subsystem.*.
- [INFERRED] The file is a Runtime module wired through 61 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 152 verified out-edge(s) and 233 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: health-checked supervision with backoff, versus per-call try/except logging.
- Canon anchor: Laws 4, 15 (fault isolation, error as information) (`05 §3.4 circuit isolation`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/tools/runtime_forensic_engine.py:138, 182 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Runtime/tools/runtime_forensic_engine.py:289 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x19 @ 93,98,112,113,114,115,133,145,643,644,645,648,649,650,651,652,653,654,655); BROAD_EXCEPT(x2 @ 138,182); SILENT_EXCEPT_PASS(x1 @ 289).
- Dead callables in this file: `RuntimeForensicEngine.run_all_pillars` L111, `RuntimeForensicEngine._verify_p1_discovery_and_boundaries` L153, `RuntimeForensicEngine._verify_p2_boot_and_hardware` L203, `RuntimeForensicEngine._verify_p3_registries_and_transactions` L249, `RuntimeForensicEngine._verify_p4_drivers_and_adapters` L305, `RuntimeForensicEngine._verify_p5_bodies_and_organs` L367, `RuntimeForensicEngine._verify_p6_protocol_and_crypto` L399, `RuntimeForensicEngine._verify_p7_services_and_telemetry` L447, `RuntimeForensicEngine._verify_p8_failure_and_recovery` L475, `RuntimeForensicEngine._verify_p9_hotplug_lifecycle` L515.
- 10 conditional wire(s) fire only under feature/config guards: ForensicEvidence.error, ForensicEvidence.error, ForensicEvidence.log, ForensicEvidence.error, ForensicEvidence.log.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## Non-Python in-scope assets (C++ cores, YAML/JSON contracts)

These files are inside the mandated scope (`.cpp`, `.h`, core `.yaml/.json`). They carry no Python call graph, so wiring is proven by name reference from source instead.

### `Runtime/config.json`

**Q1. WHAT IS IT?** `Runtime/config.json:1-12` (348 bytes, 12 lines). Declaration count: 8. Top declarations: key `connector_url` L2, key `heartbeat_interval_sec` L3, key `saliency_threshold` L4, key `max_fps` L5, key `log_level` L6, key `allow_simulation` L7, key `verification_paths` L8, key `installation_id` L11.

**Q2. HOW IS IT WIRED?** Referenced by name at `Runtime/core/bootstrap.py:125`, `Runtime/core/identity.py:298`, `Runtime/runtime_verification/test_identity.py:87`, `Runtime/runtime_verification/test_identity.py:151`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["Runtime/config.json"]
  f -->|read| c["Runtime/core/bootstrap.py"]
```

### `Runtime/diagnostics_reports/report_1790722470622.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470622.json:1-8` (397 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470622.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470636.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470636.json:1-8` (397 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470636.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470649.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470649.json:1-8` (397 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470649.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470662.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470662.json:1-8` (397 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470662.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470675.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470675.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470675.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470688.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470688.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470688.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470701.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470701.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470701.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470715.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470715.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470715.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470728.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470728.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470728.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470741.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470741.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470741.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470755.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470755.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470755.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470768.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470768.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470768.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470782.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470782.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470782.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470796.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470796.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470796.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470809.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470809.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470809.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470823.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470823.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470823.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470836.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470836.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470836.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470849.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470849.json:1-8` (395 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470849.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470862.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470862.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470862.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/diagnostics_reports/report_1790722470876.json`

**Q1. WHAT IS IT?** `Runtime/diagnostics_reports/report_1790722470876.json:1-8` (398 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `runtime_id` L3, key `device_id` L4, key `state` L5, key `exception` L6, key `traceback` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/diagnostics_reports/report_1790722470876.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/platform/cpp/include/device_listener.h`

**Q1. WHAT IS IT?** `Runtime/platform/cpp/include/device_listener.h:1-13` (313 bytes, 13 lines). Declaration count: 1. Top declarations: define `DEVICE_LISTENER_H` L2.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 1 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 1,2,14,20 (`05 §3.1`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Runtime/platform/cpp/include/device_listener.h"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/platform/cpp/src/device_listener.cpp`

**Q1. WHAT IS IT?** `Runtime/platform/cpp/src/device_listener.cpp:1-94` (2661 bytes, 94 lines). Declaration count: 7. Top declarations: include `windows.h` L2, include `dbt.h` L3, include `thread` L4, include `mutex` L5, include `iostream` L6, function `MessageWindowProc` L18, function `MessageThreadLoop` L31.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 7 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 1,2,14,20 (`05 §3.1`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Runtime/platform/cpp/src/device_listener.cpp"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/plugins/adapters/plugin.json`

**Q1. WHAT IS IT?** `Runtime/plugins/adapters/plugin.json:1-13` (402 bytes, 13 lines). Declaration count: 11. Top declarations: key `name` L2, key `version` L3, key `runtime_version` L4, key `api_version` L5, key `adapter_version` L6, key `author` L7, key `entrypoint` L8, key `supported_devices` L9, key `dependencies` L10, key `permissions` L11, key `signature` L12.

**Q2. HOW IS IT WIRED?** Referenced by name at `Runtime/runtime_verification/test_adapter_manager.py:231`, `Runtime/runtime_verification/test_adapter_manager.py:248`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["Runtime/plugins/adapters/plugin.json"]
  f -->|read| c["Runtime/runtime_verification/test_adapter_manager.py"]
```

### `Runtime/profiles/android_phone.json`

**Q1. WHAT IS IT?** `Runtime/profiles/android_phone.json:1-14` (281 bytes, 14 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/android_phone.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/android_tablet.json`

**Q1. WHAT IS IT?** `Runtime/profiles/android_tablet.json:1-14` (283 bytes, 14 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/android_tablet.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/cloud_vm.json`

**Q1. WHAT IS IT?** `Runtime/profiles/cloud_vm.json:1-10` (230 bytes, 10 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/cloud_vm.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/docker.json`

**Q1. WHAT IS IT?** `Runtime/profiles/docker.json:1-12` (245 bytes, 12 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/docker.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/drone.json`

**Q1. WHAT IS IT?** `Runtime/profiles/drone.json:1-12` (239 bytes, 12 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/drone.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/gaming_laptop.json`

**Q1. WHAT IS IT?** `Runtime/profiles/gaming_laptop.json:1-15` (307 bytes, 15 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/gaming_laptop.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/jetson.json`

**Q1. WHAT IS IT?** `Runtime/profiles/jetson.json:1-13` (265 bytes, 13 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/jetson.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/mini_pc.json`

**Q1. WHAT IS IT?** `Runtime/profiles/mini_pc.json:1-12` (244 bytes, 12 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/mini_pc.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/raspberry_pi.json`

**Q1. WHAT IS IT?** `Runtime/profiles/raspberry_pi.json:1-13` (268 bytes, 13 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/raspberry_pi.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/robot.json`

**Q1. WHAT IS IT?** `Runtime/profiles/robot.json:1-13` (257 bytes, 13 lines). Declaration count: 7. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/robot.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/profiles/windows_laptop.json`

**Q1. WHAT IS IT?** `Runtime/profiles/windows_laptop.json:1-17` (333 bytes, 17 lines). Declaration count: 8. Top declarations: key `profile_name` L2, key `hardware_category` L3, key `limits` L4, key `max_ram_mb` L5, key `max_vram_mb` L6, key `cpu_throttle_pct` L7, key `mandatory_organs` L9, key `dormant_organs` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/profiles/windows_laptop.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_08-06-29.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_08-06-29.json:1-8` (190 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_08-06-29.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_09-53-05.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_09-53-05.json:1-8` (191 bytes, 8 lines). Declaration count: 6. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_09-53-05.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_09-53-26.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_09-53-26.json:1-403` (17136 bytes, 403 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_09-53-26.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_09-56-10.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_09-56-10.json:1-385` (15610 bytes, 385 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_09-56-10.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_10-29-14.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_10-29-14.json:1-387` (15803 bytes, 387 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_10-29-14.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_10-30-19.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_10-30-19.json:1-387` (15807 bytes, 387 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_10-30-19.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_10-43-19.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_10-43-19.json:1-387` (15804 bytes, 387 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_10-43-19.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_10-50-10.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_10-50-10.json:1-387` (15807 bytes, 387 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_10-50-10.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_11-01-14.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_11-01-14.json:1-372` (15638 bytes, 372 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_11-01-14.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_11-02-15.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_11-02-15.json:1-388` (15888 bytes, 388 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_11-02-15.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_11-07-43.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_11-07-43.json:1-388` (15888 bytes, 388 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_11-07-43.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_11-14-43.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_11-14-43.json:1-388` (15885 bytes, 388 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_11-14-43.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-08-24_11-21-11.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-08-24_11-21-11.json:1-388` (15884 bytes, 388 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-08-24_11-21-11.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/report_2026-12-12_02-19-51.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/report_2026-12-12_02-19-51.json:1-395` (16510 bytes, 395 lines). Declaration count: 226. Top declarations: key `timestamp` L2, key `verdict` L3, key `score` L4, key `duration_seconds` L5, key `warnings_count` L6, key `results` L7, key `name` L9, key `level` L10, key `status` L11, key `score` L12, key `duration_sec` L13, key `errors` L14.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/report_2026-12-12_02-19-51.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/runtime_verification/reports/summary.json`

**Q1. WHAT IS IT?** `Runtime/runtime_verification/reports/summary.json:1-7` (150 bytes, 7 lines). Declaration count: 5. Top declarations: key `status` L2, key `score` L3, key `coverage` L4, key `warnings` L5, key `duration_seconds` L6.

**Q2. HOW IS IT WIRED?** Referenced by name at `Runtime/runtime_verification/runner.py:221`, `Runtime/runtime_verification/runner.py:222`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["Runtime/runtime_verification/reports/summary.json"]
  f -->|read| c["Runtime/runtime_verification/runner.py"]
```

### `Runtime/schemas/ack.json`

**Q1. WHAT IS IT?** `Runtime/schemas/ack.json:1-16` (265 bytes, 16 lines). Declaration count: 8. Top declarations: key `$schema` L2, key `type` L3, key `properties` L4, key `command_id` L5, key `type` L6, key `status` L8, key `type` L9, key `required` L12.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/schemas/ack.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/schemas/body_info.json`

**Q1. WHAT IS IT?** `Runtime/schemas/body_info.json:1-16` (259 bytes, 16 lines). Declaration count: 8. Top declarations: key `$schema` L2, key `type` L3, key `properties` L4, key `body_id` L5, key `type` L6, key `status` L8, key `type` L9, key `required` L12.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/schemas/body_info.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/schemas/capability_info.json`

**Q1. WHAT IS IT?** `Runtime/schemas/capability_info.json:1-16` (269 bytes, 16 lines). Declaration count: 8. Top declarations: key `$schema` L2, key `type` L3, key `properties` L4, key `has_camera` L5, key `type` L6, key `has_mic` L8, key `type` L9, key `required` L12.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/schemas/capability_info.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/schemas/command.json`

**Q1. WHAT IS IT?** `Runtime/schemas/command.json:1-16` (265 bytes, 16 lines). Declaration count: 8. Top declarations: key `$schema` L2, key `type` L3, key `properties` L4, key `command_id` L5, key `type` L6, key `action` L8, key `type` L9, key `required` L12.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/schemas/command.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/schemas/device_info.json`

**Q1. WHAT IS IT?** `Runtime/schemas/device_info.json:1-20` (336 bytes, 20 lines). Declaration count: 10. Top declarations: key `$schema` L2, key `type` L3, key `properties` L4, key `device_id` L5, key `type` L6, key `os_name` L8, key `type` L9, key `cpu_cores` L11, key `type` L12, key `required` L15.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/schemas/device_info.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/schemas/health.json`

**Q1. WHAT IS IT?** `Runtime/schemas/health.json:1-16` (273 bytes, 16 lines). Declaration count: 8. Top declarations: key `$schema` L2, key `type` L3, key `properties` L4, key `status` L5, key `type` L6, key `uptime_seconds` L8, key `type` L9, key `required` L12.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/schemas/health.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/schemas/heartbeat.json`

**Q1. WHAT IS IT?** `Runtime/schemas/heartbeat.json:1-28` (471 bytes, 28 lines). Declaration count: 14. Top declarations: key `$schema` L2, key `type` L3, key `properties` L4, key `type` L5, key `const` L6, key `session_id` L8, key `type` L9, key `runtime_id` L11, key `type` L12, key `timestamp` L14, key `type` L15, key `status` L17.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/schemas/heartbeat.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/schemas/runtime_registration.json`

**Q1. WHAT IS IT?** `Runtime/schemas/runtime_registration.json:1-28` (490 bytes, 28 lines). Declaration count: 14. Top declarations: key `$schema` L2, key `type` L3, key `properties` L4, key `type` L5, key `const` L6, key `device_id` L8, key `type` L9, key `installation_id` L11, key `type` L12, key `runtime_id` L14, key `type` L15, key `body_type` L17.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/schemas/runtime_registration.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/schemas/telemetry.json`

**Q1. WHAT IS IT?** `Runtime/schemas/telemetry.json:1-20` (356 bytes, 20 lines). Declaration count: 10. Top declarations: key `$schema` L2, key `type` L3, key `properties` L4, key `cpu_usage_pct` L5, key `type` L6, key `ram_usage_mb` L8, key `type` L9, key `tick_count` L11, key `type` L12, key `required` L15.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12,20 (`01 §3.6`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["Runtime/schemas/telemetry.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

