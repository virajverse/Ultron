# EYE_ARCHITECTURE.md — Canonical Eye Architecture Specification

## Version 2.6 | Production-Grade Reference Manual

---

# CHAPTER 1: Philosophy, Mission & Biological Limits

### 1.1 Philosophy & The Nature of Perception
The Eye operates on the fundamental realization that **Perception is Never Truth.** The physical world cannot be directly accessed; it can only be estimated through indirect sensory observations. 

Therefore, the core, non-negotiable responsibility of the Eye is:
> The Eye does not observe reality directly. It observes light reflected from the environment, converts that light into structured evidence, continuously integrates that evidence over time, and maintains the best physically consistent estimate of the external world.
>
> **Perception is estimation. Estimation is not truth. Truth is unknowable to the Eye.**

### 1.2 Universal Adapter Philosophy
One Eye, Many Bodies (Laptop, Phone, Drone, Robot, AR Glasses, CCTV, Future Devices). The Eye core is never body-specific or platform-dependent. Device variations are handled entirely by Visual Adapters.

### 1.3 Boundary Layers
The system enforces a strict boundary:
```
Hardware ──> Runtime ──> Connector ──> Visual Adapter ──> Eye
```
* The Eye **never** communicates with physical hardware or device drivers directly.
* The Eye **never** calls DirectShow, Media Foundation, Android Camera2 API, Camera Driver, or V4L2 interfaces. That is owned by the Runtime.
* **Runtime Responsibilities**: Driver management, OS permission hooks, battery status, USB connection states, camera discovery, hardware diagnostics, power states (sleep/wake).
* **Connector Responsibilities**: Message routing, device registration, identity system, compatibility scans, physical transport, and clock time sync.
* **Visual Adapter Responsibilities**: Converts body-specific raw sensory measurements into the standardized `VisualMeasurementStream`.

### 1.4 Transient Sensory Vehicles: The Frame
In this architecture, the concept of a "Frame" is strictly demoted. 
* A Frame is **not** a cognitive data structure.
* A Frame is merely a transient transport vehicle designed to carry light metadata from the physical sensor to the first stage of the Retina.
* Once local gradients and features are extracted, the Frame is discarded. The downstream layers operate entirely on symbolic evidence streams and geometric models. 

### 1.5 Biological Vision Limits
To ensure physical realism and facilitate grace-degradation profiling, the Eye architecture explicitly models and enforces biological sensory constraints:
1. **Sensor Shot Noise**: At low lighting levels ($L < 1.0\text{ lux}$), incoming photon statistics introduce high shot noise. The system dynamically reduces evidence weights for observations made under these conditions.
2. **Visual Blind Spots**: Structural constraints (such as physical camera placement boundaries or lens occlusions) are mapped. If an object passes through a blind spot, the system is prevented from declaring it deleted; the object state is transitioned to `Occluded` or `Predicted`.
3. **Motion Blur Integration**: Fast rotational camera motion degrades image sharpness. The Eye uses gyroscope velocity integration to estimate a motion blur coefficient, reducing the reliability weights of features extracted during high-angular-rate cycles.
4. **Luminance & Chromatic Adaptation Delay**: Similar to biological pupil expansion and chemical adaptations, changing from high-exposure environments to low-exposure environments requires an adaptation period ($\tau = 200\text{ ms} - 1.5\text{ seconds}$). During this period, optical processing signals are flagged with low confidence.
5. **Peripheral Acuity Loss**: To optimize computing budgets, visual features are processed at high resolution only within a central foveal cone. The peripheral region processes low-frequency changes only, mimicking biological vision.
6. **After-Images (Pixel Persistence)**: High sensor latency leads to ghosting artifacts. The Optical Layer models sensor lag to prevent trailing frames from generating ghost observations.

### 1.6 Perceptual Graph Locality
A Perceptual Representation is local to one Eye instance. It is never the global representation of reality.

---

# CHAPTER 2: Eye Anatomy (Subsystem Architecture)

The Eye system is partitioned into seven distinct, isolated "organs," each owning a specific segment of the perception pipeline:

