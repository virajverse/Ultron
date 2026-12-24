# Constitution of the Universal Connector Layer (Universe #1 Brain)
*Version 4.0 — July 2026*


This document serves as the supreme law governing the communication, integration, lifecycle, and compatibility of all Real Human Digital Organs and external devices interfacing with the Universe #1 Brain.

---

## 1. Philosophy: The Immutability of the Brain Core

The Universe #1 Brain represents a permanent, frozen cognitive core. All external hardware systems, driver wrappers, and sensory adapters must conform to the Brain. The Brain never changes for a connector.

```
┌────────────────────────────────────────────────────────────────────────┐
│                        THE IMMUTABILITY LAWS                           │
├────────────────────────────────────────────────────────────────────────┤
│  Rule 1: The Brain is Permanent and Frozen.                            │
│  Rule 2: Connectors, Adapters, and Devices must adapt to the Brain.    │
│  Rule 3: Senses are the universal currencies of the Brain.             │
└────────────────────────────────────────────────────────────────────────┘
```

* **Core Immutability:** No subsystem of the Brain (Executive, Perception, Attention, World Model, Memory, Prediction, Decision, Learning, Identity, State Manager, Event Bus, or Scheduler) shall be modified to support new hardware peripherals or sensory devices.
* **Sense Abstraction:** The Brain does not understand hardware specifications (e.g., USB indices, hardware IDs, camera lenses, microphone gains). It only consumes abstract, normalized sensory concepts (e.g., "Visual Sense", "Auditory Sense", "Tactile Pressure").
* **Nervous System Layer:** The Connector layer acts as the biological nervous system, absorbing all hardware differences, latencies, driver anomalies, and faults. It presents a clean, normalized, and unified sensory stream to the Brain interfaces.

---

## 2. Organs vs. Peripherals: Biological Identity

An organ is not a peripheral. Peripherals are raw drivers; organs are complete systems. The Connector layer treats external hardware as raw substrates, transforming and transporting their outputs into biological-like sensory streams.

```
   Peripherals (Raw Hardware)               Real Human Digital Organs (Sensing System)
┌───────────────────────────────┐        ┌──────────────────────────────────────────────────┐
│  Camera (RGB, Lens, Frame)    │   ≠    │ Eye (Photons ➔ Measurement ➔ Obs ➔ Evidence...)  │
├───────────────────────────────┤        ├──────────────────────────────────────────────────┤
│  Microphone (Gain, ADC, Buff) │   ≠    │ Ear (Distance, Room, Voice ID, Emotion...)      │
├───────────────────────────────┤        ├──────────────────────────────────────────────────┤
│  TTS / Speaker (Gain, Audio)  │   ≠    │ Mouth (Breathing, Personality, Pacing, Jaw...)  │
└───────────────────────────────┘        └──────────────────────────────────────────────────┘
```

### 1. The Eye ≠ A Camera Adapter
* **Biological Pathway:** The Eye processes light waves through a strict, non-cognitive pathway:
  $$\text{Photons} \longrightarrow \text{Sensory Measurements} \longrightarrow \text{Sensor Fusion} \longrightarrow \text{Observations} \longrightarrow \text{Evidence} \longrightarrow \text{State Estimation} \longrightarrow \text{Perceptual Representation} \longrightarrow \text{Perceptual State Delta}$$
* **System Implication:** The Connector layer transports raw signals, coordinates visual adapters, and routes output packages. The Visual Adapter converts raw images into the normalized `VisualMeasurementStream`. The Eye estimates the perceptual state. The Brain understands. The Eye never performs semantic reasoning, planning, or decision making.

### 2. The Ear ≠ A Microphone Adapter
* **Biological Pathway:** The Ear is not a simple audio capture tool. It isolates sound events, tracks speakers, and understands environmental acoustics:
  $$\text{Acoustic Waves} \longrightarrow \text{Cochlea} \longrightarrow \text{Auditory Cortex} \longrightarrow \text{Localization \& Isolation} \longrightarrow \text{Semantic Parsing}$$
* **System Implication:** The Ear adapter must analyze sound direction, estimate source distance, isolate room echoes, detect emotional markers in spoken voices, perform speaker identification, compute confidence metrics, and categorize background noise before sending data to the Brain.

### 3. The Mouth ≠ A Text-to-Speech (TTS) Adapter
* **Biological Pathway:** The Mouth is an active motor output organ representing identity, emotion, and physiological constraints:
  $$\text{Intent} \longrightarrow \text{Speech Planning} \longrightarrow \text{Vocal Cord Modulation} \longrightarrow \text{Breathing Cycles} \longrightarrow \text{Jaw Actuators}$$
* **System Implication:** The Mouth adapter must manage speech timing, pitch modulation, emotional inflections, breathing pauses, volume envelopes, lip/robot jaw synchronization parameters, voice personality presets, and conversational pacing, presenting a natural human-like output.

---

## 3. Nervous System Architecture

The following diagram visualizes the flow of sensory information from physical hardware, through the translation layers of the Connector Constitution, and finally into the core systems of the Universe #1 Brain:

```mermaid
graph TD
    %% Hardware Layer
    subgraph HW [Physical Hardware Layer]
        DevA[Laptop/USB Camera]
        DevB[Bluetooth Mic]
        DevC[IMU / Motion Sensor]
    end

    %% Organ Adapter Layer
    subgraph OAL [Visual & Sensor Adapters]
        VisAdapter[Visual Adapter]
        Ear[Ear Organ Adapter]
        Hand[Hand Organ Adapter]
    end

    %% Eye Organ
    subgraph EOL [Visual Sensing Organ]
        Eye[Eye Organ]
    end

    %% Connector Layer
    subgraph CL [Connector & Nervous System Layer]
        Conn[Universal Connector]
        OrgMem[(Digital Organ Memory)]
        CompScan{Compatibility Scan}
    end

    %% Brain Core
    subgraph BC [Frozen Brain Core]
        BrainInt[Brain Interface]
        Perc[Perception Subsystem]
        PF[Perception Frame]
        Attn[Attention System]
        WM[World Model]
        Exec[Executive Subsystem]
    end

    %% Flows
    DevA -->|Raw Video Frame| VisAdapter
    DevB -->|Raw PCM Buffers| Ear
    DevC -->|Raw Acceleration Vectors| Hand

    VisAdapter -->|VisualMeasurementStream| Eye
    Eye -->|Perceptual State Delta| Conn
    Ear -->|Normalized Sound Stream| Conn
    Hand -->|Normalized Motion Vectors| Conn

    Conn <-->|Profile Lookup & Cache| OrgMem
    Conn <-->|Scan & Align Capabilities| CompScan
    
    Conn -->|Unified Sensory Packets| BrainInt
    BrainInt -->|Cognitive Cycle Ingress| Perc
    Perc -->|Normalized Sensory Feed| Attn
    Attn -->|Focused Information| PF
    PF -->|Synchronized Perceptions| WM
    WM -->|Synchronized Reality| Exec
    
    style HW fill:#1a1a2e,stroke:#333,stroke-width:1px,color:#fff
    style OAL fill:#162447,stroke:#4ecca3,stroke-width:2px,color:#fff
    style CL fill:#1f4068,stroke:#00fff0,stroke-width:2px,color:#fff
    style BC fill:#0f3460,stroke:#e94560,stroke-width:2px,color:#fff
```

