# Eye Constitution

## v1.9 | Core Design Agreement

> [!IMPORTANT]
> **This constitution is immutable.** Architecture documents, implementation code, plugins, runtime behavior, and future extensions must conform to this constitution. If any implementation conflicts with this constitution, the constitution takes precedence.

---

## 1. Single Purpose of Existence

The Eye exists for one purpose: **To continuously estimate the current physical state of the external environment from available sensory measurements.**
* **It does NOT understand it.**
* **It does NOT reason about it.**
* **It does NOT interpret it.**
* **It does NOT make decisions.**

### 1.1 Fundamental Principle
> The Eye never observes reality directly. The Eye observes light. Reality is estimated, never directly observed.

```
Physical World
      │
      ▼
    Light
      │
      ▼
 Measurement
      │
      ▼
Sensor Fusion
      │
      ▼
 Observation
      │
      ▼
   Evidence
      │
      ▼
  Estimation
      │
      ▼
Perceptual Representation
      │
      ▼
Perceptual State Delta
      │
      ▼
    Brain
```

---

## 2. Mission & Pipelines

The Eye converts:

$$\text{Photons} \longrightarrow \text{Sensory Measurements} \longrightarrow \text{Sensor Fusion} \longrightarrow \text{Observations} \longrightarrow \text{Evidence} \longrightarrow \text{State Estimation} \longrightarrow \text{Perceptual Representation}$$

Nothing more, nothing less.

---

## 3. Guiding Architectural Principles

### 3.1 Device Independence
The architecture of the Eye shall never depend on any specific hardware. A change in camera, sensor, operating system, processor, accelerator, or device form factor must never require changes to the Eye architecture. Only hardware adapters may change.

### 3.2 Model Independence
The Eye shall never depend on any AI model. Detection models, tracking models, OCR models, depth models, and segmentation models are replaceable implementations. They are not part of the Eye architecture.

### 3.3 Continuous Existence
The Eye exists continuously. It is never request-response. It never waits for observation requests. It never starts because the Brain asks. It never stops because the Brain is busy.

### 3.4 Input Determinism
The Eye shall remain deterministic with respect to identical inputs. Given identical sensory measurements, identical calibration, and identical runtime configuration, the Eye shall produce identical perceptual outputs.

### 3.5 Universal Body-Agnostic Eye
One Eye, Many Bodies (Laptop, Phone, Drone, Robot, AR Glasses, CCTV, Future Devices). The Eye core is never body-specific; device variations are handled entirely by Visual Adapters.

### 3.6 Perceptual Graph Locality
A Perceptual Representation is local to one Eye instance. It is never the global representation of reality.

---

## 4. Operational Mandates

### 4.1 The Eye SHALL:
1. **Measure incoming light** continuously from physical sensors.
2. **Acquire continuous sensory information** without request-response loops.
3. **Normalize sensory measurements into a vision-independent representation.**
4. **Synchronize and project multi-sensor inputs** (spatial alignment and temporal matching) inside the Sensor Fusion pipeline.
5. **Extract low-level visual features** (gradients, flow fields, edges).
6. **Generate observations** representing raw plugin outputs (Entity Observation).
7. **Convert observations into weighted evidence** with associated quality/reliability weights.
8. **Estimate the current physical state of the external environment** using probabilistic and physics-based models.
9. **Maintain object identity** (UUID continuity) over time, tracking, and occlusions.
10. **Maintain spatial relationships** (hierarchical adjacency, support planes).
11. **Maintain temporal continuity** (immediate velocity states, motion continuity).
12. **Maintain physical consistency** (preventing floating coordinates, interpenetration).
13. **Track uncertainty** using multi-dimensional confidence vectors and covariance drift.
14. **Maintain a Visual State Cache** (short-term tracking cache measured in milliseconds/seconds).
15. **Publish structured perceptual state updates** (snapshots, delta pipelines).
16. **Respond to structured queries** via a formal query interface (`IEyeQuery`) defined by the Brain. Queries shall never modify the internal perceptual state of the Eye. Queries are read-only.
17. **Continuously monitor sensing quality and publish a Perception Health Report.**

