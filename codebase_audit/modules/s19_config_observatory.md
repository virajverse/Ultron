# Slice `s19_config_observatory` — Core Config YAML/JSON + Observatory

**Files in slice:** 5 | **Lines:** 2062 | **Verified edges:** 159 | **Dead callables:** 56

**Canon anchor:** Laws 12, 14, 20 (canonical ontology, no hardcoded domain belief) — `01 §3.6 cold start priors`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `observatory/backend/server.py` | 348 | 1 | 1 | 21 | 5 | 24 | AST_FULL_SCAN |
| 2 | `observatory/backend/telemetry_tap.py` | 1017 | 1 | 0 | 11 | 90 | 10 | AST_FULL_SCAN |
| 3 | `observatory/backend/test_observatory_backend.py` | 225 | 1 | 1 | 40 | 2 | 1 | AST_FULL_SCAN |
| 4 | `observatory/backend/test_observatory_performance.py` | 128 | 1 | 0 | 10 | 0 | 1 | AST_FULL_SCAN |
| 5 | `observatory/backend/test_what_ultron_sees.py` | 344 | 1 | 0 | 77 | 18 | 1 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_COGNITION -.-> nSG_CONNECTOR
  nSG_COGNITION -.-> nSG_RUNTIME
  nSG_COGNITION --> nSG_RUNTIME
```


---

## `observatory/backend/server.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — VISUAL CORTEX OBSERVATORY HTTP & WEBSOCKET SERVER ============================================================*

- Path: `observatory/backend/server.py:1-348` (verified length 348 lines, 14897 bytes).
- Classes: `VisualObservatoryServer` L52-341 (bases: object, 22 methods).
- Module functions: `_silence_windows_asyncio_reset()` L44.
- Owned state: instance attributes `VisualObservatoryServer.host` L65, `VisualObservatoryServer.port` L66, `VisualObservatoryServer.tap` L67, `VisualObservatoryServer.sample_hz` L68, `VisualObservatoryServer.enable_live_camera` L69, `VisualObservatoryServer._cam_driver` L70, `VisualObservatoryServer._cam_adapter` L71, `VisualObservatoryServer._cam_eye` L72, `VisualObservatoryServer.app` L74, `VisualObservatoryServer.websockets` L77, `VisualObservatoryServer._camera_stop_event` L127, `VisualObservatoryServer._camera_thread` L128
- Concurrency evidence: SLEEP
- In-edges: 5, out-edges: 21.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `observatory/backend/server.py` x3 (e.g. `VisualObservatoryServer._setup_routes`); `observatory/backend/test_observatory_performance.py` x2 (e.g. `VisualObservatoryServer.__init__`).

Outgoing callees/channels: `CALL CameraDriver.__init__` x2; `CALL CameraDriver` x2; `CALL CameraDriver.open` x2; `CALL VisualObservatoryTap.__init__` x1; `CALL VisualObservatoryTap` x1; `CALL VisualObservatoryServer._setup_routes` x1; `CALL VisualObservatoryServer._start_live_camera_subsystem` x1; `CALL Eye.__init__` x1; `CALL Eye` x1; `CALL Eye.initialize` x1; `CALL CameraAdapter.__init__` x1; `CALL CameraAdapter` x1.

Evidence lines: `observatory/backend/server.py:67 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.__init__`, `observatory/backend/server.py:67 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap`, `observatory/backend/server.py:78 -> observatory/backend/server.py:VisualObservatoryServer._setup_routes`, `observatory/backend/server.py:86 -> observatory/backend/server.py:VisualObservatoryServer._start_live_camera_subsystem`, `observatory/backend/server.py:103 -> Runtime/drivers/camera_driver.py:CameraDriver.__init__`, `observatory/backend/server.py:103 -> Runtime/drivers/camera_driver.py:CameraDriver`, `observatory/backend/server.py:105 -> Runtime/drivers/camera_driver.py:CameraDriver.open`, `observatory/backend/server.py:109 -> Runtime/drivers/camera_driver.py:CameraDriver.__init__`.

