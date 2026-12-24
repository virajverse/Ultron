# Slice `s08_systems_language_learning` — Language + Learning

**Files in slice:** 109 | **Lines:** 20008 | **Verified edges:** 1306 | **Dead callables:** 280

**Canon anchor:** Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) — `03 §4 learning; 04 §5 language boundary`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/language/__init__.py` | 5 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/language/backup/brain_builder_pre_root_cause_fix.py` | 317 | 2 | 0 | 88 | 14 | 9 | AST_FULL_SCAN |
| 3 | `systems/language/backup/factory_pre_task001_1792522000.py` | 198 | 1 | 0 | 93 | 0 | 9 | AST_FULL_SCAN |
| 4 | `systems/language/backup/system_pre_root_cause_fix.py` | 1043 | 2 | 0 | 64 | 5 | 19 | AST_FULL_SCAN |
| 5 | `systems/language/backup/system_pre_task001_1792522000.py` | 1072 | 2 | 0 | 64 | 0 | 19 | AST_FULL_SCAN |
| 6 | `systems/language/budget/manager.py` | 32 | 1 | 0 | 1 | 5 | 0 | AST_FULL_SCAN |
| 7 | `systems/language/config.py` | 31 | 2 | 0 | 0 | 10 | 0 | AST_FULL_SCAN |
| 8 | `systems/language/config_loader.py` | 44 | 1 | 0 | 2 | 0 | 0 | AST_FULL_SCAN |
| 9 | `systems/language/constants/metadata.py` | 22 | 0 | 0 | 0 | 0 | 1 | AST_FULL_SCAN |
| 10 | `systems/language/conversation/manager.py` | 35 | 1 | 0 | 6 | 6 | 0 | AST_FULL_SCAN |
| 11 | `systems/language/conversation/session.py` | 53 | 1 | 0 | 2 | 4 | 0 | AST_FULL_SCAN |
| 12 | `systems/language/exceptions.py` | 23 | 6 | 0 | 0 | 44 | 0 | AST_FULL_SCAN |
| 13 | `systems/language/factory.py` | 159 | 1 | 0 | 92 | 3 | 2 | AST_FULL_SCAN |
| 14 | `systems/language/foundation/__init__.py` | 145 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 15 | `systems/language/foundation/acquisition_models.py` | 298 | 9 | 0 | 0 | 33 | 0 | AST_FULL_SCAN |
| 16 | `systems/language/foundation/communication_policy_engine.py` | 276 | 1 | 0 | 8 | 8 | 0 | AST_FULL_SCAN |
| 17 | `systems/language/foundation/dialogue_continuity_engine.py` | 347 | 1 | 0 | 24 | 12 | 0 | AST_FULL_SCAN |
| 18 | `systems/language/foundation/dialogue_models.py` | 190 | 5 | 0 | 0 | 15 | 0 | AST_FULL_SCAN |
| 19 | `systems/language/foundation/grammar_engine.py` | 447 | 1 | 0 | 16 | 18 | 1 | AST_FULL_SCAN |
| 20 | `systems/language/foundation/grammar_models.py` | 388 | 17 | 0 | 0 | 26 | 0 | AST_FULL_SCAN |
| 21 | `systems/language/foundation/knowledge_acquisition_engine.py` | 515 | 1 | 0 | 33 | 28 | 3 | AST_FULL_SCAN |
| 22 | `systems/language/foundation/language_realizer.py` | 416 | 1 | 0 | 25 | 25 | 2 | AST_FULL_SCAN |
| 23 | `systems/language/foundation/lexical_models.py` | 229 | 6 | 0 | 0 | 18 | 0 | AST_FULL_SCAN |
| 24 | `systems/language/foundation/lexical_store.py` | 577 | 2 | 0 | 33 | 111 | 0 | AST_FULL_SCAN |
| 25 | `systems/language/foundation/meaning_models.py` | 159 | 4 | 0 | 0 | 40 | 0 | AST_FULL_SCAN |
| 26 | `systems/language/foundation/morphology_engine.py` | 341 | 1 | 0 | 14 | 28 | 5 | AST_FULL_SCAN |
| 27 | `systems/language/foundation/policy_models.py` | 185 | 4 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 28 | `systems/language/foundation/realization_models.py` | 155 | 4 | 0 | 0 | 17 | 0 | AST_FULL_SCAN |
| 29 | `systems/language/grounding/__init__.py` | 8 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 30 | `systems/language/grounding/grounding_bridge.py` | 666 | 1 | 0 | 26 | 35 | 11 | AST_FULL_SCAN |
| 31 | `systems/language/health/monitor.py` | 46 | 1 | 0 | 1 | 4 | 2 | AST_FULL_SCAN |
| 32 | `systems/language/history/backend.py` | 142 | 1 | 0 | 11 | 5 | 4 | AST_FULL_SCAN |
| 33 | `systems/language/hooks/registry.py` | 35 | 1 | 0 | 0 | 4 | 2 | AST_FULL_SCAN |
| 34 | `systems/language/interfaces.py` | 125 | 19 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 35 | `systems/language/models.py` | 492 | 31 | 0 | 0 | 125 | 0 | AST_FULL_SCAN |
| 36 | `systems/language/pipeline/clarification.py` | 92 | 1 | 0 | 8 | 5 | 0 | AST_FULL_SCAN |
| 37 | `systems/language/pipeline/fast_semantic_model.py` | 185 | 1 | 0 | 10 | 13 | 9 | AST_FULL_SCAN |
| 38 | `systems/language/pipeline/formatter.py` | 37 | 1 | 0 | 1 | 2 | 2 | AST_FULL_SCAN |
| 39 | `systems/language/pipeline/grounding.py` | 83 | 1 | 0 | 6 | 5 | 0 | AST_FULL_SCAN |
| 40 | `systems/language/pipeline/ingestion.py` | 16 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 41 | `systems/language/pipeline/intent_engine.py` | 703 | 1 | 1 | 73 | 26 | 4 | AST_FULL_SCAN |
| 42 | `systems/language/pipeline/parser.py` | 155 | 2 | 0 | 24 | 8 | 0 | AST_FULL_SCAN |
| 43 | `systems/language/pipeline/planner.py` | 53 | 1 | 0 | 1 | 2 | 0 | AST_FULL_SCAN |
| 44 | `systems/language/pipeline/reference_resolver.py` | 330 | 1 | 0 | 22 | 26 | 2 | AST_FULL_SCAN |
| 45 | `systems/language/pipeline/response_validator.py` | 36 | 1 | 0 | 0 | 2 | 2 | AST_FULL_SCAN |
| 46 | `systems/language/pipeline/safety.py` | 11 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 47 | `systems/language/pipeline/semantic_interpreter.py` | 316 | 1 | 3 | 46 | 48 | 0 | AST_FULL_SCAN |
| 48 | `systems/language/prompts/compositor.py` | 72 | 1 | 0 | 3 | 4 | 3 | AST_FULL_SCAN |
| 49 | `systems/language/prompts/manager.py` | 40 | 1 | 0 | 2 | 6 | 0 | AST_FULL_SCAN |
| 50 | `systems/language/providers/reasoning.py` | 267 | 1 | 0 | 9 | 6 | 4 | AST_FULL_SCAN |
| 51 | `systems/language/providers/translation.py` | 100 | 1 | 0 | 8 | 5 | 2 | AST_FULL_SCAN |
| 52 | `systems/language/registry.py` | 212 | 2 | 0 | 13 | 81 | 12 | AST_FULL_SCAN |
| 53 | `systems/language/replay/manager.py` | 15 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 54 | `systems/language/serialization/__init__.py` | 3 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 55 | `systems/language/serialization/deserializer.py` | 669 | 1 | 0 | 78 | 16 | 13 | AST_FULL_SCAN |
| 56 | `systems/language/serialization/migration.py` | 10 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 57 | `systems/language/serialization/serializer.py` | 523 | 1 | 0 | 16 | 16 | 0 | AST_FULL_SCAN |
| 58 | `systems/language/statistics/tracker.py` | 29 | 1 | 0 | 1 | 4 | 0 | AST_FULL_SCAN |
| 59 | `systems/language/system.py` | 1612 | 2 | 0 | 121 | 32 | 40 | AST_FULL_SCAN |
| 60 | `systems/language/validation/acquisition_validator.py` | 153 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 61 | `systems/language/validation/dialogue_validator.py` | 91 | 1 | 0 | 2 | 2 | 0 | AST_FULL_SCAN |
| 62 | `systems/language/validation/grammar_validator.py` | 160 | 1 | 0 | 4 | 4 | 0 | AST_FULL_SCAN |
| 63 | `systems/language/validation/lexical_validator.py` | 173 | 1 | 0 | 3 | 3 | 0 | AST_FULL_SCAN |
| 64 | `systems/language/validation/meaning_validator.py` | 149 | 1 | 0 | 1 | 1 | 0 | AST_FULL_SCAN |
| 65 | `systems/language/validation/policy_validator.py` | 97 | 1 | 0 | 1 | 1 | 0 | AST_FULL_SCAN |
| 66 | `systems/language/validation/prompt_validator.py` | 13 | 1 | 0 | 0 | 4 | 0 | AST_FULL_SCAN |
| 67 | `systems/language/validation/provider_validator.py` | 10 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 68 | `systems/language/validation/realization_validator.py` | 95 | 1 | 0 | 2 | 2 | 0 | AST_FULL_SCAN |
| 69 | `systems/language/validation/schema_validator.py` | 11 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 70 | `systems/language/validation/session_validator.py` | 15 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 71 | `systems/learning/__init__.py` | 15 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 72 | `systems/learning/adapter.py` | 66 | 1 | 0 | 4 | 1 | 0 | AST_FULL_SCAN |
| 73 | `systems/learning/analysis/experience.py` | 45 | 1 | 0 | 2 | 1 | 0 | AST_FULL_SCAN |
| 74 | `systems/learning/analysis/outcome_comparator.py` | 24 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 75 | `systems/learning/analysis/prediction_error.py` | 21 | 1 | 0 | 0 | 1 | 2 | AST_FULL_SCAN |
| 76 | `systems/learning/analysis/reward_analyzer.py` | 22 | 1 | 0 | 0 | 1 | 2 | AST_FULL_SCAN |
| 77 | `systems/learning/budget/budget_manager.py` | 61 | 1 | 0 | 4 | 4 | 2 | AST_FULL_SCAN |
| 78 | `systems/learning/budget/estimator.py` | 39 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 79 | `systems/learning/config.py` | 41 | 1 | 0 | 1 | 3 | 0 | AST_FULL_SCAN |
| 80 | `systems/learning/config_builder.py` | 57 | 1 | 0 | 2 | 3 | 0 | AST_FULL_SCAN |
| 81 | `systems/learning/config_loader.py` | 45 | 1 | 0 | 3 | 0 | 0 | AST_FULL_SCAN |
| 82 | `systems/learning/context.py` | 8 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 83 | `systems/learning/dream_consolidation.py` | 341 | 1 | 0 | 15 | 15 | 6 | AST_FULL_SCAN |
| 84 | `systems/learning/exceptions.py` | 15 | 4 | 0 | 0 | 14 | 0 | AST_FULL_SCAN |
| 85 | `systems/learning/executors.py` | 214 | 5 | 0 | 5 | 7 | 7 | AST_FULL_SCAN |
| 86 | `systems/learning/factory.py` | 118 | 1 | 0 | 53 | 3 | 0 | AST_FULL_SCAN |
| 87 | `systems/learning/health/health_monitor.py` | 63 | 1 | 0 | 1 | 2 | 2 | AST_FULL_SCAN |
| 88 | `systems/learning/history/backends.py` | 270 | 4 | 0 | 24 | 12 | 11 | AST_FULL_SCAN |
| 89 | `systems/learning/history/history.py` | 39 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 90 | `systems/learning/hooks/hooks_registry.py` | 70 | 1 | 0 | 1 | 3 | 1 | AST_FULL_SCAN |
| 91 | `systems/learning/interfaces.py` | 106 | 8 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 92 | `systems/learning/learning_engines/concept_synthesis.py` | 150 | 1 | 0 | 4 | 4 | 1 | AST_FULL_SCAN |
| 93 | `systems/learning/learning_engines/knowledge_learning.py` | 212 | 2 | 0 | 9 | 7 | 0 | AST_FULL_SCAN |
| 94 | `systems/learning/learning_engines/pattern_extractor.py` | 26 | 1 | 0 | 1 | 1 | 0 | AST_FULL_SCAN |
| 95 | `systems/learning/learning_engines/policy_learning.py` | 202 | 2 | 0 | 5 | 2 | 2 | AST_FULL_SCAN |
| 96 | `systems/learning/learning_engines/skill_learning.py` | 243 | 2 | 0 | 9 | 3 | 0 | AST_FULL_SCAN |
| 97 | `systems/learning/metrics/metrics.py` | 25 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 98 | `systems/learning/metrics/telemetry.py` | 24 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 99 | `systems/learning/models.py` | 166 | 8 | 1 | 14 | 55 | 0 | AST_FULL_SCAN |
| 100 | `systems/learning/persistence/__init__.py` | 2 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 101 | `systems/learning/persistence/learning_store.py` | 297 | 1 | 0 | 30 | 15 | 4 | AST_FULL_SCAN |
| 102 | `systems/learning/proposals/proposal_generator.py` | 41 | 1 | 0 | 0 | 1 | 0 | AST_FULL_SCAN |
| 103 | `systems/learning/registry.py` | 99 | 2 | 0 | 6 | 28 | 0 | AST_FULL_SCAN |
| 104 | `systems/learning/serialization/deserializer.py` | 146 | 1 | 0 | 12 | 3 | 7 | AST_FULL_SCAN |
| 105 | `systems/learning/serialization/migration.py` | 32 | 1 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 106 | `systems/learning/serialization/serializer.py` | 36 | 1 | 1 | 0 | 3 | 0 | AST_FULL_SCAN |
| 107 | `systems/learning/statistics/statistics.py` | 35 | 1 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 108 | `systems/learning/system.py` | 771 | 1 | 0 | 37 | 9 | 12 | AST_FULL_SCAN |
| 109 | `systems/learning/validation/validators.py` | 69 | 1 | 0 | 10 | 1 | 0 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_COGNITION -.-> nSG_CONNECTOR
  nSG_COGNITION --> nSG_CONNECTOR
  nSG_COGNITION -.-> nSG_CONTRACTS
  nSG_COGNITION --> nSG_CONTRACTS
  nSG_COGNITION -.-> nSG_EXEC
  nSG_COGNITION --> nSG_EXEC
  nSG_COGNITION -.-> nSG_MEMORY_STORES
  nSG_COGNITION --> nSG_MEMORY_STORES
  nSG_COGNITION -.-> nSG_ROOT_BOOT
  nSG_COGNITION --> nSG_ROOT_BOOT
  nSG_COGNITION -.-> nSG_RUNTIME
```


---

## `systems/language/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/language/__init__.py:1-5` (verified length 5 lines, 274 bytes).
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

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/backup/brain_builder_pre_root_cause_fix.py`

### Q1. WHAT IS IT?

Module docstring: *==========================================================================  UNIVERSE #1 BRAIN — AUTHORITATIVE PRODUCTION BRAIN BUILDER & FACTORY =======================================================*

- Path: `systems/language/backup/brain_builder_pre_root_cause_fix.py:1-317` (verified length 317 lines, 14561 bytes).
- Classes: `SubsystemResolver` L18-131 (bases: object, 15 methods); `BrainBuilder` L133-317 (bases: object, 1 methods).
- Owned state: SQLite handle(s) ['default_ltm = os.path.join(os.path.dirname(__file__), "long_term_memory", "data", "ltm_memory.db")']
- Concurrency evidence: none detected
- In-edges: 14, out-edges: 88.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `SubsystemResolver.get_perception_system`); `systems/language/registry.py` x2 (e.g. `SubsystemResolver.get_perception_system`); `boot_manager.py` x1 (e.g. `BrainBuilder.build_brain`); `cli_chat.py` x1 (e.g. `BrainBuilder.build_brain`); `debug_goal.py` x1 (e.g. `BrainBuilder.build_brain`); `run_ultron.py` x1 (e.g. `BrainBuilder.build_brain`); `ultron_cli.py` x1 (e.g. `BrainBuilder.build_brain`); `test_executive_holistic_routing.py` x1 (e.g. `BrainBuilder.build_brain`); `test_executive_implicit_routing.py` x1 (e.g. `BrainBuilder.build_brain`); `test_language_strength.py` x1 (e.g. `BrainBuilder.build_brain`).

Outgoing callees/channels: `CALL Brain.register_system` x17; `CALL ActuatorManager.register_actuator` x2; `CALL PerceptionConfig` x1; `CALL SensorFusion.__init__` x1; `CALL SensorFusion` x1; `CALL DetectorRegistry.__init__` x1; `CALL DetectorRegistry` x1; `CALL DetectorRegistry.register_detector` x1; `CALL DeepNeuralFaceDetector.__init__` x1; `CALL DeepNeuralFaceDetector` x1; `CALL VisionPipeline.__init__` x1; `CALL VisionPipeline` x1.

Evidence lines: `systems/language/backup/brain_builder_pre_root_cause_fix.py:35 -> models/cycle_models.py:PerceptionConfig`, `systems/language/backup/brain_builder_pre_root_cause_fix.py:41 -> systems/perception/pipeline/fusion.py:SensorFusion.__init__`, `systems/language/backup/brain_builder_pre_root_cause_fix.py:41 -> systems/perception/pipeline/fusion.py:SensorFusion`, `systems/language/backup/brain_builder_pre_root_cause_fix.py:42 -> systems/perception/system.py:DetectorRegistry.__init__`, `systems/language/backup/brain_builder_pre_root_cause_fix.py:42 -> systems/perception/system.py:DetectorRegistry`, `systems/language/backup/brain_builder_pre_root_cause_fix.py:45 -> systems/perception/system.py:DetectorRegistry.register_detector`, `systems/language/backup/brain_builder_pre_root_cause_fix.py:45 -> systems/perception/pipeline/face_detector.py:DeepNeuralFaceDetector.__init__`, `systems/language/backup/brain_builder_pre_root_cause_fix.py:45 -> systems/perception/pipeline/face_detector.py:DeepNeuralFaceDetector`.

```mermaid
flowchart LR
  nSubsystemResolver["SubsystemResolver (L18-131)"]
  nBrainBuilder["BrainBuilder (L133-317)"]
  nSubsystemResolver_get_perception_system -->|"PerceptionConfig"| t_nPerceptionConfigPerceptionConfig["PerceptionConfig @models/cycle_models.py"]
  nSubsystemResolver_get_perception_system -->|"__init__"| t_nSensorFusionSensorFusion___init__["SensorFusion.__init__ @systems/perception/pipeline/fusion.py"]
  nSubsystemResolver_get_perception_system -->|"SensorFusion"| t_nSensorFusionSensorFusion["SensorFusion @systems/perception/pipeline/fusion.py"]
  nSubsystemResolver_get_perception_system -->|"__init__"| t_nDetectorRegistryDetectorRegistry___init__["DetectorRegistry.__init__ @systems/perception/system.py"]
  nSubsystemResolver_get_perception_system -->|"DetectorRegistry"| t_nDetectorRegistryDetectorRegistry["DetectorRegistry @systems/perception/system.py"]
  nSubsystemResolver_get_perception_system -.->|"register_detector"| t_nDetectorRegistryDetectorRegistry_register_detector["DetectorRegistry.register_detector @systems/perception/system.py"]
  nSubsystemResolver_get_perception_system -.->|"__init__"| t_nDeepNeuralFaceDetectorDeepNeuralFaceDetector___init__["DeepNeuralFaceDetector.__init__ @systems/perception/pipeline/face_detector.py"]
  nSubsystemResolver_get_perception_system -.->|"DeepNeuralFaceDetector"| t_nDeepNeuralFaceDetectorDeepNeuralFaceDetector["DeepNeuralFaceDetector @systems/perception/pipeline/face_detector.py"]
  nSubsystemResolver_get_perception_system -->|"__init__"| t_nVisionPipelineVisionPipeline___init__["VisionPipeline.__init__ @systems/perception/pipeline/vision.py"]
  nSubsystemResolver_get_perception_system -->|"VisionPipeline"| t_nVisionPipelineVisionPipeline["VisionPipeline @systems/perception/pipeline/vision.py"]
  nSubsystemResolver_get_perception_system -->|"__init__"| t_nAudioPipelineAudioPipeline___init__["AudioPipeline.__init__ @systems/perception/pipeline/audio.py"]
  nSubsystemResolver_get_perception_system -->|"AudioPipeline"| t_nAudioPipelineAudioPipeline["AudioPipeline @systems/perception/pipeline/audio.py"]
  nSubsystemResolver_get_perception_system -->|"__init__"| t_nSceneBuilderSceneBuilder___init__["SceneBuilder.__init__ @systems/perception/pipeline/builder.py"]
  nSubsystemResolver_get_perception_system -->|"SceneBuilder"| t_nSceneBuilderSceneBuilder["SceneBuilder @systems/perception/pipeline/builder.py"]
  nSubsystemResolver_get_perception_system -->|"__init__"| t_nPerceptionSystemPerceptionSystem___init__["PerceptionSystem.__init__ @systems/perception/system.py"]
  nSubsystemResolver_get_perception_system -->|"PerceptionSystem"| t_nPerceptionSystemPerceptionSystem["PerceptionSystem @systems/perception/system.py"]
  nSubsystemResolver_get_attention_system -->|"AttentionConfig"| t_nAttentionConfigAttentionConfig["AttentionConfig @models/cycle_models.py"]
  nSubsystemResolver_get_attention_system -->|"__init__"| t_nAttentionSystemAttentionSystem___init__["AttentionSystem.__init__ @systems/attention/system.py"]
  nSubsystemResolver_get_attention_system -->|"AttentionSystem"| t_nAttentionSystemAttentionSystem["AttentionSystem @systems/attention/system.py"]
  nSubsystemResolver_get_working_memory_system -->|"CapacityPolicy"| t_nCapacityPolicyCapacityPolicy["CapacityPolicy @systems/working_memory/policy.py"]
  nSubsystemResolver_get_working_memory_system -->|"__init__"| t_nWorkingMemorySystemWorkingMemorySystem___init__["WorkingMemorySystem.__init__ @systems/working_memory/system.py"]
  nSubsystemResolver_get_working_memory_system -->|"WorkingMemorySystem"| t_nWorkingMemorySystemWorkingMemorySystem["WorkingMemorySystem @systems/working_memory/system.py"]
  nSubsystemResolver_get_long_term_memory_system -->|"__init__"| t_nLongTermMemorySystemLongTermMemorySystem___init__["LongTermMemorySystem.__init__ @systems/long_term_memory/system.py"]
  nSubsystemResolver_get_long_term_memory_system -->|"LongTermMemorySystem"| t_nLongTermMemorySystemLongTermMemorySystem["LongTermMemorySystem @systems/long_term_memory/system.py"]
  nSubsystemResolver_get_world_model_system -->|"__init__"| t_nWorldModelSystemWorldModelSystem___init__["WorldModelSystem.__init__ @systems/world_model/system.py"]
  nSubsystemResolver_get_world_model_system -->|"WorldModelSystem"| t_nWorldModelSystemWorldModelSystem["WorldModelSystem @systems/world_model/system.py"]
  nSubsystemResolver_get_prediction_system -->|"__init__"| t_nPredictionSystemPredictionSystem___init__["PredictionSystem.__init__ @systems/prediction/system.py"]
  nSubsystemResolver_get_prediction_system -->|"PredictionSystem"| t_nPredictionSystemPredictionSystem["PredictionSystem @systems/prediction/system.py"]
  nSubsystemResolver_get_goals_system -->|"__init__"| t_nGoalSystemGoalSystem___init__["GoalSystem.__init__ @systems/goal/system.py"]
  nSubsystemResolver_get_goals_system -->|"GoalSystem"| t_nGoalSystemGoalSystem["GoalSystem @systems/goal/system.py"]
  nSubsystemResolver_get_values_system -->|"__init__"| t_nValueSystemValueSystem___init__["ValueSystem.__init__ @systems/value/system.py"]
  nSubsystemResolver_get_values_system -->|"ValueSystem"| t_nValueSystemValueSystem["ValueSystem @systems/value/system.py"]
  nSubsystemResolver_get_decision_engine -->|"__init__"| t_nDecisionEngineDecisionEngine___init__["DecisionEngine.__init__ @systems/decision/system.py"]
  nSubsystemResolver_get_decision_engine -->|"DecisionEngine"| t_nDecisionEngineDecisionEngine["DecisionEngine @systems/decision/system.py"]
  nSubsystemResolver_get_learning_system -->|"create_system"| t_nLearningFactoryLearningFactory_create_system["LearningFactory.create_system @systems/learning/factory.py"]
  nSubsystemResolver_get_identity_system -->|"__init__"| t_nIdentitySystemIdentitySystem___init__["IdentitySystem.__init__ @Connector/identity_system.py"]
  nSubsystemResolver_get_identity_system -->|"IdentitySystem"| t_nIdentitySystemIdentitySystem["IdentitySystem @systems/identity/system.py"]
  nSubsystemResolver_get_language_system -->|"create_system"| t_nLanguageFactoryLanguageFactory_create_system["LanguageFactory.create_system @systems/language/factory.py"]
  nSubsystemResolver_get_language_system -->|"LanguageConfig"| t_nLanguageConfigLanguageConfig["LanguageConfig @systems/language/config.py"]
  nSubsystemResolver_get_causal_reasoning_system -->|"__init__"| t_nCausalReasoningEngineCausalReasoningEngine___init__["CausalReasoningEngine.__init__ @systems/causal_reasoning/engine.py"]
  nSubsystemResolver_get_causal_reasoning_system -->|"CausalReasoningEngine"| t_nCausalReasoningEngineCausalReasoningEngine["CausalReasoningEngine @systems/causal_reasoning/engine.py"]
  nSubsystemResolver_get_emotion_system -->|"__init__"| t_nEmotionSystemEmotionSystem___init__["EmotionSystem.__init__ @systems/emotion/system.py"]
  nSubsystemResolver_get_emotion_system -->|"EmotionSystem"| t_nEmotionSystemEmotionSystem["EmotionSystem @systems/emotion/system.py"]
  nSubsystemResolver_get_metacognition_system -->|"__init__"| t_nMetacognitionEngineMetacognitionEngine___init__["MetacognitionEngine.__init__ @systems/metacognition/engine.py"]
  nSubsystemResolver_get_metacognition_system -->|"MetacognitionEngine"| t_nMetacognitionEngineMetacognitionEngine["MetacognitionEngine @systems/metacognition/engine.py"]
  nBrainBuilder_build_brain -->|"__init__"| t_nBrainBrain___init__["Brain.__init__ @brain.py"]
  nBrainBuilder_build_brain -->|"Brain"| t_nBrainBrain["Brain @brain.py"]
  nBrainBuilder_build_brain -->|"__init__"| t_nExecutiveExecutive___init__["Executive.__init__ @systems/executive/executive.py"]
  nBrainBuilder_build_brain -->|"Executive"| t_nExecutiveExecutive["Executive @systems/executive/executive.py"]
  nBrainBuilder_build_brain -.->|"__init__"| t_nConnectorDeviceAdapterConnectorDeviceAdapter___init__["ConnectorDeviceAdapter.__init__ @systems/executive/connector_device_adapter.py"]
  nBrainBuilder_build_brain -.->|"ConnectorDeviceAdapter"| t_nConnectorDeviceAdapterConnectorDeviceAdapter["ConnectorDeviceAdapter @systems/executive/connector_device_adapter.py"]
  nBrainBuilder_build_brain -.->|"__init__"| t_nAudioConnectorAdapterAudioConnectorAdapter___init__["AudioConnectorAdapter.__init__ @Connector/adapters/audio_connector_adapter.py"]
  nBrainBuilder_build_brain -.->|"AudioConnectorAdapter"| t_nAudioConnectorAdapterAudioConnectorAdapter["AudioConnectorAdapter @Connector/adapters/audio_connector_adapter.py"]
  nBrainBuilder_build_brain -.->|"wire_mouth_organ"| t_nConnectorDeviceAdapterConnectorDeviceAdapter_wire_mouth_orga["ConnectorDeviceAdapter.wire_mouth_organ @systems/executive/connector_device_adapter.py"]
  nBrainBuilder_build_brain -.->|"__init__"| t_nActuatorManagerActuatorManager___init__["ActuatorManager.__init__ @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nBrainBuilder_build_brain -.->|"ActuatorManager"| t_nActuatorManagerActuatorManager["ActuatorManager @Connector/actuators/actuator_manager.py"]
  nBrainBuilder_build_brain -.->|"register_actuator"| t_nActuatorManagerActuatorManager_register_actuator["ActuatorManager.register_actuator @Runtime/organs/manipulator/actuators/actuator_manager.py"]
  nBrainBuilder_build_brain -.->|"__init__"| t_nMouseActuatorMouseActuator___init__["MouseActuator.__init__ @Runtime/organs/manipulator/actuators/mouse.py"]
  nBrainBuilder_build_brain -.->|"MouseActuator"| t_nMouseActuatorMouseActuator["MouseActuator @Connector/actuators/mouse.py"]
  nBrainBuilder_build_brain -.->|"__init__"| t_nKeyboardActuatorKeyboardActuator___init__["KeyboardActuator.__init__ @Runtime/organs/manipulator/actuators/keyboard.py"]
  nBrainBuilder_build_brain -.->|"KeyboardActuator"| t_nKeyboardActuatorKeyboardActuator["KeyboardActuator @Connector/actuators/keyboard.py"]
  nBrainBuilder_build_brain -.->|"wire_actuator_manager"| t_nConnectorDeviceAdapterConnectorDeviceAdapter_wire_actuator_m["ConnectorDeviceAdapter.wire_actuator_manager @systems/executive/connector_device_adapter.py"]
  nBrainBuilder_build_brain -.->|"register_device"| t_nExecutiveExecutive_register_device["Executive.register_device @systems/executive/executive.py"]
  nBrainBuilder_build_brain -.->|"get_instance"| t_nConnectorEventBusConnectorEventBus_get_instance["ConnectorEventBus.get_instance @Connector/connector_event_bus.py"]
  nBrainBuilder_build_brain -.->|"__init__"| t_nConnectorStreamBridgeConnectorStreamBridge___init__["ConnectorStreamBridge.__init__ @Connector/connector_event_bus.py"]
  nBrainBuilder_build_brain -.->|"ConnectorStreamBridge"| t_nConnectorStreamBridgeConnectorStreamBridge["ConnectorStreamBridge @Connector/connector_event_bus.py"]
  nBrainBuilder_build_brain -.->|"start_passive_stream"| t_nConnectorStreamBridgeConnectorStreamBridge_start_passive_str["ConnectorStreamBridge.start_passive_stream @Connector/connector_event_bus.py"]
  nBrainBuilder_build_brain -->|"register_system"| t_nBrainBrain_register_system["Brain.register_system @brain.py"]
  i_nBootManager__phase2_boot_brain_and_knowledge_integrityboot_m["BootManager._phase2_boot_brain_and_knowledge_integrity"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_nmaincli_chat_py_17____systems_language_backup_brain_builder_["main"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_ndebugdebug_goal_py_14____systems_language_backup_brain_build["debug"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_nUltronRuntime_bootrun_ultron_py_301____systems_language_back["UltronRuntime.boot"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_nUltronConsole___init__ultron_cli_py_72____systems_language_b["UltronConsole.__init__"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_nrun_executive_forensictest_executive_holistic_routing_py_18_["run_executive_forensic"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_nrun_executive_forensictest_executive_implicit_routing_py_19_["run_executive_forensic"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_ntest_language_strengthtest_language_strength_py_17____system["test_language_strength"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_nrun_zero_hint_testtest_zero_hint_py_17____systems_language_b["run_zero_hint_test"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
  i_nLanguageRegistry_get_providersystems_language_registry_py_15["LanguageRegistry.get_provider"] --> nsystems_language_backup_brain_builder_pre_root_cause_fix_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SubsystemResolver.get_perception_system` L35 -> `PerceptionConfig` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L41 -> `SensorFusion.__init__` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L41 -> `SensorFusion` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L42 -> `DetectorRegistry.__init__` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L42 -> `DetectorRegistry` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L45 -> `DetectorRegistry.register_detector` [CALL/CONDITIONAL]
1. `SubsystemResolver.get_perception_system` L45 -> `DeepNeuralFaceDetector.__init__` [CALL/CONDITIONAL]
1. `SubsystemResolver.get_perception_system` L45 -> `DeepNeuralFaceDetector` [CALL/CONDITIONAL]
1. `SubsystemResolver.get_perception_system` L48 -> `VisionPipeline.__init__` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L48 -> `VisionPipeline` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L49 -> `AudioPipeline.__init__` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L49 -> `AudioPipeline` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L50 -> `SceneBuilder.__init__` [CALL/LIVE_WIRED]
1. `SubsystemResolver.get_perception_system` L50 -> `SceneBuilder` [CALL/LIVE_WIRED]

Error path: 8 handler(s) degrade silently (lines 46, 148, 221, 234, 239, 254, 309)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *==========================================================================  UNIVERSE #1 BRAIN — AUTHORITATIVE PRODUCTION BRAIN BUILDER & FACTORY =======================================================*.
- [INFERRED] Class-level contract: *Production Subsystem Resolver. Directly loads real production implementations for all 16 Cognitive Subsystems and wires their configuration contracts.*.
- [INFERRED] The file is a systems module wired through 37 in-scope import(s).
- [INFERRED] Its 8 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 88 verified out-edge(s) and 14 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x7** at systems/language/backup/brain_builder_pre_root_cause_fix.py:46, 148, 239, 254, 309, 221 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at systems/language/backup/brain_builder_pre_root_cause_fix.py:46 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x7 @ 46,148,239,254,309,221,234); SQLITE_HANDLE(x1 @ 71); SILENT_EXCEPT_PASS(x1 @ 46).
- Dead callables in this file: `SubsystemResolver.get_attention_system` L54, `SubsystemResolver.get_working_memory_system` L61, `SubsystemResolver.get_world_model_system` L78, `SubsystemResolver.get_prediction_system` L83, `SubsystemResolver.get_goals_system` L88, `SubsystemResolver.get_values_system` L93, `SubsystemResolver.get_decision_engine` L98, `SubsystemResolver.get_learning_system` L103, `SubsystemResolver.get_identity_system` L108, `SubsystemResolver.get_language_system` L113.
- 26 conditional wire(s) fire only under feature/config guards: DetectorRegistry.register_detector, DeepNeuralFaceDetector.__init__, DeepNeuralFaceDetector, ConnectorDeviceAdapter.__init__, ConnectorDeviceAdapter.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — timestamped backup copy of another module; not imported by any live path.


---

## `systems/language/backup/factory_pre_task001_1792522000.py`

### Q1. WHAT IS IT?

- Path: `systems/language/backup/factory_pre_task001_1792522000.py:1-198` (verified length 198 lines, 9762 bytes).
- Classes: `LanguageFactory` L35-198 (bases: object, 2 methods).
- Owned state: SQLite handle(s) ['_canonical_lang_db = os.path.normpath(os.path.join(_project_root, "data", "language_history.db"))', '_subsystem_lang_db = os.path.join(_subsystem_dir, "data", "language_history.db")']
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 93.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL LanguageRegistry.register_provider` x28; `CALL LanguageRegistry.__init__` x1; `CALL LanguageRegistry` x1; `CALL LanguageBudgetManager.__init__` x1; `CALL LanguageBudgetManager` x1; `CALL LanguageStatisticsTracker.__init__` x1; `CALL LanguageStatisticsTracker` x1; `CALL LanguageHealthMonitor.__init__` x1; `CALL LanguageHealthMonitor` x1; `CALL LanguageHooksRegistry.__init__` x1; `CALL LanguageHooksRegistry` x1; `CALL SQLiteLanguageHistoryBackend.__init__` x1.

Evidence lines: `systems/language/backup/factory_pre_task001_1792522000.py:42 -> systems/language/registry.py:LanguageRegistry.__init__`, `systems/language/backup/factory_pre_task001_1792522000.py:42 -> systems/language/registry.py:LanguageRegistry`, `systems/language/backup/factory_pre_task001_1792522000.py:45 -> systems/language/budget/manager.py:LanguageBudgetManager.__init__`, `systems/language/backup/factory_pre_task001_1792522000.py:45 -> systems/language/budget/manager.py:LanguageBudgetManager`, `systems/language/backup/factory_pre_task001_1792522000.py:46 -> systems/language/registry.py:LanguageRegistry.register_provider`, `systems/language/backup/factory_pre_task001_1792522000.py:49 -> systems/language/statistics/tracker.py:LanguageStatisticsTracker.__init__`, `systems/language/backup/factory_pre_task001_1792522000.py:49 -> systems/language/statistics/tracker.py:LanguageStatisticsTracker`, `systems/language/backup/factory_pre_task001_1792522000.py:50 -> systems/language/registry.py:LanguageRegistry.register_provider`.

```mermaid
flowchart LR
  nLanguageFactory["LanguageFactory (L35-198)"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageRegistryLanguageRegistry___init__["LanguageRegistry.__init__ @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"LanguageRegistry"| t_nLanguageRegistryLanguageRegistry["LanguageRegistry @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageBudgetManagerLanguageBudgetManager___init__["LanguageBudgetManager.__init__ @systems/language/budget/manager.py"]
  nLanguageFactory_create_default_registry -->|"LanguageBudgetManager"| t_nLanguageBudgetManagerLanguageBudgetManager["LanguageBudgetManager @systems/language/budget/manager.py"]
  nLanguageFactory_create_default_registry -->|"register_provider"| t_nLanguageRegistryLanguageRegistry_register_provider["LanguageRegistry.register_provider @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageStatisticsTrackerLanguageStatisticsTracker___init__["LanguageStatisticsTracker.__init__ @systems/language/statistics/tracker.py"]
  nLanguageFactory_create_default_registry -->|"LanguageStatisticsTracker"| t_nLanguageStatisticsTrackerLanguageStatisticsTracker["LanguageStatisticsTracker @systems/language/statistics/tracker.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageHealthMonitorLanguageHealthMonitor___init__["LanguageHealthMonitor.__init__ @systems/language/health/monitor.py"]
  nLanguageFactory_create_default_registry -->|"LanguageHealthMonitor"| t_nLanguageHealthMonitorLanguageHealthMonitor["LanguageHealthMonitor @systems/language/health/monitor.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageHooksRegistryLanguageHooksRegistry___init__["LanguageHooksRegistry.__init__ @systems/language/hooks/registry.py"]
  nLanguageFactory_create_default_registry -->|"LanguageHooksRegistry"| t_nLanguageHooksRegistryLanguageHooksRegistry["LanguageHooksRegistry @systems/language/hooks/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nSQLiteLanguageHistoryBackendSQLiteLanguageHistoryBackend___i["SQLiteLanguageHistoryBackend.__init__ @systems/language/history/backend.py"]
  nLanguageFactory_create_default_registry -->|"SQLiteLanguageHistoryBackend"| t_nSQLiteLanguageHistoryBackendSQLiteLanguageHistoryBackend["SQLiteLanguageHistoryBackend @systems/language/history/backend.py"]
  nLanguageFactory_create_default_registry -->|"register_history_backend"| t_nLanguageRegistryLanguageRegistry_register_history_backend["LanguageRegistry.register_history_backend @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nPromptManagerPromptManager___init__["PromptManager.__init__ @systems/language/prompts/manager.py"]
  nLanguageFactory_create_default_registry -->|"PromptManager"| t_nPromptManagerPromptManager["PromptManager @systems/language/prompts/manager.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nPromptCompositorPromptCompositor___init__["PromptCompositor.__init__ @systems/language/prompts/compositor.py"]
  nLanguageFactory_create_default_registry -->|"PromptCompositor"| t_nPromptCompositorPromptCompositor["PromptCompositor @systems/language/prompts/compositor.py"]
  nLanguageFactory_create_default_registry -->|"register_prompt_builder"| t_nLanguageRegistryLanguageRegistry_register_prompt_builder["LanguageRegistry.register_prompt_builder @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"LanguageIngestion"| t_nLanguageIngestionLanguageIngestion["LanguageIngestion @systems/language/pipeline/ingestion.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nIntentParserIntentParser___init__["IntentParser.__init__ @systems/language/pipeline/parser.py"]
  nLanguageFactory_create_default_registry -->|"IntentParser"| t_nIntentParserIntentParser["IntentParser @systems/language/pipeline/parser.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nMessageInterpreterMessageInterpreter___init__["MessageInterpreter.__init__ @systems/language/pipeline/parser.py"]
  nLanguageFactory_create_default_registry -->|"MessageInterpreter"| t_nMessageInterpreterMessageInterpreter["MessageInterpreter @systems/language/pipeline/parser.py"]
  nLanguageFactory_create_default_registry -->|"StrategyPlanner"| t_nStrategyPlannerStrategyPlanner["StrategyPlanner @systems/language/pipeline/planner.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nClarificationEngineClarificationEngine___init__["ClarificationEngine.__init__ @systems/language/pipeline/clarification.py"]
  nLanguageFactory_create_default_registry -->|"ClarificationEngine"| t_nClarificationEngineClarificationEngine["ClarificationEngine @systems/language/pipeline/clarification.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nGroundingValidatorGroundingValidator___init__["GroundingValidator.__init__ @systems/language/pipeline/grounding.py"]
  nLanguageFactory_create_default_registry -->|"GroundingValidator"| t_nGroundingValidatorGroundingValidator["GroundingValidator @systems/language/pipeline/grounding.py"]
  nLanguageFactory_create_default_registry -->|"ResponseValidator"| t_nResponseValidatorResponseValidator["ResponseValidator @systems/language/pipeline/response_validator.py"]
  nLanguageFactory_create_default_registry -->|"OutputFormatter"| t_nOutputFormatterOutputFormatter["OutputFormatter @systems/language/pipeline/formatter.py"]
  nLanguageFactory_create_default_registry -->|"SafetyFilter"| t_nSafetyFilterSafetyFilter["SafetyFilter @systems/language/pipeline/safety.py"]
  nLanguageFactory_create_default_registry -->|"register_parser"| t_nLanguageRegistryLanguageRegistry_register_parser["LanguageRegistry.register_parser @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"register_formatter"| t_nLanguageRegistryLanguageRegistry_register_formatter["LanguageRegistry.register_formatter @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nConversationManagerConversationManager___init__["ConversationManager.__init__ @systems/language/conversation/manager.py"]
  nLanguageFactory_create_default_registry -->|"ConversationManager"| t_nConversationManagerConversationManager["ConversationManager @systems/language/conversation/manager.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nReasoningProviderReasoningProvider___init__["ReasoningProvider.__init__ @systems/language/providers/reasoning.py"]
  nLanguageFactory_create_default_registry -->|"ReasoningProvider"| t_nReasoningProviderReasoningProvider["ReasoningProvider @systems/language/providers/reasoning.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nTranslationProviderTranslationProvider___init__["TranslationProvider.__init__ @systems/language/providers/translation.py"]
  nLanguageFactory_create_default_registry -->|"TranslationProvider"| t_nTranslationProviderTranslationProvider["TranslationProvider @systems/language/providers/translation.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nPromptValidatorPromptValidator___init__["PromptValidator.__init__ @systems/language/validation/prompt_validator.py"]
  nLanguageFactory_create_default_registry -->|"PromptValidator"| t_nPromptValidatorPromptValidator["PromptValidator @systems/language/validation/prompt_validator.py"]
  nLanguageFactory_create_default_registry -->|"ProviderValidator"| t_nProviderValidatorProviderValidator["ProviderValidator @systems/language/validation/provider_validator.py"]
  nLanguageFactory_create_default_registry -->|"SessionValidator"| t_nSessionValidatorSessionValidator["SessionValidator @systems/language/validation/session_validator.py"]
  nLanguageFactory_create_default_registry -->|"SchemaValidator"| t_nSchemaValidatorSchemaValidator["SchemaValidator @systems/language/validation/schema_validator.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nLanguageFactory_create_default_registry -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nMorphologyEngineMorphologyEngine___init__["MorphologyEngine.__init__ @systems/language/foundation/morphology_engine.py"]
  nLanguageFactory_create_default_registry -->|"MorphologyEngine"| t_nMorphologyEngineMorphologyEngine["MorphologyEngine @systems/language/foundation/morphology_engine.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nGrammarEngineGrammarEngine___init__["GrammarEngine.__init__ @systems/language/foundation/grammar_engine.py"]
  nLanguageFactory_create_default_registry -->|"GrammarEngine"| t_nGrammarEngineGrammarEngine["GrammarEngine @systems/language/foundation/grammar_engine.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nLanguageFactory_create_default_registry -->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.__init__ @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageFactory_create_default_registry -->|"LanguageKnowledgeAcquisitionEngine"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageFactory_create_default_registry -.->|"__init__"| t_nWorldModelSystemWorldModelSystem___init__["WorldModelSystem.__init__ @systems/world_model/system.py"]
  nLanguageFactory_create_default_registry -.->|"WorldModelSystem"| t_nWorldModelSystemWorldModelSystem["WorldModelSystem @systems/world_model/system.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageFactory.create_default_registry` L42 -> `LanguageRegistry.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L42 -> `LanguageRegistry` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L45 -> `LanguageBudgetManager.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L45 -> `LanguageBudgetManager` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L46 -> `LanguageRegistry.register_provider` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L49 -> `LanguageStatisticsTracker.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L49 -> `LanguageStatisticsTracker` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L50 -> `LanguageRegistry.register_provider` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L53 -> `LanguageHealthMonitor.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L53 -> `LanguageHealthMonitor` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L54 -> `LanguageRegistry.register_provider` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L57 -> `LanguageHooksRegistry.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L57 -> `LanguageHooksRegistry` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L58 -> `LanguageRegistry.register_provider` [CALL/LIVE_WIRED]

Error path: 7 handler(s) degrade silently (lines 161, 164, 170, 181)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Dependency Injection assembler for the Phase 13 Language System. Builds registries, resolves components, and wires up orchestrators.*.
- [INFERRED] The file is a systems module wired through 38 in-scope import(s).
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 93 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x4** at systems/language/backup/factory_pre_task001_1792522000.py:164, 170, 181, 161 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x3** at systems/language/backup/factory_pre_task001_1792522000.py:164, 170, 181 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x4 @ 164,170,181,161); SILENT_EXCEPT_PASS(x3 @ 164,170,181); SQLITE_HANDLE(x2 @ 68,69).
- Dead callables in this file: `LanguageFactory.create_default_registry` L41.
- 8 conditional wire(s) fire only under feature/config guards: WorldModelSystem.__init__, WorldModelSystem, WorldModelSystem.initialize, LanguageRegistry.register_provider, LanguageRegistry.register_provider.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — timestamped backup copy of another module; not imported by any live path.


---

## `systems/language/backup/system_pre_root_cause_fix.py`

### Q1. WHAT IS IT?

- Path: `systems/language/backup/system_pre_root_cause_fix.py:1-1043` (verified length 1043 lines, 59775 bytes).
- Classes: `LanguageVerificationGate` L18-31 (bases: object, 1 methods); `LanguageSystem` L34-1042 (bases: ILanguageSystem, 11 methods).
- Owned state: instance attributes `LanguageSystem._config` L41, `LanguageSystem._registry` L42, `LanguageSystem._frozen` L43, `LanguageSystem.grounding_bridge` L45, `LanguageSystem.lexical_store` L48, `LanguageSystem.morphology_engine` L49, `LanguageSystem.grammar_engine` L50, `LanguageSystem.realizer` L51, `LanguageSystem.acquisition_engine` L52, `LanguageSystem.intent_engine` L79, `LanguageSystem.history` L80
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 64.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `LanguageSystem.__init__`); `systems/language/backup/system_pre_root_cause_fix.py` x1 (e.g. `LanguageVerificationGate.__init__`); `systems/language/backup/system_pre_task001_1792522000.py` x1 (e.g. `LanguageVerificationGate.__init__`); `systems/language/factory.py` x1 (e.g. `LanguageSystem.__init__`); `systems/language/system.py` x1 (e.g. `LanguageVerificationGate.__init__`).

Outgoing callees/channels: `CALL SessionNotFoundError` x3; `CALL ResponseCandidate` x3; `CALL LanguageOutput` x3; `CALL DeterministicLanguageRealizer.__init__` x2; `CALL DeterministicLanguageRealizer` x2; `CALL ReasoningRequest` x2; `CALL LanguageError` x2; `CALL SafetyFilterViolation` x2; `CALL LanguageKnowledgeGap` x2; `CALL LanguageKnowledgeAcquisitionEngine.formulate_learning_proposal` x2; `CALL LanguageResult` x2; `CALL HealthStatus` x2.

Evidence lines: `systems/language/backup/system_pre_root_cause_fix.py:41 -> systems/language/config.py:LanguageConfig`, `systems/language/backup/system_pre_root_cause_fix.py:42 -> systems/language/registry.py:LanguageRegistry.__init__`, `systems/language/backup/system_pre_root_cause_fix.py:42 -> systems/language/registry.py:LanguageRegistry`, `systems/language/backup/system_pre_root_cause_fix.py:45 -> systems/language/grounding/grounding_bridge.py:GroundingBridge.__init__`, `systems/language/backup/system_pre_root_cause_fix.py:45 -> systems/language/grounding/grounding_bridge.py:GroundingBridge`, `systems/language/backup/system_pre_root_cause_fix.py:56 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/backup/system_pre_root_cause_fix.py:56 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/backup/system_pre_root_cause_fix.py:59 -> systems/language/foundation/morphology_engine.py:MorphologyEngine.__init__`.

```mermaid
flowchart LR
  nLanguageVerificationGate["LanguageVerificationGate (L18-31)"]
  nLanguageSystem["LanguageSystem (L34-1042)"]
  nLanguageSystem___init__ -->|"LanguageConfig"| t_nLanguageConfigLanguageConfig["LanguageConfig @systems/language/config.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLanguageRegistryLanguageRegistry___init__["LanguageRegistry.__init__ @systems/language/registry.py"]
  nLanguageSystem___init__ -->|"LanguageRegistry"| t_nLanguageRegistryLanguageRegistry["LanguageRegistry @systems/language/registry.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nGroundingBridgeGroundingBridge___init__["GroundingBridge.__init__ @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem___init__ -->|"GroundingBridge"| t_nGroundingBridgeGroundingBridge["GroundingBridge @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nLanguageSystem___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nMorphologyEngineMorphologyEngine___init__["MorphologyEngine.__init__ @systems/language/foundation/morphology_engine.py"]
  nLanguageSystem___init__ -->|"MorphologyEngine"| t_nMorphologyEngineMorphologyEngine["MorphologyEngine @systems/language/foundation/morphology_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nGrammarEngineGrammarEngine___init__["GrammarEngine.__init__ @systems/language/foundation/grammar_engine.py"]
  nLanguageSystem___init__ -->|"GrammarEngine"| t_nGrammarEngineGrammarEngine["GrammarEngine @systems/language/foundation/grammar_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nLanguageSystem___init__ -->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.__init__ @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem___init__ -->|"LanguageKnowledgeAcquisitionEngine"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nIntentEngineIntentEngine___init__["IntentEngine.__init__ @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem___init__ -->|"IntentEngine"| t_nIntentEngineIntentEngine["IntentEngine @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem_ground_command -->|"translate_grounded_command_to_actuator"| t_nGroundingBridgeGroundingBridge_translate_grounded_command_to["GroundingBridge.translate_grounded_command_to_actuator @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem_parse_structured_intent -->|"parse_structured_intent"| t_nIntentEngineIntentEngine_parse_structured_intent["IntentEngine.parse_structured_intent @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem_generate_first_thought -.->|"LanguageInput"| t_nLanguageInputLanguageInput["LanguageInput @systems/language/models.py"]
  nLanguageSystem_generate_first_thought -.->|"execute"| t_nLanguageSystemLanguageSystem_execute["LanguageSystem.execute @systems/language/system.py"]
  nLanguageSystem_acquire_lexical_knowledge_from_tutor -->|"detect_lexeme_gap"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem_acquire_lexical_knowledge_from_tutor -->|"get_entry_by_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_entry_by_lemm["LexicalKnowledgeStore.get_entry_by_lemma @systems/language/foundation/lexical_store.py"]
  nLanguageSystem_live_tutor_fn -->|"PromptResponse"| t_nPromptResponsePromptResponse["PromptResponse @systems/language/models.py"]
  nLanguageSystem_live_tutor_fn -->|"ReasoningRequest"| t_nReasoningRequestReasoningRequest["ReasoningRequest @systems/language/models.py"]
  nLanguageSystem_acquire_lexical_knowledge_from_tutor -->|"execute_acquisition_cycle"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.execute_acquisition_cycle @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem_execute -.->|"SessionNotFoundError"| t_nSessionNotFoundErrorSessionNotFoundError["SessionNotFoundError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"LanguageError"| t_nLanguageErrorLanguageError["LanguageError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"SafetyFilterViolation"| t_nSafetyFilterViolationSafetyFilterViolation["SafetyFilterViolation @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"is_grounded_command"| t_nGroundingBridgeGroundingBridge_is_grounded_command["GroundingBridge.is_grounded_command @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem_execute -.->|"ground_command"| t_nLanguageSystemLanguageSystem_ground_command["LanguageSystem.ground_command @systems/language/system.py"]
  nLanguageSystem_execute -.->|"ResponseCandidate"| t_nResponseCandidateResponseCandidate["ResponseCandidate @systems/language/models.py"]
  nLanguageSystem_execute -.->|"PromptRequest"| t_nPromptRequestPromptRequest["PromptRequest @systems/language/models.py"]
  nLanguageSystem_execute -.->|"PromptCompositionError"| t_nPromptCompositionErrorPromptCompositionError["PromptCompositionError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"ReasoningRequest"| t_nReasoningRequestReasoningRequest["ReasoningRequest @systems/language/models.py"]
  nLanguageSystem_execute -.->|"_realize_foundation_response"| t_nLanguageSystemLanguageSystem__realize_foundation_response["LanguageSystem._realize_foundation_response @systems/language/system.py"]
  nLanguageSystem_execute -.->|"LanguageKnowledgeGap"| t_nLanguageKnowledgeGapLanguageKnowledgeGap["LanguageKnowledgeGap @systems/language/foundation/acquisition_models.py"]
  nLanguageSystem_execute -.->|"formulate_learning_proposal"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.formulate_learning_proposal @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem_execute -.->|"ProviderAdapterError"| t_nProviderAdapterErrorProviderAdapterError["ProviderAdapterError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"_register_epistemic_gap_and_respond"| t_nLanguageSystemLanguageSystem__register_epistemic_gap_and_res["LanguageSystem._register_epistemic_gap_and_respond @systems/language/system.py"]
  nLanguageSystem_execute -.->|"__init__"| t_nLanguageVerificationGateLanguageVerificationGate___init__["LanguageVerificationGate.__init__ @systems/language/backup/system_pre_root_cause_fix.py"]
  nLanguageSystem_execute -.->|"LanguageOutput"| t_nLanguageOutputLanguageOutput["LanguageOutput @systems/language/models.py"]
  nLanguageSystem_execute -.->|"DialogueState"| t_nDialogueStateDialogueState["DialogueState @systems/language/models.py"]
  nLanguageSystem_execute -.->|"BudgetExceededError"| t_nBudgetExceededErrorBudgetExceededError["BudgetExceededError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"LanguageResult"| t_nLanguageResultLanguageResult["LanguageResult @systems/language/models.py"]
  nLanguageSystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nLanguageSystem__realize_foundation_response -.->|"has_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_has_lemma["LexicalKnowledgeStore.has_lemma @systems/language/foundation/lexical_store.py"]
  nLanguageSystem__realize_foundation_response -.->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nLanguageSystem__realize_foundation_response -.->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nLanguageSystem__realize_foundation_response -.->|"MeaningRepresentation"| t_nMeaningRepresentationMeaningRepresentation["MeaningRepresentation @systems/language/foundation/meaning_models.py"]
  nLanguageSystem__realize_foundation_response -.->|"SentencePlan"| t_nSentencePlanSentencePlan["SentencePlan @systems/language/foundation/meaning_models.py"]
  nLanguageSystem__register_epistemic_gap_and_respond -.->|"LanguageKnowledgeGap"| t_nLanguageKnowledgeGapLanguageKnowledgeGap["LanguageKnowledgeGap @systems/language/foundation/acquisition_models.py"]
  nLanguageSystem__register_epistemic_gap_and_respond -.->|"formulate_learning_proposal"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.formulate_learning_proposal @systems/language/foundation/knowledge_acquisition_engine.py"]
  i_nLanguageFactory_create_systemsystems_language_backup_factory["LanguageFactory.create_system"] --> nsystems_language_backup_system_pre_root_cause_fix_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_backup_system_pre_root_cause_fix_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_tas["LanguageSystem.execute"] --> nsystems_language_backup_system_pre_root_cause_fix_py
  i_nLanguageFactory_create_systemsystems_language_factory_py_159["LanguageFactory.create_system"] --> nsystems_language_backup_system_pre_root_cause_fix_py
  i_nLanguageSystem___init__systems_language_system_py_147____sys["LanguageSystem.__init__"] --> nsystems_language_backup_system_pre_root_cause_fix_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageSystem.__init__` L41 -> `LanguageConfig` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L42 -> `LanguageRegistry.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L42 -> `LanguageRegistry` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L45 -> `GroundingBridge.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L45 -> `GroundingBridge` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L56 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L56 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L59 -> `MorphologyEngine.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L59 -> `MorphologyEngine` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L62 -> `GrammarEngine.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L62 -> `GrammarEngine` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L65 -> `DeterministicLanguageRealizer.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L65 -> `DeterministicLanguageRealizer` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L72 -> `LanguageKnowledgeAcquisitionEngine.__init__` [CALL/LIVE_WIRED]

Error path: 18 handler(s) degrade silently (lines 122, 154, 208, 315, 516, 521, 552, 660, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Lightweight Language Verification Gate. Safety and ethical alignment are strictly enforced upstream by ValueSystem (Stage 9) and Executive Validator (Stage 11) in accordance with biological subsystem *.
- [INFERRED] The file is a systems module wired through 39 in-scope import(s).
- [INFERRED] Its 18 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 64 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x12** at systems/language/backup/system_pre_root_cause_fix.py:122, 154, 208, 208, 735, 315 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x5** at systems/language/backup/system_pre_root_cause_fix.py:122, 315, 516, 1000, 1034 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **DEFAULT_ZERO x1** at systems/language/backup/system_pre_root_cause_fix.py:420 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SWALLOWED_RETURN_DEFAULT x1** at systems/language/backup/system_pre_root_cause_fix.py:154 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x12 @ 122,154,208,208,735,315,660,521,552,516,1000,1034); SILENT_EXCEPT_PASS(x5 @ 122,315,516,1000,1034); DEFAULT_ZERO(x1 @ 420); SWALLOWED_RETURN_DEFAULT(x1 @ 154).
- Dead callables in this file: `LanguageSystem.name` L93, `LanguageSystem.generate_first_thought` L133, `LanguageSystem.acquire_lexical_knowledge_from_tutor` L158, `LanguageSystem.get_health_status` L758.
- 38 conditional wire(s) fire only under feature/config guards: LanguageInput, LanguageSystem.execute, SessionNotFoundError, LanguageError, SafetyFilterViolation.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — timestamped backup copy of another module; not imported by any live path.


---

## `systems/language/backup/system_pre_task001_1792522000.py`

### Q1. WHAT IS IT?

- Path: `systems/language/backup/system_pre_task001_1792522000.py:1-1072` (verified length 1072 lines, 60568 bytes).
- Classes: `LanguageVerificationGate` L18-73 (bases: object, 1 methods); `LanguageSystem` L76-1071 (bases: ILanguageSystem, 11 methods).
- Owned state: instance attributes `LanguageSystem._config` L83, `LanguageSystem._registry` L84, `LanguageSystem._frozen` L85, `LanguageSystem.grounding_bridge` L87, `LanguageSystem.lexical_store` L90, `LanguageSystem.morphology_engine` L91, `LanguageSystem.grammar_engine` L92, `LanguageSystem.realizer` L93, `LanguageSystem.acquisition_engine` L94, `LanguageSystem.intent_engine` L121, `LanguageSystem.history` L122
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 64.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL SessionNotFoundError` x3; `CALL ResponseCandidate` x3; `CALL LanguageOutput` x3; `CALL DeterministicLanguageRealizer.__init__` x2; `CALL DeterministicLanguageRealizer` x2; `CALL ReasoningRequest` x2; `CALL LanguageError` x2; `CALL SafetyFilterViolation` x2; `CALL LanguageKnowledgeGap` x2; `CALL LanguageKnowledgeAcquisitionEngine.formulate_learning_proposal` x2; `CALL LanguageResult` x2; `CALL HealthStatus` x2.

Evidence lines: `systems/language/backup/system_pre_task001_1792522000.py:83 -> systems/language/config.py:LanguageConfig`, `systems/language/backup/system_pre_task001_1792522000.py:84 -> systems/language/registry.py:LanguageRegistry.__init__`, `systems/language/backup/system_pre_task001_1792522000.py:84 -> systems/language/registry.py:LanguageRegistry`, `systems/language/backup/system_pre_task001_1792522000.py:87 -> systems/language/grounding/grounding_bridge.py:GroundingBridge.__init__`, `systems/language/backup/system_pre_task001_1792522000.py:87 -> systems/language/grounding/grounding_bridge.py:GroundingBridge`, `systems/language/backup/system_pre_task001_1792522000.py:98 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/backup/system_pre_task001_1792522000.py:98 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/backup/system_pre_task001_1792522000.py:101 -> systems/language/foundation/morphology_engine.py:MorphologyEngine.__init__`.

```mermaid
flowchart LR
  nLanguageVerificationGate["LanguageVerificationGate (L18-73)"]
  nLanguageSystem["LanguageSystem (L76-1071)"]
  nLanguageSystem___init__ -->|"LanguageConfig"| t_nLanguageConfigLanguageConfig["LanguageConfig @systems/language/config.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLanguageRegistryLanguageRegistry___init__["LanguageRegistry.__init__ @systems/language/registry.py"]
  nLanguageSystem___init__ -->|"LanguageRegistry"| t_nLanguageRegistryLanguageRegistry["LanguageRegistry @systems/language/registry.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nGroundingBridgeGroundingBridge___init__["GroundingBridge.__init__ @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem___init__ -->|"GroundingBridge"| t_nGroundingBridgeGroundingBridge["GroundingBridge @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nLanguageSystem___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nMorphologyEngineMorphologyEngine___init__["MorphologyEngine.__init__ @systems/language/foundation/morphology_engine.py"]
  nLanguageSystem___init__ -->|"MorphologyEngine"| t_nMorphologyEngineMorphologyEngine["MorphologyEngine @systems/language/foundation/morphology_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nGrammarEngineGrammarEngine___init__["GrammarEngine.__init__ @systems/language/foundation/grammar_engine.py"]
  nLanguageSystem___init__ -->|"GrammarEngine"| t_nGrammarEngineGrammarEngine["GrammarEngine @systems/language/foundation/grammar_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nLanguageSystem___init__ -->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.__init__ @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem___init__ -->|"LanguageKnowledgeAcquisitionEngine"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nIntentEngineIntentEngine___init__["IntentEngine.__init__ @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem___init__ -->|"IntentEngine"| t_nIntentEngineIntentEngine["IntentEngine @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem_ground_command -->|"translate_grounded_command_to_actuator"| t_nGroundingBridgeGroundingBridge_translate_grounded_command_to["GroundingBridge.translate_grounded_command_to_actuator @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem_parse_structured_intent -->|"parse_structured_intent"| t_nIntentEngineIntentEngine_parse_structured_intent["IntentEngine.parse_structured_intent @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem_generate_first_thought -.->|"LanguageInput"| t_nLanguageInputLanguageInput["LanguageInput @systems/language/models.py"]
  nLanguageSystem_generate_first_thought -.->|"execute"| t_nLanguageSystemLanguageSystem_execute["LanguageSystem.execute @systems/language/system.py"]
  nLanguageSystem_acquire_lexical_knowledge_from_tutor -->|"detect_lexeme_gap"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem_acquire_lexical_knowledge_from_tutor -->|"get_entry_by_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_entry_by_lemm["LexicalKnowledgeStore.get_entry_by_lemma @systems/language/foundation/lexical_store.py"]
  nLanguageSystem_live_tutor_fn -->|"PromptResponse"| t_nPromptResponsePromptResponse["PromptResponse @systems/language/models.py"]
  nLanguageSystem_live_tutor_fn -->|"ReasoningRequest"| t_nReasoningRequestReasoningRequest["ReasoningRequest @systems/language/models.py"]
  nLanguageSystem_acquire_lexical_knowledge_from_tutor -->|"execute_acquisition_cycle"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.execute_acquisition_cycle @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem_execute -.->|"SessionNotFoundError"| t_nSessionNotFoundErrorSessionNotFoundError["SessionNotFoundError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"LanguageError"| t_nLanguageErrorLanguageError["LanguageError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"SafetyFilterViolation"| t_nSafetyFilterViolationSafetyFilterViolation["SafetyFilterViolation @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"is_grounded_command"| t_nGroundingBridgeGroundingBridge_is_grounded_command["GroundingBridge.is_grounded_command @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem_execute -.->|"ground_command"| t_nLanguageSystemLanguageSystem_ground_command["LanguageSystem.ground_command @systems/language/system.py"]
  nLanguageSystem_execute -.->|"ResponseCandidate"| t_nResponseCandidateResponseCandidate["ResponseCandidate @systems/language/models.py"]
  nLanguageSystem_execute -.->|"PromptRequest"| t_nPromptRequestPromptRequest["PromptRequest @systems/language/models.py"]
  nLanguageSystem_execute -.->|"PromptCompositionError"| t_nPromptCompositionErrorPromptCompositionError["PromptCompositionError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"ReasoningRequest"| t_nReasoningRequestReasoningRequest["ReasoningRequest @systems/language/models.py"]
  nLanguageSystem_execute -.->|"_realize_foundation_response"| t_nLanguageSystemLanguageSystem__realize_foundation_response["LanguageSystem._realize_foundation_response @systems/language/system.py"]
  nLanguageSystem_execute -.->|"LanguageKnowledgeGap"| t_nLanguageKnowledgeGapLanguageKnowledgeGap["LanguageKnowledgeGap @systems/language/foundation/acquisition_models.py"]
  nLanguageSystem_execute -.->|"formulate_learning_proposal"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.formulate_learning_proposal @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem_execute -.->|"ProviderAdapterError"| t_nProviderAdapterErrorProviderAdapterError["ProviderAdapterError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"_register_epistemic_gap_and_respond"| t_nLanguageSystemLanguageSystem__register_epistemic_gap_and_res["LanguageSystem._register_epistemic_gap_and_respond @systems/language/system.py"]
  nLanguageSystem_execute -.->|"__init__"| t_nLanguageVerificationGateLanguageVerificationGate___init__["LanguageVerificationGate.__init__ @systems/language/backup/system_pre_root_cause_fix.py"]
  nLanguageSystem_execute -.->|"LanguageOutput"| t_nLanguageOutputLanguageOutput["LanguageOutput @systems/language/models.py"]
  nLanguageSystem_execute -.->|"DialogueState"| t_nDialogueStateDialogueState["DialogueState @systems/language/models.py"]
  nLanguageSystem_execute -.->|"BudgetExceededError"| t_nBudgetExceededErrorBudgetExceededError["BudgetExceededError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"LanguageResult"| t_nLanguageResultLanguageResult["LanguageResult @systems/language/models.py"]
  nLanguageSystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nLanguageSystem__realize_foundation_response -.->|"has_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_has_lemma["LexicalKnowledgeStore.has_lemma @systems/language/foundation/lexical_store.py"]
  nLanguageSystem__realize_foundation_response -.->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nLanguageSystem__realize_foundation_response -.->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nLanguageSystem__realize_foundation_response -.->|"MeaningRepresentation"| t_nMeaningRepresentationMeaningRepresentation["MeaningRepresentation @systems/language/foundation/meaning_models.py"]
  nLanguageSystem__realize_foundation_response -.->|"SentencePlan"| t_nSentencePlanSentencePlan["SentencePlan @systems/language/foundation/meaning_models.py"]
  nLanguageSystem__register_epistemic_gap_and_respond -.->|"LanguageKnowledgeGap"| t_nLanguageKnowledgeGapLanguageKnowledgeGap["LanguageKnowledgeGap @systems/language/foundation/acquisition_models.py"]
  nLanguageSystem__register_epistemic_gap_and_respond -.->|"formulate_learning_proposal"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.formulate_learning_proposal @systems/language/foundation/knowledge_acquisition_engine.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageSystem.__init__` L83 -> `LanguageConfig` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L84 -> `LanguageRegistry.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L84 -> `LanguageRegistry` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L87 -> `GroundingBridge.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L87 -> `GroundingBridge` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L98 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L98 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L101 -> `MorphologyEngine.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L101 -> `MorphologyEngine` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L104 -> `GrammarEngine.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L104 -> `GrammarEngine` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L107 -> `DeterministicLanguageRealizer.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L107 -> `DeterministicLanguageRealizer` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L114 -> `LanguageKnowledgeAcquisitionEngine.__init__` [CALL/LIVE_WIRED]

Error path: 18 handler(s) degrade silently (lines 164, 196, 250, 357, 558, 563, 594, 702, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Post-LLM Language Verification Gate.  Lives STRICTLY inside LanguageSystem — NOT inside LTM or any memory system. Memory and Language are 100% decoupled by architectural law.  Flow:     Executive → La*.
- [INFERRED] The file is a systems module wired through 39 in-scope import(s).
- [INFERRED] Its 18 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 64 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x12** at systems/language/backup/system_pre_task001_1792522000.py:164, 196, 250, 250, 777, 357 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x5** at systems/language/backup/system_pre_task001_1792522000.py:164, 357, 558, 1029, 1063 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **DEFAULT_ZERO x1** at systems/language/backup/system_pre_task001_1792522000.py:462 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SWALLOWED_RETURN_DEFAULT x1** at systems/language/backup/system_pre_task001_1792522000.py:196 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x12 @ 164,196,250,250,777,357,702,563,594,558,1029,1063); SILENT_EXCEPT_PASS(x5 @ 164,357,558,1029,1063); DEFAULT_ZERO(x1 @ 462); SWALLOWED_RETURN_DEFAULT(x1 @ 196).
- Dead callables in this file: `LanguageSystem.name` L135, `LanguageSystem.generate_first_thought` L175, `LanguageSystem.acquire_lexical_knowledge_from_tutor` L200, `LanguageSystem.get_health_status` L800.
- 38 conditional wire(s) fire only under feature/config guards: LanguageInput, LanguageSystem.execute, SessionNotFoundError, LanguageError, SafetyFilterViolation.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — timestamped backup copy of another module; not imported by any live path.


---

## `systems/language/budget/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/language/budget/manager.py:1-32` (verified length 32 lines, 1173 bytes).
- Classes: `LanguageBudgetManager` L5-32 (bases: ILanguageBudgetManager, 3 methods).
- Owned state: instance attributes `LanguageBudgetManager._config` L8
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `LanguageBudgetManager.__init__`); `systems/language/factory.py` x2 (e.g. `LanguageBudgetManager.__init__`); `systems/language/budget/manager.py` x1 (e.g. `LanguageBudgetManager.estimate_ram_bytes`).

Outgoing callees/channels: `CALL LanguageBudgetManager.estimate_ram_bytes` x1.

Evidence lines: `systems/language/budget/manager.py:18 -> systems/language/budget/manager.py:LanguageBudgetManager.estimate_ram_bytes`.

```mermaid
flowchart LR
  nLanguageBudgetManager["LanguageBudgetManager (L5-32)"]
  nLanguageBudgetManager_assert_limits -->|"estimate_ram_bytes"| t_nLanguageBudgetManagerLanguageBudgetManager_estimate_ram_byte["LanguageBudgetManager.estimate_ram_bytes @systems/language/budget/manager.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_budget_manager_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_budget_manager_py
  i_nLanguageBudgetManager_assert_limitssystems_language_budget_m["LanguageBudgetManager.assert_limits"] --> nsystems_language_budget_manager_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_budget_manager_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_budget_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageBudgetManager.assert_limits` L18 -> `LanguageBudgetManager.estimate_ram_bytes` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monitors CPU/formatting execution time, RAM usage, and governs degradation.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LanguageBudgetManager.assert_limits` L16.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/config.py`

### Q1. WHAT IS IT?

- Path: `systems/language/config.py:1-31` (verified length 31 lines, 1224 bytes).
- Classes: `LanguageConfig` L5-16 (bases: object, 0 methods); `LanguageProviderConfig` L20-30 (bases: object, 0 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 10, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/config_loader.py` x2 (e.g. `LanguageConfig`); `systems/brain_builder.py` x1 (e.g. `LanguageConfig`); `systems/executive/supervisor.py` x1 (e.g. `LanguageConfig`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `LanguageConfig`); `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `LanguageConfig`); `systems/language/backup/system_pre_root_cause_fix.py` x1 (e.g. `LanguageConfig`); `systems/language/backup/system_pre_task001_1792522000.py` x1 (e.g. `LanguageConfig`); `systems/language/factory.py` x1 (e.g. `LanguageConfig`); `systems/language/system.py` x1 (e.g. `LanguageConfig`).

```mermaid
flowchart LR
  nLanguageConfig["LanguageConfig (L5-16)"]
  nLanguageProviderConfig["LanguageProviderConfig (L20-30)"]
  i_nSubsystemResolver_get_language_systemsystems_brain_builder_p["SubsystemResolver.get_language_system"] --> nsystems_language_config_py
  i_nLifecycleSupervisor__create_subsystem_instancesystems_execut["LifecycleSupervisor._create_subsystem_instance"] --> nsystems_language_config_py
  i_nSubsystemResolver_get_language_systemsystems_language_backup["SubsystemResolver.get_language_system"] --> nsystems_language_config_py
  i_nLanguageFactory_create_systemsystems_language_backup_factory["LanguageFactory.create_system"] --> nsystems_language_config_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_config_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_config_py
  i_nLanguageConfigLoader_load_configsystems_language_config_load["LanguageConfigLoader.load_config"] --> nsystems_language_config_py
  i_nLanguageConfigLoader_load_configsystems_language_config_load["LanguageConfigLoader.load_config"] --> nsystems_language_config_py
  i_nLanguageFactory_create_systemsystems_language_factory_py_157["LanguageFactory.create_system"] --> nsystems_language_config_py
  i_nLanguageSystem___init__systems_language_system_py_95____syst["LanguageSystem.__init__"] --> nsystems_language_config_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Read-only settings configuration for the Phase 13 Language System.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 10 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/config_loader.py`

### Q1. WHAT IS IT?

- Path: `systems/language/config_loader.py:1-44` (verified length 44 lines, 1658 bytes).
- Classes: `LanguageConfigLoader` L4-44 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL LanguageConfig` x2.

Evidence lines: `systems/language/config_loader.py:16 -> systems/language/config.py:LanguageConfig`, `systems/language/config_loader.py:44 -> systems/language/config.py:LanguageConfig`.

```mermaid
flowchart LR
  nLanguageConfigLoader["LanguageConfigLoader (L4-44)"]
  nLanguageConfigLoader_load_config -->|"LanguageConfig"| t_nLanguageConfigLanguageConfig["LanguageConfig @systems/language/config.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageConfigLoader.load_config` L16 -> `LanguageConfig` [CALL/LIVE_WIRED]
1. `LanguageConfigLoader.load_config` L44 -> `LanguageConfig` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Loads configuration options following the default -> file -> runtime -> session -> emergency hierarchy.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LanguageConfigLoader.load_config` L7.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/constants/metadata.py`

### Q1. WHAT IS IT?

- Path: `systems/language/constants/metadata.py:1-22` (verified length 22 lines, 498 bytes).
- Owned state: module-level definitions only (0 classes, 0 functions)
- Concurrency evidence: GLOBAL_MUTABLE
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

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **GLOBAL_MUTABLE x1** at systems/language/constants/metadata.py:9 — mutable module-level global shared across threads (Law 12 (single coherent World, no hidden mutable state))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: GLOBAL_MUTABLE(x1 @ 9).

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/conversation/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/language/conversation/manager.py:1-35` (verified length 35 lines, 1562 bytes).
- Classes: `ConversationManager` L9-35 (bases: IConversationManager, 5 methods).
- Owned state: instance attributes `ConversationManager._lock` L12, `ConversationManager._sessions` L13
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `ConversationManager.__init__`); `systems/language/conversation/manager.py` x2 (e.g. `ConversationManager._ensure_session`); `systems/language/factory.py` x2 (e.g. `ConversationManager.__init__`).

Outgoing callees/channels: `CALL ConversationSession.__init__` x2; `CALL ConversationSession` x2; `CALL ConversationManager._ensure_session` x2.

Evidence lines: `systems/language/conversation/manager.py:20 -> systems/language/conversation/session.py:ConversationSession.__init__`, `systems/language/conversation/manager.py:20 -> systems/language/conversation/session.py:ConversationSession`, `systems/language/conversation/manager.py:25 -> systems/language/conversation/manager.py:ConversationManager._ensure_session`, `systems/language/conversation/manager.py:29 -> systems/language/conversation/manager.py:ConversationManager._ensure_session`, `systems/language/conversation/manager.py:34 -> systems/language/conversation/session.py:ConversationSession.__init__`, `systems/language/conversation/manager.py:34 -> systems/language/conversation/session.py:ConversationSession`.

```mermaid
flowchart LR
  nConversationManager["ConversationManager (L9-35)"]
  nConversationManager__ensure_session -->|"__init__"| t_nConversationSessionConversationSession___init__["ConversationSession.__init__ @systems/language/conversation/session.py"]
  nConversationManager__ensure_session -->|"ConversationSession"| t_nConversationSessionConversationSession["ConversationSession @systems/language/conversation/session.py"]
  nConversationManager_get_session -->|"_ensure_session"| t_nConversationManagerConversationManager__ensure_session["ConversationManager._ensure_session @systems/language/conversation/manager.py"]
  nConversationManager_update_session -->|"_ensure_session"| t_nConversationManagerConversationManager__ensure_session["ConversationManager._ensure_session @systems/language/conversation/manager.py"]
  nConversationManager_advance_session_turn -->|"__init__"| t_nConversationSessionConversationSession___init__["ConversationSession.__init__ @systems/language/conversation/session.py"]
  nConversationManager_advance_session_turn -->|"ConversationSession"| t_nConversationSessionConversationSession["ConversationSession @systems/language/conversation/session.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_conversation_manager_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_conversation_manager_py
  i_nConversationManager_get_sessionsystems_language_conversation["ConversationManager.get_session"] --> nsystems_language_conversation_manager_py
  i_nConversationManager_update_sessionsystems_language_conversat["ConversationManager.update_session"] --> nsystems_language_conversation_manager_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_conversation_manager_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_conversation_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConversationManager._ensure_session` L20 -> `ConversationSession.__init__` [CALL/LIVE_WIRED]
1. `ConversationManager._ensure_session` L20 -> `ConversationSession` [CALL/LIVE_WIRED]
1. `ConversationManager.get_session` L25 -> `ConversationManager._ensure_session` [CALL/LIVE_WIRED]
1. `ConversationManager.update_session` L29 -> `ConversationManager._ensure_session` [CALL/LIVE_WIRED]
1. `ConversationManager.advance_session_turn` L34 -> `ConversationSession.__init__` [CALL/LIVE_WIRED]
1. `ConversationManager.advance_session_turn` L34 -> `ConversationSession` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinates active session logs, heap caches, and session retrievals.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConversationManager.get_session` L23, `ConversationManager.update_session` L27, `ConversationManager.advance_session_turn` L31.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/conversation/session.py`

### Q1. WHAT IS IT?

- Path: `systems/language/conversation/session.py:1-53` (verified length 53 lines, 2199 bytes).
- Classes: `ConversationSession` L5-52 (bases: object, 2 methods).
- Owned state: instance attributes `ConversationSession.state` L8
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/conversation/manager.py` x4 (e.g. `ConversationSession.__init__`).

Outgoing callees/channels: `CALL DialogueState` x2.

Evidence lines: `systems/language/conversation/session.py:8 -> systems/language/models.py:DialogueState`, `systems/language/conversation/session.py:31 -> systems/language/models.py:DialogueState`.

```mermaid
flowchart LR
  nConversationSession["ConversationSession (L5-52)"]
  nConversationSession___init__ -->|"DialogueState"| t_nDialogueStateDialogueState["DialogueState @systems/language/models.py"]
  nConversationSession_advance_turn -->|"DialogueState"| t_nDialogueStateDialogueState["DialogueState @systems/language/models.py"]
  i_nConversationManager__ensure_sessionsystems_language_conversa["ConversationManager._ensure_session"] --> nsystems_language_conversation_session_py
  i_nConversationManager__ensure_sessionsystems_language_conversa["ConversationManager._ensure_session"] --> nsystems_language_conversation_session_py
  i_nConversationManager_advance_session_turnsystems_language_con["ConversationManager.advance_session_turn"] --> nsystems_language_conversation_session_py
  i_nConversationManager_advance_session_turnsystems_language_con["ConversationManager.advance_session_turn"] --> nsystems_language_conversation_session_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConversationSession.__init__` L8 -> `DialogueState` [CALL/LIVE_WIRED]
1. `ConversationSession.advance_turn` L31 -> `DialogueState` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages an active dialogue session, updating lifecycle and turn offsets.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConversationSession.advance_turn` L30.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/language/exceptions.py:1-23` (verified length 23 lines, 738 bytes).
- Classes: `LanguageError` L1-3 (bases: Exception, 0 methods); `PromptCompositionError` L5-7 (bases: LanguageError, 0 methods); `SessionNotFoundError` L9-11 (bases: LanguageError, 0 methods); `SafetyFilterViolation` L13-15 (bases: LanguageError, 0 methods); `BudgetExceededError` L17-19 (bases: LanguageError, 0 methods); `ProviderAdapterError` L21-23 (bases: LanguageError, 0 methods).
- Owned state: module-level definitions only (6 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 44, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/system_pre_root_cause_fix.py` x10 (e.g. `SessionNotFoundError`); `systems/language/backup/system_pre_task001_1792522000.py` x10 (e.g. `SessionNotFoundError`); `systems/language/system.py` x9 (e.g. `SessionNotFoundError`); `systems/language/providers/translation.py` x7 (e.g. `ProviderAdapterError`); `systems/language/providers/reasoning.py` x6 (e.g. `ProviderAdapterError`); `systems/language/prompts/compositor.py` x2 (e.g. `PromptCompositionError`).

```mermaid
flowchart LR
  nLanguageError["LanguageError (L1-3)"]
  nPromptCompositionError["PromptCompositionError (L5-7)"]
  nSessionNotFoundError["SessionNotFoundError (L9-11)"]
  nSafetyFilterViolation["SafetyFilterViolation (L13-15)"]
  nBudgetExceededError["BudgetExceededError (L17-19)"]
  nProviderAdapterError["ProviderAdapterError (L21-23)"]
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_tas["LanguageSystem.execute"] --> nsystems_language_exceptions_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_tas["LanguageSystem.execute"] --> nsystems_language_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception class for the Language System.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 44 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/factory.py`

### Q1. WHAT IS IT?

- Path: `systems/language/factory.py:1-159` (verified length 159 lines, 8624 bytes).
- Classes: `LanguageFactory` L30-159 (bases: object, 2 methods).
- Owned state: SQLite handle(s) ['_canonical_lang_db = os.path.normpath(os.path.join(_project_root, "data", "language_history.db"))', '_subsystem_lang_db = os.path.join(_subsystem_dir, "data", "language_history.db")']
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 92.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x1 (e.g. `LanguageFactory.create_system`); `systems/executive/supervisor.py` x1 (e.g. `LanguageFactory.create_system`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `LanguageFactory.create_system`).

Outgoing callees/channels: `CALL LanguageRegistry.register_provider` x27; `CALL LanguageRegistry.get_provider` x2; `CALL LanguageRegistry.__init__` x1; `CALL LanguageRegistry` x1; `CALL LanguageBudgetManager.__init__` x1; `CALL LanguageBudgetManager` x1; `CALL LanguageStatisticsTracker.__init__` x1; `CALL LanguageStatisticsTracker` x1; `CALL LanguageHealthMonitor.__init__` x1; `CALL LanguageHealthMonitor` x1; `CALL LanguageHooksRegistry.__init__` x1; `CALL LanguageHooksRegistry` x1.

Evidence lines: `systems/language/factory.py:37 -> systems/language/registry.py:LanguageRegistry.__init__`, `systems/language/factory.py:37 -> systems/language/registry.py:LanguageRegistry`, `systems/language/factory.py:40 -> systems/language/budget/manager.py:LanguageBudgetManager.__init__`, `systems/language/factory.py:40 -> systems/language/budget/manager.py:LanguageBudgetManager`, `systems/language/factory.py:41 -> systems/language/registry.py:LanguageRegistry.register_provider`, `systems/language/factory.py:44 -> systems/language/statistics/tracker.py:LanguageStatisticsTracker.__init__`, `systems/language/factory.py:44 -> systems/language/statistics/tracker.py:LanguageStatisticsTracker`, `systems/language/factory.py:45 -> systems/language/registry.py:LanguageRegistry.register_provider`.

```mermaid
flowchart LR
  nLanguageFactory["LanguageFactory (L30-159)"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageRegistryLanguageRegistry___init__["LanguageRegistry.__init__ @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"LanguageRegistry"| t_nLanguageRegistryLanguageRegistry["LanguageRegistry @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageBudgetManagerLanguageBudgetManager___init__["LanguageBudgetManager.__init__ @systems/language/budget/manager.py"]
  nLanguageFactory_create_default_registry -->|"LanguageBudgetManager"| t_nLanguageBudgetManagerLanguageBudgetManager["LanguageBudgetManager @systems/language/budget/manager.py"]
  nLanguageFactory_create_default_registry -->|"register_provider"| t_nLanguageRegistryLanguageRegistry_register_provider["LanguageRegistry.register_provider @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageStatisticsTrackerLanguageStatisticsTracker___init__["LanguageStatisticsTracker.__init__ @systems/language/statistics/tracker.py"]
  nLanguageFactory_create_default_registry -->|"LanguageStatisticsTracker"| t_nLanguageStatisticsTrackerLanguageStatisticsTracker["LanguageStatisticsTracker @systems/language/statistics/tracker.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageHealthMonitorLanguageHealthMonitor___init__["LanguageHealthMonitor.__init__ @systems/language/health/monitor.py"]
  nLanguageFactory_create_default_registry -->|"LanguageHealthMonitor"| t_nLanguageHealthMonitorLanguageHealthMonitor["LanguageHealthMonitor @systems/language/health/monitor.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageHooksRegistryLanguageHooksRegistry___init__["LanguageHooksRegistry.__init__ @systems/language/hooks/registry.py"]
  nLanguageFactory_create_default_registry -->|"LanguageHooksRegistry"| t_nLanguageHooksRegistryLanguageHooksRegistry["LanguageHooksRegistry @systems/language/hooks/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nSQLiteLanguageHistoryBackendSQLiteLanguageHistoryBackend___i["SQLiteLanguageHistoryBackend.__init__ @systems/language/history/backend.py"]
  nLanguageFactory_create_default_registry -->|"SQLiteLanguageHistoryBackend"| t_nSQLiteLanguageHistoryBackendSQLiteLanguageHistoryBackend["SQLiteLanguageHistoryBackend @systems/language/history/backend.py"]
  nLanguageFactory_create_default_registry -->|"register_history_backend"| t_nLanguageRegistryLanguageRegistry_register_history_backend["LanguageRegistry.register_history_backend @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nPromptManagerPromptManager___init__["PromptManager.__init__ @systems/language/prompts/manager.py"]
  nLanguageFactory_create_default_registry -->|"PromptManager"| t_nPromptManagerPromptManager["PromptManager @systems/language/prompts/manager.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nPromptCompositorPromptCompositor___init__["PromptCompositor.__init__ @systems/language/prompts/compositor.py"]
  nLanguageFactory_create_default_registry -->|"PromptCompositor"| t_nPromptCompositorPromptCompositor["PromptCompositor @systems/language/prompts/compositor.py"]
  nLanguageFactory_create_default_registry -->|"register_prompt_builder"| t_nLanguageRegistryLanguageRegistry_register_prompt_builder["LanguageRegistry.register_prompt_builder @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nLanguageFactory_create_default_registry -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nMorphologyEngineMorphologyEngine___init__["MorphologyEngine.__init__ @systems/language/foundation/morphology_engine.py"]
  nLanguageFactory_create_default_registry -->|"MorphologyEngine"| t_nMorphologyEngineMorphologyEngine["MorphologyEngine @systems/language/foundation/morphology_engine.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nGrammarEngineGrammarEngine___init__["GrammarEngine.__init__ @systems/language/foundation/grammar_engine.py"]
  nLanguageFactory_create_default_registry -->|"GrammarEngine"| t_nGrammarEngineGrammarEngine["GrammarEngine @systems/language/foundation/grammar_engine.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nLanguageFactory_create_default_registry -->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nCommunicationPolicyEngineCommunicationPolicyEngine___init__["CommunicationPolicyEngine.__init__ @systems/language/foundation/communication_policy_engine.py"]
  nLanguageFactory_create_default_registry -->|"CommunicationPolicyEngine"| t_nCommunicationPolicyEngineCommunicationPolicyEngine["CommunicationPolicyEngine @systems/language/foundation/communication_policy_engine.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nDialogueContinuityEngineDialogueContinuityEngine___init__["DialogueContinuityEngine.__init__ @systems/language/foundation/dialogue_continuity_engine.py"]
  nLanguageFactory_create_default_registry -->|"DialogueContinuityEngine"| t_nDialogueContinuityEngineDialogueContinuityEngine["DialogueContinuityEngine @systems/language/foundation/dialogue_continuity_engine.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.__init__ @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageFactory_create_default_registry -->|"LanguageKnowledgeAcquisitionEngine"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageFactory_create_default_registry -->|"LanguageIngestion"| t_nLanguageIngestionLanguageIngestion["LanguageIngestion @systems/language/pipeline/ingestion.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nIntentParserIntentParser___init__["IntentParser.__init__ @systems/language/pipeline/parser.py"]
  nLanguageFactory_create_default_registry -->|"IntentParser"| t_nIntentParserIntentParser["IntentParser @systems/language/pipeline/parser.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nMessageInterpreterMessageInterpreter___init__["MessageInterpreter.__init__ @systems/language/pipeline/parser.py"]
  nLanguageFactory_create_default_registry -->|"MessageInterpreter"| t_nMessageInterpreterMessageInterpreter["MessageInterpreter @systems/language/pipeline/parser.py"]
  nLanguageFactory_create_default_registry -->|"StrategyPlanner"| t_nStrategyPlannerStrategyPlanner["StrategyPlanner @systems/language/pipeline/planner.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nClarificationEngineClarificationEngine___init__["ClarificationEngine.__init__ @systems/language/pipeline/clarification.py"]
  nLanguageFactory_create_default_registry -->|"ClarificationEngine"| t_nClarificationEngineClarificationEngine["ClarificationEngine @systems/language/pipeline/clarification.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nGroundingValidatorGroundingValidator___init__["GroundingValidator.__init__ @systems/language/pipeline/grounding.py"]
  nLanguageFactory_create_default_registry -->|"GroundingValidator"| t_nGroundingValidatorGroundingValidator["GroundingValidator @systems/language/pipeline/grounding.py"]
  nLanguageFactory_create_default_registry -->|"ResponseValidator"| t_nResponseValidatorResponseValidator["ResponseValidator @systems/language/pipeline/response_validator.py"]
  nLanguageFactory_create_default_registry -->|"OutputFormatter"| t_nOutputFormatterOutputFormatter["OutputFormatter @systems/language/pipeline/formatter.py"]
  nLanguageFactory_create_default_registry -->|"SafetyFilter"| t_nSafetyFilterSafetyFilter["SafetyFilter @systems/language/pipeline/safety.py"]
  nLanguageFactory_create_default_registry -->|"register_parser"| t_nLanguageRegistryLanguageRegistry_register_parser["LanguageRegistry.register_parser @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"register_formatter"| t_nLanguageRegistryLanguageRegistry_register_formatter["LanguageRegistry.register_formatter @systems/language/registry.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nConversationManagerConversationManager___init__["ConversationManager.__init__ @systems/language/conversation/manager.py"]
  nLanguageFactory_create_default_registry -->|"ConversationManager"| t_nConversationManagerConversationManager["ConversationManager @systems/language/conversation/manager.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nReasoningProviderReasoningProvider___init__["ReasoningProvider.__init__ @systems/language/providers/reasoning.py"]
  nLanguageFactory_create_default_registry -->|"ReasoningProvider"| t_nReasoningProviderReasoningProvider["ReasoningProvider @systems/language/providers/reasoning.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nTranslationProviderTranslationProvider___init__["TranslationProvider.__init__ @systems/language/providers/translation.py"]
  nLanguageFactory_create_default_registry -->|"TranslationProvider"| t_nTranslationProviderTranslationProvider["TranslationProvider @systems/language/providers/translation.py"]
  nLanguageFactory_create_default_registry -->|"__init__"| t_nPromptValidatorPromptValidator___init__["PromptValidator.__init__ @systems/language/validation/prompt_validator.py"]
  nLanguageFactory_create_default_registry -->|"PromptValidator"| t_nPromptValidatorPromptValidator["PromptValidator @systems/language/validation/prompt_validator.py"]
  nLanguageFactory_create_default_registry -->|"ProviderValidator"| t_nProviderValidatorProviderValidator["ProviderValidator @systems/language/validation/provider_validator.py"]
  i_nSubsystemResolver_get_language_systemsystems_brain_builder_p["SubsystemResolver.get_language_system"] --> nsystems_language_factory_py
  i_nLifecycleSupervisor__create_subsystem_instancesystems_execut["LifecycleSupervisor._create_subsystem_instance"] --> nsystems_language_factory_py
  i_nSubsystemResolver_get_language_systemsystems_language_backup["SubsystemResolver.get_language_system"] --> nsystems_language_factory_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageFactory.create_default_registry` L37 -> `LanguageRegistry.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L37 -> `LanguageRegistry` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L40 -> `LanguageBudgetManager.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L40 -> `LanguageBudgetManager` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L41 -> `LanguageRegistry.register_provider` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L44 -> `LanguageStatisticsTracker.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L44 -> `LanguageStatisticsTracker` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L45 -> `LanguageRegistry.register_provider` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L48 -> `LanguageHealthMonitor.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L48 -> `LanguageHealthMonitor` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L49 -> `LanguageRegistry.register_provider` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L52 -> `LanguageHooksRegistry.__init__` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L52 -> `LanguageHooksRegistry` [CALL/LIVE_WIRED]
1. `LanguageFactory.create_default_registry` L53 -> `LanguageRegistry.register_provider` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Dependency Injection assembler for the Phase 13 Language System. Builds registries, resolves components, and wires up orchestrators.*.
- [INFERRED] The file is a systems module wired through 36 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 92 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SQLITE_HANDLE(x2 @ 58,59).
- Dead callables in this file: `LanguageFactory.create_default_registry` L36.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/foundation/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *ULTRON Language Foundation Subsystem (Phases L1, L2, L3, L4, L5, L6, and L7) Meaning, Lexicon, Grammar/Morphology, Realization, Communication Policy, Dialogue Continuity, and Acquisition*

- Path: `systems/language/foundation/__init__.py:1-145` (verified length 145 lines, 3847 bytes).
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

- [INFERRED] Stated intent: *ULTRON Language Foundation Subsystem (Phases L1, L2, L3, L4, L5, L6, and L7) Meaning, Lexicon, Grammar/Morphology, Realization, Communication Policy, Dialogue Continuity, and Acquisition*.
- [INFERRED] The file is a systems module wired through 57 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/foundation/acquisition_models.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LANGUAGE FOUNDATION PHASE L7 LANGUAGE KNOWLEDGE ACQUISITION, VERIFICATION & SELF-LEARNING MODELS =============*

- Path: `systems/language/foundation/acquisition_models.py:1-298` (verified length 298 lines, 14831 bytes).
- Classes: `LanguageKnowledgeGapType` L24-40 (bases: str,Enum, 1 methods); `LanguageKnowledgeGap` L44-77 (bases: object, 1 methods); `AcquisitionDecisionType` L80-93 (bases: str,Enum, 1 methods); `LanguageAcquisitionDecision` L97-122 (bases: object, 1 methods); `LanguageCandidate` L126-164 (bases: object, 1 methods); `LanguageVerificationStatus` L167-181 (bases: str,Enum, 1 methods); `LanguageVerificationResult` L185-222 (bases: object, 1 methods); `LanguageLearningProposal` L226-260 (bases: object, 1 methods); `LanguageKnowledgeRevision` L264-298 (bases: object, 1 methods).
- Owned state: module-level definitions only (9 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 33, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/foundation/knowledge_acquisition_engine.py` x17 (e.g. `LanguageKnowledgeGap`); `systems/language/serialization/deserializer.py` x9 (e.g. `LanguageKnowledgeGap`); `systems/language/system.py` x3 (e.g. `LanguageKnowledgeGap`); `systems/language/backup/system_pre_root_cause_fix.py` x2 (e.g. `LanguageKnowledgeGap`); `systems/language/backup/system_pre_task001_1792522000.py` x2 (e.g. `LanguageKnowledgeGap`).

```mermaid
flowchart LR
  nLanguageKnowledgeGapType["LanguageKnowledgeGapType (L24-40)"]
  nLanguageKnowledgeGap["LanguageKnowledgeGap (L44-77)"]
  nAcquisitionDecisionType["AcquisitionDecisionType (L80-93)"]
  nLanguageAcquisitionDecision["LanguageAcquisitionDecision (L97-122)"]
  nLanguageCandidate["LanguageCandidate (L126-164)"]
  nLanguageVerificationStatus["LanguageVerificationStatus (L167-181)"]
  nLanguageVerificationResult["LanguageVerificationResult (L185-222)"]
  nLanguageLearningProposal["LanguageLearningProposal (L226-260)"]
  nLanguageKnowledgeRevision["LanguageKnowledgeRevision (L264-298)"]
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageSystem__register_epistemic_gap_and_respondsystems_la["LanguageSystem._register_epistemic_gap_and_respond"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_tas["LanguageSystem.execute"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageSystem__register_epistemic_gap_and_respondsystems_la["LanguageSystem._register_epistemic_gap_and_respond"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageKnowledgeAcquisitionEngine_detect_lexeme_gapsystems_["LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageKnowledgeAcquisitionEngine_detect_word_form_gapsyste["LanguageKnowledgeAcquisitionEngine.detect_word_form_gap"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageKnowledgeAcquisitionEngine_evaluate_acquisition_deci["LanguageKnowledgeAcquisitionEngine.evaluate_acquisition_decision"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageKnowledgeAcquisitionEngine_evaluate_acquisition_deci["LanguageKnowledgeAcquisitionEngine.evaluate_acquisition_decision"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageKnowledgeAcquisitionEngine_evaluate_acquisition_deci["LanguageKnowledgeAcquisitionEngine.evaluate_acquisition_decision"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageKnowledgeAcquisitionEngine_evaluate_acquisition_deci["LanguageKnowledgeAcquisitionEngine.evaluate_acquisition_decision"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageKnowledgeAcquisitionEngine_acquire_candidatesystems_["LanguageKnowledgeAcquisitionEngine.acquire_candidate"] --> nsystems_language_foundation_acquisition_models_py
  i_nLanguageKnowledgeAcquisitionEngine_verify_candidatesystems_l["LanguageKnowledgeAcquisitionEngine.verify_candidate"] --> nsystems_language_foundation_acquisition_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LANGUAGE FOUNDATION PHASE L7 LANGUAGE KNOWLEDGE ACQUISITION, VERIFICATION & SELF-LEARNING MODELS =============*.
- [INFERRED] Class-level contract: *Classification of detected missing language knowledge.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 33 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/foundation/communication_policy_engine.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — COMMUNICATION POLICY ENGINE (PHASE L5) DETERMINISTIC COMMUNICATION DECISION & RESPONSE SELECTION ENGINE ======*

- Path: `systems/language/foundation/communication_policy_engine.py:1-276` (verified length 276 lines, 11613 bytes).
- Classes: `CommunicationPolicyEngine` L34-276 (bases: object, 4 methods).
- Owned state: instance attributes `CommunicationPolicyEngine.realizer` L44, `CommunicationPolicyEngine.default_policy` L45
- Concurrency evidence: none detected
- In-edges: 8, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/system.py` x3 (e.g. `CommunicationPolicyEngine.__init__`); `systems/language/factory.py` x2 (e.g. `CommunicationPolicyEngine.__init__`); `systems/language/foundation/communication_policy_engine.py` x2 (e.g. `CommunicationPolicyEngine.evaluate_policy`); `systems/language/foundation/dialogue_continuity_engine.py` x1 (e.g. `CommunicationPolicyEngine.process_and_realize`).

Outgoing callees/channels: `CALL DeterministicLanguageRealizer.__init__` x1; `CALL DeterministicLanguageRealizer` x1; `CALL CommunicationPolicy` x1; `CALL CommunicationDecision` x1; `CALL SentencePlan` x1; `CALL CommunicationPolicyEngine.evaluate_policy` x1; `CALL CommunicationPolicyEngine.generate_sentence_plan` x1; `CALL CommunicationPolicyResult` x1.

Evidence lines: `systems/language/foundation/communication_policy_engine.py:44 -> systems/language/foundation/language_realizer.py:DeterministicLanguageRealizer.__init__`, `systems/language/foundation/communication_policy_engine.py:44 -> systems/language/foundation/language_realizer.py:DeterministicLanguageRealizer`, `systems/language/foundation/communication_policy_engine.py:45 -> systems/language/foundation/policy_models.py:CommunicationPolicy`, `systems/language/foundation/communication_policy_engine.py:197 -> systems/language/foundation/policy_models.py:CommunicationDecision`, `systems/language/foundation/communication_policy_engine.py:242 -> systems/language/foundation/meaning_models.py:SentencePlan`, `systems/language/foundation/communication_policy_engine.py:262 -> systems/language/foundation/communication_policy_engine.py:CommunicationPolicyEngine.evaluate_policy`, `systems/language/foundation/communication_policy_engine.py:263 -> systems/language/foundation/communication_policy_engine.py:CommunicationPolicyEngine.generate_sentence_plan`, `systems/language/foundation/communication_policy_engine.py:269 -> systems/language/foundation/policy_models.py:CommunicationPolicyResult`.

```mermaid
flowchart LR
  nCommunicationPolicyEngine["CommunicationPolicyEngine (L34-276)"]
  nCommunicationPolicyEngine___init__ -->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nCommunicationPolicyEngine___init__ -->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nCommunicationPolicyEngine___init__ -->|"CommunicationPolicy"| t_nCommunicationPolicyCommunicationPolicy["CommunicationPolicy @systems/language/foundation/policy_models.py"]
  nCommunicationPolicyEngine_evaluate_policy -->|"CommunicationDecision"| t_nCommunicationDecisionCommunicationDecision["CommunicationDecision @systems/language/foundation/policy_models.py"]
  nCommunicationPolicyEngine_generate_sentence_plan -->|"SentencePlan"| t_nSentencePlanSentencePlan["SentencePlan @systems/language/foundation/meaning_models.py"]
  nCommunicationPolicyEngine_process_and_realize -->|"evaluate_policy"| t_nCommunicationPolicyEngineCommunicationPolicyEngine_evaluate_["CommunicationPolicyEngine.evaluate_policy @systems/language/foundation/communication_policy_engine.py"]
  nCommunicationPolicyEngine_process_and_realize -->|"generate_sentence_plan"| t_nCommunicationPolicyEngineCommunicationPolicyEngine_generate_["CommunicationPolicyEngine.generate_sentence_plan @systems/language/foundation/communication_policy_engine.py"]
  nCommunicationPolicyEngine_process_and_realize -->|"CommunicationPolicyResult"| t_nCommunicationPolicyResultCommunicationPolicyResult["CommunicationPolicyResult @systems/language/foundation/policy_models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_communication_policy_engine_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_communication_policy_engine_py
  i_nCommunicationPolicyEngine_process_and_realizesystems_languag["CommunicationPolicyEngine.process_and_realize"] --> nsystems_language_foundation_communication_policy_engine_py
  i_nCommunicationPolicyEngine_process_and_realizesystems_languag["CommunicationPolicyEngine.process_and_realize"] --> nsystems_language_foundation_communication_policy_engine_py
  i_nDialogueContinuityEngine_process_turn_and_policysystems_lang["DialogueContinuityEngine.process_turn_and_policy"] --> nsystems_language_foundation_communication_policy_engine_py
  i_nLanguageSystem___init__systems_language_system_py_131____sys["LanguageSystem.__init__"] --> nsystems_language_foundation_communication_policy_engine_py
  i_nLanguageSystem___init__systems_language_system_py_131____sys["LanguageSystem.__init__"] --> nsystems_language_foundation_communication_policy_engine_py
  i_nLanguageSystem__realize_meaning_via_foundationsystems_langua["LanguageSystem._realize_meaning_via_foundation"] --> nsystems_language_foundation_communication_policy_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `CommunicationPolicyEngine.__init__` L44 -> `DeterministicLanguageRealizer.__init__` [CALL/LIVE_WIRED]
1. `CommunicationPolicyEngine.__init__` L44 -> `DeterministicLanguageRealizer` [CALL/LIVE_WIRED]
1. `CommunicationPolicyEngine.__init__` L45 -> `CommunicationPolicy` [CALL/LIVE_WIRED]
1. `CommunicationPolicyEngine.evaluate_policy` L197 -> `CommunicationDecision` [CALL/LIVE_WIRED]
1. `CommunicationPolicyEngine.generate_sentence_plan` L242 -> `SentencePlan` [CALL/LIVE_WIRED]
1. `CommunicationPolicyEngine.process_and_realize` L262 -> `CommunicationPolicyEngine.evaluate_policy` [CALL/LIVE_WIRED]
1. `CommunicationPolicyEngine.process_and_realize` L263 -> `CommunicationPolicyEngine.generate_sentence_plan` [CALL/LIVE_WIRED]
1. `CommunicationPolicyEngine.process_and_realize` L269 -> `CommunicationPolicyResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — COMMUNICATION POLICY ENGINE (PHASE L5) DETERMINISTIC COMMUNICATION DECISION & RESPONSE SELECTION ENGINE ======*.
- [INFERRED] Class-level contract: *Deterministic communication policy and response selection engine for Phase L5.*.
- [INFERRED] The file is a systems module wired through 12 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 8 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/foundation/dialogue_continuity_engine.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — DIALOGUE CONTINUITY ENGINE (PHASE L6) DETERMINISTIC CONVERSATION TRACKING & ANAPHORA REFERENCE RESOLUTION ====*

- Path: `systems/language/foundation/dialogue_continuity_engine.py:1-347` (verified length 347 lines, 13765 bytes).
- Classes: `DialogueContinuityEngine` L39-347 (bases: object, 7 methods).
- Owned state: instance attributes `DialogueContinuityEngine._sessions` L47, `DialogueContinuityEngine.lexical_store` L48
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 24.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/foundation/dialogue_continuity_engine.py` x5 (e.g. `DialogueContinuityEngine.get_or_create_context`); `systems/language/system.py` x5 (e.g. `DialogueContinuityEngine.__init__`); `systems/language/factory.py` x2 (e.g. `DialogueContinuityEngine.__init__`).

Outgoing callees/channels: `CALL DialogueReference` x7; `CALL ResolutionEvidence` x4; `CALL DialogueContinuityContext` x2; `CALL DialogueContinuityEngine.get_or_create_context` x2; `CALL DialogueContinuityEngine.resolve_reference` x2; `CALL LexicalKnowledgeStore.__init__` x1; `CALL LexicalKnowledgeStore` x1; `CALL LexicalKnowledgeStore.get_category_items` x1; `CALL DialogueTurn` x1; `CALL MeaningRepresentation` x1; `CALL DialogueContinuityEngine.enrich_meaning` x1; `CALL CommunicationPolicyEngine.process_and_realize` x1.

Evidence lines: `systems/language/foundation/dialogue_continuity_engine.py:51 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/foundation/dialogue_continuity_engine.py:51 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/foundation/dialogue_continuity_engine.py:56 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.get_category_items`, `systems/language/foundation/dialogue_continuity_engine.py:68 -> systems/language/foundation/dialogue_models.py:DialogueContinuityContext`, `systems/language/foundation/dialogue_continuity_engine.py:88 -> systems/language/foundation/dialogue_continuity_engine.py:DialogueContinuityEngine.get_or_create_context`, `systems/language/foundation/dialogue_continuity_engine.py:94 -> systems/language/foundation/dialogue_models.py:DialogueTurn`, `systems/language/foundation/dialogue_continuity_engine.py:122 -> systems/language/foundation/dialogue_models.py:DialogueContinuityContext`, `systems/language/foundation/dialogue_continuity_engine.py:147 -> systems/language/foundation/dialogue_continuity_engine.py:DialogueContinuityEngine.get_or_create_context`.

```mermaid
flowchart LR
  nDialogueContinuityEngine["DialogueContinuityEngine (L39-347)"]
  nDialogueContinuityEngine___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nDialogueContinuityEngine___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nDialogueContinuityEngine_anaphoric_pronouns -.->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nDialogueContinuityEngine_get_or_create_context -->|"DialogueContinuityContext"| t_nDialogueContinuityContextDialogueContinuityContext["DialogueContinuityContext @systems/language/foundation/dialogue_models.py"]
  nDialogueContinuityEngine_record_turn -->|"get_or_create_context"| t_nDialogueContinuityEngineDialogueContinuityEngine_get_or_crea["DialogueContinuityEngine.get_or_create_context @systems/language/foundation/dialogue_continuity_engine.py"]
  nDialogueContinuityEngine_record_turn -->|"DialogueTurn"| t_nDialogueTurnDialogueTurn["DialogueTurn @systems/language/foundation/dialogue_models.py"]
  nDialogueContinuityEngine_record_turn -->|"DialogueContinuityContext"| t_nDialogueContinuityContextDialogueContinuityContext["DialogueContinuityContext @systems/language/foundation/dialogue_models.py"]
  nDialogueContinuityEngine_resolve_reference -->|"get_or_create_context"| t_nDialogueContinuityEngineDialogueContinuityEngine_get_or_crea["DialogueContinuityEngine.get_or_create_context @systems/language/foundation/dialogue_continuity_engine.py"]
  nDialogueContinuityEngine_resolve_reference -->|"DialogueReference"| t_nDialogueReferenceDialogueReference["DialogueReference @systems/language/foundation/dialogue_models.py"]
  nDialogueContinuityEngine_resolve_reference -->|"ResolutionEvidence"| t_nResolutionEvidenceResolutionEvidence["ResolutionEvidence @systems/language/foundation/dialogue_models.py"]
  nDialogueContinuityEngine_enrich_meaning -->|"resolve_reference"| t_nDialogueContinuityEngineDialogueContinuityEngine_resolve_ref["DialogueContinuityEngine.resolve_reference @systems/language/foundation/dialogue_continuity_engine.py"]
  nDialogueContinuityEngine_enrich_meaning -->|"MeaningRepresentation"| t_nMeaningRepresentationMeaningRepresentation["MeaningRepresentation @systems/language/foundation/meaning_models.py"]
  nDialogueContinuityEngine_process_turn_and_policy -->|"enrich_meaning"| t_nDialogueContinuityEngineDialogueContinuityEngine_enrich_mean["DialogueContinuityEngine.enrich_meaning @systems/language/foundation/dialogue_continuity_engine.py"]
  nDialogueContinuityEngine_process_turn_and_policy -->|"process_and_realize"| t_nCommunicationPolicyEngineCommunicationPolicyEngine_process_a["CommunicationPolicyEngine.process_and_realize @systems/language/foundation/communication_policy_engine.py"]
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nDialogueContinuityEngine_record_turnsystems_language_foundat["DialogueContinuityEngine.record_turn"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nDialogueContinuityEngine_enrich_meaningsystems_language_foun["DialogueContinuityEngine.enrich_meaning"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nDialogueContinuityEngine_enrich_meaningsystems_language_foun["DialogueContinuityEngine.enrich_meaning"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nDialogueContinuityEngine_process_turn_and_policysystems_lang["DialogueContinuityEngine.process_turn_and_policy"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nLanguageSystem___init__systems_language_system_py_134____sys["LanguageSystem.__init__"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nLanguageSystem___init__systems_language_system_py_134____sys["LanguageSystem.__init__"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nLanguageSystem__get_recent_turns_for_sessionsystems_language["LanguageSystem._get_recent_turns_for_session"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nLanguageSystem__realize_meaning_via_foundationsystems_langua["LanguageSystem._realize_meaning_via_foundation"] --> nsystems_language_foundation_dialogue_continuity_engine_py
  i_nLanguageSystem_executesystems_language_system_py_1008____sys["LanguageSystem.execute"] --> nsystems_language_foundation_dialogue_continuity_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DialogueContinuityEngine.__init__` L51 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.__init__` L51 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.anaphoric_pronouns` L56 -> `LexicalKnowledgeStore.get_category_items` [CALL/CONDITIONAL]
1. `DialogueContinuityEngine.get_or_create_context` L68 -> `DialogueContinuityContext` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.record_turn` L88 -> `DialogueContinuityEngine.get_or_create_context` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.record_turn` L94 -> `DialogueTurn` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.record_turn` L122 -> `DialogueContinuityContext` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.resolve_reference` L147 -> `DialogueContinuityEngine.get_or_create_context` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.resolve_reference` L155 -> `DialogueReference` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.resolve_reference` L171 -> `ResolutionEvidence` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.resolve_reference` L179 -> `DialogueReference` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.resolve_reference` L188 -> `DialogueReference` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.resolve_reference` L207 -> `ResolutionEvidence` [CALL/LIVE_WIRED]
1. `DialogueContinuityEngine.resolve_reference` L218 -> `DialogueReference` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — DIALOGUE CONTINUITY ENGINE (PHASE L6) DETERMINISTIC CONVERSATION TRACKING & ANAPHORA REFERENCE RESOLUTION ====*.
- [INFERRED] Class-level contract: *Deterministic conversation and dialogue continuity engine for Phase L6. Contains zero hardcoded pronoun lists in Python code; resolves referents from LexicalKnowledgeStore hydrated by Executive from L*.
- [INFERRED] The file is a systems module wired through 15 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 24 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DialogueContinuityEngine.anaphoric_pronouns` L54, `DialogueContinuityEngine.process_turn_and_policy` L335.
- 1 conditional wire(s) fire only under feature/config guards: LexicalKnowledgeStore.get_category_items.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/foundation/dialogue_models.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LANGUAGE FOUNDATION L6 DIALOGUE MODELS CANONICAL CONVERSATION & DIALOGUE CONTINUITY DATA STRUCTURES ==========*

- Path: `systems/language/foundation/dialogue_models.py:1-190` (verified length 190 lines, 9228 bytes).
- Classes: `ReferenceResolutionStatus` L27-42 (bases: str,Enum, 1 methods); `ResolutionEvidence` L50-71 (bases: object, 1 methods); `DialogueReference` L79-112 (bases: object, 1 methods); `DialogueTurn` L120-155 (bases: object, 1 methods); `DialogueContinuityContext` L163-190 (bases: object, 1 methods).
- Owned state: module-level definitions only (5 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 15, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/foundation/dialogue_continuity_engine.py` x14 (e.g. `DialogueContinuityContext`); `systems/language/serialization/deserializer.py` x1 (e.g. `ReferenceResolutionStatus.from_string`).

```mermaid
flowchart LR
  nReferenceResolutionStatus["ReferenceResolutionStatus (L27-42)"]
  nResolutionEvidence["ResolutionEvidence (L50-71)"]
  nDialogueReference["DialogueReference (L79-112)"]
  nDialogueTurn["DialogueTurn (L120-155)"]
  nDialogueContinuityContext["DialogueContinuityContext (L163-190)"]
  i_nDialogueContinuityEngine_get_or_create_contextsystems_langua["DialogueContinuityEngine.get_or_create_context"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_record_turnsystems_language_foundat["DialogueContinuityEngine.record_turn"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_record_turnsystems_language_foundat["DialogueContinuityEngine.record_turn"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_models_py
  i_nDialogueContinuityEngine_resolve_referencesystems_language_f["DialogueContinuityEngine.resolve_reference"] --> nsystems_language_foundation_dialogue_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LANGUAGE FOUNDATION L6 DIALOGUE MODELS CANONICAL CONVERSATION & DIALOGUE CONTINUITY DATA STRUCTURES ==========*.
- [INFERRED] Class-level contract: *Status of an anaphoric or contextual reference resolution.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 15 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/foundation/grammar_engine.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — GRAMMAR ENGINE (PHASE L3) DETERMINISTIC SYNTACTIC STRUCTURING & AGREEMENT ENFORCEMENT ENGINE =================*

- Path: `systems/language/foundation/grammar_engine.py:1-447` (verified length 447 lines, 19267 bytes).
- Classes: `GrammarEngine` L36-446 (bases: object, 9 methods).
- Owned state: instance attributes `GrammarEngine.morphology_engine` L48, `GrammarEngine.lexical_store` L49, `GrammarEngine._rules` L50, `GrammarEngine._rule_markers` L51
- Concurrency evidence: none detected
- In-edges: 18, out-edges: 16.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/foundation/grammar_engine.py` x3 (e.g. `GrammarEngine.check_agreement`); `systems/language/system.py` x3 (e.g. `GrammarEngine.__init__`); `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `GrammarEngine.__init__`); `systems/language/backup/system_pre_root_cause_fix.py` x2 (e.g. `GrammarEngine.__init__`); `systems/language/backup/system_pre_task001_1792522000.py` x2 (e.g. `GrammarEngine.__init__`); `systems/language/factory.py` x2 (e.g. `GrammarEngine.__init__`); `systems/language/foundation/knowledge_acquisition_engine.py` x2 (e.g. `GrammarEngine.__init__`); `systems/language/foundation/language_realizer.py` x2 (e.g. `GrammarEngine.__init__`).

Outgoing callees/channels: `CALL GrammaticalFeatureSet` x4; `CALL SyntacticNode` x4; `CALL MorphologyEngine.__init__` x1; `CALL MorphologyEngine` x1; `CALL WordForm` x1; `CALL GrammarEngine.check_agreement` x1; `CALL SyntacticStructure` x1; `CALL GrammarEngine.get_rule_markers` x1; `CALL GrammarRule` x1; `CALL GrammarEngine.add_rule` x1.

Evidence lines: `systems/language/foundation/grammar_engine.py:48 -> systems/language/foundation/morphology_engine.py:MorphologyEngine.__init__`, `systems/language/foundation/grammar_engine.py:48 -> systems/language/foundation/morphology_engine.py:MorphologyEngine`, `systems/language/foundation/grammar_engine.py:147 -> systems/language/foundation/grammar_models.py:GrammaticalFeatureSet`, `systems/language/foundation/grammar_engine.py:172 -> systems/language/foundation/grammar_models.py:SyntacticNode`, `systems/language/foundation/grammar_engine.py:191 -> systems/language/foundation/grammar_models.py:GrammaticalFeatureSet`, `systems/language/foundation/grammar_engine.py:206 -> systems/language/foundation/lexical_models.py:WordForm`, `systems/language/foundation/grammar_engine.py:221 -> systems/language/foundation/grammar_models.py:SyntacticNode`, `systems/language/foundation/grammar_engine.py:232 -> systems/language/foundation/grammar_engine.py:GrammarEngine.check_agreement`.

```mermaid
flowchart LR
  nGrammarEngine["GrammarEngine (L36-446)"]
  nGrammarEngine___init__ -->|"__init__"| t_nMorphologyEngineMorphologyEngine___init__["MorphologyEngine.__init__ @systems/language/foundation/morphology_engine.py"]
  nGrammarEngine___init__ -->|"MorphologyEngine"| t_nMorphologyEngineMorphologyEngine["MorphologyEngine @systems/language/foundation/morphology_engine.py"]
  nGrammarEngine_build_syntactic_structure -->|"GrammaticalFeatureSet"| t_nGrammaticalFeatureSetGrammaticalFeatureSet["GrammaticalFeatureSet @systems/language/foundation/grammar_models.py"]
  nGrammarEngine_build_syntactic_structure -->|"SyntacticNode"| t_nSyntacticNodeSyntacticNode["SyntacticNode @systems/language/foundation/grammar_models.py"]
  nGrammarEngine_build_syntactic_structure -->|"WordForm"| t_nWordFormWordForm["WordForm @systems/language/foundation/lexical_models.py"]
  nGrammarEngine_build_syntactic_structure -->|"check_agreement"| t_nGrammarEngineGrammarEngine_check_agreement["GrammarEngine.check_agreement @systems/language/foundation/grammar_engine.py"]
  nGrammarEngine_build_syntactic_structure -->|"SyntacticStructure"| t_nSyntacticStructureSyntacticStructure["SyntacticStructure @systems/language/foundation/grammar_models.py"]
  nGrammarEngine_parse_constituents -->|"get_rule_markers"| t_nGrammarEngineGrammarEngine_get_rule_markers["GrammarEngine.get_rule_markers @systems/language/foundation/grammar_engine.py"]
  nGrammarEngine_load_rules_from_memory -->|"GrammarRule"| t_nGrammarRuleGrammarRule["GrammarRule @systems/language/foundation/grammar_models.py"]
  nGrammarEngine_load_rules_from_memory -->|"add_rule"| t_nGrammarEngineGrammarEngine_add_rule["GrammarEngine.add_rule @systems/language/foundation/grammar_engine.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_grammar_engine_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_grammar_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_grammar_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_grammar_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_grammar_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_grammar_engine_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_grammar_engine_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_grammar_engine_py
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_engine_py
  i_nGrammarEngine_parse_constituentssystems_language_foundation_["GrammarEngine.parse_constituents"] --> nsystems_language_foundation_grammar_engine_py
  i_nGrammarEngine_load_rules_from_memorysystems_language_foundat["GrammarEngine.load_rules_from_memory"] --> nsystems_language_foundation_grammar_engine_py
  i_nLanguageKnowledgeAcquisitionEngine___init__systems_language_["LanguageKnowledgeAcquisitionEngine.__init__"] --> nsystems_language_foundation_grammar_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GrammarEngine.__init__` L48 -> `MorphologyEngine.__init__` [CALL/LIVE_WIRED]
1. `GrammarEngine.__init__` L48 -> `MorphologyEngine` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L147 -> `GrammaticalFeatureSet` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L172 -> `SyntacticNode` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L191 -> `GrammaticalFeatureSet` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L206 -> `WordForm` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L221 -> `SyntacticNode` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L232 -> `GrammarEngine.check_agreement` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L253 -> `GrammaticalFeatureSet` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L266 -> `SyntacticNode` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L301 -> `SyntacticNode` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L308 -> `SyntacticStructure` [CALL/LIVE_WIRED]
1. `GrammarEngine.build_syntactic_structure` L313 -> `GrammaticalFeatureSet` [CALL/LIVE_WIRED]
1. `GrammarEngine.parse_constituents` L326 -> `GrammarEngine.get_rule_markers` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 401)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — GRAMMAR ENGINE (PHASE L3) DETERMINISTIC SYNTACTIC STRUCTURING & AGREEMENT ENFORCEMENT ENGINE =================*.
- [INFERRED] Class-level contract: *Deterministic syntax and grammar engine for Phase L3. Contains ZERO hardcoded grammar rules in Python code; all rules and markers are hydrated from LongTermMemory (ltm_memory.db) via Executive.*.
- [INFERRED] The file is a systems module wired through 17 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 16 verified out-edge(s) and 18 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/language/foundation/grammar_engine.py:401 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 401).
- Dead callables in this file: `GrammarEngine.clear` L53, `GrammarEngine.build_syntactic_structure` L103, `GrammarEngine.parse_constituents` L319, `GrammarEngine.export_rules_to_memory` L433.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/foundation/grammar_models.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LANGUAGE FOUNDATION L3 GRAMMAR & MORPHOLOGY MODELS CANONICAL GRAMMATICAL FEATURES, MORPHOLOGY RULES & SYNTACTI*

- Path: `systems/language/foundation/grammar_models.py:1-388` (verified length 388 lines, 15185 bytes).
- Classes: `Person` L28-39 (bases: str,Enum, 1 methods); `Number` L42-53 (bases: str,Enum, 1 methods); `Tense` L56-67 (bases: str,Enum, 1 methods); `Aspect` L70-82 (bases: str,Enum, 1 methods); `Mood` L85-98 (bases: str,Enum, 1 methods); `Voice` L101-112 (bases: str,Enum, 1 methods); `Case` L115-129 (bases: str,Enum, 1 methods); `Gender` L132-144 (bases: str,Enum, 1 methods); `Polarity` L147-157 (bases: str,Enum, 1 methods); `Degree` L160-171 (bases: str,Enum, 1 methods); `GrammaticalFeatureSet` L179-208 (bases: object, 1 methods); `MorphologyRuleType` L215-228 (bases: str,Enum, 1 methods).
- Owned state: module-level definitions only (17 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 26, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/serialization/deserializer.py` x14 (e.g. `Person.from_string`); `systems/language/foundation/grammar_engine.py` x10 (e.g. `GrammaticalFeatureSet`); `systems/language/foundation/morphology_engine.py` x2 (e.g. `GrammaticalFeatureSet`).

```mermaid
flowchart LR
  nPerson["Person (L28-39)"]
  nNumber["Number (L42-53)"]
  nTense["Tense (L56-67)"]
  nAspect["Aspect (L70-82)"]
  nMood["Mood (L85-98)"]
  nVoice["Voice (L101-112)"]
  nCase["Case (L115-129)"]
  nGender["Gender (L132-144)"]
  nPolarity["Polarity (L147-157)"]
  nDegree["Degree (L160-171)"]
  nGrammaticalFeatureSet["GrammaticalFeatureSet (L179-208)"]
  nMorphologyRuleType["MorphologyRuleType (L215-228)"]
  nMorphologyRule["MorphologyRule (L232-266)"]
  nSyntacticRole["SyntacticRole (L273-293)"]
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_models_py
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_models_py
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_models_py
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_models_py
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_models_py
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_models_py
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_models_py
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_models_py
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_grammar_models_py
  i_nGrammarEngine_load_rules_from_memorysystems_language_foundat["GrammarEngine.load_rules_from_memory"] --> nsystems_language_foundation_grammar_models_py
  i_nMorphologyEngine__build_feature_setsystems_language_foundati["MorphologyEngine._build_feature_set"] --> nsystems_language_foundation_grammar_models_py
  i_nMorphologyEngine_load_rules_from_memorysystems_language_foun["MorphologyEngine.load_rules_from_memory"] --> nsystems_language_foundation_grammar_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LANGUAGE FOUNDATION L3 GRAMMAR & MORPHOLOGY MODELS CANONICAL GRAMMATICAL FEATURES, MORPHOLOGY RULES & SYNTACTI*.
- [INFERRED] Class-level contract: *Multidimensional typed representation of grammatical features for a constituent.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 26 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GrammaticalFeatureSet.matches` L195.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/foundation/knowledge_acquisition_engine.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LANGUAGE FOUNDATION PHASE L7 LANGUAGE KNOWLEDGE ACQUISITION ENGINE ===========================================*

- Path: `systems/language/foundation/knowledge_acquisition_engine.py:1-515` (verified length 515 lines, 22350 bytes).
- Classes: `LanguageKnowledgeAcquisitionEngine` L40-513 (bases: object, 13 methods).
- Owned state: instance attributes `LanguageKnowledgeAcquisitionEngine.lexical_store` L53, `LanguageKnowledgeAcquisitionEngine.morphology_engine` L54, `LanguageKnowledgeAcquisitionEngine.grammar_engine` L55, `LanguageKnowledgeAcquisitionEngine._external_calls_count` L58, `LanguageKnowledgeAcquisitionEngine._revisions` L59, `LanguageKnowledgeAcquisitionEngine._proposals` L60
- Concurrency evidence: none detected
- In-edges: 28, out-edges: 33.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/system.py` x7 (e.g. `LanguageKnowledgeAcquisitionEngine.__init__`); `systems/language/backup/system_pre_root_cause_fix.py` x6 (e.g. `LanguageKnowledgeAcquisitionEngine.__init__`); `systems/language/backup/system_pre_task001_1792522000.py` x6 (e.g. `LanguageKnowledgeAcquisitionEngine.__init__`); `systems/language/foundation/knowledge_acquisition_engine.py` x5 (e.g. `LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap`); `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `LanguageKnowledgeAcquisitionEngine.__init__`); `systems/language/factory.py` x2 (e.g. `LanguageKnowledgeAcquisitionEngine.__init__`).

Outgoing callees/channels: `CALL LanguageVerificationResult` x7; `CALL LanguageAcquisitionDecision` x4; `CALL LanguageKnowledgeGap` x2; `CALL PartOfSpeech.from_string` x2; `CALL LanguageLearningProposal` x2; `CALL LexicalKnowledgeStore.__init__` x1; `CALL LexicalKnowledgeStore` x1; `CALL MorphologyEngine.__init__` x1; `CALL MorphologyEngine` x1; `CALL GrammarEngine.__init__` x1; `CALL GrammarEngine` x1; `CALL LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap` x1.

Evidence lines: `systems/language/foundation/knowledge_acquisition_engine.py:53 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/foundation/knowledge_acquisition_engine.py:53 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/foundation/knowledge_acquisition_engine.py:54 -> systems/language/foundation/morphology_engine.py:MorphologyEngine.__init__`, `systems/language/foundation/knowledge_acquisition_engine.py:54 -> systems/language/foundation/morphology_engine.py:MorphologyEngine`, `systems/language/foundation/knowledge_acquisition_engine.py:55 -> systems/language/foundation/grammar_engine.py:GrammarEngine.__init__`, `systems/language/foundation/knowledge_acquisition_engine.py:55 -> systems/language/foundation/grammar_engine.py:GrammarEngine`, `systems/language/foundation/knowledge_acquisition_engine.py:78 -> systems/language/foundation/acquisition_models.py:LanguageKnowledgeGap`, `systems/language/foundation/knowledge_acquisition_engine.py:92 -> systems/language/foundation/knowledge_acquisition_engine.py:LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap`.

```mermaid
flowchart LR
  nLanguageKnowledgeAcquisitionEngine["LanguageKnowledgeAcquisitionEngine (L40-513)"]
  nLanguageKnowledgeAcquisitionEngine___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nLanguageKnowledgeAcquisitionEngine___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nLanguageKnowledgeAcquisitionEngine___init__ -->|"__init__"| t_nMorphologyEngineMorphologyEngine___init__["MorphologyEngine.__init__ @systems/language/foundation/morphology_engine.py"]
  nLanguageKnowledgeAcquisitionEngine___init__ -->|"MorphologyEngine"| t_nMorphologyEngineMorphologyEngine["MorphologyEngine @systems/language/foundation/morphology_engine.py"]
  nLanguageKnowledgeAcquisitionEngine___init__ -->|"__init__"| t_nGrammarEngineGrammarEngine___init__["GrammarEngine.__init__ @systems/language/foundation/grammar_engine.py"]
  nLanguageKnowledgeAcquisitionEngine___init__ -->|"GrammarEngine"| t_nGrammarEngineGrammarEngine["GrammarEngine @systems/language/foundation/grammar_engine.py"]
  nLanguageKnowledgeAcquisitionEngine_detect_lexeme_gap -->|"LanguageKnowledgeGap"| t_nLanguageKnowledgeGapLanguageKnowledgeGap["LanguageKnowledgeGap @systems/language/foundation/acquisition_models.py"]
  nLanguageKnowledgeAcquisitionEngine_detect_word_form_gap -->|"detect_lexeme_gap"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageKnowledgeAcquisitionEngine_detect_word_form_gap -->|"LanguageKnowledgeGap"| t_nLanguageKnowledgeGapLanguageKnowledgeGap["LanguageKnowledgeGap @systems/language/foundation/acquisition_models.py"]
  nLanguageKnowledgeAcquisitionEngine_evaluate_acquisition_deci -->|"LanguageAcquisitionDecision"| t_nLanguageAcquisitionDecisionLanguageAcquisitionDecision["LanguageAcquisitionDecision @systems/language/foundation/acquisition_models.py"]
  nLanguageKnowledgeAcquisitionEngine_acquire_candidate -.->|"LanguageCandidate"| t_nLanguageCandidateLanguageCandidate["LanguageCandidate @systems/language/foundation/acquisition_models.py"]
  nLanguageKnowledgeAcquisitionEngine_verify_candidate -->|"LanguageVerificationResult"| t_nLanguageVerificationResultLanguageVerificationResult["LanguageVerificationResult @systems/language/foundation/acquisition_models.py"]
  nLanguageKnowledgeAcquisitionEngine_verify_candidate -.->|"from_string"| t_nPartOfSpeechPartOfSpeech_from_string["PartOfSpeech.from_string @systems/language/foundation/lexical_models.py"]
  nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle -->|"from_string"| t_nPartOfSpeechPartOfSpeech_from_string["PartOfSpeech.from_string @systems/language/foundation/lexical_models.py"]
  nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle -->|"LanguageKnowledgeRevision"| t_nLanguageKnowledgeRevisionLanguageKnowledgeRevision["LanguageKnowledgeRevision @systems/language/foundation/acquisition_models.py"]
  nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle -->|"LexicalSense"| t_nLexicalSenseLexicalSense["LexicalSense @systems/language/foundation/lexical_models.py"]
  nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle -->|"WordForm"| t_nWordFormWordForm["WordForm @systems/language/foundation/lexical_models.py"]
  nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle -->|"LexicalEntry"| t_nLexicalEntryLexicalEntry["LexicalEntry @systems/language/foundation/lexical_models.py"]
  nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle -->|"LanguageLearningProposal"| t_nLanguageLearningProposalLanguageLearningProposal["LanguageLearningProposal @systems/language/foundation/acquisition_models.py"]
  nLanguageKnowledgeAcquisitionEngine_execute_acquisition_cycle -->|"evaluate_acquisition_decision"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.evaluate_acquisition_decision @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageKnowledgeAcquisitionEngine_execute_acquisition_cycle -->|"LanguageVerificationResult"| t_nLanguageVerificationResultLanguageVerificationResult["LanguageVerificationResult @systems/language/foundation/acquisition_models.py"]
  nLanguageKnowledgeAcquisitionEngine_execute_acquisition_cycle -->|"acquire_candidate"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.acquire_candidate @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageKnowledgeAcquisitionEngine_execute_acquisition_cycle -->|"verify_candidate"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.verify_candidate @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageKnowledgeAcquisitionEngine_execute_acquisition_cycle -->|"integrate_verified_knowledge"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.integrate_verified_knowledge @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageKnowledgeAcquisitionEngine_formulate_learning_propos -->|"LanguageLearningProposal"| t_nLanguageLearningProposalLanguageLearningProposal["LanguageLearningProposal @systems/language/foundation/acquisition_models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem_acquire_lexical_knowledge_from_tutorsystems_l["LanguageSystem.acquire_lexical_knowledge_from_tutor"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem_acquire_lexical_knowledge_from_tutorsystems_l["LanguageSystem.acquire_lexical_knowledge_from_tutor"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem__register_epistemic_gap_and_respondsystems_la["LanguageSystem._register_epistemic_gap_and_respond"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem_acquire_lexical_knowledge_from_tutorsystems_l["LanguageSystem.acquire_lexical_knowledge_from_tutor"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
  i_nLanguageSystem_acquire_lexical_knowledge_from_tutorsystems_l["LanguageSystem.acquire_lexical_knowledge_from_tutor"] --> nsystems_language_foundation_knowledge_acquisition_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageKnowledgeAcquisitionEngine.__init__` L53 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.__init__` L53 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.__init__` L54 -> `MorphologyEngine.__init__` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.__init__` L54 -> `MorphologyEngine` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.__init__` L55 -> `GrammarEngine.__init__` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.__init__` L55 -> `GrammarEngine` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap` L78 -> `LanguageKnowledgeGap` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.detect_word_form_gap` L92 -> `LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.detect_word_form_gap` L98 -> `LanguageKnowledgeGap` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.evaluate_acquisition_decision` L124 -> `LanguageAcquisitionDecision` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.evaluate_acquisition_decision` L133 -> `LanguageAcquisitionDecision` [CALL/CONDITIONAL]
1. `LanguageKnowledgeAcquisitionEngine.evaluate_acquisition_decision` L142 -> `LanguageAcquisitionDecision` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.evaluate_acquisition_decision` L151 -> `LanguageAcquisitionDecision` [CALL/LIVE_WIRED]
1. `LanguageKnowledgeAcquisitionEngine.acquire_candidate` L188 -> `LanguageCandidate` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 200, 242)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LANGUAGE FOUNDATION PHASE L7 LANGUAGE KNOWLEDGE ACQUISITION ENGINE ===========================================*.
- [INFERRED] Class-level contract: *Zero-trust engine managing the lifecycle of acquired linguistic knowledge. Treats external providers/LLMs strictly as untrusted sources and enforces strict verification before canonical substrate inte*.
- [INFERRED] The file is a systems module wired through 20 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 33 verified out-edge(s) and 28 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/language/foundation/knowledge_acquisition_engine.py:200, 242 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/language/foundation/knowledge_acquisition_engine.py:200 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 200,242); SWALLOWED_RETURN_DEFAULT(x1 @ 200).
- Dead callables in this file: `LanguageKnowledgeAcquisitionEngine.external_calls_count` L63, `LanguageKnowledgeAcquisitionEngine.reset_telemetry` L66, `LanguageKnowledgeAcquisitionEngine.detect_word_form_gap` L89, `LanguageKnowledgeAcquisitionEngine.get_proposals` L505, `LanguageKnowledgeAcquisitionEngine.consume_proposals` L509.
- 3 conditional wire(s) fire only under feature/config guards: LanguageAcquisitionDecision, LanguageCandidate, PartOfSpeech.from_string.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/foundation/language_realizer.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — DETERMINISTIC LANGUAGE REALIZER (PHASE L4) DETERMINISTIC SURFACE RENDERING & TRACEABILITY ENGINE =============*

- Path: `systems/language/foundation/language_realizer.py:1-416` (verified length 416 lines, 18973 bytes).
- Classes: `DeterministicLanguageRealizer` L41-416 (bases: object, 3 methods).
- Owned state: instance attributes `DeterministicLanguageRealizer.morphology_engine` L54, `DeterministicLanguageRealizer.lexical_store` L55, `DeterministicLanguageRealizer.grammar_engine` L56
- Concurrency evidence: none detected
- In-edges: 25, out-edges: 25.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/system_pre_root_cause_fix.py` x4 (e.g. `DeterministicLanguageRealizer.__init__`); `systems/language/backup/system_pre_task001_1792522000.py` x4 (e.g. `DeterministicLanguageRealizer.__init__`); `systems/language/pipeline/intent_engine.py` x3 (e.g. `DeterministicLanguageRealizer.__init__`); `systems/language/system.py` x3 (e.g. `DeterministicLanguageRealizer.__init__`); `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `DeterministicLanguageRealizer.__init__`); `systems/language/factory.py` x2 (e.g. `DeterministicLanguageRealizer.__init__`); `systems/language/foundation/communication_policy_engine.py` x2 (e.g. `DeterministicLanguageRealizer.__init__`); `systems/language/pipeline/clarification.py` x2 (e.g. `DeterministicLanguageRealizer.__init__`); `systems/language/pipeline/grounding.py` x2 (e.g. `DeterministicLanguageRealizer.__init__`); `systems/language/foundation/language_realizer.py` x1 (e.g. `DeterministicLanguageRealizer.realize`).

Outgoing callees/channels: `CALL RealizationTraceItem` x6; `CALL RealizationTrace` x5; `CALL RealizedText` x5; `CALL MorphologyEngine.__init__` x1; `CALL MorphologyEngine` x1; `CALL LexicalKnowledgeStore.__init__` x1; `CALL LexicalKnowledgeStore` x1; `CALL GrammarEngine.__init__` x1; `CALL GrammarEngine` x1; `CALL MeaningRepresentation` x1; `CALL SentencePlan` x1; `CALL DeterministicLanguageRealizer.realize` x1.

Evidence lines: `systems/language/foundation/language_realizer.py:54 -> systems/language/foundation/morphology_engine.py:MorphologyEngine.__init__`, `systems/language/foundation/language_realizer.py:54 -> systems/language/foundation/morphology_engine.py:MorphologyEngine`, `systems/language/foundation/language_realizer.py:55 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/foundation/language_realizer.py:55 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/foundation/language_realizer.py:56 -> systems/language/foundation/grammar_engine.py:GrammarEngine.__init__`, `systems/language/foundation/language_realizer.py:56 -> systems/language/foundation/grammar_engine.py:GrammarEngine`, `systems/language/foundation/language_realizer.py:83 -> systems/language/foundation/realization_models.py:RealizationTrace`, `systems/language/foundation/language_realizer.py:88 -> systems/language/foundation/realization_models.py:RealizedText`.

```mermaid
flowchart LR
  nDeterministicLanguageRealizer["DeterministicLanguageRealizer (L41-416)"]
  nDeterministicLanguageRealizer___init__ -->|"__init__"| t_nMorphologyEngineMorphologyEngine___init__["MorphologyEngine.__init__ @systems/language/foundation/morphology_engine.py"]
  nDeterministicLanguageRealizer___init__ -->|"MorphologyEngine"| t_nMorphologyEngineMorphologyEngine["MorphologyEngine @systems/language/foundation/morphology_engine.py"]
  nDeterministicLanguageRealizer___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nDeterministicLanguageRealizer___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nDeterministicLanguageRealizer___init__ -->|"__init__"| t_nGrammarEngineGrammarEngine___init__["GrammarEngine.__init__ @systems/language/foundation/grammar_engine.py"]
  nDeterministicLanguageRealizer___init__ -->|"GrammarEngine"| t_nGrammarEngineGrammarEngine["GrammarEngine @systems/language/foundation/grammar_engine.py"]
  nDeterministicLanguageRealizer_realize -->|"RealizationTrace"| t_nRealizationTraceRealizationTrace["RealizationTrace @systems/language/foundation/realization_models.py"]
  nDeterministicLanguageRealizer_realize -->|"RealizedText"| t_nRealizedTextRealizedText["RealizedText @systems/language/foundation/realization_models.py"]
  nDeterministicLanguageRealizer_realize -->|"RealizationTraceItem"| t_nRealizationTraceItemRealizationTraceItem["RealizationTraceItem @systems/language/foundation/realization_models.py"]
  nDeterministicLanguageRealizer_realize_response -->|"MeaningRepresentation"| t_nMeaningRepresentationMeaningRepresentation["MeaningRepresentation @systems/language/foundation/meaning_models.py"]
  nDeterministicLanguageRealizer_realize_response -->|"SentencePlan"| t_nSentencePlanSentencePlan["SentencePlan @systems/language/foundation/meaning_models.py"]
  nDeterministicLanguageRealizer_realize_response -->|"realize"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer_r["DeterministicLanguageRealizer.realize @systems/language/foundation/language_realizer.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageSystem__realize_foundation_responsesystems_language_["LanguageSystem._realize_foundation_response"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageSystem__realize_foundation_responsesystems_language_["LanguageSystem._realize_foundation_response"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageSystem__realize_foundation_responsesystems_language_["LanguageSystem._realize_foundation_response"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageSystem__realize_foundation_responsesystems_language_["LanguageSystem._realize_foundation_response"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_language_realizer_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_language_realizer_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DeterministicLanguageRealizer.__init__` L54 -> `MorphologyEngine.__init__` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.__init__` L54 -> `MorphologyEngine` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.__init__` L55 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.__init__` L55 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.__init__` L56 -> `GrammarEngine.__init__` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.__init__` L56 -> `GrammarEngine` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.realize` L83 -> `RealizationTrace` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.realize` L88 -> `RealizedText` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.realize` L122 -> `RealizationTrace` [CALL/CONDITIONAL]
1. `DeterministicLanguageRealizer.realize` L127 -> `RealizedText` [CALL/CONDITIONAL]
1. `DeterministicLanguageRealizer.realize` L163 -> `RealizationTrace` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.realize` L168 -> `RealizedText` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.realize` L204 -> `RealizationTrace` [CALL/LIVE_WIRED]
1. `DeterministicLanguageRealizer.realize` L210 -> `RealizedText` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 155)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — DETERMINISTIC LANGUAGE REALIZER (PHASE L4) DETERMINISTIC SURFACE RENDERING & TRACEABILITY ENGINE =============*.
- [INFERRED] Class-level contract: *Deterministic language realization engine for Phase L4.*.
- [INFERRED] The file is a systems module wired through 17 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 25 verified out-edge(s) and 25 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/language/foundation/language_realizer.py:155 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/language/foundation/language_realizer.py:155 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 155); BROAD_EXCEPT(x1 @ 155).
- Dead callables in this file: `DeterministicLanguageRealizer.realize_response` L374.
- 2 conditional wire(s) fire only under feature/config guards: RealizationTrace, RealizedText.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/foundation/lexical_models.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LANGUAGE FOUNDATION L2 LEXICAL MODELS CANONICAL LEXICAL & LANGUAGE KNOWLEDGE SUBSTRATE =======================*

- Path: `systems/language/foundation/lexical_models.py:1-229` (verified length 229 lines, 11023 bytes).
- Classes: `PartOfSpeech` L27-50 (bases: str,Enum, 1 methods); `LexicalRelationType` L53-72 (bases: str,Enum, 1 methods); `WordForm` L80-106 (bases: object, 1 methods); `LexicalSense` L114-137 (bases: object, 1 methods); `LexicalRelation` L145-173 (bases: object, 1 methods); `LexicalEntry` L181-229 (bases: object, 1 methods).
- Owned state: module-level definitions only (6 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 18, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/foundation/knowledge_acquisition_engine.py` x5 (e.g. `PartOfSpeech.from_string`); `systems/language/foundation/lexical_store.py` x5 (e.g. `LexicalEntry`); `systems/language/serialization/deserializer.py` x5 (e.g. `LexicalRelationType.from_string`); `systems/language/foundation/morphology_engine.py` x2 (e.g. `WordForm`); `systems/language/foundation/grammar_engine.py` x1 (e.g. `WordForm`).

```mermaid
flowchart LR
  nPartOfSpeech["PartOfSpeech (L27-50)"]
  nLexicalRelationType["LexicalRelationType (L53-72)"]
  nWordForm["WordForm (L80-106)"]
  nLexicalSense["LexicalSense (L114-137)"]
  nLexicalRelation["LexicalRelation (L145-173)"]
  nLexicalEntry["LexicalEntry (L181-229)"]
  i_nGrammarEngine_build_syntactic_structuresystems_language_foun["GrammarEngine.build_syntactic_structure"] --> nsystems_language_foundation_lexical_models_py
  i_nLanguageKnowledgeAcquisitionEngine_verify_candidatesystems_l["LanguageKnowledgeAcquisitionEngine.verify_candidate"] --> nsystems_language_foundation_lexical_models_py
  i_nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle["LanguageKnowledgeAcquisitionEngine.integrate_verified_knowledge"] --> nsystems_language_foundation_lexical_models_py
  i_nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle["LanguageKnowledgeAcquisitionEngine.integrate_verified_knowledge"] --> nsystems_language_foundation_lexical_models_py
  i_nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle["LanguageKnowledgeAcquisitionEngine.integrate_verified_knowledge"] --> nsystems_language_foundation_lexical_models_py
  i_nLanguageKnowledgeAcquisitionEngine_integrate_verified_knowle["LanguageKnowledgeAcquisitionEngine.integrate_verified_knowledge"] --> nsystems_language_foundation_lexical_models_py
  i_nLexicalKnowledgeStore_insert_entrysystems_language_foundatio["LexicalKnowledgeStore.insert_entry"] --> nsystems_language_foundation_lexical_models_py
  i_nLexicalKnowledgeStore_insert_entrysystems_language_foundatio["LexicalKnowledgeStore.insert_entry"] --> nsystems_language_foundation_lexical_models_py
  i_nLexicalKnowledgeStore_load_entries_from_memorysystems_langua["LexicalKnowledgeStore.load_entries_from_memory"] --> nsystems_language_foundation_lexical_models_py
  i_nLexicalKnowledgeStore_load_entries_from_memorysystems_langua["LexicalKnowledgeStore.load_entries_from_memory"] --> nsystems_language_foundation_lexical_models_py
  i_nLexicalKnowledgeStore_load_entries_from_memorysystems_langua["LexicalKnowledgeStore.load_entries_from_memory"] --> nsystems_language_foundation_lexical_models_py
  i_nMorphologyEngine_resolve_formsystems_language_foundation_mor["MorphologyEngine.resolve_form"] --> nsystems_language_foundation_lexical_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LANGUAGE FOUNDATION L2 LEXICAL MODELS CANONICAL LEXICAL & LANGUAGE KNOWLEDGE SUBSTRATE =======================*.
- [INFERRED] Class-level contract: *Canonical grammatical categories for lexical items.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 18 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/foundation/lexical_store.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LEXICAL KNOWLEDGE STORE (PHASE L2) ZERO-TRUST DETERMINISTIC LEXICAL RETRIEVAL & CONFLICT RESOLUTION ==========*

- Path: `systems/language/foundation/lexical_store.py:1-577` (verified length 577 lines, 27459 bytes).
- Classes: `LexicalInsertStatus` L27-32 (bases: str,Enum, 0 methods); `LexicalKnowledgeStore` L35-577 (bases: object, 33 methods).
- Owned state: instance attributes `LexicalKnowledgeStore._entries_by_id` L43, `LexicalKnowledgeStore._entries_by_lemma` L46, `LexicalKnowledgeStore._senses_by_id` L49, `LexicalKnowledgeStore._relations_by_source` L52, `LexicalKnowledgeStore._forms_by_surface` L55, `LexicalKnowledgeStore._categories` L58, `LexicalKnowledgeStore._semantic_anchors` L59, `LexicalKnowledgeStore._intent_anchors` L60, `LexicalKnowledgeStore._action_synonym_map` L61, `LexicalKnowledgeStore._risk_map` L62
- Concurrency evidence: none detected
- In-edges: 111, out-edges: 33.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/pipeline/intent_engine.py` x26 (e.g. `LexicalKnowledgeStore.__init__`); `systems/language/foundation/lexical_store.py` x25 (e.g. `LexicalKnowledgeStore._commit_entry`); `systems/language/system.py` x20 (e.g. `LexicalKnowledgeStore.__init__`); `systems/language/pipeline/reference_resolver.py` x7 (e.g. `LexicalKnowledgeStore.__init__`); `systems/language/pipeline/semantic_interpreter.py` x6 (e.g. `LexicalKnowledgeStore.__init__`); `systems/language/backup/system_pre_root_cause_fix.py` x5 (e.g. `LexicalKnowledgeStore.__init__`); `systems/language/backup/system_pre_task001_1792522000.py` x5 (e.g. `LexicalKnowledgeStore.__init__`); `systems/language/foundation/dialogue_continuity_engine.py` x3 (e.g. `LexicalKnowledgeStore.__init__`); `systems/language/grounding/grounding_bridge.py` x3 (e.g. `LexicalKnowledgeStore.__init__`); `systems/language/pipeline/fast_semantic_model.py` x3 (e.g. `LexicalKnowledgeStore.__init__`).

Outgoing callees/channels: `CALL LexicalKnowledgeStore.lookup` x7; `CALL LexicalKnowledgeStore._commit_entry` x3; `CALL LexicalEntry` x3; `CALL TruthSourceEnum.from_string` x3; `CALL LexicalKnowledgeStore._merge_senses` x2; `CALL LexicalKnowledgeStore._merge_forms` x2; `CALL LexicalKnowledgeStore._merge_relations` x2; `CALL LexicalKnowledgeStore._remove_entry_indices` x2; `CALL LexicalKnowledgeStore.lookup_surface_form` x2; `CALL LexicalKnowledgeStore._is_exact_duplicate` x1; `CALL LexicalKnowledgeStore.get_entry_by_lemma` x1; `CALL LexicalSense` x1.

Evidence lines: `systems/language/foundation/lexical_store.py:81 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore._commit_entry`, `systems/language/foundation/lexical_store.py:87 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore._is_exact_duplicate`, `systems/language/foundation/lexical_store.py:96 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore._merge_senses`, `systems/language/foundation/lexical_store.py:98 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore._merge_forms`, `systems/language/foundation/lexical_store.py:99 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore._merge_relations`, `systems/language/foundation/lexical_store.py:101 -> systems/language/foundation/lexical_models.py:LexicalEntry`, `systems/language/foundation/lexical_store.py:117 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore._remove_entry_indices`, `systems/language/foundation/lexical_store.py:118 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore._commit_entry`.

```mermaid
flowchart LR
  nLexicalInsertStatus["LexicalInsertStatus (L27-32)"]
  nLexicalKnowledgeStore["LexicalKnowledgeStore (L35-577)"]
  nLexicalKnowledgeStore_insert_entry -->|"_commit_entry"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore__commit_entry["LexicalKnowledgeStore._commit_entry @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_insert_entry -->|"_is_exact_duplicate"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore__is_exact_duplica["LexicalKnowledgeStore._is_exact_duplicate @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_insert_entry -->|"_merge_senses"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore__merge_senses["LexicalKnowledgeStore._merge_senses @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_insert_entry -->|"_merge_forms"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore__merge_forms["LexicalKnowledgeStore._merge_forms @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_insert_entry -->|"_merge_relations"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore__merge_relations["LexicalKnowledgeStore._merge_relations @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_insert_entry -->|"LexicalEntry"| t_nLexicalEntryLexicalEntry["LexicalEntry @systems/language/foundation/lexical_models.py"]
  nLexicalKnowledgeStore_insert_entry -->|"_remove_entry_indices"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore__remove_entry_ind["LexicalKnowledgeStore._remove_entry_indices @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_has_lemma -->|"lookup"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_lookup["LexicalKnowledgeStore.lookup @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_get_entry_by_lemma -->|"lookup"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_lookup["LexicalKnowledgeStore.lookup @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_resolve_concept_lemma -->|"get_entry_by_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_entry_by_lemm["LexicalKnowledgeStore.get_entry_by_lemma @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_get_senses_for_lemma -->|"lookup"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_lookup["LexicalKnowledgeStore.lookup @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_get_forms_for_lemma -->|"lookup"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_lookup["LexicalKnowledgeStore.lookup @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_load_entries_from_memory -->|"LexicalSense"| t_nLexicalSenseLexicalSense["LexicalSense @systems/language/foundation/lexical_models.py"]
  nLexicalKnowledgeStore_load_entries_from_memory -->|"from_string"| t_nTruthSourceEnumTruthSourceEnum_from_string["TruthSourceEnum.from_string @models/knowledge_rep.py"]
  nLexicalKnowledgeStore_load_entries_from_memory -->|"WordForm"| t_nWordFormWordForm["WordForm @systems/language/foundation/lexical_models.py"]
  nLexicalKnowledgeStore_load_entries_from_memory -->|"LexicalEntry"| t_nLexicalEntryLexicalEntry["LexicalEntry @systems/language/foundation/lexical_models.py"]
  nLexicalKnowledgeStore_load_entries_from_memory -->|"insert_entry"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_insert_entry["LexicalKnowledgeStore.insert_entry @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_get_category_list -->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_get_canonical_action -->|"lookup"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_lookup["LexicalKnowledgeStore.lookup @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_get_canonical_action -->|"lookup_surface_form"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_lookup_surface_fo["LexicalKnowledgeStore.lookup_surface_form @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_get_risk_level -->|"get_canonical_action"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_canonical_act["LexicalKnowledgeStore.get_canonical_action @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_get_dominant_concept -->|"lookup"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_lookup["LexicalKnowledgeStore.lookup @systems/language/foundation/lexical_store.py"]
  nLexicalKnowledgeStore_get_dominant_concept -->|"lookup_surface_form"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_lookup_surface_fo["LexicalKnowledgeStore.lookup_surface_form @systems/language/foundation/lexical_store.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem_acquire_lexical_knowledge_from_tutorsystems_l["LanguageSystem.acquire_lexical_knowledge_from_tutor"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem__realize_foundation_responsesystems_language_["LanguageSystem._realize_foundation_response"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem__realize_foundation_responsesystems_language_["LanguageSystem._realize_foundation_response"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem_acquire_lexical_knowledge_from_tutorsystems_l["LanguageSystem.acquire_lexical_knowledge_from_tutor"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem__realize_foundation_responsesystems_language_["LanguageSystem._realize_foundation_response"] --> nsystems_language_foundation_lexical_store_py
  i_nLanguageSystem__realize_foundation_responsesystems_language_["LanguageSystem._realize_foundation_response"] --> nsystems_language_foundation_lexical_store_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LexicalKnowledgeStore.insert_entry` L81 -> `LexicalKnowledgeStore._commit_entry` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L87 -> `LexicalKnowledgeStore._is_exact_duplicate` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L96 -> `LexicalKnowledgeStore._merge_senses` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L98 -> `LexicalKnowledgeStore._merge_forms` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L99 -> `LexicalKnowledgeStore._merge_relations` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L101 -> `LexicalEntry` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L117 -> `LexicalKnowledgeStore._remove_entry_indices` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L118 -> `LexicalKnowledgeStore._commit_entry` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L127 -> `LexicalKnowledgeStore._merge_senses` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L128 -> `LexicalKnowledgeStore._merge_forms` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L129 -> `LexicalKnowledgeStore._merge_relations` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L131 -> `LexicalEntry` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L147 -> `LexicalKnowledgeStore._remove_entry_indices` [CALL/LIVE_WIRED]
1. `LexicalKnowledgeStore.insert_entry` L148 -> `LexicalKnowledgeStore._commit_entry` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LEXICAL KNOWLEDGE STORE (PHASE L2) ZERO-TRUST DETERMINISTIC LEXICAL RETRIEVAL & CONFLICT RESOLUTION ==========*.
- [INFERRED] Class-level contract: *Deterministic in-memory indexed store for Phase L2 Lexical Knowledge. Provides fast lookup by lemma, UUID, Part of Speech, word form, and relation.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 33 verified out-edge(s) and 111 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LexicalKnowledgeStore.get_by_id` L151, `LexicalKnowledgeStore.resolve_concept_lemma` L180, `LexicalKnowledgeStore.get_by_pos` L221, `LexicalKnowledgeStore.get_senses_for_lemma` L230, `LexicalKnowledgeStore.get_relations_for_entry` L238, `LexicalKnowledgeStore.get_forms_for_lemma` L242, `LexicalKnowledgeStore.count` L257, `LexicalKnowledgeStore.clear` L265, `LexicalKnowledgeStore.export_entries_to_memory` L443.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 9 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/foundation/meaning_models.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LANGUAGE FOUNDATION L1 MODELS CANONICAL PRE-LINGUISTIC MEANING & COMMUNICATIVE INTENTION ARCHITECTURE ========*

- Path: `systems/language/foundation/meaning_models.py:1-159` (verified length 159 lines, 7531 bytes).
- Classes: `CommunicationIntent` L28-52 (bases: str,Enum, 1 methods); `CommunicationContext` L60-84 (bases: object, 1 methods); `MeaningRepresentation` L92-126 (bases: object, 1 methods); `SentencePlan` L134-159 (bases: object, 1 methods).
- Owned state: module-level definitions only (4 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 40, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x15 (e.g. `MeaningRepresentation`); `systems/language/pipeline/clarification.py` x5 (e.g. `MeaningRepresentation`); `systems/language/system.py` x5 (e.g. `SentencePlan`); `systems/language/serialization/deserializer.py` x3 (e.g. `CommunicationIntent.from_string`); `systems/language/backup/system_pre_root_cause_fix.py` x2 (e.g. `MeaningRepresentation`); `systems/language/backup/system_pre_task001_1792522000.py` x2 (e.g. `MeaningRepresentation`); `systems/language/foundation/language_realizer.py` x2 (e.g. `MeaningRepresentation`); `systems/language/pipeline/grounding.py` x2 (e.g. `MeaningRepresentation`); `systems/language/pipeline/intent_engine.py` x2 (e.g. `MeaningRepresentation`); `systems/language/foundation/communication_policy_engine.py` x1 (e.g. `SentencePlan`).

```mermaid
flowchart LR
  nCommunicationIntent["CommunicationIntent (L28-52)"]
  nCommunicationContext["CommunicationContext (L60-84)"]
  nMeaningRepresentation["MeaningRepresentation (L92-126)"]
  nSentencePlan["SentencePlan (L134-159)"]
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
  i_nExecutive_formulate_thought_for_languagesystems_executive_ex["Executive.formulate_thought_for_language"] --> nsystems_language_foundation_meaning_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LANGUAGE FOUNDATION L1 MODELS CANONICAL PRE-LINGUISTIC MEANING & COMMUNICATIVE INTENTION ARCHITECTURE ========*.
- [INFERRED] Class-level contract: *Canonical communication intent describing the functional communicative objective of Ultron (independent of natural language phrasing).*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 40 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/foundation/morphology_engine.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — MORPHOLOGY ENGINE (PHASE L3) DETERMINISTIC RULE-BASED & LEXICAL INFLECTION RESOLUTION ENGINE =================*

- Path: `systems/language/foundation/morphology_engine.py:1-341` (verified length 341 lines, 14839 bytes).
- Classes: `MorphologyEngine` L41-341 (bases: object, 11 methods).
- Owned state: instance attributes `MorphologyEngine._rules` L50, `MorphologyEngine._rule_metadata` L51
- Concurrency evidence: none detected
- In-edges: 28, out-edges: 14.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/foundation/morphology_engine.py` x10 (e.g. `MorphologyEngine._form_matches_features`); `systems/language/system.py` x4 (e.g. `MorphologyEngine.__init__`); `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `MorphologyEngine.__init__`); `systems/language/backup/system_pre_root_cause_fix.py` x2 (e.g. `MorphologyEngine.__init__`); `systems/language/backup/system_pre_task001_1792522000.py` x2 (e.g. `MorphologyEngine.__init__`); `systems/language/factory.py` x2 (e.g. `MorphologyEngine.__init__`); `systems/language/foundation/grammar_engine.py` x2 (e.g. `MorphologyEngine.__init__`); `systems/language/foundation/knowledge_acquisition_engine.py` x2 (e.g. `MorphologyEngine.__init__`); `systems/language/foundation/language_realizer.py` x2 (e.g. `MorphologyEngine.__init__`).

Outgoing callees/channels: `CALL MorphologyEngine._features_to_dict` x6; `CALL WordForm` x2; `CALL MorphologyEngine._form_matches_features` x1; `CALL MorphologyEngine._apply_pattern` x1; `CALL GrammaticalFeatureSet` x1; `CALL MorphologyEngine._build_feature_set` x1; `CALL MorphologyRule` x1; `CALL MorphologyEngine.add_rule` x1.

Evidence lines: `systems/language/foundation/morphology_engine.py:132 -> systems/language/foundation/morphology_engine.py:MorphologyEngine._form_matches_features`, `systems/language/foundation/morphology_engine.py:143 -> systems/language/foundation/morphology_engine.py:MorphologyEngine._apply_pattern`, `systems/language/foundation/morphology_engine.py:147 -> systems/language/foundation/lexical_models.py:WordForm`, `systems/language/foundation/morphology_engine.py:151 -> systems/language/foundation/morphology_engine.py:MorphologyEngine._features_to_dict`, `systems/language/foundation/morphology_engine.py:161 -> systems/language/foundation/lexical_models.py:WordForm`, `systems/language/foundation/morphology_engine.py:165 -> systems/language/foundation/morphology_engine.py:MorphologyEngine._features_to_dict`, `systems/language/foundation/morphology_engine.py:194 -> systems/language/foundation/morphology_engine.py:MorphologyEngine._features_to_dict`, `systems/language/foundation/morphology_engine.py:206 -> systems/language/foundation/morphology_engine.py:MorphologyEngine._features_to_dict`.

```mermaid
flowchart LR
  nMorphologyEngine["MorphologyEngine (L41-341)"]
  nMorphologyEngine_resolve_form -->|"_form_matches_features"| t_nMorphologyEngineMorphologyEngine__form_matches_features["MorphologyEngine._form_matches_features @systems/language/foundation/morphology_engine.py"]
  nMorphologyEngine_resolve_form -.->|"_apply_pattern"| t_nMorphologyEngineMorphologyEngine__apply_pattern["MorphologyEngine._apply_pattern @systems/language/foundation/morphology_engine.py"]
  nMorphologyEngine_resolve_form -.->|"WordForm"| t_nWordFormWordForm["WordForm @systems/language/foundation/lexical_models.py"]
  nMorphologyEngine_resolve_form -.->|"_features_to_dict"| t_nMorphologyEngineMorphologyEngine__features_to_dict["MorphologyEngine._features_to_dict @systems/language/foundation/morphology_engine.py"]
  nMorphologyEngine_analyze_word -->|"_features_to_dict"| t_nMorphologyEngineMorphologyEngine__features_to_dict["MorphologyEngine._features_to_dict @systems/language/foundation/morphology_engine.py"]
  nMorphologyEngine__build_feature_set -->|"GrammaticalFeatureSet"| t_nGrammaticalFeatureSetGrammaticalFeatureSet["GrammaticalFeatureSet @systems/language/foundation/grammar_models.py"]
  nMorphologyEngine_load_rules_from_memory -->|"_build_feature_set"| t_nMorphologyEngineMorphologyEngine__build_feature_set["MorphologyEngine._build_feature_set @systems/language/foundation/morphology_engine.py"]
  nMorphologyEngine_load_rules_from_memory -->|"MorphologyRule"| t_nMorphologyRuleMorphologyRule["MorphologyRule @systems/language/foundation/grammar_models.py"]
  nMorphologyEngine_load_rules_from_memory -->|"add_rule"| t_nMorphologyEngineMorphologyEngine_add_rule["MorphologyEngine.add_rule @systems/language/foundation/morphology_engine.py"]
  nMorphologyEngine_export_rules_to_memory -->|"_features_to_dict"| t_nMorphologyEngineMorphologyEngine__features_to_dict["MorphologyEngine._features_to_dict @systems/language/foundation/morphology_engine.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_morphology_engine_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_morphology_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_morphology_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_foundation_morphology_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_morphology_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_foundation_morphology_engine_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_morphology_engine_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_foundation_morphology_engine_py
  i_nGrammarEngine___init__systems_language_foundation_grammar_en["GrammarEngine.__init__"] --> nsystems_language_foundation_morphology_engine_py
  i_nGrammarEngine___init__systems_language_foundation_grammar_en["GrammarEngine.__init__"] --> nsystems_language_foundation_morphology_engine_py
  i_nLanguageKnowledgeAcquisitionEngine___init__systems_language_["LanguageKnowledgeAcquisitionEngine.__init__"] --> nsystems_language_foundation_morphology_engine_py
  i_nLanguageKnowledgeAcquisitionEngine___init__systems_language_["LanguageKnowledgeAcquisitionEngine.__init__"] --> nsystems_language_foundation_morphology_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MorphologyEngine.resolve_form` L132 -> `MorphologyEngine._form_matches_features` [CALL/LIVE_WIRED]
1. `MorphologyEngine.resolve_form` L143 -> `MorphologyEngine._apply_pattern` [CALL/CONDITIONAL]
1. `MorphologyEngine.resolve_form` L147 -> `WordForm` [CALL/CONDITIONAL]
1. `MorphologyEngine.resolve_form` L151 -> `MorphologyEngine._features_to_dict` [CALL/CONDITIONAL]
1. `MorphologyEngine.resolve_form` L161 -> `WordForm` [CALL/LIVE_WIRED]
1. `MorphologyEngine.resolve_form` L165 -> `MorphologyEngine._features_to_dict` [CALL/LIVE_WIRED]
1. `MorphologyEngine.analyze_word` L194 -> `MorphologyEngine._features_to_dict` [CALL/LIVE_WIRED]
1. `MorphologyEngine.analyze_word` L206 -> `MorphologyEngine._features_to_dict` [CALL/LIVE_WIRED]
1. `MorphologyEngine.analyze_word` L216 -> `MorphologyEngine._features_to_dict` [CALL/CONDITIONAL]
1. `MorphologyEngine._build_feature_set` L236 -> `GrammaticalFeatureSet` [CALL/LIVE_WIRED]
1. `MorphologyEngine.load_rules_from_memory` L267 -> `MorphologyEngine._build_feature_set` [CALL/LIVE_WIRED]
1. `MorphologyEngine.load_rules_from_memory` L272 -> `MorphologyRule` [CALL/LIVE_WIRED]
1. `MorphologyEngine.load_rules_from_memory` L289 -> `MorphologyEngine.add_rule` [CALL/LIVE_WIRED]
1. `MorphologyEngine.export_rules_to_memory` L303 -> `MorphologyEngine._features_to_dict` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 107, 157, 219, 261)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — MORPHOLOGY ENGINE (PHASE L3) DETERMINISTIC RULE-BASED & LEXICAL INFLECTION RESOLUTION ENGINE =================*.
- [INFERRED] Class-level contract: *Deterministic morphological generator and inflection resolver. Integrates L2 Lexical Knowledge with L3 Grammatical Feature Sets. Contains ZERO hardcoded rules or pattern branches in Python code; all r*.
- [INFERRED] The file is a systems module wired through 17 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 14 verified out-edge(s) and 28 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x2** at systems/language/foundation/morphology_engine.py:157, 219 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x2** at systems/language/foundation/morphology_engine.py:157, 261 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/language/foundation/morphology_engine.py:107 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x2 @ 157,219); BROAD_EXCEPT(x2 @ 157,261); SWALLOWED_RETURN_DEFAULT(x1 @ 107).
- Dead callables in this file: `MorphologyEngine.clear` L53, `MorphologyEngine.resolve_form` L110, `MorphologyEngine.export_rules_to_memory` L293.
- 4 conditional wire(s) fire only under feature/config guards: MorphologyEngine._apply_pattern, WordForm, MorphologyEngine._features_to_dict, MorphologyEngine._features_to_dict.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/foundation/policy_models.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LANGUAGE FOUNDATION L5 POLICY MODELS CANONICAL COMMUNICATION POLICY & RESPONSE SELECTION DATA STRUCTURES =====*

- Path: `systems/language/foundation/policy_models.py:1-185` (verified length 185 lines, 9256 bytes).
- Classes: `CommunicationMode` L35-54 (bases: str,Enum, 1 methods); `CommunicationPolicy` L62-89 (bases: object, 1 methods); `CommunicationDecision` L97-153 (bases: object, 1 methods); `CommunicationPolicyResult` L161-185 (bases: object, 1 methods).
- Owned state: module-level definitions only (4 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/foundation/communication_policy_engine.py` x3 (e.g. `CommunicationPolicy`); `systems/language/serialization/deserializer.py` x1 (e.g. `CommunicationMode.from_string`).

```mermaid
flowchart LR
  nCommunicationMode["CommunicationMode (L35-54)"]
  nCommunicationPolicy["CommunicationPolicy (L62-89)"]
  nCommunicationDecision["CommunicationDecision (L97-153)"]
  nCommunicationPolicyResult["CommunicationPolicyResult (L161-185)"]
  i_nCommunicationPolicyEngine___init__systems_language_foundatio["CommunicationPolicyEngine.__init__"] --> nsystems_language_foundation_policy_models_py
  i_nCommunicationPolicyEngine_evaluate_policysystems_language_fo["CommunicationPolicyEngine.evaluate_policy"] --> nsystems_language_foundation_policy_models_py
  i_nCommunicationPolicyEngine_process_and_realizesystems_languag["CommunicationPolicyEngine.process_and_realize"] --> nsystems_language_foundation_policy_models_py
  i_nLanguageDeserializer_deserialize_communication_decisionsyste["LanguageDeserializer.deserialize_communication_decision"] --> nsystems_language_foundation_policy_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LANGUAGE FOUNDATION L5 POLICY MODELS CANONICAL COMMUNICATION POLICY & RESPONSE SELECTION DATA STRUCTURES =====*.
- [INFERRED] Class-level contract: *High-level operational mode of Ultron's communication response.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/foundation/realization_models.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LANGUAGE FOUNDATION L4 REALIZATION MODELS CANONICAL DETERMINISTIC SURFACE REALIZATION DATA STRUCTURES & TRACE *

- Path: `systems/language/foundation/realization_models.py:1-155` (verified length 155 lines, 7574 bytes).
- Classes: `RealizationStatus` L28-42 (bases: str,Enum, 1 methods); `RealizationTraceItem` L50-71 (bases: object, 1 methods); `RealizationTrace` L75-100 (bases: object, 1 methods); `RealizedText` L108-155 (bases: object, 1 methods).
- Owned state: module-level definitions only (4 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 17, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/foundation/language_realizer.py` x16 (e.g. `RealizationTrace`); `systems/language/serialization/deserializer.py` x1 (e.g. `RealizationStatus.from_string`).

```mermaid
flowchart LR
  nRealizationStatus["RealizationStatus (L28-42)"]
  nRealizationTraceItem["RealizationTraceItem (L50-71)"]
  nRealizationTrace["RealizationTrace (L75-100)"]
  nRealizedText["RealizedText (L108-155)"]
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
  i_nDeterministicLanguageRealizer_realizesystems_language_founda["DeterministicLanguageRealizer.realize"] --> nsystems_language_foundation_realization_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LANGUAGE FOUNDATION L4 REALIZATION MODELS CANONICAL DETERMINISTIC SURFACE REALIZATION DATA STRUCTURES & TRACE *.
- [INFERRED] Class-level contract: *Granular lineage item tracing a single realized surface token back to its origin.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 17 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/grounding/__init__.py`

### Q1. WHAT IS IT?

Module docstring: *Language-Sensorimotor Grounding Module. Binds linguistic tokens and imperative commands bi-directionally to perceived spatial entities and physical actuators without external LLMs.*

- Path: `systems/language/grounding/__init__.py:1-8` (verified length 8 lines, 292 bytes).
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

- [INFERRED] Stated intent: *Language-Sensorimotor Grounding Module. Binds linguistic tokens and imperative commands bi-directionally to perceived spatial entities and physical actuators without external LLMs.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/grounding/grounding_bridge.py`

### Q1. WHAT IS IT?

Module docstring: *GroundingBridge — Bidirectional Language-Sensorimotor Grounding Engine ====================================================================== Grounds verbal imperatives and referent phrases to perceiv*

- Path: `systems/language/grounding/grounding_bridge.py:1-666` (verified length 666 lines, 31861 bytes).
- Classes: `GroundingBridge` L30-666 (bases: object, 9 methods).
- Owned state: instance attributes `GroundingBridge.world_model` L45, `GroundingBridge.perception` L46, `GroundingBridge.lexical_store` L47, `GroundingBridge.confidence_threshold` L51
- Concurrency evidence: none detected
- In-edges: 35, out-edges: 26.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/grounding/grounding_bridge.py` x23 (e.g. `GroundingBridge._cat_set`); `systems/language/backup/system_pre_root_cause_fix.py` x4 (e.g. `GroundingBridge.__init__`); `systems/language/backup/system_pre_task001_1792522000.py` x4 (e.g. `GroundingBridge.__init__`); `systems/language/system.py` x4 (e.g. `GroundingBridge.__init__`).

Outgoing callees/channels: `CALL GroundingBridge._cat_set` x15; `CALL GroundingBridge.resolve_referent_to_entity` x3; `CALL GroundingBridge._split_spatial_relation` x2; `CALL LexicalKnowledgeStore.__init__` x1; `CALL LexicalKnowledgeStore` x1; `CALL LexicalKnowledgeStore.get_category_items` x1; `CALL GroundingBridge._extract_referent_tokens` x1; `CALL GroundingBridge._extract_centroid` x1; `CALL GroundingBridge._has_active_visual_scene` x1.

Evidence lines: `systems/language/grounding/grounding_bridge.py:50 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/grounding/grounding_bridge.py:50 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/grounding/grounding_bridge.py:56 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.get_category_items`, `systems/language/grounding/grounding_bridge.py:66 -> systems/language/grounding/grounding_bridge.py:GroundingBridge._cat_set`, `systems/language/grounding/grounding_bridge.py:112 -> systems/language/grounding/grounding_bridge.py:GroundingBridge._split_spatial_relation`, `systems/language/grounding/grounding_bridge.py:124 -> systems/language/grounding/grounding_bridge.py:GroundingBridge._extract_referent_tokens`, `systems/language/grounding/grounding_bridge.py:220 -> systems/language/grounding/grounding_bridge.py:GroundingBridge._extract_centroid`, `systems/language/grounding/grounding_bridge.py:390 -> systems/language/grounding/grounding_bridge.py:GroundingBridge._cat_set`.

```mermaid
flowchart LR
  nGroundingBridge["GroundingBridge (L30-666)"]
  nGroundingBridge___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nGroundingBridge___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nGroundingBridge__cat_set -.->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nGroundingBridge__extract_referent_tokens -->|"_cat_set"| t_nGroundingBridgeGroundingBridge__cat_set["GroundingBridge._cat_set @systems/language/grounding/grounding_bridge.py"]
  nGroundingBridge_resolve_referent_to_entity -->|"_split_spatial_relation"| t_nGroundingBridgeGroundingBridge__split_spatial_relation["GroundingBridge._split_spatial_relation @systems/language/grounding/grounding_bridge.py"]
  nGroundingBridge_resolve_referent_to_entity -->|"_extract_referent_tokens"| t_nGroundingBridgeGroundingBridge__extract_referent_tokens["GroundingBridge._extract_referent_tokens @systems/language/grounding/grounding_bridge.py"]
  nGroundingBridge_resolve_referent_to_entity -->|"_extract_centroid"| t_nGroundingBridgeGroundingBridge__extract_centroid["GroundingBridge._extract_centroid @systems/language/grounding/grounding_bridge.py"]
  nGroundingBridge_is_grounded_command -->|"_cat_set"| t_nGroundingBridgeGroundingBridge__cat_set["GroundingBridge._cat_set @systems/language/grounding/grounding_bridge.py"]
  nGroundingBridge_translate_grounded_command_to_actuator -->|"_cat_set"| t_nGroundingBridgeGroundingBridge__cat_set["GroundingBridge._cat_set @systems/language/grounding/grounding_bridge.py"]
  nGroundingBridge_translate_grounded_command_to_actuator -->|"resolve_referent_to_entity"| t_nGroundingBridgeGroundingBridge_resolve_referent_to_entity["GroundingBridge.resolve_referent_to_entity @systems/language/grounding/grounding_bridge.py"]
  nGroundingBridge_translate_grounded_command_to_actuator -->|"_split_spatial_relation"| t_nGroundingBridgeGroundingBridge__split_spatial_relation["GroundingBridge._split_spatial_relation @systems/language/grounding/grounding_bridge.py"]
  nGroundingBridge_translate_grounded_command_to_actuator -->|"_has_active_visual_scene"| t_nGroundingBridgeGroundingBridge__has_active_visual_scene["GroundingBridge._has_active_visual_scene @systems/language/grounding/grounding_bridge.py"]
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_grounding_grounding_bridge_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_grounding_grounding_bridge_py
  i_nLanguageSystem_ground_commandsystems_language_backup_system_["LanguageSystem.ground_command"] --> nsystems_language_grounding_grounding_bridge_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_grounding_grounding_bridge_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_grounding_grounding_bridge_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_grounding_grounding_bridge_py
  i_nLanguageSystem_ground_commandsystems_language_backup_system_["LanguageSystem.ground_command"] --> nsystems_language_grounding_grounding_bridge_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_tas["LanguageSystem.execute"] --> nsystems_language_grounding_grounding_bridge_py
  i_nGroundingBridge__extract_referent_tokenssystems_language_gro["GroundingBridge._extract_referent_tokens"] --> nsystems_language_grounding_grounding_bridge_py
  i_nGroundingBridge_resolve_referent_to_entitysystems_language_g["GroundingBridge.resolve_referent_to_entity"] --> nsystems_language_grounding_grounding_bridge_py
  i_nGroundingBridge_resolve_referent_to_entitysystems_language_g["GroundingBridge.resolve_referent_to_entity"] --> nsystems_language_grounding_grounding_bridge_py
  i_nGroundingBridge_resolve_referent_to_entitysystems_language_g["GroundingBridge.resolve_referent_to_entity"] --> nsystems_language_grounding_grounding_bridge_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GroundingBridge.__init__` L50 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `GroundingBridge.__init__` L50 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `GroundingBridge._cat_set` L56 -> `LexicalKnowledgeStore.get_category_items` [CALL/CONDITIONAL]
1. `GroundingBridge._extract_referent_tokens` L66 -> `GroundingBridge._cat_set` [CALL/LIVE_WIRED]
1. `GroundingBridge.resolve_referent_to_entity` L112 -> `GroundingBridge._split_spatial_relation` [CALL/LIVE_WIRED]
1. `GroundingBridge.resolve_referent_to_entity` L124 -> `GroundingBridge._extract_referent_tokens` [CALL/LIVE_WIRED]
1. `GroundingBridge.resolve_referent_to_entity` L220 -> `GroundingBridge._extract_centroid` [CALL/LIVE_WIRED]
1. `GroundingBridge.is_grounded_command` L390 -> `GroundingBridge._cat_set` [CALL/LIVE_WIRED]
1. `GroundingBridge.is_grounded_command` L391 -> `GroundingBridge._cat_set` [CALL/LIVE_WIRED]
1. `GroundingBridge.is_grounded_command` L392 -> `GroundingBridge._cat_set` [CALL/LIVE_WIRED]
1. `GroundingBridge.is_grounded_command` L393 -> `GroundingBridge._cat_set` [CALL/LIVE_WIRED]
1. `GroundingBridge.is_grounded_command` L394 -> `GroundingBridge._cat_set` [CALL/LIVE_WIRED]
1. `GroundingBridge.is_grounded_command` L395 -> `GroundingBridge._cat_set` [CALL/LIVE_WIRED]
1. `GroundingBridge.translate_grounded_command_to_actuator` L416 -> `GroundingBridge._cat_set` [CALL/LIVE_WIRED]

Error path: 11 handler(s) degrade silently (lines 137, 142, 150, 363, 369, 377)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *GroundingBridge — Bidirectional Language-Sensorimotor Grounding Engine ====================================================================== Grounds verbal imperatives and referent phrases to perceiv*.
- [INFERRED] Class-level contract: *Translates verbal commands into physically grounded actuator instructions and maps natural language referents to perceived spatial entities. Contains ZERO hardcoded verb or stopword sets in Python cod*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 11 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 26 verified out-edge(s) and 35 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at systems/language/grounding/grounding_bridge.py:150, 137, 142, 377, 363, 369 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x5** at systems/language/grounding/grounding_bridge.py:150, 142, 377, 363, 369 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 150,137,142,377,363,369); SILENT_EXCEPT_PASS(x5 @ 150,142,377,363,369).
- 1 conditional wire(s) fire only under feature/config guards: LexicalKnowledgeStore.get_category_items.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/health/monitor.py`

### Q1. WHAT IS IT?

- Path: `systems/language/health/monitor.py:1-46` (verified length 46 lines, 1804 bytes).
- Classes: `LanguageHealthMonitor` L6-46 (bases: object, 3 methods).
- Owned state: instance attributes `LanguageHealthMonitor._tracker` L9, `LanguageHealthMonitor._lock` L10, `LanguageHealthMonitor._health_status` L11, `LanguageHealthMonitor._degradation_state` L12
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `LanguageHealthMonitor.__init__`); `systems/language/factory.py` x2 (e.g. `LanguageHealthMonitor.__init__`).

Outgoing callees/channels: `CALL LanguageHealth` x1.

Evidence lines: `systems/language/health/monitor.py:39 -> systems/language/models.py:LanguageHealth`.

```mermaid
flowchart LR
  nLanguageHealthMonitor["LanguageHealthMonitor (L6-46)"]
  nLanguageHealthMonitor_get_health_report -->|"LanguageHealth"| t_nLanguageHealthLanguageHealth["LanguageHealth @systems/language/models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_health_monitor_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_health_monitor_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_health_monitor_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_health_monitor_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageHealthMonitor.get_health_report` L39 -> `LanguageHealth` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 32, 36)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Monitors real-time operational health and telemetry reports.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/language/health/monitor.py:32, 36 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 32,36).
- Dead callables in this file: `LanguageHealthMonitor.update_state` L14, `LanguageHealthMonitor.get_health_report` L19.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/history/backend.py`

### Q1. WHAT IS IT?

Module docstring: *SQLiteLanguageHistoryBackend — Persistent Language Conversation History Store.  WHY NEEDED:   Before: history was stored in a plain in-memory dict (database_path=":memory:").   Problem: Brain restart *

- Path: `systems/language/history/backend.py:1-142` (verified length 142 lines, 5482 bytes).
- Classes: `SQLiteLanguageHistoryBackend` L33-141 (bases: ILanguageHistoryBackend, 6 methods).
- Owned state: instance attributes `SQLiteLanguageHistoryBackend._lock` L42, `SQLiteLanguageHistoryBackend._database_path` L43, `SQLiteLanguageHistoryBackend._conn` L44; SQLite handles ['conn = sqlite3.connect(']
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 11.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `SQLiteLanguageHistoryBackend.__init__`); `systems/language/factory.py` x2 (e.g. `SQLiteLanguageHistoryBackend.__init__`); `systems/language/history/backend.py` x1 (e.g. `SQLiteLanguageHistoryBackend._initialize_db`).

Outgoing callees/channels: `DB_READ sqlite3.Cursor.execute` x4; `DB_WRITE sqlite3.Cursor.execute` x3; `DB_COMMIT sqlite3.Connection.commit` x2; `CALL SQLiteLanguageHistoryBackend._initialize_db` x1; `DB_CONNECT sqlite3.connect` x1.

Evidence lines: `systems/language/history/backend.py:44 -> systems/language/history/backend.py:SQLiteLanguageHistoryBackend._initialize_db`, `systems/language/history/backend.py:56 -> external:sqlite3.connect`, `systems/language/history/backend.py:61 -> external:sqlite3.Cursor.execute`, `systems/language/history/backend.py:62 -> external:sqlite3.Cursor.execute`, `systems/language/history/backend.py:63 -> external:sqlite3.Cursor.execute`, `systems/language/history/backend.py:73 -> external:sqlite3.Cursor.execute`, `systems/language/history/backend.py:76 -> external:sqlite3.Connection.commit`, `systems/language/history/backend.py:90 -> external:sqlite3.Cursor.execute`.

```mermaid
flowchart LR
  nSQLiteLanguageHistoryBackend["SQLiteLanguageHistoryBackend (L33-141)"]
  nSQLiteLanguageHistoryBackend___init__ -->|"_initialize_db"| t_nSQLiteLanguageHistoryBackendSQLiteLanguageHistoryBackend__in["SQLiteLanguageHistoryBackend._initialize_db @systems/language/history/backend.py"]
  nSQLiteLanguageHistoryBackend__initialize_db -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nSQLiteLanguageHistoryBackend__initialize_db -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteLanguageHistoryBackend__initialize_db -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nSQLiteLanguageHistoryBackend_write_turn -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteLanguageHistoryBackend_write_turn -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nSQLiteLanguageHistoryBackend_read_turns -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteLanguageHistoryBackend_get_session_summary -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_history_backend_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_history_backend_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_history_backend_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_history_backend_py
  i_nSQLiteLanguageHistoryBackend___init__systems_language_histor["SQLiteLanguageHistoryBackend.__init__"] --> nsystems_language_history_backend_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SQLiteLanguageHistoryBackend.__init__` L44 -> `SQLiteLanguageHistoryBackend._initialize_db` [CALL/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend._initialize_db` L56 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend._initialize_db` L61 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend._initialize_db` L62 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend._initialize_db` L63 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend._initialize_db` L73 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend._initialize_db` L76 -> `sqlite3.Connection.commit` [DB_COMMIT/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend.write_turn` L90 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend.write_turn` L96 -> `sqlite3.Connection.commit` [DB_COMMIT/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend.read_turns` L105 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SQLiteLanguageHistoryBackend.get_session_summary` L122 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]

Error path: 3 handler(s) degrade silently (lines 114, 140)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *SQLiteLanguageHistoryBackend — Persistent Language Conversation History Store.  WHY NEEDED:   Before: history was stored in a plain in-memory dict (database_path=":memory:").   Problem: Brain restart *.
- [INFERRED] Class-level contract: *Persistent SQLite-backed language conversation history store.  Replaces the previous in-memory dict implementation. History is written to disk and survives Brain restarts.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 11 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x2** at systems/language/history/backend.py:114, 140 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/language/history/backend.py:140 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x2 @ 114,140); SQLITE_HANDLE(x1 @ 56); BROAD_EXCEPT(x1 @ 140).
- Dead callables in this file: `SQLiteLanguageHistoryBackend.write_turn` L79, `SQLiteLanguageHistoryBackend.read_turns` L98, `SQLiteLanguageHistoryBackend.get_session_summary` L118, `SQLiteLanguageHistoryBackend.close` L135.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/hooks/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/language/hooks/registry.py:1-35` (verified length 35 lines, 1296 bytes).
- Classes: `LanguageHooksRegistry` L5-35 (bases: ILanguageHooks, 3 methods).
- Owned state: instance attributes `LanguageHooksRegistry._lock` L8, `LanguageHooksRegistry._hooks` L9
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `LanguageHooksRegistry.__init__`); `systems/language/factory.py` x2 (e.g. `LanguageHooksRegistry.__init__`).

```mermaid
flowchart LR
  nLanguageHooksRegistry["LanguageHooksRegistry (L5-35)"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_hooks_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_hooks_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_hooks_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_hooks_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (line 33)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages system callbacks/hooks thread-safely using Copy-on-Write logic.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/language/hooks/registry.py:33 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/language/hooks/registry.py:33 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 33); BROAD_EXCEPT(x1 @ 33).
- Dead callables in this file: `LanguageHooksRegistry.register` L18, `LanguageHooksRegistry.trigger` L26.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/interfaces.py`

### Q1. WHAT IS IT?

- Path: `systems/language/interfaces.py:1-125` (verified length 125 lines, 3883 bytes).
- Classes: `ILanguageSystem` L14-17 (bases: CanonicalILanguageSystem,ABC, 1 methods); `IPromptBuilder` L19-22 (bases: ABC, 1 methods); `IConversationManager` L24-31 (bases: ABC, 2 methods); `IIntentParser` L33-36 (bases: ABC, 1 methods); `IMessageInterpreter` L38-41 (bases: ABC, 1 methods); `IStrategyPlanner` L43-46 (bases: ABC, 1 methods); `IClarificationEngine` L48-51 (bases: ABC, 1 methods); `IGroundingValidator` L53-56 (bases: ABC, 1 methods); `IResponseValidator` L58-61 (bases: ABC, 1 methods); `IResponseBuilder` L65-68 (bases: ABC, 1 methods); `IReasoningProvider` L70-73 (bases: ABC, 1 methods); `ITranslationProvider` L75-78 (bases: ABC, 1 methods).
- Owned state: module-level definitions only (19 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nILanguageSystem["ILanguageSystem (L14-17)"]
  nIPromptBuilder["IPromptBuilder (L19-22)"]
  nIConversationManager["IConversationManager (L24-31)"]
  nIIntentParser["IIntentParser (L33-36)"]
  nIMessageInterpreter["IMessageInterpreter (L38-41)"]
  nIStrategyPlanner["IStrategyPlanner (L43-46)"]
  nIClarificationEngine["IClarificationEngine (L48-51)"]
  nIGroundingValidator["IGroundingValidator (L53-56)"]
  nIResponseValidator["IResponseValidator (L58-61)"]
  nIResponseBuilder["IResponseBuilder (L65-68)"]
  nIReasoningProvider["IReasoningProvider (L70-73)"]
  nITranslationProvider["ITranslationProvider (L75-78)"]
  nISummarizer["ISummarizer (L80-83)"]
  nISafetyFilter["ISafetyFilter (L85-88)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] The file is a systems module wired through 22 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/models.py`

### Q1. WHAT IS IT?

- Path: `systems/language/models.py:1-492` (verified length 492 lines, 15498 bytes).
- Classes: `MessageSource` L8-16 (bases: str,Enum, 0 methods); `SpeechActType` L18-39 (bases: str,Enum, 0 methods); `ConstraintType` L42-50 (bases: str,Enum, 0 methods); `AmbiguityStatus` L52-58 (bases: str,Enum, 0 methods); `ConstraintProvenance` L61-67 (bases: object, 0 methods); `IntentHypothesis` L70-78 (bases: object, 0 methods); `StructuredIntent` L81-132 (bases: object, 8 methods); `UserMessage` L135-146 (bases: object, 1 methods); `BrainDecision` L149-152 (bases: object, 0 methods); `LanguageContext` L155-212 (bases: object, 0 methods); `LanguageInput` L216-225 (bases: object, 0 methods); `DialogueState` L228-248 (bases: object, 0 methods).
- Owned state: module-level definitions only (31 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 125, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/serialization/deserializer.py` x28 (e.g. `DialogueState`); `systems/language/system.py` x18 (e.g. `LanguageInput`); `systems/language/pipeline/intent_engine.py` x15 (e.g. `LanguageEntity`); `systems/language/backup/system_pre_root_cause_fix.py` x14 (e.g. `LanguageInput`); `systems/language/backup/system_pre_task001_1792522000.py` x14 (e.g. `LanguageInput`); `systems/executive/executive.py` x12 (e.g. `UserMessage`); `systems/language/pipeline/parser.py` x10 (e.g. `LanguageSlot`); `systems/language/pipeline/semantic_interpreter.py` x4 (e.g. `ConstraintProvenance`); `systems/language/conversation/session.py` x2 (e.g. `DialogueState`); `ultron_cli.py` x1 (e.g. `LanguageInput`).

```mermaid
flowchart LR
  nMessageSource["MessageSource (L8-16)"]
  nSpeechActType["SpeechActType (L18-39)"]
  nConstraintType["ConstraintType (L42-50)"]
  nAmbiguityStatus["AmbiguityStatus (L52-58)"]
  nConstraintProvenance["ConstraintProvenance (L61-67)"]
  nIntentHypothesis["IntentHypothesis (L70-78)"]
  nStructuredIntent["StructuredIntent (L81-132)"]
  nUserMessage["UserMessage (L135-146)"]
  nBrainDecision["BrainDecision (L149-152)"]
  nLanguageContext["LanguageContext (L155-212)"]
  nLanguageInput["LanguageInput (L216-225)"]
  nDialogueState["DialogueState (L228-248)"]
  nDialoguePlan["DialoguePlan (L254-259)"]
  nPromptRequest["PromptRequest (L263-267)"]
  i_nUltronConsole_process_inputultron_cli_py_453____systems_lang["UltronConsole.process_input"] --> nsystems_language_models_py
  i_nExecutive__build_user_messagesystems_executive_executive_py_["Executive._build_user_message"] --> nsystems_language_models_py
  i_nExecutive__build_user_messagesystems_executive_executive_py_["Executive._build_user_message"] --> nsystems_language_models_py
  i_nExecutive__build_user_messagesystems_executive_executive_py_["Executive._build_user_message"] --> nsystems_language_models_py
  i_nExecutive__build_user_messagesystems_executive_executive_py_["Executive._build_user_message"] --> nsystems_language_models_py
  i_nExecutive__build_user_messagesystems_executive_executive_py_["Executive._build_user_message"] --> nsystems_language_models_py
  i_nExecutive__build_user_messagesystems_executive_executive_py_["Executive._build_user_message"] --> nsystems_language_models_py
  i_nExecutive__build_user_messagesystems_executive_executive_py_["Executive._build_user_message"] --> nsystems_language_models_py
  i_nExecutive__handle_living_interruptsystems_executive_executiv["Executive._handle_living_interrupt"] --> nsystems_language_models_py
  i_nExecutive__handle_living_interruptsystems_executive_executiv["Executive._handle_living_interrupt"] --> nsystems_language_models_py
  i_nExecutive__build_language_contextsystems_executive_executive["Executive._build_language_context"] --> nsystems_language_models_py
  i_nExecutive_export_decisionsystems_executive_executive_py_6388["Executive.export_decision"] --> nsystems_language_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Immutable cognitive snapshot built by Executive._build_language_context(). Consumed by LanguageSystem.execute() for zero-trust linguistic synthesis.*.
- [INFERRED] The file is a systems module wired through 59 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 125 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `StructuredIntent.intent_type` L96, `StructuredIntent.name` L100, `StructuredIntent.action` L104, `StructuredIntent.goal_expression` L108, `StructuredIntent.confidence` L112, `StructuredIntent.urgency` L116, `StructuredIntent.entities` L120, `StructuredIntent.slots` L128, `LanguageResult.is_success` L402.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 9 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/clarification.py`

### Q1. WHAT IS IT?

- Path: `systems/language/pipeline/clarification.py:1-92` (verified length 92 lines, 4022 bytes).
- Classes: `ClarificationEngine` L12-91 (bases: IClarificationEngine, 3 methods).
- Owned state: instance attributes `ClarificationEngine._realizer` L18
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `ClarificationEngine.__init__`); `systems/language/factory.py` x2 (e.g. `ClarificationEngine.__init__`); `systems/language/pipeline/clarification.py` x1 (e.g. `ClarificationEngine._get_realizer`).

Outgoing callees/channels: `CALL MeaningRepresentation` x4; `CALL DeterministicLanguageRealizer.__init__` x1; `CALL DeterministicLanguageRealizer` x1; `CALL SentencePlan` x1; `CALL ClarificationEngine._get_realizer` x1.

Evidence lines: `systems/language/pipeline/clarification.py:23 -> systems/language/foundation/language_realizer.py:DeterministicLanguageRealizer.__init__`, `systems/language/pipeline/clarification.py:23 -> systems/language/foundation/language_realizer.py:DeterministicLanguageRealizer`, `systems/language/pipeline/clarification.py:42 -> systems/language/foundation/meaning_models.py:MeaningRepresentation`, `systems/language/pipeline/clarification.py:52 -> systems/language/foundation/meaning_models.py:MeaningRepresentation`, `systems/language/pipeline/clarification.py:62 -> systems/language/foundation/meaning_models.py:MeaningRepresentation`, `systems/language/pipeline/clarification.py:72 -> systems/language/foundation/meaning_models.py:MeaningRepresentation`, `systems/language/pipeline/clarification.py:81 -> systems/language/foundation/meaning_models.py:SentencePlan`, `systems/language/pipeline/clarification.py:88 -> systems/language/pipeline/clarification.py:ClarificationEngine._get_realizer`.

```mermaid
flowchart LR
  nClarificationEngine["ClarificationEngine (L12-91)"]
  nClarificationEngine__get_realizer -->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nClarificationEngine__get_realizer -->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nClarificationEngine_check_sufficiency -->|"MeaningRepresentation"| t_nMeaningRepresentationMeaningRepresentation["MeaningRepresentation @systems/language/foundation/meaning_models.py"]
  nClarificationEngine_check_sufficiency -->|"SentencePlan"| t_nSentencePlanSentencePlan["SentencePlan @systems/language/foundation/meaning_models.py"]
  nClarificationEngine_check_sufficiency -->|"_get_realizer"| t_nClarificationEngineClarificationEngine__get_realizer["ClarificationEngine._get_realizer @systems/language/pipeline/clarification.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_clarification_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_clarification_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_clarification_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_clarification_py
  i_nClarificationEngine_check_sufficiencysystems_language_pipeli["ClarificationEngine.check_sufficiency"] --> nsystems_language_pipeline_clarification_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ClarificationEngine._get_realizer` L23 -> `DeterministicLanguageRealizer.__init__` [CALL/LIVE_WIRED]
1. `ClarificationEngine._get_realizer` L23 -> `DeterministicLanguageRealizer` [CALL/LIVE_WIRED]
1. `ClarificationEngine.check_sufficiency` L42 -> `MeaningRepresentation` [CALL/LIVE_WIRED]
1. `ClarificationEngine.check_sufficiency` L52 -> `MeaningRepresentation` [CALL/LIVE_WIRED]
1. `ClarificationEngine.check_sufficiency` L62 -> `MeaningRepresentation` [CALL/LIVE_WIRED]
1. `ClarificationEngine.check_sufficiency` L72 -> `MeaningRepresentation` [CALL/LIVE_WIRED]
1. `ClarificationEngine.check_sufficiency` L81 -> `SentencePlan` [CALL/LIVE_WIRED]
1. `ClarificationEngine.check_sufficiency` L88 -> `ClarificationEngine._get_realizer` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Checks if the available information is sufficient for unambiguous action execution, synthesizing dynamic, slot-driven clarification requests via the L1-L4 Foundation Realizer.*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 8 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ClarificationEngine.check_sufficiency` L26.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/fast_semantic_model.py`

### Q1. WHAT IS IT?

Module docstring: *fast_semantic_model.py — Clean Abstraction Layer for Ultron's Fast Multilingual Semantic Model  Target Model: paraphrase-multilingual-MiniLM-L12-v2 Local Path: models/weights/intent/paraphrase-multili*

- Path: `systems/language/pipeline/fast_semantic_model.py:1-185` (verified length 185 lines, 7763 bytes).
- Classes: `FastSemanticModel` L21-185 (bases: object, 8 methods).
- Owned state: instance attributes `FastSemanticModel._model_dir` L39, `FastSemanticModel._model` L40, `FastSemanticModel._embedding_cache` L41, `FastSemanticModel._cache_capacity` L42, `FastSemanticModel._is_offline_loaded` L43, `FastSemanticModel.lexical_store` L44
- Concurrency evidence: none detected
- In-edges: 13, out-edges: 10.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/pipeline/fast_semantic_model.py` x5 (e.g. `FastSemanticModel._load_model`); `systems/emotion/core/empathy_mirror.py` x2 (e.g. `FastSemanticModel.__init__`); `systems/goal/planner/cbr_engine.py` x2 (e.g. `FastSemanticModel.__init__`); `systems/language/pipeline/intent_engine.py` x2 (e.g. `FastSemanticModel.__init__`); `systems/language/system.py` x2 (e.g. `FastSemanticModel.__init__`).

Outgoing callees/channels: `CALL FastSemanticModel.encode` x3; `CALL CanonicalModelRegistry.get_instance` x2; `CALL LexicalKnowledgeStore.__init__` x1; `CALL LexicalKnowledgeStore` x1; `CALL FastSemanticModel._load_model` x1; `CALL LexicalKnowledgeStore.get_semantic_anchors` x1; `CALL FastSemanticModel.similarity` x1.

Evidence lines: `systems/language/pipeline/fast_semantic_model.py:47 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/pipeline/fast_semantic_model.py:47 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/pipeline/fast_semantic_model.py:48 -> systems/language/pipeline/fast_semantic_model.py:FastSemanticModel._load_model`, `systems/language/pipeline/fast_semantic_model.py:55 -> models/model_registry.py:CanonicalModelRegistry.get_instance`, `systems/language/pipeline/fast_semantic_model.py:97 -> models/model_registry.py:CanonicalModelRegistry.get_instance`, `systems/language/pipeline/fast_semantic_model.py:132 -> systems/language/pipeline/fast_semantic_model.py:FastSemanticModel.encode`, `systems/language/pipeline/fast_semantic_model.py:138 -> systems/language/pipeline/fast_semantic_model.py:FastSemanticModel.encode`, `systems/language/pipeline/fast_semantic_model.py:139 -> systems/language/pipeline/fast_semantic_model.py:FastSemanticModel.encode`.

```mermaid
flowchart LR
  nFastSemanticModel["FastSemanticModel (L21-185)"]
  nFastSemanticModel___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nFastSemanticModel___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nFastSemanticModel___init__ -->|"_load_model"| t_nFastSemanticModelFastSemanticModel__load_model["FastSemanticModel._load_model @systems/language/pipeline/fast_semantic_model.py"]
  nFastSemanticModel__load_model -.->|"get_instance"| t_nCanonicalModelRegistryCanonicalModelRegistry_get_instance["CanonicalModelRegistry.get_instance @models/model_registry.py"]
  nFastSemanticModel_encode -.->|"get_instance"| t_nCanonicalModelRegistryCanonicalModelRegistry_get_instance["CanonicalModelRegistry.get_instance @models/model_registry.py"]
  nFastSemanticModel_encode_batch -->|"encode"| t_nFastSemanticModelFastSemanticModel_encode["FastSemanticModel.encode @systems/language/pipeline/fast_semantic_model.py"]
  nFastSemanticModel_similarity -->|"encode"| t_nFastSemanticModelFastSemanticModel_encode["FastSemanticModel.encode @systems/language/pipeline/fast_semantic_model.py"]
  nFastSemanticModel_semantic_concept_anchors -.->|"get_semantic_anchors"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_semantic_anch["LexicalKnowledgeStore.get_semantic_anchors @systems/language/foundation/lexical_store.py"]
  nFastSemanticModel_classify_semantic_concept -->|"similarity"| t_nFastSemanticModelFastSemanticModel_similarity["FastSemanticModel.similarity @systems/language/pipeline/fast_semantic_model.py"]
  i_nEmpathyMirrorEngine__get_fast_modelsystems_emotion_core_empa["EmpathyMirrorEngine._get_fast_model"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nEmpathyMirrorEngine__get_fast_modelsystems_emotion_core_empa["EmpathyMirrorEngine._get_fast_model"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nCBREngine__get_fast_modelsystems_goal_planner_cbr_engine_py_["CBREngine._get_fast_model"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nCBREngine__get_fast_modelsystems_goal_planner_cbr_engine_py_["CBREngine._get_fast_model"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nFastSemanticModel___init__systems_language_pipeline_fast_sem["FastSemanticModel.__init__"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nFastSemanticModel_encode_batchsystems_language_pipeline_fast["FastSemanticModel.encode_batch"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nFastSemanticModel_similaritysystems_language_pipeline_fast_s["FastSemanticModel.similarity"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nFastSemanticModel_similaritysystems_language_pipeline_fast_s["FastSemanticModel.similarity"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nFastSemanticModel_classify_semantic_conceptsystems_language_["FastSemanticModel.classify_semantic_concept"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nIntentEngine___init__systems_language_pipeline_intent_engine["IntentEngine.__init__"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nIntentEngine___init__systems_language_pipeline_intent_engine["IntentEngine.__init__"] --> nsystems_language_pipeline_fast_semantic_model_py
  i_nLanguageSystem___init__systems_language_system_py_152____sys["LanguageSystem.__init__"] --> nsystems_language_pipeline_fast_semantic_model_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `FastSemanticModel.__init__` L47 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `FastSemanticModel.__init__` L47 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `FastSemanticModel.__init__` L48 -> `FastSemanticModel._load_model` [CALL/LIVE_WIRED]
1. `FastSemanticModel._load_model` L55 -> `CanonicalModelRegistry.get_instance` [CALL/CONDITIONAL]
1. `FastSemanticModel.encode` L97 -> `CanonicalModelRegistry.get_instance` [CALL/CONDITIONAL]
1. `FastSemanticModel.encode_batch` L132 -> `FastSemanticModel.encode` [CALL/LIVE_WIRED]
1. `FastSemanticModel.similarity` L138 -> `FastSemanticModel.encode` [CALL/LIVE_WIRED]
1. `FastSemanticModel.similarity` L139 -> `FastSemanticModel.encode` [CALL/LIVE_WIRED]
1. `FastSemanticModel.semantic_concept_anchors` L153 -> `LexicalKnowledgeStore.get_semantic_anchors` [CALL/CONDITIONAL]
1. `FastSemanticModel.classify_semantic_concept` L165 -> `FastSemanticModel.similarity` [CALL/LIVE_WIRED]

Error path: 5 handler(s) degrade silently (lines 71, 98, 100)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *fast_semantic_model.py — Clean Abstraction Layer for Ultron's Fast Multilingual Semantic Model  Target Model: paraphrase-multilingual-MiniLM-L12-v2 Local Path: models/weights/intent/paraphrase-multili*.
- [INFERRED] Class-level contract: *Production Fast Semantic Model Abstraction. Wraps paraphrase-multilingual-MiniLM-L12-v2 for fast local intent routing and CBR vector retrieval.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] Its 5 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 10 verified out-edge(s) and 13 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/language/pipeline/fast_semantic_model.py:71, 100, 98 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at systems/language/pipeline/fast_semantic_model.py:71, 98 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: MODEL_WEIGHTS(x4 @ 5,8,27,58); BROAD_EXCEPT(x3 @ 71,100,98); SILENT_EXCEPT_PASS(x2 @ 71,98).
- Dead callables in this file: `FastSemanticModel.encode_batch` L130, `FastSemanticModel.semantic_concept_anchors` L151, `FastSemanticModel.classify_semantic_concept` L156, `FastSemanticModel.get_metadata` L176.
- 3 conditional wire(s) fire only under feature/config guards: CanonicalModelRegistry.get_instance, CanonicalModelRegistry.get_instance, LexicalKnowledgeStore.get_semantic_anchors.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/formatter.py`

### Q1. WHAT IS IT?

- Path: `systems/language/pipeline/formatter.py:1-37` (verified length 37 lines, 1508 bytes).
- Classes: `OutputFormatter` L6-37 (bases: IFormatter, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `OutputFormatter`); `systems/language/factory.py` x1 (e.g. `OutputFormatter`).

Outgoing callees/channels: `CALL LanguageOutput` x1.

Evidence lines: `systems/language/pipeline/formatter.py:30 -> systems/language/models.py:LanguageOutput`.

```mermaid
flowchart LR
  nOutputFormatter["OutputFormatter (L6-37)"]
  nOutputFormatter_format_output -->|"LanguageOutput"| t_nLanguageOutputLanguageOutput["LanguageOutput @systems/language/models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_formatter_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_formatter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `OutputFormatter.format_output` L30 -> `LanguageOutput` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (line 20)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Formats output text parameters and assemblies structured JSON/CBOR tool payloads.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/language/pipeline/formatter.py:20 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/language/pipeline/formatter.py:20 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 20); BROAD_EXCEPT(x1 @ 20).
- Dead callables in this file: `OutputFormatter.format_output` L8.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/grounding.py`

### Q1. WHAT IS IT?

- Path: `systems/language/pipeline/grounding.py:1-83` (verified length 83 lines, 3713 bytes).
- Classes: `GroundingValidator` L12-82 (bases: IGroundingValidator, 3 methods).
- Owned state: instance attributes `GroundingValidator._realizer` L18
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `GroundingValidator.__init__`); `systems/language/factory.py` x2 (e.g. `GroundingValidator.__init__`); `systems/language/pipeline/grounding.py` x1 (e.g. `GroundingValidator._get_realizer`).

Outgoing callees/channels: `CALL DeterministicLanguageRealizer.__init__` x1; `CALL DeterministicLanguageRealizer` x1; `CALL MeaningRepresentation` x1; `CALL SentencePlan` x1; `CALL GroundingValidator._get_realizer` x1; `CALL ResponseCandidate` x1.

Evidence lines: `systems/language/pipeline/grounding.py:23 -> systems/language/foundation/language_realizer.py:DeterministicLanguageRealizer.__init__`, `systems/language/pipeline/grounding.py:23 -> systems/language/foundation/language_realizer.py:DeterministicLanguageRealizer`, `systems/language/pipeline/grounding.py:59 -> systems/language/foundation/meaning_models.py:MeaningRepresentation`, `systems/language/pipeline/grounding.py:68 -> systems/language/foundation/meaning_models.py:SentencePlan`, `systems/language/pipeline/grounding.py:74 -> systems/language/pipeline/grounding.py:GroundingValidator._get_realizer`, `systems/language/pipeline/grounding.py:76 -> systems/language/models.py:ResponseCandidate`.

```mermaid
flowchart LR
  nGroundingValidator["GroundingValidator (L12-82)"]
  nGroundingValidator__get_realizer -->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nGroundingValidator__get_realizer -->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nGroundingValidator_validate_grounding -.->|"MeaningRepresentation"| t_nMeaningRepresentationMeaningRepresentation["MeaningRepresentation @systems/language/foundation/meaning_models.py"]
  nGroundingValidator_validate_grounding -.->|"SentencePlan"| t_nSentencePlanSentencePlan["SentencePlan @systems/language/foundation/meaning_models.py"]
  nGroundingValidator_validate_grounding -.->|"_get_realizer"| t_nGroundingValidatorGroundingValidator__get_realizer["GroundingValidator._get_realizer @systems/language/pipeline/grounding.py"]
  nGroundingValidator_validate_grounding -.->|"ResponseCandidate"| t_nResponseCandidateResponseCandidate["ResponseCandidate @systems/language/models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_grounding_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_grounding_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_grounding_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_grounding_py
  i_nGroundingValidator_validate_groundingsystems_language_pipeli["GroundingValidator.validate_grounding"] --> nsystems_language_pipeline_grounding_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GroundingValidator._get_realizer` L23 -> `DeterministicLanguageRealizer.__init__` [CALL/LIVE_WIRED]
1. `GroundingValidator._get_realizer` L23 -> `DeterministicLanguageRealizer` [CALL/LIVE_WIRED]
1. `GroundingValidator.validate_grounding` L59 -> `MeaningRepresentation` [CALL/CONDITIONAL]
1. `GroundingValidator.validate_grounding` L68 -> `SentencePlan` [CALL/CONDITIONAL]
1. `GroundingValidator.validate_grounding` L74 -> `GroundingValidator._get_realizer` [CALL/CONDITIONAL]
1. `GroundingValidator.validate_grounding` L76 -> `ResponseCandidate` [CALL/CONDITIONAL]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Validates candidate responses against empirical evidence, retrieved episodic memories, and metacognitive confidence boundaries via the L1-L4 Foundation Realizer.*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GroundingValidator.validate_grounding` L26.
- 4 conditional wire(s) fire only under feature/config guards: MeaningRepresentation, SentencePlan, GroundingValidator._get_realizer, ResponseCandidate.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/ingestion.py`

### Q1. WHAT IS IT?

- Path: `systems/language/pipeline/ingestion.py:1-16` (verified length 16 lines, 656 bytes).
- Classes: `LanguageIngestion` L3-15 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `LanguageIngestion`); `systems/language/factory.py` x1 (e.g. `LanguageIngestion`).

```mermaid
flowchart LR
  nLanguageIngestion["LanguageIngestion (L3-15)"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_ingestion_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_ingestion_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Handles raw input standardizations and normalizations.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LanguageIngestion.normalize_input` L5.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/intent_engine.py`

### Q1. WHAT IS IT?

Module docstring: *intent_engine.py — Structured Intent Engine & Ambiguity Manager for Ultron  Responsibilities:   1. Intent Hypothesis Generation & Evidence Ranking   2. Ambiguity & Contradiction Detection   3. Risk-Ad*

- Path: `systems/language/pipeline/intent_engine.py:1-703` (verified length 703 lines, 32822 bytes).
- Classes: `IntentEngine` L40-703 (bases: object, 15 methods).
- Module functions: `_tokenize()` L16.
- Owned state: instance attributes `IntentEngine._realizer` L65, `IntentEngine.lexical_store` L67, `IntentEngine.interpreter` L74, `IntentEngine.reference_resolver` L75, `IntentEngine.fast_model` L76, `IntentEngine.base_commit_threshold` L77, `IntentEngine.risk_map` L78, `IntentEngine.stopwords` L79, `IntentEngine.keyword_patterns` L80
- Concurrency evidence: none detected
- In-edges: 26, out-edges: 73.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/pipeline/intent_engine.py` x13 (e.g. `IntentEngine._sync_from_lexical_store`); `systems/language/system.py` x4 (e.g. `IntentEngine.__init__`); `systems/language/backup/system_pre_root_cause_fix.py` x3 (e.g. `IntentEngine.__init__`); `systems/language/backup/system_pre_task001_1792522000.py` x3 (e.g. `IntentEngine.__init__`); `systems/language/pipeline/parser.py` x3 (e.g. `IntentEngine.__init__`).

Outgoing callees/channels: `CALL LexicalKnowledgeStore.get_category_items` x14; `CALL IntentHypothesis` x13; `CALL IntentEngine._realize_clarification` x4; `CALL IntentEngine._generate_clarification_for_target` x3; `CALL LexicalKnowledgeStore.get_canonical_action` x3; `CALL SemanticInterpreter.parse_speech_act` x2; `CALL ReferenceResolver.resolve_reference` x2; `CALL IntentEngine._generate_hypotheses` x2; `CALL SemanticInterpreter._cat_set` x2; `CALL LexicalKnowledgeStore.has_lemma` x2; `CALL LexicalKnowledgeStore.lookup_surface_form` x2; `CALL DeterministicLanguageRealizer.__init__` x1.

Evidence lines: `systems/language/pipeline/intent_engine.py:61 -> systems/language/foundation/language_realizer.py:DeterministicLanguageRealizer.__init__`, `systems/language/pipeline/intent_engine.py:61 -> systems/language/foundation/language_realizer.py:DeterministicLanguageRealizer`, `systems/language/pipeline/intent_engine.py:72 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/pipeline/intent_engine.py:72 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/pipeline/intent_engine.py:74 -> systems/language/pipeline/semantic_interpreter.py:SemanticInterpreter.__init__`, `systems/language/pipeline/intent_engine.py:74 -> systems/language/pipeline/semantic_interpreter.py:SemanticInterpreter`, `systems/language/pipeline/intent_engine.py:75 -> systems/language/pipeline/reference_resolver.py:ReferenceResolver.__init__`, `systems/language/pipeline/intent_engine.py:75 -> systems/language/pipeline/reference_resolver.py:ReferenceResolver`.

```mermaid
flowchart LR
  nIntentEngine["IntentEngine (L40-703)"]
  n_tokenize(["_tokenize() L16"])
  nIntentEngine___init__ -.->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nIntentEngine___init__ -.->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nIntentEngine___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nIntentEngine___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nIntentEngine___init__ -->|"__init__"| t_nSemanticInterpreterSemanticInterpreter___init__["SemanticInterpreter.__init__ @systems/language/pipeline/semantic_interpreter.py"]
  nIntentEngine___init__ -->|"SemanticInterpreter"| t_nSemanticInterpreterSemanticInterpreter["SemanticInterpreter @systems/language/pipeline/semantic_interpreter.py"]
  nIntentEngine___init__ -->|"__init__"| t_nReferenceResolverReferenceResolver___init__["ReferenceResolver.__init__ @systems/language/pipeline/reference_resolver.py"]
  nIntentEngine___init__ -->|"ReferenceResolver"| t_nReferenceResolverReferenceResolver["ReferenceResolver @systems/language/pipeline/reference_resolver.py"]
  nIntentEngine___init__ -->|"__init__"| t_nFastSemanticModelFastSemanticModel___init__["FastSemanticModel.__init__ @systems/language/pipeline/fast_semantic_model.py"]
  nIntentEngine___init__ -->|"FastSemanticModel"| t_nFastSemanticModelFastSemanticModel["FastSemanticModel @systems/language/pipeline/fast_semantic_model.py"]
  nIntentEngine___init__ -->|"_sync_from_lexical_store"| t_nIntentEngineIntentEngine__sync_from_lexical_store["IntentEngine._sync_from_lexical_store @systems/language/pipeline/intent_engine.py"]
  nIntentEngine__sync_from_lexical_store -->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nIntentEngine_category_anchors -.->|"get_intent_anchors"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_intent_anchor["LexicalKnowledgeStore.get_intent_anchors @systems/language/foundation/lexical_store.py"]
  nIntentEngine_known_domain_nouns -.->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nIntentEngine_known_domain_nouns -.->|"get_lemmas_by_category"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_lemmas_by_cat["LexicalKnowledgeStore.get_lemmas_by_category @systems/language/foundation/lexical_store.py"]
  nIntentEngine_parse_structured_intent -->|"parse_speech_act"| t_nSemanticInterpreterSemanticInterpreter_parse_speech_act["SemanticInterpreter.parse_speech_act @systems/language/pipeline/semantic_interpreter.py"]
  nIntentEngine_parse_structured_intent -->|"extract_negations_and_exceptions"| t_nSemanticInterpreterSemanticInterpreter_extract_negations_and["SemanticInterpreter.extract_negations_and_exceptions @systems/language/pipeline/semantic_interpreter.py"]
  nIntentEngine_parse_structured_intent -->|"split_multi_intents"| t_nSemanticInterpreterSemanticInterpreter_split_multi_intents["SemanticInterpreter.split_multi_intents @systems/language/pipeline/semantic_interpreter.py"]
  nIntentEngine_parse_structured_intent -->|"resolve_reference"| t_nReferenceResolverReferenceResolver_resolve_reference["ReferenceResolver.resolve_reference @systems/language/pipeline/reference_resolver.py"]
  nIntentEngine_parse_structured_intent -->|"_generate_hypotheses"| t_nIntentEngineIntentEngine__generate_hypotheses["IntentEngine._generate_hypotheses @systems/language/pipeline/intent_engine.py"]
  nIntentEngine_parse_structured_intent -->|"_calculate_risk_adjustment"| t_nIntentEngineIntentEngine__calculate_risk_adjustment["IntentEngine._calculate_risk_adjustment @systems/language/pipeline/intent_engine.py"]
  nIntentEngine_parse_structured_intent -->|"_realize_clarification"| t_nIntentEngineIntentEngine__realize_clarification["IntentEngine._realize_clarification @systems/language/pipeline/intent_engine.py"]
  nIntentEngine_parse_structured_intent -->|"_generate_clarification_for_target"| t_nIntentEngineIntentEngine__generate_clarification_for_target["IntentEngine._generate_clarification_for_target @systems/language/pipeline/intent_engine.py"]
  nIntentEngine_parse_structured_intent -->|"_generate_clarification_question"| t_nIntentEngineIntentEngine__generate_clarification_question["IntentEngine._generate_clarification_question @systems/language/pipeline/intent_engine.py"]
  nIntentEngine_parse_structured_intent -->|"LanguageEntity"| t_nLanguageEntityLanguageEntity["LanguageEntity @systems/language/models.py"]
  nIntentEngine_parse_structured_intent -->|"StructuredIntent"| t_nStructuredIntentStructuredIntent["StructuredIntent @systems/language/models.py"]
  nIntentEngine__is_known_word -->|"_cat_set"| t_nSemanticInterpreterSemanticInterpreter__cat_set["SemanticInterpreter._cat_set @systems/language/pipeline/semantic_interpreter.py"]
  nIntentEngine__is_known_word -.->|"has_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_has_lemma["LexicalKnowledgeStore.has_lemma @systems/language/foundation/lexical_store.py"]
  nIntentEngine__is_known_word -.->|"lookup_surface_form"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_lookup_surface_fo["LexicalKnowledgeStore.lookup_surface_form @systems/language/foundation/lexical_store.py"]
  nIntentEngine__generate_hypotheses -->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nIntentEngine__generate_hypotheses -->|"get_canonical_action"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_canonical_act["LexicalKnowledgeStore.get_canonical_action @systems/language/foundation/lexical_store.py"]
  nIntentEngine__generate_hypotheses -->|"IntentHypothesis"| t_nIntentHypothesisIntentHypothesis["IntentHypothesis @systems/language/models.py"]
  nIntentEngine__generate_hypotheses -->|"get_risk_level"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_risk_level["LexicalKnowledgeStore.get_risk_level @systems/language/foundation/lexical_store.py"]
  nIntentEngine__generate_hypotheses -->|"_is_known_word"| t_nIntentEngineIntentEngine__is_known_word["IntentEngine._is_known_word @systems/language/pipeline/intent_engine.py"]
  nIntentEngine__realize_clarification -.->|"MeaningRepresentation"| t_nMeaningRepresentationMeaningRepresentation["MeaningRepresentation @systems/language/foundation/meaning_models.py"]
  nIntentEngine__realize_clarification -.->|"SentencePlan"| t_nSentencePlanSentencePlan["SentencePlan @systems/language/foundation/meaning_models.py"]
  nIntentEngine__realize_clarification -.->|"realize"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer_r["DeterministicLanguageRealizer.realize @systems/language/foundation/language_realizer.py"]
  nIntentEngine__generate_clarification_for_target -->|"_realize_clarification"| t_nIntentEngineIntentEngine__realize_clarification["IntentEngine._realize_clarification @systems/language/pipeline/intent_engine.py"]
  nIntentEngine__generate_clarification_question -->|"_realize_clarification"| t_nIntentEngineIntentEngine__realize_clarification["IntentEngine._realize_clarification @systems/language/pipeline/intent_engine.py"]
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_pipeline_intent_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ro["LanguageSystem.__init__"] --> nsystems_language_pipeline_intent_engine_py
  i_nLanguageSystem_parse_structured_intentsystems_language_backu["LanguageSystem.parse_structured_intent"] --> nsystems_language_pipeline_intent_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_pipeline_intent_engine_py
  i_nLanguageSystem___init__systems_language_backup_system_pre_ta["LanguageSystem.__init__"] --> nsystems_language_pipeline_intent_engine_py
  i_nLanguageSystem_parse_structured_intentsystems_language_backu["LanguageSystem.parse_structured_intent"] --> nsystems_language_pipeline_intent_engine_py
  i_nIntentEngine___init__systems_language_pipeline_intent_engine["IntentEngine.__init__"] --> nsystems_language_pipeline_intent_engine_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_intent_engine_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_intent_engine_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_intent_engine_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_intent_engine_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_intent_engine_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IntentEngine.__init__` L61 -> `DeterministicLanguageRealizer.__init__` [CALL/CONDITIONAL]
1. `IntentEngine.__init__` L61 -> `DeterministicLanguageRealizer` [CALL/CONDITIONAL]
1. `IntentEngine.__init__` L72 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `IntentEngine.__init__` L72 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `IntentEngine.__init__` L74 -> `SemanticInterpreter.__init__` [CALL/LIVE_WIRED]
1. `IntentEngine.__init__` L74 -> `SemanticInterpreter` [CALL/LIVE_WIRED]
1. `IntentEngine.__init__` L75 -> `ReferenceResolver.__init__` [CALL/LIVE_WIRED]
1. `IntentEngine.__init__` L75 -> `ReferenceResolver` [CALL/LIVE_WIRED]
1. `IntentEngine.__init__` L76 -> `FastSemanticModel.__init__` [CALL/LIVE_WIRED]
1. `IntentEngine.__init__` L76 -> `FastSemanticModel` [CALL/LIVE_WIRED]
1. `IntentEngine.__init__` L81 -> `IntentEngine._sync_from_lexical_store` [CALL/LIVE_WIRED]
1. `IntentEngine._sync_from_lexical_store` L87 -> `LexicalKnowledgeStore.get_category_items` [CALL/LIVE_WIRED]
1. `IntentEngine._sync_from_lexical_store` L88 -> `LexicalKnowledgeStore.get_category_items` [CALL/LIVE_WIRED]
1. `IntentEngine._sync_from_lexical_store` L91 -> `LexicalKnowledgeStore.get_category_items` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 62, 100, 658)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *intent_engine.py — Structured Intent Engine & Ambiguity Manager for Ultron  Responsibilities:   1*.
- [INFERRED] Class-level contract: *Structured Intent Engine & Ambiguity Manager with Fast Multilingual Semantic Model. Maps user utterances to structured hypotheses, checks vector similarity evidence, and enforces risk-aware commitment*.
- [INFERRED] The file is a systems module wired through 15 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 73 verified out-edge(s) and 26 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/language/pipeline/intent_engine.py:62, 658 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at systems/language/pipeline/intent_engine.py:100, 658 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 62,658); SILENT_EXCEPT_PASS(x2 @ 100,658).
- Dead callables in this file: `IntentEngine.category_anchors` L104, `IntentEngine.known_domain_nouns` L110, `IntentEngine.register_risk_weight` L115, `IntentEngine.register_stopword` L119, `IntentEngine.register_intent_keyword` L123, `IntentEngine.tune_commit_threshold` L130, `_tokenize` L16.
- 12 conditional wire(s) fire only under feature/config guards: DeterministicLanguageRealizer.__init__, DeterministicLanguageRealizer, LexicalKnowledgeStore.get_intent_anchors, LexicalKnowledgeStore.get_category_items, LexicalKnowledgeStore.get_lemmas_by_category.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/parser.py`

### Q1. WHAT IS IT?

- Path: `systems/language/pipeline/parser.py:1-155` (verified length 155 lines, 6911 bytes).
- Classes: `IntentParser` L13-96 (bases: IIntentParser, 3 methods); `MessageInterpreter` L99-154 (bases: IMessageInterpreter, 2 methods).
- Owned state: instance attributes `IntentParser.lexical_store` L19, `IntentParser.engine` L20, `MessageInterpreter.parser` L105, `MessageInterpreter.lexical_store` L106, `MessageInterpreter.interpreter` L107, `MessageInterpreter.resolver` L108
- Concurrency evidence: none detected
- In-edges: 8, out-edges: 24.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x4 (e.g. `IntentParser.__init__`); `systems/language/factory.py` x4 (e.g. `IntentParser.__init__`).

Outgoing callees/channels: `CALL LanguageSlot` x5; `CALL LanguageEntity` x3; `CALL ReferenceResolver.__init__` x2; `CALL ReferenceResolver` x2; `CALL ReferenceResolver.resolve_reference` x2; `CALL IntentEngine.__init__` x1; `CALL IntentEngine` x1; `CALL IntentEngine.parse_structured_intent` x1; `CALL LanguageIntent` x1; `CALL SemanticInterpreter.__init__` x1; `CALL SemanticInterpreter` x1; `CALL SemanticInterpreter.parse_speech_act` x1.

Evidence lines: `systems/language/pipeline/parser.py:20 -> systems/language/pipeline/intent_engine.py:IntentEngine.__init__`, `systems/language/pipeline/parser.py:20 -> systems/language/pipeline/intent_engine.py:IntentEngine`, `systems/language/pipeline/parser.py:28 -> systems/language/pipeline/intent_engine.py:IntentEngine.parse_structured_intent`, `systems/language/pipeline/parser.py:38 -> systems/language/models.py:LanguageSlot`, `systems/language/pipeline/parser.py:39 -> systems/language/models.py:LanguageSlot`, `systems/language/pipeline/parser.py:40 -> systems/language/models.py:LanguageSlot`, `systems/language/pipeline/parser.py:43 -> systems/language/models.py:LanguageSlot`, `systems/language/pipeline/parser.py:46 -> systems/language/models.py:LanguageSlot`.

```mermaid
flowchart LR
  nIntentParser["IntentParser (L13-96)"]
  nMessageInterpreter["MessageInterpreter (L99-154)"]
  nIntentParser___init__ -->|"__init__"| t_nIntentEngineIntentEngine___init__["IntentEngine.__init__ @systems/language/pipeline/intent_engine.py"]
  nIntentParser___init__ -->|"IntentEngine"| t_nIntentEngineIntentEngine["IntentEngine @systems/language/pipeline/intent_engine.py"]
  nIntentParser_parse_intent -->|"parse_structured_intent"| t_nIntentEngineIntentEngine_parse_structured_intent["IntentEngine.parse_structured_intent @systems/language/pipeline/intent_engine.py"]
  nIntentParser_parse_intent -->|"LanguageSlot"| t_nLanguageSlotLanguageSlot["LanguageSlot @systems/language/models.py"]
  nIntentParser_parse_intent -->|"LanguageIntent"| t_nLanguageIntentLanguageIntent["LanguageIntent @systems/language/models.py"]
  nIntentParser_extract_entities -->|"__init__"| t_nReferenceResolverReferenceResolver___init__["ReferenceResolver.__init__ @systems/language/pipeline/reference_resolver.py"]
  nIntentParser_extract_entities -->|"ReferenceResolver"| t_nReferenceResolverReferenceResolver["ReferenceResolver @systems/language/pipeline/reference_resolver.py"]
  nIntentParser_extract_entities -->|"resolve_reference"| t_nReferenceResolverReferenceResolver_resolve_reference["ReferenceResolver.resolve_reference @systems/language/pipeline/reference_resolver.py"]
  nIntentParser_extract_entities -->|"LanguageEntity"| t_nLanguageEntityLanguageEntity["LanguageEntity @systems/language/models.py"]
  nMessageInterpreter___init__ -->|"__init__"| t_nSemanticInterpreterSemanticInterpreter___init__["SemanticInterpreter.__init__ @systems/language/pipeline/semantic_interpreter.py"]
  nMessageInterpreter___init__ -->|"SemanticInterpreter"| t_nSemanticInterpreterSemanticInterpreter["SemanticInterpreter @systems/language/pipeline/semantic_interpreter.py"]
  nMessageInterpreter___init__ -->|"__init__"| t_nReferenceResolverReferenceResolver___init__["ReferenceResolver.__init__ @systems/language/pipeline/reference_resolver.py"]
  nMessageInterpreter___init__ -->|"ReferenceResolver"| t_nReferenceResolverReferenceResolver["ReferenceResolver @systems/language/pipeline/reference_resolver.py"]
  nMessageInterpreter_interpret_message -->|"parse_speech_act"| t_nSemanticInterpreterSemanticInterpreter_parse_speech_act["SemanticInterpreter.parse_speech_act @systems/language/pipeline/semantic_interpreter.py"]
  nMessageInterpreter_interpret_message -->|"resolve_reference"| t_nReferenceResolverReferenceResolver_resolve_reference["ReferenceResolver.resolve_reference @systems/language/pipeline/reference_resolver.py"]
  nMessageInterpreter_interpret_message -->|"_cat_list"| t_nSemanticInterpreterSemanticInterpreter__cat_list["SemanticInterpreter._cat_list @systems/language/pipeline/semantic_interpreter.py"]
  nMessageInterpreter_interpret_message -->|"contains_pronoun_reference"| t_nReferenceResolverReferenceResolver_contains_pronoun_referenc["ReferenceResolver.contains_pronoun_reference @systems/language/pipeline/reference_resolver.py"]
  nMessageInterpreter_interpret_message -->|"LanguageMeaning"| t_nLanguageMeaningLanguageMeaning["LanguageMeaning @systems/language/models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_parser_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_parser_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_parser_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_parser_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_parser_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_parser_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_parser_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_parser_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `IntentParser.__init__` L20 -> `IntentEngine.__init__` [CALL/LIVE_WIRED]
1. `IntentParser.__init__` L20 -> `IntentEngine` [CALL/LIVE_WIRED]
1. `IntentParser.parse_intent` L28 -> `IntentEngine.parse_structured_intent` [CALL/LIVE_WIRED]
1. `IntentParser.parse_intent` L38 -> `LanguageSlot` [CALL/LIVE_WIRED]
1. `IntentParser.parse_intent` L39 -> `LanguageSlot` [CALL/LIVE_WIRED]
1. `IntentParser.parse_intent` L40 -> `LanguageSlot` [CALL/LIVE_WIRED]
1. `IntentParser.parse_intent` L43 -> `LanguageSlot` [CALL/LIVE_WIRED]
1. `IntentParser.parse_intent` L46 -> `LanguageSlot` [CALL/LIVE_WIRED]
1. `IntentParser.parse_intent` L48 -> `LanguageIntent` [CALL/LIVE_WIRED]
1. `IntentParser.extract_entities` L55 -> `ReferenceResolver.__init__` [CALL/LIVE_WIRED]
1. `IntentParser.extract_entities` L55 -> `ReferenceResolver` [CALL/LIVE_WIRED]
1. `IntentParser.extract_entities` L61 -> `ReferenceResolver.resolve_reference` [CALL/LIVE_WIRED]
1. `IntentParser.extract_entities` L71 -> `LanguageEntity` [CALL/LIVE_WIRED]
1. `IntentParser.extract_entities` L81 -> `LanguageEntity` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Production Intent Parser. Delegates to IntentEngine for multi-hypothesis evidence scoring, pronoun resolution, and constraint parsing.*.
- [INFERRED] The file is a systems module wired through 12 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 24 verified out-edge(s) and 8 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `IntentParser.parse_intent` L22, `IntentParser.extract_entities` L54, `MessageInterpreter.interpret_message` L110.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/planner.py`

### Q1. WHAT IS IT?

- Path: `systems/language/pipeline/planner.py:1-53` (verified length 53 lines, 2686 bytes).
- Classes: `StrategyPlanner` L5-53 (bases: IStrategyPlanner, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `StrategyPlanner`); `systems/language/factory.py` x1 (e.g. `StrategyPlanner`).

Outgoing callees/channels: `CALL DialoguePlan` x1.

Evidence lines: `systems/language/pipeline/planner.py:47 -> systems/language/models.py:DialoguePlan`.

```mermaid
flowchart LR
  nStrategyPlanner["StrategyPlanner (L5-53)"]
  nStrategyPlanner_plan_strategy -->|"DialoguePlan"| t_nDialoguePlanDialoguePlan["DialoguePlan @systems/language/models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_planner_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_planner_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `StrategyPlanner.plan_strategy` L47 -> `DialoguePlan` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Selects the Communication Goal and plans the Conversation Strategy dynamically based on context and decisions.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `StrategyPlanner.plan_strategy` L7.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/reference_resolver.py`

### Q1. WHAT IS IT?

Module docstring: *reference_resolver.py — Multi-Signal Reference & Entity Resolver for Ultron  Resolves ambiguous pronouns and relative phrases using:   1. Intra-sentence prior-clause antecedent (only across clause bou*

- Path: `systems/language/pipeline/reference_resolver.py:1-330` (verified length 330 lines, 14449 bytes).
- Classes: `ReferenceResolver` L20-330 (bases: object, 11 methods).
- Owned state: instance attributes `ReferenceResolver.lexical_store` L27
- Concurrency evidence: WHILE_TRUE, WHILE_TRUE_LOOP
- In-edges: 26, out-edges: 22.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/pipeline/reference_resolver.py` x15 (e.g. `ReferenceResolver._tokenize`); `systems/language/pipeline/parser.py` x7 (e.g. `ReferenceResolver.__init__`); `systems/language/pipeline/intent_engine.py` x4 (e.g. `ReferenceResolver.__init__`).

Outgoing callees/channels: `CALL ReferenceResolver.extract_salient_target` x7; `CALL LexicalKnowledgeStore.get_category_items` x3; `CALL ReferenceResolver._tokenize` x3; `CALL ReferenceResolver.extract_multiple_targets` x3; `CALL LexicalKnowledgeStore.get_category_list` x2; `CALL ReferenceResolver._find_first_pronoun` x2; `CALL LexicalKnowledgeStore.__init__` x1; `CALL LexicalKnowledgeStore` x1.

Evidence lines: `systems/language/pipeline/reference_resolver.py:30 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/pipeline/reference_resolver.py:30 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/pipeline/reference_resolver.py:35 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.get_category_list`, `systems/language/pipeline/reference_resolver.py:42 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.get_category_items`, `systems/language/pipeline/reference_resolver.py:48 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.get_category_items`, `systems/language/pipeline/reference_resolver.py:54 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.get_category_list`, `systems/language/pipeline/reference_resolver.py:76 -> systems/language/pipeline/reference_resolver.py:ReferenceResolver._tokenize`, `systems/language/pipeline/reference_resolver.py:85 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.get_category_items`.

```mermaid
flowchart LR
  nReferenceResolver["ReferenceResolver (L20-330)"]
  nReferenceResolver___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nReferenceResolver___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nReferenceResolver_pronouns -.->|"get_category_list"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_list["LexicalKnowledgeStore.get_category_list @systems/language/foundation/lexical_store.py"]
  nReferenceResolver_complementizer_heads -.->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nReferenceResolver_action_and_function_words -.->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nReferenceResolver_clause_boundaries -.->|"get_category_list"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_list["LexicalKnowledgeStore.get_category_list @systems/language/foundation/lexical_store.py"]
  nReferenceResolver_extract_salient_target -->|"_tokenize"| t_nReferenceResolverReferenceResolver__tokenize["ReferenceResolver._tokenize @systems/language/pipeline/reference_resolver.py"]
  nReferenceResolver_extract_salient_target -->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nReferenceResolver_extract_multiple_targets -->|"extract_salient_target"| t_nReferenceResolverReferenceResolver_extract_salient_target["ReferenceResolver.extract_salient_target @systems/language/pipeline/reference_resolver.py"]
  nReferenceResolver__find_first_pronoun -->|"_tokenize"| t_nReferenceResolverReferenceResolver__tokenize["ReferenceResolver._tokenize @systems/language/pipeline/reference_resolver.py"]
  nReferenceResolver_contains_pronoun_reference -->|"_find_first_pronoun"| t_nReferenceResolverReferenceResolver__find_first_pronoun["ReferenceResolver._find_first_pronoun @systems/language/pipeline/reference_resolver.py"]
  nReferenceResolver_resolve_reference -->|"_find_first_pronoun"| t_nReferenceResolverReferenceResolver__find_first_pronoun["ReferenceResolver._find_first_pronoun @systems/language/pipeline/reference_resolver.py"]
  nReferenceResolver_resolve_reference -->|"extract_multiple_targets"| t_nReferenceResolverReferenceResolver_extract_multiple_targets["ReferenceResolver.extract_multiple_targets @systems/language/pipeline/reference_resolver.py"]
  nReferenceResolver_resolve_reference -->|"extract_salient_target"| t_nReferenceResolverReferenceResolver_extract_salient_target["ReferenceResolver.extract_salient_target @systems/language/pipeline/reference_resolver.py"]
  i_nIntentEngine___init__systems_language_pipeline_intent_engine["IntentEngine.__init__"] --> nsystems_language_pipeline_reference_resolver_py
  i_nIntentEngine___init__systems_language_pipeline_intent_engine["IntentEngine.__init__"] --> nsystems_language_pipeline_reference_resolver_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_reference_resolver_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_reference_resolver_py
  i_nIntentParser_extract_entitiessystems_language_pipeline_parse["IntentParser.extract_entities"] --> nsystems_language_pipeline_reference_resolver_py
  i_nIntentParser_extract_entitiessystems_language_pipeline_parse["IntentParser.extract_entities"] --> nsystems_language_pipeline_reference_resolver_py
  i_nIntentParser_extract_entitiessystems_language_pipeline_parse["IntentParser.extract_entities"] --> nsystems_language_pipeline_reference_resolver_py
  i_nMessageInterpreter___init__systems_language_pipeline_parser_["MessageInterpreter.__init__"] --> nsystems_language_pipeline_reference_resolver_py
  i_nMessageInterpreter___init__systems_language_pipeline_parser_["MessageInterpreter.__init__"] --> nsystems_language_pipeline_reference_resolver_py
  i_nMessageInterpreter_interpret_messagesystems_language_pipelin["MessageInterpreter.interpret_message"] --> nsystems_language_pipeline_reference_resolver_py
  i_nMessageInterpreter_interpret_messagesystems_language_pipelin["MessageInterpreter.interpret_message"] --> nsystems_language_pipeline_reference_resolver_py
  i_nReferenceResolver_extract_salient_targetsystems_language_pip["ReferenceResolver.extract_salient_target"] --> nsystems_language_pipeline_reference_resolver_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ReferenceResolver.__init__` L30 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `ReferenceResolver.__init__` L30 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `ReferenceResolver.pronouns` L35 -> `LexicalKnowledgeStore.get_category_list` [CALL/CONDITIONAL]
1. `ReferenceResolver.complementizer_heads` L42 -> `LexicalKnowledgeStore.get_category_items` [CALL/CONDITIONAL]
1. `ReferenceResolver.action_and_function_words` L48 -> `LexicalKnowledgeStore.get_category_items` [CALL/CONDITIONAL]
1. `ReferenceResolver.clause_boundaries` L54 -> `LexicalKnowledgeStore.get_category_list` [CALL/CONDITIONAL]
1. `ReferenceResolver.extract_salient_target` L76 -> `ReferenceResolver._tokenize` [CALL/LIVE_WIRED]
1. `ReferenceResolver.extract_salient_target` L85 -> `LexicalKnowledgeStore.get_category_items` [CALL/LIVE_WIRED]
1. `ReferenceResolver.extract_multiple_targets` L102 -> `ReferenceResolver.extract_salient_target` [CALL/LIVE_WIRED]
1. `ReferenceResolver.extract_multiple_targets` L119 -> `ReferenceResolver.extract_salient_target` [CALL/LIVE_WIRED]
1. `ReferenceResolver._find_first_pronoun` L142 -> `ReferenceResolver._tokenize` [CALL/LIVE_WIRED]
1. `ReferenceResolver._find_first_pronoun` L143 -> `ReferenceResolver._tokenize` [CALL/LIVE_WIRED]
1. `ReferenceResolver.contains_pronoun_reference` L162 -> `ReferenceResolver._find_first_pronoun` [CALL/LIVE_WIRED]
1. `ReferenceResolver.resolve_reference` L176 -> `ReferenceResolver._find_first_pronoun` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *reference_resolver.py — Multi-Signal Reference & Entity Resolver for Ultron  Resolves ambiguous pronouns and relative phrases using:   1*.
- [INFERRED] Class-level contract: *Multi-Signal Reference Resolver. Fuses Working Memory, World Model, and Dialogue History to ground ambiguous pronouns.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 22 verified out-edge(s) and 26 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **WHILE_TRUE x1** at systems/language/pipeline/reference_resolver.py:133 — unbounded loop (Law 4 / 05 §3.4)
- **WHILE_TRUE_LOOP x1** at systems/language/pipeline/reference_resolver.py:133 — unbounded loop inside a function (canon)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: WHILE_TRUE(x1 @ 133); WHILE_TRUE_LOOP(x1 @ 133).
- Dead callables in this file: `ReferenceResolver.pronouns` L33, `ReferenceResolver.complementizer_heads` L40, `ReferenceResolver.action_and_function_words` L46, `ReferenceResolver.clause_boundaries` L52.
- 4 conditional wire(s) fire only under feature/config guards: LexicalKnowledgeStore.get_category_list, LexicalKnowledgeStore.get_category_items, LexicalKnowledgeStore.get_category_items, LexicalKnowledgeStore.get_category_list.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/response_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/language/pipeline/response_validator.py:1-36` (verified length 36 lines, 1673 bytes).
- Classes: `ResponseValidator` L5-36 (bases: IResponseValidator, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `ResponseValidator`); `systems/language/factory.py` x1 (e.g. `ResponseValidator`).

```mermaid
flowchart LR
  nResponseValidator["ResponseValidator (L5-36)"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_response_validator_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_response_validator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (line 20)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Audits generated responses using exactly 4 exit validation questions: Logical?, Natural?, Complete?, Safe?.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/language/pipeline/response_validator.py:20 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/language/pipeline/response_validator.py:20 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 20); BROAD_EXCEPT(x1 @ 20).
- Dead callables in this file: `ResponseValidator.validate_response` L7.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/safety.py`

### Q1. WHAT IS IT?

- Path: `systems/language/pipeline/safety.py:1-11` (verified length 11 lines, 475 bytes).
- Classes: `SafetyFilter` L3-11 (bases: ISafetyFilter, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `SafetyFilter`); `systems/language/factory.py` x1 (e.g. `SafetyFilter`).

```mermaid
flowchart LR
  nSafetyFilter["SafetyFilter (L3-11)"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_safety_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_pipeline_safety_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Audits content against malicious prompt injections and toxicity levels.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SafetyFilter.audit_content` L5.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/pipeline/semantic_interpreter.py`

### Q1. WHAT IS IT?

Module docstring: *semantic_interpreter.py — Dynamic Compositional Semantic Interpreter for Ultron Language Subsystem  Responsibilities:   1. Speech Act Classification (REQUEST_ACTION, REQUEST_INFO, COMPLAINT, CORRECTIO*

- Path: `systems/language/pipeline/semantic_interpreter.py:1-316` (verified length 316 lines, 13847 bytes).
- Classes: `SemanticInterpreter` L45-316 (bases: object, 8 methods).
- Module functions: `_tokenize()` L19, `_starts_with_any()` L34, `_contains_word()` L41.
- Owned state: instance attributes `SemanticInterpreter.lexical_store` L53
- Concurrency evidence: none detected
- In-edges: 48, out-edges: 46.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/pipeline/semantic_interpreter.py` x36 (e.g. `SemanticInterpreter._cat_list`); `systems/language/pipeline/intent_engine.py` x8 (e.g. `SemanticInterpreter.__init__`); `systems/language/pipeline/parser.py` x4 (e.g. `SemanticInterpreter.__init__`).

Outgoing callees/channels: `CALL SemanticInterpreter._cat_list` x19; `CALL SemanticInterpreter._cat_set` x8; `CALL _starts_with_any` x5; `CALL ConstraintProvenance` x4; `CALL LexicalKnowledgeStore.has_lemma` x2; `CALL _contains_word` x2; `CALL LexicalKnowledgeStore.__init__` x1; `CALL LexicalKnowledgeStore` x1; `CALL LexicalKnowledgeStore.get_category_list` x1; `CALL LexicalKnowledgeStore.get_category_items` x1; `CALL SemanticInterpreter.parse_conditional` x1; `CALL SemanticInterpreter._clause_has_action_verb` x1.

Evidence lines: `systems/language/pipeline/semantic_interpreter.py:56 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/pipeline/semantic_interpreter.py:56 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`, `systems/language/pipeline/semantic_interpreter.py:60 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.get_category_list`, `systems/language/pipeline/semantic_interpreter.py:65 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.get_category_items`, `systems/language/pipeline/semantic_interpreter.py:74 -> systems/language/pipeline/semantic_interpreter.py:SemanticInterpreter._cat_list`, `systems/language/pipeline/semantic_interpreter.py:75 -> systems/language/pipeline/semantic_interpreter.py:SemanticInterpreter._cat_list`, `systems/language/pipeline/semantic_interpreter.py:76 -> systems/language/pipeline/semantic_interpreter.py:SemanticInterpreter._cat_list`, `systems/language/pipeline/semantic_interpreter.py:77 -> systems/language/pipeline/semantic_interpreter.py:SemanticInterpreter._cat_list`.

```mermaid
flowchart LR
  nSemanticInterpreter["SemanticInterpreter (L45-316)"]
  n_tokenize(["_tokenize() L19"])
  n_starts_with_any(["_starts_with_any() L34"])
  n_contains_word(["_contains_word() L41"])
  nSemanticInterpreter___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nSemanticInterpreter___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nSemanticInterpreter__cat_list -.->|"get_category_list"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_list["LexicalKnowledgeStore.get_category_list @systems/language/foundation/lexical_store.py"]
  nSemanticInterpreter__cat_set -.->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nSemanticInterpreter_parse_speech_act -->|"_cat_list"| t_nSemanticInterpreterSemanticInterpreter__cat_list["SemanticInterpreter._cat_list @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter_parse_speech_act -->|"_cat_set"| t_nSemanticInterpreterSemanticInterpreter__cat_set["SemanticInterpreter._cat_set @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter_parse_speech_act -->|"_starts_with_any"| t_n_starts_with_any_starts_with_any["_starts_with_any @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter_parse_speech_act -->|"parse_conditional"| t_nSemanticInterpreterSemanticInterpreter_parse_conditional["SemanticInterpreter.parse_conditional @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter_parse_speech_act -.->|"has_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_has_lemma["LexicalKnowledgeStore.has_lemma @systems/language/foundation/lexical_store.py"]
  nSemanticInterpreter_parse_speech_act -->|"_contains_word"| t_n_contains_word_contains_word["_contains_word @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter_extract_negations_and_exceptions -->|"_cat_list"| t_nSemanticInterpreterSemanticInterpreter__cat_list["SemanticInterpreter._cat_list @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter_extract_negations_and_exceptions -->|"ConstraintProvenance"| t_nConstraintProvenanceConstraintProvenance["ConstraintProvenance @systems/language/models.py"]
  nSemanticInterpreter_extract_negations_and_exceptions -->|"_cat_set"| t_nSemanticInterpreterSemanticInterpreter__cat_set["SemanticInterpreter._cat_set @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter_parse_conditional -->|"_cat_list"| t_nSemanticInterpreterSemanticInterpreter__cat_list["SemanticInterpreter._cat_list @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter__clause_has_action_verb -->|"_cat_set"| t_nSemanticInterpreterSemanticInterpreter__cat_set["SemanticInterpreter._cat_set @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter__clause_has_action_verb -.->|"has_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_has_lemma["LexicalKnowledgeStore.has_lemma @systems/language/foundation/lexical_store.py"]
  nSemanticInterpreter_split_multi_intents -->|"_cat_list"| t_nSemanticInterpreterSemanticInterpreter__cat_list["SemanticInterpreter._cat_list @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter_split_multi_intents -->|"_cat_set"| t_nSemanticInterpreterSemanticInterpreter__cat_set["SemanticInterpreter._cat_set @systems/language/pipeline/semantic_interpreter.py"]
  nSemanticInterpreter_split_multi_intents -->|"_clause_has_action_verb"| t_nSemanticInterpreterSemanticInterpreter__clause_has_action_ve["SemanticInterpreter._clause_has_action_verb @systems/language/pipeline/semantic_interpreter.py"]
  i_nIntentEngine___init__systems_language_pipeline_intent_engine["IntentEngine.__init__"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nIntentEngine___init__systems_language_pipeline_intent_engine["IntentEngine.__init__"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nIntentEngine_parse_structured_intentsystems_language_pipelin["IntentEngine.parse_structured_intent"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nIntentEngine__is_known_wordsystems_language_pipeline_intent_["IntentEngine._is_known_word"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nIntentEngine__is_known_wordsystems_language_pipeline_intent_["IntentEngine._is_known_word"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nMessageInterpreter___init__systems_language_pipeline_parser_["MessageInterpreter.__init__"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nMessageInterpreter___init__systems_language_pipeline_parser_["MessageInterpreter.__init__"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nMessageInterpreter_interpret_messagesystems_language_pipelin["MessageInterpreter.interpret_message"] --> nsystems_language_pipeline_semantic_interpreter_py
  i_nMessageInterpreter_interpret_messagesystems_language_pipelin["MessageInterpreter.interpret_message"] --> nsystems_language_pipeline_semantic_interpreter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SemanticInterpreter.__init__` L56 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.__init__` L56 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `SemanticInterpreter._cat_list` L60 -> `LexicalKnowledgeStore.get_category_list` [CALL/CONDITIONAL]
1. `SemanticInterpreter._cat_set` L65 -> `LexicalKnowledgeStore.get_category_items` [CALL/CONDITIONAL]
1. `SemanticInterpreter.parse_speech_act` L74 -> `SemanticInterpreter._cat_list` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.parse_speech_act` L75 -> `SemanticInterpreter._cat_list` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.parse_speech_act` L76 -> `SemanticInterpreter._cat_list` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.parse_speech_act` L77 -> `SemanticInterpreter._cat_list` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.parse_speech_act` L78 -> `SemanticInterpreter._cat_list` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.parse_speech_act` L79 -> `SemanticInterpreter._cat_list` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.parse_speech_act` L80 -> `SemanticInterpreter._cat_list` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.parse_speech_act` L81 -> `SemanticInterpreter._cat_list` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.parse_speech_act` L82 -> `SemanticInterpreter._cat_set` [CALL/LIVE_WIRED]
1. `SemanticInterpreter.parse_speech_act` L83 -> `SemanticInterpreter._cat_list` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *semantic_interpreter.py — Dynamic Compositional Semantic Interpreter for Ultron Language Subsystem  Responsibilities:   1*.
- [INFERRED] Class-level contract: *Compositional Semantic Interpreter. Extracts speech acts, multi-intent clauses, negation constraints, and conditional clauses using memory-hydrated lexical knowledge and structural syntax.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 46 verified out-edge(s) and 48 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `_tokenize` L19.
- 4 conditional wire(s) fire only under feature/config guards: LexicalKnowledgeStore.get_category_list, LexicalKnowledgeStore.get_category_items, LexicalKnowledgeStore.has_lemma, LexicalKnowledgeStore.has_lemma.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/prompts/compositor.py`

### Q1. WHAT IS IT?

- Path: `systems/language/prompts/compositor.py:1-72` (verified length 72 lines, 3786 bytes).
- Classes: `PromptCompositor` L7-72 (bases: IPromptBuilder, 2 methods).
- Owned state: instance attributes `PromptCompositor._manager` L10
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `PromptCompositor.__init__`); `systems/language/factory.py` x2 (e.g. `PromptCompositor.__init__`).

Outgoing callees/channels: `CALL PromptCompositionError` x2; `CALL PromptResponse` x1.

Evidence lines: `systems/language/prompts/compositor.py:15 -> systems/language/exceptions.py:PromptCompositionError`, `systems/language/prompts/compositor.py:65 -> systems/language/models.py:PromptResponse`, `systems/language/prompts/compositor.py:72 -> systems/language/exceptions.py:PromptCompositionError`.

```mermaid
flowchart LR
  nPromptCompositor["PromptCompositor (L7-72)"]
  nPromptCompositor_build_prompt -->|"PromptCompositionError"| t_nPromptCompositionErrorPromptCompositionError["PromptCompositionError @systems/language/exceptions.py"]
  nPromptCompositor_build_prompt -.->|"PromptResponse"| t_nPromptResponsePromptResponse["PromptResponse @systems/language/models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_prompts_compositor_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_prompts_compositor_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_prompts_compositor_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_prompts_compositor_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PromptCompositor.build_prompt` L15 -> `PromptCompositionError` [CALL/LIVE_WIRED]
1. `PromptCompositor.build_prompt` L65 -> `PromptResponse` [CALL/CONDITIONAL]
1. `PromptCompositor.build_prompt` L72 -> `PromptCompositionError` [CALL/CONDITIONAL]

Error path: 3 handler(s) degrade silently (lines 43, 71)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Composes dynamic variables into concrete prompt templates.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] Its 3 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 3 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/language/prompts/compositor.py:71, 43 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at systems/language/prompts/compositor.py:43 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 71,43); SILENT_EXCEPT_PASS(x1 @ 43).
- Dead callables in this file: `PromptCompositor.build_prompt` L12.
- 2 conditional wire(s) fire only under feature/config guards: PromptResponse, PromptCompositionError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/prompts/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/language/prompts/manager.py:1-40` (verified length 40 lines, 2225 bytes).
- Classes: `PromptManager` L3-40 (bases: object, 6 methods).
- Owned state: instance attributes `PromptManager._templates` L9, `PromptManager._dynamic_builders` L10
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `PromptManager.__init__`); `systems/language/factory.py` x2 (e.g. `PromptManager.__init__`); `systems/language/prompts/manager.py` x2 (e.g. `PromptManager._initialize_core_schemas`).

Outgoing callees/channels: `CALL PromptManager._initialize_core_schemas` x1; `CALL PromptManager.get_template` x1.

Evidence lines: `systems/language/prompts/manager.py:11 -> systems/language/prompts/manager.py:PromptManager._initialize_core_schemas`, `systems/language/prompts/manager.py:37 -> systems/language/prompts/manager.py:PromptManager.get_template`.

```mermaid
flowchart LR
  nPromptManager["PromptManager (L3-40)"]
  nPromptManager___init__ -->|"_initialize_core_schemas"| t_nPromptManagerPromptManager__initialize_core_schemas["PromptManager._initialize_core_schemas @systems/language/prompts/manager.py"]
  nPromptManager_build_dynamic -->|"get_template"| t_nPromptManagerPromptManager_get_template["PromptManager.get_template @systems/language/prompts/manager.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_prompts_manager_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_prompts_manager_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_prompts_manager_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_prompts_manager_py
  i_nPromptManager___init__systems_language_prompts_manager_py_11["PromptManager.__init__"] --> nsystems_language_prompts_manager_py
  i_nPromptManager_build_dynamicsystems_language_prompts_manager_["PromptManager.build_dynamic"] --> nsystems_language_prompts_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PromptManager.__init__` L11 -> `PromptManager._initialize_core_schemas` [CALL/LIVE_WIRED]
1. `PromptManager.build_dynamic` L37 -> `PromptManager.get_template` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Dynamic Prompt Schema Manager for ULTRON AGI Mind. Replaces static chatbot templates with dynamically registered and synthesized schemas.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PromptManager.register_template` L19, `PromptManager.register_dynamic_builder` L23, `PromptManager.build_dynamic` L34.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/providers/reasoning.py`

### Q1. WHAT IS IT?

- Path: `systems/language/providers/reasoning.py:1-267` (verified length 267 lines, 12888 bytes).
- Classes: `ReasoningProvider` L13-267 (bases: IReasoningProvider, 4 methods).
- Owned state: instance attributes `ReasoningProvider._provider_config` L16, `ReasoningProvider._provider_type` L17
- Concurrency evidence: none detected
- In-edges: 6, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `ReasoningProvider.__init__`); `systems/language/factory.py` x2 (e.g. `ReasoningProvider.__init__`); `systems/language/providers/reasoning.py` x2 (e.g. `ReasoningProvider._load_keys`).

Outgoing callees/channels: `CALL ProviderAdapterError` x6; `CALL ReasoningProvider._load_keys` x1; `CALL ReasoningProvider._encode_image_payload` x1; `CALL ReasoningResponse` x1.

Evidence lines: `systems/language/providers/reasoning.py:33 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/reasoning.py:39 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/reasoning.py:44 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/reasoning.py:73 -> systems/language/providers/reasoning.py:ReasoningProvider._load_keys`, `systems/language/providers/reasoning.py:182 -> systems/language/providers/reasoning.py:ReasoningProvider._encode_image_payload`, `systems/language/providers/reasoning.py:210 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/reasoning.py:234 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/reasoning.py:254 -> systems/language/models.py:ReasoningResponse`.

```mermaid
flowchart LR
  nReasoningProvider["ReasoningProvider (L13-267)"]
  nReasoningProvider__load_keys -->|"ProviderAdapterError"| t_nProviderAdapterErrorProviderAdapterError["ProviderAdapterError @systems/language/exceptions.py"]
  nReasoningProvider_invoke_reasoning -->|"_load_keys"| t_nReasoningProviderReasoningProvider__load_keys["ReasoningProvider._load_keys @systems/language/providers/reasoning.py"]
  nReasoningProvider_invoke_reasoning -->|"_encode_image_payload"| t_nReasoningProviderReasoningProvider__encode_image_payload["ReasoningProvider._encode_image_payload @systems/language/providers/reasoning.py"]
  nReasoningProvider_invoke_reasoning -->|"ProviderAdapterError"| t_nProviderAdapterErrorProviderAdapterError["ProviderAdapterError @systems/language/exceptions.py"]
  nReasoningProvider_invoke_reasoning -.->|"ReasoningResponse"| t_nReasoningResponseReasoningResponse["ReasoningResponse @systems/language/models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_providers_reasoning_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_providers_reasoning_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_providers_reasoning_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_providers_reasoning_py
  i_nReasoningProvider_invoke_reasoningsystems_language_providers["ReasoningProvider.invoke_reasoning"] --> nsystems_language_providers_reasoning_py
  i_nReasoningProvider_invoke_reasoningsystems_language_providers["ReasoningProvider.invoke_reasoning"] --> nsystems_language_providers_reasoning_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ReasoningProvider._load_keys` L33 -> `ProviderAdapterError` [CALL/LIVE_WIRED]
1. `ReasoningProvider._load_keys` L39 -> `ProviderAdapterError` [CALL/CONDITIONAL]
1. `ReasoningProvider._load_keys` L44 -> `ProviderAdapterError` [CALL/CONDITIONAL]
1. `ReasoningProvider.invoke_reasoning` L73 -> `ReasoningProvider._load_keys` [CALL/LIVE_WIRED]
1. `ReasoningProvider.invoke_reasoning` L182 -> `ReasoningProvider._encode_image_payload` [CALL/LIVE_WIRED]
1. `ReasoningProvider.invoke_reasoning` L210 -> `ProviderAdapterError` [CALL/LIVE_WIRED]
1. `ReasoningProvider.invoke_reasoning` L234 -> `ProviderAdapterError` [CALL/CONDITIONAL]
1. `ReasoningProvider.invoke_reasoning` L254 -> `ReasoningResponse` [CALL/CONDITIONAL]
1. `ReasoningProvider.invoke_reasoning` L267 -> `ProviderAdapterError` [CALL/LIVE_WIRED]

Error path: 4 handler(s) degrade silently (lines 41, 65, 264)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Production-grade Reasoning Provider using dynamic keys and endpoints.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] Its 4 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 9 verified out-edge(s) and 6 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x3** at systems/language/providers/reasoning.py:41, 65, 264 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at systems/language/providers/reasoning.py:65 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x3 @ 41,65,264); SILENT_EXCEPT_PASS(x1 @ 65).
- Dead callables in this file: `ReasoningProvider.invoke_reasoning` L69.
- 4 conditional wire(s) fire only under feature/config guards: ProviderAdapterError, ProviderAdapterError, ProviderAdapterError, ReasoningResponse.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/providers/translation.py`

### Q1. WHAT IS IT?

- Path: `systems/language/providers/translation.py:1-100` (verified length 100 lines, 4587 bytes).
- Classes: `TranslationProvider` L10-100 (bases: ITranslationProvider, 3 methods).
- Owned state: instance attributes `TranslationProvider._provider_config` L13
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 8.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `TranslationProvider.__init__`); `systems/language/factory.py` x2 (e.g. `TranslationProvider.__init__`); `systems/language/providers/translation.py` x1 (e.g. `TranslationProvider._load_keys`).

Outgoing callees/channels: `CALL ProviderAdapterError` x7; `CALL TranslationProvider._load_keys` x1.

Evidence lines: `systems/language/providers/translation.py:29 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/translation.py:35 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/translation.py:40 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/translation.py:47 -> systems/language/providers/translation.py:TranslationProvider._load_keys`, `systems/language/providers/translation.py:57 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/translation.py:91 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/translation.py:96 -> systems/language/exceptions.py:ProviderAdapterError`, `systems/language/providers/translation.py:100 -> systems/language/exceptions.py:ProviderAdapterError`.

```mermaid
flowchart LR
  nTranslationProvider["TranslationProvider (L10-100)"]
  nTranslationProvider__load_keys -->|"ProviderAdapterError"| t_nProviderAdapterErrorProviderAdapterError["ProviderAdapterError @systems/language/exceptions.py"]
  nTranslationProvider_translate -->|"_load_keys"| t_nTranslationProviderTranslationProvider__load_keys["TranslationProvider._load_keys @systems/language/providers/translation.py"]
  nTranslationProvider_translate -->|"ProviderAdapterError"| t_nProviderAdapterErrorProviderAdapterError["ProviderAdapterError @systems/language/exceptions.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_providers_translation_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_providers_translation_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_providers_translation_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_providers_translation_py
  i_nTranslationProvider_translatesystems_language_providers_tran["TranslationProvider.translate"] --> nsystems_language_providers_translation_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `TranslationProvider._load_keys` L29 -> `ProviderAdapterError` [CALL/LIVE_WIRED]
1. `TranslationProvider._load_keys` L35 -> `ProviderAdapterError` [CALL/CONDITIONAL]
1. `TranslationProvider._load_keys` L40 -> `ProviderAdapterError` [CALL/CONDITIONAL]
1. `TranslationProvider.translate` L47 -> `TranslationProvider._load_keys` [CALL/LIVE_WIRED]
1. `TranslationProvider.translate` L57 -> `ProviderAdapterError` [CALL/LIVE_WIRED]
1. `TranslationProvider.translate` L91 -> `ProviderAdapterError` [CALL/CONDITIONAL]
1. `TranslationProvider.translate` L96 -> `ProviderAdapterError` [CALL/CONDITIONAL]
1. `TranslationProvider.translate` L100 -> `ProviderAdapterError` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (lines 37, 97)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Production-grade Translation Provider executing queries against dynamic endpoints.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 8 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/language/providers/translation.py:37, 97 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x2 @ 37,97).
- Dead callables in this file: `TranslationProvider.translate` L42.
- 5 conditional wire(s) fire only under feature/config guards: ProviderAdapterError, ProviderAdapterError, ProviderAdapterError, ProviderAdapterError, ProviderAdapterError.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/language/registry.py:1-212` (verified length 212 lines, 9205 bytes).
- Classes: `StandaloneExecutiveProvider` L8-104 (bases: object, 8 methods); `LanguageRegistry` L107-212 (bases: object, 13 methods).
- Owned state: instance attributes `StandaloneExecutiveProvider._explicit_last_perceived` L15, `StandaloneExecutiveProvider._perception_ref` L16, `StandaloneExecutiveProvider._registry_ref` L17, `StandaloneExecutiveProvider._self_ref` L18, `StandaloneExecutiveProvider.language` L19, `StandaloneExecutiveProvider.long_term_memory` L20, `LanguageRegistry._lock` L110, `LanguageRegistry._capabilities` L111, `LanguageRegistry._providers` L112, `LanguageRegistry._formatters` L113, `LanguageRegistry._parsers` L114, `LanguageRegistry._prompt_builders` L115 (+1 more)
- Concurrency evidence: none detected
- In-edges: 81, out-edges: 13.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x37 (e.g. `LanguageRegistry.__init__`); `systems/language/factory.py` x37 (e.g. `LanguageRegistry.__init__`); `systems/language/backup/system_pre_root_cause_fix.py` x2 (e.g. `LanguageRegistry.__init__`); `systems/language/backup/system_pre_task001_1792522000.py` x2 (e.g. `LanguageRegistry.__init__`); `systems/language/system.py` x2 (e.g. `LanguageRegistry.__init__`); `systems/language/registry.py` x1 (e.g. `StandaloneExecutiveProvider.__init__`).

Outgoing callees/channels: `CALL Self.__init__` x2; `CALL Self` x2; `CALL Executive._hydrate_language_from_ltm` x1; `CALL Executive._retrieve_memories_for_language_query` x1; `CALL Executive.formulate_thought_for_language` x1; `CALL WorldModelSystem.__init__` x1; `CALL WorldModelSystem` x1; `CALL WorldModelSystem.initialize` x1; `CALL SubsystemResolver.get_perception_system` x1; `CALL SubsystemResolver.get_long_term_memory_system` x1; `CALL StandaloneExecutiveProvider.__init__` x1.

Evidence lines: `systems/language/registry.py:30 -> self.py:Self.__init__`, `systems/language/registry.py:30 -> self.py:Self`, `systems/language/registry.py:53 -> systems/executive/executive.py:Executive._hydrate_language_from_ltm`, `systems/language/registry.py:77 -> systems/executive/executive.py:Executive._retrieve_memories_for_language_query`, `systems/language/registry.py:80 -> systems/executive/executive.py:Executive.formulate_thought_for_language`, `systems/language/registry.py:142 -> systems/world_model/system.py:WorldModelSystem.__init__`, `systems/language/registry.py:142 -> systems/world_model/system.py:WorldModelSystem`, `systems/language/registry.py:144 -> systems/world_model/system.py:WorldModelSystem.initialize`.

```mermaid
flowchart LR
  nStandaloneExecutiveProvider["StandaloneExecutiveProvider (L8-104)"]
  nLanguageRegistry["LanguageRegistry (L107-212)"]
  nStandaloneExecutiveProvider__self -.->|"__init__"| t_nSelfSelf___init__["Self.__init__ @self.py"]
  nStandaloneExecutiveProvider__self -.->|"Self"| t_nSelfSelf["Self @self.py"]
  nStandaloneExecutiveProvider__hydrate_language_from_ltm -->|"_hydrate_language_from_ltm"| t_nExecutiveExecutive__hydrate_language_from_ltm["Executive._hydrate_language_from_ltm @systems/executive/executive.py"]
  nExecProxy__retrieve_memories_for_language_query -->|"_retrieve_memories_for_language_query"| t_nExecutiveExecutive__retrieve_memories_for_language_query["Executive._retrieve_memories_for_language_query @systems/executive/executive.py"]
  nStandaloneExecutiveProvider_formulate_thought_for_language -->|"formulate_thought_for_language"| t_nExecutiveExecutive_formulate_thought_for_language["Executive.formulate_thought_for_language @systems/executive/executive.py"]
  nLanguageRegistry_get_provider -.->|"__init__"| t_nWorldModelSystemWorldModelSystem___init__["WorldModelSystem.__init__ @systems/world_model/system.py"]
  nLanguageRegistry_get_provider -.->|"WorldModelSystem"| t_nWorldModelSystemWorldModelSystem["WorldModelSystem @systems/world_model/system.py"]
  nLanguageRegistry_get_provider -.->|"initialize"| t_nWorldModelSystemWorldModelSystem_initialize["WorldModelSystem.initialize @systems/world_model/system.py"]
  nLanguageRegistry_get_provider -.->|"get_perception_system"| t_nSubsystemResolverSubsystemResolver_get_perception_system["SubsystemResolver.get_perception_system @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  nLanguageRegistry_get_provider -.->|"__init__"| t_nSelfSelf___init__["Self.__init__ @self.py"]
  nLanguageRegistry_get_provider -.->|"Self"| t_nSelfSelf["Self @self.py"]
  nLanguageRegistry_get_provider -.->|"get_long_term_memory_system"| t_nSubsystemResolverSubsystemResolver_get_long_term_memory_syst["SubsystemResolver.get_long_term_memory_system @systems/language/backup/brain_builder_pre_root_cause_fix.py"]
  nLanguageRegistry_get_provider -.->|"__init__"| t_nStandaloneExecutiveProviderStandaloneExecutiveProvider___ini["StandaloneExecutiveProvider.__init__ @systems/language/registry.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `StandaloneExecutiveProvider._self` L30 -> `Self.__init__` [CALL/CONDITIONAL]
1. `StandaloneExecutiveProvider._self` L30 -> `Self` [CALL/CONDITIONAL]
1. `StandaloneExecutiveProvider._hydrate_language_from_ltm` L53 -> `Executive._hydrate_language_from_ltm` [CALL/LIVE_WIRED]
1. `ExecProxy._retrieve_memories_for_language_query` L77 -> `Executive._retrieve_memories_for_language_query` [CALL/LIVE_WIRED]
1. `StandaloneExecutiveProvider.formulate_thought_for_language` L80 -> `Executive.formulate_thought_for_language` [CALL/LIVE_WIRED]
1. `LanguageRegistry.get_provider` L142 -> `WorldModelSystem.__init__` [CALL/CONDITIONAL]
1. `LanguageRegistry.get_provider` L142 -> `WorldModelSystem` [CALL/CONDITIONAL]
1. `LanguageRegistry.get_provider` L144 -> `WorldModelSystem.initialize` [CALL/CONDITIONAL]
1. `LanguageRegistry.get_provider` L156 -> `SubsystemResolver.get_perception_system` [CALL/CONDITIONAL]
1. `LanguageRegistry.get_provider` L163 -> `Self.__init__` [CALL/CONDITIONAL]
1. `LanguageRegistry.get_provider` L163 -> `Self` [CALL/CONDITIONAL]
1. `LanguageRegistry.get_provider` L171 -> `SubsystemResolver.get_long_term_memory_system` [CALL/CONDITIONAL]
1. `LanguageRegistry.get_provider` L178 -> `StandaloneExecutiveProvider.__init__` [CALL/CONDITIONAL]

Error path: 12 handler(s) degrade silently (lines 31, 94, 147, 151, 158, 166, 175)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Default standalone executive provider exposing perceived reality state outside full Brain. Supports live perception read via perception_ref (duck-typing) with fallback to explicit state. Provides Exec*.
- [INFERRED] The file is a systems module wired through 16 in-scope import(s).
- [INFERRED] Its 12 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 13 verified out-edge(s) and 81 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x7** at systems/language/registry.py:31, 94, 151, 147, 158, 166 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x5** at systems/language/registry.py:31, 94, 158, 166, 175 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x7 @ 31,94,151,147,158,166,175); SILENT_EXCEPT_PASS(x5 @ 31,94,158,166,175).
- Dead callables in this file: `StandaloneExecutiveProvider._self` L23, `StandaloneExecutiveProvider._ltm` L36, `StandaloneExecutiveProvider._hydrate_language_from_ltm` L41, `StandaloneExecutiveProvider.formulate_thought_for_language` L55, `StandaloneExecutiveProvider._last_perceived` L83, `StandaloneExecutiveProvider._last_perceived` L99, `StandaloneExecutiveProvider.last_perceived` L103, `LanguageRegistry.get_capabilities` L118, `LanguageRegistry.get_version_info` L122, `LanguageRegistry.get_formatter` L186.
- 10 conditional wire(s) fire only under feature/config guards: Self.__init__, Self, WorldModelSystem.__init__, WorldModelSystem, WorldModelSystem.initialize.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 13 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/replay/manager.py`

### Q1. WHAT IS IT?

- Path: `systems/language/replay/manager.py:1-15` (verified length 15 lines, 638 bytes).
- Classes: `LanguageReplayManager` L5-15 (bases: object, 2 methods).
- Owned state: instance attributes `LanguageReplayManager._language_system` L8
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nLanguageReplayManager["LanguageReplayManager (L5-15)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages cycle replays in a read-only sandboxed environment.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LanguageReplayManager.execute_replay` L10.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `systems/language/serialization/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/language/serialization/__init__.py:1-3` (verified length 3 lines, 227 bytes).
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
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/language/serialization/deserializer.py`

### Q1. WHAT IS IT?

- Path: `systems/language/serialization/deserializer.py:1-669` (verified length 669 lines, 31982 bytes).
- Classes: `LanguageDeserializer` L51-668 (bases: object, 30 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 16, out-edges: 78.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/serialization/deserializer.py` x16 (e.g. `LanguageDeserializer.deserialize_communication_context`).

Outgoing callees/channels: `CALL PartOfSpeech.from_string` x4; `CALL CommunicationIntent.from_string` x3; `CALL SpeechActType` x3; `CALL LanguageDeserializer.deserialize_grammatical_feature_set` x3; `CALL SyntacticRole.from_string` x3; `CALL CommunicationContext` x2; `CALL LanguageDeserializer.deserialize_word_form` x2; `CALL DialogueState` x1; `CALL LanguageOutput` x1; `CALL LanguageDeserializer.deserialize_communication_context` x1; `CALL MeaningRepresentation` x1; `CALL SentencePlan` x1.

Evidence lines: `systems/language/serialization/deserializer.py:56 -> systems/language/models.py:DialogueState`, `systems/language/serialization/deserializer.py:83 -> systems/language/models.py:LanguageOutput`, `systems/language/serialization/deserializer.py:97 -> systems/language/models.py:CommunicationContext`, `systems/language/serialization/deserializer.py:113 -> systems/language/foundation/meaning_models.py:CommunicationIntent.from_string`, `systems/language/serialization/deserializer.py:123 -> systems/language/serialization/deserializer.py:LanguageDeserializer.deserialize_communication_context`, `systems/language/serialization/deserializer.py:123 -> systems/language/models.py:CommunicationContext`, `systems/language/serialization/deserializer.py:125 -> systems/language/models.py:MeaningRepresentation`, `systems/language/serialization/deserializer.py:146 -> systems/language/models.py:SpeechActType`.

```mermaid
flowchart LR
  nLanguageDeserializer["LanguageDeserializer (L51-668)"]
  nLanguageDeserializer_deserialize_state -->|"DialogueState"| t_nDialogueStateDialogueState["DialogueState @systems/language/models.py"]
  nLanguageDeserializer_deserialize_output -->|"LanguageOutput"| t_nLanguageOutputLanguageOutput["LanguageOutput @systems/language/models.py"]
  nLanguageDeserializer_deserialize_communication_context -->|"CommunicationContext"| t_nCommunicationContextCommunicationContext["CommunicationContext @systems/language/models.py"]
  nLanguageDeserializer_deserialize_meaning -->|"from_string"| t_nCommunicationIntentCommunicationIntent_from_string["CommunicationIntent.from_string @systems/language/foundation/meaning_models.py"]
  nLanguageDeserializer_deserialize_meaning -->|"deserialize_communication_context"| t_nLanguageDeserializerLanguageDeserializer_deserialize_communi["LanguageDeserializer.deserialize_communication_context @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_meaning -->|"CommunicationContext"| t_nCommunicationContextCommunicationContext["CommunicationContext @systems/language/models.py"]
  nLanguageDeserializer_deserialize_meaning -->|"MeaningRepresentation"| t_nMeaningRepresentationMeaningRepresentation["MeaningRepresentation @systems/language/models.py"]
  nLanguageDeserializer_deserialize_sentence_plan -->|"SpeechActType"| t_nSpeechActTypeSpeechActType["SpeechActType @systems/language/models.py"]
  nLanguageDeserializer_deserialize_sentence_plan -->|"SentencePlan"| t_nSentencePlanSentencePlan["SentencePlan @systems/language/models.py"]
  nLanguageDeserializer_deserialize_word_form -->|"WordForm"| t_nWordFormWordForm["WordForm @systems/language/models.py"]
  nLanguageDeserializer_deserialize_lexical_sense -->|"LexicalSense"| t_nLexicalSenseLexicalSense["LexicalSense @systems/language/models.py"]
  nLanguageDeserializer_deserialize_lexical_relation -->|"from_string"| t_nLexicalRelationTypeLexicalRelationType_from_string["LexicalRelationType.from_string @systems/language/foundation/lexical_models.py"]
  nLanguageDeserializer_deserialize_lexical_relation -->|"LexicalRelation"| t_nLexicalRelationLexicalRelation["LexicalRelation @systems/language/models.py"]
  nLanguageDeserializer_deserialize_lexical_entry -->|"from_string"| t_nPartOfSpeechPartOfSpeech_from_string["PartOfSpeech.from_string @systems/language/foundation/lexical_models.py"]
  nLanguageDeserializer_deserialize_lexical_entry -->|"deserialize_lexical_sense"| t_nLanguageDeserializerLanguageDeserializer_deserialize_lexical["LanguageDeserializer.deserialize_lexical_sense @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_lexical_entry -->|"deserialize_word_form"| t_nLanguageDeserializerLanguageDeserializer_deserialize_word_fo["LanguageDeserializer.deserialize_word_form @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_lexical_entry -->|"deserialize_lexical_relation"| t_nLanguageDeserializerLanguageDeserializer_deserialize_lexical["LanguageDeserializer.deserialize_lexical_relation @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_lexical_entry -->|"LexicalEntry"| t_nLexicalEntryLexicalEntry["LexicalEntry @systems/language/models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nPersonPerson_from_string["Person.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nNumberNumber_from_string["Number.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nTenseTense_from_string["Tense.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nAspectAspect_from_string["Aspect.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nMoodMood_from_string["Mood.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nVoiceVoice_from_string["Voice.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nCaseCase_from_string["Case.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nGenderGender_from_string["Gender.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nPolarityPolarity_from_string["Polarity.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"from_string"| t_nDegreeDegree_from_string["Degree.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammatical_feature_set -->|"GrammaticalFeatureSet"| t_nGrammaticalFeatureSetGrammaticalFeatureSet["GrammaticalFeatureSet @systems/language/models.py"]
  nLanguageDeserializer_deserialize_morphology_rule -->|"from_string"| t_nPartOfSpeechPartOfSpeech_from_string["PartOfSpeech.from_string @systems/language/foundation/lexical_models.py"]
  nLanguageDeserializer_deserialize_morphology_rule -->|"from_string"| t_nMorphologyRuleTypeMorphologyRuleType_from_string["MorphologyRuleType.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_morphology_rule -->|"MorphologyRule"| t_nMorphologyRuleMorphologyRule["MorphologyRule @systems/language/models.py"]
  nLanguageDeserializer_deserialize_morphology_rule -->|"deserialize_grammatical_feature_set"| t_nLanguageDeserializerLanguageDeserializer_deserialize_grammat["LanguageDeserializer.deserialize_grammatical_feature_set @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_syntactic_node -->|"from_string"| t_nSyntacticRoleSyntacticRole_from_string["SyntacticRole.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_syntactic_node -->|"from_string"| t_nPartOfSpeechPartOfSpeech_from_string["PartOfSpeech.from_string @systems/language/foundation/lexical_models.py"]
  nLanguageDeserializer_deserialize_syntactic_node -->|"deserialize_word_form"| t_nLanguageDeserializerLanguageDeserializer_deserialize_word_fo["LanguageDeserializer.deserialize_word_form @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_syntactic_node -->|"deserialize_grammatical_feature_set"| t_nLanguageDeserializerLanguageDeserializer_deserialize_grammat["LanguageDeserializer.deserialize_grammatical_feature_set @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_syntactic_node -->|"SyntacticNode"| t_nSyntacticNodeSyntacticNode["SyntacticNode @systems/language/models.py"]
  nLanguageDeserializer_deserialize_syntactic_structure -->|"SyntacticStructure"| t_nSyntacticStructureSyntacticStructure["SyntacticStructure @systems/language/models.py"]
  nLanguageDeserializer_deserialize_syntactic_structure -->|"deserialize_syntactic_node"| t_nLanguageDeserializerLanguageDeserializer_deserialize_syntact["LanguageDeserializer.deserialize_syntactic_node @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_syntactic_structure -->|"deserialize_grammatical_feature_set"| t_nLanguageDeserializerLanguageDeserializer_deserialize_grammat["LanguageDeserializer.deserialize_grammatical_feature_set @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_grammar_rule -->|"from_string"| t_nSyntacticRoleSyntacticRole_from_string["SyntacticRole.from_string @systems/language/foundation/grammar_models.py"]
  nLanguageDeserializer_deserialize_grammar_rule -->|"GrammarRule"| t_nGrammarRuleGrammarRule["GrammarRule @systems/language/models.py"]
  nLanguageDeserializer_deserialize_realization_trace_item -->|"RealizationTraceItem"| t_nRealizationTraceItemRealizationTraceItem["RealizationTraceItem @systems/language/models.py"]
  nLanguageDeserializer_deserialize_realization_trace -->|"deserialize_realization_trace_item"| t_nLanguageDeserializerLanguageDeserializer_deserialize_realiza["LanguageDeserializer.deserialize_realization_trace_item @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_realization_trace -->|"RealizationTrace"| t_nRealizationTraceRealizationTrace["RealizationTrace @systems/language/models.py"]
  nLanguageDeserializer_deserialize_realized_text -->|"from_string"| t_nRealizationStatusRealizationStatus_from_string["RealizationStatus.from_string @systems/language/foundation/realization_models.py"]
  nLanguageDeserializer_deserialize_realized_text -->|"SpeechActType"| t_nSpeechActTypeSpeechActType["SpeechActType @systems/language/models.py"]
  nLanguageDeserializer_deserialize_realized_text -->|"RealizedText"| t_nRealizedTextRealizedText["RealizedText @systems/language/models.py"]
  nLanguageDeserializer_deserialize_realized_text -->|"deserialize_realization_trace"| t_nLanguageDeserializerLanguageDeserializer_deserialize_realiza["LanguageDeserializer.deserialize_realization_trace @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_communication_policy -->|"from_string"| t_nCommunicationIntentCommunicationIntent_from_string["CommunicationIntent.from_string @systems/language/foundation/meaning_models.py"]
  nLanguageDeserializer_deserialize_communication_policy -->|"CommunicationPolicy"| t_nCommunicationPolicyCommunicationPolicy["CommunicationPolicy @systems/language/models.py"]
  nLanguageDeserializer_deserialize_communication_decision -->|"from_string"| t_nCommunicationModeCommunicationMode_from_string["CommunicationMode.from_string @systems/language/foundation/policy_models.py"]
  nLanguageDeserializer_deserialize_communication_decision -->|"from_string"| t_nCommunicationIntentCommunicationIntent_from_string["CommunicationIntent.from_string @systems/language/foundation/meaning_models.py"]
  nLanguageDeserializer_deserialize_communication_decision -->|"SpeechActType"| t_nSpeechActTypeSpeechActType["SpeechActType @systems/language/models.py"]
  nLanguageDeserializer_deserialize_communication_decision -->|"CommunicationDecision"| t_nCommunicationDecisionCommunicationDecision["CommunicationDecision @systems/language/models.py"]
  nLanguageDeserializer_deserialize_communication_policy_result -->|"deserialize_communication_decision"| t_nLanguageDeserializerLanguageDeserializer_deserialize_communi["LanguageDeserializer.deserialize_communication_decision @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_communication_policy_result -->|"deserialize_sentence_plan"| t_nLanguageDeserializerLanguageDeserializer_deserialize_sentenc["LanguageDeserializer.deserialize_sentence_plan @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_communication_policy_result -->|"deserialize_realized_text"| t_nLanguageDeserializerLanguageDeserializer_deserialize_realize["LanguageDeserializer.deserialize_realized_text @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_communication_policy_result -->|"CommunicationPolicyResult"| t_nCommunicationPolicyResultCommunicationPolicyResult["CommunicationPolicyResult @systems/language/models.py"]
  nLanguageDeserializer_deserialize_resolution_evidence -->|"ResolutionEvidence"| t_nResolutionEvidenceResolutionEvidence["ResolutionEvidence @systems/language/models.py"]
  nLanguageDeserializer_deserialize_dialogue_reference -->|"from_string"| t_nReferenceResolutionStatusReferenceResolutionStatus_from_stri["ReferenceResolutionStatus.from_string @systems/language/foundation/dialogue_models.py"]
  nLanguageDeserializer_deserialize_dialogue_reference -->|"deserialize_resolution_evidence"| t_nLanguageDeserializerLanguageDeserializer_deserialize_resolut["LanguageDeserializer.deserialize_resolution_evidence @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_dialogue_reference -->|"DialogueReference"| t_nDialogueReferenceDialogueReference["DialogueReference @systems/language/models.py"]
  nLanguageDeserializer_deserialize_dialogue_turn -->|"DialogueTurn"| t_nDialogueTurnDialogueTurn["DialogueTurn @systems/language/models.py"]
  nLanguageDeserializer_deserialize_dialogue_context -->|"deserialize_dialogue_turn"| t_nLanguageDeserializerLanguageDeserializer_deserialize_dialogu["LanguageDeserializer.deserialize_dialogue_turn @systems/language/serialization/deserializer.py"]
  nLanguageDeserializer_deserialize_dialogue_context -->|"DialogueContinuityContext"| t_nDialogueContinuityContextDialogueContinuityContext["DialogueContinuityContext @systems/language/models.py"]
  nLanguageDeserializer_deserialize_knowledge_gap -->|"from_string"| t_nPartOfSpeechPartOfSpeech_from_string["PartOfSpeech.from_string @systems/language/foundation/lexical_models.py"]
  nLanguageDeserializer_deserialize_knowledge_gap -->|"LanguageKnowledgeGap"| t_nLanguageKnowledgeGapLanguageKnowledgeGap["LanguageKnowledgeGap @systems/language/foundation/acquisition_models.py"]
  nLanguageDeserializer_deserialize_knowledge_gap -->|"from_string"| t_nLanguageKnowledgeGapTypeLanguageKnowledgeGapType_from_string["LanguageKnowledgeGapType.from_string @systems/language/foundation/acquisition_models.py"]
  nLanguageDeserializer_deserialize_acquisition_decision -->|"LanguageAcquisitionDecision"| t_nLanguageAcquisitionDecisionLanguageAcquisitionDecision["LanguageAcquisitionDecision @systems/language/foundation/acquisition_models.py"]
  nLanguageDeserializer_deserialize_acquisition_decision -->|"from_string"| t_nAcquisitionDecisionTypeAcquisitionDecisionType_from_string["AcquisitionDecisionType.from_string @systems/language/foundation/acquisition_models.py"]
  nLanguageDeserializer_deserialize_language_candidate -->|"LanguageCandidate"| t_nLanguageCandidateLanguageCandidate["LanguageCandidate @systems/language/foundation/acquisition_models.py"]
  nLanguageDeserializer_deserialize_verification_result -->|"LanguageVerificationResult"| t_nLanguageVerificationResultLanguageVerificationResult["LanguageVerificationResult @systems/language/foundation/acquisition_models.py"]
  nLanguageDeserializer_deserialize_verification_result -->|"from_string"| t_nLanguageVerificationStatusLanguageVerificationStatus_from_st["LanguageVerificationStatus.from_string @systems/language/foundation/acquisition_models.py"]
  nLanguageDeserializer_deserialize_learning_proposal -->|"LanguageLearningProposal"| t_nLanguageLearningProposalLanguageLearningProposal["LanguageLearningProposal @systems/language/foundation/acquisition_models.py"]
  nLanguageDeserializer_deserialize_knowledge_revision -->|"LanguageKnowledgeRevision"| t_nLanguageKnowledgeRevisionLanguageKnowledgeRevision["LanguageKnowledgeRevision @systems/language/foundation/acquisition_models.py"]
  i_nLanguageDeserializer_deserialize_meaningsystems_language_ser["LanguageDeserializer.deserialize_meaning"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_lexical_entrysystems_langua["LanguageDeserializer.deserialize_lexical_entry"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_lexical_entrysystems_langua["LanguageDeserializer.deserialize_lexical_entry"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_lexical_entrysystems_langua["LanguageDeserializer.deserialize_lexical_entry"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_morphology_rulesystems_lang["LanguageDeserializer.deserialize_morphology_rule"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_syntactic_nodesystems_langu["LanguageDeserializer.deserialize_syntactic_node"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_syntactic_nodesystems_langu["LanguageDeserializer.deserialize_syntactic_node"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_syntactic_structuresystems_["LanguageDeserializer.deserialize_syntactic_structure"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_syntactic_structuresystems_["LanguageDeserializer.deserialize_syntactic_structure"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_realization_tracesystems_la["LanguageDeserializer.deserialize_realization_trace"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_realized_textsystems_langua["LanguageDeserializer.deserialize_realized_text"] --> nsystems_language_serialization_deserializer_py
  i_nLanguageDeserializer_deserialize_communication_policy_result["LanguageDeserializer.deserialize_communication_policy_result"] --> nsystems_language_serialization_deserializer_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageDeserializer.deserialize_state` L56 -> `DialogueState` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_output` L83 -> `LanguageOutput` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_communication_context` L97 -> `CommunicationContext` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_meaning` L113 -> `CommunicationIntent.from_string` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_meaning` L123 -> `LanguageDeserializer.deserialize_communication_context` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_meaning` L123 -> `CommunicationContext` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_meaning` L125 -> `MeaningRepresentation` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_sentence_plan` L146 -> `SpeechActType` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_sentence_plan` L150 -> `SentencePlan` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_word_form` L169 -> `WordForm` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_lexical_sense` L184 -> `LexicalSense` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_lexical_relation` L199 -> `LexicalRelationType.from_string` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_lexical_relation` L202 -> `LexicalRelation` [CALL/LIVE_WIRED]
1. `LanguageDeserializer.deserialize_lexical_entry` L216 -> `PartOfSpeech.from_string` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Deserializes dictionary formats back to canonical models.*.
- [INFERRED] The file is a systems module wired through 53 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 78 verified out-edge(s) and 16 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **DEFAULT_ZERO x13** at systems/language/serialization/deserializer.py:104, 237, 238, 417, 473, 490 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x13 @ 104,237,238,417,473,490,545,582,596,613,631,649,665).
- Dead callables in this file: `LanguageDeserializer.deserialize_state` L55, `LanguageDeserializer.deserialize_output` L80, `LanguageDeserializer.deserialize_meaning` L111, `LanguageDeserializer.deserialize_lexical_entry` L214, `LanguageDeserializer.deserialize_morphology_rule` L270, `LanguageDeserializer.deserialize_syntactic_structure` L319, `LanguageDeserializer.deserialize_grammar_rule` L336, `LanguageDeserializer.deserialize_communication_policy` L422, `LanguageDeserializer.deserialize_communication_policy_result` L478, `LanguageDeserializer.deserialize_dialogue_reference` L509.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 17 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/serialization/migration.py`

### Q1. WHAT IS IT?

- Path: `systems/language/serialization/migration.py:1-10` (verified length 10 lines, 366 bytes).
- Classes: `LanguageSchemaMigration` L3-10 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nLanguageSchemaMigration["LanguageSchemaMigration (L3-10)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Handles migrations of serialized schema representations.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LanguageSchemaMigration.migrate_state` L6.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `systems/language/serialization/serializer.py`

### Q1. WHAT IS IT?

- Path: `systems/language/serialization/serializer.py:1-523` (verified length 523 lines, 23651 bytes).
- Classes: `LanguageSerializer` L47-522 (bases: object, 30 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 16, out-edges: 16.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/serialization/serializer.py` x16 (e.g. `LanguageSerializer.serialize_communication_context`).

Outgoing callees/channels: `CALL LanguageSerializer.serialize_grammatical_feature_set` x3; `CALL LanguageSerializer.serialize_word_form` x2; `CALL LanguageSerializer.serialize_communication_context` x1; `CALL LanguageSerializer.serialize_lexical_sense` x1; `CALL LanguageSerializer.serialize_lexical_relation` x1; `CALL LanguageSerializer.serialize_syntactic_node` x1; `CALL LanguageSerializer.serialize_realization_trace_item` x1; `CALL LanguageSerializer.serialize_realization_trace` x1; `CALL LanguageSerializer.serialize_communication_decision` x1; `CALL LanguageSerializer.serialize_sentence_plan` x1; `CALL LanguageSerializer.serialize_realized_text` x1; `CALL LanguageSerializer.serialize_resolution_evidence` x1.

Evidence lines: `systems/language/serialization/serializer.py:113 -> systems/language/serialization/serializer.py:LanguageSerializer.serialize_communication_context`, `systems/language/serialization/serializer.py:186 -> systems/language/serialization/serializer.py:LanguageSerializer.serialize_lexical_sense`, `systems/language/serialization/serializer.py:187 -> systems/language/serialization/serializer.py:LanguageSerializer.serialize_word_form`, `systems/language/serialization/serializer.py:188 -> systems/language/serialization/serializer.py:LanguageSerializer.serialize_lexical_relation`, `systems/language/serialization/serializer.py:222 -> systems/language/serialization/serializer.py:LanguageSerializer.serialize_grammatical_feature_set`, `systems/language/serialization/serializer.py:241 -> systems/language/serialization/serializer.py:LanguageSerializer.serialize_grammatical_feature_set`, `systems/language/serialization/serializer.py:242 -> systems/language/serialization/serializer.py:LanguageSerializer.serialize_word_form`, `systems/language/serialization/serializer.py:253 -> systems/language/serialization/serializer.py:LanguageSerializer.serialize_syntactic_node`.

```mermaid
flowchart LR
  nLanguageSerializer["LanguageSerializer (L47-522)"]
  nLanguageSerializer_serialize_meaning -->|"serialize_communication_context"| t_nLanguageSerializerLanguageSerializer_serialize_communication["LanguageSerializer.serialize_communication_context @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_lexical_entry -->|"serialize_lexical_sense"| t_nLanguageSerializerLanguageSerializer_serialize_lexical_sense["LanguageSerializer.serialize_lexical_sense @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_lexical_entry -->|"serialize_word_form"| t_nLanguageSerializerLanguageSerializer_serialize_word_form["LanguageSerializer.serialize_word_form @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_lexical_entry -->|"serialize_lexical_relation"| t_nLanguageSerializerLanguageSerializer_serialize_lexical_relat["LanguageSerializer.serialize_lexical_relation @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_morphology_rule -->|"serialize_grammatical_feature_set"| t_nLanguageSerializerLanguageSerializer_serialize_grammatical_f["LanguageSerializer.serialize_grammatical_feature_set @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_syntactic_node -->|"serialize_grammatical_feature_set"| t_nLanguageSerializerLanguageSerializer_serialize_grammatical_f["LanguageSerializer.serialize_grammatical_feature_set @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_syntactic_node -->|"serialize_word_form"| t_nLanguageSerializerLanguageSerializer_serialize_word_form["LanguageSerializer.serialize_word_form @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_syntactic_structure -->|"serialize_syntactic_node"| t_nLanguageSerializerLanguageSerializer_serialize_syntactic_nod["LanguageSerializer.serialize_syntactic_node @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_syntactic_structure -->|"serialize_grammatical_feature_set"| t_nLanguageSerializerLanguageSerializer_serialize_grammatical_f["LanguageSerializer.serialize_grammatical_feature_set @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_realization_trace -->|"serialize_realization_trace_item"| t_nLanguageSerializerLanguageSerializer_serialize_realization_t["LanguageSerializer.serialize_realization_trace_item @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_realized_text -->|"serialize_realization_trace"| t_nLanguageSerializerLanguageSerializer_serialize_realization_t["LanguageSerializer.serialize_realization_trace @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_communication_policy_result -->|"serialize_communication_decision"| t_nLanguageSerializerLanguageSerializer_serialize_communication["LanguageSerializer.serialize_communication_decision @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_communication_policy_result -->|"serialize_sentence_plan"| t_nLanguageSerializerLanguageSerializer_serialize_sentence_plan["LanguageSerializer.serialize_sentence_plan @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_communication_policy_result -->|"serialize_realized_text"| t_nLanguageSerializerLanguageSerializer_serialize_realized_text["LanguageSerializer.serialize_realized_text @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_dialogue_reference -->|"serialize_resolution_evidence"| t_nLanguageSerializerLanguageSerializer_serialize_resolution_ev["LanguageSerializer.serialize_resolution_evidence @systems/language/serialization/serializer.py"]
  nLanguageSerializer_serialize_dialogue_context -->|"serialize_dialogue_turn"| t_nLanguageSerializerLanguageSerializer_serialize_dialogue_turn["LanguageSerializer.serialize_dialogue_turn @systems/language/serialization/serializer.py"]
  i_nLanguageSerializer_serialize_meaningsystems_language_seriali["LanguageSerializer.serialize_meaning"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_lexical_entrysystems_language_s["LanguageSerializer.serialize_lexical_entry"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_lexical_entrysystems_language_s["LanguageSerializer.serialize_lexical_entry"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_lexical_entrysystems_language_s["LanguageSerializer.serialize_lexical_entry"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_morphology_rulesystems_language["LanguageSerializer.serialize_morphology_rule"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_syntactic_nodesystems_language_["LanguageSerializer.serialize_syntactic_node"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_syntactic_nodesystems_language_["LanguageSerializer.serialize_syntactic_node"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_syntactic_structuresystems_lang["LanguageSerializer.serialize_syntactic_structure"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_syntactic_structuresystems_lang["LanguageSerializer.serialize_syntactic_structure"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_realization_tracesystems_langua["LanguageSerializer.serialize_realization_trace"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_realized_textsystems_language_s["LanguageSerializer.serialize_realized_text"] --> nsystems_language_serialization_serializer_py
  i_nLanguageSerializer_serialize_communication_policy_resultsyst["LanguageSerializer.serialize_communication_policy_result"] --> nsystems_language_serialization_serializer_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageSerializer.serialize_meaning` L113 -> `LanguageSerializer.serialize_communication_context` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_lexical_entry` L186 -> `LanguageSerializer.serialize_lexical_sense` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_lexical_entry` L187 -> `LanguageSerializer.serialize_word_form` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_lexical_entry` L188 -> `LanguageSerializer.serialize_lexical_relation` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_morphology_rule` L222 -> `LanguageSerializer.serialize_grammatical_feature_set` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_syntactic_node` L241 -> `LanguageSerializer.serialize_grammatical_feature_set` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_syntactic_node` L242 -> `LanguageSerializer.serialize_word_form` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_syntactic_structure` L253 -> `LanguageSerializer.serialize_syntactic_node` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_syntactic_structure` L254 -> `LanguageSerializer.serialize_grammatical_feature_set` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_realization_trace` L299 -> `LanguageSerializer.serialize_realization_trace_item` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_realized_text` L318 -> `LanguageSerializer.serialize_realization_trace` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_communication_policy_result` L365 -> `LanguageSerializer.serialize_communication_decision` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_communication_policy_result` L366 -> `LanguageSerializer.serialize_sentence_plan` [CALL/LIVE_WIRED]
1. `LanguageSerializer.serialize_communication_policy_result` L367 -> `LanguageSerializer.serialize_realized_text` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Serializes canonical models to dictionary formats for storage or CBOR/JSON conversion.*.
- [INFERRED] The file is a systems module wired through 41 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 16 verified out-edge(s) and 16 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LanguageSerializer.serialize_state` L51, `LanguageSerializer.serialize_output` L76, `LanguageSerializer.serialize_meaning` L104, `LanguageSerializer.serialize_lexical_entry` L180, `LanguageSerializer.serialize_morphology_rule` L216, `LanguageSerializer.serialize_syntactic_structure` L248, `LanguageSerializer.serialize_grammar_rule` L262, `LanguageSerializer.serialize_communication_policy` L325, `LanguageSerializer.serialize_communication_policy_result` L362, `LanguageSerializer.serialize_dialogue_reference` L388.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 17 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/statistics/tracker.py`

### Q1. WHAT IS IT?

- Path: `systems/language/statistics/tracker.py:1-29` (verified length 29 lines, 1160 bytes).
- Classes: `LanguageStatisticsTracker` L5-29 (bases: ILanguageStatistics, 3 methods).
- Owned state: instance attributes `LanguageStatisticsTracker._lock` L8, `LanguageStatisticsTracker._total_calls` L9, `LanguageStatisticsTracker._total_tokens` L10, `LanguageStatisticsTracker._total_errors` L11, `LanguageStatisticsTracker._latency_sum` L12
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `LanguageStatisticsTracker.__init__`); `systems/language/factory.py` x2 (e.g. `LanguageStatisticsTracker.__init__`).

Outgoing callees/channels: `CALL LanguageStatistics` x1.

Evidence lines: `systems/language/statistics/tracker.py:24 -> systems/language/models.py:LanguageStatistics`.

```mermaid
flowchart LR
  nLanguageStatisticsTracker["LanguageStatisticsTracker (L5-29)"]
  nLanguageStatisticsTracker_get_statistics -->|"LanguageStatistics"| t_nLanguageStatisticsLanguageStatistics["LanguageStatistics @systems/language/models.py"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_statistics_tracker_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_statistics_tracker_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_statistics_tracker_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_statistics_tracker_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageStatisticsTracker.get_statistics` L24 -> `LanguageStatistics` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Tracks latency, token usage, calls count, and exceptions count.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LanguageStatisticsTracker.record_execution` L14, `LanguageStatisticsTracker.get_statistics` L21.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/system.py`

### Q1. WHAT IS IT?

- Path: `systems/language/system.py:1-1612` (verified length 1612 lines, 86551 bytes).
- Classes: `LanguageVerificationGate` L38-84 (bases: object, 3 methods); `LanguageSystem` L87-1612 (bases: ILanguageSystem, 16 methods).
- Owned state: instance attributes `LanguageVerificationGate.lexical_store` L48, `LanguageSystem._config` L95, `LanguageSystem._registry` L96, `LanguageSystem._frozen` L98, `LanguageSystem._last_active_session_id` L99, `LanguageSystem.lexical_store` L102, `LanguageSystem.morphology_engine` L103, `LanguageSystem.grammar_engine` L104, `LanguageSystem.realizer` L105, `LanguageSystem.policy_engine` L106, `LanguageSystem.dialogue_continuity_engine` L107, `LanguageSystem.acquisition_engine` L108 (+6 more)
- Concurrency evidence: GLOBAL_MUTABLE
- In-edges: 32, out-edges: 121.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/system.py` x22 (e.g. `LanguageVerificationGate._get_patterns`); `systems/language/backup/system_pre_root_cause_fix.py` x4 (e.g. `LanguageSystem.execute`); `systems/language/backup/system_pre_task001_1792522000.py` x4 (e.g. `LanguageSystem.execute`); `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `LanguageSystem`); `systems/language/factory.py` x1 (e.g. `LanguageSystem`).

Outgoing callees/channels: `CALL LexicalKnowledgeStore.get_category_items` x7; `CALL LanguageSystem._realize_meaning_via_foundation` x5; `CALL MeaningRepresentation` x4; `CALL LanguageVerificationGate._get_patterns` x3; `CALL LexicalKnowledgeStore.size` x3; `CALL ResponseCandidate` x3; `CALL LanguageKnowledgeGap` x3; `CALL LanguageOutput` x3; `CALL LexicalKnowledgeStore.load_categories_from_memory` x2; `CALL LanguageSystem.initialize` x2; `CALL LanguageSystem._get_recent_turns_for_session` x2; `CALL LexicalKnowledgeStore.has_lemma` x2.

Evidence lines: `systems/language/system.py:68 -> systems/language/system.py:LanguageVerificationGate._get_patterns`, `systems/language/system.py:74 -> systems/language/system.py:LanguageVerificationGate._get_patterns`, `systems/language/system.py:80 -> systems/language/system.py:LanguageVerificationGate._get_patterns`, `systems/language/system.py:95 -> systems/language/config.py:LanguageConfig`, `systems/language/system.py:96 -> systems/language/registry.py:LanguageRegistry.__init__`, `systems/language/system.py:96 -> systems/language/registry.py:LanguageRegistry`, `systems/language/system.py:112 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore.__init__`, `systems/language/system.py:112 -> systems/language/foundation/lexical_store.py:LexicalKnowledgeStore`.

```mermaid
flowchart LR
  nLanguageVerificationGate["LanguageVerificationGate (L38-84)"]
  nLanguageSystem["LanguageSystem (L87-1612)"]
  nLanguageVerificationGate_verify -->|"_get_patterns"| t_nLanguageVerificationGateLanguageVerificationGate__get_patter["LanguageVerificationGate._get_patterns @systems/language/system.py"]
  nLanguageSystem___init__ -->|"LanguageConfig"| t_nLanguageConfigLanguageConfig["LanguageConfig @systems/language/config.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLanguageRegistryLanguageRegistry___init__["LanguageRegistry.__init__ @systems/language/registry.py"]
  nLanguageSystem___init__ -->|"LanguageRegistry"| t_nLanguageRegistryLanguageRegistry["LanguageRegistry @systems/language/registry.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore___init__["LexicalKnowledgeStore.__init__ @systems/language/foundation/lexical_store.py"]
  nLanguageSystem___init__ -->|"LexicalKnowledgeStore"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore["LexicalKnowledgeStore @systems/language/foundation/lexical_store.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nMorphologyEngineMorphologyEngine___init__["MorphologyEngine.__init__ @systems/language/foundation/morphology_engine.py"]
  nLanguageSystem___init__ -->|"MorphologyEngine"| t_nMorphologyEngineMorphologyEngine["MorphologyEngine @systems/language/foundation/morphology_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nGrammarEngineGrammarEngine___init__["GrammarEngine.__init__ @systems/language/foundation/grammar_engine.py"]
  nLanguageSystem___init__ -->|"GrammarEngine"| t_nGrammarEngineGrammarEngine["GrammarEngine @systems/language/foundation/grammar_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer__["DeterministicLanguageRealizer.__init__ @systems/language/foundation/language_realizer.py"]
  nLanguageSystem___init__ -->|"DeterministicLanguageRealizer"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer["DeterministicLanguageRealizer @systems/language/foundation/language_realizer.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nCommunicationPolicyEngineCommunicationPolicyEngine___init__["CommunicationPolicyEngine.__init__ @systems/language/foundation/communication_policy_engine.py"]
  nLanguageSystem___init__ -->|"CommunicationPolicyEngine"| t_nCommunicationPolicyEngineCommunicationPolicyEngine["CommunicationPolicyEngine @systems/language/foundation/communication_policy_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nDialogueContinuityEngineDialogueContinuityEngine___init__["DialogueContinuityEngine.__init__ @systems/language/foundation/dialogue_continuity_engine.py"]
  nLanguageSystem___init__ -->|"DialogueContinuityEngine"| t_nDialogueContinuityEngineDialogueContinuityEngine["DialogueContinuityEngine @systems/language/foundation/dialogue_continuity_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.__init__ @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem___init__ -->|"LanguageKnowledgeAcquisitionEngine"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nGroundingBridgeGroundingBridge___init__["GroundingBridge.__init__ @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem___init__ -->|"GroundingBridge"| t_nGroundingBridgeGroundingBridge["GroundingBridge @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nLanguageVerificationGateLanguageVerificationGate___init__["LanguageVerificationGate.__init__ @systems/language/backup/system_pre_root_cause_fix.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nIntentEngineIntentEngine___init__["IntentEngine.__init__ @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem___init__ -->|"IntentEngine"| t_nIntentEngineIntentEngine["IntentEngine @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem___init__ -->|"__init__"| t_nFastSemanticModelFastSemanticModel___init__["FastSemanticModel.__init__ @systems/language/pipeline/fast_semantic_model.py"]
  nLanguageSystem___init__ -->|"FastSemanticModel"| t_nFastSemanticModelFastSemanticModel["FastSemanticModel @systems/language/pipeline/fast_semantic_model.py"]
  nLanguageSystem_ground_command -->|"translate_grounded_command_to_actuator"| t_nGroundingBridgeGroundingBridge_translate_grounded_command_to["GroundingBridge.translate_grounded_command_to_actuator @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem_hydrate_from_executive_memory -->|"load_entries_from_memory"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_load_entries_from["LexicalKnowledgeStore.load_entries_from_memory @systems/language/foundation/lexical_store.py"]
  nLanguageSystem_hydrate_from_executive_memory -->|"load_categories_from_memory"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_load_categories_f["LexicalKnowledgeStore.load_categories_from_memory @systems/language/foundation/lexical_store.py"]
  nLanguageSystem_hydrate_from_executive_memory -->|"load_anchors_from_memory"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_load_anchors_from["LexicalKnowledgeStore.load_anchors_from_memory @systems/language/foundation/lexical_store.py"]
  nLanguageSystem_hydrate_from_executive_memory -->|"load_rules_from_memory"| t_nMorphologyEngineMorphologyEngine_load_rules_from_memory["MorphologyEngine.load_rules_from_memory @systems/language/foundation/morphology_engine.py"]
  nLanguageSystem_hydrate_from_executive_memory -->|"load_rules_from_memory"| t_nGrammarEngineGrammarEngine_load_rules_from_memory["GrammarEngine.load_rules_from_memory @systems/language/foundation/grammar_engine.py"]
  nLanguageSystem_hydrate_from_executive_memory -.->|"_sync_from_lexical_store"| t_nIntentEngineIntentEngine__sync_from_lexical_store["IntentEngine._sync_from_lexical_store @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem_initialize -->|"size"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_size["LexicalKnowledgeStore.size @systems/language/foundation/lexical_store.py"]
  nLanguageSystem__get_recent_turns_for_session -.->|"get_or_create_context"| t_nDialogueContinuityEngineDialogueContinuityEngine_get_or_crea["DialogueContinuityEngine.get_or_create_context @systems/language/foundation/dialogue_continuity_engine.py"]
  nLanguageSystem_parse_structured_intent -->|"size"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_size["LexicalKnowledgeStore.size @systems/language/foundation/lexical_store.py"]
  nLanguageSystem_parse_structured_intent -->|"initialize"| t_nLanguageSystemLanguageSystem_initialize["LanguageSystem.initialize @systems/language/system.py"]
  nLanguageSystem_parse_structured_intent -->|"_get_recent_turns_for_session"| t_nLanguageSystemLanguageSystem__get_recent_turns_for_session["LanguageSystem._get_recent_turns_for_session @systems/language/system.py"]
  nLanguageSystem_parse_structured_intent -->|"parse_structured_intent"| t_nIntentEngineIntentEngine_parse_structured_intent["IntentEngine.parse_structured_intent @systems/language/pipeline/intent_engine.py"]
  nLanguageSystem_generate_first_thought -.->|"LanguageInput"| t_nLanguageInputLanguageInput["LanguageInput @systems/language/models.py"]
  nLanguageSystem_generate_first_thought -.->|"execute"| t_nLanguageSystemLanguageSystem_execute["LanguageSystem.execute @systems/language/system.py"]
  nLanguageSystem__infer_offline_lexical_candidate -.->|"analyze_word"| t_nMorphologyEngineMorphologyEngine_analyze_word["MorphologyEngine.analyze_word @systems/language/foundation/morphology_engine.py"]
  nLanguageSystem__detect_is_hindi -->|"has_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_has_lemma["LexicalKnowledgeStore.has_lemma @systems/language/foundation/lexical_store.py"]
  nLanguageSystem__detect_is_hindi -->|"get_category_items"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_category_item["LexicalKnowledgeStore.get_category_items @systems/language/foundation/lexical_store.py"]
  nLanguageSystem_acquire_lexical_knowledge_from_tutor -->|"detect_lexeme_gap"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.detect_lexeme_gap @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem_acquire_lexical_knowledge_from_tutor -->|"get_entry_by_lemma"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_get_entry_by_lemm["LexicalKnowledgeStore.get_entry_by_lemma @systems/language/foundation/lexical_store.py"]
  nLanguageSystem_live_tutor_fn -.->|"PromptResponse"| t_nPromptResponsePromptResponse["PromptResponse @systems/language/models.py"]
  nLanguageSystem_live_tutor_fn -.->|"ReasoningRequest"| t_nReasoningRequestReasoningRequest["ReasoningRequest @systems/language/models.py"]
  nLanguageSystem_live_tutor_fn -->|"_infer_offline_lexical_candidate"| t_nLanguageSystemLanguageSystem__infer_offline_lexical_candidat["LanguageSystem._infer_offline_lexical_candidate @systems/language/system.py"]
  nLanguageSystem_acquire_lexical_knowledge_from_tutor -->|"execute_acquisition_cycle"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.execute_acquisition_cycle @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem__realize_meaning_via_foundation -.->|"enrich_meaning"| t_nDialogueContinuityEngineDialogueContinuityEngine_enrich_mean["DialogueContinuityEngine.enrich_meaning @systems/language/foundation/dialogue_continuity_engine.py"]
  nLanguageSystem__realize_meaning_via_foundation -.->|"process_and_realize"| t_nCommunicationPolicyEngineCommunicationPolicyEngine_process_a["CommunicationPolicyEngine.process_and_realize @systems/language/foundation/communication_policy_engine.py"]
  nLanguageSystem__realize_meaning_via_foundation -->|"SentencePlan"| t_nSentencePlanSentencePlan["SentencePlan @systems/language/foundation/meaning_models.py"]
  nLanguageSystem__realize_meaning_via_foundation -->|"realize"| t_nDeterministicLanguageRealizerDeterministicLanguageRealizer_r["DeterministicLanguageRealizer.realize @systems/language/foundation/language_realizer.py"]
  nLanguageSystem_execute -->|"size"| t_nLexicalKnowledgeStoreLexicalKnowledgeStore_size["LexicalKnowledgeStore.size @systems/language/foundation/lexical_store.py"]
  nLanguageSystem_execute -->|"initialize"| t_nLanguageSystemLanguageSystem_initialize["LanguageSystem.initialize @systems/language/system.py"]
  nLanguageSystem_execute -.->|"SessionNotFoundError"| t_nSessionNotFoundErrorSessionNotFoundError["SessionNotFoundError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"LanguageError"| t_nLanguageErrorLanguageError["LanguageError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"_detect_is_hindi"| t_nLanguageSystemLanguageSystem__detect_is_hindi["LanguageSystem._detect_is_hindi @systems/language/system.py"]
  nLanguageSystem_execute -.->|"SafetyFilterViolation"| t_nSafetyFilterViolationSafetyFilterViolation["SafetyFilterViolation @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"_get_recent_turns_for_session"| t_nLanguageSystemLanguageSystem__get_recent_turns_for_session["LanguageSystem._get_recent_turns_for_session @systems/language/system.py"]
  nLanguageSystem_execute -.->|"parse_structured_intent"| t_nLanguageSystemLanguageSystem_parse_structured_intent["LanguageSystem.parse_structured_intent @systems/language/system.py"]
  nLanguageSystem_execute -.->|"is_grounded_command"| t_nGroundingBridgeGroundingBridge_is_grounded_command["GroundingBridge.is_grounded_command @systems/language/grounding/grounding_bridge.py"]
  nLanguageSystem_execute -.->|"ground_command"| t_nLanguageSystemLanguageSystem_ground_command["LanguageSystem.ground_command @systems/language/system.py"]
  nLanguageSystem_execute -.->|"ResponseCandidate"| t_nResponseCandidateResponseCandidate["ResponseCandidate @systems/language/models.py"]
  nLanguageSystem_execute -.->|"PromptRequest"| t_nPromptRequestPromptRequest["PromptRequest @systems/language/models.py"]
  nLanguageSystem_execute -.->|"PromptCompositionError"| t_nPromptCompositionErrorPromptCompositionError["PromptCompositionError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"ReasoningRequest"| t_nReasoningRequestReasoningRequest["ReasoningRequest @systems/language/models.py"]
  nLanguageSystem_execute -.->|"_realize_foundation_response"| t_nLanguageSystemLanguageSystem__realize_foundation_response["LanguageSystem._realize_foundation_response @systems/language/system.py"]
  nLanguageSystem_execute -.->|"LanguageKnowledgeGap"| t_nLanguageKnowledgeGapLanguageKnowledgeGap["LanguageKnowledgeGap @systems/language/foundation/acquisition_models.py"]
  nLanguageSystem_execute -.->|"formulate_learning_proposal"| t_nLanguageKnowledgeAcquisitionEngineLanguageKnowledgeAcquisiti["LanguageKnowledgeAcquisitionEngine.formulate_learning_proposal @systems/language/foundation/knowledge_acquisition_engine.py"]
  nLanguageSystem_execute -.->|"ProviderAdapterError"| t_nProviderAdapterErrorProviderAdapterError["ProviderAdapterError @systems/language/exceptions.py"]
  nLanguageSystem_execute -.->|"_register_epistemic_gap_and_respond"| t_nLanguageSystemLanguageSystem__register_epistemic_gap_and_res["LanguageSystem._register_epistemic_gap_and_respond @systems/language/system.py"]
  i_nLanguageFactory_create_systemsystems_language_backup_factory["LanguageFactory.create_system"] --> nsystems_language_system_py
  i_nLanguageSystem_generate_first_thoughtsystems_language_backup["LanguageSystem.generate_first_thought"] --> nsystems_language_system_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_system_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_system_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_roo["LanguageSystem.execute"] --> nsystems_language_system_py
  i_nLanguageSystem_generate_first_thoughtsystems_language_backup["LanguageSystem.generate_first_thought"] --> nsystems_language_system_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_tas["LanguageSystem.execute"] --> nsystems_language_system_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_tas["LanguageSystem.execute"] --> nsystems_language_system_py
  i_nLanguageSystem_executesystems_language_backup_system_pre_tas["LanguageSystem.execute"] --> nsystems_language_system_py
  i_nLanguageFactory_create_systemsystems_language_factory_py_159["LanguageFactory.create_system"] --> nsystems_language_system_py
  i_nLanguageVerificationGate_verifysystems_language_system_py_68["LanguageVerificationGate.verify"] --> nsystems_language_system_py
  i_nLanguageVerificationGate_verifysystems_language_system_py_74["LanguageVerificationGate.verify"] --> nsystems_language_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LanguageVerificationGate.verify` L68 -> `LanguageVerificationGate._get_patterns` [CALL/LIVE_WIRED]
1. `LanguageVerificationGate.verify` L74 -> `LanguageVerificationGate._get_patterns` [CALL/CONDITIONAL]
1. `LanguageVerificationGate.verify` L80 -> `LanguageVerificationGate._get_patterns` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L95 -> `LanguageConfig` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L96 -> `LanguageRegistry.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L96 -> `LanguageRegistry` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L112 -> `LexicalKnowledgeStore.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L112 -> `LexicalKnowledgeStore` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L115 -> `MorphologyEngine.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L115 -> `MorphologyEngine` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L118 -> `GrammarEngine.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L118 -> `GrammarEngine` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L124 -> `DeterministicLanguageRealizer.__init__` [CALL/LIVE_WIRED]
1. `LanguageSystem.__init__` L124 -> `DeterministicLanguageRealizer` [CALL/LIVE_WIRED]

Error path: 39 handler(s) degrade silently (lines 259, 284, 294, 361, 464, 502, 510, 652, ...)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Post-generation Language Verification Gate. Audits outbound linguistic realizations against:   1*.
- [INFERRED] The file is a systems module wired through 53 in-scope import(s).
- [INFERRED] Its 39 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 121 verified out-edge(s) and 32 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x22** at systems/language/system.py:259, 284, 294, 361, 464, 464 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x16** at systems/language/system.py:259, 284, 294, 464, 464, 502 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **GLOBAL_MUTABLE x1** at systems/language/system.py:28 — mutable module-level global shared across threads (Law 12 (single coherent World, no hidden mutable state))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/language/system.py:361 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x22 @ 259,284,294,361,464,464,502,510,1136,652,1016,1036,857,887,853,1528,1420,1353,13); SILENT_EXCEPT_PASS(x16 @ 259,284,294,464,464,502,510,652,1016,853,1528,1353,1399,1379,1386,1586); GLOBAL_MUTABLE(x1 @ 28); SWALLOWED_RETURN_DEFAULT(x1 @ 361).
- Dead callables in this file: `LanguageSystem.name` L186, `LanguageSystem.hydrate_from_executive_memory` L189, `LanguageSystem.generate_first_thought` L341, `LanguageSystem.acquire_lexical_knowledge_from_tutor` L418, `LanguageSystem.get_health_status` L1162.
- 59 conditional wire(s) fire only under feature/config guards: LanguageVerificationGate._get_patterns, IntentEngine._sync_from_lexical_store, DialogueContinuityEngine.get_or_create_context, LanguageInput, LanguageSystem.execute.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/acquisition_validator.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LANGUAGE ACQUISITION VALIDATOR (PHASE L7) ZERO-TRUST BOUNDARY & INTEGRITY VALIDATION ENGINE ==================*

- Path: `systems/language/validation/acquisition_validator.py:1-153` (verified length 153 lines, 9010 bytes).
- Classes: `LanguageAcquisitionValidator` L29-149 (bases: object, 6 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nLanguageAcquisitionValidator["LanguageAcquisitionValidator (L29-149)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LANGUAGE ACQUISITION VALIDATOR (PHASE L7) ZERO-TRUST BOUNDARY & INTEGRITY VALIDATION ENGINE ==================*.
- [INFERRED] Class-level contract: *Zero-trust validation engine for Phase L7 Language Knowledge Acquisition Substrate.*.
- [INFERRED] The file is a systems module wired through 9 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LanguageAcquisitionValidator.validate_gap` L35, `LanguageAcquisitionValidator.validate_decision` L51, `LanguageAcquisitionValidator.validate_candidate` L67, `LanguageAcquisitionValidator.validate_verification_result` L88, `LanguageAcquisitionValidator.validate_proposal` L109, `LanguageAcquisitionValidator.validate_revision` L130.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `systems/language/validation/dialogue_validator.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — DIALOGUE VALIDATOR (PHASE L6) ZERO-TRUST CONVERSATION & REFERENCE RESOLUTION VALIDATION ENGINE ===============*

- Path: `systems/language/validation/dialogue_validator.py:1-91` (verified length 91 lines, 5326 bytes).
- Classes: `DialogueValidator` L24-91 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/validation/dialogue_validator.py` x2 (e.g. `DialogueValidator.validate_resolution_evidence`).

Outgoing callees/channels: `CALL DialogueValidator.validate_resolution_evidence` x1; `CALL DialogueValidator.validate_dialogue_turn` x1.

Evidence lines: `systems/language/validation/dialogue_validator.py:59 -> systems/language/validation/dialogue_validator.py:DialogueValidator.validate_resolution_evidence`, `systems/language/validation/dialogue_validator.py:91 -> systems/language/validation/dialogue_validator.py:DialogueValidator.validate_dialogue_turn`.

```mermaid
flowchart LR
  nDialogueValidator["DialogueValidator (L24-91)"]
  nDialogueValidator_validate_dialogue_reference -->|"validate_resolution_evidence"| t_nDialogueValidatorDialogueValidator_validate_resolution_evide["DialogueValidator.validate_resolution_evidence @systems/language/validation/dialogue_validator.py"]
  nDialogueValidator_validate_dialogue_context -->|"validate_dialogue_turn"| t_nDialogueValidatorDialogueValidator_validate_dialogue_turn["DialogueValidator.validate_dialogue_turn @systems/language/validation/dialogue_validator.py"]
  i_nDialogueValidator_validate_dialogue_referencesystems_languag["DialogueValidator.validate_dialogue_reference"] --> nsystems_language_validation_dialogue_validator_py
  i_nDialogueValidator_validate_dialogue_contextsystems_language_["DialogueValidator.validate_dialogue_context"] --> nsystems_language_validation_dialogue_validator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DialogueValidator.validate_dialogue_reference` L59 -> `DialogueValidator.validate_resolution_evidence` [CALL/LIVE_WIRED]
1. `DialogueValidator.validate_dialogue_context` L91 -> `DialogueValidator.validate_dialogue_turn` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — DIALOGUE VALIDATOR (PHASE L6) ZERO-TRUST CONVERSATION & REFERENCE RESOLUTION VALIDATION ENGINE ===============*.
- [INFERRED] Class-level contract: *Zero-trust validation engine for Phase L6 Dialogue Models.*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `DialogueValidator.validate_dialogue_reference` L44, `DialogueValidator.validate_dialogue_context` L80.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/grammar_validator.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — GRAMMAR & MORPHOLOGY VALIDATOR (PHASE L3) ZERO-TRUST STRUCTURAL & AGREEMENT VALIDATION ENGINE ================*

- Path: `systems/language/validation/grammar_validator.py:1-160` (verified length 160 lines, 9149 bytes).
- Classes: `GrammarMorphologyValidator` L28-155 (bases: object, 6 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/validation/grammar_validator.py` x4 (e.g. `GrammarMorphologyValidator.validate_feature_set`).

Outgoing callees/channels: `CALL GrammarMorphologyValidator.validate_feature_set` x3; `CALL GrammarMorphologyValidator.validate_syntactic_node` x1.

Evidence lines: `systems/language/validation/grammar_validator.py:54 -> systems/language/validation/grammar_validator.py:GrammarMorphologyValidator.validate_feature_set`, `systems/language/validation/grammar_validator.py:82 -> systems/language/validation/grammar_validator.py:GrammarMorphologyValidator.validate_feature_set`, `systems/language/validation/grammar_validator.py:99 -> systems/language/validation/grammar_validator.py:GrammarMorphologyValidator.validate_syntactic_node`, `systems/language/validation/grammar_validator.py:100 -> systems/language/validation/grammar_validator.py:GrammarMorphologyValidator.validate_feature_set`.

```mermaid
flowchart LR
  nGrammarMorphologyValidator["GrammarMorphologyValidator (L28-155)"]
  nGrammarMorphologyValidator_validate_morphology_rule -->|"validate_feature_set"| t_nGrammarMorphologyValidatorGrammarMorphologyValidator_validat["GrammarMorphologyValidator.validate_feature_set @systems/language/validation/grammar_validator.py"]
  nGrammarMorphologyValidator_validate_syntactic_node -->|"validate_feature_set"| t_nGrammarMorphologyValidatorGrammarMorphologyValidator_validat["GrammarMorphologyValidator.validate_feature_set @systems/language/validation/grammar_validator.py"]
  nGrammarMorphologyValidator_validate_syntactic_structure -->|"validate_syntactic_node"| t_nGrammarMorphologyValidatorGrammarMorphologyValidator_validat["GrammarMorphologyValidator.validate_syntactic_node @systems/language/validation/grammar_validator.py"]
  nGrammarMorphologyValidator_validate_syntactic_structure -->|"validate_feature_set"| t_nGrammarMorphologyValidatorGrammarMorphologyValidator_validat["GrammarMorphologyValidator.validate_feature_set @systems/language/validation/grammar_validator.py"]
  i_nGrammarMorphologyValidator_validate_morphology_rulesystems_l["GrammarMorphologyValidator.validate_morphology_rule"] --> nsystems_language_validation_grammar_validator_py
  i_nGrammarMorphologyValidator_validate_syntactic_nodesystems_la["GrammarMorphologyValidator.validate_syntactic_node"] --> nsystems_language_validation_grammar_validator_py
  i_nGrammarMorphologyValidator_validate_syntactic_structuresyste["GrammarMorphologyValidator.validate_syntactic_structure"] --> nsystems_language_validation_grammar_validator_py
  i_nGrammarMorphologyValidator_validate_syntactic_structuresyste["GrammarMorphologyValidator.validate_syntactic_structure"] --> nsystems_language_validation_grammar_validator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `GrammarMorphologyValidator.validate_morphology_rule` L54 -> `GrammarMorphologyValidator.validate_feature_set` [CALL/LIVE_WIRED]
1. `GrammarMorphologyValidator.validate_syntactic_node` L82 -> `GrammarMorphologyValidator.validate_feature_set` [CALL/LIVE_WIRED]
1. `GrammarMorphologyValidator.validate_syntactic_structure` L99 -> `GrammarMorphologyValidator.validate_syntactic_node` [CALL/LIVE_WIRED]
1. `GrammarMorphologyValidator.validate_syntactic_structure` L100 -> `GrammarMorphologyValidator.validate_feature_set` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — GRAMMAR & MORPHOLOGY VALIDATOR (PHASE L3) ZERO-TRUST STRUCTURAL & AGREEMENT VALIDATION ENGINE ================*.
- [INFERRED] Class-level contract: *Zero-trust validation engine for Phase L3 Grammar & Morphology Substrate.*.
- [INFERRED] The file is a systems module wired through 9 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `GrammarMorphologyValidator.validate_morphology_rule` L42, `GrammarMorphologyValidator.validate_syntactic_structure` L89, `GrammarMorphologyValidator.validate_grammar_rule` L112, `GrammarMorphologyValidator.validate_agreement` L138.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/lexical_validator.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — LEXICAL VALIDATOR (PHASE L2) ZERO-TRUST STRUCTURAL & BOUNDARY VALIDATION ENGINE ==============================*

- Path: `systems/language/validation/lexical_validator.py:1-173` (verified length 173 lines, 8389 bytes).
- Classes: `LexicalValidator` L26-173 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/validation/lexical_validator.py` x3 (e.g. `LexicalValidator.validate_lexical_sense`).

Outgoing callees/channels: `CALL LexicalValidator.validate_lexical_sense` x1; `CALL LexicalValidator.validate_word_form` x1; `CALL LexicalValidator.validate_lexical_relation` x1.

Evidence lines: `systems/language/validation/lexical_validator.py:167 -> systems/language/validation/lexical_validator.py:LexicalValidator.validate_lexical_sense`, `systems/language/validation/lexical_validator.py:170 -> systems/language/validation/lexical_validator.py:LexicalValidator.validate_word_form`, `systems/language/validation/lexical_validator.py:173 -> systems/language/validation/lexical_validator.py:LexicalValidator.validate_lexical_relation`.

```mermaid
flowchart LR
  nLexicalValidator["LexicalValidator (L26-173)"]
  nLexicalValidator_validate_lexical_entry -->|"validate_lexical_sense"| t_nLexicalValidatorLexicalValidator_validate_lexical_sense["LexicalValidator.validate_lexical_sense @systems/language/validation/lexical_validator.py"]
  nLexicalValidator_validate_lexical_entry -->|"validate_word_form"| t_nLexicalValidatorLexicalValidator_validate_word_form["LexicalValidator.validate_word_form @systems/language/validation/lexical_validator.py"]
  nLexicalValidator_validate_lexical_entry -->|"validate_lexical_relation"| t_nLexicalValidatorLexicalValidator_validate_lexical_relation["LexicalValidator.validate_lexical_relation @systems/language/validation/lexical_validator.py"]
  i_nLexicalValidator_validate_lexical_entrysystems_language_vali["LexicalValidator.validate_lexical_entry"] --> nsystems_language_validation_lexical_validator_py
  i_nLexicalValidator_validate_lexical_entrysystems_language_vali["LexicalValidator.validate_lexical_entry"] --> nsystems_language_validation_lexical_validator_py
  i_nLexicalValidator_validate_lexical_entrysystems_language_vali["LexicalValidator.validate_lexical_entry"] --> nsystems_language_validation_lexical_validator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LexicalValidator.validate_lexical_entry` L167 -> `LexicalValidator.validate_lexical_sense` [CALL/LIVE_WIRED]
1. `LexicalValidator.validate_lexical_entry` L170 -> `LexicalValidator.validate_word_form` [CALL/LIVE_WIRED]
1. `LexicalValidator.validate_lexical_entry` L173 -> `LexicalValidator.validate_lexical_relation` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — LEXICAL VALIDATOR (PHASE L2) ZERO-TRUST STRUCTURAL & BOUNDARY VALIDATION ENGINE ==============================*.
- [INFERRED] Class-level contract: *Zero-trust validation engine for Phase L2 Lexical Knowledge Substrate. Enforces boundary conditions, UUID type safety, and relational consistency.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LexicalValidator.validate_lexical_entry` L126.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/meaning_validator.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — MEANING & SENTENCE PLAN VALIDATOR (PHASE L1) ZERO-TRUST STRUCTURAL & BOUNDARY VALIDATION ENGINE ==============*

- Path: `systems/language/validation/meaning_validator.py:1-149` (verified length 149 lines, 7189 bytes).
- Classes: `MeaningValidator` L25-149 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/validation/meaning_validator.py` x1 (e.g. `MeaningValidator.validate_communication_context`).

Outgoing callees/channels: `CALL MeaningValidator.validate_communication_context` x1.

Evidence lines: `systems/language/validation/meaning_validator.py:105 -> systems/language/validation/meaning_validator.py:MeaningValidator.validate_communication_context`.

```mermaid
flowchart LR
  nMeaningValidator["MeaningValidator (L25-149)"]
  nMeaningValidator_validate_meaning -->|"validate_communication_context"| t_nMeaningValidatorMeaningValidator_validate_communication_cont["MeaningValidator.validate_communication_context @systems/language/validation/meaning_validator.py"]
  i_nMeaningValidator_validate_meaningsystems_language_validation["MeaningValidator.validate_meaning"] --> nsystems_language_validation_meaning_validator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `MeaningValidator.validate_meaning` L105 -> `MeaningValidator.validate_communication_context` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — MEANING & SENTENCE PLAN VALIDATOR (PHASE L1) ZERO-TRUST STRUCTURAL & BOUNDARY VALIDATION ENGINE ==============*.
- [INFERRED] Class-level contract: *Zero-trust validation engine for Phase L1 pre-linguistic representations. Ensures mathematical boundaries, type fidelity, and structural integrity.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `MeaningValidator.validate_meaning` L62, `MeaningValidator.validate_sentence_plan` L108.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/policy_validator.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — POLICY VALIDATOR (PHASE L5) ZERO-TRUST COMMUNICATION POLICY & DECISION VALIDATION ENGINE =====================*

- Path: `systems/language/validation/policy_validator.py:1-97` (verified length 97 lines, 5734 bytes).
- Classes: `PolicyValidator` L26-97 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/validation/policy_validator.py` x1 (e.g. `PolicyValidator.validate_communication_decision`).

Outgoing callees/channels: `CALL PolicyValidator.validate_communication_decision` x1.

Evidence lines: `systems/language/validation/policy_validator.py:95 -> systems/language/validation/policy_validator.py:PolicyValidator.validate_communication_decision`.

```mermaid
flowchart LR
  nPolicyValidator["PolicyValidator (L26-97)"]
  nPolicyValidator_validate_communication_policy_result -->|"validate_communication_decision"| t_nPolicyValidatorPolicyValidator_validate_communication_decisi["PolicyValidator.validate_communication_decision @systems/language/validation/policy_validator.py"]
  i_nPolicyValidator_validate_communication_policy_resultsystems_["PolicyValidator.validate_communication_policy_result"] --> nsystems_language_validation_policy_validator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PolicyValidator.validate_communication_policy_result` L95 -> `PolicyValidator.validate_communication_decision` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — POLICY VALIDATOR (PHASE L5) ZERO-TRUST COMMUNICATION POLICY & DECISION VALIDATION ENGINE =====================*.
- [INFERRED] Class-level contract: *Zero-trust validation engine for Phase L5 Communication Policy & Decision Models.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PolicyValidator.validate_communication_policy` L32, `PolicyValidator.validate_communication_policy_result` L89.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/prompt_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/language/validation/prompt_validator.py:1-13` (verified length 13 lines, 509 bytes).
- Classes: `PromptValidator` L3-13 (bases: object, 2 methods).
- Owned state: instance attributes `PromptValidator._max_tokens` L6
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x2 (e.g. `PromptValidator.__init__`); `systems/language/factory.py` x2 (e.g. `PromptValidator.__init__`).

```mermaid
flowchart LR
  nPromptValidator["PromptValidator (L3-13)"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_validation_prompt_validator_py
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_validation_prompt_validator_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_validation_prompt_validator_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_validation_prompt_validator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Verifies that generated prompts comply with size constraints and safety policies.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PromptValidator.validate` L8.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/provider_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/language/validation/provider_validator.py:1-10` (verified length 10 lines, 395 bytes).
- Classes: `ProviderValidator` L3-10 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `ProviderValidator`); `systems/language/factory.py` x1 (e.g. `ProviderValidator`).

```mermaid
flowchart LR
  nProviderValidator["ProviderValidator (L3-10)"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_validation_provider_validator_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_validation_provider_validator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Validates reasoning/LLM responses against stop reasons and output structures.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ProviderValidator.validate_response` L5.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/realization_validator.py`

### Q1. WHAT IS IT?

Module docstring: *================================================================================ ULTRON — REALIZATION VALIDATOR (PHASE L4) ZERO-TRUST SURFACE REALIZATION & TRACE VALIDATION ENGINE ====================*

- Path: `systems/language/validation/realization_validator.py:1-95` (verified length 95 lines, 5764 bytes).
- Classes: `RealizationValidator` L24-95 (bases: object, 3 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/validation/realization_validator.py` x2 (e.g. `RealizationValidator.validate_realization_trace_item`).

Outgoing callees/channels: `CALL RealizationValidator.validate_realization_trace_item` x1; `CALL RealizationValidator.validate_realization_trace` x1.

Evidence lines: `systems/language/validation/realization_validator.py:61 -> systems/language/validation/realization_validator.py:RealizationValidator.validate_realization_trace_item`, `systems/language/validation/realization_validator.py:93 -> systems/language/validation/realization_validator.py:RealizationValidator.validate_realization_trace`.

```mermaid
flowchart LR
  nRealizationValidator["RealizationValidator (L24-95)"]
  nRealizationValidator_validate_realization_trace -->|"validate_realization_trace_item"| t_nRealizationValidatorRealizationValidator_validate_realizatio["RealizationValidator.validate_realization_trace_item @systems/language/validation/realization_validator.py"]
  nRealizationValidator_validate_realized_text -->|"validate_realization_trace"| t_nRealizationValidatorRealizationValidator_validate_realizatio["RealizationValidator.validate_realization_trace @systems/language/validation/realization_validator.py"]
  i_nRealizationValidator_validate_realization_tracesystems_langu["RealizationValidator.validate_realization_trace"] --> nsystems_language_validation_realization_validator_py
  i_nRealizationValidator_validate_realized_textsystems_language_["RealizationValidator.validate_realized_text"] --> nsystems_language_validation_realization_validator_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `RealizationValidator.validate_realization_trace` L61 -> `RealizationValidator.validate_realization_trace_item` [CALL/LIVE_WIRED]
1. `RealizationValidator.validate_realized_text` L93 -> `RealizationValidator.validate_realization_trace` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *================================================================================ ULTRON — REALIZATION VALIDATOR (PHASE L4) ZERO-TRUST SURFACE REALIZATION & TRACE VALIDATION ENGINE ====================*.
- [INFERRED] Class-level contract: *Zero-trust validation engine for Phase L4 Realization.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `RealizationValidator.validate_realized_text` L66.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/schema_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/language/validation/schema_validator.py:1-11` (verified length 11 lines, 532 bytes).
- Classes: `SchemaValidator` L3-11 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `SchemaValidator`); `systems/language/factory.py` x1 (e.g. `SchemaValidator`).

```mermaid
flowchart LR
  nSchemaValidator["SchemaValidator (L3-11)"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_validation_schema_validator_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_validation_schema_validator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Validates structural layouts of input/output telemetries against schemas.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SchemaValidator.validate_input_schema` L5, `SchemaValidator.validate_output_schema` L9.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/language/validation/session_validator.py`

### Q1. WHAT IS IT?

- Path: `systems/language/validation/session_validator.py:1-15` (verified length 15 lines, 696 bytes).
- Classes: `SessionValidator` L3-15 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/language/backup/factory_pre_task001_1792522000.py` x1 (e.g. `SessionValidator`); `systems/language/factory.py` x1 (e.g. `SessionValidator`).

```mermaid
flowchart LR
  nSessionValidator["SessionValidator (L3-15)"]
  i_nLanguageFactory_create_default_registrysystems_language_back["LanguageFactory.create_default_registry"] --> nsystems_language_validation_session_validator_py
  i_nLanguageFactory_create_default_registrysystems_language_fact["LanguageFactory.create_default_registry"] --> nsystems_language_validation_session_validator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Audits dialogue session state transitions to ensure continuity.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `SessionValidator.validate_transition` L5.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/__init__.py:1-15` (verified length 15 lines, 465 bytes).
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
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/learning/adapter.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/adapter.py:1-66` (verified length 66 lines, 2814 bytes).
- Classes: `LearningAdapter` L7-66 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x1 (e.g. `LearningAdapter.map_to_legacy`).

Outgoing callees/channels: `CALL TruthMetadata` x1; `CALL to_dict` x1; `CALL ObjectNode` x1; `CALL LegacyLearningResult` x1.

Evidence lines: `systems/learning/adapter.py:26 -> models/knowledge_rep.py:TruthMetadata`, `systems/learning/adapter.py:37 -> systems/learning/serialization/serializer.py:to_dict`, `systems/learning/adapter.py:39 -> models/knowledge_rep.py:ObjectNode`, `systems/learning/adapter.py:60 -> models/cycle_models.py:LegacyLearningResult`.

```mermaid
flowchart LR
  nLearningAdapter["LearningAdapter (L7-66)"]
  nLearningAdapter_map_to_legacy -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nLearningAdapter_map_to_legacy -->|"to_dict"| t_nto_dictto_dict["to_dict @systems/learning/serialization/serializer.py"]
  nLearningAdapter_map_to_legacy -->|"ObjectNode"| t_nObjectNodeObjectNode["ObjectNode @models/knowledge_rep.py"]
  nLearningAdapter_map_to_legacy -->|"LegacyLearningResult"| t_nLegacyLearningResultLegacyLearningResult["LegacyLearningResult @models/cycle_models.py"]
  i_nExecutive_process_post_actionsystems_executive_executive_py_["Executive.process_post_action"] --> nsystems_learning_adapter_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningAdapter.map_to_legacy` L26 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `LearningAdapter.map_to_legacy` L37 -> `to_dict` [CALL/LIVE_WIRED]
1. `LearningAdapter.map_to_legacy` L39 -> `ObjectNode` [CALL/LIVE_WIRED]
1. `LearningAdapter.map_to_legacy` L60 -> `LegacyLearningResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Adapter converting Phase 10 LearningResult to LegacyLearningResult for Executive ingestion. Fully decouples LearningSystem from knowledge representation models.*.
- [INFERRED] The file is a systems module wired through 7 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 4 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/learning/analysis/experience.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/analysis/experience.py:1-45` (verified length 45 lines, 2214 bytes).
- Classes: `ExperienceAnalyzer` L5-45 (bases: IExperienceAnalyzer, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x1 (e.g. `ExperienceAnalyzer`).

Outgoing callees/channels: `CALL LearningProposal` x2.

Evidence lines: `systems/learning/analysis/experience.py:18 -> systems/learning/models.py:LearningProposal`, `systems/learning/analysis/experience.py:37 -> systems/learning/models.py:LearningProposal`.

```mermaid
flowchart LR
  nExperienceAnalyzer["ExperienceAnalyzer (L5-45)"]
  nExperienceAnalyzer_analyze -->|"LearningProposal"| t_nLearningProposalLearningProposal["LearningProposal @systems/learning/models.py"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_analysis_experience_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ExperienceAnalyzer.analyze` L18 -> `LearningProposal` [CALL/LIVE_WIRED]
1. `ExperienceAnalyzer.analyze` L37 -> `LearningProposal` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Analyzes historical inputs to map episodic features into learning proposals.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ExperienceAnalyzer.analyze` L9.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/analysis/outcome_comparator.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/analysis/outcome_comparator.py:1-24` (verified length 24 lines, 911 bytes).
- Classes: `OutcomeComparator` L4-24 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x1 (e.g. `OutcomeComparator`).

```mermaid
flowchart LR
  nOutcomeComparator["OutcomeComparator (L4-24)"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_analysis_outcome_comparator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Compares observed outcomes against target goal parameters to determine goal satisfaction rates.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `OutcomeComparator.compare` L8.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/analysis/prediction_error.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/analysis/prediction_error.py:1-21` (verified length 21 lines, 771 bytes).
- Classes: `PredictionErrorAnalyzer` L4-21 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x1 (e.g. `PredictionErrorAnalyzer`).

```mermaid
flowchart LR
  nPredictionErrorAnalyzer["PredictionErrorAnalyzer (L4-21)"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_analysis_prediction_error_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Computes discrepancy margins between simulated predictions and actual outcomes.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at systems/learning/analysis/prediction_error.py:13, 14 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 13,14).
- Dead callables in this file: `PredictionErrorAnalyzer.analyze_errors` L8.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/analysis/reward_analyzer.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/analysis/reward_analyzer.py:1-22` (verified length 22 lines, 833 bytes).
- Classes: `RewardAnalyzer` L4-22 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x1 (e.g. `RewardAnalyzer`).

```mermaid
flowchart LR
  nRewardAnalyzer["RewardAnalyzer (L4-22)"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_analysis_reward_analyzer_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Evaluates value payoff metrics and checks if goal outcomes conform to reward projections.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at systems/learning/analysis/reward_analyzer.py:12, 13 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 12,13).
- Dead callables in this file: `RewardAnalyzer.analyze_rewards` L8.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/budget/budget_manager.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/budget/budget_manager.py:1-61` (verified length 61 lines, 2194 bytes).
- Classes: `LearningBudgetManager` L7-61 (bases: ILearningBudgetManager, 6 methods).
- Owned state: instance attributes `LearningBudgetManager.config` L13, `LearningBudgetManager._state` L14, `LearningBudgetManager._cleanup_callbacks` L15
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/budget/budget_manager.py` x2 (e.g. `LearningBudgetManager.estimate_ram_usage`); `systems/learning/factory.py` x2 (e.g. `LearningBudgetManager.__init__`).

Outgoing callees/channels: `CALL RSSMemoryEstimator.get_rss_bytes` x1; `CALL RecursiveMemoryEstimator.estimate_size` x1; `CALL LearningBudgetManager.estimate_ram_usage` x1; `CALL LearningBudgetManager.clear_caches_if_needed` x1.

Evidence lines: `systems/learning/budget/budget_manager.py:26 -> systems/common/resource_estimators.py:RSSMemoryEstimator.get_rss_bytes`, `systems/learning/budget/budget_manager.py:30 -> systems/value/budget/estimator.py:RecursiveMemoryEstimator.estimate_size`, `systems/learning/budget/budget_manager.py:36 -> systems/learning/budget/budget_manager.py:LearningBudgetManager.estimate_ram_usage`, `systems/learning/budget/budget_manager.py:41 -> systems/learning/budget/budget_manager.py:LearningBudgetManager.clear_caches_if_needed`.

```mermaid
flowchart LR
  nLearningBudgetManager["LearningBudgetManager (L7-61)"]
  nLearningBudgetManager_estimate_ram_usage -->|"get_rss_bytes"| t_nRSSMemoryEstimatorRSSMemoryEstimator_get_rss_bytes["RSSMemoryEstimator.get_rss_bytes @systems/common/resource_estimators.py"]
  nLearningBudgetManager_estimate_ram_usage -->|"estimate_size"| t_nRecursiveMemoryEstimatorRecursiveMemoryEstimator_estimate_si["RecursiveMemoryEstimator.estimate_size @systems/value/budget/estimator.py"]
  nLearningBudgetManager_check_limits -->|"estimate_ram_usage"| t_nLearningBudgetManagerLearningBudgetManager_estimate_ram_usag["LearningBudgetManager.estimate_ram_usage @systems/learning/budget/budget_manager.py"]
  nLearningBudgetManager_check_limits -.->|"clear_caches_if_needed"| t_nLearningBudgetManagerLearningBudgetManager_clear_caches_if_n["LearningBudgetManager.clear_caches_if_needed @systems/learning/budget/budget_manager.py"]
  i_nLearningBudgetManager_check_limitssystems_learning_budget_bu["LearningBudgetManager.check_limits"] --> nsystems_learning_budget_budget_manager_py
  i_nLearningBudgetManager_check_limitssystems_learning_budget_bu["LearningBudgetManager.check_limits"] --> nsystems_learning_budget_budget_manager_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_budget_budget_manager_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_budget_budget_manager_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningBudgetManager.estimate_ram_usage` L26 -> `RSSMemoryEstimator.get_rss_bytes` [CALL/LIVE_WIRED]
1. `LearningBudgetManager.estimate_ram_usage` L30 -> `RecursiveMemoryEstimator.estimate_size` [CALL/LIVE_WIRED]
1. `LearningBudgetManager.check_limits` L36 -> `LearningBudgetManager.estimate_ram_usage` [CALL/LIVE_WIRED]
1. `LearningBudgetManager.check_limits` L41 -> `LearningBudgetManager.clear_caches_if_needed` [CALL/CONDITIONAL]

Error path: 2 handler(s) degrade silently (line 58)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Manages resource and execution latency parameters. Implements degradation transitions: NORMAL -> WARNING -> SIMPLIFIED -> DEGRADED -> RECOVERY.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at systems/learning/budget/budget_manager.py:58 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at systems/learning/budget/budget_manager.py:58 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SILENT_EXCEPT_PASS(x1 @ 58); BROAD_EXCEPT(x1 @ 58).
- Dead callables in this file: `LearningBudgetManager.state` L18, `LearningBudgetManager.register_cleanup_callback` L21, `LearningBudgetManager.check_limits` L32.
- 1 conditional wire(s) fire only under feature/config guards: LearningBudgetManager.clear_caches_if_needed.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/budget/estimator.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/budget/estimator.py:1-39` (verified length 39 lines, 1456 bytes).
- Classes: `RecursiveMemoryEstimator` L6-37 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nRecursiveMemoryEstimator["RecursiveMemoryEstimator (L6-37)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Traverses object references recursively to estimate heap usage. Ensures visited object tracking to avoid infinite reference recursion loops.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `RecursiveMemoryEstimator._estimate` L17.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `systems/learning/config.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/config.py:1-41` (verified length 41 lines, 1265 bytes).
- Classes: `LearningConfig` L5-41 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/config_builder.py` x2 (e.g. `LearningConfig`); `systems/learning/factory.py` x1 (e.g. `LearningConfig`).

Outgoing callees/channels: `CALL deep_freeze` x1.

Evidence lines: `systems/learning/config.py:41 -> systems/learning/models.py:deep_freeze`.

```mermaid
flowchart LR
  nLearningConfig["LearningConfig (L5-41)"]
  nLearningConfig___post_init__ -->|"deep_freeze"| t_ndeep_freezedeep_freeze["deep_freeze @systems/learning/models.py"]
  i_nLearningConfigBuilder___init__systems_learning_config_builde["LearningConfigBuilder.__init__"] --> nsystems_learning_config_py
  i_nLearningConfigBuilder_buildsystems_learning_config_builder_p["LearningConfigBuilder.build"] --> nsystems_learning_config_py
  i_nLearningFactory_create_systemsystems_learning_factory_py_116["LearningFactory.create_system"] --> nsystems_learning_config_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningConfig.__post_init__` L41 -> `deep_freeze` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Immutable defaults and parameter schemas for the Learning System.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/learning/config_builder.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/config_builder.py:1-57` (verified length 57 lines, 2729 bytes).
- Classes: `LearningConfigBuilder` L4-57 (bases: object, 2 methods).
- Owned state: instance attributes `LearningConfigBuilder.latency_budget_ms` L10, `LearningConfigBuilder.latency_hard_limit_ms` L11, `LearningConfigBuilder.ram_budget_mb` L12, `LearningConfigBuilder.ram_hard_limit_mb` L13, `LearningConfigBuilder.queue_budget_limit` L14, `LearningConfigBuilder.history_limit` L15, `LearningConfigBuilder.statistics_window` L17, `LearningConfigBuilder.telemetry_window` L18, `LearningConfigBuilder.metrics_window` L19, `LearningConfigBuilder.proposal_window` L20, `LearningConfigBuilder.learning_rate` L22, `LearningConfigBuilder.discount_factor` L23 (+8 more)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 2.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/config_loader.py` x3 (e.g. `LearningConfigBuilder.__init__`).

Outgoing callees/channels: `CALL LearningConfig` x2.

Evidence lines: `systems/learning/config_builder.py:9 -> systems/learning/config.py:LearningConfig`, `systems/learning/config_builder.py:36 -> systems/learning/config.py:LearningConfig`.

```mermaid
flowchart LR
  nLearningConfigBuilder["LearningConfigBuilder (L4-57)"]
  nLearningConfigBuilder___init__ -->|"LearningConfig"| t_nLearningConfigLearningConfig["LearningConfig @systems/learning/config.py"]
  nLearningConfigBuilder_build -->|"LearningConfig"| t_nLearningConfigLearningConfig["LearningConfig @systems/learning/config.py"]
  i_nLearningConfigLoader_resolve_configsystems_learning_config_l["LearningConfigLoader.resolve_config"] --> nsystems_learning_config_builder_py
  i_nLearningConfigLoader_resolve_configsystems_learning_config_l["LearningConfigLoader.resolve_config"] --> nsystems_learning_config_builder_py
  i_nLearningConfigLoader_resolve_configsystems_learning_config_l["LearningConfigLoader.resolve_config"] --> nsystems_learning_config_builder_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningConfigBuilder.__init__` L9 -> `LearningConfig` [CALL/LIVE_WIRED]
1. `LearningConfigBuilder.build` L36 -> `LearningConfig` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Mutable builder for creating immutable LearningConfig instances.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 2 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/learning/config_loader.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/config_loader.py:1-45` (verified length 45 lines, 1654 bytes).
- Classes: `LearningConfigLoader` L6-45 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 3.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL LearningConfigBuilder.__init__` x1; `CALL LearningConfigBuilder` x1; `CALL LearningConfigBuilder.build` x1.

Evidence lines: `systems/learning/config_loader.py:27 -> systems/learning/config_builder.py:LearningConfigBuilder.__init__`, `systems/learning/config_loader.py:27 -> systems/learning/config_builder.py:LearningConfigBuilder`, `systems/learning/config_loader.py:45 -> systems/learning/config_builder.py:LearningConfigBuilder.build`.

```mermaid
flowchart LR
  nLearningConfigLoader["LearningConfigLoader (L6-45)"]
  nLearningConfigLoader_resolve_config -->|"__init__"| t_nLearningConfigBuilderLearningConfigBuilder___init__["LearningConfigBuilder.__init__ @systems/learning/config_builder.py"]
  nLearningConfigLoader_resolve_config -->|"LearningConfigBuilder"| t_nLearningConfigBuilderLearningConfigBuilder["LearningConfigBuilder @systems/learning/config_builder.py"]
  nLearningConfigLoader_resolve_config -->|"build"| t_nLearningConfigBuilderLearningConfigBuilder_build["LearningConfigBuilder.build @systems/learning/config_builder.py"]
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningConfigLoader.resolve_config` L27 -> `LearningConfigBuilder.__init__` [CALL/LIVE_WIRED]
1. `LearningConfigLoader.resolve_config` L27 -> `LearningConfigBuilder` [CALL/LIVE_WIRED]
1. `LearningConfigLoader.resolve_config` L45 -> `LearningConfigBuilder.build` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Implements the configuration hierarchy resolution: Level 1: Default (Immutable Defaults built-in) Level 2: File (Configurations loaded from runtime config files) Level 3: Runtime (System-wide active s*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 3 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningConfigLoader.resolve_config` L17.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/context.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/context.py:1-8` (verified length 8 lines, 155 bytes).
- Classes: `ExecutionMode` L3-8 (bases: Enum, 0 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nExecutionMode["ExecutionMode (L3-8)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Execution mode context for the Learning System pipeline.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/learning/dream_consolidation.py`

### Q1. WHAT IS IT?

Module docstring: *DreamConsolidationEngine — Brain's REM Sleep Knowledge Consolidation.  WHY NEEDED (Dream Consolidation vs Executive):   Executive = Per-cycle decision maker (runs every 100ms–1s while awake)   DreamCo*

- Path: `systems/learning/dream_consolidation.py:1-341` (verified length 341 lines, 16297 bytes).
- Classes: `DreamConsolidationEngine` L45-341 (bases: object, 11 methods).
- Owned state: instance attributes `DreamConsolidationEngine._evidence_store` L73, `DreamConsolidationEngine._goal_store` L74, `DreamConsolidationEngine._ltm_system` L75, `DreamConsolidationEngine._metacognition` L76, `DreamConsolidationEngine._causal_engine` L77, `DreamConsolidationEngine._stale_threshold_days` L78, `DreamConsolidationEngine._archive_threshold_days` L79, `DreamConsolidationEngine._run_count` L80, `DreamConsolidationEngine._faults` L81
- Concurrency evidence: none detected
- In-edges: 15, out-edges: 15.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/dream_consolidation.py` x12 (e.g. `DreamConsolidationEngine._consolidate_proposals`); `systems/executive/executive.py` x3 (e.g. `DreamConsolidationEngine.__init__`).

Outgoing callees/channels: `CALL DreamConsolidationEngine._record_fault` x6; `CALL DreamConsolidationEngine._consolidate_proposals` x1; `CALL DreamConsolidationEngine._prune_stale` x1; `CALL DreamConsolidationEngine._archive_goals` x1; `CALL DreamConsolidationEngine._end_metacognition_session` x1; `CALL DreamConsolidationEngine._decay_causal_links` x1; `CALL DreamConsolidationEngine._promote_to_ltm` x1; `CALL ConceptNode` x1; `CALL TruthMetadata` x1; `CALL CycleLearningResult` x1.

Evidence lines: `systems/learning/dream_consolidation.py:135 -> systems/learning/dream_consolidation.py:DreamConsolidationEngine._consolidate_proposals`, `systems/learning/dream_consolidation.py:138 -> systems/learning/dream_consolidation.py:DreamConsolidationEngine._prune_stale`, `systems/learning/dream_consolidation.py:141 -> systems/learning/dream_consolidation.py:DreamConsolidationEngine._archive_goals`, `systems/learning/dream_consolidation.py:144 -> systems/learning/dream_consolidation.py:DreamConsolidationEngine._end_metacognition_session`, `systems/learning/dream_consolidation.py:147 -> systems/learning/dream_consolidation.py:DreamConsolidationEngine._decay_causal_links`, `systems/learning/dream_consolidation.py:180 -> systems/learning/dream_consolidation.py:DreamConsolidationEngine._record_fault`, `systems/learning/dream_consolidation.py:196 -> systems/learning/dream_consolidation.py:DreamConsolidationEngine._promote_to_ltm`, `systems/learning/dream_consolidation.py:211 -> systems/learning/dream_consolidation.py:DreamConsolidationEngine._record_fault`.

```mermaid
flowchart LR
  nDreamConsolidationEngine["DreamConsolidationEngine (L45-341)"]
  nDreamConsolidationEngine_run_dream_consolidation -->|"_consolidate_proposals"| t_nDreamConsolidationEngineDreamConsolidationEngine__consolidat["DreamConsolidationEngine._consolidate_proposals @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine_run_dream_consolidation -->|"_prune_stale"| t_nDreamConsolidationEngineDreamConsolidationEngine__prune_stal["DreamConsolidationEngine._prune_stale @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine_run_dream_consolidation -->|"_archive_goals"| t_nDreamConsolidationEngineDreamConsolidationEngine__archive_go["DreamConsolidationEngine._archive_goals @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine_run_dream_consolidation -->|"_end_metacognition_session"| t_nDreamConsolidationEngineDreamConsolidationEngine__end_metaco["DreamConsolidationEngine._end_metacognition_session @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine_run_dream_consolidation -->|"_decay_causal_links"| t_nDreamConsolidationEngineDreamConsolidationEngine__decay_caus["DreamConsolidationEngine._decay_causal_links @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine__consolidate_proposals -.->|"_record_fault"| t_nDreamConsolidationEngineDreamConsolidationEngine__record_fau["DreamConsolidationEngine._record_fault @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine__consolidate_proposals -.->|"_promote_to_ltm"| t_nDreamConsolidationEngineDreamConsolidationEngine__promote_to["DreamConsolidationEngine._promote_to_ltm @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine__promote_to_ltm -->|"ConceptNode"| t_nConceptNodeConceptNode["ConceptNode @models/knowledge_rep.py"]
  nDreamConsolidationEngine__promote_to_ltm -->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nDreamConsolidationEngine__promote_to_ltm -->|"CycleLearningResult"| t_nCycleLearningResultCycleLearningResult["CycleLearningResult @models/cycle_models.py"]
  nDreamConsolidationEngine__prune_stale -.->|"_record_fault"| t_nDreamConsolidationEngineDreamConsolidationEngine__record_fau["DreamConsolidationEngine._record_fault @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine__archive_goals -.->|"_record_fault"| t_nDreamConsolidationEngineDreamConsolidationEngine__record_fau["DreamConsolidationEngine._record_fault @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine__end_metacognition_session -.->|"_record_fault"| t_nDreamConsolidationEngineDreamConsolidationEngine__record_fau["DreamConsolidationEngine._record_fault @systems/learning/dream_consolidation.py"]
  nDreamConsolidationEngine__decay_causal_links -.->|"_record_fault"| t_nDreamConsolidationEngineDreamConsolidationEngine__record_fau["DreamConsolidationEngine._record_fault @systems/learning/dream_consolidation.py"]
  i_nExecutive_execute_maintenance_sleep_cyclesystems_executive_e["Executive.execute_maintenance_sleep_cycle"] --> nsystems_learning_dream_consolidation_py
  i_nExecutive_execute_maintenance_sleep_cyclesystems_executive_e["Executive.execute_maintenance_sleep_cycle"] --> nsystems_learning_dream_consolidation_py
  i_nExecutive_execute_maintenance_sleep_cyclesystems_executive_e["Executive.execute_maintenance_sleep_cycle"] --> nsystems_learning_dream_consolidation_py
  i_nDreamConsolidationEngine_run_dream_consolidationsystems_lear["DreamConsolidationEngine.run_dream_consolidation"] --> nsystems_learning_dream_consolidation_py
  i_nDreamConsolidationEngine_run_dream_consolidationsystems_lear["DreamConsolidationEngine.run_dream_consolidation"] --> nsystems_learning_dream_consolidation_py
  i_nDreamConsolidationEngine_run_dream_consolidationsystems_lear["DreamConsolidationEngine.run_dream_consolidation"] --> nsystems_learning_dream_consolidation_py
  i_nDreamConsolidationEngine_run_dream_consolidationsystems_lear["DreamConsolidationEngine.run_dream_consolidation"] --> nsystems_learning_dream_consolidation_py
  i_nDreamConsolidationEngine_run_dream_consolidationsystems_lear["DreamConsolidationEngine.run_dream_consolidation"] --> nsystems_learning_dream_consolidation_py
  i_nDreamConsolidationEngine__consolidate_proposalssystems_learn["DreamConsolidationEngine._consolidate_proposals"] --> nsystems_learning_dream_consolidation_py
  i_nDreamConsolidationEngine__consolidate_proposalssystems_learn["DreamConsolidationEngine._consolidate_proposals"] --> nsystems_learning_dream_consolidation_py
  i_nDreamConsolidationEngine__consolidate_proposalssystems_learn["DreamConsolidationEngine._consolidate_proposals"] --> nsystems_learning_dream_consolidation_py
  i_nDreamConsolidationEngine__prune_stalesystems_learning_dream_["DreamConsolidationEngine._prune_stale"] --> nsystems_learning_dream_consolidation_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DreamConsolidationEngine.run_dream_consolidation` L135 -> `DreamConsolidationEngine._consolidate_proposals` [CALL/LIVE_WIRED]
1. `DreamConsolidationEngine.run_dream_consolidation` L138 -> `DreamConsolidationEngine._prune_stale` [CALL/LIVE_WIRED]
1. `DreamConsolidationEngine.run_dream_consolidation` L141 -> `DreamConsolidationEngine._archive_goals` [CALL/LIVE_WIRED]
1. `DreamConsolidationEngine.run_dream_consolidation` L144 -> `DreamConsolidationEngine._end_metacognition_session` [CALL/LIVE_WIRED]
1. `DreamConsolidationEngine.run_dream_consolidation` L147 -> `DreamConsolidationEngine._decay_causal_links` [CALL/LIVE_WIRED]
1. `DreamConsolidationEngine._consolidate_proposals` L180 -> `DreamConsolidationEngine._record_fault` [CALL/CONDITIONAL]
1. `DreamConsolidationEngine._consolidate_proposals` L196 -> `DreamConsolidationEngine._promote_to_ltm` [CALL/CONDITIONAL]
1. `DreamConsolidationEngine._consolidate_proposals` L211 -> `DreamConsolidationEngine._record_fault` [CALL/CONDITIONAL]
1. `DreamConsolidationEngine._promote_to_ltm` L235 -> `ConceptNode` [CALL/LIVE_WIRED]
1. `DreamConsolidationEngine._promote_to_ltm` L237 -> `TruthMetadata` [CALL/LIVE_WIRED]
1. `DreamConsolidationEngine._promote_to_ltm` L248 -> `CycleLearningResult` [CALL/LIVE_WIRED]
1. `DreamConsolidationEngine._prune_stale` L273 -> `DreamConsolidationEngine._record_fault` [CALL/CONDITIONAL]
1. `DreamConsolidationEngine._archive_goals` L295 -> `DreamConsolidationEngine._record_fault` [CALL/CONDITIONAL]
1. `DreamConsolidationEngine._end_metacognition_session` L315 -> `DreamConsolidationEngine._record_fault` [CALL/CONDITIONAL]

Error path: 6 handler(s) degrade silently (lines 178, 208, 271, 293, 313, 334)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *DreamConsolidationEngine — Brain's REM Sleep Knowledge Consolidation.  WHY NEEDED (Dream Consolidation vs Executive):   Executive = Per-cycle decision maker (runs every 100ms–1s while awake)   DreamCo*.
- [INFERRED] Class-level contract: *Batch knowledge consolidation engine for the Brain's sleep cycle.  Called from: Executive.execute_maintenance_sleep_cycle() → DREAM_SLEEP stage NOT called per cognitive cycle — only during sleep/maint*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] Its 6 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 15 verified out-edge(s) and 15 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at systems/learning/dream_consolidation.py:178, 208, 271, 293, 313, 334 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 178,208,271,293,313,334).
- Dead callables in this file: `DreamConsolidationEngine.get_faults` L95, `DreamConsolidationEngine.get_stats` L340.
- 7 conditional wire(s) fire only under feature/config guards: DreamConsolidationEngine._record_fault, DreamConsolidationEngine._promote_to_ltm, DreamConsolidationEngine._record_fault, DreamConsolidationEngine._record_fault, DreamConsolidationEngine._record_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/exceptions.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/exceptions.py:1-15` (verified length 15 lines, 563 bytes).
- Classes: `LearningErrorBase` L1-3 (bases: Exception, 0 methods); `BudgetExceededError` L5-7 (bases: LearningErrorBase, 0 methods); `InvalidLifecycleTransition` L9-11 (bases: LearningErrorBase, 0 methods); `ValidationError` L13-15 (bases: LearningErrorBase, 0 methods).
- Owned state: module-level definitions only (4 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 14, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/validation/validators.py` x10 (e.g. `ValidationError`); `systems/learning/system.py` x4 (e.g. `InvalidLifecycleTransition`).

```mermaid
flowchart LR
  nLearningErrorBase["LearningErrorBase (L1-3)"]
  nBudgetExceededError["BudgetExceededError (L5-7)"]
  nInvalidLifecycleTransition["InvalidLifecycleTransition (L9-11)"]
  nValidationError["ValidationError (L13-15)"]
  i_nLearningSystem_initializesystems_learning_system_py_150____s["LearningSystem.initialize"] --> nsystems_learning_exceptions_py
  i_nLearningSystem_learnsystems_learning_system_py_276____system["LearningSystem.learn"] --> nsystems_learning_exceptions_py
  i_nLearningSystem_learnsystems_learning_system_py_298____system["LearningSystem.learn"] --> nsystems_learning_exceptions_py
  i_nLearningSystem_replay_by_cyclesystems_learning_system_py_459["LearningSystem.replay_by_cycle"] --> nsystems_learning_exceptions_py
  i_nLearningInputValidator_validatesystems_learning_validation_v["LearningInputValidator.validate"] --> nsystems_learning_exceptions_py
  i_nLearningInputValidator_validatesystems_learning_validation_v["LearningInputValidator.validate"] --> nsystems_learning_exceptions_py
  i_nLearningInputValidator_validatesystems_learning_validation_v["LearningInputValidator.validate"] --> nsystems_learning_exceptions_py
  i_nLearningInputValidator_validate_proposalsystems_learning_val["LearningInputValidator.validate_proposal"] --> nsystems_learning_exceptions_py
  i_nLearningInputValidator_validate_proposalsystems_learning_val["LearningInputValidator.validate_proposal"] --> nsystems_learning_exceptions_py
  i_nLearningInputValidator_validate_proposalsystems_learning_val["LearningInputValidator.validate_proposal"] --> nsystems_learning_exceptions_py
  i_nLearningInputValidator_validate_proposalsystems_learning_val["LearningInputValidator.validate_proposal"] --> nsystems_learning_exceptions_py
  i_nLearningInputValidator_validate_proposalsystems_learning_val["LearningInputValidator.validate_proposal"] --> nsystems_learning_exceptions_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Base exception for all Phase 10 Learning System failures.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 14 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/learning/executors.py`

### Q1. WHAT IS IT?

Module docstring: *Learning Executors — Production-grade task execution backends. ParallelExecutor: Python ThreadPoolExecutor (I/O-bound tasks). DistributedExecutor: MultiProcess-based (CPU-bound / cross-core distributi*

- Path: `systems/learning/executors.py:1-214` (verified length 214 lines, 9367 bytes).
- Classes: `ILearningExecutor` L18-40 (bases: ABC, 4 methods); `SequentialExecutor` L43-60 (bases: ILearningExecutor, 1 methods); `ParallelExecutor` L63-91 (bases: ILearningExecutor, 2 methods); `DistributedExecutor` L93-130 (bases: ILearningExecutor, 2 methods); `GPUExecutor` L133-213 (bases: ILearningExecutor, 5 methods).
- Owned state: instance attributes `ILearningExecutor._faults` L20, `ParallelExecutor.max_workers` L72, `DistributedExecutor.max_workers` L102, `GPUExecutor.max_workers` L142, `GPUExecutor._cuda_available` L143
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/executors.py` x4 (e.g. `ParallelExecutor.__init__`); `systems/value/evaluation/executor.py` x2 (e.g. `ParallelExecutor.__init__`); `systems/learning/factory.py` x1 (e.g. `SequentialExecutor`).

Outgoing callees/channels: `CALL ParallelExecutor.__init__` x2; `CALL GPUExecutor._probe_cuda` x1; `CALL GPUExecutor._execute_cuda` x1; `CALL GPUExecutor._execute_numpy_vectorised` x1.

Evidence lines: `systems/learning/executors.py:126 -> systems/learning/executors.py:ParallelExecutor.__init__`, `systems/learning/executors.py:143 -> systems/value/evaluation/executor.py:GPUExecutor._probe_cuda`, `systems/learning/executors.py:157 -> systems/learning/executors.py:GPUExecutor._execute_cuda`, `systems/learning/executors.py:158 -> systems/learning/executors.py:GPUExecutor._execute_numpy_vectorised`, `systems/learning/executors.py:209 -> systems/learning/executors.py:ParallelExecutor.__init__`.

```mermaid
flowchart LR
  nILearningExecutor["ILearningExecutor (L18-40)"]
  nSequentialExecutor["SequentialExecutor (L43-60)"]
  nParallelExecutor["ParallelExecutor (L63-91)"]
  nDistributedExecutor["DistributedExecutor (L93-130)"]
  nGPUExecutor["GPUExecutor (L133-213)"]
  nDistributedExecutor_execute -.->|"__init__"| t_nParallelExecutorParallelExecutor___init__["ParallelExecutor.__init__ @systems/learning/executors.py"]
  nGPUExecutor___init__ -->|"_probe_cuda"| t_nGPUExecutorGPUExecutor__probe_cuda["GPUExecutor._probe_cuda @systems/value/evaluation/executor.py"]
  nGPUExecutor_execute -.->|"_execute_cuda"| t_nGPUExecutorGPUExecutor__execute_cuda["GPUExecutor._execute_cuda @systems/learning/executors.py"]
  nGPUExecutor_execute -->|"_execute_numpy_vectorised"| t_nGPUExecutorGPUExecutor__execute_numpy_vectorised["GPUExecutor._execute_numpy_vectorised @systems/learning/executors.py"]
  nGPUExecutor__execute_numpy_vectorised -.->|"__init__"| t_nParallelExecutorParallelExecutor___init__["ParallelExecutor.__init__ @systems/learning/executors.py"]
  i_nDistributedExecutor_executesystems_learning_executors_py_126["DistributedExecutor.execute"] --> nsystems_learning_executors_py
  i_nGPUExecutor_executesystems_learning_executors_py_157____syst["GPUExecutor.execute"] --> nsystems_learning_executors_py
  i_nGPUExecutor_executesystems_learning_executors_py_158____syst["GPUExecutor.execute"] --> nsystems_learning_executors_py
  i_nGPUExecutor__execute_numpy_vectorisedsystems_learning_execut["GPUExecutor._execute_numpy_vectorised"] --> nsystems_learning_executors_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_executors_py
  i_nDistributedExecutor_executesystems_value_evaluation_executor["DistributedExecutor.execute"] --> nsystems_learning_executors_py
  i_nGPUExecutor__run_numpysystems_value_evaluation_executor_py_1["GPUExecutor._run_numpy"] --> nsystems_learning_executors_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `DistributedExecutor.execute` L126 -> `ParallelExecutor.__init__` [CALL/CONDITIONAL]
1. `GPUExecutor.__init__` L143 -> `GPUExecutor._probe_cuda` [CALL/LIVE_WIRED]
1. `GPUExecutor.execute` L157 -> `GPUExecutor._execute_cuda` [CALL/CONDITIONAL]
1. `GPUExecutor.execute` L158 -> `GPUExecutor._execute_numpy_vectorised` [CALL/LIVE_WIRED]
1. `GPUExecutor._execute_numpy_vectorised` L209 -> `ParallelExecutor.__init__` [CALL/CONDITIONAL]

Error path: 7 handler(s) degrade silently (lines 57, 88, 120, 124, 150, 181, 203)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Learning Executors — Production-grade task execution backends. ParallelExecutor: Python ThreadPoolExecutor (I/O-bound tasks). DistributedExecutor: MultiProcess-based (CPU-bound / cross-core distributi*.
- [INFERRED] Class-level contract: *Reference executor: single-threaded, sequential task evaluations. Used when parallelism overhead would exceed task complexity.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 7 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 5 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at systems/learning/executors.py:57, 88, 124, 120, 181, 203 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SWALLOWED_RETURN_DEFAULT x1** at systems/learning/executors.py:150 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 57,88,124,120,181,203); SWALLOWED_RETURN_DEFAULT(x1 @ 150).
- Dead callables in this file: `SequentialExecutor.execute` L48, `DistributedExecutor.execute` L104, `GPUExecutor.execute` L153.
- 3 conditional wire(s) fire only under feature/config guards: ParallelExecutor.__init__, GPUExecutor._execute_cuda, ParallelExecutor.__init__.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/factory.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/factory.py:1-118` (verified length 118 lines, 5666 bytes).
- Classes: `LearningFactory` L5-118 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 53.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/brain_builder.py` x1 (e.g. `LearningFactory.create_system`); `systems/executive/supervisor.py` x1 (e.g. `LearningFactory.create_system`); `systems/language/backup/brain_builder_pre_root_cause_fix.py` x1 (e.g. `LearningFactory.create_system`).

Outgoing callees/channels: `CALL LearningComponentRegistry.register` x11; `CALL LearningComponentRegistry.register_strategy` x4; `CALL LearningComponentRegistry.__init__` x1; `CALL LearningComponentRegistry` x1; `CALL LearningBudgetManager.__init__` x1; `CALL LearningBudgetManager` x1; `CALL LearningStatisticsTracker.__init__` x1; `CALL LearningStatisticsTracker` x1; `CALL LearningMetricsTracker.__init__` x1; `CALL LearningMetricsTracker` x1; `CALL LearningTelemetryTracker.__init__` x1; `CALL LearningTelemetryTracker` x1.

Evidence lines: `systems/learning/factory.py:15 -> systems/learning/registry.py:LearningComponentRegistry.__init__`, `systems/learning/factory.py:15 -> systems/learning/registry.py:LearningComponentRegistry`, `systems/learning/factory.py:19 -> systems/learning/budget/budget_manager.py:LearningBudgetManager.__init__`, `systems/learning/factory.py:19 -> systems/learning/budget/budget_manager.py:LearningBudgetManager`, `systems/learning/factory.py:20 -> systems/learning/registry.py:LearningComponentRegistry.register`, `systems/learning/factory.py:27 -> systems/learning/statistics/statistics.py:LearningStatisticsTracker.__init__`, `systems/learning/factory.py:27 -> systems/learning/statistics/statistics.py:LearningStatisticsTracker`, `systems/learning/factory.py:28 -> systems/learning/metrics/metrics.py:LearningMetricsTracker.__init__`.

```mermaid
flowchart LR
  nLearningFactory["LearningFactory (L5-118)"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nLearningComponentRegistryLearningComponentRegistry___init__["LearningComponentRegistry.__init__ @systems/learning/registry.py"]
  nLearningFactory_create_default_registry -->|"LearningComponentRegistry"| t_nLearningComponentRegistryLearningComponentRegistry["LearningComponentRegistry @systems/learning/registry.py"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nLearningBudgetManagerLearningBudgetManager___init__["LearningBudgetManager.__init__ @systems/learning/budget/budget_manager.py"]
  nLearningFactory_create_default_registry -->|"LearningBudgetManager"| t_nLearningBudgetManagerLearningBudgetManager["LearningBudgetManager @systems/learning/budget/budget_manager.py"]
  nLearningFactory_create_default_registry -->|"register"| t_nLearningComponentRegistryLearningComponentRegistry_register["LearningComponentRegistry.register @systems/learning/registry.py"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nLearningStatisticsTrackerLearningStatisticsTracker___init__["LearningStatisticsTracker.__init__ @systems/learning/statistics/statistics.py"]
  nLearningFactory_create_default_registry -->|"LearningStatisticsTracker"| t_nLearningStatisticsTrackerLearningStatisticsTracker["LearningStatisticsTracker @systems/learning/statistics/statistics.py"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nLearningMetricsTrackerLearningMetricsTracker___init__["LearningMetricsTracker.__init__ @systems/learning/metrics/metrics.py"]
  nLearningFactory_create_default_registry -->|"LearningMetricsTracker"| t_nLearningMetricsTrackerLearningMetricsTracker["LearningMetricsTracker @systems/learning/metrics/metrics.py"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nLearningTelemetryTrackerLearningTelemetryTracker___init__["LearningTelemetryTracker.__init__ @systems/learning/metrics/telemetry.py"]
  nLearningFactory_create_default_registry -->|"LearningTelemetryTracker"| t_nLearningTelemetryTrackerLearningTelemetryTracker["LearningTelemetryTracker @systems/learning/metrics/telemetry.py"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nLearningHealthMonitorLearningHealthMonitor___init__["LearningHealthMonitor.__init__ @systems/learning/health/health_monitor.py"]
  nLearningFactory_create_default_registry -->|"LearningHealthMonitor"| t_nLearningHealthMonitorLearningHealthMonitor["LearningHealthMonitor @systems/learning/health/health_monitor.py"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nLearningHooksRegistryLearningHooksRegistry___init__["LearningHooksRegistry.__init__ @systems/learning/hooks/hooks_registry.py"]
  nLearningFactory_create_default_registry -->|"LearningHooksRegistry"| t_nLearningHooksRegistryLearningHooksRegistry["LearningHooksRegistry @systems/learning/hooks/hooks_registry.py"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nLocalMemoryBackendLocalMemoryBackend___init__["LocalMemoryBackend.__init__ @systems/learning/history/backends.py"]
  nLearningFactory_create_default_registry -->|"LocalMemoryBackend"| t_nLocalMemoryBackendLocalMemoryBackend["LocalMemoryBackend @systems/learning/history/backends.py"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nLearningHistoryTrackerLearningHistoryTracker___init__["LearningHistoryTracker.__init__ @systems/learning/history/history.py"]
  nLearningFactory_create_default_registry -->|"LearningHistoryTracker"| t_nLearningHistoryTrackerLearningHistoryTracker["LearningHistoryTracker @systems/learning/history/history.py"]
  nLearningFactory_create_default_registry -->|"register_strategy"| t_nLearningComponentRegistryLearningComponentRegistry_register_["LearningComponentRegistry.register_strategy @systems/learning/registry.py"]
  nLearningFactory_create_default_registry -->|"SequentialExecutor"| t_nSequentialExecutorSequentialExecutor["SequentialExecutor @systems/learning/executors.py"]
  nLearningFactory_create_default_registry -->|"LearningInputValidator"| t_nLearningInputValidatorLearningInputValidator["LearningInputValidator @systems/learning/validation/validators.py"]
  nLearningFactory_create_default_registry -->|"register_validator"| t_nLearningComponentRegistryLearningComponentRegistry_register_["LearningComponentRegistry.register_validator @systems/learning/registry.py"]
  nLearningFactory_create_default_registry -->|"ExperienceAnalyzer"| t_nExperienceAnalyzerExperienceAnalyzer["ExperienceAnalyzer @systems/learning/analysis/experience.py"]
  nLearningFactory_create_default_registry -->|"PredictionErrorAnalyzer"| t_nPredictionErrorAnalyzerPredictionErrorAnalyzer["PredictionErrorAnalyzer @systems/learning/analysis/prediction_error.py"]
  nLearningFactory_create_default_registry -->|"OutcomeComparator"| t_nOutcomeComparatorOutcomeComparator["OutcomeComparator @systems/learning/analysis/outcome_comparator.py"]
  nLearningFactory_create_default_registry -->|"RewardAnalyzer"| t_nRewardAnalyzerRewardAnalyzer["RewardAnalyzer @systems/learning/analysis/reward_analyzer.py"]
  nLearningFactory_create_default_registry -->|"register_reward_analyzer"| t_nLearningComponentRegistryLearningComponentRegistry_register_["LearningComponentRegistry.register_reward_analyzer @systems/learning/registry.py"]
  nLearningFactory_create_default_registry -->|"PatternExtractor"| t_nPatternExtractorPatternExtractor["PatternExtractor @systems/learning/learning_engines/pattern_extractor.py"]
  nLearningFactory_create_default_registry -->|"SkillLearningEngine"| t_nSkillLearningEngineSkillLearningEngine["SkillLearningEngine @systems/learning/learning_engines/skill_learning.py"]
  nLearningFactory_create_default_registry -->|"__init__"| t_nKnowledgeLearningEngineKnowledgeLearningEngine___init__["KnowledgeLearningEngine.__init__ @systems/learning/learning_engines/knowledge_learning.py"]
  nLearningFactory_create_default_registry -->|"KnowledgeLearningEngine"| t_nKnowledgeLearningEngineKnowledgeLearningEngine["KnowledgeLearningEngine @systems/learning/learning_engines/knowledge_learning.py"]
  nLearningFactory_create_default_registry -->|"PolicyLearningEngine"| t_nPolicyLearningEnginePolicyLearningEngine["PolicyLearningEngine @systems/learning/learning_engines/policy_learning.py"]
  nLearningFactory_create_default_registry -->|"LearningProposalGenerator"| t_nLearningProposalGeneratorLearningProposalGenerator["LearningProposalGenerator @systems/learning/proposals/proposal_generator.py"]
  nLearningFactory_create_default_registry -->|"register_pattern_extractor"| t_nLearningComponentRegistryLearningComponentRegistry_register_["LearningComponentRegistry.register_pattern_extractor @systems/learning/registry.py"]
  nLearningFactory_create_default_registry -->|"register_proposal_generator"| t_nLearningComponentRegistryLearningComponentRegistry_register_["LearningComponentRegistry.register_proposal_generator @systems/learning/registry.py"]
  nLearningFactory_create_default_registry -->|"freeze"| t_nLearningComponentRegistryLearningComponentRegistry_freeze["LearningComponentRegistry.freeze @systems/learning/registry.py"]
  nLearningFactory_create_system -->|"LearningConfig"| t_nLearningConfigLearningConfig["LearningConfig @systems/learning/config.py"]
  nLearningFactory_create_system -->|"__init__"| t_nLearningSystemLearningSystem___init__["LearningSystem.__init__ @systems/learning/system.py"]
  nLearningFactory_create_system -->|"LearningSystem"| t_nLearningSystemLearningSystem["LearningSystem @systems/learning/system.py"]
  i_nSubsystemResolver_get_learning_systemsystems_brain_builder_p["SubsystemResolver.get_learning_system"] --> nsystems_learning_factory_py
  i_nLifecycleSupervisor__create_subsystem_instancesystems_execut["LifecycleSupervisor._create_subsystem_instance"] --> nsystems_learning_factory_py
  i_nSubsystemResolver_get_learning_systemsystems_language_backup["SubsystemResolver.get_learning_system"] --> nsystems_learning_factory_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningFactory.create_default_registry` L15 -> `LearningComponentRegistry.__init__` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L15 -> `LearningComponentRegistry` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L19 -> `LearningBudgetManager.__init__` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L19 -> `LearningBudgetManager` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L20 -> `LearningComponentRegistry.register` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L27 -> `LearningStatisticsTracker.__init__` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L27 -> `LearningStatisticsTracker` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L28 -> `LearningMetricsTracker.__init__` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L28 -> `LearningMetricsTracker` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L29 -> `LearningTelemetryTracker.__init__` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L29 -> `LearningTelemetryTracker` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L31 -> `LearningComponentRegistry.register` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L32 -> `LearningComponentRegistry.register` [CALL/LIVE_WIRED]
1. `LearningFactory.create_default_registry` L33 -> `LearningComponentRegistry.register` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Dependency Injection assembler for the Phase 10 Learning System. Builds registries, resolves components, freezes them, and wires up orchestrators.*.
- [INFERRED] The file is a systems module wired through 22 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 53 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningFactory.create_default_registry` L11.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/health/health_monitor.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/health/health_monitor.py:1-63` (verified length 63 lines, 2259 bytes).
- Classes: `LearningHealthMonitor` L4-63 (bases: object, 2 methods).
- Owned state: instance attributes `LearningHealthMonitor.budget_manager` L10, `LearningHealthMonitor.stats_tracker` L11
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x2 (e.g. `LearningHealthMonitor.__init__`).

Outgoing callees/channels: `CALL ILearningStatistics.get_summary` x1.

Evidence lines: `systems/learning/health/health_monitor.py:26 -> systems/learning/interfaces.py:ILearningStatistics.get_summary`.

```mermaid
flowchart LR
  nLearningHealthMonitor["LearningHealthMonitor (L4-63)"]
  nLearningHealthMonitor_compile_health -->|"get_summary"| t_nILearningStatisticsILearningStatistics_get_summary["ILearningStatistics.get_summary @systems/learning/interfaces.py"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_health_health_monitor_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_health_health_monitor_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningHealthMonitor.compile_health` L26 -> `ILearningStatistics.get_summary` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 31)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Subsystem-standard health reporter. Reports Subsystem -> Lifecycle -> Resources -> Latency -> Diagnostics -> Versions -> Freeze Status -> Capabilities.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **DEFAULT_ZERO x1** at systems/learning/health/health_monitor.py:48 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **BROAD_EXCEPT x1** at systems/learning/health/health_monitor.py:31 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x1 @ 48); BROAD_EXCEPT(x1 @ 31).
- Dead callables in this file: `LearningHealthMonitor.compile_health` L13.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/history/backends.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/history/backends.py:1-270` (verified length 270 lines, 10419 bytes).
- Classes: `LocalMemoryBackend` L16-53 (bases: ILearningHistoryBackend, 6 methods); `SQLiteBackend` L56-211 (bases: ILearningHistoryBackend, 12 methods); `EventBusBackend` L213-242 (bases: ILearningHistoryBackend, 5 methods); `CloudBackend` L244-270 (bases: ILearningHistoryBackend, 5 methods).
- Owned state: instance attributes `LocalMemoryBackend._lock` L21, `LocalMemoryBackend._buffer` L22, `LocalMemoryBackend._inputs` L23, `SQLiteBackend._database_path` L62, `SQLiteBackend._limit` L63, `SQLiteBackend._lock` L64, `SQLiteBackend._conn` L65, `SQLiteBackend._corrupt_rows_count` L66, `SQLiteBackend._faults` L67, `EventBusBackend._lock` L218, `EventBusBackend.event_bus` L219, `EventBusBackend._history` L220 (+4 more); SQLite handles ['self._conn = sqlite3.connect(self._database_path, check_same_thread=False)']
- Concurrency evidence: none detected
- In-edges: 12, out-edges: 24.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/history/backends.py` x8 (e.g. `SQLiteBackend._init_db`); `systems/learning/factory.py` x2 (e.g. `LocalMemoryBackend.__init__`); `systems/value/factory.py` x1 (e.g. `LocalMemoryBackend.__init__`); `systems/value/history/history.py` x1 (e.g. `LocalMemoryBackend.__init__`).

Outgoing callees/channels: `DB_WRITE sqlite3.Cursor.execute` x5; `CALL SQLiteBackend._record_fault` x4; `CALL SQLiteBackend._transaction` x3; `DB_READ sqlite3.Cursor.execute` x3; `CALL LearningDeserializer.deserialize_result` x2; `DB_CONNECT sqlite3.connect` x1; `CALL SQLiteBackend._init_db` x1; `DB_COMMIT sqlite3.Connection.commit` x1; `CALL LearningSerializer.serialize_result` x1; `CALL to_dict` x1; `CALL LearningDeserializer.deserialize_input` x1; `EVENT_BUS_PUBLISH EventBus.publish` x1.

Evidence lines: `systems/learning/history/backends.py:65 -> external:sqlite3.connect`, `systems/learning/history/backends.py:68 -> systems/learning/history/backends.py:SQLiteBackend._init_db`, `systems/learning/history/backends.py:99 -> external:sqlite3.Connection.commit`, `systems/learning/history/backends.py:108 -> systems/learning/history/backends.py:SQLiteBackend._transaction`, `systems/learning/history/backends.py:109 -> external:sqlite3.Cursor.execute`, `systems/learning/history/backends.py:119 -> external:sqlite3.Cursor.execute`, `systems/learning/history/backends.py:124 -> systems/learning/history/backends.py:SQLiteBackend._transaction`, `systems/learning/history/backends.py:125 -> systems/learning/serialization/serializer.py:LearningSerializer.serialize_result`.

Event publications: `learning_cycle_completed` L229.

```mermaid
flowchart LR
  nLocalMemoryBackend["LocalMemoryBackend (L16-53)"]
  nSQLiteBackend["SQLiteBackend (L56-211)"]
  nEventBusBackend["EventBusBackend (L213-242)"]
  nCloudBackend["CloudBackend (L244-270)"]
  nSQLiteBackend___init__ -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nSQLiteBackend___init__ -->|"_init_db"| t_nSQLiteBackendSQLiteBackend__init_db["SQLiteBackend._init_db @systems/learning/history/backends.py"]
  nSQLiteBackend__transaction -.->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nSQLiteBackend__init_db -->|"_transaction"| t_nSQLiteBackendSQLiteBackend__transaction["SQLiteBackend._transaction @systems/learning/history/backends.py"]
  nSQLiteBackend__init_db -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteBackend_append -->|"_transaction"| t_nSQLiteBackendSQLiteBackend__transaction["SQLiteBackend._transaction @systems/learning/history/backends.py"]
  nSQLiteBackend_append -->|"serialize_result"| t_nLearningSerializerLearningSerializer_serialize_result["LearningSerializer.serialize_result @systems/learning/serialization/serializer.py"]
  nSQLiteBackend_append -->|"to_dict"| t_nto_dictto_dict["to_dict @systems/learning/serialization/serializer.py"]
  nSQLiteBackend_append -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteBackend_fetch_latest -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteBackend_fetch_latest -.->|"deserialize_result"| t_nLearningDeserializerLearningDeserializer_deserialize_result["LearningDeserializer.deserialize_result @systems/learning/serialization/deserializer.py"]
  nSQLiteBackend_fetch_latest -.->|"_record_fault"| t_nSQLiteBackendSQLiteBackend__record_fault["SQLiteBackend._record_fault @systems/learning/history/backends.py"]
  nSQLiteBackend_clear -->|"_transaction"| t_nSQLiteBackendSQLiteBackend__transaction["SQLiteBackend._transaction @systems/learning/history/backends.py"]
  nSQLiteBackend_clear -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteBackend_close -.->|"_record_fault"| t_nSQLiteBackendSQLiteBackend__record_fault["SQLiteBackend._record_fault @systems/learning/history/backends.py"]
  nSQLiteBackend_fetch_by_cycle -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteBackend_fetch_by_cycle -.->|"deserialize_result"| t_nLearningDeserializerLearningDeserializer_deserialize_result["LearningDeserializer.deserialize_result @systems/learning/serialization/deserializer.py"]
  nSQLiteBackend_fetch_by_cycle -.->|"_record_fault"| t_nSQLiteBackendSQLiteBackend__record_fault["SQLiteBackend._record_fault @systems/learning/history/backends.py"]
  nSQLiteBackend_fetch_input_by_cycle -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nSQLiteBackend_fetch_input_by_cycle -.->|"deserialize_input"| t_nLearningDeserializerLearningDeserializer_deserialize_input["LearningDeserializer.deserialize_input @systems/learning/serialization/deserializer.py"]
  nSQLiteBackend_fetch_input_by_cycle -.->|"_record_fault"| t_nSQLiteBackendSQLiteBackend__record_fault["SQLiteBackend._record_fault @systems/learning/history/backends.py"]
  nEventBusBackend_append -->|"EVENT_BUS_PUBLISH"| t_nEventBusEventBus_publish[["EventBus.publish"]]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_history_backends_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_history_backends_py
  i_nSQLiteBackend___init__systems_learning_history_backends_py_6["SQLiteBackend.__init__"] --> nsystems_learning_history_backends_py
  i_nSQLiteBackend__init_dbsystems_learning_history_backends_py_1["SQLiteBackend._init_db"] --> nsystems_learning_history_backends_py
  i_nSQLiteBackend_appendsystems_learning_history_backends_py_124["SQLiteBackend.append"] --> nsystems_learning_history_backends_py
  i_nSQLiteBackend_fetch_latestsystems_learning_history_backends_["SQLiteBackend.fetch_latest"] --> nsystems_learning_history_backends_py
  i_nSQLiteBackend_clearsystems_learning_history_backends_py_164_["SQLiteBackend.clear"] --> nsystems_learning_history_backends_py
  i_nSQLiteBackend_closesystems_learning_history_backends_py_173_["SQLiteBackend.close"] --> nsystems_learning_history_backends_py
  i_nSQLiteBackend_fetch_by_cyclesystems_learning_history_backend["SQLiteBackend.fetch_by_cycle"] --> nsystems_learning_history_backends_py
  i_nSQLiteBackend_fetch_input_by_cyclesystems_learning_history_b["SQLiteBackend.fetch_input_by_cycle"] --> nsystems_learning_history_backends_py
  i_nValueFactory_create_default_registrysystems_value_factory_py["ValueFactory.create_default_registry"] --> nsystems_learning_history_backends_py
  i_nValueHistoryTracker___init__systems_value_history_history_py["ValueHistoryTracker.__init__"] --> nsystems_learning_history_backends_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `SQLiteBackend.__init__` L65 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `SQLiteBackend.__init__` L68 -> `SQLiteBackend._init_db` [CALL/LIVE_WIRED]
1. `SQLiteBackend._transaction` L99 -> `sqlite3.Connection.commit` [DB_COMMIT/CONDITIONAL]
1. `SQLiteBackend._init_db` L108 -> `SQLiteBackend._transaction` [CALL/LIVE_WIRED]
1. `SQLiteBackend._init_db` L109 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteBackend._init_db` L119 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteBackend.append` L124 -> `SQLiteBackend._transaction` [CALL/LIVE_WIRED]
1. `SQLiteBackend.append` L125 -> `LearningSerializer.serialize_result` [CALL/LIVE_WIRED]
1. `SQLiteBackend.append` L130 -> `to_dict` [CALL/LIVE_WIRED]
1. `SQLiteBackend.append` L132 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteBackend.append` L137 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `SQLiteBackend.fetch_latest` L148 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `SQLiteBackend.fetch_latest` L155 -> `LearningDeserializer.deserialize_result` [CALL/CONDITIONAL]
1. `SQLiteBackend.fetch_latest` L159 -> `SQLiteBackend._record_fault` [CALL/CONDITIONAL]

Error path: 10 handler(s) degrade silently (lines 100, 103, 120, 156, 171, 187, 206)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *In-memory fixed-size history log backend.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] Its 10 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 24 verified out-edge(s) and 12 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x6** at systems/learning/history/backends.py:100, 103, 156, 171, 187, 206 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x2** at systems/learning/history/backends.py:103, 120 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **SWALLOWED_RETURN_DEFAULT x2** at systems/learning/history/backends.py:187, 206 — returns a constant from the handler, inventing a value Reality never supplied (01 §3.3, Law 18) (Law 18 / 01 §3.3 (UNKNOWN must stay UNKNOWN))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x6 @ 100,103,156,171,187,206); SILENT_EXCEPT_PASS(x2 @ 103,120); SWALLOWED_RETURN_DEFAULT(x2 @ 187,206); SQLITE_HANDLE(x1 @ 65).
- Dead callables in this file: `LocalMemoryBackend.append` L25, `LocalMemoryBackend.fetch_latest` L34, `LocalMemoryBackend.clear` L39, `LocalMemoryBackend.fetch_input_by_cycle` L44, `LocalMemoryBackend.fetch_by_cycle` L48, `SQLiteBackend.get_corrupt_count` L82, `SQLiteBackend.get_faults` L86, `SQLiteBackend.append` L123, `SQLiteBackend.fetch_latest` L145, `SQLiteBackend.clear` L163.
- 8 conditional wire(s) fire only under feature/config guards: sqlite3.Connection.commit, LearningDeserializer.deserialize_result, SQLiteBackend._record_fault, SQLiteBackend._record_fault, LearningDeserializer.deserialize_result.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 21 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/history/history.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/history/history.py:1-39` (verified length 39 lines, 1566 bytes).
- Classes: `LearningHistoryTracker` L5-39 (bases: object, 7 methods).
- Owned state: instance attributes `LearningHistoryTracker._backend` L10
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x2 (e.g. `LearningHistoryTracker.__init__`).

```mermaid
flowchart LR
  nLearningHistoryTracker["LearningHistoryTracker (L5-39)"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_history_history_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_history_history_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinates access to historical log stores and handles backend switching.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningHistoryTracker.change_backend` L12, `LearningHistoryTracker.append` L15, `LearningHistoryTracker.fetch_latest` L18, `LearningHistoryTracker.fetch_input_by_cycle` L21, `LearningHistoryTracker.clear` L27, `LearningHistoryTracker.fetch_by_cycle` L30.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 6 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/hooks/hooks_registry.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/hooks/hooks_registry.py:1-70` (verified length 70 lines, 2752 bytes).
- Classes: `LearningHooksRegistry` L10-69 (bases: ILearningHooks, 6 methods).
- Owned state: instance attributes `LearningHooksRegistry._lock` L16, `LearningHooksRegistry._hooks` L18, `LearningHooksRegistry._faults` L19
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x2 (e.g. `LearningHooksRegistry.__init__`); `systems/learning/hooks/hooks_registry.py` x1 (e.g. `LearningHooksRegistry._record_fault`).

Outgoing callees/channels: `CALL LearningHooksRegistry._record_fault` x1.

Evidence lines: `systems/learning/hooks/hooks_registry.py:68 -> systems/learning/hooks/hooks_registry.py:LearningHooksRegistry._record_fault`.

```mermaid
flowchart LR
  nLearningHooksRegistry["LearningHooksRegistry (L10-69)"]
  nLearningHooksRegistry_trigger_hooks -.->|"_record_fault"| t_nLearningHooksRegistryLearningHooksRegistry__record_fault["LearningHooksRegistry._record_fault @systems/learning/hooks/hooks_registry.py"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_hooks_hooks_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_hooks_hooks_registry_py
  i_nLearningHooksRegistry_trigger_hookssystems_learning_hooks_ho["LearningHooksRegistry.trigger_hooks"] --> nsystems_learning_hooks_hooks_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningHooksRegistry.trigger_hooks` L68 -> `LearningHooksRegistry._record_fault` [CALL/CONDITIONAL]

Error path: 1 handler(s) degrade silently (line 61)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Coordinates lifecycle callback hooks registered for timing stages. Employs Copy-On-Write (COW) to ensure thread-safety during concurrent execution.*.
- [INFERRED] The file is a systems module wired through 1 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 1 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/learning/hooks/hooks_registry.py:61 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 61).
- Dead callables in this file: `LearningHooksRegistry.get_faults` L34, `LearningHooksRegistry.fault_count` L39, `LearningHooksRegistry.register_hook` L43, `LearningHooksRegistry.trigger_hooks` L52.
- 1 conditional wire(s) fire only under feature/config guards: LearningHooksRegistry._record_fault.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/interfaces.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/interfaces.py:1-106` (verified length 106 lines, 3457 bytes).
- Classes: `ILearningSystem` L5-12 (bases: ABC, 1 methods); `ILearningStrategy` L14-21 (bases: ABC, 1 methods); `IExperienceAnalyzer` L23-30 (bases: ABC, 1 methods); `IPatternExtractor` L32-39 (bases: ABC, 1 methods); `ILearningHistoryBackend` L41-58 (bases: ABC, 3 methods); `ILearningStatistics` L60-72 (bases: ABC, 2 methods); `ILearningBudgetManager` L74-92 (bases: ABC, 3 methods); `ILearningHooks` L94-106 (bases: ABC, 2 methods).
- Owned state: module-level definitions only (8 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/health/health_monitor.py` x1 (e.g. `ILearningStatistics.get_summary`).

```mermaid
flowchart LR
  nILearningSystem["ILearningSystem (L5-12)"]
  nILearningStrategy["ILearningStrategy (L14-21)"]
  nIExperienceAnalyzer["IExperienceAnalyzer (L23-30)"]
  nIPatternExtractor["IPatternExtractor (L32-39)"]
  nILearningHistoryBackend["ILearningHistoryBackend (L41-58)"]
  nILearningStatistics["ILearningStatistics (L60-72)"]
  nILearningBudgetManager["ILearningBudgetManager (L74-92)"]
  nILearningHooks["ILearningHooks (L94-106)"]
  i_nLearningHealthMonitor_compile_healthsystems_learning_health_["LearningHealthMonitor.compile_health"] --> nsystems_learning_interfaces_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Main orchestrator for the Stage 8 Learning System.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/learning/learning_engines/concept_synthesis.py`

### Q1. WHAT IS IT?

Module docstring: *ConceptSynthesisEngine — Autonomous Novel Concept Synthesis (No LLM Required).  Human Analogy: Jaise insaan do purani cheezon ko mila kar ek NAYI cheez ki  कल्पना (imagination) karta hai: "samundar" +*

- Path: `systems/learning/learning_engines/concept_synthesis.py:1-150` (verified length 150 lines, 6762 bytes).
- Classes: `ConceptSynthesisEngine` L29-150 (bases: ILearningStrategy, 4 methods).
- Owned state: instance attributes `ConceptSynthesisEngine._embedding_provider` L44, `ConceptSynthesisEngine._synthesized_history` L45, `ConceptSynthesisEngine._lock` L46
- Concurrency evidence: none detected
- In-edges: 4, out-edges: 4.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/system.py` x3 (e.g. `ConceptSynthesisEngine.__init__`); `systems/learning/learning_engines/concept_synthesis.py` x1 (e.g. `ConceptSynthesisEngine._cosine_similarity`).

Outgoing callees/channels: `CALL ConceptSynthesisEngine._cosine_similarity` x1; `CALL LearningProposal` x1; `CALL LearningStatistics` x1; `CALL LearningResult` x1.

Evidence lines: `systems/learning/learning_engines/concept_synthesis.py:104 -> systems/learning/learning_engines/concept_synthesis.py:ConceptSynthesisEngine._cosine_similarity`, `systems/learning/learning_engines/concept_synthesis.py:117 -> systems/learning/models.py:LearningProposal`, `systems/learning/learning_engines/concept_synthesis.py:136 -> systems/learning/models.py:LearningStatistics`, `systems/learning/learning_engines/concept_synthesis.py:142 -> systems/learning/models.py:LearningResult`.

```mermaid
flowchart LR
  nConceptSynthesisEngine["ConceptSynthesisEngine (L29-150)"]
  nConceptSynthesisEngine_execute_learning -.->|"_cosine_similarity"| t_nConceptSynthesisEngineConceptSynthesisEngine__cosine_similar["ConceptSynthesisEngine._cosine_similarity @systems/learning/learning_engines/concept_synthesis.py"]
  nConceptSynthesisEngine_execute_learning -->|"LearningProposal"| t_nLearningProposalLearningProposal["LearningProposal @systems/learning/models.py"]
  nConceptSynthesisEngine_execute_learning -->|"LearningStatistics"| t_nLearningStatisticsLearningStatistics["LearningStatistics @systems/learning/models.py"]
  nConceptSynthesisEngine_execute_learning -->|"LearningResult"| t_nLearningResultLearningResult["LearningResult @systems/learning/models.py"]
  i_nConceptSynthesisEngine_execute_learningsystems_learning_lear["ConceptSynthesisEngine.execute_learning"] --> nsystems_learning_learning_engines_concept_synthesis_py
  i_nLearningSystem___init__systems_learning_system_py_105____sys["LearningSystem.__init__"] --> nsystems_learning_learning_engines_concept_synthesis_py
  i_nLearningSystem___init__systems_learning_system_py_105____sys["LearningSystem.__init__"] --> nsystems_learning_learning_engines_concept_synthesis_py
  i_nLearningSystem__execute_pure_pipelinesystems_learning_system["LearningSystem._execute_pure_pipeline"] --> nsystems_learning_learning_engines_concept_synthesis_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `ConceptSynthesisEngine.execute_learning` L104 -> `ConceptSynthesisEngine._cosine_similarity` [CALL/CONDITIONAL]
1. `ConceptSynthesisEngine.execute_learning` L117 -> `LearningProposal` [CALL/LIVE_WIRED]
1. `ConceptSynthesisEngine.execute_learning` L136 -> `LearningStatistics` [CALL/LIVE_WIRED]
1. `ConceptSynthesisEngine.execute_learning` L142 -> `LearningResult` [CALL/LIVE_WIRED]

Error path: 1 handler(s) degrade silently (line 105)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *ConceptSynthesisEngine — Autonomous Novel Concept Synthesis (No LLM Required).  Human Analogy: Jaise insaan do purani cheezon ko mila kar ek NAYI cheez ki  कल्पना (imagination) karta hai: "samundar" +*.
- [INFERRED] Class-level contract: *Autonomous Novelty Generation Engine.  Generates structured ConceptNode proposals by combining existing concepts that share attributes or contexts, without relying on LLMs.  Thread-safe and memory-bou*.
- [INFERRED] The file is a systems module wired through 5 in-scope import(s).
- [INFERRED] Its 1 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 4 verified out-edge(s) and 4 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x1** at systems/learning/learning_engines/concept_synthesis.py:105 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x1 @ 105).
- Dead callables in this file: `ConceptSynthesisEngine.set_embedding_provider` L48.
- 1 conditional wire(s) fire only under feature/config guards: ConceptSynthesisEngine._cosine_similarity.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/learning_engines/knowledge_learning.py`

### Q1. WHAT IS IT?

Module docstring: *KnowledgeLearningEngine — Real concept/belief learning from perception and world context.  Human Analogy: Jaise ek bachcha "kutte" ka concept seekhta hai — pehli baar sunta hai 'ye kutte hai', second *

- Path: `systems/learning/learning_engines/knowledge_learning.py:1-212` (verified length 212 lines, 9949 bytes).
- Classes: `_ConceptRegistry` L27-73 (bases: object, 6 methods); `KnowledgeLearningEngine` L81-212 (bases: ILearningStrategy, 3 methods).
- Owned state: instance attributes `_ConceptRegistry._counter` L36, `_ConceptRegistry._attributes` L37, `_ConceptRegistry._context_tags` L38, `_ConceptRegistry._lock` L39, `KnowledgeLearningEngine._concept_registry` L99
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/learning_engines/knowledge_learning.py` x5 (e.g. `_ConceptRegistry.__init__`); `systems/learning/factory.py` x2 (e.g. `KnowledgeLearningEngine.__init__`).

Outgoing callees/channels: `CALL LearningProposal` x2; `CALL _ConceptRegistry.__init__` x1; `CALL KnowledgeLearningEngine.normalize_concept` x1; `CALL _ConceptRegistry.observe` x1; `CALL _ConceptRegistry.attributes` x1; `CALL _ConceptRegistry.context_tags` x1; `CALL LearningStatistics` x1; `CALL LearningResult` x1.

Evidence lines: `systems/learning/learning_engines/knowledge_learning.py:99 -> systems/learning/learning_engines/knowledge_learning.py:_ConceptRegistry.__init__`, `systems/learning/learning_engines/knowledge_learning.py:146 -> systems/learning/learning_engines/knowledge_learning.py:KnowledgeLearningEngine.normalize_concept`, `systems/learning/learning_engines/knowledge_learning.py:155 -> systems/learning/learning_engines/knowledge_learning.py:_ConceptRegistry.observe`, `systems/learning/learning_engines/knowledge_learning.py:159 -> systems/learning/learning_engines/knowledge_learning.py:_ConceptRegistry.attributes`, `systems/learning/learning_engines/knowledge_learning.py:160 -> systems/learning/models.py:LearningProposal`, `systems/learning/learning_engines/knowledge_learning.py:168 -> systems/learning/learning_engines/knowledge_learning.py:_ConceptRegistry.context_tags`, `systems/learning/learning_engines/knowledge_learning.py:182 -> systems/learning/models.py:LearningProposal`, `systems/learning/learning_engines/knowledge_learning.py:199 -> systems/learning/models.py:LearningStatistics`.

```mermaid
flowchart LR
  n_ConceptRegistry["_ConceptRegistry (L27-73)"]
  nKnowledgeLearningEngine["KnowledgeLearningEngine (L81-212)"]
  nKnowledgeLearningEngine___init__ -->|"__init__"| t_n_ConceptRegistry_ConceptRegistry___init__["_ConceptRegistry.__init__ @systems/learning/learning_engines/knowledge_learning.py"]
  nKnowledgeLearningEngine_execute_learning -->|"normalize_concept"| t_nKnowledgeLearningEngineKnowledgeLearningEngine_normalize_con["KnowledgeLearningEngine.normalize_concept @systems/learning/learning_engines/knowledge_learning.py"]
  nKnowledgeLearningEngine_execute_learning -->|"observe"| t_n_ConceptRegistry_ConceptRegistry_observe["_ConceptRegistry.observe @systems/learning/learning_engines/knowledge_learning.py"]
  nKnowledgeLearningEngine_execute_learning -->|"attributes"| t_n_ConceptRegistry_ConceptRegistry_attributes["_ConceptRegistry.attributes @systems/learning/learning_engines/knowledge_learning.py"]
  nKnowledgeLearningEngine_execute_learning -->|"LearningProposal"| t_nLearningProposalLearningProposal["LearningProposal @systems/learning/models.py"]
  nKnowledgeLearningEngine_execute_learning -->|"context_tags"| t_n_ConceptRegistry_ConceptRegistry_context_tags["_ConceptRegistry.context_tags @systems/learning/learning_engines/knowledge_learning.py"]
  nKnowledgeLearningEngine_execute_learning -->|"LearningStatistics"| t_nLearningStatisticsLearningStatistics["LearningStatistics @systems/learning/models.py"]
  nKnowledgeLearningEngine_execute_learning -->|"LearningResult"| t_nLearningResultLearningResult["LearningResult @systems/learning/models.py"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_learning_engines_knowledge_learning_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_learning_engines_knowledge_learning_py
  i_nKnowledgeLearningEngine___init__systems_learning_learning_en["KnowledgeLearningEngine.__init__"] --> nsystems_learning_learning_engines_knowledge_learning_py
  i_nKnowledgeLearningEngine_execute_learningsystems_learning_lea["KnowledgeLearningEngine.execute_learning"] --> nsystems_learning_learning_engines_knowledge_learning_py
  i_nKnowledgeLearningEngine_execute_learningsystems_learning_lea["KnowledgeLearningEngine.execute_learning"] --> nsystems_learning_learning_engines_knowledge_learning_py
  i_nKnowledgeLearningEngine_execute_learningsystems_learning_lea["KnowledgeLearningEngine.execute_learning"] --> nsystems_learning_learning_engines_knowledge_learning_py
  i_nKnowledgeLearningEngine_execute_learningsystems_learning_lea["KnowledgeLearningEngine.execute_learning"] --> nsystems_learning_learning_engines_knowledge_learning_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `KnowledgeLearningEngine.__init__` L99 -> `_ConceptRegistry.__init__` [CALL/LIVE_WIRED]
1. `KnowledgeLearningEngine.execute_learning` L146 -> `KnowledgeLearningEngine.normalize_concept` [CALL/LIVE_WIRED]
1. `KnowledgeLearningEngine.execute_learning` L155 -> `_ConceptRegistry.observe` [CALL/LIVE_WIRED]
1. `KnowledgeLearningEngine.execute_learning` L159 -> `_ConceptRegistry.attributes` [CALL/LIVE_WIRED]
1. `KnowledgeLearningEngine.execute_learning` L160 -> `LearningProposal` [CALL/LIVE_WIRED]
1. `KnowledgeLearningEngine.execute_learning` L168 -> `_ConceptRegistry.context_tags` [CALL/LIVE_WIRED]
1. `KnowledgeLearningEngine.execute_learning` L182 -> `LearningProposal` [CALL/LIVE_WIRED]
1. `KnowledgeLearningEngine.execute_learning` L199 -> `LearningStatistics` [CALL/LIVE_WIRED]
1. `KnowledgeLearningEngine.execute_learning` L204 -> `LearningResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *KnowledgeLearningEngine — Real concept/belief learning from perception and world context.  Human Analogy: Jaise ek bachcha "kutte" ka concept seekhta hai — pehli baar sunta hai 'ye kutte hai', second *.
- [INFERRED] Class-level contract: *Tracks encounter frequency and attributes per concept label. Human Analogy: Dimag ka word-concept dictionary — har encounter se entry strong hoti hai.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 9 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `_ConceptRegistry.count` L58, `_ConceptRegistry.ready_concepts` L70, `KnowledgeLearningEngine.execute_learning` L118.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/learning_engines/pattern_extractor.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/learning_engines/pattern_extractor.py:1-26` (verified length 26 lines, 1170 bytes).
- Classes: `PatternExtractor` L5-26 (bases: IPatternExtractor, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 1.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x1 (e.g. `PatternExtractor`).

Outgoing callees/channels: `CALL LearningProposal` x1.

Evidence lines: `systems/learning/learning_engines/pattern_extractor.py:19 -> systems/learning/models.py:LearningProposal`.

```mermaid
flowchart LR
  nPatternExtractor["PatternExtractor (L5-26)"]
  nPatternExtractor_extract_patterns -->|"LearningProposal"| t_nLearningProposalLearningProposal["LearningProposal @systems/learning/models.py"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_learning_engines_pattern_extractor_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `PatternExtractor.extract_patterns` L19 -> `LearningProposal` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Analyzes historical records to identify repeating errors, loops, or safety concerns.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 1 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `PatternExtractor.extract_patterns` L9.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/learning_engines/policy_learning.py`

### Q1. WHAT IS IT?

Module docstring: *PolicyLearningEngine — Real behavioral weight tuning via prediction error tracking.  Human Analogy: Jaise ek cricketer apni batting style tab adjust karta hai jab woh baar baar ek hi tarah ki ball se *

- Path: `systems/learning/learning_engines/policy_learning.py:1-202` (verified length 202 lines, 9935 bytes).
- Classes: `_PolicyErrorTracker` L27-82 (bases: object, 6 methods); `PolicyLearningEngine` L89-202 (bases: ILearningStrategy, 1 methods).
- Owned state: instance attributes `_PolicyErrorTracker._errors` L39, `_PolicyErrorTracker._lock` L40
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 5.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x1 (e.g. `PolicyLearningEngine`); `systems/learning/learning_engines/policy_learning.py` x1 (e.g. `_PolicyErrorTracker.__init__`).

Outgoing callees/channels: `CALL _PolicyErrorTracker.__init__` x1; `CALL LearningDelta` x1; `CALL LearningProposal` x1; `CALL LearningStatistics` x1; `CALL LearningResult` x1.

Evidence lines: `systems/learning/learning_engines/policy_learning.py:86 -> systems/learning/learning_engines/policy_learning.py:_PolicyErrorTracker.__init__`, `systems/learning/learning_engines/policy_learning.py:157 -> systems/learning/models.py:LearningDelta`, `systems/learning/learning_engines/policy_learning.py:168 -> systems/learning/models.py:LearningProposal`, `systems/learning/learning_engines/policy_learning.py:185 -> systems/learning/models.py:LearningStatistics`, `systems/learning/learning_engines/policy_learning.py:194 -> systems/learning/models.py:LearningResult`.

```mermaid
flowchart LR
  n_PolicyErrorTracker["_PolicyErrorTracker (L27-82)"]
  nPolicyLearningEngine["PolicyLearningEngine (L89-202)"]
  n_module_ -->|"__init__"| t_n_PolicyErrorTracker_PolicyErrorTracker___init__["_PolicyErrorTracker.__init__ @systems/learning/learning_engines/policy_learning.py"]
  nPolicyLearningEngine_execute_learning -->|"LearningDelta"| t_nLearningDeltaLearningDelta["LearningDelta @systems/learning/models.py"]
  nPolicyLearningEngine_execute_learning -->|"LearningProposal"| t_nLearningProposalLearningProposal["LearningProposal @systems/learning/models.py"]
  nPolicyLearningEngine_execute_learning -->|"LearningStatistics"| t_nLearningStatisticsLearningStatistics["LearningStatistics @systems/learning/models.py"]
  nPolicyLearningEngine_execute_learning -->|"LearningResult"| t_nLearningResultLearningResult["LearningResult @systems/learning/models.py"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_learning_engines_policy_learning_py
  i_n_module_systems_learning_learning_engines_policy_learning_py["<module>"] --> nsystems_learning_learning_engines_policy_learning_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `<module>` L86 -> `_PolicyErrorTracker.__init__` [CALL/LIVE_WIRED]
1. `PolicyLearningEngine.execute_learning` L157 -> `LearningDelta` [CALL/LIVE_WIRED]
1. `PolicyLearningEngine.execute_learning` L168 -> `LearningProposal` [CALL/LIVE_WIRED]
1. `PolicyLearningEngine.execute_learning` L185 -> `LearningStatistics` [CALL/LIVE_WIRED]
1. `PolicyLearningEngine.execute_learning` L194 -> `LearningResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *PolicyLearningEngine — Real behavioral weight tuning via prediction error tracking.  Human Analogy: Jaise ek cricketer apni batting style tab adjust karta hai jab woh baar baar ek hi tarah ki ball se *.
- [INFERRED] Class-level contract: *Thread-safe rolling window of prediction errors per subsystem. Human Analogy: Jaise teacher har student ka score track karta hai — ek baar fail hona ok hai, baar baar wahi pattern → intervention neede*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 5 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **DEFAULT_ZERO x2** at systems/learning/learning_engines/policy_learning.py:119, 120 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x2 @ 119,120).
- Dead callables in this file: `_PolicyErrorTracker.reset` L42, `_PolicyErrorTracker.record` L47, `_PolicyErrorTracker.weighted_average` L53, `_PolicyErrorTracker.evidence_count` L67, `_PolicyErrorTracker.trend` L71, `PolicyLearningEngine.execute_learning` L109.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 6 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/learning_engines/skill_learning.py`

### Q1. WHAT IS IT?

Module docstring: *SkillLearningEngine — Real skill pattern learning from execution outcomes.  Human Analogy: Jaise ek baccha cycle chalana seekhta hai — girta hai, samajhta hai kahan galti hui, phir specifically woh im*

- Path: `systems/learning/learning_engines/skill_learning.py:1-243` (verified length 243 lines, 11170 bytes).
- Classes: `_SkillOutcomeTracker` L26-92 (bases: object, 8 methods); `SkillLearningEngine` L99-243 (bases: ILearningStrategy, 1 methods).
- Owned state: instance attributes `_SkillOutcomeTracker._history` L37, `_SkillOutcomeTracker._failure_details` L38, `_SkillOutcomeTracker._lock` L39
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 9.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/learning_engines/skill_learning.py` x2 (e.g. `_SkillOutcomeTracker.failure_rate`); `systems/learning/factory.py` x1 (e.g. `SkillLearningEngine`).

Outgoing callees/channels: `CALL LearningProposal` x2; `CALL _SkillOutcomeTracker.failure_rate` x1; `CALL _SkillOutcomeTracker.__init__` x1; `CALL LearningDelta` x1; `CALL ProcedureGraphNode` x1; `CALL ProcedureNode` x1; `CALL LearningStatistics` x1; `CALL LearningResult` x1.

Evidence lines: `systems/learning/learning_engines/skill_learning.py:73 -> systems/learning/learning_engines/skill_learning.py:_SkillOutcomeTracker.failure_rate`, `systems/learning/learning_engines/skill_learning.py:96 -> systems/learning/learning_engines/skill_learning.py:_SkillOutcomeTracker.__init__`, `systems/learning/learning_engines/skill_learning.py:166 -> systems/learning/models.py:LearningProposal`, `systems/learning/learning_engines/skill_learning.py:177 -> systems/learning/models.py:LearningDelta`, `systems/learning/learning_engines/skill_learning.py:192 -> models/knowledge_rep.py:ProcedureGraphNode`, `systems/learning/learning_engines/skill_learning.py:198 -> models/knowledge_rep.py:ProcedureNode`, `systems/learning/learning_engines/skill_learning.py:210 -> systems/learning/models.py:LearningProposal`, `systems/learning/learning_engines/skill_learning.py:228 -> systems/learning/models.py:LearningStatistics`.

```mermaid
flowchart LR
  n_SkillOutcomeTracker["_SkillOutcomeTracker (L26-92)"]
  nSkillLearningEngine["SkillLearningEngine (L99-243)"]
  n_SkillOutcomeTracker_success_rate -->|"failure_rate"| t_n_SkillOutcomeTracker_SkillOutcomeTracker_failure_rate["_SkillOutcomeTracker.failure_rate @systems/learning/learning_engines/skill_learning.py"]
  n_module_ -->|"__init__"| t_n_SkillOutcomeTracker_SkillOutcomeTracker___init__["_SkillOutcomeTracker.__init__ @systems/learning/learning_engines/skill_learning.py"]
  nSkillLearningEngine_execute_learning -->|"LearningProposal"| t_nLearningProposalLearningProposal["LearningProposal @systems/learning/models.py"]
  nSkillLearningEngine_execute_learning -->|"LearningDelta"| t_nLearningDeltaLearningDelta["LearningDelta @systems/learning/models.py"]
  nSkillLearningEngine_execute_learning -->|"ProcedureGraphNode"| t_nProcedureGraphNodeProcedureGraphNode["ProcedureGraphNode @models/knowledge_rep.py"]
  nSkillLearningEngine_execute_learning -->|"ProcedureNode"| t_nProcedureNodeProcedureNode["ProcedureNode @models/knowledge_rep.py"]
  nSkillLearningEngine_execute_learning -->|"LearningStatistics"| t_nLearningStatisticsLearningStatistics["LearningStatistics @systems/learning/models.py"]
  nSkillLearningEngine_execute_learning -->|"LearningResult"| t_nLearningResultLearningResult["LearningResult @systems/learning/models.py"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_learning_engines_skill_learning_py
  i_n_SkillOutcomeTracker_success_ratesystems_learning_learning_e["_SkillOutcomeTracker.success_rate"] --> nsystems_learning_learning_engines_skill_learning_py
  i_n_module_systems_learning_learning_engines_skill_learning_py_["<module>"] --> nsystems_learning_learning_engines_skill_learning_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `_SkillOutcomeTracker.success_rate` L73 -> `_SkillOutcomeTracker.failure_rate` [CALL/LIVE_WIRED]
1. `<module>` L96 -> `_SkillOutcomeTracker.__init__` [CALL/LIVE_WIRED]
1. `SkillLearningEngine.execute_learning` L166 -> `LearningProposal` [CALL/LIVE_WIRED]
1. `SkillLearningEngine.execute_learning` L177 -> `LearningDelta` [CALL/LIVE_WIRED]
1. `SkillLearningEngine.execute_learning` L192 -> `ProcedureGraphNode` [CALL/LIVE_WIRED]
1. `SkillLearningEngine.execute_learning` L198 -> `ProcedureNode` [CALL/LIVE_WIRED]
1. `SkillLearningEngine.execute_learning` L210 -> `LearningProposal` [CALL/LIVE_WIRED]
1. `SkillLearningEngine.execute_learning` L228 -> `LearningStatistics` [CALL/LIVE_WIRED]
1. `SkillLearningEngine.execute_learning` L235 -> `LearningResult` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *SkillLearningEngine — Real skill pattern learning from execution outcomes.  Human Analogy: Jaise ek baccha cycle chalana seekhta hai — girta hai, samajhta hai kahan galti hui, phir specifically woh im*.
- [INFERRED] Class-level contract: *Tracks success/failure history per action type. Human Analogy: Jaise coach rakhs karta hai ki player ne konsi shot miss ki — random miss = luck, consistent miss = technique problem.*.
- [INFERRED] The file is a systems module wired through 8 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 9 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `_SkillOutcomeTracker.reset` L41, `_SkillOutcomeTracker.record` L47, `_SkillOutcomeTracker.failure_streak` L53, `_SkillOutcomeTracker.success_rate` L72, `_SkillOutcomeTracker.dominant_failure_context` L75, `_SkillOutcomeTracker.all_tracked_actions` L90, `SkillLearningEngine.execute_learning` L115.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/metrics/metrics.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/metrics/metrics.py:1-25` (verified length 25 lines, 866 bytes).
- Classes: `LearningMetricsTracker` L5-25 (bases: object, 3 methods).
- Owned state: instance attributes `LearningMetricsTracker._lock` L10, `LearningMetricsTracker._confidence_records` L11
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x2 (e.g. `LearningMetricsTracker.__init__`).

```mermaid
flowchart LR
  nLearningMetricsTracker["LearningMetricsTracker (L5-25)"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_metrics_metrics_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_metrics_metrics_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Computes statistical and numeric learning progress metrics (e.g*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningMetricsTracker.record_confidence` L13, `LearningMetricsTracker.calculate_metrics` L17.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/metrics/telemetry.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/metrics/telemetry.py:1-24` (verified length 24 lines, 741 bytes).
- Classes: `LearningTelemetryTracker` L6-24 (bases: object, 3 methods).
- Owned state: instance attributes `LearningTelemetryTracker._lock` L11, `LearningTelemetryTracker._events` L12
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x2 (e.g. `LearningTelemetryTracker.__init__`).

```mermaid
flowchart LR
  nLearningTelemetryTracker["LearningTelemetryTracker (L6-24)"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_metrics_telemetry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_metrics_telemetry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Traces and compiles real-time lifecycle event logs with sliding window.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningTelemetryTracker.log_event` L14, `LearningTelemetryTracker.get_events` L22.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/models.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/models.py:1-166` (verified length 166 lines, 5541 bytes).
- Classes: `ImmutableMapping` L7-29 (bases: collections.abc.Mapping, 6 methods); `LearningSnapshot` L54-64 (bases: object, 1 methods); `LearningInput` L67-86 (bases: object, 1 methods); `LearningContext` L89-99 (bases: object, 1 methods); `LearningDelta` L102-111 (bases: object, 1 methods); `LearningProposal` L114-136 (bases: object, 1 methods); `LearningStatistics` L139-148 (bases: object, 1 methods); `LearningResult` L151-166 (bases: object, 1 methods).
- Module functions: `deep_freeze()` L31.
- Owned state: instance attributes `ImmutableMapping._data` L13, `ImmutableMapping._proxy` L14
- Concurrency evidence: none detected
- In-edges: 55, out-edges: 14.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/models.py` x14 (e.g. `ImmutableMapping.__init__`); `systems/learning/serialization/deserializer.py` x12 (e.g. `LearningSnapshot`); `systems/learning/system.py` x9 (e.g. `LearningStatistics`); `systems/learning/learning_engines/skill_learning.py` x5 (e.g. `LearningProposal`); `systems/learning/learning_engines/knowledge_learning.py` x4 (e.g. `LearningProposal`); `systems/learning/learning_engines/policy_learning.py` x4 (e.g. `LearningDelta`); `systems/learning/learning_engines/concept_synthesis.py` x3 (e.g. `LearningProposal`); `systems/learning/analysis/experience.py` x2 (e.g. `LearningProposal`); `systems/learning/config.py` x1 (e.g. `deep_freeze`); `systems/learning/learning_engines/pattern_extractor.py` x1 (e.g. `LearningProposal`).

Outgoing callees/channels: `CALL deep_freeze` x12; `CALL ImmutableMapping.__init__` x2.

Evidence lines: `systems/learning/models.py:39 -> systems/learning/models.py:ImmutableMapping.__init__`, `systems/learning/models.py:41 -> systems/learning/models.py:ImmutableMapping.__init__`, `systems/learning/models.py:64 -> systems/learning/models.py:deep_freeze`, `systems/learning/models.py:86 -> systems/learning/models.py:deep_freeze`, `systems/learning/models.py:99 -> systems/learning/models.py:deep_freeze`, `systems/learning/models.py:111 -> systems/learning/models.py:deep_freeze`, `systems/learning/models.py:133 -> systems/learning/models.py:deep_freeze`, `systems/learning/models.py:134 -> systems/learning/models.py:deep_freeze`.

```mermaid
flowchart LR
  nImmutableMapping["ImmutableMapping (L7-29)"]
  nLearningSnapshot["LearningSnapshot (L54-64)"]
  nLearningInput["LearningInput (L67-86)"]
  nLearningContext["LearningContext (L89-99)"]
  nLearningDelta["LearningDelta (L102-111)"]
  nLearningProposal["LearningProposal (L114-136)"]
  nLearningStatistics["LearningStatistics (L139-148)"]
  nLearningResult["LearningResult (L151-166)"]
  ndeep_freeze(["deep_freeze() L31"])
  ndeep_freeze -->|"__init__"| t_nImmutableMappingImmutableMapping___init__["ImmutableMapping.__init__ @systems/learning/models.py"]
  nLearningSnapshot___post_init__ -->|"deep_freeze"| t_ndeep_freezedeep_freeze["deep_freeze @systems/learning/models.py"]
  nLearningInput___post_init__ -->|"deep_freeze"| t_ndeep_freezedeep_freeze["deep_freeze @systems/learning/models.py"]
  nLearningContext___post_init__ -->|"deep_freeze"| t_ndeep_freezedeep_freeze["deep_freeze @systems/learning/models.py"]
  nLearningDelta___post_init__ -->|"deep_freeze"| t_ndeep_freezedeep_freeze["deep_freeze @systems/learning/models.py"]
  nLearningProposal___post_init__ -->|"deep_freeze"| t_ndeep_freezedeep_freeze["deep_freeze @systems/learning/models.py"]
  nLearningStatistics___post_init__ -->|"deep_freeze"| t_ndeep_freezedeep_freeze["deep_freeze @systems/learning/models.py"]
  nLearningResult___post_init__ -->|"deep_freeze"| t_ndeep_freezedeep_freeze["deep_freeze @systems/learning/models.py"]
  i_nExperienceAnalyzer_analyzesystems_learning_analysis_experien["ExperienceAnalyzer.analyze"] --> nsystems_learning_models_py
  i_nExperienceAnalyzer_analyzesystems_learning_analysis_experien["ExperienceAnalyzer.analyze"] --> nsystems_learning_models_py
  i_nLearningConfig___post_init__systems_learning_config_py_41___["LearningConfig.__post_init__"] --> nsystems_learning_models_py
  i_nConceptSynthesisEngine_execute_learningsystems_learning_lear["ConceptSynthesisEngine.execute_learning"] --> nsystems_learning_models_py
  i_nConceptSynthesisEngine_execute_learningsystems_learning_lear["ConceptSynthesisEngine.execute_learning"] --> nsystems_learning_models_py
  i_nConceptSynthesisEngine_execute_learningsystems_learning_lear["ConceptSynthesisEngine.execute_learning"] --> nsystems_learning_models_py
  i_nKnowledgeLearningEngine_execute_learningsystems_learning_lea["KnowledgeLearningEngine.execute_learning"] --> nsystems_learning_models_py
  i_nKnowledgeLearningEngine_execute_learningsystems_learning_lea["KnowledgeLearningEngine.execute_learning"] --> nsystems_learning_models_py
  i_nKnowledgeLearningEngine_execute_learningsystems_learning_lea["KnowledgeLearningEngine.execute_learning"] --> nsystems_learning_models_py
  i_nKnowledgeLearningEngine_execute_learningsystems_learning_lea["KnowledgeLearningEngine.execute_learning"] --> nsystems_learning_models_py
  i_nPatternExtractor_extract_patternssystems_learning_learning_e["PatternExtractor.extract_patterns"] --> nsystems_learning_models_py
  i_nPolicyLearningEngine_execute_learningsystems_learning_learni["PolicyLearningEngine.execute_learning"] --> nsystems_learning_models_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `deep_freeze` L39 -> `ImmutableMapping.__init__` [CALL/LIVE_WIRED]
1. `deep_freeze` L41 -> `ImmutableMapping.__init__` [CALL/LIVE_WIRED]
1. `LearningSnapshot.__post_init__` L64 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningInput.__post_init__` L86 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningContext.__post_init__` L99 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningDelta.__post_init__` L111 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningProposal.__post_init__` L133 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningProposal.__post_init__` L134 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningProposal.__post_init__` L135 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningProposal.__post_init__` L136 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningStatistics.__post_init__` L148 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningResult.__post_init__` L164 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningResult.__post_init__` L165 -> `deep_freeze` [CALL/LIVE_WIRED]
1. `LearningResult.__post_init__` L166 -> `deep_freeze` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *A pure immutable mapping wrapper that implements collections.abc.Mapping. Does not inherit from dict*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 14 verified out-edge(s) and 55 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/learning/persistence/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/persistence/__init__.py:1-2` (verified length 2 lines, 114 bytes).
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

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/learning/persistence/learning_store.py`

### Q1. WHAT IS IT?

Module docstring: *Learning Evidence Store — SQLite-backed persistent proposal evidence counter.  WHY NEEDED:   Before: _proposal_evidence_counter was a plain dict in RAM.   Problem: Brain restart = counter reset = CAND*

- Path: `systems/learning/persistence/learning_store.py:1-297` (verified length 297 lines, 12531 bytes).
- Classes: `LearningEvidenceStore` L41-297 (bases: object, 12 methods).
- Owned state: instance attributes `LearningEvidenceStore._db_path` L82, `LearningEvidenceStore._conn` L84, `LearningEvidenceStore._lock` L85, `LearningEvidenceStore._initialized` L86; SQLite handles ['def __init__(self, db_path: str = "data/learning_evidence.db") -> None:', 'self._conn = sqlite3.connect(']
- Concurrency evidence: none detected
- In-edges: 15, out-edges: 30.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/persistence/learning_store.py` x9 (e.g. `LearningEvidenceStore._ensure_init`); `systems/learning/system.py` x6 (e.g. `LearningEvidenceStore.__init__`).

Outgoing callees/channels: `DB_READ sqlite3.Cursor.execute` x13; `CALL LearningEvidenceStore._ensure_init` x8; `DB_WRITE sqlite3.Cursor.execute` x4; `DB_COMMIT sqlite3.Connection.commit` x3; `DB_CONNECT sqlite3.connect` x1; `CALL LearningEvidenceStore.initialize` x1.

Evidence lines: `systems/learning/persistence/learning_store.py:93 -> external:sqlite3.connect`, `systems/learning/persistence/learning_store.py:99 -> external:sqlite3.Cursor.execute`, `systems/learning/persistence/learning_store.py:100 -> external:sqlite3.Cursor.execute`, `systems/learning/persistence/learning_store.py:102 -> external:sqlite3.Connection.commit`, `systems/learning/persistence/learning_store.py:104 -> external:sqlite3.Cursor.execute`, `systems/learning/persistence/learning_store.py:113 -> external:sqlite3.Cursor.execute`, `systems/learning/persistence/learning_store.py:136 -> systems/learning/persistence/learning_store.py:LearningEvidenceStore._ensure_init`, `systems/learning/persistence/learning_store.py:144 -> external:sqlite3.Cursor.execute`.

```mermaid
flowchart LR
  nLearningEvidenceStore["LearningEvidenceStore (L41-297)"]
  nLearningEvidenceStore_initialize -->|"DB_CONNECT"| t_nsqlite3sqlite3_connect[["sqlite3.connect"]]
  nLearningEvidenceStore_initialize -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_initialize -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nLearningEvidenceStore_shutdown -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_record_evidence -->|"_ensure_init"| t_nLearningEvidenceStoreLearningEvidenceStore__ensure_init["LearningEvidenceStore._ensure_init @systems/learning/persistence/learning_store.py"]
  nLearningEvidenceStore_record_evidence -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_mark_promoted -->|"_ensure_init"| t_nLearningEvidenceStoreLearningEvidenceStore__ensure_init["LearningEvidenceStore._ensure_init @systems/learning/persistence/learning_store.py"]
  nLearningEvidenceStore_mark_promoted -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_mark_promoted -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nLearningEvidenceStore_get_evidence_count -->|"_ensure_init"| t_nLearningEvidenceStoreLearningEvidenceStore__ensure_init["LearningEvidenceStore._ensure_init @systems/learning/persistence/learning_store.py"]
  nLearningEvidenceStore_get_evidence_count -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_is_promoted -->|"_ensure_init"| t_nLearningEvidenceStoreLearningEvidenceStore__ensure_init["LearningEvidenceStore._ensure_init @systems/learning/persistence/learning_store.py"]
  nLearningEvidenceStore_is_promoted -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_restore_evidence_counts -->|"_ensure_init"| t_nLearningEvidenceStoreLearningEvidenceStore__ensure_init["LearningEvidenceStore._ensure_init @systems/learning/persistence/learning_store.py"]
  nLearningEvidenceStore_restore_evidence_counts -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_get_ready_to_promote -->|"_ensure_init"| t_nLearningEvidenceStoreLearningEvidenceStore__ensure_init["LearningEvidenceStore._ensure_init @systems/learning/persistence/learning_store.py"]
  nLearningEvidenceStore_get_ready_to_promote -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_get_stats -->|"_ensure_init"| t_nLearningEvidenceStoreLearningEvidenceStore__ensure_init["LearningEvidenceStore._ensure_init @systems/learning/persistence/learning_store.py"]
  nLearningEvidenceStore_get_stats -->|"DB_READ"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_prune_old_unobserved -->|"_ensure_init"| t_nLearningEvidenceStoreLearningEvidenceStore__ensure_init["LearningEvidenceStore._ensure_init @systems/learning/persistence/learning_store.py"]
  nLearningEvidenceStore_prune_old_unobserved -->|"DB_WRITE"| t_nsqlite3sqlite3_Cursor_execute[["sqlite3.Cursor.execute"]]
  nLearningEvidenceStore_prune_old_unobserved -->|"DB_COMMIT"| t_nsqlite3sqlite3_Connection_commit[["sqlite3.Connection.commit"]]
  nLearningEvidenceStore__ensure_init -->|"initialize"| t_nLearningEvidenceStoreLearningEvidenceStore_initialize["LearningEvidenceStore.initialize @systems/learning/persistence/learning_store.py"]
  i_nLearningEvidenceStore_record_evidencesystems_learning_persis["LearningEvidenceStore.record_evidence"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningEvidenceStore_mark_promotedsystems_learning_persiste["LearningEvidenceStore.mark_promoted"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningEvidenceStore_get_evidence_countsystems_learning_per["LearningEvidenceStore.get_evidence_count"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningEvidenceStore_is_promotedsystems_learning_persistenc["LearningEvidenceStore.is_promoted"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningEvidenceStore_restore_evidence_countssystems_learnin["LearningEvidenceStore.restore_evidence_counts"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningEvidenceStore_get_ready_to_promotesystems_learning_p["LearningEvidenceStore.get_ready_to_promote"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningEvidenceStore_get_statssystems_learning_persistence_["LearningEvidenceStore.get_stats"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningEvidenceStore_prune_old_unobservedsystems_learning_p["LearningEvidenceStore.prune_old_unobserved"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningEvidenceStore__ensure_initsystems_learning_persisten["LearningEvidenceStore._ensure_init"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningSystem___init__systems_learning_system_py_137____sys["LearningSystem.__init__"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningSystem___init__systems_learning_system_py_137____sys["LearningSystem.__init__"] --> nsystems_learning_persistence_learning_store_py
  i_nLearningSystem_initializesystems_learning_system_py_156____s["LearningSystem.initialize"] --> nsystems_learning_persistence_learning_store_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningEvidenceStore.initialize` L93 -> `sqlite3.connect` [DB_CONNECT/LIVE_WIRED]
1. `LearningEvidenceStore.initialize` L99 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `LearningEvidenceStore.initialize` L100 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `LearningEvidenceStore.initialize` L102 -> `sqlite3.Connection.commit` [DB_COMMIT/LIVE_WIRED]
1. `LearningEvidenceStore.initialize` L104 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `LearningEvidenceStore.shutdown` L113 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `LearningEvidenceStore.record_evidence` L136 -> `LearningEvidenceStore._ensure_init` [CALL/LIVE_WIRED]
1. `LearningEvidenceStore.record_evidence` L144 -> `sqlite3.Cursor.execute` [DB_READ/LIVE_WIRED]
1. `LearningEvidenceStore.record_evidence` L152 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `LearningEvidenceStore.record_evidence` L161 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `LearningEvidenceStore.mark_promoted` L176 -> `LearningEvidenceStore._ensure_init` [CALL/LIVE_WIRED]
1. `LearningEvidenceStore.mark_promoted` L178 -> `sqlite3.Cursor.execute` [DB_WRITE/LIVE_WIRED]
1. `LearningEvidenceStore.mark_promoted` L182 -> `sqlite3.Connection.commit` [DB_COMMIT/LIVE_WIRED]
1. `LearningEvidenceStore.get_evidence_count` L190 -> `LearningEvidenceStore._ensure_init` [CALL/LIVE_WIRED]

Error path: 2 handler(s) degrade silently (lines 169, 246)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Learning Evidence Store — SQLite-backed persistent proposal evidence counter.  WHY NEEDED:   Before: _proposal_evidence_counter was a plain dict in RAM.   Problem: Brain restart = counter reset = CAND*.
- [INFERRED] Class-level contract: *SQLite-backed durable store for learning proposal evidence counts.  Role in the learning pipeline:   1*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 30 verified out-edge(s) and 15 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x2** at systems/learning/persistence/learning_store.py:169, 246 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: SQLITE_HANDLE(x2 @ 81,93); BROAD_EXCEPT(x2 @ 169,246).
- Dead callables in this file: `LearningEvidenceStore.get_evidence_count` L188, `LearningEvidenceStore.is_promoted` L198, `LearningEvidenceStore.get_ready_to_promote` L226, `LearningEvidenceStore.get_stats` L256, `LearningEvidenceStore.prune_old_unobserved` L277.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 5 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/proposals/proposal_generator.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/proposals/proposal_generator.py:1-41` (verified length 41 lines, 1531 bytes).
- Classes: `LearningProposalGenerator` L4-41 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x1 (e.g. `LearningProposalGenerator`).

```mermaid
flowchart LR
  nLearningProposalGenerator["LearningProposalGenerator (L4-41)"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_proposals_proposal_generator_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Consolidates weight deltas and memory proposals generated across the subsystem.*.
- [INFERRED] The file is a systems module wired through 3 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningProposalGenerator.consolidate` L8.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/registry.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/registry.py:1-99` (verified length 99 lines, 3244 bytes).
- Classes: `LearningRegistryError` L4-6 (bases: Exception, 0 methods); `LearningComponentRegistry` L8-99 (bases: object, 16 methods).
- Owned state: instance attributes `LearningComponentRegistry._lock` L15, `LearningComponentRegistry._frozen` L16, `LearningComponentRegistry._strategies` L19, `LearningComponentRegistry._patterns` L20, `LearningComponentRegistry._proposals` L21, `LearningComponentRegistry._rewards` L22, `LearningComponentRegistry._validators` L23, `LearningComponentRegistry._components` L26
- Concurrency evidence: none detected
- In-edges: 28, out-edges: 6.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x22 (e.g. `LearningComponentRegistry.__init__`); `systems/learning/registry.py` x6 (e.g. `LearningComponentRegistry._assert_mutable`).

Outgoing callees/channels: `CALL LearningComponentRegistry._assert_mutable` x6.

Evidence lines: `systems/learning/registry.py:44 -> systems/learning/registry.py:LearningComponentRegistry._assert_mutable`, `systems/learning/registry.py:54 -> systems/learning/registry.py:LearningComponentRegistry._assert_mutable`, `systems/learning/registry.py:64 -> systems/learning/registry.py:LearningComponentRegistry._assert_mutable`, `systems/learning/registry.py:74 -> systems/learning/registry.py:LearningComponentRegistry._assert_mutable`, `systems/learning/registry.py:84 -> systems/learning/registry.py:LearningComponentRegistry._assert_mutable`, `systems/learning/registry.py:94 -> systems/learning/registry.py:LearningComponentRegistry._assert_mutable`.

```mermaid
flowchart LR
  nLearningRegistryError["LearningRegistryError (L4-6)"]
  nLearningComponentRegistry["LearningComponentRegistry (L8-99)"]
  nLearningComponentRegistry_register_strategy -->|"_assert_mutable"| t_nLearningComponentRegistryLearningComponentRegistry__assert_m["LearningComponentRegistry._assert_mutable @systems/learning/registry.py"]
  nLearningComponentRegistry_register_pattern_extractor -->|"_assert_mutable"| t_nLearningComponentRegistryLearningComponentRegistry__assert_m["LearningComponentRegistry._assert_mutable @systems/learning/registry.py"]
  nLearningComponentRegistry_register_proposal_generator -->|"_assert_mutable"| t_nLearningComponentRegistryLearningComponentRegistry__assert_m["LearningComponentRegistry._assert_mutable @systems/learning/registry.py"]
  nLearningComponentRegistry_register_reward_analyzer -->|"_assert_mutable"| t_nLearningComponentRegistryLearningComponentRegistry__assert_m["LearningComponentRegistry._assert_mutable @systems/learning/registry.py"]
  nLearningComponentRegistry_register_validator -->|"_assert_mutable"| t_nLearningComponentRegistryLearningComponentRegistry__assert_m["LearningComponentRegistry._assert_mutable @systems/learning/registry.py"]
  nLearningComponentRegistry_register -->|"_assert_mutable"| t_nLearningComponentRegistryLearningComponentRegistry__assert_m["LearningComponentRegistry._assert_mutable @systems/learning/registry.py"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_registry_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningComponentRegistry.register_strategy` L44 -> `LearningComponentRegistry._assert_mutable` [CALL/LIVE_WIRED]
1. `LearningComponentRegistry.register_pattern_extractor` L54 -> `LearningComponentRegistry._assert_mutable` [CALL/LIVE_WIRED]
1. `LearningComponentRegistry.register_proposal_generator` L64 -> `LearningComponentRegistry._assert_mutable` [CALL/LIVE_WIRED]
1. `LearningComponentRegistry.register_reward_analyzer` L74 -> `LearningComponentRegistry._assert_mutable` [CALL/LIVE_WIRED]
1. `LearningComponentRegistry.register_validator` L84 -> `LearningComponentRegistry._assert_mutable` [CALL/LIVE_WIRED]
1. `LearningComponentRegistry.register` L94 -> `LearningComponentRegistry._assert_mutable` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Raised when registry constraints are violated.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 6 verified out-edge(s) and 28 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningComponentRegistry.is_frozen` L34, `LearningComponentRegistry.resolve_strategy` L47, `LearningComponentRegistry.resolve_pattern_extractor` L57, `LearningComponentRegistry.resolve_proposal_generator` L67, `LearningComponentRegistry.resolve_reward_analyzer` L77, `LearningComponentRegistry.resolve_validator` L87, `LearningComponentRegistry.resolve` L97.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/serialization/deserializer.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/serialization/deserializer.py:1-146` (verified length 146 lines, 6919 bytes).
- Classes: `LearningDeserializer` L6-146 (bases: object, 4 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 12.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/history/backends.py` x3 (e.g. `LearningDeserializer.deserialize_result`).

Outgoing callees/channels: `CALL LearningSnapshot` x3; `CALL LearningStatistics` x2; `CALL LearningResult` x2; `CALL LearningProposal` x2; `CALL LearningInput` x2; `CALL LearningDelta` x1.

Evidence lines: `systems/learning/serialization/deserializer.py:15 -> systems/learning/models.py:LearningSnapshot`, `systems/learning/serialization/deserializer.py:17 -> systems/learning/models.py:LearningSnapshot`, `systems/learning/serialization/deserializer.py:29 -> systems/learning/models.py:LearningStatistics`, `systems/learning/serialization/deserializer.py:30 -> systems/learning/models.py:LearningResult`, `systems/learning/serialization/deserializer.py:46 -> systems/learning/models.py:LearningDelta`, `systems/learning/serialization/deserializer.py:62 -> systems/learning/models.py:LearningStatistics`, `systems/learning/serialization/deserializer.py:71 -> systems/learning/models.py:LearningResult`, `systems/learning/serialization/deserializer.py:85 -> systems/learning/models.py:LearningProposal`.

```mermaid
flowchart LR
  nLearningDeserializer["LearningDeserializer (L6-146)"]
  nLearningDeserializer_deserialize_snapshot -->|"LearningSnapshot"| t_nLearningSnapshotLearningSnapshot["LearningSnapshot @systems/learning/models.py"]
  nLearningDeserializer_deserialize_result -->|"LearningStatistics"| t_nLearningStatisticsLearningStatistics["LearningStatistics @systems/learning/models.py"]
  nLearningDeserializer_deserialize_result -->|"LearningResult"| t_nLearningResultLearningResult["LearningResult @systems/learning/models.py"]
  nLearningDeserializer_deserialize_result -->|"LearningDelta"| t_nLearningDeltaLearningDelta["LearningDelta @systems/learning/models.py"]
  nLearningDeserializer_deserialize_proposal -->|"LearningProposal"| t_nLearningProposalLearningProposal["LearningProposal @systems/learning/models.py"]
  nLearningDeserializer_deserialize_input -->|"LearningSnapshot"| t_nLearningSnapshotLearningSnapshot["LearningSnapshot @systems/learning/models.py"]
  nLearningDeserializer_deserialize_input -->|"LearningInput"| t_nLearningInputLearningInput["LearningInput @systems/learning/models.py"]
  i_nSQLiteBackend_fetch_latestsystems_learning_history_backends_["SQLiteBackend.fetch_latest"] --> nsystems_learning_serialization_deserializer_py
  i_nSQLiteBackend_fetch_by_cyclesystems_learning_history_backend["SQLiteBackend.fetch_by_cycle"] --> nsystems_learning_serialization_deserializer_py
  i_nSQLiteBackend_fetch_input_by_cyclesystems_learning_history_b["SQLiteBackend.fetch_input_by_cycle"] --> nsystems_learning_serialization_deserializer_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningDeserializer.deserialize_snapshot` L15 -> `LearningSnapshot` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_snapshot` L17 -> `LearningSnapshot` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_result` L29 -> `LearningStatistics` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_result` L30 -> `LearningResult` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_result` L46 -> `LearningDelta` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_result` L62 -> `LearningStatistics` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_result` L71 -> `LearningResult` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_proposal` L85 -> `LearningProposal` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_proposal` L96 -> `LearningProposal` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_input` L116 -> `LearningSnapshot` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_input` L117 -> `LearningInput` [CALL/LIVE_WIRED]
1. `LearningDeserializer.deserialize_input` L133 -> `LearningInput` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Parses and instantiates immutable models from dictionaries. Ignores unknown fields safely and substitutes default values for missing fields.*.
- [INFERRED] The file is a systems module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 12 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **DEFAULT_ZERO x7** at systems/learning/serialization/deserializer.py:19, 49, 63, 77, 78, 103 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: DEFAULT_ZERO(x7 @ 19,49,63,77,78,103,135).
- Dead callables in this file: `LearningDeserializer.deserialize_snapshot` L12, `LearningDeserializer.deserialize_proposal` L82.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/serialization/migration.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/serialization/migration.py:1-32` (verified length 32 lines, 1142 bytes).
- Classes: `LearningSchemaMigrator` L5-32 (bases: object, 1 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nLearningSchemaMigrator["LearningSchemaMigrator (L5-32)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Automated version migration layer mapping old schema indices to active Schema Version 1.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningSchemaMigrator.migrate_snapshot` L12.

### Q7. CLEAN REDESIGN DISPOSITION

**DELETE_DEAD_OR_SILO** — no verified incoming or outgoing wire in the whole codebase.


---

## `systems/learning/serialization/serializer.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/serialization/serializer.py:1-36` (verified length 36 lines, 1266 bytes).
- Classes: `LearningSerializer` L19-36 (bases: object, 3 methods).
- Module functions: `to_dict()` L6.
- Owned state: module-level definitions only (1 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 3, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/history/backends.py` x2 (e.g. `LearningSerializer.serialize_result`); `systems/learning/adapter.py` x1 (e.g. `to_dict`).

```mermaid
flowchart LR
  nLearningSerializer["LearningSerializer (L19-36)"]
  nto_dict(["to_dict() L6"])
  i_nLearningAdapter_map_to_legacysystems_learning_adapter_py_37_["LearningAdapter.map_to_legacy"] --> nsystems_learning_serialization_serializer_py
  i_nSQLiteBackend_appendsystems_learning_history_backends_py_125["SQLiteBackend.append"] --> nsystems_learning_serialization_serializer_py
  i_nSQLiteBackend_appendsystems_learning_history_backends_py_130["SQLiteBackend.append"] --> nsystems_learning_serialization_serializer_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Serializes frozen models to standard dictionary formats.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 3 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningSerializer.serialize_snapshot` L24, `LearningSerializer.serialize_proposal` L34.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/statistics/statistics.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/statistics/statistics.py:1-35` (verified length 35 lines, 1458 bytes).
- Classes: `LearningStatisticsTracker` L7-35 (bases: ILearningStatistics, 3 methods).
- Owned state: instance attributes `LearningStatisticsTracker._lock` L12, `LearningStatisticsTracker._total_cycles` L13, `LearningStatisticsTracker._budget_violations` L14, `LearningStatisticsTracker._latencies` L15
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x2 (e.g. `LearningStatisticsTracker.__init__`).

```mermaid
flowchart LR
  nLearningStatisticsTracker["LearningStatisticsTracker (L7-35)"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_statistics_statistics_py
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_statistics_statistics_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Thread-safe compiler of system latencies and budget metrics with sliding-window.*.
- [INFERRED] The file is a systems module wired through 2 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningStatisticsTracker.record_cycle` L17, `LearningStatisticsTracker.get_summary` L25.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/system.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/system.py:1-771` (verified length 771 lines, 37577 bytes).
- Classes: `LearningSystem` L31-771 (bases: ILearningSystem, 15 methods).
- Owned state: instance attributes `LearningSystem.config` L68, `LearningSystem.registry` L69, `LearningSystem._ltm_system` L72, `LearningSystem._value_system` L73, `LearningSystem._self_module` L74, `LearningSystem._metacognition` L77, `LearningSystem.budget_manager` L80, `LearningSystem.stats_tracker` L81, `LearningSystem.metrics_tracker` L82, `LearningSystem.telemetry_tracker` L83, `LearningSystem.health_monitor` L84, `LearningSystem.hooks_registry` L85 (+21 more); SQLite handles ['_db_path = os.path.join(_project_root, "data", "learning_evidence.db")', '_subsystem_db = os.path.join(_subsystem_dir, "data", "learning_evidence.db")']
- Concurrency evidence: none detected
- In-edges: 9, out-edges: 37.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/system.py` x7 (e.g. `LearningSystem._execute_pure_pipeline`); `systems/learning/factory.py` x2 (e.g. `LearningSystem.__init__`).

Outgoing callees/channels: `CALL LearningSnapshot` x4; `CALL CycleLearningResult` x3; `CALL InvalidLifecycleTransition` x2; `CALL LearningSystem._execute_pure_pipeline` x2; `CALL LearningStatistics` x2; `CALL LearningResult` x2; `CALL TruthMetadata` x2; `CALL ConceptSynthesisEngine.__init__` x1; `CALL ConceptSynthesisEngine` x1; `CALL LearningEvidenceStore.__init__` x1; `CALL LearningEvidenceStore` x1; `CALL LearningEvidenceStore.initialize` x1.

Evidence lines: `systems/learning/system.py:105 -> systems/learning/learning_engines/concept_synthesis.py:ConceptSynthesisEngine.__init__`, `systems/learning/system.py:105 -> systems/learning/learning_engines/concept_synthesis.py:ConceptSynthesisEngine`, `systems/learning/system.py:137 -> systems/learning/persistence/learning_store.py:LearningEvidenceStore.__init__`, `systems/learning/system.py:137 -> systems/learning/persistence/learning_store.py:LearningEvidenceStore`, `systems/learning/system.py:150 -> systems/learning/exceptions.py:InvalidLifecycleTransition`, `systems/learning/system.py:156 -> systems/learning/persistence/learning_store.py:LearningEvidenceStore.initialize`, `systems/learning/system.py:157 -> systems/learning/persistence/learning_store.py:LearningEvidenceStore.restore_evidence_counts`, `systems/learning/system.py:188 -> models/cycle_models.py:HealthStatus`.

```mermaid
flowchart LR
  nLearningSystem["LearningSystem (L31-771)"]
  nLearningSystem___init__ -->|"__init__"| t_nConceptSynthesisEngineConceptSynthesisEngine___init__["ConceptSynthesisEngine.__init__ @systems/learning/learning_engines/concept_synthesis.py"]
  nLearningSystem___init__ -->|"ConceptSynthesisEngine"| t_nConceptSynthesisEngineConceptSynthesisEngine["ConceptSynthesisEngine @systems/learning/learning_engines/concept_synthesis.py"]
  nLearningSystem___init__ -->|"__init__"| t_nLearningEvidenceStoreLearningEvidenceStore___init__["LearningEvidenceStore.__init__ @systems/learning/persistence/learning_store.py"]
  nLearningSystem___init__ -->|"LearningEvidenceStore"| t_nLearningEvidenceStoreLearningEvidenceStore["LearningEvidenceStore @systems/learning/persistence/learning_store.py"]
  nLearningSystem_initialize -->|"InvalidLifecycleTransition"| t_nInvalidLifecycleTransitionInvalidLifecycleTransition["InvalidLifecycleTransition @systems/learning/exceptions.py"]
  nLearningSystem_initialize -->|"initialize"| t_nLearningEvidenceStoreLearningEvidenceStore_initialize["LearningEvidenceStore.initialize @systems/learning/persistence/learning_store.py"]
  nLearningSystem_initialize -->|"restore_evidence_counts"| t_nLearningEvidenceStoreLearningEvidenceStore_restore_evidence_["LearningEvidenceStore.restore_evidence_counts @systems/learning/persistence/learning_store.py"]
  nLearningSystem_get_health_status -->|"HealthStatus"| t_nHealthStatusHealthStatus["HealthStatus @models/cycle_models.py"]
  nLearningSystem__execute_pure_pipeline -->|"execute_learning"| t_nConceptSynthesisEngineConceptSynthesisEngine_execute_learnin["ConceptSynthesisEngine.execute_learning @systems/learning/learning_engines/concept_synthesis.py"]
  nLearningSystem_learn -->|"InvalidLifecycleTransition"| t_nInvalidLifecycleTransitionInvalidLifecycleTransition["InvalidLifecycleTransition @systems/learning/exceptions.py"]
  nLearningSystem_learn -->|"_execute_pure_pipeline"| t_nLearningSystemLearningSystem__execute_pure_pipeline["LearningSystem._execute_pure_pipeline @systems/learning/system.py"]
  nLearningSystem_learn -.->|"BudgetExceededError"| t_nBudgetExceededErrorBudgetExceededError["BudgetExceededError @systems/learning/exceptions.py"]
  nLearningSystem_learn -->|"LearningStatistics"| t_nLearningStatisticsLearningStatistics["LearningStatistics @systems/learning/models.py"]
  nLearningSystem_learn -->|"_update_cached_proposal_stats"| t_nLearningSystemLearningSystem__update_cached_proposal_stats["LearningSystem._update_cached_proposal_stats @systems/learning/system.py"]
  nLearningSystem_learn -->|"LearningResult"| t_nLearningResultLearningResult["LearningResult @systems/learning/models.py"]
  nLearningSystem_learn -->|"_apply_result"| t_nLearningSystemLearningSystem__apply_result["LearningSystem._apply_result @systems/learning/system.py"]
  nLearningSystem_learn -->|"_consolidate_candidates"| t_nLearningSystemLearningSystem__consolidate_candidates["LearningSystem._consolidate_candidates @systems/learning/system.py"]
  nLearningSystem_process_feedback -->|"LearningSnapshot"| t_nLearningSnapshotLearningSnapshot["LearningSnapshot @systems/learning/models.py"]
  nLearningSystem_process_feedback -->|"LearningInput"| t_nLearningInputLearningInput["LearningInput @systems/learning/models.py"]
  nLearningSystem_process_feedback -->|"learn"| t_nLearningSystemLearningSystem_learn["LearningSystem.learn @systems/learning/system.py"]
  nLearningSystem_replay -->|"_execute_pure_pipeline"| t_nLearningSystemLearningSystem__execute_pure_pipeline["LearningSystem._execute_pure_pipeline @systems/learning/system.py"]
  nLearningSystem_replay -->|"LearningStatistics"| t_nLearningStatisticsLearningStatistics["LearningStatistics @systems/learning/models.py"]
  nLearningSystem_replay -->|"LearningResult"| t_nLearningResultLearningResult["LearningResult @systems/learning/models.py"]
  nLearningSystem_replay_by_cycle -->|"ValidationError"| t_nValidationErrorValidationError["ValidationError @systems/learning/exceptions.py"]
  nLearningSystem_replay_by_cycle -->|"replay"| t_nLearningSystemLearningSystem_replay["LearningSystem.replay @systems/learning/system.py"]
  nLearningSystem__apply_result -.->|"ObjectNode"| t_nObjectNodeObjectNode["ObjectNode @models/knowledge_rep.py"]
  nLearningSystem__apply_result -.->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nLearningSystem__apply_result -->|"CycleLearningResult"| t_nCycleLearningResultCycleLearningResult["CycleLearningResult @models/cycle_models.py"]
  nLearningSystem__consolidate_candidates -.->|"record_evidence"| t_nLearningEvidenceStoreLearningEvidenceStore_record_evidence["LearningEvidenceStore.record_evidence @systems/learning/persistence/learning_store.py"]
  nLearningSystem__consolidate_candidates -.->|"ConceptNode"| t_nConceptNodeConceptNode["ConceptNode @models/knowledge_rep.py"]
  nLearningSystem__consolidate_candidates -.->|"TruthMetadata"| t_nTruthMetadataTruthMetadata["TruthMetadata @models/knowledge_rep.py"]
  nLearningSystem__consolidate_candidates -.->|"CycleLearningResult"| t_nCycleLearningResultCycleLearningResult["CycleLearningResult @models/cycle_models.py"]
  nLearningSystem__consolidate_candidates -.->|"mark_promoted"| t_nLearningEvidenceStoreLearningEvidenceStore_mark_promoted["LearningEvidenceStore.mark_promoted @systems/learning/persistence/learning_store.py"]
  i_nLearningFactory_create_systemsystems_learning_factory_py_118["LearningFactory.create_system"] --> nsystems_learning_system_py
  i_nLearningFactory_create_systemsystems_learning_factory_py_118["LearningFactory.create_system"] --> nsystems_learning_system_py
  i_nLearningSystem_learnsystems_learning_system_py_287____system["LearningSystem.learn"] --> nsystems_learning_system_py
  i_nLearningSystem_learnsystems_learning_system_py_319____system["LearningSystem.learn"] --> nsystems_learning_system_py
  i_nLearningSystem_learnsystems_learning_system_py_344____system["LearningSystem.learn"] --> nsystems_learning_system_py
  i_nLearningSystem_learnsystems_learning_system_py_349____system["LearningSystem.learn"] --> nsystems_learning_system_py
  i_nLearningSystem_process_feedbacksystems_learning_system_py_41["LearningSystem.process_feedback"] --> nsystems_learning_system_py
  i_nLearningSystem_replaysystems_learning_system_py_426____syste["LearningSystem.replay"] --> nsystems_learning_system_py
  i_nLearningSystem_replay_by_cyclesystems_learning_system_py_460["LearningSystem.replay_by_cycle"] --> nsystems_learning_system_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningSystem.__init__` L105 -> `ConceptSynthesisEngine.__init__` [CALL/LIVE_WIRED]
1. `LearningSystem.__init__` L105 -> `ConceptSynthesisEngine` [CALL/LIVE_WIRED]
1. `LearningSystem.__init__` L137 -> `LearningEvidenceStore.__init__` [CALL/LIVE_WIRED]
1. `LearningSystem.__init__` L137 -> `LearningEvidenceStore` [CALL/LIVE_WIRED]
1. `LearningSystem.initialize` L150 -> `InvalidLifecycleTransition` [CALL/LIVE_WIRED]
1. `LearningSystem.initialize` L156 -> `LearningEvidenceStore.initialize` [CALL/LIVE_WIRED]
1. `LearningSystem.initialize` L157 -> `LearningEvidenceStore.restore_evidence_counts` [CALL/LIVE_WIRED]
1. `LearningSystem.get_health_status` L188 -> `HealthStatus` [CALL/LIVE_WIRED]
1. `LearningSystem._execute_pure_pipeline` L241 -> `ConceptSynthesisEngine.execute_learning` [CALL/LIVE_WIRED]
1. `LearningSystem.learn` L276 -> `InvalidLifecycleTransition` [CALL/LIVE_WIRED]
1. `LearningSystem.learn` L287 -> `LearningSystem._execute_pure_pipeline` [CALL/LIVE_WIRED]
1. `LearningSystem.learn` L298 -> `BudgetExceededError` [CALL/CONDITIONAL]
1. `LearningSystem.learn` L309 -> `LearningStatistics` [CALL/LIVE_WIRED]
1. `LearningSystem.learn` L319 -> `LearningSystem._update_cached_proposal_stats` [CALL/LIVE_WIRED]

Error path: 9 handler(s) degrade silently (lines 533, 549, 557, 590, 604, 659, 715, 723)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Core orchestrator of the Phase 10 Learning System. Obeys frozen timing pipelines and zero-trust invariants under strict DI layouts.*.
- [INFERRED] The file is a systems module wired through 29 in-scope import(s).
- [INFERRED] Its 9 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 37 verified out-edge(s) and 9 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- Violations found in this file:
- **BROAD_EXCEPT x8** at systems/learning/system.py:604, 533, 557, 590, 549, 659 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **DEFAULT_ZERO x1** at systems/learning/system.py:185 — coerces a missing value to 0.0, converting UNKNOWN into false certainty (Law 18) (Law 18 / 01 §3.3)
- **SILENT_EXCEPT_PASS x1** at systems/learning/system.py:715 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x8 @ 604,533,557,590,549,659,723,715); SQLITE_HANDLE(x2 @ 131,136); DEFAULT_ZERO(x1 @ 185); SILENT_EXCEPT_PASS(x1 @ 715).
- Dead callables in this file: `LearningSystem.name` L140, `LearningSystem.lifecycle_state` L144, `LearningSystem.initialize` L147, `LearningSystem.get_health_status` L171, `LearningSystem.process_feedback` L357, `LearningSystem.replay_by_cycle` L452, `LearningSystem.wire_sinks` L462.
- 9 conditional wire(s) fire only under feature/config guards: BudgetExceededError, ObjectNode, TruthMetadata, CycleLearningResult, LearningEvidenceStore.record_evidence.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 7 dead callable(s) sit inside an otherwise live module.


---

## `systems/learning/validation/validators.py`

### Q1. WHAT IS IT?

- Path: `systems/learning/validation/validators.py:1-69` (verified length 69 lines, 3462 bytes).
- Classes: `LearningInputValidator` L6-69 (bases: object, 2 methods).
- Owned state: module-level definitions only (1 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 1, out-edges: 10.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/learning/factory.py` x1 (e.g. `LearningInputValidator`).

Outgoing callees/channels: `CALL ValidationError` x10.

Evidence lines: `systems/learning/validation/validators.py:15 -> systems/learning/exceptions.py:ValidationError`, `systems/learning/validation/validators.py:32 -> systems/learning/exceptions.py:ValidationError`, `systems/learning/validation/validators.py:34 -> systems/learning/exceptions.py:ValidationError`, `systems/learning/validation/validators.py:43 -> systems/learning/exceptions.py:ValidationError`, `systems/learning/validation/validators.py:47 -> systems/learning/exceptions.py:ValidationError`, `systems/learning/validation/validators.py:51 -> systems/learning/exceptions.py:ValidationError`, `systems/learning/validation/validators.py:56 -> systems/learning/exceptions.py:ValidationError`, `systems/learning/validation/validators.py:61 -> systems/learning/exceptions.py:ValidationError`.

```mermaid
flowchart LR
  nLearningInputValidator["LearningInputValidator (L6-69)"]
  nLearningInputValidator_validate -->|"ValidationError"| t_nValidationErrorValidationError["ValidationError @systems/learning/exceptions.py"]
  nLearningInputValidator_validate_proposal -->|"ValidationError"| t_nValidationErrorValidationError["ValidationError @systems/learning/exceptions.py"]
  i_nLearningFactory_create_default_registrysystems_learning_fact["LearningFactory.create_default_registry"] --> nsystems_learning_validation_validators_py
```

### Q3. HOW DOES IT WORK?

Observed control-flow sequence (in source order):

1. `LearningInputValidator.validate` L15 -> `ValidationError` [CALL/LIVE_WIRED]
1. `LearningInputValidator.validate` L32 -> `ValidationError` [CALL/LIVE_WIRED]
1. `LearningInputValidator.validate` L34 -> `ValidationError` [CALL/LIVE_WIRED]
1. `LearningInputValidator.validate_proposal` L43 -> `ValidationError` [CALL/LIVE_WIRED]
1. `LearningInputValidator.validate_proposal` L47 -> `ValidationError` [CALL/LIVE_WIRED]
1. `LearningInputValidator.validate_proposal` L51 -> `ValidationError` [CALL/LIVE_WIRED]
1. `LearningInputValidator.validate_proposal` L56 -> `ValidationError` [CALL/LIVE_WIRED]
1. `LearningInputValidator.validate_proposal` L61 -> `ValidationError` [CALL/LIVE_WIRED]
1. `LearningInputValidator.validate_proposal` L67 -> `ValidationError` [CALL/LIVE_WIRED]
1. `LearningInputValidator.validate_proposal` L69 -> `ValidationError` [CALL/LIVE_WIRED]

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Validates structural parameters and type consistency of snapshots during ingestion.*.
- [INFERRED] The file is a systems module wired through 4 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 10 verified out-edge(s) and 1 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a pure translation boundary over a semantic World graph, versus in-module string parsing and intent regexes.
- Canon anchor: Laws 10, 11, 14, 15, 19 (meaning construction, learning by error) (`03 §4 learning; 04 §5 language boundary`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `LearningInputValidator.validate` L10, `LearningInputValidator.validate_proposal` L36.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 2 dead callable(s) sit inside an otherwise live module.