```
        VISUAL MEASUREMENT STREAMS (Visual Adapter)
                            │
                            ▼
               [1] OPTICS (Lens & Light)
                            │
                            ▼
        [2] RETINA & SENSOR FUSION (Gradients & Alignment)
                            │
                            ▼
           [3] VISUAL CORTEX (Perception Engine)
                            │ (Entity Observations)
                            ▼
          [4] EVIDENCE LAYER (Evidence Aging & Ledgers)
                            │ (Evidence Nodes)
                            ▼
        [5] PERCEPTUAL ESTIMATION LAYER (Perceptual Estimation)
                            │ (Estimation Transactions)
                            ▼
       [6] PERCEPTUAL REPRESENTATION LAYER (State Ledger)
                            │
                            ▼
       [7] INTERFACE LAYER (IEyeQuery & Delta Publication)
                            │
                            ▼
                          BRAIN
```

### 2.1 Visual Flow Pipeline
The canonical sequence of sensory integration flows as follows:
$$\text{Visual Measurement Streams} \longrightarrow \text{Sensor Fusion} \longrightarrow \text{Observation} \longrightarrow \text{Evidence} \longrightarrow \text{State Estimation} \longrightarrow \text{Perceptual Representation} \longrightarrow \text{Perceptual State Delta} \longrightarrow \text{Brain}$$

### 2.2 Optics Organ
* **Scope**: Handles physical light convergence interfaces.
* **Responsibilities**: Receives the standardized `VisualMeasurementStream` and executes optical adjustments (lens focal calibrations).
* **Failure Behavior**: If physical input sources disconnect, stops execution pipelines gracefully and flags diagnostic logs.

### 2.3 Retina & Sensor Fusion Organ
* **Scope**: Responsible for bottom-up, low-level signal processing and alignment of multi-sensor inputs.
* **Responsibilities**: Local edge tracking, contrast normalization, optical flow calculations, and keypoint tracking. Performs spatial alignment (extrinsics projection offsets) and temporal alignment (timestamp matching) of multi-sensor inputs (RGB + Depth + Thermal + Screen + IMU) to create standardized observations.
* **Failure Behavior**: Falls back to software-based color calculations if NPU/GPU vector accelerators fail. Flags sensor alignment errors in the diagnostics report.

### 2.4 Visual Cortex Organ (Perception Engine)
* **Scope**: Coordinates the execution of pluggable perception models (Plugins).
* **Responsibilities**: Invokes entity observation, texture mapping, and depth plugins to produce raw observations.
  > **The Visual Cortex Organ is a biological-inspired computational subsystem inside the Eye and must not be confused with the biological visual cortex of the Brain.**
* **Failure Behavior**: Restarts crashed subprocesses within isolated containers without affecting Core execution loops.

### 2.5 Evidence Layer Organ
* **Scope**: Governs observation ingestion, validation, and historical ledgers.
* **Responsibilities**: Applies sensor reliability indexes, constructs the Evidence Ledger, executes evidence aging, and translates observations to weighted evidence.
* **Failure Behavior**: Rejects observations that lack valid sensor credentials or metadata formats.

### 2.6 Perceptual Estimation Organ
* **Scope**: Resolves ambiguous data into a consistent physical representation using **Evidence Integration** and multi-sensor fusion logic.
* **Responsibilities**: Executes Bayesian fusion, enforces multi-hypothesis tracking, applies physical consistency checks, and compiles estimation transaction entries.
* **Failure Behavior**: Reverts invalid graph changes to restore stability if physics validation triggers.

### 2.7 Perceptual Representation Organ
* **Scope**: Manages the active estimated state representation.
* **Responsibilities**: Stores the active Perceptual Graph structure and current state snapshots. Bypasses version histories or historical database logs (which are strictly Brain-owned).
* **Failure Behavior**: Maintains the latest valid state snapshot.

### 2.8 Interface Layer Organ
* **Scope**: Acts as the communication bridge with the external Brain.
* **Responsibilities**: Implements the read-only query interface (`IEyeQuery`) defined by the Brain, executing incoming queries and distributing version-controlled perceptual delta packages (Perceptual State Delta Publication) and Perception Health Reports.
* **Failure Behavior**: Throws clean error states to Brain queries instead of exposing raw database traces.

### 2.9 Transport vs. Sensing Boundary Rule
> **Transport vs. Sensing Boundary Rule:** The Eye is a sensory organ, not a transport layer. It never communicates with physical hardware directly. All physical device interaction, transport, lifecycle management, and hardware control are exclusively owned by the Connector Layer through hardware adapters. The Eye operates only on normalized sensory measurements provided through its defined interfaces.

