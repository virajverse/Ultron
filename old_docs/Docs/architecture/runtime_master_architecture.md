# Universe #1 Brain — Runtime Layer Master Architecture & Code Blueprint (v1.0)

> [!IMPORTANT]
> **Zero-Assumption Code Alignment:**
> `Runtime` is the **Independent Nervous System & Organ Host** of Universe #1 Brain.
> - `Runtime` has **ZERO imports of `brain.py` or `systems/`** (100% blind to Brain).
> - `Runtime` hosts sensory organs (`Eye`, `Ear`), motor organs (`Manipulator`), lifecycle managers (`OrganManager`), and runtime state machines (`RuntimeContext`, `DeviceManager`).

---

## 1. Master Architecture & Sub-Directory Structure

```
Runtime/
├── core/                           # Core Nervous System Lifecycle & Devices
│   ├── context.py                  # RuntimeContext (Global Singleton)
│   ├── state_machine.py            # Runtime State Machine (BOOTING, ONLINE, DEGRADED)
│   ├── device.py                   # DeviceManager (Physical/Virtual Handle Index)
│   ├── bootstrap.py                # Runtime Bootstrapper (Hardware Discovery & Organs)
│   ├── events/                     # Runtime Internal Event Engine
│   └── hardware_discovery/         # Low-Level OS Hardware Scanner (psutil, win32)
├── managers/                       # Organ & Lifecycle Management
│   └── organ_manager.py            # OrganManager (Organ Hash Registration & Health)
├── services/                       # Background Nervous Services
│   ├── telemetry.py                # TelemetryService (RAM, CPU, Latency Stream)
│   └── update_manager.py           # UpdateManager ([STATUS: DORMANT])
└── organs/                         # Sensory & Motor Organ Subsystems
    ├── eye/                        # Visual Organ Subsystem (Subsystems 1 to 7)
    │   ├── system.py               # Central Eye Coordinator (Eye)
    │   ├── retina.py               # Subsystem 1: Frame Ingestion & Pixel Decoding
    │   ├── optics.py               # Subsystem 2: Lens Calibration & Distortion Correction
    │   ├── estimation.py           # Subsystem 3: 3D Depth & Physics Estimation
    │   ├── representation.py       # Subsystem 4: Visual Entity Persistence Buffer
    │   ├── cortex.py               # Subsystem 5: Visual Feature Aggregation
    │   ├── sensory_recorder.py     # Subsystem 6: Frame Recording & Playback Ledger
    │   ├── interface_organ.py      # Subsystem 7: Read-Only IEyeQuery Query Engine
    │   ├── interfaces.py           # Abstract Base Classes (IEye, IEyeQuery, etc.)
    │   └── models/eye_models.py    # Visual DTOs (ObservationPacket, VisualEntity)
    ├── ear/                        # Auditory Organ Subsystem
    │   ├── system.py               # Central Ear Coordinator (Ear)
    │   ├── auditory_recorder.py    # Audio Buffer PCM Sampling
    │   ├── cochlea.py              # Frequency Spectrum Decomposition (STFT/FFT)
    │   ├── physics.py              # Acoustic Sound Wave Propagation Physics
    │   ├── localization.py         # 3D Spatial Sound Source Localization
    │   ├── acoustic_entity_tracker.py # Acoustic Entity Tracking Ledger
    │   ├── calibration.py          # Ambient Noise Calibration
    │   └── ear_models.py           # Auditory DTO Bridge (re-exporting models/ear_models.py)
    └── manipulator/                # Motor Organ Subsystem (Hand/Actuation)
        ├── system.py               # ManipulatorOrganSystem (Central Motor Coordinator)
        ├── action_mapper.py        # Maps Cognitive Tokens to Movement Primitives
        ├── trajectory_engine.py    # 5th-Order Minimum Jerk Polynomial Math
        ├── verification_engine.py  # Positional Error Delta Verification
        ├── execution_journal.py    # Thread-Safe Execution Audit Ledger
        ├── interfaces.py           # Manipulator Interfaces (IManipulatorOrganSystem)
        └── manipulator_models.py   # Manipulator DTO Bridge
```

---

## 2. Core Modules Breakdown

### A. Core Nervous System (`Runtime/core/`)

#### 1. `Runtime/core/context.py` (`RuntimeContext`)
- **Role:** Thread-safe global singleton holding the runtime session identity, environment profile, active device index, and global shutdown flags.
- **Key Methods:**
  - `get_instance() -> RuntimeContext`: Retrieves the active thread-safe singleton.
  - `initialize(profile: str)`: Configures environment (`PRODUCTION`, `SIMULATION`, `DESKTOP`).
  - `shutdown()`: Flushes logs and signals background threads to terminate.

#### 2. `Runtime/core/state_machine.py` (`RuntimeStateMachine`)
- **Role:** Enforces valid runtime health state transitions (`BOOTING` ➔ `ONLINE` ➔ `DEGRADED` ➔ `SHUTDOWN`).
- **Safety Law:** Prevents illegal state jumps (e.g. `SHUTDOWN` directly to `ONLINE` raises `InvalidStateTransitionError`).

#### 3. `Runtime/core/device.py` (`DeviceManager`)
- **Role:** Tracks physical and virtual device handles connected to the host machine.
- **Key Classes:** `RuntimeDeviceHandle`, `DeviceManager`.

#### 4. `Runtime/core/bootstrap.py` (`RuntimeBootstrap`)
- **Role:** Orchestrates the multi-stage nervous system initialization sequence:
  1. Bootstraps hardware discovery.
  2. Initializes `OrganManager` and registers active organs (`Eye`, `Ear`, `Manipulator`).
  3. Launches background `TelemetryService`.

---

### B. Managers & Services (`Runtime/managers/` & `Runtime/services/`)

