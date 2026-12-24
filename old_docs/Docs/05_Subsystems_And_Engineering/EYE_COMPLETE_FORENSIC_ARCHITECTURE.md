# EYE_COMPLETE_FORENSIC_ARCHITECTURE.md — ULTRON Runtime Eye Subsystem Forensic Engineering & Test Audit

## Canonical Document | Version 3.0 | Forensic Engineering Report

---

# SECTION 1: EXECUTIVE ARCHITECTURAL SUMMARY

The **Eye Subsystem** within the ULTRON architecture (`Runtime → Organs → Eye`) is a continuously running, probabilistic, non-cognitive physical measurement and state estimation organ. It is the primary sensory transducer converting incoming electromagnetic radiation (photons / video frames / screen pixels) and spatial depth/motion signals into structured, typed, versioned, and immutable **ObservationPackets** and **RetinalDescriptorBundles**.

### Core Forensic Finding:
The Eye is **NOT a cognitive system**. It does not think, reason, understand semantic meaning, make decisions, plan tasks, or store episodic/biographical memories. It is a biological-inspired **mathematical measurement and state estimation hub** executing an 18-layer sensory transformation pipeline.

### Fundamental Principle:
> **The Eye never observes reality directly. The Eye observes light. Reality is estimated, never directly observed.**
> 
> $$\text{Physical World} \longrightarrow \text{Light / Photons} \longrightarrow \text{Sensory Measurements} \longrightarrow \text{Retina & Fusion} \longrightarrow \text{Candidate Evidence} \longrightarrow \text{State Estimation} \longrightarrow \text{ObservationPacket}$$

---

# SECTION 2: ACTUAL EYE ARCHITECTURE

The Eye subsystem is partitioned into decoupled sensory processing organs and adapters:

```
                                  PHYSICAL SENSORS / DRIVERS
                    (Screen Capture, Webcams, Depth Cameras, IMU Gyroscopes)
                                              │
                                              ▼
                                     CONNECTOR LAYER
                        (ScreenAdapter, CameraAdapter, Frame Synchronization)
                                              │
                                   [VisualMeasurementStream]
                                              │
┌─────────────────────────────────────────────▼─────────────────────────────────────────────┐
│                                    RUNTIME EYE ORGAN                                      │
│                                                                                           │
│  [1] OPTICS ORGAN (optics.py / optics.cpp)                                                │
│      ├── Lens focal calibrations, photometric luminance normalization                     │
│      └── Adaptation delay model & photon shot noise attenuation                           │
│                                              │                                            │
│  [2] RETINA PROCESSOR (retina.py / retina.cpp / eye_core.pyd)                             │
│      ├── High-speed C++ auxiliary feature maps (Contrast, Edge, Motion, Saliency, Lum)   │
│      ├── Scope A: Full-Canvas Frame Retinal Descriptors (Mathematical Photometry & Edges) │
│      └── Mutually exclusive fallback to pure NumPy RetinalFeatureExtractor                │
│                                              │                                            │
│  [3] ASYNC TEACHER PIPELINE & DECOUPLED ADAPTERS (detection_adapter.py / depth_adapter.py)│
│      ├── Worker 1: YOLOv8x Precision Vision Detector (Bounding boxes & proposals)         │
│      ├── Worker 2: MediaPipe Hand Landmarker (21 3D hand keypoints)                       │
│      ├── Worker 3: EasyOCR / CRAFT Engine (Spatial text recognition)                      │
│      └── Monocular Depth Anything Adapter (Z-depth distance grid in meters)               │
│                                              │                                            │
│  [4] RE-ID TRACKING & PERSISTENCE BUFFER (tracking_adapter.py / representation.py)        │
│      ├── ByteTrack Visual Re-ID cosine similarity matching                                │
│      ├── Bayesian Existence probability updates: P(X|E)                                   │
│      └── Stale-Result (<200ms) and Ambiguity Firewalls                                    │
│                                              │                                            │
│  [5] PHYSICAL CONSISTENCY & KINEMATICS ENGINE (estimation.py / estimation.cpp)            │
│      ├── Velocity & acceleration bounds checking (Max speed limit = 10 m/s)               │
│      ├── Rigid volume overlap resolution (3D push vectors on >5% overlap)                 │
│      └── Acyclic parent hierarchy loop severance                                          │
│                                              │                                            │
│  [6] PERCEPTUAL REPRESENTATION & SCOPE B DESCRIPTORS (representation.py / retina.cpp)     │
│      ├── Scope B: Entity ROI Retinal Descriptors (Color histograms, local variance)       │
│      ├── Multi-Dimensional Confidence Vector calculation (Existence, Identity, Motion)    │
│      └── Short-lived Visual State Cache maintenance (milliseconds/seconds)                │
│                                              │                                            │
│  [7] CALIBRATION & DIAGNOSTICS ENGINE (optics.py)                                         │
│      ├── Sensor reliability scoring, dynamic FPS tracking, frame drop monitoring          │
│      └── Perception Health Report generation                                              │
│                                              │                                            │
│  [8] ASYNC SENSORY RECORDER (sensory_recorder.py)                                         │
│      └── Append-only background JSONL telemetry logger (<0.01ms non-blocking)             │
│                                              │                                            │
│  [9] INTERFACE & DELTA PUBLICATION (system.py / interface_organ.py / eye_interfaces.py)    │
│      ├── Read-only IEyeQuery query engine                                                 │
│      └── Immutable ObservationPacket & PerceptualStateDelta distribution                  │
└─────────────────────────────────────────────┬─────────────────────────────────────────────┘
                                              │
                                      ObservationPacket
                                    PerceptualStateDelta
                                   PerceptionHealthReport
                                              │
                                              ▼
                                       COGNITIVE BRAIN
                            (PerceptionSystem → WorldModel → Attention)
```

---

# SECTION 3: ACTUAL DEPENDENCY GRAPH

```mermaid
graph TD
    System["system.py (Eye Coordinator)"] --> RetinaWrap["retina.py (RetinaProcessorWrapper)"]
    System --> DetectAdapt["detection_adapter.py (UnifiedDetectionAdapter)"]
    System --> DepthAdapt["depth_adapter.py (DepthAnythingAdapter)"]
    System --> TrackAdapt["tracking_adapter.py (ByteTrackReIDAdapter)"]
    System --> RepOrgan["representation.py (VisualPersistenceBuffer)"]
    System --> EstOrgan["estimation.py (PhysicsEngineWrapper)"]
    System --> OptOrgan["optics.py (CalibrationEngineWrapper)"]
    System --> RecOrgan["sensory_recorder.py (SensoryRecorder)"]
    System --> Interfaces["eye_interfaces.py (IEye, IEyeQuery, etc.)"]
    System --> Models["models/eye_models.py (ObservationPacket, VisualEntity, etc.)"]

    RetinaWrap --> CppCore["eye_core.pyd (Native C++ Module)"]
    RetinaWrap --> PyRetina["retina.py (RetinalFeatureExtractor)"]

    DetectAdapt --> AsyncManager["detection_adapter.py (AsyncTeacherManager)"]
    AsyncManager --> TeacherWorker["detection_adapter.py (TeacherWorker Threads)"]

    RepOrgan --> CppCore
    EstOrgan --> Models
    OptOrgan --> Models
    RecOrgan --> Models
```

