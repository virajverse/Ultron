# Slice `s03_brain_builder` — Brain Builder & Assembly

**Files in slice:** 2 | **Lines:** 378 | **Verified edges:** 90 | **Dead callables:** 13

**Canon anchor:** Laws 5, 12, 13 (one brain, one World, integrated functions) — `01 §2 Unified Cognition`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `systems/__init__.py` | 26 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `systems/brain_builder.py` | 352 | 2 | 0 | 90 | 0 | 12 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
  nSG_COGNITION -.-> nSG_CONNECTOR
  nSG_COGNITION --> nSG_CONNECTOR
  nSG_COGNITION -.-> nSG_EXEC
  nSG_COGNITION --> nSG_EXEC
  nSG_COGNITION --> nSG_MEMORY_STORES
  nSG_COGNITION -.-> nSG_ROOT_BOOT
  nSG_COGNITION --> nSG_ROOT_BOOT
  nSG_COGNITION -.-> nSG_RUNTIME
```


---

## `systems/__init__.py`

### Q1. WHAT IS IT?

- Path: `systems/__init__.py:1-26` (verified length 26 lines, 976 bytes).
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

- Alternative design: dependency injection with a declared graph, versus imperative constructor wiring.
- Canon anchor: Laws 5, 12, 13 (one brain, one World, integrated functions) (`01 §2 Unified Cognition`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `systems/brain_builder.py`

### Q1. WHAT IS IT?

Module docstring: *==========================================================================  UNIVERSE #1 BRAIN — AUTHORITATIVE PRODUCTION BRAIN BUILDER & FACTORY =======================================================*

- Path: `systems/brain_builder.py:1-352` (verified length 352 lines, 16383 bytes).
- Classes: `SubsystemResolver` L18-133 (bases: object, 15 methods); `BrainBuilder` L135-352 (bases: object, 1 methods).
- Owned state: SQLite handle(s) ['custom_cbr_path = os.path.join(custom_dir, "cbr_cases.db")', 'custom_goals_path = os.path.join(custom_dir, "goals.db")', 'default_ltm = os.path.join(os.path.dirname(__file__), "long_term_memory", "data", "ltm_memory.db")', 'default_prod_ltm = os.path.normpath(os.path.join(os.path.dirname(__file__), "long_term_memory", "data", "ltm_memory.db"))']
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 90.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

Outgoing callees/channels: `CALL Brain.register_system` x17; `CALL GoalSystem.__init__` x2; `CALL GoalSystem` x2; `CALL ActuatorManager.register_actuator` x2; `CALL PerceptionConfig` x1; `CALL SensorFusion.__init__` x1; `CALL SensorFusion` x1; `CALL DetectorRegistry.__init__` x1; `CALL DetectorRegistry` x1; `CALL DetectorRegistry.register_detector` x1; `CALL DeepNeuralFaceDetector.__init__` x1; `CALL DeepNeuralFaceDetector` x1.

Evidence lines: `systems/brain_builder.py:35 -> models/cycle_models.py:PerceptionConfig`, `systems/brain_builder.py:41 -> systems/perception/pipeline/fusion.py:SensorFusion.__init__`, `systems/brain_builder.py:41 -> systems/perception/pipeline/fusion.py:SensorFusion`, `systems/brain_builder.py:42 -> systems/perception/system.py:DetectorRegistry.__init__`, `systems/brain_builder.py:42 -> systems/perception/system.py:DetectorRegistry`, `systems/brain_builder.py:45 -> systems/perception/system.py:DetectorRegistry.register_detector`, `systems/brain_builder.py:45 -> systems/perception/pipeline/face_detector.py:DeepNeuralFaceDetector.__init__`, `systems/brain_builder.py:45 -> systems/perception/pipeline/face_detector.py:DeepNeuralFaceDetector`.

```mermaid
flowchart LR
  nSubsystemResolver["SubsystemResolver (L18-133)"]
  nBrainBuilder["BrainBuilder (L135-352)"]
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

Error path: 8 handler(s) degrade silently (lines 46, 150, 250, 263, 268, 283, 344)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *==========================================================================  UNIVERSE #1 BRAIN — AUTHORITATIVE PRODUCTION BRAIN BUILDER & FACTORY =======================================================*.
- [INFERRED] Class-level contract: *Production Subsystem Resolver. Directly loads real production implementations for all 16 Cognitive Subsystems and wires their configuration contracts.*.
- [INFERRED] The file is a systems module wired through 37 in-scope import(s).
- [INFERRED] Its 8 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 90 verified out-edge(s) and 0 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: dependency injection with a declared graph, versus imperative constructor wiring.
- Canon anchor: Laws 5, 12, 13 (one brain, one World, integrated functions) (`01 §2 Unified Cognition`).
- Violations found in this file:
- **BROAD_EXCEPT x7** at systems/brain_builder.py:46, 150, 268, 283, 344, 250 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))
- **SILENT_EXCEPT_PASS x1** at systems/brain_builder.py:46 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: BROAD_EXCEPT(x7 @ 46,150,268,283,344,250,263); SQLITE_HANDLE(x4 @ 71,163,168,169); SILENT_EXCEPT_PASS(x1 @ 46).
- Dead callables in this file: `SubsystemResolver.get_attention_system` L54, `SubsystemResolver.get_working_memory_system` L61, `SubsystemResolver.get_world_model_system` L78, `SubsystemResolver.get_prediction_system` L83, `SubsystemResolver.get_goals_system` L88, `SubsystemResolver.get_values_system` L95, `SubsystemResolver.get_decision_engine` L100, `SubsystemResolver.get_learning_system` L105, `SubsystemResolver.get_identity_system` L110, `SubsystemResolver.get_language_system` L115.
- 26 conditional wire(s) fire only under feature/config guards: DetectorRegistry.register_detector, DeepNeuralFaceDetector.__init__, DeepNeuralFaceDetector, ConnectorDeviceAdapter.__init__, ConnectorDeviceAdapter.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 13 dead callable(s) sit inside an otherwise live module.