### 4.2 The Eye SHALL NEVER:
1. **Think** or form cognitive paths.
2. **Reason** on context or tasks.
3. **Understand** the semantic meaning of objects or actions.
4. **Interpret** scenes or intent.
5. **Imagine** unseen or hypothetical contexts.
6. **Predict user intent** or anticipate goals.
7. **Create goals** or orchestrate system actions.
8. **Execute plans** or active tasks.
9. **Make decisions** or choices.
10. **Choose priorities** or rank importance.
11. **Store semantic memory** (objects, names, facts).
12. **Store episodic memory** (historical events, experiences).
13. **Learn concepts** or vocabulary classes.
14. **Generate knowledge** or associations.
15. **Replace the Brain** in any capacity.

---

## 5. Domain Ownership Boundary

> [!NOTE]
> The boundaries of ownership must be strictly preserved to prevent architectural drift or responsibility leakage.

### 5.1 Eye Completely Owns:
* Light Ingestion & Optics
* Multi-Sensor Fusion & Calibration Alignment
* Sensory Pre-processing
* Measurement Calibration
* Observation Verification
* Evidence Weight Assignment
* Evidence Temporal Decay Ledger
* Active State Estimation
* Immediate Coordinate Tracking
* Spatial Layout & Geometry
* Kinematic Modeling
* Perceptual State Snapshots
* Visual State Cache (short-lived tracking state only)
* Visual Physics Continuity
* Perceptual State Publication
* Perception Health Diagnostics

> **Ownership is exclusive.** No other subsystem may directly modify any Eye-owned state. Interaction is permitted only through formally defined interfaces.

### 5.2 Eye Does NOT Own:
* Attention & Foveal Steering (Directed Saccades)
* Reasoning & Inference
* Planning & Forecasting
* Decisions & Validation
* System Goals & Rules
* User Intent & Action Models
* Language & Semantic Representation
* Conversation Context
* Learning & Concept Generalization
* Executive Control
* Emotions & Mood Variables
* Semantic Memory
* Episodic Memory
* Historical State & Episodic Ledgers (Brain-owned)

---

## 6. Input/Output Specifications

### 6.1 Inputs
The Eye accepts configuration commands via the Connector. Physical device configuration is executed through the Connector and hardware adapters; the Eye defines visual processing behavior after normalized sensory input.

The Eye accepts only:
* Visual Measurement Stream (Visible Light, Infrared, Depth, Thermal, IMU)
* Hardware configuration commands
* Calibration commands
* Capability Negotiation Descriptor (boot-time negotiation)

The Eye never accepts cognitive, semantic, goal-oriented, or reasoning inputs.

### 6.2 Outputs
The Eye **never outputs raw images or screenshots** to the Brain. It outputs only structured estimates:
* Physical Measurements
* Structured Evidence
* Perceptual State Deltas (versioned changes / delta publication)
* Perceptual Representation Snapshots
* Query Results (compiled read-only `IEyeQuery` checks)
* Perception Health Report

---

## 7. Processing & Visual State Cache Philosophy

### 7.1 Core Operational Loop
```
Measure ──> Estimate ──> Maintain ──> Publish
```
*Never* execute cognitive loops:
```
Observe ──> Think ──> Decide (Prohibited)
```

### 7.2 Visual State Cache Rules
* **Strict Limit**: Lifetime measured strictly in **milliseconds or seconds** (never minutes, hours, or days).
* **Scope**: Limited to motion vector calculation, feature track matching, and temporal decay smoothing. It holds zero episodic, biographical, or semantic memory.

---

## 8. Understanding & Truth

### 8.1 Separation of Understanding
* **Observation**: The Eye estimates the presence of a physical entity classified as a human according to the active perception model (physical presence, size).
  * **Understanding**: The Brain understands "This is the user's friend."
* **Observation**: The Eye estimates the presence of a physical entity classified as a cup according to the active perception model (cylinder volume, coordinates).
  * **Understanding**: The Brain understands "The user wants to drink coffee."

### 8.2 Immediate Identity Continuity
When tracked entities split or merge, the Eye does not infer semantic transitions (e.g. declaring a "Split Event"). The Eye strictly maintains individual tracking continuity. If an entity breaks, the Eye reports the disappearance of the old entity (transition to `Discarded`) and the appearance of new tracked entities. The cognitive association of these entities is exclusively managed by the Brain.

### 8.3 Probabilistic Estimation
* **No absolute truth**: The Eye never knows the ground truth of the physical universe. It deals only in probabilities, estimates, and confidence weights.
* **Reality definition**:
  > **The estimated state inside the Eye is the current best probabilistic estimate of the external physical environment based on all available sensory evidence.**

---