---

# CHAPTER 3: Visual Vocabulary & Grammar

## 3.1 Vocabulary Definitions
* **Measurement**: Raw physical values acquired directly from sensors.
* **Sensor Fusion**: The alignment and synchronization of multi-sensor inputs (spatial alignment and temporal matching) into a unified visual stream.
* **Observation**: A structured interpretation of one or more measurements that describes a measurable property of the environment (e.g. Entity Observation) without assigning semantic meaning.
* **Evidence**: A confidence-weighted collection of observations suitable for probabilistic state estimation. Immutable.
* **Perceptual Representation**: The continuously maintained probabilistic representation of the current external physical environment produced exclusively by the Eye from sensory evidence. It contains only measurable physical entities, their properties, relationships, uncertainty, and temporal continuity. It contains no semantic meaning, goals, intentions, beliefs, or cognitive interpretations.
* **Reality**: The current estimated state of all actively perceived entities and active spatial hypotheses. (Reality is a transient perceived subset of the Perceptual Representation).
* **Scene**: Contextual boundaries containing physical zones (e.g. "Room A").
* **Region**: Volumetric, high-granularity spatial partitions within a scene.
* **EstimatedEntity / Object**: A discrete physical unit tracked in 3D space by the Eye's estimation loops.
* **Component**: A structural part of an entity.
* **Surface**: A physical 3D contact boundary.
* **Relationship**: Spatial, temporal, or dynamic linkages between nodes.
* **State**: The phase of an entity (e.g., Tentative, Stable, Occluded, Predicted, Lost, Discarded).
* **Hypothesis**: A possible classification or spatial layout variation.
* **Visual State Cache**: A short-lived tracking cache (UUID, Position, Velocity, Visibility, Recent Observation) used solely for motion tracking and continuity.

## 3.2 Visual Observation Grammar
Every observation published by the Visual Cortex must adhere to this grammar format:
```
Observation := {
  WHO        : Visual Category Hypotheses & visual feature descriptors
  WHERE      : Relative coordinates and bounding geometry
  WHEN       : Source sensor timestamp
  HOW GOOD   : Capture quality parameters (blur, noise indices)
  SOURCE     : Module identifier
  CONFIDENCE : Local local probability score
}
```

## 3.3 Scene Graph Grammar
The World Graph hierarchy is constrained by a strict relational grammar:
* A `Perceptual Representation` contains one or more `Scenes`.
* A `Scene` contains one or more `Regions`.
* A `Region` contains one or more `Objects`.
* An `Object` contains zero or more `Components`.
* A `Component` contains one or more `Surfaces`.
* A `Surface` supports zero or more `Objects`.

## 3.4 Visual Ontology
Every entity in the World Graph belongs to a node category within this ontology:
```
Entity Root
 ├── Physical Object
 │    ├── Living Object (Humans, animals)
 │    └── Non-Living Object
 │         ├── Static Object (Walls, pillars, fixed furniture)
 │         └── Dynamic Object (Tools, cups, vehicles)
 ├── Spatial Elements
 │    ├── Surface (Floor, tabletop, wall plane)
 │    ├── Boundary (Physical limits, dividers)
 │    ├── Volume (Volumetric coordinates)
 │    └── Opening (Doorways, windows)
 ├── Environmental Elements
 │    ├── Liquid (Pools, spills)
 │    └── Light Source (Lamps, screens, windows)
 └── Visual Artifacts
      ├── Reflection (Mirrored boundaries)
      └── Shadow (Light blockages)
```

---

# CHAPTER 4: Data Models & Contracts

## 4.1 Schema Definitions (Language-Agnostic)

### Visual Measurement Stream Packet
```
VisualMeasurementStream {
  streamId       : UUID (128-bit)
  sourceType     : uint8 (Camera, Screen, Stereo, Thermal, etc.)
  timestamp      : float64 (Unix epoch microsecond resolution)
  resolution     : uint32[2] (Width, Height pixels)
  format         : uint8 (RGB, NV12, YUV, RAW enum)
  memoryAddress  : uint64 (Direct pointer offset to sensory buffer)
  qualityIndex   : float32[7] (Blur, noise, sharpness, contrast, exposure metrics)
}
```