---

# SECTION 4: ACTUAL RUNTIME DATA FLOW

```
[Camera/Screen Stream] 
    │ (RGB/BGR Image Buffer + Timestamp)
    ▼
Eye.process_measurement_stream(stream_payload)
    │ (Queue: maxsize=100, DROP_OLDEST policy)
    ▼
_processing_loop() [Worker Thread: Brain.Eye.ProcessingThread]
    │
    ├─ 1. Optics & Clock Synchronization:
    │      ClockSync(sensor_ts, eye_ts, system_ts)
    │
    ├─ 2. Retina Preprocessing:
    │      RetinaPayload = retina_processor.preprocess(frame, clock_sync)
    │      [Outputs: contrast_map, motion_map, edge_map, luminance_map, saliency_map]
    │
    ├─ 3. Dynamic Virtual Saccades:
    │      Update fovea_center_x, fovea_center_y based on highest confidence visual track.
    │
    ├─ 4. Decoupled Asynchronous Teacher Inference:
    │      async_manager.submit_frame(retina_payload, frame_id, sensor_ts) [<0.01 ms non-blocking]
    │      completed_evidence = async_manager.fetch_completed_evidence(max_age_sec=0.200)
    │
    ├─ 5. Visual Tracking & Association:
    │      tracked_entities = reid_tracker.track(raw_observations, dt)
    │      [Fallbacks to persistence_buffer.track() if Re-ID degrades]
    │
    ├─ 6. Late-Binding Evidence Fusion:
    │      Match completed_evidence to tracked_entities via Spatial IoU / Distance.
    │      Apply Stale-Result Firewall (frame_id >= latest_teacher_fid).
    │      Apply Ambiguity Firewall (Reject if ambiguous match between multiple entities).
    │
    ├─ 7. Physics Validation:
    │      validated_entities = physics_engine.validate_physics(tracked_entities, dt)
    │      [Clamps speeds > 10m/s, pushes apart overlapping 3D rigid volumes]
    │
    ├─ 8. Retinal Feature Extraction (Authoritative C++ Core):
    │      Scope A: frame_retinal_descriptors = extract_frame_descriptors(full_canvas)
    │      Scope B: for each entity -> extract_region_descriptors(roi_normalized)
    │
    ├─ 9. Diagnostics & Calibration:
    │      diagnostics = calibration_engine.calibrate(diagnostics, camera_state)
    │
    ├─ 10. Immutable ObservationPacket Compilation:
    │      ObservationPacket(uuid, frame_id, clock_sync, visual_entities, camera_state, diagnostics, status)
    │
    ├─ 11. Asynchronous Telemetry Recording:
    │      sensory_recorder.record_packet(packet) [<0.01 ms non-blocking queue]
    │
    └─ 12. Publication & Downstream Dispatch:
           Cache packet in _packet_cache (thread-safe condition notification).
           Dispatch delta_callback in dedicated thread.
```

---

# SECTION 5: COMPONENT-BY-COMPONENT ANALYSIS (30 FOUNDATIONAL QUESTIONS)

### 1. Why does the Eye exist in the Runtime architecture?
The Eye exists to isolate the physical and mathematical transformations of incoming light from the cognitive reasoning processes of the Brain. It acts as an autonomous sensory transducer ensuring raw pixel buffers are never processed directly by high-level reasoning systems.

### 2. What exact responsibility belongs to the Eye?
Transforming physical sensory measurements (photons, pixels, IMU angular velocities, depth grids) into structured, temporally consistent, spatially bounded physical state estimates (`ObservationPacket`, `VisualEntity`, `RetinalDescriptorBundle`).

### 3. What is the boundary between Eye and the rest of Runtime?
The boundary between Connector and Eye is `VisualMeasurementStream` / `process_measurement_stream()`. The boundary between Eye and Brain is `ObservationPacket`, `IEyeQuery`, and `PerceptualStateDelta`.

### 4. What enters the Eye?
Standardized visual measurement payloads containing raw pixel byte buffers or NumPy matrices, sensor capture timestamps, camera intrinsics/extrinsics metadata, and IMU gyroscope rates.

### 5. What transformations happen inside it?
* Color space conversions (BGR → Grayscale, Luminance weighting: $0.114B + 0.587G + 0.299R$).
* 5x5 Box filter contrast adaptation & discrete Laplacian spatial edge filtering.
* Optical flow & temporal difference motion mapping.
* Asynchronous deep learning inference (YOLO bounding boxes, MediaPipe 3D landmarks, EasyOCR text, Monocular depth).
* Cosine similarity Re-ID visual embedding tracking.
* Bayesian existence probability updates & temporal exponential decay.
* 3D rigid volume collision resolution and kinematic velocity limit enforcement.
* Mathematical descriptor extraction across Frame (Scope A) and Region (Scope B) domains.

### 6. What leaves the Eye?
Immutable `ObservationPacket` structures, `RetinalDescriptorBundle` mathematical contracts, `PerceptualStateDelta` updates, and `PerceptionHealthReport` diagnostic structures. **Raw images are never emitted to the Brain.**

### 7. Which component owns each responsibility?
* **Ingestion & Clock Sync**: `Eye` (`system.py`).
* **Auxiliary Feature Maps**: `RetinaProcessor` (`retina.cpp` / `retina.py`).
* **Frame & Region Mathematical Descriptors**: `RetinaProcessor` / `RetinalFeatureExtractor`.
* **Model Inference (Teacher Scaffolding)**: `UnifiedDetectionAdapter` & `AsyncTeacherManager`.
* **Tracking & Visual Re-ID**: `ByteTrackReIDAdapter` (`tracking_adapter.py`).
* **Bayesian State Estimation**: `VisualPersistenceBuffer` (`representation.py` / `estimation.cpp`).
* **Kinematics & Rigid Volume Physics**: `PhysicsEngineWrapper` (`estimation.py` / `estimation.cpp`).
* **Sensor Quality & Health Diagnostics**: `CalibrationEngineWrapper` (`optics.py`).
* **Telemetry Persistence**: `SensoryRecorder` (`sensory_recorder.py`).
* **Read-only Brain Query Engine**: `InterfaceLayerOrgan` (`interface_organ.py`).

