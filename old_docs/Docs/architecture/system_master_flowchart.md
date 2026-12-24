# Universe #1 Brain — Complete System Architecture & Central Nervous Highway Flowcharts (v3.0)

> [!IMPORTANT]
> **Zero-Assumption Architecture Law:**
> `Connector` is the **Central Nervous Bus Spine (Communication Highway)** of Universe #1 Brain. All sensory telemetry from `Runtime` organs is wrapped and dispatched by `Connector` up to `Brain`, and all executive decision payloads from `Brain` are routed through `Connector` down to physical hardware drivers.

---

## 1. Central Nervous Highway Master Architecture (Mermaid Diagram)

```mermaid
flowchart TB
    subgraph BrainLayer ["1. BRAIN LAYER (SOVEREIGN AUTHORITY)"]
        BrainCore["brain.py<br/><b>Brain Core</b>"]
        Exec["systems/executive/executive.py<br/><b>Executive Orchestrator</b>"]
        CognitiveEngines["14 Cognitive Subsystems<br/><i>(Perception, Attention, Decision, WorldModel, Value, Goal)</i>"]
        BrainCore --> Exec --> CognitiveEngines
    end

    subgraph ConnectorSpine ["★ 2. CONNECTOR LAYER = CENTRAL NERVOUS HIGHWAY SPINE ★"]
        OrganRegistry["Connector/organ_registry.py<br/><b>OrganRegistry</b> (Maps Runtime Organs to Brain)"]
        SensoryDispatcher["Connector/adapters/dispatcher.py<br/><b>SensoryDispatcher</b> (Routes Sensor DTOs to Brain)"]
        BodyMgr["Connector/body_manager.py<br/><b>BodyManager</b> (Dynamic Device Attachment: Laptop, Mobile, Robot, Drone)"]
        ActuatorMgr["Connector/actuators/actuator_manager.py<br/><b>ActuatorManager</b> (Resource Allocation & Locking)"]
        MotorQueue["Connector/actuators/motor_queue.py<br/><b>MotorQueue</b> (Priority & Emergency Stop Intercept)"]
    end

    subgraph RuntimeLayer ["3. RUNTIME LAYER (NEUTRAL ORGAN BODY STATE)"]
        RuntimeContext["Runtime/core/context.py<br/><b>RuntimeContext</b>"]
        OrganMgr["Runtime/managers/organ_manager.py<br/><b>OrganManager</b>"]
        EyeOrgan["Runtime/organs/eye/system.py<br/><b>Eye Organ System</b>"]
        EarOrgan["Runtime/organs/ear/system.py<br/><b>Ear Organ System</b>"]
        ManipOrgan["Runtime/organs/manipulator/system.py<br/><b>Manipulator Organ System</b>"]
        RuntimeContext --> OrganMgr --> EyeOrgan & EarOrgan & ManipOrgan
    end

    subgraph DriversLayer ["4. PHYSICAL DRIVERS & OS HARDWARE LAYER"]
        PILDriver["drivers/screen/pil_driver.py<br/><i>PILImageGrabDriver</i>"]
        CameraDriver["drivers/camera_driver.py<br/><i>CameraDriver</i>"]
        AudioDriver["drivers/audio_driver.py<br/><i>AudioDriver</i>"]
        InputDriver["drivers/input_driver.py<br/><i>InputDriver (OS Win32 / Ctypes API)</i>"]
        PhysicalDevices[("Physical OS / Devices:<br/>Webcam, Microphone, Screen,<br/>Keyboard, Mouse, Touch Surface")]
        PILDriver & CameraDriver & AudioDriver & InputDriver --> PhysicalDevices
    end

    %% Communication Flow Arrows
    
    %% 1. Runtime Informs Connector Spine
    EyeOrgan & EarOrgan & ManipOrgan -->|1. Organs inform local body metrics| OrganRegistry & SensoryDispatcher
    
    %% 2. Connector Dispatches Telemetry Upward to Brain
    OrganRegistry & SensoryDispatcher -->|2. Connector routes ObservationPacket DTOs up to Brain| BrainCore
    
    %% 3. Brain Sends Executive Actions Down to Connector Spine
    CognitiveEngines -->|3. Brain sends Action Decisions down to Connector| ActuatorMgr
    
    %% 4. Connector Dispatches Actions Down to Physical Drivers
    ActuatorMgr --> MotorQueue --> InputDriver
    SensoryDispatcher <--> PILDriver & CameraDriver & AudioDriver
```

---

## 2. Step-by-Step Highway Communication Breakdown

1. **`Runtime` Informing `Connector`:**
   - `Runtime` organs (`Eye`, `Ear`, `Manipulator`) local body state collect karke `Connector/adapters/dispatcher.py` (`SensoryDispatcher`) ko payload inform karte hain.
2. **`Connector` Dispatching to `Brain`:**
   - `Connector/organ_registry.py` aur `dispatcher.py` data ko standardize DTO packet (`ObservationPacket`) me wrap karke `Brain` ke `PerceptionSystem` ko deliver karte hain.
3. **`Brain` Replying Through `Connector`:**
   - `Brain` decision process karke action tokens `Connector/actuators/actuator_manager.py` (`ActuatorManager`) me bhejta hai.
4. **`Connector` Executing on Hardware:**
   - `Connector/actuators/motor_queue.py` (`MotorQueue`) commands ko priority-sort karke `Connector/drivers/input_driver.py` (`InputDriver`) ke through physical OS me execute karwayega.
