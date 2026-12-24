# Slice `s00_root_entrypoints` — Root Organism & Entrypoints

**Files in slice:** 11 | **Lines:** 3583 | **Verified edges:** 245 | **Dead callables:** 49

**Canon anchor:** Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) — `01 §2 continuous operation; 05 §1 boundary asymmetry`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `boot_manager.py` | 840 | 1 | 0 | 39 | 27 | 154 | AST_FULL_SCAN |
| 2 | `brain.py` | 511 | 1 | 0 | 43 | 71 | 21 | AST_FULL_SCAN |
| 3 | `cli_chat.py` | 84 | 0 | 1 | 2 | 0 | 17 | AST_FULL_SCAN |
| 4 | `debug_goal.py` | 45 | 0 | 1 | 3 | 1 | 7 | AST_FULL_SCAN |
| 5 | `mind.py` | 59 | 1 | 0 | 2 | 18 | 0 | AST_FULL_SCAN |
| 6 | `restore_db.py` | 32 | 0 | 1 | 1 | 1 | 9 | AST_FULL_SCAN |
| 7 | `run_recon.py` | 98 | 0 | 1 | 2 | 2 | 1 | AST_FULL_SCAN |
| 8 | `run_ultron.py` | 708 | 3 | 1 | 34 | 13 | 94 | AST_FULL_SCAN |
| 9 | `self.py` | 224 | 1 | 0 | 20 | 17 | 4 | AST_FULL_SCAN |
| 10 | `ultron_cli.py` | 646 | 1 | 1 | 80 | 34 | 59 | AST_FULL_SCAN |
| 11 | `wake_brain_v3.py` | 336 | 0 | 7 | 20 | 12 | 69 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_ROOT_BOOT -.-> nSG_COGNITION
  nSG_ROOT_BOOT --> nSG_COGNITION
  nSG_ROOT_BOOT -.-> nSG_CONNECTOR
  nSG_ROOT_BOOT -.-> nSG_EXEC
  nSG_ROOT_BOOT -.-> nSG_MEMORY_STORES
  nSG_ROOT_BOOT --> nSG_MEMORY_STORES
  nSG_ROOT_BOOT -.-> nSG_RUNTIME
  nSG_ROOT_BOOT --> nSG_RUNTIME
