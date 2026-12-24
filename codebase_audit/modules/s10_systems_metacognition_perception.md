# Slice `s10_systems_metacognition_perception` — Metacognition + Perception

**Files in slice:** 15 | **Lines:** 3864 | **Verified edges:** 198 | **Dead callables:** 64

**Canon anchor:** Laws 1, 2, 15, 18 (perception as measurement, calibration) — `03 §5 metacognition; 05 §2.2`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/metacognition/__init__.py` | 29 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/metacognition/engine.py` | 704 | 3 | 0 | 74 | 22 | 10 | AST_FULL_SCAN |
| 3 | `systems/metacognition/knowledge_boundary.py` | 353 | 2 | 0 | 5 | 22 | 0 | AST_FULL_SCAN |
| 4 | `systems/metacognition/models.py` | 236 | 8 | 0 | 0 | 22 | 0 | AST_FULL_SCAN |
| 5 | `systems/metacognition/policy_adapter.py` | 195 | 2 | 0 | 1 | 6 | 7 | AST_FULL_SCAN |
| 6 | `systems/metacognition/uncertainty_tracker.py` | 281 | 1 | 0 | 12 | 23 | 0 | AST_FULL_SCAN |
| 7 | `systems/perception/__init__.py` | 25 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 8 | `systems/perception/exceptions.py` | 33 | 7 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 9 | `systems/perception/pipeline/__init__.py` | 14 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 10 | `systems/perception/pipeline/audio.py` | 99 | 1 | 0 | 3 | 6 | 0 | AST_FULL_SCAN |
| 11 | `systems/perception/pipeline/builder.py` | 416 | 2 | 1 | 24 | 6 | 7 | AST_FULL_SCAN |
| 12 | `systems/perception/pipeline/face_detector.py` | 86 | 1 | 0 | 3 | 5 | 5 | AST_FULL_SCAN |
| 13 | `systems/perception/pipeline/fusion.py` | 161 | 1 | 0 | 5 | 4 | 0 | AST_FULL_SCAN |
| 14 | `systems/perception/pipeline/vision.py` | 184 | 3 | 0 | 4 | 5 | 3 | AST_FULL_SCAN |
| 15 | `systems/perception/system.py` | 1048 | 7 | 0 | 67 | 45 | 23 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_COGNITION -.-> nSG_CONTRACTS
  nSG_COGNITION --> nSG_CONTRACTS
```


---

## `systems/metacognition/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Metacognition System — Package Init  Brain's self-awareness and self-model layer.*

- Path: `systems/metacognition/__init__.py:1-29` (verified length 29 lines, 883 bytes).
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