---

## 4. Universal Connector Lifecycle

Every peripheral and organ adapter connected to the nervous system must progress through a deterministic, linear state machine. The state machine is monitored by the Connector Watchdog.

```mermaid
stateDiagram-v2
    [*] --> Disconnected
    Disconnected --> Detected : Hardware Interrupt
    Detected --> Scanning : Handshake Begun
    Scanning --> Learning : Calibration Start
    Learning --> Ready : Profile Generated / Loaded
    Ready --> Streaming : Enable Sensory Feed
    Streaming --> Paused : Sleep / Inactive Hook
    Paused --> Streaming : Resume Hook
    Streaming --> Recovering : Fault Detected
    Recovering --> Ready : Recovery Success
    Recovering --> Offline : Recovery Timeout
    Offline --> Destroyed : Unregistration
    Destroyed --> [*]
```

### State Transitions and Definitions

| State | Trigger | System Actions | Expected Result |
| :--- | :--- | :--- | :--- |
| **Disconnected** | Physical removal or default state | Release all OS descriptors, flush buffers. | Zero resource leaks. |
| **Detected** | Hardware port scan matching signature | Identify device index, allocate handshake buffers. | Hardware handshaking initiated. |
| **Scanning** | Compatibility scan requested | Run capability detection, resolution scan, and benchmark. | Capability matching complete. |
| **Learning** | First-time installation detected | Generate calibration matrices, benchmark FPS, write profile. | Organ Memory profile written. |
| **Ready** | Profile loaded / Handshake success | Transition device to standby, bind pub/sub event bus topics. | Standby loop active. |
| **Streaming** | Cognitive Cycle Tick activation | Run capture thread at defined sample rates, push to event bus. | Real-time queue ingestion. |
| **Paused** | Power save hook or Brain focus change | Throttle sample rates to idle frequencies (< 1 Hz), clear queue. | Resource usage reduced. |
| **Recovering** | Hardware timeout or frame loss threshold | Run watchdog re-initialization routines, check hardware lines. | Restore standby or offline. |
| **Offline** | Hardware failures / Unresponsiveness | Unbind event bus subscriptions, notify executive. | Graceful degradation. |
| **Destroyed** | Unregistration command | Clear profile pointers, release memory, close thread handles. | Node cleanly removed. |

---

## 5. Universal Sense Model

The Brain understands senses, not devices. To support future compatibility, all inputs must be mapped to one of the following abstract sensory categories defined by the Sense Model:

### 1. Visual Sense
* **Logical Format:** Image grid matrices, local bounding boxes, and OCR character arrays.
* **Brain Target:** `PerceptionSystem` image ingestion buffers.
* **Abstract Representation:** Spatial representations consisting of shapes, text vectors, and positional indices.

### 2. Auditory Sense
* **Logical Format:** Frequency power spectra, voice capture buffers, sound events, and decibel metrics.
* **Brain Target:** Audio processing pipeline.
* **Abstract Representation:** Frequency signals, transcribed speech strings, and localized sound source coordinates.

### 3. Speech Output
* **Logical Format:** Speech synthesis requests, text-to-speech strings, and output frequency models.
* **Brain Target:** Mouth/Speaker actuators.
* **Abstract Representation:** Synthesized text commands and voice modulation parameters.

### 4. Touch (Tactile)
* **Logical Format:** 2D pressure grid matrices, contact coordinate lists, and shear force vectors.
* **Brain Target:** Haptic feedback parser.
* **Abstract Representation:** Contact point tracking and material texture profiles.

### 5. Temperature
* **Logical Format:** Celsius/Kelvin thermal point matrices and thermal gradient grids.
* **Brain Target:** Environmental safety mapping system.
* **Abstract Representation:** Hot/cold spatial grids and safety warnings.

### 6. Position (Spatial)
* **Logical Format:** Lat/Long coordinates, local altitude, and 3D coordinate frame offsets.
* **Brain Target:** World Model spatial mapper.
* **Abstract Representation:** Global coordinates and relative distance vectors.

### 7. Motion (Kinetic)
* **Logical Format:** 3D gyroscopic yaw/pitch/roll velocities and linear acceleration vectors.
* **Brain Target:** Balance and kinetic planning engines.
* **Abstract Representation:** Angular velocities and linear forces.

### 8. Chemical (Olfactory & Gustatory)
* **Logical Format:** Gas concentration values, pH indicators, and chemical signature markers.
* **Brain Target:** Sensory evaluation engines.
* **Abstract Representation:** Safety alerts and composition profiles.

### 9. Future Unknown Sense
* **Logical Format:** Self-describing sensory byte arrays matching a dynamic runtime metadata schema.
* **Brain Target:** Dynamic custom subsystem handlers.
* **Abstract Representation:** Arbitrary feature tensors.

---

## 6. Universal Sensory Payload Metadata (Fidelity Contract)

Every sensory reading payload dispatched from the Connector layer to the Brain must wrap its readings in a standard **Fidelity envelope**. This guarantees that the Brain's perception system can evaluate the origin and reliability of the data.

```
┌────────────────────────────────────────────────────────────────────────┐
│                        SENSORY PAYLOAD METADATA                        │
├────────────────────────────────────────────────────────────────────────┤
│  1. Confidence: Float (0.00 to 1.00)                                   │
│  2. Quality: Float (0.00 to 1.00)                                      │
│  3. Reliability: Float (0.00 to 1.00)                                  │
│  4. Timestamp: Float (System Monotonic Time Reference)                 │
│  5. Source: String (Cryptographic Hardware Signature)                  │
│  6. Reason: String (Diagnostic status or degradation explanation)      │
└────────────────────────────────────────────────────────────────────────┘
```