```


---

## `boot_manager.py`

### Q1. WHAT IS IT?

Module docstring: *VirajVerse Brain Boot Manager (v4 - Frozen AGI Specification) ============================================================== OS-style boot orchestrator that executes the canonical 8-phase startup life*

- Path: `boot_manager.py:1-840` (verified length 840 lines, 42255 bytes).
- Classes: `BootManager` L53-826 (bases: object, 33 methods).
- Owned state: instance attributes `BootManager.brain` L60, `BootManager.boot_start_time` L61, `BootManager.runtime_ready` L62, `BootManager.brain_ready` L63, `BootManager.organs_mounted` L64, `BootManager.connector_bridge` L65, `BootManager.supervisor` L66, `BootManager.connector_required` L67, `BootManager.post_results` L68, `BootManager.restored_state` L69; SQLite handles ['ltm_db_path = os.path.join(os.path.dirname(__file__), "data", "ltm_memory.db")', 'ltm_db_path = os.path.join(os.path.dirname(__file__), "systems", "long_term_memory", "data", "ltm_memory.db")']
- Concurrency evidence: none detected
- In-edges: 27, out-edges: 39.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `boot_manager.py` x18 (e.g. `BootManager._phase1_boot_runtime`); `wake_brain_v3.py` x6 (e.g. `BootManager.__init__`); `test_wake_and_route.py` x3 (e.g. `BootManager.__init__`).

Outgoing callees/channels: `CALL BootManager._abort_boot` x7; `CALL verify_epistemic_invariants` x2; `CALL BootManager._phase1_boot_runtime` x1; `CALL BootManager._phase2_boot_brain_and_knowledge_integrity` x1; `CALL BootManager._phase3_audit_cognitive_systems_readiness` x1; `CALL BootManager._phase4_restore_previous_state_and_goals` x1; `CALL BootManager._phase5_mount_physical_organs` x1; `CALL BootManager._phase6_run_cognitive_post` x1; `CALL BootManager._phase7_enter_alive_state_and_supervisor_handover` x1; `CALL BootManager._phase8_first_observation_and_prediction_continuity` x1; `CALL BootManager._start_continuous_sensor_streams` x1; `CALL BootManager._print_boot_summary` x1.

Evidence lines: `boot_manager.py:81 -> boot_manager.py:BootManager._phase1_boot_runtime`, `boot_manager.py:82 -> boot_manager.py:BootManager._abort_boot`, `boot_manager.py:85 -> boot_manager.py:BootManager._phase2_boot_brain_and_knowledge_integrity`, `boot_manager.py:86 -> boot_manager.py:BootManager._abort_boot`, `boot_manager.py:89 -> boot_manager.py:BootManager._phase3_audit_cognitive_systems_readiness`, `boot_manager.py:90 -> boot_manager.py:BootManager._abort_boot`, `boot_manager.py:93 -> boot_manager.py:BootManager._phase4_restore_previous_state_and_goals`, `boot_manager.py:94 -> boot_manager.py:BootManager._abort_boot`.

```mermaid
flowchart LR
  nBootManager["BootManager (L53-826)"]
  nBootManager_run -.->|"_phase1_boot_runtime"| t_nBootManagerBootManager__phase1_boot_runtime["BootManager._phase1_boot_runtime @boot_manager.py"]
  nBootManager_run -.->|"_abort_boot"| t_nBootManagerBootManager__abort_boot["BootManager._abort_boot @boot_manager.py"]
  nBootManager_run -.->|"_phase2_boot_brain_and_knowledge_integrity"| t_nBootManagerBootManager__phase2_boot_brain_and_knowledge_inte["BootManager._phase2_boot_brain_and_knowledge_integrity @boot_manager.py"]
  nBootManager_run -.->|"_phase3_audit_cognitive_systems_readiness"| t_nBootManagerBootManager__phase3_audit_cognitive_systems_readi["BootManager._phase3_audit_cognitive_systems_readiness @boot_manager.py"]
  nBootManager_run -.->|"_phase4_restore_previous_state_and_goals"| t_nBootManagerBootManager__phase4_restore_previous_state_and_go["BootManager._phase4_restore_previous_state_and_goals @boot_manager.py"]
  nBootManager_run -.->|"_phase5_mount_physical_organs"| t_nBootManagerBootManager__phase5_mount_physical_organs["BootManager._phase5_mount_physical_organs @boot_manager.py"]
  nBootManager_run -.->|"_phase6_run_cognitive_post"| t_nBootManagerBootManager__phase6_run_cognitive_post["BootManager._phase6_run_cognitive_post @boot_manager.py"]
  nBootManager_run -.->|"_phase7_enter_alive_state_and_supervisor_handover"| t_nBootManagerBootManager__phase7_enter_alive_state_and_supervi["BootManager._phase7_enter_alive_state_and_supervisor_handover @boot_manager.py"]
  nBootManager_run -.->|"_phase8_first_observation_and_prediction_continuity"| t_nBootManagerBootManager__phase8_first_observation_and_predict["BootManager._phase8_first_observation_and_prediction_continuity @boot_manager.py"]
  nBootManager_run -.->|"_start_continuous_sensor_streams"| t_nBootManagerBootManager__start_continuous_sensor_streams["BootManager._start_continuous_sensor_streams @boot_manager.py"]
  nBootManager_run -.->|"_print_boot_summary"| t_nBootManagerBootManager__print_boot_summary["BootManager._print_boot_summary @boot_manager.py"]
  nBootManager__phase1_boot_runtime -.->|"boot"| t_nbootboot["boot @Runtime/api.py"]
  nBootManager__phase2_boot_brain_and_knowledge_integrity -.->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  nBootManager__phase2_boot_brain_and_knowledge_integrity -.->|"run_bootstrap"| t_nrun_bootstraprun_bootstrap["run_bootstrap @systems/long_term_memory/bootstrap.py"]
  nBootManager__phase2_boot_brain_and_knowledge_integrity -.->|"verify_bootstrap_integrity"| t_nverify_bootstrap_integrityverify_bootstrap_integrity["verify_bootstrap_integrity @systems/long_term_memory/bootstrap.py"]
  nBootManager__phase2_boot_brain_and_knowledge_integrity -.->|"verify_epistemic_invariants"| t_nverify_epistemic_invariantsverify_epistemic_invariants["verify_epistemic_invariants @systems/long_term_memory/bootstrap.py"]
  nBootManager__phase5_mount_physical_organs -.->|"mount_organs"| t_nmount_organsmount_organs["mount_organs @Runtime/api.py"]
  nBootManager__post_probe2_db_schema -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nBootManager__post_probe2_db_schema -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nBootManager__post_probe3_epistemic_bounds -->|"verify_epistemic_invariants"| t_nverify_epistemic_invariantsverify_epistemic_invariants["verify_epistemic_invariants @systems/long_term_memory/bootstrap.py"]
  nBootManager__phase7_enter_alive_state_and_supervisor_handove -.->|"get_instance"| t_nConnectorEventBusConnectorEventBus_get_instance["ConnectorEventBus.get_instance @Connector/connector_event_bus.py"]
  nBootManager__phase7_enter_alive_state_and_supervisor_handove -.->|"__init__"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge___init__["RuntimeConnectorBridge.__init__ @Runtime/connector/runtime_connector_bridge.py"]
  nBootManager__phase7_enter_alive_state_and_supervisor_handove -.->|"RuntimeConnectorBridge"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge["RuntimeConnectorBridge @Runtime/connector/runtime_connector_bridge.py"]
  nBootManager__phase7_enter_alive_state_and_supervisor_handove -.->|"attach_trigger_bus"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge_attach_trigger_["RuntimeConnectorBridge.attach_trigger_bus @Runtime/connector/runtime_connector_bridge.py"]
  nBootManager__phase7_enter_alive_state_and_supervisor_handove -.->|"start"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge_start["RuntimeConnectorBridge.start @Runtime/connector/runtime_connector_bridge.py"]
  nBootManager__phase7_enter_alive_state_and_supervisor_handove -.->|"__init__"| t_nLifecycleSupervisorLifecycleSupervisor___init__["LifecycleSupervisor.__init__ @systems/executive/supervisor.py"]
  nBootManager__phase7_enter_alive_state_and_supervisor_handove -.->|"LifecycleSupervisor"| t_nLifecycleSupervisorLifecycleSupervisor["LifecycleSupervisor @systems/executive/supervisor.py"]
  nBootManager__phase7_enter_alive_state_and_supervisor_handove -.->|"start_monitoring"| t_nLifecycleSupervisorLifecycleSupervisor_start_monitoring["LifecycleSupervisor.start_monitoring @systems/executive/supervisor.py"]
  nBootManager__phase8_first_observation_and_prediction_continu -.->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
  nBootManager_cleanup -.->|"stop_monitoring"| t_nLifecycleSupervisorLifecycleSupervisor_stop_monitoring["LifecycleSupervisor.stop_monitoring @systems/executive/supervisor.py"]
  nBootManager_cleanup -.->|"stop"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge_stop["RuntimeConnectorBridge.stop @Runtime/connector/runtime_connector_bridge.py"]
  nBootManager_cleanup -.->|"unmount_organs"| t_nunmount_organsunmount_organs["unmount_organs @Runtime/api.py"]
  n_module_ -->|"__init__"| t_nBootManagerBootManager___init__["BootManager.__init__ @boot_manager.py"]
  i_nBootManager_runboot_manager_py_81____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_82____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_85____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_86____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_89____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_90____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_93____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_94____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_97____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_98____boot_manager_py_BootMan["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_101____boot_manager_py_BootMa["BootManager.run"] --> nboot_manager_py
  i_nBootManager_runboot_manager_py_102____boot_manager_py_BootMa["BootManager.run"] --> nboot_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `BootManager.run` L81 -> `BootManager._phase1_boot_runtime` [CALL/CONDITIONAL]
1. `BootManager.run` L82 -> `BootManager._abort_boot` [CALL/CONDITIONAL]
1. `BootManager.run` L85 -> `BootManager._phase2_boot_brain_and_knowledge_integrity` [CALL/CONDITIONAL]
1. `BootManager.run` L86 -> `BootManager._abort_boot` [CALL/CONDITIONAL]
1. `BootManager.run` L89 -> `BootManager._phase3_audit_cognitive_systems_readiness` [CALL/CONDITIONAL]
1. `BootManager.run` L90 -> `BootManager._abort_boot` [CALL/CONDITIONAL]
1. `BootManager.run` L93 -> `BootManager._phase4_restore_previous_state_and_goals` [CALL/CONDITIONAL]
1. `BootManager.run` L94 -> `BootManager._abort_boot` [CALL/CONDITIONAL]
1. `BootManager.run` L97 -> `BootManager._phase5_mount_physical_organs` [CALL/CONDITIONAL]
1. `BootManager.run` L98 -> `BootManager._abort_boot` [CALL/CONDITIONAL]
1. `BootManager.run` L101 -> `BootManager._phase6_run_cognitive_post` [CALL/CONDITIONAL]
1. `BootManager.run` L102 -> `BootManager._abort_boot` [CALL/CONDITIONAL]
1. `BootManager.run` L105 -> `BootManager._phase7_enter_alive_state_and_supervisor_handover` [CALL/CONDITIONAL]
1. `BootManager.run` L106 -> `BootManager._abort_boot` [CALL/CONDITIONAL]

Error path: 24 handler(s) degrade silently (lines 119, 153, 215, 304, 341, 382, 412, 618, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *VirajVerse Brain Boot Manager (v4 - Frozen AGI Specification) ============================================================== OS-style boot orchestrator that executes the canonical 8-phase startup life*.
- [INFERRED] Class-level contract: *Boot Manager orchestrates Brain wakeup following OS boot pattern: Runtime → Brain → Knowledge Integrity → State Restore → Organs → POST → ALIVE → Supervisor*.
- [INFERRED] The file is a boot_manager.py module wired through 12 in-scope import(s).
- [INFERRED] Its 24 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 39 verified out-edge(s) and 27 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- Violations found in this file:
- **BROAD_EXCEPT x18** at boot_manager.py:119, 153, 215, 304, 341, 382 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x6** at boot_manager.py:119, 153, 215, 304, 341, 737 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x127 @ 76,77,78,125,126,127,135,136,139,140,141,142,146,150,161,162,167,176,178,180,182); BROAD_EXCEPT(x18 @ 119,153,215,304,341,382,412,618,643,652,633,737,684,757,803,810,818,825); SWALLOWED_RETURN_DEFAULT(x6 @ 119,153,215,304,341,737); SQLITE_HANDLE(x2 @ 168,170); HARDCODED_PORT(x1 @ 650).
- Dead callables in this file: `BootManager._post_probe1_identity` L397, `BootManager._post_probe2_db_schema` L402, `BootManager._post_probe3_epistemic_bounds` L417, `BootManager._post_probe4_causal_inferencing` L423, `BootManager._post_probe5_contradiction_detection` L430, `BootManager._post_probe6_goal_hierarchy` L441, `BootManager._post_probe7_prediction_engine` L452, `BootManager._post_probe8_decision_engine` L463, `BootManager._post_probe9_perception_fusion` L475, `BootManager._post_probe10_metacognition` L486.
- 36 conditional wire(s) fire only under feature/config guards: BootManager._phase1_boot_runtime, BootManager._abort_boot, BootManager._phase2_boot_brain_and_knowledge_integrity, BootManager._abort_boot, BootManager._phase3_audit_cognitive_systems_readiness.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 17 dead callable(s) sit inside an otherwise live module.


---

## `brain.py`

### Q1. WHAT IS IT?

- Path: `brain.py:1-511` (verified length 511 lines, 23042 bytes).
- Classes: `Brain` L24-508 (bases: IBrainPublicInterface, 39 methods).
- Owned state: instance attributes `Brain.self` L30, `Brain.mind` L31, `Brain.systems` L32, `Brain._frozen` L33
- Concurrency evidence: SLEEP
- In-edges: 71, out-edges: 43.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `brain.py` x32 (e.g. `Brain.get_executive`); `systems/brain_builder.py` x19 (e.g. `Brain.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x19 (e.g. `Brain.__init__`); `systems/executive/cognitive_orchestrator.py` x1 (e.g. `Brain.get_executive`).

Outgoing callees/channels: `CALL Brain.get_executive` x28; `CALL ObservedOutcome` x2; `CALL Self.get_state` x2; `CALL Self.__init__` x1; `CALL Self` x1; `CALL Mind.__init__` x1; `CALL Mind` x1; `CALL Brain.stop` x1; `CALL Brain.export_decision` x1; `CALL Self.validate_continuity` x1; `CALL Self.restore_consistency` x1; `CALL CognitiveInfo` x1.

Evidence lines: `brain.py:30 -> self.py:Self.__init__`, `brain.py:30 -> self.py:Self`, `brain.py:31 -> mind.py:Mind.__init__`, `brain.py:31 -> mind.py:Mind`, `brain.py:118 -> brain.py:Brain.get_executive`, `brain.py:126 -> brain.py:Brain.get_executive`, `brain.py:134 -> brain.py:Brain.stop`, `brain.py:138 -> brain.py:Brain.get_executive`.

```mermaid
flowchart LR
  nBrain["Brain (L24-508)"]
  nBrain___init__ -->|"__init__"| t_nSelfSelf___init__["Self.__init__ @self.py"]
  nBrain___init__ -->|"Self"| t_nSelfSelf["Self @self.py"]
  nBrain___init__ -->|"__init__"| t_nMindMind___init__["Mind.__init__ @mind.py"]
  nBrain___init__ -->|"Mind"| t_nMindMind["Mind @mind.py"]
  nBrain_start -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_stop -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_stop_living_mind -->|"stop"| t_nBrainBrain_stop["Brain.stop @brain.py"]
  nBrain_inject_interrupt -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_get_vitals -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_get_metrics_summary -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_receive_information -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_think -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_think -.->|"export_decision"| t_nBrainBrain_export_decision["Brain.export_decision @brain.py"]
  nBrain_think -.->|"ObservedOutcome"| t_nObservedOutcomeObservedOutcome["ObservedOutcome @models/cycle_models.py"]
  nBrain_think -->|"validate_continuity"| t_nSelfSelf_validate_continuity["Self.validate_continuity @self.py"]
  nBrain_think -->|"restore_consistency"| t_nSelfSelf_restore_consistency["Self.restore_consistency @self.py"]
  nBrain_think -->|"get_state"| t_nSelfSelf_get_state["Self.get_state @self.py"]
  nBrain_run_cycle -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_run_cycle -.->|"ObservedOutcome"| t_nObservedOutcomeObservedOutcome["ObservedOutcome @models/cycle_models.py"]
  nBrain_stimulate -->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
  nBrain_stimulate -->|"run_cycle"| t_nBrainBrain_run_cycle["Brain.run_cycle @brain.py"]
  nBrain_request_decision -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_request_understanding -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_request_prediction -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_request_memory -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_learn -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_update_world_model -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_update_self -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_export_decision -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_initialize -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_start_living_mind -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_stop_living_mind -->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_enter_alive_state -.->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_get_health_status -.->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_get_health_status -.->|"get_state"| t_nSelfSelf_get_state["Self.get_state @self.py"]
  nBrain_await_ready -.->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_generate_first_thought -.->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  nBrain_shutdown -.->|"stop_living_mind"| t_nBrainBrain_stop_living_mind["Brain.stop_living_mind @brain.py"]
  nBrain_shutdown -.->|"get_executive"| t_nBrainBrain_get_executive["Brain.get_executive @brain.py"]
  i_nBrain_startbrain_py_118____brain_py_Brain_get_executive["Brain.start"] --> nbrain_py
  i_nBrain_stopbrain_py_126____brain_py_Brain_get_executive["Brain.stop"] --> nbrain_py
  i_nBrain_stop_living_mindbrain_py_134____brain_py_Brain_stop["Brain.stop_living_mind"] --> nbrain_py
  i_nBrain_inject_interruptbrain_py_138____brain_py_Brain_get_exe["Brain.inject_interrupt"] --> nbrain_py
  i_nBrain_get_vitalsbrain_py_144____brain_py_Brain_get_executive["Brain.get_vitals"] --> nbrain_py
  i_nBrain_get_metrics_summarybrain_py_151____brain_py_Brain_get_["Brain.get_metrics_summary"] --> nbrain_py
  i_nBrain_receive_informationbrain_py_174____brain_py_Brain_get_["Brain.receive_information"] --> nbrain_py
  i_nBrain_thinkbrain_py_178____brain_py_Brain_get_executive["Brain.think"] --> nbrain_py
  i_nBrain_thinkbrain_py_184____brain_py_Brain_export_decision["Brain.think"] --> nbrain_py
  i_nBrain_thinkbrain_py_190____brain_py_Brain_get_executive["Brain.think"] --> nbrain_py
  i_nBrain_thinkbrain_py_236____brain_py_Brain_get_executive["Brain.think"] --> nbrain_py
  i_nBrain_run_cyclebrain_py_259____brain_py_Brain_get_executive["Brain.run_cycle"] --> nbrain_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `Brain.__init__` L30 -> `Self.__init__` [CALL/LIVE_WIRED]
1. `Brain.__init__` L30 -> `Self` [CALL/LIVE_WIRED]
1. `Brain.__init__` L31 -> `Mind.__init__` [CALL/LIVE_WIRED]
1. `Brain.__init__` L31 -> `Mind` [CALL/LIVE_WIRED]
1. `Brain.start` L118 -> `Brain.get_executive` [CALL/LIVE_WIRED]
1. `Brain.stop` L126 -> `Brain.get_executive` [CALL/LIVE_WIRED]
1. `Brain.stop_living_mind` L134 -> `Brain.stop` [CALL/LIVE_WIRED]
1. `Brain.inject_interrupt` L138 -> `Brain.get_executive` [CALL/LIVE_WIRED]
1. `Brain.get_vitals` L144 -> `Brain.get_executive` [CALL/LIVE_WIRED]
1. `Brain.get_metrics_summary` L151 -> `Brain.get_executive` [CALL/LIVE_WIRED]
1. `Brain.receive_information` L174 -> `Brain.get_executive` [CALL/LIVE_WIRED]
1. `Brain.think` L178 -> `Brain.get_executive` [CALL/LIVE_WIRED]
1. `Brain.think` L184 -> `Brain.export_decision` [CALL/CONDITIONAL]
1. `Brain.think` L190 -> `Brain.get_executive` [CALL/CONDITIONAL]

Error path: 20 handler(s) degrade silently (lines 57, 67, 185, 237, 283, 387, 424, 459, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Brain is the thin structural composition shell holding Self, Mind, and Cognitive Systems. It delegates cognitive cycle execution and orchestration entirely to the Executive.*.
- [INFERRED] The file is a brain.py module wired through 22 in-scope import(s).
- [INFERRED] Its 20 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 43 verified out-edge(s) and 71 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- Violations found in this file:
- **BROAD_EXCEPT x13** at brain.py:67, 57, 185, 237, 283, 387 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x4** at brain.py:67, 57, 185, 237 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x3** at brain.py:387, 459, 473 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **SLEEP x1** at brain.py:455 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x13 @ 67,57,185,237,283,387,424,459,473,506,484,493,502); SILENT_EXCEPT_PASS(x4 @ 67,57,185,237); SWALLOWED_RETURN_DEFAULT(x3 @ 387,459,473); SLEEP(x1 @ 455).
- Dead callables in this file: `Brain.get_subsystem` L70, `Brain.perception` L78, `Brain.world_model` L83, `Brain.prediction` L88, `Brain.executive` L93, `Brain.long_term_memory` L98, `Brain.values` L103, `Brain.inject_interrupt` L136, `Brain.get_vitals` L142, `Brain.get_metrics_summary` L149.
- 14 conditional wire(s) fire only under feature/config guards: Brain.export_decision, Brain.get_executive, ObservedOutcome, Brain.get_executive, Brain.get_executive.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 28 dead callable(s) sit inside an otherwise live module.


---

## `cli_chat.py`

### Q1. WHAT IS IT?

- Path: `cli_chat.py:1-84` (verified length 84 lines, 3367 bytes).
- Module functions: `main()` L7.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: SLEEP, WHILE_TRUE, WHILE_TRUE_LOOP
- In-edges: 0, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL BrainBuilder.build_brain` x1; `CALL CognitiveInfo` x1.

Evidence lines: `cli_chat.py:17 -> systems/language/backup/brain_builder_pre_root_cause_fix.py:BrainBuilder.build_brain`, `cli_chat.py:38 -> models/cycle_models.py:CognitiveInfo`.

```mermaid
flowchart LR
  nmain(["main() L7"])
  nmain -->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  nmain -.->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `main` L17 -> `BrainBuilder.build_brain` [CALL/LIVE_WIRED]
1. `main` L38 -> `CognitiveInfo` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 80)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a cli_chat.py module wired through 2 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 2 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- Violations found in this file:
- **SLEEP x1** at cli_chat.py:22 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **WHILE_TRUE x1** at cli_chat.py:27 — unbounded loop (Law 4 / 05 §3.4)
- **WHILE_TRUE_LOOP x1** at cli_chat.py:27 — unbounded loop inside a function (canon)
- **BROAD_EXCEPT x1** at cli_chat.py:80 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x13 @ 8,9,10,11,18,24,25,34,73,74,75,78,81); SLEEP(x1 @ 22); WHILE_TRUE(x1 @ 27); WHILE_TRUE_LOOP(x1 @ 27); BROAD_EXCEPT(x1 @ 80).
- 1 conditional wire(s) fire only under feature/config guards: CognitiveInfo.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `debug_goal.py`