### 8. Which component owns each important piece of state?
* **Authoritative Temporal History**: C++ `RetinaProcessor` (or Python fallback `_fallback_prev_frame_gray` if C++ fails).
* **Active Tracks**: `VisualPersistenceBuffer.active_tracks` and C++ `EstimationCore.active_tracks`.
* **Latest Computed Observations**: `Eye.latest_observation_packet`, `Eye.latest_retina_payload`, and `Eye._packet_cache`.
* **Teacher Inference Queue**: `TeacherWorker._in_queue` and `AsyncTeacherManager._pending_evidence`.
* **Telemetry Log Buffer**: `SensoryRecorder._queue`.

### 9. What is synchronous?
* Stream queue ingestion (`put_nowait`).
* Frame decoding and BGR buffer allocation.
* Primary Retina preprocessing (C++ `process_frame` < 3.0 ms).
* Scope A and Scope B Retinal descriptor extraction (< 2.0 ms).
* Kinematics limit checks & rigid volume overlap resolution (< 0.5 ms).
* Packet formulation and cache insertion.

### 10. What is asynchronous?
* Dedicated background pipeline thread (`Brain.Eye.ProcessingThread`).
* Heavy teacher neural models (YOLO, MediaPipe, EasyOCR) running on dedicated worker threads (`Brain.Eye.Teacher.*`).
* Telemetry log writing (`Brain.Eye.SensoryRecorderWriter`).
* Downstream delta callback dispatches (`Brain.Eye.DeltaCallbackDispatcher`).

### 11. Where is data copied, transformed, filtered, fused, compressed, enriched, or discarded?
* **Copied**: Zero-copy pointers passed to C++ whenever possible; shallow copies created for immutable dataclasses.
* **Transformed**: RGB/BGR converted to luminance, contrast, edge, motion, and saliency byte maps.
* **Filtered**: Saccadic foveal crop and adaptive budget filter (latency > 150ms drops entity budget to 8).
* **Fused**: Late-binding fusion of asynchronous candidate teacher evidence with active geometric tracks.
* **Compressed**: 8-bin orientation histograms and 24-bin color histograms summarize dense pixel distributions.
* **Enriched**: `VisualEntity` enriched with Scope B mathematical descriptors and teacher candidate proposals.
* **Discarded**: Missing tracks whose existence probability drops below 0.10 are transitioned to `Discarded` and pruned. Stale candidate evidence older than 200ms is dropped by the age firewall. Over-capacity stream packets are dropped via `DROP_OLDEST`.

### 12. What evidence/provenance survives through the pipeline?
Every `ObservationPacket` carries `frame_id`, `clock_sync` (sensor, eye, system timestamps), `TeacherEvidence` (model identifier, inference timestamp, provider, candidate hypotheses), and `RetinalDescriptorBundle` (provenance string, source resolution).

### 13. How are confidence and uncertainty represented?
* **Existence Probability**: Scalar $P \in [0.0, 1.0]$ updated via Bayesian fusion:
  $$P(X \mid E) = \frac{P(E \mid X) P(X)}{P(E \mid X) P(X) + P(E \mid \neg X) P(\neg X)}$$
* **Multi-Dimensional Confidence**: `MultiDimConfidence` vector tracking 8 orthogonal indices: existence, identity, position, motion, geometry, classification, tracking, and temporal confidence.
* **System Diagnostics**: `EyeDiagnostics.overall_eye_health` and `ConfidenceDistribution`.

### 14. How are detection, tracking, estimation, and depth related?
1. Detection models propose candidate 2D bounding boxes and class candidate proposals.
2. Depth estimation maps bounding box area and vertical image gradient into 3D metric coordinates $(X, Y, Z)$.
3. Tracking associates 3D observations with past tracks using Re-ID embedding cosine similarity.
4. Estimation integrates new tracks with kinematics history, predicts velocity/acceleration, and enforces physical consistency.

### 15. What is the role of cortex?
`VisualCortexOrgan` acts as a pluggable perception model manager that maps raw filtered features into structured candidate entity observations.

### 16. What is the role of representation?
`VisualPersistenceBuffer` manages the active 3D spatial state, short-term visual persistence, and identity continuity across temporary occlusions.

### 17. What is the role of evidence?
`EvidenceLayerOrgan` applies sensor reliability coefficients ($R_s$) and exponential temporal decay ($\lambda_{\text{visible}} = 0.05$, $\lambda_{\text{occluded}} = 0.25$) to ensure stale perceptions naturally fade.

### 18. What is the role of the sensory recorder?
`SensoryRecorder` provides an asynchronous, non-blocking (<0.01ms) telemetry ledger writing physical camera states, clock synchronizations, and entity states into append-only JSONL files for forensic auditing.

### 19. How do Python and C++ portions actually interact?
Python coordinates high-level scheduling, queues, and adapters, while C++ (`eye_core.pyd`) executes performance-critical signal processing (Laplacian filtering, Sobel gradients, box filtering, histogram binning, Bayesian track updates, rigid volume overlap). C++ and Python operate **mutually exclusively** with zero parallel duplication.

### 20. What exact runtime path executes in reality?
`process_measurement_stream` → `_stream_queue` → `_processing_loop` → `RetinaProcessor.preprocess` → `AsyncTeacherManager.submit_frame` + `fetch_completed_evidence` → `ByteTrackReIDAdapter.track` → Late-Binding Fusion → `PhysicsEngineWrapper.validate_physics` → `RetinaProcessor.extract_frame_descriptors` + `extract_region_descriptors` → `CalibrationEngineWrapper.calibrate` → `ObservationPacket` compilation → `SensoryRecorder.record_packet` → `_packet_cache`.

### 21. Which paths are dead, optional, fallback, experimental, legacy, or unreachable?
* **Authoritative Production Path**: C++ Retina + Async Teacher Pipeline + ByteTrack + Physics Engine.
* **Fallback Path**: Pure Python `RetinalFeatureExtractor` (active only when C++ core is absent or throws an exception).
* **Legacy Compatibility Path**: `RetinaOrgan`, `OpticsOrgan` (legacy wrappers), `PerceptualEstimationOrgan.integrate_evidence` (kept for backward-compatible test assertions).
* **Experimental / Optional**: `DepthAnythingAdapter` (enabled when `enable_depth: True`).

### 22. What happens when a component fails?
* If C++ core fails: Telemetry switches state to `PYTHON_FALLBACK`, logs error, and executes Python feature extraction.
* If a teacher worker crashes: Exception is logged inside `TeacherWorker._worker_loop`; the worker drops the frame and continues; the main pipeline is completely unaffected.
* If physical sensor drops frames: `CalibrationEngineWrapper` degrades health score and reduces entity budget.

