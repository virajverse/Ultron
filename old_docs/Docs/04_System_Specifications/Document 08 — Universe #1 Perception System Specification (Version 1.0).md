# Document 08 — Universe #1 Perception System Specification (Version 1.0)

---

# Status

**DRAFT V1.0 — RELEASE FOR REVIEW**

---

## 1. Executive Summary

The Perception System (Phase 5) is the primary sensory transduction subsystem of the Brain, converting raw physical and virtual inputs from the external world into a unified, typed, deterministic, and immutable Scene representation of reality. It bridges the gap between hardware/virtual device streams and the cognitive cycle stages of the Executive.

```
       ┌────────────────────────┐
       │   Raw Sensor Streams   │ (Screen, Camera, Audio, Keyboard, Clipboard, etc.)
       └───────────┬────────────┘
                   ▼
       ┌────────────────────────┐
       │   Perception System    │ (Detection, Extraction, Health & Sync, Fusion)
       └───────────┬────────────┘
                   ▼
       ┌────────────────────────┐
       │    PerceivedReality    │ (Unified, Immutable Scene of ObjectNodes)
       └───────────┬────────────┘
                   ▼
       ┌────────────────────────┐
       │    Attention System    │ (Stage 2 Cognitive Filtering)
       └────────────────────────┘
```

The system acts as a pure, non-reasoning transducer. It does not prioritize, filter, or make decisions. It exists to register, type, and fusion sensor streams into structured representations, enabling the Attention System to perform downstream cognitive selection.

---

## 2. Goals & Non-Goals

### Goals
* **Multi-Sensor Support:** Ingest streams from screen captures, camera video, microphone audio, input devices (mouse, keyboard), window managers, browser tracking, clipboard buffers, and filesystem states.
* **Deterministic Sensor Fusion:** Fuse temporal and spatial data from multiple sources into a single, cohesive snapshot of reality.
* **Sensor Time Synchronization (P0):** Align different polling rates using a unified timestamp synchronization model (`capture_timestamp`, `sensor_timestamp`, `frame_id`, `sensor_sequence_id`).
* **Sensor Health Monitoring (P1):** Maintain runtime health state trackers (`SensorHealthState`) for every registered sensor adapter to isolate failures gracefully.
* **Perception Provenance (P1):** Annotate every detected node with comprehensive source metadata (`PerceptionProvenance`) for tracking confidence, latencies, and detector versions.
* **Extensibility:** Support future sensor classes (thermal, depth cameras, eye-trackers) via abstract adapters without breaking the frozen interfaces.

### Non-Goals
* **No Attention Filtering:** Perception must not prioritize. It forwards all extracted representations to the Attention System.
* **No Reasoning or Logic:** The subsystem does not infer goals, plans, or emotional valences; it only reports observable structures.
* **No Cognitive State Modification:** Perception cannot write to Working Memory or modify Long-Term Memory indexes.

---

## 3. Architecture Overview

The Perception System is structured in a modular, layered stack that separates hardware interfaces, processing pipelines, and fusion builders:

```
┌────────────────────────────────────────────────────────────────────────┐
│                        IPerceptionSystem Boundary                      │
├────────────────────────────────────────────────────────────────────────┤
│  ┌──────────────────────────────────────────────────────────────────┐  │
│  │                     Sensor Fusion Engine                         │  │
│  └────────────────────────────────▲─────────────────────────────────┘  │
│                                   │                                    │
│  ┌────────────────────────────────┴─────────────────────────────────┐  │
│  │        Scene Builder      ◄───►        Object Builder            │  │
│  └────────────────────────────────▲─────────────────────────────────┘  │
│                                   │                                    │
│  ┌────────────────────────────────┴─────────────────────────────────┐  │
│  │      Vision Pipeline      ◄───►        Audio Pipeline            │  │
│  └────────────────────────────────▲─────────────────────────────────┘  │
│                                   │                                    │
│  ┌────────────────────────────────┴─────────────────────────────────┐  │
│  │                    Abstract Sensor Adapters                      │  │
│  │  (Screen Capture, Camera, OCR, Audio, Clipboard, Input, Systems)  │  │
│  └──────────────────────────────────────────────────────────────────┘  │
└────────────────────────────────────────────────────────────────────────┘
```

1. **Sensor Plugin Architecture & Sensor Adapters Layer:** Rather than hardcoding devices, the orchestrator delegates sensor storage to a dynamic `SensorRegistry`. Adapters (Screen Capture, Camera, Audio, Clipboard, OS State, Input hooks) inherit from `ISensorAdapter` and register dynamically. This enables adding new sources (e.g., Virtual Camera, OBS Stream) without changing the main class.
2. **Vision & Audio Pipeline Layer:** Independent processing loops. The Vision Pipeline decouples direct detector calls by utilizing a dynamic `DetectorRegistry` (registering YOLO, OCR, Face, Pose, Barcode, etc. models).
3. **Pipeline Context:** All pipelines, registries, and builders receive a unified `PerceptionContext` representing active workspace IDs, active goals, attention focus status, and capturing session UUID, supporting absolute traceability for debugging.
4. **Synthesis Layer (Object & Scene Builders):** Instantiates typed domain representations from raw bounding boxes/text and computes spatial/temporal relationship graphs.
5. **Sensor Fusion Engine:** Performs deterministic synchronization of multi-channel frames, checks sensor health states, and compiles the final `PerceivedReality` data structure.

---

