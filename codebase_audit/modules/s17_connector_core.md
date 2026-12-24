# Slice `s17_connector_core` — Connector Core (event bus, body managers)

**Files in slice:** 20 | **Lines:** 1942 | **Verified edges:** 46 | **Dead callables:** 35

**Canon anchor:** Laws 5, 12, 20 (one self many bodies, capability contracts) — `05 §2.1 CapabilityAdvertisement`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `Connector/__init__.py` | 6 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `Connector/body_manager.py` | 90 | 2 | 0 | 2 | 25 | 0 | AST_FULL_SCAN |
| 3 | `Connector/bridge_guard.py` | 60 | 1 | 0 | 0 | 6 | 0 | AST_FULL_SCAN |
| 4 | `Connector/capability_negotiation.py` | 59 | 2 | 0 | 1 | 11 | 0 | AST_FULL_SCAN |
| 5 | `Connector/command_router.py` | 157 | 3 | 0 | 2 | 15 | 2 | AST_FULL_SCAN |
| 6 | `Connector/compatibility.py` | 62 | 1 | 0 | 0 | 5 | 0 | AST_FULL_SCAN |
| 7 | `Connector/config_manager.py` | 29 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 8 | `Connector/connector_event_bus.py` | 178 | 2 | 0 | 6 | 60 | 5 | AST_FULL_SCAN |
| 9 | `Connector/discovery_manager.py` | 68 | 1 | 0 | 0 | 0 | 3 | AST_FULL_SCAN |
| 10 | `Connector/health_manager.py` | 115 | 1 | 0 | 4 | 6 | 5 | AST_FULL_SCAN |
| 11 | `Connector/identity_system.py` | 27 | 1 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 12 | `Connector/organ_memory.py` | 68 | 1 | 0 | 4 | 12 | 4 | AST_FULL_SCAN |
| 13 | `Connector/organ_registry.py` | 86 | 2 | 0 | 3 | 2 | 2 | AST_FULL_SCAN |
| 14 | `Connector/plugin_loader.py` | 25 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 15 | `Connector/sandbox_body_agent.py` | 529 | 1 | 7 | 23 | 18 | 32 | AST_FULL_SCAN |
| 16 | `Connector/security.py` | 165 | 3 | 0 | 0 | 6 | 0 | AST_FULL_SCAN |
| 17 | `Connector/telemetry_manager.py` | 40 | 1 | 0 | 0 | 7 | 0 | AST_FULL_SCAN |
| 18 | `Connector/time_sync_manager.py` | 39 | 1 | 0 | 0 | 12 | 2 | AST_FULL_SCAN |
| 19 | `Connector/version_manager.py` | 27 | 1 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 20 | `Connector/watchdog.py` | 112 | 1 | 0 | 1 | 11 | 1 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_CONNECTOR -.-> nSG_RUNTIME
```


---

## `Connector/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Connector layer package initialization. Defines public APIs for sensory and device-facing adapters.*

- Path: `Connector/__init__.py:1-6` (verified length 6 lines, 131 bytes).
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

- [INFERRED] Stated intent: *Connector layer package initialization. Defines public APIs for sensory and device-facing adapters.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/body_manager.py`

### Q1. WHAT IS IT?

- Path: `Connector/body_manager.py:1-90` (verified length 90 lines, 3387 bytes).
- Classes: `BodyRegistration` L8-33 (bases: object, 2 methods); `BodyManager` L35-90 (bases: object, 7 methods).
- Owned state: instance attributes `BodyRegistration.body_id` L21, `BodyRegistration.raw_body_type` L22, `BodyRegistration.body_type` L23, `BodyRegistration.raw_name` L24, `BodyRegistration.instance_index` L25, `BodyRegistration.display_name` L27, `BodyRegistration.capabilities` L28, `BodyRegistration.status` L29, `BodyManager._bodies` L41, `BodyManager._type_counters` L42, `BodyManager._lock` L43
- Concurrency evidence: none detected
- In-edges: 25, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_device_validation.py` x5 (e.g. `BodyManager.__init__`); `Connector/verification/connector_multi_body_validation.py` x5 (e.g. `BodyManager.__init__`); `Connector/verification/connector_thread_safety_validation.py` x5 (e.g. `BodyManager.__init__`); `Connector/verification/connector_architecture_validation.py` x3 (e.g. `BodyManager.__init__`); `Connector/body_manager.py` x2 (e.g. `BodyManager.get_next_instance_index`); `Connector/adapters/android_connector_adapter.py` x2 (e.g. `BodyManager.__init__`); `Runtime/core/bootstrap.py` x1 (e.g. `BodyManager.__init__`); `Runtime/core/device_manager.py` x1 (e.g. `BodyManager.__init__`); `Runtime/tools/runtime_forensic_engine.py` x1 (e.g. `BodyManager.__init__`).

Outgoing callees/channels: `CALL BodyManager.get_next_instance_index` x1; `CALL BodyRegistration.__init__` x1.

Evidence lines: `Connector/body_manager.py:65 -> Connector/body_manager.py:BodyManager.get_next_instance_index`, `Connector/body_manager.py:67 -> Connector/body_manager.py:BodyRegistration.__init__`.

```mermaid
flowchart LR
  nBodyRegistration["BodyRegistration (L8-33)"]
  nBodyManager["BodyManager (L35-90)"]
  nBodyManager_register_body -->|"get_next_instance_index"| t_nBodyManagerBodyManager_get_next_instance_index["BodyManager.get_next_instance_index @Connector/body_manager.py"]
  nBodyManager_register_body -->|"__init__"| t_nBodyRegistrationBodyRegistration___init__["BodyRegistration.__init__ @Connector/body_manager.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_240____Connector_["bootstrap_runtime"] --> nConnector_body_manager_py
  i_nDeviceManager_bootstrap_all_available_devicesRuntime_core_de["DeviceManager.bootstrap_all_available_devices"] --> nConnector_body_manager_py
  i_nRuntimeForensicEngine__verify_p5_bodies_and_organsRuntime_to["RuntimeForensicEngine._verify_p5_bodies_and_organs"] --> nConnector_body_manager_py
  i_nBodyManager_register_bodyConnector_body_manager_py_65____Con["BodyManager.register_body"] --> nConnector_body_manager_py
  i_nBodyManager_register_bodyConnector_body_manager_py_67____Con["BodyManager.register_body"] --> nConnector_body_manager_py
  i_nAndroidConnectorAdapter___init__Connector_adapters_android_c["AndroidConnectorAdapter.__init__"] --> nConnector_body_manager_py
  i_nAndroidConnectorAdapter___init__Connector_adapters_android_c["AndroidConnectorAdapter.__init__"] --> nConnector_body_manager_py
  i_nConnectorArchitectureValidation_runConnector_verification_co["ConnectorArchitectureValidation.run"] --> nConnector_body_manager_py
  i_nConnectorArchitectureValidation_runConnector_verification_co["ConnectorArchitectureValidation.run"] --> nConnector_body_manager_py
  i_nConnectorArchitectureValidation_runConnector_verification_co["ConnectorArchitectureValidation.run"] --> nConnector_body_manager_py
  i_nConnectorDeviceValidation_runConnector_verification_connecto["ConnectorDeviceValidation.run"] --> nConnector_body_manager_py
  i_nConnectorDeviceValidation_runConnector_verification_connecto["ConnectorDeviceValidation.run"] --> nConnector_body_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BodyManager.register_body` L65 -> `BodyManager.get_next_instance_index` [CALL/LIVE_WIRED]
1. `BodyManager.register_body` L67 -> `BodyRegistration.__init__` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Metadata representation of a registered Body Runtime Instance. Follows canonical naming: <PlatformType> Body #<Index> (<HumanFriendlyName>)*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 25 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `BodyRegistration.name` L32.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Connector/bridge_guard.py`

### Q1. WHAT IS IT?