```mermaid
flowchart LR
  nVisualObservatoryServer["VisualObservatoryServer (L52-341)"]
  n_silence_windows_asyncio_reset(["_silence_windows_asyncio_reset() L44"])
  nVisualObservatoryServer___init__ -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryServer___init__ -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryServer___init__ -->|"_setup_routes"| t_nVisualObservatoryServerVisualObservatoryServer__setup_routes["VisualObservatoryServer._setup_routes @observatory/backend/server.py"]
  nVisualObservatoryServer__on_startup -->|"_start_live_camera_subsystem"| t_nVisualObservatoryServerVisualObservatoryServer__start_live_c["VisualObservatoryServer._start_live_camera_subsystem @observatory/backend/server.py"]
  nVisualObservatoryServer__start_live_camera_subsystem -.->|"__init__"| t_nCameraDriverCameraDriver___init__["CameraDriver.__init__ @Runtime/drivers/camera_driver.py"]
  nVisualObservatoryServer__start_live_camera_subsystem -.->|"CameraDriver"| t_nCameraDriverCameraDriver["CameraDriver @Runtime/drivers/camera_driver.py"]
  nVisualObservatoryServer__start_live_camera_subsystem -.->|"open"| t_nCameraDriverCameraDriver_open["CameraDriver.open @Runtime/drivers/camera_driver.py"]
  nVisualObservatoryServer__start_live_camera_subsystem -.->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nVisualObservatoryServer__start_live_camera_subsystem -.->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nVisualObservatoryServer__start_live_camera_subsystem -.->|"initialize"| t_nEyeEye_initialize["Eye.initialize @Runtime/organs/eye/system.py"]
  nVisualObservatoryServer__start_live_camera_subsystem -.->|"__init__"| t_nCameraAdapterCameraAdapter___init__["CameraAdapter.__init__ @Connector/adapters/camera.py"]
  nVisualObservatoryServer__start_live_camera_subsystem -.->|"CameraAdapter"| t_nCameraAdapterCameraAdapter["CameraAdapter @Connector/adapters/camera.py"]
  nVisualObservatoryServer__start_live_camera_subsystem -.->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nVisualObservatoryServer__camera_thread_worker -.->|"capture"| t_nCameraAdapterCameraAdapter_capture["CameraAdapter.capture @Runtime/core/adapters/camera_adapter.py"]
  nVisualObservatoryServer__on_shutdown -.->|"shutdown"| t_nEyeEye_shutdown["Eye.shutdown @Runtime/organs/eye/system.py"]
  nVisualObservatoryServer__on_shutdown -.->|"shutdown"| t_nCameraAdapterCameraAdapter_shutdown["CameraAdapter.shutdown @Connector/adapters/camera.py"]
  nVisualObservatoryServer__on_shutdown -.->|"close"| t_nCameraDriverCameraDriver_close["CameraDriver.close @Runtime/drivers/camera_driver.py"]
  n_module_ -->|"__init__"| t_nVisualObservatoryServerVisualObservatoryServer___init__["VisualObservatoryServer.__init__ @observatory/backend/server.py"]
  i_nVisualObservatoryServer___init__observatory_backend_server_p["VisualObservatoryServer.__init__"] --> nobservatory_backend_server_py
  i_nVisualObservatoryServer__on_startupobservatory_backend_serve["VisualObservatoryServer._on_startup"] --> nobservatory_backend_server_py
  i_n_module_observatory_backend_server_py_347____observatory_bac["<module>"] --> nobservatory_backend_server_py
  i_nTestObservatoryPerformance_test_05_server_rate_control_defau["TestObservatoryPerformance.test_05_server_rate_control_defaults"] --> nobservatory_backend_server_py
  i_nTestObservatoryPerformance_test_05_server_rate_control_defau["TestObservatoryPerformance.test_05_server_rate_control_defaults"] --> nobservatory_backend_server_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `VisualObservatoryServer.__init__` L67 -> `VisualObservatoryTap.__init__` [CALL/LIVE_WIRED]
1. `VisualObservatoryServer.__init__` L67 -> `VisualObservatoryTap` [CALL/LIVE_WIRED]
1. `VisualObservatoryServer.__init__` L78 -> `VisualObservatoryServer._setup_routes` [CALL/LIVE_WIRED]
1. `VisualObservatoryServer._on_startup` L86 -> `VisualObservatoryServer._start_live_camera_subsystem` [CALL/LIVE_WIRED]
1. `VisualObservatoryServer._start_live_camera_subsystem` L103 -> `CameraDriver.__init__` [CALL/CONDITIONAL]
1. `VisualObservatoryServer._start_live_camera_subsystem` L103 -> `CameraDriver` [CALL/CONDITIONAL]
1. `VisualObservatoryServer._start_live_camera_subsystem` L105 -> `CameraDriver.open` [CALL/CONDITIONAL]
1. `VisualObservatoryServer._start_live_camera_subsystem` L109 -> `CameraDriver.__init__` [CALL/CONDITIONAL]
1. `VisualObservatoryServer._start_live_camera_subsystem` L109 -> `CameraDriver` [CALL/CONDITIONAL]
1. `VisualObservatoryServer._start_live_camera_subsystem` L110 -> `CameraDriver.open` [CALL/CONDITIONAL]
1. `VisualObservatoryServer._start_live_camera_subsystem` L112 -> `Eye.__init__` [CALL/CONDITIONAL]
1. `VisualObservatoryServer._start_live_camera_subsystem` L112 -> `Eye` [CALL/CONDITIONAL]
1. `VisualObservatoryServer._start_live_camera_subsystem` L113 -> `Eye.initialize` [CALL/CONDITIONAL]
1. `VisualObservatoryServer._start_live_camera_subsystem` L115 -> `CameraAdapter.__init__` [CALL/CONDITIONAL]

Error path: 15 handler(s) degrade silently (lines 106, 134, 145, 157, 163, 168, 173, 282, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — VISUAL CORTEX OBSERVATORY HTTP & WEBSOCKET SERVER ============================================================*.
- [INFERRED] Class-level contract: *Asynchronous telemetry server for the Visual Cortex Observatory.*.
- [INFERRED] The file is a observatory module wired through 4 in-scope import(s).
- [INFERRED] Its 15 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 21 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: machine-validated ontology schema, versus free-form YAML.
- Canon anchor: Laws 12, 14, 20 (canonical ontology, no hardcoded domain belief) (`01 §3.6 cold start priors`).
- Violations found in this file:
- **BROAD_EXCEPT x10** at observatory/backend/server.py:134, 106, 145, 157, 163, 168 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x5** at observatory/backend/server.py:157, 163, 168, 173, 330 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SLEEP x3** at observatory/backend/server.py:144, 146, 329 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x10 @ 134,106,145,157,163,168,173,282,316,332); PRINT_DEBUG(x5 @ 107,124,135,139,345); SILENT_EXCEPT_PASS(x5 @ 157,163,168,173,330); SLEEP(x3 @ 144,146,329); HARDCODED_PORT(x1 @ 345).
- Dead callables in this file: `VisualObservatoryServer._on_startup` L80, `VisualObservatoryServer._camera_thread_worker` L137, `VisualObservatoryServer._on_shutdown` L148, `VisualObservatoryServer._handle_index` L202, `VisualObservatoryServer._handle_style` L211, `VisualObservatoryServer._handle_app_js` L224, `VisualObservatoryServer._handle_status` L237, `VisualObservatoryServer._handle_snapshot` L253, `VisualObservatoryServer._handle_eye` L257, `VisualObservatoryServer._handle_retina` L261.
- 16 conditional wire(s) fire only under feature/config guards: CameraDriver.__init__, CameraDriver, CameraDriver.open, CameraDriver.__init__, CameraDriver.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 19 dead callable(s) sit inside an otherwise live module.


---

## `observatory/backend/telemetry_tap.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — VISUAL CORTEX OBSERVATORY TELEMETRY TAP & FORENSIC ENGINE ====================================================*

- Path: `observatory/backend/telemetry_tap.py:1-1017` (verified length 1017 lines, 56348 bytes).
- Classes: `VisualObservatoryTap` L43-1017 (bases: object, 12 methods).
- Owned state: instance attributes `VisualObservatoryTap._lock` L50, `VisualObservatoryTap.eye` L51, `VisualObservatoryTap.last_observation_packet` L52, `VisualObservatoryTap.last_packet_time` L53, `VisualObservatoryTap.frame_count` L54, `VisualObservatoryTap.start_time` L55, `VisualObservatoryTap.is_live` L56, `VisualObservatoryTap.last_frame_bytes` L59, `VisualObservatoryTap.last_frame_stats` L60, `VisualObservatoryTap.last_raw_frame_rgb` L61, `VisualObservatoryTap.last_retina_maps` L62, `VisualObservatoryTap.last_retina_arrays` L63 (+11 more); SQLite handles ['conn = sqlite3.connect(f"file:{db_path}?mode=ro", uri=True)', 'db_path = WORKSPACE / "systems" / "world_model" / "data" / "world_memory.db"']
- Concurrency evidence: none detected
- In-edges: 90, out-edges: 11.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `observatory/backend/test_what_ultron_sees.py` x47 (e.g. `VisualObservatoryTap.__init__`); `observatory/backend/test_observatory_backend.py` x24 (e.g. `VisualObservatoryTap.__init__`); `observatory/backend/telemetry_tap.py` x9 (e.g. `VisualObservatoryTap.set_eye`); `observatory/backend/test_observatory_performance.py` x8 (e.g. `VisualObservatoryTap.__init__`); `observatory/backend/server.py` x2 (e.g. `VisualObservatoryTap.__init__`).