### Visual Signal Packet
```
VisualSignal {
  frameId        : UUID
  timestamp      : float64
  bufferAddress  : uint64
  lensAperture   : float32
  exposureTime   : float32
}
```

### Feature Packet
```
FeaturePacket {
  packetId       : UUID
  frameId        : UUID
  keypointCount  : uint32
  keypointData   : Float32Array (Position 2D + Descriptor vectors)
  flowMatrix     : Float32Array (Dense optical flow vector grid)
}
```

### Evidence Node
```
EvidenceNode {
  evidenceId     : UUID
  sourceObsId    : UUID
  timestamp      : float64
  sensorWeight   : float32
  qualityWeight  : float32
  finalWeight    : float32
  provenance     : EvidenceProvenance
  covariance     : float32[9] (3x3 spatial noise matrix)
}
```

### EstimatedEntity Node
```
EstimatedEntity {
  uuid           : UUID
  state          : uint8 (Tentative, Stable, Occluded, Predicted, Lost, Discarded enum)
  ontologyClass  : uint8 (Physical, Living, Surface, etc. enum)
  hypotheses     : ClassHypothesisMap (Class String -> Probability float32)
  confidence     : MultiDimConfidence
  position       : float64[3] (Global X, Y, Z coordinates in meters)
  velocity       : float32[3] (dx/dt, dy/dt, dz/dt)
  acceleration   : float32[3] (d2x/dt2, d2y/dt2, d2z/dt2)
  dimensions     : float32[3] (Width, Height, Depth in meters)
  orientation    : float32[4] (Rotational quaternion)
  parentNode     : UUID
  provenanceList : UUID[] (List of Evidence IDs that created/updated this node)
}
```

### Multi-Dimensional Confidence Vector
```
MultiDimConfidence {
  existence      : float32 [0.0 - 1.0] (Is the physical object present?)
  identity       : float32 [0.0 - 1.0] (Does this match the tracked entity history?)
  position       : float32 [0.0 - 1.0] (Coordinate precision index)
  motion         : float32 [0.0 - 1.0] (Velocity vector reliability)
  geometry       : float32 [0.0 - 1.0] (Bounding box volume alignment)
}
```

### Environmental Measurements
```
EnvironmentalMeasurements {
  ambientLux     : float32
  transmission   : float32 (Fog/smoke optical index)
  illumination   : float32
  precipitationIndex : float32 (Rain/snow streaks index)
  lightSourcePos : float32[3]
}
```

### Capability Negotiation Descriptor
```
DeviceCapabilityDescriptor {
  adapterId      : UUID
  rgbSupport     : boolean
  depthSupport   : boolean
  thermalSupport : boolean
  screenSupport  : boolean
  stereoSupport  : boolean
  maxFps         : float32
  resolutionLimit: uint32[2]
}
```

### Perception Health Report
```
PerceptionHealthReport {
  overallHealth      : float32 (0.0 - 1.0)
  sensorQuality      : uint8 (Good, Degrading, Failed enum)
  lensOcclusion      : float32 (Occluded ratio 0.0 - 1.0)
  motionBlur         : uint8 (Low, Medium, High enum)
  calibrationDrift   : float32 (Calibration covariance offset in mm)
  synchronization    : uint8 (Stable, Degraded, Unstable enum)
  confidenceTrend    : float32 (Moving average trend of detection confidence values)
}
```

### Perceptual State Delta Packet
```
PerceptualStateDelta {
  transactionId  : uint64
  timestamp      : float64
  addedEntities  : EstimatedEntity[]
  updatedEntities: EstimatedEntity[]
  discardedIds   : UUID[]
}
```

---

# CHAPTER 5: Perception Mathematics & Inference Models

## 5.1 Observation Weight Formulation
Every observation is weighted before conversion to evidence:
$$W_e = C_o \times R_s \times (1.0 - B_f) \times C_s$$
* Where:
  * $C_o$: Local output confidence of the detection module.
  * $R_s$: Sensor Reliability Coefficient (see Chapter 5.5).
  * $B_f$: Capture Blur index ($0.0$ - $1.0$, calculated from high-frequency gradients).
  * $C_s$: Local contrast index.