- Path: `Connector/bridge_guard.py:1-60` (verified length 60 lines, 2467 bytes).
- Classes: `SensorBridgeGuard` L7-60 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/connector/runtime_connector_bridge.py` x3 (e.g. `SensorBridgeGuard.register_bridge`); `Connector/connector_event_bus.py` x3 (e.g. `SensorBridgeGuard.is_bridge_active`).

```mermaid
flowchart LR
  nSensorBridgeGuard["SensorBridgeGuard (L7-60)"]
  i_nRuntimeConnectorBridge_startRuntime_connector_runtime_connec["RuntimeConnectorBridge.start"] --> nConnector_bridge_guard_py
  i_nRuntimeConnectorBridge_stopRuntime_connector_runtime_connect["RuntimeConnectorBridge.stop"] --> nConnector_bridge_guard_py
  i_nRuntimeConnectorBridge__on_active_sensor_eventRuntime_connec["RuntimeConnectorBridge._on_active_sensor_event"] --> nConnector_bridge_guard_py
  i_nConnectorStreamBridge__on_active_sensor_eventConnector_conne["ConnectorStreamBridge._on_active_sensor_event"] --> nConnector_bridge_guard_py
  i_nConnectorStreamBridge_start_passive_streamConnector_connecto["ConnectorStreamBridge.start_passive_stream"] --> nConnector_bridge_guard_py
  i_nConnectorStreamBridge_stop_passive_streamConnector_connector["ConnectorStreamBridge.stop_passive_stream"] --> nConnector_bridge_guard_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Guarantees exactly ONE active sensory bridge between ConnectorEventBus and ExecutiveTriggerBus. Prevents duplicate SENSOR_EVENT interrupts from being dispatched on every physical stimulus.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SensorBridgeGuard.reset` L56.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Connector/capability_negotiation.py`

### Q1. WHAT IS IT?

- Path: `Connector/capability_negotiation.py:1-59` (verified length 59 lines, 2708 bytes).
- Classes: `CapacityState` L6-17 (bases: object, 2 methods); `CapabilityNegotiator` L19-59 (bases: object, 5 methods).
- Owned state: instance attributes `CapacityState.current` L8, `CapacityState.maximum` L9, `CapacityState.reserved` L10, `CapabilityNegotiator._capacities` L25
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_capability_validation.py` x8 (e.g. `CapabilityNegotiator.__init__`); `Connector/adapters/android_connector_adapter.py` x2 (e.g. `CapabilityNegotiator.__init__`); `Connector/capability_negotiation.py` x1 (e.g. `CapacityState.__init__`).

Outgoing callees/channels: `CALL CapacityState.__init__` x1.

Evidence lines: `Connector/capability_negotiation.py:30 -> Connector/capability_negotiation.py:CapacityState.__init__`.

```mermaid
flowchart LR
  nCapacityState["CapacityState (L6-17)"]
  nCapabilityNegotiator["CapabilityNegotiator (L19-59)"]
  nCapabilityNegotiator_register_capacity -->|"__init__"| t_nCapacityStateCapacityState___init__["CapacityState.__init__ @Connector/capability_negotiation.py"]
  i_nCapabilityNegotiator_register_capacityConnector_capability_n["CapabilityNegotiator.register_capacity"] --> nConnector_capability_negotiation_py
  i_nAndroidConnectorAdapter___init__Connector_adapters_android_c["AndroidConnectorAdapter.__init__"] --> nConnector_capability_negotiation_py
  i_nAndroidConnectorAdapter___init__Connector_adapters_android_c["AndroidConnectorAdapter.__init__"] --> nConnector_capability_negotiation_py
  i_nConnectorCapabilityValidation_runConnector_verification_conn["ConnectorCapabilityValidation.run"] --> nConnector_capability_negotiation_py
  i_nConnectorCapabilityValidation_runConnector_verification_conn["ConnectorCapabilityValidation.run"] --> nConnector_capability_negotiation_py
  i_nConnectorCapabilityValidation_runConnector_verification_conn["ConnectorCapabilityValidation.run"] --> nConnector_capability_negotiation_py
  i_nConnectorCapabilityValidation_runConnector_verification_conn["ConnectorCapabilityValidation.run"] --> nConnector_capability_negotiation_py
  i_nConnectorCapabilityValidation_runConnector_verification_conn["ConnectorCapabilityValidation.run"] --> nConnector_capability_negotiation_py
  i_nConnectorCapabilityValidation_runConnector_verification_conn["ConnectorCapabilityValidation.run"] --> nConnector_capability_negotiation_py
  i_nConnectorCapabilityValidation_runConnector_verification_conn["ConnectorCapabilityValidation.run"] --> nConnector_capability_negotiation_py
  i_nConnectorCapabilityValidation_runConnector_verification_conn["ConnectorCapabilityValidation.run"] --> nConnector_capability_negotiation_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CapabilityNegotiator.register_capacity` L30 -> `CapacityState.__init__` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Tracks dynamic capacity matrices (Current, Maximum, Available, Reserved) and executes upscaling/downscaling matching strategies.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `CapacityState.available` L13.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Connector/command_router.py`

### Q1. WHAT IS IT?

- Path: `Connector/command_router.py:1-157` (verified length 157 lines, 6585 bytes).
- Classes: `CommandStatus` L9-15 (bases: object, 0 methods); `CommandTracker` L17-37 (bases: object, 2 methods); `CommandRouter` L39-157 (bases: object, 5 methods).
- Owned state: instance attributes `CommandTracker.command_id` L19, `CommandTracker.name` L20, `CommandTracker.data` L21, `CommandTracker.idempotency_token` L22, `CommandTracker.status` L23, `CommandTracker.created_time` L25, `CommandTracker.start_time` L26, `CommandTracker.end_time` L27, `CommandTracker.retries` L29, `CommandTracker.failure_reason` L30, `CommandTracker.result` L31, `CommandRouter._trackers` L46 (+4 more)
- Concurrency evidence: none detected
- In-edges: 15, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_command_router_validation.py` x9 (e.g. `CommandRouter.__init__`); `Connector/verification/connector_actuator_validation.py` x4 (e.g. `CommandRouter.__init__`); `Connector/command_router.py` x2 (e.g. `CommandTracker.__init__`).

Outgoing callees/channels: `CALL CommandTracker.__init__` x2.

Evidence lines: `Connector/command_router.py:78 -> Connector/command_router.py:CommandTracker.__init__`, `Connector/command_router.py:91 -> Connector/command_router.py:CommandTracker.__init__`.

```mermaid
flowchart LR
  nCommandStatus["CommandStatus (L9-15)"]
  nCommandTracker["CommandTracker (L17-37)"]
  nCommandRouter["CommandRouter (L39-157)"]
  nCommandRouter_route_command -->|"__init__"| t_nCommandTrackerCommandTracker___init__["CommandTracker.__init__ @Connector/command_router.py"]
  i_nCommandRouter_route_commandConnector_command_router_py_78___["CommandRouter.route_command"] --> nConnector_command_router_py
  i_nCommandRouter_route_commandConnector_command_router_py_91___["CommandRouter.route_command"] --> nConnector_command_router_py
  i_nConnectorActuatorValidation_runConnector_verification_connec["ConnectorActuatorValidation.run"] --> nConnector_command_router_py
  i_nConnectorActuatorValidation_runConnector_verification_connec["ConnectorActuatorValidation.run"] --> nConnector_command_router_py
  i_nConnectorActuatorValidation_runConnector_verification_connec["ConnectorActuatorValidation.run"] --> nConnector_command_router_py
  i_nConnectorActuatorValidation_runConnector_verification_connec["ConnectorActuatorValidation.run"] --> nConnector_command_router_py
  i_nConnectorCommandRouterValidation_runConnector_verification_c["ConnectorCommandRouterValidation.run"] --> nConnector_command_router_py
  i_nConnectorCommandRouterValidation_runConnector_verification_c["ConnectorCommandRouterValidation.run"] --> nConnector_command_router_py
  i_nConnectorCommandRouterValidation_runConnector_verification_c["ConnectorCommandRouterValidation.run"] --> nConnector_command_router_py
  i_nConnectorCommandRouterValidation_runConnector_verification_c["ConnectorCommandRouterValidation.run"] --> nConnector_command_router_py
  i_nConnectorCommandRouterValidation_runConnector_verification_c["ConnectorCommandRouterValidation.run"] --> nConnector_command_router_py
  i_nConnectorCommandRouterValidation_runConnector_verification_c["ConnectorCommandRouterValidation.run"] --> nConnector_command_router_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CommandRouter.route_command` L78 -> `CommandTracker.__init__` [CALL/LIVE_WIRED]
1. `CommandRouter.route_command` L91 -> `CommandTracker.__init__` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 124)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Handles downstream control commands routing from Brain Core down to target adapters/hardware APIs. Supports a strict Command Acknowledgement (ACK) cycle with detailed execution state updates. Guarante*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 15 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Connector/command_router.py:124, 124 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 124,124).
- Dead callables in this file: `CommandTracker.latency` L34, `CommandRouter.unregister_command_handler` L57, `CommandRouter.get_command_status` L155.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Connector/compatibility.py`