Outgoing callees/channels: `CALL VisualObservatoryTap.get_snapshot` x5; `CALL VisualObservatoryTap.set_eye` x1; `CALL VisualObservatoryTap._ingest_packet` x1; `CALL VisualObservatoryTap._compute_color_analysis` x1; `DB_CONNECT sqlite3.connect` x1; `DB_READ sqlite3.Cursor.execute` x1; `CALL VisualObservatoryTap.get_world_model_stats` x1.

Evidence lines: `observatory/backend/telemetry_tap.py:79 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.set_eye`, `observatory/backend/telemetry_tap.py:90 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap._ingest_packet`, `observatory/backend/telemetry_tap.py:142 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap._compute_color_analysis`, `observatory/backend/telemetry_tap.py:407 -> external:sqlite3.connect`, `observatory/backend/telemetry_tap.py:409 -> external:sqlite3.Cursor.execute`, `observatory/backend/telemetry_tap.py:683 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_world_model_stats`, `observatory/backend/telemetry_tap.py:953 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_snapshot`, `observatory/backend/telemetry_tap.py:957 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_snapshot`.

```mermaid
flowchart LR
  nVisualObservatoryTap["VisualObservatoryTap (L43-1017)"]
  nVisualObservatoryTap___init__ -->|"set_eye"| t_nVisualObservatoryTapVisualObservatoryTap_set_eye["VisualObservatoryTap.set_eye @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryTap__observatory_delta_tap -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryTap__ingest_packet -.->|"_compute_color_analysis"| t_nVisualObservatoryTapVisualObservatoryTap__compute_color_anal["VisualObservatoryTap._compute_color_analysis @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryTap_get_world_model_stats -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nVisualObservatoryTap_get_world_model_stats -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nVisualObservatoryTap_get_snapshot -->|"get_world_model_stats"| t_nVisualObservatoryTapVisualObservatoryTap_get_world_model_sta["VisualObservatoryTap.get_world_model_stats @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryTap_get_eye_summary -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryTap_get_retina_summary -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryTap_get_entities_summary -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryTap_get_diagnostics_summary -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nVisualObservatoryTap_get_forensic_summary -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  i_nVisualObservatoryServer___init__observatory_backend_server_p["VisualObservatoryServer.__init__"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryServer___init__observatory_backend_server_p["VisualObservatoryServer.__init__"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryTap___init__observatory_backend_telemetry_t["VisualObservatoryTap.__init__"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryTap__observatory_delta_tapobservatory_backe["VisualObservatoryTap._observatory_delta_tap"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryTap__ingest_packetobservatory_backend_telem["VisualObservatoryTap._ingest_packet"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryTap_get_snapshotobservatory_backend_telemet["VisualObservatoryTap.get_snapshot"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryTap_get_eye_summaryobservatory_backend_tele["VisualObservatoryTap.get_eye_summary"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryTap_get_retina_summaryobservatory_backend_t["VisualObservatoryTap.get_retina_summary"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryTap_get_entities_summaryobservatory_backend["VisualObservatoryTap.get_entities_summary"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryTap_get_diagnostics_summaryobservatory_back["VisualObservatoryTap.get_diagnostics_summary"] --> nobservatory_backend_telemetry_tap_py
  i_nVisualObservatoryTap_get_forensic_summaryobservatory_backend["VisualObservatoryTap.get_forensic_summary"] --> nobservatory_backend_telemetry_tap_py
  i_nTestObservatoryBackend_test_01_standalone_tap_zero_fabricati["TestObservatoryBackend.test_01_standalone_tap_zero_fabrication"] --> nobservatory_backend_telemetry_tap_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `VisualObservatoryTap.__init__` L79 -> `VisualObservatoryTap.set_eye` [CALL/LIVE_WIRED]
1. `VisualObservatoryTap._observatory_delta_tap` L90 -> `VisualObservatoryTap._ingest_packet` [CALL/LIVE_WIRED]
1. `VisualObservatoryTap._ingest_packet` L142 -> `VisualObservatoryTap._compute_color_analysis` [CALL/CONDITIONAL]
1. `VisualObservatoryTap.get_world_model_stats` L407 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `VisualObservatoryTap.get_world_model_stats` L409 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `VisualObservatoryTap.get_snapshot` L683 -> `VisualObservatoryTap.get_world_model_stats` [CALL/LIVE_WIRED]
1. `VisualObservatoryTap.get_eye_summary` L953 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `VisualObservatoryTap.get_retina_summary` L957 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `VisualObservatoryTap.get_entities_summary` L961 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `VisualObservatoryTap.get_diagnostics_summary` L965 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `VisualObservatoryTap.get_forensic_summary` L969 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]

Error path: 8 handler(s) degrade silently (lines 94, 167, 222, 393, 417)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — VISUAL CORTEX OBSERVATORY TELEMETRY TAP & FORENSIC ENGINE ====================================================*.
- [INFERRED] Class-level contract: *Non-invasive, thread-safe telemetry observer that hooks into canonical Eye callbacks and generates mathematically derived runtime visual dossiers.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 8 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 11 verified out-edge(s) and 90 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: machine-validated ontology schema, versus free-form YAML.
- Canon anchor: Laws 12, 14, 20 (canonical ontology, no hardcoded domain belief) (`01 §3.6 cold start priors`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at observatory/backend/telemetry_tap.py:94, 94, 167, 222, 393, 417 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at observatory/backend/telemetry_tap.py:94, 94 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 94,94,167,222,393,417); SQLITE_HANDLE(x2 @ 398,407); SILENT_EXCEPT_PASS(x2 @ 94,94).
- 1 conditional wire(s) fire only under feature/config guards: VisualObservatoryTap._compute_color_analysis.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `observatory/backend/test_observatory_backend.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — VISUAL CORTEX OBSERVATORY BACKEND & TAP TEST SUITE ZERO-ASSUMPTION / READ-ONLY TELEMETRY / DATABASE INTEGRITY *

- Path: `observatory/backend/test_observatory_backend.py:1-225` (verified length 225 lines, 9324 bytes).
- Classes: `TestObservatoryBackend` L37-221 (bases: unittest.TestCase, 7 methods).
- Module functions: `get_file_sha256()` L30.
- Owned state: SQLite handle(s) ['cls.db_path = WORKSPACE / "systems" / "world_model" / "data" / "world_memory.db"']
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 40.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `observatory/backend/test_observatory_backend.py` x2 (e.g. `get_file_sha256`).

