# Slice `s01_models` — Models / DTO Contracts

**Files in slice:** 9 | **Lines:** 2337 | **Verified edges:** 0 | **Dead callables:** 8

**Canon anchor:** Laws 3, 9, 12, 18 (single World, explicit uncertainty) — `01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`

## Slice file table

| # | File | Lines | Classes | Funcs | Out-edges | In-edges | Findings | Read method |
|---|---|---|---|---|---|---|---|---|
| 1 | `models/__init__.py` | 55 | 0 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 2 | `models/cognitive_state.py` | 43 | 2 | 0 | 0 | 0 | 0 | AST_FULL_SCAN |
| 3 | `models/continuity_models.py` | 71 | 2 | 0 | 0 | 2 | 0 | AST_FULL_SCAN |
| 4 | `models/cycle_models.py` | 1073 | 90 | 1 | 0 | 226 | 0 | AST_FULL_SCAN |
| 5 | `models/ear_models.py` | 221 | 16 | 1 | 0 | 5 | 0 | AST_FULL_SCAN |
| 6 | `models/knowledge_rep.py` | 361 | 27 | 0 | 0 | 94 | 0 | AST_FULL_SCAN |
| 7 | `models/manipulator_models.py` | 145 | 10 | 0 | 0 | 30 | 0 | AST_FULL_SCAN |
| 8 | `models/model_registry.py` | 166 | 2 | 0 | 0 | 7 | 3 | AST_FULL_SCAN |
| 9 | `models/telemetry_models.py` | 202 | 20 | 0 | 0 | 5 | 0 | AST_FULL_SCAN |

## Slice-level signal & state graph

```mermaid
flowchart LR
```


---

## `models/__init__.py`

### Q1. WHAT IS IT?