## 5.2 Evidence Temporal Aging
Evidence weights decay over time as physical systems change:
$$W_e(t + \Delta t) = W_e(t) \times e^{-\lambda_e \Delta t}$$
* Where $\lambda_e$ is the decay constant, determined by whether the object is actively visible or hidden behind other surfaces:
  * $\lambda_{\text{visible}} = 0.05$ (slow decay when in field of view).
  * $\lambda_{\text{occluded}} = 0.25$ (faster decay when hidden).

## 5.3 Bayesian Existence Update
To update existence probability based on new evidence:
$$P(X \mid E_{1\dots k}) = \frac{P(E_k \mid X) P(X \mid E_{1\dots k-1})}{P(E_k \mid X) P(X \mid E_{1\dots k-1}) + P(E_k \mid \neg X) P(\neg X \mid E_{1\dots k-1})}$$
* Where:
  * $X$: State of object existence.
  * $E_k$: Weight of incoming Evidence.
  * $P(E_k \mid X)$: Weight value $W_e$ if object exists.
  * $P(E_k \mid \neg X)$: False positive likelihood ($1.0 - W_e$).

## 5.4 Position Uncertainty Expansion
When physical evidence is unavailable, spatial covariance ($P_t$) expands representing uncertainty drift:
$$P_{t + \Delta t} = F P_t F^T + Q \Delta t$$
* Where:
  * $F$: State transition dynamics matrix.
  * $Q$: System noise matrix (drift velocity variance).

## 5.5 Sensor Reliability Coefficients ($R_s$)
Baseline weights mapped to physical hardware types:
* **IMU (Inertial System)**: $0.99$
* **Stereo Depth Cameras**: $0.95$
* **High-Res RGB Camera**: $0.92$
* **Thermal Infrared Camera**: $0.80$
* **Monocular Camera Deep Depth**: $0.70$

---

# CHAPTER 6: Observation & Reality Transaction Pipelines

## 6.1 Observation Ingestion Transaction
```
 [VisualMeasurementStream] ──> [Cortex Parser] ──> [Observation Output] ──> [Ingestion Validator]
                                                                                  │
                                                                                  ▼
 [Committed Evidence Node] <── [Provenance Ledger] <── [Apply Weights] <── [Evidence Conv.]
```

1. **Capture**: Standardized measurement packets hit the Optics layer.
2. **Observation**: Visual Cortex outputs raw observation coordinates and classes.
3. **Validate**: Ingestion Validator verifies structure coordinates are bounded and match grammatical ontologies.
4. **Evidence Conversion**: Weight functions and spatial covariances are appended.
5. **Commit**: Evidence is written to the system's temporary Evidence Queue.

## 6.2 Object Lifecycle Specification

```mermaid
stateDiagram-v2
    [*] --> Ingested : Stream Received
    Ingested --> Observation : Cortex Parsed
    Observation --> Evidence : Validator Approved
    Evidence --> Tentative : Existence > 0.40
    Tentative --> Stable : Existence > 0.85
    Stable --> Occluded : Visibility = 0.00
    Occluded --> Predicted : No Evidence & Time Decays
    Predicted --> Lost : Visibility = 0 & Timeout
    Lost --> Discarded : Existence < 0.10
```

1. **Stream Received**: Visual measurements convergence inside Optics layer.
2. **Observation**: Temporary candidate properties emitted from Cortex.
3. **Evidence**: Formatted data nodes registered in the Evidence Ledger.
4. **Tentative**: Virtual graph node with initial existence probability $0.40 \le P < 0.85$. Not visible to Brain queries.
5. **Stable**: Validated physical entity with existence probability $P \ge 0.85$.
6. **Occluded**: Entity physically blocked by another node. Position is estimated via trackers.
7. **Predicted**: Entity tracked solely by visual physics kinematics.
8. **Lost**: Tracked entity missing beyond the temporal prediction threshold. Preserved in cache for a brief window.
9. **Discarded**: Permanently dropped from active cache slots, no historical records preserved within the Eye.

## 6.3 Perceptual Consistency Validator
Before any Perceptual transaction commits to the Perceptual Representation, the changes must pass the Perceptual Consistency Validator:
* **Overlapping Rigid Volumes**: Bounding coordinates ($w,h,d$) of two solid entities cannot overlap by more than $5\%$ volume space.
* **UUID Uniqueness**: No two active entities in the same graph commit transaction can share the same UUID.
* **Acyclic Spatial Relationships**: Parent relationships must form tree paths. An object cannot be `On` or `Inside` itself.
* **Kinematic Limits**: Shift velocity between updates must remain below maximum acceleration profiles:
  $$\Delta x < v_{\text{max}} \Delta t + \frac{1}{2} a_{\text{max}} \Delta t^2$$