## 4. Dependency Diagram

The system maintains a strict top-down flow of dependency, referencing interfaces and domain models directly. Lower-level drivers do not access the orchestrator, preventing circular imports.

```mermaid
graph TD
    Brain[Brain] --> Executive[Executive]
    Executive --> IPerceptionSystem[interfaces/IPerceptionSystem]
    IPerceptionSystem --> PerceptionSystem[systems/perception/system.py]
    PerceptionSystem --> ISensorAdapter[interfaces/ISensorAdapter]
    PerceptionSystem --> ISensorFusion[interfaces/ISensorFusion]
    PerceptionSystem --> ISceneBuilder[interfaces/ISceneBuilder]
    PerceptionSystem --> IObjectBuilder[interfaces/IObjectBuilder]
    ISensorAdapter --> SensorAdapters[systems/perception/adapters]
    SensorAdapters --> SensorModels[models/SensorReading & SensorHealth]
    PerceptionSystem --> IVisionDetector[interfaces/IVisionDetector]
    PerceptionSystem --> IAudioProcessor[interfaces/IAudioProcessor]
    IVisionDetector --> VisionPipeline[systems/perception/pipeline/vision]
    IAudioProcessor --> AudioPipeline[systems/perception/pipeline/audio]
    VisionPipeline --> IOCRProvider[interfaces/IOCRProvider]
    VisionPipeline --> IObjectDetector[interfaces/IObjectDetector]
    
    %% Models Boundary
    PerceptionSystem --> DomainModels[models/cycle_models.py & knowledge_rep.py]
```

---

## 5. Module Breakdown

The subsystem codebase is organized into isolated modules containing specialized logic:

* **`systems/perception/system.py`:** Contains the concrete `PerceptionSystem` orchestrator. It manages the sensors thread pool, lifecycle steps, and serves as the Executive stage entrypoint.
* **`systems/perception/adapters/`:** Directory containing specific device drivers implementing `ISensorAdapter` (e.g. `camera.py`, `screen.py`, `audio.py`, `clipboard.py`, `os_state.py`).
* **`systems/perception/pipeline/vision.py`:** Standardized vision processing flow coordinating pre-processing, YOLO, OCR, and coordinate layout mapping.
* **`systems/perception/pipeline/audio.py`:** High-performance audio processor handling stream chunking, noise gates, and speech transcription.
* **`systems/perception/pipeline/fusion.py`:** Time synchronization manager aligning capturing intervals and determining master fusion timestamps.
* **`systems/perception/pipeline/builder.py`:** Houses object and relationship mapping schemas, instantiating immutable `Scene` frames.

---

## 6. Package Structure

```
systems/
│
└── perception/
    ├── __init__.py
    ├── system.py                # Main System orchestrator
    ├── exceptions.py            # Perception custom exceptions
    │
    ├── adapters/
    │   ├── __init__.py
    │   ├── base.py              # Base abstract adapter helper
    │   ├── screen.py            # Screen capture driver
    │   ├── camera.py            # OpenCV camera wrapper
    │   ├── audio.py             # Microphone audio listener
    │   ├── clipboard.py         # Clipboard monitor
    │   ├── window_state.py      # Active OS Window State tracker
    │   ├── input_hooks.py       # Keyboard and mouse listener
    │   └── file_system.py       # Local file change watcher
    │
    └── pipeline/
        ├── __init__.py
        ├── vision.py            # Vision pipeline orchestrator
        ├── audio.py             # Audio pipeline orchestrator
        ├── fusion.py            # Sensor Fusion engine
        └── builder.py           # Object and Scene builders
```

---

## 7. Interfaces

All public and internal communication boundaries cross abstract interfaces using type annotations. The interfaces are stored in `interfaces/system_interfaces.py`:

