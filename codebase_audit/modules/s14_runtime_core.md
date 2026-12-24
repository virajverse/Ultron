# Slice `s14_runtime_core` — Runtime Core (api, lifecycle)

**Files in slice:** 7 | **Lines:** 554 | **Verified edges:** 31 | **Dead callables:** 3

**Canon anchor:** Laws 4, 5, 20 (lifecycle, body independence) — `05 §1 boundary`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `Runtime/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `Runtime/api.py` | 225 | 0 | 5 | 24 | 6 | 17 | AST_FULL_SCAN |
| 3 | `Runtime/lifecycle/recovery_sequence.py` | 256 | 2 | 0 | 6 | 13 | 2 | AST_FULL_SCAN |
| 4 | `Runtime/lifecycle/shutdown_sequence.py` | 34 | 1 | 0 | 1 | 3 | 0 | AST_FULL_SCAN |
| 5 | `Runtime/lifecycle/sleep_models.py` | 20 | 0 | 0 | 0 | 13 | 0 | AST_FULL_SCAN |
| 6 | `Runtime/lifecycle/state.py` | 10 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 7 | `Runtime/lifecycle/state_enums.py` | 8 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_RUNTIME -.-> nSG_CONNECTOR
```


---

## `Runtime/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/__init__.py:1-1` (verified length 1 lines, 37 bytes).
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

