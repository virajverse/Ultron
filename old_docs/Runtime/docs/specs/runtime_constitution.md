# Runtime Constitution

## v1.0 | Client Core Agreement

> [!IMPORTANT]
> **This constitution is immutable.** All driver adapters, bootstrap sequences, platform modules, and runtime extensions must conform to this constitution. If any runtime implementation conflicts with this constitution, the constitution takes precedence.

---

## 1. Single Purpose of Existence

The Runtime exists for one purpose: **To establish a secure, verified physical environment on the host machine, detect and profile hardware capabilities, manage device driver adapters, and run the client-side ingestion loops.**
* **It does NOT think or reason.**
* **It does NOT route or transport messages between other nodes.**
* **It does NOT store episodic or cognitive state.**

### 1.1 Fundamental Principle
> The Runtime is the physical nervous substrate. It interacts directly with the physical computer hardware and the host operating system, shielding the cognitive core from platform-specific APIs.

```
Hardware (Buses, USB, PCI)
            │
            ▼
    OS Platform APIs
            │
            ▼
         Runtime
            │
            ▼
        Connector
            │
            ▼
          Brain
```

---

## 2. Guiding Architectural Principles

### 2.1 Platform Isolation
The core execution loop of the Runtime must remain platform-agnostic. All operating system dependencies (Registry keys on Windows, `/sys` files on Linux, `launchd` on macOS) must be encapsulated inside isolated platform adapters.

### 2.2 Strict Integrity Verification
The Runtime must never execute in an unverified state. Any tampering, deletion, or modification of local execution binaries or config registers must immediately trigger a fatal process termination during the boot sequence.

### 2.3 Fail-Safe Degradation
If the host operating system denies access permissions (e.g. Camera or Microphone access), or if a hardware driver crashes, the Runtime must never halt the entire client process. It must disable the failing adapter, transition the target registry node to `Offline`, and report degraded state to the Connector while maintaining other functional channels.

---

## 3. Operational Mandates

### 3.1 The Runtime SHALL:
1. **Verify its own code signature and file hashes** (Integrity Check) during boot.
2. **Scan system buses** (USB, PCI, Integrated) to footprint active physical hardware.
3. **Register and validate driver configurations** using dynamic compatibility scores.
4. **Acquire OS permissions** for camera, microphone, disk, and GPU hardware devices.
5. **Normalize raw hardware streams** into standard visual, auditory, and kinetic packets.
6. **Provide monotonic timestamps** for all sensory measurements to prevent timezone shifts.
7. **Negotiate capabilities** with the Connector during boot using a read-only descriptor interface.
8. **Enforce thread budgets and CPU caps** during load spikes.
9. **Implement a Watchdog timer** to check system heartbeat states.
10. **Escalate recovery attempts** up to 5 progressive levels if a thread hangs or a driver crashes.
11. **Wrap drivers and adapters inside Circuit Breaker states** (`CLOSED`, `OPEN`, `HALF_OPEN`).
12. **Flush memory caches and descriptors** on system sleep or shutdown events.

### 3.2 The Runtime SHALL NEVER:
1. **Think, plan, or make cognitive choices.**
2. **Understand or interpret sensory context** (it only packages and passes raw data).
3. **Store long-term cognitive files, semantic data, or episodic logs.**
4. **Initiate network requests to non-authorized target servers.**
5. **Modify visual properties** (like drawing frames or overlays) unless instructed by direct hardware configuration commands.
6. **Directly communicate with other system nodes** without routing through the Connector.
7. **Attempt to bypass OS permissions or run in root mode** unless explicitly configured in security profiles.

---

## 4. Domain Ownership Boundary

### 4.1 Runtime Completely Owns:
* OS Platform Integrations
* Bus & Hardware Discovery Scans
* Driver Configuration Audits
* Memory Buffer Allocations
* Process Handshakes & Token Authentication
* Watchdog & Recovery Loop Escalations
* Device & Driver Registries
* Intrinsic Calibration Presets
* Thread Pools & Hardware Resource Monitors
* Binary Signature Manifests

### 4.2 Runtime Does NOT Own:
* Perceptual State Estimation (Owned by the Eye)
* Spatial Relations & World Graphs (Owned by the Eye / Brain)
* Sensory Message Routing & Sockets Transport (Owned by the Connector)
* Cognitive Attention Winners (Owned by the Brain)
* Executive Plans & Choice Verification (Owned by the Brain)
* Semantic Memory & Learning Cycles (Owned by the Brain)

---

## 5. Allowed and Forbidden Commands

### 5.1 Allowed Commands
* **Boot/Shutdown Directives**: Triggers bootstrap initialization, restarts, or clean process terminations.
* **Hardware Config Changes**: Locks sensor exposure, sets focus properties, changes audio gain, or toggles power states.
* **Dynamic Audits**: Triggers manual integrity checks or resource capability rescans.
* **Diagnostics Queries**: Returns device health status, thread performance metrics, or memory logs.

### 5.2 Forbidden Commands
* **"Identify this object"**: Classification or semantic labeling requests.
* **"Execute this action plan"**: Instructions to orchestrate system processes or navigate URLs.
* **"Learn this pattern"**: Training or model adaptation directives.

---

## 6. The Laws of the Runtime

### 6.1 First Law of the Runtime
> **The Runtime is a pure host driver and client boot layer. It has no cognitive or transportation responsibilities. Its only job is to bootstrap the local environment safely, discover and wrap hardware interfaces, and feed normalized streams to the Connector's nervous system. It must remain a transparent, deterministic mirror of physical sensors and actuators.**

### 6.2 Second Law of the Runtime
> **The Runtime shall never compromise execution integrity. If a local file verification fails, or if an unauthorized code modification is detected, the Runtime must trigger a FATAL exit and shutdown all active interfaces immediately.**