```python
from abc import ABC, abstractmethod
from typing import List, Tuple, Dict, Any, Optional
from models.cycle_models import (
    CognitiveInfo, PerceivedReality, UnderstandingResult, 
    PerceptionFrame, Scene, SensorReading, SensorMetadata,
    DetectedObject, DetectedText, AudioEvent, SensorHealthState
)

class IPerceptionSystem(ICognitiveSystem):
    @property
    @abstractmethod
    def name(self) -> str:
        """Returns the canonical name: 'perception'."""
        pass

    @abstractmethod
    def perceive(self, info: CognitiveInfo) -> PerceivedReality:
        """
        Stage 1 Entry Point.
        Triggers parallel sensor readings, resolves synchronization,
        applies fusion, and outputs the final PerceivedReality Scene.
        """
        pass

    @abstractmethod
    def understand(self, perceived: PerceivedReality) -> UnderstandingResult:
        """
        Stage 3 Entry Point.
        Analyzes the static representations in PerceivedReality to extract
        implicit spatial, semantic, and temporal relational links.
        """
        pass

    @abstractmethod
    def register_sensor(self, sensor: "ISensorAdapter") -> None:
        """Dynamically registers a sensor adapter with the system's SensorRegistry."""
        pass

    @abstractmethod
    def unregister_sensor(self, sensor_id: str) -> None:
        """Dynamically unregisters a sensor adapter from the system's SensorRegistry."""
        pass


class ISensorAdapter(ABC):
    @property
    @abstractmethod
    def sensor_id(self) -> str:
        """Unique identifier of the sensor instance."""
        pass

    @property
    @abstractmethod
    def health_state(self) -> SensorHealthState:
        """Returns the real-time health state of the hardware/driver."""
        pass

    @abstractmethod
    def initialize(self) -> None:
        """Allocates hardware interfaces, streams, or operating system hooks."""
        pass

    @abstractmethod
    def capture(self) -> SensorReading:
        """
        Polls the hardware/stream for the latest reading.
        Must assign a capture and sensor sequence timestamp.
        """
        pass

    @abstractmethod
    def shutdown(self) -> None:
        """Releases all open descriptors, threads, and hardware resources."""
        pass


class IVisionDetector(ABC):
    @abstractmethod
    def detect_elements(self, raw_frame: bytes, metadata: SensorMetadata) -> List[DetectedObject]:
        """Runs bounding box detection using localized models (e.g. YOLO)."""
        pass


class IOCRProvider(ABC):
    @abstractmethod
    def extract_text(self, raw_frame: bytes, bounding_box: BoundingBox) -> List[DetectedText]:
        """Extracts characters and words from visual bounds."""
        pass


class IAudioProcessor(ABC):
    @abstractmethod
    def process_stream(self, audio_data: bytes) -> Tuple[List[AudioEvent], str]:
        """Splits audio buffers into events and transcribed speech text."""
        pass


class ISensorFusion(ABC):
    @abstractmethod
    def fuse_readings(self, readings: Tuple[SensorReading, ...]) -> PerceptionFrame:
        """Combines multiple independent readings into one unified frame."""
        pass


class IObjectBuilder(ABC):
    @abstractmethod
    def build_object(self, detection: DetectedObject, provenance: PerceptionProvenance) -> ObjectNode:
        """Converts raw detection attributes into a concrete immutable ObjectNode."""
        pass


class ISceneBuilder(ABC):
    @abstractmethod
    def construct_scene(self, frame: PerceptionFrame) -> Scene:
        """Fuses ObjectNodes and coordinates them into a spatial Scene topology."""
        pass


class ISensorRegistry(ABC):
    @abstractmethod
    def register(self, sensor: ISensorAdapter) -> None:
        """Adds a sensor adapter to the registry."""
        pass

    @abstractmethod
    def unregister(self, sensor_id: str) -> None:
        """Removes a sensor adapter from the registry by ID."""
        pass

    @abstractmethod
    def get_sensor(self, sensor_id: str) -> Optional[ISensorAdapter]:
        """Retrieves a sensor adapter by ID."""
        pass

    @abstractmethod
    def get_all_sensors(self) -> Tuple[ISensorAdapter, ...]:
        """Returns all registered sensor adapters."""
        pass


class IDetectorRegistry(ABC):
    @abstractmethod
    def register_detector(self, detector_id: str, detector: IVisionDetector) -> None:
        """Registers a vision detector model (e.g. YOLO, OCR, Face)."""
        pass

    @abstractmethod
    def unregister_detector(self, detector_id: str) -> None:
        """Unregisters a detector."""
        pass

    @abstractmethod
    def get_detector(self, detector_id: str) -> Optional[IVisionDetector]:
        """Retrieves a registered detector by ID."""
        pass


class IResourceManager(ABC):
    @abstractmethod
    def acquire(self, key: str, allocator: Callable[[], Any]) -> Any:
        """Acquires a resource, initializing it if not present."""
        pass

    @abstractmethod
    def release(self, key: str) -> None:
        """Releases and cleans up a specific resource."""
        pass

    @abstractmethod
    def release_all(self) -> None:
        """Releases all central resources in order."""
        pass


class ISensorEventBus(ABC):
    @abstractmethod
    def publish(self, topic: str, reading: SensorReading) -> None:
        """Publishes a sensor reading event to subscribers."""
        pass

    @abstractmethod
    def subscribe(self, topic: str, handler: Callable[[SensorReading], None]) -> None:
        """Subscribes a callable handler to a sensor reading topic."""
        pass


class IPerceptionSessionRecorder(ABC):
    @abstractmethod
    def start_recording(self, file_path: str) -> None:
        """Initializes a new recording file/session stream."""
        pass

    @abstractmethod
    def record_cycle(self, context: "PerceptionContext", frame: PerceptionFrame, scene: Scene) -> None:
        """Appends a single perception cycle event log."""
        pass

    @abstractmethod
    def stop_recording(self) -> None:
        """Closes the current session recorder file."""
        pass


class IClockProvider(ABC):
    @abstractmethod
    def monotonic_time(self) -> float:
        """Returns the uniform system monotonic time (in seconds) to prevent timezone drift."""
        pass
```

---

## 8. Domain Models

All domain models are designed as immutable, frozen dataclasses to ensure thread safety. The schema specifications are located in `models/cycle_models.py`:

