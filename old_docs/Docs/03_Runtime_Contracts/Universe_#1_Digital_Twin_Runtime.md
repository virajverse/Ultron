# Universe #1 Digital Twin Runtime
## Architecture, Implementation, and Technical Specification

---
Document Version : 1.0.0
Status : Frozen
Owner : Universe #1
Last Updated : 2026-07-10
---

Rather than a static terminal emulator or text output logger, the **Digital Twin Runtime** is a live, decoupled simulation engine. It implements the standard `IRuntime` contract to represent a virtual device state that changes dynamically in real time. It is designed as a **Universal Simulation Platform** capable of simulating Android, Windows, Linux, macOS, TV, Robot, Drone, and IoT environments transparently to the cognitive layers.

---

## Subsystem Dependency Graph

```
Brain
  │
  ▼
Connector
  │
  ▼
IRuntime
  │
 ┌┴───────────────────┐
 ▼                    ▼
Dummy / Twin     Physical Runtime
 │
 ▼
CBSF
 │
Replay ➔ Evidence ➔ Analysis ➔ Certification
```

---

## 1. Core Architecture & Layered Organization

The Digital Twin is organized into isolated, pluggable subsystem layers orchestrated by `DigitalTwinEngineManager` and decoupled through an asynchronous message queue and `EventBus`:

```
                                    [ DigitalTwinRuntime ]
                                              │
                                              ▼
                                 [ DigitalTwinEngineManager ]
                                              │
      ┌───────────────┬───────────────┬───────┴───────┬───────────────┬───────────────┐
      ▼               ▼               ▼               ▼               ▼               ▼
 [Framework]      [Runtime]       [Device]          [OS]           [Apps]          [Human]
  (Tick, Bus,      (Simulation,    (Audio, Screen,   (Processes,    (Browser,       (Human input,
   Manager)         World state)    Power, Network)   Windows)       WhatsApp)       NPC loops)
```

### Logical Organization Layout:

#### A. Framework Subsystem
*   **Tick / Frame Scheduler**: Drives loop cycles at target tick rates (60, 30, 15, or custom FPS).
*   **Event Bus**: Passes asynchronous pub/sub events dynamically between engines.
*   **Engine Manager**: Pluggable engine loader supporting registration, unregistration, enable, and disable lifecycle hooks.
*   **Time Manager**: Decouples domain timers (Real Time, Simulation Clock, Mission Time, NPC Time).
*   **Random Engine**: Seed-based noise generation to ensure deterministic replay capability.
*   **Runtime Registry**: Registers and manages active simulated twins (`AndroidTwin`, `WindowsTwin`, `LinuxTwin`, `macOSTwin`, `TVTwin`, `RobotTwin`, `DroneTwin`, `IoTTwin`), maintaining version metadata, capability sheets, and health updates.
*   **Configuration System**: Splits device profiles (`config/profiles/android.json`, etc.) from engine configurations (`config/settings/physics.json`, `config/settings/network.json`, `config/settings/render.json`, `config/settings/scheduler.json`) to keep settings decoupled from environment profiles.

#### B. Runtime Subsystem
*   **Command Queue**: Buffers incoming Connector command payloads (`execute_command`) asynchronously to support execution priorities, task cancellation, and parallel processing.
*   **Simulation Engine**: Handles intent updates, managing state validation rules.
*   **Action Executor**: Receives instructions from the Simulation Engine to fire physical simulated actions (`Tap`, `Swipe`, `Type`, `Scroll`, `Launch App`).
*   **State Engine**: Stores screen nodes, battery levels, active clipboards, and notification trees.
*   **State Snapshot Manager**: Captures and restores active frame state snapshots, allowing stepping backwards or forwards in time during debugging sessions.
*   **World Engine**: Simulates ambient context, physical objects (tables, chairs, doors, lights), and building locations.
*   **Device Manager**: Coordinates virtual twins (Phone, Laptop, TV, Watch, Robot, Drone) sharing the same simulated world.
*   **Scenario Recorder**: Records interactive human swipe/tap activities, exporting them to JSON scenario scripts for future replaying.
*   **Event Recorder**: Logs all asynchronous events (`BatteryChanged`, `Notification`, `GPS`, `Network`, `Clipboard`) chronologically to reconstruct state progressions.

