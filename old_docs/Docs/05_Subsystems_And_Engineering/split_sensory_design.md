# Split-Sensory Cognitive Architecture Design

This document details the architectural separation of **Hardware Controllers (Drivers)**, **Computational Hubs (Organs)**, and the **Cognitive Processing Core (Brain)**. This design provides high modularity, low-latency execution, and the ability to scale processing resources independently.

---

## The Core Principle

A cognitive agent interacts with the physical world, but the *physical capturing of signals* and *cognitive parsing of meaning* are structurally decoupled:

* **Drivers (Hardware Interactors):** Interface directly with local OS APIs to perform physical input/output (e.g., reading microphone audio stream, capturing screen pixels, moving mouse cursors).
* **Organs (Mathematical Calculation Units):** Consume raw sensory bytes and compute mathematical models (e.g., sound localization angles, FFT hair-cell potentials, YOLO visual bounding boxes).
* **Brain Core (Semantic Center):** Synthesizes spatial scene graphs, gates attention, updates working memory, and makes logical executive decisions.

---

## Architectural Layout

```
                                +---------------------------+
                                |      COGNITIVE BRAIN      |
                                | (Attention, LTM, Language)|
                                +-------------+-------------+
                                              |
                              In-Memory Dataclass Transmission (0ms)
                                              |
                                              v
                      +-----------------------------------------------+
                      |            SENSORY ORGANS (MATH)              |
                      |   [Eye Organ]     [Screen Organ]   [Ear Organ]|
                      |   (YOLO/OCR)      (Coord Maps)     (Cochlea)  |
                      +-----------------------+-----------------------+
                                              |
                                WebSocket / Local Network
                                              |
                                              v
            +-----------------------------------------------------------------+
            |                    LOCAL HARDWARE DRIVERS                       |
            | [Camera Driver (OpenCV)]  [Screen Driver (PIL)]  [Audio Driver] |
            +-----------------------------------------------------------------+
```

---

## Layer-by-Layer Responsibilities

### 1. Hardware Driver Layer
* **Role:** Local Hardware Capture & OS Control.
* **Environment Constraints:** Must run locally on the client's laptop/PC to access physical hardware and trigger OS-level API events.
* **Primary Drivers:**
  * `AudioDriver` (PyAudio): Captures raw microphone PCM sound bytes.
  * `PILImageGrabDriver` (Pillow/ctypes): Grabs raw screen pixels.
  * `CameraDriver` (OpenCV): Streams raw webcam images.
  * `ActuatorDriver` (PyAutoGUI): Executes mouse movement, typing, and clipboard overrides.

### 2. Sensory Organ Layer (Calculation Centers)
* **Role:** Coordinate transformation, digital signal processing, and visual entity detection.
* **Characteristics:** Purely computational. Consumes payload buffers and performs heavy math. Has no direct knowledge of OS drivers.
* **Primary Organs:**
  * **`Ear`**: Runs Mel-filterbank preprocessors, calculates sound source direction angles (Azimuth/Elevation), and tracks persistent sounds over time.
  * **`Eye` & `Screen`**: Run visual matrix scale conversions, YOLOv8 object box detections, and EasyOCR text extraction.

### 3. Cognitive Brain Core
* **Role:** Gating attention, maintaining short-term memories, resolving identity consistency, and reasoning.
* **Characteristics:** High-level logical coordination.
* **Primary Systems:**
  * **`AttentionSystem`**: Runs Winner-Take-All competition and context switches for high-priority interrupts.
  * **`WorkingMemory`**: Keeps short-term representations of focused visual and acoustic entities.
  * **`LanguageSystem`**: Performs prompt composition and parses semantic intents.

---

## Deployment Topologies

Because **Organs** and **Brain Core** perform calculations while **Drivers** interact with hardware, the system can be deployed in two configurations:

### A. Monolithic Deployment (All-Local Edge Processing)
* Both the Brain, Organs, and Drivers run on your physical laptop.
* **Benefit:** 100% offline, maximum privacy, low data transfer latency.
* **Ideal for:** Strong personal workstations with dedicated GPUs (e.g., RTX 5060 Laptop).

### B. Distributed Deployment (Cloud Brain + Local Agent)
* **On Cloud Server:** Brain Core and Sensory Organs run on a GPU-heavy cloud server.
* **On Local Laptop:** A lightweight Sensory Client runs local drivers to stream raw pixels/audio frames to the server over WebSockets and receive back action commands to execute.
* **Benefit:** Minimizes laptop resource consumption (RAM/CPU), allowing the system to run on lightweight devices (tablets, thin clients) while utilizing cloud servers for reasoning.