### Q1. WHAT IS IT?

- Path: `debug_goal.py:1-45` (verified length 45 lines, 1303 bytes).
- Module functions: `debug()` L13.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `debug_goal.py` x1 (e.g. `debug`).

Outgoing callees/channels: `CALL BrainBuilder.build_brain` x1; `CALL CognitiveInfo` x1; `CALL debug` x1.

Evidence lines: `debug_goal.py:14 -> systems/language/backup/brain_builder_pre_root_cause_fix.py:BrainBuilder.build_brain`, `debug_goal.py:21 -> models/cycle_models.py:CognitiveInfo`, `debug_goal.py:45 -> debug_goal.py:debug`.

```mermaid
flowchart LR
  ndebug(["debug() L13"])
  ndebug -->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  ndebug -->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
  n_module_ -->|"debug"| t_ndebugdebug["debug @debug_goal.py"]
  i_n_module_debug_goal_py_45____debug_goal_py_debug["<module>"] --> ndebug_goal_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `debug` L14 -> `BrainBuilder.build_brain` [CALL/LIVE_WIRED]
1. `debug` L21 -> `CognitiveInfo` [CALL/LIVE_WIRED]
1. `<module>` L45 -> `debug` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a debug_goal.py module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x7 @ 27,30,32,35,37,40,42).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `mind.py`

### Q1. WHAT IS IT?

- Path: `mind.py:1-59` (verified length 59 lines, 2254 bytes).
- Classes: `Mind` L6-57 (bases: object, 5 methods).
- Owned state: instance attributes `Mind._lock` L15, `Mind.active_thoughts` L16, `Mind.current_context` L17, `Mind.current_state` L18
- Concurrency evidence: none detected
- In-edges: 18, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x16 (e.g. `Mind.clear_thoughts`); `brain.py` x2 (e.g. `Mind.__init__`).

Outgoing callees/channels: `CALL CognitiveState` x2.

Evidence lines: `mind.py:18 -> models/cycle_models.py:CognitiveState`, `mind.py:28 -> models/cycle_models.py:CognitiveState`.

```mermaid
flowchart LR
  nMind["Mind (L6-57)"]
  nMind___init__ -->|"CognitiveState"| t_nCognitiveStateCognitiveState["CognitiveState @models/cycle_models.py"]
  nMind_transition_to -->|"CognitiveState"| t_nCognitiveStateCognitiveState["CognitiveState @models/cycle_models.py"]
  i_nBrain___init__brain_py_31____mind_py_Mind___init__["Brain.__init__"] --> nmind_py
  i_nBrain___init__brain_py_31____mind_py_Mind["Brain.__init__"] --> nmind_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2383["Executive._run_cycle_core"] --> nmind_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2384["Executive._run_cycle_core"] --> nmind_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2385["Executive._run_cycle_core"] --> nmind_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2419["Executive._run_cycle_core"] --> nmind_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2669["Executive._run_cycle_core"] --> nmind_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2817["Executive._run_cycle_core"] --> nmind_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2877["Executive._run_cycle_core"] --> nmind_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_3062["Executive._run_cycle_core"] --> nmind_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_3250["Executive._run_cycle_core"] --> nmind_py
  i_nExecutive_process_post_actionsystems_executive_executive_py_["Executive.process_post_action"] --> nmind_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `Mind.__init__` L18 -> `CognitiveState` [CALL/LIVE_WIRED]
1. `Mind.transition_to` L28 -> `CognitiveState` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Mind represents the dynamic cognitive activity running inside the Brain. It exists only while processing and maintains current context and active thoughts.*.
- [INFERRED] The file is a mind.py module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 18 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `restore_db.py`

### Q1. WHAT IS IT?

- Path: `restore_db.py:1-32` (verified length 32 lines, 1336 bytes).
- Module functions: `restore_backups()` L5.
- Owned state: SQLite handle(s) ['"causal_memory.db": os.path.join(base_dir, "systems", "causal_reasoning", "data", "causal_memory.db"),', '"cbr_cases.db": os.path.join(base_dir, "systems", "long_term_memory", "data", "cbr_cases.db"),', '"goals.db": os.path.join(base_dir, "systems", "goal", "data", "goals.db"),', '"ltm_memory.db": os.path.join(base_dir, "systems", "long_term_memory", "data", "ltm_memory.db"),', '"world_memory.db": os.path.join(base_dir, "systems", "world_model", "data", "world_memory.db"),']
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `restore_db.py` x1 (e.g. `restore_backups`).