- [INFERRED] Stated intent: *Metacognition System — Package Init  Brain's self-awareness and self-model layer.*.
- [INFERRED] The file is a systems module wired through 12 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/metacognition/engine.py`

### Q1. WHAT IS IT?

Module docstring: *MetacognitionEngine — Brain's Self-Awareness and Self-Model.  Human Analogy: Experienced pilot ka Situational Awareness + Self-Assessment:   1. "Main kitna thaka hun?" (cognitive load)   2. "Mere gaug*

- Path: `systems/metacognition/engine.py:1-704` (verified length 704 lines, 31142 bytes).
- Classes: `SelfPerformanceMonitor` L52-156 (bases: object, 11 methods); `MetacognitionEngine` L159-690 (bases: ICognitiveSystem, 26 methods); `SelfIntrospectionEngine` L693-703 (bases: object, 2 methods).
- Owned state: instance attributes `SelfPerformanceMonitor._prediction_outcomes` L71, `SelfPerformanceMonitor._verified_per_session` L72, `SelfPerformanceMonitor._current_session_verified` L73, `SelfPerformanceMonitor._decision_quality_scores` L74, `SelfPerformanceMonitor._cycle_count` L75, `SelfPerformanceMonitor._lock` L76, `SelfPerformanceMonitor._session_start` L77, `MetacognitionEngine.uncertainty_tracker` L165, `MetacognitionEngine.knowledge_boundary` L166, `MetacognitionEngine.performance_monitor` L167, `MetacognitionEngine._initialized` L169, `MetacognitionEngine._lock` L170 (+4 more)
- Concurrency evidence: none detected
- In-edges: 22, out-edges: 74.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/metacognition/engine.py` x16 (e.g. `SelfPerformanceMonitor.__init__`); `systems/brain_builder.py` x2 (e.g. `MetacognitionEngine.__init__`); `systems/executive/executive.py` x2 (e.g. `MetacognitionEngine.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `MetacognitionEngine.__init__`).

Outgoing callees/channels: `CALL IntrospectionResponse` x10; `CALL UncertaintyTracker.get_domain_profile` x4; `CALL KnowledgeBoundaryModel.get_knowledge_gaps` x3; `CALL MetacognitionEngine.get_snapshot` x3; `CALL UncertaintySignal` x2; `CALL UncertaintyTracker.record_uncertainty` x2; `CALL KnowledgeBoundaryModel.register_unknown` x2; `CALL KnowledgeDomain` x2; `CALL KnowledgeBoundaryModel.is_within_knowledge_boundary` x2; `CALL KnowledgeBoundaryModel.check_confidence` x2; `CALL KnowledgeBoundaryModel.get_topic_familiarity` x2; `CALL UncertaintyTracker.get_weakest_domains` x2.

Evidence lines: `systems/metacognition/engine.py:165 -> systems/metacognition/uncertainty_tracker.py:UncertaintyTracker.__init__`, `systems/metacognition/engine.py:165 -> systems/metacognition/uncertainty_tracker.py:UncertaintyTracker`, `systems/metacognition/engine.py:166 -> systems/metacognition/knowledge_boundary.py:KnowledgeBoundaryModel.__init__`, `systems/metacognition/engine.py:166 -> systems/metacognition/knowledge_boundary.py:KnowledgeBoundaryModel`, `systems/metacognition/engine.py:167 -> systems/metacognition/engine.py:SelfPerformanceMonitor.__init__`, `systems/metacognition/engine.py:211 -> systems/metacognition/uncertainty_tracker.py:UncertaintyTracker.record_prediction`, `systems/metacognition/engine.py:217 -> systems/metacognition/knowledge_boundary.py:KnowledgeBoundaryModel.register_encounter`, `systems/metacognition/engine.py:218 -> systems/metacognition/engine.py:SelfPerformanceMonitor.record_prediction_result`.

```mermaid
flowchart LR
  nSelfPerformanceMonitor["SelfPerformanceMonitor (L52-156)"]
  nMetacognitionEngine["MetacognitionEngine (L159-690)"]
  nSelfIntrospectionEngine["SelfIntrospectionEngine (L693-703)"]
  nMetacognitionEngine___init__ -->|"__init__"| t_nUncertaintyTrackerUncertaintyTracker___init__["UncertaintyTracker.__init__ @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine___init__ -->|"UncertaintyTracker"| t_nUncertaintyTrackerUncertaintyTracker["UncertaintyTracker @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine___init__ -->|"__init__"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel___init__["KnowledgeBoundaryModel.__init__ @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine___init__ -->|"KnowledgeBoundaryModel"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel["KnowledgeBoundaryModel @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine___init__ -->|"__init__"| t_nSelfPerformanceMonitorSelfPerformanceMonitor___init__["SelfPerformanceMonitor.__init__ @systems/metacognition/engine.py"]
  nMetacognitionEngine_observe_prediction_outcome -->|"record_prediction"| t_nUncertaintyTrackerUncertaintyTracker_record_prediction["UncertaintyTracker.record_prediction @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine_observe_prediction_outcome -->|"register_encounter"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_register_encoun["KnowledgeBoundaryModel.register_encounter @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine_observe_prediction_outcome -->|"record_prediction_result"| t_nSelfPerformanceMonitorSelfPerformanceMonitor_record_predicti["SelfPerformanceMonitor.record_prediction_result @systems/metacognition/engine.py"]
  nMetacognitionEngine_observe_learning_event -->|"UncertaintySignal"| t_nUncertaintySignalUncertaintySignal["UncertaintySignal @systems/metacognition/models.py"]
  nMetacognitionEngine_observe_learning_event -->|"record_uncertainty"| t_nUncertaintyTrackerUncertaintyTracker_record_uncertainty["UncertaintyTracker.record_uncertainty @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine_observe_learning_event -->|"register_unknown"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_register_unknow["KnowledgeBoundaryModel.register_unknown @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine_observe_learning_event -->|"record_verified_node"| t_nSelfPerformanceMonitorSelfPerformanceMonitor_record_verified["SelfPerformanceMonitor.record_verified_node @systems/metacognition/engine.py"]
  nMetacognitionEngine_report_unknown -->|"UncertaintySignal"| t_nUncertaintySignalUncertaintySignal["UncertaintySignal @systems/metacognition/models.py"]
  nMetacognitionEngine_report_unknown -->|"record_uncertainty"| t_nUncertaintyTrackerUncertaintyTracker_record_uncertainty["UncertaintyTracker.record_uncertainty @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine_report_unknown -->|"register_unknown"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_register_unknow["KnowledgeBoundaryModel.register_unknown @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine_is_within_knowledge_boundary -.->|"KnowledgeDomain"| t_nKnowledgeDomainKnowledgeDomain["KnowledgeDomain @systems/metacognition/models.py"]
  nMetacognitionEngine_is_within_knowledge_boundary -->|"is_within_knowledge_boundary"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_is_within_knowl["KnowledgeBoundaryModel.is_within_knowledge_boundary @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine_check_confidence -->|"check_confidence"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_check_confidenc["KnowledgeBoundaryModel.check_confidence @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine_resolve_epistemic_conflict -->|"resolve_epistemic_conflict"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_resolve_epistem["KnowledgeBoundaryModel.resolve_epistemic_conflict @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine_tune_boundary_threshold -->|"tune_boundary_threshold"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_tune_boundary_t["KnowledgeBoundaryModel.tune_boundary_threshold @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine_cycle_tick -->|"cycle_tick"| t_nSelfPerformanceMonitorSelfPerformanceMonitor_cycle_tick["SelfPerformanceMonitor.cycle_tick @systems/metacognition/engine.py"]
  nMetacognitionEngine_end_session -->|"end_session"| t_nSelfPerformanceMonitorSelfPerformanceMonitor_end_session["SelfPerformanceMonitor.end_session @systems/metacognition/engine.py"]
  nMetacognitionEngine_introspect -->|"_answer_confidence_query"| t_nMetacognitionEngineMetacognitionEngine__answer_confidence_qu["MetacognitionEngine._answer_confidence_query @systems/metacognition/engine.py"]
  nMetacognitionEngine_introspect -->|"_answer_competency_query"| t_nMetacognitionEngineMetacognitionEngine__answer_competency_qu["MetacognitionEngine._answer_competency_query @systems/metacognition/engine.py"]
  nMetacognitionEngine_introspect -->|"_answer_blind_spots_query"| t_nMetacognitionEngineMetacognitionEngine__answer_blind_spots_q["MetacognitionEngine._answer_blind_spots_query @systems/metacognition/engine.py"]
  nMetacognitionEngine_introspect -->|"_answer_limitations_query"| t_nMetacognitionEngineMetacognitionEngine__answer_limitations_q["MetacognitionEngine._answer_limitations_query @systems/metacognition/engine.py"]
  nMetacognitionEngine_introspect -->|"_answer_can_handle_query"| t_nMetacognitionEngineMetacognitionEngine__answer_can_handle_qu["MetacognitionEngine._answer_can_handle_query @systems/metacognition/engine.py"]
  nMetacognitionEngine_introspect -->|"IntrospectionResponse"| t_nIntrospectionResponseIntrospectionResponse["IntrospectionResponse @systems/metacognition/models.py"]
  nMetacognitionEngine__answer_confidence_query -->|"check_confidence"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_check_confidenc["KnowledgeBoundaryModel.check_confidence @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine__answer_confidence_query -->|"get_topic_familiarity"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_get_topic_famil["KnowledgeBoundaryModel.get_topic_familiarity @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine__answer_confidence_query -->|"get_domain_profile"| t_nUncertaintyTrackerUncertaintyTracker_get_domain_profile["UncertaintyTracker.get_domain_profile @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine__answer_confidence_query -->|"IntrospectionResponse"| t_nIntrospectionResponseIntrospectionResponse["IntrospectionResponse @systems/metacognition/models.py"]
  nMetacognitionEngine__answer_confidence_query -->|"is_overconfident_in"| t_nUncertaintyTrackerUncertaintyTracker_is_overconfident_in["UncertaintyTracker.is_overconfident_in @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine__answer_competency_query -->|"get_domain_profile"| t_nUncertaintyTrackerUncertaintyTracker_get_domain_profile["UncertaintyTracker.get_domain_profile @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine__answer_competency_query -->|"IntrospectionResponse"| t_nIntrospectionResponseIntrospectionResponse["IntrospectionResponse @systems/metacognition/models.py"]
  nMetacognitionEngine__answer_blind_spots_query -->|"get_weakest_domains"| t_nUncertaintyTrackerUncertaintyTracker_get_weakest_domains["UncertaintyTracker.get_weakest_domains @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine__answer_blind_spots_query -->|"get_knowledge_gaps"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_get_knowledge_g["KnowledgeBoundaryModel.get_knowledge_gaps @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine__answer_blind_spots_query -->|"IntrospectionResponse"| t_nIntrospectionResponseIntrospectionResponse["IntrospectionResponse @systems/metacognition/models.py"]
  nMetacognitionEngine__answer_limitations_query -->|"get_knowledge_gaps"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_get_knowledge_g["KnowledgeBoundaryModel.get_knowledge_gaps @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine__answer_limitations_query -->|"get_known_topics"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_get_known_topic["KnowledgeBoundaryModel.get_known_topics @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine__answer_limitations_query -->|"IntrospectionResponse"| t_nIntrospectionResponseIntrospectionResponse["IntrospectionResponse @systems/metacognition/models.py"]
  nMetacognitionEngine__answer_can_handle_query -->|"is_within_knowledge_boundary"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_is_within_knowl["KnowledgeBoundaryModel.is_within_knowledge_boundary @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine__answer_can_handle_query -->|"get_topic_familiarity"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_get_topic_famil["KnowledgeBoundaryModel.get_topic_familiarity @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine__answer_can_handle_query -->|"get_domain_profile"| t_nUncertaintyTrackerUncertaintyTracker_get_domain_profile["UncertaintyTracker.get_domain_profile @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine__answer_can_handle_query -->|"IntrospectionResponse"| t_nIntrospectionResponseIntrospectionResponse["IntrospectionResponse @systems/metacognition/models.py"]
  nMetacognitionEngine__answer_can_handle_query -->|"from_score"| t_nConfidenceLevelConfidenceLevel_from_score["ConfidenceLevel.from_score @systems/metacognition/models.py"]
  nMetacognitionEngine_get_snapshot -->|"get_all_profiles"| t_nUncertaintyTrackerUncertaintyTracker_get_all_profiles["UncertaintyTracker.get_all_profiles @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine_get_snapshot -->|"get_weakest_domains"| t_nUncertaintyTrackerUncertaintyTracker_get_weakest_domains["UncertaintyTracker.get_weakest_domains @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine_get_snapshot -->|"get_knowledge_gaps"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_get_knowledge_g["KnowledgeBoundaryModel.get_knowledge_gaps @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine_get_snapshot -->|"get_stats"| t_nSelfPerformanceMonitorSelfPerformanceMonitor_get_stats["SelfPerformanceMonitor.get_stats @systems/metacognition/engine.py"]
  nMetacognitionEngine_get_snapshot -->|"get_overall_calibration"| t_nUncertaintyTrackerUncertaintyTracker_get_overall_calibration["UncertaintyTracker.get_overall_calibration @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine_get_snapshot -->|"MetacognitiveSnapshot"| t_nMetacognitiveSnapshotMetacognitiveSnapshot["MetacognitiveSnapshot @systems/metacognition/models.py"]
  nMetacognitionEngine_get_snapshot -->|"from_score"| t_nConfidenceLevelConfidenceLevel_from_score["ConfidenceLevel.from_score @systems/metacognition/models.py"]
  nMetacognitionEngine_save_snapshot_to_store -->|"get_snapshot"| t_nMetacognitionEngineMetacognitionEngine_get_snapshot["MetacognitionEngine.get_snapshot @systems/metacognition/engine.py"]
  nMetacognitionEngine_save_snapshot_to_store -.->|"__init__"| t_nExperienceEvolutionStoreExperienceEvolutionStore___init__["ExperienceEvolutionStore.__init__ @systems/self_modification/evolution_engine.py"]
  nMetacognitionEngine_save_snapshot_to_store -.->|"ExperienceEvolutionStore"| t_nExperienceEvolutionStoreExperienceEvolutionStore["ExperienceEvolutionStore @systems/self_modification/evolution_engine.py"]
  nMetacognitionEngine_save_snapshot_to_store -.->|"commit_metacognition_snapshot"| t_nExperienceEvolutionStoreExperienceEvolutionStore_commit_meta["ExperienceEvolutionStore.commit_metacognition_snapshot @systems/self_modification/evolution_engine.py"]
  nMetacognitionEngine_load_snapshot_from_store -.->|"__init__"| t_nExperienceEvolutionStoreExperienceEvolutionStore___init__["ExperienceEvolutionStore.__init__ @systems/self_modification/evolution_engine.py"]
  nMetacognitionEngine_load_snapshot_from_store -.->|"ExperienceEvolutionStore"| t_nExperienceEvolutionStoreExperienceEvolutionStore["ExperienceEvolutionStore @systems/self_modification/evolution_engine.py"]
  nMetacognitionEngine_load_snapshot_from_store -.->|"load_latest_metacognition_snapshot"| t_nExperienceEvolutionStoreExperienceEvolutionStore_load_latest["ExperienceEvolutionStore.load_latest_metacognition_snapshot @systems/self_modification/evolution_engine.py"]
  nMetacognitionEngine_load_snapshot_from_store -.->|"restore_from_snapshot"| t_nMetacognitionEngineMetacognitionEngine_restore_from_snapshot["MetacognitionEngine.restore_from_snapshot @systems/metacognition/engine.py"]
  nMetacognitionEngine_restore_from_snapshot -.->|"KnowledgeDomain"| t_nKnowledgeDomainKnowledgeDomain["KnowledgeDomain @systems/metacognition/models.py"]
  nMetacognitionEngine_restore_from_snapshot -.->|"get_domain_profile"| t_nUncertaintyTrackerUncertaintyTracker_get_domain_profile["UncertaintyTracker.get_domain_profile @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine_get_pending_self_telling_message -->|"get_snapshot"| t_nMetacognitionEngineMetacognitionEngine_get_snapshot["MetacognitionEngine.get_snapshot @systems/metacognition/engine.py"]
  nMetacognitionEngine_get_self_report -->|"get_snapshot"| t_nMetacognitionEngineMetacognitionEngine_get_snapshot["MetacognitionEngine.get_snapshot @systems/metacognition/engine.py"]
  nMetacognitionEngine_get_health_status -->|"get_stats"| t_nSelfPerformanceMonitorSelfPerformanceMonitor_get_stats["SelfPerformanceMonitor.get_stats @systems/metacognition/engine.py"]
  nMetacognitionEngine_get_health_status -->|"get_stats"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel_get_stats["KnowledgeBoundaryModel.get_stats @systems/metacognition/knowledge_boundary.py"]
  nMetacognitionEngine_get_health_status -->|"get_stats"| t_nUncertaintyTrackerUncertaintyTracker_get_stats["UncertaintyTracker.get_stats @systems/metacognition/uncertainty_tracker.py"]
  nMetacognitionEngine_get_health_status -.->|"get_rss_bytes"| t_nRSSMemoryEstimatorRSSMemoryEstimator_get_rss_bytes["RSSMemoryEstimator.get_rss_bytes @systems/common/resource_estimators.py"]
  nMetacognitionEngine_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  i_nSubsystemResolver_get_metacognition_systemsystems_brain_buil["SubsystemResolver.get_metacognition_system"] --> nsystems_metacognition_engine_py
  i_nSubsystemResolver_get_metacognition_systemsystems_brain_buil["SubsystemResolver.get_metacognition_system"] --> nsystems_metacognition_engine_py
  i_nExecutive___init__systems_executive_executive_py_496____syst["Executive.__init__"] --> nsystems_metacognition_engine_py
  i_nExecutive___init__systems_executive_executive_py_497____syst["Executive.__init__"] --> nsystems_metacognition_engine_py
  i_nSubsystemResolver_get_metacognition_systemsystems_language_b["SubsystemResolver.get_metacognition_system"] --> nsystems_metacognition_engine_py
  i_nSubsystemResolver_get_metacognition_systemsystems_language_b["SubsystemResolver.get_metacognition_system"] --> nsystems_metacognition_engine_py
  i_nMetacognitionEngine___init__systems_metacognition_engine_py_["MetacognitionEngine.__init__"] --> nsystems_metacognition_engine_py
  i_nMetacognitionEngine_observe_prediction_outcomesystems_metaco["MetacognitionEngine.observe_prediction_outcome"] --> nsystems_metacognition_engine_py
  i_nMetacognitionEngine_observe_learning_eventsystems_metacognit["MetacognitionEngine.observe_learning_event"] --> nsystems_metacognition_engine_py
  i_nMetacognitionEngine_cycle_ticksystems_metacognition_engine_p["MetacognitionEngine.cycle_tick"] --> nsystems_metacognition_engine_py
  i_nMetacognitionEngine_end_sessionsystems_metacognition_engine_["MetacognitionEngine.end_session"] --> nsystems_metacognition_engine_py
  i_nMetacognitionEngine_introspectsystems_metacognition_engine_p["MetacognitionEngine.introspect"] --> nsystems_metacognition_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MetacognitionEngine.__init__` L165 -> `UncertaintyTracker.__init__` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.__init__` L165 -> `UncertaintyTracker` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.__init__` L166 -> `KnowledgeBoundaryModel.__init__` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.__init__` L166 -> `KnowledgeBoundaryModel` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.__init__` L167 -> `SelfPerformanceMonitor.__init__` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.observe_prediction_outcome` L211 -> `UncertaintyTracker.record_prediction` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.observe_prediction_outcome` L217 -> `KnowledgeBoundaryModel.register_encounter` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.observe_prediction_outcome` L218 -> `SelfPerformanceMonitor.record_prediction_result` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.observe_learning_event` L236 -> `UncertaintySignal` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.observe_learning_event` L243 -> `UncertaintyTracker.record_uncertainty` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.observe_learning_event` L244 -> `KnowledgeBoundaryModel.register_unknown` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.observe_learning_event` L246 -> `SelfPerformanceMonitor.record_verified_node` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.report_unknown` L251 -> `UncertaintySignal` [CALL/LIVE_WIRED]
1. `MetacognitionEngine.report_unknown` L258 -> `UncertaintyTracker.record_uncertainty` [CALL/LIVE_WIRED]

Error path: 9 handler(s) degrade silently (lines 581, 596, 603, 624, 628, 667, 671)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *MetacognitionEngine — Brain's Self-Awareness and Self-Model.  Human Analogy: Experienced pilot ka Situational Awareness + Self-Assessment:   1*.
- [INFERRED] Class-level contract: *Tracks Brain's learning velocity and prediction accuracy trends.  Human Analogy: Jaise ek student apna progress track karta hai — "Pichle hafte: 3 new concepts memorized*.
- [INFERRED] The file is a systems module wired through 17 in-scope import(s).
- [INFERRED] Its 9 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 74 verified out-edge(s) and 22 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- Violations found in this file:
- **BROAD_EXCEPT x7** at systems/metacognition/engine.py:581, 596, 603, 628, 624, 667 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x1** at systems/metacognition/engine.py:482 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SWALLOWED_RETURN_DEFAULT x1** at systems/metacognition/engine.py:628 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))
- **SILENT_EXCEPT_PASS x1** at systems/metacognition/engine.py:624 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x7 @ 581,596,603,628,624,667,671); DEFAULT_ZERO(x1 @ 482); SWALLOWED_RETURN_DEFAULT(x1 @ 628); SILENT_EXCEPT_PASS(x1 @ 624).
- Dead callables in this file: `SelfPerformanceMonitor.record_decision_quality` L88, `SelfPerformanceMonitor.prediction_accuracy` L105, `SelfPerformanceMonitor.learning_velocity` L114, `SelfPerformanceMonitor.decision_quality` L125, `SelfPerformanceMonitor.prediction_trend` L134, `MetacognitionEngine.name` L176, `MetacognitionEngine.observe_prediction_outcome` L194, `MetacognitionEngine.observe_learning_event` L221, `MetacognitionEngine.report_unknown` L249, `MetacognitionEngine.is_within_knowledge_boundary` L264.
- 11 conditional wire(s) fire only under feature/config guards: KnowledgeDomain, ExperienceEvolutionStore.__init__, ExperienceEvolutionStore, ExperienceEvolutionStore.commit_metacognition_snapshot, ExperienceEvolutionStore.__init__.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 22 dead callable(s) sit inside an otherwise live module.


---

## `systems/metacognition/knowledge_boundary.py`

### Q1. WHAT IS IT?

Module docstring: *KnowledgeBoundaryModel — Brain's map of what it knows vs. doesn't know.  Human Analogy: Jaise Socrates ne kaha — "I know that I know nothing." Wisdom ki pehli nishani: apni limitations jaanna.  Ek exp*

- Path: `systems/metacognition/knowledge_boundary.py:1-353` (verified length 353 lines, 14632 bytes).
- Classes: `TopicRecord` L36-91 (bases: object, 7 methods); `KnowledgeBoundaryModel` L94-353 (bases: object, 13 methods).
- Owned state: instance attributes `TopicRecord.topic` L44, `TopicRecord.domain` L45, `TopicRecord.encounter_count` L46, `TopicRecord.success_count` L47, `TopicRecord.unknown_signals` L48, `TopicRecord.first_seen` L49, `TopicRecord.last_seen` L50, `TopicRecord._familiarity` L51, `KnowledgeBoundaryModel._topics` L128, `KnowledgeBoundaryModel._unknown_topics` L129, `KnowledgeBoundaryModel._lock` L130, `KnowledgeBoundaryModel._total_registrations` L131 (+2 more)
- Concurrency evidence: none detected
- In-edges: 22, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/metacognition/engine.py` x18 (e.g. `KnowledgeBoundaryModel.__init__`); `systems/metacognition/knowledge_boundary.py` x4 (e.g. `KnowledgeBoundaryModel._evict_oldest`).

Outgoing callees/channels: `CALL KnowledgeBoundaryModel._evict_oldest` x2; `CALL TopicRecord.__init__` x2; `CALL ConfidenceLevel.from_score` x1.

Evidence lines: `systems/metacognition/knowledge_boundary.py:159 -> systems/metacognition/knowledge_boundary.py:KnowledgeBoundaryModel._evict_oldest`, `systems/metacognition/knowledge_boundary.py:160 -> systems/metacognition/knowledge_boundary.py:TopicRecord.__init__`, `systems/metacognition/knowledge_boundary.py:180 -> systems/metacognition/knowledge_boundary.py:KnowledgeBoundaryModel._evict_oldest`, `systems/metacognition/knowledge_boundary.py:181 -> systems/metacognition/knowledge_boundary.py:TopicRecord.__init__`, `systems/metacognition/knowledge_boundary.py:240 -> systems/metacognition/models.py:ConfidenceLevel.from_score`.

```mermaid
flowchart LR
  nTopicRecord["TopicRecord (L36-91)"]
  nKnowledgeBoundaryModel["KnowledgeBoundaryModel (L94-353)"]
  nKnowledgeBoundaryModel_register_encounter -->|"_evict_oldest"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel__evict_oldest["KnowledgeBoundaryModel._evict_oldest @systems/metacognition/knowledge_boundary.py"]
  nKnowledgeBoundaryModel_register_encounter -->|"__init__"| t_nTopicRecordTopicRecord___init__["TopicRecord.__init__ @systems/metacognition/knowledge_boundary.py"]
  nKnowledgeBoundaryModel_register_unknown -->|"_evict_oldest"| t_nKnowledgeBoundaryModelKnowledgeBoundaryModel__evict_oldest["KnowledgeBoundaryModel._evict_oldest @systems/metacognition/knowledge_boundary.py"]
  nKnowledgeBoundaryModel_register_unknown -->|"__init__"| t_nTopicRecordTopicRecord___init__["TopicRecord.__init__ @systems/metacognition/knowledge_boundary.py"]
  nKnowledgeBoundaryModel_check_confidence -->|"from_score"| t_nConfidenceLevelConfidenceLevel_from_score["ConfidenceLevel.from_score @systems/metacognition/models.py"]
  i_nMetacognitionEngine___init__systems_metacognition_engine_py_["MetacognitionEngine.__init__"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine___init__systems_metacognition_engine_py_["MetacognitionEngine.__init__"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine_observe_prediction_outcomesystems_metaco["MetacognitionEngine.observe_prediction_outcome"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine_observe_learning_eventsystems_metacognit["MetacognitionEngine.observe_learning_event"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine_report_unknownsystems_metacognition_engi["MetacognitionEngine.report_unknown"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine_is_within_knowledge_boundarysystems_meta["MetacognitionEngine.is_within_knowledge_boundary"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine_check_confidencesystems_metacognition_en["MetacognitionEngine.check_confidence"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine_resolve_epistemic_conflictsystems_metaco["MetacognitionEngine.resolve_epistemic_conflict"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine_tune_boundary_thresholdsystems_metacogni["MetacognitionEngine.tune_boundary_threshold"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine__answer_confidence_querysystems_metacogn["MetacognitionEngine._answer_confidence_query"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine__answer_confidence_querysystems_metacogn["MetacognitionEngine._answer_confidence_query"] --> nsystems_metacognition_knowledge_boundary_py
  i_nMetacognitionEngine__answer_blind_spots_querysystems_metacog["MetacognitionEngine._answer_blind_spots_query"] --> nsystems_metacognition_knowledge_boundary_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `KnowledgeBoundaryModel.register_encounter` L159 -> `KnowledgeBoundaryModel._evict_oldest` [CALL/LIVE_WIRED]
1. `KnowledgeBoundaryModel.register_encounter` L160 -> `TopicRecord.__init__` [CALL/LIVE_WIRED]
1. `KnowledgeBoundaryModel.register_unknown` L180 -> `KnowledgeBoundaryModel._evict_oldest` [CALL/LIVE_WIRED]
1. `KnowledgeBoundaryModel.register_unknown` L181 -> `TopicRecord.__init__` [CALL/LIVE_WIRED]
1. `KnowledgeBoundaryModel.check_confidence` L240 -> `ConfidenceLevel.from_score` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *KnowledgeBoundaryModel — Brain's map of what it knows vs*.
- [INFERRED] Class-level contract: *Tracks Brain's familiarity with a specific topic string. Topics are sub-domain level: "navigate_crowded_room", "rare_disease_X", etc.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 22 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `TopicRecord.record_encounter` L53, `TopicRecord.record_unknown` L63, `TopicRecord.familiarity` L71, `TopicRecord.is_unknown` L76, `TopicRecord.is_familiar` L84, `TopicRecord.accuracy_rate` L88, `KnowledgeBoundaryModel.tune_min_encounters` L140.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `systems/metacognition/models.py`

### Q1. WHAT IS IT?

Module docstring: *Metacognition Models — Data structures for self-awareness pipeline.  Human Analogy: Jaise ek expert doctor sirf patient ko nahi dekhta, woh khud se bhi sawaal karta hai:   "Mujhe is disease ke baare m*

- Path: `systems/metacognition/models.py:1-236` (verified length 236 lines, 12444 bytes).
- Classes: `ConfidenceLevel` L24-37 (bases: str,Enum, 1 methods); `KnowledgeDomain` L43-54 (bases: str,Enum, 0 methods); `UncertaintySignal` L61-79 (bases: object, 1 methods); `DomainKnowledgeProfile` L86-116 (bases: object, 3 methods); `PerformanceRecord` L123-147 (bases: object, 2 methods); `MetacognitiveSnapshot` L154-199 (bases: object, 1 methods); `IntrospectionQuery` L206-214 (bases: object, 0 methods); `IntrospectionResponse` L221-236 (bases: object, 0 methods).
- Owned state: module-level definitions only (8 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 22, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/metacognition/engine.py` x17 (e.g. `UncertaintySignal`); `systems/metacognition/uncertainty_tracker.py` x4 (e.g. `PerformanceRecord`); `systems/metacognition/knowledge_boundary.py` x1 (e.g. `ConfidenceLevel.from_score`).

```mermaid
flowchart LR
  nConfidenceLevel["ConfidenceLevel (L24-37)"]
  nKnowledgeDomain["KnowledgeDomain (L43-54)"]
  nUncertaintySignal["UncertaintySignal (L61-79)"]
  nDomainKnowledgeProfile["DomainKnowledgeProfile (L86-116)"]
  nPerformanceRecord["PerformanceRecord (L123-147)"]
  nMetacognitiveSnapshot["MetacognitiveSnapshot (L154-199)"]
  nIntrospectionQuery["IntrospectionQuery (L206-214)"]
  nIntrospectionResponse["IntrospectionResponse (L221-236)"]
  i_nMetacognitionEngine_observe_learning_eventsystems_metacognit["MetacognitionEngine.observe_learning_event"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine_report_unknownsystems_metacognition_engi["MetacognitionEngine.report_unknown"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine_is_within_knowledge_boundarysystems_meta["MetacognitionEngine.is_within_knowledge_boundary"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine_introspectsystems_metacognition_engine_p["MetacognitionEngine.introspect"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine__answer_confidence_querysystems_metacogn["MetacognitionEngine._answer_confidence_query"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine__answer_confidence_querysystems_metacogn["MetacognitionEngine._answer_confidence_query"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine__answer_competency_querysystems_metacogn["MetacognitionEngine._answer_competency_query"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine__answer_competency_querysystems_metacogn["MetacognitionEngine._answer_competency_query"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine__answer_blind_spots_querysystems_metacog["MetacognitionEngine._answer_blind_spots_query"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine__answer_blind_spots_querysystems_metacog["MetacognitionEngine._answer_blind_spots_query"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine__answer_limitations_querysystems_metacog["MetacognitionEngine._answer_limitations_query"] --> nsystems_metacognition_models_py
  i_nMetacognitionEngine__answer_can_handle_querysystems_metacogn["MetacognitionEngine._answer_can_handle_query"] --> nsystems_metacognition_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Metacognition Models — Data structures for self-awareness pipeline.  Human Analogy: Jaise ek expert doctor sirf patient ko nahi dekhta, woh khud se bhi sawaal karta hai:   "Mujhe is disease ke baare m*.
- [INFERRED] Class-level contract: *A single observation of uncertainty in a specific domain.  Human Analogy: Doctor ne realize kiya — "Ye symptom unfamiliar hai. Mujhe consult karna chahiye." Ye ek UncertaintySignal hai.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 22 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `UncertaintySignal.calibration_error` L77, `DomainKnowledgeProfile.accuracy_rate` L103, `DomainKnowledgeProfile.uncertainty_rate` L109, `DomainKnowledgeProfile.confidence_level` L115, `PerformanceRecord.was_overconfident` L140, `PerformanceRecord.was_underconfident` L145.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 6 dead callable(s) sit inside an otherwise live module.


---

## `systems/metacognition/policy_adapter.py`

### Q1. WHAT IS IT?

Module docstring: *MetacognitionPolicyAdapter — Dynamic Policy Adaptation Engine ============================================================ Translates metacognitive introspection (prediction accuracy trends, domain un*

- Path: `systems/metacognition/policy_adapter.py:1-195` (verified length 195 lines, 9039 bytes).
- Classes: `CognitivePolicyDirectives` L32-41 (bases: object, 0 methods); `MetacognitionPolicyAdapter` L44-195 (bases: object, 3 methods).
- Owned state: instance attributes `MetacognitionPolicyAdapter.meta` L50, `MetacognitionPolicyAdapter._last_directives` L51
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x6 (e.g. `MetacognitionPolicyAdapter.__init__`).

Outgoing callees/channels: `CALL clamp_config` x1.

Evidence lines: `systems/metacognition/policy_adapter.py:124 -> systems/self_modification/constitutional_clamps.py:clamp_config`.

```mermaid
flowchart LR
  nCognitivePolicyDirectives["CognitivePolicyDirectives (L32-41)"]
  nMetacognitionPolicyAdapter["MetacognitionPolicyAdapter (L44-195)"]
  nMetacognitionPolicyAdapter_derive_policy_directives -.->|"clamp_config"| t_nclamp_configclamp_config["clamp_config @systems/self_modification/constitutional_clamps.py"]
  i_nExecutive___init__systems_executive_executive_py_416____syst["Executive.__init__"] --> nsystems_metacognition_policy_adapter_py
  i_nExecutive___init__systems_executive_executive_py_416____syst["Executive.__init__"] --> nsystems_metacognition_policy_adapter_py
  i_nExecutive___init__systems_executive_executive_py_517____syst["Executive.__init__"] --> nsystems_metacognition_policy_adapter_py
  i_nExecutive___init__systems_executive_executive_py_517____syst["Executive.__init__"] --> nsystems_metacognition_policy_adapter_py
  i_nExecutive_adapt_cognitive_policiessystems_executive_executiv["Executive.adapt_cognitive_policies"] --> nsystems_metacognition_policy_adapter_py
  i_nExecutive_adapt_cognitive_policiessystems_executive_executiv["Executive.adapt_cognitive_policies"] --> nsystems_metacognition_policy_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MetacognitionPolicyAdapter.derive_policy_directives` L124 -> `clamp_config` [CALL/CONDITIONAL]

Error path: 7 handler(s) degrade silently (lines 111, 130, 169, 181, 190)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *MetacognitionPolicyAdapter — Dynamic Policy Adaptation Engine ============================================================ Translates metacognitive introspection (prediction accuracy trends, domain un*.
- [INFERRED] Class-level contract: *Active cognitive tuning directives derived from metacognitive self-awareness.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- Violations found in this file:
- **BROAD_EXCEPT x5** at systems/metacognition/policy_adapter.py:130, 111, 169, 181, 190 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at systems/metacognition/policy_adapter.py:130, 111 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x5 @ 130,111,169,181,190); SILENT_EXCEPT_PASS(x2 @ 130,111).
- 1 conditional wire(s) fire only under feature/config guards: clamp_config.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/metacognition/uncertainty_tracker.py`

### Q1. WHAT IS IT?

Module docstring: *UncertaintyTracker — Per-domain confidence history and calibration.  Human Analogy: Jaise ek doctor apni diagnosis history track karta hai:   "Cardiology: 94% accurate — well-calibrated"   "Rare disea*

- Path: `systems/metacognition/uncertainty_tracker.py:1-281` (verified length 281 lines, 11004 bytes).
- Classes: `UncertaintyTracker` L38-281 (bases: object, 12 methods).
- Owned state: instance attributes `UncertaintyTracker._records` L56, `UncertaintyTracker._profiles` L61, `UncertaintyTracker._prior_competency` L62, `UncertaintyTracker._lock` L63, `UncertaintyTracker._total_records` L64
- Concurrency evidence: none detected
- In-edges: 23, out-edges: 12.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/metacognition/engine.py` x15 (e.g. `UncertaintyTracker.__init__`); `systems/metacognition/uncertainty_tracker.py` x8 (e.g. `UncertaintyTracker.get_domain_profile`).

Outgoing callees/channels: `CALL UncertaintyTracker.get_all_profiles` x4; `CALL UncertaintyTracker.get_domain_profile` x3; `CALL PerformanceRecord` x2; `CALL DomainKnowledgeProfile` x2; `CALL UncertaintyTracker.get_overall_calibration` x1.

Evidence lines: `systems/metacognition/uncertainty_tracker.py:83 -> systems/metacognition/models.py:PerformanceRecord`, `systems/metacognition/uncertainty_tracker.py:105 -> systems/metacognition/models.py:PerformanceRecord`, `systems/metacognition/uncertainty_tracker.py:139 -> systems/metacognition/models.py:DomainKnowledgeProfile`, `systems/metacognition/uncertainty_tracker.py:186 -> systems/metacognition/models.py:DomainKnowledgeProfile`, `systems/metacognition/uncertainty_tracker.py:207 -> systems/metacognition/uncertainty_tracker.py:UncertaintyTracker.get_domain_profile`, `systems/metacognition/uncertainty_tracker.py:215 -> systems/metacognition/uncertainty_tracker.py:UncertaintyTracker.get_all_profiles`, `systems/metacognition/uncertainty_tracker.py:226 -> systems/metacognition/uncertainty_tracker.py:UncertaintyTracker.get_all_profiles`, `systems/metacognition/uncertainty_tracker.py:237 -> systems/metacognition/uncertainty_tracker.py:UncertaintyTracker.get_all_profiles`.

```mermaid
flowchart LR
  nUncertaintyTracker["UncertaintyTracker (L38-281)"]
  nUncertaintyTracker_record_prediction -->|"PerformanceRecord"| t_nPerformanceRecordPerformanceRecord["PerformanceRecord @systems/metacognition/models.py"]
  nUncertaintyTracker_record_uncertainty -->|"PerformanceRecord"| t_nPerformanceRecordPerformanceRecord["PerformanceRecord @systems/metacognition/models.py"]
  nUncertaintyTracker_get_domain_profile -->|"DomainKnowledgeProfile"| t_nDomainKnowledgeProfileDomainKnowledgeProfile["DomainKnowledgeProfile @systems/metacognition/models.py"]
  nUncertaintyTracker_get_all_profiles -->|"get_domain_profile"| t_nUncertaintyTrackerUncertaintyTracker_get_domain_profile["UncertaintyTracker.get_domain_profile @systems/metacognition/uncertainty_tracker.py"]
  nUncertaintyTracker_get_weakest_domains -->|"get_all_profiles"| t_nUncertaintyTrackerUncertaintyTracker_get_all_profiles["UncertaintyTracker.get_all_profiles @systems/metacognition/uncertainty_tracker.py"]
  nUncertaintyTracker_get_strongest_domains -->|"get_all_profiles"| t_nUncertaintyTrackerUncertaintyTracker_get_all_profiles["UncertaintyTracker.get_all_profiles @systems/metacognition/uncertainty_tracker.py"]
  nUncertaintyTracker_get_overconfident_domains -->|"get_all_profiles"| t_nUncertaintyTrackerUncertaintyTracker_get_all_profiles["UncertaintyTracker.get_all_profiles @systems/metacognition/uncertainty_tracker.py"]
  nUncertaintyTracker_is_overconfident_in -->|"get_domain_profile"| t_nUncertaintyTrackerUncertaintyTracker_get_domain_profile["UncertaintyTracker.get_domain_profile @systems/metacognition/uncertainty_tracker.py"]
  nUncertaintyTracker_is_underconfident_in -->|"get_domain_profile"| t_nUncertaintyTrackerUncertaintyTracker_get_domain_profile["UncertaintyTracker.get_domain_profile @systems/metacognition/uncertainty_tracker.py"]
  nUncertaintyTracker_get_overall_calibration -->|"get_all_profiles"| t_nUncertaintyTrackerUncertaintyTracker_get_all_profiles["UncertaintyTracker.get_all_profiles @systems/metacognition/uncertainty_tracker.py"]
  nUncertaintyTracker_get_stats -->|"get_overall_calibration"| t_nUncertaintyTrackerUncertaintyTracker_get_overall_calibration["UncertaintyTracker.get_overall_calibration @systems/metacognition/uncertainty_tracker.py"]
  i_nMetacognitionEngine___init__systems_metacognition_engine_py_["MetacognitionEngine.__init__"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine___init__systems_metacognition_engine_py_["MetacognitionEngine.__init__"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine_observe_prediction_outcomesystems_metaco["MetacognitionEngine.observe_prediction_outcome"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine_observe_learning_eventsystems_metacognit["MetacognitionEngine.observe_learning_event"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine_report_unknownsystems_metacognition_engi["MetacognitionEngine.report_unknown"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine__answer_confidence_querysystems_metacogn["MetacognitionEngine._answer_confidence_query"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine__answer_confidence_querysystems_metacogn["MetacognitionEngine._answer_confidence_query"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine__answer_competency_querysystems_metacogn["MetacognitionEngine._answer_competency_query"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine__answer_blind_spots_querysystems_metacog["MetacognitionEngine._answer_blind_spots_query"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine__answer_can_handle_querysystems_metacogn["MetacognitionEngine._answer_can_handle_query"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine_get_snapshotsystems_metacognition_engine["MetacognitionEngine.get_snapshot"] --> nsystems_metacognition_uncertainty_tracker_py
  i_nMetacognitionEngine_get_snapshotsystems_metacognition_engine["MetacognitionEngine.get_snapshot"] --> nsystems_metacognition_uncertainty_tracker_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `UncertaintyTracker.record_prediction` L83 -> `PerformanceRecord` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.record_uncertainty` L105 -> `PerformanceRecord` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.get_domain_profile` L139 -> `DomainKnowledgeProfile` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.get_domain_profile` L186 -> `DomainKnowledgeProfile` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.get_all_profiles` L207 -> `UncertaintyTracker.get_domain_profile` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.get_weakest_domains` L215 -> `UncertaintyTracker.get_all_profiles` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.get_strongest_domains` L226 -> `UncertaintyTracker.get_all_profiles` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.get_overconfident_domains` L237 -> `UncertaintyTracker.get_all_profiles` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.is_overconfident_in` L246 -> `UncertaintyTracker.get_domain_profile` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.is_underconfident_in` L254 -> `UncertaintyTracker.get_domain_profile` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.get_overall_calibration` L265 -> `UncertaintyTracker.get_all_profiles` [CALL/LIVE_WIRED]
1. `UncertaintyTracker.get_stats` L280 -> `UncertaintyTracker.get_overall_calibration` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *UncertaintyTracker — Per-domain confidence history and calibration.  Human Analogy: Jaise ek doctor apni diagnosis history track karta hai:   "Cardiology: 94% accurate — well-calibrated"   "Rare disea*.
- [INFERRED] Class-level contract: *Tracks per-domain confidence history and calibration accuracy.  Thread Safety: RLock per domain profile dict. Window: Rolling 100 records per domain (memory bounded).  Human Analogy: Ek journal jisme *.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 12 verified out-edge(s) and 23 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `UncertaintyTracker.get_strongest_domains` L224, `UncertaintyTracker.get_overconfident_domains` L235, `UncertaintyTracker.is_underconfident_in` L252.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/perception/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/perception/__init__.py:1-25` (verified length 25 lines, 724 bytes).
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
- [INFERRED] The file is a systems module wired through 14 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/perception/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/perception/exceptions.py:1-33` (verified length 33 lines, 816 bytes).
- Classes: `PerceptionError` L1-3 (bases: Exception, 0 methods); `SensorUnavailableError` L6-8 (bases: PerceptionError, 0 methods); `InvalidSensorStateError` L11-13 (bases: PerceptionError, 0 methods); `OCRFailureError` L16-18 (bases: PerceptionError, 0 methods); `ObjectDetectionError` L21-23 (bases: PerceptionError, 0 methods); `FusionError` L26-28 (bases: PerceptionError, 0 methods); `SceneBuildError` L31-33 (bases: PerceptionError, 0 methods).
- Owned state: module-level definitions only (7 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/perception/system.py` x4 (e.g. `InvalidSensorStateError`).

```mermaid
flowchart LR
  nPerceptionError["PerceptionError (L1-3)"]
  nSensorUnavailableError["SensorUnavailableError (L6-8)"]
  nInvalidSensorStateError["InvalidSensorStateError (L11-13)"]
  nOCRFailureError["OCRFailureError (L16-18)"]
  nObjectDetectionError["ObjectDetectionError (L21-23)"]
  nFusionError["FusionError (L26-28)"]
  nSceneBuildError["SceneBuildError (L31-33)"]
  i_nPerceptionSystem_perceivesystems_perception_system_py_519___["PerceptionSystem.perceive"] --> nsystems_perception_exceptions_py
  i_nPerceptionSystem_perceivesystems_perception_system_py_552___["PerceptionSystem.perceive"] --> nsystems_perception_exceptions_py
  i_nPerceptionSystem_perceivesystems_perception_system_py_570___["PerceptionSystem.perceive"] --> nsystems_perception_exceptions_py
  i_nPerceptionSystem_understandsystems_perception_system_py_617_["PerceptionSystem.understand"] --> nsystems_perception_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception class for all Perception system errors.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/perception/pipeline/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/perception/pipeline/__init__.py:1-14` (verified length 14 lines, 483 bytes).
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
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/perception/pipeline/audio.py`

### Q1. WHAT IS IT?

- Path: `systems/perception/pipeline/audio.py:1-99` (verified length 99 lines, 3761 bytes).
- Classes: `AudioPipeline` L12-99 (bases: object, 3 methods).
- Owned state: instance attributes `AudioPipeline._config` L26, `AudioPipeline._db_threshold` L27, `AudioPipeline._stt_adapter` L29
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x2 (e.g. `AudioPipeline.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `AudioPipeline.__init__`); `systems/perception/pipeline/audio.py` x1 (e.g. `AudioPipeline._estimate_db`); `systems/perception/pipeline/builder.py` x1 (e.g. `AudioPipeline.process_buffer`).

Outgoing callees/channels: `CALL AudioEvent` x2; `CALL AudioPipeline._estimate_db` x1.

Evidence lines: `systems/perception/pipeline/audio.py:42 -> systems/perception/pipeline/audio.py:AudioPipeline._estimate_db`, `systems/perception/pipeline/audio.py:53 -> models/cycle_models.py:AudioEvent`, `systems/perception/pipeline/audio.py:74 -> models/cycle_models.py:AudioEvent`.

```mermaid
flowchart LR
  nAudioPipeline["AudioPipeline (L12-99)"]
  nAudioPipeline_process_buffer -->|"_estimate_db"| t_nAudioPipelineAudioPipeline__estimate_db["AudioPipeline._estimate_db @systems/perception/pipeline/audio.py"]
  nAudioPipeline_process_buffer -->|"AudioEvent"| t_nAudioEventAudioEvent["AudioEvent @models/cycle_models.py"]
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_audio_py
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_audio_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_audio_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_audio_py
  i_nAudioPipeline_process_buffersystems_perception_pipeline_audi["AudioPipeline.process_buffer"] --> nsystems_perception_pipeline_audio_py
  i_nSceneBuilder_construct_scenesystems_perception_pipeline_buil["SceneBuilder.construct_scene"] --> nsystems_perception_pipeline_audio_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `AudioPipeline.process_buffer` L42 -> `AudioPipeline._estimate_db` [CALL/LIVE_WIRED]
1. `AudioPipeline.process_buffer` L53 -> `AudioEvent` [CALL/LIVE_WIRED]
1. `AudioPipeline.process_buffer` L74 -> `AudioEvent` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Ingests PCM audio buffers, monitors decibel limits, and runs speech transcription and acoustic classifications.  STT is delegated entirely to an injected ISTTAdapter (WhisperSTTAdapter by default). Fo*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/perception/pipeline/builder.py`

### Q1. WHAT IS IT?

- Path: `systems/perception/pipeline/builder.py:1-416` (verified length 416 lines, 21495 bytes).
- Classes: `ObjectBuilder` L16-94 (bases: IObjectBuilder, 1 methods); `SceneBuilder` L120-416 (bases: ISceneBuilder, 3 methods).
- Module functions: `normalize_bbox_to_screen_pixels()` L97.
- Owned state: instance attributes `SceneBuilder.vision_pipeline` L131, `SceneBuilder.audio_pipeline` L132, `SceneBuilder.object_builder` L133
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 24.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x2 (e.g. `SceneBuilder.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `SceneBuilder.__init__`); `systems/perception/pipeline/builder.py` x2 (e.g. `normalize_bbox_to_screen_pixels`).

Outgoing callees/channels: `CALL TruthMetadata` x3; `CALL BoundingBox` x3; `CALL IObjectBuilder.build_object` x3; `CALL PerceptionProvenance` x2; `CALL DetectedObject` x2; `CALL RelationNode` x2; `CALL ObjectNode` x1; `CALL normalize_bbox_to_screen_pixels` x1; `CALL DetectedText` x1; `CALL VisionPipeline.process_frame` x1; `CALL AudioPipeline.process_buffer` x1; `CALL ClipboardState` x1.

Evidence lines: `systems/perception/pipeline/builder.py:81 -> models/knowledge_rep.py:ObjectNode`, `systems/perception/pipeline/builder.py:83 -> models/knowledge_rep.py:TruthMetadata`, `systems/perception/pipeline/builder.py:150 -> models/cycle_models.py:PerceptionProvenance`, `systems/perception/pipeline/builder.py:195 -> systems/perception/pipeline/builder.py:normalize_bbox_to_screen_pixels`, `systems/perception/pipeline/builder.py:235 -> models/cycle_models.py:DetectedObject`, `systems/perception/pipeline/builder.py:237 -> models/cycle_models.py:BoundingBox`, `systems/perception/pipeline/builder.py:257 -> models/cycle_models.py:PerceptionProvenance`, `systems/perception/pipeline/builder.py:274 -> interfaces/system_interfaces.py:IObjectBuilder.build_object`.

```mermaid
flowchart LR
  nObjectBuilder["ObjectBuilder (L16-94)"]
  nSceneBuilder["SceneBuilder (L120-416)"]
  nnormalize_bbox_to_screen_pixels(["normalize_bbox_to_screen_pixels() L97"])
  nObjectBuilder_build_object -->|"ObjectNode"| t_nObjectNodeObjectNode["ObjectNode @models/knowledge_rep.py"]
  nObjectBuilder_build_object -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nSceneBuilder_construct_scene -->|"PerceptionProvenance"| t_nPerceptionProvenancePerceptionProvenance["PerceptionProvenance @models/cycle_models.py"]
  nSceneBuilder_construct_scene -.->|"normalize_bbox_to_screen_pixels"| t_nnormalize_bbox_to_screen_pixelsnormalize_bbox_to_screen_pixe["normalize_bbox_to_screen_pixels @systems/perception/pipeline/builder.py"]
  nSceneBuilder_construct_scene -->|"DetectedObject"| t_nDetectedObjectDetectedObject["DetectedObject @models/cycle_models.py"]
  nSceneBuilder_construct_scene -->|"BoundingBox"| t_nBoundingBoxBoundingBox["BoundingBox @models/cycle_models.py"]
  nSceneBuilder_construct_scene -->|"build_object"| t_nIObjectBuilderIObjectBuilder_build_object["IObjectBuilder.build_object @interfaces/system_interfaces.py"]
  nSceneBuilder_construct_scene -->|"DetectedText"| t_nDetectedTextDetectedText["DetectedText @models/cycle_models.py"]
  nSceneBuilder_construct_scene -->|"process_frame"| t_nVisionPipelineVisionPipeline_process_frame["VisionPipeline.process_frame @systems/perception/pipeline/vision.py"]
  nSceneBuilder_construct_scene -->|"process_buffer"| t_nAudioPipelineAudioPipeline_process_buffer["AudioPipeline.process_buffer @systems/perception/pipeline/audio.py"]
  nSceneBuilder_construct_scene -->|"ClipboardState"| t_nClipboardStateClipboardState["ClipboardState @models/cycle_models.py"]
  nSceneBuilder_construct_scene -->|"WindowState"| t_nWindowStateWindowState["WindowState @models/cycle_models.py"]
  nSceneBuilder_construct_scene -->|"_compute_spatial_relations"| t_nSceneBuilderSceneBuilder__compute_spatial_relations["SceneBuilder._compute_spatial_relations @systems/perception/pipeline/builder.py"]
  nSceneBuilder_construct_scene -->|"Scene"| t_nSceneScene["Scene @models/cycle_models.py"]
  nSceneBuilder__compute_spatial_relations -->|"RelationNode"| t_nRelationNodeRelationNode["RelationNode @models/knowledge_rep.py"]
  nSceneBuilder__compute_spatial_relations -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_builder_py
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_builder_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_builder_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_builder_py
  i_nSceneBuilder_construct_scenesystems_perception_pipeline_buil["SceneBuilder.construct_scene"] --> nsystems_perception_pipeline_builder_py
  i_nSceneBuilder_construct_scenesystems_perception_pipeline_buil["SceneBuilder.construct_scene"] --> nsystems_perception_pipeline_builder_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ObjectBuilder.build_object` L81 -> `ObjectNode` [CALL/LIVE_WIRED]
1. `ObjectBuilder.build_object` L83 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L150 -> `PerceptionProvenance` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L195 -> `normalize_bbox_to_screen_pixels` [CALL/CONDITIONAL]
1. `SceneBuilder.construct_scene` L235 -> `DetectedObject` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L237 -> `BoundingBox` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L257 -> `PerceptionProvenance` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L274 -> `IObjectBuilder.build_object` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L280 -> `DetectedText` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L282 -> `BoundingBox` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L294 -> `VisionPipeline.process_frame` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L297 -> `IObjectBuilder.build_object` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L302 -> `AudioPipeline.process_buffer` [CALL/LIVE_WIRED]
1. `SceneBuilder.construct_scene` L306 -> `DetectedObject` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 34)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Converts raw detection signals to standardized immutable ObjectNode schemas. Calculates deterministic UUID hashes to avoid identity collisions.  SEMANTIC FIREWALL INVARIANT (P0-1): ObjectNode.name rep*.
- [INFERRED] The file is a systems module wired through 21 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 24 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- Violations found in this file:
- **DEFAULT_ZERO x6** at systems/perception/pipeline/builder.py:60, 61, 62, 210, 211, 212 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **BROAD_EXCEPT x1** at systems/perception/pipeline/builder.py:34 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x6 @ 60,61,62,210,211,212); BROAD_EXCEPT(x1 @ 34).
- Dead callables in this file: `ObjectBuilder.build_object` L27, `SceneBuilder.construct_scene` L135.
- 1 conditional wire(s) fire only under feature/config guards: normalize_bbox_to_screen_pixels.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/perception/pipeline/face_detector.py`

### Q1. WHAT IS IT?

Module docstring: *face_detector.py — SOTA Deep Neural Face Detector for Ultron Perception Pipeline  Responsibilities:   1. Uses OpenCV YuNet ONNX model (face_detection_yunet_2023mar.onnx) for multi-angle face detection*

- Path: `systems/perception/pipeline/face_detector.py:1-86` (verified length 86 lines, 3301 bytes).
- Classes: `DeepNeuralFaceDetector` L21-86 (bases: IVisionDetector, 3 methods).
- Owned state: instance attributes `DeepNeuralFaceDetector.model_path` L30, `DeepNeuralFaceDetector._detector` L31, `DeepNeuralFaceDetector._initialized` L32
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x2 (e.g. `DeepNeuralFaceDetector.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `DeepNeuralFaceDetector.__init__`); `systems/perception/pipeline/face_detector.py` x1 (e.g. `DeepNeuralFaceDetector._ensure_initialized`).

Outgoing callees/channels: `CALL DeepNeuralFaceDetector._ensure_initialized` x1; `CALL DetectedObject` x1; `CALL BoundingBox` x1.

Evidence lines: `systems/perception/pipeline/face_detector.py:63 -> systems/perception/pipeline/face_detector.py:DeepNeuralFaceDetector._ensure_initialized`, `systems/perception/pipeline/face_detector.py:78 -> models/cycle_models.py:DetectedObject`, `systems/perception/pipeline/face_detector.py:81 -> models/cycle_models.py:BoundingBox`.

```mermaid
flowchart LR
  nDeepNeuralFaceDetector["DeepNeuralFaceDetector (L21-86)"]
  nDeepNeuralFaceDetector_detect_elements -.->|"_ensure_initialized"| t_nDeepNeuralFaceDetectorDeepNeuralFaceDetector__ensure_initial["DeepNeuralFaceDetector._ensure_initialized @systems/perception/pipeline/face_detector.py"]
  nDeepNeuralFaceDetector_detect_elements -.->|"DetectedObject"| t_nDetectedObjectDetectedObject["DetectedObject @models/cycle_models.py"]
  nDeepNeuralFaceDetector_detect_elements -.->|"BoundingBox"| t_nBoundingBoxBoundingBox["BoundingBox @models/cycle_models.py"]
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_face_detector_py
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_face_detector_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_face_detector_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_face_detector_py
  i_nDeepNeuralFaceDetector_detect_elementssystems_perception_pip["DeepNeuralFaceDetector.detect_elements"] --> nsystems_perception_pipeline_face_detector_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DeepNeuralFaceDetector.detect_elements` L63 -> `DeepNeuralFaceDetector._ensure_initialized` [CALL/CONDITIONAL]
1. `DeepNeuralFaceDetector.detect_elements` L78 -> `DetectedObject` [CALL/CONDITIONAL]
1. `DeepNeuralFaceDetector.detect_elements` L81 -> `BoundingBox` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 48, 85)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *face_detector.py — SOTA Deep Neural Face Detector for Ultron Perception Pipeline  Responsibilities:   1*.
- [INFERRED] Class-level contract: *SOTA Deep Neural Face Detector using YuNet ONNX model. Conforms to IVisionDetector interface with strict latency budget and safe fallbacks.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/perception/pipeline/face_detector.py:48, 85 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/perception/pipeline/face_detector.py:48 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: MODEL_WEIGHTS(x2 @ 5,29); BROAD_EXCEPT(x2 @ 48,85); SWALLOWED_RETURN_DEFAULT(x1 @ 48).
- Dead callables in this file: `DeepNeuralFaceDetector.detect_elements` L51.
- 3 conditional wire(s) fire only under feature/config guards: DeepNeuralFaceDetector._ensure_initialized, DetectedObject, BoundingBox.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/perception/pipeline/fusion.py`

### Q1. WHAT IS IT?

- Path: `systems/perception/pipeline/fusion.py:1-161` (verified length 161 lines, 7229 bytes).
- Classes: `SensorFusion` L13-161 (bases: ISensorFusion, 2 methods).
- Owned state: instance attributes `SensorFusion._config` L20, `SensorFusion._sliding_window_threshold` L33
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x2 (e.g. `SensorFusion.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `SensorFusion.__init__`).

Outgoing callees/channels: `CALL SensorTimeSync` x2; `CALL SensorMetadata` x1; `CALL SensorReading` x1; `CALL PerceptionFrame` x1.

Evidence lines: `systems/perception/pipeline/fusion.py:56 -> models/cycle_models.py:SensorTimeSync`, `systems/perception/pipeline/fusion.py:109 -> models/cycle_models.py:SensorTimeSync`, `systems/perception/pipeline/fusion.py:123 -> models/cycle_models.py:SensorMetadata`, `systems/perception/pipeline/fusion.py:141 -> models/cycle_models.py:SensorReading`, `systems/perception/pipeline/fusion.py:155 -> models/cycle_models.py:PerceptionFrame`.

```mermaid
flowchart LR
  nSensorFusion["SensorFusion (L13-161)"]
  nSensorFusion_fuse_readings -->|"SensorTimeSync"| t_nSensorTimeSyncSensorTimeSync["SensorTimeSync @models/cycle_models.py"]
  nSensorFusion_fuse_readings -->|"SensorMetadata"| t_nSensorMetadataSensorMetadata["SensorMetadata @models/cycle_models.py"]
  nSensorFusion_fuse_readings -->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  nSensorFusion_fuse_readings -->|"PerceptionFrame"| t_nPerceptionFramePerceptionFrame["PerceptionFrame @models/cycle_models.py"]
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_fusion_py
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_fusion_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_fusion_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_fusion_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SensorFusion.fuse_readings` L56 -> `SensorTimeSync` [CALL/LIVE_WIRED]
1. `SensorFusion.fuse_readings` L109 -> `SensorTimeSync` [CALL/LIVE_WIRED]
1. `SensorFusion.fuse_readings` L123 -> `SensorMetadata` [CALL/LIVE_WIRED]
1. `SensorFusion.fuse_readings` L141 -> `SensorReading` [CALL/LIVE_WIRED]
1. `SensorFusion.fuse_readings` L155 -> `PerceptionFrame` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Combines sensory feeds using a deterministic sliding window. Calculates dynamic trust scores, tags stale packets, and aggregates health.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SensorFusion.fuse_readings` L38.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/perception/pipeline/vision.py`

### Q1. WHAT IS IT?

- Path: `systems/perception/pipeline/vision.py:1-184` (verified length 184 lines, 7644 bytes).
- Classes: `DetectionResult` L15-20 (bases: object, 0 methods); `OCRResult` L24-29 (bases: object, 0 methods); `VisionPipeline` L32-184 (bases: object, 2 methods).
- Owned state: instance attributes `VisionPipeline.registry` L44, `VisionPipeline.fallback_cooldown_frames` L45, `VisionPipeline.face_recognition_enabled` L46, `VisionPipeline.face_latency_budget_ms` L47, `VisionPipeline.last_yolo_latency` L48, `VisionPipeline.last_ocr_latency` L49, `VisionPipeline.last_face_latency` L50, `VisionPipeline.yolo_violations` L51, `VisionPipeline.ocr_violations` L52, `VisionPipeline.face_violations` L53, `VisionPipeline.yolo_fallback` L54, `VisionPipeline.ocr_fallback` L55 (+4 more)
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x2 (e.g. `VisionPipeline.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x2 (e.g. `VisionPipeline.__init__`); `systems/perception/pipeline/builder.py` x1 (e.g. `VisionPipeline.process_frame`).

Outgoing callees/channels: `CALL IDetectorRegistry.get_detector` x3; `CALL BoundingBox` x1.

Evidence lines: `systems/perception/pipeline/vision.py:78 -> interfaces/system_interfaces.py:IDetectorRegistry.get_detector`, `systems/perception/pipeline/vision.py:106 -> interfaces/system_interfaces.py:IDetectorRegistry.get_detector`, `systems/perception/pipeline/vision.py:118 -> models/cycle_models.py:BoundingBox`, `systems/perception/pipeline/vision.py:141 -> interfaces/system_interfaces.py:IDetectorRegistry.get_detector`.

```mermaid
flowchart LR
  nDetectionResult["DetectionResult (L15-20)"]
  nOCRResult["OCRResult (L24-29)"]
  nVisionPipeline["VisionPipeline (L32-184)"]
  nVisionPipeline_process_frame -->|"get_detector"| t_nIDetectorRegistryIDetectorRegistry_get_detector["IDetectorRegistry.get_detector @interfaces/system_interfaces.py"]
  nVisionPipeline_process_frame -.->|"BoundingBox"| t_nBoundingBoxBoundingBox["BoundingBox @models/cycle_models.py"]
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_vision_py
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_vision_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_vision_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_pipeline_vision_py
  i_nSceneBuilder_construct_scenesystems_perception_pipeline_buil["SceneBuilder.construct_scene"] --> nsystems_perception_pipeline_vision_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `VisionPipeline.process_frame` L78 -> `IDetectorRegistry.get_detector` [CALL/LIVE_WIRED]
1. `VisionPipeline.process_frame` L106 -> `IDetectorRegistry.get_detector` [CALL/LIVE_WIRED]
1. `VisionPipeline.process_frame` L118 -> `BoundingBox` [CALL/CONDITIONAL]
1. `VisionPipeline.process_frame` L141 -> `IDetectorRegistry.get_detector` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 84, 121, 149)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Decoupled Vision Ingest & Extraction pipeline. Utilizes a dynamic DetectorRegistry instead of hardcoded detector dependencies.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/perception/pipeline/vision.py:84, 121, 149 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 84,121,149).
- 2 conditional wire(s) fire only under feature/config guards: BoundingBox, IDetectorRegistry.get_detector.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/perception/system.py`

### Q1. WHAT IS IT?

- Path: `systems/perception/system.py:1-1048` (verified length 1048 lines, 49666 bytes).
- Classes: `ClockProvider` L36-39 (bases: IClockProvider, 1 methods); `SensorRegistry` L42-65 (bases: ISensorRegistry, 5 methods); `DetectorRegistry` L68-86 (bases: IDetectorRegistry, 4 methods); `SensorEventBus` L89-128 (bases: ISensorEventBus, 5 methods); `PerceptionSessionRecorder` L131-206 (bases: IPerceptionSessionRecorder, 4 methods); `ResourceManager` L209-249 (bases: IResourceManager, 5 methods); `PerceptionSystem` L252-1048 (bases: IPerceptionSystem, 23 methods).
- Owned state: instance attributes `SensorRegistry._sensors` L45, `SensorRegistry._lock` L46, `DetectorRegistry._detectors` L71, `DetectorRegistry._lock` L72, `SensorEventBus._subscriptions` L92, `SensorEventBus._lock` L93, `PerceptionSessionRecorder._file` L134, `PerceptionSessionRecorder._lock` L135, `ResourceManager._resources` L212, `ResourceManager._lock` L213, `PerceptionSystem._config` L267, `PerceptionSystem._fusion_engine` L268 (+29 more)
- Concurrency evidence: SLEEP
- In-edges: 45, out-edges: 67.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/perception/system.py` x35 (e.g. `PerceptionSessionRecorder.stop_recording`); `systems/brain_builder.py` x5 (e.g. `DetectorRegistry.__init__`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x5 (e.g. `DetectorRegistry.__init__`).

Outgoing callees/channels: `CALL IClockProvider.monotonic_time` x8; `CALL PerceptionSystem._transition_to` x4; `CALL SensorRegistry.get_all_sensors` x4; `CALL SensorRegistry.get_sensor` x3; `CALL ResourceManager.release` x2; `CALL ResourceManager.acquire` x2; `CALL PerceptionSystem._setup_sensor_stream` x2; `CALL PerceptionSystem._negotiate_sensor_capability` x2; `CALL InvalidSensorStateError` x2; `CALL PerceptionSessionRecorder.stop_recording` x1; `CALL ResourceManager._cleanup` x1; `CALL SensorEventBus.__init__` x1.

Evidence lines: `systems/perception/system.py:140 -> systems/perception/system.py:PerceptionSessionRecorder.stop_recording`, `systems/perception/system.py:225 -> systems/perception/system.py:ResourceManager._cleanup`, `systems/perception/system.py:232 -> systems/perception/system.py:ResourceManager.release`, `systems/perception/system.py:271 -> systems/perception/system.py:SensorEventBus.__init__`, `systems/perception/system.py:272 -> systems/perception/system.py:PerceptionSessionRecorder.__init__`, `systems/perception/system.py:275 -> systems/perception/system.py:SensorRegistry.__init__`, `systems/perception/system.py:276 -> systems/perception/system.py:DetectorRegistry.__init__`, `systems/perception/system.py:277 -> systems/perception/system.py:ResourceManager.__init__`.

```mermaid
flowchart LR
  nClockProvider["ClockProvider (L36-39)"]
  nSensorRegistry["SensorRegistry (L42-65)"]
  nDetectorRegistry["DetectorRegistry (L68-86)"]
  nSensorEventBus["SensorEventBus (L89-128)"]
  nPerceptionSessionRecorder["PerceptionSessionRecorder (L131-206)"]
  nResourceManager["ResourceManager (L209-249)"]
  nPerceptionSystem["PerceptionSystem (L252-1048)"]
  nPerceptionSessionRecorder_start_recording -->|"stop_recording"| t_nPerceptionSessionRecorderPerceptionSessionRecorder_stop_reco["PerceptionSessionRecorder.stop_recording @systems/perception/system.py"]
  nResourceManager_release -->|"_cleanup"| t_nResourceManagerResourceManager__cleanup["ResourceManager._cleanup @systems/perception/system.py"]
  nResourceManager_release_all -->|"release"| t_nResourceManagerResourceManager_release["ResourceManager.release @systems/perception/system.py"]
  nPerceptionSystem___init__ -->|"__init__"| t_nSensorEventBusSensorEventBus___init__["SensorEventBus.__init__ @systems/perception/system.py"]
  nPerceptionSystem___init__ -->|"__init__"| t_nPerceptionSessionRecorderPerceptionSessionRecorder___init__["PerceptionSessionRecorder.__init__ @systems/perception/system.py"]
  nPerceptionSystem___init__ -->|"__init__"| t_nSensorRegistrySensorRegistry___init__["SensorRegistry.__init__ @systems/perception/system.py"]
  nPerceptionSystem___init__ -->|"__init__"| t_nDetectorRegistryDetectorRegistry___init__["DetectorRegistry.__init__ @systems/perception/system.py"]
  nPerceptionSystem___init__ -->|"__init__"| t_nResourceManagerResourceManager___init__["ResourceManager.__init__ @systems/perception/system.py"]
  nPerceptionSystem__transition_to -->|"InvalidLifecycleTransitionError"| t_nInvalidLifecycleTransitionErrorInvalidLifecycleTransitionErr["InvalidLifecycleTransitionError @interfaces/system_interfaces.py"]
  nPerceptionSystem_initialize -->|"_transition_to"| t_nPerceptionSystemPerceptionSystem__transition_to["PerceptionSystem._transition_to @systems/perception/system.py"]
  nPerceptionSystem_initialize -->|"acquire"| t_nResourceManagerResourceManager_acquire["ResourceManager.acquire @systems/perception/system.py"]
  nPerceptionSystem_initialize -->|"_negotiate_and_warmup"| t_nPerceptionSystemPerceptionSystem__negotiate_and_warmup["PerceptionSystem._negotiate_and_warmup @systems/perception/system.py"]
  nPerceptionSystem_initialize -->|"get_all_sensors"| t_nSensorRegistrySensorRegistry_get_all_sensors["SensorRegistry.get_all_sensors @systems/perception/system.py"]
  nPerceptionSystem_initialize -->|"_setup_sensor_stream"| t_nPerceptionSystemPerceptionSystem__setup_sensor_stream["PerceptionSystem._setup_sensor_stream @systems/perception/system.py"]
  nPerceptionSystem_initialize -->|"THREAD_START"| t_nThreadThread_start[["Thread.start"]]
  nPerceptionSystem_shutdown -->|"_transition_to"| t_nPerceptionSystemPerceptionSystem__transition_to["PerceptionSystem._transition_to @systems/perception/system.py"]
  nPerceptionSystem_shutdown -->|"stop_recording"| t_nIPerceptionSessionRecorderIPerceptionSessionRecorder_stop_re["IPerceptionSessionRecorder.stop_recording @interfaces/system_interfaces.py"]
  nPerceptionSystem_shutdown -->|"release_all"| t_nResourceManagerResourceManager_release_all["ResourceManager.release_all @systems/perception/system.py"]
  nPerceptionSystem_reset -->|"shutdown"| t_nPerceptionSystemPerceptionSystem_shutdown["PerceptionSystem.shutdown @systems/perception/system.py"]
  nPerceptionSystem_reset -->|"initialize"| t_nPerceptionSystemPerceptionSystem_initialize["PerceptionSystem.initialize @systems/perception/system.py"]
  nPerceptionSystem_register_sensor -->|"register"| t_nSensorRegistrySensorRegistry_register["SensorRegistry.register @systems/perception/system.py"]
  nPerceptionSystem_register_sensor -->|"_negotiate_sensor_capability"| t_nPerceptionSystemPerceptionSystem__negotiate_sensor_capabilit["PerceptionSystem._negotiate_sensor_capability @systems/perception/system.py"]
  nPerceptionSystem_register_sensor -->|"_setup_sensor_stream"| t_nPerceptionSystemPerceptionSystem__setup_sensor_stream["PerceptionSystem._setup_sensor_stream @systems/perception/system.py"]
  nPerceptionSystem_unregister_sensor -->|"get_sensor"| t_nSensorRegistrySensorRegistry_get_sensor["SensorRegistry.get_sensor @systems/perception/system.py"]
  nPerceptionSystem_unregister_sensor -->|"unsubscribe"| t_nISensorEventBusISensorEventBus_unsubscribe["ISensorEventBus.unsubscribe @interfaces/system_interfaces.py"]
  nPerceptionSystem_unregister_sensor -->|"release"| t_nResourceManagerResourceManager_release["ResourceManager.release @systems/perception/system.py"]
  nPerceptionSystem_unregister_sensor -->|"unregister"| t_nSensorRegistrySensorRegistry_unregister["SensorRegistry.unregister @systems/perception/system.py"]
  nPerceptionSystem_perceive -->|"InvalidSensorStateError"| t_nInvalidSensorStateErrorInvalidSensorStateError["InvalidSensorStateError @systems/perception/exceptions.py"]
  nPerceptionSystem_perceive -->|"monotonic_time"| t_nIClockProviderIClockProvider_monotonic_time["IClockProvider.monotonic_time @interfaces/system_interfaces.py"]
  nPerceptionSystem_perceive -->|"PerceptionContext"| t_nPerceptionContextPerceptionContext["PerceptionContext @models/cycle_models.py"]
  nPerceptionSystem_perceive -->|"_ingest_synchronous_readings"| t_nPerceptionSystemPerceptionSystem__ingest_synchronous_reading["PerceptionSystem._ingest_synchronous_readings @systems/perception/system.py"]
  nPerceptionSystem_perceive -.->|"fuse_readings"| t_nISensorFusionISensorFusion_fuse_readings["ISensorFusion.fuse_readings @interfaces/system_interfaces.py"]
  nPerceptionSystem_perceive -.->|"FusionError"| t_nFusionErrorFusionError["FusionError @systems/perception/exceptions.py"]
  nPerceptionSystem_perceive -.->|"construct_scene"| t_nISceneBuilderISceneBuilder_construct_scene["ISceneBuilder.construct_scene @interfaces/system_interfaces.py"]
  nPerceptionSystem_perceive -.->|"SceneBuildError"| t_nSceneBuildErrorSceneBuildError["SceneBuildError @systems/perception/exceptions.py"]
  nPerceptionSystem_perceive -->|"record_cycle"| t_nIPerceptionSessionRecorderIPerceptionSessionRecorder_record_["IPerceptionSessionRecorder.record_cycle @interfaces/system_interfaces.py"]
  nPerceptionSystem_perceive -.->|"get_sensor"| t_nSensorRegistrySensorRegistry_get_sensor["SensorRegistry.get_sensor @systems/perception/system.py"]
  nPerceptionSystem_perceive -->|"PerceivedReality"| t_nPerceivedRealityPerceivedReality["PerceivedReality @models/cycle_models.py"]
  nPerceptionSystem_understand -->|"InvalidSensorStateError"| t_nInvalidSensorStateErrorInvalidSensorStateError["InvalidSensorStateError @systems/perception/exceptions.py"]
  nPerceptionSystem_understand -->|"RelationNode"| t_nRelationNodeRelationNode["RelationNode @models/knowledge_rep.py"]
  nPerceptionSystem_understand -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nPerceptionSystem_understand -->|"UnderstandingResult"| t_nUnderstandingResultUnderstandingResult["UnderstandingResult @models/cycle_models.py"]
  nPerceptionSystem_get_health_status -->|"get_health_snapshot"| t_nPerceptionSystemPerceptionSystem_get_health_snapshot["PerceptionSystem.get_health_snapshot @systems/perception/system.py"]
  nPerceptionSystem_get_health_status -.->|"get_rss_bytes"| t_nRSSMemoryEstimatorRSSMemoryEstimator_get_rss_bytes["RSSMemoryEstimator.get_rss_bytes @systems/common/resource_estimators.py"]
  nPerceptionSystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nPerceptionSystem_get_health_snapshot -->|"get_all_sensors"| t_nSensorRegistrySensorRegistry_get_all_sensors["SensorRegistry.get_all_sensors @systems/perception/system.py"]
  nPerceptionSystem__negotiate_and_warmup -->|"get_all_sensors"| t_nSensorRegistrySensorRegistry_get_all_sensors["SensorRegistry.get_all_sensors @systems/perception/system.py"]
  nPerceptionSystem__negotiate_and_warmup -->|"_negotiate_sensor_capability"| t_nPerceptionSystemPerceptionSystem__negotiate_sensor_capabilit["PerceptionSystem._negotiate_sensor_capability @systems/perception/system.py"]
  nPerceptionSystem__setup_sensor_stream -->|"subscribe"| t_nISensorEventBusISensorEventBus_subscribe["ISensorEventBus.subscribe @interfaces/system_interfaces.py"]
  nPerceptionSystem__setup_sensor_stream -->|"initialize"| t_nISensorAdapterISensorAdapter_initialize["ISensorAdapter.initialize @interfaces/system_interfaces.py"]
  nPerceptionSystem_capture_loop -->|"monotonic_time"| t_nIClockProviderIClockProvider_monotonic_time["IClockProvider.monotonic_time @interfaces/system_interfaces.py"]
  nPerceptionSystem_capture_loop -.->|"capture"| t_nISensorAdapterISensorAdapter_capture["ISensorAdapter.capture @interfaces/system_interfaces.py"]
  nPerceptionSystem_capture_loop -.->|"publish"| t_nISensorEventBusISensorEventBus_publish["ISensorEventBus.publish @interfaces/system_interfaces.py"]
  nManagedSensorLoop_shutdown -->|"shutdown"| t_nISensorAdapterISensorAdapter_shutdown["ISensorAdapter.shutdown @interfaces/system_interfaces.py"]
  nPerceptionSystem__setup_sensor_stream -->|"acquire"| t_nResourceManagerResourceManager_acquire["ResourceManager.acquire @systems/perception/system.py"]
  nPerceptionSystem__ingest_synchronous_readings -->|"SensorReading"| t_nSensorReadingSensorReading["SensorReading @models/cycle_models.py"]
  nPerceptionSystem__ingest_synchronous_readings -->|"get_sensor"| t_nSensorRegistrySensorRegistry_get_sensor["SensorRegistry.get_sensor @systems/perception/system.py"]
  nPerceptionSystem__check_sensor_health -->|"get_all_sensors"| t_nSensorRegistrySensorRegistry_get_all_sensors["SensorRegistry.get_all_sensors @systems/perception/system.py"]
  nPerceptionSystem__run_heartbeat_loop -->|"_check_sensor_health"| t_nPerceptionSystemPerceptionSystem__check_sensor_health["PerceptionSystem._check_sensor_health @systems/perception/system.py"]
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nSubsystemResolver_get_perception_systemsystems_brain_builder["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nSubsystemResolver_get_perception_systemsystems_language_back["SubsystemResolver.get_perception_system"] --> nsystems_perception_system_py
  i_nPerceptionSessionRecorder_start_recordingsystems_perception_["PerceptionSessionRecorder.start_recording"] --> nsystems_perception_system_py
  i_nResourceManager_releasesystems_perception_system_py_225____s["ResourceManager.release"] --> nsystems_perception_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PerceptionSessionRecorder.start_recording` L140 -> `PerceptionSessionRecorder.stop_recording` [CALL/LIVE_WIRED]
1. `ResourceManager.release` L225 -> `ResourceManager._cleanup` [CALL/LIVE_WIRED]
1. `ResourceManager.release_all` L232 -> `ResourceManager.release` [CALL/LIVE_WIRED]
1. `PerceptionSystem.__init__` L271 -> `SensorEventBus.__init__` [CALL/LIVE_WIRED]
1. `PerceptionSystem.__init__` L272 -> `PerceptionSessionRecorder.__init__` [CALL/LIVE_WIRED]
1. `PerceptionSystem.__init__` L275 -> `SensorRegistry.__init__` [CALL/LIVE_WIRED]
1. `PerceptionSystem.__init__` L276 -> `DetectorRegistry.__init__` [CALL/LIVE_WIRED]
1. `PerceptionSystem.__init__` L277 -> `ResourceManager.__init__` [CALL/LIVE_WIRED]
1. `PerceptionSystem._transition_to` L344 -> `InvalidLifecycleTransitionError` [CALL/LIVE_WIRED]
1. `PerceptionSystem.initialize` L349 -> `PerceptionSystem._transition_to` [CALL/LIVE_WIRED]
1. `PerceptionSystem.initialize` L356 -> `ResourceManager.acquire` [CALL/LIVE_WIRED]
1. `PerceptionSystem.initialize` L365 -> `PerceptionSystem._negotiate_and_warmup` [CALL/LIVE_WIRED]
1. `PerceptionSystem.initialize` L368 -> `SensorRegistry.get_all_sensors` [CALL/LIVE_WIRED]
1. `PerceptionSystem.initialize` L370 -> `PerceptionSystem._setup_sensor_stream` [CALL/LIVE_WIRED]

Error path: 20 handler(s) degrade silently (lines 104, 119, 198, 248, 430, 497, 548, 568, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Provides monotonic timestamps to shield the fusion engine from NTP shifts.*.
- [INFERRED] The file is a systems module wired through 32 in-scope import(s).
- [INFERRED] Its 20 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 67 verified out-edge(s) and 45 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: raw measurement envelopes with calibration, versus confidence floats assigned inside organs.
- Canon anchor: Laws 1, 2, 15, 18 (perception as measurement, calibration) (`03 §5 metacognition; 05 §2.2`).
- Violations found in this file:
- **BROAD_EXCEPT x14** at systems/perception/system.py:104, 198, 248, 430, 548, 568 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x6** at systems/perception/system.py:119, 430, 497, 857, 880, 880 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SHELL_TRUE x2** at systems/perception/system.py:845, 852 — executes through a shell, so payload becomes interpreted text (05 §3.2 (periphery must not interpret meaning))
- **SLEEP x1** at systems/perception/system.py:808 — blocks the calling thread with sleep (05 §3.4 (non-blocking isolation))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x14 @ 104,198,248,430,548,568,750,754,819,857,848,900,900,1034); SILENT_EXCEPT_PASS(x6 @ 119,430,497,857,880,880); SHELL_TRUE(x2 @ 845,852); SLEEP(x1 @ 808).
- Dead callables in this file: `ClockProvider.monotonic_time` L38, `DetectorRegistry.unregister_detector` L79, `DetectorRegistry.get_detector` L84, `SensorEventBus.publish` L95, `SensorEventBus.subscribe` L107, `SensorEventBus.unsubscribe` L114, `SensorEventBus.clear` L125, `PerceptionSessionRecorder.start_recording` L137, `PerceptionSessionRecorder.record_cycle` L148, `PerceptionSystem.name` L316.
- 8 conditional wire(s) fire only under feature/config guards: ISensorFusion.fuse_readings, FusionError, ISceneBuilder.construct_scene, SceneBuildError, SensorRegistry.get_sensor.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 22 dead callable(s) sit inside an otherwise live module.