* **Confidence:** The classification or tracking model's statistical confidence score.
* **Quality:** Signal signal-to-noise ratio (e.g., lens clarity, audio clarity, pressure resolution).
* **Reliability:** The historical uptime index of the capturing hardware device.
* **Timestamp:** Monotonic system clock value at the exact instant of physical transduction.
* **Source:** The identifier code of the organ adapter dispatching the payload.
* **Reason:** Descriptive metadata justifying the confidence/quality scoring (e.g., "Low Ambient Light", "High Frequency Network Delay").

---

## 7. Brain Compatibility Scan

When a new device is connected, the Connector must perform a multi-phase validation scan to optimize data delivery to the Brain. The compatibility scan resolves the disparity between raw hardware specifications and the Brain's cognitive requirements.

```
                    ┌─────────────────────────┐
                    │    Device Connected     │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │     Capability Scan     │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │Brain Requirement Match  │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │Missing Capability Anal. │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │  Optimization Strategy  │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │      Registration       │
                    └─────────────────────────┘
```

### Steps of the Scan:
1. **Capability Scan:** Query hardware features (e.g. resolution capabilities, available sensors, sampling frequencies).
2. **Brain Requirement Matching:** Map device parameters against the Brain's active processing targets (e.g. resolution limits, FPS requirements, latency constraints).
3. **Missing Capability Analysis:** Identify gaps between hardware output and cognitive needs (e.g., webcam lacks depth maps; IP camera introduces latency).
4. **Optimization Strategy:** Formulate correction profiles:
   * *Webcam (RGB only) ➔* Enable simulated depth estimators or flag depth payload as "not supported".
   * *Phone Camera (RGB + HDR + Gyroscope) ➔* Separate video and motion vectors, binding them to concurrent sensory topics.
   * *IP Camera (RGB + Network Delay) ➔* Apply time-sync extrapolation and widen the Sliding Ingestion Window.
   * *Thermal Camera (Heat Map) ➔* Map 2D thermal matrices into 3D heat overlays linked to the main camera feed.
5. **Registration:** Save settings and expose the optimized feed to the Brain.

---

## 8. Digital Organ Memory

Every sensory organ has a persistent, dedicated memory structure. This allows organs to maintain context and history across system restarts, mimicking biological memory.

```
                  ┌───────────────────────────────┐
                  │     Digital Organ Memory      │
                  └───────────────┬───────────────┘
          ┌───────────────────────┼───────────────────────┐
          │                       │                       │
┌─────────▼─────────┐   ┌─────────▼─────────┐   ┌─────────▼─────────┐
│   Known Devices   │   │Calibration History│   │Performance Metrics│
└───────────────────┘   └───────────────────┘   └───────────────────┘
          │                       │                       │
┌─────────▼─────────┐   ┌─────────▼─────────┐   ┌─────────▼─────────┐
│Reliability Rating │   │Preferred Settings │   │Environment History│
└───────────────────┘   └───────────────────┘   └───────────────────┘
```

* **Storage Location:** Workspace configuration caches.
* **Historical Profile Attributes:**
  * **Known Devices:** Database of hardware fingerprints matching previously connected peripherals.
  * **Calibration History:** Matrix correction coefficients, lens distortion calibrations, and gain adjustment thresholds.
  * **Performance Metrics:** Historic FPS rates, latency averages, and thermal load levels.
  * **Reliability Rating:** Consecutive fault statistics, recovery counts, and failure rates.
  * **Preferred Settings:** Customized hardware parameter profiles generated during calibration.
  * **Environment History:** Ambient light logs, average noise levels, and operational context history.
* **Fast-Path Restoration:** When a device is re-connected, the Connector calculates its fingerprint, matches it with Organ Memory, loads the historical profile, and skips calibration.

---

## 9. Capability Evolution

Adapters and devices evolve over time, while the Brain remains frozen. The Sense Model permits adapters to scale their capabilities incrementally. The Brain's perception system consumes whatever layers are active, gracefully degrading or upgrading without software redesign.

```
       Capability Evolution (Eye Adapter Lifecycle Example)
       
      ┌────────────────────────────────────────────────────────┐
      │   Future Sense: Neuromorphic Event Streams (TBD)       │  Level 9
      └───────────────────────────▲────────────────────────────┘
                                  │
      ┌───────────────────────────┴────────────────────────────┐
      │   Level 8: Depth & 3D Spatial Volume Ingestion         │  Level 8
      └───────────────────────────▲────────────────────────────┘
                                  │
      ┌───────────────────────────┴────────────────────────────┐
      │   Level 7: Complete Scene & Context Understanding      │  Level 7
      └───────────────────────────▲────────────────────────────┘
                                  │
      ┌───────────────────────────┴────────────────────────────┐
      │   Level 6: Local Object Tracking & Path Predictors     │  Level 6
      └───────────────────────────▲────────────────────────────┘
                                  │
      ┌───────────────────────────┴────────────────────────────┐
      │   Level 5: Face & Identity Classification              │  Level 5
      └───────────────────────────▲────────────────────────────┘
                                  │
      ┌───────────────────────────┴────────────────────────────┐
      │   Level 4: Localized Object Bounding Box Generation    │  Level 4
      └───────────────────────────▲────────────────────────────┘
                                  │
      ┌───────────────────────────┴────────────────────────────┐
      │   Level 3: Edge Optical Character Recognition (OCR)     │  Level 3
      └───────────────────────────▲────────────────────────────┘
                                  │
      ┌───────────────────────────┴────────────────────────────┐
      │   Level 1/2: Standard 2D RGB Frame Capture             │  Level 1/2
      └────────────────────────────────────────────────────────┘
```

* **Independent Evolution:** If a camera updates from 2D RGB to 3D Depth + Spatial, the Eye Adapter advances its output capability layer. The Brain's `PerceptionSystem` automatically processes the new 3D spatial properties. If the device degrades or downgrades, the system scales back down to 2D RGB, keeping the system running.

---

## 10. Adaptive Sensing & Configurations

Sensory focus and adapter parameter configurations are dynamically driven by Brain-issued configuration commands or bottom-up physical sensory triggers, optimizing physical resource expenditures (power, CPU, bandwidth) without performing cognitive reasoning within the organ.