Outgoing callees/channels: `CALL VisualObservatoryTap.__init__` x6; `CALL VisualObservatoryTap` x6; `CALL VisualObservatoryTap.get_snapshot` x4; `CALL get_file_sha256` x2; `CALL ClockSync` x2; `CALL LiveCameraState` x2; `CALL EyeDiagnostics` x2; `CALL ConfidenceDistribution` x2; `CALL ObservationPacket` x2; `CALL VisualObservatoryTap._ingest_packet` x2; `CALL VisualObservatoryTap.get_eye_summary` x1; `CALL VisualObservatoryTap.get_retina_summary` x1.

Evidence lines: `observatory/backend/test_observatory_backend.py:46 -> observatory/backend/test_observatory_backend.py:get_file_sha256`, `observatory/backend/test_observatory_backend.py:50 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.__init__`, `observatory/backend/test_observatory_backend.py:50 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap`, `observatory/backend/test_observatory_backend.py:51 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_snapshot`, `observatory/backend/test_observatory_backend.py:68 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.__init__`, `observatory/backend/test_observatory_backend.py:68 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap`, `observatory/backend/test_observatory_backend.py:70 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_eye_summary`, `observatory/backend/test_observatory_backend.py:74 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_retina_summary`.

```mermaid
flowchart LR
  nTestObservatoryBackend["TestObservatoryBackend (L37-221)"]
  nget_file_sha256(["get_file_sha256() L30"])
  nTestObservatoryBackend_setUpClass -->|"get_file_sha256"| t_nget_file_sha256get_file_sha256["get_file_sha256 @observatory/backend/test_observatory_backend.py"]
  nTestObservatoryBackend_test_01_standalone_tap_zero_fabricati -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_01_standalone_tap_zero_fabricati -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_01_standalone_tap_zero_fabricati -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_02_rest_endpoints_structure -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_02_rest_endpoints_structure -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_02_rest_endpoints_structure -->|"get_eye_summary"| t_nVisualObservatoryTapVisualObservatoryTap_get_eye_summary["VisualObservatoryTap.get_eye_summary @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_02_rest_endpoints_structure -->|"get_retina_summary"| t_nVisualObservatoryTapVisualObservatoryTap_get_retina_summary["VisualObservatoryTap.get_retina_summary @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_02_rest_endpoints_structure -->|"get_entities_summary"| t_nVisualObservatoryTapVisualObservatoryTap_get_entities_summar["VisualObservatoryTap.get_entities_summary @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_02_rest_endpoints_structure -->|"get_diagnostics_summary"| t_nVisualObservatoryTapVisualObservatoryTap_get_diagnostics_sum["VisualObservatoryTap.get_diagnostics_summary @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"LiveCameraState"| t_nLiveCameraStateLiveCameraState["LiveCameraState @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"EyeDiagnostics"| t_nEyeDiagnosticsEyeDiagnostics["EyeDiagnostics @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"ConfidenceDistribution"| t_nConfidenceDistributionConfidenceDistribution["ConfidenceDistribution @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"ObservationPacket"| t_nObservationPacketObservationPacket["ObservationPacket @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_03_packet_ingestion_and_dynamic_ -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_04_stale_data_detection -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_04_stale_data_detection -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_04_stale_data_detection -->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_04_stale_data_detection -->|"LiveCameraState"| t_nLiveCameraStateLiveCameraState["LiveCameraState @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_04_stale_data_detection -->|"EyeDiagnostics"| t_nEyeDiagnosticsEyeDiagnostics["EyeDiagnostics @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_04_stale_data_detection -->|"ConfidenceDistribution"| t_nConfidenceDistributionConfidenceDistribution["ConfidenceDistribution @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_04_stale_data_detection -->|"ObservationPacket"| t_nObservationPacketObservationPacket["ObservationPacket @Runtime/organs/eye/models/eye_models.py"]
  nTestObservatoryBackend_test_04_stale_data_detection -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_04_stale_data_detection -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_05_database_integrity_zero_mutat -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_05_database_integrity_zero_mutat -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_05_database_integrity_zero_mutat -->|"get_world_model_stats"| t_nVisualObservatoryTapVisualObservatoryTap_get_world_model_sta["VisualObservatoryTap.get_world_model_stats @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_05_database_integrity_zero_mutat -->|"get_file_sha256"| t_nget_file_sha256get_file_sha256["get_file_sha256 @observatory/backend/test_observatory_backend.py"]
  nTestObservatoryBackend_test_06_teaching_service_and_delta_le -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_06_teaching_service_and_delta_le -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_06_teaching_service_and_delta_le -->|"teach_object"| t_nVisualObservatoryTapVisualObservatoryTap_teach_object["VisualObservatoryTap.teach_object @observatory/backend/telemetry_tap.py"]
  nTestObservatoryBackend_test_06_teaching_service_and_delta_le -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  i_nTestObservatoryBackend_setUpClassobservatory_backend_test_ob["TestObservatoryBackend.setUpClass"] --> nobservatory_backend_test_observatory_backend_py
  i_nTestObservatoryBackend_test_05_database_integrity_zero_mutat["TestObservatoryBackend.test_05_database_integrity_zero_mutation"] --> nobservatory_backend_test_observatory_backend_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TestObservatoryBackend.setUpClass` L46 -> `get_file_sha256` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_01_standalone_tap_zero_fabrication` L50 -> `VisualObservatoryTap.__init__` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_01_standalone_tap_zero_fabrication` L50 -> `VisualObservatoryTap` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_01_standalone_tap_zero_fabrication` L51 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_02_rest_endpoints_structure` L68 -> `VisualObservatoryTap.__init__` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_02_rest_endpoints_structure` L68 -> `VisualObservatoryTap` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_02_rest_endpoints_structure` L70 -> `VisualObservatoryTap.get_eye_summary` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_02_rest_endpoints_structure` L74 -> `VisualObservatoryTap.get_retina_summary` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_02_rest_endpoints_structure` L78 -> `VisualObservatoryTap.get_entities_summary` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_02_rest_endpoints_structure` L83 -> `VisualObservatoryTap.get_diagnostics_summary` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_03_packet_ingestion_and_dynamic_metrics` L89 -> `VisualObservatoryTap.__init__` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_03_packet_ingestion_and_dynamic_metrics` L89 -> `VisualObservatoryTap` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_03_packet_ingestion_and_dynamic_metrics` L92 -> `ClockSync` [CALL/LIVE_WIRED]