---

# CHAPTER 7: Plugins, Scheduler & Communication

## 7.1 Dynamic Plugins
Plugins are decoupled OS processes communicating with the Eye Core using local sockets or shared memory. They expose no language interfaces to the Core, relying on standard IPC message packets.

## 7.2 Multi-Rate Scheduler
Different visual domains operate at independent cycles:
* **Capture & Motion flow**: $120\text{ Hz}$ ($8.33\text{ ms}$ interval)
* **Object Tracking**: $60\text{ Hz}$ ($16.67\text{ ms}$ interval)
* **Object Detection & Segments**: $15\text{ Hz}$ ($66.67\text{ ms}$ interval)
* **Depth & OCR**: $2\text{ Hz}$ ($500\text{ ms}$ interval)

## 7.3 Resource Manager
Monitors hardware temperature and cycles execution rates downwards during load spikes:
* **Warning State (CPU $\ge 90\%$)**: Throttles Detection execution to $5\text{ Hz}$.
* **Critical State (CPU $\ge 95\%$)**: Suspends low-priority perception plugins, reduces tracking to $30\text{ Hz}$.

---

# CHAPTER 8: Perceptual Estimation vs. Perceptual Representation Boundaries

The Eye makes a strict architectural separation between the immediate active estimated present state (**Current Estimated State**) and the active spatial layout parameters (**Perceptual Representation**):

```
 ┌────────────────────────────────────────────────────────┐
 │             PERCEPTUAL REPRESENTATION LAYER            │
 │                                                        │
 │  ┌───────────────────────────────┐                     │
 │  │  CURRENT ESTIMATED STATE      │  <── Perceived      │
 │  │  (Active Reality Hypotheses)  │      Entities       │
 │  └───────────────────────────────┘                     │
 │                                                        │
 │  • Graph Topology  • Environment State  • Snapshots    │
 │  • Provenance Ledgers                   • Delta Engine │
 └────────────────────────────────────────────────────────┘
```

* **Current Estimated State**: Contains only active, perceived entities ($P_{\text{existence}} \ge 0.10$) and their current spatial coordinate parameters. It represents the immediate estimated present state.
* **Perceptual Representation**: The local active graph database. It contains environmental weather/light levels, visual field parameters, active spatial relationships, transaction logs, and the Evidence Provenance records. The Eye does not store episodic or historical records; history is owned by the Brain. Current Estimated State is a transient subset of the Perceptual Representation.

## 8.1 Immediate Identity Continuity
When tracked entities split or merge, the Eye does not infer semantic transitions (e.g. declaring a "Split Event"). The Eye strictly maintains individual tracking continuity. If an entity breaks, the Eye reports the disappearance of the old entity (transition to `Discarded`) and the appearance of new tracked entities. The cognitive association of these entities is exclusively managed by the Brain.

---

# CHAPTER 9: Allowed and Forbidden Commands

### 9.1 Allowed Commands
* **Calibration**: Modifies camera Intrinsics parameters or dynamic Extrinsics alignments.
* **Sensor Selection**: Switches the active camera device or enables/disables auxiliary inputs.
* **Capture Parameters**: Locks sensor exposure, selects FPS rates, and sets focus properties.
* **Hardware Configuration**: Updates low-power states or ROI/Foveation coordinate parameters.
* **Query Requests**: Compiles and executes read-only `IEyeQuery` checks. Queries are read-only and never mutate internal state.

### 9.2 Forbidden Commands
* **"Understand this"**: Semantic categorization updates or context associations.
* **"Ignore this" / "Prioritize"**: Directed attention modifications or value filters.
* **"Think" / "Reason" / "Interpret"**: Task execution commands or cognitive planning directives.

---

# CHAPTER 10: Perception Health & Self-Diagnostics

### 10.1 Diagnostics Loop
The Eye continuously monitors its sensing quality and publishes a **Perception Health Report** alongside visual data streams. This report lets the Brain evaluate the trustworthiness of incoming evidence without requiring cognitive reasoning inside the Eye.