### 1. Eye Configurations (Brain-Driven / Bottom-Up Targets):
* **Human Tracking Configuration:** Adjusts dynamic foveation coordinates to focus local compute on centering and tracking dynamic human bodies.
* **OCR Text Focus Configuration:** Dynamically triggers optical character recognition (OCR) sub-modules to extract characters when high-contrast text arrays are detected in the field of view.
* **Environmental Scan Calibration:** Throttles background depth scans to lower frequencies when no dynamic changes are estimated, reducing processing load.

### 2. Ear Configurations:
* **Voice Ingestion Focus:** Prioritizes voice frequency spectrum ranges and locks onto the direction of the dominant speaker.
* **Acoustic Noise Filtering:** Isolates background noise frequencies and active room echoes, filtering them locally.
* **Hazard Listener Pattern:** Maintains a low-frequency listener pattern for specific hazard frequencies (alarms, crash signatures).

---

## 11. Cognitive Budgeting & Overload Prevention

To ensure that the frozen Brain core never becomes overwhelmed by high-rate sensory feeds, the Connector layer and organ adapters must enforce strict **Cognitive Budgeting rules**.

* **Workload-Aware Capture:** Adapters must monitor host CPU/GPU load levels.
* **Feedback Loop:** If host metrics indicate high load or backlog:
  $$\text{Host CPU Overload} \longrightarrow \text{Reduce Ingress Frame Rate} \longrightarrow \text{Throttle Local Feature Processing} \longrightarrow \text{Focus Attention on High-Priority Targets}$$
* **System Execution Strategy:**
  1. *CPU/GPU Busy:* The Eye throttles local object bounding-box processing and drops lower-priority goals (e.g. environment scan).
  2. *Attention Narrowing:* The Attention gate reduces the number of focused representation nodes sent to the event bus.
  3. *Brain Ingress Safe:* The Brain receives a filtered, lightweight payload, preventing cycle slippage and keeping processing loops responsive.

---

## 12. Organ Independence Law

Sensory organs must be isolated and decoupled. The health of one organ must not impact the functionality of another, nor affect the core execution loop of the Brain.

> [!IMPORTANT]
> **Isolation and Fault Containment:**
> * If the **Eye** organ adapter crashes, locks up, or gets disconnected, the **Ear**, **Mouth**, and **Hand** adapters must continue to capture and dispatch sensory data normally.
> * The **Brain** core must continue executing its logical cognitive cycle ticks without blockages or interruptions.
> * The **Connector Watchdog** must independently run a recovery loop for the failed Eye adapter in the background. Once the Eye is restored, it must seamlessly resume streaming and reintegrate into the Perception system.

---

## 13. Brain Never Wait Rule

The Universe #1 Brain runs on its own internal clock domains, executing cognitive cycles asynchronously relative to sensory capture loops.

> [!WARNING]
> **No Thread Blockages on Sensory Input:**
> * The Brain's main cognitive thread must **never block** or wait for slow sensory inputs.
> * If the **Eye** adapter experiences latency, network delays, or dropped frames, the Brain's cognitive loop continues retrieval, prediction, and planning on schedule using cached values, past predictions, or default states.
> * When delayed sensory frames finally arrive, they are stamped with monotonic timestamps. The Perception system merges them retrospectively or during the next active cycle.

---

## 14. Organ Attention (Sensory Gating)

Senses generate massive bandwidth. Human sense organs filter noise at the sensory source. Adapters must implement localized **Attention Gates** to prevent cognitive overload.

* **Local Filtering:** The Eye and Ear must determine the saliency of data before transmission. If a visual field contains no changes or irrelevant motion patterns, the Eye throttles its stream or ignores static sections.
* **Saliency Thresholds:** The adapter determines what is "interesting" (e.g., unexpected sudden movements, voice patterns matching wake words) and prioritizes these payloads, tagging them with elevated priority flags.

---

## 15. Organ Energy Management (Power Constraints)

Physical organs operate under power constraints (e.g., Laptop battery levels, CPU/GPU thermal limits). Adapters must actively adapt their capture policies based on host telemetry.

* **Dynamic Throttling:** When the system battery drops below target thresholds, or hardware temperature logs indicate thermal throttling, the adapter must adjust its workload:
  $$\text{Full Power (30 FPS)} \longrightarrow \text{Low Battery Level 1 (15 FPS)} \longrightarrow \text{Low Battery Level 2 (5 FPS)}$$
* **State Reporting:** The adapter must inform the Brain of its power state, allowing the cognitive cycle to optimize attention budgets and increase prediction steps to compensate for the lower sensory resolution.

---

## 16. Organ Learning (Auto-Calibration Loops)

Every organ must self-optimize. Organ behavior improves over time through reinforcement and feedback from the environment.

* **Performance Scaling:** On Day 1, a newly registered camera may operate at a safe, low baseline of 20 FPS. Over weeks of execution, the Eye calibration system analyzes tracking histories, stability rates, and resource budgets, automatically scaling performance to a stable 60 FPS.
* **Automatic Adaptation:** The calibration parameters (white balance, focus sweeps, echo cancellation metrics) must constantly refine their values, writing optimized configuration parameters back to Organ Memory.

---

## 17. Organ Personality Profiles

To facilitate diagnostic telemetry and UI dashboard rendering, each organ adapter must expose its active **Personality Profile**. This profile describes what the organ is focusing on, ignoring, or experiencing:

### Eye Personality:
* **Current Focus:** The active spatial region or target node ID.
* **Looking At:** The bounding box details of the primary object being analyzed.
* **Ignored Objects:** List of low-priority bounding boxes dropped by the Attention Gate.
* **Tracking Targets:** Active objects being followed in motion coordinates.
* **Curiosity Score:** Current rating of visual exploration.
* **Fatigue Level:** Metric of sensor heat and performance degradation.
* **Health / Confidence:** Real-time operational fidelity index.

### Ear Personality:
* **Listening State:** Focus topic (e.g., speech parsing, ambient scanning).
* **Noise Floor:** Ambient noise level in decibels.
* **Priority Voice:** Voice ID and coordinates of the primary speaker.
* **Ignored Voice:** Non-focused background speaker profiles.
* **Health / Confidence:** Audio signal fidelity metrics.

---

## 18. Brain Trust Model

The Brain maintains dynamic trust profiles for every active sensory stream. These profiles are used by the sensor fusion system to resolve conflicts when senses disagree.