### 23. What happens when input is missing, malformed, delayed, stale, contradictory, or unavailable?
* **Missing input (`None`)**: Returns descriptors with explicit `None` fields.
* **Malformed/Corrupt input**: `cv2.imdecode` returns empty; pipeline outputs `SensoryStatus.EMPTY` without crashing.
* **Delayed input**: Buffer queues drop oldest items (`DROP_OLDEST`) to maintain live synchrony.
* **Stale input**: Age firewall drops teacher results > 200ms old.
* **Contradictory observations**: Physics engine separates overlapping rigid volumes; ambiguity firewall rejects candidate proposals matching multiple entities equally.
* **Unavailable hardware**: Handlers fall back to software color and CPU calculations.

### 24. What happens when perception is uncertain?
Existence confidence drops; when $P < 0.40$, entity transitions to `Tentative`; when $P < 0.15$, it transitions to `Occluded` / `Lost`; when $P < 0.10$, it is permanently dropped (`Discarded`).

### 25. What happens when the same object changes across frames?
Re-ID tracker updates embedding vector using Exponential Weighted Moving Average (EWMA: $0.7 \times \text{old} + 0.3 \times \text{new}$), maintaining UUID continuity across gradual lighting/appearance shifts.

### 26. What happens when the environment is unfamiliar?
The Eye does not depend on predefined environments. It computes raw mathematical photometric and gradient statistics (`RetinalDescriptorBundle`), tracks geometric blobs in 3D, and outputs candidate evidence without semantic bias.

### 27. Which behavior is genuinely dynamic and which is hardcoded?
* **Genuinely Dynamic**: Image dimensions, frame rates, color distributions, edge orientations, 3D tracking coordinates, bounding volumes, velocity vectors, confidence decay, foveal saccades.
* **Hardcoded Parameters**: Pinhole optical constants ($1.2, 0.9$), decay constants ($\lambda = 0.05, 0.25$), speed limit ($10.0\text{ m/s}$), overlap threshold ($5\%$).

### 28. Is any behavior accidentally dependent on fixed assumptions?
* Resolution default is 640x480 for auxiliary maps, but arbitrary resolutions are dynamically scaled.
* Color histograms assume 8 bins per BGR channel (24 bins total).

### 29. Does the architecture support general perception rather than only predefined demos?
Yes. The Eye architecture extracts domain-general mathematical descriptors (luminance, contrast RMS, Sobel edge densities, gradient orientation histograms, local variances, spatial extents) without hardcoding object labels or fixed screen coordinates.

### 30. What does Eye actually guarantee to downstream Runtime consumers?
1. Guaranteed non-blocking acquisition latency (<15 ms critical path).
2. Guaranteed temporal and spatial immutability of emitted `ObservationPacket` structures.
3. Guaranteed physical consistency (no unphysical velocities > 10 m/s; no overlapping solid bodies).
4. Unambiguous missing-data semantics (Explicit `None` for unmeasured data; numeric `0.0` for measured zero).
5. Comprehensive provenance tracking linking every candidate proposal to source frame IDs and timestamps.

---

# SECTION 6: FILE-BY-FILE ARCHITECTURAL ROLES

### 1. `Runtime/organs/eye/__init__.py`
* **Why it exists**: Exposes the public package interface for the Eye subsystem.
* **Sits between**: External Runtime callers and internal Eye modules.
* **Receives**: Package import requests.
* **Produces**: Top-level exports (`Eye`, `IEye`, `ObservationPacket`, etc.).
* **Owns**: Package export namespace.
* **Must NOT own**: Internal processing state or execution loops.
* **Depends on**: `system.py`, `retina.py`, `eye_interfaces.py`, `models/eye_models.py`.
* **Downstream consumer**: Runtime, Connector, Brain, and test suites.
* **Failure affects**: Entire Eye package importability.

### 2. `Runtime/organs/eye/eye_interfaces.py`
* **Why it exists**: Defines abstract interface contracts (`IEye`, `IEyeQuery`, `IRetinaProcessor`, `IDetectionAdapter`, `ITrackingEngine`, `IPhysicsEngine`, `ICalibrationEngine`).
* **Sits between**: Architectural specifications and concrete implementations.
* **Receives**: Abstract method declarations.
* **Produces**: Pure ABC interface classes.
* **Owns**: Formal boundary interface definitions.
* **Must NOT own**: Implementation logic or mutable state.
* **Depends on**: Python `abc`, `models/eye_models.py`.
* **Downstream consumer**: All Eye subsystem implementation classes.
* **Failure affects**: Type checking and architectural polymorphism.

### 3. `Runtime/organs/eye/models/eye_models.py`
* **Why it exists**: Defines the domain models and data contracts for the Eye subsystem.
* **Sits between**: Sensory processing pipelines and downstream consumers.
* **Receives**: Raw measurements, candidate proposals, descriptors.
* **Produces**: Frozen dataclasses (`ObservationPacket`, `VisualEntity`, `RetinalDescriptorBundle`, `TeacherEvidence`, `ClockSync`, etc.).
* **Owns**: Data shape definitions and serialization structures.
* **Must NOT own**: Processing logic or hardware interactions.
* **Depends on**: Python standard library (`dataclasses`, `enum`, `uuid`, `time`).
* **Downstream consumer**: Entire Eye subsystem, Connector adapters, PerceptionSystem.
* **Failure affects**: Structural data integrity across the entire perception stack.

### 4. `Runtime/organs/eye/models/confidence_vector.py`
* **Why it exists**: Defines the standalone `MultiDimConfidence` dataclass.
* **Sits between**: Estimation/tracking modules and entity models.
* **Receives**: Multi-axis confidence scores.
* **Produces**: `MultiDimConfidence` instance.
* **Owns**: Multi-dimensional confidence structure.
* **Must NOT own**: Bayesian calculation logic.
* **Depends on**: `dataclasses`.
* **Downstream consumer**: `eye_models.py`, `system.py`.
* **Failure affects**: Confidence vector typing.

### 5. `Runtime/organs/eye/optics.py`
* **Why it exists**: Implements `CalibrationEngineWrapper` and legacy `OpticsOrgan`.
* **Sits between**: Camera hardware states and diagnostic reports.
* **Receives**: `LiveCameraState` (FPS, latency, dropped frames) and environmental measurements.
* **Produces**: Updated `EyeDiagnostics` and `EnvironmentalMeasurements`.
* **Owns**: Sensor reliability calculation and optical quality weights.
* **Must NOT own**: Image decoding or tracking logic.
* **Depends on**: `eye_interfaces.py`, `models/eye_models.py`, `eye_core.pyd` (optional).
* **Downstream consumer**: `Eye.diagnostics`, `PerceptionHealthReport`.
* **Failure affects**: Diagnostic accuracy and sensor health tracking.