#### C. Device Subsystem
*   **Display Engine**: Brightness levels, Z-focus overlays, always-on states, screen folding, orientation, and resolution parameters.
*   **Audio Engine**: Dynamic speaker/mic volume levels, call/music stream buffers, and Bluetooth audio state.
*   **Storage Engine**: File storage reads/writes, directories structure, downloads queue, and hardware disk partitions.
*   **Network Engine**: WiFi/5G/4G bandwidth caps, packet drops rate, signal dbm, latency, and VPN proxies.
*   **Security Engine**: Permissions verification, biometric PIN configs, device locking, and encryption buffers.
*   **Power Engine**: Battery decay curves, charging wattage, thermals, and CPU sleep/wake events.
*   **Sensor Engine**: Monitored coordinate feeds (accelerometer, compass heading, GPS coordinates, camera status).
*   **Resource Manager**: Coordinates all hardware bottlenecks centrally, simulating battery charge, CPU cores load, RAM boundaries, GPU bandwidth, active threads count, and socket handles.
*   **Health Monitor**: Continuously evaluates subsystem and hardware health telemetry parameters in real time, alerting if processes lock or degrade.

#### D. OS Subsystem
*   **Process Engine**: Active processes registry, CPU boundaries per app, background services, process kills, and restart states.
*   **Window Manager**: Desktop/Android window focus, popup boundaries, focus overlays, Z-order indexes, and status bars.
*   **Accessibility Engine**: Renders dynamic `Accessibility Tree` DOM hierarchies for direct cognitive inspection.
*   **Notification Engine**: Incoming notification banners, dismissal hooks, expansions, priorities, and action buttons.
*   **Filesystem Engine**: File paths resolution, APK installs, log rotations, zip/unzip actions, and file permissions.

#### E. Apps Subsystem
*   **Application Framework**: Defines the common `IApplication` contract for pluggable apps.
*   **Application Registry**: Simulates apps dynamically:
    *   **Browser**: Tabs collection, history buffers, cookie cache, and form variables.
    *   **WhatsApp**: Message streams, typing loops, contacts list, and call statuses.
    *   **Camera**: Capturing status, recording flags, and image stream buffers.
    *   **Gallery**: Image paths index, album folders, and video directories.
    *   **Maps**: Location coordinates tracker, street searches, and GPS path logs.
    *   **Contacts**: Saved contacts list.

#### F. Human Subsystem
*   **Human Simulator**: Tapping speed latencies, swiping coordinates, typing delays, and seed-based wrong/accidental clicks.
*   **NPC Engine (Virtual Humans)**: Mock contacts going online/offline, typing delays, rejecting calls, or replying after 5 seconds.

#### G. Physics Subsystem
*   **Physics Engine**: Collision math, spatial velocities, gravity values, and wheel slips for robotics or drones.

#### H. Mission Subsystem
*   **Mission Engine**: Deconstructs complex user tasks (e.g. flight booking) into sequential task queues.

#### I. Automation Subsystem
*   **Automation Engine**: Dynamic macros, workflow triggers, timer schedules, and logical conditions.

#### J. Cloud Subsystem
*   **Cloud Engine**: Google Drive, Dropbox, and OneDrive folder synchronizations.

#### K. Render Subsystem
*   **Render Engine**: Screen layout buffers formatting and TV visualization dashboard rendering.

---

## 2. Abstract Capability Matrix Layer

To prevent the cognitive layers (Brain and Connector) from making platform-specific assumptions (e.g. assuming the target is Android or Windows), all actions query a strict, platform-independent **Capability Matrix Layer**:

