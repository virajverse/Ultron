# Slice `s15_runtime_organs` — Runtime Organs (eye/ear/mouth/manipulator + C++ cores)

**Files in slice:** 120 | **Lines:** 14714 | **Verified edges:** 644 | **Dead callables:** 241

**Canon anchor:** Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) — `05 §3 two-step transduction`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `Runtime/core/adapters/__init__.py` | 7 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `Runtime/core/adapters/adapter.py` | 82 | 6 | 0 | 0 | 7 | 0 | AST_FULL_SCAN |
| 3 | `Runtime/core/adapters/adapter_builder.py` | 120 | 1 | 0 | 5 | 5 | 0 | AST_FULL_SCAN |
| 4 | `Runtime/core/adapters/adapter_factory.py` | 44 | 1 | 0 | 2 | 5 | 2 | AST_FULL_SCAN |
| 5 | `Runtime/core/adapters/adapter_manager.py` | 117 | 1 | 0 | 9 | 17 | 0 | AST_FULL_SCAN |
| 6 | `Runtime/core/adapters/adapter_registry.py` | 73 | 1 | 0 | 0 | 5 | 0 | AST_FULL_SCAN |
| 7 | `Runtime/core/adapters/adapter_resolver.py` | 72 | 1 | 0 | 19 | 20 | 0 | AST_FULL_SCAN |
| 8 | `Runtime/core/adapters/base_adapter.py` | 141 | 1 | 0 | 5 | 4 | 3 | AST_FULL_SCAN |
| 9 | `Runtime/core/adapters/battery_adapter.py` | 26 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 10 | `Runtime/core/adapters/bluetooth_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 11 | `Runtime/core/adapters/camera_adapter.py` | 37 | 1 | 0 | 1 | 3 | 1 | AST_FULL_SCAN |
| 12 | `Runtime/core/adapters/display_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 13 | `Runtime/core/adapters/ethernet_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 14 | `Runtime/core/adapters/gpio_adapter.py` | 20 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 15 | `Runtime/core/adapters/gps_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 16 | `Runtime/core/adapters/gpu_adapter.py` | 26 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 17 | `Runtime/core/adapters/keyboard_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 18 | `Runtime/core/adapters/microphone_adapter.py` | 31 | 1 | 0 | 1 | 0 | 1 | AST_FULL_SCAN |
| 19 | `Runtime/core/adapters/mouse_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 20 | `Runtime/core/adapters/network_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 21 | `Runtime/core/adapters/serial_adapter.py` | 29 | 1 | 0 | 2 | 0 | 1 | AST_FULL_SCAN |
| 22 | `Runtime/core/adapters/speaker_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 23 | `Runtime/core/adapters/storage_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 24 | `Runtime/core/adapters/touchscreen_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 25 | `Runtime/core/adapters/usb_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 26 | `Runtime/core/adapters/wifi_adapter.py` | 14 | 1 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 27 | `Runtime/core/bootstrap.py` | 677 | 0 | 1 | 71 | 12 | 4 | AST_FULL_SCAN |
| 28 | `Runtime/core/capability_registry.py` | 7 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 29 | `Runtime/core/config.py` | 107 | 0 | 1 | 3 | 4 | 9 | AST_FULL_SCAN |
| 30 | `Runtime/core/context.py` | 329 | 4 | 0 | 17 | 60 | 0 | AST_FULL_SCAN |
| 31 | `Runtime/core/device.py` | 81 | 7 | 0 | 0 | 16 | 0 | AST_FULL_SCAN |
| 32 | `Runtime/core/device_builder.py` | 81 | 2 | 0 | 1 | 13 | 0 | AST_FULL_SCAN |
| 33 | `Runtime/core/device_discovery.py` | 46 | 1 | 0 | 2 | 1 | 0 | AST_FULL_SCAN |
| 34 | `Runtime/core/device_manager.py` | 149 | 1 | 0 | 15 | 34 | 0 | AST_FULL_SCAN |
| 35 | `Runtime/core/device_watcher.py` | 116 | 1 | 0 | 9 | 5 | 3 | AST_FULL_SCAN |
| 36 | `Runtime/core/driver.py` | 33 | 2 | 0 | 0 | 6 | 0 | AST_FULL_SCAN |
| 37 | `Runtime/core/driver_inspector.py` | 66 | 1 | 0 | 4 | 6 | 1 | AST_FULL_SCAN |
| 38 | `Runtime/core/driver_manager.py` | 148 | 1 | 0 | 20 | 17 | 4 | AST_FULL_SCAN |
| 39 | `Runtime/core/driver_resolver.py` | 95 | 1 | 0 | 4 | 3 | 0 | AST_FULL_SCAN |
| 40 | `Runtime/core/environment_scanner.py` | 131 | 1 | 0 | 2 | 1 | 15 | AST_FULL_SCAN |
| 41 | `Runtime/core/events/__init__.py` | 2 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 42 | `Runtime/core/events/dispatcher.py` | 3 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 43 | `Runtime/core/events/models.py` | 22 | 2 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 44 | `Runtime/core/events/publisher.py` | 3 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 45 | `Runtime/core/events/subscriber.py` | 3 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 46 | `Runtime/core/exceptions.py` | 27 | 7 | 0 | 0 | 9 | 0 | AST_FULL_SCAN |
| 47 | `Runtime/core/hardware_discovery/__init__.py` | 123 | 3 | 0 | 6 | 6 | 3 | AST_FULL_SCAN |
| 48 | `Runtime/core/hardware_discovery/android.py` | 197 | 1 | 6 | 13 | 10 | 10 | AST_FULL_SCAN |
| 49 | `Runtime/core/hardware_discovery/docker.py` | 53 | 1 | 0 | 1 | 1 | 2 | AST_FULL_SCAN |
| 50 | `Runtime/core/hardware_discovery/linux.py` | 263 | 1 | 0 | 10 | 10 | 18 | AST_FULL_SCAN |
| 51 | `Runtime/core/hardware_discovery/macos.py` | 176 | 1 | 0 | 8 | 8 | 20 | AST_FULL_SCAN |
| 52 | `Runtime/core/hardware_discovery/ros.py` | 223 | 1 | 8 | 15 | 12 | 15 | AST_FULL_SCAN |
| 53 | `Runtime/core/hardware_discovery/windows.py` | 321 | 1 | 0 | 11 | 11 | 38 | AST_FULL_SCAN |
| 54 | `Runtime/core/identity.py` | 366 | 5 | 1 | 8 | 20 | 33 | AST_FULL_SCAN |
| 55 | `Runtime/core/models.py` | 125 | 9 | 0 | 0 | 36 | 1 | AST_FULL_SCAN |
| 56 | `Runtime/core/profile_resolver.py` | 91 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 57 | `Runtime/core/registry/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 58 | `Runtime/core/registry/base_registry.py` | 103 | 1 | 0 | 3 | 3 | 1 | AST_FULL_SCAN |
| 59 | `Runtime/core/registry/capability_registry.py` | 454 | 5 | 1 | 22 | 11 | 1 | AST_FULL_SCAN |
| 60 | `Runtime/core/registry/device_registry.py` | 67 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 61 | `Runtime/core/registry/driver_registry.py` | 42 | 1 | 0 | 0 | 3 | 0 | AST_FULL_SCAN |
| 62 | `Runtime/core/registry/profile_registry.py` | 13 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 63 | `Runtime/core/resource_monitor.py` | 124 | 1 | 0 | 4 | 8 | 6 | AST_FULL_SCAN |
| 64 | `Runtime/core/service.py` | 337 | 0 | 11 | 29 | 9 | 13 | AST_FULL_SCAN |
| 65 | `Runtime/core/state_machine.py` | 34 | 1 | 1 | 1 | 2 | 0 | AST_FULL_SCAN |
| 66 | `Runtime/organs/__init__.py` | 1 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 67 | `Runtime/organs/ear/__init__.py` | 12 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 68 | `Runtime/organs/ear/acoustic_entity_tracker.py` | 285 | 1 | 0 | 12 | 8 | 0 | AST_FULL_SCAN |
| 69 | `Runtime/organs/ear/auditory_recorder.py` | 140 | 1 | 0 | 0 | 5 | 6 | AST_FULL_SCAN |
| 70 | `Runtime/organs/ear/calibration.py` | 50 | 1 | 0 | 1 | 6 | 0 | AST_FULL_SCAN |
| 71 | `Runtime/organs/ear/cochlea.py` | 123 | 1 | 0 | 3 | 6 | 0 | AST_FULL_SCAN |
| 72 | `Runtime/organs/ear/ear_interfaces.py` | 159 | 9 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 73 | `Runtime/organs/ear/ear_models.py` | 42 | 0 | 0 | 0 | 61 | 0 | AST_FULL_SCAN |
| 74 | `Runtime/organs/ear/localization.py` | 125 | 1 | 0 | 0 | 9 | 0 | AST_FULL_SCAN |
| 75 | `Runtime/organs/ear/physics.py` | 73 | 1 | 0 | 3 | 6 | 0 | AST_FULL_SCAN |
| 76 | `Runtime/organs/ear/stt_adapter.py` | 136 | 1 | 0 | 1 | 8 | 4 | AST_FULL_SCAN |
| 77 | `Runtime/organs/ear/system.py` | 388 | 1 | 0 | 28 | 28 | 3 | AST_FULL_SCAN |
| 78 | `Runtime/organs/eye/__init__.py` | 34 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 79 | `Runtime/organs/eye/cortex.py` | 65 | 1 | 0 | 0 | 0 | 3 | AST_FULL_SCAN |
| 80 | `Runtime/organs/eye/depth_adapter.py` | 102 | 1 | 0 | 5 | 6 | 1 | AST_FULL_SCAN |
| 81 | `Runtime/organs/eye/detection_adapter.py` | 711 | 7 | 0 | 32 | 22 | 25 | AST_FULL_SCAN |
| 82 | `Runtime/organs/eye/estimation.py` | 235 | 2 | 0 | 8 | 16 | 0 | AST_FULL_SCAN |
| 83 | `Runtime/organs/eye/evidence.py` | 92 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 84 | `Runtime/organs/eye/eye_interfaces.py` | 90 | 7 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 85 | `Runtime/organs/eye/interface_organ.py` | 109 | 1 | 0 | 4 | 3 | 0 | AST_FULL_SCAN |
| 86 | `Runtime/organs/eye/models/confidence_vector.py` | 12 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 87 | `Runtime/organs/eye/models/eye_models.py` | 401 | 26 | 0 | 0 | 170 | 1 | AST_FULL_SCAN |
| 88 | `Runtime/organs/eye/optics.py` | 91 | 2 | 0 | 5 | 11 | 2 | AST_FULL_SCAN |
| 89 | `Runtime/organs/eye/representation.py` | 333 | 2 | 0 | 18 | 13 | 0 | AST_FULL_SCAN |
| 90 | `Runtime/organs/eye/retina.py` | 863 | 4 | 1 | 27 | 39 | 12 | AST_FULL_SCAN |
| 91 | `Runtime/organs/eye/sensory_recorder.py` | 153 | 1 | 0 | 9 | 17 | 10 | AST_FULL_SCAN |
| 92 | `Runtime/organs/eye/system.py` | 757 | 2 | 0 | 59 | 87 | 17 | AST_FULL_SCAN |
| 93 | `Runtime/organs/eye/tracking_adapter.py` | 179 | 1 | 0 | 7 | 9 | 0 | AST_FULL_SCAN |
| 94 | `Runtime/organs/manipulator/action_mapper.py` | 121 | 1 | 0 | 7 | 4 | 0 | AST_FULL_SCAN |
| 95 | `Runtime/organs/manipulator/actuators/__init__.py` | 4 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 96 | `Runtime/organs/manipulator/actuators/actuator_manager.py` | 218 | 1 | 0 | 8 | 35 | 1 | AST_FULL_SCAN |
| 97 | `Runtime/organs/manipulator/actuators/base.py` | 32 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 98 | `Runtime/organs/manipulator/actuators/capability_registry.py` | 48 | 1 | 0 | 0 | 7 | 0 | AST_FULL_SCAN |
| 99 | `Runtime/organs/manipulator/actuators/interfaces.py` | 48 | 2 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 100 | `Runtime/organs/manipulator/actuators/keyboard.py` | 191 | 1 | 1 | 1 | 14 | 7 | AST_FULL_SCAN |
| 101 | `Runtime/organs/manipulator/actuators/motor_queue.py` | 152 | 1 | 0 | 2 | 24 | 0 | AST_FULL_SCAN |
| 102 | `Runtime/organs/manipulator/actuators/mouse.py` | 242 | 1 | 1 | 3 | 14 | 6 | AST_FULL_SCAN |
| 103 | `Runtime/organs/manipulator/actuators/screen.py` | 28 | 1 | 0 | 0 | 2 | 1 | AST_FULL_SCAN |
| 104 | `Runtime/organs/manipulator/actuators/session.py` | 88 | 2 | 0 | 0 | 6 | 0 | AST_FULL_SCAN |
| 105 | `Runtime/organs/manipulator/actuators/speaker.py` | 29 | 1 | 0 | 0 | 2 | 1 | AST_FULL_SCAN |
| 106 | `Runtime/organs/manipulator/actuators/touch.py` | 58 | 1 | 0 | 1 | 4 | 0 | AST_FULL_SCAN |
| 107 | `Runtime/organs/manipulator/execution_journal.py` | 87 | 1 | 0 | 0 | 10 | 0 | AST_FULL_SCAN |
| 108 | `Runtime/organs/manipulator/interfaces.py` | 69 | 2 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 109 | `Runtime/organs/manipulator/manipulator_models.py` | 30 | 0 | 0 | 0 | 49 | 0 | AST_FULL_SCAN |
| 110 | `Runtime/organs/manipulator/organ.py` | 8 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 111 | `Runtime/organs/manipulator/system.py` | 269 | 1 | 0 | 21 | 53 | 8 | AST_FULL_SCAN |
| 112 | `Runtime/organs/manipulator/trajectory_engine.py` | 75 | 1 | 0 | 1 | 4 | 2 | AST_FULL_SCAN |
| 113 | `Runtime/organs/manipulator/verification_engine.py` | 93 | 1 | 0 | 4 | 7 | 0 | AST_FULL_SCAN |
| 114 | `Runtime/organs/mouth/__init__.py` | 34 | 0 | 1 | 0 | 0 | 0 | AST_FULL_SCAN |
| 115 | `Runtime/organs/mouth/communication_memory.py` | 45 | 1 | 0 | 1 | 19 | 0 | AST_FULL_SCAN |
| 116 | `Runtime/organs/mouth/mouth_interfaces.py` | 111 | 3 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 117 | `Runtime/organs/mouth/mouth_models.py` | 94 | 6 | 0 | 0 | 27 | 0 | AST_FULL_SCAN |
| 118 | `Runtime/organs/mouth/speaker_dispatcher.py` | 140 | 1 | 0 | 7 | 25 | 1 | AST_FULL_SCAN |
| 119 | `Runtime/organs/mouth/system.py` | 248 | 1 | 0 | 36 | 34 | 4 | AST_FULL_SCAN |
| 120 | `Runtime/organs/mouth/vocalizer.py` | 159 | 1 | 0 | 7 | 11 | 5 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_RUNTIME -.-> nSG_CONNECTOR
  nSG_RUNTIME --> nSG_CONNECTOR
  nSG_RUNTIME -.-> nSG_CONTRACTS
```


---

## `Runtime/core/adapters/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/__init__.py:1-7` (verified length 7 lines, 507 bytes).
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
- [INFERRED] The file is a Runtime module wired through 11 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/adapters/adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/adapter.py:1-82` (verified length 82 lines, 2365 bytes).
- Classes: `AdapterState` L6-14 (bases: Enum, 0 methods); `AdapterInterface` L16-21 (bases: Enum, 0 methods); `AdapterStats` L24-30 (bases: object, 0 methods); `AdapterHealthSnapshot` L33-40 (bases: object, 0 methods); `Adapter` L43-74 (bases: object, 0 methods); `AdapterResult` L77-81 (bases: object, 0 methods).
- Owned state: module-level definitions only (6 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/adapters/adapter_builder.py` x2 (e.g. `Adapter`); `Runtime/core/adapters/serial_adapter.py` x2 (e.g. `AdapterResult`); `Runtime/core/adapters/base_adapter.py` x1 (e.g. `AdapterHealthSnapshot`); `Runtime/core/adapters/camera_adapter.py` x1 (e.g. `AdapterResult`); `Runtime/core/adapters/microphone_adapter.py` x1 (e.g. `AdapterResult`).

```mermaid
flowchart LR
  nAdapterState["AdapterState (L6-14)"]
  nAdapterInterface["AdapterInterface (L16-21)"]
  nAdapterStats["AdapterStats (L24-30)"]
  nAdapterHealthSnapshot["AdapterHealthSnapshot (L33-40)"]
  nAdapter["Adapter (L43-74)"]
  nAdapterResult["AdapterResult (L77-81)"]
  i_nAdapterBuilder_build_adapter_infoRuntime_core_adapters_adapt["AdapterBuilder.build_adapter_info"] --> nRuntime_core_adapters_adapter_py
  i_nAdapterBuilder_build_adapter_infoRuntime_core_adapters_adapt["AdapterBuilder.build_adapter_info"] --> nRuntime_core_adapters_adapter_py
  i_nBaseAdapter_healthRuntime_core_adapters_base_adapter_py_48__["BaseAdapter.health"] --> nRuntime_core_adapters_adapter_py
  i_nCameraAdapter__execute_internalRuntime_core_adapters_camera_["CameraAdapter._execute_internal"] --> nRuntime_core_adapters_adapter_py
  i_nMicrophoneAdapter__execute_internalRuntime_core_adapters_mic["MicrophoneAdapter._execute_internal"] --> nRuntime_core_adapters_adapter_py
  i_nSerialAdapter__execute_internalRuntime_core_adapters_serial_["SerialAdapter._execute_internal"] --> nRuntime_core_adapters_adapter_py
  i_nSerialAdapter__execute_internalRuntime_core_adapters_serial_["SerialAdapter._execute_internal"] --> nRuntime_core_adapters_adapter_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Immutable representation of a normalized Runtime Adapter.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/adapters/adapter_builder.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/adapter_builder.py:1-120` (verified length 120 lines, 4594 bytes).
- Classes: `AdapterBuilder` L8-120 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/adapters/adapter_builder.py` x3 (e.g. `AdapterBuilder._resolve_interfaces`); `Runtime/core/adapters/adapter_factory.py` x1 (e.g. `AdapterBuilder.build_adapter_info`); `Runtime/runtime_verification/test_adapter_manager.py` x1 (e.g. `AdapterBuilder.build_adapter_info`).

Outgoing callees/channels: `CALL AdapterBuilder._resolve_interfaces` x1; `CALL AdapterBuilder._resolve_operations` x1; `CALL AdapterBuilder._resolve_capabilities` x1; `CALL Adapter` x1; `CALL AdapterStats` x1.

Evidence lines: `Runtime/core/adapters/adapter_builder.py:20 -> Runtime/core/adapters/adapter_builder.py:AdapterBuilder._resolve_interfaces`, `Runtime/core/adapters/adapter_builder.py:21 -> Runtime/core/adapters/adapter_builder.py:AdapterBuilder._resolve_operations`, `Runtime/core/adapters/adapter_builder.py:22 -> Runtime/core/adapters/adapter_builder.py:AdapterBuilder._resolve_capabilities`, `Runtime/core/adapters/adapter_builder.py:24 -> Runtime/core/adapters/adapter.py:Adapter`, `Runtime/core/adapters/adapter_builder.py:45 -> Runtime/core/adapters/adapter.py:AdapterStats`.

```mermaid
flowchart LR
  nAdapterBuilder["AdapterBuilder (L8-120)"]
  nAdapterBuilder_build_adapter_info -->|"_resolve_interfaces"| t_nAdapterBuilderAdapterBuilder__resolve_interfaces["AdapterBuilder._resolve_interfaces @Runtime/core/adapters/adapter_builder.py"]
  nAdapterBuilder_build_adapter_info -->|"_resolve_operations"| t_nAdapterBuilderAdapterBuilder__resolve_operations["AdapterBuilder._resolve_operations @Runtime/core/adapters/adapter_builder.py"]
  nAdapterBuilder_build_adapter_info -->|"_resolve_capabilities"| t_nAdapterBuilderAdapterBuilder__resolve_capabilities["AdapterBuilder._resolve_capabilities @Runtime/core/adapters/adapter_builder.py"]
  nAdapterBuilder_build_adapter_info -->|"Adapter"| t_nAdapterAdapter["Adapter @Runtime/core/adapters/adapter.py"]
  nAdapterBuilder_build_adapter_info -->|"AdapterStats"| t_nAdapterStatsAdapterStats["AdapterStats @Runtime/core/adapters/adapter.py"]
  i_nAdapterBuilder_build_adapter_infoRuntime_core_adapters_adapt["AdapterBuilder.build_adapter_info"] --> nRuntime_core_adapters_adapter_builder_py
  i_nAdapterBuilder_build_adapter_infoRuntime_core_adapters_adapt["AdapterBuilder.build_adapter_info"] --> nRuntime_core_adapters_adapter_builder_py
  i_nAdapterBuilder_build_adapter_infoRuntime_core_adapters_adapt["AdapterBuilder.build_adapter_info"] --> nRuntime_core_adapters_adapter_builder_py
  i_nAdapterFactory_create_adapterRuntime_core_adapters_adapter_f["AdapterFactory.create_adapter"] --> nRuntime_core_adapters_adapter_builder_py
  i_nAdapterBuilderTest_runRuntime_runtime_verification_test_adap["AdapterBuilderTest.run"] --> nRuntime_core_adapters_adapter_builder_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AdapterBuilder.build_adapter_info` L20 -> `AdapterBuilder._resolve_interfaces` [CALL/LIVE_WIRED]
1. `AdapterBuilder.build_adapter_info` L21 -> `AdapterBuilder._resolve_operations` [CALL/LIVE_WIRED]
1. `AdapterBuilder.build_adapter_info` L22 -> `AdapterBuilder._resolve_capabilities` [CALL/LIVE_WIRED]
1. `AdapterBuilder.build_adapter_info` L24 -> `Adapter` [CALL/LIVE_WIRED]
1. `AdapterBuilder.build_adapter_info` L45 -> `AdapterStats` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Builds and normalizes immutable Adapter info structures from Device data models.*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/adapters/adapter_factory.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/adapter_factory.py:1-44` (verified length 44 lines, 2052 bytes).
- Classes: `AdapterFactory` L11-44 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_adapter_manager.py` x2 (e.g. `AdapterFactory.create_adapter`); `Runtime/core/bootstrap.py` x1 (e.g. `AdapterFactory.create_adapter`); `Runtime/network/ws_server.py` x1 (e.g. `AdapterFactory.create_adapter`); `Runtime/tools/runtime_forensic_engine.py` x1 (e.g. `AdapterFactory.create_adapter`).

Outgoing callees/channels: `CALL AdapterResolver.resolve_adapter_class` x1; `CALL AdapterBuilder.build_adapter_info` x1.

Evidence lines: `Runtime/core/adapters/adapter_factory.py:22 -> Runtime/core/adapters/adapter_resolver.py:AdapterResolver.resolve_adapter_class`, `Runtime/core/adapters/adapter_factory.py:30 -> Runtime/core/adapters/adapter_builder.py:AdapterBuilder.build_adapter_info`.

```mermaid
flowchart LR
  nAdapterFactory["AdapterFactory (L11-44)"]
  nAdapterFactory_create_adapter -->|"resolve_adapter_class"| t_nAdapterResolverAdapterResolver_resolve_adapter_class["AdapterResolver.resolve_adapter_class @Runtime/core/adapters/adapter_resolver.py"]
  nAdapterFactory_create_adapter -->|"build_adapter_info"| t_nAdapterBuilderAdapterBuilder_build_adapter_info["AdapterBuilder.build_adapter_info @Runtime/core/adapters/adapter_builder.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_481____Runtime_co["bootstrap_runtime"] --> nRuntime_core_adapters_adapter_factory_py
  i_n_register_device_in_runtimeRuntime_network_ws_server_py_461_["_register_device_in_runtime"] --> nRuntime_core_adapters_adapter_factory_py
  i_nAdapterRegistryTest_runRuntime_runtime_verification_test_ada["AdapterRegistryTest.run"] --> nRuntime_core_adapters_adapter_factory_py
  i_nAdapterHealthTest_runRuntime_runtime_verification_test_adapt["AdapterHealthTest.run"] --> nRuntime_core_adapters_adapter_factory_py
  i_nRuntimeForensicEngine__verify_p4_drivers_and_adaptersRuntime["RuntimeForensicEngine._verify_p4_drivers_and_adapters"] --> nRuntime_core_adapters_adapter_factory_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AdapterFactory.create_adapter` L22 -> `AdapterResolver.resolve_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterFactory.create_adapter` L30 -> `AdapterBuilder.build_adapter_info` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 42)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Constructs concrete BaseAdapter subclasses from normalized Device records. Handles validation, dependency injection, and plugin resolutions.*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **SWALLOWED_RETURN_DEFAULT x1** at Runtime/core/adapters/adapter_factory.py:42 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **BROAD_EXCEPT x1** at Runtime/core/adapters/adapter_factory.py:42 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SWALLOWED_RETURN_DEFAULT(x1 @ 42); BROAD_EXCEPT(x1 @ 42).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/adapters/adapter_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/adapter_manager.py:1-117` (verified length 117 lines, 5366 bytes).
- Classes: `AdapterManager` L11-117 (bases: object, 17 methods).
- Owned state: instance attributes `AdapterManager._registry` L19
- Concurrency evidence: none detected
- In-edges: 17, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/adapters/adapter_manager.py` x7 (e.g. `AdapterManager._dispatch_lifecycle_event`); `Runtime/core/bootstrap.py` x7 (e.g. `AdapterManager.__init__`); `Runtime/runtime_verification/test_adapter_manager.py` x3 (e.g. `AdapterManager.__init__`).

Outgoing callees/channels: `CALL AdapterManager._dispatch_lifecycle_event` x6; `CALL RuntimeContext.get_instance` x2; `CALL AdapterManager.get_adapter` x1.

Evidence lines: `Runtime/core/adapters/adapter_manager.py:19 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/core/adapters/adapter_manager.py:24 -> Runtime/core/adapters/adapter_manager.py:AdapterManager._dispatch_lifecycle_event`, `Runtime/core/adapters/adapter_manager.py:30 -> Runtime/core/adapters/adapter_manager.py:AdapterManager._dispatch_lifecycle_event`, `Runtime/core/adapters/adapter_manager.py:48 -> Runtime/core/adapters/adapter_manager.py:AdapterManager._dispatch_lifecycle_event`, `Runtime/core/adapters/adapter_manager.py:50 -> Runtime/core/adapters/adapter_manager.py:AdapterManager._dispatch_lifecycle_event`, `Runtime/core/adapters/adapter_manager.py:58 -> Runtime/core/adapters/adapter_manager.py:AdapterManager._dispatch_lifecycle_event`, `Runtime/core/adapters/adapter_manager.py:68 -> Runtime/core/adapters/adapter_manager.py:AdapterManager.get_adapter`, `Runtime/core/adapters/adapter_manager.py:87 -> Runtime/core/adapters/adapter_manager.py:AdapterManager._dispatch_lifecycle_event`.

```mermaid
flowchart LR
  nAdapterManager["AdapterManager (L11-117)"]
  nAdapterManager___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nAdapterManager_register_adapter -->|"_dispatch_lifecycle_event"| t_nAdapterManagerAdapterManager__dispatch_lifecycle_event["AdapterManager._dispatch_lifecycle_event @Runtime/core/adapters/adapter_manager.py"]
  nAdapterManager_unregister_adapter -->|"_dispatch_lifecycle_event"| t_nAdapterManagerAdapterManager__dispatch_lifecycle_event["AdapterManager._dispatch_lifecycle_event @Runtime/core/adapters/adapter_manager.py"]
  nAdapterManager_initialize_adapters -->|"_dispatch_lifecycle_event"| t_nAdapterManagerAdapterManager__dispatch_lifecycle_event["AdapterManager._dispatch_lifecycle_event @Runtime/core/adapters/adapter_manager.py"]
  nAdapterManager_shutdown_adapters -->|"_dispatch_lifecycle_event"| t_nAdapterManagerAdapterManager__dispatch_lifecycle_event["AdapterManager._dispatch_lifecycle_event @Runtime/core/adapters/adapter_manager.py"]
  nAdapterManager_update_adapter_status -->|"get_adapter"| t_nAdapterManagerAdapterManager_get_adapter["AdapterManager.get_adapter @Runtime/core/adapters/adapter_manager.py"]
  nAdapterManager_update_adapter_status -->|"_dispatch_lifecycle_event"| t_nAdapterManagerAdapterManager__dispatch_lifecycle_event["AdapterManager._dispatch_lifecycle_event @Runtime/core/adapters/adapter_manager.py"]
  nAdapterManager__dispatch_lifecycle_event -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  i_nAdapterManager_register_adapterRuntime_core_adapters_adapter["AdapterManager.register_adapter"] --> nRuntime_core_adapters_adapter_manager_py
  i_nAdapterManager_unregister_adapterRuntime_core_adapters_adapt["AdapterManager.unregister_adapter"] --> nRuntime_core_adapters_adapter_manager_py
  i_nAdapterManager_initialize_adaptersRuntime_core_adapters_adap["AdapterManager.initialize_adapters"] --> nRuntime_core_adapters_adapter_manager_py
  i_nAdapterManager_initialize_adaptersRuntime_core_adapters_adap["AdapterManager.initialize_adapters"] --> nRuntime_core_adapters_adapter_manager_py
  i_nAdapterManager_shutdown_adaptersRuntime_core_adapters_adapte["AdapterManager.shutdown_adapters"] --> nRuntime_core_adapters_adapter_manager_py
  i_nAdapterManager_update_adapter_statusRuntime_core_adapters_ad["AdapterManager.update_adapter_status"] --> nRuntime_core_adapters_adapter_manager_py
  i_nAdapterManager_update_adapter_statusRuntime_core_adapters_ad["AdapterManager.update_adapter_status"] --> nRuntime_core_adapters_adapter_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_502____Runtime_co["bootstrap_runtime"] --> nRuntime_core_adapters_adapter_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_502____Runtime_co["bootstrap_runtime"] --> nRuntime_core_adapters_adapter_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_520____Runtime_co["bootstrap_runtime"] --> nRuntime_core_adapters_adapter_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_536____Runtime_co["bootstrap_runtime"] --> nRuntime_core_adapters_adapter_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_536____Runtime_co["bootstrap_runtime"] --> nRuntime_core_adapters_adapter_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AdapterManager.__init__` L19 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `AdapterManager.register_adapter` L24 -> `AdapterManager._dispatch_lifecycle_event` [CALL/LIVE_WIRED]
1. `AdapterManager.unregister_adapter` L30 -> `AdapterManager._dispatch_lifecycle_event` [CALL/LIVE_WIRED]
1. `AdapterManager.initialize_adapters` L48 -> `AdapterManager._dispatch_lifecycle_event` [CALL/LIVE_WIRED]
1. `AdapterManager.initialize_adapters` L50 -> `AdapterManager._dispatch_lifecycle_event` [CALL/LIVE_WIRED]
1. `AdapterManager.shutdown_adapters` L58 -> `AdapterManager._dispatch_lifecycle_event` [CALL/LIVE_WIRED]
1. `AdapterManager.update_adapter_status` L68 -> `AdapterManager.get_adapter` [CALL/LIVE_WIRED]
1. `AdapterManager.update_adapter_status` L87 -> `AdapterManager._dispatch_lifecycle_event` [CALL/LIVE_WIRED]
1. `AdapterManager._dispatch_lifecycle_event` L92 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinator wrapper that orchestrates queries, health validation cycles, and command executions.  WARNING: AdapterManager does not own adapter state*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 9 verified out-edge(s) and 17 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AdapterManager.unregister_adapter` L26, `AdapterManager.shutdown_adapters` L52, `AdapterManager.refresh_adapters` L60, `AdapterManager.update_adapter_status` L66, `AdapterManager.find_by_device` L98, `AdapterManager.find_by_type` L101, `AdapterManager.find_by_capability` L104, `AdapterManager.find_by_state` L107, `AdapterManager.find_by_health` L110, `AdapterManager.find_enabled` L113.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 11 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/adapters/adapter_registry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/adapter_registry.py:1-73` (verified length 73 lines, 3211 bytes).
- Classes: `AdapterRegistry` L12-73 (bases: BaseRegistry, 13 methods).
- Owned state: instance attributes `AdapterRegistry.registry_schema_version` L19, `AdapterRegistry.registry_created` L20, `AdapterRegistry.registry_updated` L21
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/context.py` x5 (e.g. `AdapterRegistry.__init__`).

```mermaid
flowchart LR
  nAdapterRegistry["AdapterRegistry (L12-73)"]
  i_nRuntimeContext___init__Runtime_core_context_py_96____Runtime["RuntimeContext.__init__"] --> nRuntime_core_adapters_adapter_registry_py
  i_nRuntimeContext___init__Runtime_core_context_py_96____Runtime["RuntimeContext.__init__"] --> nRuntime_core_adapters_adapter_registry_py
  i_nRuntimeContext_active_adaptersRuntime_core_context_py_190___["RuntimeContext.active_adapters"] --> nRuntime_core_adapters_adapter_registry_py
  i_nRuntimeContext_reset_contextRuntime_core_context_py_320____R["RuntimeContext.reset_context"] --> nRuntime_core_adapters_adapter_registry_py
  i_nRuntimeContext_reset_contextRuntime_core_context_py_320____R["RuntimeContext.reset_context"] --> nRuntime_core_adapters_adapter_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe registry managing Runtime Adapter instances with atomic transaction commits.*.
- [INFERRED] The file is a Runtime module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AdapterRegistry.register_adapter` L23, `AdapterRegistry.unregister_adapter` L30, `AdapterRegistry.get_adapter` L38, `AdapterRegistry.list_adapters` L42, `AdapterRegistry.find_by_device` L51, `AdapterRegistry.find_by_type` L57, `AdapterRegistry.find_by_capability` L60, `AdapterRegistry.find_by_state` L63, `AdapterRegistry.find_by_health` L66, `AdapterRegistry.find_enabled` L69.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 11 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/adapters/adapter_resolver.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/adapter_resolver.py:1-72` (verified length 72 lines, 3729 bytes).
- Classes: `AdapterResolver` L8-72 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 20, out-edges: 19.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/adapters/adapter_resolver.py` x19 (e.g. `AdapterResolver._initialize_default_mappings`); `Runtime/core/adapters/adapter_factory.py` x1 (e.g. `AdapterResolver.resolve_adapter_class`).

Outgoing callees/channels: `CALL AdapterResolver.register_adapter_class` x18; `CALL AdapterResolver._initialize_default_mappings` x1.

Evidence lines: `Runtime/core/adapters/adapter_resolver.py:24 -> Runtime/core/adapters/adapter_resolver.py:AdapterResolver._initialize_default_mappings`, `Runtime/core/adapters/adapter_resolver.py:55 -> Runtime/core/adapters/adapter_resolver.py:AdapterResolver.register_adapter_class`, `Runtime/core/adapters/adapter_resolver.py:56 -> Runtime/core/adapters/adapter_resolver.py:AdapterResolver.register_adapter_class`, `Runtime/core/adapters/adapter_resolver.py:57 -> Runtime/core/adapters/adapter_resolver.py:AdapterResolver.register_adapter_class`, `Runtime/core/adapters/adapter_resolver.py:58 -> Runtime/core/adapters/adapter_resolver.py:AdapterResolver.register_adapter_class`, `Runtime/core/adapters/adapter_resolver.py:59 -> Runtime/core/adapters/adapter_resolver.py:AdapterResolver.register_adapter_class`, `Runtime/core/adapters/adapter_resolver.py:60 -> Runtime/core/adapters/adapter_resolver.py:AdapterResolver.register_adapter_class`, `Runtime/core/adapters/adapter_resolver.py:61 -> Runtime/core/adapters/adapter_resolver.py:AdapterResolver.register_adapter_class`.

```mermaid
flowchart LR
  nAdapterResolver["AdapterResolver (L8-72)"]
  nAdapterResolver_resolve_adapter_class -->|"_initialize_default_mappings"| t_nAdapterResolverAdapterResolver__initialize_default_mappings["AdapterResolver._initialize_default_mappings @Runtime/core/adapters/adapter_resolver.py"]
  nAdapterResolver__initialize_default_mappings -->|"register_adapter_class"| t_nAdapterResolverAdapterResolver_register_adapter_class["AdapterResolver.register_adapter_class @Runtime/core/adapters/adapter_resolver.py"]
  i_nAdapterFactory_create_adapterRuntime_core_adapters_adapter_f["AdapterFactory.create_adapter"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver_resolve_adapter_classRuntime_core_adapters_a["AdapterResolver.resolve_adapter_class"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
  i_nAdapterResolver__initialize_default_mappingsRuntime_core_ada["AdapterResolver._initialize_default_mappings"] --> nRuntime_core_adapters_adapter_resolver_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AdapterResolver.resolve_adapter_class` L24 -> `AdapterResolver._initialize_default_mappings` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L55 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L56 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L57 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L58 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L59 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L60 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L61 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L62 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L63 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L64 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L65 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L66 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]
1. `AdapterResolver._initialize_default_mappings` L67 -> `AdapterResolver.register_adapter_class` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Maps device categories and types to concrete adapter implementation classes.*.
- [INFERRED] The file is a Runtime module wired through 19 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 19 verified out-edge(s) and 20 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/adapters/base_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/base_adapter.py:1-141` (verified length 141 lines, 5685 bytes).
- Classes: `BaseAdapter` L11-141 (bases: object, 11 methods).
- Owned state: instance attributes `BaseAdapter._adapter` L20, `BaseAdapter._lock` L21, `BaseAdapter._created_at` L22
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/adapters/base_adapter.py` x4 (e.g. `BaseAdapter._update_adapter_state`).

Outgoing callees/channels: `CALL BaseAdapter._update_adapter_state` x2; `CALL AdapterHealthSnapshot` x1; `CALL BaseAdapter.supports` x1; `CALL BaseAdapter._execute_internal` x1.

Evidence lines: `Runtime/core/adapters/base_adapter.py:33 -> Runtime/core/adapters/base_adapter.py:BaseAdapter._update_adapter_state`, `Runtime/core/adapters/base_adapter.py:40 -> Runtime/core/adapters/base_adapter.py:BaseAdapter._update_adapter_state`, `Runtime/core/adapters/base_adapter.py:48 -> Runtime/core/adapters/adapter.py:AdapterHealthSnapshot`, `Runtime/core/adapters/base_adapter.py:82 -> Runtime/core/adapters/base_adapter.py:BaseAdapter.supports`, `Runtime/core/adapters/base_adapter.py:90 -> Runtime/core/adapters/base_adapter.py:BaseAdapter._execute_internal`.

```mermaid
flowchart LR
  nBaseAdapter["BaseAdapter (L11-141)"]
  nBaseAdapter_initialize -->|"_update_adapter_state"| t_nBaseAdapterBaseAdapter__update_adapter_state["BaseAdapter._update_adapter_state @Runtime/core/adapters/base_adapter.py"]
  nBaseAdapter_shutdown -->|"_update_adapter_state"| t_nBaseAdapterBaseAdapter__update_adapter_state["BaseAdapter._update_adapter_state @Runtime/core/adapters/base_adapter.py"]
  nBaseAdapter_health -->|"AdapterHealthSnapshot"| t_nAdapterHealthSnapshotAdapterHealthSnapshot["AdapterHealthSnapshot @Runtime/core/adapters/adapter.py"]
  nBaseAdapter_execute -->|"supports"| t_nBaseAdapterBaseAdapter_supports["BaseAdapter.supports @Runtime/core/adapters/base_adapter.py"]
  nBaseAdapter_execute -.->|"_execute_internal"| t_nBaseAdapterBaseAdapter__execute_internal["BaseAdapter._execute_internal @Runtime/core/adapters/base_adapter.py"]
  i_nBaseAdapter_initializeRuntime_core_adapters_base_adapter_py_["BaseAdapter.initialize"] --> nRuntime_core_adapters_base_adapter_py
  i_nBaseAdapter_shutdownRuntime_core_adapters_base_adapter_py_40["BaseAdapter.shutdown"] --> nRuntime_core_adapters_base_adapter_py
  i_nBaseAdapter_executeRuntime_core_adapters_base_adapter_py_82_["BaseAdapter.execute"] --> nRuntime_core_adapters_base_adapter_py
  i_nBaseAdapter_executeRuntime_core_adapters_base_adapter_py_90_["BaseAdapter.execute"] --> nRuntime_core_adapters_base_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BaseAdapter.initialize` L33 -> `BaseAdapter._update_adapter_state` [CALL/LIVE_WIRED]
1. `BaseAdapter.shutdown` L40 -> `BaseAdapter._update_adapter_state` [CALL/LIVE_WIRED]
1. `BaseAdapter.health` L48 -> `AdapterHealthSnapshot` [CALL/LIVE_WIRED]
1. `BaseAdapter.execute` L82 -> `BaseAdapter.supports` [CALL/LIVE_WIRED]
1. `BaseAdapter.execute` L90 -> `BaseAdapter._execute_internal` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 107)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract Base Class for all Runtime Adapters.  Warning: Adapter API is designed to remain compatible with both synchronous and asynchronous execution pipelines. All adapters MUST support synchronous e*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 5 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **DEFAULT_ZERO x1** at Runtime/core/adapters/base_adapter.py:50 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **BROAD_EXCEPT x1** at Runtime/core/adapters/base_adapter.py:107 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/base_adapter.py:130 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x1 @ 50); BROAD_EXCEPT(x1 @ 107); NOT_IMPLEMENTED(x1 @ 130).
- Dead callables in this file: `BaseAdapter.adapter_info` L25, `BaseAdapter.initialize` L29, `BaseAdapter.refresh` L58, `BaseAdapter.execute` L77.
- 1 conditional wire(s) fire only under feature/config guards: BaseAdapter._execute_internal.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/adapters/battery_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/battery_adapter.py:1-26` (verified length 26 lines, 901 bytes).
- Classes: `BatteryAdapter` L4-26 (bases: BaseAdapter, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBatteryAdapter["BatteryAdapter (L4-26)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Battery Power Management Device Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/battery_adapter.py:26 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 26).
- Dead callables in this file: `BatteryAdapter.percentage` L7, `BatteryAdapter.charging` L11, `BatteryAdapter._execute_internal` L19.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/bluetooth_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/bluetooth_adapter.py:1-14` (verified length 14 lines, 585 bytes).
- Classes: `BluetoothAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBluetoothAdapter["BluetoothAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Bluetooth Wireless Radio Host Controller Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/bluetooth_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `BluetoothAdapter.paired_devices` L7, `BluetoothAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/camera_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/camera_adapter.py:1-37` (verified length 37 lines, 1381 bytes).
- Classes: `CameraAdapter` L5-37 (bases: BaseAdapter, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/api.py` x1 (e.g. `CameraAdapter.capture`); `Connector/adapters/camera.py` x1 (e.g. `CameraAdapter.capture`); `observatory/backend/server.py` x1 (e.g. `CameraAdapter.capture`).

Outgoing callees/channels: `CALL AdapterResult` x1.

Evidence lines: `Runtime/core/adapters/camera_adapter.py:26 -> Runtime/core/adapters/adapter.py:AdapterResult`.

```mermaid
flowchart LR
  nCameraAdapter["CameraAdapter (L5-37)"]
  nCameraAdapter__execute_internal -->|"AdapterResult"| t_nAdapterResultAdapterResult["AdapterResult @Runtime/core/adapters/adapter.py"]
  i_nmount_organsRuntime_api_py_94____Runtime_core_adapters_camer["mount_organs"] --> nRuntime_core_adapters_camera_adapter_py
  i_nCameraAdapter_readConnector_adapters_camera_py_143____Runtim["CameraAdapter.read"] --> nRuntime_core_adapters_camera_adapter_py
  i_nVisualObservatoryServer__camera_thread_workerobservatory_bac["VisualObservatoryServer._camera_thread_worker"] --> nRuntime_core_adapters_camera_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CameraAdapter._execute_internal` L26 -> `AdapterResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Camera Device Adapter providing capture and frame rate interfaces.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/camera_adapter.py:37 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 37).
- Dead callables in this file: `CameraAdapter.resolution` L12, `CameraAdapter.fps` L16, `CameraAdapter.supported_formats` L20, `CameraAdapter._execute_internal` L24.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/adapters/display_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/display_adapter.py:1-14` (verified length 14 lines, 556 bytes).
- Classes: `DisplayAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nDisplayAdapter["DisplayAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Display Screen Device Adapter providing rendering frame controls.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/display_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `DisplayAdapter.render` L7, `DisplayAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/ethernet_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/ethernet_adapter.py:1-14` (verified length 14 lines, 534 bytes).
- Classes: `EthernetAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nEthernetAdapter["EthernetAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Ethernet Wired Interface Network Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/ethernet_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `EthernetAdapter.link_status` L7, `EthernetAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/gpio_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/gpio_adapter.py:1-20` (verified length 20 lines, 785 bytes).
- Classes: `GPIOAdapter` L4-20 (bases: BaseAdapter, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nGPIOAdapter["GPIOAdapter (L4-20)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *General Purpose Input/Output Pin Interface Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/gpio_adapter.py:20 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 20).
- Dead callables in this file: `GPIOAdapter.read_pin` L7, `GPIOAdapter.write_pin` L11, `GPIOAdapter._execute_internal` L15.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/gps_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/gps_adapter.py:1-14` (verified length 14 lines, 584 bytes).
- Classes: `GPSAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nGPSAdapter["GPSAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Global Positioning System Geo location Receiver Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/gps_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `GPSAdapter.location` L7, `GPSAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/gpu_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/gpu_adapter.py:1-26` (verified length 26 lines, 931 bytes).
- Classes: `GPUAdapter` L4-26 (bases: BaseAdapter, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nGPUAdapter["GPUAdapter (L4-26)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Graphics Processing Unit Device Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/gpu_adapter.py:26 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 26).
- Dead callables in this file: `GPUAdapter.memory` L7, `GPUAdapter.compute` L11, `GPUAdapter.temperature` L15, `GPUAdapter._execute_internal` L19.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/keyboard_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/keyboard_adapter.py:1-14` (verified length 14 lines, 520 bytes).
- Classes: `KeyboardAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nKeyboardAdapter["KeyboardAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Keyboard Device Input Adapter providing keyboard event hooks.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/keyboard_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `KeyboardAdapter.read_key` L7, `KeyboardAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/microphone_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/microphone_adapter.py:1-31` (verified length 31 lines, 1206 bytes).
- Classes: `MicrophoneAdapter` L5-31 (bases: BaseAdapter, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL AdapterResult` x1.

Evidence lines: `Runtime/core/adapters/microphone_adapter.py:22 -> Runtime/core/adapters/adapter.py:AdapterResult`.

```mermaid
flowchart LR
  nMicrophoneAdapter["MicrophoneAdapter (L5-31)"]
  nMicrophoneAdapter__execute_internal -->|"AdapterResult"| t_nAdapterResultAdapterResult["AdapterResult @Runtime/core/adapters/adapter.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MicrophoneAdapter._execute_internal` L22 -> `AdapterResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Microphone Device Adapter providing audio sampling interfaces.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/microphone_adapter.py:31 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 31).
- Dead callables in this file: `MicrophoneAdapter.record` L8, `MicrophoneAdapter.sample_rate` L12, `MicrophoneAdapter.channels` L16, `MicrophoneAdapter._execute_internal` L20.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/adapters/mouse_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/mouse_adapter.py:1-14` (verified length 14 lines, 534 bytes).
- Classes: `MouseAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nMouseAdapter["MouseAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Mouse Pointer Device Input Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/mouse_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `MouseAdapter.read_pointer` L7, `MouseAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/network_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/network_adapter.py:1-14` (verified length 14 lines, 626 bytes).
- Classes: `NetworkAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nNetworkAdapter["NetworkAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Host Ethernet/Wireless Connection Traffic Metrics Interface Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/network_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `NetworkAdapter.network_stats` L7, `NetworkAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/serial_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/serial_adapter.py:1-29` (verified length 29 lines, 1108 bytes).
- Classes: `SerialAdapter` L5-29 (bases: BaseAdapter, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL AdapterResult` x2.

Evidence lines: `Runtime/core/adapters/serial_adapter.py:18 -> Runtime/core/adapters/adapter.py:AdapterResult`, `Runtime/core/adapters/serial_adapter.py:24 -> Runtime/core/adapters/adapter.py:AdapterResult`.

```mermaid
flowchart LR
  nSerialAdapter["SerialAdapter (L5-29)"]
  nSerialAdapter__execute_internal -->|"AdapterResult"| t_nAdapterResultAdapterResult["AdapterResult @Runtime/core/adapters/adapter.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SerialAdapter._execute_internal` L18 -> `AdapterResult` [CALL/LIVE_WIRED]
1. `SerialAdapter._execute_internal` L24 -> `AdapterResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Serial COM Port Device Adapter.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/serial_adapter.py:29 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 29).
- Dead callables in this file: `SerialAdapter.read_serial` L8, `SerialAdapter.write_serial` L12, `SerialAdapter._execute_internal` L16.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/adapters/speaker_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/speaker_adapter.py:1-14` (verified length 14 lines, 519 bytes).
- Classes: `SpeakerAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nSpeakerAdapter["SpeakerAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Speaker Device Adapter providing audio playback interfaces.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/speaker_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `SpeakerAdapter.play` L7, `SpeakerAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/storage_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/storage_adapter.py:1-14` (verified length 14 lines, 555 bytes).
- Classes: `StorageAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nStorageAdapter["StorageAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Storage Media Drive Device Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/storage_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `StorageAdapter.disk_usage` L7, `StorageAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/touchscreen_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/touchscreen_adapter.py:1-14` (verified length 14 lines, 568 bytes).
- Classes: `TouchscreenAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nTouchscreenAdapter["TouchscreenAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Touch Panel Screen Device Input Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/touchscreen_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `TouchscreenAdapter.read_touch` L7, `TouchscreenAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/usb_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/usb_adapter.py:1-14` (verified length 14 lines, 537 bytes).
- Classes: `USBAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nUSBAdapter["USBAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *USB Host controller Bus Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/usb_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `USBAdapter.usb_list` L7, `USBAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/adapters/wifi_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/adapters/wifi_adapter.py:1-14` (verified length 14 lines, 519 bytes).
- Classes: `WiFiAdapter` L4-14 (bases: BaseAdapter, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nWiFiAdapter["WiFiAdapter (L4-14)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *WiFi Wireless Interface Network Adapter.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **NOT_IMPLEMENTED x1** at Runtime/core/adapters/wifi_adapter.py:14 — declares an unimplemented contract path (03 §4.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: NOT_IMPLEMENTED(x1 @ 14).
- Dead callables in this file: `WiFiAdapter.signal_strength` L7, `WiFiAdapter._execute_internal` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/core/bootstrap.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/bootstrap.py:1-677` (verified length 677 lines, 35551 bytes).
- Module functions: `bootstrap_runtime()` L30.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 71.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_device_discovery.py` x5 (e.g. `bootstrap_runtime`); `Runtime/runtime_verification/test_foundation.py` x2 (e.g. `bootstrap_runtime`); `Runtime/api.py` x1 (e.g. `bootstrap_runtime`); `Runtime/runtime_verification/test_device_manager.py` x1 (e.g. `bootstrap_runtime`); `Runtime/runtime_verification/test_identity.py` x1 (e.g. `bootstrap_runtime`); `Runtime/runtime_verification/test_reality_preservation.py` x1 (e.g. `bootstrap_runtime`); `Runtime/tools/runtime_forensic_engine.py` x1 (e.g. `bootstrap_runtime`).

Outgoing callees/channels: `CALL Driver` x4; `CALL IntegrityError` x3; `CALL RawDevice` x3; `CALL HardwareDiscoveryManager.get_scanner` x2; `CALL DeviceBuilder.build` x2; `CALL DeviceManager.__init__` x2; `CALL DeviceManager` x2; `CALL AdapterManager.__init__` x2; `CALL AdapterManager` x2; `CALL ProtocolHandler.validate_payload` x2; `CALL ConfigurationError` x2; `CALL ProtocolHandler.generate_key_pair` x2.

Evidence lines: `Runtime/core/bootstrap.py:36 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/core/bootstrap.py:81 -> Runtime/core/identity.py:IdentityManager.resolve`, `Runtime/core/bootstrap.py:101 -> Runtime/core/exceptions.py:IntegrityError`, `Runtime/core/bootstrap.py:111 -> Runtime/core/exceptions.py:IntegrityError`, `Runtime/core/bootstrap.py:113 -> Runtime/tools/build_checksum_manifest.py:calculate_sha512`, `Runtime/core/bootstrap.py:116 -> Runtime/core/exceptions.py:IntegrityError`, `Runtime/core/bootstrap.py:127 -> Runtime/core/config.py:load_configuration`, `Runtime/core/bootstrap.py:134 -> Runtime/core/environment_scanner.py:EnvironmentScanner.scan`.

```mermaid
flowchart LR
  nbootstrap_runtime(["bootstrap_runtime() L30"])
  nbootstrap_runtime -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nbootstrap_runtime -.->|"resolve"| t_nIdentityManagerIdentityManager_resolve["IdentityManager.resolve @Runtime/core/identity.py"]
  nbootstrap_runtime -.->|"IntegrityError"| t_nIntegrityErrorIntegrityError["IntegrityError @Runtime/core/exceptions.py"]
  nbootstrap_runtime -.->|"calculate_sha512"| t_ncalculate_sha512calculate_sha512["calculate_sha512 @Runtime/tools/build_checksum_manifest.py"]
  nbootstrap_runtime -.->|"load_configuration"| t_nload_configurationload_configuration["load_configuration @Runtime/core/config.py"]
  nbootstrap_runtime -.->|"scan"| t_nEnvironmentScannerEnvironmentScanner_scan["EnvironmentScanner.scan @Runtime/core/environment_scanner.py"]
  nbootstrap_runtime -.->|"take_snapshot"| t_nResourceMonitorResourceMonitor_take_snapshot["ResourceMonitor.take_snapshot @Runtime/core/resource_monitor.py"]
  nbootstrap_runtime -.->|"resolve"| t_nDeviceResolverDeviceResolver_resolve["DeviceResolver.resolve @Runtime/core/device_discovery.py"]
  nbootstrap_runtime -.->|"discover"| t_nHardwareDiscoveryManagerHardwareDiscoveryManager_discover["HardwareDiscoveryManager.discover @Runtime/core/hardware_discovery/__init__.py"]
  nbootstrap_runtime -.->|"get_scanner"| t_nHardwareDiscoveryManagerHardwareDiscoveryManager_get_scanner["HardwareDiscoveryManager.get_scanner @Runtime/core/hardware_discovery/__init__.py"]
  nbootstrap_runtime -.->|"build"| t_nCapabilityBuilderCapabilityBuilder_build["CapabilityBuilder.build @Runtime/core/registry/capability_registry.py"]
  nbootstrap_runtime -.->|"resolve"| t_nProfileResolverProfileResolver_resolve["ProfileResolver.resolve @Runtime/core/profile_resolver.py"]
  nbootstrap_runtime -.->|"__init__"| t_nBodyManagerBodyManager___init__["BodyManager.__init__ @Connector/body_manager.py"]
  nbootstrap_runtime -.->|"BodyManager"| t_nBodyManagerBodyManager["BodyManager @Runtime/managers/body_manager.py"]
  nbootstrap_runtime -.->|"instantiate_body"| t_nBodyManagerBodyManager_instantiate_body["BodyManager.instantiate_body @Runtime/managers/body_manager.py"]
  nbootstrap_runtime -.->|"check_camera_permission"| t_nWindowsAPIWindowsAPI_check_camera_permission["WindowsAPI.check_camera_permission @Runtime/platform/windows_api.py"]
  nbootstrap_runtime -.->|"check_mic_permission"| t_nWindowsAPIWindowsAPI_check_mic_permission["WindowsAPI.check_mic_permission @Runtime/platform/windows_api.py"]
  nbootstrap_runtime -.->|"check_camera_permission"| t_nLinuxAPILinuxAPI_check_camera_permission["LinuxAPI.check_camera_permission @Runtime/platform/linux_api.py"]
  nbootstrap_runtime -.->|"check_mic_permission"| t_nLinuxAPILinuxAPI_check_mic_permission["LinuxAPI.check_mic_permission @Runtime/platform/linux_api.py"]
  nbootstrap_runtime -.->|"check_camera_permission"| t_nMacOSAPIMacOSAPI_check_camera_permission["MacOSAPI.check_camera_permission @Runtime/platform/macos_api.py"]
  nbootstrap_runtime -.->|"check_mic_permission"| t_nMacOSAPIMacOSAPI_check_mic_permission["MacOSAPI.check_mic_permission @Runtime/platform/macos_api.py"]
  nbootstrap_runtime -.->|"check_camera_permission"| t_nIOSAPIIOSAPI_check_camera_permission["IOSAPI.check_camera_permission @Runtime/platform/ios_api.py"]
  nbootstrap_runtime -.->|"check_mic_permission"| t_nIOSAPIIOSAPI_check_mic_permission["IOSAPI.check_mic_permission @Runtime/platform/ios_api.py"]
  nbootstrap_runtime -.->|"check_camera_permission"| t_nDockerAPIDockerAPI_check_camera_permission["DockerAPI.check_camera_permission @Runtime/platform/docker_api.py"]
  nbootstrap_runtime -.->|"check_mic_permission"| t_nDockerAPIDockerAPI_check_mic_permission["DockerAPI.check_mic_permission @Runtime/platform/docker_api.py"]
  nbootstrap_runtime -.->|"check_camera_permission"| t_nRosAPIRosAPI_check_camera_permission["RosAPI.check_camera_permission @Runtime/platform/ros_api.py"]
  nbootstrap_runtime -.->|"check_mic_permission"| t_nRosAPIRosAPI_check_mic_permission["RosAPI.check_mic_permission @Runtime/platform/ros_api.py"]
  nbootstrap_runtime -.->|"Driver"| t_nDriverDriver["Driver @Runtime/core/driver.py"]
  nbootstrap_runtime -.->|"inspect_compatibility"| t_nDriverInspectorDriverInspector_inspect_compatibility["DriverInspector.inspect_compatibility @Runtime/core/driver_inspector.py"]
  nbootstrap_runtime -.->|"RawDevice"| t_nRawDeviceRawDevice["RawDevice @Runtime/core/device.py"]
  nbootstrap_runtime -.->|"build"| t_nDeviceBuilderDeviceBuilder_build["DeviceBuilder.build @Runtime/core/device_builder.py"]
  nbootstrap_runtime -.->|"resolve_driver"| t_nDriverResolverDriverResolver_resolve_driver["DriverResolver.resolve_driver @Runtime/core/driver_resolver.py"]
  nbootstrap_runtime -.->|"create_adapter"| t_nAdapterFactoryAdapterFactory_create_adapter["AdapterFactory.create_adapter @Runtime/core/adapters/adapter_factory.py"]
  nbootstrap_runtime -.->|"__init__"| t_nDeviceManagerDeviceManager___init__["DeviceManager.__init__ @Runtime/core/device_manager.py"]
  nbootstrap_runtime -.->|"DeviceManager"| t_nDeviceManagerDeviceManager["DeviceManager @Runtime/core/device_manager.py"]
  nbootstrap_runtime -.->|"__init__"| t_nDriverManagerDriverManager___init__["DriverManager.__init__ @Runtime/core/driver_manager.py"]
  nbootstrap_runtime -.->|"DriverManager"| t_nDriverManagerDriverManager["DriverManager @Runtime/core/driver_manager.py"]
  nbootstrap_runtime -.->|"__init__"| t_nAdapterManagerAdapterManager___init__["AdapterManager.__init__ @Runtime/core/adapters/adapter_manager.py"]
  nbootstrap_runtime -.->|"AdapterManager"| t_nAdapterManagerAdapterManager["AdapterManager @Runtime/core/adapters/adapter_manager.py"]
  nbootstrap_runtime -.->|"register_device"| t_nDeviceManagerDeviceManager_register_device["DeviceManager.register_device @Runtime/core/device_manager.py"]
  nbootstrap_runtime -.->|"load_driver"| t_nDriverManagerDriverManager_load_driver["DriverManager.load_driver @Runtime/core/driver_manager.py"]
  nbootstrap_runtime -.->|"register_adapter"| t_nAdapterManagerAdapterManager_register_adapter["AdapterManager.register_adapter @Runtime/core/adapters/adapter_manager.py"]
  nbootstrap_runtime -.->|"__init__"| t_nOrganManagerOrganManager___init__["OrganManager.__init__ @Runtime/managers/organ_manager.py"]
  nbootstrap_runtime -.->|"OrganManager"| t_nOrganManagerOrganManager["OrganManager @Runtime/managers/organ_manager.py"]
  nbootstrap_runtime -.->|"register_organs"| t_nOrganManagerOrganManager_register_organs["OrganManager.register_organs @Runtime/managers/organ_manager.py"]
  nbootstrap_runtime -.->|"list_devices"| t_nDeviceManagerDeviceManager_list_devices["DeviceManager.list_devices @Runtime/core/device_manager.py"]
  nbootstrap_runtime -.->|"update_device_status"| t_nDeviceManagerDeviceManager_update_device_status["DeviceManager.update_device_status @Runtime/core/device_manager.py"]
  nbootstrap_runtime -.->|"initialize_adapters"| t_nAdapterManagerAdapterManager_initialize_adapters["AdapterManager.initialize_adapters @Runtime/core/adapters/adapter_manager.py"]
  nbootstrap_runtime -.->|"list_adapters"| t_nAdapterManagerAdapterManager_list_adapters["AdapterManager.list_adapters @Runtime/core/adapters/adapter_manager.py"]
  nbootstrap_runtime -.->|"validate_payload"| t_nProtocolHandlerProtocolHandler_validate_payload["ProtocolHandler.validate_payload @Runtime/protocol/protocol_handler.py"]
  nbootstrap_runtime -.->|"ConfigurationError"| t_nConfigurationErrorConfigurationError["ConfigurationError @Runtime/core/exceptions.py"]
  nbootstrap_runtime -.->|"generate_key_pair"| t_nProtocolHandlerProtocolHandler_generate_key_pair["ProtocolHandler.generate_key_pair @Runtime/protocol/protocol_handler.py"]
  nbootstrap_runtime -.->|"agree_session_key"| t_nProtocolHandlerProtocolHandler_agree_session_key["ProtocolHandler.agree_session_key @Runtime/protocol/protocol_handler.py"]
  nbootstrap_runtime -.->|"BootFailure"| t_nBootFailureBootFailure["BootFailure @Runtime/core/exceptions.py"]
  nbootstrap_runtime -->|"BootStageResult"| t_nBootStageResultBootStageResult["BootStageResult @Runtime/core/models.py"]
  i_nbootRuntime_api_py_27____Runtime_core_bootstrap_py_bootstrap["boot"] --> nRuntime_core_bootstrap_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_core_bootstrap_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_core_bootstrap_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_core_bootstrap_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_core_bootstrap_py
  i_nDeviceDiscoveryVerificationTest_runRuntime_runtime_verificat["DeviceDiscoveryVerificationTest.run"] --> nRuntime_core_bootstrap_py
  i_nCapabilityConsistencyTest_runRuntime_runtime_verification_te["CapabilityConsistencyTest.run"] --> nRuntime_core_bootstrap_py
  i_nIntegrityAndEnvTest_runRuntime_runtime_verification_test_fou["IntegrityAndEnvTest.run"] --> nRuntime_core_bootstrap_py
  i_nIntegrityAndEnvTest_runRuntime_runtime_verification_test_fou["IntegrityAndEnvTest.run"] --> nRuntime_core_bootstrap_py
  i_nVirtualizationEnvironmentTest_runRuntime_runtime_verificatio["VirtualizationEnvironmentTest.run"] --> nRuntime_core_bootstrap_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_core_bootstrap_py
  i_nRuntimeForensicEngine__verify_p2_boot_and_hardwareRuntime_to["RuntimeForensicEngine._verify_p2_boot_and_hardware"] --> nRuntime_core_bootstrap_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `bootstrap_runtime` L36 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `bootstrap_runtime` L81 -> `IdentityManager.resolve` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L101 -> `IntegrityError` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L111 -> `IntegrityError` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L113 -> `calculate_sha512` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L116 -> `IntegrityError` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L127 -> `load_configuration` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L134 -> `EnvironmentScanner.scan` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L139 -> `ResourceMonitor.take_snapshot` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L157 -> `DeviceResolver.resolve` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L184 -> `HardwareDiscoveryManager.discover` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L187 -> `HardwareDiscoveryManager.get_scanner` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L205 -> `HardwareDiscoveryManager.get_scanner` [CALL/CONDITIONAL]
1. `bootstrap_runtime` L222 -> `CapabilityBuilder.build` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (lines 287, 642)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 42 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 71 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/core/bootstrap.py:642, 287 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: HARDCODED_PORT(x2 @ 581,584); BROAD_EXCEPT(x2 @ 642,287).
- 69 conditional wire(s) fire only under feature/config guards: IdentityManager.resolve, IntegrityError, IntegrityError, calculate_sha512, IntegrityError.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/capability_registry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/capability_registry.py:1-7` (verified length 7 lines, 240 bytes).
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
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/config.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/config.py:1-107` (verified length 107 lines, 4050 bytes).
- Module functions: `load_configuration()` L17.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_foundation.py` x2 (e.g. `load_configuration`); `Runtime/core/bootstrap.py` x1 (e.g. `load_configuration`); `Runtime/runtime_verification/test_identity.py` x1 (e.g. `load_configuration`).

Outgoing callees/channels: `CALL ConfigurationError` x2; `CALL IdentityManager.salvage_installation_id` x1.

Evidence lines: `Runtime/core/config.py:49 -> Runtime/core/exceptions.py:ConfigurationError`, `Runtime/core/config.py:63 -> Runtime/core/identity.py:IdentityManager.salvage_installation_id`, `Runtime/core/config.py:103 -> Runtime/core/exceptions.py:ConfigurationError`.

```mermaid
flowchart LR
  nload_configuration(["load_configuration() L17"])
  nload_configuration -.->|"ConfigurationError"| t_nConfigurationErrorConfigurationError["ConfigurationError @Runtime/core/exceptions.py"]
  nload_configuration -.->|"salvage_installation_id"| t_nIdentityManagerIdentityManager_salvage_installation_id["IdentityManager.salvage_installation_id @Runtime/core/identity.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_127____Runtime_co["bootstrap_runtime"] --> nRuntime_core_config_py
  i_nConfigRecoveryTest_runRuntime_runtime_verification_test_foun["ConfigRecoveryTest.run"] --> nRuntime_core_config_py
  i_nConfigRecoveryTest_runRuntime_runtime_verification_test_foun["ConfigRecoveryTest.run"] --> nRuntime_core_config_py
  i_nIdentitySalvageTest_runRuntime_runtime_verification_test_ide["IdentitySalvageTest.run"] --> nRuntime_core_config_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `load_configuration` L49 -> `ConfigurationError` [CALL/CONDITIONAL]
1. `load_configuration` L63 -> `IdentityManager.salvage_installation_id` [CALL/CONDITIONAL]
1. `load_configuration` L103 -> `ConfigurationError` [CALL/CONDITIONAL]

Error path: 9 handler(s) degrade silently (lines 45, 48, 58, 64, 73, 96, 102)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] Its 9 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at Runtime/core/config.py:58, 48, 64, 73, 102 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x4** at Runtime/core/config.py:64, 73, 45, 96 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x5 @ 58,48,64,73,102); SILENT_EXCEPT_PASS(x4 @ 64,73,45,96).
- 3 conditional wire(s) fire only under feature/config guards: ConfigurationError, IdentityManager.salvage_installation_id, ConfigurationError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/context.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/context.py:1-329` (verified length 329 lines, 11161 bytes).
- Classes: `RuntimeIdentityHolder` L12-14 (bases: object, 0 methods); `RuntimeEnvironment` L18-32 (bases: object, 0 methods); `RuntimeMetrics` L35-58 (bases: object, 3 methods); `RuntimeContext` L61-327 (bases: object, 37 methods).
- Owned state: instance attributes `RuntimeMetrics.total_boot_time_ms` L38, `RuntimeMetrics.slowest_stage` L39, `RuntimeMetrics.average_stage_time_ms` L40, `RuntimeMetrics.stage_results` L41, `RuntimeMetrics.health_history` L42, `RuntimeMetrics._lock` L43, `RuntimeMetrics.boot_count` L46, `RuntimeMetrics.hotplug_count` L47, `RuntimeMetrics.driver_reload_count` L48, `RuntimeMetrics.device_failures_count` L49, `RuntimeMetrics.event_count` L50, `RuntimeContext._lock` L77 (+31 more)
- Concurrency evidence: none detected
- In-edges: 60, out-edges: 17.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/runtime_forensic_engine.py` x8 (e.g. `RuntimeContext.get_instance`); `Runtime/network/ws_server.py` x6 (e.g. `RuntimeContext.get_instance`); `Runtime/core/device_manager.py` x5 (e.g. `RuntimeContext.get_instance`); `Runtime/runtime_verification/test_device_manager.py` x5 (e.g. `RuntimeContext.get_instance`); `Runtime/core/service.py` x4 (e.g. `RuntimeContext.get_instance`); `Runtime/api.py` x2 (e.g. `RuntimeContext.get_instance`); `Runtime/core/adapters/adapter_manager.py` x2 (e.g. `RuntimeContext.get_instance`); `Runtime/core/context.py` x2 (e.g. `RuntimeMetrics.__init__`); `Runtime/core/device_watcher.py` x2 (e.g. `RuntimeContext.get_instance`); `Runtime/core/driver_manager.py` x2 (e.g. `RuntimeContext.get_instance`).

Outgoing callees/channels: `CALL DeviceRegistry` x2; `CALL DriverRegistry` x2; `CALL ProfileRegistry` x2; `CALL AdapterRegistry.__init__` x2; `CALL AdapterRegistry` x2; `CALL RuntimeMetrics.__init__` x2; `CALL CapabilityRegistry.__init__` x1; `CALL CapabilityRegistry` x1; `CALL DeviceRegistry.get_devices_proxy` x1; `CALL AdapterRegistry.get_adapters_proxy` x1; `CALL validate_transition` x1.

Evidence lines: `Runtime/core/context.py:93 -> Runtime/core/registry/device_registry.py:DeviceRegistry`, `Runtime/core/context.py:94 -> Runtime/core/registry/driver_registry.py:DriverRegistry`, `Runtime/core/context.py:95 -> Runtime/core/registry/profile_registry.py:ProfileRegistry`, `Runtime/core/context.py:96 -> Runtime/core/adapters/adapter_registry.py:AdapterRegistry.__init__`, `Runtime/core/context.py:96 -> Runtime/core/adapters/adapter_registry.py:AdapterRegistry`, `Runtime/core/context.py:97 -> Runtime/core/registry/capability_registry.py:CapabilityRegistry.__init__`, `Runtime/core/context.py:97 -> Runtime/core/registry/capability_registry.py:CapabilityRegistry`, `Runtime/core/context.py:106 -> Runtime/core/context.py:RuntimeMetrics.__init__`.

```mermaid
flowchart LR
  nRuntimeIdentityHolder["RuntimeIdentityHolder (L12-14)"]
  nRuntimeEnvironment["RuntimeEnvironment (L18-32)"]
  nRuntimeMetrics["RuntimeMetrics (L35-58)"]
  nRuntimeContext["RuntimeContext (L61-327)"]
  nRuntimeContext___init__ -->|"DeviceRegistry"| t_nDeviceRegistryDeviceRegistry["DeviceRegistry @Runtime/core/registry/device_registry.py"]
  nRuntimeContext___init__ -->|"DriverRegistry"| t_nDriverRegistryDriverRegistry["DriverRegistry @Runtime/core/registry/driver_registry.py"]
  nRuntimeContext___init__ -->|"ProfileRegistry"| t_nProfileRegistryProfileRegistry["ProfileRegistry @Runtime/core/registry/profile_registry.py"]
  nRuntimeContext___init__ -->|"__init__"| t_nAdapterRegistryAdapterRegistry___init__["AdapterRegistry.__init__ @Runtime/core/adapters/adapter_registry.py"]
  nRuntimeContext___init__ -->|"AdapterRegistry"| t_nAdapterRegistryAdapterRegistry["AdapterRegistry @Runtime/core/adapters/adapter_registry.py"]
  nRuntimeContext___init__ -->|"__init__"| t_nCapabilityRegistryCapabilityRegistry___init__["CapabilityRegistry.__init__ @Runtime/core/registry/capability_registry.py"]
  nRuntimeContext___init__ -->|"CapabilityRegistry"| t_nCapabilityRegistryCapabilityRegistry["CapabilityRegistry @Runtime/core/registry/capability_registry.py"]
  nRuntimeContext___init__ -->|"__init__"| t_nRuntimeMetricsRuntimeMetrics___init__["RuntimeMetrics.__init__ @Runtime/core/context.py"]
  nRuntimeContext_active_devices -->|"get_devices_proxy"| t_nDeviceRegistryDeviceRegistry_get_devices_proxy["DeviceRegistry.get_devices_proxy @Runtime/core/registry/device_registry.py"]
  nRuntimeContext_active_adapters -->|"get_adapters_proxy"| t_nAdapterRegistryAdapterRegistry_get_adapters_proxy["AdapterRegistry.get_adapters_proxy @Runtime/core/adapters/adapter_registry.py"]
  nRuntimeContext_set_state -->|"validate_transition"| t_nvalidate_transitionvalidate_transition["validate_transition @Runtime/core/state_machine.py"]
  nRuntimeContext_reset_context -->|"__init__"| t_nRuntimeMetricsRuntimeMetrics___init__["RuntimeMetrics.__init__ @Runtime/core/context.py"]
  nRuntimeContext_reset_context -->|"DeviceRegistry"| t_nDeviceRegistryDeviceRegistry["DeviceRegistry @Runtime/core/registry/device_registry.py"]
  nRuntimeContext_reset_context -->|"DriverRegistry"| t_nDriverRegistryDriverRegistry["DriverRegistry @Runtime/core/registry/driver_registry.py"]
  nRuntimeContext_reset_context -->|"ProfileRegistry"| t_nProfileRegistryProfileRegistry["ProfileRegistry @Runtime/core/registry/profile_registry.py"]
  nRuntimeContext_reset_context -->|"__init__"| t_nAdapterRegistryAdapterRegistry___init__["AdapterRegistry.__init__ @Runtime/core/adapters/adapter_registry.py"]
  nRuntimeContext_reset_context -->|"AdapterRegistry"| t_nAdapterRegistryAdapterRegistry["AdapterRegistry @Runtime/core/adapters/adapter_registry.py"]
  i_nis_readyRuntime_api_py_47____Runtime_core_context_py_Runtime["is_ready"] --> nRuntime_core_context_py
  i_nget_healthRuntime_api_py_209____Runtime_core_context_py_Runt["get_health"] --> nRuntime_core_context_py
  i_nRecoverySequence___init__Runtime_lifecycle_recovery_sequence["RecoverySequence.__init__"] --> nRuntime_core_context_py
  i_nShutdownSequence_execute_shutdownRuntime_lifecycle_shutdown_["ShutdownSequence.execute_shutdown"] --> nRuntime_core_context_py
  i_nAdapterManager___init__Runtime_core_adapters_adapter_manager["AdapterManager.__init__"] --> nRuntime_core_context_py
  i_nAdapterManager__dispatch_lifecycle_eventRuntime_core_adapter["AdapterManager._dispatch_lifecycle_event"] --> nRuntime_core_context_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_36____Runtime_cor["bootstrap_runtime"] --> nRuntime_core_context_py
  i_nRuntimeContext___init__Runtime_core_context_py_106____Runtim["RuntimeContext.__init__"] --> nRuntime_core_context_py
  i_nRuntimeContext_reset_contextRuntime_core_context_py_306____R["RuntimeContext.reset_context"] --> nRuntime_core_context_py
  i_nDeviceManager___init__Runtime_core_device_manager_py_20____R["DeviceManager.__init__"] --> nRuntime_core_context_py
  i_nDeviceManager_update_device_statusRuntime_core_device_manage["DeviceManager.update_device_status"] --> nRuntime_core_context_py
  i_nDeviceManager_bootstrap_all_available_devicesRuntime_core_de["DeviceManager.bootstrap_all_available_devices"] --> nRuntime_core_context_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RuntimeContext.__init__` L93 -> `DeviceRegistry` [CALL/LIVE_WIRED]
1. `RuntimeContext.__init__` L94 -> `DriverRegistry` [CALL/LIVE_WIRED]
1. `RuntimeContext.__init__` L95 -> `ProfileRegistry` [CALL/LIVE_WIRED]
1. `RuntimeContext.__init__` L96 -> `AdapterRegistry.__init__` [CALL/LIVE_WIRED]
1. `RuntimeContext.__init__` L96 -> `AdapterRegistry` [CALL/LIVE_WIRED]
1. `RuntimeContext.__init__` L97 -> `CapabilityRegistry.__init__` [CALL/LIVE_WIRED]
1. `RuntimeContext.__init__` L97 -> `CapabilityRegistry` [CALL/LIVE_WIRED]
1. `RuntimeContext.__init__` L106 -> `RuntimeMetrics.__init__` [CALL/LIVE_WIRED]
1. `RuntimeContext.active_devices` L160 -> `DeviceRegistry.get_devices_proxy` [CALL/LIVE_WIRED]
1. `RuntimeContext.active_adapters` L190 -> `AdapterRegistry.get_adapters_proxy` [CALL/LIVE_WIRED]
1. `RuntimeContext.set_state` L294 -> `validate_transition` [CALL/LIVE_WIRED]
1. `RuntimeContext.reset_context` L306 -> `RuntimeMetrics.__init__` [CALL/LIVE_WIRED]
1. `RuntimeContext.reset_context` L317 -> `DeviceRegistry` [CALL/LIVE_WIRED]
1. `RuntimeContext.reset_context` L318 -> `DriverRegistry` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Captured host environmental metrics.*.
- [INFERRED] The file is a Runtime module wired through 18 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 17 verified out-edge(s) and 60 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `RuntimeMetrics.add_stage_result` L52, `RuntimeMetrics.add_health_snapshot` L56, `RuntimeContext.identity` L126, `RuntimeContext._set_identity` L130, `RuntimeContext.device_registry` L138, `RuntimeContext.driver_registry` L143, `RuntimeContext.profile_registry` L148, `RuntimeContext.capability_registry` L153, `RuntimeContext.active_devices` L158, `RuntimeContext.device_count` L163.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 37 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/device.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/device.py:1-81` (verified length 81 lines, 2316 bytes).
- Classes: `DeviceStatus` L6-14 (bases: Enum, 0 methods); `DeviceFlag` L16-21 (bases: Enum, 0 methods); `RelationshipType` L23-30 (bases: Enum, 0 methods); `DeviceRelationship` L33-35 (bases: object, 0 methods); `RawDevice` L38-48 (bases: object, 0 methods); `DeviceHistoryEntry` L51-56 (bases: object, 0 methods); `Device` L59-81 (bases: object, 0 methods).
- Owned state: module-level definitions only (7 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 16, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_device_manager.py` x4 (e.g. `RawDevice`); `Runtime/core/bootstrap.py` x3 (e.g. `RawDevice`); `Runtime/runtime_verification/test_adapter_manager.py` x3 (e.g. `RawDevice`); `Runtime/tools/runtime_forensic_engine.py` x3 (e.g. `RawDevice`); `Runtime/core/device_builder.py` x1 (e.g. `Device`); `Runtime/core/device_manager.py` x1 (e.g. `DeviceHistoryEntry`); `Runtime/network/ws_server.py` x1 (e.g. `RawDevice`).

```mermaid
flowchart LR
  nDeviceStatus["DeviceStatus (L6-14)"]
  nDeviceFlag["DeviceFlag (L16-21)"]
  nRelationshipType["RelationshipType (L23-30)"]
  nDeviceRelationship["DeviceRelationship (L33-35)"]
  nRawDevice["RawDevice (L38-48)"]
  nDeviceHistoryEntry["DeviceHistoryEntry (L51-56)"]
  nDevice["Device (L59-81)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_394____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_407____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_419____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_py
  i_nDeviceBuilder_buildRuntime_core_device_builder_py_64____Runt["DeviceBuilder.build"] --> nRuntime_core_device_py
  i_nDeviceManager_update_device_statusRuntime_core_device_manage["DeviceManager.update_device_status"] --> nRuntime_core_device_py
  i_n_register_device_in_runtimeRuntime_network_ws_server_py_433_["_register_device_in_runtime"] --> nRuntime_core_device_py
  i_nAdapterBuilderTest_runRuntime_runtime_verification_test_adap["AdapterBuilderTest.run"] --> nRuntime_core_device_py
  i_nAdapterRegistryTest_runRuntime_runtime_verification_test_ada["AdapterRegistryTest.run"] --> nRuntime_core_device_py
  i_nAdapterHealthTest_runRuntime_runtime_verification_test_adapt["AdapterHealthTest.run"] --> nRuntime_core_device_py
  i_nDeviceCoordinatorTest_runRuntime_runtime_verification_test_d["DeviceCoordinatorTest.run"] --> nRuntime_core_device_py
  i_nDriverManagerTest_runRuntime_runtime_verification_test_devic["DriverManagerTest.run"] --> nRuntime_core_device_py
  i_nRegistryIntegrityTest_runRuntime_runtime_verification_test_d["RegistryIntegrityTest.run"] --> nRuntime_core_device_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Represents unnormalized raw data scanned directly from host system busses.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 16 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/device_builder.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/device_builder.py:1-81` (verified length 81 lines, 3368 bytes).
- Classes: `DeviceNormalizer` L11-41 (bases: object, 1 methods); `DeviceBuilder` L44-81 (bases: object, 1 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 13, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_device_manager.py` x4 (e.g. `DeviceBuilder.build`); `Runtime/runtime_verification/test_adapter_manager.py` x3 (e.g. `DeviceBuilder.build`); `Runtime/tools/runtime_forensic_engine.py` x3 (e.g. `DeviceBuilder.build`); `Runtime/core/bootstrap.py` x2 (e.g. `DeviceBuilder.build`); `Runtime/network/ws_server.py` x1 (e.g. `DeviceBuilder.build`).

Outgoing callees/channels: `CALL Device` x1.

Evidence lines: `Runtime/core/device_builder.py:64 -> Runtime/core/device.py:Device`.

```mermaid
flowchart LR
  nDeviceNormalizer["DeviceNormalizer (L11-41)"]
  nDeviceBuilder["DeviceBuilder (L44-81)"]
  nDeviceBuilder_build -->|"Device"| t_nDeviceDevice["Device @Runtime/core/device.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_439____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_builder_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_469____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_builder_py
  i_n_register_device_in_runtimeRuntime_network_ws_server_py_451_["_register_device_in_runtime"] --> nRuntime_core_device_builder_py
  i_nAdapterBuilderTest_runRuntime_runtime_verification_test_adap["AdapterBuilderTest.run"] --> nRuntime_core_device_builder_py
  i_nAdapterRegistryTest_runRuntime_runtime_verification_test_ada["AdapterRegistryTest.run"] --> nRuntime_core_device_builder_py
  i_nAdapterHealthTest_runRuntime_runtime_verification_test_adapt["AdapterHealthTest.run"] --> nRuntime_core_device_builder_py
  i_nDeviceCoordinatorTest_runRuntime_runtime_verification_test_d["DeviceCoordinatorTest.run"] --> nRuntime_core_device_builder_py
  i_nDriverManagerTest_runRuntime_runtime_verification_test_devic["DriverManagerTest.run"] --> nRuntime_core_device_builder_py
  i_nRegistryIntegrityTest_runRuntime_runtime_verification_test_d["RegistryIntegrityTest.run"] --> nRuntime_core_device_builder_py
  i_nHotPlugWatcherTest_runRuntime_runtime_verification_test_devi["HotPlugWatcherTest.run"] --> nRuntime_core_device_builder_py
  i_nRuntimeForensicEngine__verify_p3_registries_and_transactions["RuntimeForensicEngine._verify_p3_registries_and_transactions"] --> nRuntime_core_device_builder_py
  i_nRuntimeForensicEngine__verify_p4_drivers_and_adaptersRuntime["RuntimeForensicEngine._verify_p4_drivers_and_adapters"] --> nRuntime_core_device_builder_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DeviceBuilder.build` L64 -> `Device` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Standardizes heterogeneous hardware bus descriptors into normalized key/value mapping formats.*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 13 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DeviceNormalizer.normalize` L15.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/device_discovery.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/device_discovery.py:1-46` (verified length 46 lines, 1557 bytes).
- Classes: `DeviceResolver` L10-46 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x1 (e.g. `DeviceResolver.resolve`).

Outgoing callees/channels: `CALL PlatformResolver.detect_virtualization` x1; `CALL DeviceInfo` x1.

Evidence lines: `Runtime/core/device_discovery.py:35 -> Runtime/core/identity.py:PlatformResolver.detect_virtualization`, `Runtime/core/device_discovery.py:39 -> Runtime/core/models.py:DeviceInfo`.

```mermaid
flowchart LR
  nDeviceResolver["DeviceResolver (L10-46)"]
  nDeviceResolver_resolve -->|"detect_virtualization"| t_nPlatformResolverPlatformResolver_detect_virtualization["PlatformResolver.detect_virtualization @Runtime/core/identity.py"]
  nDeviceResolver_resolve -->|"DeviceInfo"| t_nDeviceInfoDeviceInfo["DeviceInfo @Runtime/core/models.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_157____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_discovery_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DeviceResolver.resolve` L35 -> `PlatformResolver.detect_virtualization` [CALL/LIVE_WIRED]
1. `DeviceResolver.resolve` L39 -> `DeviceInfo` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Resolves platform operating system, kernel, and virtualization flags.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/device_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/device_manager.py:1-149` (verified length 149 lines, 6698 bytes).
- Classes: `DeviceManager` L12-148 (bases: object, 16 methods).
- Owned state: instance attributes `DeviceManager._registry` L20
- Concurrency evidence: none detected
- In-edges: 34, out-edges: 15.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_device_manager.py` x10 (e.g. `DeviceManager.__init__`); `Runtime/core/bootstrap.py` x7 (e.g. `DeviceManager.__init__`); `Runtime/tools/runtime_forensic_engine.py` x6 (e.g. `DeviceManager.__init__`); `Runtime/core/device_watcher.py` x5 (e.g. `DeviceManager.__init__`); `Runtime/api.py` x3 (e.g. `DeviceManager.__init__`); `Runtime/core/device_manager.py` x3 (e.g. `DeviceManager.get_device`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x5; `CALL DeviceManager.get_device` x1; `CALL DeviceHistoryEntry` x1; `CALL HardwareDiscoveryManager.discover` x1; `CALL CapabilityBuilder.build` x1; `CALL ProfileResolver.resolve` x1; `CALL BodyManager.__init__` x1; `CALL BodyManager` x1; `CALL BodyManager.instantiate_body` x1; `CALL DeviceManager.bootstrap_all_available_devices` x1; `CALL DeviceManager.update_device_status` x1.

Evidence lines: `Runtime/core/device_manager.py:20 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/core/device_manager.py:40 -> Runtime/core/device_manager.py:DeviceManager.get_device`, `Runtime/core/device_manager.py:46 -> Runtime/core/device.py:DeviceHistoryEntry`, `Runtime/core/device_manager.py:63 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/core/device_manager.py:109 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/core/device_manager.py:114 -> Runtime/core/hardware_discovery/__init__.py:HardwareDiscoveryManager.discover`, `Runtime/core/device_manager.py:117 -> Runtime/core/registry/capability_registry.py:CapabilityBuilder.build`, `Runtime/core/device_manager.py:122 -> Runtime/core/profile_resolver.py:ProfileResolver.resolve`.

```mermaid
flowchart LR
  nDeviceManager["DeviceManager (L12-148)"]
  nDeviceManager___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDeviceManager_update_device_status -->|"get_device"| t_nDeviceManagerDeviceManager_get_device["DeviceManager.get_device @Runtime/core/device_manager.py"]
  nDeviceManager_update_device_status -->|"DeviceHistoryEntry"| t_nDeviceHistoryEntryDeviceHistoryEntry["DeviceHistoryEntry @Runtime/core/device.py"]
  nDeviceManager_update_device_status -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDeviceManager_bootstrap_all_available_devices -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDeviceManager_bootstrap_all_available_devices -->|"discover"| t_nHardwareDiscoveryManagerHardwareDiscoveryManager_discover["HardwareDiscoveryManager.discover @Runtime/core/hardware_discovery/__init__.py"]
  nDeviceManager_bootstrap_all_available_devices -->|"build"| t_nCapabilityBuilderCapabilityBuilder_build["CapabilityBuilder.build @Runtime/core/registry/capability_registry.py"]
  nDeviceManager_bootstrap_all_available_devices -->|"resolve"| t_nProfileResolverProfileResolver_resolve["ProfileResolver.resolve @Runtime/core/profile_resolver.py"]
  nDeviceManager_bootstrap_all_available_devices -->|"__init__"| t_nBodyManagerBodyManager___init__["BodyManager.__init__ @Connector/body_manager.py"]
  nDeviceManager_bootstrap_all_available_devices -->|"BodyManager"| t_nBodyManagerBodyManager["BodyManager @Runtime/managers/body_manager.py"]
  nDeviceManager_bootstrap_all_available_devices -->|"instantiate_body"| t_nBodyManagerBodyManager_instantiate_body["BodyManager.instantiate_body @Runtime/managers/body_manager.py"]
  nDeviceManager_handle_hotplug_connect -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDeviceManager_handle_hotplug_connect -->|"bootstrap_all_available_devices"| t_nDeviceManagerDeviceManager_bootstrap_all_available_devices["DeviceManager.bootstrap_all_available_devices @Runtime/core/device_manager.py"]
  nDeviceManager_handle_hotplug_disconnect -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDeviceManager_handle_hotplug_disconnect -->|"update_device_status"| t_nDeviceManagerDeviceManager_update_device_status["DeviceManager.update_device_status @Runtime/core/device_manager.py"]
  i_nbootRuntime_api_py_29____Runtime_core_device_manager_py_Devi["boot"] --> nRuntime_core_device_manager_py
  i_nbootRuntime_api_py_29____Runtime_core_device_manager_py_Devi["boot"] --> nRuntime_core_device_manager_py
  i_nbootRuntime_api_py_30____Runtime_core_device_manager_py_Devi["boot"] --> nRuntime_core_device_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_500____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_500____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_508____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_535____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_535____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_539____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_541____Runtime_co["bootstrap_runtime"] --> nRuntime_core_device_manager_py
  i_nDeviceManager_update_device_statusRuntime_core_device_manage["DeviceManager.update_device_status"] --> nRuntime_core_device_manager_py
  i_nDeviceManager_handle_hotplug_connectRuntime_core_device_mana["DeviceManager.handle_hotplug_connect"] --> nRuntime_core_device_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DeviceManager.__init__` L20 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DeviceManager.update_device_status` L40 -> `DeviceManager.get_device` [CALL/LIVE_WIRED]
1. `DeviceManager.update_device_status` L46 -> `DeviceHistoryEntry` [CALL/LIVE_WIRED]
1. `DeviceManager.update_device_status` L63 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DeviceManager.bootstrap_all_available_devices` L109 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DeviceManager.bootstrap_all_available_devices` L114 -> `HardwareDiscoveryManager.discover` [CALL/LIVE_WIRED]
1. `DeviceManager.bootstrap_all_available_devices` L117 -> `CapabilityBuilder.build` [CALL/LIVE_WIRED]
1. `DeviceManager.bootstrap_all_available_devices` L122 -> `ProfileResolver.resolve` [CALL/LIVE_WIRED]
1. `DeviceManager.bootstrap_all_available_devices` L123 -> `BodyManager.__init__` [CALL/LIVE_WIRED]
1. `DeviceManager.bootstrap_all_available_devices` L123 -> `BodyManager` [CALL/LIVE_WIRED]
1. `DeviceManager.bootstrap_all_available_devices` L124 -> `BodyManager.instantiate_body` [CALL/LIVE_WIRED]
1. `DeviceManager.handle_hotplug_connect` L131 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DeviceManager.handle_hotplug_connect` L132 -> `DeviceManager.bootstrap_all_available_devices` [CALL/LIVE_WIRED]
1. `DeviceManager.handle_hotplug_disconnect` L138 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinator wrapper that orchestrates queries and command lookups on DeviceRegistry.  WARNING: DeviceManager does not own device state*.
- [INFERRED] The file is a Runtime module wired through 9 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 15 verified out-edge(s) and 34 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DeviceManager.find_by_health` L88, `DeviceManager.find_by_driver` L91, `DeviceManager.find_by_capability` L94, `DeviceManager.find_by_hardware_id` L97, `DeviceManager.find_by_persistent_id` L100.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/device_watcher.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/device_watcher.py:1-116` (verified length 116 lines, 4896 bytes).
- Classes: `DeviceWatcher` L12-116 (bases: object, 5 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 5, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/service.py` x2 (e.g. `DeviceWatcher.start_watcher`); `Runtime/tools/runtime_forensic_engine.py` x2 (e.g. `DeviceWatcher.trigger_hotplug_event`); `Runtime/runtime_verification/test_device_manager.py` x1 (e.g. `DeviceWatcher.trigger_hotplug_event`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x2; `THREAD_START Thread.start` x1; `CALL DeviceManager.__init__` x1; `CALL DeviceManager` x1; `CALL DeviceManager.handle_hotplug_connect` x1; `CALL DeviceManager.update_device_status` x1; `CALL DeviceManager.handle_hotplug_disconnect` x1; `CALL HardwareDiscoveryManager.discover` x1.

Evidence lines: `Runtime/core/device_watcher.py:33 -> external:Thread.start`, `Runtime/core/device_watcher.py:55 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/core/device_watcher.py:56 -> Runtime/core/device_manager.py:DeviceManager.__init__`, `Runtime/core/device_watcher.py:56 -> Runtime/core/device_manager.py:DeviceManager`, `Runtime/core/device_watcher.py:63 -> Runtime/core/device_manager.py:DeviceManager.handle_hotplug_connect`, `Runtime/core/device_watcher.py:64 -> Runtime/core/device_manager.py:DeviceManager.update_device_status`, `Runtime/core/device_watcher.py:66 -> Runtime/core/device_manager.py:DeviceManager.handle_hotplug_disconnect`, `Runtime/core/device_watcher.py:80 -> Runtime/core/context.py:RuntimeContext.get_instance`.

```mermaid
flowchart LR
  nDeviceWatcher["DeviceWatcher (L12-116)"]
  nDeviceWatcher_start_watcher -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nDeviceWatcher_trigger_hotplug_event -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDeviceWatcher_trigger_hotplug_event -->|"__init__"| t_nDeviceManagerDeviceManager___init__["DeviceManager.__init__ @Runtime/core/device_manager.py"]
  nDeviceWatcher_trigger_hotplug_event -->|"DeviceManager"| t_nDeviceManagerDeviceManager["DeviceManager @Runtime/core/device_manager.py"]
  nDeviceWatcher_trigger_hotplug_event -->|"handle_hotplug_connect"| t_nDeviceManagerDeviceManager_handle_hotplug_connect["DeviceManager.handle_hotplug_connect @Runtime/core/device_manager.py"]
  nDeviceWatcher_trigger_hotplug_event -->|"update_device_status"| t_nDeviceManagerDeviceManager_update_device_status["DeviceManager.update_device_status @Runtime/core/device_manager.py"]
  nDeviceWatcher_trigger_hotplug_event -->|"handle_hotplug_disconnect"| t_nDeviceManagerDeviceManager_handle_hotplug_disconnect["DeviceManager.handle_hotplug_disconnect @Runtime/core/device_manager.py"]
  nDeviceWatcher__watcher_loop -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDeviceWatcher__watcher_loop -.->|"discover"| t_nHardwareDiscoveryManagerHardwareDiscoveryManager_discover["HardwareDiscoveryManager.discover @Runtime/core/hardware_discovery/__init__.py"]
  i_nstart_daemonRuntime_core_service_py_259____Runtime_core_devi["start_daemon"] --> nRuntime_core_device_watcher_py
  i_nshutdown_daemonRuntime_core_service_py_286____Runtime_core_d["shutdown_daemon"] --> nRuntime_core_device_watcher_py
  i_nHotPlugWatcherTest_runRuntime_runtime_verification_test_devi["HotPlugWatcherTest.run"] --> nRuntime_core_device_watcher_py
  i_nRuntimeForensicEngine__verify_p9_hotplug_lifecycleRuntime_to["RuntimeForensicEngine._verify_p9_hotplug_lifecycle"] --> nRuntime_core_device_watcher_py
  i_nRuntimeForensicEngine__verify_p9_hotplug_lifecycleRuntime_to["RuntimeForensicEngine._verify_p9_hotplug_lifecycle"] --> nRuntime_core_device_watcher_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DeviceWatcher.start_watcher` L33 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `DeviceWatcher.trigger_hotplug_event` L55 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DeviceWatcher.trigger_hotplug_event` L56 -> `DeviceManager.__init__` [CALL/LIVE_WIRED]
1. `DeviceWatcher.trigger_hotplug_event` L56 -> `DeviceManager` [CALL/LIVE_WIRED]
1. `DeviceWatcher.trigger_hotplug_event` L63 -> `DeviceManager.handle_hotplug_connect` [CALL/LIVE_WIRED]
1. `DeviceWatcher.trigger_hotplug_event` L64 -> `DeviceManager.update_device_status` [CALL/LIVE_WIRED]
1. `DeviceWatcher.trigger_hotplug_event` L66 -> `DeviceManager.handle_hotplug_disconnect` [CALL/LIVE_WIRED]
1. `DeviceWatcher._watcher_loop` L80 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DeviceWatcher._watcher_loop` L93 -> `HardwareDiscoveryManager.discover` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (lines 75, 109)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monitors hardware busses (USB, Bluetooth, etc.) and fires hot-plug events.*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 9 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/core/device_watcher.py:75, 109 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SLEEP x1** at Runtime/core/device_watcher.py:116 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 75,109); SLEEP(x1 @ 116).
- Dead callables in this file: `DeviceWatcher.register_listener` L47, `DeviceWatcher._watcher_loop` L79.
- 1 conditional wire(s) fire only under feature/config guards: HardwareDiscoveryManager.discover.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/driver.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/driver.py:1-33` (verified length 33 lines, 979 bytes).
- Classes: `DriverState` L6-13 (bases: Enum, 0 methods); `Driver` L16-33 (bases: object, 0 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x4 (e.g. `Driver`); `Runtime/runtime_verification/test_device_manager.py` x1 (e.g. `Driver`); `Runtime/tools/runtime_forensic_engine.py` x1 (e.g. `Driver`).

```mermaid
flowchart LR
  nDriverState["DriverState (L6-13)"]
  nDriver["Driver (L16-33)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_315____Runtime_co["bootstrap_runtime"] --> nRuntime_core_driver_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_328____Runtime_co["bootstrap_runtime"] --> nRuntime_core_driver_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_341____Runtime_co["bootstrap_runtime"] --> nRuntime_core_driver_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_354____Runtime_co["bootstrap_runtime"] --> nRuntime_core_driver_py
  i_nDriverManagerTest_runRuntime_runtime_verification_test_devic["DriverManagerTest.run"] --> nRuntime_core_driver_py
  i_nRuntimeForensicEngine__verify_p4_drivers_and_adaptersRuntime["RuntimeForensicEngine._verify_p4_drivers_and_adapters"] --> nRuntime_core_driver_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Immutable representation of a device driver descriptor.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/driver_inspector.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/driver_inspector.py:1-66` (verified length 66 lines, 2997 bytes).
- Classes: `DriverInspector` L8-66 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/driver_inspector.py` x4 (e.g. `DriverInspector.compare_versions`); `Runtime/core/bootstrap.py` x1 (e.g. `DriverInspector.inspect_compatibility`); `Runtime/core/driver_manager.py` x1 (e.g. `DriverInspector.inspect_compatibility`).

Outgoing callees/channels: `CALL DriverInspector.compare_versions` x4.

Evidence lines: `Runtime/core/driver_inspector.py:16 -> Runtime/core/driver_inspector.py:DriverInspector.compare_versions`, `Runtime/core/driver_inspector.py:20 -> Runtime/core/driver_inspector.py:DriverInspector.compare_versions`, `Runtime/core/driver_inspector.py:25 -> Runtime/core/driver_inspector.py:DriverInspector.compare_versions`, `Runtime/core/driver_inspector.py:29 -> Runtime/core/driver_inspector.py:DriverInspector.compare_versions`.

```mermaid
flowchart LR
  nDriverInspector["DriverInspector (L8-66)"]
  nDriverInspector_inspect_compatibility -->|"compare_versions"| t_nDriverInspectorDriverInspector_compare_versions["DriverInspector.compare_versions @Runtime/core/driver_inspector.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_372____Runtime_co["bootstrap_runtime"] --> nRuntime_core_driver_inspector_py
  i_nDriverInspector_inspect_compatibilityRuntime_core_driver_ins["DriverInspector.inspect_compatibility"] --> nRuntime_core_driver_inspector_py
  i_nDriverInspector_inspect_compatibilityRuntime_core_driver_ins["DriverInspector.inspect_compatibility"] --> nRuntime_core_driver_inspector_py
  i_nDriverInspector_inspect_compatibilityRuntime_core_driver_ins["DriverInspector.inspect_compatibility"] --> nRuntime_core_driver_inspector_py
  i_nDriverInspector_inspect_compatibilityRuntime_core_driver_ins["DriverInspector.inspect_compatibility"] --> nRuntime_core_driver_inspector_py
  i_nDriverManager_validate_driverRuntime_core_driver_manager_py_["DriverManager.validate_driver"] --> nRuntime_core_driver_inspector_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DriverInspector.inspect_compatibility` L16 -> `DriverInspector.compare_versions` [CALL/LIVE_WIRED]
1. `DriverInspector.inspect_compatibility` L20 -> `DriverInspector.compare_versions` [CALL/LIVE_WIRED]
1. `DriverInspector.inspect_compatibility` L25 -> `DriverInspector.compare_versions` [CALL/LIVE_WIRED]
1. `DriverInspector.inspect_compatibility` L29 -> `DriverInspector.compare_versions` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 60)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Validates driver compatibility constraints against runtime and protocol versions.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/core/driver_inspector.py:60 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 60).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/driver_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/driver_manager.py:1-148` (verified length 148 lines, 6743 bytes).
- Classes: `DriverManager` L15-148 (bases: object, 12 methods).
- Owned state: instance attributes `DriverManager._registry` L19, `DriverManager._live_drivers` L20
- Concurrency evidence: none detected
- In-edges: 17, out-edges: 20.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_device_manager.py` x6 (e.g. `DriverManager.__init__`); `Runtime/core/driver_manager.py` x4 (e.g. `DriverManager.get_driver`); `Runtime/tools/runtime_forensic_engine.py` x4 (e.g. `DriverManager.__init__`); `Runtime/core/bootstrap.py` x3 (e.g. `DriverManager.__init__`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x2; `CALL DriverManager.get_driver` x2; `CALL DriverManager.get_live_driver` x2; `CALL DriverResolver.resolve_driver` x1; `CALL DriverInspector.inspect_compatibility` x1; `CALL CameraDriver.__init__` x1; `CALL CameraDriver` x1; `CALL AudioDriver.__init__` x1; `CALL AudioDriver` x1; `CALL AudioInputDriver.__init__` x1; `CALL AudioInputDriver` x1; `CALL InputDriver.__init__` x1.

Evidence lines: `Runtime/core/driver_manager.py:19 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/core/driver_manager.py:46 -> Runtime/core/driver_resolver.py:DriverResolver.resolve_driver`, `Runtime/core/driver_manager.py:50 -> Runtime/core/driver_inspector.py:DriverInspector.inspect_compatibility`, `Runtime/core/driver_manager.py:67 -> Runtime/drivers/camera_driver.py:CameraDriver.__init__`, `Runtime/core/driver_manager.py:67 -> Runtime/drivers/camera_driver.py:CameraDriver`, `Runtime/core/driver_manager.py:70 -> Runtime/drivers/audio_driver.py:AudioDriver.__init__`, `Runtime/core/driver_manager.py:70 -> Runtime/drivers/audio_driver.py:AudioDriver`, `Runtime/core/driver_manager.py:73 -> Runtime/drivers/audio_driver.py:AudioInputDriver.__init__`.

```mermaid
flowchart LR
  nDriverManager["DriverManager (L15-148)"]
  nDriverManager___init__ -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDriverManager_resolve_and_match -->|"resolve_driver"| t_nDriverResolverDriverResolver_resolve_driver["DriverResolver.resolve_driver @Runtime/core/driver_resolver.py"]
  nDriverManager_validate_driver -->|"inspect_compatibility"| t_nDriverInspectorDriverInspector_inspect_compatibility["DriverInspector.inspect_compatibility @Runtime/core/driver_inspector.py"]
  nDriverManager_instantiate_driver -->|"__init__"| t_nCameraDriverCameraDriver___init__["CameraDriver.__init__ @Runtime/drivers/camera_driver.py"]
  nDriverManager_instantiate_driver -->|"CameraDriver"| t_nCameraDriverCameraDriver["CameraDriver @Runtime/drivers/camera_driver.py"]
  nDriverManager_instantiate_driver -->|"__init__"| t_nAudioDriverAudioDriver___init__["AudioDriver.__init__ @Runtime/drivers/audio_driver.py"]
  nDriverManager_instantiate_driver -->|"AudioDriver"| t_nAudioDriverAudioDriver["AudioDriver @Runtime/drivers/audio_driver.py"]
  nDriverManager_instantiate_driver -->|"__init__"| t_nAudioInputDriverAudioInputDriver___init__["AudioInputDriver.__init__ @Runtime/drivers/audio_driver.py"]
  nDriverManager_instantiate_driver -->|"AudioInputDriver"| t_nAudioInputDriverAudioInputDriver["AudioInputDriver @Runtime/drivers/audio_driver.py"]
  nDriverManager_instantiate_driver -->|"__init__"| t_nInputDriverInputDriver___init__["InputDriver.__init__ @Runtime/drivers/input_driver.py"]
  nDriverManager_instantiate_driver -->|"InputDriver"| t_nInputDriverInputDriver["InputDriver @Runtime/drivers/input_driver.py"]
  nDriverManager_instantiate_driver -->|"__init__"| t_nPILImageGrabDriverPILImageGrabDriver___init__["PILImageGrabDriver.__init__ @Runtime/drivers/screen/pil_driver.py"]
  nDriverManager_instantiate_driver -->|"PILImageGrabDriver"| t_nPILImageGrabDriverPILImageGrabDriver["PILImageGrabDriver @Runtime/drivers/screen/pil_driver.py"]
  nDriverManager_instantiate_driver -->|"__init__"| t_nAndroidDriverAndroidDriver___init__["AndroidDriver.__init__ @Runtime/drivers/android_driver.py"]
  nDriverManager_instantiate_driver -->|"AndroidDriver"| t_nAndroidDriverAndroidDriver["AndroidDriver @Runtime/drivers/android_driver.py"]
  nDriverManager_load_driver -->|"get_driver"| t_nDriverManagerDriverManager_get_driver["DriverManager.get_driver @Runtime/core/driver_manager.py"]
  nDriverManager_load_driver -->|"get_live_driver"| t_nDriverManagerDriverManager_get_live_driver["DriverManager.get_live_driver @Runtime/core/driver_manager.py"]
  nDriverManager_load_driver -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nDriverManager_unload_driver -->|"get_driver"| t_nDriverManagerDriverManager_get_driver["DriverManager.get_driver @Runtime/core/driver_manager.py"]
  nDriverManager_unload_driver -->|"get_live_driver"| t_nDriverManagerDriverManager_get_live_driver["DriverManager.get_live_driver @Runtime/core/driver_manager.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_501____Runtime_co["bootstrap_runtime"] --> nRuntime_core_driver_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_501____Runtime_co["bootstrap_runtime"] --> nRuntime_core_driver_manager_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_514____Runtime_co["bootstrap_runtime"] --> nRuntime_core_driver_manager_py
  i_nDriverManager_load_driverRuntime_core_driver_manager_py_92__["DriverManager.load_driver"] --> nRuntime_core_driver_manager_py
  i_nDriverManager_load_driverRuntime_core_driver_manager_py_110_["DriverManager.load_driver"] --> nRuntime_core_driver_manager_py
  i_nDriverManager_unload_driverRuntime_core_driver_manager_py_12["DriverManager.unload_driver"] --> nRuntime_core_driver_manager_py
  i_nDriverManager_unload_driverRuntime_core_driver_manager_py_14["DriverManager.unload_driver"] --> nRuntime_core_driver_manager_py
  i_nDriverManagerTest_runRuntime_runtime_verification_test_devic["DriverManagerTest.run"] --> nRuntime_core_driver_manager_py
  i_nDriverManagerTest_runRuntime_runtime_verification_test_devic["DriverManagerTest.run"] --> nRuntime_core_driver_manager_py
  i_nDriverManagerTest_runRuntime_runtime_verification_test_devic["DriverManagerTest.run"] --> nRuntime_core_driver_manager_py
  i_nDriverManagerTest_runRuntime_runtime_verification_test_devic["DriverManagerTest.run"] --> nRuntime_core_driver_manager_py
  i_nDriverManagerTest_runRuntime_runtime_verification_test_devic["DriverManagerTest.run"] --> nRuntime_core_driver_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DriverManager.__init__` L19 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `DriverManager.resolve_and_match` L46 -> `DriverResolver.resolve_driver` [CALL/LIVE_WIRED]
1. `DriverManager.validate_driver` L50 -> `DriverInspector.inspect_compatibility` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L67 -> `CameraDriver.__init__` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L67 -> `CameraDriver` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L70 -> `AudioDriver.__init__` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L70 -> `AudioDriver` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L73 -> `AudioInputDriver.__init__` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L73 -> `AudioInputDriver` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L76 -> `InputDriver.__init__` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L76 -> `InputDriver` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L79 -> `PILImageGrabDriver.__init__` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L79 -> `PILImageGrabDriver` [CALL/LIVE_WIRED]
1. `DriverManager.instantiate_driver` L82 -> `AndroidDriver.__init__` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 31, 114, 144)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Orchestrates driver lifecycle actions and acts as the administrative authority over DriverRegistry and live hardware drivers.*.
- [INFERRED] The file is a Runtime module wired through 15 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 20 verified out-edge(s) and 17 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/core/driver_manager.py:31, 114, 144 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Runtime/core/driver_manager.py:31 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 31,114,144); SILENT_EXCEPT_PASS(x1 @ 31).
- Dead callables in this file: `DriverManager.unregister_driver` L26, `DriverManager.list_drivers` L40, `DriverManager.register_live_driver` L52, `DriverManager.instantiate_driver` L60, `DriverManager.unload_driver` L123.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/driver_resolver.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/driver_resolver.py:1-95` (verified length 95 lines, 4010 bytes).
- Classes: `DriverResolver` L11-95 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x1 (e.g. `DriverResolver.resolve_driver`); `Runtime/core/driver_manager.py` x1 (e.g. `DriverResolver.resolve_driver`); `Runtime/core/driver_resolver.py` x1 (e.g. `DriverResolver.score_driver`).

Outgoing callees/channels: `CALL DriverMatchResult` x2; `CALL DriverRegistry.list_drivers` x1; `CALL DriverResolver.score_driver` x1.

Evidence lines: `Runtime/core/driver_resolver.py:18 -> Runtime/core/registry/driver_registry.py:DriverRegistry.list_drivers`, `Runtime/core/driver_resolver.py:23 -> Runtime/core/driver_resolver.py:DriverResolver.score_driver`, `Runtime/core/driver_resolver.py:38 -> Runtime/core/models.py:DriverMatchResult`, `Runtime/core/driver_resolver.py:47 -> Runtime/core/models.py:DriverMatchResult`.

```mermaid
flowchart LR
  nDriverResolver["DriverResolver (L11-95)"]
  nDriverResolver_resolve_driver -->|"list_drivers"| t_nDriverRegistryDriverRegistry_list_drivers["DriverRegistry.list_drivers @Runtime/core/registry/driver_registry.py"]
  nDriverResolver_resolve_driver -->|"score_driver"| t_nDriverResolverDriverResolver_score_driver["DriverResolver.score_driver @Runtime/core/driver_resolver.py"]
  nDriverResolver_resolve_driver -->|"DriverMatchResult"| t_nDriverMatchResultDriverMatchResult["DriverMatchResult @Runtime/core/models.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_441____Runtime_co["bootstrap_runtime"] --> nRuntime_core_driver_resolver_py
  i_nDriverManager_resolve_and_matchRuntime_core_driver_manager_p["DriverManager.resolve_and_match"] --> nRuntime_core_driver_resolver_py
  i_nDriverResolver_resolve_driverRuntime_core_driver_resolver_py["DriverResolver.resolve_driver"] --> nRuntime_core_driver_resolver_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DriverResolver.resolve_driver` L18 -> `DriverRegistry.list_drivers` [CALL/LIVE_WIRED]
1. `DriverResolver.resolve_driver` L23 -> `DriverResolver.score_driver` [CALL/LIVE_WIRED]
1. `DriverResolver.resolve_driver` L38 -> `DriverMatchResult` [CALL/LIVE_WIRED]
1. `DriverResolver.resolve_driver` L47 -> `DriverMatchResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Matches registered Device instances to appropriate Driver configurations with match scoring (0-100).*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/environment_scanner.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/environment_scanner.py:1-131` (verified length 131 lines, 4357 bytes).
- Classes: `EnvironmentScanner` L15-131 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x1 (e.g. `EnvironmentScanner.scan`).

Outgoing callees/channels: `CALL PlatformResolver.detect_virtualization` x1; `CALL RuntimeEnvironment` x1.

Evidence lines: `Runtime/core/environment_scanner.py:113 -> Runtime/core/identity.py:PlatformResolver.detect_virtualization`, `Runtime/core/environment_scanner.py:117 -> Runtime/core/context.py:RuntimeEnvironment`.

```mermaid
flowchart LR
  nEnvironmentScanner["EnvironmentScanner (L15-131)"]
  nEnvironmentScanner_scan -->|"detect_virtualization"| t_nPlatformResolverPlatformResolver_detect_virtualization["PlatformResolver.detect_virtualization @Runtime/core/identity.py"]
  nEnvironmentScanner_scan -->|"RuntimeEnvironment"| t_nRuntimeEnvironmentRuntimeEnvironment["RuntimeEnvironment @Runtime/core/context.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_134____Runtime_co["bootstrap_runtime"] --> nRuntime_core_environment_scanner_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EnvironmentScanner.scan` L113 -> `PlatformResolver.detect_virtualization` [CALL/LIVE_WIRED]
1. `EnvironmentScanner.scan` L117 -> `RuntimeEnvironment` [CALL/LIVE_WIRED]

Error path: 13 handler(s) degrade silently (lines 41, 52, 62, 70, 92, 102, 109)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Scans and compiles environmental metrics of the host system.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] Its 13 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x7** at Runtime/core/environment_scanner.py:70, 92, 102, 109, 52, 41 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x6** at Runtime/core/environment_scanner.py:70, 92, 102, 109, 52, 62 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SHELL_TRUE x2** at Runtime/core/environment_scanner.py:38, 44 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x7 @ 70,92,102,109,52,41,62); SILENT_EXCEPT_PASS(x6 @ 70,92,102,109,52,62); SHELL_TRUE(x2 @ 38,44).

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/events/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/events/__init__.py:1-2` (verified length 2 lines, 100 bytes).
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

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/events/dispatcher.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/events/dispatcher.py:1-3` (verified length 3 lines, 80 bytes).
- Classes: `EventDispatcher` L2-3 (bases: object, 0 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nEventDispatcher["EventDispatcher (L2-3)"]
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

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/events/models.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/events/models.py:1-22` (verified length 22 lines, 687 bytes).
- Classes: `EventPriority` L7-11 (bases: Enum, 0 methods); `RuntimeEvent` L14-22 (bases: object, 0 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_device_manager.py` x2 (e.g. `RuntimeEvent`).

```mermaid
flowchart LR
  nEventPriority["EventPriority (L7-11)"]
  nRuntimeEvent["RuntimeEvent (L14-22)"]
  i_nRuntimeEventsTest_runRuntime_runtime_verification_test_devic["RuntimeEventsTest.run"] --> nRuntime_core_events_models_py
  i_nRuntimeEventsTest_runRuntime_runtime_verification_test_devic["RuntimeEventsTest.run"] --> nRuntime_core_events_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base model for all event notifications in the Runtime system.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/events/publisher.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/events/publisher.py:1-3` (verified length 3 lines, 75 bytes).
- Classes: `EventPublisher` L2-3 (bases: object, 0 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nEventPublisher["EventPublisher (L2-3)"]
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

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/events/subscriber.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/events/subscriber.py:1-3` (verified length 3 lines, 94 bytes).
- Classes: `EventSubscriber` L2-3 (bases: object, 0 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nEventSubscriber["EventSubscriber (L2-3)"]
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

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/exceptions.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/exceptions.py:1-27` (verified length 27 lines, 819 bytes).
- Classes: `RuntimeBaseError` L1-3 (bases: Exception, 0 methods); `ConfigurationError` L5-7 (bases: RuntimeBaseError, 0 methods); `IntegrityError` L9-11 (bases: RuntimeBaseError, 0 methods); `BootFailure` L13-15 (bases: RuntimeBaseError, 0 methods); `EnvironmentError` L17-19 (bases: RuntimeBaseError, 0 methods); `PermissionError` L21-23 (bases: RuntimeBaseError, 0 methods); `ShutdownError` L25-27 (bases: RuntimeBaseError, 0 methods).
- Owned state: module-level definitions only (7 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x6 (e.g. `IntegrityError`); `Runtime/core/config.py` x2 (e.g. `ConfigurationError`); `Runtime/core/service.py` x1 (e.g. `ShutdownError`).

```mermaid
flowchart LR
  nRuntimeBaseError["RuntimeBaseError (L1-3)"]
  nConfigurationError["ConfigurationError (L5-7)"]
  nIntegrityError["IntegrityError (L9-11)"]
  nBootFailure["BootFailure (L13-15)"]
  nEnvironmentError["EnvironmentError (L17-19)"]
  nPermissionError["PermissionError (L21-23)"]
  nShutdownError["ShutdownError (L25-27)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_101____Runtime_co["bootstrap_runtime"] --> nRuntime_core_exceptions_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_111____Runtime_co["bootstrap_runtime"] --> nRuntime_core_exceptions_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_116____Runtime_co["bootstrap_runtime"] --> nRuntime_core_exceptions_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_577____Runtime_co["bootstrap_runtime"] --> nRuntime_core_exceptions_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_626____Runtime_co["bootstrap_runtime"] --> nRuntime_core_exceptions_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_646____Runtime_co["bootstrap_runtime"] --> nRuntime_core_exceptions_py
  i_nload_configurationRuntime_core_config_py_49____Runtime_core_["load_configuration"] --> nRuntime_core_exceptions_py
  i_nload_configurationRuntime_core_config_py_103____Runtime_core["load_configuration"] --> nRuntime_core_exceptions_py
  i_nshutdown_daemonRuntime_core_service_py_305____Runtime_core_e["shutdown_daemon"] --> nRuntime_core_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception for all Runtime errors.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/hardware_discovery/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/hardware_discovery/__init__.py:1-123` (verified length 123 lines, 4660 bytes).
- Classes: `BaseHardwareScanner` L11-30 (bases: ABC, 4 methods); `HardwareDiscoveryManager` L33-74 (bases: object, 2 methods); `GenericFallbackScanner` L77-123 (bases: BaseHardwareScanner, 1 methods).
- Owned state: instance attributes `BaseHardwareScanner.evidence` L15, `BaseHardwareScanner.warnings` L16, `BaseHardwareScanner.metadata` L17
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x3 (e.g. `HardwareDiscoveryManager.discover`); `Runtime/core/device_manager.py` x1 (e.g. `HardwareDiscoveryManager.discover`); `Runtime/core/device_watcher.py` x1 (e.g. `HardwareDiscoveryManager.discover`); `Runtime/core/hardware_discovery/__init__.py` x1 (e.g. `HardwareDiscoveryManager.get_scanner`).

Outgoing callees/channels: `CALL DockerScanner` x1; `CALL WindowsHardwareScanner` x1; `CALL LinuxHardwareScanner` x1; `CALL MacOSHardwareScanner` x1; `CALL HardwareDiscoveryManager.get_scanner` x1; `CALL HardwareInfo` x1.

Evidence lines: `Runtime/core/hardware_discovery/__init__.py:44 -> Runtime/core/hardware_discovery/docker.py:DockerScanner`, `Runtime/core/hardware_discovery/__init__.py:51 -> Runtime/core/hardware_discovery/windows.py:WindowsHardwareScanner`, `Runtime/core/hardware_discovery/__init__.py:57 -> Runtime/core/hardware_discovery/linux.py:LinuxHardwareScanner`, `Runtime/core/hardware_discovery/__init__.py:63 -> Runtime/core/hardware_discovery/macos.py:MacOSHardwareScanner`, `Runtime/core/hardware_discovery/__init__.py:72 -> Runtime/core/hardware_discovery/__init__.py:HardwareDiscoveryManager.get_scanner`, `Runtime/core/hardware_discovery/__init__.py:106 -> Runtime/core/models.py:HardwareInfo`.

```mermaid
flowchart LR
  nBaseHardwareScanner["BaseHardwareScanner (L11-30)"]
  nHardwareDiscoveryManager["HardwareDiscoveryManager (L33-74)"]
  nGenericFallbackScanner["GenericFallbackScanner (L77-123)"]
  nHardwareDiscoveryManager_get_scanner -.->|"DockerScanner"| t_nDockerScannerDockerScanner["DockerScanner @Runtime/core/hardware_discovery/docker.py"]
  nHardwareDiscoveryManager_get_scanner -.->|"WindowsHardwareScanner"| t_nWindowsHardwareScannerWindowsHardwareScanner["WindowsHardwareScanner @Runtime/core/hardware_discovery/windows.py"]
  nHardwareDiscoveryManager_get_scanner -.->|"LinuxHardwareScanner"| t_nLinuxHardwareScannerLinuxHardwareScanner["LinuxHardwareScanner @Runtime/core/hardware_discovery/linux.py"]
  nHardwareDiscoveryManager_get_scanner -.->|"MacOSHardwareScanner"| t_nMacOSHardwareScannerMacOSHardwareScanner["MacOSHardwareScanner @Runtime/core/hardware_discovery/macos.py"]
  nHardwareDiscoveryManager_discover -->|"get_scanner"| t_nHardwareDiscoveryManagerHardwareDiscoveryManager_get_scanner["HardwareDiscoveryManager.get_scanner @Runtime/core/hardware_discovery/__init__.py"]
  nGenericFallbackScanner_scan -->|"HardwareInfo"| t_nHardwareInfoHardwareInfo["HardwareInfo @Runtime/core/models.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_184____Runtime_co["bootstrap_runtime"] --> nRuntime_core_hardware_discovery___init___py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_187____Runtime_co["bootstrap_runtime"] --> nRuntime_core_hardware_discovery___init___py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_205____Runtime_co["bootstrap_runtime"] --> nRuntime_core_hardware_discovery___init___py
  i_nDeviceManager_bootstrap_all_available_devicesRuntime_core_de["DeviceManager.bootstrap_all_available_devices"] --> nRuntime_core_hardware_discovery___init___py
  i_nDeviceWatcher__watcher_loopRuntime_core_device_watcher_py_93["DeviceWatcher._watcher_loop"] --> nRuntime_core_hardware_discovery___init___py
  i_nHardwareDiscoveryManager_discoverRuntime_core_hardware_disco["HardwareDiscoveryManager.discover"] --> nRuntime_core_hardware_discovery___init___py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `HardwareDiscoveryManager.get_scanner` L44 -> `DockerScanner` [CALL/CONDITIONAL]
1. `HardwareDiscoveryManager.get_scanner` L51 -> `WindowsHardwareScanner` [CALL/CONDITIONAL]
1. `HardwareDiscoveryManager.get_scanner` L57 -> `LinuxHardwareScanner` [CALL/CONDITIONAL]
1. `HardwareDiscoveryManager.get_scanner` L63 -> `MacOSHardwareScanner` [CALL/CONDITIONAL]
1. `HardwareDiscoveryManager.discover` L72 -> `HardwareDiscoveryManager.get_scanner` [CALL/LIVE_WIRED]
1. `GenericFallbackScanner.scan` L106 -> `HardwareInfo` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 45, 103)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Abstract base class for platform-specific hardware scanner plugins.*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 6 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x2** at Runtime/core/hardware_discovery/__init__.py:45, 103 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at Runtime/core/hardware_discovery/__init__.py:103 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x2 @ 45,103); BROAD_EXCEPT(x1 @ 103).
- Dead callables in this file: `GenericFallbackScanner.scan` L80.
- 4 conditional wire(s) fire only under feature/config guards: DockerScanner, WindowsHardwareScanner, LinuxHardwareScanner, MacOSHardwareScanner.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/hardware_discovery/android.py`

### Q1. WHAT IS IT?

Module docstring: *AndroidScanner — Real Android hardware discovery via Android ADB / Termux / QPython APIs.  Discovery Priority: 1. Termux / QPython native `os` + `psutil` (if running inside Android Python env). 2. ADB*

- Path: `Runtime/core/hardware_discovery/android.py:1-197` (verified length 197 lines, 7511 bytes).
- Classes: `AndroidScanner` L19-133 (bases: BaseHardwareScanner, 1 methods).
- Module functions: `_adb()` L138, `_read_cpu_model()` L146, `_read_gpu_name_android()` L157, `_read_network_interfaces()` L170, `_read_camera_count_android()` L178, `_read_bluetooth_android()` L189.
- Owned state: module-level definitions only (1 classes, 6 functions)
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 13.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/hardware_discovery/android.py` x10 (e.g. `_read_gpu_name_android`).

Outgoing callees/channels: `CALL _adb` x7; `CALL HardwareInfo` x3; `CALL _read_gpu_name_android` x1; `CALL _read_camera_count_android` x1; `CALL _read_bluetooth_android` x1.

Evidence lines: `Runtime/core/hardware_discovery/android.py:43 -> Runtime/core/models.py:HardwareInfo`, `Runtime/core/hardware_discovery/android.py:52 -> Runtime/core/hardware_discovery/android.py:_read_gpu_name_android`, `Runtime/core/hardware_discovery/android.py:57 -> Runtime/core/hardware_discovery/android.py:_read_camera_count_android`, `Runtime/core/hardware_discovery/android.py:64 -> Runtime/core/hardware_discovery/android.py:_read_bluetooth_android`, `Runtime/core/hardware_discovery/android.py:71 -> Runtime/core/hardware_discovery/android.py:_adb`, `Runtime/core/hardware_discovery/android.py:73 -> Runtime/core/hardware_discovery/android.py:_adb`, `Runtime/core/hardware_discovery/android.py:75 -> Runtime/core/hardware_discovery/android.py:_adb`, `Runtime/core/hardware_discovery/android.py:76 -> Runtime/core/hardware_discovery/android.py:_adb`.

```mermaid
flowchart LR
  nAndroidScanner["AndroidScanner (L19-133)"]
  n_adb(["_adb() L138"])
  n_read_cpu_model(["_read_cpu_model() L146"])
  n_read_gpu_name_android(["_read_gpu_name_android() L157"])
  n_read_network_interfaces(["_read_network_interfaces() L170"])
  n_read_camera_count_android(["_read_camera_count_android() L178"])
  n_read_bluetooth_android(["_read_bluetooth_android() L189"])
  nAndroidScanner_scan -.->|"HardwareInfo"| t_nHardwareInfoHardwareInfo["HardwareInfo @Runtime/core/models.py"]
  nAndroidScanner_scan -.->|"_read_gpu_name_android"| t_n_read_gpu_name_android_read_gpu_name_android["_read_gpu_name_android @Runtime/core/hardware_discovery/android.py"]
  nAndroidScanner_scan -.->|"_read_camera_count_android"| t_n_read_camera_count_android_read_camera_count_android["_read_camera_count_android @Runtime/core/hardware_discovery/android.py"]
  nAndroidScanner_scan -.->|"_read_bluetooth_android"| t_n_read_bluetooth_android_read_bluetooth_android["_read_bluetooth_android @Runtime/core/hardware_discovery/android.py"]
  nAndroidScanner_scan -.->|"_adb"| t_n_adb_adb["_adb @Runtime/core/hardware_discovery/android.py"]
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_hardware_discovery_android_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AndroidScanner.scan` L43 -> `HardwareInfo` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L52 -> `_read_gpu_name_android` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L57 -> `_read_camera_count_android` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L64 -> `_read_bluetooth_android` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L71 -> `_adb` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L73 -> `_adb` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L75 -> `_adb` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L76 -> `_adb` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L79 -> `_adb` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L83 -> `HardwareInfo` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L85 -> `_adb` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L92 -> `_adb` [CALL/CONDITIONAL]
1. `AndroidScanner.scan` L111 -> `HardwareInfo` [CALL/LIVE_WIRED]

Error path: 10 handler(s) degrade silently (lines 106, 152, 165, 174, 185, 196)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *AndroidScanner — Real Android hardware discovery via Android ADB / Termux / QPython APIs.  Discovery Priority: 1*.
- [INFERRED] Class-level contract: *Android platform hardware discovery via Termux/psutil or ADB shell.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 10 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 13 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at Runtime/core/hardware_discovery/android.py:106, 152, 165, 174, 185, 196 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at Runtime/core/hardware_discovery/android.py:152, 165 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x2** at Runtime/core/hardware_discovery/android.py:185, 196 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 106,152,165,174,185,196); SILENT_EXCEPT_PASS(x2 @ 152,165); SWALLOWED_RETURN_DEFAULT(x2 @ 185,196).
- Dead callables in this file: `AndroidScanner.scan` L22, `_read_cpu_model` L146, `_read_network_interfaces` L170.
- 12 conditional wire(s) fire only under feature/config guards: HardwareInfo, _read_gpu_name_android, _read_camera_count_android, _read_bluetooth_android, _adb.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/hardware_discovery/docker.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/hardware_discovery/docker.py:1-53` (verified length 53 lines, 2157 bytes).
- Classes: `DockerScanner` L8-53 (bases: BaseHardwareScanner, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/hardware_discovery/__init__.py` x1 (e.g. `DockerScanner`).

Outgoing callees/channels: `CALL HardwareInfo` x1.

Evidence lines: `Runtime/core/hardware_discovery/docker.py:33 -> Runtime/core/models.py:HardwareInfo`.

```mermaid
flowchart LR
  nDockerScanner["DockerScanner (L8-53)"]
  nDockerScanner_scan -->|"HardwareInfo"| t_nHardwareInfoHardwareInfo["HardwareInfo @Runtime/core/models.py"]
  i_nHardwareDiscoveryManager_get_scannerRuntime_core_hardware_di["HardwareDiscoveryManager.get_scanner"] --> nRuntime_core_hardware_discovery_docker_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DockerScanner.scan` L33 -> `HardwareInfo` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 30)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Docker Container hardware scanner that reads container bounds from cgroups.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at Runtime/core/hardware_discovery/docker.py:30 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at Runtime/core/hardware_discovery/docker.py:30 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 30); BROAD_EXCEPT(x1 @ 30).
- Dead callables in this file: `DockerScanner.scan` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/hardware_discovery/linux.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/hardware_discovery/linux.py:1-263` (verified length 263 lines, 10704 bytes).
- Classes: `LinuxHardwareScanner` L13-263 (bases: BaseHardwareScanner, 10 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 10.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/hardware_discovery/linux.py` x9 (e.g. `LinuxHardwareScanner._get_cpu_details`); `Runtime/core/hardware_discovery/__init__.py` x1 (e.g. `LinuxHardwareScanner`).

Outgoing callees/channels: `CALL LinuxHardwareScanner._get_cpu_details` x1; `CALL LinuxHardwareScanner._get_ram_details` x1; `CALL LinuxHardwareScanner._get_disk_space` x1; `CALL LinuxHardwareScanner._get_gpu_details` x1; `CALL LinuxHardwareScanner._get_battery_details` x1; `CALL LinuxHardwareScanner._get_camera_count` x1; `CALL LinuxHardwareScanner._get_audio_details` x1; `CALL LinuxHardwareScanner._get_bluetooth_details` x1; `CALL LinuxHardwareScanner._get_usb_devices` x1; `CALL HardwareInfo` x1.

Evidence lines: `Runtime/core/hardware_discovery/linux.py:20 -> Runtime/core/hardware_discovery/linux.py:LinuxHardwareScanner._get_cpu_details`, `Runtime/core/hardware_discovery/linux.py:24 -> Runtime/core/hardware_discovery/linux.py:LinuxHardwareScanner._get_ram_details`, `Runtime/core/hardware_discovery/linux.py:27 -> Runtime/core/hardware_discovery/linux.py:LinuxHardwareScanner._get_disk_space`, `Runtime/core/hardware_discovery/linux.py:30 -> Runtime/core/hardware_discovery/linux.py:LinuxHardwareScanner._get_gpu_details`, `Runtime/core/hardware_discovery/linux.py:33 -> Runtime/core/hardware_discovery/linux.py:LinuxHardwareScanner._get_battery_details`, `Runtime/core/hardware_discovery/linux.py:36 -> Runtime/core/hardware_discovery/linux.py:LinuxHardwareScanner._get_camera_count`, `Runtime/core/hardware_discovery/linux.py:37 -> Runtime/core/hardware_discovery/linux.py:LinuxHardwareScanner._get_audio_details`, `Runtime/core/hardware_discovery/linux.py:40 -> Runtime/core/hardware_discovery/linux.py:LinuxHardwareScanner._get_bluetooth_details`.

```mermaid
flowchart LR
  nLinuxHardwareScanner["LinuxHardwareScanner (L13-263)"]
  nLinuxHardwareScanner_scan -->|"_get_cpu_details"| t_nLinuxHardwareScannerLinuxHardwareScanner__get_cpu_details["LinuxHardwareScanner._get_cpu_details @Runtime/core/hardware_discovery/linux.py"]
  nLinuxHardwareScanner_scan -->|"_get_ram_details"| t_nLinuxHardwareScannerLinuxHardwareScanner__get_ram_details["LinuxHardwareScanner._get_ram_details @Runtime/core/hardware_discovery/linux.py"]
  nLinuxHardwareScanner_scan -->|"_get_disk_space"| t_nLinuxHardwareScannerLinuxHardwareScanner__get_disk_space["LinuxHardwareScanner._get_disk_space @Runtime/core/hardware_discovery/linux.py"]
  nLinuxHardwareScanner_scan -->|"_get_gpu_details"| t_nLinuxHardwareScannerLinuxHardwareScanner__get_gpu_details["LinuxHardwareScanner._get_gpu_details @Runtime/core/hardware_discovery/linux.py"]
  nLinuxHardwareScanner_scan -->|"_get_battery_details"| t_nLinuxHardwareScannerLinuxHardwareScanner__get_battery_detail["LinuxHardwareScanner._get_battery_details @Runtime/core/hardware_discovery/linux.py"]
  nLinuxHardwareScanner_scan -->|"_get_camera_count"| t_nLinuxHardwareScannerLinuxHardwareScanner__get_camera_count["LinuxHardwareScanner._get_camera_count @Runtime/core/hardware_discovery/linux.py"]
  nLinuxHardwareScanner_scan -->|"_get_audio_details"| t_nLinuxHardwareScannerLinuxHardwareScanner__get_audio_details["LinuxHardwareScanner._get_audio_details @Runtime/core/hardware_discovery/linux.py"]
  nLinuxHardwareScanner_scan -->|"_get_bluetooth_details"| t_nLinuxHardwareScannerLinuxHardwareScanner__get_bluetooth_deta["LinuxHardwareScanner._get_bluetooth_details @Runtime/core/hardware_discovery/linux.py"]
  nLinuxHardwareScanner_scan -->|"_get_usb_devices"| t_nLinuxHardwareScannerLinuxHardwareScanner__get_usb_devices["LinuxHardwareScanner._get_usb_devices @Runtime/core/hardware_discovery/linux.py"]
  nLinuxHardwareScanner_scan -->|"HardwareInfo"| t_nHardwareInfoHardwareInfo["HardwareInfo @Runtime/core/models.py"]
  i_nHardwareDiscoveryManager_get_scannerRuntime_core_hardware_di["HardwareDiscoveryManager.get_scanner"] --> nRuntime_core_hardware_discovery_linux_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_linux_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_linux_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_linux_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_linux_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_linux_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_linux_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_linux_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_linux_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_linux_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LinuxHardwareScanner.scan` L20 -> `LinuxHardwareScanner._get_cpu_details` [CALL/LIVE_WIRED]
1. `LinuxHardwareScanner.scan` L24 -> `LinuxHardwareScanner._get_ram_details` [CALL/LIVE_WIRED]
1. `LinuxHardwareScanner.scan` L27 -> `LinuxHardwareScanner._get_disk_space` [CALL/LIVE_WIRED]
1. `LinuxHardwareScanner.scan` L30 -> `LinuxHardwareScanner._get_gpu_details` [CALL/LIVE_WIRED]
1. `LinuxHardwareScanner.scan` L33 -> `LinuxHardwareScanner._get_battery_details` [CALL/LIVE_WIRED]
1. `LinuxHardwareScanner.scan` L36 -> `LinuxHardwareScanner._get_camera_count` [CALL/LIVE_WIRED]
1. `LinuxHardwareScanner.scan` L37 -> `LinuxHardwareScanner._get_audio_details` [CALL/LIVE_WIRED]
1. `LinuxHardwareScanner.scan` L40 -> `LinuxHardwareScanner._get_bluetooth_details` [CALL/LIVE_WIRED]
1. `LinuxHardwareScanner.scan` L43 -> `LinuxHardwareScanner._get_usb_devices` [CALL/LIVE_WIRED]
1. `LinuxHardwareScanner.scan` L45 -> `HardwareInfo` [CALL/LIVE_WIRED]

Error path: 17 handler(s) degrade silently (lines 90, 104, 127, 140, 157, 168, 190, 219, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Linux-specific hardware discovery scanner using sysfs, /proc, and terminal commands.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 17 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 10 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x10** at Runtime/core/hardware_discovery/linux.py:90, 127, 140, 157, 168, 190 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x7** at Runtime/core/hardware_discovery/linux.py:104, 157, 168, 219, 237, 249 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SHELL_TRUE x1** at Runtime/core/hardware_discovery/linux.py:150 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x10 @ 90,127,140,157,168,190,219,237,249,261); SILENT_EXCEPT_PASS(x7 @ 104,157,168,219,237,249,261); SHELL_TRUE(x1 @ 150).
- Dead callables in this file: `LinuxHardwareScanner.scan` L16.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/hardware_discovery/macos.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/hardware_discovery/macos.py:1-176` (verified length 176 lines, 6521 bytes).
- Classes: `MacOSHardwareScanner` L13-176 (bases: BaseHardwareScanner, 8 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 8, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/hardware_discovery/macos.py` x7 (e.g. `MacOSHardwareScanner._get_cpu_details`); `Runtime/core/hardware_discovery/__init__.py` x1 (e.g. `MacOSHardwareScanner`).

Outgoing callees/channels: `CALL MacOSHardwareScanner._get_cpu_details` x1; `CALL MacOSHardwareScanner._get_ram_details` x1; `CALL MacOSHardwareScanner._get_disk_space` x1; `CALL MacOSHardwareScanner._get_gpu_details` x1; `CALL MacOSHardwareScanner._get_battery_details` x1; `CALL MacOSHardwareScanner._get_camera_count` x1; `CALL MacOSHardwareScanner._get_audio_details` x1; `CALL HardwareInfo` x1.

Evidence lines: `Runtime/core/hardware_discovery/macos.py:20 -> Runtime/core/hardware_discovery/macos.py:MacOSHardwareScanner._get_cpu_details`, `Runtime/core/hardware_discovery/macos.py:24 -> Runtime/core/hardware_discovery/macos.py:MacOSHardwareScanner._get_ram_details`, `Runtime/core/hardware_discovery/macos.py:27 -> Runtime/core/hardware_discovery/macos.py:MacOSHardwareScanner._get_disk_space`, `Runtime/core/hardware_discovery/macos.py:30 -> Runtime/core/hardware_discovery/macos.py:MacOSHardwareScanner._get_gpu_details`, `Runtime/core/hardware_discovery/macos.py:33 -> Runtime/core/hardware_discovery/macos.py:MacOSHardwareScanner._get_battery_details`, `Runtime/core/hardware_discovery/macos.py:36 -> Runtime/core/hardware_discovery/macos.py:MacOSHardwareScanner._get_camera_count`, `Runtime/core/hardware_discovery/macos.py:37 -> Runtime/core/hardware_discovery/macos.py:MacOSHardwareScanner._get_audio_details`, `Runtime/core/hardware_discovery/macos.py:39 -> Runtime/core/models.py:HardwareInfo`.

```mermaid
flowchart LR
  nMacOSHardwareScanner["MacOSHardwareScanner (L13-176)"]
  nMacOSHardwareScanner_scan -->|"_get_cpu_details"| t_nMacOSHardwareScannerMacOSHardwareScanner__get_cpu_details["MacOSHardwareScanner._get_cpu_details @Runtime/core/hardware_discovery/macos.py"]
  nMacOSHardwareScanner_scan -->|"_get_ram_details"| t_nMacOSHardwareScannerMacOSHardwareScanner__get_ram_details["MacOSHardwareScanner._get_ram_details @Runtime/core/hardware_discovery/macos.py"]
  nMacOSHardwareScanner_scan -->|"_get_disk_space"| t_nMacOSHardwareScannerMacOSHardwareScanner__get_disk_space["MacOSHardwareScanner._get_disk_space @Runtime/core/hardware_discovery/macos.py"]
  nMacOSHardwareScanner_scan -->|"_get_gpu_details"| t_nMacOSHardwareScannerMacOSHardwareScanner__get_gpu_details["MacOSHardwareScanner._get_gpu_details @Runtime/core/hardware_discovery/macos.py"]
  nMacOSHardwareScanner_scan -->|"_get_battery_details"| t_nMacOSHardwareScannerMacOSHardwareScanner__get_battery_detail["MacOSHardwareScanner._get_battery_details @Runtime/core/hardware_discovery/macos.py"]
  nMacOSHardwareScanner_scan -->|"_get_camera_count"| t_nMacOSHardwareScannerMacOSHardwareScanner__get_camera_count["MacOSHardwareScanner._get_camera_count @Runtime/core/hardware_discovery/macos.py"]
  nMacOSHardwareScanner_scan -->|"_get_audio_details"| t_nMacOSHardwareScannerMacOSHardwareScanner__get_audio_details["MacOSHardwareScanner._get_audio_details @Runtime/core/hardware_discovery/macos.py"]
  nMacOSHardwareScanner_scan -->|"HardwareInfo"| t_nHardwareInfoHardwareInfo["HardwareInfo @Runtime/core/models.py"]
  i_nHardwareDiscoveryManager_get_scannerRuntime_core_hardware_di["HardwareDiscoveryManager.get_scanner"] --> nRuntime_core_hardware_discovery_macos_py
  i_nMacOSHardwareScanner_scanRuntime_core_hardware_discovery_mac["MacOSHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_macos_py
  i_nMacOSHardwareScanner_scanRuntime_core_hardware_discovery_mac["MacOSHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_macos_py
  i_nMacOSHardwareScanner_scanRuntime_core_hardware_discovery_mac["MacOSHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_macos_py
  i_nMacOSHardwareScanner_scanRuntime_core_hardware_discovery_mac["MacOSHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_macos_py
  i_nMacOSHardwareScanner_scanRuntime_core_hardware_discovery_mac["MacOSHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_macos_py
  i_nMacOSHardwareScanner_scanRuntime_core_hardware_discovery_mac["MacOSHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_macos_py
  i_nMacOSHardwareScanner_scanRuntime_core_hardware_discovery_mac["MacOSHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_macos_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MacOSHardwareScanner.scan` L20 -> `MacOSHardwareScanner._get_cpu_details` [CALL/LIVE_WIRED]
1. `MacOSHardwareScanner.scan` L24 -> `MacOSHardwareScanner._get_ram_details` [CALL/LIVE_WIRED]
1. `MacOSHardwareScanner.scan` L27 -> `MacOSHardwareScanner._get_disk_space` [CALL/LIVE_WIRED]
1. `MacOSHardwareScanner.scan` L30 -> `MacOSHardwareScanner._get_gpu_details` [CALL/LIVE_WIRED]
1. `MacOSHardwareScanner.scan` L33 -> `MacOSHardwareScanner._get_battery_details` [CALL/LIVE_WIRED]
1. `MacOSHardwareScanner.scan` L36 -> `MacOSHardwareScanner._get_camera_count` [CALL/LIVE_WIRED]
1. `MacOSHardwareScanner.scan` L37 -> `MacOSHardwareScanner._get_audio_details` [CALL/LIVE_WIRED]
1. `MacOSHardwareScanner.scan` L39 -> `HardwareInfo` [CALL/LIVE_WIRED]

Error path: 16 handler(s) degrade silently (lines 73, 81, 97, 104, 117, 131, 146, 160, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *macOS-specific hardware discovery scanner using sysctl and system_profiler commands.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 16 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 8 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x8** at Runtime/core/hardware_discovery/macos.py:73, 81, 97, 104, 131, 146 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x8** at Runtime/core/hardware_discovery/macos.py:73, 81, 97, 117, 131, 146 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SHELL_TRUE x4** at Runtime/core/hardware_discovery/macos.py:126, 140, 154, 168 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x8 @ 73,81,97,104,131,146,160,174); BROAD_EXCEPT(x8 @ 73,81,97,117,131,146,160,174); SHELL_TRUE(x4 @ 126,140,154,168).
- Dead callables in this file: `MacOSHardwareScanner.scan` L16.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/hardware_discovery/ros.py`

### Q1. WHAT IS IT?

Module docstring: *ROSScanner — Real ROS (Robot Operating System) hardware discovery.  Discovery Priority: 1. rospy + ROS topic queries (if ROS Master is running). 2. /proc/cpuinfo + psutil (generic Linux fallback insid*

- Path: `Runtime/core/hardware_discovery/ros.py:1-223` (verified length 223 lines, 8119 bytes).
- Classes: `ROSScanner` L18-116 (bases: BaseHardwareScanner, 1 methods).
- Module functions: `_read_proc_hardware()` L121, `_read_disk()` L147, `_read_cpu_vendor()` L156, `_read_cpu_model()` L167, `_detect_jetson_gpu()` L178, `_read_battery()` L200, `_read_network_interfaces()` L209, `_detect_ros_cameras()` L217.
- Owned state: module-level definitions only (1 classes, 8 functions)
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 15.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/hardware_discovery/ros.py` x12 (e.g. `_read_proc_hardware`).

Outgoing callees/channels: `CALL HardwareInfo` x3; `CALL _read_proc_hardware` x2; `CALL _read_disk` x2; `CALL _detect_jetson_gpu` x2; `CALL _read_battery` x2; `CALL _read_cpu_vendor` x2; `CALL _detect_ros_cameras` x2.

Evidence lines: `Runtime/core/hardware_discovery/ros.py:30 -> Runtime/core/hardware_discovery/ros.py:_read_proc_hardware`, `Runtime/core/hardware_discovery/ros.py:31 -> Runtime/core/hardware_discovery/ros.py:_read_disk`, `Runtime/core/hardware_discovery/ros.py:32 -> Runtime/core/hardware_discovery/ros.py:_detect_jetson_gpu`, `Runtime/core/hardware_discovery/ros.py:33 -> Runtime/core/hardware_discovery/ros.py:_read_battery`, `Runtime/core/hardware_discovery/ros.py:36 -> Runtime/core/models.py:HardwareInfo`, `Runtime/core/hardware_discovery/ros.py:37 -> Runtime/core/hardware_discovery/ros.py:_read_cpu_vendor`, `Runtime/core/hardware_discovery/ros.py:50 -> Runtime/core/hardware_discovery/ros.py:_detect_ros_cameras`, `Runtime/core/hardware_discovery/ros.py:64 -> Runtime/core/hardware_discovery/ros.py:_read_proc_hardware`.

```mermaid
flowchart LR
  nROSScanner["ROSScanner (L18-116)"]
  n_read_proc_hardware(["_read_proc_hardware() L121"])
  n_read_disk(["_read_disk() L147"])
  n_read_cpu_vendor(["_read_cpu_vendor() L156"])
  n_read_cpu_model(["_read_cpu_model() L167"])
  n_detect_jetson_gpu(["_detect_jetson_gpu() L178"])
  n_read_battery(["_read_battery() L200"])
  n_read_network_interfaces(["_read_network_interfaces() L209"])
  n_detect_ros_cameras(["_detect_ros_cameras() L217"])
  nROSScanner_scan -.->|"_read_proc_hardware"| t_n_read_proc_hardware_read_proc_hardware["_read_proc_hardware @Runtime/core/hardware_discovery/ros.py"]
  nROSScanner_scan -.->|"_read_disk"| t_n_read_disk_read_disk["_read_disk @Runtime/core/hardware_discovery/ros.py"]
  nROSScanner_scan -.->|"_detect_jetson_gpu"| t_n_detect_jetson_gpu_detect_jetson_gpu["_detect_jetson_gpu @Runtime/core/hardware_discovery/ros.py"]
  nROSScanner_scan -.->|"_read_battery"| t_n_read_battery_read_battery["_read_battery @Runtime/core/hardware_discovery/ros.py"]
  nROSScanner_scan -.->|"HardwareInfo"| t_nHardwareInfoHardwareInfo["HardwareInfo @Runtime/core/models.py"]
  nROSScanner_scan -.->|"_read_cpu_vendor"| t_n_read_cpu_vendor_read_cpu_vendor["_read_cpu_vendor @Runtime/core/hardware_discovery/ros.py"]
  nROSScanner_scan -.->|"_detect_ros_cameras"| t_n_detect_ros_cameras_detect_ros_cameras["_detect_ros_cameras @Runtime/core/hardware_discovery/ros.py"]
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_30____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_31____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_32____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_33____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_37____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_50____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_64____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_65____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_66____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_67____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_71____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_84____["ROSScanner.scan"] --> nRuntime_core_hardware_discovery_ros_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ROSScanner.scan` L30 -> `_read_proc_hardware` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L31 -> `_read_disk` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L32 -> `_detect_jetson_gpu` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L33 -> `_read_battery` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L36 -> `HardwareInfo` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L37 -> `_read_cpu_vendor` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L50 -> `_detect_ros_cameras` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L64 -> `_read_proc_hardware` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L65 -> `_read_disk` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L66 -> `_detect_jetson_gpu` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L67 -> `_read_battery` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L70 -> `HardwareInfo` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L71 -> `_read_cpu_vendor` [CALL/CONDITIONAL]
1. `ROSScanner.scan` L84 -> `_detect_ros_cameras` [CALL/CONDITIONAL]

Error path: 15 handler(s) degrade silently (lines 59, 91, 130, 142, 152, 162, 173, 195, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ROSScanner — Real ROS (Robot Operating System) hardware discovery.  Discovery Priority: 1*.
- [INFERRED] Class-level contract: *ROS node environment hardware scanner — reads real hardware via rospy or Linux /proc.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 15 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 15 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x10** at Runtime/core/hardware_discovery/ros.py:59, 91, 142, 152, 162, 173 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x4** at Runtime/core/hardware_discovery/ros.py:130, 162, 173, 195 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x1** at Runtime/core/hardware_discovery/ros.py:222 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x10 @ 59,91,142,152,162,173,195,205,213,222); SILENT_EXCEPT_PASS(x4 @ 130,162,173,195); SWALLOWED_RETURN_DEFAULT(x1 @ 222).
- Dead callables in this file: `ROSScanner.scan` L21, `_read_cpu_model` L167, `_read_network_interfaces` L209.
- 14 conditional wire(s) fire only under feature/config guards: _read_proc_hardware, _read_disk, _detect_jetson_gpu, _read_battery, HardwareInfo.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/hardware_discovery/windows.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/hardware_discovery/windows.py:1-321` (verified length 321 lines, 13033 bytes).
- Classes: `WindowsHardwareScanner` L14-321 (bases: BaseHardwareScanner, 11 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 11.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/hardware_discovery/windows.py` x10 (e.g. `WindowsHardwareScanner._get_cpu_details`); `Runtime/core/hardware_discovery/__init__.py` x1 (e.g. `WindowsHardwareScanner`).

Outgoing callees/channels: `CALL WindowsHardwareScanner._get_cpu_details` x1; `CALL WindowsHardwareScanner._get_ram_total` x1; `CALL WindowsHardwareScanner._get_disk_space` x1; `CALL WindowsHardwareScanner._get_gpu_details` x1; `CALL WindowsHardwareScanner._get_battery_status` x1; `CALL WindowsHardwareScanner._get_usb_devices` x1; `CALL WindowsHardwareScanner._get_camera_count` x1; `CALL WindowsHardwareScanner._get_audio_device_counts` x1; `CALL WindowsHardwareScanner._get_bluetooth_status` x1; `CALL WindowsHardwareScanner._get_touch_screen_status` x1; `CALL HardwareInfo` x1.

Evidence lines: `Runtime/core/hardware_discovery/windows.py:21 -> Runtime/core/hardware_discovery/windows.py:WindowsHardwareScanner._get_cpu_details`, `Runtime/core/hardware_discovery/windows.py:26 -> Runtime/core/hardware_discovery/windows.py:WindowsHardwareScanner._get_ram_total`, `Runtime/core/hardware_discovery/windows.py:36 -> Runtime/core/hardware_discovery/windows.py:WindowsHardwareScanner._get_disk_space`, `Runtime/core/hardware_discovery/windows.py:39 -> Runtime/core/hardware_discovery/windows.py:WindowsHardwareScanner._get_gpu_details`, `Runtime/core/hardware_discovery/windows.py:42 -> Runtime/core/hardware_discovery/windows.py:WindowsHardwareScanner._get_battery_status`, `Runtime/core/hardware_discovery/windows.py:45 -> Runtime/core/hardware_discovery/windows.py:WindowsHardwareScanner._get_usb_devices`, `Runtime/core/hardware_discovery/windows.py:48 -> Runtime/core/hardware_discovery/windows.py:WindowsHardwareScanner._get_camera_count`, `Runtime/core/hardware_discovery/windows.py:49 -> Runtime/core/hardware_discovery/windows.py:WindowsHardwareScanner._get_audio_device_counts`.

```mermaid
flowchart LR
  nWindowsHardwareScanner["WindowsHardwareScanner (L14-321)"]
  nWindowsHardwareScanner_scan -->|"_get_cpu_details"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_cpu_detail["WindowsHardwareScanner._get_cpu_details @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"_get_ram_total"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_ram_total["WindowsHardwareScanner._get_ram_total @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"_get_disk_space"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_disk_space["WindowsHardwareScanner._get_disk_space @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"_get_gpu_details"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_gpu_detail["WindowsHardwareScanner._get_gpu_details @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"_get_battery_status"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_battery_st["WindowsHardwareScanner._get_battery_status @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"_get_usb_devices"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_usb_device["WindowsHardwareScanner._get_usb_devices @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"_get_camera_count"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_camera_cou["WindowsHardwareScanner._get_camera_count @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"_get_audio_device_counts"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_audio_devi["WindowsHardwareScanner._get_audio_device_counts @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"_get_bluetooth_status"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_bluetooth_["WindowsHardwareScanner._get_bluetooth_status @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"_get_touch_screen_status"| t_nWindowsHardwareScannerWindowsHardwareScanner__get_touch_scre["WindowsHardwareScanner._get_touch_screen_status @Runtime/core/hardware_discovery/windows.py"]
  nWindowsHardwareScanner_scan -->|"HardwareInfo"| t_nHardwareInfoHardwareInfo["HardwareInfo @Runtime/core/models.py"]
  i_nHardwareDiscoveryManager_get_scannerRuntime_core_hardware_di["HardwareDiscoveryManager.get_scanner"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
  i_nWindowsHardwareScanner_scanRuntime_core_hardware_discovery_w["WindowsHardwareScanner.scan"] --> nRuntime_core_hardware_discovery_windows_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `WindowsHardwareScanner.scan` L21 -> `WindowsHardwareScanner._get_cpu_details` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L26 -> `WindowsHardwareScanner._get_ram_total` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L36 -> `WindowsHardwareScanner._get_disk_space` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L39 -> `WindowsHardwareScanner._get_gpu_details` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L42 -> `WindowsHardwareScanner._get_battery_status` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L45 -> `WindowsHardwareScanner._get_usb_devices` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L48 -> `WindowsHardwareScanner._get_camera_count` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L49 -> `WindowsHardwareScanner._get_audio_device_counts` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L52 -> `WindowsHardwareScanner._get_bluetooth_status` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L55 -> `WindowsHardwareScanner._get_touch_screen_status` [CALL/LIVE_WIRED]
1. `WindowsHardwareScanner.scan` L57 -> `HardwareInfo` [CALL/LIVE_WIRED]

Error path: 26 handler(s) degrade silently (lines 32, 89, 100, 111, 125, 138, 159, 170, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Windows-specific hardware discovery scanner using Registry, WMIC, and fallback shell commands.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 26 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 11 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x16** at Runtime/core/hardware_discovery/windows.py:89, 125, 111, 138, 159, 182 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SHELL_TRUE x12** at Runtime/core/hardware_discovery/windows.py:108, 114, 150, 167, 173, 207 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))
- **SILENT_EXCEPT_PASS x10** at Runtime/core/hardware_discovery/windows.py:32, 100, 159, 199, 224, 248 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x16 @ 89,125,111,138,159,182,170,224,210,248,238,267,276,295,307,319); SHELL_TRUE(x12 @ 108,114,150,167,173,207,213,235,241,259,288,303); SILENT_EXCEPT_PASS(x10 @ 32,100,159,199,224,248,267,295,307,319).
- Dead callables in this file: `WindowsHardwareScanner.scan` L17.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/identity.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/identity.py:1-366` (verified length 366 lines, 13680 bytes).
- Classes: `RuntimeIdentity` L14-28 (bases: object, 0 methods); `PlatformResolver` L31-231 (bases: object, 8 methods); `IdentityHasher` L234-242 (bases: object, 1 methods); `IdentityResolver` L245-256 (bases: object, 1 methods); `IdentityManager` L259-361 (bases: object, 2 methods).
- Module functions: `json_load_helper()` L363.
- Owned state: module-level definitions only (5 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 20, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/identity.py` x8 (e.g. `PlatformResolver._get_windows_uuid`); `Runtime/runtime_verification/test_identity.py` x8 (e.g. `IdentityManager.resolve`); `Runtime/core/bootstrap.py` x1 (e.g. `IdentityManager.resolve`); `Runtime/core/config.py` x1 (e.g. `IdentityManager.salvage_installation_id`); `Runtime/core/device_discovery.py` x1 (e.g. `PlatformResolver.detect_virtualization`); `Runtime/core/environment_scanner.py` x1 (e.g. `PlatformResolver.detect_virtualization`).

Outgoing callees/channels: `CALL PlatformResolver._get_windows_uuid` x1; `CALL PlatformResolver._get_linux_uuid` x1; `CALL PlatformResolver._get_macos_uuid` x1; `CALL PlatformResolver._get_mac_address` x1; `CALL PlatformResolver._get_windows_bios_info` x1; `CALL PlatformResolver._get_linux_bios_info` x1; `CALL json_load_helper` x1; `CALL IdentityManager.salvage_installation_id` x1.

Evidence lines: `Runtime/core/identity.py:41 -> Runtime/core/identity.py:PlatformResolver._get_windows_uuid`, `Runtime/core/identity.py:43 -> Runtime/core/identity.py:PlatformResolver._get_linux_uuid`, `Runtime/core/identity.py:45 -> Runtime/core/identity.py:PlatformResolver._get_macos_uuid`, `Runtime/core/identity.py:49 -> Runtime/core/identity.py:PlatformResolver._get_mac_address`, `Runtime/core/identity.py:87 -> Runtime/core/identity.py:PlatformResolver._get_windows_bios_info`, `Runtime/core/identity.py:89 -> Runtime/core/identity.py:PlatformResolver._get_linux_bios_info`, `Runtime/core/identity.py:307 -> Runtime/core/identity.py:json_load_helper`, `Runtime/core/identity.py:312 -> Runtime/core/identity.py:IdentityManager.salvage_installation_id`.

```mermaid
flowchart LR
  nRuntimeIdentity["RuntimeIdentity (L14-28)"]
  nPlatformResolver["PlatformResolver (L31-231)"]
  nIdentityHasher["IdentityHasher (L234-242)"]
  nIdentityResolver["IdentityResolver (L245-256)"]
  nIdentityManager["IdentityManager (L259-361)"]
  njson_load_helper(["json_load_helper() L363"])
  nPlatformResolver_get_system_uuid -->|"_get_windows_uuid"| t_nPlatformResolverPlatformResolver__get_windows_uuid["PlatformResolver._get_windows_uuid @Runtime/core/identity.py"]
  nPlatformResolver_get_system_uuid -->|"_get_linux_uuid"| t_nPlatformResolverPlatformResolver__get_linux_uuid["PlatformResolver._get_linux_uuid @Runtime/core/identity.py"]
  nPlatformResolver_get_system_uuid -->|"_get_macos_uuid"| t_nPlatformResolverPlatformResolver__get_macos_uuid["PlatformResolver._get_macos_uuid @Runtime/core/identity.py"]
  nPlatformResolver_get_system_uuid -->|"_get_mac_address"| t_nPlatformResolverPlatformResolver__get_mac_address["PlatformResolver._get_mac_address @Runtime/core/identity.py"]
  nPlatformResolver_detect_virtualization -->|"_get_windows_bios_info"| t_nPlatformResolverPlatformResolver__get_windows_bios_info["PlatformResolver._get_windows_bios_info @Runtime/core/identity.py"]
  nPlatformResolver_detect_virtualization -->|"_get_linux_bios_info"| t_nPlatformResolverPlatformResolver__get_linux_bios_info["PlatformResolver._get_linux_bios_info @Runtime/core/identity.py"]
  nIdentityManager_resolve -.->|"json_load_helper"| t_njson_load_helperjson_load_helper["json_load_helper @Runtime/core/identity.py"]
  nIdentityManager_resolve -.->|"salvage_installation_id"| t_nIdentityManagerIdentityManager_salvage_installation_id["IdentityManager.salvage_installation_id @Runtime/core/identity.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_81____Runtime_cor["bootstrap_runtime"] --> nRuntime_core_identity_py
  i_nload_configurationRuntime_core_config_py_63____Runtime_core_["load_configuration"] --> nRuntime_core_identity_py
  i_nDeviceResolver_resolveRuntime_core_device_discovery_py_35___["DeviceResolver.resolve"] --> nRuntime_core_identity_py
  i_nEnvironmentScanner_scanRuntime_core_environment_scanner_py_1["EnvironmentScanner.scan"] --> nRuntime_core_identity_py
  i_nPlatformResolver_get_system_uuidRuntime_core_identity_py_41_["PlatformResolver.get_system_uuid"] --> nRuntime_core_identity_py
  i_nPlatformResolver_get_system_uuidRuntime_core_identity_py_43_["PlatformResolver.get_system_uuid"] --> nRuntime_core_identity_py
  i_nPlatformResolver_get_system_uuidRuntime_core_identity_py_45_["PlatformResolver.get_system_uuid"] --> nRuntime_core_identity_py
  i_nPlatformResolver_get_system_uuidRuntime_core_identity_py_49_["PlatformResolver.get_system_uuid"] --> nRuntime_core_identity_py
  i_nPlatformResolver_detect_virtualizationRuntime_core_identity_["PlatformResolver.detect_virtualization"] --> nRuntime_core_identity_py
  i_nPlatformResolver_detect_virtualizationRuntime_core_identity_["PlatformResolver.detect_virtualization"] --> nRuntime_core_identity_py
  i_nIdentityManager_resolveRuntime_core_identity_py_307____Runti["IdentityManager.resolve"] --> nRuntime_core_identity_py
  i_nIdentityManager_resolveRuntime_core_identity_py_312____Runti["IdentityManager.resolve"] --> nRuntime_core_identity_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PlatformResolver.get_system_uuid` L41 -> `PlatformResolver._get_windows_uuid` [CALL/LIVE_WIRED]
1. `PlatformResolver.get_system_uuid` L43 -> `PlatformResolver._get_linux_uuid` [CALL/LIVE_WIRED]
1. `PlatformResolver.get_system_uuid` L45 -> `PlatformResolver._get_macos_uuid` [CALL/LIVE_WIRED]
1. `PlatformResolver.get_system_uuid` L49 -> `PlatformResolver._get_mac_address` [CALL/LIVE_WIRED]
1. `PlatformResolver.detect_virtualization` L87 -> `PlatformResolver._get_windows_bios_info` [CALL/LIVE_WIRED]
1. `PlatformResolver.detect_virtualization` L89 -> `PlatformResolver._get_linux_bios_info` [CALL/LIVE_WIRED]
1. `IdentityManager.resolve` L307 -> `json_load_helper` [CALL/CONDITIONAL]
1. `IdentityManager.resolve` L312 -> `IdentityManager.salvage_installation_id` [CALL/CONDITIONAL]

Error path: 32 handler(s) degrade silently (lines 67, 78, 117, 130, 138, 153, 162, 178, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Frozen, immutable data container for Runtime Identifiers.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 32 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 8 verified out-edge(s) and 20 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x17** at Runtime/core/identity.py:67, 78, 117, 130, 138, 162 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x14** at Runtime/core/identity.py:67, 78, 117, 130, 138, 162 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SHELL_TRUE x1** at Runtime/core/identity.py:172 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))
- **SWALLOWED_RETURN_DEFAULT x1** at Runtime/core/identity.py:191 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x17 @ 67,78,117,130,138,162,153,178,191,210,204,208,223,229,278,310,352); SILENT_EXCEPT_PASS(x14 @ 67,78,117,130,138,162,153,178,210,204,208,223,229,349); SHELL_TRUE(x1 @ 172); SWALLOWED_RETURN_DEFAULT(x1 @ 191).
- Dead callables in this file: `PlatformResolver.get_system_uuid` L35, `IdentityHasher.hash_device_id` L238.
- 2 conditional wire(s) fire only under feature/config guards: json_load_helper, IdentityManager.salvage_installation_id.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/models.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/models.py:1-125` (verified length 125 lines, 3880 bytes).
- Classes: `BootStage` L5-24 (bases: Enum, 0 methods); `BootStageResult` L27-35 (bases: object, 0 methods); `DeviceInfo` L38-44 (bases: object, 0 methods); `HardwareInfo` L47-68 (bases: object, 0 methods); `CapabilityInfo` L71-86 (bases: object, 0 methods); `ResourceSnapshot` L89-97 (bases: object, 0 methods); `HealthSnapshot` L100-109 (bases: object, 0 methods); `DeviceSnapshot` L112-117 (bases: object, 0 methods); `DriverMatchResult` L120-125 (bases: object, 0 methods).
- Owned state: module-level definitions only (9 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 36, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/registry/capability_registry.py` x17 (e.g. `CapabilityInfo`); `Runtime/core/hardware_discovery/android.py` x3 (e.g. `HardwareInfo`); `Runtime/core/hardware_discovery/ros.py` x3 (e.g. `HardwareInfo`); `Runtime/core/driver_resolver.py` x2 (e.g. `DriverMatchResult`); `Runtime/core/bootstrap.py` x1 (e.g. `BootStageResult`); `Runtime/core/device_discovery.py` x1 (e.g. `DeviceInfo`); `Runtime/core/hardware_discovery/__init__.py` x1 (e.g. `HardwareInfo`); `Runtime/core/hardware_discovery/docker.py` x1 (e.g. `HardwareInfo`); `Runtime/core/hardware_discovery/linux.py` x1 (e.g. `HardwareInfo`); `Runtime/core/hardware_discovery/macos.py` x1 (e.g. `HardwareInfo`).

```mermaid
flowchart LR
  nBootStage["BootStage (L5-24)"]
  nBootStageResult["BootStageResult (L27-35)"]
  nDeviceInfo["DeviceInfo (L38-44)"]
  nHardwareInfo["HardwareInfo (L47-68)"]
  nCapabilityInfo["CapabilityInfo (L71-86)"]
  nResourceSnapshot["ResourceSnapshot (L89-97)"]
  nHealthSnapshot["HealthSnapshot (L100-109)"]
  nDeviceSnapshot["DeviceSnapshot (L112-117)"]
  nDriverMatchResult["DriverMatchResult (L120-125)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_652____Runtime_co["bootstrap_runtime"] --> nRuntime_core_models_py
  i_nDeviceResolver_resolveRuntime_core_device_discovery_py_39___["DeviceResolver.resolve"] --> nRuntime_core_models_py
  i_nDriverResolver_resolve_driverRuntime_core_driver_resolver_py["DriverResolver.resolve_driver"] --> nRuntime_core_models_py
  i_nDriverResolver_resolve_driverRuntime_core_driver_resolver_py["DriverResolver.resolve_driver"] --> nRuntime_core_models_py
  i_nGenericFallbackScanner_scanRuntime_core_hardware_discovery__["GenericFallbackScanner.scan"] --> nRuntime_core_models_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_models_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_models_py
  i_nAndroidScanner_scanRuntime_core_hardware_discovery_android_p["AndroidScanner.scan"] --> nRuntime_core_models_py
  i_nDockerScanner_scanRuntime_core_hardware_discovery_docker_py_["DockerScanner.scan"] --> nRuntime_core_models_py
  i_nLinuxHardwareScanner_scanRuntime_core_hardware_discovery_lin["LinuxHardwareScanner.scan"] --> nRuntime_core_models_py
  i_nMacOSHardwareScanner_scanRuntime_core_hardware_discovery_mac["MacOSHardwareScanner.scan"] --> nRuntime_core_models_py
  i_nROSScanner_scanRuntime_core_hardware_discovery_ros_py_36____["ROSScanner.scan"] --> nRuntime_core_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 36 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **STUB_MARKER x1** at Runtime/core/models.py:29 — explicit stub/placeholder marker in source (03 §4.3 (incomplete implementation on a live path))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: STUB_MARKER(x1 @ 29).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/profile_resolver.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/profile_resolver.py:1-91` (verified length 91 lines, 3815 bytes).
- Classes: `ProfileResolver` L7-91 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/bootstrap.py` x1 (e.g. `ProfileResolver.resolve`); `Runtime/core/device_manager.py` x1 (e.g. `ProfileResolver.resolve`).

```mermaid
flowchart LR
  nProfileResolver["ProfileResolver (L7-91)"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_236____Runtime_co["bootstrap_runtime"] --> nRuntime_core_profile_resolver_py
  i_nDeviceManager_bootstrap_all_available_devicesRuntime_core_de["DeviceManager.bootstrap_all_available_devices"] --> nRuntime_core_profile_resolver_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Resolves target platform profiles based on DeviceInfo and CapabilityInfo mappings.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/registry/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/registry/__init__.py:1-1` (verified length 1 lines, 29 bytes).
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

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/core/registry/base_registry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/registry/base_registry.py:1-103` (verified length 103 lines, 4018 bytes).
- Classes: `BaseRegistry` L9-103 (bases: object, 11 methods).
- Owned state: instance attributes `BaseRegistry._lock` L13, `BaseRegistry._data` L14, `BaseRegistry._transaction_backup` L15, `BaseRegistry._in_transaction` L16, `BaseRegistry.registry_version` L19, `BaseRegistry.created_at` L20, `BaseRegistry.updated_at` L21
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/registry/base_registry.py` x3 (e.g. `BaseRegistry.begin_transaction`).

Outgoing callees/channels: `CALL BaseRegistry.begin_transaction` x1; `CALL BaseRegistry.commit` x1; `CALL BaseRegistry.rollback` x1.

Evidence lines: `Runtime/core/registry/base_registry.py:97 -> Runtime/core/registry/base_registry.py:BaseRegistry.begin_transaction`, `Runtime/core/registry/base_registry.py:100 -> Runtime/core/registry/base_registry.py:BaseRegistry.commit`, `Runtime/core/registry/base_registry.py:102 -> Runtime/core/registry/base_registry.py:BaseRegistry.rollback`.

```mermaid
flowchart LR
  nBaseRegistry["BaseRegistry (L9-103)"]
  nBaseRegistry_transaction -->|"begin_transaction"| t_nBaseRegistryBaseRegistry_begin_transaction["BaseRegistry.begin_transaction @Runtime/core/registry/base_registry.py"]
  nBaseRegistry_transaction -.->|"commit"| t_nBaseRegistryBaseRegistry_commit["BaseRegistry.commit @Runtime/core/registry/base_registry.py"]
  nBaseRegistry_transaction -.->|"rollback"| t_nBaseRegistryBaseRegistry_rollback["BaseRegistry.rollback @Runtime/core/registry/base_registry.py"]
  i_nBaseRegistry_transactionRuntime_core_registry_base_registry_["BaseRegistry.transaction"] --> nRuntime_core_registry_base_registry_py
  i_nBaseRegistry_transactionRuntime_core_registry_base_registry_["BaseRegistry.transaction"] --> nRuntime_core_registry_base_registry_py
  i_nBaseRegistry_transactionRuntime_core_registry_base_registry_["BaseRegistry.transaction"] --> nRuntime_core_registry_base_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BaseRegistry.transaction` L97 -> `BaseRegistry.begin_transaction` [CALL/LIVE_WIRED]
1. `BaseRegistry.transaction` L100 -> `BaseRegistry.commit` [CALL/CONDITIONAL]
1. `BaseRegistry.transaction` L102 -> `BaseRegistry.rollback` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 101)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base class providing thread-safe dictionary registries, versioning, and transaction support.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/core/registry/base_registry.py:101 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 101).
- Dead callables in this file: `BaseRegistry.register` L23, `BaseRegistry.get` L30, `BaseRegistry.remove` L35, `BaseRegistry.list_all` L45, `BaseRegistry.clear` L50, `BaseRegistry.get_snapshot` L57, `BaseRegistry.transaction` L95.
- 2 conditional wire(s) fire only under feature/config guards: BaseRegistry.commit, BaseRegistry.rollback.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/registry/capability_registry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/registry/capability_registry.py:1-454` (verified length 454 lines, 16820 bytes).
- Classes: `CapabilityRegistry` L13-24 (bases: BaseRegistry, 3 methods); `CapabilityBuilder` L27-361 (bases: object, 2 methods); `CapabilityQuery` L373-378 (bases: object, 0 methods); `CapabilityResolution` L382-389 (bases: object, 0 methods); `CapabilityResolver` L392-453 (bases: object, 1 methods).
- Module functions: `sys_platform_is_desktop()` L364.
- Owned state: module-level definitions only (5 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 22.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/registry/capability_registry.py` x4 (e.g. `sys_platform_is_desktop`); `Runtime/core/context.py` x2 (e.g. `CapabilityRegistry.__init__`); `systems/executive/executive.py` x1 (e.g. `CapabilityRegistry.__init__`); `Runtime/core/bootstrap.py` x1 (e.g. `CapabilityBuilder.build`); `Runtime/core/device_manager.py` x1 (e.g. `CapabilityBuilder.build`); `Runtime/organs/manipulator/actuators/actuator_manager.py` x1 (e.g. `CapabilityRegistry.__init__`); `Runtime/tools/manipulator_forensic_engine.py` x1 (e.g. `CapabilityRegistry.__init__`).

Outgoing callees/channels: `CALL CapabilityInfo` x17; `CALL sys_platform_is_desktop` x3; `CALL CapabilityBuilder._merge_plugin_capabilities` x1; `CALL RuntimeContext.get_instance` x1.

Evidence lines: `Runtime/core/registry/capability_registry.py:41 -> Runtime/core/models.py:CapabilityInfo`, `Runtime/core/registry/capability_registry.py:60 -> Runtime/core/models.py:CapabilityInfo`, `Runtime/core/registry/capability_registry.py:76 -> Runtime/core/models.py:CapabilityInfo`, `Runtime/core/registry/capability_registry.py:95 -> Runtime/core/models.py:CapabilityInfo`, `Runtime/core/registry/capability_registry.py:114 -> Runtime/core/models.py:CapabilityInfo`, `Runtime/core/registry/capability_registry.py:133 -> Runtime/core/models.py:CapabilityInfo`, `Runtime/core/registry/capability_registry.py:150 -> Runtime/core/models.py:CapabilityInfo`, `Runtime/core/registry/capability_registry.py:167 -> Runtime/core/models.py:CapabilityInfo`.

```mermaid
flowchart LR
  nCapabilityRegistry["CapabilityRegistry (L13-24)"]
  nCapabilityBuilder["CapabilityBuilder (L27-361)"]
  nCapabilityQuery["CapabilityQuery (L373-378)"]
  nCapabilityResolution["CapabilityResolution (L382-389)"]
  nCapabilityResolver["CapabilityResolver (L392-453)"]
  nsys_platform_is_desktop(["sys_platform_is_desktop() L364"])
  nCapabilityBuilder_build -->|"CapabilityInfo"| t_nCapabilityInfoCapabilityInfo["CapabilityInfo @Runtime/core/models.py"]
  nCapabilityBuilder_build -->|"sys_platform_is_desktop"| t_nsys_platform_is_desktopsys_platform_is_desktop["sys_platform_is_desktop @Runtime/core/registry/capability_registry.py"]
  nCapabilityBuilder_build -->|"_merge_plugin_capabilities"| t_nCapabilityBuilderCapabilityBuilder__merge_plugin_capabilitie["CapabilityBuilder._merge_plugin_capabilities @Runtime/core/registry/capability_registry.py"]
  nCapabilityResolver_resolve -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  i_nExecutive___init__systems_executive_executive_py_335____Runt["Executive.__init__"] --> nRuntime_core_registry_capability_registry_py
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_222____Runtime_co["bootstrap_runtime"] --> nRuntime_core_registry_capability_registry_py
  i_nRuntimeContext___init__Runtime_core_context_py_97____Runtime["RuntimeContext.__init__"] --> nRuntime_core_registry_capability_registry_py
  i_nRuntimeContext___init__Runtime_core_context_py_97____Runtime["RuntimeContext.__init__"] --> nRuntime_core_registry_capability_registry_py
  i_nDeviceManager_bootstrap_all_available_devicesRuntime_core_de["DeviceManager.bootstrap_all_available_devices"] --> nRuntime_core_registry_capability_registry_py
  i_nCapabilityBuilder_buildRuntime_core_registry_capability_regi["CapabilityBuilder.build"] --> nRuntime_core_registry_capability_registry_py
  i_nCapabilityBuilder_buildRuntime_core_registry_capability_regi["CapabilityBuilder.build"] --> nRuntime_core_registry_capability_registry_py
  i_nCapabilityBuilder_buildRuntime_core_registry_capability_regi["CapabilityBuilder.build"] --> nRuntime_core_registry_capability_registry_py
  i_nCapabilityBuilder_buildRuntime_core_registry_capability_regi["CapabilityBuilder.build"] --> nRuntime_core_registry_capability_registry_py
  i_nActuatorManager___init__Runtime_organs_manipulator_actuators["ActuatorManager.__init__"] --> nRuntime_core_registry_capability_registry_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_core_registry_capability_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CapabilityBuilder.build` L41 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L60 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L76 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L95 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L114 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L133 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L150 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L167 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L183 -> `sys_platform_is_desktop` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L184 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L200 -> `CapabilityInfo` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L202 -> `sys_platform_is_desktop` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L203 -> `sys_platform_is_desktop` [CALL/LIVE_WIRED]
1. `CapabilityBuilder.build` L216 -> `CapabilityInfo` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 360)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe index of device capability info maps.*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 22 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/core/registry/capability_registry.py:360 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 360).
- Dead callables in this file: `CapabilityRegistry.get_capability` L19, `CapabilityRegistry.get_capabilities_proxy` L22, `CapabilityResolver.resolve` L423.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/registry/device_registry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/registry/device_registry.py:1-67` (verified length 67 lines, 2692 bytes).
- Classes: `DeviceRegistry` L10-67 (bases: BaseRegistry, 12 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/context.py` x3 (e.g. `DeviceRegistry`).

```mermaid
flowchart LR
  nDeviceRegistry["DeviceRegistry (L10-67)"]
  i_nRuntimeContext___init__Runtime_core_context_py_93____Runtime["RuntimeContext.__init__"] --> nRuntime_core_registry_device_registry_py
  i_nRuntimeContext_active_devicesRuntime_core_context_py_160____["RuntimeContext.active_devices"] --> nRuntime_core_registry_device_registry_py
  i_nRuntimeContext_reset_contextRuntime_core_context_py_317____R["RuntimeContext.reset_context"] --> nRuntime_core_registry_device_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe index of registered Device structures (SSoT).*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DeviceRegistry.register_device` L13, `DeviceRegistry.unregister_device` L17, `DeviceRegistry.get_device` L21, `DeviceRegistry.list_devices` L25, `DeviceRegistry.find_by_type` L35, `DeviceRegistry.find_by_vendor` L39, `DeviceRegistry.find_by_health` L43, `DeviceRegistry.find_by_driver` L47, `DeviceRegistry.find_by_capability` L51, `DeviceRegistry.find_by_hardware_id` L55.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 11 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/registry/driver_registry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/registry/driver_registry.py:1-42` (verified length 42 lines, 1698 bytes).
- Classes: `DriverRegistry` L10-42 (bases: BaseRegistry, 7 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/context.py` x2 (e.g. `DriverRegistry`); `Runtime/core/driver_resolver.py` x1 (e.g. `DriverRegistry.list_drivers`).

```mermaid
flowchart LR
  nDriverRegistry["DriverRegistry (L10-42)"]
  i_nRuntimeContext___init__Runtime_core_context_py_94____Runtime["RuntimeContext.__init__"] --> nRuntime_core_registry_driver_registry_py
  i_nRuntimeContext_reset_contextRuntime_core_context_py_318____R["RuntimeContext.reset_context"] --> nRuntime_core_registry_driver_registry_py
  i_nDriverResolver_resolve_driverRuntime_core_driver_resolver_py["DriverResolver.resolve_driver"] --> nRuntime_core_registry_driver_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe index of registered Driver configurations.*.
- [INFERRED] The file is a Runtime module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DriverRegistry.register_driver` L13, `DriverRegistry.unregister_driver` L17, `DriverRegistry.get_driver` L21, `DriverRegistry.get_drivers_proxy` L29, `DriverRegistry.find_by_supported_type` L34, `DriverRegistry.find_by_state` L39.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 6 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/registry/profile_registry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/registry/profile_registry.py:1-13` (verified length 13 lines, 464 bytes).
- Classes: `ProfileRegistry` L6-13 (bases: BaseRegistry, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/context.py` x2 (e.g. `ProfileRegistry`).

```mermaid
flowchart LR
  nProfileRegistry["ProfileRegistry (L6-13)"]
  i_nRuntimeContext___init__Runtime_core_context_py_95____Runtime["RuntimeContext.__init__"] --> nRuntime_core_registry_profile_registry_py
  i_nRuntimeContext_reset_contextRuntime_core_context_py_319____R["RuntimeContext.reset_context"] --> nRuntime_core_registry_profile_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Registry representing active and supported host target profiles.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ProfileRegistry.register_profile` L9, `ProfileRegistry.get_profile` L12.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/core/resource_monitor.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/resource_monitor.py:1-124` (verified length 124 lines, 4706 bytes).
- Classes: `ResourceMonitor` L14-124 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: SLEEP
- In-edges: 8, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/service.py` x2 (e.g. `ResourceMonitor.start_background_monitor`); `Runtime/core/bootstrap.py` x1 (e.g. `ResourceMonitor.take_snapshot`); `Runtime/core/resource_monitor.py` x1 (e.g. `ResourceMonitor.take_snapshot`); `Runtime/connector/runtime_connector_bridge.py` x1 (e.g. `ResourceMonitor.take_snapshot`); `Runtime/services/telemetry.py` x1 (e.g. `ResourceMonitor.take_snapshot`); `Runtime/tools/runtime_forensic_engine.py` x1 (e.g. `ResourceMonitor.take_snapshot`); `Connector/connector_event_bus.py` x1 (e.g. `ResourceMonitor.take_snapshot`).

Outgoing callees/channels: `CALL ResourceSnapshot` x1; `THREAD_START Thread.start` x1; `CALL RuntimeContext.get_instance` x1; `CALL ResourceMonitor.take_snapshot` x1.

Evidence lines: `Runtime/core/resource_monitor.py:71 -> Runtime/core/models.py:ResourceSnapshot`, `Runtime/core/resource_monitor.py:94 -> external:Thread.start`, `Runtime/core/resource_monitor.py:109 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/core/resource_monitor.py:113 -> Runtime/core/resource_monitor.py:ResourceMonitor.take_snapshot`.

```mermaid
flowchart LR
  nResourceMonitor["ResourceMonitor (L14-124)"]
  nResourceMonitor_take_snapshot -->|"ResourceSnapshot"| t_nResourceSnapshotResourceSnapshot["ResourceSnapshot @Runtime/core/models.py"]
  nResourceMonitor_start_background_monitor -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nResourceMonitor__monitor_loop -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nResourceMonitor__monitor_loop -.->|"take_snapshot"| t_nResourceMonitorResourceMonitor_take_snapshot["ResourceMonitor.take_snapshot @Runtime/core/resource_monitor.py"]
  i_nbootstrap_runtimeRuntime_core_bootstrap_py_139____Runtime_co["bootstrap_runtime"] --> nRuntime_core_resource_monitor_py
  i_nResourceMonitor__monitor_loopRuntime_core_resource_monitor_p["ResourceMonitor._monitor_loop"] --> nRuntime_core_resource_monitor_py
  i_nstart_daemonRuntime_core_service_py_255____Runtime_core_reso["start_daemon"] --> nRuntime_core_resource_monitor_py
  i_nshutdown_daemonRuntime_core_service_py_282____Runtime_core_r["shutdown_daemon"] --> nRuntime_core_resource_monitor_py
  i_nRuntimeConnectorBridge__passive_loopRuntime_connector_runtim["RuntimeConnectorBridge._passive_loop"] --> nRuntime_core_resource_monitor_py
  i_nTelemetryService_compile_telemetry_payloadRuntime_services_t["TelemetryService.compile_telemetry_payload"] --> nRuntime_core_resource_monitor_py
  i_nRuntimeForensicEngine__verify_p7_services_and_telemetryRunti["RuntimeForensicEngine._verify_p7_services_and_telemetry"] --> nRuntime_core_resource_monitor_py
  i_nConnectorStreamBridge__passive_loopConnector_connector_event["ConnectorStreamBridge._passive_loop"] --> nRuntime_core_resource_monitor_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ResourceMonitor.take_snapshot` L71 -> `ResourceSnapshot` [CALL/LIVE_WIRED]
1. `ResourceMonitor.start_background_monitor` L94 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `ResourceMonitor._monitor_loop` L109 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `ResourceMonitor._monitor_loop` L113 -> `ResourceMonitor.take_snapshot` [CALL/CONDITIONAL]

Error path: 4 handler(s) degrade silently (lines 55, 68, 116)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages periodic background resource scans and live snapshot updates.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/core/resource_monitor.py:68, 55, 116 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SHELL_TRUE x1** at Runtime/core/resource_monitor.py:64 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))
- **SLEEP x1** at Runtime/core/resource_monitor.py:124 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **SILENT_EXCEPT_PASS x1** at Runtime/core/resource_monitor.py:55 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 68,55,116); SHELL_TRUE(x1 @ 64); SLEEP(x1 @ 124); SILENT_EXCEPT_PASS(x1 @ 55).
- Dead callables in this file: `ResourceMonitor._monitor_loop` L108.
- 1 conditional wire(s) fire only under feature/config guards: ResourceMonitor.take_snapshot.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/service.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/service.py:1-337` (verified length 337 lines, 12834 bytes).
- Module functions: `get_next_snapshot_version()` L23, `generate_health_snapshot()` L29, `_heartbeat_loop()` L86, `_health_monitor_loop()` L117, `_watchdog_loop()` L148, `_power_state_listener()` L163, `handle_shutdown_signal()` L182, `register_signals()` L193, `start_daemon()` L225, `shutdown_daemon()` L263, `run_service_loop()` L307.
- Owned state: module-level definitions only (0 classes, 11 functions)
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 29.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/service.py` x9 (e.g. `get_next_snapshot_version`).

Outgoing callees/channels: `CALL RuntimeContext.get_instance` x4; `CALL shutdown_daemon` x3; `CALL generate_health_snapshot` x2; `CALL get_next_snapshot_version` x1; `CALL HealthSnapshot` x1; `CALL TelemetryService.__init__` x1; `CALL TelemetryService` x1; `CALL TelemetryService.dispatch_telemetry` x1; `CALL RecoverySequence.__init__` x1; `CALL RecoverySequence` x1; `CALL RecoverySequence.trigger_escalation` x1; `CALL handle_shutdown_signal` x1.

Evidence lines: `Runtime/core/service.py:72 -> Runtime/core/service.py:get_next_snapshot_version`, `Runtime/core/service.py:74 -> Runtime/core/models.py:HealthSnapshot`, `Runtime/core/service.py:89 -> Runtime/core/context.py:RuntimeContext.get_instance`, `Runtime/core/service.py:92 -> Runtime/services/telemetry.py:TelemetryService.__init__`, `Runtime/core/service.py:92 -> Runtime/services/telemetry.py:TelemetryService`, `Runtime/core/service.py:95 -> Runtime/core/service.py:generate_health_snapshot`, `Runtime/core/service.py:99 -> Runtime/services/telemetry.py:TelemetryService.dispatch_telemetry`, `Runtime/core/service.py:123 -> Runtime/core/service.py:generate_health_snapshot`.

```mermaid
flowchart LR
  nget_next_snapshot_version(["get_next_snapshot_version() L23"])
  ngenerate_health_snapshot(["generate_health_snapshot() L29"])
  n_heartbeat_loop(["_heartbeat_loop() L86"])
  n_health_monitor_loop(["_health_monitor_loop() L117"])
  n_watchdog_loop(["_watchdog_loop() L148"])
  n_power_state_listener(["_power_state_listener() L163"])
  nhandle_shutdown_signal(["handle_shutdown_signal() L182"])
  nregister_signals(["register_signals() L193"])
  nstart_daemon(["start_daemon() L225"])
  nshutdown_daemon(["shutdown_daemon() L263"])
  nrun_service_loop(["run_service_loop() L307"])
  ngenerate_health_snapshot -->|"get_next_snapshot_version"| t_nget_next_snapshot_versionget_next_snapshot_version["get_next_snapshot_version @Runtime/core/service.py"]
  ngenerate_health_snapshot -->|"HealthSnapshot"| t_nHealthSnapshotHealthSnapshot["HealthSnapshot @Runtime/core/models.py"]
  n_heartbeat_loop -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  n_heartbeat_loop -->|"__init__"| t_nTelemetryServiceTelemetryService___init__["TelemetryService.__init__ @Runtime/services/telemetry.py"]
  n_heartbeat_loop -->|"TelemetryService"| t_nTelemetryServiceTelemetryService["TelemetryService @Runtime/services/telemetry.py"]
  n_heartbeat_loop -->|"generate_health_snapshot"| t_ngenerate_health_snapshotgenerate_health_snapshot["generate_health_snapshot @Runtime/core/service.py"]
  n_heartbeat_loop -.->|"dispatch_telemetry"| t_nTelemetryServiceTelemetryService_dispatch_telemetry["TelemetryService.dispatch_telemetry @Runtime/services/telemetry.py"]
  n_health_monitor_loop -.->|"generate_health_snapshot"| t_ngenerate_health_snapshotgenerate_health_snapshot["generate_health_snapshot @Runtime/core/service.py"]
  n_health_monitor_loop -.->|"__init__"| t_nRecoverySequenceRecoverySequence___init__["RecoverySequence.__init__ @Runtime/lifecycle/recovery_sequence.py"]
  n_health_monitor_loop -.->|"RecoverySequence"| t_nRecoverySequenceRecoverySequence["RecoverySequence @Runtime/lifecycle/recovery_sequence.py"]
  n_health_monitor_loop -.->|"trigger_escalation"| t_nRecoverySequenceRecoverySequence_trigger_escalation["RecoverySequence.trigger_escalation @Runtime/lifecycle/recovery_sequence.py"]
  nhandle_shutdown_signal -->|"shutdown_daemon"| t_nshutdown_daemonshutdown_daemon["shutdown_daemon @Runtime/core/service.py"]
  nwindows_ctrl_handler -.->|"handle_shutdown_signal"| t_nhandle_shutdown_signalhandle_shutdown_signal["handle_shutdown_signal @Runtime/core/service.py"]
  nstart_daemon -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nstart_daemon -->|"register_signals"| t_nregister_signalsregister_signals["register_signals @Runtime/core/service.py"]
  nstart_daemon -->|"start_background_monitor"| t_nResourceMonitorResourceMonitor_start_background_monitor["ResourceMonitor.start_background_monitor @Runtime/core/resource_monitor.py"]
  nstart_daemon -->|"start_watcher"| t_nDeviceWatcherDeviceWatcher_start_watcher["DeviceWatcher.start_watcher @Runtime/core/device_watcher.py"]
  nshutdown_daemon -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nshutdown_daemon -.->|"execute_shutdown"| t_nShutdownSequenceShutdownSequence_execute_shutdown["ShutdownSequence.execute_shutdown @Runtime/lifecycle/shutdown_sequence.py"]
  nshutdown_daemon -->|"stop_background_monitor"| t_nResourceMonitorResourceMonitor_stop_background_monitor["ResourceMonitor.stop_background_monitor @Runtime/core/resource_monitor.py"]
  nshutdown_daemon -->|"stop_watcher"| t_nDeviceWatcherDeviceWatcher_stop_watcher["DeviceWatcher.stop_watcher @Runtime/core/device_watcher.py"]
  nshutdown_daemon -.->|"ShutdownError"| t_nShutdownErrorShutdownError["ShutdownError @Runtime/core/exceptions.py"]
  nrun_service_loop -->|"get_instance"| t_nRuntimeContextRuntimeContext_get_instance["RuntimeContext.get_instance @Runtime/core/context.py"]
  nrun_service_loop -.->|"start_daemon"| t_nstart_daemonstart_daemon["start_daemon @Runtime/core/service.py"]
  nrun_service_loop -.->|"__init__"| t_nDiagnosticsServiceDiagnosticsService___init__["DiagnosticsService.__init__ @Runtime/services/diagnostics.py"]
  nrun_service_loop -.->|"DiagnosticsService"| t_nDiagnosticsServiceDiagnosticsService["DiagnosticsService @Runtime/services/diagnostics.py"]
  nrun_service_loop -.->|"compile_diagnostics_report"| t_nDiagnosticsServiceDiagnosticsService_compile_diagnostics_rep["DiagnosticsService.compile_diagnostics_report @Runtime/services/diagnostics.py"]
  nrun_service_loop -.->|"shutdown_daemon"| t_nshutdown_daemonshutdown_daemon["shutdown_daemon @Runtime/core/service.py"]
  i_ngenerate_health_snapshotRuntime_core_service_py_72____Runtim["generate_health_snapshot"] --> ngenerate_health_snapshot
  i_n_heartbeat_loopRuntime_core_service_py_95____Runtime_core_se["_heartbeat_loop"] --> n_heartbeat_loop
  i_n_health_monitor_loopRuntime_core_service_py_123____Runtime_c["_health_monitor_loop"] --> n_health_monitor_loop
  i_nhandle_shutdown_signalRuntime_core_service_py_191____Runtime["handle_shutdown_signal"] --> nhandle_shutdown_signal
  i_nwindows_ctrl_handlerRuntime_core_service_py_216____Runtime_c["windows_ctrl_handler"] --> nRuntime_core_service_py
  i_nstart_daemonRuntime_core_service_py_236____Runtime_core_serv["start_daemon"] --> nstart_daemon
  i_nrun_service_loopRuntime_core_service_py_317____Runtime_core_["run_service_loop"] --> nrun_service_loop
  i_nrun_service_loopRuntime_core_service_py_332____Runtime_core_["run_service_loop"] --> nrun_service_loop
  i_nrun_service_loopRuntime_core_service_py_336____Runtime_core_["run_service_loop"] --> nrun_service_loop
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `generate_health_snapshot` L72 -> `get_next_snapshot_version` [CALL/LIVE_WIRED]
1. `generate_health_snapshot` L74 -> `HealthSnapshot` [CALL/LIVE_WIRED]
1. `_heartbeat_loop` L89 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]
1. `_heartbeat_loop` L92 -> `TelemetryService.__init__` [CALL/LIVE_WIRED]
1. `_heartbeat_loop` L92 -> `TelemetryService` [CALL/LIVE_WIRED]
1. `_heartbeat_loop` L95 -> `generate_health_snapshot` [CALL/LIVE_WIRED]
1. `_heartbeat_loop` L99 -> `TelemetryService.dispatch_telemetry` [CALL/CONDITIONAL]
1. `_health_monitor_loop` L123 -> `generate_health_snapshot` [CALL/CONDITIONAL]
1. `_health_monitor_loop` L137 -> `RecoverySequence.__init__` [CALL/CONDITIONAL]
1. `_health_monitor_loop` L137 -> `RecoverySequence` [CALL/CONDITIONAL]
1. `_health_monitor_loop` L138 -> `RecoverySequence.trigger_escalation` [CALL/CONDITIONAL]
1. `handle_shutdown_signal` L191 -> `shutdown_daemon` [CALL/LIVE_WIRED]
1. `windows_ctrl_handler` L216 -> `handle_shutdown_signal` [CALL/CONDITIONAL]
1. `start_daemon` L227 -> `RuntimeContext.get_instance` [CALL/LIVE_WIRED]

Error path: 13 handler(s) degrade silently (lines 68, 100, 139, 187, 205, 221, 274, 304, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 12 in-scope import(s).
- [INFERRED] Its 13 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 29 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x9** at Runtime/core/service.py:68, 100, 139, 187, 205, 274 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x3** at Runtime/core/service.py:68, 187, 221 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x1** at Runtime/core/service.py:323 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x9 @ 68,100,139,187,205,274,304,323,329); SILENT_EXCEPT_PASS(x3 @ 68,187,221); SWALLOWED_RETURN_DEFAULT(x1 @ 323).
- Dead callables in this file: `_heartbeat_loop` L86, `_health_monitor_loop` L117, `_watchdog_loop` L148, `_power_state_listener` L163, `run_service_loop` L307.
- 13 conditional wire(s) fire only under feature/config guards: TelemetryService.dispatch_telemetry, generate_health_snapshot, RecoverySequence.__init__, RecoverySequence, RecoverySequence.trigger_escalation.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/core/state_machine.py`

### Q1. WHAT IS IT?

- Path: `Runtime/core/state_machine.py:1-34` (verified length 34 lines, 1128 bytes).
- Classes: `RuntimeState` L4-9 (bases: Enum, 0 methods).
- Module functions: `validate_transition()` L11.
- Owned state: module-level definitions only (1 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/core/context.py` x1 (e.g. `validate_transition`); `Runtime/tools/runtime_forensic_engine.py` x1 (e.g. `validate_transition`).

Outgoing callees/channels: `CALL InvalidLifecycleTransitionError` x1.

Evidence lines: `Runtime/core/state_machine.py:32 -> interfaces/system_interfaces.py:InvalidLifecycleTransitionError`.

```mermaid
flowchart LR
  nRuntimeState["RuntimeState (L4-9)"]
  nvalidate_transition(["validate_transition() L11"])
  nvalidate_transition -->|"InvalidLifecycleTransitionError"| t_nInvalidLifecycleTransitionErrorInvalidLifecycleTransitionErr["InvalidLifecycleTransitionError @interfaces/system_interfaces.py"]
  i_nRuntimeContext_set_stateRuntime_core_context_py_294____Runti["RuntimeContext.set_state"] --> nRuntime_core_state_machine_py
  i_nRuntimeForensicEngine__verify_p11_shutdown_and_invariantsRun["RuntimeForensicEngine._verify_p11_shutdown_and_invariants"] --> nRuntime_core_state_machine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `validate_transition` L32 -> `InvalidLifecycleTransitionError` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/__init__.py:1-1` (verified length 1 lines, 49 bytes).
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

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/ear/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/__init__.py:1-12` (verified length 12 lines, 298 bytes).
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
- [INFERRED] The file is a Runtime module wired through 11 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/ear/acoustic_entity_tracker.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/acoustic_entity_tracker.py:1-285` (verified length 285 lines, 14958 bytes).
- Classes: `AcousticEntityTracker` L11-285 (bases: IAcousticEntityTracker, 4 methods).
- Owned state: instance attributes `AcousticEntityTracker.config` L19, `AcousticEntityTracker.active_tracks` L20, `AcousticEntityTracker.last_update_times` L21, `AcousticEntityTracker.decay_constant` L24, `AcousticEntityTracker.persistence_threshold_sec` L25, `AcousticEntityTracker.fingerprint_similarity_threshold` L26, `AcousticEntityTracker.memory_retention_sec` L27, `AcousticEntityTracker.decayed_tracks_memory` L30, `AcousticEntityTracker.decayed_tracks_removal_time` L31, `AcousticEntityTracker._lock` L33
- Concurrency evidence: none detected
- In-edges: 8, out-edges: 12.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/ear_forensic_engine.py` x5 (e.g. `AcousticEntityTracker.__init__`); `Runtime/organs/ear/system.py` x2 (e.g. `AcousticEntityTracker.__init__`); `Runtime/organs/ear/acoustic_entity_tracker.py` x1 (e.g. `AcousticEntityTracker._calculate_similarity`).

Outgoing callees/channels: `CALL AcousticEntity` x4; `CALL MotionEstimate` x4; `CALL AcousticConfidenceMap` x3; `CALL AcousticEntityTracker._calculate_similarity` x1.

Evidence lines: `Runtime/organs/ear/acoustic_entity_tracker.py:139 -> Runtime/organs/ear/ear_models.py:AcousticConfidenceMap`, `Runtime/organs/ear/acoustic_entity_tracker.py:147 -> Runtime/organs/ear/ear_models.py:AcousticEntity`, `Runtime/organs/ear/acoustic_entity_tracker.py:156 -> Runtime/organs/ear/ear_models.py:MotionEstimate`, `Runtime/organs/ear/acoustic_entity_tracker.py:174 -> Runtime/organs/ear/acoustic_entity_tracker.py:AcousticEntityTracker._calculate_similarity`, `Runtime/organs/ear/acoustic_entity_tracker.py:203 -> Runtime/organs/ear/ear_models.py:AcousticConfidenceMap`, `Runtime/organs/ear/acoustic_entity_tracker.py:210 -> Runtime/organs/ear/ear_models.py:AcousticEntity`, `Runtime/organs/ear/acoustic_entity_tracker.py:219 -> Runtime/organs/ear/ear_models.py:MotionEstimate`, `Runtime/organs/ear/acoustic_entity_tracker.py:231 -> Runtime/organs/ear/ear_models.py:AcousticEntity`.

```mermaid
flowchart LR
  nAcousticEntityTracker["AcousticEntityTracker (L11-285)"]
  nAcousticEntityTracker_track -->|"AcousticConfidenceMap"| t_nAcousticConfidenceMapAcousticConfidenceMap["AcousticConfidenceMap @Runtime/organs/ear/ear_models.py"]
  nAcousticEntityTracker_track -->|"AcousticEntity"| t_nAcousticEntityAcousticEntity["AcousticEntity @Runtime/organs/ear/ear_models.py"]
  nAcousticEntityTracker_track -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/ear/ear_models.py"]
  nAcousticEntityTracker_track -->|"_calculate_similarity"| t_nAcousticEntityTrackerAcousticEntityTracker__calculate_simila["AcousticEntityTracker._calculate_similarity @Runtime/organs/ear/acoustic_entity_tracker.py"]
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_acoustic_entity_tracker_py
  i_nEar___init__Runtime_organs_ear_system_py_55____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_acoustic_entity_tracker_py
  i_nEar___init__Runtime_organs_ear_system_py_55____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_acoustic_entity_tracker_py
  i_nEarForensicEngine__verify_p4_trackingRuntime_tools_ear_foren["EarForensicEngine._verify_p4_tracking"] --> nRuntime_organs_ear_acoustic_entity_tracker_py
  i_nEarForensicEngine__verify_p4_trackingRuntime_tools_ear_foren["EarForensicEngine._verify_p4_tracking"] --> nRuntime_organs_ear_acoustic_entity_tracker_py
  i_nEarForensicEngine__verify_p4_trackingRuntime_tools_ear_foren["EarForensicEngine._verify_p4_tracking"] --> nRuntime_organs_ear_acoustic_entity_tracker_py
  i_nEarForensicEngine__verify_p4_trackingRuntime_tools_ear_foren["EarForensicEngine._verify_p4_tracking"] --> nRuntime_organs_ear_acoustic_entity_tracker_py
  i_nEarForensicEngine__verify_p4_trackingRuntime_tools_ear_foren["EarForensicEngine._verify_p4_tracking"] --> nRuntime_organs_ear_acoustic_entity_tracker_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AcousticEntityTracker.track` L139 -> `AcousticConfidenceMap` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L147 -> `AcousticEntity` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L156 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L174 -> `AcousticEntityTracker._calculate_similarity` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L203 -> `AcousticConfidenceMap` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L210 -> `AcousticEntity` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L219 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L231 -> `AcousticEntity` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L240 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L257 -> `AcousticConfidenceMap` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L264 -> `AcousticEntity` [CALL/LIVE_WIRED]
1. `AcousticEntityTracker.track` L273 -> `MotionEstimate` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 7 & 10 & 11: Source Tracking, Acoustic Persistence Buffer, and Temporal Audio Model. Tracks individual sound sources by direction and frequency similarity over time, maintains continuity dur*.
- [INFERRED] The file is a Runtime module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 12 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AcousticEntityTracker.get_active_tracks` L35.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/ear/auditory_recorder.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/auditory_recorder.py:1-140` (verified length 140 lines, 6787 bytes).
- Classes: `AuditoryRecorder` L7-140 (bases: object, 4 methods).
- Owned state: instance attributes `AuditoryRecorder.log_path` L19, `AuditoryRecorder.recording` L20
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/ear/system.py` x5 (e.g. `AuditoryRecorder.__init__`).

```mermaid
flowchart LR
  nAuditoryRecorder["AuditoryRecorder (L7-140)"]
  i_nEar___init__Runtime_organs_ear_system_py_60____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_auditory_recorder_py
  i_nEar___init__Runtime_organs_ear_system_py_60____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_auditory_recorder_py
  i_nEar___init__Runtime_organs_ear_system_py_64____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_auditory_recorder_py
  i_nEar_shutdownRuntime_organs_ear_system_py_118____Runtime_orga["Ear.shutdown"] --> nRuntime_organs_ear_auditory_recorder_py
  i_nEar__processing_loopRuntime_organs_ear_system_py_344____Runt["Ear._processing_loop"] --> nRuntime_organs_ear_auditory_recorder_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 5 handler(s) degrade silently (lines 31, 134, 139)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 15: Auditory Recorder. Records processed AcousticObservationPackets in an append-only JSON lines log file for regression testing and dataset replays.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/organs/ear/auditory_recorder.py:31, 139, 134 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at Runtime/organs/ear/auditory_recorder.py:31, 134 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 31,139,134); SILENT_EXCEPT_PASS(x2 @ 31,134); PRINT_DEBUG(x1 @ 140).

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/organs/ear/calibration.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/calibration.py:1-50` (verified length 50 lines, 2093 bytes).
- Classes: `AuditoryCalibrationEngine` L7-50 (bases: IAuditoryCalibrationEngine, 3 methods).
- Owned state: instance attributes `AuditoryCalibrationEngine.config` L14, `AuditoryCalibrationEngine.noise_floor_db` L15, `AuditoryCalibrationEngine.clipping_events_counter` L16
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/ear_forensic_engine.py` x4 (e.g. `AuditoryCalibrationEngine.__init__`); `Runtime/organs/ear/system.py` x2 (e.g. `AuditoryCalibrationEngine.__init__`).

Outgoing callees/channels: `CALL EarDiagnostics` x1.

Evidence lines: `Runtime/organs/ear/calibration.py:40 -> Runtime/organs/ear/ear_models.py:EarDiagnostics`.

```mermaid
flowchart LR
  nAuditoryCalibrationEngine["AuditoryCalibrationEngine (L7-50)"]
  nAuditoryCalibrationEngine_calibrate -->|"EarDiagnostics"| t_nEarDiagnosticsEarDiagnostics["EarDiagnostics @Runtime/organs/ear/ear_models.py"]
  i_nEar___init__Runtime_organs_ear_system_py_57____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_calibration_py
  i_nEar___init__Runtime_organs_ear_system_py_57____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_calibration_py
  i_nEarForensicEngine__verify_p6_calibrationRuntime_tools_ear_fo["EarForensicEngine._verify_p6_calibration"] --> nRuntime_organs_ear_calibration_py
  i_nEarForensicEngine__verify_p6_calibrationRuntime_tools_ear_fo["EarForensicEngine._verify_p6_calibration"] --> nRuntime_organs_ear_calibration_py
  i_nEarForensicEngine__verify_p6_calibrationRuntime_tools_ear_fo["EarForensicEngine._verify_p6_calibration"] --> nRuntime_organs_ear_calibration_py
  i_nEarForensicEngine__verify_p6_calibrationRuntime_tools_ear_fo["EarForensicEngine._verify_p6_calibration"] --> nRuntime_organs_ear_calibration_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AuditoryCalibrationEngine.calibrate` L40 -> `EarDiagnostics` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 12 & 13: Noise Analysis and Calibration. Estimates SNR, dynamic noise floors, wind noise, mic saturation, and updates EarDiagnostics telemetry.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AuditoryCalibrationEngine.get_snr` L48.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/ear/cochlea.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/cochlea.py:1-123` (verified length 123 lines, 5332 bytes).
- Classes: `CochlearProcessorWrapper` L7-123 (bases: ICochlearProcessor, 3 methods).
- Owned state: instance attributes `CochlearProcessorWrapper.config` L14, `CochlearProcessorWrapper.sample_rate` L15, `CochlearProcessorWrapper.filterbank_channels` L16, `CochlearProcessorWrapper.adaptive_gain` L17, `CochlearProcessorWrapper.prev_magnitudes` L18, `CochlearProcessorWrapper._fbank` L19
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/ear_forensic_engine.py` x3 (e.g. `CochlearProcessorWrapper.__init__`); `Runtime/organs/ear/system.py` x2 (e.g. `CochlearProcessorWrapper.__init__`); `Runtime/organs/ear/cochlea.py` x1 (e.g. `CochlearProcessorWrapper._get_mel_filterbank`).

Outgoing callees/channels: `CALL CochleaPayload` x2; `CALL CochlearProcessorWrapper._get_mel_filterbank` x1.

Evidence lines: `Runtime/organs/ear/cochlea.py:67 -> Runtime/organs/ear/ear_models.py:CochleaPayload`, `Runtime/organs/ear/cochlea.py:90 -> Runtime/organs/ear/cochlea.py:CochlearProcessorWrapper._get_mel_filterbank`, `Runtime/organs/ear/cochlea.py:114 -> Runtime/organs/ear/ear_models.py:CochleaPayload`.

```mermaid
flowchart LR
  nCochlearProcessorWrapper["CochlearProcessorWrapper (L7-123)"]
  nCochlearProcessorWrapper_process_cochlea -->|"CochleaPayload"| t_nCochleaPayloadCochleaPayload["CochleaPayload @Runtime/organs/ear/ear_models.py"]
  nCochlearProcessorWrapper_process_cochlea -->|"_get_mel_filterbank"| t_nCochlearProcessorWrapperCochlearProcessorWrapper__get_mel_fi["CochlearProcessorWrapper._get_mel_filterbank @Runtime/organs/ear/cochlea.py"]
  i_nCochlearProcessorWrapper_process_cochleaRuntime_organs_ear_c["CochlearProcessorWrapper.process_cochlea"] --> nRuntime_organs_ear_cochlea_py
  i_nEar___init__Runtime_organs_ear_system_py_53____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_cochlea_py
  i_nEar___init__Runtime_organs_ear_system_py_53____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_cochlea_py
  i_nEarForensicEngine__verify_p2_cochleaRuntime_tools_ear_forens["EarForensicEngine._verify_p2_cochlea"] --> nRuntime_organs_ear_cochlea_py
  i_nEarForensicEngine__verify_p2_cochleaRuntime_tools_ear_forens["EarForensicEngine._verify_p2_cochlea"] --> nRuntime_organs_ear_cochlea_py
  i_nEarForensicEngine__verify_p2_cochleaRuntime_tools_ear_forens["EarForensicEngine._verify_p2_cochlea"] --> nRuntime_organs_ear_cochlea_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CochlearProcessorWrapper.process_cochlea` L67 -> `CochleaPayload` [CALL/LIVE_WIRED]
1. `CochlearProcessorWrapper.process_cochlea` L90 -> `CochlearProcessorWrapper._get_mel_filterbank` [CALL/LIVE_WIRED]
1. `CochlearProcessorWrapper.process_cochlea` L114 -> `CochleaPayload` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 2 & 3 & 4 & 5: Digital Cochlea, Hair Cell Simulation, dynamic AGC, and Frequency Channels. Separates normalized sound frames into configurable Mel-scale frequency channels, simulates biologi*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/ear/ear_interfaces.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/ear_interfaces.py:1-159` (verified length 159 lines, 4519 bytes).
- Classes: `IEarQuery` L10-22 (bases: ABC, 2 methods); `IEar` L25-42 (bases: ABC, 3 methods); `IAudioDriver` L45-72 (bases: ABC, 5 methods); `IAudioAdapter` L75-92 (bases: ABC, 3 methods); `ICochlearProcessor` L95-102 (bases: ABC, 1 methods); `IAcousticLocalizationEngine` L105-125 (bases: ABC, 3 methods); `IAcousticEntityTracker` L128-141 (bases: ABC, 2 methods); `IAudioPhysicsEngine` L144-150 (bases: ABC, 1 methods); `IAuditoryCalibrationEngine` L153-159 (bases: ABC, 1 methods).
- Owned state: module-level definitions only (9 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIEarQuery["IEarQuery (L10-22)"]
  nIEar["IEar (L25-42)"]
  nIAudioDriver["IAudioDriver (L45-72)"]
  nIAudioAdapter["IAudioAdapter (L75-92)"]
  nICochlearProcessor["ICochlearProcessor (L95-102)"]
  nIAcousticLocalizationEngine["IAcousticLocalizationEngine (L105-125)"]
  nIAcousticEntityTracker["IAcousticEntityTracker (L128-141)"]
  nIAudioPhysicsEngine["IAudioPhysicsEngine (L144-150)"]
  nIAuditoryCalibrationEngine["IAuditoryCalibrationEngine (L153-159)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Read-only query interface exposed to the Brain.*.
- [INFERRED] The file is a Runtime module wired through 9 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/ear/ear_models.py`

### Q1. WHAT IS IT?

Module docstring: *Runtime Ear Organ dataclasses and enums. Re-exported from canonical models.ear_models.*

- Path: `Runtime/organs/ear/ear_models.py:1-42` (verified length 42 lines, 883 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 61, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/ear_forensic_engine.py` x30 (e.g. `LiveMicrophoneState`); `Runtime/organs/ear/acoustic_entity_tracker.py` x11 (e.g. `AcousticConfidenceMap`); `Runtime/organs/ear/system.py` x9 (e.g. `EarDiagnostics`); `Runtime/runtime_verification/test_reality_preservation.py` x5 (e.g. `LiveMicrophoneState`); `Runtime/organs/ear/physics.py` x3 (e.g. `MotionEstimate`); `Runtime/organs/ear/cochlea.py` x2 (e.g. `CochleaPayload`); `Runtime/organs/ear/calibration.py` x1 (e.g. `EarDiagnostics`).

```mermaid
flowchart LR
  %% no callable definitions in this file
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAcousticEntityTracker_trackRuntime_organs_ear_acoustic_entit["AcousticEntityTracker.track"] --> nRuntime_organs_ear_ear_models_py
  i_nAuditoryCalibrationEngine_calibrateRuntime_organs_ear_calibr["AuditoryCalibrationEngine.calibrate"] --> nRuntime_organs_ear_ear_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Runtime Ear Organ dataclasses and enums. Re-exported from canonical models.ear_models.*.
- [INFERRED] The file is a Runtime module wired through 16 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 61 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/ear/localization.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/localization.py:1-125` (verified length 125 lines, 5662 bytes).
- Classes: `AcousticLocalizationEngine` L8-125 (bases: IAcousticLocalizationEngine, 4 methods).
- Owned state: instance attributes `AcousticLocalizationEngine.config` L15, `AcousticLocalizationEngine.mic_distance_meters` L16, `AcousticLocalizationEngine.speed_of_sound` L17, `AcousticLocalizationEngine.prev_centroid` L18
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/ear_forensic_engine.py` x4 (e.g. `AcousticLocalizationEngine.__init__`); `Runtime/runtime_verification/test_reality_preservation.py` x3 (e.g. `AcousticLocalizationEngine.__init__`); `Runtime/organs/ear/system.py` x2 (e.g. `AcousticLocalizationEngine.__init__`).

```mermaid
flowchart LR
  nAcousticLocalizationEngine["AcousticLocalizationEngine (L8-125)"]
  i_nEar___init__Runtime_organs_ear_system_py_54____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_localization_py
  i_nEar___init__Runtime_organs_ear_system_py_54____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_localization_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_organs_ear_localization_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_organs_ear_localization_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_organs_ear_localization_py
  i_nEarForensicEngine__verify_p3_localizationRuntime_tools_ear_f["EarForensicEngine._verify_p3_localization"] --> nRuntime_organs_ear_localization_py
  i_nEarForensicEngine__verify_p3_localizationRuntime_tools_ear_f["EarForensicEngine._verify_p3_localization"] --> nRuntime_organs_ear_localization_py
  i_nEarForensicEngine__verify_p3_localizationRuntime_tools_ear_f["EarForensicEngine._verify_p3_localization"] --> nRuntime_organs_ear_localization_py
  i_nEarForensicEngine__verify_p3_localizationRuntime_tools_ear_f["EarForensicEngine._verify_p3_localization"] --> nRuntime_organs_ear_localization_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 8 & 9: Spatial Hearing and Reverberation Analysis. Estimates azimuth, elevation, and source distance from ITD/ILD, performs room echo reflection analysis, and estimates observed relative rad*.
- [INFERRED] The file is a Runtime module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AcousticLocalizationEngine.estimate_radial_velocity` L78, `AcousticLocalizationEngine.analyze_reverberation` L99.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/ear/physics.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/physics.py:1-73` (verified length 73 lines, 3386 bytes).
- Classes: `AudioPhysicsEngine` L9-73 (bases: IAudioPhysicsEngine, 2 methods).
- Owned state: instance attributes `AudioPhysicsEngine.config` L15, `AudioPhysicsEngine.max_source_velocity_mps` L17, `AudioPhysicsEngine.rejections` L18
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/ear_forensic_engine.py` x4 (e.g. `AudioPhysicsEngine.__init__`); `Runtime/organs/ear/system.py` x2 (e.g. `AudioPhysicsEngine.__init__`).

Outgoing callees/channels: `CALL MotionEstimate` x1; `CALL AcousticConfidenceMap` x1; `CALL AcousticEntity` x1.

Evidence lines: `Runtime/organs/ear/physics.py:43 -> Runtime/organs/ear/ear_models.py:MotionEstimate`, `Runtime/organs/ear/physics.py:48 -> Runtime/organs/ear/ear_models.py:AcousticConfidenceMap`, `Runtime/organs/ear/physics.py:55 -> Runtime/organs/ear/ear_models.py:AcousticEntity`.

```mermaid
flowchart LR
  nAudioPhysicsEngine["AudioPhysicsEngine (L9-73)"]
  nAudioPhysicsEngine_validate_physics -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/ear/ear_models.py"]
  nAudioPhysicsEngine_validate_physics -->|"AcousticConfidenceMap"| t_nAcousticConfidenceMapAcousticConfidenceMap["AcousticConfidenceMap @Runtime/organs/ear/ear_models.py"]
  nAudioPhysicsEngine_validate_physics -->|"AcousticEntity"| t_nAcousticEntityAcousticEntity["AcousticEntity @Runtime/organs/ear/ear_models.py"]
  i_nEar___init__Runtime_organs_ear_system_py_56____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_physics_py
  i_nEar___init__Runtime_organs_ear_system_py_56____Runtime_organ["Ear.__init__"] --> nRuntime_organs_ear_physics_py
  i_nEarForensicEngine__verify_p5_physicsRuntime_tools_ear_forens["EarForensicEngine._verify_p5_physics"] --> nRuntime_organs_ear_physics_py
  i_nEarForensicEngine__verify_p5_physicsRuntime_tools_ear_forens["EarForensicEngine._verify_p5_physics"] --> nRuntime_organs_ear_physics_py
  i_nEarForensicEngine__verify_p5_physicsRuntime_tools_ear_forens["EarForensicEngine._verify_p5_physics"] --> nRuntime_organs_ear_physics_py
  i_nEarForensicEngine__verify_p5_physicsRuntime_tools_ear_forens["EarForensicEngine._verify_p5_physics"] --> nRuntime_organs_ear_physics_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AudioPhysicsEngine.validate_physics` L43 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `AudioPhysicsEngine.validate_physics` L48 -> `AcousticConfidenceMap` [CALL/LIVE_WIRED]
1. `AudioPhysicsEngine.validate_physics` L55 -> `AcousticEntity` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 14: Audio Physics. Performs boundary and velocity limits check to prevent impossible acoustic jumps.*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/ear/stt_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/stt_adapter.py:1-136` (verified length 136 lines, 5280 bytes).
- Classes: `WhisperSTTAdapter` L11-136 (bases: ISTTAdapter, 3 methods).
- Owned state: instance attributes `WhisperSTTAdapter._model_size` L28, `WhisperSTTAdapter._use_gpu` L29, `WhisperSTTAdapter._vad_filter` L30, `WhisperSTTAdapter._beam_size` L31, `WhisperSTTAdapter._language` L32, `WhisperSTTAdapter._model` L34, `WhisperSTTAdapter._initialized` L35
- Concurrency evidence: none detected
- In-edges: 8, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/ear_forensic_engine.py` x4 (e.g. `WhisperSTTAdapter.__init__`); `Connector/adapters/audio.py` x3 (e.g. `WhisperSTTAdapter.__init__`); `Runtime/organs/ear/stt_adapter.py` x1 (e.g. `WhisperSTTAdapter.initialize`).

Outgoing callees/channels: `CALL WhisperSTTAdapter.initialize` x1.

Evidence lines: `Runtime/organs/ear/stt_adapter.py:108 -> Runtime/organs/ear/stt_adapter.py:WhisperSTTAdapter.initialize`.

```mermaid
flowchart LR
  nWhisperSTTAdapter["WhisperSTTAdapter (L11-136)"]
  nWhisperSTTAdapter_transcribe -->|"initialize"| t_nWhisperSTTAdapterWhisperSTTAdapter_initialize["WhisperSTTAdapter.initialize @Runtime/organs/ear/stt_adapter.py"]
  i_nWhisperSTTAdapter_transcribeRuntime_organs_ear_stt_adapter_p["WhisperSTTAdapter.transcribe"] --> nRuntime_organs_ear_stt_adapter_py
  i_nEarForensicEngine__verify_p7_sttRuntime_tools_ear_forensic_e["EarForensicEngine._verify_p7_stt"] --> nRuntime_organs_ear_stt_adapter_py
  i_nEarForensicEngine__verify_p7_sttRuntime_tools_ear_forensic_e["EarForensicEngine._verify_p7_stt"] --> nRuntime_organs_ear_stt_adapter_py
  i_nEarForensicEngine__verify_p7_sttRuntime_tools_ear_forensic_e["EarForensicEngine._verify_p7_stt"] --> nRuntime_organs_ear_stt_adapter_py
  i_nEarForensicEngine__verify_p7_sttRuntime_tools_ear_forensic_e["EarForensicEngine._verify_p7_stt"] --> nRuntime_organs_ear_stt_adapter_py
  i_nAudioAdapter_start_listeningConnector_adapters_audio_py_133_["AudioAdapter.start_listening"] --> nRuntime_organs_ear_stt_adapter_py
  i_nAudioAdapter_start_listeningConnector_adapters_audio_py_133_["AudioAdapter.start_listening"] --> nRuntime_organs_ear_stt_adapter_py
  i_nAudioAdapter__speech_listener_loopConnector_adapters_audio_p["AudioAdapter._speech_listener_loop"] --> nRuntime_organs_ear_stt_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `WhisperSTTAdapter.transcribe` L108 -> `WhisperSTTAdapter.initialize` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 85, 97, 134)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *On-demand tool adapter wrapping faster-whisper (small) for speech transcription. - Lazy-loaded on first transcribe() call - Uses lightweight 'small' model (~480MB, fast inference on RTX 5060) - GPU CU*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/organs/ear/stt_adapter.py:97, 85, 134 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x1** at Runtime/organs/ear/stt_adapter.py:134 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 97,85,134); SWALLOWED_RETURN_DEFAULT(x1 @ 134).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/ear/system.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/ear/system.py:1-388` (verified length 388 lines, 19361 bytes).
- Classes: `Ear` L31-388 (bases: IEar,IEarQuery, 9 methods).
- Owned state: instance attributes `Ear.config` L48, `Ear.delta_callback` L49, `Ear.latest_audio_packet` L50, `Ear.cochlear_processor` L53, `Ear.localization_engine` L54, `Ear.acoustic_entity_tracker` L55, `Ear.physics_engine` L56, `Ear.calibration_engine` L57, `Ear.auditory_recorder` L60, `Ear.diagnostics` L67, `Ear._stream_queue` L76, `Ear._processing_thread` L77 (+8 more)
- Concurrency evidence: none detected
- In-edges: 28, out-edges: 28.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/ear_forensic_engine.py` x17 (e.g. `Ear.__init__`); `Runtime/runtime_verification/test_reality_preservation.py` x5 (e.g. `Ear.__init__`); `Connector/adapters/audio.py` x5 (e.g. `Ear.__init__`); `Runtime/organs/ear/system.py` x1 (e.g. `Ear.stop_listening`).

Outgoing callees/channels: `CALL CochlearProcessorWrapper.__init__` x1; `CALL CochlearProcessorWrapper` x1; `CALL AcousticLocalizationEngine.__init__` x1; `CALL AcousticLocalizationEngine` x1; `CALL AcousticEntityTracker.__init__` x1; `CALL AcousticEntityTracker` x1; `CALL AudioPhysicsEngine.__init__` x1; `CALL AudioPhysicsEngine` x1; `CALL AuditoryCalibrationEngine.__init__` x1; `CALL AuditoryCalibrationEngine` x1; `CALL AuditoryRecorder.__init__` x1; `CALL AuditoryRecorder` x1.

Evidence lines: `Runtime/organs/ear/system.py:53 -> Runtime/organs/ear/cochlea.py:CochlearProcessorWrapper.__init__`, `Runtime/organs/ear/system.py:53 -> Runtime/organs/ear/cochlea.py:CochlearProcessorWrapper`, `Runtime/organs/ear/system.py:54 -> Runtime/organs/ear/localization.py:AcousticLocalizationEngine.__init__`, `Runtime/organs/ear/system.py:54 -> Runtime/organs/ear/localization.py:AcousticLocalizationEngine`, `Runtime/organs/ear/system.py:55 -> Runtime/organs/ear/acoustic_entity_tracker.py:AcousticEntityTracker.__init__`, `Runtime/organs/ear/system.py:55 -> Runtime/organs/ear/acoustic_entity_tracker.py:AcousticEntityTracker`, `Runtime/organs/ear/system.py:56 -> Runtime/organs/ear/physics.py:AudioPhysicsEngine.__init__`, `Runtime/organs/ear/system.py:56 -> Runtime/organs/ear/physics.py:AudioPhysicsEngine`.

```mermaid
flowchart LR
  nEar["Ear (L31-388)"]
  nEar___init__ -->|"__init__"| t_nCochlearProcessorWrapperCochlearProcessorWrapper___init__["CochlearProcessorWrapper.__init__ @Runtime/organs/ear/cochlea.py"]
  nEar___init__ -->|"CochlearProcessorWrapper"| t_nCochlearProcessorWrapperCochlearProcessorWrapper["CochlearProcessorWrapper @Runtime/organs/ear/cochlea.py"]
  nEar___init__ -->|"__init__"| t_nAcousticLocalizationEngineAcousticLocalizationEngine___init_["AcousticLocalizationEngine.__init__ @Runtime/organs/ear/localization.py"]
  nEar___init__ -->|"AcousticLocalizationEngine"| t_nAcousticLocalizationEngineAcousticLocalizationEngine["AcousticLocalizationEngine @Runtime/organs/ear/localization.py"]
  nEar___init__ -->|"__init__"| t_nAcousticEntityTrackerAcousticEntityTracker___init__["AcousticEntityTracker.__init__ @Runtime/organs/ear/acoustic_entity_tracker.py"]
  nEar___init__ -->|"AcousticEntityTracker"| t_nAcousticEntityTrackerAcousticEntityTracker["AcousticEntityTracker @Runtime/organs/ear/acoustic_entity_tracker.py"]
  nEar___init__ -->|"__init__"| t_nAudioPhysicsEngineAudioPhysicsEngine___init__["AudioPhysicsEngine.__init__ @Runtime/organs/ear/physics.py"]
  nEar___init__ -->|"AudioPhysicsEngine"| t_nAudioPhysicsEngineAudioPhysicsEngine["AudioPhysicsEngine @Runtime/organs/ear/physics.py"]
  nEar___init__ -->|"__init__"| t_nAuditoryCalibrationEngineAuditoryCalibrationEngine___init__["AuditoryCalibrationEngine.__init__ @Runtime/organs/ear/calibration.py"]
  nEar___init__ -->|"AuditoryCalibrationEngine"| t_nAuditoryCalibrationEngineAuditoryCalibrationEngine["AuditoryCalibrationEngine @Runtime/organs/ear/calibration.py"]
  nEar___init__ -->|"__init__"| t_nAuditoryRecorderAuditoryRecorder___init__["AuditoryRecorder.__init__ @Runtime/organs/ear/auditory_recorder.py"]
  nEar___init__ -->|"AuditoryRecorder"| t_nAuditoryRecorderAuditoryRecorder["AuditoryRecorder @Runtime/organs/ear/auditory_recorder.py"]
  nEar___init__ -.->|"start_recording"| t_nAuditoryRecorderAuditoryRecorder_start_recording["AuditoryRecorder.start_recording @Runtime/organs/ear/auditory_recorder.py"]
  nEar___init__ -->|"EarDiagnostics"| t_nEarDiagnosticsEarDiagnostics["EarDiagnostics @Runtime/organs/ear/ear_models.py"]
  nEar_initialize -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nEar_shutdown -->|"stop_listening"| t_nEarEar_stop_listening["Ear.stop_listening @Runtime/organs/ear/system.py"]
  nEar_shutdown -->|"stop_recording"| t_nAuditoryRecorderAuditoryRecorder_stop_recording["AuditoryRecorder.stop_recording @Runtime/organs/ear/auditory_recorder.py"]
  nEar_process_measurement_stream -.->|"QUEUE_PUT"| t_nQueueQueue_put[["Queue.put"]]
  nEar__processing_loop -.->|"QUEUE_GET"| t_nQueueQueue_get[["Queue.get"]]
  nEar__processing_loop -.->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/ear/ear_models.py"]
  nEar__processing_loop -.->|"AudioFrame"| t_nAudioFrameAudioFrame["AudioFrame @Runtime/organs/ear/ear_models.py"]
  nEar__processing_loop -.->|"AcousticFingerprint"| t_nAcousticFingerprintAcousticFingerprint["AcousticFingerprint @Runtime/organs/ear/ear_models.py"]
  nEar__processing_loop -.->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/ear/ear_models.py"]
  nEar__processing_loop -.->|"AcousticConfidenceMap"| t_nAcousticConfidenceMapAcousticConfidenceMap["AcousticConfidenceMap @Runtime/organs/ear/ear_models.py"]
  nEar__processing_loop -.->|"AcousticEntity"| t_nAcousticEntityAcousticEntity["AcousticEntity @Runtime/organs/ear/ear_models.py"]
  nEar__processing_loop -.->|"EnvironmentalAcoustics"| t_nEnvironmentalAcousticsEnvironmentalAcoustics["EnvironmentalAcoustics @Runtime/organs/ear/ear_models.py"]
  nEar__processing_loop -.->|"AcousticObservationPacket"| t_nAcousticObservationPacketAcousticObservationPacket["AcousticObservationPacket @Runtime/organs/ear/ear_models.py"]
  nEar__processing_loop -.->|"record_packet"| t_nAuditoryRecorderAuditoryRecorder_record_packet["AuditoryRecorder.record_packet @Runtime/organs/ear/auditory_recorder.py"]
  i_nEar_shutdownRuntime_organs_ear_system_py_112____Runtime_orga["Ear.shutdown"] --> nRuntime_organs_ear_system_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_organs_ear_system_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_organs_ear_system_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_organs_ear_system_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_organs_ear_system_py
  i_nRealityPreservationVerificationTest_runRuntime_runtime_verif["RealityPreservationVerificationTest.run"] --> nRuntime_organs_ear_system_py
  i_nEarForensicEngine__verify_p8_failure_injectionRuntime_tools_["EarForensicEngine._verify_p8_failure_injection"] --> nRuntime_organs_ear_system_py
  i_nEarForensicEngine__verify_p8_failure_injectionRuntime_tools_["EarForensicEngine._verify_p8_failure_injection"] --> nRuntime_organs_ear_system_py
  i_nEarForensicEngine__verify_p8_failure_injectionRuntime_tools_["EarForensicEngine._verify_p8_failure_injection"] --> nRuntime_organs_ear_system_py
  i_nEarForensicEngine__verify_p8_failure_injectionRuntime_tools_["EarForensicEngine._verify_p8_failure_injection"] --> nRuntime_organs_ear_system_py
  i_nEarForensicEngine__verify_p8_failure_injectionRuntime_tools_["EarForensicEngine._verify_p8_failure_injection"] --> nRuntime_organs_ear_system_py
  i_nEarForensicEngine__verify_p9_full_lifecycleRuntime_tools_ear["EarForensicEngine._verify_p9_full_lifecycle"] --> nRuntime_organs_ear_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `Ear.__init__` L53 -> `CochlearProcessorWrapper.__init__` [CALL/LIVE_WIRED]
1. `Ear.__init__` L53 -> `CochlearProcessorWrapper` [CALL/LIVE_WIRED]
1. `Ear.__init__` L54 -> `AcousticLocalizationEngine.__init__` [CALL/LIVE_WIRED]
1. `Ear.__init__` L54 -> `AcousticLocalizationEngine` [CALL/LIVE_WIRED]
1. `Ear.__init__` L55 -> `AcousticEntityTracker.__init__` [CALL/LIVE_WIRED]
1. `Ear.__init__` L55 -> `AcousticEntityTracker` [CALL/LIVE_WIRED]
1. `Ear.__init__` L56 -> `AudioPhysicsEngine.__init__` [CALL/LIVE_WIRED]
1. `Ear.__init__` L56 -> `AudioPhysicsEngine` [CALL/LIVE_WIRED]
1. `Ear.__init__` L57 -> `AuditoryCalibrationEngine.__init__` [CALL/LIVE_WIRED]
1. `Ear.__init__` L57 -> `AuditoryCalibrationEngine` [CALL/LIVE_WIRED]
1. `Ear.__init__` L60 -> `AuditoryRecorder.__init__` [CALL/LIVE_WIRED]
1. `Ear.__init__` L60 -> `AuditoryRecorder` [CALL/LIVE_WIRED]
1. `Ear.__init__` L64 -> `AuditoryRecorder.start_recording` [CALL/CONDITIONAL]
1. `Ear.__init__` L67 -> `EarDiagnostics` [CALL/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 135, 349, 352)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *The central coordinator class for the 18-Layer sensory Ear Subsystem. Orchestrates Cochlear Preprocessing, Acoustic Source Localization, Auditory Persistence tracking, Physics validations, and Calibra*.
- [INFERRED] The file is a Runtime module wired through 26 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 28 verified out-edge(s) and 28 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at Runtime/organs/ear/system.py:352, 349 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Runtime/organs/ear/system.py:135 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 352,349); SILENT_EXCEPT_PASS(x1 @ 135).
- Dead callables in this file: `Ear.start_listening` L102, `Ear._processing_loop` L130.
- 12 conditional wire(s) fire only under feature/config guards: AuditoryRecorder.start_recording, Queue.put, Queue.get, ClockSync, AudioFrame.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/organs/eye/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/__init__.py:1-34` (verified length 34 lines, 860 bytes).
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
- [INFERRED] The file is a Runtime module wired through 30 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/eye/cortex.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/cortex.py:1-65` (verified length 65 lines, 2829 bytes).
- Classes: `VisualCortexOrgan` L6-65 (bases: object, 2 methods).
- Owned state: instance attributes `VisualCortexOrgan.config` L13, `VisualCortexOrgan.active_plugins` L15
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nVisualCortexOrgan["VisualCortexOrgan (L6-65)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 3: Visual Cortex (Perception Engine). Invokes external pluggable model plugins (YOLO, Depth, OCR) and formats outputs into standardized visual observation payloads.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **DEFAULT_ZERO x3** at Runtime/organs/eye/cortex.py:52, 53, 54 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x3 @ 52,53,54).
- Dead callables in this file: `VisualCortexOrgan.parse_observations` L17.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/organs/eye/depth_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/depth_adapter.py:1-102` (verified length 102 lines, 3896 bytes).
- Classes: `EdgeContrastDepthEstimator` L13-95 (bases: IDetectionAdapter, 4 methods).
- Owned state: instance attributes `EdgeContrastDepthEstimator.model_name` L21, `EdgeContrastDepthEstimator.use_gpu` L22, `EdgeContrastDepthEstimator._initialized` L23, `EdgeContrastDepthEstimator._model` L24
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/eye/system.py` x3 (e.g. `EdgeContrastDepthEstimator.__init__`); `Runtime/organs/eye/depth_adapter.py` x2 (e.g. `EdgeContrastDepthEstimator.initialize`); `Runtime/tools/eye_forensic_engine.py` x1 (e.g. `DepthAnythingAdapter`).

Outgoing callees/channels: `CALL EdgeContrastDepthEstimator.initialize` x1; `CALL EdgeContrastDepthEstimator.estimate_depth_map` x1; `CALL SpatialObservation` x1; `CALL RawObservation` x1; `CALL AppearanceBundle` x1.

Evidence lines: `Runtime/organs/eye/depth_adapter.py:42 -> Runtime/organs/eye/depth_adapter.py:EdgeContrastDepthEstimator.initialize`, `Runtime/organs/eye/depth_adapter.py:73 -> Runtime/organs/eye/depth_adapter.py:EdgeContrastDepthEstimator.estimate_depth_map`, `Runtime/organs/eye/depth_adapter.py:79 -> Runtime/organs/eye/models/eye_models.py:SpatialObservation`, `Runtime/organs/eye/depth_adapter.py:86 -> Runtime/organs/eye/models/eye_models.py:RawObservation`, `Runtime/organs/eye/depth_adapter.py:92 -> Runtime/organs/eye/models/eye_models.py:AppearanceBundle`.

```mermaid
flowchart LR
  nEdgeContrastDepthEstimator["EdgeContrastDepthEstimator (L13-95)"]
  nEdgeContrastDepthEstimator_estimate_depth_map -->|"initialize"| t_nEdgeContrastDepthEstimatorEdgeContrastDepthEstimator_initial["EdgeContrastDepthEstimator.initialize @Runtime/organs/eye/depth_adapter.py"]
  nEdgeContrastDepthEstimator_detect -->|"estimate_depth_map"| t_nEdgeContrastDepthEstimatorEdgeContrastDepthEstimator_estimat["EdgeContrastDepthEstimator.estimate_depth_map @Runtime/organs/eye/depth_adapter.py"]
  nEdgeContrastDepthEstimator_detect -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nEdgeContrastDepthEstimator_detect -->|"RawObservation"| t_nRawObservationRawObservation["RawObservation @Runtime/organs/eye/models/eye_models.py"]
  nEdgeContrastDepthEstimator_detect -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  i_nEdgeContrastDepthEstimator_estimate_depth_mapRuntime_organs_["EdgeContrastDepthEstimator.estimate_depth_map"] --> nRuntime_organs_eye_depth_adapter_py
  i_nEdgeContrastDepthEstimator_detectRuntime_organs_eye_depth_ad["EdgeContrastDepthEstimator.detect"] --> nRuntime_organs_eye_depth_adapter_py
  i_nEye___init__Runtime_organs_eye_system_py_90____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_depth_adapter_py
  i_nEye___init__Runtime_organs_eye_system_py_90____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_depth_adapter_py
  i_nEye__processing_loopRuntime_organs_eye_system_py_379____Runt["Eye._processing_loop"] --> nRuntime_organs_eye_depth_adapter_py
  i_nEyeForensicEngine__verify_p5_depthRuntime_tools_eye_forensic["EyeForensicEngine._verify_p5_depth"] --> nRuntime_organs_eye_depth_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `EdgeContrastDepthEstimator.estimate_depth_map` L42 -> `EdgeContrastDepthEstimator.initialize` [CALL/LIVE_WIRED]
1. `EdgeContrastDepthEstimator.detect` L73 -> `EdgeContrastDepthEstimator.estimate_depth_map` [CALL/LIVE_WIRED]
1. `EdgeContrastDepthEstimator.detect` L79 -> `SpatialObservation` [CALL/LIVE_WIRED]
1. `EdgeContrastDepthEstimator.detect` L86 -> `RawObservation` [CALL/LIVE_WIRED]
1. `EdgeContrastDepthEstimator.detect` L92 -> `AppearanceBundle` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 34)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monocular 3D Edge Contrast & Gradient Depth Estimation Adapter for Eye Organ. Processes RetinaPayload frame reference and computes pixel-dense 3D depth maps using pinhole perspective geometry and vert*.
- [INFERRED] The file is a Runtime module wired through 6 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 5 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/organs/eye/depth_adapter.py:34 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 34).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/eye/detection_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/detection_adapter.py:1-711` (verified length 711 lines, 29120 bytes).
- Classes: `_NullContext` L29-33 (bases: object, 2 methods); `YoloDetectionAdapter` L36-189 (bases: IDetectionAdapter, 3 methods); `MediaPipeHandAdapter` L192-306 (bases: IDetectionAdapter, 3 methods); `EasyOcrAdapter` L309-454 (bases: IDetectionAdapter, 3 methods); `TeacherWorker` L461-573 (bases: object, 5 methods); `AsyncTeacherManager` L576-689 (bases: object, 6 methods); `UnifiedDetectionAdapter` L692-711 (bases: IDetectionAdapter, 2 methods).
- Owned state: instance attributes `YoloDetectionAdapter.model_path` L42, `YoloDetectionAdapter.use_gpu` L43, `YoloDetectionAdapter.half_precision` L44, `YoloDetectionAdapter._model` L45, `YoloDetectionAdapter._initialized` L46, `MediaPipeHandAdapter.model_path` L197, `MediaPipeHandAdapter._landmarker` L198, `MediaPipeHandAdapter._initialized` L199, `EasyOcrAdapter.use_gpu` L314, `EasyOcrAdapter._reader` L315, `EasyOcrAdapter._initialized` L316, `EasyOcrAdapter._last_frame_sig` L317 (+21 more)
- Concurrency evidence: none detected
- In-edges: 22, out-edges: 32.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/eye/detection_adapter.py` x11 (e.g. `YoloDetectionAdapter.initialize`); `Runtime/tools/eye_forensic_engine.py` x5 (e.g. `AsyncTeacherManager.__init__`); `Runtime/organs/eye/system.py` x3 (e.g. `UnifiedDetectionAdapter.__init__`); `Runtime/runtime_verification/test_eye_organ_forensics.py` x3 (e.g. `AsyncTeacherManager.__init__`).

Outgoing callees/channels: `CALL RawObservation` x4; `CALL SpatialObservation` x3; `CALL AppearanceBundle` x3; `QUEUE_PUT Queue.put_nowait` x3; `CALL TeacherWorker.__init__` x3; `CALL CanonicalModelRegistry.get_instance` x1; `CALL YoloDetectionAdapter.initialize` x1; `CALL MediaPipeHandAdapter.initialize` x1; `CALL EasyOcrAdapter.initialize` x1; `THREAD_START Thread.start` x1; `QUEUE_GET Queue.get_nowait` x1; `QUEUE_GET Queue.get` x1.

Evidence lines: `Runtime/organs/eye/detection_adapter.py:53 -> models/model_registry.py:CanonicalModelRegistry.get_instance`, `Runtime/organs/eye/detection_adapter.py:92 -> Runtime/organs/eye/detection_adapter.py:YoloDetectionAdapter.initialize`, `Runtime/organs/eye/detection_adapter.py:140 -> Runtime/organs/eye/models/eye_models.py:SpatialObservation`, `Runtime/organs/eye/detection_adapter.py:166 -> Runtime/organs/eye/models/eye_models.py:AppearanceBundle`, `Runtime/organs/eye/detection_adapter.py:176 -> Runtime/organs/eye/models/eye_models.py:RawObservation`, `Runtime/organs/eye/detection_adapter.py:239 -> Runtime/organs/eye/detection_adapter.py:MediaPipeHandAdapter.initialize`, `Runtime/organs/eye/detection_adapter.py:274 -> Runtime/organs/eye/models/eye_models.py:SpatialObservation`, `Runtime/organs/eye/detection_adapter.py:283 -> Runtime/organs/eye/models/eye_models.py:AppearanceBundle`.

```mermaid
flowchart LR
  n_NullContext["_NullContext (L29-33)"]
  nYoloDetectionAdapter["YoloDetectionAdapter (L36-189)"]
  nMediaPipeHandAdapter["MediaPipeHandAdapter (L192-306)"]
  nEasyOcrAdapter["EasyOcrAdapter (L309-454)"]
  nTeacherWorker["TeacherWorker (L461-573)"]
  nAsyncTeacherManager["AsyncTeacherManager (L576-689)"]
  nUnifiedDetectionAdapter["UnifiedDetectionAdapter (L692-711)"]
  nYoloDetectionAdapter_initialize -.->|"get_instance"| t_nCanonicalModelRegistryCanonicalModelRegistry_get_instance["CanonicalModelRegistry.get_instance @models/model_registry.py"]
  nYoloDetectionAdapter_detect -->|"initialize"| t_nYoloDetectionAdapterYoloDetectionAdapter_initialize["YoloDetectionAdapter.initialize @Runtime/organs/eye/detection_adapter.py"]
  nYoloDetectionAdapter_detect -.->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nYoloDetectionAdapter_detect -.->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nYoloDetectionAdapter_detect -.->|"RawObservation"| t_nRawObservationRawObservation["RawObservation @Runtime/organs/eye/models/eye_models.py"]
  nMediaPipeHandAdapter_detect -->|"initialize"| t_nMediaPipeHandAdapterMediaPipeHandAdapter_initialize["MediaPipeHandAdapter.initialize @Runtime/organs/eye/detection_adapter.py"]
  nMediaPipeHandAdapter_detect -.->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nMediaPipeHandAdapter_detect -.->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nMediaPipeHandAdapter_detect -.->|"RawObservation"| t_nRawObservationRawObservation["RawObservation @Runtime/organs/eye/models/eye_models.py"]
  nEasyOcrAdapter_detect -->|"initialize"| t_nEasyOcrAdapterEasyOcrAdapter_initialize["EasyOcrAdapter.initialize @Runtime/organs/eye/detection_adapter.py"]
  nEasyOcrAdapter_detect -.->|"RawObservation"| t_nRawObservationRawObservation["RawObservation @Runtime/organs/eye/models/eye_models.py"]
  nEasyOcrAdapter_detect -.->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nEasyOcrAdapter_detect -.->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nTeacherWorker_start -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nTeacherWorker_stop -.->|"QUEUE_PUT"| t_nQueueQueue_put_nowait[["Queue.put_nowait"]]
  nTeacherWorker_submit_latest -.->|"QUEUE_PUT"| t_nQueueQueue_put_nowait[["Queue.put_nowait"]]
  nTeacherWorker_submit_latest -.->|"QUEUE_GET"| t_nQueueQueue_get_nowait[["Queue.get_nowait"]]
  nTeacherWorker__worker_loop -.->|"QUEUE_GET"| t_nQueueQueue_get[["Queue.get"]]
  nTeacherWorker__worker_loop -.->|"detect"| t_nIDetectionAdapterIDetectionAdapter_detect["IDetectionAdapter.detect @Runtime/organs/eye/eye_interfaces.py"]
  nTeacherWorker__worker_loop -.->|"CandidateHypothesis"| t_nCandidateHypothesisCandidateHypothesis["CandidateHypothesis @Runtime/organs/eye/models/eye_models.py"]
  nTeacherWorker__worker_loop -.->|"Keypoint3D"| t_nKeypoint3DKeypoint3D["Keypoint3D @Runtime/organs/eye/models/eye_models.py"]
  nTeacherWorker__worker_loop -.->|"TeacherEvidence"| t_nTeacherEvidenceTeacherEvidence["TeacherEvidence @Runtime/organs/eye/models/eye_models.py"]
  nAsyncTeacherManager___init__ -->|"__init__"| t_nTeacherWorkerTeacherWorker___init__["TeacherWorker.__init__ @Runtime/organs/eye/detection_adapter.py"]
  nAsyncTeacherManager___init__ -->|"__init__"| t_nYoloDetectionAdapterYoloDetectionAdapter___init__["YoloDetectionAdapter.__init__ @Runtime/organs/eye/detection_adapter.py"]
  nAsyncTeacherManager___init__ -->|"__init__"| t_nMediaPipeHandAdapterMediaPipeHandAdapter___init__["MediaPipeHandAdapter.__init__ @Runtime/organs/eye/detection_adapter.py"]
  nAsyncTeacherManager___init__ -->|"__init__"| t_nEasyOcrAdapterEasyOcrAdapter___init__["EasyOcrAdapter.__init__ @Runtime/organs/eye/detection_adapter.py"]
  nAsyncTeacherManager_submit_frame -->|"start"| t_nAsyncTeacherManagerAsyncTeacherManager_start["AsyncTeacherManager.start @Runtime/organs/eye/detection_adapter.py"]
  nUnifiedDetectionAdapter___init__ -->|"__init__"| t_nAsyncTeacherManagerAsyncTeacherManager___init__["AsyncTeacherManager.__init__ @Runtime/organs/eye/detection_adapter.py"]
  i_nYoloDetectionAdapter_detectRuntime_organs_eye_detection_adap["YoloDetectionAdapter.detect"] --> nRuntime_organs_eye_detection_adapter_py
  i_nMediaPipeHandAdapter_detectRuntime_organs_eye_detection_adap["MediaPipeHandAdapter.detect"] --> nRuntime_organs_eye_detection_adapter_py
  i_nEasyOcrAdapter_detectRuntime_organs_eye_detection_adapter_py["EasyOcrAdapter.detect"] --> nRuntime_organs_eye_detection_adapter_py
  i_nAsyncTeacherManager___init__Runtime_organs_eye_detection_ada["AsyncTeacherManager.__init__"] --> nRuntime_organs_eye_detection_adapter_py
  i_nAsyncTeacherManager___init__Runtime_organs_eye_detection_ada["AsyncTeacherManager.__init__"] --> nRuntime_organs_eye_detection_adapter_py
  i_nAsyncTeacherManager___init__Runtime_organs_eye_detection_ada["AsyncTeacherManager.__init__"] --> nRuntime_organs_eye_detection_adapter_py
  i_nAsyncTeacherManager___init__Runtime_organs_eye_detection_ada["AsyncTeacherManager.__init__"] --> nRuntime_organs_eye_detection_adapter_py
  i_nAsyncTeacherManager___init__Runtime_organs_eye_detection_ada["AsyncTeacherManager.__init__"] --> nRuntime_organs_eye_detection_adapter_py
  i_nAsyncTeacherManager___init__Runtime_organs_eye_detection_ada["AsyncTeacherManager.__init__"] --> nRuntime_organs_eye_detection_adapter_py
  i_nAsyncTeacherManager_submit_frameRuntime_organs_eye_detection["AsyncTeacherManager.submit_frame"] --> nRuntime_organs_eye_detection_adapter_py
  i_nUnifiedDetectionAdapter___init__Runtime_organs_eye_detection["UnifiedDetectionAdapter.__init__"] --> nRuntime_organs_eye_detection_adapter_py
  i_nEye___init__Runtime_organs_eye_system_py_86____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_detection_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `YoloDetectionAdapter.initialize` L53 -> `CanonicalModelRegistry.get_instance` [CALL/CONDITIONAL]
1. `YoloDetectionAdapter.detect` L92 -> `YoloDetectionAdapter.initialize` [CALL/LIVE_WIRED]
1. `YoloDetectionAdapter.detect` L140 -> `SpatialObservation` [CALL/CONDITIONAL]
1. `YoloDetectionAdapter.detect` L166 -> `AppearanceBundle` [CALL/CONDITIONAL]
1. `YoloDetectionAdapter.detect` L176 -> `RawObservation` [CALL/CONDITIONAL]
1. `MediaPipeHandAdapter.detect` L239 -> `MediaPipeHandAdapter.initialize` [CALL/LIVE_WIRED]
1. `MediaPipeHandAdapter.detect` L274 -> `SpatialObservation` [CALL/CONDITIONAL]
1. `MediaPipeHandAdapter.detect` L283 -> `AppearanceBundle` [CALL/CONDITIONAL]
1. `MediaPipeHandAdapter.detect` L293 -> `RawObservation` [CALL/CONDITIONAL]
1. `EasyOcrAdapter.detect` L355 -> `EasyOcrAdapter.initialize` [CALL/LIVE_WIRED]
1. `EasyOcrAdapter.detect` L381 -> `RawObservation` [CALL/CONDITIONAL]
1. `EasyOcrAdapter.detect` L421 -> `SpatialObservation` [CALL/CONDITIONAL]
1. `EasyOcrAdapter.detect` L428 -> `AppearanceBundle` [CALL/CONDITIONAL]
1. `EasyOcrAdapter.detect` L438 -> `RawObservation` [CALL/CONDITIONAL]

Error path: 22 handler(s) degrade silently (lines 75, 86, 163, 186, 233, 303, 329, 342, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Adapter wrapping YOLOv8 / Precision Vision detector to output raw sensory observations. Optimized for FP16 Half-Precision CUDA execution on RTX GPUs.*.
- [INFERRED] The file is a Runtime module wired through 11 in-scope import(s).
- [INFERRED] Its 22 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 32 verified out-edge(s) and 22 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x15** at Runtime/organs/eye/detection_adapter.py:86, 75, 75, 186, 163, 233 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x7** at Runtime/organs/eye/detection_adapter.py:75, 75, 342, 490, 510, 514 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x15 @ 86,75,75,186,163,233,303,349,329,342,451,490,566,572,709); SILENT_EXCEPT_PASS(x7 @ 75,75,342,490,510,514,521); MODEL_WEIGHTS(x3 @ 41,586,697).
- Dead callables in this file: `YoloDetectionAdapter.detect` L91, `MediaPipeHandAdapter.detect` L238, `EasyOcrAdapter.detect` L354, `TeacherWorker.submit_latest` L496, `TeacherWorker._worker_loop` L517, `AsyncTeacherManager._on_worker_evidence_ready` L641.
- 20 conditional wire(s) fire only under feature/config guards: CanonicalModelRegistry.get_instance, SpatialObservation, AppearanceBundle, RawObservation, SpatialObservation.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/organs/eye/estimation.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/estimation.py:1-235` (verified length 235 lines, 10100 bytes).
- Classes: `PhysicsEngineWrapper` L11-138 (bases: IPhysicsEngine, 2 methods); `PerceptualEstimationOrgan` L144-235 (bases: object, 4 methods).
- Owned state: instance attributes `PhysicsEngineWrapper.config` L18, `PhysicsEngineWrapper.rejections` L19, `PhysicsEngineWrapper.overlap_pushes` L20, `PerceptualEstimationOrgan.config` L149, `PerceptualEstimationOrgan.physics` L150, `PerceptualEstimationOrgan.active_tracks` L151
- Concurrency evidence: none detected
- In-edges: 16, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_eye_organ_forensics.py` x6 (e.g. `PhysicsEngineWrapper.__init__`); `Runtime/organs/eye/system.py` x5 (e.g. `PhysicsEngineWrapper.__init__`); `Runtime/tools/eye_forensic_engine.py` x4 (e.g. `PhysicsEngineWrapper.__init__`); `Runtime/organs/eye/estimation.py` x1 (e.g. `PhysicsEngineWrapper.__init__`).

Outgoing callees/channels: `CALL SpatialObservation` x2; `CALL VisualEntity` x2; `CALL MotionEstimate` x1; `CALL PhysicsEngineWrapper.__init__` x1; `CALL MultiDimConfidence` x1; `CALL EstimatedEntity` x1.

Evidence lines: `Runtime/organs/eye/estimation.py:43 -> Runtime/organs/eye/models/eye_models.py:SpatialObservation`, `Runtime/organs/eye/estimation.py:49 -> Runtime/organs/eye/models/eye_models.py:MotionEstimate`, `Runtime/organs/eye/estimation.py:53 -> Runtime/organs/eye/models/eye_models.py:VisualEntity`, `Runtime/organs/eye/estimation.py:119 -> Runtime/organs/eye/models/eye_models.py:SpatialObservation`, `Runtime/organs/eye/estimation.py:126 -> Runtime/organs/eye/models/eye_models.py:VisualEntity`, `Runtime/organs/eye/estimation.py:150 -> Runtime/organs/eye/estimation.py:PhysicsEngineWrapper.__init__`, `Runtime/organs/eye/estimation.py:210 -> Runtime/organs/eye/models/eye_models.py:MultiDimConfidence`, `Runtime/organs/eye/estimation.py:220 -> Runtime/organs/eye/models/eye_models.py:EstimatedEntity`.

```mermaid
flowchart LR
  nPhysicsEngineWrapper["PhysicsEngineWrapper (L11-138)"]
  nPerceptualEstimationOrgan["PerceptualEstimationOrgan (L144-235)"]
  nPhysicsEngineWrapper_validate_physics -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nPhysicsEngineWrapper_validate_physics -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nPhysicsEngineWrapper_validate_physics -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
  nPerceptualEstimationOrgan___init__ -->|"__init__"| t_nPhysicsEngineWrapperPhysicsEngineWrapper___init__["PhysicsEngineWrapper.__init__ @Runtime/organs/eye/estimation.py"]
  nPerceptualEstimationOrgan_integrate_evidence -->|"MultiDimConfidence"| t_nMultiDimConfidenceMultiDimConfidence["MultiDimConfidence @Runtime/organs/eye/models/eye_models.py"]
  nPerceptualEstimationOrgan_integrate_evidence -->|"EstimatedEntity"| t_nEstimatedEntityEstimatedEntity["EstimatedEntity @Runtime/organs/eye/models/eye_models.py"]
  i_nPerceptualEstimationOrgan___init__Runtime_organs_eye_estimat["PerceptualEstimationOrgan.__init__"] --> nRuntime_organs_eye_estimation_py
  i_nEye___init__Runtime_organs_eye_system_py_97____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_estimation_py
  i_nEye___init__Runtime_organs_eye_system_py_97____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_estimation_py
  i_nEye___init__Runtime_organs_eye_system_py_141____Runtime_orga["Eye.__init__"] --> nRuntime_organs_eye_estimation_py
  i_nEye___init__Runtime_organs_eye_system_py_141____Runtime_orga["Eye.__init__"] --> nRuntime_organs_eye_estimation_py
  i_nEye__processing_loopRuntime_organs_eye_system_py_495____Runt["Eye._processing_loop"] --> nRuntime_organs_eye_estimation_py
  i_nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over["TestEyeOrganArchitecturalForensics.test_11_rigid_volume_overlap_resolution"] --> nRuntime_organs_eye_estimation_py
  i_nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over["TestEyeOrganArchitecturalForensics.test_11_rigid_volume_overlap_resolution"] --> nRuntime_organs_eye_estimation_py
  i_nTestEyeOrganArchitecturalForensics_test_11_rigid_volume_over["TestEyeOrganArchitecturalForensics.test_11_rigid_volume_overlap_resolution"] --> nRuntime_organs_eye_estimation_py
  i_nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci["TestEyeOrganArchitecturalForensics.test_15_kinematics_velocity_and_acceleration_limits"] --> nRuntime_organs_eye_estimation_py
  i_nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci["TestEyeOrganArchitecturalForensics.test_15_kinematics_velocity_and_acceleration_limits"] --> nRuntime_organs_eye_estimation_py
  i_nTestEyeOrganArchitecturalForensics_test_15_kinematics_veloci["TestEyeOrganArchitecturalForensics.test_15_kinematics_velocity_and_acceleration_limits"] --> nRuntime_organs_eye_estimation_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PhysicsEngineWrapper.validate_physics` L43 -> `SpatialObservation` [CALL/LIVE_WIRED]
1. `PhysicsEngineWrapper.validate_physics` L49 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `PhysicsEngineWrapper.validate_physics` L53 -> `VisualEntity` [CALL/LIVE_WIRED]
1. `PhysicsEngineWrapper.validate_physics` L119 -> `SpatialObservation` [CALL/LIVE_WIRED]
1. `PhysicsEngineWrapper.validate_physics` L126 -> `VisualEntity` [CALL/LIVE_WIRED]
1. `PerceptualEstimationOrgan.__init__` L150 -> `PhysicsEngineWrapper.__init__` [CALL/LIVE_WIRED]
1. `PerceptualEstimationOrgan.integrate_evidence` L210 -> `MultiDimConfidence` [CALL/LIVE_WIRED]
1. `PerceptualEstimationOrgan.integrate_evidence` L220 -> `EstimatedEntity` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 5: Physics Engine. Implements IPhysicsEngine to validate kinematics (velocity/acceleration limits) and resolve rigid body overlaps*.
- [INFERRED] The file is a Runtime module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 8 verified out-edge(s) and 16 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PerceptualEstimationOrgan._validate_rigid_volumes` L153, `PerceptualEstimationOrgan._validate_acyclic_hierarchies` L188, `PerceptualEstimationOrgan.integrate_evidence` L203.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/eye/evidence.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/evidence.py:1-92` (verified length 92 lines, 3646 bytes).
- Classes: `EvidenceLayerOrgan` L5-92 (bases: object, 3 methods).
- Owned state: instance attributes `EvidenceLayerOrgan.config` L12, `EvidenceLayerOrgan.sensor_reliability_map` L14, `EvidenceLayerOrgan.lambda_visible` L22, `EvidenceLayerOrgan.lambda_occluded` L23, `EvidenceLayerOrgan.evidence_ledger` L26
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nEvidenceLayerOrgan["EvidenceLayerOrgan (L5-92)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 4: Evidence Layer. Applies sensor reliability factors, translates observations into evidence logs, and applies exponential temporal decay (visible vs*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `EvidenceLayerOrgan.ingest_observations` L28, `EvidenceLayerOrgan.apply_temporal_decay` L69.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/organs/eye/eye_interfaces.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/eye_interfaces.py:1-90` (verified length 90 lines, 2881 bytes).
- Classes: `IEyeQuery` L7-19 (bases: ABC, 2 methods); `IEye` L22-39 (bases: ABC, 3 methods); `IRetinaProcessor` L42-49 (bases: ABC, 1 methods); `IDetectionAdapter` L52-59 (bases: ABC, 1 methods); `ITrackingEngine` L62-69 (bases: ABC, 1 methods); `IPhysicsEngine` L72-80 (bases: ABC, 1 methods); `ICalibrationEngine` L83-90 (bases: ABC, 1 methods).
- Owned state: module-level definitions only (7 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/eye/detection_adapter.py` x1 (e.g. `IDetectionAdapter.detect`).

```mermaid
flowchart LR
  nIEyeQuery["IEyeQuery (L7-19)"]
  nIEye["IEye (L22-39)"]
  nIRetinaProcessor["IRetinaProcessor (L42-49)"]
  nIDetectionAdapter["IDetectionAdapter (L52-59)"]
  nITrackingEngine["ITrackingEngine (L62-69)"]
  nIPhysicsEngine["IPhysicsEngine (L72-80)"]
  nICalibrationEngine["ICalibrationEngine (L83-90)"]
  i_nTeacherWorker__worker_loopRuntime_organs_eye_detection_adapt["TeacherWorker._worker_loop"] --> nRuntime_organs_eye_eye_interfaces_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Read-only query interface exposed to the Brain.*.
- [INFERRED] The file is a Runtime module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/eye/interface_organ.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/interface_organ.py:1-109` (verified length 109 lines, 4954 bytes).
- Classes: `InterfaceLayerOrgan` L7-109 (bases: IEyeQuery, 5 methods).
- Owned state: instance attributes `InterfaceLayerOrgan.rep_organ` L13, `InterfaceLayerOrgan.config` L14, `InterfaceLayerOrgan.frame_drop_counter` L17, `InterfaceLayerOrgan.last_frame_ts` L18
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/eye/interface_organ.py` x3 (e.g. `InterfaceLayerOrgan._serialize_entity`).

Outgoing callees/channels: `CALL InterfaceLayerOrgan._serialize_entity` x2; `CALL InterfaceLayerOrgan.compile_health_report` x1; `CALL PerceptionHealthReport` x1.

Evidence lines: `Runtime/organs/eye/interface_organ.py:32 -> Runtime/organs/eye/interface_organ.py:InterfaceLayerOrgan._serialize_entity`, `Runtime/organs/eye/interface_organ.py:42 -> Runtime/organs/eye/interface_organ.py:InterfaceLayerOrgan._serialize_entity`, `Runtime/organs/eye/interface_organ.py:54 -> Runtime/organs/eye/interface_organ.py:InterfaceLayerOrgan.compile_health_report`, `Runtime/organs/eye/interface_organ.py:64 -> Runtime/organs/eye/models/eye_models.py:PerceptionHealthReport`.

```mermaid
flowchart LR
  nInterfaceLayerOrgan["InterfaceLayerOrgan (L7-109)"]
  nInterfaceLayerOrgan_query -->|"_serialize_entity"| t_nInterfaceLayerOrganInterfaceLayerOrgan__serialize_entity["InterfaceLayerOrgan._serialize_entity @Runtime/organs/eye/interface_organ.py"]
  nInterfaceLayerOrgan_get_health_report -->|"compile_health_report"| t_nInterfaceLayerOrganInterfaceLayerOrgan_compile_health_report["InterfaceLayerOrgan.compile_health_report @Runtime/organs/eye/interface_organ.py"]
  nInterfaceLayerOrgan_compile_health_report -->|"PerceptionHealthReport"| t_nPerceptionHealthReportPerceptionHealthReport["PerceptionHealthReport @Runtime/organs/eye/models/eye_models.py"]
  i_nInterfaceLayerOrgan_queryRuntime_organs_eye_interface_organ_["InterfaceLayerOrgan.query"] --> nRuntime_organs_eye_interface_organ_py
  i_nInterfaceLayerOrgan_queryRuntime_organs_eye_interface_organ_["InterfaceLayerOrgan.query"] --> nRuntime_organs_eye_interface_organ_py
  i_nInterfaceLayerOrgan_get_health_reportRuntime_organs_eye_inte["InterfaceLayerOrgan.get_health_report"] --> nRuntime_organs_eye_interface_organ_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `InterfaceLayerOrgan.query` L32 -> `InterfaceLayerOrgan._serialize_entity` [CALL/LIVE_WIRED]
1. `InterfaceLayerOrgan.query` L42 -> `InterfaceLayerOrgan._serialize_entity` [CALL/CONDITIONAL]
1. `InterfaceLayerOrgan.get_health_report` L54 -> `InterfaceLayerOrgan.compile_health_report` [CALL/LIVE_WIRED]
1. `InterfaceLayerOrgan.compile_health_report` L64 -> `PerceptionHealthReport` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 7: Interface Layer. Implements the read-only IEyeQuery query engine and generates PerceptionHealthReports.*.
- [INFERRED] The file is a Runtime module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `InterfaceLayerOrgan.query` L20, `InterfaceLayerOrgan.get_health_report` L52.
- 1 conditional wire(s) fire only under feature/config guards: InterfaceLayerOrgan._serialize_entity.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/eye/models/confidence_vector.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/models/confidence_vector.py:1-12` (verified length 12 lines, 593 bytes).
- Classes: `MultiDimConfidence` L4-12 (bases: object, 0 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nMultiDimConfidence["MultiDimConfidence (L4-12)"]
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

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/eye/models/eye_models.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/models/eye_models.py:1-401` (verified length 401 lines, 15478 bytes).
- Classes: `SensoryStatus` L11-15 (bases: Enum, 0 methods); `DepthSource` L17-21 (bases: Enum, 0 methods); `TeacherEvidenceType` L23-28 (bases: Enum, 0 methods); `CandidateHypothesis` L31-39 (bases: object, 0 methods); `Keypoint3D` L42-51 (bases: object, 0 methods); `SpatialObservation` L54-58 (bases: object, 0 methods); `AppearanceBundle` L61-67 (bases: object, 0 methods); `MotionEstimate` L70-72 (bases: object, 0 methods); `RetinalDescriptorBundle` L75-145 (bases: object, 0 methods); `TeacherEvidence` L148-180 (bases: object, 0 methods); `PerceptualHypothesis` L183-198 (bases: object, 0 methods); `VisualEntity` L201-246 (bases: object, 3 methods).
- Owned state: module-level definitions only (26 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 170, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_eye_organ_forensics.py` x42 (e.g. `ClockSync`); `Runtime/tools/eye_forensic_engine.py` x28 (e.g. `ClockSync`); `Runtime/organs/eye/system.py` x16 (e.g. `EyeDiagnostics`); `Runtime/organs/eye/representation.py` x14 (e.g. `MultiDimConfidence`); `observatory/backend/test_observatory_backend.py` x14 (e.g. `ClockSync`); `Runtime/organs/eye/detection_adapter.py` x13 (e.g. `SpatialObservation`); `Runtime/organs/eye/retina.py` x12 (e.g. `RetinalDescriptorBundle`); `observatory/backend/test_what_ultron_sees.py` x9 (e.g. `VisualEntity`); `Runtime/organs/eye/estimation.py` x7 (e.g. `SpatialObservation`); `Runtime/organs/eye/tracking_adapter.py` x6 (e.g. `VisualEntity`).

```mermaid
flowchart LR
  nSensoryStatus["SensoryStatus (L11-15)"]
  nDepthSource["DepthSource (L17-21)"]
  nTeacherEvidenceType["TeacherEvidenceType (L23-28)"]
  nCandidateHypothesis["CandidateHypothesis (L31-39)"]
  nKeypoint3D["Keypoint3D (L42-51)"]
  nSpatialObservation["SpatialObservation (L54-58)"]
  nAppearanceBundle["AppearanceBundle (L61-67)"]
  nMotionEstimate["MotionEstimate (L70-72)"]
  nRetinalDescriptorBundle["RetinalDescriptorBundle (L75-145)"]
  nTeacherEvidence["TeacherEvidence (L148-180)"]
  nPerceptualHypothesis["PerceptualHypothesis (L183-198)"]
  nVisualEntity["VisualEntity (L201-246)"]
  nClockSync["ClockSync (L249-252)"]
  nRetinaPayload["RetinaPayload (L255-262)"]
  i_nEdgeContrastDepthEstimator_detectRuntime_organs_eye_depth_ad["EdgeContrastDepthEstimator.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nEdgeContrastDepthEstimator_detectRuntime_organs_eye_depth_ad["EdgeContrastDepthEstimator.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nEdgeContrastDepthEstimator_detectRuntime_organs_eye_depth_ad["EdgeContrastDepthEstimator.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nYoloDetectionAdapter_detectRuntime_organs_eye_detection_adap["YoloDetectionAdapter.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nYoloDetectionAdapter_detectRuntime_organs_eye_detection_adap["YoloDetectionAdapter.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nYoloDetectionAdapter_detectRuntime_organs_eye_detection_adap["YoloDetectionAdapter.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nMediaPipeHandAdapter_detectRuntime_organs_eye_detection_adap["MediaPipeHandAdapter.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nMediaPipeHandAdapter_detectRuntime_organs_eye_detection_adap["MediaPipeHandAdapter.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nMediaPipeHandAdapter_detectRuntime_organs_eye_detection_adap["MediaPipeHandAdapter.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nEasyOcrAdapter_detectRuntime_organs_eye_detection_adapter_py["EasyOcrAdapter.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nEasyOcrAdapter_detectRuntime_organs_eye_detection_adapter_py["EasyOcrAdapter.detect"] --> nRuntime_organs_eye_models_eye_models_py
  i_nEasyOcrAdapter_detectRuntime_organs_eye_detection_adapter_py["EasyOcrAdapter.detect"] --> nRuntime_organs_eye_models_eye_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Represents a candidate class label proposed by an external teacher model. Explicitly marked as a model candidate proposal, NOT a canonical truth.*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 170 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: MODEL_WEIGHTS(x1 @ 160).
- Dead callables in this file: `VisualEntity.state` L213, `VisualEntity.ontology_class` L228, `VisualEntity.hypotheses` L233, `ObservationPacket.added_entities` L311, `ObservationPacket.metadata` L315.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/eye/optics.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/optics.py:1-91` (verified length 91 lines, 3730 bytes).
- Classes: `CalibrationEngineWrapper` L21-54 (bases: ICalibrationEngine, 2 methods); `OpticsOrgan` L60-91 (bases: object, 2 methods).
- Owned state: instance attributes `CalibrationEngineWrapper.config` L28, `OpticsOrgan.config` L65, `OpticsOrgan.cpp_organ` L66
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/eye_forensic_engine.py` x4 (e.g. `CalibrationEngineWrapper.__init__`); `Runtime/organs/eye/system.py` x3 (e.g. `CalibrationEngineWrapper.__init__`); `Runtime/runtime_verification/test_eye_organ_forensics.py` x3 (e.g. `CalibrationEngineWrapper.__init__`); `Runtime/organs/eye/optics.py` x1 (e.g. `OpticsOrgan.__init__`).

Outgoing callees/channels: `CALL EnvironmentalMeasurements` x2; `CALL ConfidenceDistribution` x1; `CALL EyeDiagnostics` x1; `CALL OpticsOrgan.__init__` x1.

Evidence lines: `Runtime/organs/eye/optics.py:42 -> Runtime/organs/eye/models/eye_models.py:ConfidenceDistribution`, `Runtime/organs/eye/optics.py:51 -> Runtime/organs/eye/models/eye_models.py:EyeDiagnostics`, `Runtime/organs/eye/optics.py:68 -> Runtime/organs/eye/optics.py:OpticsOrgan.__init__`, `Runtime/organs/eye/optics.py:81 -> Runtime/organs/eye/models/eye_models.py:EnvironmentalMeasurements`, `Runtime/organs/eye/optics.py:90 -> Runtime/organs/eye/models/eye_models.py:EnvironmentalMeasurements`.

```mermaid
flowchart LR
  nCalibrationEngineWrapper["CalibrationEngineWrapper (L21-54)"]
  nOpticsOrgan["OpticsOrgan (L60-91)"]
  nCalibrationEngineWrapper_calibrate -->|"ConfidenceDistribution"| t_nConfidenceDistributionConfidenceDistribution["ConfidenceDistribution @Runtime/organs/eye/models/eye_models.py"]
  nCalibrationEngineWrapper_calibrate -->|"EyeDiagnostics"| t_nEyeDiagnosticsEyeDiagnostics["EyeDiagnostics @Runtime/organs/eye/models/eye_models.py"]
  nOpticsOrgan___init__ -->|"__init__"| t_nOpticsOrganOpticsOrgan___init__["OpticsOrgan.__init__ @Runtime/organs/eye/optics.py"]
  nOpticsOrgan_process_incoming_stream -->|"EnvironmentalMeasurements"| t_nEnvironmentalMeasurementsEnvironmentalMeasurements["EnvironmentalMeasurements @Runtime/organs/eye/models/eye_models.py"]
  i_nOpticsOrgan___init__Runtime_organs_eye_optics_py_68____Runti["OpticsOrgan.__init__"] --> nRuntime_organs_eye_optics_py
  i_nEye___init__Runtime_organs_eye_system_py_98____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_optics_py
  i_nEye___init__Runtime_organs_eye_system_py_98____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_optics_py
  i_nEye__processing_loopRuntime_organs_eye_system_py_585____Runt["Eye._processing_loop"] --> nRuntime_organs_eye_optics_py
  i_nTestEyeOrganArchitecturalForensics_test_13_calibration_diagn["TestEyeOrganArchitecturalForensics.test_13_calibration_diagnostics_confidence_propagation"] --> nRuntime_organs_eye_optics_py
  i_nTestEyeOrganArchitecturalForensics_test_13_calibration_diagn["TestEyeOrganArchitecturalForensics.test_13_calibration_diagnostics_confidence_propagation"] --> nRuntime_organs_eye_optics_py
  i_nTestEyeOrganArchitecturalForensics_test_13_calibration_diagn["TestEyeOrganArchitecturalForensics.test_13_calibration_diagnostics_confidence_propagation"] --> nRuntime_organs_eye_optics_py
  i_nEyeForensicEngine__verify_p8_calibration_loggingRuntime_tool["EyeForensicEngine._verify_p8_calibration_logging"] --> nRuntime_organs_eye_optics_py
  i_nEyeForensicEngine__verify_p8_calibration_loggingRuntime_tool["EyeForensicEngine._verify_p8_calibration_logging"] --> nRuntime_organs_eye_optics_py
  i_nEyeForensicEngine__verify_p8_calibration_loggingRuntime_tool["EyeForensicEngine._verify_p8_calibration_logging"] --> nRuntime_organs_eye_optics_py
  i_nEyeForensicEngine__verify_p8_calibration_loggingRuntime_tool["EyeForensicEngine._verify_p8_calibration_logging"] --> nRuntime_organs_eye_optics_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CalibrationEngineWrapper.calibrate` L42 -> `ConfidenceDistribution` [CALL/LIVE_WIRED]
1. `CalibrationEngineWrapper.calibrate` L51 -> `EyeDiagnostics` [CALL/LIVE_WIRED]
1. `OpticsOrgan.__init__` L68 -> `OpticsOrgan.__init__` [CALL/LIVE_WIRED]
1. `OpticsOrgan.process_incoming_stream` L81 -> `EnvironmentalMeasurements` [CALL/LIVE_WIRED]
1. `OpticsOrgan.process_incoming_stream` L90 -> `EnvironmentalMeasurements` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 11 & 14: Continuous Calibration & Diagnostics Engine. Implements ICalibrationEngine to assess dynamic health and calculate separate confidence trust vectors (sensor, optical, tracking, geome*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at Runtime/organs/eye/optics.py:75, 86 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 75,86).
- Dead callables in this file: `OpticsOrgan.process_incoming_stream` L70.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/eye/representation.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/representation.py:1-333` (verified length 333 lines, 14239 bytes).
- Classes: `VisualPersistenceBuffer` L23-307 (bases: ITrackingEngine, 5 methods); `PerceptualRepresentationOrgan` L313-333 (bases: object, 3 methods).
- Owned state: instance attributes `VisualPersistenceBuffer.config` L30, `VisualPersistenceBuffer.active_tracks` L31, `VisualPersistenceBuffer.cpp_estimation` L32, `VisualPersistenceBuffer._python_existence` L37, `PerceptualRepresentationOrgan.config` L318, `PerceptualRepresentationOrgan.buffer` L319
- Concurrency evidence: none detected
- In-edges: 13, out-edges: 18.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/eye/system.py` x5 (e.g. `VisualPersistenceBuffer.track`); `Runtime/organs/eye/representation.py` x4 (e.g. `VisualPersistenceBuffer._track_cpp`); `Runtime/runtime_verification/test_eye_organ_forensics.py` x4 (e.g. `VisualPersistenceBuffer.__init__`).

Outgoing callees/channels: `CALL MotionEstimate` x4; `CALL VisualEntity` x4; `CALL SpatialObservation` x2; `CALL VisualPersistenceBuffer._track_cpp` x1; `CALL VisualPersistenceBuffer._track_python` x1; `CALL MultiDimConfidence` x1; `CALL EstimatedEntity` x1; `CALL AppearanceBundle` x1; `CALL VisualPersistenceBuffer.__init__` x1; `CALL PerceptualStateDelta` x1; `CALL VisualPersistenceBuffer.get_active_entities` x1.

Evidence lines: `Runtime/organs/eye/representation.py:45 -> Runtime/organs/eye/representation.py:VisualPersistenceBuffer._track_cpp`, `Runtime/organs/eye/representation.py:47 -> Runtime/organs/eye/representation.py:VisualPersistenceBuffer._track_python`, `Runtime/organs/eye/representation.py:54 -> Runtime/organs/eye/models/eye_models.py:MultiDimConfidence`, `Runtime/organs/eye/representation.py:64 -> Runtime/organs/eye/models/eye_models.py:EstimatedEntity`, `Runtime/organs/eye/representation.py:135 -> Runtime/organs/eye/models/eye_models.py:SpatialObservation`, `Runtime/organs/eye/representation.py:146 -> Runtime/organs/eye/models/eye_models.py:AppearanceBundle`, `Runtime/organs/eye/representation.py:155 -> Runtime/organs/eye/models/eye_models.py:MotionEstimate`, `Runtime/organs/eye/representation.py:179 -> Runtime/organs/eye/models/eye_models.py:VisualEntity`.

```mermaid
flowchart LR
  nVisualPersistenceBuffer["VisualPersistenceBuffer (L23-307)"]
  nPerceptualRepresentationOrgan["PerceptualRepresentationOrgan (L313-333)"]
  nVisualPersistenceBuffer_track -->|"_track_cpp"| t_nVisualPersistenceBufferVisualPersistenceBuffer__track_cpp["VisualPersistenceBuffer._track_cpp @Runtime/organs/eye/representation.py"]
  nVisualPersistenceBuffer_track -->|"_track_python"| t_nVisualPersistenceBufferVisualPersistenceBuffer__track_python["VisualPersistenceBuffer._track_python @Runtime/organs/eye/representation.py"]
  nVisualPersistenceBuffer_get_active_entities -->|"MultiDimConfidence"| t_nMultiDimConfidenceMultiDimConfidence["MultiDimConfidence @Runtime/organs/eye/models/eye_models.py"]
  nVisualPersistenceBuffer_get_active_entities -->|"EstimatedEntity"| t_nEstimatedEntityEstimatedEntity["EstimatedEntity @Runtime/organs/eye/models/eye_models.py"]
  nVisualPersistenceBuffer__track_cpp -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nVisualPersistenceBuffer__track_cpp -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nVisualPersistenceBuffer__track_cpp -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nVisualPersistenceBuffer__track_cpp -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
  nVisualPersistenceBuffer__track_python -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nVisualPersistenceBuffer__track_python -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nVisualPersistenceBuffer__track_python -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
  nPerceptualRepresentationOrgan___init__ -->|"__init__"| t_nVisualPersistenceBufferVisualPersistenceBuffer___init__["VisualPersistenceBuffer.__init__ @Runtime/organs/eye/representation.py"]
  nPerceptualRepresentationOrgan_commit_transaction -->|"PerceptualStateDelta"| t_nPerceptualStateDeltaPerceptualStateDelta["PerceptualStateDelta @Runtime/organs/eye/models/eye_models.py"]
  nPerceptualRepresentationOrgan_get_active_entities -->|"get_active_entities"| t_nVisualPersistenceBufferVisualPersistenceBuffer_get_active_en["VisualPersistenceBuffer.get_active_entities @Runtime/organs/eye/representation.py"]
  i_nVisualPersistenceBuffer_trackRuntime_organs_eye_representati["VisualPersistenceBuffer.track"] --> nRuntime_organs_eye_representation_py
  i_nVisualPersistenceBuffer_trackRuntime_organs_eye_representati["VisualPersistenceBuffer.track"] --> nRuntime_organs_eye_representation_py
  i_nPerceptualRepresentationOrgan___init__Runtime_organs_eye_rep["PerceptualRepresentationOrgan.__init__"] --> nRuntime_organs_eye_representation_py
  i_nPerceptualRepresentationOrgan_get_active_entitiesRuntime_org["PerceptualRepresentationOrgan.get_active_entities"] --> nRuntime_organs_eye_representation_py
  i_nLegacyEvidenceWrapper_apply_temporal_decayRuntime_organs_eye["LegacyEvidenceWrapper.apply_temporal_decay"] --> nRuntime_organs_eye_representation_py
  i_nEye___init__Runtime_organs_eye_system_py_96____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_representation_py
  i_nEye___init__Runtime_organs_eye_system_py_96____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_representation_py
  i_nEye__processing_loopRuntime_organs_eye_system_py_423____Runt["Eye._processing_loop"] --> nRuntime_organs_eye_representation_py
  i_nEye__processing_loopRuntime_organs_eye_system_py_426____Runt["Eye._processing_loop"] --> nRuntime_organs_eye_representation_py
  i_nTestEyeOrganArchitecturalForensics_test_12_bayesian_existenc["TestEyeOrganArchitecturalForensics.test_12_bayesian_existence_uncertainty_update"] --> nRuntime_organs_eye_representation_py
  i_nTestEyeOrganArchitecturalForensics_test_12_bayesian_existenc["TestEyeOrganArchitecturalForensics.test_12_bayesian_existence_uncertainty_update"] --> nRuntime_organs_eye_representation_py
  i_nTestEyeOrganArchitecturalForensics_test_12_bayesian_existenc["TestEyeOrganArchitecturalForensics.test_12_bayesian_existence_uncertainty_update"] --> nRuntime_organs_eye_representation_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `VisualPersistenceBuffer.track` L45 -> `VisualPersistenceBuffer._track_cpp` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer.track` L47 -> `VisualPersistenceBuffer._track_python` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer.get_active_entities` L54 -> `MultiDimConfidence` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer.get_active_entities` L64 -> `EstimatedEntity` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_cpp` L135 -> `SpatialObservation` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_cpp` L146 -> `AppearanceBundle` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_cpp` L155 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_cpp` L179 -> `VisualEntity` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_python` L245 -> `SpatialObservation` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_python` L252 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_python` L254 -> `VisualEntity` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_python` L271 -> `VisualEntity` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_python` L275 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `VisualPersistenceBuffer._track_python` L295 -> `VisualEntity` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 6: Visual Persistence Buffer. Tracks visual entity continuity without semantic classification. Runs C++-accelerated tracking or Python fallback tracking.*.
- [INFERRED] The file is a Runtime module wired through 12 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 18 verified out-edge(s) and 13 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PerceptualRepresentationOrgan.commit_transaction` L321, `PerceptualRepresentationOrgan.get_active_entities` L332.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/eye/retina.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/retina.py:1-863` (verified length 863 lines, 38630 bytes).
- Classes: `RetinaEngineState` L29-32 (bases: str,Enum, 0 methods); `RetinalFeatureExtractor` L143-469 (bases: object, 4 methods); `RetinaProcessorWrapper` L472-803 (bases: IRetinaProcessor, 6 methods); `RetinaOrgan` L809-863 (bases: object, 2 methods).
- Module functions: `cpp_desc_to_bundle()` L35.
- Owned state: instance attributes `RetinaProcessorWrapper.width` L484, `RetinaProcessorWrapper.height` L485, `RetinaProcessorWrapper.decay` L486, `RetinaProcessorWrapper.cpp_processor` L487, `RetinaProcessorWrapper.feature_extractor` L488, `RetinaProcessorWrapper.cpp_call_count` L491, `RetinaProcessorWrapper.python_call_count` L492, `RetinaProcessorWrapper.cpp_failure_count` L493, `RetinaProcessorWrapper.fallback_reason` L494, `RetinaProcessorWrapper.engine_state` L518, `RetinaProcessorWrapper._fallback_prev_frame_gray` L523, `RetinaProcessorWrapper._fallback_prev_frame_np` L524 (+4 more)
- Concurrency evidence: none detected
- In-edges: 39, out-edges: 27.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/eye/retina.py` x14 (e.g. `RetinalFeatureExtractor._to_numpy_image`); `Runtime/runtime_verification/test_eye_organ_forensics.py` x14 (e.g. `RetinalFeatureExtractor.extract_region_descriptors`); `Runtime/tools/eye_forensic_engine.py` x6 (e.g. `RetinaProcessorWrapper.__init__`); `Runtime/organs/eye/system.py` x5 (e.g. `RetinaProcessorWrapper.__init__`).

Outgoing callees/channels: `CALL RetinalDescriptorBundle` x9; `CALL RetinaProcessorWrapper._ensure_bgr_buffer` x4; `CALL RetinalFeatureExtractor._to_numpy_image` x3; `CALL RetinaPayload` x3; `CALL RetinalFeatureExtractor._compute_descriptors` x2; `CALL cpp_desc_to_bundle` x2; `CALL CanonicalModelRegistry.get_instance` x1; `CALL RetinalFeatureExtractor.extract_frame_descriptors` x1; `CALL RetinalFeatureExtractor.extract_region_descriptors` x1; `CALL RetinaOrgan.__init__` x1.

Evidence lines: `Runtime/organs/eye/retina.py:104 -> Runtime/organs/eye/models/eye_models.py:RetinalDescriptorBundle`, `Runtime/organs/eye/retina.py:199 -> Runtime/organs/eye/retina.py:RetinalFeatureExtractor._to_numpy_image`, `Runtime/organs/eye/retina.py:201 -> Runtime/organs/eye/models/eye_models.py:RetinalDescriptorBundle`, `Runtime/organs/eye/retina.py:211 -> Runtime/organs/eye/retina.py:RetinalFeatureExtractor._to_numpy_image`, `Runtime/organs/eye/retina.py:213 -> Runtime/organs/eye/retina.py:RetinalFeatureExtractor._compute_descriptors`, `Runtime/organs/eye/retina.py:237 -> Runtime/organs/eye/retina.py:RetinalFeatureExtractor._to_numpy_image`, `Runtime/organs/eye/retina.py:239 -> Runtime/organs/eye/models/eye_models.py:RetinalDescriptorBundle`, `Runtime/organs/eye/retina.py:253 -> Runtime/organs/eye/models/eye_models.py:RetinalDescriptorBundle`.

```mermaid
flowchart LR
  nRetinaEngineState["RetinaEngineState (L29-32)"]
  nRetinalFeatureExtractor["RetinalFeatureExtractor (L143-469)"]
  nRetinaProcessorWrapper["RetinaProcessorWrapper (L472-803)"]
  nRetinaOrgan["RetinaOrgan (L809-863)"]
  ncpp_desc_to_bundle(["cpp_desc_to_bundle() L35"])
  ncpp_desc_to_bundle -->|"RetinalDescriptorBundle"| t_nRetinalDescriptorBundleRetinalDescriptorBundle["RetinalDescriptorBundle @Runtime/organs/eye/models/eye_models.py"]
  nRetinalFeatureExtractor_extract_frame_descriptors -->|"_to_numpy_image"| t_nRetinalFeatureExtractorRetinalFeatureExtractor__to_numpy_ima["RetinalFeatureExtractor._to_numpy_image @Runtime/organs/eye/retina.py"]
  nRetinalFeatureExtractor_extract_frame_descriptors -->|"RetinalDescriptorBundle"| t_nRetinalDescriptorBundleRetinalDescriptorBundle["RetinalDescriptorBundle @Runtime/organs/eye/models/eye_models.py"]
  nRetinalFeatureExtractor_extract_frame_descriptors -->|"_compute_descriptors"| t_nRetinalFeatureExtractorRetinalFeatureExtractor__compute_desc["RetinalFeatureExtractor._compute_descriptors @Runtime/organs/eye/retina.py"]
  nRetinalFeatureExtractor_extract_region_descriptors -->|"_to_numpy_image"| t_nRetinalFeatureExtractorRetinalFeatureExtractor__to_numpy_ima["RetinalFeatureExtractor._to_numpy_image @Runtime/organs/eye/retina.py"]
  nRetinalFeatureExtractor_extract_region_descriptors -->|"RetinalDescriptorBundle"| t_nRetinalDescriptorBundleRetinalDescriptorBundle["RetinalDescriptorBundle @Runtime/organs/eye/models/eye_models.py"]
  nRetinalFeatureExtractor_extract_region_descriptors -->|"_compute_descriptors"| t_nRetinalFeatureExtractorRetinalFeatureExtractor__compute_desc["RetinalFeatureExtractor._compute_descriptors @Runtime/organs/eye/retina.py"]
  nRetinalFeatureExtractor__compute_descriptors -->|"RetinalDescriptorBundle"| t_nRetinalDescriptorBundleRetinalDescriptorBundle["RetinalDescriptorBundle @Runtime/organs/eye/models/eye_models.py"]
  nRetinaProcessorWrapper___init__ -.->|"get_instance"| t_nCanonicalModelRegistryCanonicalModelRegistry_get_instance["CanonicalModelRegistry.get_instance @models/model_registry.py"]
  nRetinaProcessorWrapper_preprocess -->|"_ensure_bgr_buffer"| t_nRetinaProcessorWrapperRetinaProcessorWrapper__ensure_bgr_buf["RetinaProcessorWrapper._ensure_bgr_buffer @Runtime/organs/eye/retina.py"]
  nRetinaProcessorWrapper_preprocess -->|"RetinaPayload"| t_nRetinaPayloadRetinaPayload["RetinaPayload @Runtime/organs/eye/models/eye_models.py"]
  nRetinaProcessorWrapper_extract_frame_descriptors -->|"_ensure_bgr_buffer"| t_nRetinaProcessorWrapperRetinaProcessorWrapper__ensure_bgr_buf["RetinaProcessorWrapper._ensure_bgr_buffer @Runtime/organs/eye/retina.py"]
  nRetinaProcessorWrapper_extract_frame_descriptors -->|"RetinalDescriptorBundle"| t_nRetinalDescriptorBundleRetinalDescriptorBundle["RetinalDescriptorBundle @Runtime/organs/eye/models/eye_models.py"]
  nRetinaProcessorWrapper_extract_frame_descriptors -.->|"cpp_desc_to_bundle"| t_ncpp_desc_to_bundlecpp_desc_to_bundle["cpp_desc_to_bundle @Runtime/organs/eye/retina.py"]
  nRetinaProcessorWrapper_extract_frame_descriptors -->|"extract_frame_descriptors"| t_nRetinalFeatureExtractorRetinalFeatureExtractor_extract_frame["RetinalFeatureExtractor.extract_frame_descriptors @Runtime/organs/eye/retina.py"]
  nRetinaProcessorWrapper_extract_region_descriptors -->|"RetinalDescriptorBundle"| t_nRetinalDescriptorBundleRetinalDescriptorBundle["RetinalDescriptorBundle @Runtime/organs/eye/models/eye_models.py"]
  nRetinaProcessorWrapper_extract_region_descriptors -->|"_ensure_bgr_buffer"| t_nRetinaProcessorWrapperRetinaProcessorWrapper__ensure_bgr_buf["RetinaProcessorWrapper._ensure_bgr_buffer @Runtime/organs/eye/retina.py"]
  nRetinaProcessorWrapper_extract_region_descriptors -.->|"cpp_desc_to_bundle"| t_ncpp_desc_to_bundlecpp_desc_to_bundle["cpp_desc_to_bundle @Runtime/organs/eye/retina.py"]
  nRetinaProcessorWrapper_extract_region_descriptors -->|"extract_region_descriptors"| t_nRetinalFeatureExtractorRetinalFeatureExtractor_extract_regio["RetinalFeatureExtractor.extract_region_descriptors @Runtime/organs/eye/retina.py"]
  nRetinaOrgan___init__ -->|"__init__"| t_nRetinaOrganRetinaOrgan___init__["RetinaOrgan.__init__ @Runtime/organs/eye/retina.py"]
  i_nRetinalFeatureExtractor_extract_frame_descriptorsRuntime_org["RetinalFeatureExtractor.extract_frame_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinalFeatureExtractor_extract_frame_descriptorsRuntime_org["RetinalFeatureExtractor.extract_frame_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinalFeatureExtractor_extract_frame_descriptorsRuntime_org["RetinalFeatureExtractor.extract_frame_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinalFeatureExtractor_extract_region_descriptorsRuntime_or["RetinalFeatureExtractor.extract_region_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinalFeatureExtractor_extract_region_descriptorsRuntime_or["RetinalFeatureExtractor.extract_region_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinaProcessorWrapper_preprocessRuntime_organs_eye_retina_p["RetinaProcessorWrapper.preprocess"] --> nRuntime_organs_eye_retina_py
  i_nRetinaProcessorWrapper_extract_frame_descriptorsRuntime_orga["RetinaProcessorWrapper.extract_frame_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinaProcessorWrapper_extract_frame_descriptorsRuntime_orga["RetinaProcessorWrapper.extract_frame_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinaProcessorWrapper_extract_frame_descriptorsRuntime_orga["RetinaProcessorWrapper.extract_frame_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinaProcessorWrapper_extract_frame_descriptorsRuntime_orga["RetinaProcessorWrapper.extract_frame_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinaProcessorWrapper_extract_region_descriptorsRuntime_org["RetinaProcessorWrapper.extract_region_descriptors"] --> nRuntime_organs_eye_retina_py
  i_nRetinaProcessorWrapper_extract_region_descriptorsRuntime_org["RetinaProcessorWrapper.extract_region_descriptors"] --> nRuntime_organs_eye_retina_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `cpp_desc_to_bundle` L104 -> `RetinalDescriptorBundle` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor.extract_frame_descriptors` L199 -> `RetinalFeatureExtractor._to_numpy_image` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor.extract_frame_descriptors` L201 -> `RetinalDescriptorBundle` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor.extract_frame_descriptors` L211 -> `RetinalFeatureExtractor._to_numpy_image` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor.extract_frame_descriptors` L213 -> `RetinalFeatureExtractor._compute_descriptors` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor.extract_region_descriptors` L237 -> `RetinalFeatureExtractor._to_numpy_image` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor.extract_region_descriptors` L239 -> `RetinalDescriptorBundle` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor.extract_region_descriptors` L253 -> `RetinalDescriptorBundle` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor.extract_region_descriptors` L283 -> `RetinalDescriptorBundle` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor.extract_region_descriptors` L292 -> `RetinalFeatureExtractor._compute_descriptors` [CALL/LIVE_WIRED]
1. `RetinalFeatureExtractor._compute_descriptors` L433 -> `RetinalDescriptorBundle` [CALL/LIVE_WIRED]
1. `RetinaProcessorWrapper.__init__` L499 -> `CanonicalModelRegistry.get_instance` [CALL/CONDITIONAL]
1. `RetinaProcessorWrapper.preprocess` L566 -> `RetinaProcessorWrapper._ensure_bgr_buffer` [CALL/LIVE_WIRED]
1. `RetinaProcessorWrapper.preprocess` L571 -> `RetinaPayload` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 512, 597, 615, 696, 786)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Brain-Owned Retinal Feature Extractor (Phase 1B). Provides pure Python / NumPy fallback implementation when C++ core is absent or fails.  CONSTITUTIONAL INVARIANTS: 1*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 27 verified out-edge(s) and 39 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **DEFAULT_ZERO x7** at Runtime/organs/eye/retina.py:764, 765, 766, 831, 832, 835 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **BROAD_EXCEPT x5** at Runtime/organs/eye/retina.py:512, 597, 615, 696, 786 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x7 @ 764,765,766,831,832,835,838); BROAD_EXCEPT(x5 @ 512,597,615,696,786).
- Dead callables in this file: `RetinaOrgan.process_fusion` L821.
- 5 conditional wire(s) fire only under feature/config guards: CanonicalModelRegistry.get_instance, RetinaPayload, RetinaProcessorWrapper._ensure_bgr_buffer, cpp_desc_to_bundle, cpp_desc_to_bundle.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/eye/sensory_recorder.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/sensory_recorder.py:1-153` (verified length 153 lines, 6144 bytes).
- Classes: `SensoryRecorder` L13-153 (bases: object, 6 methods).
- Owned state: instance attributes `SensoryRecorder.log_path` L23, `SensoryRecorder.recording` L24, `SensoryRecorder._queue` L25, `SensoryRecorder._shutdown_event` L26, `SensoryRecorder._thread` L27
- Concurrency evidence: none detected
- In-edges: 17, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/eye/system.py` x5 (e.g. `SensoryRecorder.__init__`); `Runtime/runtime_verification/test_eye_organ_forensics.py` x5 (e.g. `SensoryRecorder.__init__`); `Runtime/tools/eye_forensic_engine.py` x5 (e.g. `SensoryRecorder.__init__`); `Runtime/organs/eye/sensory_recorder.py` x2 (e.g. `SensoryRecorder._write_packet_sync`).

Outgoing callees/channels: `QUEUE_PUT Queue.put_nowait` x3; `QUEUE_GET Queue.get_nowait` x2; `CALL SensoryRecorder._write_packet_sync` x2; `THREAD_START Thread.start` x1; `QUEUE_GET Queue.get` x1.

Evidence lines: `Runtime/organs/eye/sensory_recorder.py:41 -> external:Thread.start`, `Runtime/organs/eye/sensory_recorder.py:47 -> external:Queue.put_nowait`, `Runtime/organs/eye/sensory_recorder.py:60 -> external:Queue.put_nowait`, `Runtime/organs/eye/sensory_recorder.py:63 -> external:Queue.get_nowait`, `Runtime/organs/eye/sensory_recorder.py:67 -> external:Queue.put_nowait`, `Runtime/organs/eye/sensory_recorder.py:74 -> external:Queue.get`, `Runtime/organs/eye/sensory_recorder.py:82 -> Runtime/organs/eye/sensory_recorder.py:SensoryRecorder._write_packet_sync`, `Runtime/organs/eye/sensory_recorder.py:89 -> external:Queue.get_nowait`.

```mermaid
flowchart LR
  nSensoryRecorder["SensoryRecorder (L13-153)"]
  nSensoryRecorder_start_recording -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nSensoryRecorder_stop_recording -.->|"QUEUE_PUT"| t_nQueueQueue_put_nowait[["Queue.put_nowait"]]
  nSensoryRecorder_record_packet -.->|"QUEUE_PUT"| t_nQueueQueue_put_nowait[["Queue.put_nowait"]]
  nSensoryRecorder_record_packet -.->|"QUEUE_GET"| t_nQueueQueue_get_nowait[["Queue.get_nowait"]]
  nSensoryRecorder__writer_loop -.->|"QUEUE_GET"| t_nQueueQueue_get[["Queue.get"]]
  nSensoryRecorder__writer_loop -.->|"_write_packet_sync"| t_nSensoryRecorderSensoryRecorder__write_packet_sync["SensoryRecorder._write_packet_sync @Runtime/organs/eye/sensory_recorder.py"]
  nSensoryRecorder__writer_loop -.->|"QUEUE_GET"| t_nQueueQueue_get_nowait[["Queue.get_nowait"]]
  i_nSensoryRecorder__writer_loopRuntime_organs_eye_sensory_recor["SensoryRecorder._writer_loop"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nSensoryRecorder__writer_loopRuntime_organs_eye_sensory_recor["SensoryRecorder._writer_loop"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nEye___init__Runtime_organs_eye_system_py_104____Runtime_orga["Eye.__init__"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nEye___init__Runtime_organs_eye_system_py_104____Runtime_orga["Eye.__init__"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nEye___init__Runtime_organs_eye_system_py_107____Runtime_orga["Eye.__init__"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nEye_shutdownRuntime_organs_eye_system_py_175____Runtime_orga["Eye.shutdown"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nEye__processing_loopRuntime_organs_eye_system_py_617____Runt["Eye._processing_loop"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nTestEyeOrganArchitecturalForensics_test_21_sensory_recorder_["TestEyeOrganArchitecturalForensics.test_21_sensory_recorder_clean_drain_on_exit"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nTestEyeOrganArchitecturalForensics_test_21_sensory_recorder_["TestEyeOrganArchitecturalForensics.test_21_sensory_recorder_clean_drain_on_exit"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nTestEyeOrganArchitecturalForensics_test_21_sensory_recorder_["TestEyeOrganArchitecturalForensics.test_21_sensory_recorder_clean_drain_on_exit"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nTestEyeOrganArchitecturalForensics_test_21_sensory_recorder_["TestEyeOrganArchitecturalForensics.test_21_sensory_recorder_clean_drain_on_exit"] --> nRuntime_organs_eye_sensory_recorder_py
  i_nTestEyeOrganArchitecturalForensics_test_21_sensory_recorder_["TestEyeOrganArchitecturalForensics.test_21_sensory_recorder_clean_drain_on_exit"] --> nRuntime_organs_eye_sensory_recorder_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SensoryRecorder.start_recording` L41 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `SensoryRecorder.stop_recording` L47 -> `Queue.put_nowait` [QUEUE_PUT/CONDITIONAL]
1. `SensoryRecorder.record_packet` L60 -> `Queue.put_nowait` [QUEUE_PUT/CONDITIONAL]
1. `SensoryRecorder.record_packet` L63 -> `Queue.get_nowait` [QUEUE_GET/CONDITIONAL]
1. `SensoryRecorder.record_packet` L67 -> `Queue.put_nowait` [QUEUE_PUT/CONDITIONAL]
1. `SensoryRecorder._writer_loop` L74 -> `Queue.get` [QUEUE_GET/CONDITIONAL]
1. `SensoryRecorder._writer_loop` L82 -> `SensoryRecorder._write_packet_sync` [CALL/CONDITIONAL]
1. `SensoryRecorder._writer_loop` L89 -> `Queue.get_nowait` [QUEUE_GET/CONDITIONAL]
1. `SensoryRecorder._writer_loop` L91 -> `SensoryRecorder._write_packet_sync` [CALL/CONDITIONAL]

Error path: 9 handler(s) degrade silently (lines 33, 48, 64, 68, 75, 83, 92)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem 15: Asynchronous Sensory Recorder (Phase 1C). Records physical parameters, camera frames, and computed packets into an append-only JSON lines log file using a non-blocking background queue. *.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 9 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 9 verified out-edge(s) and 17 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x5** at Runtime/organs/eye/sensory_recorder.py:33, 48, 64, 68, 75 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x4** at Runtime/organs/eye/sensory_recorder.py:33, 48, 83, 92 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **HARDCODED_WIN_PATH x1** at Runtime/organs/eye/sensory_recorder.py:22 — hardcodes a Windows path, breaking Law 20 hardware independence (Law 20 (implementation independence))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x5 @ 33,48,64,68,75); BROAD_EXCEPT(x4 @ 33,48,83,92); HARDCODED_WIN_PATH(x1 @ 22).
- Dead callables in this file: `SensoryRecorder._writer_loop` L71.
- 8 conditional wire(s) fire only under feature/config guards: Queue.put_nowait, Queue.put_nowait, Queue.get_nowait, Queue.put_nowait, Queue.get.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/organs/eye/system.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/system.py:1-757` (verified length 757 lines, 40671 bytes).
- Classes: `LegacyEvidenceWrapper` L32-53 (bases: object, 3 methods); `Eye` L56-757 (bases: IEye, 11 methods).
- Owned state: instance attributes `LegacyEvidenceWrapper.persistence_buffer` L38, `LegacyEvidenceWrapper.evidence_ledger` L39, `Eye.config` L67, `Eye.delta_callback` L68, `Eye.retina_processor` L81, `Eye.detection_adapter` L86, `Eye.depth_adapter` L90, `Eye.reid_tracker` L93, `Eye.persistence_buffer` L96, `Eye.physics_engine` L97, `Eye.calibration_engine` L98, `Eye.sensory_recorder` L104 (+25 more)
- Concurrency evidence: WHILE_TRUE, WHILE_TRUE_LOOP
- In-edges: 87, out-edges: 59.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/runtime_verification/test_eye_organ_forensics.py` x44 (e.g. `Eye.__init__`); `Runtime/tools/eye_forensic_engine.py` x12 (e.g. `Eye.__init__`); `Connector/adapters/camera.py` x8 (e.g. `Eye.__init__`); `Connector/adapters/screen.py` x6 (e.g. `Eye.__init__`); `Runtime/organs/eye/system.py` x5 (e.g. `LegacyEvidenceWrapper.__init__`); `observatory/backend/server.py` x4 (e.g. `Eye.__init__`); `Runtime/network/ws_server.py` x3 (e.g. `Eye.__init__`); `observatory/backend/test_what_ultron_sees.py` x3 (e.g. `Eye.__init__`); `Runtime/api.py` x2 (e.g. `Eye.__init__`).

Outgoing callees/channels: `CALL VisualPersistenceBuffer.track` x3; `THREAD_START Thread.start` x2; `QUEUE_PUT Queue.put_nowait` x2; `CALL SpatialObservation` x2; `CALL RawObservation` x2; `CALL AppearanceBundle` x2; `CALL MultiDimConfidence` x2; `CALL EstimatedEntity` x2; `CALL RetinaProcessorWrapper.__init__` x1; `CALL RetinaProcessorWrapper` x1; `CALL UnifiedDetectionAdapter.__init__` x1; `CALL UnifiedDetectionAdapter` x1.

Evidence lines: `Runtime/organs/eye/system.py:43 -> Runtime/organs/eye/representation.py:VisualPersistenceBuffer.track`, `Runtime/organs/eye/system.py:81 -> Runtime/organs/eye/retina.py:RetinaProcessorWrapper.__init__`, `Runtime/organs/eye/system.py:81 -> Runtime/organs/eye/retina.py:RetinaProcessorWrapper`, `Runtime/organs/eye/system.py:86 -> Runtime/organs/eye/detection_adapter.py:UnifiedDetectionAdapter.__init__`, `Runtime/organs/eye/system.py:86 -> Runtime/organs/eye/detection_adapter.py:UnifiedDetectionAdapter`, `Runtime/organs/eye/system.py:90 -> Runtime/organs/eye/depth_adapter.py:EdgeContrastDepthEstimator.__init__`, `Runtime/organs/eye/system.py:90 -> Runtime/organs/eye/depth_adapter.py:EdgeContrastDepthEstimator`, `Runtime/organs/eye/system.py:93 -> Runtime/organs/eye/tracking_adapter.py:ByteTrackReIDAdapter.__init__`.

```mermaid
flowchart LR
  nLegacyEvidenceWrapper["LegacyEvidenceWrapper (L32-53)"]
  nEye["Eye (L56-757)"]
  nLegacyEvidenceWrapper_apply_temporal_decay -->|"track"| t_nVisualPersistenceBufferVisualPersistenceBuffer_track["VisualPersistenceBuffer.track @Runtime/organs/eye/representation.py"]
  nEye___init__ -->|"__init__"| t_nRetinaProcessorWrapperRetinaProcessorWrapper___init__["RetinaProcessorWrapper.__init__ @Runtime/organs/eye/retina.py"]
  nEye___init__ -->|"RetinaProcessorWrapper"| t_nRetinaProcessorWrapperRetinaProcessorWrapper["RetinaProcessorWrapper @Runtime/organs/eye/retina.py"]
  nEye___init__ -->|"__init__"| t_nUnifiedDetectionAdapterUnifiedDetectionAdapter___init__["UnifiedDetectionAdapter.__init__ @Runtime/organs/eye/detection_adapter.py"]
  nEye___init__ -->|"UnifiedDetectionAdapter"| t_nUnifiedDetectionAdapterUnifiedDetectionAdapter["UnifiedDetectionAdapter @Runtime/organs/eye/detection_adapter.py"]
  nEye___init__ -->|"__init__"| t_nEdgeContrastDepthEstimatorEdgeContrastDepthEstimator___init_["EdgeContrastDepthEstimator.__init__ @Runtime/organs/eye/depth_adapter.py"]
  nEye___init__ -->|"EdgeContrastDepthEstimator"| t_nEdgeContrastDepthEstimatorEdgeContrastDepthEstimator["EdgeContrastDepthEstimator @Runtime/organs/eye/depth_adapter.py"]
  nEye___init__ -->|"__init__"| t_nByteTrackReIDAdapterByteTrackReIDAdapter___init__["ByteTrackReIDAdapter.__init__ @Runtime/organs/eye/tracking_adapter.py"]
  nEye___init__ -->|"ByteTrackReIDAdapter"| t_nByteTrackReIDAdapterByteTrackReIDAdapter["ByteTrackReIDAdapter @Runtime/organs/eye/tracking_adapter.py"]
  nEye___init__ -->|"__init__"| t_nVisualPersistenceBufferVisualPersistenceBuffer___init__["VisualPersistenceBuffer.__init__ @Runtime/organs/eye/representation.py"]
  nEye___init__ -->|"VisualPersistenceBuffer"| t_nVisualPersistenceBufferVisualPersistenceBuffer["VisualPersistenceBuffer @Runtime/organs/eye/representation.py"]
  nEye___init__ -->|"__init__"| t_nPhysicsEngineWrapperPhysicsEngineWrapper___init__["PhysicsEngineWrapper.__init__ @Runtime/organs/eye/estimation.py"]
  nEye___init__ -->|"PhysicsEngineWrapper"| t_nPhysicsEngineWrapperPhysicsEngineWrapper["PhysicsEngineWrapper @Runtime/organs/eye/estimation.py"]
  nEye___init__ -->|"__init__"| t_nCalibrationEngineWrapperCalibrationEngineWrapper___init__["CalibrationEngineWrapper.__init__ @Runtime/organs/eye/optics.py"]
  nEye___init__ -->|"CalibrationEngineWrapper"| t_nCalibrationEngineWrapperCalibrationEngineWrapper["CalibrationEngineWrapper @Runtime/organs/eye/optics.py"]
  nEye___init__ -->|"__init__"| t_nSensoryRecorderSensoryRecorder___init__["SensoryRecorder.__init__ @Runtime/organs/eye/sensory_recorder.py"]
  nEye___init__ -->|"SensoryRecorder"| t_nSensoryRecorderSensoryRecorder["SensoryRecorder @Runtime/organs/eye/sensory_recorder.py"]
  nEye___init__ -->|"start_recording"| t_nSensoryRecorderSensoryRecorder_start_recording["SensoryRecorder.start_recording @Runtime/organs/eye/sensory_recorder.py"]
  nEye___init__ -->|"EyeDiagnostics"| t_nEyeDiagnosticsEyeDiagnostics["EyeDiagnostics @Runtime/organs/eye/models/eye_models.py"]
  nEye___init__ -->|"ConfidenceDistribution"| t_nConfidenceDistributionConfidenceDistribution["ConfidenceDistribution @Runtime/organs/eye/models/eye_models.py"]
  nEye___init__ -->|"__init__"| t_nPerceptualEstimationOrganPerceptualEstimationOrgan___init__["PerceptualEstimationOrgan.__init__ @Runtime/organs/eye/estimation.py"]
  nEye___init__ -->|"PerceptualEstimationOrgan"| t_nPerceptualEstimationOrganPerceptualEstimationOrgan["PerceptualEstimationOrgan @Runtime/organs/eye/estimation.py"]
  nEye___init__ -->|"__init__"| t_nLegacyEvidenceWrapperLegacyEvidenceWrapper___init__["LegacyEvidenceWrapper.__init__ @Runtime/organs/eye/system.py"]
  nEye_initialize -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nEye_shutdown -->|"stop_recording"| t_nSensoryRecorderSensoryRecorder_stop_recording["SensoryRecorder.stop_recording @Runtime/organs/eye/sensory_recorder.py"]
  nEye_process_measurement_stream -.->|"QUEUE_PUT"| t_nQueueQueue_put_nowait[["Queue.put_nowait"]]
  nEye_process_measurement_stream -.->|"QUEUE_GET"| t_nQueueQueue_get_nowait[["Queue.get_nowait"]]
  nEye_get_correlated_observation_packet -->|"get_observation_at"| t_nEyeEye_get_observation_at["Eye.get_observation_at @Runtime/organs/eye/system.py"]
  nEye_get_correlated_observation_packet -->|"get_latest_observation"| t_nEyeEye_get_latest_observation["Eye.get_latest_observation @Runtime/organs/eye/system.py"]
  nEye__processing_loop -.->|"QUEUE_GET"| t_nQueueQueue_get[["Queue.get"]]
  nEye__processing_loop -.->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/eye/models/eye_models.py"]
  nEye__processing_loop -.->|"preprocess"| t_nRetinaProcessorWrapperRetinaProcessorWrapper_preprocess["RetinaProcessorWrapper.preprocess @Runtime/organs/eye/retina.py"]
  nEye__processing_loop -.->|"_update_virtual_saccade"| t_nEyeEye__update_virtual_saccade["Eye._update_virtual_saccade @Runtime/organs/eye/system.py"]
  nEye__processing_loop -.->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nEye__processing_loop -.->|"RawObservation"| t_nRawObservationRawObservation["RawObservation @Runtime/organs/eye/models/eye_models.py"]
  nEye__processing_loop -.->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nEye__processing_loop -.->|"detect"| t_nUnifiedDetectionAdapterUnifiedDetectionAdapter_detect["UnifiedDetectionAdapter.detect @Runtime/organs/eye/detection_adapter.py"]
  nEye__processing_loop -.->|"detect"| t_nEdgeContrastDepthEstimatorEdgeContrastDepthEstimator_detect["EdgeContrastDepthEstimator.detect @Runtime/organs/eye/depth_adapter.py"]
  nEye__processing_loop -.->|"add_evidence"| t_nLegacyEvidenceWrapperLegacyEvidenceWrapper_add_evidence["LegacyEvidenceWrapper.add_evidence @Runtime/organs/eye/system.py"]
  nEye__processing_loop -.->|"track"| t_nByteTrackReIDAdapterByteTrackReIDAdapter_track["ByteTrackReIDAdapter.track @Runtime/organs/eye/tracking_adapter.py"]
  nEye__processing_loop -.->|"track"| t_nVisualPersistenceBufferVisualPersistenceBuffer_track["VisualPersistenceBuffer.track @Runtime/organs/eye/representation.py"]
  nEye__processing_loop -.->|"validate_physics"| t_nPhysicsEngineWrapperPhysicsEngineWrapper_validate_physics["PhysicsEngineWrapper.validate_physics @Runtime/organs/eye/estimation.py"]
  nEye__processing_loop -.->|"extract_frame_descriptors"| t_nRetinaProcessorWrapperRetinaProcessorWrapper_extract_frame_d["RetinaProcessorWrapper.extract_frame_descriptors @Runtime/organs/eye/retina.py"]
  nEye__processing_loop -.->|"extract_region_descriptors"| t_nRetinaProcessorWrapperRetinaProcessorWrapper_extract_region_["RetinaProcessorWrapper.extract_region_descriptors @Runtime/organs/eye/retina.py"]
  nEye__processing_loop -.->|"LiveCameraState"| t_nLiveCameraStateLiveCameraState["LiveCameraState @Runtime/organs/eye/models/eye_models.py"]
  nEye__processing_loop -.->|"calibrate"| t_nCalibrationEngineWrapperCalibrationEngineWrapper_calibrate["CalibrationEngineWrapper.calibrate @Runtime/organs/eye/optics.py"]
  nEye__processing_loop -.->|"ObservationPacket"| t_nObservationPacketObservationPacket["ObservationPacket @Runtime/organs/eye/models/eye_models.py"]
  nEye__processing_loop -.->|"record_packet"| t_nSensoryRecorderSensoryRecorder_record_packet["SensoryRecorder.record_packet @Runtime/organs/eye/sensory_recorder.py"]
  nEye__processing_loop -.->|"MultiDimConfidence"| t_nMultiDimConfidenceMultiDimConfidence["MultiDimConfidence @Runtime/organs/eye/models/eye_models.py"]
  nEye__processing_loop -.->|"EstimatedEntity"| t_nEstimatedEntityEstimatedEntity["EstimatedEntity @Runtime/organs/eye/models/eye_models.py"]
  nEye__processing_loop -.->|"PerceptualStateDelta"| t_nPerceptualStateDeltaPerceptualStateDelta["PerceptualStateDelta @Runtime/organs/eye/models/eye_models.py"]
  nEye__processing_loop -.->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  i_nmount_organsRuntime_api_py_141____Runtime_organs_eye_system_["mount_organs"] --> nRuntime_organs_eye_system_py
  i_nmount_organsRuntime_api_py_141____Runtime_organs_eye_system_["mount_organs"] --> nRuntime_organs_eye_system_py
  i_nEye___init__Runtime_organs_eye_system_py_142____Runtime_orga["Eye.__init__"] --> nRuntime_organs_eye_system_py
  i_nEye_get_correlated_observation_packetRuntime_organs_eye_syst["Eye.get_correlated_observation_packet"] --> nRuntime_organs_eye_system_py
  i_nEye_get_correlated_observation_packetRuntime_organs_eye_syst["Eye.get_correlated_observation_packet"] --> nRuntime_organs_eye_system_py
  i_nEye__processing_loopRuntime_organs_eye_system_py_320____Runt["Eye._processing_loop"] --> nRuntime_organs_eye_system_py
  i_nEye__processing_loopRuntime_organs_eye_system_py_390____Runt["Eye._processing_loop"] --> nRuntime_organs_eye_system_py
  i_n_get_remote_eye_organRuntime_network_ws_server_py_563____Run["_get_remote_eye_organ"] --> nRuntime_organs_eye_system_py
  i_n_get_remote_eye_organRuntime_network_ws_server_py_563____Run["_get_remote_eye_organ"] --> nRuntime_organs_eye_system_py
  i_n_get_remote_eye_organRuntime_network_ws_server_py_564____Run["_get_remote_eye_organ"] --> nRuntime_organs_eye_system_py
  i_nTestEyeOrganArchitecturalForensics_test_01_eye_construction_["TestEyeOrganArchitecturalForensics.test_01_eye_construction_and_subsystem_instantiation"] --> nRuntime_organs_eye_system_py
  i_nTestEyeOrganArchitecturalForensics_test_01_eye_construction_["TestEyeOrganArchitecturalForensics.test_01_eye_construction_and_subsystem_instantiation"] --> nRuntime_organs_eye_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LegacyEvidenceWrapper.apply_temporal_decay` L43 -> `VisualPersistenceBuffer.track` [CALL/LIVE_WIRED]
1. `Eye.__init__` L81 -> `RetinaProcessorWrapper.__init__` [CALL/LIVE_WIRED]
1. `Eye.__init__` L81 -> `RetinaProcessorWrapper` [CALL/LIVE_WIRED]
1. `Eye.__init__` L86 -> `UnifiedDetectionAdapter.__init__` [CALL/LIVE_WIRED]
1. `Eye.__init__` L86 -> `UnifiedDetectionAdapter` [CALL/LIVE_WIRED]
1. `Eye.__init__` L90 -> `EdgeContrastDepthEstimator.__init__` [CALL/LIVE_WIRED]
1. `Eye.__init__` L90 -> `EdgeContrastDepthEstimator` [CALL/LIVE_WIRED]
1. `Eye.__init__` L93 -> `ByteTrackReIDAdapter.__init__` [CALL/LIVE_WIRED]
1. `Eye.__init__` L93 -> `ByteTrackReIDAdapter` [CALL/LIVE_WIRED]
1. `Eye.__init__` L96 -> `VisualPersistenceBuffer.__init__` [CALL/LIVE_WIRED]
1. `Eye.__init__` L96 -> `VisualPersistenceBuffer` [CALL/LIVE_WIRED]
1. `Eye.__init__` L97 -> `PhysicsEngineWrapper.__init__` [CALL/LIVE_WIRED]
1. `Eye.__init__` L97 -> `PhysicsEngineWrapper` [CALL/LIVE_WIRED]
1. `Eye.__init__` L98 -> `CalibrationEngineWrapper.__init__` [CALL/LIVE_WIRED]

Error path: 12 handler(s) degrade silently (lines 189, 193, 261, 310, 382, 413, 424, 689, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Legacy Subsystem 4 Wrapper to handle temporal decay updates in old tests. Bounded to N=100 items with FIFO eviction to prevent unbounded memory accumulation.*.
- [INFERRED] The file is a Runtime module wired through 37 in-scope import(s).
- [INFERRED] Its 12 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 59 verified out-edge(s) and 87 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x9** at Runtime/organs/eye/system.py:701, 424, 382, 413, 689, 310 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x3** at Runtime/organs/eye/system.py:189, 193, 261 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **DEFAULT_ZERO x2** at Runtime/organs/eye/system.py:393, 579 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **WHILE_TRUE x1** at Runtime/organs/eye/system.py:230 — unbounded loop (Law 4 / 05 §3.4)
- **WHILE_TRUE_LOOP x1** at Runtime/organs/eye/system.py:230 — unbounded loop inside a function (canon)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x9 @ 701,424,382,413,689,310,692,689,692); SILENT_EXCEPT_PASS(x3 @ 189,193,261); DEFAULT_ZERO(x2 @ 393,579); WHILE_TRUE(x1 @ 230); PRINT_DEBUG(x1 @ 702); WHILE_TRUE_LOOP(x1 @ 230).
- Dead callables in this file: `LegacyEvidenceWrapper.apply_temporal_decay` L41, `Eye.query_interface` L146, `Eye._processing_loop` L245, `Eye.query` L722.
- 32 conditional wire(s) fire only under feature/config guards: Queue.put_nowait, Queue.get_nowait, Queue.put_nowait, Queue.get, ClockSync.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/organs/eye/tracking_adapter.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/eye/tracking_adapter.py:1-179` (verified length 179 lines, 8480 bytes).
- Classes: `ByteTrackReIDAdapter` L12-179 (bases: ITrackingEngine, 3 methods).
- Owned state: instance attributes `ByteTrackReIDAdapter.reid_threshold` L19, `ByteTrackReIDAdapter.max_occlusion_frames` L20, `ByteTrackReIDAdapter._active_tracks` L21
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/eye_forensic_engine.py` x5 (e.g. `ByteTrackReIDAdapter.__init__`); `Runtime/organs/eye/system.py` x3 (e.g. `ByteTrackReIDAdapter.__init__`); `Runtime/organs/eye/tracking_adapter.py` x1 (e.g. `ByteTrackReIDAdapter.compute_embedding_similarity`).

Outgoing callees/channels: `CALL VisualEntity` x3; `CALL MotionEstimate` x3; `CALL ByteTrackReIDAdapter.compute_embedding_similarity` x1.

Evidence lines: `Runtime/organs/eye/tracking_adapter.py:54 -> Runtime/organs/eye/models/eye_models.py:VisualEntity`, `Runtime/organs/eye/tracking_adapter.py:58 -> Runtime/organs/eye/models/eye_models.py:MotionEstimate`, `Runtime/organs/eye/tracking_adapter.py:83 -> Runtime/organs/eye/tracking_adapter.py:ByteTrackReIDAdapter.compute_embedding_similarity`, `Runtime/organs/eye/tracking_adapter.py:131 -> Runtime/organs/eye/models/eye_models.py:VisualEntity`, `Runtime/organs/eye/tracking_adapter.py:135 -> Runtime/organs/eye/models/eye_models.py:MotionEstimate`, `Runtime/organs/eye/tracking_adapter.py:162 -> Runtime/organs/eye/models/eye_models.py:VisualEntity`, `Runtime/organs/eye/tracking_adapter.py:166 -> Runtime/organs/eye/models/eye_models.py:MotionEstimate`.

```mermaid
flowchart LR
  nByteTrackReIDAdapter["ByteTrackReIDAdapter (L12-179)"]
  nByteTrackReIDAdapter_track -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
  nByteTrackReIDAdapter_track -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nByteTrackReIDAdapter_track -->|"compute_embedding_similarity"| t_nByteTrackReIDAdapterByteTrackReIDAdapter_compute_embedding_s["ByteTrackReIDAdapter.compute_embedding_similarity @Runtime/organs/eye/tracking_adapter.py"]
  i_nEye___init__Runtime_organs_eye_system_py_93____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_tracking_adapter_py
  i_nEye___init__Runtime_organs_eye_system_py_93____Runtime_organ["Eye.__init__"] --> nRuntime_organs_eye_tracking_adapter_py
  i_nEye__processing_loopRuntime_organs_eye_system_py_421____Runt["Eye._processing_loop"] --> nRuntime_organs_eye_tracking_adapter_py
  i_nByteTrackReIDAdapter_trackRuntime_organs_eye_tracking_adapte["ByteTrackReIDAdapter.track"] --> nRuntime_organs_eye_tracking_adapter_py
  i_nEyeForensicEngine__verify_p6_trackingRuntime_tools_eye_foren["EyeForensicEngine._verify_p6_tracking"] --> nRuntime_organs_eye_tracking_adapter_py
  i_nEyeForensicEngine__verify_p6_trackingRuntime_tools_eye_foren["EyeForensicEngine._verify_p6_tracking"] --> nRuntime_organs_eye_tracking_adapter_py
  i_nEyeForensicEngine__verify_p6_trackingRuntime_tools_eye_foren["EyeForensicEngine._verify_p6_tracking"] --> nRuntime_organs_eye_tracking_adapter_py
  i_nEyeForensicEngine__verify_p6_trackingRuntime_tools_eye_foren["EyeForensicEngine._verify_p6_tracking"] --> nRuntime_organs_eye_tracking_adapter_py
  i_nEyeForensicEngine__verify_p6_trackingRuntime_tools_eye_foren["EyeForensicEngine._verify_p6_tracking"] --> nRuntime_organs_eye_tracking_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ByteTrackReIDAdapter.track` L54 -> `VisualEntity` [CALL/LIVE_WIRED]
1. `ByteTrackReIDAdapter.track` L58 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `ByteTrackReIDAdapter.track` L83 -> `ByteTrackReIDAdapter.compute_embedding_similarity` [CALL/LIVE_WIRED]
1. `ByteTrackReIDAdapter.track` L131 -> `VisualEntity` [CALL/LIVE_WIRED]
1. `ByteTrackReIDAdapter.track` L135 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `ByteTrackReIDAdapter.track` L162 -> `VisualEntity` [CALL/LIVE_WIRED]
1. `ByteTrackReIDAdapter.track` L166 -> `MotionEstimate` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Visual Re-ID & Occlusion Tracking Engine for Eye Organ. Extracts visual feature embeddings (Re-ID vectors) and maintains consistent VisualEntity tracking UUIDs across video frames, handling occlusion.*.
- [INFERRED] The file is a Runtime module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 7 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/manipulator/action_mapper.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/action_mapper.py:1-121` (verified length 121 lines, 4622 bytes).
- Classes: `ActionMapper` L16-121 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x3 (e.g. `ActionMapper.map_decision_to_command`); `Runtime/organs/manipulator/system.py` x1 (e.g. `ActionMapper.map_decision_to_command`).

Outgoing callees/channels: `CALL MovementPrimitive` x5; `CALL MotorActionToken` x1; `CALL ManipulatorCommand` x1.

Evidence lines: `Runtime/organs/manipulator/action_mapper.py:62 -> Runtime/organs/manipulator/manipulator_models.py:MotorActionToken`, `Runtime/organs/manipulator/action_mapper.py:82 -> Runtime/organs/manipulator/manipulator_models.py:MovementPrimitive`, `Runtime/organs/manipulator/action_mapper.py:87 -> Runtime/organs/manipulator/manipulator_models.py:MovementPrimitive`, `Runtime/organs/manipulator/action_mapper.py:94 -> Runtime/organs/manipulator/manipulator_models.py:MovementPrimitive`, `Runtime/organs/manipulator/action_mapper.py:100 -> Runtime/organs/manipulator/manipulator_models.py:MovementPrimitive`, `Runtime/organs/manipulator/action_mapper.py:109 -> Runtime/organs/manipulator/manipulator_models.py:MovementPrimitive`, `Runtime/organs/manipulator/action_mapper.py:116 -> Runtime/organs/manipulator/manipulator_models.py:ManipulatorCommand`.

```mermaid
flowchart LR
  nActionMapper["ActionMapper (L16-121)"]
  nActionMapper_map_decision_to_command -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @Runtime/organs/manipulator/manipulator_models.py"]
  nActionMapper_map_decision_to_command -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @Runtime/organs/manipulator/manipulator_models.py"]
  nActionMapper_map_decision_to_command -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @Runtime/organs/manipulator/manipulator_models.py"]
  i_nManipulatorOrganSystem_execute_decisionRuntime_organs_manipu["ManipulatorOrganSystem.execute_decision"] --> nRuntime_organs_manipulator_action_mapper_py
  i_nManipulatorForensicEngine__audit_p3_action_mapperRuntime_too["ManipulatorForensicEngine._audit_p3_action_mapper"] --> nRuntime_organs_manipulator_action_mapper_py
  i_nManipulatorForensicEngine__audit_p3_action_mapperRuntime_too["ManipulatorForensicEngine._audit_p3_action_mapper"] --> nRuntime_organs_manipulator_action_mapper_py
  i_nManipulatorForensicEngine__audit_p3_action_mapperRuntime_too["ManipulatorForensicEngine._audit_p3_action_mapper"] --> nRuntime_organs_manipulator_action_mapper_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ActionMapper.map_decision_to_command` L62 -> `MotorActionToken` [CALL/LIVE_WIRED]
1. `ActionMapper.map_decision_to_command` L82 -> `MovementPrimitive` [CALL/LIVE_WIRED]
1. `ActionMapper.map_decision_to_command` L87 -> `MovementPrimitive` [CALL/LIVE_WIRED]
1. `ActionMapper.map_decision_to_command` L94 -> `MovementPrimitive` [CALL/LIVE_WIRED]
1. `ActionMapper.map_decision_to_command` L100 -> `MovementPrimitive` [CALL/LIVE_WIRED]
1. `ActionMapper.map_decision_to_command` L109 -> `MovementPrimitive` [CALL/LIVE_WIRED]
1. `ActionMapper.map_decision_to_command` L116 -> `ManipulatorCommand` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Stateless Internal Action Mapping Helper for the Manipulator Organ. Performs deterministic semantic translation of ApprovedDecision / ActionRequest into ManipulatorCommand DTO. May NOT own queues, cac*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 7 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/manipulator/actuators/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/__init__.py:1-4` (verified length 4 lines, 268 bytes).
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

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/manipulator/actuators/actuator_manager.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/actuator_manager.py:1-218` (verified length 218 lines, 9555 bytes).
- Classes: `ActuatorManager` L19-218 (bases: IActuatorManager, 15 methods).
- Owned state: instance attributes `ActuatorManager._lock` L28, `ActuatorManager.capability_registry` L29, `ActuatorManager._adapters` L30, `ActuatorManager._locks` L31, `ActuatorManager.calibration_profiles` L33, `ActuatorManager._is_dormant` L159
- Concurrency evidence: none detected
- In-edges: 35, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x13 (e.g. `ActuatorManager.__init__`); `ultron_cli.py` x11 (e.g. `ActuatorManager.__init__`); `systems/brain_builder.py` x3 (e.g. `ActuatorManager.__init__`); `systems/executive/connector_device_adapter.py` x3 (e.g. `ActuatorManager.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x3 (e.g. `ActuatorManager.__init__`); `Runtime/organs/manipulator/system.py` x2 (e.g. `ActuatorManager.__init__`).

Outgoing callees/channels: `CALL MotorFeedback` x5; `CALL CapabilityRegistry.__init__` x1; `CALL CapabilityRegistry` x1; `CALL HealthStatus` x1.

Evidence lines: `Runtime/organs/manipulator/actuators/actuator_manager.py:29 -> Runtime/core/registry/capability_registry.py:CapabilityRegistry.__init__`, `Runtime/organs/manipulator/actuators/actuator_manager.py:29 -> Runtime/organs/manipulator/actuators/capability_registry.py:CapabilityRegistry`, `Runtime/organs/manipulator/actuators/actuator_manager.py:80 -> Runtime/organs/manipulator/manipulator_models.py:MotorFeedback`, `Runtime/organs/manipulator/actuators/actuator_manager.py:93 -> Runtime/organs/manipulator/manipulator_models.py:MotorFeedback`, `Runtime/organs/manipulator/actuators/actuator_manager.py:108 -> Runtime/organs/manipulator/manipulator_models.py:MotorFeedback`, `Runtime/organs/manipulator/actuators/actuator_manager.py:130 -> Runtime/organs/manipulator/manipulator_models.py:MotorFeedback`, `Runtime/organs/manipulator/actuators/actuator_manager.py:142 -> Runtime/organs/manipulator/manipulator_models.py:MotorFeedback`, `Runtime/organs/manipulator/actuators/actuator_manager.py:193 -> models/cycle_models.py:HealthStatus`.

```mermaid
flowchart LR
  nActuatorManager["ActuatorManager (L19-218)"]
  nActuatorManager___init__ -->|"__init__"| t_nCapabilityRegistryCapabilityRegistry___init__["CapabilityRegistry.__init__ @Runtime/core/registry/capability_registry.py"]
  nActuatorManager___init__ -->|"CapabilityRegistry"| t_nCapabilityRegistryCapabilityRegistry["CapabilityRegistry @Runtime/organs/manipulator/actuators/capability_registry.py"]
  nActuatorManager_dispatch_command -->|"MotorFeedback"| t_nMotorFeedbackMotorFeedback["MotorFeedback @Runtime/organs/manipulator/manipulator_models.py"]
  nActuatorManager_get_health_status -.->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  i_nUltronConsole___init__ultron_cli_py_80____Runtime_organs_man["UltronConsole.__init__"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole___init__ultron_cli_py_83____Runtime_organs_man["UltronConsole.__init__"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole___init__ultron_cli_py_84____Runtime_organs_man["UltronConsole.__init__"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole_execute_mouse_moveultron_cli_py_139____Runtime["UltronConsole.execute_mouse_move"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole_execute_mouse_clickultron_cli_py_159____Runtim["UltronConsole.execute_mouse_click"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole_execute_keyboard_keyultron_cli_py_177____Runti["UltronConsole.execute_keyboard_key"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole_execute_keyboard_typeultron_cli_py_195____Runt["UltronConsole.execute_keyboard_type"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole_execute_mouse_double_clickultron_cli_py_215___["UltronConsole.execute_mouse_double_click"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole_execute_mouse_scrollultron_cli_py_233____Runti["UltronConsole.execute_mouse_scroll"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole_execute_mouse_dragultron_cli_py_251____Runtime["UltronConsole.execute_mouse_drag"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nUltronConsole_execute_keyboard_holdultron_cli_py_270____Runt["UltronConsole.execute_keyboard_hold"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_256____Runt["BrainBuilder.build_brain"] --> nRuntime_organs_manipulator_actuators_actuator_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ActuatorManager.__init__` L29 -> `CapabilityRegistry.__init__` [CALL/LIVE_WIRED]
1. `ActuatorManager.__init__` L29 -> `CapabilityRegistry` [CALL/LIVE_WIRED]
1. `ActuatorManager.dispatch_command` L80 -> `MotorFeedback` [CALL/LIVE_WIRED]
1. `ActuatorManager.dispatch_command` L93 -> `MotorFeedback` [CALL/CONDITIONAL]
1. `ActuatorManager.dispatch_command` L108 -> `MotorFeedback` [CALL/LIVE_WIRED]
1. `ActuatorManager.dispatch_command` L130 -> `MotorFeedback` [CALL/CONDITIONAL]
1. `ActuatorManager.dispatch_command` L142 -> `MotorFeedback` [CALL/LIVE_WIRED]
1. `ActuatorManager.get_health_status` L193 -> `HealthStatus` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 198)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Actuator Resource Allocation and Hardware Isolation Manager. Enforces single authority locking (Article XV) and routes primitive commands to connected physical/digital adapters. Canonical location: Ru*.
- [INFERRED] The file is a Runtime module wired through 9 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 8 verified out-edge(s) and 35 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/organs/manipulator/actuators/actuator_manager.py:198 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 198).
- Dead callables in this file: `ActuatorManager.get_actuator` L67, `ActuatorManager.wake_organ` L153, `ActuatorManager.sleep_organ` L163, `ActuatorManager.get_health_status` L189, `ActuatorManager.initialize` L203.
- 3 conditional wire(s) fire only under feature/config guards: MotorFeedback, MotorFeedback, HealthStatus.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/manipulator/actuators/base.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/base.py:1-32` (verified length 32 lines, 1017 bytes).
- Classes: `BaseActuatorAdapter` L8-32 (bases: ABC, 3 methods).
- Owned state: instance attributes `BaseActuatorAdapter.actuator_id` L15, `BaseActuatorAdapter.actuator_type` L16, `BaseActuatorAdapter.config` L17, `BaseActuatorAdapter._lock` L18, `BaseActuatorAdapter._status` L19
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nBaseActuatorAdapter["BaseActuatorAdapter (L8-32)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base class for all Manipulator Organ actuators (hardware output dispatchers). Decoupled from sensors to maintain clear separation of input/output bounds. Canonical location: Runtime/organs/manipulator*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/manipulator/actuators/capability_registry.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/capability_registry.py:1-48` (verified length 48 lines, 2104 bytes).
- Classes: `CapabilityRegistry` L10-48 (bases: object, 6 methods).
- Owned state: instance attributes `CapabilityRegistry._lock` L18, `CapabilityRegistry._capabilities` L19
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x6 (e.g. `CapabilityRegistry`); `Runtime/organs/manipulator/actuators/actuator_manager.py` x1 (e.g. `CapabilityRegistry`).

```mermaid
flowchart LR
  nCapabilityRegistry["CapabilityRegistry (L10-48)"]
  i_nActuatorManager___init__Runtime_organs_manipulator_actuators["ActuatorManager.__init__"] --> nRuntime_organs_manipulator_actuators_capability_registry_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_capability_registry_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_capability_registry_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_capability_registry_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_capability_registry_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_capability_registry_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_capability_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *First-class Actuator Capability Registry for Cognitive Brain Engine (Article X). Maintains active table of connected actuators and their exposed movement primitives. Canonical location: Runtime/organs*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `CapabilityRegistry.register_actuator` L21, `CapabilityRegistry.unregister_actuator` L27, `CapabilityRegistry.get_capabilities` L40, `CapabilityRegistry.list_registered_actuators` L45.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/manipulator/actuators/interfaces.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/interfaces.py:1-48` (verified length 48 lines, 1514 bytes).
- Classes: `IActuatorManager` L13-34 (bases: ABC, 4 methods); `IActuatorAdapter` L37-48 (bases: ABC, 2 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIActuatorManager["IActuatorManager (L13-34)"]
  nIActuatorAdapter["IActuatorAdapter (L37-48)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Actuator isolation and routing manager interface.*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/manipulator/actuators/keyboard.py`

### Q1. WHAT IS IT?

Module docstring: *KeyboardActuator — OS Keyboard Event Dispatcher. Canonical location: Runtime/organs/manipulator/actuators/  Uses pynput.keyboard.Controller to inject real OS-level input events. Graceful degradation: *

- Path: `Runtime/organs/manipulator/actuators/keyboard.py:1-191` (verified length 191 lines, 8474 bytes).
- Classes: `KeyboardActuator` L70-191 (bases: BaseActuatorAdapter,IActuatorAdapter, 4 methods).
- Module functions: `_resolve_key()` L60.
- Owned state: instance attributes `KeyboardActuator._last_pressed_key` L82, `KeyboardActuator._held_keys` L83, `KeyboardActuator._status` L176
- Concurrency evidence: SLEEP
- In-edges: 14, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x5 (e.g. `KeyboardActuator.__init__`); `ultron_cli.py` x4 (e.g. `KeyboardActuator.__init__`); `Runtime/organs/manipulator/system.py` x2 (e.g. `KeyboardActuator.__init__`); `systems/brain_builder.py` x1 (e.g. `KeyboardActuator.__init__`); `systems/executive/connector_device_adapter.py` x1 (e.g. `KeyboardActuator.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `KeyboardActuator.__init__`).

Outgoing callees/channels: `CALL MotorFeedback` x1.

Evidence lines: `Runtime/organs/manipulator/actuators/keyboard.py:163 -> Runtime/organs/manipulator/manipulator_models.py:MotorFeedback`.

```mermaid
flowchart LR
  nKeyboardActuator["KeyboardActuator (L70-191)"]
  n_resolve_key(["_resolve_key() L60"])
  nKeyboardActuator_dispatch_primitive -->|"MotorFeedback"| t_nMotorFeedbackMotorFeedback["MotorFeedback @Runtime/organs/manipulator/manipulator_models.py"]
  i_nUltronConsole___init__ultron_cli_py_82____Runtime_organs_man["UltronConsole.__init__"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nUltronConsole___init__ultron_cli_py_82____Runtime_organs_man["UltronConsole.__init__"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nUltronConsole_execute_key_comboultron_cli_py_282____Runtime_["UltronConsole.execute_key_combo"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nUltronConsole_execute_key_comboultron_cli_py_282____Runtime_["UltronConsole.execute_key_combo"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_260____Runt["BrainBuilder.build_brain"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nManipulatorOrganSystem___init__Runtime_organs_manipulator_sy["ManipulatorOrganSystem.__init__"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nManipulatorOrganSystem___init__Runtime_organs_manipulator_sy["ManipulatorOrganSystem.__init__"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_keyboard_py
  i_nManipulatorForensicEngine__audit_p10_physical_hardware_bound["ManipulatorForensicEngine._audit_p10_physical_hardware_boundary"] --> nRuntime_organs_manipulator_actuators_keyboard_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `KeyboardActuator.dispatch_primitive` L163 -> `MotorFeedback` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 105, 139, 154, 186)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *KeyboardActuator — OS Keyboard Event Dispatcher. Canonical location: Runtime/organs/manipulator/actuators/  Uses pynput.keyboard.Controller to inject real OS-level input events. Graceful degradation: *.
- [INFERRED] Class-level contract: *Keyboard Actuator — real OS key event dispatcher using pynput.  Dispatches physical keyboard primitives to the operating system: - PRESS       → pynput keyDown (key held until RELEASE_KEY) - RELEASE_K*.
- [INFERRED] The file is a Runtime module wired through 6 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 14 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/organs/manipulator/actuators/keyboard.py:105, 154, 186 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SLEEP x2** at Runtime/organs/manipulator/actuators/keyboard.py:128, 148 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **SILENT_EXCEPT_PASS x2** at Runtime/organs/manipulator/actuators/keyboard.py:105, 139 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 105,154,186); SLEEP(x2 @ 128,148); SILENT_EXCEPT_PASS(x2 @ 105,139).
- Dead callables in this file: `KeyboardActuator.dispatch_primitive` L93, `KeyboardActuator.execute` L173.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/organs/manipulator/actuators/motor_queue.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/motor_queue.py:1-152` (verified length 152 lines, 6136 bytes).
- Classes: `MotorQueue` L16-152 (bases: object, 12 methods).
- Owned state: instance attributes `MotorQueue._lock` L25, `MotorQueue._not_empty` L26, `MotorQueue._queue` L28, `MotorQueue._paused` L29, `MotorQueue._emergency_stop` L30
- Concurrency evidence: none detected
- In-edges: 24, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x21 (e.g. `MotorQueue.__init__`); `Runtime/organs/manipulator/system.py` x2 (e.g. `MotorQueue.__init__`); `Runtime/organs/manipulator/actuators/motor_queue.py` x1 (e.g. `MotorQueue._merge_kinematic_primitives`).

Outgoing callees/channels: `CALL MotorQueue._merge_kinematic_primitives` x1; `CALL MovementPrimitive` x1.

Evidence lines: `Runtime/organs/manipulator/actuators/motor_queue.py:40 -> Runtime/organs/manipulator/actuators/motor_queue.py:MotorQueue._merge_kinematic_primitives`, `Runtime/organs/manipulator/actuators/motor_queue.py:139 -> Runtime/organs/manipulator/manipulator_models.py:MovementPrimitive`.

```mermaid
flowchart LR
  nMotorQueue["MotorQueue (L16-152)"]
  nMotorQueue_enqueue -->|"_merge_kinematic_primitives"| t_nMotorQueueMotorQueue__merge_kinematic_primitives["MotorQueue._merge_kinematic_primitives @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nMotorQueue__merge_kinematic_primitives -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @Runtime/organs/manipulator/manipulator_models.py"]
  i_nMotorQueue_enqueueRuntime_organs_manipulator_actuators_motor["MotorQueue.enqueue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorOrganSystem___init__Runtime_organs_manipulator_sy["ManipulatorOrganSystem.__init__"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorOrganSystem___init__Runtime_organs_manipulator_sy["ManipulatorOrganSystem.__init__"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorForensicEngine__audit_p5_motor_queueRuntime_tools["ManipulatorForensicEngine._audit_p5_motor_queue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorForensicEngine__audit_p5_motor_queueRuntime_tools["ManipulatorForensicEngine._audit_p5_motor_queue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorForensicEngine__audit_p5_motor_queueRuntime_tools["ManipulatorForensicEngine._audit_p5_motor_queue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorForensicEngine__audit_p5_motor_queueRuntime_tools["ManipulatorForensicEngine._audit_p5_motor_queue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorForensicEngine__audit_p5_motor_queueRuntime_tools["ManipulatorForensicEngine._audit_p5_motor_queue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorForensicEngine__audit_p5_motor_queueRuntime_tools["ManipulatorForensicEngine._audit_p5_motor_queue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorForensicEngine__audit_p5_motor_queueRuntime_tools["ManipulatorForensicEngine._audit_p5_motor_queue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorForensicEngine__audit_p5_motor_queueRuntime_tools["ManipulatorForensicEngine._audit_p5_motor_queue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
  i_nManipulatorForensicEngine__audit_p5_motor_queueRuntime_tools["ManipulatorForensicEngine._audit_p5_motor_queue"] --> nRuntime_organs_manipulator_actuators_motor_queue_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MotorQueue.enqueue` L40 -> `MotorQueue._merge_kinematic_primitives` [CALL/LIVE_WIRED]
1. `MotorQueue._merge_kinematic_primitives` L139 -> `MovementPrimitive` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe Priority Motor Queue for the Manipulator Organ. Supports priority scheduling, cancellation, pause/resume, kinematic trajectory merging, and emergency interrupt clearing. Canonical location*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 24 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `MotorQueue.cancel_command` L59, `MotorQueue.cancel_session` L69, `MotorQueue.pause` L79, `MotorQueue.resume` L85, `MotorQueue.is_paused` L92.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/manipulator/actuators/mouse.py`

### Q1. WHAT IS IT?

Module docstring: *MouseActuator — OS Mouse Event Dispatcher. Canonical location: Runtime/organs/manipulator/actuators/  Uses pynput.mouse.Controller to inject real OS-level mouse input events. Graceful degradation: If *

- Path: `Runtime/organs/manipulator/actuators/mouse.py:1-242` (verified length 242 lines, 11027 bytes).
- Classes: `MouseActuator` L52-242 (bases: BaseActuatorAdapter,IActuatorAdapter, 4 methods).
- Module functions: `_resolve_button()` L40.
- Owned state: instance attributes `MouseActuator._current_pos` L71, `MouseActuator._held_buttons` L72, `MouseActuator._status` L219
- Concurrency evidence: SLEEP
- In-edges: 14, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x5 (e.g. `MouseActuator.__init__`); `ultron_cli.py` x2 (e.g. `MouseActuator.__init__`); `Runtime/organs/manipulator/actuators/mouse.py` x2 (e.g. `_resolve_button`); `Runtime/organs/manipulator/system.py` x2 (e.g. `MouseActuator.__init__`); `systems/brain_builder.py` x1 (e.g. `MouseActuator.__init__`); `systems/executive/connector_device_adapter.py` x1 (e.g. `MouseActuator.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `MouseActuator.__init__`).

Outgoing callees/channels: `CALL _resolve_button` x2; `CALL MotorFeedback` x1.

Evidence lines: `Runtime/organs/manipulator/actuators/mouse.py:113 -> Runtime/organs/manipulator/actuators/mouse.py:_resolve_button`, `Runtime/organs/manipulator/actuators/mouse.py:206 -> Runtime/organs/manipulator/manipulator_models.py:MotorFeedback`, `Runtime/organs/manipulator/actuators/mouse.py:225 -> Runtime/organs/manipulator/actuators/mouse.py:_resolve_button`.

```mermaid
flowchart LR
  nMouseActuator["MouseActuator (L52-242)"]
  n_resolve_button(["_resolve_button() L40"])
  nMouseActuator_dispatch_primitive -->|"_resolve_button"| t_n_resolve_button_resolve_button["_resolve_button @Runtime/organs/manipulator/actuators/mouse.py"]
  nMouseActuator_dispatch_primitive -->|"MotorFeedback"| t_nMotorFeedbackMotorFeedback["MotorFeedback @Runtime/organs/manipulator/manipulator_models.py"]
  nMouseActuator_execute -->|"_resolve_button"| t_n_resolve_button_resolve_button["_resolve_button @Runtime/organs/manipulator/actuators/mouse.py"]
  i_nUltronConsole___init__ultron_cli_py_81____Runtime_organs_man["UltronConsole.__init__"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nUltronConsole___init__ultron_cli_py_81____Runtime_organs_man["UltronConsole.__init__"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nBrainBuilder_build_brainsystems_brain_builder_py_259____Runt["BrainBuilder.build_brain"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nConnectorDeviceAdapter_execute_actionsystems_executive_conne["ConnectorDeviceAdapter.execute_action"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nBrainBuilder_build_brainsystems_language_backup_brain_builde["BrainBuilder.build_brain"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nMouseActuator_dispatch_primitiveRuntime_organs_manipulator_a["MouseActuator.dispatch_primitive"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nMouseActuator_executeRuntime_organs_manipulator_actuators_mo["MouseActuator.execute"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nManipulatorOrganSystem___init__Runtime_organs_manipulator_sy["ManipulatorOrganSystem.__init__"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nManipulatorOrganSystem___init__Runtime_organs_manipulator_sy["ManipulatorOrganSystem.__init__"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_mouse_py
  i_nManipulatorForensicEngine__audit_p10_physical_hardware_bound["ManipulatorForensicEngine._audit_p10_physical_hardware_boundary"] --> nRuntime_organs_manipulator_actuators_mouse_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MouseActuator.dispatch_primitive` L113 -> `_resolve_button` [CALL/LIVE_WIRED]
1. `MouseActuator.dispatch_primitive` L206 -> `MotorFeedback` [CALL/LIVE_WIRED]
1. `MouseActuator.execute` L225 -> `_resolve_button` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 101, 188, 197, 238)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *MouseActuator — OS Mouse Event Dispatcher. Canonical location: Runtime/organs/manipulator/actuators/  Uses pynput.mouse.Controller to inject real OS-level mouse input events. Graceful degradation: If *.
- [INFERRED] Class-level contract: *Mouse Actuator — real OS mouse event dispatcher using pynput.  Dispatches physical mouse primitives to the operating system: - MOVE         → pynput moveTo(x, y) - DRAG         → pynput moveTo(x, y) -*.
- [INFERRED] The file is a Runtime module wired through 6 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 14 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/organs/manipulator/actuators/mouse.py:101, 197, 238 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at Runtime/organs/manipulator/actuators/mouse.py:101, 188 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SLEEP x1** at Runtime/organs/manipulator/actuators/mouse.py:153 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 101,197,238); SILENT_EXCEPT_PASS(x2 @ 101,188); SLEEP(x1 @ 153).
- Dead callables in this file: `MouseActuator.dispatch_primitive` L89, `MouseActuator.execute` L216.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/organs/manipulator/actuators/screen.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/screen.py:1-28` (verified length 28 lines, 1115 bytes).
- Classes: `ScreenActuator` L5-28 (bases: BaseActuatorAdapter, 2 methods).
- Owned state: instance attributes `ScreenActuator._status` L15
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_all_actions_proof.py` x2 (e.g. `ScreenActuator.__init__`).

```mermaid
flowchart LR
  nScreenActuator["ScreenActuator (L5-28)"]
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nRuntime_organs_manipulator_actuators_screen_py
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nRuntime_organs_manipulator_actuators_screen_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 1 handler(s) degrade silently (line 26)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Actuator controlling screen display overlays, notification UI rendering, or virtual frames. Canonical location: Runtime/organs/manipulator/actuators/*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/organs/manipulator/actuators/screen.py:26 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 26).
- Dead callables in this file: `ScreenActuator.execute` L13.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/manipulator/actuators/session.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/session.py:1-88` (verified length 88 lines, 3230 bytes).
- Classes: `SessionMetrics` L8-18 (bases: object, 0 methods); `ManipulationSessionTracker` L21-88 (bases: object, 8 methods).
- Owned state: instance attributes `ManipulationSessionTracker.session_id` L29, `ManipulationSessionTracker.session_name` L30, `ManipulationSessionTracker.start_time` L31, `ManipulationSessionTracker.end_time` L32, `ManipulationSessionTracker.is_active` L33, `ManipulationSessionTracker.tokens` L34, `ManipulationSessionTracker.metrics` L35
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x6 (e.g. `ManipulationSessionTracker.__init__`).

```mermaid
flowchart LR
  nSessionMetrics["SessionMetrics (L8-18)"]
  nManipulationSessionTracker["ManipulationSessionTracker (L21-88)"]
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_actuators_session_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_actuators_session_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_actuators_session_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_actuators_session_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_actuators_session_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_actuators_session_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Session execution performance metrics.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ManipulationSessionTracker.get_active_session_id` L47, `ManipulationSessionTracker.record_action_enqueued` L65, `ManipulationSessionTracker.close_session` L83.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/manipulator/actuators/speaker.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/speaker.py:1-29` (verified length 29 lines, 1151 bytes).
- Classes: `SpeakerActuator` L5-29 (bases: BaseActuatorAdapter, 2 methods).
- Owned state: instance attributes `SpeakerActuator._status` L15
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_all_actions_proof.py` x2 (e.g. `SpeakerActuator.__init__`).

```mermaid
flowchart LR
  nSpeakerActuator["SpeakerActuator (L5-29)"]
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nRuntime_organs_manipulator_actuators_speaker_py
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nRuntime_organs_manipulator_actuators_speaker_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 1 handler(s) degrade silently (line 27)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Vocal speaker synthesizer actuator wrapping local sound system players. Canonical location: Runtime/organs/manipulator/actuators/*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/organs/manipulator/actuators/speaker.py:27 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 27).
- Dead callables in this file: `SpeakerActuator.execute` L13.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/manipulator/actuators/touch.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/actuators/touch.py:1-58` (verified length 58 lines, 2312 bytes).
- Classes: `TouchActuator` L15-58 (bases: BaseActuatorAdapter,IActuatorAdapter, 4 methods).
- Owned state: instance attributes `TouchActuator._last_coords` L24, `TouchActuator._status` L55
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_all_actions_proof.py` x2 (e.g. `TouchActuator.__init__`); `Runtime/tools/manipulator_forensic_engine.py` x2 (e.g. `TouchActuator.__init__`).

Outgoing callees/channels: `CALL MotorFeedback` x1.

Evidence lines: `Runtime/organs/manipulator/actuators/touch.py:43 -> Runtime/organs/manipulator/manipulator_models.py:MotorFeedback`.

```mermaid
flowchart LR
  nTouchActuator["TouchActuator (L15-58)"]
  nTouchActuator_dispatch_primitive -->|"MotorFeedback"| t_nMotorFeedbackMotorFeedback["MotorFeedback @Runtime/organs/manipulator/manipulator_models.py"]
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nRuntime_organs_manipulator_actuators_touch_py
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nRuntime_organs_manipulator_actuators_touch_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_touch_py
  i_nManipulatorForensicEngine__audit_p6_actuator_manager_locking["ManipulatorForensicEngine._audit_p6_actuator_manager_locking"] --> nRuntime_organs_manipulator_actuators_touch_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TouchActuator.dispatch_primitive` L43 -> `MotorFeedback` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Touch / Haptic Actuator implementing IActuatorAdapter and BaseActuatorAdapter. Simulates touch gestures (Tap, Swipe, Pinch, Zoom, LongPress). Canonical location: Runtime/organs/manipulator/actuators/*.
- [INFERRED] The file is a Runtime module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `TouchActuator.get_capabilities` L26, `TouchActuator.dispatch_primitive` L36, `TouchActuator.execute` L52.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/manipulator/execution_journal.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/execution_journal.py:1-87` (verified length 87 lines, 3369 bytes).
- Classes: `ExecutionJournal` L11-87 (bases: object, 10 methods).
- Owned state: instance attributes `ExecutionJournal._lock` L20, `ExecutionJournal.max_capacity` L21, `ExecutionJournal._entries` L22
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x8 (e.g. `ExecutionJournal.__init__`); `Runtime/organs/manipulator/system.py` x2 (e.g. `ExecutionJournal.__init__`).

```mermaid
flowchart LR
  nExecutionJournal["ExecutionJournal (L11-87)"]
  i_nManipulatorOrganSystem___init__Runtime_organs_manipulator_sy["ManipulatorOrganSystem.__init__"] --> nRuntime_organs_manipulator_execution_journal_py
  i_nManipulatorOrganSystem___init__Runtime_organs_manipulator_sy["ManipulatorOrganSystem.__init__"] --> nRuntime_organs_manipulator_execution_journal_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_execution_journal_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_execution_journal_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_execution_journal_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_execution_journal_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_execution_journal_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_execution_journal_py
  i_nManipulatorForensicEngine_journal_workerRuntime_tools_manipu["ManipulatorForensicEngine.journal_worker"] --> nRuntime_organs_manipulator_execution_journal_py
  i_nManipulatorForensicEngine__audit_p8_execution_journal_sessio["ManipulatorForensicEngine._audit_p8_execution_journal_session"] --> nRuntime_organs_manipulator_execution_journal_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe Audit Log for the Manipulator Organ. Records motor tokens, plans, feedback, verification results, and latencies for replay, debugging, and learning optimization. Canonical location: Runtim*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ExecutionJournal.get_entry` L32, `ExecutionJournal.get_entries_by_token` L64, `ExecutionJournal.get_entries_by_session` L69, `ExecutionJournal.get_recent_entries` L74, `ExecutionJournal.clear` L79.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `Runtime/organs/manipulator/interfaces.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/interfaces.py:1-69` (verified length 69 lines, 2217 bytes).
- Classes: `IManipulatorOrgan` L12-41 (bases: ABC, 5 methods); `ITrajectoryEngine` L44-59 (bases: ABC, 1 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIManipulatorOrgan["IManipulatorOrgan (L12-41)"]
  nITrajectoryEngine["ITrajectoryEngine (L44-59)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Primary control and execution interface for the Manipulator Organ.*.
- [INFERRED] The file is a Runtime module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/manipulator/manipulator_models.py`

### Q1. WHAT IS IT?

Module docstring: *Runtime Manipulator Organ dataclasses and enums. Re-exported from canonical models.manipulator_models.*

- Path: `Runtime/organs/manipulator/manipulator_models.py:1-30` (verified length 30 lines, 653 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 49, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x25 (e.g. `MotorActionToken`); `Runtime/organs/manipulator/action_mapper.py` x7 (e.g. `MotorActionToken`); `Runtime/organs/manipulator/actuators/actuator_manager.py` x5 (e.g. `MotorFeedback`); `Runtime/organs/manipulator/system.py` x5 (e.g. `ManipulationContext`); `Runtime/organs/manipulator/verification_engine.py` x3 (e.g. `VerificationResult`); `Runtime/organs/manipulator/actuators/keyboard.py` x1 (e.g. `MotorFeedback`); `Runtime/organs/manipulator/actuators/motor_queue.py` x1 (e.g. `MovementPrimitive`); `Runtime/organs/manipulator/actuators/mouse.py` x1 (e.g. `MotorFeedback`); `Runtime/organs/manipulator/actuators/touch.py` x1 (e.g. `MotorFeedback`).

```mermaid
flowchart LR
  %% no callable definitions in this file
  i_nActionMapper_map_decision_to_commandRuntime_organs_manipulat["ActionMapper.map_decision_to_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActionMapper_map_decision_to_commandRuntime_organs_manipulat["ActionMapper.map_decision_to_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActionMapper_map_decision_to_commandRuntime_organs_manipulat["ActionMapper.map_decision_to_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActionMapper_map_decision_to_commandRuntime_organs_manipulat["ActionMapper.map_decision_to_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActionMapper_map_decision_to_commandRuntime_organs_manipulat["ActionMapper.map_decision_to_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActionMapper_map_decision_to_commandRuntime_organs_manipulat["ActionMapper.map_decision_to_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActionMapper_map_decision_to_commandRuntime_organs_manipulat["ActionMapper.map_decision_to_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActuatorManager_dispatch_commandRuntime_organs_manipulator_a["ActuatorManager.dispatch_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActuatorManager_dispatch_commandRuntime_organs_manipulator_a["ActuatorManager.dispatch_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActuatorManager_dispatch_commandRuntime_organs_manipulator_a["ActuatorManager.dispatch_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActuatorManager_dispatch_commandRuntime_organs_manipulator_a["ActuatorManager.dispatch_command"] --> nRuntime_organs_manipulator_manipulator_models_py
  i_nActuatorManager_dispatch_commandRuntime_organs_manipulator_a["ActuatorManager.dispatch_command"] --> nRuntime_organs_manipulator_manipulator_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Runtime Manipulator Organ dataclasses and enums. Re-exported from canonical models.manipulator_models.*.
- [INFERRED] The file is a Runtime module wired through 10 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 49 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/manipulator/organ.py`

### Q1. WHAT IS IT?

Module docstring: *Manipulator Organ export bridge. Re-exports ManipulatorOrganSystem from Runtime.organs.manipulator.system.*

- Path: `Runtime/organs/manipulator/organ.py:1-8` (verified length 8 lines, 223 bytes).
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

- [INFERRED] Stated intent: *Manipulator Organ export bridge. Re-exports ManipulatorOrganSystem from Runtime.organs.manipulator.system.*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/manipulator/system.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/system.py:1-269` (verified length 269 lines, 12926 bytes).
- Classes: `ManipulatorOrganSystem` L26-269 (bases: IManipulatorOrgan, 12 methods).
- Owned state: instance attributes `ManipulatorOrganSystem._lock` L40, `ManipulatorOrganSystem.queue` L41, `ManipulatorOrganSystem.journal` L42, `ManipulatorOrganSystem.actuator_manager` L43, `ManipulatorOrganSystem.current_context` L57, `ManipulatorOrganSystem._is_running` L58, `ManipulatorOrganSystem._worker_thread` L59, `ManipulatorOrganSystem._is_dormant` L63, `ManipulatorOrganSystem.name` L65
- Concurrency evidence: SLEEP
- In-edges: 53, out-edges: 21.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_all_actions_proof.py` x24 (e.g. `ManipulatorOrganSystem.__init__`); `Runtime/tools/manipulator_forensic_engine.py` x13 (e.g. `ManipulatorOrganSystem.__init__`); `Runtime/tools/motor_action_proof.py` x7 (e.g. `ManipulatorOrganSystem.__init__`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x6 (e.g. `ManipulatorOrganSystem.__init__`); `Runtime/organs/manipulator/system.py` x3 (e.g. `ManipulatorOrganSystem.enqueue_command`).

Outgoing callees/channels: `CALL VerificationResult` x2; `CALL ExecutionJournalEntry` x2; `CALL MotorQueue.__init__` x1; `CALL MotorQueue` x1; `CALL ExecutionJournal.__init__` x1; `CALL ExecutionJournal` x1; `CALL ActuatorManager.__init__` x1; `CALL ActuatorManager` x1; `CALL KeyboardActuator.__init__` x1; `CALL KeyboardActuator` x1; `CALL MouseActuator.__init__` x1; `CALL MouseActuator` x1.

Evidence lines: `Runtime/organs/manipulator/system.py:41 -> Runtime/organs/manipulator/actuators/motor_queue.py:MotorQueue.__init__`, `Runtime/organs/manipulator/system.py:41 -> Runtime/organs/manipulator/actuators/motor_queue.py:MotorQueue`, `Runtime/organs/manipulator/system.py:42 -> Runtime/organs/manipulator/execution_journal.py:ExecutionJournal.__init__`, `Runtime/organs/manipulator/system.py:42 -> Runtime/organs/manipulator/execution_journal.py:ExecutionJournal`, `Runtime/organs/manipulator/system.py:43 -> Runtime/organs/manipulator/actuators/actuator_manager.py:ActuatorManager.__init__`, `Runtime/organs/manipulator/system.py:43 -> Runtime/organs/manipulator/actuators/actuator_manager.py:ActuatorManager`, `Runtime/organs/manipulator/system.py:47 -> Runtime/organs/manipulator/actuators/keyboard.py:KeyboardActuator.__init__`, `Runtime/organs/manipulator/system.py:47 -> Runtime/organs/manipulator/actuators/keyboard.py:KeyboardActuator`.

```mermaid
flowchart LR
  nManipulatorOrganSystem["ManipulatorOrganSystem (L26-269)"]
  nManipulatorOrganSystem___init__ -->|"__init__"| t_nMotorQueueMotorQueue___init__["MotorQueue.__init__ @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nManipulatorOrganSystem___init__ -->|"MotorQueue"| t_nMotorQueueMotorQueue["MotorQueue @Runtime/organs/manipulator/actuators/motor_queue.py"]
  nManipulatorOrganSystem___init__ -->|"__init__"| t_nExecutionJournalExecutionJournal___init__["ExecutionJournal.__init__ @Runtime/organs/manipulator/execution_journal.py"]
  nManipulatorOrganSystem___init__ -->|"ExecutionJournal"| t_nExecutionJournalExecutionJournal["ExecutionJournal @Runtime/organs/manipulator/execution_journal.py"]
  nManipulatorOrganSystem___init__ -->|"__init__"| t_nActuatorManagerActuatorManager___init__["ActuatorManager.__init__ @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nManipulatorOrganSystem___init__ -->|"ActuatorManager"| t_nActuatorManagerActuatorManager["ActuatorManager @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nManipulatorOrganSystem___init__ -.->|"__init__"| t_nKeyboardActuatorKeyboardActuator___init__["KeyboardActuator.__init__ @Runtime/organs/manipulator/actuators/keyboard.py"]
  nManipulatorOrganSystem___init__ -.->|"KeyboardActuator"| t_nKeyboardActuatorKeyboardActuator["KeyboardActuator @Runtime/organs/manipulator/actuators/keyboard.py"]
  nManipulatorOrganSystem___init__ -.->|"__init__"| t_nMouseActuatorMouseActuator___init__["MouseActuator.__init__ @Runtime/organs/manipulator/actuators/mouse.py"]
  nManipulatorOrganSystem___init__ -.->|"MouseActuator"| t_nMouseActuatorMouseActuator["MouseActuator @Runtime/organs/manipulator/actuators/mouse.py"]
  nManipulatorOrganSystem___init__ -->|"ManipulationContext"| t_nManipulationContextManipulationContext["ManipulationContext @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorOrganSystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nManipulatorOrganSystem_initialize -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nManipulatorOrganSystem_execute_decision -->|"map_decision_to_command"| t_nActionMapperActionMapper_map_decision_to_command["ActionMapper.map_decision_to_command @Runtime/organs/manipulator/action_mapper.py"]
  nManipulatorOrganSystem_execute_decision -->|"enqueue_command"| t_nManipulatorOrganSystemManipulatorOrganSystem_enqueue_command["ManipulatorOrganSystem.enqueue_command @Runtime/organs/manipulator/system.py"]
  nManipulatorOrganSystem_enqueue_command -->|"verify_state"| t_nManipulatorOrganSystemManipulatorOrganSystem_verify_state["ManipulatorOrganSystem.verify_state @Runtime/organs/manipulator/system.py"]
  nManipulatorOrganSystem_enqueue_command -->|"VerificationResult"| t_nVerificationResultVerificationResult["VerificationResult @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorOrganSystem_enqueue_command -->|"ExecutionJournalEntry"| t_nExecutionJournalEntryExecutionJournalEntry["ExecutionJournalEntry @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorOrganSystem__execution_loop -.->|"VerificationResult"| t_nVerificationResultVerificationResult["VerificationResult @Runtime/organs/manipulator/manipulator_models.py"]
  nManipulatorOrganSystem__execution_loop -.->|"update_context"| t_nManipulatorOrganSystemManipulatorOrganSystem_update_context["ManipulatorOrganSystem.update_context @Runtime/organs/manipulator/system.py"]
  nManipulatorOrganSystem__execution_loop -.->|"ExecutionJournalEntry"| t_nExecutionJournalEntryExecutionJournalEntry["ExecutionJournalEntry @Runtime/organs/manipulator/manipulator_models.py"]
  i_nManipulatorOrganSystem_execute_decisionRuntime_organs_manipu["ManipulatorOrganSystem.execute_decision"] --> nRuntime_organs_manipulator_system_py
  i_nManipulatorOrganSystem_enqueue_commandRuntime_organs_manipul["ManipulatorOrganSystem.enqueue_command"] --> nRuntime_organs_manipulator_system_py
  i_nManipulatorOrganSystem__execution_loopRuntime_organs_manipul["ManipulatorOrganSystem._execution_loop"] --> nRuntime_organs_manipulator_system_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_organs_manipulator_system_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_organs_manipulator_system_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_organs_manipulator_system_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_organs_manipulator_system_py
  i_nBoundaryConcurrencyForensicEngine_manipulator_motor_workerRu["BoundaryConcurrencyForensicEngine.manipulator_motor_worker"] --> nRuntime_organs_manipulator_system_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_organs_manipulator_system_py
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nRuntime_organs_manipulator_system_py
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nRuntime_organs_manipulator_system_py
  i_nrun_all_actionsRuntime_tools_manipulator_all_actions_proof_p["run_all_actions"] --> nRuntime_organs_manipulator_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ManipulatorOrganSystem.__init__` L41 -> `MotorQueue.__init__` [CALL/LIVE_WIRED]
1. `ManipulatorOrganSystem.__init__` L41 -> `MotorQueue` [CALL/LIVE_WIRED]
1. `ManipulatorOrganSystem.__init__` L42 -> `ExecutionJournal.__init__` [CALL/LIVE_WIRED]
1. `ManipulatorOrganSystem.__init__` L42 -> `ExecutionJournal` [CALL/LIVE_WIRED]
1. `ManipulatorOrganSystem.__init__` L43 -> `ActuatorManager.__init__` [CALL/LIVE_WIRED]
1. `ManipulatorOrganSystem.__init__` L43 -> `ActuatorManager` [CALL/LIVE_WIRED]
1. `ManipulatorOrganSystem.__init__` L47 -> `KeyboardActuator.__init__` [CALL/CONDITIONAL]
1. `ManipulatorOrganSystem.__init__` L47 -> `KeyboardActuator` [CALL/CONDITIONAL]
1. `ManipulatorOrganSystem.__init__` L48 -> `MouseActuator.__init__` [CALL/CONDITIONAL]
1. `ManipulatorOrganSystem.__init__` L48 -> `MouseActuator` [CALL/CONDITIONAL]
1. `ManipulatorOrganSystem.__init__` L57 -> `ManipulationContext` [CALL/LIVE_WIRED]
1. `ManipulatorOrganSystem.get_health_status` L70 -> `HealthStatus` [CALL/LIVE_WIRED]
1. `ManipulatorOrganSystem.initialize` L82 -> `Thread.start` [THREAD_START/LIVE_WIRED]
1. `ManipulatorOrganSystem.execute_decision` L135 -> `ActionMapper.map_decision_to_command` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 55, 95, 238)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Pure Orchestration Entrypoint for the Manipulator Organ (Universal Motor Intelligence Organ). Coordinates stage-by-stage cycle orchestration (Observe -> Plan -> Execute -> Verify). Does NOT perform in*.
- [INFERRED] The file is a Runtime module wired through 16 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 21 verified out-edge(s) and 53 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/organs/manipulator/system.py:55, 95, 238 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x2** at Runtime/organs/manipulator/system.py:189, 190 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SILENT_EXCEPT_PASS x2** at Runtime/organs/manipulator/system.py:55, 95 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SLEEP x1** at Runtime/organs/manipulator/system.py:231 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 55,95,238); DEFAULT_ZERO(x2 @ 189,190); SILENT_EXCEPT_PASS(x2 @ 55,95); SLEEP(x1 @ 231).
- Dead callables in this file: `ManipulatorOrganSystem.get_health_status` L67, `ManipulatorOrganSystem.emergency_stop` L193, `ManipulatorOrganSystem._execution_loop` L203.
- 7 conditional wire(s) fire only under feature/config guards: KeyboardActuator.__init__, KeyboardActuator, MouseActuator.__init__, MouseActuator, VerificationResult.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/organs/manipulator/trajectory_engine.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/trajectory_engine.py:1-75` (verified length 75 lines, 2753 bytes).
- Classes: `TrajectoryEngine` L9-75 (bases: ITrajectoryEngine, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x3 (e.g. `TrajectoryEngine`); `Runtime/organs/manipulator/trajectory_engine.py` x1 (e.g. `TrajectoryEngine._compute_profile_factor`).

Outgoing callees/channels: `CALL TrajectoryEngine._compute_profile_factor` x1.

Evidence lines: `Runtime/organs/manipulator/trajectory_engine.py:42 -> Runtime/organs/manipulator/trajectory_engine.py:TrajectoryEngine._compute_profile_factor`.

```mermaid
flowchart LR
  nTrajectoryEngine["TrajectoryEngine (L9-75)"]
  nTrajectoryEngine_generate_trajectory -->|"_compute_profile_factor"| t_nTrajectoryEngineTrajectoryEngine__compute_profile_factor["TrajectoryEngine._compute_profile_factor @Runtime/organs/manipulator/trajectory_engine.py"]
  i_nTrajectoryEngine_generate_trajectoryRuntime_organs_manipulat["TrajectoryEngine.generate_trajectory"] --> nRuntime_organs_manipulator_trajectory_engine_py
  i_nManipulatorForensicEngine__audit_p4_trajectory_engineRuntime["ManipulatorForensicEngine._audit_p4_trajectory_engine"] --> nRuntime_organs_manipulator_trajectory_engine_py
  i_nManipulatorForensicEngine__audit_p4_trajectory_engineRuntime["ManipulatorForensicEngine._audit_p4_trajectory_engine"] --> nRuntime_organs_manipulator_trajectory_engine_py
  i_nManipulatorForensicEngine__audit_p4_trajectory_engineRuntime["ManipulatorForensicEngine._audit_p4_trajectory_engine"] --> nRuntime_organs_manipulator_trajectory_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TrajectoryEngine.generate_trajectory` L42 -> `TrajectoryEngine._compute_profile_factor` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Organ Kinematic Trajectory Generator for the Manipulator Organ. Pure mathematical helper calculating smooth coordinate waypoints for movement primitives. Performs ZERO goal planning or decision making*.
- [INFERRED] The file is a Runtime module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at Runtime/organs/manipulator/trajectory_engine.py:46, 47 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 46,47).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/manipulator/verification_engine.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/manipulator/verification_engine.py:1-93` (verified length 93 lines, 3225 bytes).
- Classes: `VerificationEngine` L14-93 (bases: object, 3 methods).
- Owned state: instance attributes `VerificationEngine.tolerance` L22
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/manipulator_forensic_engine.py` x5 (e.g. `VerificationEngine`); `Runtime/organs/manipulator/verification_engine.py` x1 (e.g. `VerificationEngine._compute_euclidean_delta`); `Connector/actuators/verification_engine.py` x1 (e.g. `VerificationEngine._compute_euclidean_delta`).

Outgoing callees/channels: `CALL VerificationResult` x3; `CALL VerificationEngine._compute_euclidean_delta` x1.

Evidence lines: `Runtime/organs/manipulator/verification_engine.py:34 -> Runtime/organs/manipulator/manipulator_models.py:VerificationResult`, `Runtime/organs/manipulator/verification_engine.py:45 -> Runtime/organs/manipulator/manipulator_models.py:VerificationResult`, `Runtime/organs/manipulator/verification_engine.py:59 -> Runtime/organs/manipulator/verification_engine.py:VerificationEngine._compute_euclidean_delta`, `Runtime/organs/manipulator/verification_engine.py:69 -> Runtime/organs/manipulator/manipulator_models.py:VerificationResult`.

```mermaid
flowchart LR
  nVerificationEngine["VerificationEngine (L14-93)"]
  nVerificationEngine_verify_execution -->|"VerificationResult"| t_nVerificationResultVerificationResult["VerificationResult @Runtime/organs/manipulator/manipulator_models.py"]
  nVerificationEngine_verify_execution -->|"_compute_euclidean_delta"| t_nVerificationEngineVerificationEngine__compute_euclidean_delt["VerificationEngine._compute_euclidean_delta @Runtime/organs/manipulator/verification_engine.py"]
  i_nVerificationEngine_verify_executionRuntime_organs_manipulato["VerificationEngine.verify_execution"] --> nRuntime_organs_manipulator_verification_engine_py
  i_nManipulatorForensicEngine__audit_p7_verification_engineRunti["ManipulatorForensicEngine._audit_p7_verification_engine"] --> nRuntime_organs_manipulator_verification_engine_py
  i_nManipulatorForensicEngine__audit_p7_verification_engineRunti["ManipulatorForensicEngine._audit_p7_verification_engine"] --> nRuntime_organs_manipulator_verification_engine_py
  i_nManipulatorForensicEngine__audit_p7_verification_engineRunti["ManipulatorForensicEngine._audit_p7_verification_engine"] --> nRuntime_organs_manipulator_verification_engine_py
  i_nManipulatorForensicEngine__audit_p7_verification_engineRunti["ManipulatorForensicEngine._audit_p7_verification_engine"] --> nRuntime_organs_manipulator_verification_engine_py
  i_nManipulatorForensicEngine__audit_p7_verification_engineRunti["ManipulatorForensicEngine._audit_p7_verification_engine"] --> nRuntime_organs_manipulator_verification_engine_py
  i_nVerificationEngine_verify_executionConnector_actuators_verif["VerificationEngine.verify_execution"] --> nRuntime_organs_manipulator_verification_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `VerificationEngine.verify_execution` L34 -> `VerificationResult` [CALL/LIVE_WIRED]
1. `VerificationEngine.verify_execution` L45 -> `VerificationResult` [CALL/LIVE_WIRED]
1. `VerificationEngine.verify_execution` L59 -> `VerificationEngine._compute_euclidean_delta` [CALL/LIVE_WIRED]
1. `VerificationEngine.verify_execution` L69 -> `VerificationResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Organ Closed-Loop Verification Engine for the Manipulator Organ. Evaluates motor feedback, evidence sources, and positional error deltas to assert whether reality confirmed execution success.*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/mouth/__init__.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/mouth/__init__.py:1-34` (verified length 34 lines, 1027 bytes).
- Module functions: `__getattr__()` L14.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  n__getattr__(["__getattr__() L14"])
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a Runtime module wired through 13 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `__getattr__` L14.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `Runtime/organs/mouth/communication_memory.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/mouth/communication_memory.py:1-45` (verified length 45 lines, 1991 bytes).
- Classes: `MouthCommunicationMemoryStore` L5-45 (bases: object, 5 methods).
- Owned state: instance attributes `MouthCommunicationMemoryStore._lock` L12, `MouthCommunicationMemoryStore.current_utterance` L13, `MouthCommunicationMemoryStore.last_utterance` L14, `MouthCommunicationMemoryStore.cancelled_utterance` L15, `MouthCommunicationMemoryStore.queue_depth` L16
- Concurrency evidence: none detected
- In-edges: 19, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/mouth_forensic_engine.py` x10 (e.g. `MouthCommunicationMemoryStore.__init__`); `Runtime/organs/mouth/system.py` x9 (e.g. `MouthCommunicationMemoryStore.__init__`).

Outgoing callees/channels: `CALL MouthCommunicationMemory` x1.

Evidence lines: `Runtime/organs/mouth/communication_memory.py:40 -> Runtime/organs/mouth/mouth_models.py:MouthCommunicationMemory`.

```mermaid
flowchart LR
  nMouthCommunicationMemoryStore["MouthCommunicationMemoryStore (L5-45)"]
  nMouthCommunicationMemoryStore_get_snapshot -->|"MouthCommunicationMemory"| t_nMouthCommunicationMemoryMouthCommunicationMemory["MouthCommunicationMemory @Runtime/organs/mouth/mouth_models.py"]
  i_nMouthSystem___init__Runtime_organs_mouth_system_py_42____Run["MouthSystem.__init__"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthSystem___init__Runtime_organs_mouth_system_py_42____Run["MouthSystem.__init__"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthSystem_cancelRuntime_organs_mouth_system_py_172____Runt["MouthSystem.cancel"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthSystem_get_communication_memoryRuntime_organs_mouth_sys["MouthSystem.get_communication_memory"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthForensicEngine__verify_p4_memoryRuntime_tools_mouth_for["MouthForensicEngine._verify_p4_memory"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthForensicEngine__verify_p4_memoryRuntime_tools_mouth_for["MouthForensicEngine._verify_p4_memory"] --> nRuntime_organs_mouth_communication_memory_py
  i_nMouthForensicEngine__verify_p4_memoryRuntime_tools_mouth_for["MouthForensicEngine._verify_p4_memory"] --> nRuntime_organs_mouth_communication_memory_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MouthCommunicationMemoryStore.get_snapshot` L40 -> `MouthCommunicationMemory` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages organ-local operational memory for audio execution control. Stores current, last, cancelled, and queue depth for operational state queries. Does NOT store long-term dialogue history (which rem*.
- [INFERRED] The file is a Runtime module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 19 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/mouth/mouth_interfaces.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/mouth/mouth_interfaces.py:1-111` (verified length 111 lines, 3296 bytes).
- Classes: `IMouth` L11-59 (bases: ABC, 9 methods); `IVocalSynthesizer` L62-70 (bases: ABC, 1 methods); `ISpeakerDriver` L73-111 (bases: ABC, 7 methods).
- Owned state: module-level definitions only (3 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nIMouth["IMouth (L11-59)"]
  nIVocalSynthesizer["IVocalSynthesizer (L62-70)"]
  nISpeakerDriver["ISpeakerDriver (L73-111)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Control and processing interface for the central Mouth Organ coordinator. Exposes streaming audio controls (speak, cancel, pause, resume, flush_queue).*.
- [INFERRED] The file is a Runtime module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/mouth/mouth_models.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/mouth/mouth_models.py:1-94` (verified length 94 lines, 3487 bytes).
- Classes: `VoiceProfile` L7-25 (bases: object, 0 methods); `VocalUtterancePacket` L28-37 (bases: object, 0 methods); `VocalStreamFrame` L40-57 (bases: object, 0 methods); `MouthCommunicationMemory` L60-67 (bases: object, 0 methods); `PlaybackFeedback` L70-77 (bases: object, 0 methods); `MouthDiagnostics` L80-94 (bases: object, 0 methods).
- Owned state: module-level definitions only (6 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 27, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/mouth/system.py` x7 (e.g. `VoiceProfile`); `Runtime/tools/mouth_forensic_engine.py` x7 (e.g. `VocalUtterancePacket`); `Runtime/organs/mouth/speaker_dispatcher.py` x4 (e.g. `PlaybackFeedback`); `Runtime/drivers/audio_driver.py` x4 (e.g. `PlaybackFeedback`); `Runtime/organs/mouth/vocalizer.py` x2 (e.g. `VoiceProfile`); `Runtime/organs/mouth/communication_memory.py` x1 (e.g. `MouthCommunicationMemory`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x1 (e.g. `VocalUtterancePacket`); `Connector/adapters/audio_connector_adapter.py` x1 (e.g. `PlaybackFeedback`).

```mermaid
flowchart LR
  nVoiceProfile["VoiceProfile (L7-25)"]
  nVocalUtterancePacket["VocalUtterancePacket (L28-37)"]
  nVocalStreamFrame["VocalStreamFrame (L40-57)"]
  nMouthCommunicationMemory["MouthCommunicationMemory (L60-67)"]
  nPlaybackFeedback["PlaybackFeedback (L70-77)"]
  nMouthDiagnostics["MouthDiagnostics (L80-94)"]
  i_nMouthCommunicationMemoryStore_get_snapshotRuntime_organs_mou["MouthCommunicationMemoryStore.get_snapshot"] --> nRuntime_organs_mouth_mouth_models_py
  i_nSpeakerDispatcher_play_pcm_streamRuntime_organs_mouth_speake["SpeakerDispatcher.play_pcm_stream"] --> nRuntime_organs_mouth_mouth_models_py
  i_nSpeakerDispatcher_play_pcm_streamRuntime_organs_mouth_speake["SpeakerDispatcher.play_pcm_stream"] --> nRuntime_organs_mouth_mouth_models_py
  i_nSpeakerDispatcher_play_pcm_streamRuntime_organs_mouth_speake["SpeakerDispatcher.play_pcm_stream"] --> nRuntime_organs_mouth_mouth_models_py
  i_nSpeakerDispatcher_play_pcm_streamRuntime_organs_mouth_speake["SpeakerDispatcher.play_pcm_stream"] --> nRuntime_organs_mouth_mouth_models_py
  i_nMouthSystem_speakRuntime_organs_mouth_system_py_75____Runtim["MouthSystem.speak"] --> nRuntime_organs_mouth_mouth_models_py
  i_nMouthSystem_speakRuntime_organs_mouth_system_py_80____Runtim["MouthSystem.speak"] --> nRuntime_organs_mouth_mouth_models_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_mouth_models_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_mouth_models_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_mouth_models_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_mouth_models_py
  i_nMouthSystem_query_vocal_acoustics_telemetryRuntime_organs_mo["MouthSystem.query_vocal_acoustics_telemetry"] --> nRuntime_organs_mouth_mouth_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Voice profile parameters computed by upstream Language System. Passed down to Mouth organ for TTS parameter application.  Christopher Neural tuning for Ultron:   - rate_scale 0.88  → slightly slower =*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 27 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/mouth/speaker_dispatcher.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/mouth/speaker_dispatcher.py:1-140` (verified length 140 lines, 5504 bytes).
- Classes: `SpeakerDispatcher` L8-140 (bases: ISpeakerDriver, 8 methods).
- Owned state: instance attributes `SpeakerDispatcher.target_adapter` L15, `SpeakerDispatcher.is_open` L16, `SpeakerDispatcher.is_paused` L17, `SpeakerDispatcher.is_cancelled` L18, `SpeakerDispatcher.stream_queue` L19, `SpeakerDispatcher._lock` L20, `SpeakerDispatcher.frames_sent` L23, `SpeakerDispatcher.frames_dropped` L24, `SpeakerDispatcher.last_error` L25
- Concurrency evidence: none detected
- In-edges: 25, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/mouth_forensic_engine.py` x14 (e.g. `SpeakerDispatcher.__init__`); `Runtime/organs/mouth/system.py` x9 (e.g. `SpeakerDispatcher.__init__`); `Runtime/organs/mouth/speaker_dispatcher.py` x2 (e.g. `SpeakerDispatcher.flush_queue`).

Outgoing callees/channels: `CALL PlaybackFeedback` x4; `CALL SpeakerDispatcher.flush_queue` x2; `QUEUE_GET Queue.get_nowait` x1.

Evidence lines: `Runtime/organs/mouth/speaker_dispatcher.py:42 -> Runtime/organs/mouth/mouth_models.py:PlaybackFeedback`, `Runtime/organs/mouth/speaker_dispatcher.py:51 -> Runtime/organs/mouth/mouth_models.py:PlaybackFeedback`, `Runtime/organs/mouth/speaker_dispatcher.py:72 -> Runtime/organs/mouth/mouth_models.py:PlaybackFeedback`, `Runtime/organs/mouth/speaker_dispatcher.py:83 -> Runtime/organs/mouth/mouth_models.py:PlaybackFeedback`, `Runtime/organs/mouth/speaker_dispatcher.py:94 -> Runtime/organs/mouth/speaker_dispatcher.py:SpeakerDispatcher.flush_queue`, `Runtime/organs/mouth/speaker_dispatcher.py:124 -> external:Queue.get_nowait`, `Runtime/organs/mouth/speaker_dispatcher.py:135 -> Runtime/organs/mouth/speaker_dispatcher.py:SpeakerDispatcher.flush_queue`.

```mermaid
flowchart LR
  nSpeakerDispatcher["SpeakerDispatcher (L8-140)"]
  nSpeakerDispatcher_play_pcm_stream -->|"PlaybackFeedback"| t_nPlaybackFeedbackPlaybackFeedback["PlaybackFeedback @Runtime/organs/mouth/mouth_models.py"]
  nSpeakerDispatcher_cancel -->|"flush_queue"| t_nSpeakerDispatcherSpeakerDispatcher_flush_queue["SpeakerDispatcher.flush_queue @Runtime/organs/mouth/speaker_dispatcher.py"]
  nSpeakerDispatcher_flush_queue -.->|"QUEUE_GET"| t_nQueueQueue_get_nowait[["Queue.get_nowait"]]
  nSpeakerDispatcher_close -->|"flush_queue"| t_nSpeakerDispatcherSpeakerDispatcher_flush_queue["SpeakerDispatcher.flush_queue @Runtime/organs/mouth/speaker_dispatcher.py"]
  i_nSpeakerDispatcher_cancelRuntime_organs_mouth_speaker_dispatc["SpeakerDispatcher.cancel"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nSpeakerDispatcher_closeRuntime_organs_mouth_speaker_dispatch["SpeakerDispatcher.close"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthSystem___init__Runtime_organs_mouth_system_py_41____Run["MouthSystem.__init__"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthSystem___init__Runtime_organs_mouth_system_py_41____Run["MouthSystem.__init__"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthSystem_initializeRuntime_organs_mouth_system_py_57____R["MouthSystem.initialize"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthSystem_shutdownRuntime_organs_mouth_system_py_65____Run["MouthSystem.shutdown"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthSystem_cancelRuntime_organs_mouth_system_py_173____Runt["MouthSystem.cancel"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthSystem_pauseRuntime_organs_mouth_system_py_177____Runti["MouthSystem.pause"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthSystem_resumeRuntime_organs_mouth_system_py_181____Runt["MouthSystem.resume"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthSystem_flush_queueRuntime_organs_mouth_system_py_185___["MouthSystem.flush_queue"] --> nRuntime_organs_mouth_speaker_dispatcher_py
  i_nMouthForensicEngine__verify_p3_dispatcherRuntime_tools_mouth["MouthForensicEngine._verify_p3_dispatcher"] --> nRuntime_organs_mouth_speaker_dispatcher_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SpeakerDispatcher.play_pcm_stream` L42 -> `PlaybackFeedback` [CALL/LIVE_WIRED]
1. `SpeakerDispatcher.play_pcm_stream` L51 -> `PlaybackFeedback` [CALL/LIVE_WIRED]
1. `SpeakerDispatcher.play_pcm_stream` L72 -> `PlaybackFeedback` [CALL/CONDITIONAL]
1. `SpeakerDispatcher.play_pcm_stream` L83 -> `PlaybackFeedback` [CALL/LIVE_WIRED]
1. `SpeakerDispatcher.cancel` L94 -> `SpeakerDispatcher.flush_queue` [CALL/LIVE_WIRED]
1. `SpeakerDispatcher.flush_queue` L124 -> `Queue.get_nowait` [QUEUE_GET/CONDITIONAL]
1. `SpeakerDispatcher.close` L135 -> `SpeakerDispatcher.flush_queue` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 68)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Hardware Speaker Dispatcher implementing ISpeakerDriver. Dispatches streaming PCM wave frames to hardware audio output or AudioConnectorAdapter. Executes streaming control commands: cancel(), pause(),*.
- [INFERRED] The file is a Runtime module wired through 3 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 7 verified out-edge(s) and 25 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at Runtime/organs/mouth/speaker_dispatcher.py:68 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 68).
- 2 conditional wire(s) fire only under feature/config guards: PlaybackFeedback, Queue.get_nowait.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `Runtime/organs/mouth/system.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/mouth/system.py:1-248` (verified length 248 lines, 10612 bytes).
- Classes: `MouthSystem` L19-248 (bases: IMouth, 16 methods).
- Owned state: instance attributes `MouthSystem.vocalizer` L30, `MouthSystem.adapter` L32, `MouthSystem.driver` L40, `MouthSystem.dispatcher` L41, `MouthSystem.memory` L42, `MouthSystem.is_initialized` L44, `MouthSystem.last_synthesis_ms` L45, `MouthSystem.last_dispatch_ms` L46
- Concurrency evidence: none detected
- In-edges: 34, out-edges: 36.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/tools/mouth_forensic_engine.py` x24 (e.g. `MouthSystem.__init__`); `Runtime/organs/mouth/system.py` x6 (e.g. `MouthSystem.cancel`); `Runtime/tools/boundary_concurrency_forensic_engine.py` x4 (e.g. `MouthOrganSystem`).

Outgoing callees/channels: `CALL MouthCommunicationMemoryStore.cancel_active_utterance` x4; `CALL PlaybackFeedback` x3; `CALL VocalUtterancePacket` x2; `CALL MouthSystem.query_vocal_acoustics_telemetry` x2; `CALL VocalizerEngine.__init__` x1; `CALL VocalizerEngine` x1; `CALL SpeakerDispatcher.__init__` x1; `CALL SpeakerDispatcher` x1; `CALL MouthCommunicationMemoryStore.__init__` x1; `CALL MouthCommunicationMemoryStore` x1; `CALL SpeakerDispatcher.open` x1; `CALL MouthSystem.cancel` x1.

Evidence lines: `Runtime/organs/mouth/system.py:30 -> Runtime/organs/mouth/vocalizer.py:VocalizerEngine.__init__`, `Runtime/organs/mouth/system.py:30 -> Runtime/organs/mouth/vocalizer.py:VocalizerEngine`, `Runtime/organs/mouth/system.py:41 -> Runtime/organs/mouth/speaker_dispatcher.py:SpeakerDispatcher.__init__`, `Runtime/organs/mouth/system.py:41 -> Runtime/organs/mouth/speaker_dispatcher.py:SpeakerDispatcher`, `Runtime/organs/mouth/system.py:42 -> Runtime/organs/mouth/communication_memory.py:MouthCommunicationMemoryStore.__init__`, `Runtime/organs/mouth/system.py:42 -> Runtime/organs/mouth/communication_memory.py:MouthCommunicationMemoryStore`, `Runtime/organs/mouth/system.py:57 -> Runtime/organs/mouth/speaker_dispatcher.py:SpeakerDispatcher.open`, `Runtime/organs/mouth/system.py:63 -> Runtime/organs/mouth/system.py:MouthSystem.cancel`.

Event publications: `speech` L102.

```mermaid
flowchart LR
  nMouthSystem["MouthSystem (L19-248)"]
  nMouthSystem___init__ -->|"__init__"| t_nVocalizerEngineVocalizerEngine___init__["VocalizerEngine.__init__ @Runtime/organs/mouth/vocalizer.py"]
  nMouthSystem___init__ -->|"VocalizerEngine"| t_nVocalizerEngineVocalizerEngine["VocalizerEngine @Runtime/organs/mouth/vocalizer.py"]
  nMouthSystem___init__ -->|"__init__"| t_nSpeakerDispatcherSpeakerDispatcher___init__["SpeakerDispatcher.__init__ @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthSystem___init__ -->|"SpeakerDispatcher"| t_nSpeakerDispatcherSpeakerDispatcher["SpeakerDispatcher @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthSystem___init__ -->|"__init__"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore__["MouthCommunicationMemoryStore.__init__ @Runtime/organs/mouth/communication_memory.py"]
  nMouthSystem___init__ -->|"MouthCommunicationMemoryStore"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore["MouthCommunicationMemoryStore @Runtime/organs/mouth/communication_memory.py"]
  nMouthSystem_initialize -.->|"open"| t_nSpeakerDispatcherSpeakerDispatcher_open["SpeakerDispatcher.open @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthSystem_shutdown -->|"cancel"| t_nMouthSystemMouthSystem_cancel["MouthSystem.cancel @Runtime/organs/mouth/system.py"]
  nMouthSystem_shutdown -.->|"close"| t_nSpeakerDispatcherSpeakerDispatcher_close["SpeakerDispatcher.close @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthSystem_speak -->|"VoiceProfile"| t_nVoiceProfileVoiceProfile["VoiceProfile @Runtime/organs/mouth/mouth_models.py"]
  nMouthSystem_speak -->|"VocalUtterancePacket"| t_nVocalUtterancePacketVocalUtterancePacket["VocalUtterancePacket @Runtime/organs/mouth/mouth_models.py"]
  nMouthSystem_speak -->|"synthesize_vocal_acoustics"| t_nMouthSystemMouthSystem_synthesize_vocal_acoustics["MouthSystem.synthesize_vocal_acoustics @Runtime/organs/mouth/system.py"]
  nMouthSystem_synthesize_vocal_acoustics -->|"VocalUtterancePacket"| t_nVocalUtterancePacketVocalUtterancePacket["VocalUtterancePacket @Runtime/organs/mouth/mouth_models.py"]
  nMouthSystem_synthesize_vocal_acoustics -->|"initialize"| t_nMouthSystemMouthSystem_initialize["MouthSystem.initialize @Runtime/organs/mouth/system.py"]
  nMouthSystem_synthesize_vocal_acoustics -->|"start_utterance"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_s["MouthCommunicationMemoryStore.start_utterance @Runtime/organs/mouth/communication_memory.py"]
  nMouthSystem_synthesize_vocal_acoustics -->|"EVENT_BUS_PUBLISH"| t_nEventBusEventBus_publish[["EventBus.publish"]]
  nMouthSystem_synthesize_vocal_acoustics -.->|"get_instance"| t_nConnectorEventBusConnectorEventBus_get_instance["ConnectorEventBus.get_instance @Connector/connector_event_bus.py"]
  nMouthSystem_synthesize_vocal_acoustics -->|"PlaybackFeedback"| t_nPlaybackFeedbackPlaybackFeedback["PlaybackFeedback @Runtime/organs/mouth/mouth_models.py"]
  nMouthSystem_synthesize_vocal_acoustics -.->|"synthesize_speech_stream"| t_nVocalizerEngineVocalizerEngine_synthesize_speech_stream["VocalizerEngine.synthesize_speech_stream @Runtime/organs/mouth/vocalizer.py"]
  nMouthSystem_synthesize_vocal_acoustics -.->|"cancel_active_utterance"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_c["MouthCommunicationMemoryStore.cancel_active_utterance @Runtime/organs/mouth/communication_memory.py"]
  nMouthSystem_synthesize_vocal_acoustics -.->|"play_pcm_stream"| t_nSpeakerDispatcherSpeakerDispatcher_play_pcm_stream["SpeakerDispatcher.play_pcm_stream @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthSystem_synthesize_vocal_acoustics -.->|"complete_utterance"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_c["MouthCommunicationMemoryStore.complete_utterance @Runtime/organs/mouth/communication_memory.py"]
  nMouthSystem_cancel -->|"cancel_active_utterance"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_c["MouthCommunicationMemoryStore.cancel_active_utterance @Runtime/organs/mouth/communication_memory.py"]
  nMouthSystem_cancel -->|"cancel"| t_nSpeakerDispatcherSpeakerDispatcher_cancel["SpeakerDispatcher.cancel @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthSystem_pause -->|"pause"| t_nSpeakerDispatcherSpeakerDispatcher_pause["SpeakerDispatcher.pause @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthSystem_resume -->|"resume"| t_nSpeakerDispatcherSpeakerDispatcher_resume["SpeakerDispatcher.resume @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthSystem_flush_queue -->|"flush_queue"| t_nSpeakerDispatcherSpeakerDispatcher_flush_queue["SpeakerDispatcher.flush_queue @Runtime/organs/mouth/speaker_dispatcher.py"]
  nMouthSystem_get_communication_memory -->|"get_snapshot"| t_nMouthCommunicationMemoryStoreMouthCommunicationMemoryStore_g["MouthCommunicationMemoryStore.get_snapshot @Runtime/organs/mouth/communication_memory.py"]
  nMouthSystem_check_speaker_permission -->|"audit_vocal_hardware_auth"| t_nMouthSystemMouthSystem_audit_vocal_hardware_auth["MouthSystem.audit_vocal_hardware_auth @Runtime/organs/mouth/system.py"]
  nMouthSystem_query_vocal_acoustics_telemetry -->|"MouthDiagnostics"| t_nMouthDiagnosticsMouthDiagnostics["MouthDiagnostics @Runtime/organs/mouth/mouth_models.py"]
  nMouthSystem_get_audio_status -->|"query_vocal_acoustics_telemetry"| t_nMouthSystemMouthSystem_query_vocal_acoustics_telemetry["MouthSystem.query_vocal_acoustics_telemetry @Runtime/organs/mouth/system.py"]
  nMouthSystem_get_health_report -->|"query_vocal_acoustics_telemetry"| t_nMouthSystemMouthSystem_query_vocal_acoustics_telemetry["MouthSystem.query_vocal_acoustics_telemetry @Runtime/organs/mouth/system.py"]
  i_nMouthSystem_shutdownRuntime_organs_mouth_system_py_63____Run["MouthSystem.shutdown"] --> nRuntime_organs_mouth_system_py
  i_nMouthSystem_speakRuntime_organs_mouth_system_py_81____Runtim["MouthSystem.speak"] --> nRuntime_organs_mouth_system_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_system_py
  i_nMouthSystem_check_speaker_permissionRuntime_organs_mouth_sys["MouthSystem.check_speaker_permission"] --> nRuntime_organs_mouth_system_py
  i_nMouthSystem_get_audio_statusRuntime_organs_mouth_system_py_2["MouthSystem.get_audio_status"] --> nRuntime_organs_mouth_system_py
  i_nMouthSystem_get_health_reportRuntime_organs_mouth_system_py_["MouthSystem.get_health_report"] --> nRuntime_organs_mouth_system_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_organs_mouth_system_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_organs_mouth_system_py
  i_nBoundaryConcurrencyForensicEngine_mouth_vocal_workerRuntime_["BoundaryConcurrencyForensicEngine.mouth_vocal_worker"] --> nRuntime_organs_mouth_system_py
  i_nBoundaryConcurrencyForensicEngine_run_concurrent_live_testRu["BoundaryConcurrencyForensicEngine.run_concurrent_live_test"] --> nRuntime_organs_mouth_system_py
  i_nMouthForensicEngine__verify_p5_interrupt_reflexRuntime_tools["MouthForensicEngine._verify_p5_interrupt_reflex"] --> nRuntime_organs_mouth_system_py
  i_nMouthForensicEngine__verify_p5_interrupt_reflexRuntime_tools["MouthForensicEngine._verify_p5_interrupt_reflex"] --> nRuntime_organs_mouth_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MouthSystem.__init__` L30 -> `VocalizerEngine.__init__` [CALL/LIVE_WIRED]
1. `MouthSystem.__init__` L30 -> `VocalizerEngine` [CALL/LIVE_WIRED]
1. `MouthSystem.__init__` L41 -> `SpeakerDispatcher.__init__` [CALL/LIVE_WIRED]
1. `MouthSystem.__init__` L41 -> `SpeakerDispatcher` [CALL/LIVE_WIRED]
1. `MouthSystem.__init__` L42 -> `MouthCommunicationMemoryStore.__init__` [CALL/LIVE_WIRED]
1. `MouthSystem.__init__` L42 -> `MouthCommunicationMemoryStore` [CALL/LIVE_WIRED]
1. `MouthSystem.initialize` L57 -> `SpeakerDispatcher.open` [CALL/CONDITIONAL]
1. `MouthSystem.shutdown` L63 -> `MouthSystem.cancel` [CALL/LIVE_WIRED]
1. `MouthSystem.shutdown` L65 -> `SpeakerDispatcher.close` [CALL/CONDITIONAL]
1. `MouthSystem.speak` L75 -> `VoiceProfile` [CALL/LIVE_WIRED]
1. `MouthSystem.speak` L80 -> `VocalUtterancePacket` [CALL/LIVE_WIRED]
1. `MouthSystem.speak` L81 -> `MouthSystem.synthesize_vocal_acoustics` [CALL/LIVE_WIRED]
1. `MouthSystem.synthesize_vocal_acoustics` L89 -> `VocalUtterancePacket` [CALL/LIVE_WIRED]
1. `MouthSystem.synthesize_vocal_acoustics` L92 -> `MouthSystem.initialize` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 37, 109, 160)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Central MouthSystem orchestrator implementing IMouth interface. Coordinates VocalizerEngine, MouthCommunicationMemoryStore, AudioConnectorAdapter, and AudioDriver. Exposes Customized Universe API Sign*.
- [INFERRED] The file is a Runtime module wired through 10 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 36 verified out-edge(s) and 34 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/organs/mouth/system.py:37, 160, 109 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at Runtime/organs/mouth/system.py:109 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 37,160,109); SILENT_EXCEPT_PASS(x1 @ 109).
- Dead callables in this file: `MouthSystem.name` L49, `MouthSystem.flush_queue` L183, `MouthSystem.get_audio_status` L234.
- 11 conditional wire(s) fire only under feature/config guards: SpeakerDispatcher.open, SpeakerDispatcher.close, ConnectorEventBus.get_instance, VocalizerEngine.synthesize_speech_stream, MouthCommunicationMemoryStore.cancel_active_utterance.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## `Runtime/organs/mouth/vocalizer.py`

### Q1. WHAT IS IT?

- Path: `Runtime/organs/mouth/vocalizer.py:1-159` (verified length 159 lines, 6356 bytes).
- Classes: `VocalizerEngine` L22-159 (bases: IVocalSynthesizer, 5 methods).
- Owned state: instance attributes `VocalizerEngine.default_neural_voice` L37, `VocalizerEngine.active_backend` L38
- Concurrency evidence: none detected
- In-edges: 11, out-edges: 7.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Runtime/organs/mouth/vocalizer.py` x5 (e.g. `VocalizerEngine._synthesize_sentence_to_file`); `Runtime/organs/mouth/system.py` x3 (e.g. `VocalizerEngine.__init__`); `Runtime/tools/mouth_forensic_engine.py` x3 (e.g. `VocalizerEngine.__init__`).

Outgoing callees/channels: `CALL VocalizerEngine._estimate_duration_ms` x3; `CALL VoiceProfile` x1; `CALL VocalizerEngine._synthesize_sentence_to_file` x1; `CALL VocalizerEngine._estimate_timing_frame` x1; `CALL VocalStreamFrame` x1.

Evidence lines: `Runtime/organs/mouth/vocalizer.py:58 -> Runtime/organs/mouth/mouth_models.py:VoiceProfile`, `Runtime/organs/mouth/vocalizer.py:66 -> Runtime/organs/mouth/vocalizer.py:VocalizerEngine._synthesize_sentence_to_file`, `Runtime/organs/mouth/vocalizer.py:70 -> Runtime/organs/mouth/vocalizer.py:VocalizerEngine._estimate_timing_frame`, `Runtime/organs/mouth/vocalizer.py:74 -> Runtime/organs/mouth/mouth_models.py:VocalStreamFrame`, `Runtime/organs/mouth/vocalizer.py:137 -> Runtime/organs/mouth/vocalizer.py:VocalizerEngine._estimate_duration_ms`, `Runtime/organs/mouth/vocalizer.py:145 -> Runtime/organs/mouth/vocalizer.py:VocalizerEngine._estimate_duration_ms`, `Runtime/organs/mouth/vocalizer.py:149 -> Runtime/organs/mouth/vocalizer.py:VocalizerEngine._estimate_duration_ms`.

```mermaid
flowchart LR
  nVocalizerEngine["VocalizerEngine (L22-159)"]
  nVocalizerEngine_synthesize_speech_stream -->|"VoiceProfile"| t_nVoiceProfileVoiceProfile["VoiceProfile @Runtime/organs/mouth/mouth_models.py"]
  nVocalizerEngine_synthesize_speech_stream -->|"_synthesize_sentence_to_file"| t_nVocalizerEngineVocalizerEngine__synthesize_sentence_to_file["VocalizerEngine._synthesize_sentence_to_file @Runtime/organs/mouth/vocalizer.py"]
  nVocalizerEngine_synthesize_speech_stream -->|"_estimate_timing_frame"| t_nVocalizerEngineVocalizerEngine__estimate_timing_frame["VocalizerEngine._estimate_timing_frame @Runtime/organs/mouth/vocalizer.py"]
  nVocalizerEngine_synthesize_speech_stream -->|"VocalStreamFrame"| t_nVocalStreamFrameVocalStreamFrame["VocalStreamFrame @Runtime/organs/mouth/mouth_models.py"]
  nVocalizerEngine__synthesize_sentence_to_file -.->|"_estimate_duration_ms"| t_nVocalizerEngineVocalizerEngine__estimate_duration_ms["VocalizerEngine._estimate_duration_ms @Runtime/organs/mouth/vocalizer.py"]
  nVocalizerEngine__estimate_timing_frame -->|"_estimate_duration_ms"| t_nVocalizerEngineVocalizerEngine__estimate_duration_ms["VocalizerEngine._estimate_duration_ms @Runtime/organs/mouth/vocalizer.py"]
  i_nMouthSystem___init__Runtime_organs_mouth_system_py_30____Run["MouthSystem.__init__"] --> nRuntime_organs_mouth_vocalizer_py
  i_nMouthSystem___init__Runtime_organs_mouth_system_py_30____Run["MouthSystem.__init__"] --> nRuntime_organs_mouth_vocalizer_py
  i_nMouthSystem_synthesize_vocal_acousticsRuntime_organs_mouth_s["MouthSystem.synthesize_vocal_acoustics"] --> nRuntime_organs_mouth_vocalizer_py
  i_nVocalizerEngine_synthesize_speech_streamRuntime_organs_mouth["VocalizerEngine.synthesize_speech_stream"] --> nRuntime_organs_mouth_vocalizer_py
  i_nVocalizerEngine_synthesize_speech_streamRuntime_organs_mouth["VocalizerEngine.synthesize_speech_stream"] --> nRuntime_organs_mouth_vocalizer_py
  i_nVocalizerEngine__synthesize_sentence_to_fileRuntime_organs_m["VocalizerEngine._synthesize_sentence_to_file"] --> nRuntime_organs_mouth_vocalizer_py
  i_nVocalizerEngine__synthesize_sentence_to_fileRuntime_organs_m["VocalizerEngine._synthesize_sentence_to_file"] --> nRuntime_organs_mouth_vocalizer_py
  i_nVocalizerEngine__estimate_timing_frameRuntime_organs_mouth_v["VocalizerEngine._estimate_timing_frame"] --> nRuntime_organs_mouth_vocalizer_py
  i_nMouthForensicEngine__verify_p2_synthesisRuntime_tools_mouth_["MouthForensicEngine._verify_p2_synthesis"] --> nRuntime_organs_mouth_vocalizer_py
  i_nMouthForensicEngine__verify_p2_synthesisRuntime_tools_mouth_["MouthForensicEngine._verify_p2_synthesis"] --> nRuntime_organs_mouth_vocalizer_py
  i_nMouthForensicEngine__verify_p2_synthesisRuntime_tools_mouth_["MouthForensicEngine._verify_p2_synthesis"] --> nRuntime_organs_mouth_vocalizer_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `VocalizerEngine.synthesize_speech_stream` L58 -> `VoiceProfile` [CALL/LIVE_WIRED]
1. `VocalizerEngine.synthesize_speech_stream` L66 -> `VocalizerEngine._synthesize_sentence_to_file` [CALL/LIVE_WIRED]
1. `VocalizerEngine.synthesize_speech_stream` L70 -> `VocalizerEngine._estimate_timing_frame` [CALL/LIVE_WIRED]
1. `VocalizerEngine.synthesize_speech_stream` L74 -> `VocalStreamFrame` [CALL/LIVE_WIRED]
1. `VocalizerEngine._synthesize_sentence_to_file` L137 -> `VocalizerEngine._estimate_duration_ms` [CALL/CONDITIONAL]
1. `VocalizerEngine._synthesize_sentence_to_file` L145 -> `VocalizerEngine._estimate_duration_ms` [CALL/CONDITIONAL]
1. `VocalizerEngine._estimate_timing_frame` L149 -> `VocalizerEngine._estimate_duration_ms` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 110, 112, 140)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Multi-backend Hybrid Speech Synthesizer implementing IVocalSynthesizer.  PRIMARY (online):  Microsoft Edge-TTS — Christopher Neural HD voice.                    Sentence-by-sentence streaming: each se*.
- [INFERRED] The file is a Runtime module wired through 4 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 7 verified out-edge(s) and 11 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dedicated transducer processes pushing envelopes, versus in-process capture threads.
- Canon anchor: Laws 1, 2, 14, 20 (transduction only, no meaning at periphery) (`05 §3 two-step transduction`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at Runtime/organs/mouth/vocalizer.py:112, 140, 110 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at Runtime/organs/mouth/vocalizer.py:112, 110 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 112,140,110); SILENT_EXCEPT_PASS(x2 @ 112,110).
- 2 conditional wire(s) fire only under feature/config guards: VocalizerEngine._estimate_duration_ms, VocalizerEngine._estimate_duration_ms.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — live orchestration path hides failures; must surface errors as CONTRADICTED/Attention signals before reuse.


---

## Non-Python in-scope assets (C++ cores, YAML/JSON contracts)

These files are inside the mandated scope (`.cpp`, `.h`, core `.yaml/.json`). They carry no Python call graph, so wiring is proven by name reference from source instead.

### `Runtime/core/checksum_manifest.json`

**Q1. WHAT IS IT?** `Runtime/core/checksum_manifest.json:1-67` (11448 bytes, 67 lines). Declaration count: 65. Top declarations: key `Runtime/core/adapters/__init__.py` L2, key `Runtime/core/adapters/adapter.py` L3, key `Runtime/core/adapters/adapter_builder.py` L4, key `Runtime/core/adapters/adapter_factory.py` L5, key `Runtime/core/adapters/adapter_manager.py` L6, key `Runtime/core/adapters/adapter_registry.py` L7, key `Runtime/core/adapters/adapter_resolver.py` L8, key `Runtime/core/adapters/base_adapter.py` L9, key `Runtime/core/adapters/battery_adapter.py` L10, key `Runtime/core/adapters/bluetooth_adapter.py` L11, key `Runtime/core/adapters/camera_adapter.py` L12, key `Runtime/core/adapters/display_adapter.py` L13.

**Q2. HOW IS IT WIRED?** Referenced by name at `Runtime/core/bootstrap.py:97`, `Runtime/runtime_verification/test_foundation.py:354`, `Runtime/tools/build_checksum_manifest.py:31`, `Runtime/tools/build_checksum_manifest.py:44`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning (`05 §3.1 two-step transduction`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["Runtime/core/checksum_manifest.json"]
  f -->|read| c["Runtime/core/bootstrap.py"]
```

### `Runtime/core/identity_store.json`

**Q1. WHAT IS IT?** `Runtime/core/identity_store.json:1-8` (218 bytes, 8 lines). Declaration count: 6. Top declarations: key `self_id` L2, key `name` L3, key `identity_signature` L4, key `created_at` L5, key `last_seen` L6, key `boot_count` L7.

**Q2. HOW IS IT WIRED?** Referenced by name at `Runtime/tools/build_checksum_manifest.py:31`, `self.py:12`, `self.py:32`, `systems/identity/self_store.py:18`, `systems/identity/self_store.py:138`, `systems/identity/self_store.py:176`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning (`05 §3.1 two-step transduction`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["Runtime/core/identity_store.json"]
  f -->|read| c["Runtime/tools/build_checksum_manifest.py"]
```

### `Runtime/organs/eye/cpp/bindings/python_bindings.cpp`

**Q1. WHAT IS IT?** `Runtime/organs/eye/cpp/bindings/python_bindings.cpp:1-381` (22033 bytes, 381 lines). Declaration count: 6. Top declarations: include `pybind11/pybind11.h` L1, include `pybind11/stl.h` L2, include `algorithm` L3, include `optics.h` L4, include `retina.h` L5, include `estimation.h` L6.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 6 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning (`05 §3.1 two-step transduction`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Runtime/organs/eye/cpp/bindings/python_bindings.cpp"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/organs/eye/cpp/include/estimation.h`

**Q1. WHAT IS IT?** `Runtime/organs/eye/cpp/include/estimation.h:1-97` (2795 bytes, 97 lines). Declaration count: 11. Top declarations: define `ESTIMATION_H` L2, include `vector` L4, include `string` L5, include `unordered_map` L6, include `memory` L7, class `CppVisualRepresentation` L10, class `CppTemporalState` L20, class `CppMultiDimConfidence` L28, class `CppEstimatedEntity` L40, class `CppEvidenceNode` L57, class `EstimationCore` L74.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 11 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning (`05 §3.1 two-step transduction`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Runtime/organs/eye/cpp/include/estimation.h"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/organs/eye/cpp/include/optics.h`

**Q1. WHAT IS IT?** `Runtime/organs/eye/cpp/include/optics.h:1-26` (594 bytes, 26 lines). Declaration count: 3. Top declarations: define `OPTICS_H` L2, include `tuple` L4, class `OpticsOrgan` L6.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 3 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning (`05 §3.1 two-step transduction`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Runtime/organs/eye/cpp/include/optics.h"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/organs/eye/cpp/include/retina.h`

**Q1. WHAT IS IT?** `Runtime/organs/eye/cpp/include/retina.h:1-186` (5260 bytes, 186 lines). Declaration count: 12. Top declarations: define `RETINA_H` L2, include `vector` L4, include `string` L5, include `tuple` L6, include `cstdint` L7, include `cmath` L8, include `algorithm` L9, class `FeatureObservation` L11, class `OutputFeature` L23, class `CppRetinalDescriptors` L40, class `RetinaOrgan` L114, class `RetinaProcessor` L133.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 12 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning (`05 §3.1 two-step transduction`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Runtime/organs/eye/cpp/include/retina.h"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/organs/eye/cpp/src/estimation.cpp`

**Q1. WHAT IS IT?** `Runtime/organs/eye/cpp/src/estimation.cpp:1-294` (12308 bytes, 294 lines). Declaration count: 4. Top declarations: include `estimation.h` L1, include `cmath` L2, include `algorithm` L3, include `unordered_set` L4.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 4 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning (`05 §3.1 two-step transduction`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Runtime/organs/eye/cpp/src/estimation.cpp"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/organs/eye/cpp/src/optics.cpp`

**Q1. WHAT IS IT?** `Runtime/organs/eye/cpp/src/optics.cpp:1-57` (1662 bytes, 57 lines). Declaration count: 3. Top declarations: include `optics.h` L1, include `cmath` L2, include `algorithm` L3.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 3 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning (`05 §3.1 two-step transduction`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Runtime/organs/eye/cpp/src/optics.cpp"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `Runtime/organs/eye/cpp/src/retina.cpp`

**Q1. WHAT IS IT?** `Runtime/organs/eye/cpp/src/retina.cpp:1-744` (28537 bytes, 744 lines). Declaration count: 6. Top declarations: include `retina.h` L1, include `cmath` L2, include `algorithm` L3, include `stdexcept` L4, include `cstring` L5, define `M_PI` L8.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Native module; entry points are the 6 declared functions/classes above. It receives buffers through the C-ABI or pybind module that `Runtime/organs/eye/cpp` exposes and returns numeric results.

**Q4. WHY THIS WAY?** [INFERRED] The native core exists to do per-frame pixel work off the Python interpreter (no GIL contention with cognition).

**Q5. ALTERNATIVE + CANON.** A pure-Python/numpy transducer or a separate process would keep the boundary explicit. Canon: Laws 1, 2, 14, 20 — transduction at the boundary must not assign meaning (`05 §3.1 two-step transduction`). The native library itself makes no meaning claims, so it complies with 05 §3.1 as long as its outputs stay geometric.

**Q6. WHAT DRIFTS?** The file is orphaned: nothing in the audited scope loads it, so any fix here cannot reach runtime.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — remove or wire it explicitly.

```mermaid
flowchart LR
  f["Runtime/organs/eye/cpp/src/retina.cpp"]
  f -->|no_reader| c["NO_CONSUMER"]
```

