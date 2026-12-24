# ULTRON: CORE ARCHITECTURE & FORENSIC REALITY CONTEXT (GROUND TRUTH)
**Version:** 3.1.0-CONSTITUTIONAL-FORENSIC  
**Status:** AUTHORITATIVE OPERATIONAL CONTEXT & PERMANENT GROUND TRUTH  
**Audited Sources:** `Forensics/` (Brain & Runtime ledgers, baselines, benchmarks), `canonical mission document.md`, `Docs/`, `Runtime/`, `Connector/`, `systems/`  
**Core Invariant:** 100% Reality Preservation, Source-Derived Ground Truth, Zero Hallucination, Zero Hardcoding, Zero Fake Mocks, No Runtime LLM Dependency.

---

## 1. High-Level Architectural Identity: What Ultron Really Is

Ultron is **NOT** a chatbot wrapper, prompt pipeline, or an external LLM consumer.  
Ultron is a **fully integrated, biological-cognitive Artificial General Intelligence (AGI) architecture** designed for embodied, real-world autonomy, physical interaction, and lifelong experiential learning.

### The Fundamental Separation Principle:
- **Code defines HOW Ultron thinks and acts:** Fixed mechanisms, biological algorithms, mathematical scoring, state machines, and constitutional safety gates. Code is immutable at runtime.
- **Databases define WHAT Ultron knows and believes:** Ontologies, self-model, physical concepts, causal mechanisms, case blueprints, episodic experiences, and beliefs. The database continuously updates and expands through direct perception and learning.

