# Universe #1 Brain — Architectural Boundary, Ownership & Future Scalability Specification (v1.0)

> [!IMPORTANT]
> **Zero-Assumption Architecture Law:**
> This document defines the exact operational boundaries, memory ownership, multi-body ecosystem rules, emergency authorities, and future organ extension patterns across `Brain`, `Runtime`, and `Connector`.

---

## 1. Runtime vs. Connector Exact Boundary & `ObservationPacket` Ownership

### The Operational Boundary
- **`Connector` Boundary:** `Connector` is responsible for **Hardware Binding & Communication Protocol Mapping**. It interfaces with physical drivers (`PILImageGrabDriver`, `CameraDriver`, `InputDriver`), converts raw bytes into standard DTO envelopes, enforces single-authority actuator locking (`ActuatorManager.lock_actuator`), and manages multi-body registrations (`BodyManager`).
- **`Runtime` Boundary:** `Runtime` is responsible for **Organ State Management & Biological Mathematical Computation**. It hosts local sensory and motor organs (`Eye`, `Ear`, `Manipulator`), computes 5th-order minimum jerk motor trajectories (`trajectory_engine.py`), and calculates short-term perceptual persistence tracks (`VisualPersistenceBuffer`).

### `ObservationPacket` Ownership Flow
`ObservationPacket` is defined in `models/cycle_models.py` (Global DTO layer shared across layers):

```
┌────────────────────────────────────────┐
│ 1. Connector (adapters/camera.py)      │ ──► Constructs raw ObservationPacket from driver pixels.
└───────────────────┬────────────────────┘
                    │
                    ▼
┌────────────────────────────────────────┐
│ 2. Runtime (organs/eye/system.py)      │ ──► Ingests packet, processes 3D depth & visual entity persistence.
└───────────────────┬────────────────────┘
                    │
                    ▼
┌────────────────────────────────────────┐
│ 3. Brain (systems/perception/system.py)│ ──► Queries IEyeQuery and consumes percept DTO into Cognitive Cycle.
└────────────────────────────────────────┘
```

---

## 2. World Model Location vs. Runtime Local State

- **World Model Location (Brain Only):** `WorldModelSystem` lives **exclusively in `Brain`** (`systems/world_model/`). It builds the global reality state graph, tracks long-term semantic entity relations, models physical causality, and predicts candidate futures.
- **Runtime Local Short-Term State (Volatile Organ Buffers):** `Runtime` does **NOT** contain a World Model. However, individual organs maintain local volatile ring-buffers:
  - `Eye Organ`: `VisualPersistenceBuffer` (`representation.py`) tracks short-term visual entity trajectories over a sliding decay window ($dt$).
  - `Ear Organ`: `AuditoryRecorder` (`auditory_recorder.py`) maintains a rolling audio PCM ring-buffer.
  - `Manipulator Organ`: `ExecutionJournal` (`execution_journal.py`) logs recent motor primitive execution deltas.

---

## 3. Memory Ownership & Buffer Separation

```
                       ┌──────────────────────────────────────────────┐
                       │          BRAIN MEMORY SYSTEMS                │
                       │  ├── WorkingMemorySystem (systems/working_mem)│
                       │  ├── LongTermMemorySystem (systems/ltm)      │
                       │  │   ├── Episodic Memory (SQLite / Vectors)  │
                       │  │   ├── Semantic Memory (Concept Graph)     │
                       │  │   └── Procedural Memory (Skill Index)     │
                       └──────────────────────▲───────────────────────┘
                                              │ (Cognitive Memory)
                                              │
                      ────────────────────────┴────────────────────────
                                              │ (Volatile I/O Buffers)
                       ┌──────────────────────▼───────────────────────┐
                       │       RUNTIME & CONNECTOR BUFFERS            │
                       │  ├── Runtime: Sensory Ring-Buffers           │
                       │  │   (VisualPersistenceBuffer, AuditoryRec)  │
                       │  └── Connector: Hardware Caches & Queues     │
                       │      (MotorQueue, OrganMemory Profile Cache) │
                       └──────────────────────────────────────────────┘
```