Outgoing callees/channels: `CALL restore_backups` x1.

Evidence lines: `restore_db.py:32 -> restore_db.py:restore_backups`.

```mermaid
flowchart LR
  nrestore_backups(["restore_backups() L5"])
  n_module_ -->|"restore_backups"| t_nrestore_backupsrestore_backups["restore_backups @restore_db.py"]
  i_n_module_restore_db_py_32____restore_db_py_restore_backups["<module>"] --> nrestore_db_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `<module>` L32 -> `restore_backups` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- Violations found in this file:
- **HARDCODED_WIN_PATH x1** at restore_db.py:6 — hardcodes a Windows path, breaking Law 20 hardware independence (Law 20 (implementation independence))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SQLITE_HANDLE(x5 @ 14,15,16,17,18); PRINT_DEBUG(x3 @ 10,27,29); HARDCODED_WIN_PATH(x1 @ 6).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `run_recon.py`

### Q1. WHAT IS IT?

- Path: `run_recon.py:1-98` (verified length 98 lines, 3610 bytes).
- Module functions: `get_class_apis()` L25.
- Owned state: module-level definitions only (0 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `run_recon.py` x2 (e.g. `get_class_apis`).

Outgoing callees/channels: `CALL get_class_apis` x2.

Evidence lines: `run_recon.py:68 -> run_recon.py:get_class_apis`, `run_recon.py:81 -> run_recon.py:get_class_apis`.

```mermaid
flowchart LR
  nget_class_apis(["get_class_apis() L25"])
  n_module_ -.->|"get_class_apis"| t_nget_class_apisget_class_apis["get_class_apis @run_recon.py"]
  i_n_module_run_recon_py_68____run_recon_py_get_class_apis["<module>"] --> nrun_recon_py
  i_n_module_run_recon_py_81____run_recon_py_get_class_apis["<module>"] --> nrun_recon_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `<module>` L68 -> `get_class_apis` [CALL/CONDITIONAL]
1. `<module>` L81 -> `get_class_apis` [CALL/CONDITIONAL]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x1 @ 98).
- 2 conditional wire(s) fire only under feature/config guards: get_class_apis, get_class_apis.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `run_ultron.py`

### Q1. WHAT IS IT?

Module docstring: *==============================================================================  ULTRON — AUTHORITATIVE PRODUCTION RUNTIME LAUNCHER =====================================================================*

- Path: `run_ultron.py:1-708` (verified length 708 lines, 34218 bytes).
- Classes: `RuntimeStatus` L81-93 (bases: object, 1 methods); `RuntimeSessionManager` L100-227 (bases: object, 6 methods); `UltronRuntime` L234-652 (bases: object, 7 methods).
- Module functions: `main()` L659.
- Owned state: instance attributes `RuntimeSessionManager.session_id` L112, `RuntimeSessionManager.startup_time` L113, `RuntimeSessionManager.previous_session_id` L114, `RuntimeSessionManager.previous_heartbeat` L115, `RuntimeSessionManager.offline_interval` L116, `RuntimeSessionManager.previous_shutdown_state` L117, `RuntimeSessionManager._lock` L118, `UltronRuntime.session_mgr` L242, `UltronRuntime.brain` L243, `UltronRuntime.organs` L244, `UltronRuntime.supervisor` L245, `UltronRuntime.connector_bridge` L246 (+7 more); SQLite handles ['ltm_db_path = os.path.join(PROJECT_ROOT, "data", "ltm_memory.db")', 'ltm_db_path = os.path.join(PROJECT_ROOT, "systems", "long_term_memory", "data", "ltm_memory.db")']
- Concurrency evidence: SLEEP
- In-edges: 13, out-edges: 34.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `run_ultron.py` x13 (e.g. `RuntimeSessionManager._load_previous_session`).

Outgoing callees/channels: `CALL RuntimeSessionManager._write_session` x3; `THREAD_START Thread.start` x2; `CALL UltronRuntime.get_status` x2; `CALL RuntimeSessionManager._load_previous_session` x1; `CALL RuntimeSessionManager.__init__` x1; `CALL RuntimeSessionManager.record_start` x1; `CALL UltronRuntime._print_header` x1; `CALL boot` x1; `CALL mount_organs` x1; `CALL BrainBuilder.build_brain` x1; `CALL run_bootstrap` x1; `CALL verify_bootstrap_integrity` x1.

Evidence lines: `run_ultron.py:119 -> run_ultron.py:RuntimeSessionManager._load_previous_session`, `run_ultron.py:192 -> run_ultron.py:RuntimeSessionManager._write_session`, `run_ultron.py:202 -> run_ultron.py:RuntimeSessionManager._write_session`, `run_ultron.py:206 -> run_ultron.py:RuntimeSessionManager._write_session`, `run_ultron.py:242 -> run_ultron.py:RuntimeSessionManager.__init__`, `run_ultron.py:271 -> run_ultron.py:RuntimeSessionManager.record_start`, `run_ultron.py:273 -> run_ultron.py:UltronRuntime._print_header`, `run_ultron.py:279 -> Runtime/api.py:boot`.

```mermaid
flowchart LR
  nRuntimeStatus["RuntimeStatus (L81-93)"]
  nRuntimeSessionManager["RuntimeSessionManager (L100-227)"]
  nUltronRuntime["UltronRuntime (L234-652)"]
  nmain(["main() L659"])
  nRuntimeSessionManager___init__ -->|"_load_previous_session"| t_nRuntimeSessionManagerRuntimeSessionManager__load_previous_se["RuntimeSessionManager._load_previous_session @run_ultron.py"]
  nRuntimeSessionManager_record_start -->|"_write_session"| t_nRuntimeSessionManagerRuntimeSessionManager__write_session["RuntimeSessionManager._write_session @run_ultron.py"]
  nRuntimeSessionManager_update_heartbeat -->|"_write_session"| t_nRuntimeSessionManagerRuntimeSessionManager__write_session["RuntimeSessionManager._write_session @run_ultron.py"]
  nRuntimeSessionManager_record_shutdown -->|"_write_session"| t_nRuntimeSessionManagerRuntimeSessionManager__write_session["RuntimeSessionManager._write_session @run_ultron.py"]
  nUltronRuntime___init__ -->|"__init__"| t_nRuntimeSessionManagerRuntimeSessionManager___init__["RuntimeSessionManager.__init__ @run_ultron.py"]
  nUltronRuntime_boot -->|"record_start"| t_nRuntimeSessionManagerRuntimeSessionManager_record_start["RuntimeSessionManager.record_start @run_ultron.py"]
  nUltronRuntime_boot -->|"_print_header"| t_nUltronRuntimeUltronRuntime__print_header["UltronRuntime._print_header @run_ultron.py"]
  nUltronRuntime_boot -.->|"boot"| t_nbootboot["boot @Runtime/api.py"]
  nUltronRuntime_boot -.->|"mount_organs"| t_nmount_organsmount_organs["mount_organs @Runtime/api.py"]
  nUltronRuntime_boot -.->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  nUltronRuntime_boot -.->|"run_bootstrap"| t_nrun_bootstraprun_bootstrap["run_bootstrap @systems/long_term_memory/bootstrap.py"]
  nUltronRuntime_boot -.->|"verify_bootstrap_integrity"| t_nverify_bootstrap_integrityverify_bootstrap_integrity["verify_bootstrap_integrity @systems/long_term_memory/bootstrap.py"]
  nUltronRuntime_boot -.->|"verify_epistemic_invariants"| t_nverify_epistemic_invariantsverify_epistemic_invariants["verify_epistemic_invariants @systems/long_term_memory/bootstrap.py"]
  nUltronRuntime_boot -.->|"get_instance"| t_nConnectorEventBusConnectorEventBus_get_instance["ConnectorEventBus.get_instance @Connector/connector_event_bus.py"]
  nUltronRuntime_boot -.->|"__init__"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge___init__["RuntimeConnectorBridge.__init__ @Runtime/connector/runtime_connector_bridge.py"]
  nUltronRuntime_boot -.->|"RuntimeConnectorBridge"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge["RuntimeConnectorBridge @Runtime/connector/runtime_connector_bridge.py"]
  nUltronRuntime_boot -.->|"attach_trigger_bus"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge_attach_trigger_["RuntimeConnectorBridge.attach_trigger_bus @Runtime/connector/runtime_connector_bridge.py"]
  nUltronRuntime_boot -.->|"start"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge_start["RuntimeConnectorBridge.start @Runtime/connector/runtime_connector_bridge.py"]
  nUltronRuntime_boot -.->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nUltronRuntime_boot -.->|"__init__"| t_nLifecycleSupervisorLifecycleSupervisor___init__["LifecycleSupervisor.__init__ @systems/executive/supervisor.py"]
  nUltronRuntime_boot -.->|"LifecycleSupervisor"| t_nLifecycleSupervisorLifecycleSupervisor["LifecycleSupervisor @systems/executive/supervisor.py"]
  nUltronRuntime_boot -.->|"start_monitoring"| t_nLifecycleSupervisorLifecycleSupervisor_start_monitoring["LifecycleSupervisor.start_monitoring @systems/executive/supervisor.py"]
  nUltronRuntime_boot -->|"_print_status_summary"| t_nUltronRuntimeUltronRuntime__print_status_summary["UltronRuntime._print_status_summary @run_ultron.py"]
  nUltronRuntime_run_forever -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nUltronRuntime_run_forever -.->|"update_heartbeat"| t_nRuntimeSessionManagerRuntimeSessionManager_update_heartbeat["RuntimeSessionManager.update_heartbeat @run_ultron.py"]
  nUltronRuntime_run_forever -.->|"get_status"| t_nUltronRuntimeUltronRuntime_get_status["UltronRuntime.get_status @run_ultron.py"]
  nUltronRuntime_shutdown -.->|"stop"| t_nRuntimeConnectorBridgeRuntimeConnectorBridge_stop["RuntimeConnectorBridge.stop @Runtime/connector/runtime_connector_bridge.py"]
  nUltronRuntime_shutdown -.->|"stop_websocket_server"| t_nstop_websocket_serverstop_websocket_server["stop_websocket_server @Runtime/network/ws_server.py"]
  nUltronRuntime_shutdown -.->|"stop_monitoring"| t_nLifecycleSupervisorLifecycleSupervisor_stop_monitoring["LifecycleSupervisor.stop_monitoring @systems/executive/supervisor.py"]
  nUltronRuntime_shutdown -.->|"unmount_organs"| t_nunmount_organsunmount_organs["unmount_organs @Runtime/api.py"]
  nUltronRuntime_shutdown -.->|"execute_shutdown"| t_nShutdownSequenceShutdownSequence_execute_shutdown["ShutdownSequence.execute_shutdown @Runtime/lifecycle/shutdown_sequence.py"]
  nUltronRuntime_shutdown -->|"record_shutdown"| t_nRuntimeSessionManagerRuntimeSessionManager_record_shutdown["RuntimeSessionManager.record_shutdown @run_ultron.py"]
  nUltronRuntime__print_status_summary -->|"get_status"| t_nUltronRuntimeUltronRuntime_get_status["UltronRuntime.get_status @run_ultron.py"]
  nmain -->|"__init__"| t_nUltronRuntimeUltronRuntime___init__["UltronRuntime.__init__ @run_ultron.py"]
  i_nRuntimeSessionManager___init__run_ultron_py_119____run_ultro["RuntimeSessionManager.__init__"] --> nrun_ultron_py
  i_nRuntimeSessionManager_record_startrun_ultron_py_192____run_u["RuntimeSessionManager.record_start"] --> nrun_ultron_py
  i_nRuntimeSessionManager_update_heartbeatrun_ultron_py_202____r["RuntimeSessionManager.update_heartbeat"] --> nrun_ultron_py
  i_nRuntimeSessionManager_record_shutdownrun_ultron_py_206____ru["RuntimeSessionManager.record_shutdown"] --> nrun_ultron_py
  i_nUltronRuntime___init__run_ultron_py_242____run_ultron_py_Run["UltronRuntime.__init__"] --> nrun_ultron_py
  i_nUltronRuntime_bootrun_ultron_py_271____run_ultron_py_Runtime["UltronRuntime.boot"] --> nrun_ultron_py
  i_nUltronRuntime_bootrun_ultron_py_273____run_ultron_py_UltronR["UltronRuntime.boot"] --> nrun_ultron_py
  i_nUltronRuntime_bootrun_ultron_py_446____run_ultron_py_UltronR["UltronRuntime.boot"] --> nrun_ultron_py
  i_nUltronRuntime_run_foreverrun_ultron_py_502____run_ultron_py_["UltronRuntime.run_forever"] --> nrun_ultron_py
  i_nUltronRuntime_run_foreverrun_ultron_py_508____run_ultron_py_["UltronRuntime.run_forever"] --> nrun_ultron_py
  i_nUltronRuntime_shutdownrun_ultron_py_613____run_ultron_py_Run["UltronRuntime.shutdown"] --> nrun_ultron_py
  i_nUltronRuntime__print_status_summaryrun_ultron_py_632____run_["UltronRuntime._print_status_summary"] --> nrun_ultron_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RuntimeSessionManager.__init__` L119 -> `RuntimeSessionManager._load_previous_session` [CALL/LIVE_WIRED]