```
                    ┌─────────────────────────┐
                    │    Trust Matrix Feed    │
                    └────────────┬────────────┘
                                 │
                ┌────────────────┼────────────────┐
                │                │                │
          ┌─────▼─────┐    ┌─────▼─────┐    ┌─────▼─────┐
          │    Eye    │    │    Ear    │    │  Thermal  │
          │   Trust   │    │   Trust   │    │   Trust   │
          │    98%    │    │    75%    │    │    40%    │
          └─────┬─────┘    └─────┬─────┘    └─────┬─────┘
                │                │                │
                └────────────────┼────────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │  Sensor Fusion Engine   │
                    └─────────────────────────┘
```

* **Trust Scoring:** Trust is evaluated dynamically using:
  $$\text{Trust Score} = \text{Health State Weight} \times \text{Quality Score} \times \text{Performance Metric}$$
* **Conflict Resolution:** If the Eye reports an object at a coordinates list with 98% trust, while the Ear reports a discordant coordinates list with 75% trust, the Brain's sensor fusion engine weights the Eye's input higher, maintaining situational awareness.

---

## 19. Sense Fusion Law

Senses do not operate in isolation. Human understanding is an emergent result of multi-sensory and cognitive integration.

$$\text{World Understanding} = \text{Fusion}(\text{Visual Senses}, \text{Auditory Senses}) \oplus \text{Memory} \oplus \text{Prediction} \oplus \text{Attention}$$

* **Unified Perception Frame:** The Perception system must merge multiple independent sensory streams (e.g., video frame + audio event) into a unified `PerceptionFrame` synchronized by monotonic clocks.
* **Cognitive Contextualization:** Raw fused perceptions are augmented with long-term memory queries, predictive world models, and active focus constraints to construct a coherent, integrated scene model.

---

## 20. Digital Twin Rule

Every physical organ and connected device must maintain an active, virtual counterpart (Digital Twin) in the Brain's memory space for diagnostics and telemetry.

### Telemetry Profile Requirements:
* **Operational Health:** Current state in the lifecycle (Ready, Streaming, Recovering).
* **Sample Rates:** Actual frame capture rates (FPS) vs configured target frequencies.
* **Latency Logs:** Raw capture latencies and processing durations.
* **Fidelity Analytics:** Real-time signal quality score (0.0 to 1.0) and tracking metrics.
* **Calibration State:** Parameters, matrix adjustments, and temperature metrics.
* **UI Visualization:** Expose the Digital Twin metrics through the Gateway WebSocket server (`brain_ws_server.py`) for live dashboard rendering.

---

## 21. Connector Layer Responsibilities

The Connector layer is responsible for the following operations, shielding the Brain from hardware complexities:

* **Device Discovery:** Handshake with raw peripherals and load calibration profiles.
* **Calibration & Alignment:** Adjust lens distortions, audio ranges, and tactile offsets.
* **Data Normalization:** Translate vendor-specific binary formats into standard Sense Model arrays.
* **Monotonic Timestamping:** Stamp sensory data with monotonic clocks to prevent drift.
* **Time Synchronization:** Align disparate sensor clocks within the sliding ingestion window.
* **Health Monitoring:** Conduct heartbeat checks on hardware status.
* **Self-Healing Recovery:** Restart, reload, and re-initialize failed drivers.
* **Event Translation:** Transform hardware interrupts into system-wide event messages.
* **Capability Reporting:** Expose available sensor layers to the Brain.

---

## 22. Adapter Layer Responsibilities

Adapters translate hardware-specific protocols into the unified interface of the Connector.

### 1. Visual Adapter
* **Hardware Interfacing:** Wrap camera interfaces (e.g., USB, IP, CSI, OpenCV, Android Camera2, V4L2).
* **Payload Generation:** Produce raw JPEG/RGB image bytes and metadata inside the `VisualMeasurementStream` packet.
* **Local Controls:** Manage camera hardware controls (focus, exposure, gains, low-light) via configuration commands.

### 2. Ear Adapter
* **Hardware Interfacing:** Wrap audio inputs (e.g., PyAudio, ALSA, CoreAudio).
* **Payload Generation:** Produce PCM audio buffers, frequency spectra, and transcribed strings.
* **Local Controls:** Manage hardware gains and noise cancellation gates.

### 3. Mouth Adapter
* **Hardware Interfacing:** Wrap audio output systems.
* **Payload Generation:** Translate Speech output requests into synthesized audio feeds.
* **Local Controls:** Control volume sweeps and voice pitch parameters.

### 4. Hand Adapter
* **Hardware Interfacing:** Wrap input peripherals (e.g., mice, keyboards, haptic controllers, robotics actuators).
* **Payload Generation:** Generate tactile pressure matrices and position coordinates.
* **Local Controls:** Execute physical commands, haptic pulses, and motor motions.

### 5. Nose Adapter
* **Hardware Interfacing:** Wrap chemical detectors and environmental telemetry hardware.
* **Payload Generation:** Produce gas PPM maps, temperature values, and moisture levels.
* **Local Controls:** Configure sensor limits and self-cleaning cycles.

### 6. Future Adapters
* **Hardware Interfacing:** Wrap future unknown hardware.
* **Payload Generation:** Translate arbitrary metrics into dynamic sense arrays.
* **Local Controls:** Manage device-specific standby parameters.

---

## 23. Device Discovery & Calibration Protocol

The system manages device discovery using a dual-path protocol. This ensures that new devices are calibrated, while recognized devices load quickly.

```
                    ┌─────────────────────────┐
                    │    Device Connected     │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │    Fingerprint Scan     │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │    Fingerprint Match?   │
                    └────────────┬────────────┘
                                 │
                     ┌───────────┴───────────┐
                    No                      Yes
                     │                       │
        ┌────────────▼────────────┐    ┌─────▼─────────────┐
        │  Performance Benchmark  │    │Load Organ Profile │
        └────────────┬────────────┘    └─────┬─────────────┘
                     │                       │
        ┌────────────▼────────────┐          │
        │    Sensory Calibration  │          │
        └────────────┬────────────┘          │
                     │                       │
        ┌────────────▼────────────┐          │
        │ Generate & Save Profile │          │
        └────────────┬────────────┘          │
                     │                       │
                     └───────────┬───────────┘
                                 │
                    ┌────────────▼────────────┐
                    │       Device Ready      │
                    └─────────────────────────┘
```