#### 1. `Runtime/managers/organ_manager.py` (`OrganManager`)
- **Role:** Manages the registration, unique hashing, and health status tracking of sensory/motor organs.
- **Key Code Logic:**
  ```python
  raw_hash = f"{device_id}_{org_name}".encode("utf-8")
  organ_id = f"org_{org_name.lower()}_{hashlib.sha256(raw_hash).hexdigest()[:16]}"
  ```
  Generates deterministic organ IDs (`org_eye_a1b2c3d4e5f6...`) and tracks health state (`ONLINE`, `DEGRADED`, `OFFLINE`).

#### 2. `Runtime/services/telemetry.py` (`TelemetryService`)
- **Role:** Background daemon monitoring memory, CPU, and organ latencies.
- **Integration:** Imports `systems/common/resource_estimators.py` (`RSSMemoryEstimator`) to measure exact Resident Set Size (RSS) memory without external package dependencies.

#### 3. `Runtime/services/update_manager.py` (`UpdateManager`)
- **Status:** **`[STATUS: DORMANT]`** (Preserved for future remote firmware/release updates).

---

### C. Visual Organ Subsystem (`Runtime/organs/eye/`)

Visual processing is split across 7 specialized subsystems:

```mermaid
flowchart LR
    A["Raw Frame Stream"] --> S1["Subsystem 1: retina.py<br/><i>RetinaProcessorWrapper</i>"]
    S1 --> S2["Subsystem 2: optics.py<br/><i>CalibrationEngineWrapper</i>"]
    S2 --> S3["Subsystem 3: estimation.py<br/><i>PerceptualEstimationOrgan</i>"]
    S3 --> S4["Subsystem 4: representation.py<br/><i>VisualPersistenceBuffer</i>"]
    S4 --> S5["Subsystem 5: cortex.py<br/><i>Visual Cortex Aggregation</i>"]
    S5 --> S6["Subsystem 6: sensory_recorder.py<br/><i>SensoryRecorder (Playback Ledger)</i>"]
    S6 --> S7["Subsystem 7: interface_organ.py<br/><i>InterfaceLayerOrgan (IEyeQuery API)</i>"]
```

- **Subsystem 1 (`retina.py`):** Ingests raw pixel byte arrays from `Connector` adapters and decodes image matrices.
- **Subsystem 2 (`optics.py`):** Applies optical lens calibration, distortion correction matrix, and focal parameters.
- **Subsystem 3 (`estimation.py`):** Calculates 3D bounding boxes, depth estimation, and spatial velocity vectors.
- **Subsystem 4 (`representation.py`):** Tracks visual entities over time using decay math (`VisualPersistenceBuffer`).
- **Subsystem 5 (`cortex.py`):** Aggregates high-level visual features (colors, shapes, spatial relationships).
- **Subsystem 6 (`sensory_recorder.py`):** Records frame sequences for offline playback and verification audits.
- **Subsystem 7 (`interface_organ.py`):** Exposes `InterfaceLayerOrgan` implementing `IEyeQuery` — the read-only query API exposed to `Brain` / `PerceptionSystem`.

---

### D. Auditory Organ Subsystem (`Runtime/organs/ear/`)

- **`auditory_recorder.py` (`AuditoryRecorder`):** Continuous ring-buffer sampling of PCM audio byte streams.
- **`cochlea.py` (`Cochlea`):** Decomposes time-domain audio signals into frequency domain spectral bands (FFT/STFT spectrograms).
- **`physics.py`:** Calculates acoustic wave attenuation, sound reflection, and reverberation physics.
- **`localization.py` & `acoustic_entity_tracker.py`:** Calculates time-difference-of-arrival (TDOA) across multi-microphone arrays to estimate 3D sound source azimuth & elevation angles.
- **`calibration.py`:** Calibrates ambient background noise baselines.
- **`system.py` (`Ear`):** Central coordinator bundling cochlea, localization, and tracking output.

---

### E. Manipulator Motor Subsystem (`Runtime/organs/manipulator/`)

Motor actuation planning is executed across 5 core components:

#### 1. `action_mapper.py` (`ActionMapper`)
Maps high-level cognitive action tokens (`MotorActionToken`) into sequential movement primitives (`MovementPrimitive`).

#### 2. `trajectory_engine.py` (`TrajectoryEngine`)
Computes biological motor trajectories using **5th-Order Minimum Jerk Polynomial Math**:
$$x(t) = a_0 + a_1 t + a_2 t^2 + a_3 t^3 + a_4 t^4 + a_5 t^5$$
Minimizes total movement jerk ($\min \int_0^T (\dddot{x}(t))^2 dt$) to ensure natural, human-like smooth waypoints.

#### 3. `verification_engine.py` (`VerificationEngine`)
Verifies positional error deltas between expected target coordinates and feedback coordinates returned by `Connector`.

#### 4. `execution_journal.py` (`ExecutionJournal`)
Thread-safe audit ledger recording all motor commands, timestamps, and feedback status for compliance verification.

#### 5. `system.py` (`ManipulatorOrganSystem`)
Central coordinator receiving commands from `Brain` / `Executive`, executing trajectory math, logging to `ExecutionJournal`, and dispatching to `Connector.ActuatorManager.dispatch_command()`.

---

## 3. Data Transfer & Communication Laws

1. **Upward Neutrality Law:** `Runtime` modules contain **0 imports of `brain.py` or `systems/`**. `Runtime` does not know `Brain` exists.
2. **Interface Contract Law:** `Brain` queries `Runtime` strictly via `IEyeQuery` (read-only) or dispatches actions via `IManipulatorOrganSystem`.
3. **Connector Binding Law:** `Runtime` organ systems pass motor commands downstream to `Connector.ActuatorManager.dispatch_command()`.