```python
from dataclasses import dataclass, field
from enum import Enum, auto
from typing import Dict, Any, List, Optional, Tuple, Mapping
from uuid import UUID
from models.knowledge_rep import ObjectNode, RelationNode, KnowledgeNode

class SensorHealthState(Enum):
    READY = auto()
    DEGRADED = auto()
    DISCONNECTED = auto()
    FAILED = auto()
    RECOVERING = auto()


@dataclass(frozen=True)
class SensorTimeSync:
    sensor_timestamp: float       # Epoch or internal tick of sensor device
    capture_timestamp: float      # Monotonic system time at capture
    frame_id: int                 # Global frame identifier
    sensor_sequence_id: int       # Monotonic sequence counter of individual sensor
    schema_version: int = 1


@dataclass(frozen=True)
class SensorCapabilities:
    supports_video: bool
    supports_audio: bool
    supports_depth: bool
    supports_text: bool
    supports_objects: bool
    supports_streaming: bool
    supports_batch: bool
    max_fps: float
    resolution: Optional[Tuple[int, int]]
    latency: float
    schema_version: int = 1


@dataclass(frozen=True)
class PerceptionProvenance:
    perception_session_id: UUID  # Direct linkage to the perception session/observation
    source_sensor: str            # Sensor ID of the capturing hardware
    detector_name: str            # Model or processor identifier
    detector_version: str         # SemVer string of the detector algorithm
    model_version: str            # Local identifier of the weights/model file used
    weights_hash: str             # Cryptographic hash (MD5/SHA256) of model parameter weights
    confidence: float             # Ingress confidence score (0.0 to 1.0)
    processing_latency: float     # Subsystem processing latency in milliseconds
    schema_version: int = 1


@dataclass(frozen=True)
class SensorMetadata:
    sensor_id: str
    sensor_type: str              # vision, audio, text, telemetry
    health_state: SensorHealthState
    quality_score: float          # Signal fidelity score: 0.0 (unusable/corrupt) to 1.0 (perfect)
    sample_rate: float
    capabilities: SensorCapabilities
    config: Dict[str, Any]        # Sensor-specific configurations (CameraConfig, ScreenConfig, etc.)
    schema_version: int = 1


@dataclass(frozen=True)
class SensorReading:
    sync_metadata: SensorTimeSync
    sensor_metadata: SensorMetadata
    raw_payload: bytes            # JPEG image, PCM sound buffers, or text files
    structured_payload: Dict[str, Any]
    schema_version: int = 1


@dataclass(frozen=True)
class BoundingBox:
    x_min: float                  # Scaled coordinate range: 0.0 to 1.0
    y_min: float
    x_max: float
    y_max: float
    schema_version: int = 1


@dataclass(frozen=True)
class DetectedObject:
    label: str
    bounding_box: BoundingBox
    confidence: float
    extracted_features: Dict[str, Any]
    schema_version: int = 1


@dataclass(frozen=True)
class DetectedText:
    text: str
    bounding_box: BoundingBox
    confidence: float
    schema_version: int = 1


@dataclass(frozen=True)
class AudioEvent:
    event_type: str               # knock, beep, keyword, background_noise
    confidence: float
    duration: float
    schema_version: int = 1


@dataclass(frozen=True)
class WindowState:
    process_name: str
    window_title: str
    window_dimensions: Tuple[int, int, int, int]
    is_focused: bool
    schema_version: int = 1


@dataclass(frozen=True)
class ClipboardState:
    content_type: str             # text, image, file_list
    data_size: int
    data_hash: str
    schema_version: int = 1


@dataclass(frozen=True)
class BrowserState:
    current_url: str
    page_title: str
    active_tab_index: int
    schema_version: int = 1


@dataclass(frozen=True)
class PerceptionFrame:
    perception_session_id: UUID  # Unique group ID for this perception observation cycle
    master_sync: SensorTimeSync
    readings: Tuple[SensorReading, ...]
    aggregated_health: Mapping[str, SensorHealthState]
    schema_version: int = 1


@dataclass(frozen=True)
class Scene:
    scene_id: UUID
    perception_session_id: UUID  # Traces this scene to its perception cycle source
    timestamp: float
    master_sync: SensorTimeSync
    objects: Tuple[ObjectNode, ...]
    relations: Tuple[RelationNode, ...]
    visible_texts: Tuple[DetectedText, ...]
    window_context: Optional[WindowState] = None
    clipboard_context: Optional[ClipboardState] = None
    browser_context: Optional[BrowserState] = None
    scene_version: int = 1
    schema_version: int = 1


@dataclass(frozen=True)
class PerceptionMetrics:
    total_acquisition_latency: float
    sensor_latencies: Mapping[str, float]
    active_sensor_count: int
    health_alerts_count: int
    fps: float
    dropped_frames_count: int
    failures_count: int
    recoveries_count: int
    memory_usage_bytes: int
    schema_version: int = 1


@dataclass(frozen=True)
class PerceptionContext:
    perception_session_id: UUID
    trace_id: UUID                 # Global unique trace identifier for tracking lifecycle steps
    parent_trace_id: Optional[UUID]# Links to upstream triggering events (e.g. attention, executive decisions)
    cycle_id: int
    workspace_id: Optional[UUID]
    sensor_time: float
    identity_signature: Optional[str]
    active_goals_ids: Tuple[UUID, ...]
    attention_state: Optional[Any] # Tracks recent focus status
    schema_version: int = 1


@dataclass(frozen=True)
class PerceptionConfig:
    enabled_sensors: Tuple[str, ...]
    sampling_interval: float
    synchronization_window: float  # Maximum delta-t allowed for frame alignment (seconds)
    schema_version: int = 1
```

---

## 9. Vision Pipeline

The Vision Pipeline is responsible for ingest, extraction, and normalization of visual sensor feeds. It supports two main visual sources: screen captures and camera feeds.