1. `RuntimeSessionManager.record_start` L192 -> `RuntimeSessionManager._write_session` [CALL/LIVE_WIRED]
1. `RuntimeSessionManager.update_heartbeat` L202 -> `RuntimeSessionManager._write_session` [CALL/LIVE_WIRED]
1. `RuntimeSessionManager.record_shutdown` L206 -> `RuntimeSessionManager._write_session` [CALL/LIVE_WIRED]
1. `UltronRuntime.__init__` L242 -> `RuntimeSessionManager.__init__` [CALL/LIVE_WIRED]
1. `UltronRuntime.boot` L271 -> `RuntimeSessionManager.record_start` [CALL/LIVE_WIRED]
1. `UltronRuntime.boot` L273 -> `UltronRuntime._print_header` [CALL/LIVE_WIRED]
1. `UltronRuntime.boot` L279 -> `boot` [CALL/CONDITIONAL]
1. `UltronRuntime.boot` L284 -> `mount_organs` [CALL/CONDITIONAL]
1. `UltronRuntime.boot` L301 -> `BrainBuilder.build_brain` [CALL/CONDITIONAL]
1. `UltronRuntime.boot` L322 -> `run_bootstrap` [CALL/CONDITIONAL]
1. `UltronRuntime.boot` L323 -> `verify_bootstrap_integrity` [CALL/CONDITIONAL]
1. `UltronRuntime.boot` L326 -> `verify_epistemic_invariants` [CALL/CONDITIONAL]
1. `UltronRuntime.boot` L366 -> `ConnectorEventBus.get_instance` [CALL/CONDITIONAL]

Error path: 35 handler(s) degrade silently (lines 131, 139, 147, 153, 197, 226, 286, 306, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *==============================================================================  ULTRON — AUTHORITATIVE PRODUCTION RUNTIME LAUNCHER =====================================================================*.
- [INFERRED] Class-level contract: *Manages persistent session lifecycle across boots. Restores previous session metadata, calculates offline intervals, records periodic heartbeats, and persists clean shutdown markers.*.
- [INFERRED] The file is a run_ultron.py module wired through 14 in-scope import(s).
- [INFERRED] Its 35 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 34 verified out-edge(s) and 13 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- Violations found in this file:
- **BROAD_EXCEPT x26** at run_ultron.py:131, 139, 147, 153, 197, 226 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x6** at run_ultron.py:286, 306, 330, 355, 697, 701 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **SILENT_EXCEPT_PASS x3** at run_ultron.py:147, 153, 541 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SLEEP x2** at run_ultron.py:464, 477 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x55 @ 276,282,285,292,305,312,315,329,336,352,353,354,361,374,387,392,402,404,409,420,); BROAD_EXCEPT(x26 @ 131,139,147,153,197,226,286,306,330,355,375,421,431,405,476,476,569,609,553,561,); SWALLOWED_RETURN_DEFAULT(x6 @ 286,306,330,355,697,701); SILENT_EXCEPT_PASS(x3 @ 147,153,541); SQLITE_HANDLE(x2 @ 296,298); SLEEP(x2 @ 464,477).
- 22 conditional wire(s) fire only under feature/config guards: boot, mount_organs, BrainBuilder.build_brain, run_bootstrap, verify_bootstrap_integrity.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `self.py`

### Q1. WHAT IS IT?

- Path: `self.py:1-224` (verified length 224 lines, 10252 bytes).
- Classes: `Self` L16-223 (bases: object, 10 methods).
- Owned state: instance attributes `Self._config` L25, `Self._list_lock` L27, `Self._disk_lock` L29, `Self._store` L33, `Self.self_id` L44, `Self.name` L45, `Self.identity_signature` L46, `Self.experiences` L64, `Self.long_term_goals` L65, `Self.is_consistent` L66; SQLite handles ['_DB_STORE_PATH: pathlib.Path = _PROJECT_ROOT / "Runtime" / "core" / "self_identity.db"', 'db_file = _DB_STORE_PATH if _IDENTITY_STORE_PATH == (_PROJECT_ROOT / "Runtime" / "core" / "identity_store.json") else _IDENTITY_STORE_PATH.with_suffix(".db")']
- Concurrency evidence: none detected
- In-edges: 17, out-edges: 20.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `self.py` x7 (e.g. `Self._load_identity_from_disk`); `brain.py` x6 (e.g. `Self.__init__`); `systems/language/registry.py` x4 (e.g. `Self.__init__`).

Outgoing callees/channels: `CALL Self._load_identity_from_disk` x2; `CALL Self.get_state` x2; `CALL SelfConfig` x1; `CALL SelfStore.__init__` x1; `CALL SelfStore` x1; `CALL SelfStore.load_primary_identity` x1; `CALL SelfStore.load_experiences` x1; `CALL SelfStore.load_goals` x1; `CALL Self._save_to_disk` x1; `CALL SelfStore.record_boot` x1; `CALL Self.restore_consistency` x1; `CALL SelfStore.append_experiences` x1.

Evidence lines: `self.py:25 -> models/cycle_models.py:SelfConfig`, `self.py:33 -> systems/identity/self_store.py:SelfStore.__init__`, `self.py:33 -> systems/identity/self_store.py:SelfStore`, `self.py:37 -> systems/identity/self_store.py:SelfStore.load_primary_identity`, `self.py:41 -> self.py:Self._load_identity_from_disk`, `self.py:64 -> systems/identity/self_store.py:SelfStore.load_experiences`, `self.py:65 -> systems/identity/self_store.py:SelfStore.load_goals`, `self.py:69 -> self.py:Self._save_to_disk`.