### Handshake Processes:
1. **Fingerprint Scan:** When a device is connected, the Connector scans its USB vendor IDs, serial numbers, network addresses, and capability manifests, creating a unique cryptographic fingerprint.
2. **First-Time Connection Handshake:**
   * Run hardware benchmarks to calculate latency limits and FPS envelopes.
   * Run calibration routines to adjust lenses and filters.
   * Generate an Organ Profile containing settings and calibration matrices.
   * Persist the profile in Organ Memory.
3. **Second-Time Connection Handshake:**
   * Match the device fingerprint against Organ Memory.
   * Load the saved profile, skipping benchmarks and calibration.
   * Transition directly to the Ready state.

---

## 24. Data Contracts

The Connector layer translates data into unified structures before sending them to the Brain.

```
  ┌─────────────────────────────────────────────────────────┐
  │                     Sensor Reading                      │
  ├─────────────────────────────────────────────────────────┤
  │  sync_metadata: SensorTimeSync                          │
  │  sensor_metadata: SensorMetadata                        │
  │  raw_payload: bytes                                     │
  │  structured_payload: Dict[str, Any]                     │
  └─────────────────────────────────────────────────────────┘
```

* **Sensor Reading Contract:** Contains synchronization metadata, source metadata, raw binary payloads, and structured key-value features.
* **Metadata Contract:** Exposes unique sensor identifiers, abstract sense categories, health metrics, quality indices, sample rates, capabilities, and settings.
* **Capability Contract:** Flags supported sensory layers (e.g. video, audio, depth, text, objects) and defines maximum rates, resolutions, and average latency values.
* **Health Contract:** Tracks operational health (Ready, Degraded, Disconnected, Failed, Recovering).
* **Synchronization Contract:** Stamps captures with UTC time, system monotonic clock time, global frame counts, and sequence counters.
* **Commands Contract:** Structured commands sent from the Brain to adapters (e.g., adjusting focal length, setting sample rates, restarting devices).
* **Responses Contract:** Operational logs returned by adapters validating command executions.

---

## 25. Runtime Contracts

Connectors, adapters, and devices must operate within strict runtime limits to maintain system stability.

* **Latency Budgets:** Visual processing must compile frames in under 33 ms (30 Hz). Sound processing must compile buffers in under 20 ms.
* **Sampling Frequencies:** Adapters must match target rates (e.g., video at 30/60 Hz; audio sweeps at 50/100 Hz).
* **Heartbeat Pings:** The Connector Watchdog must query sensors at configured intervals. Missing three pings transitions the device to the Recovering state.
* **Recovery Cooldowns:** Watchdogs must wait a minimum cooldown period (e.g., 5.0 seconds) between recovery restarts to prevent lockups.
* **Time Synchronization:** Time domains must align using system monotonic references. Clock skew must remain below 5 ms.
* **Security & Fidelity:** Payload hashes must be validated to prevent feed corruption. Data feeds must be isolated within system process boundaries.
* **Simulation Fallbacks:** If a hardware error occurs, the adapter must degrade to a simulated feed, keeping the Perception pipeline active.

---

## 26. Future Compatibility Guidelines

To add a new sensory organ or device without modifying the Brain core, developers must follow these steps:

### Step 1: Implement the Sense Adapter
Build the new adapter class (e.g., `LiDARAdapter`), extending the base sensor interface. Ensure the capture loop returns the standard `SensorReading` data structure.

### Step 2: Map to the Sense Model
Map the device outputs to the Sense Model. For example, map LiDAR data to the `Visual Sense` as 3D point cloud coordinate structures within the `structured_payload`.

### Step 3: Register the Device
Register the new adapter class with the Perception system's registry.

```python
# Registration Example
perception_system = brain.systems["perception"]
lidar_sensor = LiDARAdapter(sensor_id="lidar_01")
perception_system.register_sensor(lidar_sensor)
```

### Step 4: Validate with the Watchdog
Verify that the device's lifecycle is correctly managed by the watchdog, and confirm that faults are isolated without blocking the cognitive cycle.

---

## 27. Universal Sense Identity & Awareness

For the Universe #1 Brain to connect seamlessly with any entity in the universe, sensory inputs must carry distinct, high-fidelity metadata defining their identity, ownership, context, and semantic awareness. Senses must never be treated as raw hardware channels (e.g., `camera0` or `mic1`); they are distinct cognitive pathways.

### 1. Sense Identity & Metadata Schema
Every sense registered in the Universal Connector Layer must expose the following metadata structure:

*   **Sense Identity:** A granular, human-readable label identifying the specific sensory source (e.g., `Human Left Eye`, `Laptop Front Camera`, `Drone Thermal Camera`, `CCTV Corridor 3`).
*   **Owner:** The entity or user who owns and controls the sense (e.g., `Viraj`, `Company Admin`, `Public System`). This prevents unauthorized crosstalk and ensures permissions are resolved at the sensory source.
*   **Body:** The logical host body model that contains this sensory organ (e.g., `Viraj Laptop`, `Viraj Phone`, `Surveillance Drone`).
*   **Context:** The current environment, activity state, or situation of the sense (e.g., `Bedroom`, `Office`, `Transit Road`, `Industrial Facility`). The same physical sensor can adapt its filters and safety levels based on its current context.
*   **Trust:** A dynamic, real-time trust matrix score ($0.00$ to $1.00$) calculated dynamically based on quality, latency, environmental noise, and physical health metrics.
*   **Location:** The current logical or physical coordinates of the sensor (e.g., GPS latitude/longitude, relative room coordinate frames, or logical network nodes).
*   **Session:** The connection life-cycle session token, enabling tracking of temporal sensor streams across dynamic disconnects.

```
┌────────────────────────────────────────────────────────────────────────┐
│                   UNIVERSAL SENSE IDENTITY METADATA                    │
├────────────────────────────────────────────────────────────────────────┤
│  {                                                                     │
│    "identity": "Human Eye Left" | "Laptop Camera" | "CCTV Camera",     │
│    "owner": "Viraj" | "Company" | "Public",                            │
│    "body_id": "laptop_viraj_01" | "phone_viraj_02",                    │
│    "context": "Bedroom" | "Office" | "Road" | "Cafe",                  │
│    "trust": 0.98,                                                      │
│    "location": { "lat": 28.6139, "lon": 77.2090, "room": "Office" },   │
│    "session_id": "sess_89f032b49c"                                     │
│  }                                                                     │
└────────────────────────────────────────────────────────────────────────┘
```

### 2. Core Sensory Laws