```
          ┌──────────────────────────┐     ┌──────────────────────────┐
          │      Screen Capture      │     │       Camera Feed        │
          └────────────┬─────────────┘     └────────────┬─────────────┘
                       │                                │
                       └───────────────┬────────────────┘
                                       ▼
                       ┌──────────────────────────────┐
                       │     Image Preprocessing      │ (Resize, Contrast Norm)
                       └───────────────┬──────────────┘
                                       ▼
                       ┌──────────────────────────────┐
                       │    YOLO Detection Engine     │ (Identify Visual Bounds)
                       └───────┬───────────────┬──────┘
                               │               │
                               │               ▼
                               │     ┌────────────────────────┐
                               │     │      OCR Engine        │ (Text Extraction)
                               │     └─────────┬──────────────┘
                               ▼               ▼
                       ┌──────────────────────────────┐
                       │   UI Component Classifier    │ (Identify button, icon, form)
                       └───────────────┬──────────────┘
                                       ▼
                       ┌──────────────────────────────┐
                       │    Unified Vision Output     │ (List[DetectedObject])
                       └──────────────────────────────┘
```

1. **Sensory Ingestion:** The Vision Pipeline receives raw visual buffers (`raw_payload` in JPG/PNG format or raw numpy matrices).
2. **Preprocessing:** Contrast normalization, resizing to model input dimensions, and noise filtering are applied.
3. **YOLO Detection Engine:** Locates general objects (people, laptops, chairs) or user interface elements (buttons, icons, text inputs) and outputs bounding boxes.
4. **OCR Engine:** Subsections of the image containing text are passed through the OCR Provider to extract characters, word mappings, and layout reading orders.
5. **UI Layout Classifier:** Analyzes the coordinate overlaps between text strings and UI elements to map label text to buttons or text fields, outputting a list of unified visual representations.

---

## 10. Audio Pipeline

The Audio Pipeline processes the microphone stream chunking and extracts acoustic structures and semantic statements:

```
                      ┌──────────────────────────────┐
                      │    Microphone Raw Buffer     │ (PCM Stream)
                      └───────────────┬──────────────┘
                                      ▼
                      ┌──────────────────────────────┐
                      │      Bandpass Filtering      │ (Remove background hums)
                      └───────────────┬──────────────┘
                                      ▼
                      ┌──────────────────────────────┐
                      │      Acoustic Gate Check     │ (Check dB against threshold)
                      └───────┬───────────────┬──────┘
                              │               │
                              ▼               ▼
                      ┌──────────────┐ ┌──────────────┐
                      │ Speech-To-Txt│ │  Sound Event │
                      │  Transcriber │ │  Classifier  │
                      └───────┬──────┘ └──────┬───────┘
                              │               │
                              └───────┬───────┘
                                      ▼
                      ┌──────────────────────────────┐
                      │    Structured Audio Output   │ (AudioEvent & Text strings)
                      └──────────────────────────────┘
```

1. **Microphone Stream:** Consumes raw PCM audio blocks (typically 16kHz, mono).
2. **Bandpass Filtering:** Attenuates frequency bands outside human speech (80Hz to 8000Hz) and filters ambient noise.
3. **Acoustic Gate Check:** Measures the signal-to-noise ratio and decibel level to prevent wasting cycles on silent audio frames.
4. **Speech-To-Text Transcriber:** Converts speech segments into text strings.
5. **Sound Event Classifier:** Categorizes background sound events (e.g. key clicks, notification dings, user speech).

---

## 11. Sensor Fusion Engine

The Sensor Fusion Engine combines the divergent asynchronous streams from the enabled sensors into a single, unified `PerceptionFrame`.

```
                    Vision Capture       Audio Capture       Clipboard Capture
                      (20 fps)            (Continuous)          (Event Driven)
                         │                     │                      │
                         ▼                     ▼                      ▼
                     Time Sync             Time Sync             Time Sync
                     Metadata              Metadata              Metadata
                         │                     │                      │
                         └───────────┬─────────┘                      │
                                     ▼                                │
                              Sliding Window                          │
                             Temporal Ingestion                       │
                                     │                                │
                                     ▼                                ▼
                     ┌──────────────────────────────────────────────────┐
                     │          Sensor Fusion Ingestion Window          │
                     │          Matches capture timestamps.             │
                     └──────────────────────┬───────────────────────────┘
                                            ▼
                                     FUSED FRAME
```

### Deterministic Alignment
Multiple sensors run on distinct schedules (e.g. Screen Capture at 10 Hz, Audio at 50 Hz, Clipboard on system event triggers). To resolve alignment, the engine uses a sliding window system:
1. When `perceive()` is called by the Executive, a global system monotonic timestamp is recorded ($T_{now}$).
2. The engine defines a sliding ingestion window $W_{sync}$ (configured in `PerceptionConfig`, e.g., $100\text{ms}$).
3. The engine fetches the most recent `SensorReading` from each sensor queue.
4. Any reading whose `capture_timestamp` falls within $[T_{now} - W_{sync}, T_{now}]$ is selected. If multiple frames from the same sensor are in the window, only the latest frame is selected.
5. If no frame exists within the window for a sensor, its last available frame is used, and the sensor metadata is tagged as `DEGRADED`.
6. **Conflict Resolution:** Readings are aggregated in a frozen tuple sorted deterministically by `sensor_id` (lexicographical string sort) and `sensor_sequence_id` (ascending sequence counter). This guarantees that identical sensor frames produce identical fused outputs.

### Frame Cache & Ring Buffer
To support cognitive interrupt recovery loops, the Sensor Fusion Engine maintains a thread-safe circular queue (Ring Buffer) of size 10 for each sensor channel. 
* Whenever a new `SensorReading` is captured, it is appended to the respective sensor's Ring Buffer.
* During Working Memory preemption or context-switching recovery, the Executive can query this Ring Buffer to retrieve past frames, ensuring cognitive continuity is preserved without triggering redundant hardware acquisitions.