### 10.2 Diagnostic Metrics
* **Lens Occlusion**: Detects dirt, water droplets, or solid blockages (e.g. covered camera index) based on static contrast analysis in localized regions.
* **Exposure Validation**: Tracks pixel histogram distributions to detect overexposed or underexposed sensor conditions.
* **Focus Drift**: Evaluates high-frequency spatial gradients to check if optics autofocus parameters have failed.
* **Frame Drop Index**: Tracks microsecond latency differentials between stream packets to log frame corruption or missing sequences.
* **Calibration Deviation**: Monitors rotation and translation covariances between multi-camera setups to flag physical calibration shift trends.
* **Thermal Performance Degradation**: Monitors the processor thermal metrics to downgrade processing rates (warning/critical resource states) and logs quality metrics changes.

---

# CHAPTER 11: Architecture Invariants

The Eye architecture is constrained by 30 formal, mathematical invariants. Any code implementation must satisfy these invariants under all operational states. **Invariants are immutable.**

1. **Invariant 1**: Every VisualMeasurementStream originates from at least one physical sensor.
2. **Invariant 2**: Every Observation belongs to exactly one VisualMeasurementStream packet.
3. **Invariant 3**: Every EvidenceNode originates from at least one Observation.
4. **Invariant 4**: EvidenceNodes are immutable after creation.
5. **Invariant 5**: Observations are immutable after creation.
6. **Invariant 6**: VisualMeasurementStream packets are immutable after capture.
7. **Invariant 7**: Every EstimatedEntity has exactly one globally unique UUID.
8. **Invariant 8**: Every EstimatedEntity belongs to exactly one Perceptual State.
9. **Invariant 9**: Every Region belongs to exactly one Scene.
10. **Invariant 10**: Every Scene belongs to exactly one Perceptual Representation.
11. **Invariant 11**: Perceptual state transaction counters are strictly monotonically increasing.
12. **Invariant 12**: Perceptual Representation snapshots are immutable once committed.
13. **Invariant 13**: The existence probability $P$ of any EstimatedEntity must lie in the closed interval $[0.0, 1.0]$.
14. **Invariant 14**: An object cannot have a visibility state of `Visible` if it is located inside an occluded visual field path.
15. **Invariant 15**: An object cannot have spatial overlap with another solid object node exceeding $5\%$ volume space.
16. **Invariant 16**: Every spatial relationship edge must have a valid source UUID and target UUID present in the graph.
17. **Invariant 17**: No relationship edge can form a circular path (e.g. A is inside B, B is inside A).
18. **Invariant 18**: The API delta engine cannot compile changes since transaction $T_x$ if $T_x$ exceeds the current transaction counter.
19. **Invariant 19**: A plugin cannot write updates to the Perceptual Representation graph directly; all writes must go through Ingestion and Estimation pipelines.
20. **Invariant 20**: The total execution latency of any perception plugin cannot exceed its configured scheduling limit.
21. **Invariant 21**: Sensor reliability coefficients must remain static during active runtime cycles.
22. **Invariant 22**: Objects in the `Discarded` state cannot be mutated by new evidence.
23. **Invariant 23**: The velocity vector of a static object node must remain exactly zero.
24. **Invariant 25**: Every transaction committed to the Perceptual Representation must be atomic.
25. **Invariant 26**: The visual field blind spots must remain constant unless camera orientation calibration updates.
26. **Invariant 27**: Position covariance matrices must remain symmetric positive-definite.
27. **Invariant 28**: Class probabilities across all hypotheses for a single EstimatedEntity node must sum to $\le 1.0$.
28. **Invariant 29**: Eye scheduling queues must run asynchronously; no slow plugin can block the Capture cycle.
29. **Invariant 30**: The Brain cannot access the Perceptual Representation graph without utilizing the read-only query interface (`IEyeQuery`).

---

# CHAPTER 12: Eye Completeness Rule

> [!CAUTION]
> If a proposed feature cannot be classified as one of the following:
> * Measurement
> * Sensor Fusion
> * Observation
> * Evidence
> * Estimation
> * Tracking
> * Geometry
> * Temporal Modeling
> * Perceptual Publication
> * Self-Health Diagnostics
>
> then that feature does not belong inside the Eye.