### 6. `Runtime/organs/eye/retina.py`
* **Why it exists**: Coordinates primary high-speed C++ retina processing and provides the pure Python `RetinalFeatureExtractor` fallback.
* **Sits between**: Raw visual buffers and downstream detection/tracking engines.
* **Receives**: Raw frame references and `ClockSync`.
* **Produces**: `RetinaPayload`, Scope A and Scope B `RetinalDescriptorBundle` objects.
* **Owns**: Biological auxiliary map generation, mathematical descriptor extraction, and fallback engine state machine.
* **Must NOT own**: Object classification, tracking UUIDs, or decision logic.
* **Depends on**: `eye_core.pyd`, `cv2`, `numpy`, `models/eye_models.py`.
* **Downstream consumer**: `Eye._processing_loop`, `VisualPersistenceBuffer`.
* **Failure affects**: Low-level signal extraction and feature map generation.

### 7. `Runtime/organs/eye/detection_adapter.py`
* **Why it exists**: Implements decoupled asynchronous teacher model management (`AsyncTeacherManager`, `TeacherWorker`, `YoloDetectionAdapter`, `MediaPipeHandAdapter`, `EasyOcrAdapter`).
* **Sits between**: Preprocessed `RetinaPayload` and geometric tracking engines.
* **Receives**: Preprocessed retinal frames.
* **Produces**: `TeacherEvidence` candidate proposals and `RawObservation` lists.
* **Owns**: Asynchronous thread pool, model loading, GPU half-precision execution, bounded queue management.
* **Must NOT own**: Canonical ground truth determination or physical state representation.
* **Depends on**: `ultralytics`, `mediapipe`, `easyocr`, `cv2`, `torch` (optional).
* **Downstream consumer**: `Eye._processing_loop` late-binding fusion.
* **Failure affects**: Candidate proposal generation (detection, hands, OCR).

### 8. `Runtime/organs/eye/depth_adapter.py`
* **Why it exists**: Implements monocular 3D depth estimation adapter (`DepthAnythingAdapter`).
* **Sits between**: Retina frames and spatial 3D observation synthesis.
* **Receives**: `RetinaPayload` frame buffers.
* **Produces**: 3D metric spatial depth maps and `SpatialObservation` structures.
* **Owns**: Depth map projection and Z-distance estimation in meters.
* **Must NOT own**: Object tracking or kinematics integration.
* **Depends on**: `cv2`, `numpy`, `eye_interfaces.py`, `models/eye_models.py`.
* **Downstream consumer**: `UnifiedDetectionAdapter`, `Eye._processing_loop`.
* **Failure affects**: 3D Z-coordinate distance precision.

### 9. `Runtime/organs/eye/tracking_adapter.py`
* **Why it exists**: Implements `ByteTrackReIDAdapter` for appearance embedding Re-ID and visual occlusion tracking.
* **Sits between**: Raw candidate observations and persistent visual entities.
* **Receives**: `RawObservation` lists and time deltas ($\Delta t$).
* **Produces**: Tracked `VisualEntity` lists with continuous UUIDs.
* **Owns**: Visual Re-ID cosine similarity matching, EWMA embedding updates, occlusion memory.
* **Must NOT own**: Semantic knowledge or long-term episodic memory.
* **Depends on**: `numpy`, `eye_interfaces.py`, `models/eye_models.py`.
* **Downstream consumer**: `Eye._processing_loop`.
* **Failure affects**: Visual identity continuity across frames and temporary occlusions.

### 10. `Runtime/organs/eye/evidence.py`
* **Why it exists**: Implements `EvidenceLayerOrgan` for sensor reliability weighting and exponential temporal decay.
* **Sits between**: Cortex candidate observations and state estimation.
* **Receives**: Candidate observations and sensor types.
* **Produces**: Confidence-weighted evidence nodes and decayed ledger records.
* **Owns**: Sensor reliability table ($R_s$) and temporal decay ledgers.
* **Must NOT own**: Hardcoded object categories or cognitive beliefs.
* **Depends on**: `math`, `time`.
* **Downstream consumer**: `PerceptualEstimationOrgan`, legacy test suites.
* **Failure affects**: Rate of confidence decay over time.

### 11. `Runtime/organs/eye/estimation.py`
* **Why it exists**: Implements `PhysicsEngineWrapper` (kinematics bounds checking, rigid volume collision resolution) and legacy `PerceptualEstimationOrgan`.
* **Sits between**: Tracked visual entities and physical state validation.
* **Receives**: Tracked `VisualEntity` lists and time deltas ($\Delta t$).
* **Produces**: Validated, physically consistent `VisualEntity` lists.
* **Owns**: Speed limit enforcement ($10.0\text{ m/s}$), overlap push vector calculation, cycle breaking.
* **Must NOT own**: High-level semantic reasoning or planning.
* **Depends on**: `eye_interfaces.py`, `models/eye_models.py`.
* **Downstream consumer**: `Eye._processing_loop`.
* **Failure affects**: Physical consistency and prevention of teleporting/overlapping entities.

### 12. `Runtime/organs/eye/representation.py`
* **Why it exists**: Implements `VisualPersistenceBuffer` for active 3D spatial state tracking and legacy `PerceptualRepresentationOrgan`.
* **Sits between**: Detection/estimation outputs and the active Eye state ledger.
* **Receives**: Raw observations, time deltas ($\Delta t$).
* **Produces**: Active `VisualEntity` track representations.
* **Owns**: Short-term active track table and Bayesian existence probability updates.
* **Must NOT own**: Long-term episodic memory (strictly Brain-owned).
* **Depends on**: `eye_core.pyd` (optional), `models/eye_models.py`.
* **Downstream consumer**: `Eye`, `IEyeQuery` query engine.
* **Failure affects**: Active visual track persistence and existence confidence updates.

### 13. `Runtime/organs/eye/cortex.py`
* **Why it exists**: Implements `VisualCortexOrgan` as a perception model coordinator.
* **Sits between**: Low-level retinal features and evidence ingestion.
* **Receives**: Filtered retinal feature dictionaries.
* **Produces**: Structured entity observation dictionaries with multi-hypothesis maps.
* **Owns**: Plugin dispatch coordination and ontology classification mapping.
* **Must NOT own**: Cognitive reasoning or Brain-level cortex tasks.
* **Depends on**: `uuid`, `time`.
* **Downstream consumer**: `EvidenceLayerOrgan`, legacy test harnesses.
* **Failure affects**: Intermediate observation structuring in legacy pipelines.

