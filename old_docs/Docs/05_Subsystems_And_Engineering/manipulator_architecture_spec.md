# Universe #1 Brain — Manipulator Architecture & Runtime Specification

**Version:** 1.0 (Implementation Spec — Frozen Baseline)  
**Parent Document:** [Manipulator Constitution](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Docs/Manuplator%28hand%29.md)  
**Status:** APPROVED & ARCHITECTURE-READY

---

## 1. Executive Summary & Purpose

This document defines the **Architecture and Low-Level Runtime Specification** for the **Manipulator Organ** (Universal Motor Intelligence Organ) of the Universe #1 Brain.

While the [Manipulator Constitution](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Docs/Manuplator%28hand%29.md) defines the immutable constitutional laws, this specification details the **concrete module boundaries, data contracts, motor queues, action tokens, manipulation contexts, trajectory engines, execution journals, and interface definitions** required for production implementation.

---

## 2. High-Level System Architecture

```
                               ┌─────────────────────────┐
                               │        EXECUTIVE        │
                               │ (Cycle Orchestration)   │
                               └────────────┬────────────┘
                                            │
                                            ▼
                               ┌─────────────────────────┐
                               │     DECISION ENGINE     │
                               │   (Approved Intention)  │
                               └────────────┬────────────┘
                                            │
                                            ▼
                               ┌─────────────────────────┐
                               │      MOTOR PLANNER      │
                               │ (Trajectory & Primitive │
                               │     Decomposition)      │
                               └────────────┬────────────┘
                                            │
                                            ▼
                               ┌─────────────────────────┐
                               │    MANIPULATOR ORGAN    │
                               │  (Motor Queue, Token,   │
                               │  Session & Closed-Loop) │
                               └──────┬───────────┬──────┘
                                      │           │
           ┌──────────────────────────┘           └──────────────────────────┐
           ▼                                                                 ▼
┌─────────────────────┐                                           ┌─────────────────────┐
│ CAPABILITY REGISTRY │                                           │  ACTUATOR MANAGER   │
│ (Dynamic Discovery) │                                           │ (Actuator Routing & │
│                     │                                           │  Resource Isolation)│
└─────────────────────┘                                           └──────────┬──────────┘
                                                                             │
                                                                             ▼
                                                                  ┌─────────────────────┐
                                                                  │  ACTION DISPATCHER  │
                                                                  │   (Command Router)  │
                                                                  └──────────┬──────────┘
                                                                             │
                                                                             ▼
                                                                  ┌─────────────────────┐
                                                                  │  ACTUATOR ADAPTERS  │
                                                                  │ (Mouse, Keyboard,   │
                                                                  │ Touch, Robot, Glove)│
                                                                  └──────────┬──────────┘
                                                                             │
                                                                             ▼
                                                                  ┌─────────────────────┐
                                                                  │   DEVICE DRIVERS    │
                                                                  │(Platform HID / SDKs)│
                                                                  └──────────┬──────────┘
                                                                             │
                                                                             ▼
                                                                  ┌─────────────────────┐
                                                                  │ PHYSICAL / DIGITAL  │
                                                                  │      HARDWARE       │
                                                                  └─────────────────────┘
```

---

## 3. Subsystem Module Definitions

### 3.1 Executive (`systems/executive/`)
- **Purpose:** Primary cognitive cycle orchestrator.
- **Responsibility:** Issues intentions based on active goals and situational awareness. Evaluates post-execution feedback.
- **Inputs:** Perceived reality, active goals.
- **Outputs:** Cognitive intention request.
- **Authority:** Cycle Orchestration Authority (`orchestrates`).
- **Dependencies:** Cognitive subsystems (Perception, World Model, Decision).

### 3.2 Decision Engine (`systems/decision/`)
- **Purpose:** Single action selector.
- **Responsibility:** Selects the single approved decision candidate (`ApprovedDecision`) to leave the cognitive cycle.
- **Inputs:** Goal priorities, value rankings, candidate trajectories.
- **Outputs:** `ApprovedDecision` payload.
- **Authority:** Action Selection Authority (`read_only_action_selector`).
- **Dependencies:** `GoalSystem`, `ValueSystem`.