```
                       [ Cognitive Subsystems ]
                                  │
                       (Queries Capabilities)
                                  │
                                  ▼
                     [ Capability Matrix Layer ]
                                  │
         ┌────────────────────────┼────────────────────────┐
         ▼                        ▼                        ▼
    [ Can Click ]           [ Can GPS ]             [ Can Camera ]
      (e.g. YES)             (e.g. YES)               (e.g. NO)
```

The Brain only interacts with runtime actions mapped through these capability declarations. Runtimes dynamically register capability flags during the initialization phase:
*   `Can Click`: Touchscreen or mouse pointer available.
*   `Can OCR`: Text extraction from current display buffer allowed.
*   `Can GPS`: Location sensors available.
*   `Can Camera`: Optical feed capture supported.
*   `Can Install Apps`: Application package execution supported.
*   `Can Bluetooth`: Wireless peripherals discovery active.

---

## 3. Tick Context

To assure synchrony, the orchestrator passes a structured `TickContext` to every engine on each frame loop step:
```python
@dataclass
class TickContext:
    frame_index: int
    simulation_time_ms: float
    real_time_ms: float
    delta_time_ms: float
    fps: float
    active_missions_count: int
    cpu_usage_pct: float
    ram_usage_mb: float
```

---

## 4. Universal Interaction Principle (Vision-First Architecture)

The Digital Twin Runtime and the overall Universe #1 architecture are designed around a **Vision-First, Capability-Aware** interaction model.

The Brain must never depend exclusively on application-specific plugins, APIs, or platform integrations to complete a task.

Instead, the Brain interacts with the environment exactly like a human:

1. Observe the environment.
2. Understand the current screen or world state.
3. Decide the best interaction strategy.
4. Execute the task.
5. Verify the result.
6. Continue until the goal is completed.

This allows the same cognitive pipeline to operate across different operating systems, applications, robots, and future devices without changing the Brain.

### Interaction Strategy Layer

Before executing any action, the Brain evaluates all available interaction methods and automatically selects the most appropriate one.

Possible interaction methods include:

- Vision (Screen Understanding)
- Accessibility Trees
- Native Runtime APIs
- Application Plugins
- Keyboard Input
- Mouse Input
- Touch Input
- Voice Input
- Robot Actuators
- Future Device Interfaces

Plugins and native APIs are treated as **performance optimizations**, not mandatory execution paths.

If a plugin or API is unavailable, the Brain must automatically fall back to another supported interaction method whenever possible.

Example decision flow:

```
Understand Goal
        │
        ▼
Observe Environment
        │
        ▼
Available Interaction Methods?
        │
        ├── Vision
        ├── Accessibility
        ├── Native Runtime API
        ├── Application Plugin
        ├── Mouse / Keyboard
        ├── Touch
        └── Voice
        │
        ▼
Select Best Strategy
        │
        ▼
Execute Action
        │
        ▼
Verify Result
        │
        ▼
Goal Completed
```

### Examples

Example 1

Task:
```
Open WhatsApp
```

Possible execution methods:
- Detect WhatsApp icon visually and click it.
- Locate WhatsApp through Accessibility Tree.
- Launch using Runtime API.
- Launch using WhatsApp Plugin.

The Brain automatically selects the fastest available method.

---

Example 2

Task:
```
Send message to Aman
```

Possible execution methods:
- Vision + Mouse/Touch
- Accessibility
- Plugin
- Runtime API

If the plugin fails, the Brain continues using another available strategy instead of terminating the task.

---

### Capability-Aware Decision Making

The Brain never makes assumptions such as:
- "This is Android."
- "This is Windows."
- "This application has a plugin."

Instead, it queries runtime capabilities.

Example:
```
Can Use Vision?
YES

Can Use Accessibility?
YES

Can Use Plugin?
NO

Can Use Runtime API?
YES

Selected Strategy

Accessibility
```

This makes the Brain completely platform-independent.

---

### Verification Requirements

The Digital Twin Runtime and CBSF must verify every supported interaction strategy independently.

Each scenario should be executable through multiple interaction paths whenever applicable:
- Vision Only
- Accessibility Only
- Plugin Only
- Runtime API Only
- Mouse & Keyboard Only
- Hybrid Strategy