1. `TestObservatoryBackend.test_03_packet_ingestion_and_dynamic_metrics` L97 -> `LiveCameraState` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — VISUAL CORTEX OBSERVATORY BACKEND & TAP TEST SUITE ZERO-ASSUMPTION / READ-ONLY TELEMETRY / DATABASE INTEGRITY *.
- [INFERRED] Class-level contract: *Test suite validating VisualObservatoryTap and VisualObservatoryServer adherence to zero-fabrication, read-only telemetry, and zero-mutation rules.*.
- [INFERRED] The file is a observatory module wired through 16 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 40 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: machine-validated ontology schema, versus free-form YAML.
- Canon anchor: Laws 12, 14, 20 (canonical ontology, no hardcoded domain belief) (`01 §3.6 cold start priors`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SQLITE_HANDLE(x1 @ 45).
- Dead callables in this file: `TestObservatoryBackend.setUpClass` L44, `TestObservatoryBackend.test_01_standalone_tap_zero_fabrication` L48, `TestObservatoryBackend.test_02_rest_endpoints_structure` L66, `TestObservatoryBackend.test_03_packet_ingestion_and_dynamic_metrics` L87, `TestObservatoryBackend.test_04_stale_data_detection` L162, `TestObservatoryBackend.test_05_database_integrity_zero_mutation` L195, `TestObservatoryBackend.test_06_teaching_service_and_delta_ledger` L204.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `observatory/backend/test_observatory_performance.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON OBSERVATORY — PERFORMANCE & RENDERING STABILITY VERIFICATION TEST SUITE ========================================*

- Path: `observatory/backend/test_observatory_performance.py:1-128` (verified length 128 lines, 5506 bytes).
- Classes: `TestObservatoryPerformance` L32-124 (bases: unittest.TestCase, 7 methods).
- Owned state: instance attributes `TestObservatoryPerformance.tap` L35, `TestObservatoryPerformance.frontend_dir` L36; SQLite handles ['db_path = WORKSPACE / "systems" / "world_model" / "data" / "world_memory.db"']
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 10.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL VisualObservatoryTap.get_snapshot` x5; `CALL VisualObservatoryTap.__init__` x1; `CALL VisualObservatoryTap` x1; `CALL VisualObservatoryServer.__init__` x1; `CALL VisualObservatoryServer` x1; `CALL VisualObservatoryTap.get_world_model_stats` x1.

Evidence lines: `observatory/backend/test_observatory_performance.py:35 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.__init__`, `observatory/backend/test_observatory_performance.py:35 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap`, `observatory/backend/test_observatory_performance.py:67 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_snapshot`, `observatory/backend/test_observatory_performance.py:92 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_snapshot`, `observatory/backend/test_observatory_performance.py:100 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_snapshot`, `observatory/backend/test_observatory_performance.py:101 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.get_snapshot`, `observatory/backend/test_observatory_performance.py:110 -> observatory/backend/server.py:VisualObservatoryServer.__init__`, `observatory/backend/test_observatory_performance.py:110 -> observatory/backend/server.py:VisualObservatoryServer`.

```mermaid
flowchart LR
  nTestObservatoryPerformance["TestObservatoryPerformance (L32-124)"]
  nTestObservatoryPerformance_setUp -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nTestObservatoryPerformance_setUp -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nTestObservatoryPerformance_test_02_snapshot_frame_coherency_ -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestObservatoryPerformance_test_03_image_sha256_hash_presenc -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestObservatoryPerformance_test_04_snapshot_idempotence_and_ -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestObservatoryPerformance_test_05_server_rate_control_defau -->|"__init__"| t_nVisualObservatoryServerVisualObservatoryServer___init__["VisualObservatoryServer.__init__ @observatory/backend/server.py"]
  nTestObservatoryPerformance_test_05_server_rate_control_defau -->|"VisualObservatoryServer"| t_nVisualObservatoryServerVisualObservatoryServer["VisualObservatoryServer @observatory/backend/server.py"]
  nTestObservatoryPerformance_test_06_world_model_database_immu -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestObservatoryPerformance_test_06_world_model_database_immu -->|"get_world_model_stats"| t_nVisualObservatoryTapVisualObservatoryTap_get_world_model_sta["VisualObservatoryTap.get_world_model_stats @observatory/backend/telemetry_tap.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TestObservatoryPerformance.setUp` L35 -> `VisualObservatoryTap.__init__` [CALL/LIVE_WIRED]
1. `TestObservatoryPerformance.setUp` L35 -> `VisualObservatoryTap` [CALL/LIVE_WIRED]
1. `TestObservatoryPerformance.test_02_snapshot_frame_coherency_fields` L67 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `TestObservatoryPerformance.test_03_image_sha256_hash_presence_for_deduplication` L92 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `TestObservatoryPerformance.test_04_snapshot_idempotence_and_thread_safety` L100 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `TestObservatoryPerformance.test_04_snapshot_idempotence_and_thread_safety` L101 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `TestObservatoryPerformance.test_05_server_rate_control_defaults` L110 -> `VisualObservatoryServer.__init__` [CALL/LIVE_WIRED]
1. `TestObservatoryPerformance.test_05_server_rate_control_defaults` L110 -> `VisualObservatoryServer` [CALL/LIVE_WIRED]
1. `TestObservatoryPerformance.test_06_world_model_database_immutability` L120 -> `VisualObservatoryTap.get_snapshot` [CALL/LIVE_WIRED]
1. `TestObservatoryPerformance.test_06_world_model_database_immutability` L121 -> `VisualObservatoryTap.get_world_model_stats` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON OBSERVATORY — PERFORMANCE & RENDERING STABILITY VERIFICATION TEST SUITE ========================================*.
- [INFERRED] The file is a observatory module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 10 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: machine-validated ontology schema, versus free-form YAML.
- Canon anchor: Laws 12, 14, 20 (canonical ontology, no hardcoded domain belief) (`01 §3.6 cold start priors`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SQLITE_HANDLE(x1 @ 115).
- Dead callables in this file: `TestObservatoryPerformance.setUp` L34, `TestObservatoryPerformance.test_01_frontend_source_zero_navigation_apis` L38, `TestObservatoryPerformance.test_02_snapshot_frame_coherency_fields` L65, `TestObservatoryPerformance.test_03_image_sha256_hash_presence_for_deduplication` L77, `TestObservatoryPerformance.test_04_snapshot_idempotence_and_thread_safety` L98, `TestObservatoryPerformance.test_05_server_rate_control_defaults` L108, `TestObservatoryPerformance.test_06_world_model_database_immutability` L113.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `observatory/backend/test_what_ultron_sees.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — "WHAT DOES ULTRON SEE?" FORENSIC TEST SUITE ==================================================================*

- Path: `observatory/backend/test_what_ultron_sees.py:1-344` (verified length 344 lines, 15076 bytes).
- Classes: `TestWhatUltronSees` L48-340 (bases: unittest.TestCase, 24 methods).
- Owned state: instance attributes `TestWhatUltronSees.eye` L52, `TestWhatUltronSees.tap` L53, `TestWhatUltronSees.frame_ref` L68, `TestWhatUltronSees.frame_id` L69, `TestWhatUltronSees.luminance_map` L71, `TestWhatUltronSees.contrast_map` L72, `TestWhatUltronSees.edge_map` L73, `TestWhatUltronSees.motion_map` L74, `TestWhatUltronSees.saliency_map` L75; SQLite handles ['db_path = WORKSPACE / "systems" / "world_model" / "data" / "world_memory.db"']
- Concurrency evidence: none detected
- In-edges: 18, out-edges: 77.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `observatory/backend/test_what_ultron_sees.py` x18 (e.g. `TestWhatUltronSees._create_mock_packet`).

Outgoing callees/channels: `CALL VisualObservatoryTap.get_snapshot` x19; `CALL TestWhatUltronSees._create_mock_packet` x18; `CALL VisualObservatoryTap._ingest_packet` x18; `CALL VisualObservatoryTap.__init__` x2; `CALL VisualObservatoryTap` x2; `CALL Eye.__init__` x1; `CALL Eye` x1; `CALL Eye.shutdown` x1; `CALL VisualEntity` x1; `CALL SpatialObservation` x1; `CALL MotionEstimate` x1; `CALL AppearanceBundle` x1.

Evidence lines: `observatory/backend/test_what_ultron_sees.py:52 -> Runtime/organs/eye/system.py:Eye.__init__`, `observatory/backend/test_what_ultron_sees.py:52 -> Runtime/organs/eye/system.py:Eye`, `observatory/backend/test_what_ultron_sees.py:53 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap.__init__`, `observatory/backend/test_what_ultron_sees.py:53 -> observatory/backend/telemetry_tap.py:VisualObservatoryTap`, `observatory/backend/test_what_ultron_sees.py:57 -> Runtime/organs/eye/system.py:Eye.shutdown`, `observatory/backend/test_what_ultron_sees.py:81 -> Runtime/organs/eye/models/eye_models.py:VisualEntity`, `observatory/backend/test_what_ultron_sees.py:83 -> Runtime/organs/eye/models/eye_models.py:SpatialObservation`, `observatory/backend/test_what_ultron_sees.py:89 -> Runtime/organs/eye/models/eye_models.py:MotionEstimate`.

```mermaid
flowchart LR
  nTestWhatUltronSees["TestWhatUltronSees (L48-340)"]
  nTestWhatUltronSees_setUp -->|"__init__"| t_nEyeEye___init__["Eye.__init__ @Runtime/organs/eye/system.py"]
  nTestWhatUltronSees_setUp -->|"Eye"| t_nEyeEye["Eye @Runtime/organs/eye/system.py"]
  nTestWhatUltronSees_setUp -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_setUp -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_tearDown -->|"shutdown"| t_nEyeEye_shutdown["Eye.shutdown @Runtime/organs/eye/system.py"]
  nTestWhatUltronSees__create_mock_packet -->|"VisualEntity"| t_nVisualEntityVisualEntity["VisualEntity @Runtime/organs/eye/models/eye_models.py"]
  nTestWhatUltronSees__create_mock_packet -->|"SpatialObservation"| t_nSpatialObservationSpatialObservation["SpatialObservation @Runtime/organs/eye/models/eye_models.py"]
  nTestWhatUltronSees__create_mock_packet -->|"MotionEstimate"| t_nMotionEstimateMotionEstimate["MotionEstimate @Runtime/organs/eye/models/eye_models.py"]
  nTestWhatUltronSees__create_mock_packet -->|"AppearanceBundle"| t_nAppearanceBundleAppearanceBundle["AppearanceBundle @Runtime/organs/eye/models/eye_models.py"]
  nTestWhatUltronSees__create_mock_packet -->|"ObservationPacket"| t_nObservationPacketObservationPacket["ObservationPacket @Runtime/organs/eye/models/eye_models.py"]
  nTestWhatUltronSees__create_mock_packet -->|"ClockSync"| t_nClockSyncClockSync["ClockSync @Runtime/organs/eye/models/eye_models.py"]
  nTestWhatUltronSees__create_mock_packet -->|"LiveCameraState"| t_nLiveCameraStateLiveCameraState["LiveCameraState @Runtime/organs/eye/models/eye_models.py"]
  nTestWhatUltronSees__create_mock_packet -->|"EyeDiagnostics"| t_nEyeDiagnosticsEyeDiagnostics["EyeDiagnostics @Runtime/organs/eye/models/eye_models.py"]
  nTestWhatUltronSees__create_mock_packet -->|"ConfidenceDistribution"| t_nConfidenceDistributionConfidenceDistribution["ConfidenceDistribution @Runtime/organs/eye/models/eye_models.py"]
  nTestWhatUltronSees_test_01_pixel_inspector_actual_frame_bind -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_01_pixel_inspector_actual_frame_bind -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_01_pixel_inspector_actual_frame_bind -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_02_dynamic_rgb_statistics -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_02_dynamic_rgb_statistics -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_02_dynamic_rgb_statistics -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_03_dominant_colors_swatches -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_03_dominant_colors_swatches -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_03_dominant_colors_swatches -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_04_retina_maps_frame_synchronization -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_04_retina_maps_frame_synchronization -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_04_retina_maps_frame_synchronization -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_05_luminance_dynamics -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_05_luminance_dynamics -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_05_luminance_dynamics -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_06_contrast_dynamics -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_06_contrast_dynamics -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_06_contrast_dynamics -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_07_edge_dynamics -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_07_edge_dynamics -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_07_edge_dynamics -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_08_motion_dynamics -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_08_motion_dynamics -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_08_motion_dynamics -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_09_saliency_dynamics -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_09_saliency_dynamics -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_09_saliency_dynamics -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_10_no_fake_gaze -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_11_no_fake_color_claims -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_11_no_fake_color_claims -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_11_no_fake_color_claims -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_12_entity_multi_signal_crops -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_12_entity_multi_signal_crops -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_12_entity_multi_signal_crops -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_13_visual_delta_dynamics -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_13_visual_delta_dynamics -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_13_visual_delta_dynamics -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_14_proof_chain_granular_states -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_14_proof_chain_granular_states -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_14_proof_chain_granular_states -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_15_visual_vs_interpreted_matrix -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_15_visual_vs_interpreted_matrix -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_15_visual_vs_interpreted_matrix -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_16_camera_disconnect_truthfulness -->|"__init__"| t_nVisualObservatoryTapVisualObservatoryTap___init__["VisualObservatoryTap.__init__ @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_16_camera_disconnect_truthfulness -->|"VisualObservatoryTap"| t_nVisualObservatoryTapVisualObservatoryTap["VisualObservatoryTap @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_16_camera_disconnect_truthfulness -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_17_non_mutation_of_eye_state -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_17_non_mutation_of_eye_state -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_18_database_immutability -->|"get_world_model_stats"| t_nVisualObservatoryTapVisualObservatoryTap_get_world_model_sta["VisualObservatoryTap.get_world_model_stats @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_19_downstream_yolo_evidence_separati -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_20_frame_inspector_preserves_identit -->|"_create_mock_packet"| t_nTestWhatUltronSeesTestWhatUltronSees__create_mock_packet["TestWhatUltronSees._create_mock_packet @observatory/backend/test_what_ultron_sees.py"]
  nTestWhatUltronSees_test_20_frame_inspector_preserves_identit -->|"_ingest_packet"| t_nVisualObservatoryTapVisualObservatoryTap__ingest_packet["VisualObservatoryTap._ingest_packet @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_20_frame_inspector_preserves_identit -->|"get_snapshot"| t_nVisualObservatoryTapVisualObservatoryTap_get_snapshot["VisualObservatoryTap.get_snapshot @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_21_existing_observatory_endpoints_in -->|"get_eye_summary"| t_nVisualObservatoryTapVisualObservatoryTap_get_eye_summary["VisualObservatoryTap.get_eye_summary @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_21_existing_observatory_endpoints_in -->|"get_retina_summary"| t_nVisualObservatoryTapVisualObservatoryTap_get_retina_summary["VisualObservatoryTap.get_retina_summary @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_21_existing_observatory_endpoints_in -->|"get_entities_summary"| t_nVisualObservatoryTapVisualObservatoryTap_get_entities_summar["VisualObservatoryTap.get_entities_summary @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_21_existing_observatory_endpoints_in -->|"get_diagnostics_summary"| t_nVisualObservatoryTapVisualObservatoryTap_get_diagnostics_sum["VisualObservatoryTap.get_diagnostics_summary @observatory/backend/telemetry_tap.py"]
  nTestWhatUltronSees_test_21_existing_observatory_endpoints_in -->|"get_forensic_summary"| t_nVisualObservatoryTapVisualObservatoryTap_get_forensic_summar["VisualObservatoryTap.get_forensic_summary @observatory/backend/telemetry_tap.py"]
  i_nTestWhatUltronSees_test_01_pixel_inspector_actual_frame_bind["TestWhatUltronSees.test_01_pixel_inspector_actual_frame_binding"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_02_dynamic_rgb_statisticsobservatory["TestWhatUltronSees.test_02_dynamic_rgb_statistics"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_02_dynamic_rgb_statisticsobservatory["TestWhatUltronSees.test_02_dynamic_rgb_statistics"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_03_dominant_colors_swatchesobservato["TestWhatUltronSees.test_03_dominant_colors_swatches"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_04_retina_maps_frame_synchronization["TestWhatUltronSees.test_04_retina_maps_frame_synchronization"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_05_luminance_dynamicsobservatory_bac["TestWhatUltronSees.test_05_luminance_dynamics"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_06_contrast_dynamicsobservatory_back["TestWhatUltronSees.test_06_contrast_dynamics"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_07_edge_dynamicsobservatory_backend_["TestWhatUltronSees.test_07_edge_dynamics"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_08_motion_dynamicsobservatory_backen["TestWhatUltronSees.test_08_motion_dynamics"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_09_saliency_dynamicsobservatory_back["TestWhatUltronSees.test_09_saliency_dynamics"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_11_no_fake_color_claimsobservatory_b["TestWhatUltronSees.test_11_no_fake_color_claims"] --> nobservatory_backend_test_what_ultron_sees_py
  i_nTestWhatUltronSees_test_12_entity_multi_signal_cropsobservat["TestWhatUltronSees.test_12_entity_multi_signal_crops"] --> nobservatory_backend_test_what_ultron_sees_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TestWhatUltronSees.setUp` L52 -> `Eye.__init__` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees.setUp` L52 -> `Eye` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees.setUp` L53 -> `VisualObservatoryTap.__init__` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees.setUp` L53 -> `VisualObservatoryTap` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees.tearDown` L57 -> `Eye.shutdown` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees._create_mock_packet` L81 -> `VisualEntity` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees._create_mock_packet` L83 -> `SpatialObservation` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees._create_mock_packet` L89 -> `MotionEstimate` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees._create_mock_packet` L90 -> `AppearanceBundle` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees._create_mock_packet` L97 -> `ObservationPacket` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees._create_mock_packet` L100 -> `ClockSync` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees._create_mock_packet` L102 -> `LiveCameraState` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees._create_mock_packet` L111 -> `EyeDiagnostics` [CALL/LIVE_WIRED]
1. `TestWhatUltronSees._create_mock_packet` L112 -> `ConfidenceDistribution` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — "WHAT DOES ULTRON SEE?" FORENSIC TEST SUITE ==================================================================*.
- [INFERRED] Class-level contract: *Test suite asserting the forensic accuracy and zero-fabrication of 'What Does ULTRON See?'*.
- [INFERRED] The file is a observatory module wired through 16 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 77 verified out-edge(s) and 18 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: machine-validated ontology schema, versus free-form YAML.
- Canon anchor: Laws 12, 14, 20 (canonical ontology, no hardcoded domain belief) (`01 §3.6 cold start priors`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SQLITE_HANDLE(x1 @ 306).
- Dead callables in this file: `TestWhatUltronSees.setUp` L51, `TestWhatUltronSees.tearDown` L55, `TestWhatUltronSees.test_01_pixel_inspector_actual_frame_binding` L119, `TestWhatUltronSees.test_02_dynamic_rgb_statistics` L131, `TestWhatUltronSees.test_03_dominant_colors_swatches` L146, `TestWhatUltronSees.test_04_retina_maps_frame_synchronization` L158, `TestWhatUltronSees.test_05_luminance_dynamics` L168, `TestWhatUltronSees.test_06_contrast_dynamics` L178, `TestWhatUltronSees.test_07_edge_dynamics` L188, `TestWhatUltronSees.test_08_motion_dynamics` L198.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 23 dead callable(s) sit inside an otherwise live module.


---

## Non-Python in-scope assets (C++ cores, YAML/JSON contracts)

These files are inside the mandated scope (`.cpp`, `.h`, core `.yaml/.json`). They carry no Python call graph, so wiring is proven by name reference from source instead.

### `config/api_keys.json`

**Q1. WHAT IS IT?** `config/api_keys.json:1-26` (861 bytes, 26 lines). Declaration count: 16. Top declarations: key `company` L3, key `model` L4, key `key` L5, key `endpoint` L6, key `company` L9, key `model` L10, key `key` L11, key `endpoint` L12, key `company` L15, key `model` L16, key `key` L17, key `endpoint` L18.

**Q2. HOW IS IT WIRED?** Referenced by name at `Runtime/network/ws_server.py:124`, `Runtime/network/ws_server.py:127`, `systems/language/pipeline/response_validator.py:32`, `systems/language/providers/reasoning.py:26`, `systems/language/providers/reasoning.py:30`, `systems/language/providers/reasoning.py:33`, `systems/language/providers/translation.py:22`, `systems/language/providers/translation.py:26` (+7 more).

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["config/api_keys.json"]
  f -->|read| c["Runtime/network/ws_server.py"]
```

### `config/ultron_constitution/cognition.yaml`

**Q1. WHAT IS IT?** `config/ultron_constitution/cognition.yaml:1-47` (1715 bytes, 47 lines). Declaration count: 0. No class/function/key declaration matched, so the file is data or a header body.

**Q2. HOW IS IT WIRED?** Referenced by name at `systems/long_term_memory/bootstrap.py:9`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["config/ultron_constitution/cognition.yaml"]
  f -->|read| c["systems/long_term_memory/bootstrap.py"]
```

### `config/ultron_constitution/epistemology.yaml`

**Q1. WHAT IS IT?** `config/ultron_constitution/epistemology.yaml:1-134` (3506 bytes, 134 lines). Declaration count: 0. No class/function/key declaration matched, so the file is data or a header body.

**Q2. HOW IS IT WIRED?** Referenced by name at `systems/long_term_memory/bootstrap.py:8`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["config/ultron_constitution/epistemology.yaml"]
  f -->|read| c["systems/long_term_memory/bootstrap.py"]
```

### `config/ultron_constitution/human_goals.yaml`

**Q1. WHAT IS IT?** `config/ultron_constitution/human_goals.yaml:1-105` (3244 bytes, 105 lines). Declaration count: 0. No class/function/key declaration matched, so the file is data or a header body.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["config/ultron_constitution/human_goals.yaml"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `config/ultron_constitution/learning_constitution.yaml`

**Q1. WHAT IS IT?** `config/ultron_constitution/learning_constitution.yaml:1-42` (2914 bytes, 42 lines). Declaration count: 0. No class/function/key declaration matched, so the file is data or a header body.

**Q2. HOW IS IT WIRED?** Referenced by name at `systems/long_term_memory/bootstrap.py:10`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["config/ultron_constitution/learning_constitution.yaml"]
  f -->|read| c["systems/long_term_memory/bootstrap.py"]
```

### `config/ultron_constitution/manifest.yaml`

**Q1. WHAT IS IT?** `config/ultron_constitution/manifest.yaml:1-24` (449 bytes, 24 lines). Declaration count: 2. Top declarations: key `constitution_version` L1, key `seeds` L3.

**Q2. HOW IS IT WIRED?** Referenced by name at `systems/long_term_memory/bootstrap.py:5`, `systems/long_term_memory/bootstrap.py:50`, `systems/long_term_memory/bootstrap.py:279`, `systems/long_term_memory/bootstrap.py:289`, `systems/long_term_memory/bootstrap.py:336`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["config/ultron_constitution/manifest.yaml"]
  f -->|read| c["systems/long_term_memory/bootstrap.py"]
```

### `config/ultron_constitution/ontology.yaml`

**Q1. WHAT IS IT?** `config/ultron_constitution/ontology.yaml:1-633` (11239 bytes, 633 lines). Declaration count: 0. No class/function/key declaration matched, so the file is data or a header body.

**Q2. HOW IS IT WIRED?** Referenced by name at `systems/long_term_memory/bootstrap.py:6`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["config/ultron_constitution/ontology.yaml"]
  f -->|read| c["systems/long_term_memory/bootstrap.py"]
```

### `config/ultron_constitution/physical_priors.yaml`

**Q1. WHAT IS IT?** `config/ultron_constitution/physical_priors.yaml:1-80` (1959 bytes, 80 lines). Declaration count: 0. No class/function/key declaration matched, so the file is data or a header body.

**Q2. HOW IS IT WIRED?** Referenced by name at `systems/long_term_memory/bootstrap.py:11`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["config/ultron_constitution/physical_priors.yaml"]
  f -->|read| c["systems/long_term_memory/bootstrap.py"]
```

### `config/ultron_constitution/self_model.yaml`

**Q1. WHAT IS IT?** `config/ultron_constitution/self_model.yaml:1-99` (2491 bytes, 99 lines). Declaration count: 0. No class/function/key declaration matched, so the file is data or a header body.

**Q2. HOW IS IT WIRED?** Referenced by name at `systems/long_term_memory/bootstrap.py:7`.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Free-form keys have no validator; a typo becomes a silent default at the consumer, which converts UNKNOWN into a nominal value (01 §3.3).

**Q7. DISPOSITION.** KEEP_IN_CLEAN_DESIGN — add schema validation before reuse.

```mermaid
flowchart LR
  f["config/ultron_constitution/self_model.yaml"]
  f -->|read| c["systems/long_term_memory/bootstrap.py"]
```

### `forensic_report.json`

**Q1. WHAT IS IT?** `forensic_report.json:1-82` (2075 bytes, 82 lines). Declaration count: 55. Top declarations: key `timestamp` L2, key `phases_executed` L3, key `phases_passed` L4, key `phases_failed` L5, key `details` L6, key `phase` L8, key `status` L9, key `duration_sec` L10, key `error` L11, key `phase` L14, key `status` L15, key `duration_sec` L16.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["forensic_report.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

### `result.json`

**Q1. WHAT IS IT?** `result.json:1-6` (184 bytes, 6 lines). Declaration count: 4. Top declarations: key `status` L2, key `details` L3, key `phase` L4, key `stage` L5.

**Q2. HOW IS IT WIRED?** **No in-scope source references this file name**, so it is not on a live wire.

**Q3. HOW DOES IT WORK?** Declarative data. Keys are read by the loader path named in Q2; unknown keys are ignored silently by the consumer.

**Q4. WHY THIS WAY?** [INFERRED] Static ontology/config lets the runtime start without a database; the constitution YAML encodes the invariant safety/value constraints of 04 §3.

**Q5. ALTERNATIVE + CANON.** A schema-validated ontology (JSON Schema / pydantic) would reject drift. Canon anchor: Laws 12, 14, 20 — ontology and config must not hardcode domain belief (`01 §3.6 cold-start priors`).

**Q6. WHAT DRIFTS?** Nothing loads this file by name inside the audited scope, so its content may be stale or duplicated elsewhere.

**Q7. DISPOSITION.** DELETE_DEAD_OR_SILO — unreferenced artefact.

```mermaid
flowchart LR
  f["result.json"]
  f -->|no_reader| c["NO_CONSUMER"]
```