### Unified Monotonic Sensor Clock
To eliminate alignment anomalies caused by local time zone shifts, manual clock updates, or Network Time Protocol (NTP) resynchronization events:
* The system utilizes a unified `ClockProvider` (conforming to `IClockProvider`) utilizing Python's `time.monotonic()` to timestamp all sensor captures.
* Time-deltas and fusion sliding windows ($W_{sync}$) are evaluated purely based on this monotonic reference clock, ensuring absolute time-delta determinism.

### Sensor Quality Score
Each sensory input and detector inference step registers a `quality_score` (representing input fidelity from `0.0` to `1.0` inside `SensorMetadata` and `PerceptionProvenance` models):
* A sensor can be connected and functional (`health_state` is `READY`), but have poor capture quality (e.g. webcam image is out-of-focus or blurry, yielding a `quality_score` of `0.4`).
* The Sensor Fusion engine and subsequent Attention filters utilize this score to determine prioritization. Low quality readings are down-weighted, and the scene builder will mark low-quality object detections with reduced confidence limits, preventing false-positive observations.

---

## 12. Object Builder

The Object Builder instantiates concrete cognitive objects (`ObjectNode`) from detected visual/auditory assets and tags them with processing provenance.

```python
# Pseudo-logic specification for IObjectBuilder:
class ObjectBuilder(IObjectBuilder):
    def build_object(self, detection: DetectedObject, provenance: PerceptionProvenance) -> ObjectNode:
        # 1. Resolve UUID deterministically based on coordinates and label signatures
        # to ensure the same object gets the same ID within the cycle
        derived_uuid = self.generate_deterministic_uuid(detection.label, detection.bounding_box)
        
        # 2. Compile spatial metadata attributes
        attributes = {
            "bounding_box": (
                detection.bounding_box.x_min,
                detection.bounding_box.y_min,
                detection.bounding_box.x_max,
                detection.bounding_box.y_max
            ),
            "provenance": {
                "perception_session_id": str(provenance.perception_session_id),
                "source_sensor": provenance.source_sensor,
                "detector_name": provenance.detector_name,
                "confidence": provenance.confidence,
                "latency": provenance.processing_latency
            },
            "features": detection.extracted_features
        }
        
        # 3. Construct the frozen ObjectNode representing this element
        return ObjectNode(
            node_id=derived_uuid,
            truth=TruthMetadata(
                source=TruthSourceEnum.OBSERVATION,
                status=TruthStatusEnum.VERIFIED,
                confidence=provenance.confidence
            ),
            timestamp=time.time(),
            version=1,
            origin="perception",
            importance_score=0.5, # Base default importance (to be adjusted by Attention)
            name=detection.label,
            attributes=attributes
        )
```

---

## 13. Scene Builder

The Scene Builder compiles the global spatial-relational schema of the environment. It acts as the final stage of Stage 1 processing, producing the immutable `Scene` structure.

### Spatial Topology Relations
The builder computes the spatial relations (`above`, `below`, `contains`, `overlaps`) between elements by checking bounding box intersections:
* **Contains:** If box A contains box B (i.e. $A_{xmin} \le B_{xmin}$ and $A_{xmax} \ge B_{xmax}$ and $A_{ymin} \le B_{ymin}$ and $A_{ymax} \ge B_{ymax}$).
* **Directional coordinates:** A is `above` B if the bottom edge of A is higher than the top edge of B ($A_{ymax} < B_{ymin}$).
* These relations are output as `RelationNode` records linking the corresponding object UUIDs.

### Immutable Composition
All variables in `Scene` are frozen. The resulting objects list and spatial relations are stored as sorted tuples, ensuring absolute structural determinism.

---

## 14. Lifecycle State Machine

The Perception System implements the standardized subsystem lifecycle state machine to safeguard executor state transitions:

```mermaid
stateDiagram-v2
    [*] --> UNINITIALIZED
    UNINITIALIZED --> INITIALIZING: initialize()
    INITIALIZING --> READY: READY status
    READY --> SHUTTING_DOWN: shutdown()
    SHUTTING_DOWN --> SHUTDOWN: Cleanup active hooks
    SHUTDOWN --> INITIALIZING: initialize() (Reboot)
    READY --> READY: reset()
```

### State Machine Transition Rules:
1. **UNINITIALIZED:** Subsystem is inactive. No memory allocations or sensor streams are open.
2. **INITIALIZING:** Active execution of `initialize()`. Performs capability checks, executes detector warmups, registers adapters to the Event Bus, and starts rate-controlled sensor stream loops.
3. **READY:** Perception system is operational. The `perceive()` interface accepts execution cycles.
4. **SHUTTING_DOWN:** Stops sensors, disconnects input listeners, shuts down the ThreadPoolExecutor, and flushes output queues.
5. **SHUTDOWN:** Subsystem resources are released. Safe for garbage collection or re-initialization.

*Calling any transition outside these rules must throw an `InvalidLifecycleTransitionError`.*