```mermaid
flowchart LR
  nSelf["Self (L16-223)"]
  nSelf___init__ -->|"SelfConfig"| t_nSelfConfigSelfConfig["SelfConfig @models/cycle_models.py"]
  nSelf___init__ -->|"__init__"| t_nSelfStoreSelfStore___init__["SelfStore.__init__ @systems/identity/self_store.py"]
  nSelf___init__ -->|"SelfStore"| t_nSelfStoreSelfStore["SelfStore @systems/identity/self_store.py"]
  nSelf___init__ -->|"load_primary_identity"| t_nSelfStoreSelfStore_load_primary_identity["SelfStore.load_primary_identity @systems/identity/self_store.py"]
  nSelf___init__ -->|"_load_identity_from_disk"| t_nSelfSelf__load_identity_from_disk["Self._load_identity_from_disk @self.py"]
  nSelf___init__ -->|"load_experiences"| t_nSelfStoreSelfStore_load_experiences["SelfStore.load_experiences @systems/identity/self_store.py"]
  nSelf___init__ -->|"load_goals"| t_nSelfStoreSelfStore_load_goals["SelfStore.load_goals @systems/identity/self_store.py"]
  nSelf___init__ -->|"_save_to_disk"| t_nSelfSelf__save_to_disk["Self._save_to_disk @self.py"]
  nSelf___init__ -->|"record_boot"| t_nSelfStoreSelfStore_record_boot["SelfStore.record_boot @systems/identity/self_store.py"]
  nSelf_update_identity -->|"restore_consistency"| t_nSelfSelf_restore_consistency["Self.restore_consistency @self.py"]
  nSelf_update_identity -->|"append_experiences"| t_nSelfStoreSelfStore_append_experiences["SelfStore.append_experiences @systems/identity/self_store.py"]
  nSelf_update_identity -->|"_save_to_disk_async"| t_nSelfSelf__save_to_disk_async["Self._save_to_disk_async @self.py"]
  nSelf_update_identity -->|"get_state"| t_nSelfSelf_get_state["Self.get_state @self.py"]
  nSelf_restore_consistency -->|"get_state"| t_nSelfSelf_get_state["Self.get_state @self.py"]
  nSelf_sync_goals -->|"sync_goals"| t_nSelfStoreSelfStore_sync_goals["SelfStore.sync_goals @systems/identity/self_store.py"]
  nSelf_clear_goals -->|"clear_goals"| t_nSelfStoreSelfStore_clear_goals["SelfStore.clear_goals @systems/identity/self_store.py"]
  nSelf_get_state -->|"SelfState"| t_nSelfStateSelfState["SelfState @models/cycle_models.py"]
  nSelf__load_identity_from_disk -->|"load_identity"| t_nSelfStoreSelfStore_load_identity["SelfStore.load_identity @systems/identity/self_store.py"]
  nSelf__save_to_disk -.->|"save_identity"| t_nSelfStoreSelfStore_save_identity["SelfStore.save_identity @systems/identity/self_store.py"]
  nSelf__save_to_disk_async -->|"_load_identity_from_disk"| t_nSelfSelf__load_identity_from_disk["Self._load_identity_from_disk @self.py"]
  i_nBrain___init__brain_py_30____self_py_Self___init__["Brain.__init__"] --> nself_py
  i_nBrain___init__brain_py_30____self_py_Self["Brain.__init__"] --> nself_py
  i_nBrain_thinkbrain_py_243____self_py_Self_validate_continuity["Brain.think"] --> nself_py
  i_nBrain_thinkbrain_py_244____self_py_Self_restore_consistency["Brain.think"] --> nself_py
  i_nBrain_thinkbrain_py_250____self_py_Self_get_state["Brain.think"] --> nself_py
  i_nBrain_get_health_statusbrain_py_418____self_py_Self_get_stat["Brain.get_health_status"] --> nself_py
  i_nSelf___init__self_py_41____self_py_Self__load_identity_from_["Self.__init__"] --> nself_py
  i_nSelf___init__self_py_69____self_py_Self__save_to_disk["Self.__init__"] --> nself_py
  i_nSelf_update_identityself_py_90____self_py_Self_restore_consi["Self.update_identity"] --> nself_py
  i_nSelf_update_identityself_py_107____self_py_Self__save_to_dis["Self.update_identity"] --> nself_py
  i_nSelf_update_identityself_py_109____self_py_Self_get_state["Self.update_identity"] --> nself_py
  i_nSelf_restore_consistencyself_py_116____self_py_Self_get_stat["Self.restore_consistency"] --> nself_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `Self.__init__` L25 -> `SelfConfig` [CALL/LIVE_WIRED]
1. `Self.__init__` L33 -> `SelfStore.__init__` [CALL/LIVE_WIRED]
1. `Self.__init__` L33 -> `SelfStore` [CALL/LIVE_WIRED]
1. `Self.__init__` L37 -> `SelfStore.load_primary_identity` [CALL/LIVE_WIRED]
1. `Self.__init__` L41 -> `Self._load_identity_from_disk` [CALL/LIVE_WIRED]
1. `Self.__init__` L64 -> `SelfStore.load_experiences` [CALL/LIVE_WIRED]
1. `Self.__init__` L65 -> `SelfStore.load_goals` [CALL/LIVE_WIRED]
1. `Self.__init__` L69 -> `Self._save_to_disk` [CALL/LIVE_WIRED]
1. `Self.__init__` L70 -> `SelfStore.record_boot` [CALL/LIVE_WIRED]
1. `Self.update_identity` L90 -> `Self.restore_consistency` [CALL/LIVE_WIRED]
1. `Self.update_identity` L104 -> `SelfStore.append_experiences` [CALL/LIVE_WIRED]
1. `Self.update_identity` L107 -> `Self._save_to_disk_async` [CALL/LIVE_WIRED]
1. `Self.update_identity` L109 -> `Self.get_state` [CALL/LIVE_WIRED]
1. `Self.restore_consistency` L116 -> `Self.get_state` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 173, 176)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Self represents the permanent identity of the Brain. It preserves continuity across experiences, decisions, and learning cycles. Identity and full self state (experiences, goals, boot history) are per*.
- [INFERRED] The file is a self.py module wired through 4 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 20 verified out-edge(s) and 17 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- Violations found in this file:
- **SWALLOWED_RETURN_DEFAULT x2** at self.py:173, 176 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SQLITE_HANDLE(x2 @ 13,32); SWALLOWED_RETURN_DEFAULT(x2 @ 173,176).
- Dead callables in this file: `Self.update_identity` L78, `Self.sync_goals` L118, `Self.clear_goals` L135.
- 1 conditional wire(s) fire only under feature/config guards: SelfStore.save_identity.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `ultron_cli.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================  ULTRON COGNITIVE OPERATING SYSTEM -- SOVEREIGN AGI TERMINAL CONSOLE (CLI) ============================================*

- Path: `ultron_cli.py:1-646` (verified length 646 lines, 29312 bytes).
- Classes: `UltronConsole` L63-637 (bases: object, 16 methods).
- Module functions: `main()` L640.
- Owned state: instance attributes `UltronConsole.brain` L72, `UltronConsole.init_time` L77, `UltronConsole.actuator_mgr` L80, `UltronConsole.mouse` L81, `UltronConsole.keyboard` L82, `UltronConsole.session_id` L91, `UltronConsole.cycle_counter` L92
- Concurrency evidence: SLEEP, WHILE_TRUE, WHILE_TRUE_LOOP
- In-edges: 34, out-edges: 80.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `ultron_cli.py` x34 (e.g. `UltronConsole.execute_mouse_double_click`).

Outgoing callees/channels: `CALL MovementPrimitive` x8; `CALL ManipulatorCommand` x8; `CALL MotorActionToken` x8; `CALL ActuatorManager.dispatch_command` x8; `CALL UltronConsole.get_mouse_position` x8; `CALL UltronConsole.execute_mouse_click` x5; `CALL UltronConsole.execute_keyboard_key` x4; `CALL UltronConsole.execute_mouse_move` x3; `CALL UltronConsole.get_vitals_summary` x3; `CALL ActuatorManager.register_actuator` x2; `CALL _resolve_key` x2; `CALL UltronConsole.execute_mouse_double_click` x2.

Evidence lines: `ultron_cli.py:72 -> systems/language/backup/brain_builder_pre_root_cause_fix.py:BrainBuilder.build_brain`, `ultron_cli.py:80 -> Runtime/organs/manipulator/actuators/actuator_manager.py:ActuatorManager.__init__`, `ultron_cli.py:80 -> Connector/actuators/actuator_manager.py:ActuatorManager`, `ultron_cli.py:81 -> Runtime/organs/manipulator/actuators/mouse.py:MouseActuator.__init__`, `ultron_cli.py:81 -> Runtime/organs/manipulator/actuators/mouse.py:MouseActuator`, `ultron_cli.py:82 -> Runtime/organs/manipulator/actuators/keyboard.py:KeyboardActuator.__init__`, `ultron_cli.py:82 -> Runtime/organs/manipulator/actuators/keyboard.py:KeyboardActuator`, `ultron_cli.py:83 -> Runtime/organs/manipulator/actuators/actuator_manager.py:ActuatorManager.register_actuator`.