### 3.3 Motor Planner & Action Mapper (`systems/goal/planner/` / Decision Action Mapper)
- **Purpose:** High-level motion decomposition and primitive sequence mapping.
- **Responsibility:** Decomposes approved higher-level intentions (`ApprovedDecision` / Goal) into ordered arrays of **Universal Movement Primitives** (`MovementPrimitive`).
- **Inputs:** `ApprovedDecision`, target coordinates, `ManipulationContext`.
- **Outputs:** `ManipulatorCommand` with generated `MotorActionToken`.
- **Authority:** Action Decomposition Authority.
- **Dependencies:** `GoalSystem`, `DecisionEngine`, `ITrajectoryEngine`.
- **Note on `trajectory_engine.py`:** `trajectory_engine.py` is strictly a kinematic math helper (calculating coordinate curves like Bezier, Spline, or Fitts's Law). It performs **ZERO** goal planning or decision making.

### 3.4 Manipulator Organ Core (`Runtime/organs/manipulator/system.py`)
- **Purpose:** Pure Orchestration Entrypoint for the Manipulator Organ.
- **Responsibility:** Coordinates stage-by-stage cycle orchestration (`Observe` ➔ `Plan` ➔ `Execute` ➔ `Verify`). It does **NOT** perform trajectory mathematics, hardware dispatch, capability discovery, or positional error calculations inline; it coordinates those subsystems exclusively.
- **Inputs:** `ManipulatorCommand`, context updates, feedback signals.
- **Outputs:** `MotorActionToken`, `VerificationResult`, `ExecutionJournalEntry`.
- **Authority:** Motor Execution & Orchestration Authority.
- **Dependencies:** `CapabilityRegistry`, `ActuatorManager`, `TrajectoryEngine`, `VerificationEngine`, `ExecutionJournal`.

### 3.5 Actuator Manager (`Connector/actuators/actuator_manager.py`)
- **Purpose:** Actuator isolation and hardware routing layer.
- **Responsibility:** Decouples the Manipulator Organ from specific actuators (Mouse, Keyboard, Touch, Robot Arm, Haptic Glove). Manages actuator resource allocation and locks.
- **Inputs:** `ManipulatorCommand`.
- **Outputs:** Dispatch calls to specific `ActionDispatcher` instances.
- **Authority:** Actuator Allocation Authority.
- **Dependencies:** `CapabilityRegistry`, `ActionDispatcher`.

### 3.6 Capability Registry (`Connector/actuators/capability_registry.py`)
- **Purpose:** Dynamic discovery and registration hub for physical/digital actuators.
- **Responsibility:** Maintains active table of connected actuators and their exposed movement primitives.
- **Inputs:** Capability registration descriptors from adapters.
- **Outputs:** `CapabilityTable`, supported primitive query results.
- **Authority:** Actuator Capability Registry Authority.
- **Dependencies:** `Connector` plugin loader.

### 3.7 Action Dispatcher (`Connector/command_router.py`)
- **Purpose:** Low-level command router.
- **Responsibility:** Routes normalized primitive commands to the exact target actuator adapter.
- **Inputs:** Primitive commands from `ActuatorManager`.
- **Outputs:** Adapter execution calls.
- **Authority:** Command Routing Authority.
- **Dependencies:** Actuator Adapters.

### 3.8 Actuator Adapters (`Connector/adapters/actuators/`)
- **Purpose:** Platform and device communication normalizer.
- **Responsibility:** Translates normalized primitives into device-driver specific input buffers.
- **Inputs:** `MovementPrimitive`.
- **Outputs:** Native driver calls, raw sensor feedback.
- **Authority:** Actuator Normalization Authority.
- **Dependencies:** Low-level drivers.

### 3.9 Device Drivers (`Connector/drivers/`)
- **Purpose:** Low-level OS / Hardware API bridge.
- **Responsibility:** Interfaces directly with Win32 API, Linux uinput, Android Accessibility, ROS/Robot SDKs.
- **Inputs:** Adapter input packets.
- **Outputs:** Physical/digital HID signals, hardware response registers.
- **Authority:** Physical Hardware Driver Authority.
- **Dependencies:** Operating System / Native SDKs.

---

## 4. End-to-End Runtime Execution Flow

```
Goal Evaluation
      │
      ▼
Decision Selection
      │
      ▼
Motor Planning ─────────────► Generates MotorActionToken & Decomposes Primitives (via ITrajectoryEngine)
      │
      ▼
Enqueue to MotorQueue ──────► Priority-based Queue (Supports Priority, Cancel, Pause, Resume, Merge, Interrupt)
      │
      ▼
Idempotency Verification ───► Check: Is target state ALREADY achieved in ManipulationContext?
      │                        ├── YES ──► Log to ExecutionJournal & return ALREADY_VERIFIED
      ▼                        └── NO  ──┐
Manipulator Organ Core                   │
      │◄─────────────────────────────────┘
      ▼
Actuator Manager Routing
      │
      ▼
Adapter Translation & Driver Execution ──► Physical / Digital Hardware Motion
      │
      ▼
Feedback Collection ────────► Sensory feedback (Vision / Touch / System state)
      │
      ▼
Closed-Loop Verification ───► Verify: Did reality change as expected?
      │                        ├── SUCCESS ──► Record Journal & Return SUCCESS
      │                        └── FAILURE ──► Trigger Closed-Loop Correction / Emergency Stop
      ▼
Manipulation Session Commit & Learning Update
```

---

## 5. Dataclasses & Data Contracts

```python
from dataclasses import dataclass, field
from enum import Enum, auto
from typing import List, Dict, Any, Optional
from uuid import UUID, uuid4
import time

class PrimitiveCategory(Enum):
    KINEMATIC = auto()     # Move, Rotate, Translate, Stop
    INTERACTION = auto()   # Click, DoubleClick, Press, ReleaseKey, HoldKey
    GESTURE = auto()       # Swipe, Tap, LongPress, Drag, Pinch, Zoom, Scroll
    FORCE = auto()         # Push, Pull, Hold, Release, Grip

class PrimitiveType(Enum):
    # Kinematic Movement (Category: KINEMATIC)
    MOVE = auto()
    STOP = auto()
    ROTATE = auto()
    TRANSLATE = auto()
    
    # Discrete Interaction (Category: INTERACTION)
    CLICK = auto()
    DOUBLE_CLICK = auto()
    PRESS = auto()
    RELEASE_KEY = auto()
    HOLD_KEY = auto()
    
    # Continuous Gesture (Category: GESTURE)
    DRAG = auto()
    SWIPE = auto()
    TAP = auto()
    LONG_PRESS = auto()
    PINCH = auto()
    ZOOM = auto()
    SCROLL = auto()

    # Force & Gripper (Category: FORCE)
    PUSH = auto()
    PULL = auto()
    HOLD = auto()
    RELEASE = auto()
    GRIP = auto()

class ManipulatorStateEnum(Enum):
    IDLE = auto()
    PLANNING = auto()
    ENQUEUED = auto()
    EXECUTING = auto()
    VERIFYING = auto()
    SUCCESS = auto()
    IDEMPOTENT_BYPASS = auto()
    FAILED = auto()
    EMERGENCY_STOP = auto()

@dataclass(frozen=True)
class MotorActionToken:
    """Immutable token tracking an action from Planning to Learning."""
    token_id: UUID = field(default_factory=uuid4)
    session_id: UUID = field(default_factory=uuid4)
    created_at: float = field(default_factory=time.time)
    intent_summary: str = ""

@dataclass
class ManipulationContext:
    """Real-time contextual state of the interaction target."""
    active_window_title: str = ""
    focused_element_id: str = ""
    mouse_position: Dict[str, float] = field(default_factory=lambda: {"x": 0.0, "y": 0.0})
    active_modifier_keys: List[str] = field(default_factory=list)
    active_device_id: str = "default_mouse"
    interaction_mode: str = "DESKTOP" # DESKTOP, ANDROID, ROBOTIC, VR

@dataclass(frozen=True)
class MovementPrimitive:
    primitive_id: UUID = field(default_factory=uuid4)
    type: PrimitiveType = PrimitiveType.MOVE
    category: PrimitiveCategory = PrimitiveCategory.KINEMATIC
    target_coordinates: Dict[str, float] = field(default_factory=dict)
    duration_ms: float = 100.0                                          # Article XX: Temporal Consistency
    velocity_profile: str = "SMOOTH_INTERPOLATION"                       # Linear, Bezier, Spline, Minimum Energy
    parameters: Dict[str, Any] = field(default_factory=dict)

@dataclass
class ManipulatorCommand:
    command_id: UUID = field(default_factory=uuid4)
    token: MotorActionToken = field(default_factory=MotorActionToken)
    target_actuator_id: str = "default_mouse"
    primitives: List[MovementPrimitive] = field(default_factory=list)
    priority: int = 1                                                   # Higher integer = higher priority
    created_timestamp: float = field(default_factory=time.time)
    max_hold_timeout_ms: float = 5000.0                                 # Article IX: Safety limit

@dataclass
class MotorFeedback:
    command_id: UUID
    token: MotorActionToken
    actuator_id: str
    observed_coordinates: Dict[str, float]
    sensor_confirmed: bool
    execution_latency_ms: float
    timestamp: float = field(default_factory=time.time)
    error_code: Optional[str] = None

@dataclass
class VerificationResult:
    command_id: UUID
    token: MotorActionToken
    is_verified: bool
    state: ManipulatorStateEnum
    delta_error: float
    message: str
    evidence_source: Optional[str] = None # e.g. "visual_confirmation", "driver_acknowledgement", "force_sensor", "touch_sensor"

@dataclass
class ExecutionJournalEntry:
    """Audit log entry for debugging, replay, and learning optimization."""
    entry_id: UUID = field(default_factory=uuid4)
    token: MotorActionToken = field(default_factory=MotorActionToken)
    context_snapshot: ManipulationContext = field(default_factory=ManipulationContext)
    plan: List[MovementPrimitive] = field(default_factory=list)
    feedback: Optional[MotorFeedback] = None
    verification: Optional[VerificationResult] = None
    latency_ms: float = 0.0
    completed_at: float = field(default_factory=time.time)
```

---

## 6. Motor Queue & Session Management

### 6.1 Motor Queue (`Connector/actuators/motor_queue.py`)
The `MotorQueue` manages execution order and supports high-level control operations:
- **Priority Scheduling:** High-priority motor plans execute ahead of standard routines.
- **Cancel / Cancel All:** Immediately clears pending commands for a specific token or session.
- **Pause & Resume:** Suspends queue execution during active cognitive pauses or safety holds.
- **Merge:** Blends consecutive redundant primitives into smooth single-pass trajectories.
- **Interrupt:** Dispatches high-priority emergency interrupts to halt hardware instantly.

### 6.2 Manipulation Session (`Connector/organs/session.py`)
Groups multi-action task sequences (e.g. "Open VS Code and write snippet" — 100 primitives) into a unified session container:
- Tracks total session latency and energy cost.
- Commits session metrics to `LearningSystem` upon session completion for trajectory optimization.

---

## 7. Trajectory Engine Interface (`ITrajectoryEngine`)

```python
from abc import ABC, abstractmethod
from typing import List, Dict

class ITrajectoryEngine(ABC):
    """Abstract trajectory generator for kinematic motion planning."""
    
    @abstractmethod
    def generate_trajectory(
        self, 
        start: Dict[str, float], 
        end: Dict[str, float], 
        profile: str, 
        duration_ms: float
    ) -> List[Dict[str, float]]:
        """
        Generates kinematic waypoints using standard profiles:
        - LINEAR
        - BEZIER / SPLINE
        - PHYSICS_BASED
        - HUMANIZED (Fitts's Law motion smoothing)
        - MINIMUM_ENERGY
        - SHORTEST_SAFE_PATH
        """
        pass
```

---

## 8. Core Subsystem Interfaces (ABCs)

```python
from abc import ABC, abstractmethod
from typing import List, Dict, Any, Optional

class IManipulatorOrgan(ABC):
    @abstractmethod
    def enqueue_command(self, command: ManipulatorCommand) -> MotorActionToken:
        """Enqueues a motor command into the MotorQueue."""
        pass

    @abstractmethod
    def verify_state(self, target_state: Dict[str, float], context: ManipulationContext) -> bool:
        """Article XXI: Checks if target state is already achieved prior to execution."""
        pass

    @abstractmethod
    def emergency_stop(self, actuator_id: Optional[str] = None) -> None:
        """Article IX: Immediate emergency stop interrupt across all active actuators."""
        pass

class IActuatorAdapter(ABC):
    @abstractmethod
    def get_capabilities(self) -> List[PrimitiveType]:
        """Article X: Returns supported primitive capabilities."""
        pass

    @abstractmethod
    def dispatch_primitive(self, primitive: MovementPrimitive, token: MotorActionToken) -> MotorFeedback:
        """Dispatches a single primitive to the underlying hardware driver."""
        pass
```

---

## 9. Safety, Emergency Interrupts & Watchdog Policy

1. **Emergency Stop Interrupt (E-STOP):**  
   If a safety rule or collision alert is triggered by `ValueSystem` or `Watchdog`, an immediate `emergency_stop()` signal is broadcast to `ActuatorManager` and all active adapters within **<1 ms**.

2. **Maximum Hold Duration & Timeout:**  
   No `HOLD` or `PRESS` primitive may exceed `max_hold_timeout_ms` (Default: 5000 ms). If the timer expires without explicit release, the Watchdog auto-issues a `RELEASE` primitive to prevent runaway keys or stuck hardware grippers.

3. **Velocity & Acceleration Caps:**  
   Maximum velocity caps are enforced by `ManipulatorOrgan` to prevent hardware erratic jumps or unnatural cursor teleports.

---

## 10. Capability Discovery Workflow

```
1. Driver Boot Phase:
   Low-level driver detects hardware (e.g. Touchscreen, USB Mouse, ROS Robot Arm, Haptic Glove).

2. Adapter Capability Query:
   Adapter queries driver and builds list of supported PrimitiveTypes.

3. Capability Registration:
   Adapter calls CapabilityRegistry.register_actuator(actuator_id, capabilities).

4. Discovery & Routing:
   Manipulator Organ queries CapabilityRegistry to determine available primitives.
   Executive and Decision Engine format motor plans matching registered capabilities.
```

---

## 11. Zero-Trust & Architectural Contracts

- **Allowed Dependency Graph:**
  `Runtime/organs/manipulator/system.py` ➔ `trajectory_engine.py` / `verification_engine.py` / `execution_journal.py` ➔ `Connector/actuators/interfaces.py` (`IActuatorManager`, `IActuatorAdapter`) ➔ `ActuatorManager` ➔ `IActuatorAdapter` ➔ `Mouse` / `Keyboard` / `Touch` ➔ Drivers.
  *No other dependency directions are permitted.*
- **Forbidden Imports:** Manipulator components shall **never** import `systems/executive`, `systems/world_model`, or direct OS hardware packages (`win32api`, `ctypes`) outside of designated `drivers/`.
- **Zero Raw Assumptions:** No action is marked `SUCCESS` without positive feedback from `MotorFeedback` or visual/sensory verification.
- **Resource Constraints:**
  - **Latency Budget (Input Generation):** `<1 ms`
  - **Motion Planning & Decomposition:** `<2 ms`
  - **Dropped Actions:** `0` (Strict queue integrity)

---

## 12. Verification & Freeze Readiness

With the incorporation of **MotorQueue**, **MotorActionToken**, **ManipulationContext**, **TrajectoryEngine**, **ActuatorManager**, **ExecutionJournal**, and **ManipulationSession**, this specification is now **FROZEN & ARCHITECTURE-READY**.

Implementation shall proceed directly under the standard Freeze-Lifecycle pipeline.