- Path: `models/__init__.py:1-55` (verified length 55 lines, 1115 bytes).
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
- [INFERRED] The file is a models module wired through 50 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, versus hand-written dataclasses.
- Canon anchor: Laws 3, 9, 12, 18 (single World, explicit uncertainty) (`01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `models/cognitive_state.py`

### Q1. WHAT IS IT?

Module docstring: *Canonical Cognitive and System State Enums. Pure foundational models — Zero Runtime dependencies.*

- Path: `models/cognitive_state.py:1-43` (verified length 43 lines, 950 bytes).
- Classes: `CognitiveStateEnum` L8-16 (bases: Enum, 0 methods); `SystemStateEnum` L18-41 (bases: Enum, 0 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 0, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers: **none** inside the audited scope (rooted module or dead code).

```mermaid
flowchart LR
  nCognitiveStateEnum["CognitiveStateEnum (L8-16)"]
  nSystemStateEnum["SystemStateEnum (L18-41)"]
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Canonical Cognitive and System State Enums. Pure foundational models — Zero Runtime dependencies.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 0 in-edge(s) confirm the module is not on any live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, versus hand-written dataclasses.
- Canon anchor: Laws 3, 9, 12, 18 (single World, explicit uncertainty) (`01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `models/continuity_models.py`

### Q1. WHAT IS IT?

Module docstring: *Executive Continuity & State Orchestration Data Models. Provides lightweight reference-based snapshotting, dynamic activity indicators, and context structures for cognitive interrupts and adaptive res*

- Path: `models/continuity_models.py:1-71` (verified length 71 lines, 3069 bytes).
- Classes: `ExecutiveSnapshot` L13-56 (bases: object, 1 methods); `ResumptionResult` L60-71 (bases: object, 0 methods).
- Owned state: module-level definitions only (2 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 2, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x2 (e.g. `ExecutiveSnapshot`).

```mermaid
flowchart LR
  nExecutiveSnapshot["ExecutiveSnapshot (L13-56)"]
  nResumptionResult["ResumptionResult (L60-71)"]
  i_nExecutive_preserve_executive_snapshotsystems_executive_execu["Executive.preserve_executive_snapshot"] --> nmodels_continuity_models_py
  i_nExecutive_adaptive_resume_protocolsystems_executive_executiv["Executive.adaptive_resume_protocol"] --> nmodels_continuity_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Executive Continuity & State Orchestration Data Models. Provides lightweight reference-based snapshotting, dynamic activity indicators, and context structures for cognitive interrupts and adaptive res*.
- [INFERRED] Class-level contract: *Lightweight, immutable reference snapshot of the Executive state vector at an interrupt boundary. Stores UUID references, pointers, and numeric vectors rather than heavy object duplicates. Enables zer*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 2 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, versus hand-written dataclasses.
- Canon anchor: Laws 3, 9, 12, 18 (single World, explicit uncertainty) (`01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `models/cycle_models.py`

### Q1. WHAT IS IT?

- Path: `models/cycle_models.py:1-1073` (verified length 1073 lines, 34584 bytes).
- Classes: `CognitiveInfo` L10-13 (bases: object, 0 methods); `PerceivedReality` L16-18 (bases: object, 0 methods); `FocusedInformation` L54-61 (bases: object, 1 methods); `UnderstandingResult` L66-68 (bases: object, 0 methods); `CognitiveState` L71-73 (bases: object, 0 methods); `MemoryResult` L76-77 (bases: object, 0 methods); `WorldModelRepresentation` L80-82 (bases: object, 0 methods); `RankedAlternative` L85-88 (bases: object, 0 methods); `GoalEvaluationResult` L93-94 (bases: object, 0 methods); `PrioritizedIntent` L97-99 (bases: object, 0 methods); `CandidateDecision` L102-108 (bases: object, 0 methods); `ApprovedDecision` L111-115 (bases: object, 0 methods).
- Module functions: `fuse_perceived_realities()` L20.
- Owned state: module-level definitions only (90 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 226, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x44 (e.g. `PerceivedReality`); `systems/world_model/system.py` x14 (e.g. `EntityType`); `systems/attention/system.py` x13 (e.g. `AttentionConfig`); `systems/executive/connector_device_adapter.py` x11 (e.g. `ObservedOutcome`); `systems/perception/pipeline/builder.py` x11 (e.g. `PerceptionProvenance`); `systems/executive/device_adapters.py` x7 (e.g. `BodyCapabilities`); `systems/executive/cognitive_orchestrator.py` x5 (e.g. `CognitiveState`); `systems/perception/pipeline/fusion.py` x5 (e.g. `SensorTimeSync`); `systems/perception/system.py` x5 (e.g. `PerceptionContext`); `systems/learning/system.py` x4 (e.g. `HealthStatus`).

```mermaid
flowchart LR
  nCognitiveInfo["CognitiveInfo (L10-13)"]
  nPerceivedReality["PerceivedReality (L16-18)"]
  nFocusedInformation["FocusedInformation (L54-61)"]
  nUnderstandingResult["UnderstandingResult (L66-68)"]
  nCognitiveState["CognitiveState (L71-73)"]
  nMemoryResult["MemoryResult (L76-77)"]
  nWorldModelRepresentation["WorldModelRepresentation (L80-82)"]
  nRankedAlternative["RankedAlternative (L85-88)"]
  nGoalEvaluationResult["GoalEvaluationResult (L93-94)"]
  nPrioritizedIntent["PrioritizedIntent (L97-99)"]
  nCandidateDecision["CandidateDecision (L102-108)"]
  nApprovedDecision["ApprovedDecision (L111-115)"]
  nActionRequest["ActionRequest (L118-122)"]
  nObservedOutcome["ObservedOutcome (L125-128)"]
  nfuse_perceived_realities(["fuse_perceived_realities() L20"])
  i_nBootManager__phase8_first_observation_and_prediction_continu["BootManager._phase8_first_observation_and_prediction_continuity"] --> nmodels_cycle_models_py
  i_nBrain_thinkbrain_py_231____models_cycle_models_py_ObservedOu["Brain.think"] --> nmodels_cycle_models_py
  i_nBrain_run_cyclebrain_py_277____models_cycle_models_py_Observ["Brain.run_cycle"] --> nmodels_cycle_models_py
  i_nBrain_stimulatebrain_py_294____models_cycle_models_py_Cognit["Brain.stimulate"] --> nmodels_cycle_models_py
  i_nmaincli_chat_py_38____models_cycle_models_py_CognitiveInfo["main"] --> nmodels_cycle_models_py
  i_ndebugdebug_goal_py_21____models_cycle_models_py_CognitiveInf["debug"] --> nmodels_cycle_models_py
  i_nMind___init__mind_py_18____models_cycle_models_py_CognitiveS["Mind.__init__"] --> nmodels_cycle_models_py
  i_nMind_transition_tomind_py_28____models_cycle_models_py_Cogni["Mind.transition_to"] --> nmodels_cycle_models_py
  i_nSelf___init__self_py_25____models_cycle_models_py_SelfConfig["Self.__init__"] --> nmodels_cycle_models_py
  i_nSelf_get_stateself_py_145____models_cycle_models_py_SelfStat["Self.get_state"] --> nmodels_cycle_models_py
  i_nUltronConsole_process_inputultron_cli_py_438____models_cycle["UltronConsole.process_input"] --> nmodels_cycle_models_py
  i_nUltronConsole_run_benchmarkultron_cli_py_531____models_cycle["UltronConsole.run_benchmark"] --> nmodels_cycle_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Multidimensional context matrix containing cognitive states used to bias retrieval. Immutable to guarantee safety under concurrent operations.*.
- [INFERRED] The file is a models module wired through 6 in-scope import(s).
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 226 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, versus hand-written dataclasses.
- Canon anchor: Laws 3, 9, 12, 18 (single World, explicit uncertainty) (`01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `models/ear_models.py`

### Q1. WHAT IS IT?

Module docstring: *Canonical Ear Organ dataclasses, state enums, and telemetry structures. Pure models layer — Zero Runtime dependencies.*

- Path: `models/ear_models.py:1-221` (verified length 221 lines, 6744 bytes).
- Classes: `MicState` L12-16 (bases: Enum, 0 methods); `ClockSync` L22-26 (bases: object, 0 methods); `AcousticSpecs` L29-35 (bases: object, 0 methods); `EnvironmentalAcoustics` L38-43 (bases: object, 0 methods); `EarDiagnostics` L46-52 (bases: object, 0 methods); `MotionEstimate` L55-58 (bases: object, 0 methods); `MicrophoneArrayGeometry` L61-65 (bases: object, 0 methods); `MicrophoneProfile` L68-77 (bases: object, 0 methods); `LiveMicrophoneState` L80-92 (bases: object, 0 methods); `RawAudioPayload` L95-116 (bases: object, 0 methods); `AudioFrame` L119-133 (bases: object, 0 methods); `CochleaPayload` L136-145 (bases: object, 0 methods).
- Module functions: `clock_sync_factory()` L18.
- Owned state: module-level definitions only (16 classes, 1 functions)
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `Connector/adapters/audio.py` x5 (e.g. `MicrophoneProfile`).

```mermaid
flowchart LR
  nMicState["MicState (L12-16)"]
  nClockSync["ClockSync (L22-26)"]
  nAcousticSpecs["AcousticSpecs (L29-35)"]
  nEnvironmentalAcoustics["EnvironmentalAcoustics (L38-43)"]
  nEarDiagnostics["EarDiagnostics (L46-52)"]
  nMotionEstimate["MotionEstimate (L55-58)"]
  nMicrophoneArrayGeometry["MicrophoneArrayGeometry (L61-65)"]
  nMicrophoneProfile["MicrophoneProfile (L68-77)"]
  nLiveMicrophoneState["LiveMicrophoneState (L80-92)"]
  nRawAudioPayload["RawAudioPayload (L95-116)"]
  nAudioFrame["AudioFrame (L119-133)"]
  nCochleaPayload["CochleaPayload (L136-145)"]
  nAcousticFingerprint["AcousticFingerprint (L148-155)"]
  nAcousticConfidenceMap["AcousticConfidenceMap (L158-164)"]
  nclock_sync_factory(["clock_sync_factory() L18"])
  i_nAudioAdapter___init__Connector_adapters_audio_py_70____model["AudioAdapter.__init__"] --> nmodels_ear_models_py
  i_nAudioAdapter__build_payload_from_pcmConnector_adapters_audio["AudioAdapter._build_payload_from_pcm"] --> nmodels_ear_models_py
  i_nAudioAdapter__build_payload_from_pcmConnector_adapters_audio["AudioAdapter._build_payload_from_pcm"] --> nmodels_ear_models_py
  i_nAudioAdapter__get_dispatch_payloadConnector_adapters_audio_p["AudioAdapter._get_dispatch_payload"] --> nmodels_ear_models_py
  i_nAudioAdapter__get_dispatch_payloadConnector_adapters_audio_p["AudioAdapter._get_dispatch_payload"] --> nmodels_ear_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Canonical Ear Organ dataclasses, state enums, and telemetry structures. Pure models layer — Zero Runtime dependencies.*.
- [INFERRED] Class-level contract: *Synchronized timestamps across Sensor, Ear processing, and CPU System clocks.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, versus hand-written dataclasses.
- Canon anchor: Laws 3, 9, 12, 18 (single World, explicit uncertainty) (`01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `AcousticObservationPacket.packet_uuid` L197, `AcousticObservationPacket.environmental_acoustics` L201, `clock_sync_factory` L18.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 3 dead callable(s) sit inside an otherwise live module.


---

## `models/knowledge_rep.py`

### Q1. WHAT IS IT?

- Path: `models/knowledge_rep.py:1-361` (verified length 361 lines, 13093 bytes).
- Classes: `TruthSourceEnum` L14-32 (bases: Enum, 1 methods); `TruthStatusEnum` L35-55 (bases: Enum, 1 methods); `PolicyMutabilityEnum` L58-70 (bases: Enum, 1 methods); `EpistemicQueryResponse` L74-84 (bases: object, 0 methods); `NodeLifecycleState` L92-105 (bases: Enum, 0 methods); `ConfidenceVector` L113-123 (bases: object, 0 methods); `TruthMetadata` L131-134 (bases: object, 0 methods); `KnowledgeNode` L142-180 (bases: object, 0 methods); `ObjectNode` L188-190 (bases: KnowledgeNode, 0 methods); `EventNode` L194-196 (bases: KnowledgeNode, 0 methods); `RelationNode` L200-203 (bases: KnowledgeNode, 0 methods); `ConceptNode` L207-212 (bases: KnowledgeNode, 1 methods).
- Owned state: module-level definitions only (27 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 94, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x14 (e.g. `ObservationNode.__init__`); `systems/long_term_memory/bootstrap.py` x12 (e.g. `TruthSourceEnum.from_string`); `systems/long_term_memory/store/sqlite_engine.py` x8 (e.g. `TruthMetadata`); `systems/perception/pipeline/builder.py` x6 (e.g. `ObjectNode`); `systems/long_term_memory/abstraction.py` x5 (e.g. `CandidateAbstractionNode`); `systems/goal/factory.py` x4 (e.g. `TruthMetadata`); `systems/learning/system.py` x4 (e.g. `ObjectNode`); `systems/long_term_memory/pipeline/acquisition.py` x4 (e.g. `ConfidenceVector`); `systems/maintenance/curiosity.py` x4 (e.g. `GoalNode`); `systems/language/foundation/lexical_store.py` x3 (e.g. `TruthSourceEnum.from_string`).

```mermaid
flowchart LR
  nTruthSourceEnum["TruthSourceEnum (L14-32)"]
  nTruthStatusEnum["TruthStatusEnum (L35-55)"]
  nPolicyMutabilityEnum["PolicyMutabilityEnum (L58-70)"]
  nEpistemicQueryResponse["EpistemicQueryResponse (L74-84)"]
  nNodeLifecycleState["NodeLifecycleState (L92-105)"]
  nConfidenceVector["ConfidenceVector (L113-123)"]
  nTruthMetadata["TruthMetadata (L131-134)"]
  nKnowledgeNode["KnowledgeNode (L142-180)"]
  nObjectNode["ObjectNode (L188-190)"]
  nEventNode["EventNode (L194-196)"]
  nRelationNode["RelationNode (L200-203)"]
  nConceptNode["ConceptNode (L207-212)"]
  nBeliefNode["BeliefNode (L216-218)"]
  nGoalNode["GoalNode (L222-231)"]
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2513["Executive._run_cycle_core"] --> nmodels_knowledge_rep_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2519["Executive._run_cycle_core"] --> nmodels_knowledge_rep_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2527["Executive._run_cycle_core"] --> nmodels_knowledge_rep_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2532["Executive._run_cycle_core"] --> nmodels_knowledge_rep_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2557["Executive._run_cycle_core"] --> nmodels_knowledge_rep_py
  i_nExecutive__run_cycle_coresystems_executive_executive_py_2563["Executive._run_cycle_core"] --> nmodels_knowledge_rep_py
  i_nExecutive__synchronize_subsystemssystems_executive_executive["Executive._synchronize_subsystems"] --> nmodels_knowledge_rep_py
  i_nExecutive__synchronize_subsystemssystems_executive_executive["Executive._synchronize_subsystems"] --> nmodels_knowledge_rep_py
  i_nExecutive__synchronize_subsystemssystems_executive_executive["Executive._synchronize_subsystems"] --> nmodels_knowledge_rep_py
  i_nExecutive__synchronize_subsystemssystems_executive_executive["Executive._synchronize_subsystems"] --> nmodels_knowledge_rep_py
  i_nExecutive__persist_language_learning_proposalssystems_execut["Executive._persist_language_learning_proposals"] --> nmodels_knowledge_rep_py
  i_nExecutive__persist_language_learning_proposalssystems_execut["Executive._persist_language_learning_proposals"] --> nmodels_knowledge_rep_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *no module docstring*.
- [INFERRED] Class-level contract: *Structured dynamic fallback for epistemic concept queries. Returned when a queried concept or entity has no empirical evidence in storage. Enforces Reality Preservation: prevents LLM/bot hallucination*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 94 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, versus hand-written dataclasses.
- Canon anchor: Laws 3, 9, 12, 18 (single World, explicit uncertainty) (`01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.
- Dead callables in this file: `ConceptNode.name` L211.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 1 dead callable(s) sit inside an otherwise live module.


---

## `models/manipulator_models.py`

### Q1. WHAT IS IT?

Module docstring: *Canonical Manipulator Organ dataclasses, primitive enums, and motor feedback structures. Pure models layer — Zero Runtime dependencies.*

- Path: `models/manipulator_models.py:1-145` (verified length 145 lines, 4682 bytes).
- Classes: `PrimitiveCategory` L12-16 (bases: Enum, 0 methods); `PrimitiveType` L18-46 (bases: Enum, 0 methods); `ManipulatorStateEnum` L48-57 (bases: Enum, 0 methods); `MotorActionToken` L60-65 (bases: object, 0 methods); `ManipulationContext` L68-75 (bases: object, 0 methods); `MovementPrimitive` L78-86 (bases: object, 0 methods); `ManipulatorCommand` L89-97 (bases: object, 0 methods); `MotorFeedback` L100-109 (bases: object, 0 methods); `VerificationResult` L112-120 (bases: object, 0 methods); `ExecutionJournalEntry` L123-132 (bases: object, 0 methods).
- Owned state: module-level definitions only (10 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 30, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `ultron_cli.py` x24 (e.g. `MovementPrimitive`); `systems/executive/connector_device_adapter.py` x3 (e.g. `MovementPrimitive`); `Connector/actuators/verification_engine.py` x3 (e.g. `VerificationResult`).

```mermaid
flowchart LR
  nPrimitiveCategory["PrimitiveCategory (L12-16)"]
  nPrimitiveType["PrimitiveType (L18-46)"]
  nManipulatorStateEnum["ManipulatorStateEnum (L48-57)"]
  nMotorActionToken["MotorActionToken (L60-65)"]
  nManipulationContext["ManipulationContext (L68-75)"]
  nMovementPrimitive["MovementPrimitive (L78-86)"]
  nManipulatorCommand["ManipulatorCommand (L89-97)"]
  nMotorFeedback["MotorFeedback (L100-109)"]
  nVerificationResult["VerificationResult (L112-120)"]
  nExecutionJournalEntry["ExecutionJournalEntry (L123-132)"]
  i_nUltronConsole_execute_mouse_moveultron_cli_py_126____models_["UltronConsole.execute_mouse_move"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_mouse_moveultron_cli_py_133____models_["UltronConsole.execute_mouse_move"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_mouse_moveultron_cli_py_134____models_["UltronConsole.execute_mouse_move"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_mouse_clickultron_cli_py_146____models["UltronConsole.execute_mouse_click"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_mouse_clickultron_cli_py_153____models["UltronConsole.execute_mouse_click"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_mouse_clickultron_cli_py_154____models["UltronConsole.execute_mouse_click"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_keyboard_keyultron_cli_py_165____model["UltronConsole.execute_keyboard_key"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_keyboard_keyultron_cli_py_171____model["UltronConsole.execute_keyboard_key"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_keyboard_keyultron_cli_py_172____model["UltronConsole.execute_keyboard_key"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_keyboard_typeultron_cli_py_183____mode["UltronConsole.execute_keyboard_type"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_keyboard_typeultron_cli_py_189____mode["UltronConsole.execute_keyboard_type"] --> nmodels_manipulator_models_py
  i_nUltronConsole_execute_keyboard_typeultron_cli_py_190____mode["UltronConsole.execute_keyboard_type"] --> nmodels_manipulator_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Canonical Manipulator Organ dataclasses, primitive enums, and motor feedback structures. Pure models layer — Zero Runtime dependencies.*.
- [INFERRED] Class-level contract: *Immutable token tracking an action from Planning to Learning.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 30 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, versus hand-written dataclasses.
- Canon anchor: Laws 3, 9, 12, 18 (single World, explicit uncertainty) (`01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.


---

## `models/model_registry.py`

### Q1. WHAT IS IT?

Module docstring: *model_registry.py — Canonical Process-Wide ML/Embedding Model Instance Registry & Telemetry =============================================================================================  Responsibilit*

- Path: `models/model_registry.py:1-166` (verified length 166 lines, 6562 bytes).
- Classes: `ModelInstanceRecord` L31-60 (bases: object, 1 methods); `CanonicalModelRegistry` L63-165 (bases: object, 6 methods).
- Owned state: instance attributes `CanonicalModelRegistry._models` L71, `CanonicalModelRegistry._registry_lock` L72
- Concurrency evidence: none detected
- In-edges: 7, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/long_term_memory/store/embedding.py` x3 (e.g. `CanonicalModelRegistry.get_instance`); `systems/language/pipeline/fast_semantic_model.py` x2 (e.g. `CanonicalModelRegistry.get_instance`); `Runtime/organs/eye/detection_adapter.py` x1 (e.g. `CanonicalModelRegistry.get_instance`); `Runtime/organs/eye/retina.py` x1 (e.g. `CanonicalModelRegistry.get_instance`).

```mermaid
flowchart LR
  nModelInstanceRecord["ModelInstanceRecord (L31-60)"]
  nCanonicalModelRegistry["CanonicalModelRegistry (L63-165)"]
  i_nFastSemanticModel__load_modelsystems_language_pipeline_fast_["FastSemanticModel._load_model"] --> nmodels_model_registry_py
  i_nFastSemanticModel_encodesystems_language_pipeline_fast_seman["FastSemanticModel.encode"] --> nmodels_model_registry_py
  i_nLocalJinaEmbeddingProvider__init_local_enginesystems_long_te["LocalJinaEmbeddingProvider._init_local_engine"] --> nmodels_model_registry_py
  i_nLocalJinaEmbeddingProvider_get_embeddingsystems_long_term_me["LocalJinaEmbeddingProvider.get_embedding"] --> nmodels_model_registry_py
  i_nLocalJinaEmbeddingProvider_get_embeddingsystems_long_term_me["LocalJinaEmbeddingProvider.get_embedding"] --> nmodels_model_registry_py
  i_nYoloDetectionAdapter_initializeRuntime_organs_eye_detection_["YoloDetectionAdapter.initialize"] --> nmodels_model_registry_py
  i_nRetinaProcessorWrapper___init__Runtime_organs_eye_retina_py_["RetinaProcessorWrapper.__init__"] --> nmodels_model_registry_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: 2 handler(s) degrade silently (line 120)

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *model_registry.py — Canonical Process-Wide ML/Embedding Model Instance Registry & Telemetry =============================================================================================  Responsibilit*.
- [INFERRED] Class-level contract: *Process-wide thread-safe registry ensuring identical model configurations share one runtime instance.*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] Its 2 exception handler(s) keep it alive when a dependency is absent.
- Evidence: 0 verified out-edge(s) and 7 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, versus hand-written dataclasses.
- Canon anchor: Laws 3, 9, 12, 18 (single World, explicit uncertainty) (`01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`).
- Violations found in this file:
- **SILENT_EXCEPT_PASS x1** at models/model_registry.py:120 — swallows the exception with `pass`; no error signal reaches Attention or Learning (Law 15) (Law 15 (error is information))
- **BROAD_EXCEPT x1** at models/model_registry.py:120 — catches `Exception`, which hides programming errors as if they were handled conditions (Law 15 (error attribution lost))

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- Defect ledger: MODEL_WEIGHTS(x1 @ 7); SILENT_EXCEPT_PASS(x1 @ 120); BROAD_EXCEPT(x1 @ 120).
- Dead callables in this file: `CanonicalModelRegistry.get_or_load` L81, `CanonicalModelRegistry.get_telemetry` L143, `CanonicalModelRegistry.get_record` L148, `CanonicalModelRegistry.record_inference` L152.

### Q7. CLEAN REDESIGN DISPOSITION

**REFACTOR_AND_UNIFY** — 4 dead callable(s) sit inside an otherwise live module.


---

## `models/telemetry_models.py`

### Q1. WHAT IS IT?

Module docstring: *Master Production Telemetry Data Models for Universe #1 Brain Engine Defines BaseSubsystemTelemetry and 17 Production Telemetry Exporters for all Brain subsystems. Zero synthetic formulas or mock valu*

- Path: `models/telemetry_models.py:1-202` (verified length 202 lines, 6054 bytes).
- Classes: `BaseSubsystemTelemetry` L12-19 (bases: object, 0 methods); `FaultTelemetry` L23-29 (bases: BaseSubsystemTelemetry, 0 methods); `ExecutiveTelemetry` L33-51 (bases: BaseSubsystemTelemetry, 0 methods); `PlannerTelemetry` L55-63 (bases: BaseSubsystemTelemetry, 0 methods); `PerceptionTelemetry` L67-76 (bases: BaseSubsystemTelemetry, 0 methods); `WorkingMemoryTelemetry` L80-85 (bases: BaseSubsystemTelemetry, 0 methods); `MemoryTelemetry` L89-94 (bases: BaseSubsystemTelemetry, 0 methods); `WorldModelTelemetry` L98-103 (bases: BaseSubsystemTelemetry, 0 methods); `PredictionTelemetry` L107-111 (bases: BaseSubsystemTelemetry, 0 methods); `GoalTelemetry` L115-119 (bases: BaseSubsystemTelemetry, 0 methods); `ValueTelemetry` L123-126 (bases: BaseSubsystemTelemetry, 0 methods); `LearningTelemetry` L130-138 (bases: BaseSubsystemTelemetry, 0 methods).
- Owned state: module-level definitions only (20 classes, 0 functions)
- Concurrency evidence: none detected
- In-edges: 5, out-edges: 0.

### Q2. HOW IS IT WIRED & CONNECTED?

Incoming callers (verified): `systems/executive/executive.py` x5 (e.g. `ExecutiveTelemetry`).

```mermaid
flowchart LR
  nBaseSubsystemTelemetry["BaseSubsystemTelemetry (L12-19)"]
  nFaultTelemetry["FaultTelemetry (L23-29)"]
  nExecutiveTelemetry["ExecutiveTelemetry (L33-51)"]
  nPlannerTelemetry["PlannerTelemetry (L55-63)"]
  nPerceptionTelemetry["PerceptionTelemetry (L67-76)"]
  nWorkingMemoryTelemetry["WorkingMemoryTelemetry (L80-85)"]
  nMemoryTelemetry["MemoryTelemetry (L89-94)"]
  nWorldModelTelemetry["WorldModelTelemetry (L98-103)"]
  nPredictionTelemetry["PredictionTelemetry (L107-111)"]
  nGoalTelemetry["GoalTelemetry (L115-119)"]
  nValueTelemetry["ValueTelemetry (L123-126)"]
  nLearningTelemetry["LearningTelemetry (L130-138)"]
  nIdentityTelemetry["IdentityTelemetry (L142-145)"]
  nLanguageTelemetry["LanguageTelemetry (L149-157)"]
  i_nExecutive___init__systems_executive_executive_py_289____mode["Executive.__init__"] --> nmodels_telemetry_models_py
  i_nExecutive_request_decisionsystems_executive_executive_py_462["Executive.request_decision"] --> nmodels_telemetry_models_py
  i_nExecutive_request_decisionsystems_executive_executive_py_463["Executive.request_decision"] --> nmodels_telemetry_models_py
  i_nExecutive_request_decisionsystems_executive_executive_py_464["Executive.request_decision"] --> nmodels_telemetry_models_py
  i_nExecutive_request_decisionsystems_executive_executive_py_465["Executive.request_decision"] --> nmodels_telemetry_models_py
```

### Q3. HOW DOES IT WORK?

No outgoing call was resolved inside the audited scope; execution is pure local computation or an unresolved dynamic dispatch.

Error path: no exception handler observed in this file

### Q4. WHY DOES IT EXIST & WORK THIS EXACT WAY?

- [INFERRED] Stated intent: *Master Production Telemetry Data Models for Universe #1 Brain Engine Defines BaseSubsystemTelemetry and 17 Production Telemetry Exporters for all Brain subsystems. Zero synthetic formulas or mock valu*.
- [INFERRED] No in-scope module imports this file directly; it sits at the edge of the audited graph and is reached only through dynamic lookup or out-of-scope callers.
- [INFERRED] It has no exception handler, so a failing dependency propagates.
- Evidence: 0 verified out-edge(s) and 5 in-edge(s) confirm the module is on a live path.

### Q5. WHY NOT ANOTHER APPROACH + CANON COMPARISON

- Alternative design: a schema-first contract package (Pydantic/protobuf) generated from docs/05 envelopes, versus hand-written dataclasses.
- Canon anchor: Laws 3, 9, 12, 18 (single World, explicit uncertainty) (`01 §3.3 epistemic lifecycle; 05 §2.2 ObservationEnvelope`).
- No canon violation pattern matched in this file's source.

### Q6. WHAT BREAKS, BYPASSES, OR DRIFTS?

- No static defect pattern matched.

### Q7. CLEAN REDESIGN DISPOSITION

**KEEP_IN_CLEAN_DESIGN** — verified live wiring with no fabricated defaults.