#### Sense Identity Law
The Brain shall never consume or process anonymous, flat raw hardware indices. Every sensory stream must be identified by a fully qualified Sense Identity profile at ingress. Senses like "Eye" are mapped to their specific identity, owner, location, and trust profiles, ensuring cognitive alignment.

#### Sense Ownership Law
Every sense must declare its Owner. The Brain uses this ownership label to evaluate cognitive safety, apply encryption, verify user privacy boundaries, and authorize context execution. The Brain distinguishes between private sensors (e.g., `Viraj Phone Eye`) and external sensors (e.g., `Company Camera Eye`), altering attention and information sharing policies accordingly.

#### Sense Context Law
Sensory systems must adapt dynamically to their active environments. A camera in a `Bedroom` context operates under strict privacy-gated filters and lower baseline tracking models, whereas the same camera in an `Office` or `Road` context enables broad OCR scanning, depth mapping, and scene classification to assist with task execution.

#### Multi-Eye & Multi-Ear Laws
The Universe #1 Brain natively supports an infinite array of sensory devices mapping to a single cognitive sensory type.
*   **Unlimited Eyes:** The Brain can simultaneously register and process visual input streams from Laptop Cameras, Phone Cameras, Drone Cameras, Robotic Sensors, IP Cameras, Thermal Cameras, Microscopes, and Satellites. All are processed as concurrent visual streams within the unified Perception Layer.
*   **Unlimited Ears:** Similarly, the Brain can capture, synchronize, and fuse inputs from Laptop Microphones, Phone Microphones, Earbuds, Conference Rooms, Bluetooth Headsets, and Smart Room Sensors. All map back to auditory and localization engines.

#### Sense Registry
The Connector maintains a global registered inventory of active senses and organs, exposing real-time counts and states to the Brain:
```
Sense Registry Dashboard:
├── Eye (Registered: 12, Active: 4)
├── Ear (Registered: 6, Active: 2)
├── Mouth (Registered: 3, Active: 1)
└── Hand (Registered: 9, Active: 3)
```

#### Sense Relationship Model
Sensory organs that belong to the same physical host body or local network must declare their relationship. For example, `Phone Eye`, `Phone Mic`, and `Phone GPS` are grouped under a shared physical body descriptor. If the GPS detects rapid motion, the Eye and Mic systems automatically adapt their noise-cancellation and image-stabilization gains.

#### Sense Memory (Environmental Adaptation)
Digital Organ Memory must store and recall long-term sensory behaviors, experiences, habits, failure rates, and environmental settings.
*   *Example:* If a laptop camera experiences low-light conditions in a specific environment, it automatically adjusts exposure to $35$ and gains $12$. This preference profile is saved to Organ Memory, enabling instant calibration-free readiness when re-entering that context.

#### Capability Negotiation Protocol
If the Brain requests a specific capability (e.g., Depth/3D mapping) from an organ adapter, and the physical hardware cannot natively provide it, the adapter must negotiate and suggest alternative models:
$$\text{Brain Request: Depth Mapping} \longrightarrow \text{Hardware: No Depth Sensor} \longrightarrow \text{Adapter Alternative: Stereo Software Estimation (Approved)}$$

#### Sense Awareness (Semantic Ingress Contract)
Every sensory perception packet arriving at the Brain's cognitive core must answer the six fundamental questions of sensory awareness. This prevents context confusion and guarantees clear sensory provenance:
*   **WHO:** The entity triggering or targeted by the perception (e.g., `Viraj`).
*   **WHAT:** The type of sensory modality or action captured (e.g., `Voice Command`).
*   **WHERE:** The physical/logical device transmitting the sensory feed (e.g., `Phone Mic`).
*   **WHEN:** The high-precision timestamp when the event occurred (e.g., `12:05:00.002`).
*   **WHY:** The cognitive context or trigger reason (e.g., `Wake Word Trigger`).
*   **HOW:** The network protocol or hardware interface channel used (e.g., `Bluetooth LE`).

---

## 28. Universal Body Model

A sensory organ cannot float in isolation; it must belong to a defined, cohesive physical or logical **Body**. The Body abstraction groups organs (sensors and actuators) under a single physical framework, facilitating cross-organ coordination and routing.

```mermaid
graph TD
    %% Body Model Structure
    subgraph BodyModel [Universal Body Model]
        BodyLaptop[Laptop Body]
        BodyPhone[Phone Body]
        BodyRobot[Robot Body]
        BodyHuman[Human Body]
    end

    %% Laptop Organs
    subgraph LaptopOrgans [Laptop Organs]
        L_Eye[Laptop Eye]
        L_Ear[Laptop Ear]
        L_Mouth[Laptop Mouth]
        L_Hand[Laptop Hand]
    end

    %% Phone Organs
    subgraph PhoneOrgans [Phone Organs]
        P_Eye[Phone Eye]
        P_Ear[Phone Ear]
        P_Mouth[Phone Speaker]
        P_GPS[Phone GPS]
    end

    %% Robot Organs
    subgraph RobotOrgans [Robot Organs]
        R_Eye[Stereo Eye]
        R_Ear[Directional Ear]
        R_Hand[Robotic Gripper]
        R_Wheel[Wheel Drive]
    end

    %% Connect Body to Organs
    BodyLaptop --> L_Eye
    BodyLaptop --> L_Ear
    BodyLaptop --> L_Mouth
    BodyLaptop --> L_Hand

    BodyPhone --> P_Eye
    BodyPhone --> P_Ear
    BodyPhone --> P_Mouth
    BodyPhone --> P_GPS

    BodyRobot --> R_Eye
    BodyRobot --> R_Ear
    BodyRobot --> R_Hand
    BodyRobot --> R_Wheel
    
    style BodyModel fill:#121212,stroke:#00ff88,stroke-width:2px,color:#fff
    style LaptopOrgans fill:#1f1b24,stroke:#3700b3,stroke-width:1px,color:#fff
    style PhoneOrgans fill:#1f1b24,stroke:#03dac6,stroke-width:1px,color:#fff
    style RobotOrgans fill:#1f1b24,stroke:#cf6679,stroke-width:1px,color:#fff
```

### 1. Sense Routing Law
The Brain acts as the central router for sensory inputs and actuator outputs, coordinating responses across different bodies. 
When a stimulus is received on one body, the response loop may execute on an entirely different body:
$$\text{Voice Stimulus (Phone Ear)} \longrightarrow \text{Processing (Brain Core)} \longrightarrow \text{Action (Laptop Hand)} \longrightarrow \text{Feedback (Laptop Mouth)} \longrightarrow \text{Response (Phone Mouth)}$$