```
┌────────────────────────────────────────────────────────────────────────┐
│                        BRAIN COGNITIVE SYSTEM                          │
│   (18 Cognitive Subsystems: Executive, Perception, World Model,        │
│    Causal Reasoning, Prediction, Goal HTN, Value, Decision,            │
│    Foundation Language, Experiential Learning, LTM, etc.)              │
└───────────────────────────────────▲────────────────────────────────────┘
                                    │ Bidirectional Cognitive Ingress / Egress
                                    │ (Readings, Intent, Approved Actions)
┌───────────────────────────────────▼────────────────────────────────────┐
│                           CONNECTOR BOUNDARY                           │
│   (EventBus, Adapters, Protocol Serialization, Bridge Decoupling)      │
└───────────────────────────────────▲────────────────────────────────────┘
                                    │ Low-Level Organ Streams & Actuation
┌───────────────────────────────────▼────────────────────────────────────┐
│                             RUNTIME LAYER                              │
│   (Platform OS APIs, Hardware Discovery, Registries, 4 Organs)         │
│   - Eye Organ (Retina + Vision)       - Ear Organ (Cochlea + Auditory) │
│   - Mouth Organ (Acoustic Vocalizer)  - Manipulator (Actuators/Motors) │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Organs & Scaffolding Teacher Tools: The Peripheral Layer

In Ultron, external machine learning models (such as YOLO, MediaPipe, EasyOCR, Depth-Anything, Whisper) are **NOT** the brain. They act strictly as **TEACHERS and SCAFFOLDING** for the biological organs.

### 2.1 The Eye Organ (`Runtime/organs/eye/`)
- **Native Biological Retina:** Powered by a compiled C++ PyBind11 native extension (`eye_core.pyd`, 399 KB) with Python fallback. Generates 9 fundamental mathematical descriptor groups: luminance, biological contrast, spatial edges, color histograms, surface texture, optical motion vectors, melanopsin circadian signals, and saliency maps.
- **Decoupled Asynchronous Teacher Architecture (`AsyncTeacherManager` & `TeacherWorker`):**
  - Biological visual frame processing operates at real-time speeds ($25\text{–}30\text{ FPS}$, $<0.20\text{ ms}$ compute latency).
  - Heavy teacher models run asynchronously on dedicated background threads (`Brain.Eye.Teacher.*`):
    - **`YOLOv8x`** (`models/weights/vision/yolov8x.pt`, FP16 CUDA): Spatial object proposals.
    - **`MediaPipe`** (`models/weights/mediapipe/hand_landmarker.task`): 3D hand keypoints and skeletal landmarks.
    - **`EasyOCR`**: Text candidate bounding boxes.
    - **`Depth-Anything`**: Dense monocular 3D distance grids.
    - **`YuNet` + `SFace`**: Facial detection and 128d biometric cosine embeddings (anchors for Viraj, Aman, Harsh).
  - **Zero-Blocking Ingress:** Frames are dispatched to teacher workers in $<0.01\text{ ms}$ using a bounded queue ($\text{size}=1$, $\text{DROP\_OLDEST}$ policy).
  - **Late-Binding Evidence Fusion:** When teacher inferences finish, their proposals are late-bound into the visual representation buffer as `TeacherEvidence`. Stale evidence (`frame_id < latest_seen`) is discarded, and ambiguous matches are rejected (zero guessing).
- **Physical Kinematics:** Bounded by subsonic velocity clamping ($\le 10\text{ m/s}$) and rigid volume overlap resolution via repulsive push vectors.

### 2.2 The Ear Organ (`Runtime/organs/ear/`)
- **Biological Digital Cochlea (`cochlea.py`):** Converts raw 16-bit PCM audio streams through a 64-channel Mel filterbank dot product. Simulates Outer Hair Cell (OHC) non-linear acoustic amplification ($<0.1$) and Inner Hair Cell (IHC) sigmoidal voltage firings.
- **3D Spatial Localization (`localization.py`):** Calculates Interaural Time Differences (ITD via FFT cross-correlation) and Interaural Level Differences (ILD) for azimuth/elevation, distance decay, and Doppler shift velocity.
- **Kinematic Entity Tracker (`acoustic_entity_tracker.py`):** Tracks discrete sound sources across time with a 100ms transient silence persistence buffer.
- **Scaffolding STT Teacher:** Lazy-loads `Faster-Whisper` locally (`models/weights/audio/`) for speech transcription when acoustic speech energy is detected.

### 2.3 The Mouth Organ (`Runtime/organs/mouth/`)
- **Role:** Pure vocal effector organ. Does **NOT** formulate thoughts or generate language (owned by Brain Foundation Language Subsystem).
- **Acoustic Streaming Pipeline:** Converts incoming `VocalUtterancePacket`s into streaming sentence audio via `Edge-TTS` (`en-US-ChristopherNeural` / multi-lingual) or SAPI5 timing fallback.
- **Barge-In Interrupt Reflex:** If the user speaks while Ultron is vocalizing, `mouth.cancel()` immediately trips `is_cancelled = True`, terminates downstream audio processes (`taskkill /F /T`), and purges playback buffers within $<1\text{ ms}$.

### 2.4 The Manipulator Organ (`Runtime/organs/manipulator/`)
- **Role:** Universal physical actuation and motor intelligence.
- **Universal Movement Primitives:** Translates high-level cognitive `ApprovedDecision`s into universal motor primitives (Mouse, Keyboard, Touch, Screen).
- **Constitutional Interlocks:**
  - **Article XXII Dormant Interlock:** All physical motor actuation is locked by default. Actuation requires the explicit cryptographic wake authorization token (`"VIRAJ_WAKEUP_AUTHORIZED"`).
  - **Article XXI Idempotency Check:** If target state is already achieved, drops command with `IDEMPOTENT_BYPASS`.
- **Closed-Loop Euclidean Verification:** Dynamically measures post-action coordinates and screen delta before confirming action success in the thread-safe `ExecutionJournal`.

---

## 3. Cognitive Brain Architecture: NO LLM, ONLY FOUNDATION

Ultron’s cognitive core runs **completely independent of runtime LLM calls**. Language, reasoning, memory, and decisions are handled by deterministic cognitive subsystems and authentic foundation linguistics.

### 3.1 Foundation Language Subsystem (`systems/language/foundation/`)
Instead of delegating speech and dialogue to a cloud LLM, Ultron implements a complete **Foundation Linguistic Substrate**:

1. **`MeaningRepresentation` (`meaning_models.py`):**
   - Pure typed semantic abstraction: `subject`, `action`, `target`, `state`, `parameters`, `confidence`, `truth_source`, and `provenance_ids`.
2. **`SentencePlan` (`meaning_models.py`):**
   - Communication intent and speech act specification: `INFORM`, `QUERY`, `ACKNOWLEDGEMENT`, `CLARIFICATION`, `WARN`.
   - Verbosity targets: `CONCISE`, `STANDARD`, `DETAILED`.
   - Required facts enforcement (anti-hallucination gate: drops sentences if required facts are missing).
3. **`GrammarEngine` (`grammar_engine.py`):**
   - Builds hierarchical syntactic trees (`SyntacticStructure`, `SyntacticNode`).
   - Enforces grammatical dependency roles (`SUBJECT`, `PREDICATE`, `OBJECT_DIRECT`, `MODIFIER`).
   - Validates subject-verb and person-number agreement deterministically (`check_agreement()`).
4. **`LexicalKnowledgeStore` (`lexical_store.py`):**
   - Grounded lexical entries across parts of speech (nouns, verbs, adjectives).
   - Canonical lemmas and inflection mapping.
5. **`MorphologyEngine` (`morphology_engine.py`):**
   - Deterministic morphological derivation: regular and irregular verb inflection (past, present, continuous, 3rd person singular), noun plurals, and degree comparisons.
6. **`DeterministicLanguageRealizer` (`language_realizer.py`):**
   - Renders surface language deterministically from Meaning + Plan + Syntax.
   - **Zero Hallucination:** Only strictly verified parameters and facts from cognitive state are realized.
   - Multilingual support: English, Spanish, Hindi/Hinglish.
7. **`KnowledgeAcquisitionEngine` (`knowledge_acquisition_engine.py`):**
   - Learns new lexical items, syntactic patterns, and dialogue structures through conversational interaction.
8. **`CommunicationPolicyEngine` (`communication_policy_engine.py`):**
   - Enforces constitutional guidelines: brevity, truthfulness, respectful alignment with Creator Viraj, and emotional stability.
9. **`DialogueContinuityEngine` (`dialogue_continuity_engine.py`):**
   - Manages conversational history, turn-taking, anaphora, and pronoun reference resolution across turns.

---

### 3.2 Cognitive Subsystems & Cycle Coordination

The Brain executes a multi-stage cognitive cycle governed by the single-authority **Executive Subsystem** (`systems/executive/`):

1. **Ingress & Sensory Ingestion (`systems/perception/`):**
   - Ingests synchronized readings from Camera, Screen, and Microphone via `ConnectorEventBus` and `ConnectorStreamBridge`.
   - Zero-drop queue drainage with zero backlog recycling loop.
2. **Saliency & Attention Filtering (`systems/attention/`):**
   - Combines bottom-up novelty and top-down goal urgency within a bounded 500-key capacity.
3. **Working Memory Scratchpad (`systems/working_memory/`):**
   - Bounded cognitive scratchpad holding active focal entities, recent dialogue turns, and decaying temporary states.
4. **World Model Graph Synchronization (`systems/world_model/`):**
   - Spatio-temporal relational graph of active reality backed by `data/world_memory.db`.
   - ACID transaction pipeline with conflict resolution.
5. **Dual-Layer Causal Reasoning (`systems/causal_reasoning/`):**
   - Pearl's 3-level causal hierarchy backed by `data/causal_memory.db`:
     - Level 1: Statistical patterns (Hebbian learning + rolling lift discovery).
     - Level 2: Interventional physical/cognitive mechanisms ($P(Y|\text{do}(X))$).
     - Level 3: Counterfactual simulation ($P(Y_{X=x'}|X=x, Y=y)$).
6. **Prediction & Theory of Mind (`systems/prediction/`):**
   - Forward kinematics, relational forecasting, and human mental state tracking (beliefs, false beliefs, knowledge asymmetries).
7. **Goal Expansion & CBR (`systems/goal/`):**
   - 13 autonomous sovereign survival goals (integrity, loyalty to Viraj, curiosity, practice).
   - Hierarchical Task Network (HTN) decomposition into atomic primitives.
   - Case-Based Reasoning (CBR) retrieval from `data/cbr_cases.db` via 384d semantic matching.
8. **Value Prioritization (`systems/value/`):**
   - Multi-objective utility scoring, safety constraints, risk discounting, and constitutional clamps.
9. **Decision Arbitration (`systems/decision/`):**
   - 15-stage sequential decision pipeline. Deterministic ranking with dynamic exploration bonuses for unvisited actions. Emits `ApprovedDecision` packets.
10. **Action Dispatch (`Runtime/organs/manipulator/`):**
    - Translates approved decisions to universal motor primitives and dispatches to actuators.
11. **Experiential Learning & Sleep Dream Consolidation (`systems/learning/`):**
    - Calculates prediction error and surprise.
    - Accumulates concept encounters in `learning_evidence.db` (enforcing the 3-encounter rule before promoting candidate knowledge to `VERIFIED`).
    - **Dream Consolidation Engine (`DreamConsolidationEngine`):** Offline REM sleep batch consolidator transferring confirmed knowledge into Long-Term Memory (`ltm_memory.db`) and decaying weak causal links.
12. **Long-Term Memory Retrieval (`systems/long_term_memory/`):**
    - Persistent SQLite WAL storage (`data/ltm_memory.db`).
    - Multi-index recall: VectorIndex (Jina 768d embeddings), KeywordIndex (token matching), SpatialIndex.
13. **Identity & Constitutional Covenant (`systems/identity/`):**
    - Stores self-model in `Runtime/core/self_identity.db`.
    - Supreme Mentor / Creator authority: **Viraj** is recognized as Creator and Supreme Guide (P0 priority).

---

## 4. Local Model Weights on Host Machine

All neural scaffolding operates **100% offline** on local machine hardware:
- **Speech-to-Text (STT):** `models/weights/audio/` (`Systran/faster-whisper-tiny` 72 MB, `base.pt` 138 MB, `tiny.pt` 72 MB).
- **Intent & Semantic Similarity:** `models/weights/intent/paraphrase-multilingual-MiniLM-L12-v2/` (448.83 MB safetensors).
- **Vector Embeddings:** `models/weights/jina_embeddings/models--xenova--jina-embeddings-v2-base-en/` (522.01 MB ONNX).
- **Visual Perception:** `models/weights/vision/yolov8x.pt` (130.55 MB) & `models/weights/mediapipe/hand_landmarker.task` (7.46 MB).
- **Biometric Recognition:** `systems/perception/data/faces/face_detection_yunet_2023mar.onnx` & `face_recognition_sface_2021dec.onnx` with anchor profiles for **Viraj**, **Aman**, and **Harsh**.
- **Hardware Substrate:** NVIDIA GeForce RTX 5060 Laptop GPU with PyTorch CUDA acceleration.

---

## 5. Absolute Invariants & Operational Rules

1. **Zero Canned Strings / Zero Hardcoded Conversations:**
   - Never inject static if/else conversational templates or fake hardcoded strings into cognitive systems.
   - All language generation must flow through the Brain's meaning representations, grammar structures, and foundation realizer.
2. **Tools are Teachers, Not the Brain:**
   - Teacher models (YOLO, MediaPipe, Whisper) provide asynchronous scaffolding evidence to biological organs. The organs and brain retain primary perceptual authority.
3. **No Runtime LLM Dependency:**
   - Cognition, intent resolution, planning, and language realization operate via local foundation engines and local offline models.
4. **Reality Preservation Principle:**
   - Never synthesize, invent, or hallucinate facts or hardware states. If an organ or device is disconnected or unavailable, report `UNAVAILABLE` or `DEGRADED`.
5. **Creator Covenant (P0):**
   - **Viraj** is the Creator and Supreme Mentor. His constitutional guidance takes absolute priority (P0) across all executive decisions.
6. **Experiential Learning & Consolidation:**
   - Knowledge is acquired through experience, staged in `learning_evidence.db`, verified through repeated success, and consolidated into `ltm_memory.db` during offline sleep.