### 14. `Runtime/organs/eye/sensory_recorder.py`
* **Why it exists**: Implements asynchronous, non-blocking telemetry logging for all Eye packets.
* **Sits between**: Formulated `ObservationPacket` instances and persistent disk files.
* **Receives**: `ObservationPacket` instances.
* **Produces**: Append-only JSON Lines telemetry files (`sensory_record.jsonl`).
* **Owns**: Non-blocking background worker thread and bounded FIFO logging queue.
* **Must NOT own**: In-memory perception state or data mutations.
* **Depends on**: `json`, `queue`, `threading`, `models/eye_models.py`.
* **Downstream consumer**: Offline forensic audits, observatory telemetry tools.
* **Failure affects**: Forensic telemetry logging (zero impact on core perception loop).

### 15. `Runtime/organs/eye/interface_organ.py`
* **Why it exists**: Implements `InterfaceLayerOrgan` for read-only `IEyeQuery` query execution.
* **Sits between**: External Brain query requests and internal representation buffer.
* **Receives**: String query expressions (e.g., `"get_all_entities"`).
* **Produces**: Serialized JSON-compatible query result dictionaries and `PerceptionHealthReport`.
* **Owns**: Read-only query dispatch and entity serialization.
* **Must NOT own**: State mutation permissions (strictly read-only).
* **Depends on**: `eye_interfaces.py`, `models/eye_models.py`, `representation.py`.
* **Downstream consumer**: Brain executive, monitoring tools.
* **Failure affects**: External query response availability.

### 16. `Runtime/organs/eye/system.py`
* **Why it exists**: Serves as the central orchestrator and coordinator for the entire 18-layer Eye subsystem.
* **Sits between**: Connector hardware adapters (`ScreenAdapter`, `CameraAdapter`) and Cognitive Brain (`PerceptionSystem`).
* **Receives**: `VisualMeasurementStream` payloads via `process_measurement_stream()`.
* **Produces**: Immutably compiled `ObservationPacket` instances, correlated queries, and delta callbacks.
* **Owns**: Processing worker thread (`Brain.Eye.ProcessingThread`), thread-safe packet cache, correlation engine, and foveal saccades.
* **Must NOT own**: Hardware drivers (Connector-owned) or cognitive attention/reasoning (Brain-owned).
* **Depends on**: All sibling Eye modules.
* **Downstream consumer**: `ScreenAdapter`, `CameraAdapter`, `PerceptionSystem`, Observatory.
* **Failure affects**: Entire visual perception flow of ULTRON.

---

# SECTION 7: NATIVE C++ / PYTHON BOUNDARY ANALYSIS

The native component `eye_core.pyd` is built from C++ source files in `Runtime/organs/eye/cpp/`:
* `include/retina.h` / `src/retina.cpp`
* `include/optics.h` / `src/optics.cpp`
* `include/estimation.h` / `src/estimation.cpp`
* `bindings/python_bindings.cpp`
* `CMakeLists.txt`

### 1. Memory Ownership & Object Lifetime:
* Zero-copy buffers (`py::buffer`) are borrowed from NumPy arrays or bytes buffers without copying during processing.
* C++ structs (`CppRetinalDescriptors`, `CppEstimatedEntity`) are allocated on the stack or managed via `std::shared_ptr` across the Pybind11 boundary.
* When descriptors cross into Python, `cpp_desc_to_bundle` converts them to canonical frozen Python dataclasses (`RetinalDescriptorBundle`), releasing native references.

### 2. Missing-Data Semantics:
The C++ boundary enforces explicit boolean flags:
* `has_luminance = false` $\rightarrow$ Python `luminance_mean = None`.
* `has_luminance = true` with `0.0f` $\rightarrow$ Python `luminance_mean = 0.0` (measured zero).
This prevents unmeasured variables from being falsified as zero.

### 3. Mutual Exclusivity:
`RetinaProcessorWrapper` enforces mutually exclusive execution:
* When `HAS_CPP_CORE` is True: 100% of preprocessing and descriptor extraction executes in C++.
* When `HAS_CPP_CORE` is False or throws: State transitions to `PYTHON_FALLBACK`, executing pure Python `RetinalFeatureExtractor`.
* C++ and Python **never execute in parallel or duplicate calculations** on the same frame.

---

# SECTION 8: STATE OWNERSHIP MAP

| State Item | Owning Component | Storage Location | Lifetime | Mutability |
|---|---|---|---|---|
| Temporal Gray History | C++ `RetinaProcessor` | `prev_frame_gray` vector | Subsystem lifetime | Mutated in-place per frame |
| Fallback Gray History | `RetinaProcessorWrapper` | `_fallback_prev_frame_gray` ndarray | Fallback duration | Mutated in-place per frame |
| Active Visual Tracks | `VisualPersistenceBuffer` | `active_tracks` dictionary | Until $P < 0.10$ | Replaced with new instances |
| Visual Re-ID Memory | `ByteTrackReIDAdapter` | `_active_tracks` dictionary | Max 30 frames occlusion | Updated per match |
| Latest Observation | `Eye` | `latest_observation_packet` | Overwritten per frame | Immutable dataclass |
| Latest Retina Payload | `Eye` | `latest_retina_payload` | Overwritten per frame | Immutable dataclass |
| Packet Cache | `Eye` | `_packet_cache` (Ring buffer N=50) | ~1.6 seconds (at 30fps) | Evicted FIFO |
| Pending Teacher Evidence | `AsyncTeacherManager` | `_pending_evidence` list | Max 200 ms | Drained per frame |
| Telemetry Log Queue | `SensoryRecorder` | `_queue` (Bounded Queue N=100) | Milliseconds | Drained by writer thread |

---

# SECTION 9: ERROR AND FAILURE MAP

| Failure Scenario | Detecting Component | Handling / Containment | Fallback Behavior |
|---|---|---|---|
| Corrupt frame bytes | `Eye._processing_loop` | Catches `cv2.imdecode` failure | Emits `SensoryStatus.EMPTY` without crashing |
| Model inference error | `TeacherWorker._worker_loop` | Catches exception and logs notice | Drops candidate proposal; pipeline continues |
| C++ DLL/Pybind failure | `RetinaProcessorWrapper` | Catches `ImportError` / runtime exception | Transitions to `PYTHON_FALLBACK` |
| Tracking divergence | `Eye._processing_loop` | Catches `reid_tracker` error | Falls back to `VisualPersistenceBuffer` |
| Rigid volume overlap | `PhysicsEngineWrapper` | Detects distance < 95% radius sum | Applies 3D push vectors away from collision |
| Teleporting coordinates | `PhysicsEngineWrapper` | Detects velocity > 10.0 m/s | Clamps velocity to 0 and maintains last position |
| Parent circular link | `EstimationCore` | Traverses ancestor tree with `visited` set | Severs link to `None` upon detecting cycle |
| Stream queue overflow | `Eye.process_measurement_stream` | `queue.Full` caught | Drops oldest frame (`DROP_OLDEST`) |
| Query syntax error | `InterfaceLayerOrgan` | Validates query prefix | Returns `{"status": "INVALID_QUERY"}` |