*Example Flow:*
1.  **Input:** User speaks a command: "Open my laptop" received via the user's **Phone Ear** (Microphone).
2.  **Processing:** The **Brain Core** parses the command and targets the corresponding Laptop Body.
3.  **Action:** The Brain triggers **Laptop Hand** to open the session or launch the application.
4.  **Feedback:** The **Laptop Mouth** confirms local execution.
5.  **Output Reply:** The Brain sends an audio feedback confirmation ("Laptop opened successfully") back to the user via **Phone Mouth** (Speaker).

### 2. Body Independence Law
Every Body model operates as an isolated execution unit. One Body's lifecycle, failure, or offline transition must never impact another Body's operation or block the Brain's central processing loops.
*   If the **Phone Body** goes offline or loses connection, the **Laptop Body** and **Robot Body** must continue functioning normally.
*   If a physical **Robot Body** suffers a catastrophic hardware fault or motor lockup, the **Drone Body** must continue executing its flight path without blockages or latency spikes.
*   The Brain dynamically shifts its focus and drops telemetry updates from failed bodies, logging the failure asynchronously.

---

## 29. Universal Connectable World

The Universal Connector Layer does not restrict its definitions to physical hardware interfaces. Anything that can communicate with the Universe #1 Brain is recognized as a connectable node.

### 1. Connectable Entity Hierarchy
The Connector Layer defines a clear, tree-like hierarchy for all connectable entities, making the integration of future entities modular and straightforward:

```
Connectable Entity
├── Human (Users, Guests, Operators)
├── Device (Laptops, Smart Phones, Tablets, Hubs)
├── Robot (Manipulators, Bipedal, Wheeled Robots)
├── Vehicle (Drones, Electric Cars, Autonomous Pods)
├── IoT (Smart Lights, Thermostats, Relays, ESP32 Modules)
├── Software (Virtual machines, Docker Containers, local scripts)
├── Cloud (AWS, GCP, Azure, custom serverless layers)
├── API (REST Endpoints, Webhook Listeners, gRPC interfaces)
├── Database (SQL/NoSQL stores, Vector databases, Cache layers)
├── Browser (Web scrapers, Extension connectors, DOM controllers)
├── Terminal (Shell environments, Windows PowerShell, Linux Bash)
├── Service (Message brokers, MQTT, Redis pub/sub streams)
├── Agent (Sub-cognitive systems, autonomous LLM agents, tool executors)
└── Future Entity (Dynamic unknown nodes, neuromorphic links, quantum interfaces)
```

### 2. The Golden Law of Connection
The foundational law of the Universal Connector Layer defines the ultimate scope of the Universe #1 Brain's integration system:

> [!IMPORTANT]
> **The Golden Law of Connection**
> *"Anything capable of exchanging information, actions, energy, state, or intent with the Universe #1 Brain is a Connectable Entity and must communicate through the Universal Connector Layer."*

### 3. Connector Responsibility Law
The Connector Layer operates under a strict segregation of concerns to prevent architectural drift and ensure that cognitive processing remains centralized within the Brain Core.

The Connector **SHALL**:
- ✔ Discover devices
- ✔ Manage bodies
- ✔ Manage organs
- ✔ Normalize hardware
- ✔ Synchronize timestamps
- ✔ Monitor health
- ✔ Route commands
- ✔ Recover failures
- ✔ Maintain organ memory

The Connector **SHALL NOT**:
- ✘ Perform perception (owned by `Perception`)
- ✘ Write long-term memory (owned by `LTM`)
- ✘ Modify world model (owned by `World Model`)
- ✘ Make decisions (owned by `Decision`)
- ✘ Generate goals (owned by `Goal`)
- ✘ Learn cognitive knowledge (owned by `Learning`)
- ✘ Execute executive logic (owned by `Executive`)
- ✘ Interpret language (owned by `Language`)

### 4. Biological Analogy vs. Technical Implementation Constraint
The biological analogies used throughout this Constitution (e.g., `Eye → Retina → Cortex → Attention → Memory`) represent conceptual design philosophies and cognitive goals rather than literal technical software execution pipelines.

To prevent architectural drift and maintain absolute compatibility with the frozen Brain Core, the technical data flow MUST strictly follow this decoupled sequence:
$$\text{Physical Device (e.g., Camera)} \longrightarrow \text{Organ Adapter (e.g., Eye Adapter)} \longrightarrow \text{Connector} \longrightarrow \text{Brain Interface} \longrightarrow \text{Perception System}$$

- The **Organ Adapter** serves purely as a hardware-to-software driver wrapper and must never run cognitive or perception models.
- The **Connector** orchestrates routing, health checks, and lifecycles without ownership of any cognitive subsystems (`Perception`, `Attention`, `World Model`, `Working Memory`, `LTM`, `Prediction`, `Decision`, `Executive`).
- Cognitive understanding and semantic interpretation are strictly the domain of the **Brain Core**.

### 5. Sensor Adapter Functional Boundaries
Constitutional statements asserting that sensory organs understand or interpret reality (e.g., *"Eye understands visual reality"*) represent the downstream cognitive objective and MUST NOT be implemented literally at the hardware adapter level.

An individual sensor/organ adapter (such as an `Eye Adapter` or `Camera Adapter`) has a strictly limited operational boundary.

An Adapter **SHALL** only perform:
1.  **Capture**: Fetch raw inputs/frames from the hardware registers.
2.  **Preprocess**: Execute low-level transformations (resize, crop, color space conversions).
3.  **Normalize**: Standardize data types, unit bounds, and structure.
4.  **Timestamp**: Attach high-precision monotonic clock and UTC wall-clock timestamps.
5.  **Metadata**: Formulate the Sense Identity profile (owner, trust, location, session).
6.  **Capability**: Advertise supported formats, frame rates, and limits.
7.  **Quality**: Report signal fidelity, packet loss, or noise metrics.
8.  **Calibration**: Adjust hardware gains, exposure parameters, or baseline calibration settings.

An Adapter **SHALL NOT**:
- Run object detectors, face classifiers, or OCR scanning (these are strictly owned by the Brain's `Perception` system).
- Traverse semantic graphs, resolve entity identities, or maintain context awareness maps.
- Handle decision arbitration, goal evaluations, or learning consolidation.

