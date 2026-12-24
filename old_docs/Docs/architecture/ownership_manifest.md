# Universe #1 Brain — Subsystem Ownership & Boundary Manifest (v4.0 - Frozen)

> [!IMPORTANT]
> **Scope Specification:**
> This document governs repository structure, module ownership, dependency boundaries, implementation policies, cleanup actions, and verification procedures.
> *Note:* It does NOT define cognitive concepts such as Soul, Identity, Consciousness, or Entity Continuity. Those belong exclusively to the permanent Brain Architecture documentation.

---

## Section I: Global Subsystem Layer & Authority Matrix

```
                Brain
              /       \
        systems      Runtime
                         |
                    Connector
                         |
                     Drivers
```

### Layer Authority & Boundary Matrix

| Layer | Purpose | Owns | Controlled By | Allowed Dependencies | Forbidden Dependencies |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`Brain`** | Executive Authority | Global Orchestration & Cognitive Cycle | Architecture Entry Point | `systems`, `models`, `interfaces`, `Runtime Public APIs` | `Runtime internals`, `Connector implementations`, `Drivers` |
| **`systems/`** | Cognitive Engines | Decision, Learning, Memory, Perception | Brain | `models`, `interfaces`, `systems/common` | `Runtime`, `Connector`, `Drivers` |
| **`Runtime/`** | Nervous System | Organ Lifecycle & Runtime State | Brain | `Connector`, `models`, `interfaces` | `Brain internals`, `systems` |
| **`Connector/`** | Hardware Abstraction | Sensors, Actuators, Hardware Adapters | Runtime | `Drivers`, `models`, `interfaces` | `Brain`, `systems`, `Runtime implementations` |
| **`Drivers/`** | Physical Device Layer | Native Hardware Bindings | Connector | Native SDKs / OS APIs | `Brain`, `systems`, `Runtime`, `Connector internals` |

> [!IMPORTANT]
> **Public Interface & Control Rules:**
> - **Brain ➔ Runtime:** Brain may communicate with Runtime ONLY through Runtime public interfaces, never through Runtime internal implementations.
> - **Connector Upward Communication:** Connector may communicate upward ONLY through interface contracts and dependency injection, NEVER by importing `Runtime` implementations.

---

## Section II: Folder-by-Folder Ownership Declarations

### 1. Root Core (`brain.py`, `mind.py`, `self.py`)
- **Purpose:** Primary execution entrypoints connecting Brain orchestration.
- **Authority:** Architecture Entry Point.
- **Owner:** Core Architecture Team.
- **Public API:** `Brain.think()`, `Brain.get_executive()`, `BrainBuilder`.
- **Private API:** Internal state initializers.
- **Allowed Dependencies:** `systems`, `interfaces`, `models`, `Runtime public interfaces`.
- **Forbidden Dependencies:** `Runtime internals`, direct `Connector` or `Driver` hardware manipulation.

---

### 2. Cognitive Subsystems (`systems/`)
- **Purpose:** Deep cognitive processing engines (Attention, Perception, Decision, Learning, Long-Term Memory, Executive, World Model).
- **Authority:** Brain Executive Orchestrator.
- **Owner:** Cognitive AI Systems Team.
- **Public API:** `AttentionSystem.process()`, `PerceptionSystem.perceive()`, `DecisionEngine.evaluate()`, `LearningSystem.learn()`.
- **Private API:** Internal math heuristics, cache managers, feature extractors.
- **Allowed Dependencies:** `models`, `interfaces`, `systems/common`.
- **Forbidden Dependencies:** `Runtime`, `Connector`, `Drivers`.

---

### 3. Shared Cognitive Common Utilities (`systems/common/`)
- **Purpose:** Stable cross-domain cognitive utility algorithms (resource estimators, shared storage backends).
- **Authority:** Systems Architecture Board.
- **Owner:** Core AI Systems Team.
- **Four-Point Criteria for Entry:**
  1. Represents a stable domain concept.
  2. Used by at least two independent consumers.
  3. Those consumers are expected to remain independent.
  4. Consolidation reduces architectural complexity rather than merely reducing duplicated lines of code.
- **Public API:** `RSSMemoryEstimator`, `SQLiteStorageBackend`.
- **Private API:** Helper calculation routines.
- **Allowed Dependencies:** `models`, `interfaces`, standard library.
- **Forbidden Dependencies:** Specific subsystem engines (`systems/executive`, `systems/perception`).

---

### 4. Body Nervous System (`Runtime/`)
- **Purpose:** Lifecycle management, organ system contracts, and body interface orchestration.
- **Authority:** Brain (via public interfaces).
- **Owner:** Runtime Nervous System Team.
- **Public API:** `OrganManager`, `RuntimeContext`, `Eye.perceive()`, `Ear.listen()`.
- **Private API:** Internal organ state machines, buffer locks.
- **Allowed Dependencies:** `Connector`, `models`, `interfaces`.
- **Forbidden Dependencies:** `Brain internals`, `systems/`.

---

### 5. Hardware Connector Layer (`Connector/`)
- **Purpose:** Physical hardware device abstraction, actuator motor queues, and sensor adapters.
- **Authority:** Runtime.
- **Owner:** Hardware Integration Team.
- **Public API:** `ActuatorManager`, `SensorAdapter`, `KeyboardActuator`, `MouseActuator`.
- **Private API:** Internal queue buffers, device hot-swap handlers.
- **Allowed Dependencies:** `Drivers`, `models`, `interfaces`.
- **Forbidden Dependencies:** `Brain`, `systems/`, `Runtime implementations`.

---

### 6. Hardware Drivers (`Connector/drivers/`)
- **Purpose:** Low-level native operating system bindings and hardware device I/O.
- **Authority:** Connector.
- **Owner:** Hardware Driver Team.
- **Public API:** `PILImageGrabDriver`, `AudioDriver`, `CameraDriver`.
- **Private API:** Native OS handles, ctypes bindings.
- **Allowed Dependencies:** Native OS/Python SDKs, `models`.
- **Forbidden Dependencies:** Any higher layer (`Brain`, `systems`, `Runtime`, `Connector internals`).