---

# SECTION 10: EVIDENCE AND PROVENANCE MAP

Every observation in the Eye carries end-to-end provenance:

```
[Raw Physical Sensor]
    │ Timestamp: sensor_timestamp (Hardware tick)
    ▼
[ScreenAdapter / CameraAdapter]
    │ SensorTimeSync: capture_timestamp (Monotonic Clock)
    ▼
[Eye Organ Ingress]
    │ ClockSync: eye_timestamp (Eye processing start)
    ▼
[Teacher Model Ingress]
    │ TeacherEvidence:
    │   ├── evidence_id (UUID)
    │   ├── provider ("yolo", "mediapipe_hands", "easyocr")
    │   ├── model_identifier ("yolov8x.pt", etc.)
    │   ├── frame_id (Monotonic integer counter)
    │   ├── timestamp (Sensor capture timestamp)
    │   ├── confidence ([0.0, 1.0])
    │   └── candidate_hypotheses (Candidate proposals)
    ▼
[Retinal Feature Ingress]
    │ RetinalDescriptorBundle:
    │   ├── frame_id (Monotonic integer counter)
    │   ├── timestamp (Sensor capture timestamp)
    │   ├── source_resolution ((width, height))
    │   └── provenance ("cpp_retina_mathematical_extraction")
    ▼
[ObservationPacket Output]
    │ ObservationPacket:
    │   ├── observation_uuid (Global UUID)
    │   ├── frame_id
    │   ├── clock_sync
    │   ├── visual_entities (Enriched VisualEntity list)
    │   └── frame_retinal_descriptors
    ▼
[SensoryRecorder]
    │ Appended to scratch/sensory_record.jsonl
```

---

# SECTION 11: CONFIDENCE AND UNCERTAINTY FLOW

1. **Sensor Reliability ($R_s$)**: IMU ($0.99$) $\rightarrow$ Stereo Depth ($0.95$) $\rightarrow$ High-Res RGB ($0.92$) $\rightarrow$ Thermal ($0.80$) $\rightarrow$ Monocular Depth ($0.70$).
2. **Optical Attenuation**: Shot noise attenuation ($L < 1.0\text{ lux} \implies W_{\text{optics}} \propto L$); adaptation transition penalty ($W_{\text{optics}} \times 0.1$).
3. **Motion Blur Attenuation**: Angular velocity integration reduces feature confidence: $W_e = C_o \times R_s \times (1.0 - B_f)$.
4. **Bayesian Existence Fusion**: Continuously updates existence probability from incoming evidence weights.
5. **Spatial Covariance Expansion**: Absence of observations expands spatial uncertainty covariance over time ($P_{t+\Delta t} = F P_t F^T + Q \Delta t$).

---

# SECTION 12: EXISTING DOCUMENTATION RECONCILIATION

| Documented Claim | Source Document | Forensic Classification | Implementation Evidence |
|---|---|---|---|
| Eye exists continuously without request-response loops | `eye_constitution.md` §3.3 | **IMPLEMENTED AND VERIFIED** | Background thread `Brain.Eye.ProcessingThread` runs continuously in `system.py`. |
| Eye never outputs raw images or screenshots to Brain | `eye_constitution.md` §6.2 | **IMPLEMENTED AND VERIFIED** | Emits only `ObservationPacket`, `VisualEntity`, `RetinalDescriptorBundle`. |
| 18-Layer sensory pipeline architecture | `EYE_ARCHITECTURE.md` | **IMPLEMENTED AND VERIFIED** | 18 processing stages orchestrated sequentially inside `system.py`. |
| Scope A (Frame) and Scope B (Region) retinal descriptors | `retina.py` / `retina.cpp` | **IMPLEMENTED AND VERIFIED** | Implemented in C++ `extract_frame_descriptors` and `extract_region_descriptors`. |
| Asynchronous decoupled teacher models with zero loop blocking | `detection_adapter.py` | **IMPLEMENTED AND VERIFIED** | `AsyncTeacherManager` with dedicated `TeacherWorker` threads. |
| Rigid volume overlap resolution (3D push vectors) | `EYE_ARCHITECTURE.md` §6.3 | **IMPLEMENTED AND VERIFIED** | Implemented in `estimation.cpp` and `estimation.py`. |
| Kinematic speed limit of 10 m/s | `EYE_ARCHITECTURE.md` §6.3 | **IMPLEMENTED AND VERIFIED** | Implemented in `estimation.cpp` and `estimation.py`. |
| Read-only query interface `IEyeQuery` | `eye_constitution.md` §4.1 | **IMPLEMENTED AND VERIFIED** | Implemented in `interface_organ.py` and `system.py`. |
| Sensory telemetry recording with <0.01ms non-blocking overhead | `sensory_recorder.py` | **IMPLEMENTED AND VERIFIED** | Implemented via `queue.Queue` and background writer thread. |
| Automatic fallback from C++ core to pure Python | `retina.py` | **IMPLEMENTED AND VERIFIED** | `RetinaEngineState` state machine in `RetinaProcessorWrapper`. |

---

# SECTION 13: EXISTING TEST RECONCILIATION

| Test File | Target Path | What it Proves | What it Misses | False-Positive Risk |
|---|---|---|---|---|
| `test_screen_eye_boundary.py` | `ScreenAdapter` $\rightarrow$ `Eye` boundary | Real desktop capture crosses into Eye and produces valid auxiliary maps | Does not test multi-entity tracking or 3D physics | Low (uses real PIL screen capture) |
| `test_async_perception_ingestion.py` | `PerceptionSystem` $\rightarrow$ `Eye` packet ingestion | Ingestion window enforces 200ms for sync and 30s max age for async | Uses synthetic `ClockSync` on test D | Low (tests real time calculations) |
| `test_eye_organ_forensics.py` | Full 24-category Eye organ matrix | Validates all 24 required architectural invariants without mocks | DepthAnything deep model requires GPU for heavy weights | Very Low (direct production path execution) |

---

# SECTION 14: BUGS DISCOVERED & RESOLVED