### Capability Negotiation & Detector Warmup
During `INITIALIZING`:
* **Sensor Capability Negotiation:** The orchestrator queries `SensorCapabilities` to check sensor requirements against active OS capabilities (e.g. OpenCV camera checks, system clipboard permissions, local CUDA/GPU presence). If a model like YOLO fails CUDA checks, the registry automatically negotiates and binds the CPU fallback detector configuration.
* **Detector Warmup:** Deep learning detectors (e.g., YOLO localizer, OCR Tesseract wrappers) execute a mock inference pass on a blank static buffer (warmup) before transitioning to `READY`. This avoids first-inference latency spikes (cold starts).

### Sensor Event Bus & Rate Controller
* **Sensor Event Bus:** All adapters publish captured readings to a decentralized `SensorEventBus` (implementing `ISensorEventBus`). Pipelines (Vision, Audio) and the Fusion engine subscribe to their respective sensor topics. This decouples thread-gating, allows recording replays, and simplifies adding future remote streams.
* **Sensor Rate Controller:** Sensors capture payloads at configurable rates tailored to CPU economy (e.g., Screen capture paced at 10 FPS, Camera at 30 FPS, Window focus at 5 FPS, Clipboard event-driven). Pacing loops throttle capture rates dynamically.

### Perception Session Recorder
The system supports a local serialization logger (`PerceptionSessionRecorder` implementing `IPerceptionSessionRecorder`).
* When active, every cycle's `PerceptionContext`, `PerceptionFrame`, and generated `Scene` are serialized to JSON Line files in a local recording folder. This enables offline replay, training model benchmarks, and detailed diagnostic replay runs.

### Capability Hot Reload
To support dynamic hardware connection changes (e.g. plugging/unplugging a USB Webcam or Headset) without system restarts:
* The `SensorRegistry` listens to system OS device events or periodic hardware polls.
* Upon detecting device plug/unplug, the registry performs a hot reload.
* It dynamically registers or updates the relevant adapter, negotiates its new `SensorCapabilities` profile, updates the event bus subscription bindings, and resets the target sensor capture loop within the lock scope, ensuring complete non-disruptive execution.

---

## 15. Thread Safety & Concurrency

The Perception System coordinates multiple background sensor streams concurrently without creating lock contention or race conditions.

```python
# Concurrency Architecture:
class PerceptionSystem(IPerceptionSystem):
    def __init__(self, config: PerceptionConfig):
        self._lock = threading.RLock() # Guards orchestrator state changes
        self._state = SystemStateEnum.UNINITIALIZED
        self._sensors: Dict[str, ISensorAdapter] = {}
        
        # Double-buffer queue to receive asynchronous sensor frames safely
        self._sensor_buffers: Dict[str, queue.Queue] = {}
        self._executor: Optional[ThreadPoolExecutor] = None
```

### Thread Safeguards:
* **Background Worker Threading:** Each enabled sensor runs its capture loop in a dedicated background worker spawned inside the Perception system's thread pool executor.
* **Double Buffering:** Sensors write their readings directly to dedicated thread-safe queues. When `perceive()` is invoked, the system extracts the newest frame from the queue, preventing blocking operations during read acquisition.
* **Reentrant Locking:** The main orchestrator uses an `RLock`. Any update to sensor states, sensor configurations, or system lifecycle states is executed inside the lock scope.

### Centralized Resource Manager
To ensure absolute safety during shutdown, boot, or soft-reboot sweeps, the system implements a centralized `ResourceManager` (conforming to `IResourceManager`).
* The manager tracks all file descriptors, system win32 API hooks, open PyAudio/OpenCV device streams, and background executor thread pools.
* When transitioning to `SHUTTING_DOWN`, the orchestrator invokes `release_all()`, closing resources in a deterministic, reverse-dependency order (releasing cameras and microphones first, followed by memory queues and lastly the thread pool executors). This completely mitigates connection leaks and deadlocks.

---

## 16. Determinism Specification

Perception must provide deterministic scene representations to prevent cognitive jitter downstream:

1. **Deterministic Coordinate Normalization:** Visual coordinates are converted from absolute pixels to floating-point ratios scaled to $[0.0, 1.0]$. This isolates detection outputs from resolution scale changes.
2. **Sorted collections:** All internal lists of objects, relations, and text outputs are converted to `tuple` structures and sorted by deterministic keys:
   * **Objects:** Sorted ascending by `node_id` (converted to string hex).
   * **Relations:** Sorted ascending by `source_id` -> `target_id` -> `relation_type`.
   * **Texts:** Sorted ascending by spatial position `x_min` then `y_min`.
3. **No random seeds:** Any machine learning model (e.g. YOLO, STT engine) runs in a deterministic evaluation configuration with fixed confidence cutoffs.

---

## 17. Error Handling

To maintain cognitive continuity, the Perception System must handle hardware unplug/plug actions and processing crashes without stopping the Executive cycle.

### Custom Exception Hierarchy:
* `PerceptionError` (Base exception)
  * `SensorUnavailableError` (Raised when a required sensor cannot be initialized or fails to connect)
  * `InvalidSensorStateError` (Raised when performing operations on active sensors while in shutdown)
  * `OCRFailureError` (Raised when processing pipeline blocks on OCR failures)
  * `ObjectDetectionError` (Raised when YOLO backend throws validation exceptions)
  * `FusionError` (Raised when synchronization delta-t exceeds maximum configurations)
  * `SceneBuildError` (Raised when spatial topologizing crashes)