### Q1. WHAT IS IT?

- Path: `Connector/compatibility.py:1-62` (verified length 62 lines, 2771 bytes).
- Classes: `BrainCompatibilityScanner` L7-62 (bases: object, 2 methods).
- Owned state: instance attributes `BrainCompatibilityScanner._brain_requirements` L15
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_compatibility_validation.py` x3 (e.g. `BrainCompatibilityScanner.__init__`); `Connector/adapters/android_connector_adapter.py` x2 (e.g. `BrainCompatibilityScanner.__init__`).

```mermaid
flowchart LR
  nBrainCompatibilityScanner["BrainCompatibilityScanner (L7-62)"]
  i_nAndroidConnectorAdapter___init__Connector_adapters_android_c["AndroidConnectorAdapter.__init__"] --> nConnector_compatibility_py
  i_nAndroidConnectorAdapter___init__Connector_adapters_android_c["AndroidConnectorAdapter.__init__"] --> nConnector_compatibility_py
  i_nConnectorCompatibilityValidation_runConnector_verification_c["ConnectorCompatibilityValidation.run"] --> nConnector_compatibility_py
  i_nConnectorCompatibilityValidation_runConnector_verification_c["ConnectorCompatibilityValidation.run"] --> nConnector_compatibility_py
  i_nConnectorCompatibilityValidation_runConnector_verification_c["ConnectorCompatibilityValidation.run"] --> nConnector_compatibility_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Scans and maps raw device parameters against rigid Brain targets. Formulates transcoding/optimization configurations (upscale, downscale, crop) without modifying Brain Core requirement objects.*.
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/config_manager.py`

### Q1. WHAT IS IT?

- Path: `Connector/config_manager.py:1-29` (verified length 29 lines, 1225 bytes).
- Classes: `ConnectorConfigManager` L7-29 (bases: object, 3 methods).
- Owned state: instance attributes `ConnectorConfigManager._config` L13, `ConnectorConfigManager._lock` L14
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nConnectorConfigManager["ConnectorConfigManager (L7-29)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Centralized configuration authority. Adapters query their parameters from this manager instead of reading JSON files directly.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConnectorConfigManager.get_adapter_config` L16, `ConnectorConfigManager.update_adapter_config` L22.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Connector/connector_event_bus.py`

### Q1. WHAT IS IT?

- Path: `Connector/connector_event_bus.py:1-178` (verified length 178 lines, 7959 bytes).
- Classes: `ConnectorEventBus` L8-54 (bases: object, 5 methods); `ConnectorStreamBridge` L57-178 (bases: object, 7 methods).
- Owned state: instance attributes `ConnectorEventBus._subscriptions` L24, `ConnectorEventBus._lock` L25, `ConnectorStreamBridge.event_bus` L70, `ConnectorStreamBridge.executive_trigger_bus` L71, `ConnectorStreamBridge.perception_system` L72, `ConnectorStreamBridge.heartbeat_interval_sec` L73, `ConnectorStreamBridge._running` L74, `ConnectorStreamBridge._stop_event` L75, `ConnectorStreamBridge._thread` L76, `ConnectorStreamBridge._lock` L77
- Concurrency evidence: none detected
- In-edges: 60, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_event_bus_validation.py` x16 (e.g. `ConnectorEventBus.__init__`); `systems/executive/executive.py` x12 (e.g. `SubsystemFailed`); `Connector/verification/connector_thread_safety_validation.py` x6 (e.g. `ConnectorEventBus.__init__`); `Connector/verification/connector_stress_validation.py` x5 (e.g. `ConnectorEventBus.__init__`); `systems/brain_builder.py` x4 (e.g. `ConnectorEventBus.get_instance`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x4 (e.g. `ConnectorEventBus.get_instance`); `systems/executive/lifecycle_manager.py` x2 (e.g. `BrainStateChanged`); `Runtime/organs/mouth/system.py` x2 (e.g. `speech`); `Runtime/network/ws_server.py` x2 (e.g. `ConnectorEventBus.get_instance`); `boot_manager.py` x1 (e.g. `ConnectorEventBus.get_instance`).

Outgoing callees/channels: `CALL ConnectorEventBus.subscribe` x1; `CALL SensorBridgeGuard.is_bridge_active` x1; `CALL SensorBridgeGuard.register_bridge` x1; `THREAD_START Thread.start` x1; `CALL SensorBridgeGuard.unregister_bridge` x1; `CALL ResourceMonitor.take_snapshot` x1.

Evidence lines: `Connector/connector_event_bus.py:80 -> Connector/connector_event_bus.py:ConnectorEventBus.subscribe`, `Connector/connector_event_bus.py:117 -> Connector/bridge_guard.py:SensorBridgeGuard.is_bridge_active`, `Connector/connector_event_bus.py:135 -> Connector/bridge_guard.py:SensorBridgeGuard.register_bridge`, `Connector/connector_event_bus.py:147 -> external:Thread.start`, `Connector/connector_event_bus.py:160 -> Connector/bridge_guard.py:SensorBridgeGuard.unregister_bridge`, `Connector/connector_event_bus.py:166 -> Runtime/core/resource_monitor.py:ResourceMonitor.take_snapshot`.

Event subscriptions: `*` L80.

```mermaid
flowchart LR
  nConnectorEventBus["ConnectorEventBus (L8-54)"]
  nConnectorStreamBridge["ConnectorStreamBridge (L57-178)"]
  nConnectorStreamBridge___init__ -->|"subscribe"| t_nConnectorEventBusConnectorEventBus_subscribe["ConnectorEventBus.subscribe @Connector/connector_event_bus.py"]
  nConnectorStreamBridge__on_active_sensor_event -->|"is_bridge_active"| t_nSensorBridgeGuardSensorBridgeGuard_is_bridge_active["SensorBridgeGuard.is_bridge_active @Connector/bridge_guard.py"]
  nConnectorStreamBridge_start_passive_stream -->|"register_bridge"| t_nSensorBridgeGuardSensorBridgeGuard_register_bridge["SensorBridgeGuard.register_bridge @Connector/bridge_guard.py"]
  nConnectorStreamBridge_start_passive_stream -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nConnectorStreamBridge_stop_passive_stream -->|"unregister_bridge"| t_nSensorBridgeGuardSensorBridgeGuard_unregister_bridge["SensorBridgeGuard.unregister_bridge @Connector/bridge_guard.py"]
  nConnectorStreamBridge__passive_loop -.->|"take_snapshot"| t_nResourceMonitorResourceMonitor_take_snapshot["ResourceMonitor.take_snapshot @Runtime/core/resource_monitor.py"]
  i_nBootManager__phase7_enter_alive_state_and_supervisor_handove["BootManager._phase7_enter_alive_state_and_supervisor_handover"] --> nConnector_connector_event_bus_py
  i_nUltronRuntime_bootrun_ultron_py_366____Connector_connector_e["UltronRuntime.boot"] --> nConnector_connector_event_bus_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_275____Conn["BrainBuilder.build_brain"] --> nConnector_connector_event_bus_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_276____Conn["BrainBuilder.build_brain"] --> nConnector_connector_event_bus_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_276____Conn["BrainBuilder.build_brain"] --> nConnector_connector_event_bus_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_281____Conn["BrainBuilder.build_brain"] --> nConnector_connector_event_bus_py
  i_nExecutive__handle_subsystem_failuresystems_executive_executi["Executive._handle_subsystem_failure"] --> nConnector_connector_event_bus_py
  i_nExecutive__handle_subsystem_failuresystems_executive_executi["Executive._handle_subsystem_failure"] --> nConnector_connector_event_bus_py
  i_nExecutive__handle_subsystem_recoverysystems_executive_execut["Executive._handle_subsystem_recovery"] --> nConnector_connector_event_bus_py
  i_nExecutive__handle_living_interruptsystems_executive_executiv["Executive._handle_living_interrupt"] --> nConnector_connector_event_bus_py
  i_nExecutive__run_autonomous_living_ticksystems_executive_execu["Executive._run_autonomous_living_tick"] --> nConnector_connector_event_bus_py
  i_nExecutive__run_autonomous_living_ticksystems_executive_execu["Executive._run_autonomous_living_tick"] --> nConnector_connector_event_bus_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorStreamBridge.__init__` L80 -> `ConnectorEventBus.subscribe` [CALL/LIVE_WIRED]
1. `ConnectorStreamBridge._on_active_sensor_event` L117 -> `SensorBridgeGuard.is_bridge_active` [CALL/LIVE_WIRED]
1. `ConnectorStreamBridge.start_passive_stream` L135 -> `SensorBridgeGuard.register_bridge` [CALL/LIVE_WIRED]
1. `ConnectorStreamBridge.start_passive_stream` L147 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `ConnectorStreamBridge.stop_passive_stream` L160 -> `SensorBridgeGuard.unregister_bridge` [CALL/LIVE_WIRED]
1. `ConnectorStreamBridge._passive_loop` L166 -> `ResourceMonitor.take_snapshot` [CALL/CONDITIONAL]

Error path: 5 handler(s) degrade silently (lines 40, 53, 113, 128, 175)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Decoupled local Event Bus publisher-subscriber broker. Enables single-publisher multiple-consumer operations (Perception, Recorder, Logger, etc.)*.
- [INFERRED] The file is a Connector module wired through 5 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 6 verified out-edge(s) and 60 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at Connector/connector_event_bus.py:53, 113, 128, 175 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Connector/connector_event_bus.py:40 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 53,113,128,175); SILENT_EXCEPT_PASS(x1 @ 40).
- Dead callables in this file: `ConnectorStreamBridge.set_trigger_bus` L82, `ConnectorStreamBridge.set_perception_system` L86, `ConnectorStreamBridge._on_active_sensor_event` L90, `ConnectorStreamBridge.stop_passive_stream` L150, `ConnectorStreamBridge._passive_loop` L162.
- 1 conditional wire(s) fire only under feature/config guards: ResourceMonitor.take_snapshot.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Connector/discovery_manager.py`

### Q1. WHAT IS IT?

- Path: `Connector/discovery_manager.py:1-68` (verified length 68 lines, 2678 bytes).
- Classes: `DiscoveryManager` L14-68 (bases: object, 4 methods).
- Owned state: instance attributes `DiscoveryManager._discovered_endpoints` L21, `DiscoveryManager._lock` L22, `DiscoveryManager._is_scanning` L23
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nDiscoveryManager["DiscoveryManager (L14-68)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 3 handler(s) degrade silently (lines 45, 58)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Scans real network interfaces, active local sockets, and dynamic peripheral arrival channels. Strictly adheres to Reality Preservation Principle: returns true OS discovered interfaces and active endpo*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Connector/discovery_manager.py:58, 45 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Connector/discovery_manager.py:58 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 58,45); SILENT_EXCEPT_PASS(x1 @ 58).
- Dead callables in this file: `DiscoveryManager.start_scanning` L25, `DiscoveryManager.get_discovered_endpoints` L63, `DiscoveryManager.stop_scanning` L67.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Connector/health_manager.py`