- **Cognitive Memory (`Brain` Only):** All long-term, episodic, semantic, and procedural memories belong strictly to `Brain` (`systems/long_term_memory/`).
- **Volatile I/O Buffers (`Runtime` & `Connector`):** `Runtime` and `Connector` maintain only volatile, circular ring-buffers to prevent raw hardware data loss during high-frequency sampling.

---

## 4. Multi-Body Switching & Ecosystem Architecture

When a single `Brain` is connected to multiple physical hosts simultaneously (`Laptop`, `Mobile`, `Robot`, `Drone`):

- **Unified Entity Identity (`Self`):** `Brain` views all connected physical bodies as **multi-body external extensions of a single unified identity (`Self` in `self.py`)**.
- **Body Registration (`Connector/body_manager.py`):** Each physical host registers under `BodyManager`:
  ```python
  class BodyRegistration:
      body_id: UUID
      body_type: str  # laptop, mobile, robot, drone
      status: str     # CONNECTED, OFFLINE, DEGRADED
  ```
- **Executive Device Routing (`systems/executive/executive.py`):** `Executive.switch_active_device(device_id)` or multi-device parallel routing directs cognitive actions to the target body handle without splitting the core identity of the `Brain`.

---

## 5. Connector Emergency Authority & Protection Rules

`Connector` is **NOT** a passive pass-through communication line. It possesses explicit physical hardware protection authority:

1. **Single-Authority Locking (Article XV):** `ActuatorManager.lock_actuator(actuator_id, token)` locks an actuator to a single thread/token, rejecting conflicting commands.
2. **Emergency Stop (E-Stop Intercept):** `MotorQueue` (`Connector/actuators/motor_queue.py`) implements `trigger_emergency_stop()` which immediately purges active motor primitive queues if hardware safety bounds are breached.
3. **Safety Timeout & Rate Limiting:** `ActuatorManager` enforces `max_hold_timeout_ms` (5000ms safety timeout) and drops commands targeting unregistered or degraded hardware.

---

## 6. Runtime Autonomy & Spinal Reflex Actions

If `Brain` becomes temporarily unavailable, degraded, or unresponsive:

- **Organ Health Maintenance:** `Runtime` keeps all local organs alive (`ONLINE` status in `OrganManager`) and continues buffering sensory frames locally.
- **Spinal Reflex Protection:** `Runtime/organs/manipulator/system.py` contains local spinal reflex mechanisms. If `verification_engine.py` detects an unsafe positional error delta or mechanical collision during motor movement, `ManipulatorOrganSystem` executes a **local emergency stop** without waiting for `Brain` approval.

---

## 7. Future Organs Extensibility Pattern

The `Runtime` framework is designed to seamlessly accept any future organ (`Mouth`, `Touch`, `Nose`, `Balance`, `GPS`, `Heartbeat`, `BatteryMonitor`, `NetworkSense`):

```mermaid
flowchart LR
    A["New Sensor/Device<br/>(e.g., GPS, Battery, Nose)"] --> B["1. Connector Adapter<br/><i>(Connector/adapters/gps.py)</i>"]
    B --> C["2. Runtime Organ<br/><i>(Runtime/organs/spatial_sense/)</i>"]
    C --> D["3. OrganManager Hash<br/><i>(Runtime/managers/organ_manager.py)</i>"]
    D --> E["4. Brain Ingestion<br/><i>(systems/perception/system.py)</i>"]
```

### Extension Steps for New Organs
1. **Connector Adapter:** Implement `BaseSensorAdapter` in `Connector/adapters/` (e.g. `GPSAdapter`, `BatteryAdapter`).
2. **Runtime Organ:** Implement local organ coordinator in `Runtime/organs/` (e.g. `SpatialSenseOrgan`, `EnergyMonitorOrgan`).
3. **OrganManager Registration:** Add organ mapping in `OrganManager.register_organs()`:
   ```python
   organ_mappings = {
       "GPS": "SpatialSense",
       "Battery": "EnergyMonitor",
       "IMU": "Balance",
       "Chemical": "Nose"
   }
   ```
4. **Brain Perception Ingestion:** `PerceptionSystem` in `Brain` queries the new organ interface (`ISpatialSenseQuery`, `IEnergyQuery`) into the cognitive cycle.