- Alternative design: declarative lifecycle with supervision trees, versus a bootstrap module that assembles everything.
- Canon anchor: Laws 4, 5, 20 (lifecycle, body independence) (`05 §1 boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/api.py`

### Q1. WHAT IS IT?

Module docstring: *Runtime Public API ================== Clean public interface for Boot Manager. Boot Manager should ONLY call these functions - no internal access.  Author: Viraj (Taliyo Tech)*

- Path: `Runtime/api.py:1-225` (verified length 225 lines, 8570 bytes).
- Module functions: `boot()` L17, `is_ready()` L37, `mount_organs()` L54, `unmount_organs()` L162, `get_health()` L200.
- Owned state: module-level definitions only (0 classes, 5 functions)
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 24.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `boot_manager.py` x3 (e.g. `boot`); `run_ultron.py` x3 (e.g. `boot`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x2; `CALL bootstrap_runtime` x1; `CALL DeviceManager.__init__` x1; `CALL DeviceManager` x1; `CALL DeviceManager.bootstrap_all_available_devices` x1; `CALL EventBusSensoryDispatcher.__init__` x1; `CALL EventBusSensoryDispatcher` x1; `CALL CameraAdapter.__init__` x1; `CALL CameraAdapter` x1; `CALL CameraAdapter.initialize` x1; `CALL CameraAdapter.capture` x1; `CALL AudioAdapter.__init__` x1.

Evidence lines: `Runtime/api.py:27 -> Runtime/core/bootstrap.py:bootstrap_runtime`, `Runtime/api.py:29 -> Runtime/core/device_manager.py:DeviceManager.__init__`, `Runtime/api.py:29 -> Runtime/core/device_manager.py:DeviceManager`, `Runtime/api.py:30 -> Runtime/core/device_manager.py:DeviceManager.bootstrap_all_available_devices`, `Runtime/api.py:47 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/api.py:69 -> Connector/adapters/dispatcher.py:EventBusSensoryDispatcher.__init__`, `Runtime/api.py:69 -> Connector/adapters/dispatcher.py:EventBusSensoryDispatcher`, `Runtime/api.py:87 -> Connector/adapters/camera.py:CameraAdapter.__init__`.

```mermaid
flowchart LR
  nboot(["boot() L17"])
  nis_ready(["is_ready() L37"])
  nmount_organs(["mount_organs() L54"])
  nunmount_organs(["unmount_organs() L162"])
  nget_health(["get_health() L200"])
  nboot -.->|"bootstrap_runtime"| t_nbootstrap_runtimebootstrap_runtime["bootstrap_runtime @Runtime/core/bootstrap.py"]
  nboot -.->|"__init__"| t_nDeviceManagerDeviceManager___init__["DeviceManager.__init__ @Runtime/core/device_manager.py"]
  nboot -.->|"DeviceManager"| t_nDeviceManagerDeviceManager["DeviceManager @Runtime/core/device_manager.py"]
  nboot -.->|"bootstrap_all_available_devices"| t_nDeviceManagerDeviceManager_bootstrap_all_available_devices["DeviceManager.bootstrap_all_available_devices @Runtime/core/device_manager.py"]
  nis_ready -.->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nmount_organs -.->|"__init__"| t_nEventBusSensoryDispatcherEventBusSensoryDispatcher___init__["EventBusSensoryDispatcher.__init__ @Connector/adapters/dispatcher.py"]
  nmount_organs -.->|"EventBusSensoryDispatcher"| t_nEventBusSensoryDispatcherEventBusSensoryDispatcher["EventBusSensoryDispatcher @Connector/adapters/dispatcher.py"]
  nmount_organs -.->|"__init__"| t_nCameraAdapterCameraAdapter___init__["CameraAdapter.__init__ @Connector/adapters/camera.py"]
  nmount_organs -.->|"CameraAdapter"| t_nCameraAdapterCameraAdapter["CameraAdapter @Connector/adapters/camera.py"]
  nmount_organs -.->|"initialize"| t_nCameraAdapterCameraAdapter_initialize["CameraAdapter.initialize @Connector/adapters/camera.py"]
  nmount_organs -.->|"capture"| t_nCameraAdapterCameraAdapter_capture["CameraAdapter.capture @Runtime/core/adapters/camera_adapter.py"]
  nmount_organs -.->|"__init__"| t_nAudioAdapterAudioAdapter___init__["AudioAdapter.__init__ @Connector/adapters/audio.py"]
  nmount_organs -.->|"AudioAdapter"| t_nAudioAdapterAudioAdapter["AudioAdapter @Connector/adapters/audio.py"]
  nmount_organs -.->|"initialize"| t_nAudioAdapterAudioAdapter_initialize["AudioAdapter.initialize @Connector/adapters/audio.py"]
  nmount_organs -.->|"__init__"| t_nPILImageGrabDriverPILImageGrabDriver___init__["PILImageGrabDriver.__init__ @Runtime/drivers/screen/pil_driver.py"]
  nmount_organs -.->|"PILImageGrabDriver"| t_nPILImageGrabDriverPILImageGrabDriver["PILImageGrabDriver @Runtime/drivers/screen/pil_driver.py"]
  nmount_organs -.->|"open"| t_nPILImageGrabDriverPILImageGrabDriver_open["PILImageGrabDriver.open @Runtime/drivers/screen/pil_driver.py"]
  nmount_organs -.->|"__init__"| t_nScreenAdapterScreenAdapter___init__["ScreenAdapter.__init__ @Connector/adapters/screen.py"]
  nmount_organs -.->|"ScreenAdapter"| t_nScreenAdapterScreenAdapter["ScreenAdapter @Connector/adapters/screen.py"]
  nmount_organs -.->|"initialize"| t_nScreenAdapterScreenAdapter_initialize["ScreenAdapter.initialize @Connector/adapters/screen.py"]
  nmount_organs -.->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nmount_organs -.->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nmount_organs -.->|"connect_eye"| t_nScreenAdapterScreenAdapter_connect_eye["ScreenAdapter.connect_eye @Connector/adapters/screen.py"]
  nget_health -.->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  i_nBootManager__phase1_boot_runtimeboot_manager_py_144____Runti["BootManager._phase1_boot_runtime"] --> nRuntime_api_py
  i_nBootManager__phase5_mount_physical_organsboot_manager_py_318["BootManager._phase5_mount_physical_organs"] --> nRuntime_api_py
  i_nBootManager_cleanupboot_manager_py_816____Runtime_api_py_unm["BootManager.cleanup"] --> nRuntime_api_py
  i_nUltronRuntime_bootrun_ultron_py_279____Runtime_api_py_boot["UltronRuntime.boot"] --> nboot
  i_nUltronRuntime_bootrun_ultron_py_284____Runtime_api_py_mount_["UltronRuntime.boot"] --> nboot
  i_nUltronRuntime_shutdownrun_ultron_py_600____Runtime_api_py_un["UltronRuntime.shutdown"] --> nRuntime_api_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `boot` L27 -> `bootstrap_runtime` [CALL/CONDITIONAL]
1. `boot` L29 -> `DeviceManager.__init__` [CALL/CONDITIONAL]
1. `boot` L29 -> `DeviceManager` [CALL/CONDITIONAL]
1. `boot` L30 -> `DeviceManager.bootstrap_all_available_devices` [CALL/CONDITIONAL]
1. `is_ready` L47 -> `RuntimeContext.get_instance` [CALL/CONDITIONAL]
1. `mount_organs` L69 -> `EventBusSensoryDispatcher.__init__` [CALL/CONDITIONAL]
1. `mount_organs` L69 -> `EventBusSensoryDispatcher` [CALL/CONDITIONAL]
1. `mount_organs` L87 -> `CameraAdapter.__init__` [CALL/CONDITIONAL]
1. `mount_organs` L87 -> `CameraAdapter` [CALL/CONDITIONAL]
1. `mount_organs` L92 -> `CameraAdapter.initialize` [CALL/CONDITIONAL]
1. `mount_organs` L94 -> `CameraAdapter.capture` [CALL/CONDITIONAL]
1. `mount_organs` L108 -> `AudioAdapter.__init__` [CALL/CONDITIONAL]
1. `mount_organs` L108 -> `AudioAdapter` [CALL/CONDITIONAL]
1. `mount_organs` L113 -> `AudioAdapter.initialize` [CALL/CONDITIONAL]

Error path: 17 handler(s) degrade silently (lines 32, 50, 70, 99, 116, 142, 151, 156, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Runtime Public API ================== Clean public interface for Boot Manager. Boot Manager should ONLY call these functions - no internal access.  Author: Viraj (Taliyo Tech)*.
- [INFERRED] The file is a Runtime module wired through 11 in-scope import(s).
- [INFERRED] Its 17 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 24 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: declarative lifecycle with supervision trees, versus a bootstrap module that assembles everything.
- Canon anchor: Laws 4, 5, 20 (lifecycle, body independence) (`05 §1 boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x9** at Runtime/api.py:32, 50, 156, 70, 99, 116 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **BARE_EXCEPT x3** at Runtime/api.py:176, 186, 196 — catches everything including KeyboardInterrupt/SystemExit (Law 18 (epistemic honesty))
- **SILENT_EXCEPT_PASS x3** at Runtime/api.py:176, 186, 196 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x2** at Runtime/api.py:32, 50 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x9 @ 32,50,156,70,99,116,151,142,223); BARE_EXCEPT(x3 @ 176,186,196); SILENT_EXCEPT_PASS(x3 @ 176,186,196); SWALLOWED_RETURN_DEFAULT(x2 @ 32,50).
- Dead callables in this file: `is_ready` L37, `get_health` L200.
- 24 conditional wire(s) fire only under feature/config guards: bootstrap_runtime, DeviceManager.__init__, DeviceManager, DeviceManager.bootstrap_all_available_devices, RuntimeContext.get_instance.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/lifecycle/recovery_sequence.py`

### Q1. WHAT IS IT?

Module docstring: *RecoverySequence — 5-Level Progressive Watchdog Recovery Engine.  Level 1: Retry — re-executes the failing subsystem cycle. Level 2: Reset — re-initializes the subsystem from scratch. Level 3: Adapter*

- Path: `Runtime/lifecycle/recovery_sequence.py:1-256` (verified length 256 lines, 10532 bytes).
- Classes: `CircuitState` L26-30 (bases: object, 0 methods); `RecoverySequence` L33-255 (bases: object, 10 methods).
- Owned state: instance attributes `RecoverySequence.context` L40, `RecoverySequence.escalation_level` L41, `RecoverySequence.circuit_state` L42, `RecoverySequence.failure_count` L43, `RecoverySequence._lock` L44
- Concurrency evidence: none detected
- In-edges: 13, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/lifecycle/recovery_sequence.py` x5 (e.g. `RecoverySequence._level_1_gc`); `Runtime/tools/runtime_forensic_engine.py` x5 (e.g. `RecoverySequence.__init__`); `Runtime/core/service.py` x3 (e.g. `RecoverySequence.__init__`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1; `CALL RecoverySequence._level_1_gc` x1; `CALL RecoverySequence._level_2_cache_clear` x1; `CALL RecoverySequence._level_3_restart_adapters` x1; `CALL RecoverySequence._level_4_prune_threads` x1; `CALL RecoverySequence._level_5_safe_degraded_mode` x1.

Evidence lines: `Runtime/lifecycle/recovery_sequence.py:40 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/lifecycle/recovery_sequence.py:62 -> Runtime/lifecycle/recovery_sequence.py:RecoverySequence._level_1_gc`, `Runtime/lifecycle/recovery_sequence.py:64 -> Runtime/lifecycle/recovery_sequence.py:RecoverySequence._level_2_cache_clear`, `Runtime/lifecycle/recovery_sequence.py:66 -> Runtime/lifecycle/recovery_sequence.py:RecoverySequence._level_3_restart_adapters`, `Runtime/lifecycle/recovery_sequence.py:68 -> Runtime/lifecycle/recovery_sequence.py:RecoverySequence._level_4_prune_threads`, `Runtime/lifecycle/recovery_sequence.py:70 -> Runtime/lifecycle/recovery_sequence.py:RecoverySequence._level_5_safe_degraded_mode`.

```mermaid
flowchart LR
  nCircuitState["CircuitState (L26-30)"]
  nRecoverySequence["RecoverySequence (L33-255)"]
  nRecoverySequence___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nRecoverySequence_trigger_escalation -->|"_level_1_gc"| t_nRecoverySequenceRecoverySequence__level_1_gc["RecoverySequence._level_1_gc @Runtime/lifecycle/recovery_sequence.py"]
  nRecoverySequence_trigger_escalation -->|"_level_2_cache_clear"| t_nRecoverySequenceRecoverySequence__level_2_cache_clear["RecoverySequence._level_2_cache_clear @Runtime/lifecycle/recovery_sequence.py"]
  nRecoverySequence_trigger_escalation -->|"_level_3_restart_adapters"| t_nRecoverySequenceRecoverySequence__level_3_restart_adapters["RecoverySequence._level_3_restart_adapters @Runtime/lifecycle/recovery_sequence.py"]
  nRecoverySequence_trigger_escalation -->|"_level_4_prune_threads"| t_nRecoverySequenceRecoverySequence__level_4_prune_threads["RecoverySequence._level_4_prune_threads @Runtime/lifecycle/recovery_sequence.py"]
  nRecoverySequence_trigger_escalation -->|"_level_5_safe_degraded_mode"| t_nRecoverySequenceRecoverySequence__level_5_safe_degraded_mode["RecoverySequence._level_5_safe_degraded_mode @Runtime/lifecycle/recovery_sequence.py"]
  i_nRecoverySequence_trigger_escalationRuntime_lifecycle_recover["RecoverySequence.trigger_escalation"] --> nRuntime_lifecycle_recovery_sequence_py
  i_nRecoverySequence_trigger_escalationRuntime_lifecycle_recover["RecoverySequence.trigger_escalation"] --> nRuntime_lifecycle_recovery_sequence_py
  i_nRecoverySequence_trigger_escalationRuntime_lifecycle_recover["RecoverySequence.trigger_escalation"] --> nRuntime_lifecycle_recovery_sequence_py
  i_nRecoverySequence_trigger_escalationRuntime_lifecycle_recover["RecoverySequence.trigger_escalation"] --> nRuntime_lifecycle_recovery_sequence_py
  i_nRecoverySequence_trigger_escalationRuntime_lifecycle_recover["RecoverySequence.trigger_escalation"] --> nRuntime_lifecycle_recovery_sequence_py
  i_n_health_monitor_loopRuntime_core_service_py_137____Runtime_l["_health_monitor_loop"] --> nRuntime_lifecycle_recovery_sequence_py
  i_n_health_monitor_loopRuntime_core_service_py_137____Runtime_l["_health_monitor_loop"] --> nRuntime_lifecycle_recovery_sequence_py
  i_n_health_monitor_loopRuntime_core_service_py_138____Runtime_l["_health_monitor_loop"] --> nRuntime_lifecycle_recovery_sequence_py
  i_nRuntimeForensicEngine__verify_p8_failure_and_recoveryRuntime["RuntimeForensicEngine._verify_p8_failure_and_recovery"] --> nRuntime_lifecycle_recovery_sequence_py
  i_nRuntimeForensicEngine__verify_p8_failure_and_recoveryRuntime["RuntimeForensicEngine._verify_p8_failure_and_recovery"] --> nRuntime_lifecycle_recovery_sequence_py
  i_nRuntimeForensicEngine__verify_p8_failure_and_recoveryRuntime["RuntimeForensicEngine._verify_p8_failure_and_recovery"] --> nRuntime_lifecycle_recovery_sequence_py
  i_nRuntimeForensicEngine__verify_p8_failure_and_recoveryRuntime["RuntimeForensicEngine._verify_p8_failure_and_recovery"] --> nRuntime_lifecycle_recovery_sequence_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RecoverySequence.__init__` L40 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `RecoverySequence.trigger_escalation` L62 -> `RecoverySequence._level_1_gc` [CALL/LIVE_WIRED]
1. `RecoverySequence.trigger_escalation` L64 -> `RecoverySequence._level_2_cache_clear` [CALL/LIVE_WIRED]
1. `RecoverySequence.trigger_escalation` L66 -> `RecoverySequence._level_3_restart_adapters` [CALL/LIVE_WIRED]
1. `RecoverySequence.trigger_escalation` L68 -> `RecoverySequence._level_4_prune_threads` [CALL/LIVE_WIRED]
1. `RecoverySequence.trigger_escalation` L70 -> `RecoverySequence._level_5_safe_degraded_mode` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 116, 123)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *RecoverySequence — 5-Level Progressive Watchdog Recovery Engine.  Level 1: Retry — re-executes the failing subsystem cycle. Level 2: Reset — re-initializes the subsystem from scratch. Level 3: Adapter*.
- [INFERRED] Class-level contract: *RecoverySequence orchestrates circuit breaker states and 5 progressive levels of watchdog recovery escalation matching specs/recovery_sequence.md.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 6 verified out-edge(s) and 13 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: declarative lifecycle with supervision trees, versus a bootstrap module that assembles everything.
- Canon anchor: Laws 4, 5, 20 (lifecycle, body independence) (`05 §1 boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/lifecycle/recovery_sequence.py:123, 116 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 123,116).
- Dead callables in this file: `RecoverySequence.report_success` L225.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/lifecycle/shutdown_sequence.py`

### Q1. WHAT IS IT?

- Path: `Runtime/lifecycle/shutdown_sequence.py:1-34` (verified length 34 lines, 1432 bytes).
- Classes: `ShutdownSequence` L7-34 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `run_ultron.py` x1 (e.g. `ShutdownSequence.execute_shutdown`); `Runtime/core/service.py` x1 (e.g. `ShutdownSequence.execute_shutdown`); `Runtime/tools/runtime_forensic_engine.py` x1 (e.g. `ShutdownSequence.execute_shutdown`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x1.

Evidence lines: `Runtime/lifecycle/shutdown_sequence.py:14 -> Runtime/core/context.py:RuntimeContext.get_instance`.

```mermaid
flowchart LR
  nShutdownSequence["ShutdownSequence (L7-34)"]
  nShutdownSequence_execute_shutdown -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  i_nUltronRuntime_shutdownrun_ultron_py_607____Runtime_lifecycle["UltronRuntime.shutdown"] --> nRuntime_lifecycle_shutdown_sequence_py
  i_nshutdown_daemonRuntime_core_service_py_273____Runtime_lifecy["shutdown_daemon"] --> nRuntime_lifecycle_shutdown_sequence_py
  i_nRuntimeForensicEngine__verify_p11_shutdown_and_invariantsRun["RuntimeForensicEngine._verify_p11_shutdown_and_invariants"] --> nRuntime_lifecycle_shutdown_sequence_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ShutdownSequence.execute_shutdown` L14 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *ShutdownSequence encapsulates clean exit commands, including de-registration, releasing driver pointers, and closing sockets matching specs/shutdown_sequence.md.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: declarative lifecycle with supervision trees, versus a bootstrap module that assembles everything.
- Canon anchor: Laws 4, 5, 20 (lifecycle, body independence) (`05 §1 boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/lifecycle/sleep_models.py`

### Q1. WHAT IS IT?

Module docstring: *Runtime hardware and organ sleep state dataclasses. Re-exported from canonical models.cycle_models.*

- Path: `Runtime/lifecycle/sleep_models.py:1-20` (verified length 20 lines, 378 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 13, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/maintenance/supervisor.py` x5 (e.g. `SleepPermissionResult`); `Runtime/maintenance/organ_sleep.py` x4 (e.g. `OrganSleepConfig`); `Runtime/maintenance/device_sleep.py` x2 (e.g. `DeviceSleepState`); `Runtime/maintenance/report.py` x1 (e.g. `SleepReport`); `Runtime/maintenance/scheduler.py` x1 (e.g. `SleepScore`).

```mermaid
flowchart LR
  %% no callable definitions in this file
  i_nDeviceSleepManager_register_deviceRuntime_maintenance_device["DeviceSleepManager.register_device"] --> nRuntime_lifecycle_sleep_models_py
  i_nDeviceSleepManager_set_device_sleep_stateRuntime_maintenance["DeviceSleepManager.set_device_sleep_state"] --> nRuntime_lifecycle_sleep_models_py
  i_nOrganSleepController___init__Runtime_maintenance_organ_sleep["OrganSleepController.__init__"] --> nRuntime_lifecycle_sleep_models_py
  i_nOrganSleepController___init__Runtime_maintenance_organ_sleep["OrganSleepController.__init__"] --> nRuntime_lifecycle_sleep_models_py
  i_nOrganSleepController___init__Runtime_maintenance_organ_sleep["OrganSleepController.__init__"] --> nRuntime_lifecycle_sleep_models_py
  i_nOrganSleepController___init__Runtime_maintenance_organ_sleep["OrganSleepController.__init__"] --> nRuntime_lifecycle_sleep_models_py
  i_nSleepReportGenerator_generate_reportRuntime_maintenance_repo["SleepReportGenerator.generate_report"] --> nRuntime_lifecycle_sleep_models_py
  i_nSleepScheduler_calculate_sleep_scoreRuntime_maintenance_sche["SleepScheduler.calculate_sleep_score"] --> nRuntime_lifecycle_sleep_models_py
  i_nSleepSupervisor_can_sleepRuntime_maintenance_supervisor_py_4["SleepSupervisor.can_sleep"] --> nRuntime_lifecycle_sleep_models_py
  i_nSleepSupervisor_can_sleepRuntime_maintenance_supervisor_py_5["SleepSupervisor.can_sleep"] --> nRuntime_lifecycle_sleep_models_py
  i_nSleepSupervisor_can_sleepRuntime_maintenance_supervisor_py_6["SleepSupervisor.can_sleep"] --> nRuntime_lifecycle_sleep_models_py
  i_nSleepSupervisor_can_sleepRuntime_maintenance_supervisor_py_7["SleepSupervisor.can_sleep"] --> nRuntime_lifecycle_sleep_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Runtime hardware and organ sleep state dataclasses. Re-exported from canonical models.cycle_models.*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 13 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: declarative lifecycle with supervision trees, versus a bootstrap module that assembles everything.
- Canon anchor: Laws 4, 5, 20 (lifecycle, body independence) (`05 §1 boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/lifecycle/state.py`

### Q1. WHAT IS IT?

Module docstring: *Runtime.lifecycle.state — Public re-export module.  RuntimeState is defined in Runtime.core.state_machine. This module provides a canonical backward-compatible import alias:     from Runtime.lifecycle*

- Path: `Runtime/lifecycle/state.py:1-10` (verified length 10 lines, 339 bytes).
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

- [INFERRED] Stated intent: *Runtime.lifecycle.state — Public re-export module.  RuntimeState is defined in Runtime.core.state_machine. This module provides a canonical backward-compatible import alias:     from Runtime.lifecycle*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: declarative lifecycle with supervision trees, versus a bootstrap module that assembles everything.
- Canon anchor: Laws 4, 5, 20 (lifecycle, body independence) (`05 §1 boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/lifecycle/state_enums.py`

### Q1. WHAT IS IT?

Module docstring: *Runtime System and Cognitive state enums. Re-exported from canonical models.cognitive_state.*

- Path: `Runtime/lifecycle/state_enums.py:1-8` (verified length 8 lines, 226 bytes).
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

- [INFERRED] Stated intent: *Runtime System and Cognitive state enums. Re-exported from canonical models.cognitive_state.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: declarative lifecycle with supervision trees, versus a bootstrap module that assembles everything.
- Canon anchor: Laws 4, 5, 20 (lifecycle, body independence) (`05 §1 boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.