### Q1. WHAT IS IT?

- Path: `Connector/health_manager.py:1-115` (verified length 115 lines, 4320 bytes).
- Classes: `HealthManager` L14-115 (bases: object, 6 methods).
- Owned state: instance attributes `HealthManager.check_interval` L22, `HealthManager._telemetry` L23, `HealthManager._lock` L24, `HealthManager._thread` L25, `HealthManager._shutdown_event` L26
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/health_manager.py` x3 (e.g. `HealthManager._query_real_hardware_metrics`); `Connector/verification/connector_performance_validation.py` x2 (e.g. `HealthManager.__init__`); `Connector/diagnostics/health_report.py` x1 (e.g. `HealthManager.get_health_telemetry`).

Outgoing callees/channels: `CALL HealthManager._query_real_hardware_metrics` x3; `THREAD_START Thread.start` x1.

Evidence lines: `Connector/health_manager.py:23 -> Connector/health_manager.py:HealthManager._query_real_hardware_metrics`, `Connector/health_manager.py:93 -> Connector/health_manager.py:HealthManager._query_real_hardware_metrics`, `Connector/health_manager.py:102 -> external:Thread.start`, `Connector/health_manager.py:114 -> Connector/health_manager.py:HealthManager._query_real_hardware_metrics`.

```mermaid
flowchart LR
  nHealthManager["HealthManager (L14-115)"]
  nHealthManager___init__ -->|"_query_real_hardware_metrics"| t_nHealthManagerHealthManager__query_real_hardware_metrics["HealthManager._query_real_hardware_metrics @Connector/health_manager.py"]
  nHealthManager_get_health_telemetry -->|"_query_real_hardware_metrics"| t_nHealthManagerHealthManager__query_real_hardware_metrics["HealthManager._query_real_hardware_metrics @Connector/health_manager.py"]
  nHealthManager_start -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nHealthManager__health_check_loop -->|"_query_real_hardware_metrics"| t_nHealthManagerHealthManager__query_real_hardware_metrics["HealthManager._query_real_hardware_metrics @Connector/health_manager.py"]
  i_nHealthManager___init__Connector_health_manager_py_23____Conn["HealthManager.__init__"] --> nConnector_health_manager_py
  i_nHealthManager_get_health_telemetryConnector_health_manager_p["HealthManager.get_health_telemetry"] --> nConnector_health_manager_py
  i_nHealthManager__health_check_loopConnector_health_manager_py_["HealthManager._health_check_loop"] --> nConnector_health_manager_py
  i_nHealthReport_generateConnector_diagnostics_health_report_py_["HealthReport.generate"] --> nConnector_health_manager_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_health_manager_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_health_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `HealthManager.__init__` L23 -> `HealthManager._query_real_hardware_metrics` [CALL/LIVE_WIRED]
1. `HealthManager.get_health_telemetry` L93 -> `HealthManager._query_real_hardware_metrics` [CALL/LIVE_WIRED]
1. `HealthManager.start` L102 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `HealthManager._health_check_loop` L114 -> `HealthManager._query_real_hardware_metrics` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 45, 53, 66, 74, 84)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monitors real host device operational conditions: battery, CPU loads, RAM, thermal levels, storage capacities, and network metrics using psutil and real OS queries. Strictly follows Cognitive Integrit*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at Connector/health_manager.py:45, 53, 66, 74, 84 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x5 @ 45,53,66,74,84).
- Dead callables in this file: `HealthManager._health_check_loop` L111.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Connector/identity_system.py`

### Q1. WHAT IS IT?

- Path: `Connector/identity_system.py:1-27` (verified length 27 lines, 944 bytes).
- Classes: `IdentitySystem` L5-27 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x1 (e.g. `IdentitySystem.__init__`); `systems/identity/replay/manager.py` x1 (e.g. `IdentitySystem.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `IdentitySystem.__init__`); `Connector/verification/connector_api_validation.py` x1 (e.g. `IdentitySystem.generate_fingerprint`).