```mermaid
flowchart LR
  nUltronConsole["UltronConsole (L63-637)"]
  nmain(["main() L640"])
  nUltronConsole___init__ -->|"build_brain"| t_nBrainBuilderBrainBuilder_build_brain["BrainBuilder.build_brain @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  nUltronConsole___init__ -->|"__init__"| t_nActuatorManagerActuatorManager___init__["ActuatorManager.__init__ @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole___init__ -->|"ActuatorManager"| t_nActuatorManagerActuatorManager["ActuatorManager @Connector/actuators/actuator_manager.py"]
  nUltronConsole___init__ -->|"__init__"| t_nMouseActuatorMouseActuator___init__["MouseActuator.__init__ @Runtime/organs/manipulator/actuators/mouse.py"]
  nUltronConsole___init__ -->|"MouseActuator"| t_nMouseActuatorMouseActuator["MouseActuator @Runtime/organs/manipulator/actuators/mouse.py"]
  nUltronConsole___init__ -->|"__init__"| t_nKeyboardActuatorKeyboardActuator___init__["KeyboardActuator.__init__ @Runtime/organs/manipulator/actuators/keyboard.py"]
  nUltronConsole___init__ -->|"KeyboardActuator"| t_nKeyboardActuatorKeyboardActuator["KeyboardActuator @Runtime/organs/manipulator/actuators/keyboard.py"]
  nUltronConsole___init__ -->|"register_actuator"| t_nActuatorManagerActuatorManager_register_actuator["ActuatorManager.register_actuator @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole_execute_mouse_move -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_move -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_move -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_move -->|"dispatch_command"| t_nActuatorManagerActuatorManager_dispatch_command["ActuatorManager.dispatch_command @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole_execute_mouse_click -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_click -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_click -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_click -->|"dispatch_command"| t_nActuatorManagerActuatorManager_dispatch_command["ActuatorManager.dispatch_command @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole_execute_keyboard_key -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @models/manipulator_models.py"]
  nUltronConsole_execute_keyboard_key -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @models/manipulator_models.py"]
  nUltronConsole_execute_keyboard_key -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @models/manipulator_models.py"]
  nUltronConsole_execute_keyboard_key -->|"dispatch_command"| t_nActuatorManagerActuatorManager_dispatch_command["ActuatorManager.dispatch_command @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole_execute_keyboard_type -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @models/manipulator_models.py"]
  nUltronConsole_execute_keyboard_type -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @models/manipulator_models.py"]
  nUltronConsole_execute_keyboard_type -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @models/manipulator_models.py"]
  nUltronConsole_execute_keyboard_type -->|"dispatch_command"| t_nActuatorManagerActuatorManager_dispatch_command["ActuatorManager.dispatch_command @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole_execute_mouse_double_click -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_double_click -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_double_click -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_double_click -->|"dispatch_command"| t_nActuatorManagerActuatorManager_dispatch_command["ActuatorManager.dispatch_command @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole_execute_mouse_scroll -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_scroll -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_scroll -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_scroll -->|"dispatch_command"| t_nActuatorManagerActuatorManager_dispatch_command["ActuatorManager.dispatch_command @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole_execute_mouse_drag -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_drag -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_drag -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @models/manipulator_models.py"]
  nUltronConsole_execute_mouse_drag -->|"dispatch_command"| t_nActuatorManagerActuatorManager_dispatch_command["ActuatorManager.dispatch_command @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole_execute_keyboard_hold -->|"MovementPrimitive"| t_nMovementPrimitiveMovementPrimitive["MovementPrimitive @models/manipulator_models.py"]
  nUltronConsole_execute_keyboard_hold -->|"ManipulatorCommand"| t_nManipulatorCommandManipulatorCommand["ManipulatorCommand @models/manipulator_models.py"]
  nUltronConsole_execute_keyboard_hold -->|"MotorActionToken"| t_nMotorActionTokenMotorActionToken["MotorActionToken @models/manipulator_models.py"]
  nUltronConsole_execute_keyboard_hold -->|"dispatch_command"| t_nActuatorManagerActuatorManager_dispatch_command["ActuatorManager.dispatch_command @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nUltronConsole_execute_key_combo -.->|"_resolve_key"| t_n_resolve_key_resolve_key["_resolve_key @Runtime/organs/manipulator/actuators/keyboard.py"]
  nUltronConsole_try_parse_direct_actuation -->|"execute_mouse_double_click"| t_nUltronConsoleUltronConsole_execute_mouse_double_click["UltronConsole.execute_mouse_double_click @ultron_cli.py"]
  nUltronConsole_try_parse_direct_actuation -->|"get_mouse_position"| t_nUltronConsoleUltronConsole_get_mouse_position["UltronConsole.get_mouse_position @ultron_cli.py"]
  nUltronConsole_try_parse_direct_actuation -->|"execute_mouse_click"| t_nUltronConsoleUltronConsole_execute_mouse_click["UltronConsole.execute_mouse_click @ultron_cli.py"]
  nUltronConsole_try_parse_direct_actuation -->|"execute_mouse_move"| t_nUltronConsoleUltronConsole_execute_mouse_move["UltronConsole.execute_mouse_move @ultron_cli.py"]
  nUltronConsole_try_parse_direct_actuation -->|"execute_mouse_drag"| t_nUltronConsoleUltronConsole_execute_mouse_drag["UltronConsole.execute_mouse_drag @ultron_cli.py"]
  nUltronConsole_try_parse_direct_actuation -->|"execute_mouse_scroll"| t_nUltronConsoleUltronConsole_execute_mouse_scroll["UltronConsole.execute_mouse_scroll @ultron_cli.py"]
  nUltronConsole_try_parse_direct_actuation -->|"execute_key_combo"| t_nUltronConsoleUltronConsole_execute_key_combo["UltronConsole.execute_key_combo @ultron_cli.py"]
  nUltronConsole_try_parse_direct_actuation -->|"execute_keyboard_key"| t_nUltronConsoleUltronConsole_execute_keyboard_key["UltronConsole.execute_keyboard_key @ultron_cli.py"]
  nUltronConsole_try_parse_direct_actuation -->|"execute_keyboard_hold"| t_nUltronConsoleUltronConsole_execute_keyboard_hold["UltronConsole.execute_keyboard_hold @ultron_cli.py"]
  nUltronConsole_try_parse_direct_actuation -->|"execute_keyboard_type"| t_nUltronConsoleUltronConsole_execute_keyboard_type["UltronConsole.execute_keyboard_type @ultron_cli.py"]
  nUltronConsole_process_input -->|"try_parse_direct_actuation"| t_nUltronConsoleUltronConsole_try_parse_direct_actuation["UltronConsole.try_parse_direct_actuation @ultron_cli.py"]
  nUltronConsole_process_input -->|"get_vitals_summary"| t_nUltronConsoleUltronConsole_get_vitals_summary["UltronConsole.get_vitals_summary @ultron_cli.py"]
  nUltronConsole_process_input -->|"get_mouse_position"| t_nUltronConsoleUltronConsole_get_mouse_position["UltronConsole.get_mouse_position @ultron_cli.py"]
  nUltronConsole_process_input -->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
  nUltronConsole_process_input -.->|"LanguageInput"| t_nLanguageInputLanguageInput["LanguageInput @systems/language/models.py"]
  nUltronConsole_run_benchmark -->|"get_mouse_position"| t_nUltronConsoleUltronConsole_get_mouse_position["UltronConsole.get_mouse_position @ultron_cli.py"]
  nUltronConsole_run_benchmark -->|"execute_mouse_move"| t_nUltronConsoleUltronConsole_execute_mouse_move["UltronConsole.execute_mouse_move @ultron_cli.py"]
  nUltronConsole_run_benchmark -->|"execute_mouse_click"| t_nUltronConsoleUltronConsole_execute_mouse_click["UltronConsole.execute_mouse_click @ultron_cli.py"]
  nUltronConsole_run_benchmark -->|"execute_keyboard_key"| t_nUltronConsoleUltronConsole_execute_keyboard_key["UltronConsole.execute_keyboard_key @ultron_cli.py"]
  nUltronConsole_run_benchmark -->|"CognitiveInfo"| t_nCognitiveInfoCognitiveInfo["CognitiveInfo @models/cycle_models.py"]
  nUltronConsole_start_repl -.->|"get_vitals_summary"| t_nUltronConsoleUltronConsole_get_vitals_summary["UltronConsole.get_vitals_summary @ultron_cli.py"]
  nUltronConsole_start_repl -.->|"get_mouse_position"| t_nUltronConsoleUltronConsole_get_mouse_position["UltronConsole.get_mouse_position @ultron_cli.py"]
  nUltronConsole_start_repl -.->|"run_benchmark"| t_nUltronConsoleUltronConsole_run_benchmark["UltronConsole.run_benchmark @ultron_cli.py"]
  nUltronConsole_start_repl -.->|"process_input"| t_nUltronConsoleUltronConsole_process_input["UltronConsole.process_input @ultron_cli.py"]
  nmain -->|"__init__"| t_nUltronConsoleUltronConsole___init__["UltronConsole.__init__ @ultron_cli.py"]
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_315___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_318___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_319___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_328___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_331___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_332___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_340___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_348___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_365___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_373___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_379___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
  i_nUltronConsole_try_parse_direct_actuationultron_cli_py_388___["UltronConsole.try_parse_direct_actuation"] --> nultron_cli_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `UltronConsole.__init__` L72 -> `BrainBuilder.build_brain` [CALL/LIVE_WIRED]
1. `UltronConsole.__init__` L80 -> `ActuatorManager.__init__` [CALL/LIVE_WIRED]
1. `UltronConsole.__init__` L80 -> `ActuatorManager` [CALL/LIVE_WIRED]
1. `UltronConsole.__init__` L81 -> `MouseActuator.__init__` [CALL/LIVE_WIRED]
1. `UltronConsole.__init__` L81 -> `MouseActuator` [CALL/LIVE_WIRED]
1. `UltronConsole.__init__` L82 -> `KeyboardActuator.__init__` [CALL/LIVE_WIRED]
1. `UltronConsole.__init__` L82 -> `KeyboardActuator` [CALL/LIVE_WIRED]
1. `UltronConsole.__init__` L83 -> `ActuatorManager.register_actuator` [CALL/LIVE_WIRED]
1. `UltronConsole.__init__` L84 -> `ActuatorManager.register_actuator` [CALL/LIVE_WIRED]
1. `UltronConsole.execute_mouse_move` L126 -> `MovementPrimitive` [CALL/LIVE_WIRED]
1. `UltronConsole.execute_mouse_move` L133 -> `ManipulatorCommand` [CALL/LIVE_WIRED]
1. `UltronConsole.execute_mouse_move` L134 -> `MotorActionToken` [CALL/LIVE_WIRED]
1. `UltronConsole.execute_mouse_move` L139 -> `ActuatorManager.dispatch_command` [CALL/LIVE_WIRED]
1. `UltronConsole.execute_mouse_click` L146 -> `MovementPrimitive` [CALL/LIVE_WIRED]

Error path: 11 handler(s) degrade silently (lines 106, 117, 290, 363, 433, 462, 636)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================  ULTRON COGNITIVE OPERATING SYSTEM -- SOVEREIGN AGI TERMINAL CONSOLE (CLI) ============================================*.
- [INFERRED] The file is a ultron_cli.py module wired through 17 in-scope import(s).
- [INFERRED] Its 11 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 80 verified out-edge(s) and 34 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at ultron_cli.py:106, 117, 290, 462, 433, 636 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x5** at ultron_cli.py:106, 117, 363, 462, 433 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SLEEP x4** at ultron_cli.py:76, 286, 511, 556 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **WHILE_TRUE x1** at ultron_cli.py:583 — unbounded loop (Law 4 / 05 §3.4)
- **WHILE_TRUE_LOOP x1** at ultron_cli.py:583 — unbounded loop inside a function (canon)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x42 @ 65,66,67,68,69,94,95,96,97,419,420,485,486,493,494,495,502,522,523,524,529,543,5); BROAD_EXCEPT(x6 @ 106,117,290,462,433,636); SILENT_EXCEPT_PASS(x5 @ 106,117,363,462,433); SLEEP(x4 @ 76,286,511,556); WHILE_TRUE(x1 @ 583); WHILE_TRUE_LOOP(x1 @ 583).
- Dead callables in this file: `UltronConsole.start_repl` L581.
- 8 conditional wire(s) fire only under feature/config guards: _resolve_key, _resolve_key, LanguageInput, UltronConsole.get_vitals_summary, UltronConsole.get_mouse_position.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `wake_brain_v3.py`

### Q1. WHAT IS IT?

Module docstring: *╔══════════════════════════════════════════════════════════════════════════════╗ ║           ULTRON — UNIVERSE #1 BRAIN WAKE SCRIPT v4.0                       ║ ║           Real Living AGI Organism — *

- Path: `wake_brain_v3.py:1-336` (verified length 336 lines, 18927 bytes).
- Module functions: `_banner()` L61, `_homeostasis_bar()` L79, `_show_vitals()` L86, `_phase_a_full_boot()` L106, `_run_console()` L141, `_graceful_shutdown()` L262, `main()` L304.
- Owned state: module-level definitions only (0 classes, 7 functions)
- Concurrency evidence: SLEEP
- In-edges: 12, out-edges: 20.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `wake_brain_v3.py` x12 (e.g. `_homeostasis_bar`).

Outgoing callees/channels: `CALL _homeostasis_bar` x6; `THREAD_START Thread.start` x2; `CALL _show_vitals` x2; `CALL BootManager.__init__` x1; `CALL BootManager` x1; `CALL BootManager.run` x1; `CALL BootManager.get_brain` x1; `CALL BootManager.get_organs` x1; `CALL BootManager.get_connector_bridge` x1; `CALL _banner` x1; `CALL _phase_a_full_boot` x1; `CALL _run_console` x1.

Evidence lines: `wake_brain_v3.py:91 -> wake_brain_v3.py:_homeostasis_bar`, `wake_brain_v3.py:92 -> wake_brain_v3.py:_homeostasis_bar`, `wake_brain_v3.py:93 -> wake_brain_v3.py:_homeostasis_bar`, `wake_brain_v3.py:94 -> wake_brain_v3.py:_homeostasis_bar`, `wake_brain_v3.py:95 -> wake_brain_v3.py:_homeostasis_bar`, `wake_brain_v3.py:96 -> wake_brain_v3.py:_homeostasis_bar`, `wake_brain_v3.py:119 -> boot_manager.py:BootManager.__init__`, `wake_brain_v3.py:119 -> boot_manager.py:BootManager`.

```mermaid
flowchart LR
  n_banner(["_banner() L61"])
  n_homeostasis_bar(["_homeostasis_bar() L79"])
  n_show_vitals(["_show_vitals() L86"])
  n_phase_a_full_boot(["_phase_a_full_boot() L106"])
  n_run_console(["_run_console() L141"])
  n_graceful_shutdown(["_graceful_shutdown() L262"])
  nmain(["main() L304"])
  n_show_vitals -.->|"_homeostasis_bar"| t_n_homeostasis_bar_homeostasis_bar["_homeostasis_bar @wake_brain_v3.py"]
  n_phase_a_full_boot -->|"__init__"| t_nBootManagerBootManager___init__["BootManager.__init__ @boot_manager.py"]
  n_phase_a_full_boot -->|"BootManager"| t_nBootManagerBootManager["BootManager @boot_manager.py"]
  n_phase_a_full_boot -->|"run"| t_nBootManagerBootManager_run["BootManager.run @boot_manager.py"]
  n_phase_a_full_boot -->|"get_brain"| t_nBootManagerBootManager_get_brain["BootManager.get_brain @boot_manager.py"]
  n_phase_a_full_boot -->|"get_organs"| t_nBootManagerBootManager_get_organs["BootManager.get_organs @boot_manager.py"]
  n_phase_a_full_boot -->|"get_connector_bridge"| t_nBootManagerBootManager_get_connector_bridge["BootManager.get_connector_bridge @boot_manager.py"]
  n_run_console -.->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  n_async_stdin_worker -.->|"_show_vitals"| t_n_show_vitals_show_vitals["_show_vitals @wake_brain_v3.py"]
  nmain -->|"_banner"| t_n_banner_banner["_banner @wake_brain_v3.py"]
  nmain -.->|"_phase_a_full_boot"| t_n_phase_a_full_boot_phase_a_full_boot["_phase_a_full_boot @wake_brain_v3.py"]
  nmain -.->|"_show_vitals"| t_n_show_vitals_show_vitals["_show_vitals @wake_brain_v3.py"]
  nmain -.->|"_run_console"| t_n_run_console_run_console["_run_console @wake_brain_v3.py"]
  nmain -.->|"_graceful_shutdown"| t_n_graceful_shutdown_graceful_shutdown["_graceful_shutdown @wake_brain_v3.py"]
  i_n_show_vitalswake_brain_v3_py_91____wake_brain_v3_py__homeost["_show_vitals"] --> n_show_vitals
  i_n_show_vitalswake_brain_v3_py_92____wake_brain_v3_py__homeost["_show_vitals"] --> n_show_vitals
  i_n_show_vitalswake_brain_v3_py_93____wake_brain_v3_py__homeost["_show_vitals"] --> n_show_vitals
  i_n_show_vitalswake_brain_v3_py_94____wake_brain_v3_py__homeost["_show_vitals"] --> n_show_vitals
  i_n_show_vitalswake_brain_v3_py_95____wake_brain_v3_py__homeost["_show_vitals"] --> n_show_vitals
  i_n_show_vitalswake_brain_v3_py_96____wake_brain_v3_py__homeost["_show_vitals"] --> n_show_vitals
  i_n_async_stdin_workerwake_brain_v3_py_219____wake_brain_v3_py_["_async_stdin_worker"] --> nwake_brain_v3_py
  i_nmainwake_brain_v3_py_305____wake_brain_v3_py__banner["main"] --> nmain
  i_nmainwake_brain_v3_py_312____wake_brain_v3_py__phase_a_full_b["main"] --> nmain
  i_nmainwake_brain_v3_py_316____wake_brain_v3_py__show_vitals["main"] --> nmain
  i_nmainwake_brain_v3_py_319____wake_brain_v3_py__run_console["main"] --> nmain
  i_nmainwake_brain_v3_py_331____wake_brain_v3_py__graceful_shutd["main"] --> nmain
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `_show_vitals` L91 -> `_homeostasis_bar` [CALL/CONDITIONAL]
1. `_show_vitals` L92 -> `_homeostasis_bar` [CALL/CONDITIONAL]
1. `_show_vitals` L93 -> `_homeostasis_bar` [CALL/CONDITIONAL]
1. `_show_vitals` L94 -> `_homeostasis_bar` [CALL/CONDITIONAL]
1. `_show_vitals` L95 -> `_homeostasis_bar` [CALL/CONDITIONAL]
1. `_show_vitals` L96 -> `_homeostasis_bar` [CALL/CONDITIONAL]
1. `_phase_a_full_boot` L119 -> `BootManager.__init__` [CALL/LIVE_WIRED]
1. `_phase_a_full_boot` L119 -> `BootManager` [CALL/LIVE_WIRED]
1. `_phase_a_full_boot` L121 -> `BootManager.run` [CALL/LIVE_WIRED]
1. `_phase_a_full_boot` L125 -> `BootManager.get_brain` [CALL/LIVE_WIRED]
1. `_phase_a_full_boot` L126 -> `BootManager.get_organs` [CALL/LIVE_WIRED]
1. `_phase_a_full_boot` L127 -> `BootManager.get_connector_bridge` [CALL/LIVE_WIRED]
1. `_run_console` L176 -> `Thread.start` [THREAD_START/CONDITIONAL]
1. `_async_stdin_worker` L219 -> `_show_vitals` [CALL/CONDITIONAL]