Benchmark reports compare:
- Success Rate
- Completion Time
- Accuracy
- Recovery Ability
- Reliability

The Brain is expected to choose the most reliable strategy available while maintaining successful task completion.

---

### Architectural Principle

The Brain must remain completely independent of applications, operating systems, plugins, and hardware implementations.

The Brain understands goals.

The Runtime exposes capabilities.

The selected interaction strategy bridges the two.

Changing applications, operating systems, or runtime implementations must never require modifications to the Brain.

---

## 5. Frame Lifecycle Loop (20-Stage Main Loop)

The Frame Scheduler advances the simulation at a configurable tick rate (60 FPS, 30 FPS, 15 FPS, or custom speeds) executing the following exact sequence:

```
Frame Start
  │
  ├──► 1. TimeManager      (Advance Simulation Clock)
  ├──► 2. CommandQueue     (Fetch routed Connector actions)
  ├──► 3. MissionEngine    (Advance multi-step mission workflows)
  ├──► 4. SimulationEngine (Resolve intent command transitions)
  ├──► 5. ActionExecutor   (Fire physical simulated gestures)
  ├──► 6. WorldEngine      (Update ambient environments and objects)
  ├──► 7. StateEngine      (Update simulated screen buffers)
  ├──► 8. ResourceManager  (Verify RAM, CPU, Battery charge levels)
  ├──► 9. SensorEngine     (Calculate simulated GPS/Accelerometer data)
  ├──► 10. HealthMonitor   (Perform real-time safety assertions)
  ├──► 11. OS Layer        (Tick process registries, window focus)
  ├──► 12. Apps Layer      (Execute Browser/WhatsApp updates)
  ├──► 13. Human           (Apply human finger gesture profiles)
  ├──► 14. NPC             (Update virtual human conversation loops)
  ├──► 15. Physics         (Calculate drone/robot kinematics math)
  ├──► 16. Render          (Format frame display buffers)
  ├──► 17. Telemetry       (Emit passive events to queue)
  ├──► 18. EventRecorder   (Log events chronological streams)
  ▼
Frame End
```

---

## 6. Runtime State Diagram & Engine Lifecycle

The Digital Twin Runtime and its loaded engines adhere strictly to the standardized **Runtime Lifecycle States** defined by the `EngineState` enum:

```python
class EngineState(Enum):
    Created = "Created"
    Initializing = "Initializing"
    Running = "Running"
    Paused = "Paused"
    Stopping = "Stopping"
    Stopped = "Stopped"
    Destroyed = "Destroyed"
    Failed = "Failed"
```

Every sub-engine loaded by the plugin manager implements this state lifecycle to enable clean setup and teardowns:
*   **Created**: Allocates memory maps and registers the sub-engine.
*   **Initializing**: Fetches configuration variables and sets initial states.
*   **Running**: Actively executing operations on the background thread loop.
*   **Paused**: Suspends loop executions while maintaining internal memory variables.
*   **Stopping**: Signals background loop termination and prepares flush steps.
*   **Stopped**: Safely halts background loops, flushing cache logs.
*   **Destroyed**: Releases resources and system handles.
*   **Failed**: Captures catastrophic engine failures, transitioning out of active loops.

---

## 7. Error & Failure Classification

To enable deep diagnostics reporting inside CBSF, all exceptions raised within the digital twin are strictly classified:
*   `SimulationError`: Layout mismatch, state check failures, or click targeting issues.
*   `ResourceError`: RAM budget overflow, battery exhaustion, or CPU governor thermal throttling.
*   `ApplicationError`: Pluggable application code failure, browser tabs depletion, or DB lock.
*   `MissionError`: Task cancellation, execution timeouts, or priority slot deadlocks.
*   `DeviceError`: Hardware malfunctions, offline state, or disconnected monitors.
*   `NetworkError`: High packet loss, complete gateway disconnects, or bandwidth starvation.
*   `SecurityError`: Accessibility permission blocks, biometric unlock rejection, or encryption key mismatch.