```mermaid
flowchart LR
  nIdentitySystem["IdentitySystem (L5-27)"]
  i_nSubsystemResolver_get_identity_systemsystems_brain_builder_p["SubsystemResolver.get_identity_system"] --> nConnector_identity_system_py
  i_nReplayManager_run_replaysystems_identity_replay_manager_py_4["ReplayManager.run_replay"] --> nConnector_identity_system_py
  i_nSubsystemResolver_get_identity_systemsystems_language_backup["SubsystemResolver.get_identity_system"] --> nConnector_identity_system_py
  i_nConnectorApiValidation_runConnector_verification_connector_a["ConnectorApiValidation.run"] --> nConnector_identity_system_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Computes immutable cryptographic fingerprints and UUID registrations for: Body, Organ, Driver, Adapter, Sensor, and Actuator. Fingerprint hash = SHA256 of (Vendor + Product + Serial + Capability + Bod*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IdentitySystem.generate_uuid_from_fingerprint` L24.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Connector/organ_memory.py`

### Q1. WHAT IS IT?

- Path: `Connector/organ_memory.py:1-68` (verified length 68 lines, 2927 bytes).
- Classes: `OrganMemoryManager` L9-68 (bases: object, 5 methods).
- Owned state: instance attributes `OrganMemoryManager.cache_dir` L16
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/organ_memory.py` x4 (e.g. `OrganMemoryManager._get_path`); `Connector/adapters/camera.py` x4 (e.g. `OrganMemoryManager.__init__`); `Connector/verification/connector_organ_memory_validation.py` x4 (e.g. `OrganMemoryManager.__init__`).

Outgoing callees/channels: `CALL OrganMemoryManager._get_path` x2; `CALL OrganMemoryManager._sanitize_cognitive_leaks` x2.

Evidence lines: `Connector/organ_memory.py:26 -> Connector/organ_memory.py:OrganMemoryManager._get_path`, `Connector/organ_memory.py:33 -> Connector/organ_memory.py:OrganMemoryManager._sanitize_cognitive_leaks`, `Connector/organ_memory.py:40 -> Connector/organ_memory.py:OrganMemoryManager._sanitize_cognitive_leaks`, `Connector/organ_memory.py:41 -> Connector/organ_memory.py:OrganMemoryManager._get_path`.

```mermaid
flowchart LR
  nOrganMemoryManager["OrganMemoryManager (L9-68)"]
  nOrganMemoryManager_load_profile -->|"_get_path"| t_nOrganMemoryManagerOrganMemoryManager__get_path["OrganMemoryManager._get_path @Connector/organ_memory.py"]
  nOrganMemoryManager_load_profile -.->|"_sanitize_cognitive_leaks"| t_nOrganMemoryManagerOrganMemoryManager__sanitize_cognitive_lea["OrganMemoryManager._sanitize_cognitive_leaks @Connector/organ_memory.py"]
  nOrganMemoryManager_save_profile -->|"_sanitize_cognitive_leaks"| t_nOrganMemoryManagerOrganMemoryManager__sanitize_cognitive_lea["OrganMemoryManager._sanitize_cognitive_leaks @Connector/organ_memory.py"]
  nOrganMemoryManager_save_profile -->|"_get_path"| t_nOrganMemoryManagerOrganMemoryManager__get_path["OrganMemoryManager._get_path @Connector/organ_memory.py"]
  i_nOrganMemoryManager_load_profileConnector_organ_memory_py_26_["OrganMemoryManager.load_profile"] --> nConnector_organ_memory_py
  i_nOrganMemoryManager_load_profileConnector_organ_memory_py_33_["OrganMemoryManager.load_profile"] --> nConnector_organ_memory_py
  i_nOrganMemoryManager_save_profileConnector_organ_memory_py_40_["OrganMemoryManager.save_profile"] --> nConnector_organ_memory_py
  i_nOrganMemoryManager_save_profileConnector_organ_memory_py_41_["OrganMemoryManager.save_profile"] --> nConnector_organ_memory_py
  i_nCameraAdapter___init__Connector_adapters_camera_py_60____Con["CameraAdapter.__init__"] --> nConnector_organ_memory_py
  i_nCameraAdapter___init__Connector_adapters_camera_py_60____Con["CameraAdapter.__init__"] --> nConnector_organ_memory_py
  i_nCameraAdapter_initializeConnector_adapters_camera_py_81____C["CameraAdapter.initialize"] --> nConnector_organ_memory_py
  i_nCameraAdapter_initializeConnector_adapters_camera_py_91____C["CameraAdapter.initialize"] --> nConnector_organ_memory_py
  i_nConnectorOrganMemoryValidation_runConnector_verification_con["ConnectorOrganMemoryValidation.run"] --> nConnector_organ_memory_py
  i_nConnectorOrganMemoryValidation_runConnector_verification_con["ConnectorOrganMemoryValidation.run"] --> nConnector_organ_memory_py
  i_nConnectorOrganMemoryValidation_runConnector_verification_con["ConnectorOrganMemoryValidation.run"] --> nConnector_organ_memory_py
  i_nConnectorOrganMemoryValidation_runConnector_verification_con["ConnectorOrganMemoryValidation.run"] --> nConnector_organ_memory_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `OrganMemoryManager.load_profile` L26 -> `OrganMemoryManager._get_path` [CALL/LIVE_WIRED]
1. `OrganMemoryManager.load_profile` L33 -> `OrganMemoryManager._sanitize_cognitive_leaks` [CALL/CONDITIONAL]
1. `OrganMemoryManager.save_profile` L40 -> `OrganMemoryManager._sanitize_cognitive_leaks` [CALL/LIVE_WIRED]
1. `OrganMemoryManager.save_profile` L41 -> `OrganMemoryManager._get_path` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 19, 34, 45)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages persistent hardware-only caches for sensory organ profiles, skipping first-time calibration when known device fingerprints are matched. Does not persist cognitive/semantic memory structures.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Connector/organ_memory.py:19, 34, 45 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x1** at Connector/organ_memory.py:34 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 19,34,45); SWALLOWED_RETURN_DEFAULT(x1 @ 34).
- 1 conditional wire(s) fire only under feature/config guards: OrganMemoryManager._sanitize_cognitive_leaks.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/organ_registry.py`

### Q1. WHAT IS IT?

- Path: `Connector/organ_registry.py:1-86` (verified length 86 lines, 3567 bytes).
- Classes: `RegistryNode` L8-14 (bases: object, 1 methods); `OrganRegistry` L16-86 (bases: object, 6 methods).
- Owned state: instance attributes `RegistryNode.node_id` L10, `RegistryNode.name` L11, `RegistryNode.node_type` L12, `RegistryNode.metadata` L13, `RegistryNode.children` L14, `OrganRegistry._roots` L23, `OrganRegistry._all_nodes` L24, `OrganRegistry._lock` L25
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/organ_registry.py` x2 (e.g. `RegistryNode.__init__`).

Outgoing callees/channels: `CALL RegistryNode.__init__` x1; `CALL RuntimeContext.get_instance` x1; `CALL OrganRegistry._build_tree_str` x1.

Evidence lines: `Connector/organ_registry.py:29 -> Connector/organ_registry.py:RegistryNode.__init__`, `Connector/organ_registry.py:47 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Connector/organ_registry.py:79 -> Connector/organ_registry.py:OrganRegistry._build_tree_str`.

```mermaid
flowchart LR
  nRegistryNode["RegistryNode (L8-14)"]
  nOrganRegistry["OrganRegistry (L16-86)"]
  nOrganRegistry_add_node -->|"__init__"| t_nRegistryNodeRegistryNode___init__["RegistryNode.__init__ @Connector/organ_registry.py"]
  nOrganRegistry_add_node -.->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nOrganRegistry_print_tree -->|"_build_tree_str"| t_nOrganRegistryOrganRegistry__build_tree_str["OrganRegistry._build_tree_str @Connector/organ_registry.py"]
  i_nOrganRegistry_add_nodeConnector_organ_registry_py_29____Conn["OrganRegistry.add_node"] --> nConnector_organ_registry_py
  i_nOrganRegistry_print_treeConnector_organ_registry_py_79____Co["OrganRegistry.print_tree"] --> nConnector_organ_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `OrganRegistry.add_node` L29 -> `RegistryNode.__init__` [CALL/LIVE_WIRED]