Error path: 11 handler(s) degrade silently (lines 98, 158, 178, 242, 274, 283, 292, 323, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *╔══════════════════════════════════════════════════════════════════════════════╗ ║           ULTRON — UNIVERSE #1 BRAIN WAKE SCRIPT v4.0                       ║ ║           Real Living AGI Organism — *.
- [INFERRED] The file is a wake_brain_v3.py module wired through 2 in-scope import(s).
- [INFERRED] Its 11 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 20 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a supervised service mesh with one process per organ, versus the current single-process threading model.
- Canon anchor: Laws 4, 5, 9, 12, 17 (continuity, single self, decision inside World) (`01 §2 continuous operation; 05 §1 boundary asymmetry`).
- Violations found in this file:
- **BROAD_EXCEPT x9** at wake_brain_v3.py:98, 178, 158, 242, 242, 274 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x4** at wake_brain_v3.py:91, 93, 95, 96 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SLEEP x3** at wake_brain_v3.py:196, 244, 252 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))
- **SWALLOWED_RETURN_DEFAULT x2** at wake_brain_v3.py:323, 326 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: PRINT_DEBUG(x50 @ 62,90,91,92,93,94,95,96,97,120,165,167,181,182,183,184,185,186,187,188,189,204,2); BROAD_EXCEPT(x9 @ 98,178,158,242,242,274,283,292,326); DEFAULT_ZERO(x4 @ 91,93,95,96); SLEEP(x3 @ 196,244,252); SWALLOWED_RETURN_DEFAULT(x2 @ 323,326); HARDCODED_PORT(x1 @ 185).
- 12 conditional wire(s) fire only under feature/config guards: _homeostasis_bar, _homeostasis_bar, _homeostasis_bar, _homeostasis_bar, _homeostasis_bar.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.