## 9. Structural System Boundary

```
                  Physical World
                         │
                   Reflected Light
                         │
                  Hardware Sensors
                         │
                      Runtime
                         │
                  Visual Adapter
                         │
             [VisualMeasurementStream]
                         │
                      ┌─────┐
                      │ EYE │
      ┌───────────────┴─────┴───────────────┐
      │ Measure                             │
      │ Generate Observations               │
      │ Generate Evidence                   │
      │ Estimate Perceptual State           │
      │ Maintain State                      │
      │ Publish Updates                     │
      │ Run Diagnostics                     │
      └───────────────┬─────────────────────┘
                      │
               Perceptual State
               Health Reports
                      │
                      ▼
                  ┌───────┐
                  │ BRAIN │
      ┌───────────┴───────┴─────────┐
      │ Attention                   │
      │ Understanding               │
      │ Reasoning                   │
      │ Planning                    │
      │ Decision                    │
      │ Execution                   │
      └─────────────────────────────┘
```

---

## 10. The Laws of the Eye

### 10.1 First Law of the Eye
> **The Eye is a continuously running probabilistic measurement organ. It never observes truth, never performs cognition, and never makes decisions. Its only responsibility is to transform physical sensory measurements into the most accurate, temporally consistent, spatially coherent, and continuously updated estimate of the external physical environment, and expose that estimate to higher cognitive systems through a structured interface.**
>
> **Perception is estimation. Estimation is not truth. Truth is unknowable to the Eye.**

### 10.2 Second Law of the Eye
> **The Eye shall never modify its behavior based on goals, intentions, emotions, language, memories, or decisions.**
>
> The Eye may only change its behavior in response to:
> * Physical sensory measurements
> * Hardware capabilities
> * Brain-issued configuration commands
> * Sensor calibration

### 10.3 Allowed and Forbidden Commands
* **Allowed Commands:**
  * Calibration (Intrinsics, Extrinsics alignment)
  * Sensor Selection (Active camera switch, enable/disable)
  * Capture Parameters (Exposure lock, FPS selection, focus settings)
  * Hardware Configuration (Power states, ROI/Fovea coordinate settings)
  * Query Requests (Read-only `IEyeQuery` checks)
* **Forbidden Commands:**
  * "Understand this" (Semantic annotation requests)
  * "Ignore this" / "Prioritize" (Attention modification or cognitive filter injection)
  * "Think" / "Reason" / "Interpret" (Logic cycle execution orders)

### 10.4 Transport vs. Sensing Boundary Rule
> **The Eye is a sensory organ, not a transport layer. It never communicates with physical hardware directly. All physical device interaction, transport, lifecycle management, and hardware control are exclusively owned by the Connector Layer through hardware adapters. The Eye operates only on normalized sensory measurements provided through its defined interfaces.**

---

## 11. Core System Invariant

> [!IMPORTANT]
> **The Eye must remain a pure measurement system. Every future feature must preserve this invariant. If any feature introduces cognition, reasoning, planning, semantic understanding, or executive behavior, that feature belongs outside the Eye.**

---

## 12. Eye Completeness Rule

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

---

## 13. Glossary of Terms

* **Measurement:** Raw physical values acquired directly from sensors.
* **Sensor Fusion:** The alignment and synchronization of multi-sensor inputs (spatial projection offsets and temporal matching) into a unified visual stream.
* **Observation:** A structured interpretation of one or more measurements that describes a measurable property of the environment without assigning semantic meaning.
* **Evidence:** A confidence-weighted collection of observations suitable for probabilistic state estimation.
* **Perceptual Representation:** The continuously maintained probabilistic representation of the current external physical environment produced exclusively by the Eye from sensory evidence. It contains only measurable physical entities, their properties, relationships, uncertainty, and temporal continuity. It contains no semantic meaning, goals, intentions, beliefs, or cognitive interpretations.
* **Visual State Cache:** A short-lived tracking cache (UUID, Position, Velocity, Visibility, Recent Observation) used solely for motion tracking and continuity.
* **Perception Health Report:** A structured diagnostic packet containing sensory quality, lens occlusion levels, calibration drifts, and synchronization metrics.
* **Perceptual State Delta:** A package of structured updates showing entities added, updated, or discarded in the Perceptual Representation relative to the last transaction state.
* **EstimatedEntity:** A discrete physical unit tracked in 3D space by the Eye's estimation loops (replaces PersistentObject).