1. `OrganRegistry.add_node` L47 -> `RuntimeContext.get_instance` [CALL/CONDITIONAL]
1. `OrganRegistry.print_tree` L79 -> `OrganRegistry._build_tree_str` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 51)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Tracks structured hierarchical relationships of registered Connector elements: Body -> Organ -> Driver -> Adapter -> Sensor / Actuator. Allows downstream diagnostics queries to traverse the structural*.
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at Connector/organ_registry.py:51 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at Connector/organ_registry.py:51 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 51); BROAD_EXCEPT(x1 @ 51).
- Dead callables in this file: `OrganRegistry.add_node` L27, `OrganRegistry.remove_node` L56, `OrganRegistry.get_node` L71, `OrganRegistry.print_tree` L75.
- 1 conditional wire(s) fire only under feature/config guards: RuntimeContext.get_instance.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/plugin_loader.py`

### Q1. WHAT IS IT?

- Path: `Connector/plugin_loader.py:1-25` (verified length 25 lines, 1094 bytes).
- Classes: `PluginLoader` L8-25 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nPluginLoader["PluginLoader (L8-25)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 1 handler(s) degrade silently (line 23)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Dynamically loads and instantiates sensor/actuator adapters at runtime without modifying the core Connector codebase.*.
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/plugin_loader.py:23 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 23).
- Dead callables in this file: `PluginLoader.load_adapter` L14.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Connector/sandbox_body_agent.py`

### Q1. WHAT IS IT?

Module docstring: *ULTRON — Remote Windows 11 Sandbox Body Agent (Pure Body Operating Layer) ========================================================================= LAW-001 / LAW-002 Compliant:   - Contains ZERO cogni*

- Path: `Connector/sandbox_body_agent.py:1-529` (verified length 529 lines, 21567 bytes).
- Classes: `SimpleWebSocketClient` L85-250 (bases: object, 7 methods).
- Module functions: `_enable_dpi_awareness()` L41, `_get_cursor_pos()` L257, `_attach_interactive_desktop_win32()` L269, `capture_screen_jpeg_b64()` L282, `_resolve_key()` L306, `execute_motor_action()` L341, `run_sandbox_body()` L439.
- Owned state: instance attributes `SimpleWebSocketClient.url` L87, `SimpleWebSocketClient.timeout` L88, `SimpleWebSocketClient._sock` L89, `SimpleWebSocketClient._send_lock` L90, `SimpleWebSocketClient._recv_buf` L91, `SimpleWebSocketClient.connected` L92
- Concurrency evidence: SLEEP, WHILE_TRUE, WHILE_TRUE_LOOP
- In-edges: 18, out-edges: 23.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/sandbox_body_agent.py` x18 (e.g. `_enable_dpi_awareness`).

Outgoing callees/channels: `CALL SimpleWebSocketClient._recv_exact` x5; `CALL _get_cursor_pos` x5; `IPC_SEND socket.sendall` x2; `IPC_RECV socket.recv` x2; `CALL SimpleWebSocketClient.send_frame` x2; `CALL _enable_dpi_awareness` x1; `CALL SimpleWebSocketClient.close` x1; `CALL SimpleWebSocketClient.__init__` x1; `CALL capture_screen_jpeg_b64` x1; `THREAD_START Thread.start` x1; `CALL execute_motor_action` x1; `CALL run_sandbox_body` x1.

Evidence lines: `Connector/sandbox_body_agent.py:55 -> Connector/sandbox_body_agent.py:_enable_dpi_awareness`, `Connector/sandbox_body_agent.py:127 -> external:socket.sendall`, `Connector/sandbox_body_agent.py:131 -> external:socket.recv`, `Connector/sandbox_body_agent.py:160 -> external:socket.recv`, `Connector/sandbox_body_agent.py:192 -> external:socket.sendall`, `Connector/sandbox_body_agent.py:196 -> Connector/sandbox_body_agent.py:SimpleWebSocketClient.send_frame`, `Connector/sandbox_body_agent.py:200 -> Connector/sandbox_body_agent.py:SimpleWebSocketClient._recv_exact`, `Connector/sandbox_body_agent.py:208 -> Connector/sandbox_body_agent.py:SimpleWebSocketClient._recv_exact`.

```mermaid
flowchart LR
  nSimpleWebSocketClient["SimpleWebSocketClient (L85-250)"]
  n_enable_dpi_awareness(["_enable_dpi_awareness() L41"])
  n_get_cursor_pos(["_get_cursor_pos() L257"])
  n_attach_interactive_desktop_win32(["_attach_interactive_desktop_win32() L269"])
  ncapture_screen_jpeg_b64(["capture_screen_jpeg_b64() L282"])
  n_resolve_key(["_resolve_key() L306"])
  nexecute_motor_action(["execute_motor_action() L341"])
  nrun_sandbox_body(["run_sandbox_body() L439"])
  n_module_ -->|"_enable_dpi_awareness"| t_n_enable_dpi_awareness_enable_dpi_awareness["_enable_dpi_awareness @Connector/sandbox_body_agent.py"]
  nSimpleWebSocketClient_connect -->|"IPC_SEND"| t_nsocketsocket_sendall[["socket.sendall"]]
  nSimpleWebSocketClient_connect -->|"IPC_RECV"| t_nsocketsocket_recv[["socket.recv"]]
  nSimpleWebSocketClient__recv_exact -.->|"IPC_RECV"| t_nsocketsocket_recv[["socket.recv"]]
  nSimpleWebSocketClient_send_frame -->|"IPC_SEND"| t_nsocketsocket_sendall[["socket.sendall"]]
  nSimpleWebSocketClient_send_json -->|"send_frame"| t_nSimpleWebSocketClientSimpleWebSocketClient_send_frame["SimpleWebSocketClient.send_frame @Connector/sandbox_body_agent.py"]
  nSimpleWebSocketClient_recv_json -->|"_recv_exact"| t_nSimpleWebSocketClientSimpleWebSocketClient__recv_exact["SimpleWebSocketClient._recv_exact @Connector/sandbox_body_agent.py"]
  nSimpleWebSocketClient_recv_json -->|"close"| t_nSimpleWebSocketClientSimpleWebSocketClient_close["SimpleWebSocketClient.close @Connector/sandbox_body_agent.py"]
  nSimpleWebSocketClient_recv_json -.->|"send_frame"| t_nSimpleWebSocketClientSimpleWebSocketClient_send_frame["SimpleWebSocketClient.send_frame @Connector/sandbox_body_agent.py"]
  ncapture_screen_jpeg_b64 -->|"_get_cursor_pos"| t_n_get_cursor_pos_get_cursor_pos["_get_cursor_pos @Connector/sandbox_body_agent.py"]
  nexecute_motor_action -.->|"_get_cursor_pos"| t_n_get_cursor_pos_get_cursor_pos["_get_cursor_pos @Connector/sandbox_body_agent.py"]
  nrun_sandbox_body -->|"__init__"| t_nSimpleWebSocketClientSimpleWebSocketClient___init__["SimpleWebSocketClient.__init__ @Connector/sandbox_body_agent.py"]
  n_stream_screen_loop -.->|"capture_screen_jpeg_b64"| t_ncapture_screen_jpeg_b64capture_screen_jpeg_b64["capture_screen_jpeg_b64 @Connector/sandbox_body_agent.py"]
  nrun_sandbox_body -.->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nrun_sandbox_body -.->|"execute_motor_action"| t_nexecute_motor_actionexecute_motor_action["execute_motor_action @Connector/sandbox_body_agent.py"]
  n_module_ -->|"run_sandbox_body"| t_nrun_sandbox_bodyrun_sandbox_body["run_sandbox_body @Connector/sandbox_body_agent.py"]
  i_n_module_Connector_sandbox_body_agent_py_55____Connector_sand["<module>"] --> nConnector_sandbox_body_agent_py
  i_nSimpleWebSocketClient_send_jsonConnector_sandbox_body_agent_["SimpleWebSocketClient.send_json"] --> nConnector_sandbox_body_agent_py
  i_nSimpleWebSocketClient_recv_jsonConnector_sandbox_body_agent_["SimpleWebSocketClient.recv_json"] --> nConnector_sandbox_body_agent_py
  i_nSimpleWebSocketClient_recv_jsonConnector_sandbox_body_agent_["SimpleWebSocketClient.recv_json"] --> nConnector_sandbox_body_agent_py
  i_nSimpleWebSocketClient_recv_jsonConnector_sandbox_body_agent_["SimpleWebSocketClient.recv_json"] --> nConnector_sandbox_body_agent_py
  i_nSimpleWebSocketClient_recv_jsonConnector_sandbox_body_agent_["SimpleWebSocketClient.recv_json"] --> nConnector_sandbox_body_agent_py
  i_nSimpleWebSocketClient_recv_jsonConnector_sandbox_body_agent_["SimpleWebSocketClient.recv_json"] --> nConnector_sandbox_body_agent_py
  i_nSimpleWebSocketClient_recv_jsonConnector_sandbox_body_agent_["SimpleWebSocketClient.recv_json"] --> nConnector_sandbox_body_agent_py
  i_nSimpleWebSocketClient_recv_jsonConnector_sandbox_body_agent_["SimpleWebSocketClient.recv_json"] --> nConnector_sandbox_body_agent_py
  i_ncapture_screen_jpeg_b64Connector_sandbox_body_agent_py_294__["capture_screen_jpeg_b64"] --> ncapture_screen_jpeg_b64
  i_nexecute_motor_actionConnector_sandbox_body_agent_py_376____C["execute_motor_action"] --> nexecute_motor_action
  i_nexecute_motor_actionConnector_sandbox_body_agent_py_379____C["execute_motor_action"] --> nexecute_motor_action
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `<module>` L55 -> `_enable_dpi_awareness` [CALL/LIVE_WIRED]
1. `SimpleWebSocketClient.connect` L127 -> `socket.sendall` [IPC_SEND/LIVE_WIRED]
1. `SimpleWebSocketClient.connect` L131 -> `socket.recv` [IPC_RECV/LIVE_WIRED]
1. `SimpleWebSocketClient._recv_exact` L160 -> `socket.recv` [IPC_RECV/CONDITIONAL]
1. `SimpleWebSocketClient.send_frame` L192 -> `socket.sendall` [IPC_SEND/LIVE_WIRED]
1. `SimpleWebSocketClient.send_json` L196 -> `SimpleWebSocketClient.send_frame` [CALL/LIVE_WIRED]
1. `SimpleWebSocketClient.recv_json` L200 -> `SimpleWebSocketClient._recv_exact` [CALL/LIVE_WIRED]
1. `SimpleWebSocketClient.recv_json` L208 -> `SimpleWebSocketClient._recv_exact` [CALL/LIVE_WIRED]
1. `SimpleWebSocketClient.recv_json` L213 -> `SimpleWebSocketClient._recv_exact` [CALL/LIVE_WIRED]
1. `SimpleWebSocketClient.recv_json` L217 -> `SimpleWebSocketClient._recv_exact` [CALL/LIVE_WIRED]
1. `SimpleWebSocketClient.recv_json` L218 -> `SimpleWebSocketClient._recv_exact` [CALL/LIVE_WIRED]
1. `SimpleWebSocketClient.recv_json` L228 -> `SimpleWebSocketClient.close` [CALL/LIVE_WIRED]
1. `SimpleWebSocketClient.recv_json` L232 -> `SimpleWebSocketClient.send_frame` [CALL/CONDITIONAL]
1. `capture_screen_jpeg_b64` L294 -> `_get_cursor_pos` [CALL/LIVE_WIRED]