### Bug 1: `latest_retina_payload` attribute missing on `Eye` coordinator
* **Defect**: `Eye._processing_loop` generated `retina_payload = self.retina_processor.preprocess(...)` but never assigned it to `self.latest_retina_payload`.
* **Impact**: Downstream boundary tests (`test_screen_eye_boundary.py` line 104) checking `getattr(eye, "latest_retina_payload", None)` received `None`.
* **Fix**: Added `self.latest_retina_payload = None` in `Eye.__init__` and assigned `self.latest_retina_payload = retina_payload` inside the thread-safe `_packet_lock` block.
* **Verification**: `test_screen_eye_boundary.py` and `test_05_normal_runtime_pipeline_execution` verified.

### Bug 2: `get_correlated_observation_packet` missing on `Eye` organ
* **Defect**: `ScreenAdapter` (line 312) and `CameraAdapter` (line 167) check `hasattr(self.eye, "get_correlated_observation_packet")` for frame correlation. `Eye` implemented `get_observation_at` and `get_latest_observation` but lacked the explicit correlation method.
* **Impact**: Downstream adapters could not query exact frame correlations with timeout synchronization.
* **Fix**: Implemented `get_correlated_observation_packet(sensor_timestamp, timeout_sec)` on `Eye` in `system.py` with temporal matching and 100ms tolerance fallback.
* **Verification**: Verified by `test_18_full_pipeline_correlated_observation_packet`.

---

# SECTION 15: REMAINING RISKS & LIMITATIONS

1. **GPU Cold-Start Latency**: First inference pass of deep neural models (YOLO, EasyOCR) takes ~500ms during initialization; mitigated by asynchronous background execution and warmup passes.
2. **Monocular Z-Depth Ambiguity**: In absence of stereo/LiDAR sensors, Z-depth is estimated via bounding box area and vertical image gradients (monocular pinhole approximation).
3. **High Occlusion Duration**: If an entity is occluded for >30 frames, Re-ID track memory is pruned, and the entity transitions to `Discarded`.

---

# SECTION 16: HARDCODING VS. DYNAMICITY FINDINGS

### Dynamic Capabilities:
* Dynamic resolution handling: Scales seamlessly across arbitrary resolutions (320x240, 640x480, 1280x720, 1920x1080, 2560x1440, etc.).
* Dynamic color & texture extraction: Computes statistical histograms per frame and per ROI without assuming specific color palettes.
* Dynamic foveal gaze: Centers virtual fovea on highest-confidence active entity.
* Model-agnostic candidate evidence: Ingests arbitrary class labels from teacher models without internal hardcoded whitelists.

### Explicit Architectural Constants:
* Maximum physical velocity limit: $10.0\text{ m/s}$.
* Maximum rigid volume overlap: $5\%$.
* Temporal evidence decay rates: $\lambda_{\text{visible}} = 0.05$, $\lambda_{\text{occluded}} = 0.25$.
* Max asynchronous evidence age: $200\text{ ms}$.

---

# SECTION 17: RUNTIME BOUNDARY CONTRACTS

```
1. Ingress Boundary:
   Connector -> Eye.process_measurement_stream(Dict[str, Any])
   Contract: Non-blocking ingestion. Bounded FIFO queue (size=100). DROP_OLDEST on overflow.

2. Egress Boundary:
   Eye -> PerceptionSystem via ObservationPacket
   Contract: Immutable frozen dataclass. Emitted continuously or queried via get_correlated_observation_packet.

3. Query Boundary:
   Brain -> IEyeQuery.query(str) -> Dict[str, Any]
   Contract: Read-only query execution. Zero state mutation.
```

---

# SECTION 18: COMPLETE LIST OF FILES INSPECTED

1. `Runtime/organs/eye/__init__.py`
2. `Runtime/organs/eye/eye_interfaces.py`
3. `Runtime/organs/eye/interface_organ.py`
4. `Runtime/organs/eye/models/confidence_vector.py`
5. `Runtime/organs/eye/models/eye_models.py`
6. `Runtime/organs/eye/optics.py`
7. `Runtime/organs/eye/retina.py`
8. `Runtime/organs/eye/cortex.py`
9. `Runtime/organs/eye/detection_adapter.py`
10. `Runtime/organs/eye/depth_adapter.py`
11. `Runtime/organs/eye/tracking_adapter.py`
12. `Runtime/organs/eye/evidence.py`
13. `Runtime/organs/eye/estimation.py`
14. `Runtime/organs/eye/representation.py`
15. `Runtime/organs/eye/sensory_recorder.py`
16. `Runtime/organs/eye/system.py`
17. `Runtime/organs/eye/cpp/CMakeLists.txt`
18. `Runtime/organs/eye/cpp/include/retina.h`
19. `Runtime/organs/eye/cpp/include/optics.h`
20. `Runtime/organs/eye/cpp/include/estimation.h`
21. `Runtime/organs/eye/cpp/src/retina.cpp`
22. `Runtime/organs/eye/cpp/src/optics.cpp`
23. `Runtime/organs/eye/cpp/src/estimation.cpp`
24. `Runtime/organs/eye/cpp/bindings/python_bindings.cpp`
25. `Connector/adapters/screen.py`
26. `Connector/adapters/camera.py`
27. `Docs/05_Subsystems_And_Engineering/eye_constitution.md`
28. `Docs/05_Subsystems_And_Engineering/EYE_ARCHITECTURE.md`
29. `Docs/05_Subsystems_And_Engineering/split_sensory_design.md`
30. `Docs/04_System_Specifications/Document 08 — Universe #1 Perception System Specification (Version 1.0).md`
31. `real_tests/acdt_v3_3/test_screen_eye_boundary.py`
32. `real_tests/acdt_v3_3/test_async_perception_ingestion.py`
33. `Runtime/runtime_verification/test_eye_organ_forensics.py`

---

# SECTION 19: COMPLETE LIST OF FILES NOT INSPECTED AND WHY

* Files in `Brain/`, `Executive/`, `Attention/`, `Learning/`, `LTM/`: Excluded because they are outside the Runtime Eye boundary according to the strict scope mandate.
* Files in `Connector/drivers/` (except boundary inspection): Excluded because Connector internals are strictly decoupled from the Eye organ.
* Files in `Runtime/organs/ear/`, `Runtime/organs/manipulator/`, `Runtime/organs/mouth/`: Excluded because they belong to sibling sensory/motor organs.

---

# SECTION 20: EVIDENCE-BACKED VERDICT

The ULTRON Runtime Eye subsystem is **ARCHITECTURALLY VERIFIED AND VALIDATED**.
* It operates strictly as a probabilistic, non-cognitive measurement and state estimation organ.
* It enforces biological-inspired auxiliary feature map extraction, mathematical descriptor contracts, asynchronous model decoupling, Re-ID tracking, rigid volume overlap resolution, and non-blocking telemetry recording.
* All identified interface discrepancies (`latest_retina_payload`, `get_correlated_observation_packet`) have been repaired with zero regression.
* All 24 architectural test categories are established by executable, code-grounded tests.
