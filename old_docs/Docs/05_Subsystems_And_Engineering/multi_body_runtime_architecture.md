# 🤖 Multi-Body Runtime Architecture Specification

> **Workspace Target:** Universe #1 (`Brain_Mind`)  
> **Target Path:** `Docs/05_Subsystems_And_Engineering/multi_body_runtime_architecture.md`  
> **Architecture Principle:** Body-Centric Abstraction, Zero Hardware Leakage, Unlimited Multi-Body Concurrency  
> **Compliance Laws:** Reality Preservation Principle, Article IX (Emergency Stop), Article XXI (Idempotency)

---

## 1. Core Architectural Principle: The Concept of a "Body"

The Runtime is organized around the concept of **Bodies**, not operating systems or hardware platforms.

> **Definition:** A **Body** is any physical or virtual entity that can perceive the world (Sensory Input) and execute actions (Motor Execution).

The Runtime is responsible for managing all connected Bodies simultaneously while keeping the Cognitive Brain completely hardware-independent and OS-agnostic.

---

## 2. Naming Convention & Identification Schema

Every connected Body receives:
1. A unique **Runtime Body ID** (UUID + Sequence Number).
2. A human-friendly **Display Name** (Actual device/person identification).

### Naming Format:
`<PlatformType> Body #<RuntimeInstanceIndex> (<HumanFriendlyDeviceName>)`

### Canonical Naming Examples:
* `Android Body #1 (Viraj's Phone)`
* `Android Body #2 (Mom's Phone)`
* `Laptop Body #1 (Work Laptop)`
* `Laptop Body #2 (Gaming Laptop)`
* `Windows Body #1 (Office PC)`
* `Linux Body #1 (Server)`
* `Robot Body #1 (Humanoid Robot)`
* `Drone Body #1 (Survey Drone)`
* `Camera Body #1 (Security Camera)`
* `IoT Body #1 (Living Room Hub)`

> **Rule:** The numbering identifies the active runtime instance index, while the name inside parentheses identifies the physical/virtual device owner.

---

## 3. Strict 6-Tier Architecture & Layering Protocol

To prevent hardware abstraction leakage and ensure zero conflict, communication strictly follows a 6-tier unidirectional hierarchy:

```
+-------------------------------------------------------------------------+
| Level 1: Physical / Virtual Device                                      |
| (Smartphone, Laptop, Drone, Robot, Security Camera, IoT Sensor)         |
+-------------------------------------------------------------------------+
                                     ↓
+-------------------------------------------------------------------------+
| Level 2: Platform Runtime                                                |
| (Android Companion APK, Win32 Driver, Linux Daemon, ROS Node)           |
+-------------------------------------------------------------------------+
                                     ↓
+-------------------------------------------------------------------------+
| Level 3: Body Runtime Instance                                          |
| (Standardized Body Wrapper: AndroidBodyInstance, LaptopBodyInstance)    |
+-------------------------------------------------------------------------+
                                     ↓
+-------------------------------------------------------------------------+
| Level 4: Runtime (Runtime Body Manager)                                 |
| (Orchestrates all Body lifecycles, health, telemetry, & capabilities)   |
+-------------------------------------------------------------------------+
                                     ↓
+-------------------------------------------------------------------------+
| Level 5: Connector Layer                                                |
| (Normalized I/O Bus: Routing sensory payloads & motor command tokens)    |
+-------------------------------------------------------------------------+
                                     ↓
+-------------------------------------------------------------------------+
| Level 6: Brain Core (Cognitive & Executive Engine)                      |
| (100% Platform-Independent: Makes strategic ApprovedDecision goals)     |
+-------------------------------------------------------------------------+
```

### Strict Layer Isolation Rules:
1. **Connector Isolation:** The Connector NEVER communicates directly with physical hardware. It communicates ONLY with the Runtime.
2. **Brain Isolation:** The Brain NEVER communicates directly with hardware, operating systems, or platform SDKs. It communicates ONLY with the Connector via standardized interfaces (`IBody`, `IBodyManager`).
3. **Multi-Body Scale:** This architecture supports an **unlimited number of Bodies simultaneously**. Adding a new Body type requires **zero modifications** to the Brain architecture.

---

## 4. Runtime Responsibilities

The Runtime ([Runtime/](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Runtime)) and Body Manager ([Connector/body_manager.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/body_manager.py)) manage:

* **Lifecycle Management:** Registration, handshake, dynamic connect/disconnect, and graceful shutdown of all Bodies.
* **Capability Discovery:** Dynamic capability matrices (Camera, Mic, Touch, Motion Sensors, Display resolution, Force feedback).
* **Health & Telemetry:** Monitoring battery, CPU, thermals, latency, and connection state (`CONNECTED`, `DEGRADED`, `OFFLINE`).
* **Resource Allocation:** Dynamic Capability Scoring (`LOW`, `BALANCED`, `HIGH`, `ULTRA`) per Body instance.

## 5. Immutable Body Identity vs Dynamic Body Telemetry

To ensure long-term maintenance, crash-proof stability, and clean architectural separation of concerns, Body objects strictly segregate **Lifetime Identity** from **Dynamic Telemetry**:

### 🔒 1. Immutable `BodyIdentity` (Lifetime Constant)
* **UUID:** Unique lifetime identifier of the Body instance.
* **Public Key:** Cryptographic device public key for secure handshakes.
* **Owner:** Name of device owner / user (e.g. `Viraj Family Shield`, `Mom`).
* **Trust Level:** Access security tier (`PRIMARY_ADMIN`, `FAMILY_MEMBER`, `RESTRICTED_NODE`).
* **Creation Date:** ISO creation timestamp.
* **Hardware Capabilities:** Permanent hardware capabilities (Camera, Mic, Screen, Audio, Motion Sensors).
* *Rule:* `BodyIdentity` is 100% frozen (`frozen=True`) and NEVER mutates during the lifetime of the Body!

### 🔄 2. Dynamic `BodyTelemetry` (Runtime Variable)
* **Battery & Power:** `battery_pct`, `battery_status`, `temperature`.
* **Network State:** `network_type` (Wi-Fi, 5G, 4G), `rssi`, `ip_address`.
* **Runtime Connection State:** `runtime_state` (`CONNECTED`, `DEGRADED`, `OFFLINE`).
* **Capability Mode:** `capability_mode` (`LOW`, `BALANCED`, `HIGH`, `ULTRA`), `current_fps`, `current_resolution`.
* *Rule:* `BodyTelemetry` mutates frequently as real-world physics, network, and thermals fluctuate.

---

## 6. Codebase Reference Map

* **Base Body Representation:** [Runtime/bodies/base_body.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Runtime/bodies/base_body.py)
* **Android Body Representation:** [Runtime/bodies/android_body.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Runtime/bodies/android_body.py)
* **Body Registration & Management:** [Connector/body_manager.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/body_manager.py)
* **Capability Scanner & Negotiation:** [Connector/compatibility.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/compatibility.py) & [Connector/capability_negotiation.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector/capability_negotiation.py)
* **Manipulator Engine Orchestration:** [Runtime/organs/manipulator/system.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Runtime/organs/manipulator/system.py)