Error path: 24 handler(s) degrade silently (lines 51, 109, 161, 233, 239, 249, 264, 278, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ULTRON — Remote Windows 11 Sandbox Body Agent (Pure Body Operating Layer) ========================================================================= LAW-001 / LAW-002 Compliant:   - Contains ZERO cogni*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 24 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 23 verified out-edge(s) and 18 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **BROAD_EXCEPT x15** at Connector/sandbox_body_agent.py:51, 233, 239, 249, 264, 278 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x8** at Connector/sandbox_body_agent.py:51, 109, 233, 239, 249, 264 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SLEEP x6** at Connector/sandbox_body_agent.py:373, 382, 392, 400, 485, 520 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **WHILE_TRUE x1** at Connector/sandbox_body_agent.py:199 — unbounded loop (Law 4 / 05 §3.4)
- **SWALLOWED_RETURN_DEFAULT x1** at Connector/sandbox_body_agent.py:161 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **WHILE_TRUE_LOOP x1** at Connector/sandbox_body_agent.py:199 — unbounded loop inside a function (canon)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x15 @ 51,233,239,249,264,278,431,371,366,398,515,476,482,476,482); SILENT_EXCEPT_PASS(x8 @ 51,109,233,239,249,264,278,366); SLEEP(x6 @ 373,382,392,400,485,520); WHILE_TRUE(x1 @ 199); SWALLOWED_RETURN_DEFAULT(x1 @ 161); WHILE_TRUE_LOOP(x1 @ 199).
- Dead callables in this file: `SimpleWebSocketClient.connect` L94, `SimpleWebSocketClient.send_json` L194, `SimpleWebSocketClient.recv_json` L198, `_attach_interactive_desktop_win32` L269.
- 9 conditional wire(s) fire only under feature/config guards: socket.recv, SimpleWebSocketClient.send_frame, _get_cursor_pos, _get_cursor_pos, _get_cursor_pos.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Connector/security.py`

### Q1. WHAT IS IT?

- Path: `Connector/security.py:1-165` (verified length 165 lines, 6737 bytes).
- Classes: `ISecurityProvider` L11-35 (bases: ABC, 5 methods); `UnsecuredSecurityProvider` L38-65 (bases: ISecurityProvider, 6 methods); `DefaultSecurityProvider` L68-165 (bases: ISecurityProvider, 6 methods).
- Owned state: instance attributes `DefaultSecurityProvider._authenticated_bodies` L75, `DefaultSecurityProvider._key` L78
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_security_validation.py` x6 (e.g. `DefaultSecurityProvider.__init__`).

```mermaid
flowchart LR
  nISecurityProvider["ISecurityProvider (L11-35)"]
  nUnsecuredSecurityProvider["UnsecuredSecurityProvider (L38-65)"]
  nDefaultSecurityProvider["DefaultSecurityProvider (L68-165)"]
  i_nConnectorSecurityValidation_runConnector_verification_connec["ConnectorSecurityValidation.run"] --> nConnector_security_py
  i_nConnectorSecurityValidation_runConnector_verification_connec["ConnectorSecurityValidation.run"] --> nConnector_security_py
  i_nConnectorSecurityValidation_runConnector_verification_connec["ConnectorSecurityValidation.run"] --> nConnector_security_py
  i_nConnectorSecurityValidation_runConnector_verification_connec["ConnectorSecurityValidation.run"] --> nConnector_security_py
  i_nConnectorSecurityValidation_runConnector_verification_connec["ConnectorSecurityValidation.run"] --> nConnector_security_py
  i_nConnectorSecurityValidation_runConnector_verification_connec["ConnectorSecurityValidation.run"] --> nConnector_security_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *INSECURE / TEST-ONLY implementation. Bypasses security boundary*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `UnsecuredSecurityProvider.authenticate_body` L49, `UnsecuredSecurityProvider.authorize_organ` L53, `UnsecuredSecurityProvider.encrypt_payload` L57, `UnsecuredSecurityProvider.decrypt_payload` L60, `UnsecuredSecurityProvider.pair_bodies` L63, `DefaultSecurityProvider.pair_bodies` L154.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 6 dead callable(s) sit inside an otherwise live module.


---

## `Connector/telemetry_manager.py`

### Q1. WHAT IS IT?

- Path: `Connector/telemetry_manager.py:1-40` (verified length 40 lines, 1243 bytes).
- Classes: `TelemetryManager` L7-40 (bases: object, 4 methods).
- Owned state: instance attributes `TelemetryManager._stats` L13, `TelemetryManager._lock` L14
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_performance_validation.py` x5 (e.g. `TelemetryManager.__init__`); `Connector/diagnostics/latency_report.py` x1 (e.g. `TelemetryManager.get_all_metrics`); `Connector/diagnostics/performance_report.py` x1 (e.g. `TelemetryManager.get_all_metrics`).