### Fault Isolation & Graceful Recovery
* If a sensor adapter crashes or disconnects (e.g. camera unplugged):
  1. The sensor adapter changes its health state to `DISCONNECTED` or `FAILED`.
  2. The system logs a warnings channel event.
  3. Instead of crashing, `perceive()` continues the cycle using the remaining active sensors.
  4. The Attention System receives a `Scene` labeled with the current `SensorHealthState` metrics, allowing the Executive to adjust cognitive goals (e.g., trying to recover or reporting a hardware alert).

### Health Heartbeat & Auto-Recovery Loop
To prevent permanent sensor drop-outs, the `PerceptionSystem` runs a periodic background health check heartbeat (every 2.0 seconds):
* Every registered sensor is polled for its status.
* If a sensor is in a `FAILED` or `DISCONNECTED` state, the orchestrator triggers a soft re-initialization loop on the adapter.
* State transitions follow: `READY` -> `DEGRADED` (missing frames/degraded resolution) -> `FAILED` / `DISCONNECTED` -> `RECOVERING` (initiating reboot) -> `READY`.

### Performance Budgeting & Degraded Modality
To prevent sensory processing latency from bottlenecking the cognitive cycle (overall budget: max 80ms), we enforce hard component-level processing ceilings:
* **YOLO Object Detection:** Max latency budget = 40 ms
* **OCR Text Extraction:** Max latency budget = 25 ms
* **Sensor Fusion:** Max latency budget = 5 ms
* **Scene Construction:** Max latency budget = 10 ms
* **Degraded Fallback Trigger:** If a detector exceeds its designated budget for 3 consecutive cycles, the orchestrator changes its health metric to `DEGRADED` and automatically cascades its parameters to use a low-resolution or small-size fallback model (or stub simulation) to restore standard latency timelines.

---

## 18. Executive Integration

Stage 1 is integrated within `Executive.orchestrate_cycle()` as the primary entry point:

```python
# Executive Orchestration Stage 1-3 Data Flow:
def orchestrate_cycle(self, info: CognitiveInfo) -> ApprovedDecision:
    try:
        # Step 2: Transition Mind to OBSERVING
        self.mind.transition_to(CognitiveStateEnum.OBSERVING)

        # Stage 1: Ingest environment context and trigger Perception
        perceived: PerceivedReality = self.perception.perceive(info)

        # Construct AttentionContext from active workspace and identity state
        attention_context = self._build_attention_context()

        # Stage 2: Attention cognitive filtering
        focused: FocusedInformation = self.attention.focus(perceived, attention_context)

        # Stage 3: Perception Semantic Understanding
        understanding: UnderstandingResult = self.perception.understand(perceived)
        
        # Transition Mind to THINKING
        self.mind.transition_to(CognitiveStateEnum.THINKING)
        
        # Stage 4: Working Memory Update
        self.working_memory.update_state(focused)
        ...
```

### Data Flow Diagram:
```
[External Environment]
        │ (Physical/Virtual signals)
        ▼
 [Sensor Acquisition] ──► Ingest via ISensorAdapter.capture()
        │
        ▼
   [Perception] ───────► Parse Vision/Audio pipelines
        │              ► Run Sensor Fusion & Scene Builder
        ▼
[PerceivedReality] ────► Unified Scene containing ObjectNodes with Provenance
        │
        ▼
   [Attention] ────────► Filters elements using AttentionPolicy weights
        │
        ▼
[FocusedInformation] ──► Populates Active Workspace of Working Memory
```

---

## 19. Future Extension Strategy

The design abstracts sensor behaviors to allow seamless extensions:

* **Depth Camera & Thermal Camera:** Add a new `DepthSensorAdapter` class implementing `ISensorAdapter`. The output `SensorReading` contains depth matrices stored in the `raw_payload`. The Object Builder reads the depth metadata from `structured_payload` and updates the `bounding_box` with a 3D volume mapping ($z_{min}$, $z_{max}$ attributes in `ObjectNode`).
* **Multi-Monitor / Multi-Camera:** Register multiple instances of the vision adapter (e.g. `screen_0`, `screen_1`, `camera_left`, `camera_right`). The Sensor Fusion engine automatically aligns them by sorting their respective `sensor_id` values.
* **Vision-Language Models (VLM):** Replace the static `IVisionDetector` class with a `VLMDetector` that maps the entire visual scene into natural language descriptions or semantic nodes, outputting structured classifications directly into the Scene constructor.

---

## 20. Development Roadmap

The development of the Perception System is divided into four milestones:

### Milestone 1: Sensor Adapter Layer & Time Sync (P0)
* **Goal:** Implement the base `ISensorAdapter` interface, write adapters for Screen Capture, Clipboard, and System State. Implement the `SensorTimeSync` model and verify thread-safe queue updates.
* **Duration:** 1 week.

### Milestone 2: Processing Pipelines (YOLO & OCR) (P1)
* **Goal:** Implement the Vision Pipeline wrapper (pre-processing, YOLO, OCR layout mapper). Implement the Sound Event classification and Speech-To-Text wrapper.
* **Duration:** 2 weeks.

### Milestone 3: Object & Scene Builders (P1)
* **Goal:** Implement `IObjectBuilder` mapping detections to standard `ObjectNode` records containing `PerceptionProvenance`. Implement spatial relation solvers.
* **Duration:** 1 week.

### Milestone 4: Sensor Fusion & Executive Integration
* **Goal:** Write the deterministic `SensorFusionEngine` with sliding window synchronization. Integrate within the `Executive` cycle and run stress tests across 10,000 cycles.
* **Duration:** 1 week.