```mermaid
flowchart LR
  nTelemetryManager["TelemetryManager (L7-40)"]
  i_nLatencyReport_generateConnector_diagnostics_latency_report_p["LatencyReport.generate"] --> nConnector_telemetry_manager_py
  i_nPerformanceReport_generateConnector_diagnostics_performance_["PerformanceReport.generate"] --> nConnector_telemetry_manager_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_telemetry_manager_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_telemetry_manager_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_telemetry_manager_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_telemetry_manager_py
  i_nConnectorPerformanceValidation_runConnector_verification_con["ConnectorPerformanceValidation.run"] --> nConnector_telemetry_manager_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Centralized telemetry processor collecting adapter statistics (FPS, latencies, packet loss, health ratings) to export to the WebSocket visualization endpoints.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `TelemetryManager.clear` L38.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Connector/time_sync_manager.py`

### Q1. WHAT IS IT?

- Path: `Connector/time_sync_manager.py:1-39` (verified length 39 lines, 1612 bytes).
- Classes: `TimeSyncManager` L9-39 (bases: object, 4 methods).
- Owned state: instance attributes `TimeSyncManager._offsets` L15, `TimeSyncManager._lock` L16
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_time_sync_validation.py` x7 (e.g. `TimeSyncManager.__init__`); `Connector/verification/connector_thread_safety_validation.py` x5 (e.g. `TimeSyncManager.__init__`).

```mermaid
flowchart LR
  nTimeSyncManager["TimeSyncManager (L9-39)"]
  i_nConnectorThreadSafetyValidation_runConnector_verification_co["ConnectorThreadSafetyValidation.run"] --> nConnector_time_sync_manager_py
  i_nConnectorThreadSafetyValidation_runConnector_verification_co["ConnectorThreadSafetyValidation.run"] --> nConnector_time_sync_manager_py
  i_nConnectorThreadSafetyValidation_time_sync_threadConnector_ve["ConnectorThreadSafetyValidation.time_sync_thread"] --> nConnector_time_sync_manager_py
  i_nConnectorThreadSafetyValidation_time_sync_threadConnector_ve["ConnectorThreadSafetyValidation.time_sync_thread"] --> nConnector_time_sync_manager_py
  i_nConnectorThreadSafetyValidation_time_sync_threadConnector_ve["ConnectorThreadSafetyValidation.time_sync_thread"] --> nConnector_time_sync_manager_py
  i_nConnectorTimeSyncValidation_runConnector_verification_connec["ConnectorTimeSyncValidation.run"] --> nConnector_time_sync_manager_py
  i_nConnectorTimeSyncValidation_runConnector_verification_connec["ConnectorTimeSyncValidation.run"] --> nConnector_time_sync_manager_py
  i_nConnectorTimeSyncValidation_runConnector_verification_connec["ConnectorTimeSyncValidation.run"] --> nConnector_time_sync_manager_py
  i_nConnectorTimeSyncValidation_runConnector_verification_connec["ConnectorTimeSyncValidation.run"] --> nConnector_time_sync_manager_py
  i_nConnectorTimeSyncValidation_runConnector_verification_connec["ConnectorTimeSyncValidation.run"] --> nConnector_time_sync_manager_py
  i_nConnectorTimeSyncValidation_runConnector_verification_connec["ConnectorTimeSyncValidation.run"] --> nConnector_time_sync_manager_py
  i_nConnectorTimeSyncValidation_runConnector_verification_connec["ConnectorTimeSyncValidation.run"] --> nConnector_time_sync_manager_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Tracks and continuously offsets clock drifts across multiple physical bodies (Laptop, Phone, Robot, Drone) using NTP-like offset sliding windows.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at Connector/time_sync_manager.py:31, 38 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 31,38).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/version_manager.py`

### Q1. WHAT IS IT?

- Path: `Connector/version_manager.py:1-27` (verified length 27 lines, 1161 bytes).
- Classes: `ConnectorVersionManager` L6-27 (bases: object, 2 methods).
- Owned state: instance attributes `ConnectorVersionManager.current_connector_version` L12, `ConnectorVersionManager._compatibility_matrix` L14
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_freeze_validation.py` x4 (e.g. `ConnectorVersionManager.__init__`).

```mermaid
flowchart LR
  nConnectorVersionManager["ConnectorVersionManager (L6-27)"]
  i_nConnectorFreezeValidation_runConnector_verification_connecto["ConnectorFreezeValidation.run"] --> nConnector_version_manager_py
  i_nConnectorFreezeValidation_runConnector_verification_connecto["ConnectorFreezeValidation.run"] --> nConnector_version_manager_py
  i_nConnectorFreezeValidation_runConnector_verification_connecto["ConnectorFreezeValidation.run"] --> nConnector_version_manager_py
  i_nConnectorFreezeValidation_runConnector_verification_connecto["ConnectorFreezeValidation.run"] --> nConnector_version_manager_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages API/feature compatibility mappings across ranges (e.g., Connector v5 communicating with Brain Core v1).*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Connector/watchdog.py`

### Q1. WHAT IS IT?

- Path: `Connector/watchdog.py:1-112` (verified length 112 lines, 5333 bytes).
- Classes: `ConnectorWatchdog` L9-112 (bases: object, 6 methods).
- Owned state: instance attributes `ConnectorWatchdog.ping_interval` L21, `ConnectorWatchdog.missing_ping_threshold` L22, `ConnectorWatchdog.recovery_cooldown` L23, `ConnectorWatchdog._monitored_adapters` L25, `ConnectorWatchdog._lock` L26, `ConnectorWatchdog._shutdown_event` L27, `ConnectorWatchdog._thread` L28
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/verification/connector_recovery_validation.py` x6 (e.g. `ConnectorWatchdog.__init__`); `Connector/verification/connector_watchdog_validation.py` x5 (e.g. `ConnectorWatchdog.__init__`).

Outgoing callees/channels: `THREAD_START Thread.start` x1.

Evidence lines: `Connector/watchdog.py:63 -> external:Thread.start`.

```mermaid
flowchart LR
  nConnectorWatchdog["ConnectorWatchdog (L9-112)"]
  nConnectorWatchdog_start -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  i_nConnectorRecoveryValidation_runConnector_verification_connec["ConnectorRecoveryValidation.run"] --> nConnector_watchdog_py
  i_nConnectorRecoveryValidation_runConnector_verification_connec["ConnectorRecoveryValidation.run"] --> nConnector_watchdog_py
  i_nConnectorRecoveryValidation_runConnector_verification_connec["ConnectorRecoveryValidation.run"] --> nConnector_watchdog_py
  i_nConnectorRecoveryValidation_runConnector_verification_connec["ConnectorRecoveryValidation.run"] --> nConnector_watchdog_py
  i_nConnectorRecoveryValidation_runConnector_verification_connec["ConnectorRecoveryValidation.run"] --> nConnector_watchdog_py
  i_nConnectorRecoveryValidation_runConnector_verification_connec["ConnectorRecoveryValidation.run"] --> nConnector_watchdog_py
  i_nConnectorWatchdogValidation_runConnector_verification_connec["ConnectorWatchdogValidation.run"] --> nConnector_watchdog_py
  i_nConnectorWatchdogValidation_runConnector_verification_connec["ConnectorWatchdogValidation.run"] --> nConnector_watchdog_py
  i_nConnectorWatchdogValidation_runConnector_verification_connec["ConnectorWatchdogValidation.run"] --> nConnector_watchdog_py
  i_nConnectorWatchdogValidation_runConnector_verification_connec["ConnectorWatchdogValidation.run"] --> nConnector_watchdog_py
  i_nConnectorWatchdogValidation_runConnector_verification_connec["ConnectorWatchdogValidation.run"] --> nConnector_watchdog_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConnectorWatchdog.start` L63 -> `Thread.start` [THREAD_START/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 101)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monitors adapter heartbeats, logs latency averages, and executes recovery loops. Restricted to restoring local drivers, connections, threads, and instances. Prohibited from restarting Executive Core, *.
- [INFERRED] The file is a Connector module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: capability-negotiated typed bus, versus string-named events.
- Canon anchor: Laws 5, 12, 20 (one self many bodies, capability contracts) (`05 §2.1 CapabilityAdvertisement`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Connector/watchdog.py:101 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 101).
- Dead callables in this file: `ConnectorWatchdog._monitor_loop` L72.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.

