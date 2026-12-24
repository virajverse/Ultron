# Universe #1 Platform: Runtime, Connector & Brain Master Manual

This manual serves as the Master Specification and operational blueprint for the integration flow between the **Runtime core**, the **Connector layer**, and the cognitive **Brain core** of the Universe #1 platform.

---

## 1. Unified Layered Architecture

The Universe #1 platform divides responsibilities into three distinct, decoupled execution zones. Communication is strictly governed by structured interface boundaries and encrypted network protocols:

```mermaid
graph TD
    %% Define Nodes
    subgraph Brain_Zone ["Brain Core (Cognition Layer)"]
        Exec["Executive Orchestrator (Orchestrates Cycle)"]
        CognitiveSys["Cognitive Subsystems (Perception, Memory, Goals, Decision, etc.)"]
        Exec <--> CognitiveSys
    end

    subgraph Connector_Zone ["Connector Core (Peripheral Nervous System)"]
        CmdRouter["Command Router (Dispatches Actions)"]
        EventBus["Connector Event Bus (Ingests Streams)"]
        BodyMgr["Body & Session Manager"]
    end

    subgraph Runtime_Zone ["Runtime Core (Operating System & Hardware Layer)"]
        Bootstrap["Boot Pipeline (19-Stage Initialization)"]
        DeviceMgr["Device & Driver Registry"]
        Adapters["Hardware Adapters (Camera, GPU, Lidar, etc.)"]
        Bootstrap --> DeviceMgr --> Adapters
    end

    %% Communication Flows
    Adapters -->|Publish Sensor Frames| EventBus
    EventBus -->|Sensory Ingest Stream| Exec
    Exec -->|Selects & Exports Actions| CmdRouter
    CmdRouter -->|Execute Actuator Commands| Adapters
    BodyMgr <-->|Token Auth & Registration Handshake| Bootstrap
```

---

## 2. The 19-Stage Runtime Boot Pipeline

Before any sensory data is fed to the brain, the Runtime daemon on the client machine executes a linear **19-stage boot sequence** to verify code integrity, detect platform architecture, scan physical buses, request OS permissions, and establish the session handshake.

```mermaid
flowchart TD
    %% Boot Stages Flow
    Start([Power On]) --> S1[1. Bootstrap Initialization]
    S1 --> S2[2. Code Integrity Check]
    S2 --> S3[3. Configuration Load]
    S3 --> S4[4. Environment Metrics Scan]
    S4 --> S5[5. OS Platform Discovery]
    S5 --> S6[6. Hardware Bus Discovery]
    S6 --> S7[7. Capability Profiling]
    S7 --> S8[8. Profile Resolution]
    S8 --> S9[9. OS Permission Request]
    S9 --> S10[10. Driver Discovery & Audit]
    S10 --> S11[11. Adapter Binary Binding]
    S11 --> S12[12. Logical Body Creation]
    S12 --> S13[13. Organ Registry Registration]
    S13 --> S14[14. Local Runtime Ready]
    S14 --> S15[15. Connector Gate Registration]
    S15 --> S16[16. Cryptographic Handshake]
    S16 --> S17[17. Watchdog Heartbeat Start]
    S17 --> S18[18. Transition to Running]
    S18 --> S19[19. Active Ingestion Loop]

    %% Error/Rollback Branches
    S2 -->|Integrity Fail| Exit1[/Exit: Integrity Compromised\]
    S3 -->|Corrupt Config| Default1[Rollback to default runtime_config.json] --> S4
    S4 -->|Resource Starvation| Degraded1[Limit Threading to 1 Core] --> S5
    S9 -->|Permissions Denied| Degraded2[Disable Specific Organ Adapter] --> S10
    S13 -->|Organ Fail| Offline1[Set Organ Offline & Continue] --> S14
    S16 -->|Handshake Timeout| AuthFail[/Exit: Unauthorized Session\]
```

### Detailed Pipeline Stages Specifications

| Stage | Target Timeout | Rollback Trigger / Action | Recovery Path |
| :--- | :---: | :--- | :--- |
| **1. Bootstrap** | 50ms | Basic environment dirs fail ➔ Exit. | Kill process immediately. |
| **2. Integrity Check** | 100ms | File hash mismatch ➔ Flag `ERR_RT_005`. | Terminate execution. |
| **3. Config Load** | 200ms | JSON parse exception ➔ Overwrite config. | Inject default system limits. |
| **4. Env Scan** | 500ms | Memory/CPU allocations insufficient. | Restrict active pool workers. |
| **5. OS Discovery** | 50ms | Platform unknown ➔ Use generic Linux. | Log warning and run baseline setup. |
| **6. HW Discovery** | 1000ms | PCI/USB controllers timeout ➔ Load fallback. | Scan system cached list. |
| **7. Capability Scan**| 500ms | GPU specs fail ➔ Fallback to CPU mode. | Bind software/simulation models. |
| **8. Profile Resolution**| 100ms | Profile missing ➔ Load default VM. | Match nearest template matching motherboard. |
| **9. Permission Check**| 3000ms | OS block ➔ Flag permissions missing. | Prompt UI / disable target adapter. |
| **10. Driver Discovery**| 500ms | Unsigned driver binary ➔ Block driver load. | Match backup generic emulation driver. |
| **11. Adapter Binding**| 200ms | Memory allocation failure ➔ Free buffer. | Restart binding task up to 3 times. |
| **12. Body Creation** | 100ms | Registry conflict ➔ Discard UUID. | Generate new random UUIDv4. |
| **13. Organ Registry**| 200ms | Organ binding crash ➔ Rollback registry. | Rollback atomic register transaction. |
| **14. Runtime Ready** | 50ms | System ready event block ➔ Force ready. | Fire telemetry diagnostics report. |
| **15. Connector Reg**| 1000ms | Connector unreachable ➔ Retry after 5s. | Switch local network interface. |
| **16. Handshake** | 2000ms | Token mismatch ➔ Flag `ERR_SEC_012`. | Reject device registration request. |
| **17. Heartbeat Start**| 100ms | Thread allocation crash ➔ Reset pool. | Launch daemon heartbeat loop. |
| **18. Running** | 50ms | Loop entry crash ➔ Restart bootstrap. | Run full system self-recovery checks. |
| **19. Ingestion Loop**| Continuous | Packet dropped ➔ Log buffer statistics. | Telemetry tracking loop. |

---

## 3. The 15 Closed Feedback Loops

Data flows in a continuous **closed-feedback cycle** across the three domains. The flowchart below maps the pipeline from physical hardware inputs, through cognitive processing, to actuation output which changes the environment, modifying the subsequent perception frame.

```mermaid
flowchart TD
    %% Ingestion Branch
    subgraph Ingestion_Pipeline ["Ingestion Phase"]
        Devices["25+ Devices Sensors (Visual, Auditory, Biometric, OS)"] -->|Raw Packets| Ingest["TimeSync Ingest (Runtime)"]
        Ingest -->|Event Stream| EventBus["Connector Event Bus"]
        EventBus -->|Normalized Buffers| Perception["Perception Ingestion (Brain)"]
        Perception -->|Spatial Relations| Scene["Scene Builder"]
    end

    %% Cognition Branch
    subgraph Cognitive_Processing ["Cognition Phase"]
        Scene -->|Attention Filter| Attention["Attention Winner-Take-All Selector"]
        Attention -->|Context Register| WM["Working Memory active Workspace"]
        
        WM -->|Query Matrix| LTM["Long-Term Memory Search (Parallel)"]
        WM -->|Sync reality| Predict["Prediction Engine simulation (Parallel)"]
        
        LTM --> Join[Join Thread]
        Predict --> Join
        
        Join -->|Conflict Evaluation| Goal["Goal System hierarchy Tracker"]
        Goal -->|Utility Evaluation| Value["Value System Multi-Criteria Analyzer"]
    end

    %% Execution Branch
    subgraph Execution_Pipeline ["Actuation & Loopback Phase"]
        Value -->|Candidate Actions| Decision["Decision Engine 15-Stage Pipeline"]
        Decision -->|Safety constraints check| Executor["Executive Loop dispatcher"]
        
        Executor -->|Normalized Command| CmdRouter["Connector Command Router"]
        CmdRouter -->|Hardware Actuation| Actuators["Physical Actuators / OS Controllers"]
        
        Actuators -->|Physical Actions| PhysEnv["Physical Space Changes (Lux, Temp, Motors)"]
        Actuators -->|Digital Actions| DigEnv["Digital Space Changes (Files, URLs, Clipboard)"]
        
        PhysEnv -->|Loop 1: Sensory feedback| Devices
        DigEnv -->|Loop 2: OS telemetry updates| Devices
    end
```

---

## 4. Identity Mapping & Data Provenance

To maintain security, track history, and verify authorization boundaries, every sensor packet and telemetry event carries structured identification metadata:

```
Motherboard UUID + CPU Serial ➔ Motherboard Hash (Motherboard ID)
                                          │
                                          ▼
                                     [Device ID]  <-- Unique machine footprint (SHA-256)
                                          │
                                          ▼
                                   [Installation ID] <-- Persistent system folder footprint
                                          │
                                          ▼
                                    [Runtime ID]  <-- Process instance signature (UUIDv4)
                                          │
                                          ▼
                                     [Body ID]   <-- Registered Connector adapter node
                                          │
                                          ▼
                                   [Session ID]  <-- Brain Gateway TLS validation token
```

---

## 5. Resilient Production Safeguards

Production-grade deployment requires that system crashes are prevented at all costs. The architecture implements the following safety nets:

### 1. Watchdog & Recovery Loop Escalation
If a thread hangs or a driver crashes, the Watchdog escalates recovery through **5 progressive levels**:
1.  **Level 1 (Garbage Collection):** Invokes garbage collection and clears temporary cache heaps to free memory namespaces.
2.  **Level 2 (Cache Invalidation):** Clears prediction indices, resets LTM queues, and releases file descriptors.
3.  **Level 3 (Auto-Restart):** Safely restarts non-mandatory driver adapters and restores sensor threads.
4.  **Level 4 (Recreate Executor):** Shuts down blocked threads asynchronously and recreates the ThreadPoolExecutor pools.
5.  **Level 5 (Safe Degraded Mode):** Disables prediction and learning pipelines, limits thread workers to 1 core, and throttles loop frequency to maintain basic survival availability.

### 2. Circuit Breaker States
Subsystem health statuses follow a circuit breaker schema:
*   **CLOSED:** System is healthy; normal pipelines run.
*   **OPEN:** Multiple failures detected; calls are bypassed directly to the degradation matrix (fallback stubs) to prevent CPU leaks.
*   **HALF_OPEN:** Cooldown period expires; tries to run a test execution cycle. If successful, transitions to `CLOSED`. If it fails, returns to `OPEN`.
*   **MANUAL_RECOVERY_REQUIRED:** Maximum recovery budget exceeded; auto-restarts are locked to prevent recursive crashing loops.

---

## 6. System Error Model & Diagnostic Matrix

Every exception or hardware fault must be mapped to one of the following five severity categories and resolved according to the standardized diagnostic path.

### Severity Classifications

| Severity Level | Definition | Recovery Policy |
| :--- | :--- | :--- |
| **FATAL** | System cannot boot or continue execution (e.g., Kernel PANIC, memory corruption). | Immediately notify log files, shut down all adapter threads, release resources, and exit with status code `1`. |
| **RECOVERABLE**| A single non-vital sensor or adapter fails (e.g., Webcam disconnects). | Stop the failing adapter thread, transition target organ state to `Offline`, and spin up the `watchdog` to attempt re-discovery. |
| **RETRYABLE** | Connection timeout or temporary socket buffer overflow. | Enter back-off retry loop (exponential delay: 1s ➔ 2s ➔ 4s ➔ 8s), buffering telemetry payloads in local volatile memory. |
| **WARNING** | High latency values or elevated CPU/RAM utilization. | Trigger garbage collection (`gc.collect()`), reduce frame polling rate, and log warning messages in diagnostics. |
| **TIMEOUT** | Subsystem fails to respond within defined window. | Reset connection handle, increment timeout metrics counters, and drop current payload packet. |

### Diagnostic Error Codes

| Error Code | Class / Category | Description | SSoT Recovery Path |
| :--- | :--- | :--- | :--- |
| **ERR_RT_001** | `Permission Denied` | OS refuses to grant access to Camera or Mic. | Transition organ state to `Offline`; alert local system notification panel. |
| **ERR_RT_002** | `Unsupported Hardware` | Hardware detected but lacks required parameters. | Log details in configuration log, disable capability mapping. |
| **ERR_RT_003** | `Driver Missing` | Driver binaries not found for discovered device ID.| Fallback to Simulated Mock Adapter mode. |
| **ERR_RT_004** | `Protocol Mismatch` | Remote Connector version does not match API bounds. | Suspend handshake, log version error, and request update. |
| **ERR_RT_005** | `Integrity Compromise` | Binary hash signature validation fails at startup. | Trigger **FATAL** exit immediately. |
| **ERR_RT_006** | `Network Loss` | Cannot establish WebSocket connection. | Transition to **RETRYABLE** state; buffer telemetry locally. |

---

## 7. Security Framework & Key Rotation Policies

### Dynamic Authentication Handshake
*   Authenticates using public/private key-pair exchanges based on the **Installation ID** and **Device ID**.
*   **Hardware Fingerprinting:** Hashing motherboard serial keys into the persistent `Device ID` baseline. Any alterations to CPU serials invalidate device trust, forcing re-registration.

### Transport Security & Encryption
*   **Symmetric Encryption:** All session packets are encrypted using AES-256-GCM.
*   **Key Rotation Policy:** Session keys must be rotated dynamically every **3,600 seconds (1 hour)** of active connection, or immediately upon a network socket disconnect/reconnect loop.
*   **Certificate Expiration:** Private SSL/TLS keys expire after 90 days, requiring dynamic renew handshakes.

### Tamper Detection & Emergency Revocation
*   **Binary Audits:** During Boot Stage 2 (Integrity Check), local binary files are scanned against baseline SHA-256 signatures. If a mismatch is detected, the Runtime initiates a **FATAL** exit.
*   **Emergency Revoke:** The Brain Gateway can broadcast a revocation command containing the `Installation ID`. Upon receiving this, the local Runtime immediately wipes configuration registers and terminates the service.

---

## 8. Runtime Implementation Roadmap

```mermaid
gantt
    title Runtime Core Implementation Roadmap
    dateFormat  YYYY-MM-DD
    section Implementation Phases
    Phase 1 (Folder Creation / CVS Level 1)          :done,    p1, 2026-07-01, 7d
    Phase 2 (Documentation Audit / SSoT specs)        :done,    p2, after p1, 7d
    Phase 3 (Core Runtime Engine Bootstrap/Registry) :active,  p3, after p2, 21d
    Phase 4 (Platform Integration & WebSocket Handshake):       p4, after p3, 28d
    Phase 5 (Verification Suite & Watchdog Recovery)   :       p5, after p4, 14d
    Phase 6 (Production Certification & Soak Tests)   :       p6, after p5, 7d
```

---

## 9. Platform-Specific Abstractions (`platform/`)

The platform layer isolates operating system specifics to keep the Core execution loop pure and portable.

*   **`platform/windows.md`:** Connects to Windows API for Motherboard UUID discovery, processes Registry keys, and handles native DLL loader services.
*   **`platform/linux.md`:** Accesses `/sys` and `/dev` virtual filesystems, manages kernel driver loading, and registers `udev` rule triggers.
*   **`platform/macos.md`:** Interfaces with macOS launchd daemons, SystemProfiler hardware descriptors, and AVFoundation permissions.
*   **`platform/android.md`:** Handles mobile permission checking, camera/microphone streams, and background process boundaries.
*   **`platform/ios.md`:** Implements sandbox restrictions and isolated storage models.
*   **`platform/ros.md`:** Integrates Robot Operating System (ROS 2) namespaces, node lifecycle, and LiDAR/servo topic mappings.
*   **`platform/docker.md`:** Outlines virtualization profiles, Docker Compose mounting volumes, and CPU pin options.

---

## 10. Predefined Profiles & Hardware Capabilities (`profiles/` & `capabilities/`)

### Profiles vs. Capabilities Concept
While **Profiles** define the host target *environment* (such as a gaming laptop or raspberry pi), **Capabilities** define the specific *hardware components* (discrete GPU, touch screen, GPS sensor). The runtime maps detected capabilities dynamically to matching profiles during startup.

### Predefined Target Environments
*   **`profiles/windows_laptop.md`:** Core Windows configuration with desktop camera/microphone ingestion.
*   **`profiles/gaming_laptop.md`:** Allocates discrete GPU resources for edge processing.
*   **`profiles/android_phone.md`:** Implements restricted battery consumption envelopes.
*   **`profiles/android_tablet.md`:** Expands layout configurations for tablet screens.
*   **`profiles/robot.md`:** Maps stereoscopic visual cameras and actuator motor matrices.
*   **`profiles/drone.md`:** Real-time flight telemetry buffers.
*   **`profiles/raspberry_pi.md`:** Lowers RAM limit parameters to suit embedded chips.
*   **`profiles/jetson.md`:** Configures CUDA bindings for NVIDIA embedded chips.
*   **`profiles/mini_pc.md`:** Setup for headless desktop systems.
*   **`profiles/cloud_vm.md`:** Maximizes worker threads on cloud environments.
*   **`profiles/docker.md`:** Virtual container configurations.

---

## 11. Core Lifecycle & Flow Sequences (`lifecycle/`)

State changes are handled via strict transactional execution chains.

```mermaid
stateDiagram-v2
    [*] --> CREATED
    CREATED --> INITIALIZING : bootstrap_runtime()
    INITIALIZING --> READY : init success
    INITIALIZING --> SHUTDOWN : boot failure
    READY --> RUNNING : start_service()
    RUNNING --> RECOVERY : driver crash
    RECOVERY --> RUNNING : watchdog restore
    RECOVERY --> DEGRADED : fallback matrix
    RUNNING --> STOPPING : stop_service()
    STOPPING --> STOPPED : cleanup complete
    STOPPED --> [*]
```

*   **`lifecycle/boot_sequence.md`:** Maps verification ticks for bootstrap sequence (Stages 1-19).
*   **`lifecycle/shutdown_sequence.md`:** Coordinates driver unloading and network socket terminations.
*   **`lifecycle/recovery_sequence.md`:** Details watchdog heartbeat loops and auto-recycle policies.
*   **`lifecycle/update_sequence.md`:** Regulates remote code downloads and signature integrity audits.
*   **`lifecycle/registration_sequence.md`:** Handshake loops registering Body and Organ tokens.

---

## 12. Dynamic Plugin Architecture (`plugins/`)

Allows developers to extend runtime capabilities without altering core execution files.

### Allowed & Forbidden Rules
1.  **Strict Interface compliance:** Plugins must inherit directly from base registries (`BaseRegistry`).
2.  **No Core Drift:** Plugins can only reference standard libraries and `Runtime/core/models.py`. Import statements to cognitive core directories (`systems.*`, `brain.*`) are forbidden.
3.  **Read-Only Freeze:** Custom plugin parameters are frozen upon boot registration.

### Extension Subfolders Structures
*   `adapters/` ➔ Custom adapter instances.
*   `camera/` / `audio/` / `display/` ➔ Hardware custom parameters.
*   `drivers/` / `devices/` ➔ Inspected driver manifests.
*   `telemetry/` / `permissions/` ➔ Logging and verification overrides.

---

## 13. System Schemas & Background Services (`schemas/` & `services/`)

*   **`schemas`:** JSON Validation schemas for all runtime message payloads (`runtime_registration.json`, `heartbeat.json`, `telemetry.json`, `command.json`, `ack.json`, etc.).
*   **`services`:** Holds code running diagnostics, telemetry packaging, update engines, and hardware crash monitors.

---

## 14. Deployment Installers & Examples (`installers/` & `examples/`)

*   **`installers`:** Focuses on daemon service registrations, system start configurations, and sandboxed user credentials setup.
*   **`examples`:** Blueprint tutorials for setting up Windows background services, Docker containers, ROS nodes, and NVIDIA Jetson interfaces.

---

# 15. Detailed Documentation & Reference Specifications

This section contains the full specification details merged from separate module documentation files.

## 15.1. Global Documents

### File: `docs\API_Contracts.md`

# Runtime API Contracts & Interfaces
*Version 1.0 — SSoT Interface Blueprint*

This document maps all public boundary interfaces and version constraints for communication protocols between Runtime, Connector, and Drivers.

---

## 1. Brain ↔ Connector Interface Contract
*   **Interface Schema:** `IBrainPublicInterface` (defined in [brain_interfaces.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/interfaces/brain_interfaces.py)).
*   **API Version:** `1.0.0`
*   **Exposed Methods:**
    *   `receive_information(info: CognitiveInfo) -> bool`
    *   `export_decision(decision: ApprovedDecision) -> ActionRequest`

---

## 2. Connector ↔ Runtime Interface Contract
*   **Interface Schema:** Logical message structures and Event Bus bindings.
*   **API Version:** `1.0.0`
*   **Exposed Topics:**
    *   `senses/stream/visual` ➔ Publishes `SensoryFrame` payloads.
    *   `senses/stream/auditory` ➔ Publishes frequency buffers.
    *   `commands/dispatch` ➔ Subscribes to incoming `ActionRequest` control payloads.

---

## 3. Runtime ↔ Drivers Interface Contract
*   **Interface Schema:** Base driver wrappers (defined in `Connector/drivers/base.py`).
*   **API Version:** `1.0.0`
*   **Exposed Methods:**
    *   `open() -> void`
    *   `read() -> bytes`
    *   `close() -> void`

---

### File: `docs\Architecture.md`

# Runtime Architecture Specification (Universe #1 Brain Platform)
*Version 1.0 — July 2026*

This document is the Single Source of Truth (SSoT) for the Runtime system's layered architecture, process/thread execution constraints, and the Boot Pipeline.

---

## 1. Runtime Layer Architecture

The Runtime project is divided into distinct functional layers with strict downward-only dependencies:

```
  ┌────────────────────────────────────────────────────────┐
  │  Core Execution Layer (`core/`)                        │
  │   - Bootstrap, Lifecycle, Process Managers             │
  └───────────┬────────────────────────────────────────────┘
              │ (imports)
              ▼
  ┌────────────────────────────────────────────────────────┐
  │  Managers Layer (`managers/`)                          │
  │   - Body, Organ, Driver, and Adapter Managers          │
  └───────────┬────────────────────────────────────────────┘
              │ (imports)
              ▼
  ┌────────────────────────────────────────────────────────┐
  │  Services Layer (`services/`)                          │
  │   - Diagnostics, Telemetry, Health, and Updates        │
  └───────────┬────────────────────────────────────────────┘
              │ (imports)
              ▼
  ┌────────────────────────────────────────────────────────┐
  │  Platform Abstraction Layer (`platform/`)              │
  │   - Windows, Linux, Android, iOS, ROS, Docker Mappings │
  └────────────────────────────────────────────────────────┘
```

### Dependency Rules:
1.  **Core** may import from any lower layer.
2.  **Platform** is the base layer and must never import from `managers/`, `core/`, or `services/`.
3.  Cross-talk between sibling managers (e.g. `body_manager` importing from `organ_manager`) is prohibited unless explicitly mediated by the `core/` orchestrator.

For detailed rules on namespaces and imports, see `docs/Dependency_Rules.md`.

---

## 2. The 19-Stage Boot Pipeline (SSoT)

When the Runtime process starts, it must execute the following linear pipeline sequentially:

```
[Power On] ➔ 1. Bootstrap ➔ 2. Integrity Check ➔ 3. Configuration Load ➔ 4. Environment Scan
➔ 5. OS Detection ➔ 6. Hardware Discovery ➔ 7. Capability Scan ➔ 8. Profile Resolution
➔ 9. Permission Check ➔ 10. Driver Discovery ➔ 11. Adapter Binding ➔ 12. Body Creation
➔ 13. Organ Registration ➔ 14. Runtime Ready ➔ 15. Connector Registration
➔ 16. Secure Handshake ➔ 17. Heartbeat Start ➔ 18. Running ➔ [Execution Loop]
```

### Stage Detail:

#### 1. Bootstrap
*   **Entry Condition:** Process initialization triggered by native OS service manager.
*   **Exit Condition:** Core process variables, logging handlers, and basic directories initialized.
*   **Timeout:** 50ms
*   **Rollback:** None
*   **Recovery Path:** Exit process immediately.
*   **Owner Module:** `core/bootstrap.md`

#### 2. Integrity Check
*   **Entry Condition:** Bootstrap successfully finished.
*   **Exit Condition:** Directory structure and binary signatures verified against baseline checksums.
*   **Timeout:** 100ms
*   **Rollback:** None
*   **Recovery Path:** Log `ERR_RT_005` (Integrity Compromise) and exit.
*   **Owner Module:** `core/bootstrap.md` & `verification/runner.md`

#### 3. Configuration Load
*   **Entry Condition:** Integrity check passed.
*   **Exit Condition:** Local `runtime_config` parameters parsed from local disk files.
*   **Timeout:** 200ms
*   **Rollback:** Overwrite corrupt config file with standard system defaults.
*   **Recovery Path:** Write defaults to disk, reload configuration, and log warning.
*   **Owner Module:** `docs/specs/configuration.md`

#### 4. Environment Scan
*   **Entry Condition:** Configuration parameters loaded.
*   **Exit Condition:** Available RAM, disk space, and logical core counts resolved.
*   **Timeout:** 500ms
*   **Rollback:** None
*   **Recovery Path:** Limit execution threads dynamically to 1 core, and throw warning.
*   **Owner Module:** `docs/specs/health_monitor.md`

#### 5. OS Detection
*   **Entry Condition:** System environment variables checked.
*   **Exit Condition:** Current operating system descriptor (Windows NT, Linux kernel, Darwin, etc.) resolved.
*   **Timeout:** 50ms
*   **Rollback:** None
*   **Recovery Path:** Fallback to standard generic Linux descriptor, log warning.
*   **Owner Module:** `docs/specs/device_discovery.md`

#### 6. Hardware Discovery
*   **Entry Condition:** OS platform resolved.
*   **Exit Condition:** Complete lists of USB and PCI connected hardware IDs resolved.
*   **Timeout:** 1000ms
*   **Rollback:** Revert to previous udev scan cache from local storage.
*   **Recovery Path:** Load cached device lists, flag status warning, and proceed.
*   **Owner Module:** `docs/specs/hardware_discovery.md`

#### 7. Capability Scan
*   **Entry Condition:** Discovered hardware list resolved.
*   **Exit Condition:** Raw capabilities (resolution limits, sampling rates) parsed.
*   **Timeout:** 500ms
*   **Rollback:** Revert to standard minimum capability values.
*   **Recovery Path:** Load default capability parameters (e.g. 640x480 resolution, mono sound).
*   **Owner Module:** `capabilities/README.md`

#### 8. Profile Resolution
*   **Entry Condition:** Hardware capabilities mapped.
*   **Exit Condition:** Hardware profile configuration loaded from `profiles/README.md`.
*   **Timeout:** 100ms
*   **Rollback:** Revert to default generic PC profile.
*   **Recovery Path:** Load generic workstation profile from local storage.
*   **Owner Module:** `core/bootstrap.md`

#### 9. Permission Check
*   **Entry Condition:** Target profile configuration resolved.
*   **Exit Condition:** System permission tokens checked and approved by the OS.
*   **Timeout:** 2000ms
*   **Rollback:** None
*   **Recovery Path:** Disable failing sensory adapters, transition respective Organs to `Offline` state.
*   **Owner Module:** `docs/specs/permission_manager.md`

#### 10. Driver Discovery
*   **Entry Condition:** System permissions check completed.
*   **Exit Condition:** Active system drivers mapped to resolved hardware IDs.
*   **Timeout:** 500ms
*   **Rollback:** Revert to simulated drivers setup.
*   **Recovery Path:** Enable mock simulated driver execution fallback.
*   **Owner Module:** `docs/specs/driver_manager.md`

#### 11. Adapter Binding
*   **Entry Condition:** System drivers loaded.
*   **Exit Condition:** Driver interfaces bound to normalized sensory adapters.
*   **Timeout:** 500ms
*   **Rollback:** Revert to simulated adapter wrappers.
*   **Recovery Path:** Bind to mock simulated adapters.
*   **Owner Module:** `docs/specs/adapter_manager.md`

#### 12. Body Creation
*   **Entry Condition:** Adapters bound successfully.
*   **Exit Condition:** Logical Body instance initialized and stored in volatile memory.
*   **Timeout:** 100ms
*   **Rollback:** None
*   **Recovery Path:** Log error and abort startup sequence (FATAL).
*   **Owner Module:** `docs/specs/body_manager.md`

#### 13. Organ Registration
*   **Entry Condition:** Body instance initialized.
*   **Exit Condition:** All active organs registered in the Body's local Registry node list.
*   **Timeout:** 100ms
*   **Rollback:** Unregister created Body instance.
*   **Recovery Path:** Abort startup sequence (FATAL).
*   **Owner Module:** `docs/specs/organ_manager.md`

#### 14. Runtime Ready
*   **Entry Condition:** Organs registered successfully.
*   **Exit Condition:** Runtime transition state changed to `Ready`.
*   **Timeout:** 50ms
*   **Rollback:** None
*   **Recovery Path:** Terminate process immediately.
*   **Owner Module:** `core/lifecycle_manager.md` (resolved via `core/README.md`)

#### 15. Connector Registration
*   **Entry Condition:** Runtime transitions to `Ready`.
*   **Exit Condition:** WebSocket connection initialized with local/remote Connector Event Bus.
*   **Timeout:** 3000ms
*   **Rollback:** Close socket.
*   **Recovery Path:** Enter connection retry loop using exponential back-off timers.
*   **Owner Module:** `docs/specs/network_manager.md`

#### 16. Secure Handshake
*   **Entry Condition:** Sockets connected to Event Bus.
*   **Exit Condition:** RSA public key exchange and AES-256-GCM symmetric session keys resolved.
*   **Timeout:** 2000ms
*   **Rollback:** Close socket connection and reset session parameters.
*   **Recovery Path:** Re-initialize connection and try handshake up to 3 times before timing out.
*   **Owner Module:** `docs/specs/security_manager.md`

#### 17. Heartbeat Start
*   **Entry Condition:** Cryptographic session handshakes approved.
*   **Exit Condition:** Heartbeat thread spun up and emitting regular keep-alive pings.
*   **Timeout:** 100ms
*   **Rollback:** Stop thread.
*   **Recovery Path:** Restart heartbeat thread and log warning.
*   **Owner Module:** `docs/specs/health_monitor.md`

#### 18. Running
*   **Entry Condition:** Keep-alive heartbeats started.
*   **Exit Condition:** Enters continuous tick loops, streaming sensory data.
*   **Timeout:** Infinite
*   **Rollback:** Transition back to `Recovering` state.
*   **Recovery Path:** Trigger automatic watchdog recovery checks inside loops if connection drops.
*   **Owner Module:** `docs/specs/runtime_service.md`

#### 19. Shutdown Sequence
*   **Entry Condition:** Stop signal received (OS system SIGTERM / user override).
*   **Exit Condition:** All thread handles terminated, sockets closed, driver memory de-allocated.
*   **Timeout:** 2000ms (Hard timeout: kill process).
*   **Rollback:** None.
*   **Recovery Path:** Force termination of threads.
*   **Owner Module:** `core/lifecycle_manager.md` (resolved via `core/README.md`)

---

## 3. Execution, Threading & Process Models

*   **Single-Daemon Model:** The Runtime runs as a single background daemon process on the host device.
*   **Thread Decoupling:**
    *   **Orchestration Thread:** Controls lifecycle transitions, configuration updates, and error handling.
    *   **Streaming Threads:** Separate thread per active sensory adapter (e.g. video capture loop, audio capture loop) to prevent buffer blocking.
    *   **Heartbeat Thread:** Dedicated low-priority timer thread to emit pings.
*   **Process Boundaries:** The Runtime runs in a separate process space from the Brain. Under zero-trust rules, a crash in the Brain process must not terminate the Runtime process, allowing the Runtime to recover the connection automatically once the Brain restarts.

---

### File: `docs\Compatibility_Matrix.md`

# Runtime & Platform Compatibility Matrix
*Version 1.0 — July 2026*

This document is the Single Source of Truth (SSoT) for version bindings, compatibility requirements, and interface deprecation guidelines for the Universe #1 platform.

---

## 1. Version Compatibility Table

All components participating in a deployment must verify version compatibility at startup during the **Integrity Check** stage of the Boot Pipeline:

| Brain Version | Connector Version | Runtime Version | Protocol Version | Platform Target OS | Compatibility Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`v1.x`** | `v1.x` | `v1.x` | `v1.0.0` | Windows 10/11, Ubuntu 20.04+, macOS 12+, ROS Noetic | **Fully Supported (LTS)** |
| **`v2.x`** (Planned) | `v2.x` | `v2.x` | `v2.0.0` (Draft) | ROS2 Humble, Android 12+, Docker Compose v2.0+ | **Development / Draft** |

---

## 2. Compatibility Mapping Sequence

```
Brain Version (v1.0)
     │ (Interface Contract Match)
     ▼
Connector Version (v1.0)
     │ (Nervous System API Match)
     ▼
Runtime Version (v1.0)
     │ (Serialization / Handshake Match)
     ▼
Protocol Version (v1.0.0)
     │ (OS Native API Bindings)
     ▼
Platform Target OS (Windows/Linux/Android)
```

---

## 3. Version Negotiation Rules

1.  **Strict Minor Match:** Runtime minor version must match the Connector minor version. If the Connector runs `v1.2` and the Runtime runs `v1.1`, the connection must be blocked unless the Runtime has backward compatibility flags enabled.
2.  **Protocol Enforcement:** The communication protocol version must match exactly (e.g. `v1.0.0`). Any mismatch in major/minor digits of the protocol will trigger `ERR_RT_004` (Protocol Mismatch) and suspend connection handshakes.
3.  **Platform Deprecation Policy:** When a target platform (e.g. Ubuntu 18.04) is deprecated, its installer configurations must be moved to the legacy folder, and the matching hardware profile must throw a warning at startup.

---

### File: `docs\Dependency_Rules.md`

# Dependency & Import Rules (Runtime layer)
*Version 1.0 — July 2026*

This document is the Single Source of Truth (SSoT) governing package dependencies, namespace imports, and structural segregation rules for the Universe #1 Runtime project.

---

## 1. Import Whitelist & Blacklist Matrix

All code modules inside the Runtime project must strictly adhere to the following import guidelines:

| Target Namespace | Allowed Imports | Prohibited Imports | Reason |
| :--- | :--- | :--- | :--- |
| **`Runtime/core/`** | `platform/`, `managers/`, `services/`, `protocol/`, `docs/` | `systems.*`, `brain.*`, `Connector.*` | Core must remain decoupled from both cognitive logic and raw connector implementations. |
| **`Runtime/managers/`**| `services/`, `protocol/`, `docs/` | `core/`, `systems.*`, `brain.*` | Managers are dependency-injected by `core/` and must never import core. |
| **`Runtime/services/`**| `protocol/`, `docs/` | `managers/`, `core/`, `systems.*`, `brain.*` | Services are utility processes and must remain independent of transduction managers. |
| **`Runtime/platform/`**| `docs/` | `managers/`, `services/`, `core/`, `systems.*` | Platform abstraction is the absolute base layer and must have zero internal package dependencies. |

---

## 2. Dependency Direction Rules

1.  **Downward-Only Dependency:** Directed edges in the dependency graph must only flow downwards from `core` ➔ `managers` ➔ `services` ➔ `platform`.
2.  **No Circular References:** Sibling packages (e.g. `managers/driver_manager` and `managers/adapter_manager`) are forbidden from importing each other. Interface files inside [interfaces/](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/interfaces/system_interfaces.py) must be used to decouple sibling components.
3.  **No Dynamic Imports Bypassing Rules:** Using `importlib` or dynamic `__import__` to load prohibited packages at runtime is a critical validation violation.

---

## 3. Subsystem Replacement & Extension Rules

*   **Plugin Architecture:** To replace a default manager (e.g. swap the default Windows driver manager with a custom third-party driver manager), developers must:
    1.  Implement the required interface defined in `docs/specs/driver_manager.md`.
    2.  Register the new plugin class in the local config file `Runtime/services/configuration.md`.
    3.  The `core/plugin_manager` will dynamically resolve and load the plugin during Stage 10 (Driver Discovery) of the Boot Pipeline.
*   **Zero Core Modifications:** Replacing drivers or profiles must never require modifying the files inside `Runtime/core/` or `Runtime/docs/Architecture.md`.

---

### File: `docs\Error_Model.md`

# Runtime Error Model & Recovery Specification
*Version 1.0 — July 2026*

This document is the Single Source of Truth (SSoT) for Runtime error codes, log severity classifications, and automated recovery actions.

---

## 1. Severity Levels & Recovery Actions

Every runtime exception or system fault must be mapped to one of the following five severity categories:

| Severity Level | Definition | Recovery Policy |
| :--- | :--- | :--- |
| **FATAL** | System cannot boot or continue execution (e.g., Kernel PANIC, memory corruption). | Immediately notify log files, shut down all adapter threads, release resources, and exit with status code `1`. |
| **RECOVERABLE**| A single non-vital sensor or adapter fails (e.g., Webcam disconnects). | Stop the failing adapter thread, transition target organ state to `Offline`, and spin up the `watchdog` to attempt re-discovery. |
| **RETRYABLE** | Connection timeout or temporary socket buffer overflow. | Enter back-off retry loop (exponential delay: 1s ➔ 2s ➔ 4s ➔ 8s), buffering telemetry payloads in local volatile memory. |
| **WARNING** | High latency values or elevated CPU/RAM utilization. | Trigger garbage collection (`gc.collect()`), reduce frame polling rate, and log warning messages in diagnostics. |
| **TIMEOUT** | Subsystem fails to respond within defined window. | Reset connection handle, increment timeout metrics counters, and drop current payload packet. |

---

## 2. Standardized Error Codes Matrix

| Error Code | Class / Category | Description | SSoT Recovery Path |
| :--- | :--- | :--- | :--- |
| **ERR_RT_001** | `Permission Denied` | OS refuses to grant access to Camera or Mic. | Transition organ state to `Offline`; alert local system notification panel. |
| **ERR_RT_002** | `Unsupported Hardware` | Hardware detected but lacks required parameters. | Log details in configuration log, disable capability mapping. |
| **ERR_RT_003** | `Driver Missing` | Driver binaries not found for discovered device ID.| Fallback to Simulated Mock Adapter mode. |
| **ERR_RT_004** | `Protocol Mismatch` | Remote Connector version does not match API bounds. | Suspend handshake, log version error, and request update. |
| **ERR_RT_005** | `Integrity Compromise` | Binary hash signature validation fails at startup. | Trigger **FATAL** exit immediately. |
| **ERR_RT_006** | `Network Loss` | Cannot establish WebSocket connection. | Transition to **RETRYABLE** state; buffer telemetry locally. |

---

### File: `docs\Runtime_Constitution.md`

# Runtime Constitution (Universe #1 Brain Platform)
*Version 1.0 — July 2026*

This document serves as the supreme law governing the lifecycle, OS boundaries, security constraints, and hardware operations of the Universe #1 Runtime layer. All platform implementations (Windows, Linux, Android, iOS, ROS, Docker, etc.) must strictly conform to these rules.

---

## 1. Mission & Vision
*   **Mission:** To serve as a secure, cross-platform execution layer that discovers local hardware, abstracts system calls, and registers physical devices to the Connector event bus.
*   **Vision:** A universal runtime engine that can run on any consumer hardware, robotic controller, or VM node, providing immediate sensory connection to a centralized or local cognitive Brain core without modification to the core intelligence packages.

---

## 2. Responsibilities & Non-Responsibilities

### Runtime DOES:
1.  Automatically detect local operating systems and hardware configurations.
2.  Manage native OS system level permissions (camera, microphone, storage, and network).
3.  Register logical Bodies and Organs with the Connector registry.
4.  Bind hardware drivers to normalized sensory adapters.
5.  Maintain background daemon services and monitor processing resource footprint.
6.  Securely connect to the Brain's gateway server.

### Runtime NEVER DOES (Strict Prohibitions):
1.  **NO Perception:** The Runtime must never run object detection, face recognition, speech-to-text, or visual segmentation models.
2.  **NO Attention:** The Runtime must never prioritize sensory inputs or assign focus weights.
3.  **NO Memory:** The Runtime must never store cognitive state, episodic scenes, or historical semantic graphs.
4.  **NO Decision Making:** The Runtime must never select cognitive intents or choose action pathways.
5.  **NO Learning:** The Runtime must never update neural weights, heuristics, or policy tables.
6.  **NO Language Reasoning:** The Runtime must never format natural language responses or execute dialogue models.

---

## 3. Runtime Laws & Boundaries

### Law #001: Strict Layer Separation
The Runtime exists exclusively below the Connector layer. It must never import, compile, or execute code from the `systems/` or `brain/` directories.

### Law #002: Dynamic Hardware Registry
All hardware devices must be discovered dynamically at startup. Hardcoding device indexes, audio channels, or system paths in runtime binaries is strictly prohibited.

### Law #003: Graceful Device Degradation
If a physical sensor fails (e.g. camera unplugged), the Runtime must notify the Connector and transition to a degraded state. The Runtime must never crash because of hardware unavailability.

---

## 4. Security & Access Rules

### Permission Rules
*   **Explicit Consent:** The Runtime must check and request OS-level permissions before initializing any sensory adapter.
*   **Sandboxing:** Whenever supported by the host OS (e.g. Android, iOS, Docker), the Runtime must execute inside a sandboxed user space with zero root privileges.

### Communication Rules
*   **Encrypted Payloads:** All packets sent between Runtime and Connector must be encrypted using TLS 1.3 or AES-256-GCM.
*   **Dynamic Authentication:** Connection attempts must perform a cryptographic token handshake matching the Session ID schema.

---

## 5. Lifecycle & Failure Rules

### State Transitions
The Runtime lifecycle must progress strictly along defined state transitions (see `docs/Architecture.md` for SSoT definition).

### Failure Handling
*   **Fatal Errors:** In case of critical failures (e.g. kernel driver panic), the Runtime must log the error code matching `docs/Error_Model.md`, terminate all background threads, and exit.
*   **Recoverable Errors:** If an adapter fails to send data, the Runtime must attempt a restart up to 3 times before flagging the organ as offline.

---

### File: `docs\Security_Model.md`

# Runtime Security Model Specification
*Version 1.0 — SSoT Security Blueprint*

This document defines the protocols for identity verification, session encryption, cryptographic trust, and tamper detection in the Runtime execution space.

---

## 1. Authentication & Device Trust

*   **Handshake Protocol:** (SSoT Reference: `protocol/protocol_spec.md`).
    *   Authenticates using public/private key-pair exchanges based on the **Installation ID** and **Device ID** defined in `docs/identity_model.md`.
*   **Hardware Fingerprinting:** Device trust is established by hashing motherboard serial keys and compiling them into the persistent `Device ID` baseline. Any changes to CPU serials invalidate device trust, forcing re-registration.

---

## 2. Certificate Lifecycle & Key Rotation

*   **Symmetric Encryption:** Session packets are encrypted using AES-256-GCM.
*   **Key Rotation policy:** Symmetric session keys must be rotated automatically:
    *   Every **3,600 seconds (1 hour)** of active connection.
    *   Or if the network socket experiences a disconnect/reconnect loop.
*   **Certificate Life:** SSL/TLS private keys are stored in the platform KeyStore and expire after 90 days, requiring dynamic renew handshakes.

---

## 3. Secure Boot Trust & Tamper Detection

*   **Binary Audits:** During Stage 2 (Integrity Check) of the Boot Pipeline, local binary files are scanned against baseline SHA-256 signatures.
*   **Tamper Response:** If a file hash mismatch is detected, the Runtime transitions to a **FATAL** exit state, halts execution, and writes alert logs to the diagnostics folder (see `docs/Error_Model.md` for exit paths).
*   **Emergency Revoke:** The Brain Gateway can broadcast a revocation command containing the `Installation ID`. Upon parsing this command, the local Runtime must wipe configuration registers and immediately terminate the service.

---

### File: `docs\identity_model.md`

# Runtime Identity Model Specification (Universe #1 Brain Platform)
*Version 1.0 — July 2026*

This document is the Single Source of Truth (SSoT) for the identity modeling schema of the Universe #1 Runtime and its child components. 

---

## 1. Identity Hierarchy & Definitions

To support distributed configurations and ensure strict tracing of sensor inputs, every identity variable must follow the specifications below:

| ID Type | Scope | Lifespan | Generation Method | Example / Format |
| :--- | :--- | :--- | :--- | :--- |
| **Runtime ID** | Unique instance of the running daemon process | Single process runtime (regenerated on boot) | UUIDv4 (Random) | `rt_e8b93ac8-43d9-4b62...` |
| **Installation ID** | Unique installation of Runtime on a specific file system | Persistent (stored in local secure config) | Cryptographic signature of system install path + UUIDv4 | `inst_77c29a8e-281b...` |
| **Device ID** | Unique physical machine footprint | Persistent (immutable across OS reinstallations) | Hardware hash (SHA-256 of motherboard UUID + CPU serial) | `dev_8a7d3b2c1f9e8d...` |
| **Body ID** | Logical body representation registered with Connector | Persistent across connection restarts | Cryptographic signature generated by Connector on registration | `body_3c9d8e7f-a6b1...` |
| **Organ ID** | Logical organ node (e.g. Left Eye, Auditory canal) | Lifespan of the organ registration | Deterministic hash (SHA-256 of Device ID + Organ name) | `org_eye_left_a9b8...` |
| **Adapter ID** | Specific transduction adapter instance | Lifespan of the adapter thread | UUIDv4 | `ad_cam_usb_99e8...` |
| **Driver ID** | Hardcoded driver class identifier | Static code lifetime | Constant string matching the driver manifest namespace | `driver.windows.usb_webcam` |
| **Session ID** | Active connection session between Body and Brain | Single connection lifetime (invalidated on disconnect) | Generated by Brain gateway on successful handshake | `sess_44d9f2e3-0c1a...` |

---

## 2. ID Mapping & Resolution Flow

During the **Profile Resolution** stage of the Boot Pipeline, the identity variables are resolved in the following sequence:

```
[Hardware Scan]
       │
       ▼
Motherboard UUID + CPU Serial ➔ Resolve Device ID
       │
       ▼
Read Secure Config ➔ Load/Generate Installation ID
       │
       ▼
Process Boot ➔ Generate Runtime ID
       │
       ▼
Register with Connector ➔ Receive Body ID + Session ID
```

All log telemetry and sensory packets must attach the resolved **Session ID**, **Body ID**, and **Organ ID** in their headers to maintain strict source provenance.

---

### File: `docs\roadmap.md`

# Runtime Implementation Roadmap
*Version 1.0 — July 2026*

This document outlines the professional deployment and engineering roadmap for building the Runtime engine from these specifications.

---

## Phase 1: Folder Creation (Milestone 1)
*   **Duration:** 1 Week
*   **Objectives:** Initialize all workspace packages, create README layout files, and register mock hooks.
*   **Deliverable:** 100% compliance on folder audits (CVS Level 1).

## Phase 2: Documentation Audit (Milestone 2)
*   **Duration:** 1 Week
*   **Objectives:** Complete static checks of all markdown documents, configure SSoT referencing hooks, verify no circular import loops.
*   **Deliverable:** Frozen specification registries for all 24 modules (CVS Level 2-3).

## Phase 3: Core Runtime Engine (Milestone 3)
*   **Duration:** 3 Weeks
*   **Objectives:**
    1.  Implement the bootstrap routines and core lifecycle manager.
    2.  Write the configuration, logging, and local storage managers.
    3.  Build the plugin loader and dynamic DLL resolver.
*   **Deliverable:** Operational background daemon running mock ticks.

## Phase 4: Platform Integration (Milestone 4)
*   **Duration:** 4 Weeks
*   **Objectives:**
    1.  Implement platform abstraction layers (Windows setups, Linux systemd unit).
    2.  Build hardware capability scanners and permission check dialogs.
    3.  Develop Body registration and Secure WebSocket handshakes.
*   **Deliverable:** Live camera/mic sensory streams hook into the Connector Event Bus.

## Phase 5: Verification Suite (Milestone 5)
*   **Duration:** 2 Weeks
*   **Objectives:**
    1.  Write automated tests for levels 1 to 10.
    2.  Build the Master Verification Runner.
    3.  Implement crash injection simulation (watchdog recovery).
*   **Deliverable:** 100% pass on validation suite checks.

## Phase 6: Production Certification (Milestone 6)
*   **Duration:** 1 Week
*   **Objectives:** Perform 72-hour system soak tests, execute final security audits, and generate production build installers.
*   **Deliverable:** Gold Standard certified production release binaries.

---

### File: `protocol\protocol_spec.md`

# Runtime Communication Protocol Specification
*Version 1.0 — SSoT Protocol*

This document defines the transport schemas, token handshakes, and communication rules between the **Runtime**, **Connector**, and the **Brain**.

---

## 1. Registration Payload Schema
When a Body registers with the Connector, it sends the following JSON payload:
```json
{
  "type": "registration",
  "device_id": "dev_8a7d3b2c...",
  "installation_id": "inst_77c29a8e...",
  "runtime_id": "rt_e8b93ac8...",
  "body_type": "windows_laptop",
  "capabilities": {
    "has_camera": true,
    "has_mic": true,
    "has_touch": false,
    "has_gpu": true,
    "has_battery": true
  }
}
```

---

## 2. Heartbeat Tick Schema
Emitted by the Runtime every 1.2 seconds:
```json
{
  "type": "heartbeat",
  "session_id": "sess_44d9f2e3...",
  "runtime_id": "rt_e8b93ac8...",
  "timestamp": 1783582490.123,
  "cpu_usage_pct": 4.2,
  "ram_usage_mb": 82.5,
  "status": "NORMAL"
}
```

---

## 3. Sensory Frame Payload Envelope
Carries the normalized sensory stream data:
```json
{
  "type": "sense_payload",
  "session_id": "sess_44d9f2e3...",
  "organ_id": "org_eye_left_a9b8...",
  "sense_category": "Visual",
  "timestamp": 1783582490.456,
  "fidelity": {
    "confidence": 0.98,
    "quality": 0.95,
    "reliability": 0.99
  },
  "data": {
    "format": "jpeg",
    "bytes": "/9j/4AAQSkZJRgABAQEASABIAAD/2wBD..."
  }
}
```

---

## 4. Encryption & Handshake Process
1.  **Transport:** Secure WebSockets (`wss://`) utilizing TLS 1.3.
2.  **Handshake:** Runtime opens connection, exchanges RSA public keys, resolves symmetric session keys, and binds subsequent messages using AES-256-GCM.

---

## 15.2. Component Specifications

### File: `docs\specs\adapter_manager.md`

# Adapter Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Coordinates the binding of loaded drivers to normalized adapters.
*   **Scope:** Runs during Stage 11 of the Boot Pipeline.

## 2. Responsibilities
- Wraps raw driver interfaces inside standard sensory adapters.
- Enforces output metadata bounds (Fidelity contract).
- Decouples raw bytes from sensory categories.

## 3. Inputs & Outputs
*   **Inputs:** Driver instances and target organ profiles.
*   **Outputs:** Bound sensor/actuator adapters.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``bind_adapter(driver: DriverInstance, organ: OrganHandle) -> Adapter``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Driver Manager, Organ Manager.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Protected by local read/write lock.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Instantiated at boot after driver load; closed at shutdown.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Restarts adapter thread up to 3 times in case of stream errors.
*   **Verification:** Verify output payload structure maps to standard Sense model templates.

## 7. Future Extension & Notes
*   **Future Extension:** Support for custom user-defined adapters.

---

### File: `docs\specs\body_manager.md`

# Body Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Instantiates and registers the logical Body structure representing the device.
*   **Scope:** Runs during Stage 12 of the Boot Pipeline.

## 2. Responsibilities
- Creates the Body instance matching the resolved profile.
- Caches Body metadata.
- Exposes capabilities list to Connector.

## 3. Inputs & Outputs
*   **Inputs:** Device profile configuration parameters.
*   **Outputs:** Registered Body descriptor object.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``instantiate_body(profile: ProfileConfig) -> BodyInstance``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Body configuration files, profiles mapping specs.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Protected by single writer lock.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Created at boot, destroyed cleanly at shutdown.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Re-registers body configuration if Connector session times out.
*   **Verification:** Assert unique Body ID is generated and matching capabilities map matches profile.

## 7. Future Extension & Notes
*   **Future Extension:** Support for multi-device body arrays.

---

### File: `docs\specs\bootstrap.md`

# Runtime Bootstrap Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Coordinates the initialization of the Runtime daemon process on host devices.
*   **Scope:** Runs during first launch and power-on boot pipelines.

## 2. Responsibilities
- Executes binary integrity checks.
- Loads local configurations.
- Automatically detects operating systems and hardware targets.

## 3. Inputs & Outputs
*   **Inputs:** Command line startup arguments.
*   **Outputs:** Boolean status of initialization success.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``bootstrap_runtime(args: list) -> bool``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `OS filesystem libraries, config files.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Executed on main startup thread before concurrent loops start.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Launches on power on, terminates immediately after profile resolution.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Fails to FATAL exit if configuration parameters are corrupt.
*   **Verification:** CVS Level 1 Check: Verify exit code is 0 on valid config boot.

## 7. Future Extension & Notes
*   **Future Extension:** Future support for TPM/secure boot verification.

---

### File: `docs\specs\configuration.md`

# Configuration Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Parses and verifies configuration profiles.
*   **Scope:** Configuration loader.

## 2. Responsibilities
- Reads JSON/YAML configurations from local storage.
- Enforces default parameter fallbacks.
- Audits config validation constraints.

## 3. Inputs & Outputs
*   **Inputs:** Storage configuration file path.
*   **Outputs:** RuntimeConfig configuration dictionary.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``load_configuration(path: str) -> dict``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `YAML/JSON parsers.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Read-only access after initialization.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Boot pipeline loader.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Overwrites corrupt configuration files with standard system defaults.
*   **Verification:** Assert that configuration throws syntax error on invalid YAML files.

## 7. Future Extension & Notes
*   **Future Extension:** Dynamic runtime config hot-reloading.

---

### File: `docs\specs\crash_recovery.md`

# Crash Recovery Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Coordinates the recovery process in case of driver failures.
*   **Scope:** Watchdog helper.

## 2. Responsibilities
- Intercepts adapter and driver exception dumps.
- De-allocates corrupted thread variables.
- Re-instantiates driver nodes.

## 3. Inputs & Outputs
*   **Inputs:** Error code and driver ID.
*   **Outputs:** Boolean status of recovery success.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``recycle_driver(driver_id: str) -> bool``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Watchdog, Driver Manager.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Protected by global state transitions lock.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Active during running state.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Disables target organ if recovery attempts exceed 3 times.
*   **Verification:** Verify that simulated driver segmentation fault triggers restart.

## 7. Future Extension & Notes
*   **Future Extension:** Automated system service restart.

---

### File: `docs\specs\device_discovery.md`

# Device Discovery Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Queries host environment variables to resolve OS type and CPU footprint.
*   **Scope:** Runs during Stage 5 of the Boot Pipeline.

## 2. Responsibilities
- Identifies host OS (Windows, Linux, macOS, Android, etc.).
- Resolves core architectures (x86_64, Arm64).
- Determines CPU count and memory bounds.

## 3. Inputs & Outputs
*   **Inputs:** Native OS system variables.
*   **Outputs:** Device environment descriptor payload.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``detect_device_environment() -> DeviceDescriptor``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Native OS APIs (win32, sysctl, /proc).`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Thread-safe read-only system calls.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Runs once per boot cycle.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Falls back to default generic Linux profile if OS detection returns empty.
*   **Verification:** Unit test check to assert returned OS matches test runner environment.

## 7. Future Extension & Notes
*   **Future Extension:** Support for custom RTOS and embedded platforms.

---

### File: `docs\specs\diagnostics.md`

# Diagnostics Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Formats runtime logs and diagnostics reports.
*   **Scope:** Diagnostics utility.

## 2. Responsibilities
- Monitors system call metrics.
- Traces call stack in case of process exceptions.
- Compiles diagnostic payloads for local storage and telemetry.

## 3. Inputs & Outputs
*   **Inputs:** Exception traces and system stats.
*   **Outputs:** JSON diagnostics report file.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``compile_diagnostics_report() -> str``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `OS diagnostics utility, storage paths.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Thread-safe logging queues.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Instantiated at startup, writes files asynchronously.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Writes logs to fallback temporary directory if main storage path is full.
*   **Verification:** Test file creation under simulation of mock process crash.

## 7. Future Extension & Notes
*   **Future Extension:** Remote stack trace symbols parsing.

---

### File: `docs\specs\driver_manager.md`

# Driver Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Loads and coordinates native operating system drivers.
*   **Scope:** Runs during Stage 10 of the Boot Pipeline.

## 2. Responsibilities
- Matches discovered hardware IDs to driver binaries.
- Loads system DLL/shared libraries.
- Restricts direct driver access to decoupled managers.

## 3. Inputs & Outputs
*   **Inputs:** List of discovered hardware IDs.
*   **Outputs:** Loaded driver instance pointers.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``load_driver(hw_id: str) -> DriverInstance``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Native DLL loader, platform bindings.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Protected by platform process boundaries.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Loaded on hardware resolution, unloaded at process shutdown.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Graceful fallback to simulated driver if physical DLL fail to load.
*   **Verification:** Test DLL load failure fallback using mock corrupt driver binary path.

## 7. Future Extension & Notes
*   **Future Extension:** Support for proprietary third-party DLL drivers.

---

### File: `docs\specs\hardware_discovery.md`

# Hardware Discovery Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Performs system scans to detect active USB, PCI, and network sensors.
*   **Scope:** Runs during Stage 6 of the Boot Pipeline.

## 2. Responsibilities
- Scans local bus networks for active webcams and microphones.
- Queries virtual device lists.
- Emits alerts when new hardware is plugged or unplugged.

## 3. Inputs & Outputs
*   **Inputs:** USB/PCI descriptor registries.
*   **Outputs:** List of discovered hardware IDs.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``scan_hardware_bus() -> list``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `SetupAPI, udev system files, AVFoundation frameworks.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Protected by internal udev monitor threads.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Continuous background polling during running state.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Graceful degradation if USB scan times out; reuse previous scan cache.
*   **Verification:** Assert that mock USB device injection raises udev discovery events.

## 7. Future Extension & Notes
*   **Future Extension:** Support for hot-plugging Bluetooth microphones.

---

### File: `docs\specs\health_monitor.md`

# Health Monitor Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Verifies that local process constraints are not breached.
*   **Scope:** Continuous background monitoring daemon.

## 2. Responsibilities
- Runs heartbeat pings across active adapter threads.
- Audits process CPU/RAM footprint limits.
- Triggers recovery sequences when thresholds are breached.

## 3. Inputs & Outputs
*   **Inputs:** System metrics values.
*   **Outputs:** Health status evaluation (NORMAL, WARNING, DEGRADED).

## 4. Interfaces & Dependencies
*   **Interfaces:** ``check_health_limits() -> str``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Telemetry Manager, Error Model.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Protected by read/write locks.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Active during running state; runs every 2 seconds.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Triggers garbage collection and thread recycling on warning state.
*   **Verification:** Simulate process thread freeze to verify watchdog timeout triggers.

## 7. Future Extension & Notes
*   **Future Extension:** OS watchdog hardware timer integration.

---

### File: `docs\specs\installer.md`

# Installer Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Defines installation procedures and registry updates.
*   **Scope:** Setup wizard helper.

## 2. Responsibilities
- Writes binaries to program directories.
- Creates system background daemon nodes.
- Binds default profiles and configuration scripts.

## 3. Inputs & Outputs
*   **Inputs:** Destination installation path.
*   **Outputs:** Boolean status of installation success.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``install_runtime_service(path: str) -> bool``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Platform setup binaries.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Main-thread setup application.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Executes once during deployment.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Restores directory changes and removes service registries on failure.
*   **Verification:** Verify that installer writes matching directories and files.

## 7. Future Extension & Notes
*   **Future Extension:** One-click updates web installer.

---

### File: `docs\specs\logging.md`

# Logging Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Writes stdout/stderr logs to disk.
*   **Scope:** Utility logger.

## 2. Responsibilities
- Manages log file directories.
- Enforces file size limits and rolls log files (max 10MB).
- Strips sensitive identifiers to respect privacy.

## 3. Inputs & Outputs
*   **Inputs:** Log entries and severity levels.
*   **Outputs:** Status status of file write.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``log_message(level: str, msg: str) -> void``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Storage Manager.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Thread-safe logging queues.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Active from bootstrap to shutdown.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Outputs logs directly to stderr if file system becomes unavailable.
*   **Verification:** Assert that files are rolled and zipped when exceeding size limit.

## 7. Future Extension & Notes
*   **Future Extension:** Encrypted secure log writes.

---

### File: `docs\specs\network_manager.md`

# Network Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Manages communication connections to the Gateway server.
*   **Scope:** Lifecycle helper for connection loops.

## 2. Responsibilities
- Establishes secure WebSocket client connections.
- Handles keep-alive pings and detects network loss.
- Manages reconnect back-off timers.

## 3. Inputs & Outputs
*   **Inputs:** Configuration socket URL.
*   **Outputs:** Active network socket handle.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``connect_socket(url: str) -> SocketHandle``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Protocol Specification, local socket libraries.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Protected by socket lock; write queues are thread-safe.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Started after bootstrap, terminated at shutdown.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Triggers exponential retry back-off loop on socket drop.
*   **Verification:** Test mock network disconnects to ensure recovery timer increments.

## 7. Future Extension & Notes
*   **Future Extension:** Automatic network interface switching (Wifi ➔ Ethernet).

---

### File: `docs\specs\organ_manager.md`

# Organ Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Coordinates the life and registration status of local sensory organs.
*   **Scope:** Runs during Stage 13 of the Boot Pipeline.

## 2. Responsibilities
- Discovers available organs from capabilities mapping.
- Registers Eye, Ear, and Hand organs with the Body manager.
- Tracks live/offline status of organs.

## 3. Inputs & Outputs
*   **Inputs:** List of discovered capabilities.
*   **Outputs:** List of registered organ handles.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``register_organs(caps: list) -> list``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Body Manager, udev discovery logs.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Synchronized via OrganRegistry thread lock.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Lifecycle bounds match the host Body lifecycle.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Transitions failing organs to Offline without stopping other active organs.
*   **Verification:** Verify that disconnect of camera transitions Eye organ to Offline state.

## 7. Future Extension & Notes
*   **Future Extension:** Dynamic hot-plugging of virtual organs.

---

### File: `docs\specs\permission_manager.md`

# Permission Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Checks and requests OS privacy permissions.
*   **Scope:** Runs during Stage 9 of the Boot Pipeline.

## 2. Responsibilities
- Audits access tokens for Camera and Mic.
- Prompts system permission dialogs if tokens are missing.
- Enforces zero-trust permissions safety.

## 3. Inputs & Outputs
*   **Inputs:** List of required permissions.
*   **Outputs:** Boolean status of permissions authorization.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``request_privacy_tokens(perms: list) -> bool``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `OS Security API (win32, macOS TCC, Android manifest).`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Read-only access, main-thread dialog prompt.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Checked once during bootstrap, monitored dynamically during runtime.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Transitions target adapters to Offline state if permission is denied.
*   **Verification:** Verify that denial of mic permission safely bypasses Ear initialization.

## 7. Future Extension & Notes
*   **Future Extension:** Biometric validation check integration.

---

### File: `docs\specs\plugin_manager.md`

# Plugin Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Loads dynamic adapter and driver plugin modules at runtime.
*   **Scope:** Core plugin loader.

## 2. Responsibilities
- Scans plugin folders for dynamically linked libraries.
- Validates interface version signatures.
- Registers dynamic entry points.

## 3. Inputs & Outputs
*   **Inputs:** Plugin library path.
*   **Outputs:** Registered class reference.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``load_plugin(path: str) -> type``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `OS library loaders, configuration managers.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Protected by process locks.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Boot pipeline initialization.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Disables plugin and throws error if library version matches deprecated matrix.
*   **Verification:** Verify that missing export symbols trigger error on dynamic library load.

## 7. Future Extension & Notes
*   **Future Extension:** Remote plugin downloading and runtime installation.

---

### File: `docs\specs\process_manager.md`

# Process Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Manages execution priorities and process boundaries.
*   **Scope:** Core helper.

## 2. Responsibilities
- Sets CPU affinity parameters.
- Adjusts priority class settings (High / Real-time).
- Enforces process separation between Runtime and Brain.

## 3. Inputs & Outputs
*   **Inputs:** Priority target class.
*   **Outputs:** Boolean status of OS settings change.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``set_process_priority(priority: str) -> bool``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Native OS system calls.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Main thread execution.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Active during running state.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Resets priority to NORMAL if system returns CPU throttling limits.
*   **Verification:** Assert process CPU affinity maps to correct processor cores.

## 7. Future Extension & Notes
*   **Future Extension:** Dynamic task scheduling based on resource backpressure.

---

### File: `docs\specs\protocol.md`

# Protocol Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Governs the communication formatting rules.
*   **Scope:** Protocol helper.

## 2. Responsibilities
- Serializes telemetry values into network payloads.
- Deserializes command inputs into ActionRequests.
- Validates checksum hashes.

## 3. Inputs & Outputs
*   **Inputs:** Raw data objects.
*   **Outputs:** Encrypted byte buffers.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``serialize_payload(data: dict) -> bytes``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Security Manager, network sockets.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Fully thread-safe stateless calls.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Active during network socket lifespan.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Drops corrupt or malformed inputs without processing.
*   **Verification:** Ensure checksum mismatches reject packet serialization.

## 7. Future Extension & Notes
*   **Future Extension:** High-efficiency protobuf binary mapping.

---

### File: `docs\specs\runtime_service.md`

# Runtime Service Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Controls the background daemon service process lifecycle.
*   **Scope:** Main execution service.

## 2. Responsibilities
- Registers with OS service managers.
- Listens to system power-state updates.
- Implements the main system daemon loop.

## 3. Inputs & Outputs
*   **Inputs:** OS service signal inputs.
*   **Outputs:** Exit status code.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``run_service_loop() -> int``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Core bootstrap, platform service unit.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Main thread execution.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Active during system boot target, runs continuously.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Auto-restarts process via systemd/Windows service registry config.
*   **Verification:** Verify daemon starts automatically on mock system boot.

## 7. Future Extension & Notes
*   **Future Extension:** Multi-instance daemon execution nodes.

---

### File: `docs\specs\security_manager.md`

# Security Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Encrypts all network transport payloads.
*   **Scope:** Transport level wrapper.

## 2. Responsibilities
- Implements AES-256-GCM and TLS 1.3 encryption.
- Validates server credentials and certificates.
- Signs outgoing payload hashes with the Installation ID.

## 3. Inputs & Outputs
*   **Inputs:** Raw payload buffers.
*   **Outputs:** Encrypted byte packets.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``encrypt_packet(data: bytes) -> bytes``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Cryptography libraries, Local secure KeyStore.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Fully thread-safe stateless encryption calls.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Active during network socket lifespan.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Aborts connection immediately if certificate validation fails.
*   **Verification:** Ensure that altered payload hashes trigger signature mismatch rejection.

## 7. Future Extension & Notes
*   **Future Extension:** TPM/HSM hardware key storage support.

---

### File: `docs\specs\storage.md`

# Storage Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Coordinates reading/writing local configurations and calibrations.
*   **Scope:** Local storage manager.

## 2. Responsibilities
- Encapsulates disk reads/writes.
- Creates directory paths.
- Enforces file permission checks.

## 3. Inputs & Outputs
*   **Inputs:** File names and binary/string contents.
*   **Outputs:** Success status code.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``save_secure_data(filename: str, data: bytes) -> bool``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `OS filesystem libraries.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Protected by file writer lock.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Available across all states.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Redirects writes to temporary directories if main drive returns DiskFull.
*   **Verification:** Assert write access fails on read-only folders.

## 7. Future Extension & Notes
*   **Future Extension:** Secure encrypted flash memory writes.

---

### File: `docs\specs\telemetry.md`

# Telemetry Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Gathers and transmits CPU/RAM metrics to the diagnostics server.
*   **Scope:** Runtime analytics helper.

## 2. Responsibilities
- Resolves process RSS memory and CPU usage.
- Encapsulates metrics in JSON telemetry packets.
- Dispatches metrics to the network broker.

## 3. Inputs & Outputs
*   **Inputs:** Process resources telemetry values.
*   **Outputs:** Telemetry packets broadcasted over WebSockets.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``dispatch_telemetry(payload: dict) -> void``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Network Manager, psutil libraries.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Thread-safe telemetry queue locks.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Continuous tick loop execution.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Drops metrics telemetry if network backlog exceeds limits.
*   **Verification:** Assert that memory usage returned is within 5% accuracy of OS reports.

## 7. Future Extension & Notes
*   **Future Extension:** Distributed network node tracing aggregation.

---

### File: `docs\specs\update_manager.md`

# Update Manager Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Manages Runtime binary updates.
*   **Scope:** Out-of-band utility.

## 2. Responsibilities
- Periodically checks remote release repositories.
- Downloads signed installation binaries.
- Verifies package signature hashes.

## 3. Inputs & Outputs
*   **Inputs:** Release repository URL.
*   **Outputs:** Boolean status of update download.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``check_and_download_update() -> bool``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Network Manager, Security Manager.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Asynchronous background download worker.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Idle during streaming, active during maintenance windows.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Rolls back to previous binary backup if installation script fails.
*   **Verification:** Assert update is aborted if signature hash does not match server manifest.

## 7. Future Extension & Notes
*   **Future Extension:** Delta update patching.

---

### File: `docs\specs\verification.md`

# Verification Module Specification
*Version 1.0 — SSoT Specification*

## 1. Purpose & Scope
*   **Purpose:** Handles execution compliance tests on local modules.
*   **Scope:** Local testing manager.

## 2. Responsibilities
- Runs baseline validation tests during startup.
- Validates import boundaries and SSoT constraints.
- Formats compliance metrics.

## 3. Inputs & Outputs
*   **Inputs:** Test modules registry.
*   **Outputs:** Test results summary.

## 4. Interfaces & Dependencies
*   **Interfaces:** ``run_local_compliance_check() -> dict``
*   **Dependencies:** Reference to `docs/Compatibility_Matrix.md` and `Verification framework folders.`.

## 5. Thread Safety & Lifecycle
*   **Thread Safety:** Isolated thread pool execution.
*   **Lifecycle:** Reference to `docs/Architecture.md` (19-stage Boot Pipeline) and Runs during startup and testing runs.

## 6. Failure Recovery & Verification
*   **Failure Recovery:** Handles error codes mapped in `docs/Error_Model.md`; Logs warnings in diagnostics if non-critical validation checks fail.
*   **Verification:** Verify runner can detect mock circular dependency imports.

## 7. Future Extension & Notes
*   **Future Extension:** Cloud compliance reports syncing.

---

## 15.3. Platform Implementations

### File: `platform\android.md`

# Android Platform Integration Specification (Runtime)
*Version 1.0 — July 2026*

This specification defines the native boot paths, background service registrations, security parameters, and limits of the Runtime engine on Android devices.

---

## 1. Boot Process & Background Service

*   **Service Engine:** The Runtime registers as an Android Foreground Service (`UniverseRuntimeService`) executing with a persistent status notification to prevent system eviction.
*   **Startup Configuration:** Uses a `BroadcastReceiver` listening to `ACTION_BOOT_COMPLETED` to trigger automatic startup upon boot.

---

## 2. Permissions & Security Model

*   **Process Privileges:** Runs within the standard app sandbox using the `uid` allocated during installation.
*   **OS Permissions Mapping:**
    *   *Camera:* Request `android.permission.CAMERA` in runtime.
    *   *Microphone:* Request `android.permission.RECORD_AUDIO`.
    *   *Storage:* Uses scoped storage under `Android/data/com.universe.runtime/files`.

---

## 3. Runtime Lifecycle & Updates

*   **Boot Pipeline Integration:** (SSoT Reference: `docs/Architecture.md`).
    *   *Stage 5 (OS Detection):* Reads `android.os.Build.VERSION.SDK_INT` returning `Android_OS`.
    *   *Stage 10 (Driver Discovery):* Resolves cameras and sound recorders using Android NDK media libraries.
*   **System Updates:** Distributed via APK packages. The update manager downloads the package, prompts the user or queries MDM services for install permissions, and triggers the package installer.

---

## 4. Platform Limitations & Security Checks
*   **Battery Saver Limits:** Android puts background tasks to sleep during DOZE mode. The Runtime foreground service uses wake locks (`PowerManager.WakeLock`) during critical cycles to maintain sensor stream integrity.
*   **Security Check:** Private keys are stored securely inside the Android KeyStore provider.

---

### File: `platform\docker.md`

# Docker Platform Integration Specification (Runtime)
*Version 1.0 — July 2026*

This specification defines the native boot paths, background service registrations, security parameters, and limits of the Runtime engine inside a Docker container.

---

## 1. Boot Process & Background Service

*   **Service Engine:** The Runtime runs as the entry point process (`PID 1`) of a container.
*   **Startup Configuration:** Managed via `docker-compose.yml` with `restart: unless-stopped` flags.
*   **Compose Configuration:**
    ```yaml
    version: '3.8'
    services:
      universe-runtime:
        image: universe/runtime:latest
        restart: unless-stopped
        devices:
          - "/dev/video0:/dev/video0"
          - "/dev/snd:/dev/snd"
    ```

---

## 2. Permissions & Security Model

*   **Process Privileges:** Runs as non-root user `runtimeuser` inside the container namespace, but requires specific Linux capabilities (`CAP_SYS_RAWIO`, `CAP_AUDIT_WRITE`) mapped at container boot.
*   **OS Permissions Mapping:**
    *   *Devices Pass-Through:* Hardware devices are passed dynamically to the container via `--device` flags.
    *   *Storage:* Configurations are mounted using read-only volume structures.

---

## 3. Runtime Lifecycle & Updates

*   **Boot Pipeline Integration:** (SSoT Reference: `docs/Architecture.md`).
    *   *Stage 5 (OS Detection):* Detects the presence of `.dockerenv` file, returning `Docker_Container_Linux`.
    *   *Stage 10 (Driver Discovery):* Resolves mounted device paths inside `/dev/`.
*   **System Updates:** Triggered by pulling updated image tags and restarting the container lifecycle.

---

## 4. Platform Limitations & Security Checks
*   **Device Hotplug Limits:** Docker does not dynamically map hot-plugged USB devices inside running containers unless specific udev synchronization volume mounts are configured.
*   **Security Check:** Environment variables passing sensitive certificates are masked in container logs.

---

### File: `platform\ios.md`

# iOS Platform Integration Specification (Runtime)
*Version 1.0 — July 2026*

This specification defines the native boot paths, background service registrations, security parameters, and limits of the Runtime engine on Apple iOS.

---

## 1. Boot Process & Background Service

*   **Service Engine:** iOS does not support background daemon services. The Runtime runs as a thread inside the main Universe iOS App wrapper.
*   **Background Configuration:** Utilizes `Background Tasks` framework and registers for audio/VOIP background execution entitlements to prevent suspension.

---

## 2. Permissions & Security Model

*   **Process Privileges:** Strictly sandboxed with zero host privileges.
*   **OS Permissions Mapping:**
    *   *Camera/Mic:* Requests iOS AVFoundation access. Permissions must be declared in `Info.plist` with description strings (`NSCameraUsageDescription`, `NSMicrophoneUsageDescription`).
    *   *Storage:* Limited to the App's local Documents directory container.

---

## 3. Runtime Lifecycle & Updates

*   **Boot Pipeline Integration:** (SSoT Reference: `docs/Architecture.md`).
    *   *Stage 5 (OS Detection):* Reads `UIDevice` properties returning `iOS`.
    *   *Stage 10 (Driver Discovery):* Binds to AVFoundation API.
*   **System Updates:** Managed exclusively through Apple TestFlight or App Store application updates. No out-of-band binary updates are permitted within the sandbox.

---

## 4. Platform Limitations & Security Checks
*   **Background Suspension:** iOS aggressively suspends applications in the background. The Runtime must limit operations to audio/VOIP calls or geofencing telemetry updates when in the background.
*   **Security Check:** Cryptographic keys are saved in the iOS Keychain.

---

### File: `platform\linux.md`

# Linux Platform Integration Specification (Runtime)
*Version 1.0 — July 2026*

This specification defines the native boot paths, background service registrations, security parameters, and limits of the Runtime engine on Linux operating systems.

---

## 1. Boot Process & Background Service

*   **Service Engine:** Registered as a systemd service unit (`universe-runtime.service`) under `/etc/systemd/system/`.
*   **Startup Configuration:** Enabled using systemctl for automatic startup during the multi-user boot targets.
*   **Command Line Trigger:**
    ```bash
    sudo systemctl enable universe-runtime
    sudo systemctl start universe-runtime
    ```

---

## 2. Permissions & Security Model

*   **Process Privileges:** Executed under the user group account `universeruntime`.
*   **OS Permissions Mapping:**
    *   *Senses Hardware Access:* Added to the `video` and `audio` groups to read `/dev/video*` and `/dev/snd/*` device pathways without root permissions.
    *   *Storage:* Restricting read/write targets to `/var/lib/universe-runtime/` and configurations to `/etc/universe-runtime/`.

---

## 3. Runtime Lifecycle & Updates

*   **Boot Pipeline Integration:** (SSoT Reference: `docs/Architecture.md`).
    *   *Stage 5 (OS Detection):* Reads `/etc/os-release` parsing OS details (Ubuntu, Debian, Fedora, Arch).
    *   *Stage 10 (Driver Discovery):* Resolves driver devices using `udev` rules and `sysfs` parameters.
*   **System Updates:** Managed via standard deb/rpm package manager repositories. The update agent triggers `apt-get install` or equivalent silent scripts to overwrite bin folders.

---

## 4. Platform Limitations & Security Checks
*   **Hardware Locks:** Multiple processes cannot access `/dev/video0` concurrently. The Runtime locks file descriptors to prevent camera frame capture collisions with other processes.
*   **Security Check:** Cryptographic certificate key files are owned exclusively by `universeruntime:universeruntime` with `600` file permission masks.

---

### File: `platform\macos.md`

# macOS Platform Integration Specification (Runtime)
*Version 1.0 — July 2026*

This specification defines the native boot paths, background service registrations, security parameters, and limits of the Runtime engine on Apple macOS.

---

## 1. Boot Process & Background Service

*   **Service Engine:** Managed as a macOS launchd daemon service.
*   **Startup Configuration:** Placed in `/Library/LaunchDaemons/com.universe.runtime.plist` with `RunAtLoad` set to `true`.
*   **Command Line Trigger:**
    ```bash
    sudo launchctl load -w /Library/LaunchDaemons/com.universe.runtime.plist
    ```

---

## 2. Permissions & Security Model

*   **Process Privileges:** Runs as daemon process.
*   **OS Permissions Mapping:**
    *   *Camera/Mic:* macOS TCC (Transparency, Consent, and Control) governs this. The Runtime triggers AVFoundation prompts.
    *   *Storage:* Restricting read/write sandbox to `/Library/Application Support/Universe/Runtime/`.

---

## 3. Runtime Lifecycle & Updates

*   **Boot Pipeline Integration:** (SSoT Reference: `docs/Architecture.md`).
    *   *Stage 5 (OS Detection):* Reads `sysctl` returning OS details (macOS Darwin, architecture x86_64 or arm64).
    *   *Stage 10 (Driver Discovery):* Resolves cameras and microphone nodes using the core AVFoundation system frameworks.
*   **System Updates:** Distributed using pkg packages. The update service extracts the signed package, launches the silent package installer, and restarts the launchd plist.

---

## 4. Platform Limitations & Security Checks
*   **Sandbox Policies:** App Sandbox restrictions block direct network socket listeners unless explicit entitlements (`com.apple.security.network.client`) are signed into the app manifest plist.
*   **Security Check:** Cryptographic certificate private keys are saved inside the system-wide Apple Keychain.

---

### File: `platform\ros.md`

# ROS Platform Integration Specification (Runtime)
*Version 1.0 — July 2026*

This specification defines the native boot paths, background service registrations, security parameters, and limits of the Runtime engine when operating as a Robot Operating System (ROS / ROS2) node.

---

## 1. Boot Process & Background Service

*   **Service Engine:** The Runtime registers as a native ROS node (`/universe_runtime_node`) inside the robot workspace.
*   **Startup Configuration:** Managed via ROS Launch scripts (`launch.py`) or systemd wrappers starting the ROS workspace.
*   **Command Line Trigger:**
    ```bash
    ros2 launch universe_runtime_node runtime_launch.py
    ```

---

## 2. Permissions & Security Model

*   **Process Privileges:** Runs as the robotic controller user (`rosuser`).
*   **OS Permissions Mapping:**
    *   *Sensors Access:* Subscribes directly to standard ROS topics:
        *   Camera ➔ `/camera/image_raw` (`sensor_msgs/Image`)
        *   Lidar ➔ `/scan` (`sensor_msgs/LaserScan`)
        *   IMU ➔ `/imu/data` (`sensor_msgs/Imu`)
    *   *Actuators Access:* Publishes to command velocity topic `/cmd_vel` (`geometry_msgs/Twist`).

---

## 3. Runtime Lifecycle & Updates

*   **Boot Pipeline Integration:** (SSoT Reference: `docs/Architecture.md`).
    *   *Stage 5 (OS Detection):* Reads ROS/ROS2 environment variables returning `ROS_OS`.
    *   *Stage 10 (Driver Discovery):* Scans active ROS topic registries for compatible sensor messages.
*   **System Updates:** Deployed using colcon build systems or package manager repos (`apt install ros-humble-universe-runtime`).

---

## 4. Platform Limitations & Security Checks
*   **Topic Bandwidth:** High resolution stereoscopic frames over ROS can cause network congestion. The Runtime downsamples frames before sending them to the Connector.
*   **Security Check:** ROS2 DDS security certificates must be present in the node's environment keys.

---

### File: `platform\windows.md`

# Windows Platform Integration Specification (Runtime)
*Version 1.0 — July 2026*

This specification defines the native boot paths, background service registrations, security parameters, and limits of the Runtime engine on Windows operating systems.

---

## 1. Boot Process & Background Service

*   **Service Engine:** The Runtime registers as a native Windows Service Daemon (`UniverseRuntimeService`) executing the background daemon executable.
*   **Startup Configuration:** Service is registered with the `ServiceControlManager` under `Automatic` boot startup.
*   **Command Line Trigger:**
    ```cmd
    sc create UniverseRuntimeService binPath= "C:\Program Files\Universe\Runtime\bin\runtime_daemon.exe" start= auto
    ```

---

## 2. Permissions & Security Model

*   **Process Privileges:** Runs under the restricted virtual account `NT AUTHORITY\LocalService` to prevent write access to host directory systems.
*   **OS Permissions Mapping:**
    *   *Camera/Mic:* Granted via the Windows Privacy settings panels. The Runtime queries the media foundation interfaces (`IMFMediaSource`) to verify access tokens. If missing, throws `ERR_RT_001`.
    *   *Disk Access:* Restricting read/write directories to `%PROGRAMDATA%\Universe\Runtime\` and `%APPDATA%\Universe\Runtime\`.

---

## 3. Runtime Lifecycle & Updates

*   **Boot Pipeline Integration:** (SSoT Reference: `docs/Architecture.md`).
    *   *Stage 5 (OS Detection):* Queries `GetVersionEx` API returning `Windows_NT_10.0` or higher.
    *   *Stage 10 (Driver Discovery):* Resolves devices using Windows SetupAPI (`sys` and `dll` configurations).
*   **System Updates:** Executed via an out-of-band MSI installer executable wrapper. The updater pulls signed MSI files, suspends the `UniverseRuntimeService` service, runs quiet installations, and restarts the service.

---

## 4. Platform Limitations & Security Checks
*   **Session Isolation:** Windows isolates service processes inside Session 0. The Runtime cannot directly launch user interface elements or capture user screens unless explicit interactive logon permission is checked in service properties.
*   **Security Check:** Cryptographic certificates are loaded from the Windows Certificate Store (`MY` certificate registry).

---

## 15.4. Predefined Profiles

### File: `profiles\android_phone.md`

# Android Phone Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for Android smartphone devices.

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Android smartphones (API level 30+).
*   **Available Organs:** Eye (Front/Back cameras), Ear (Dual Mic), Mouth (Internal Speaker), Hand (Screen Touch Input), Position (GPS), Motion (IMU/Gyro).
*   **Available Drivers:** `android.camera2`, `android.audio_record`, `android.touch_input`, `android.location_services`, `android.sensor_manager`.
*   **Supported Capabilities:**
    *   `has_camera`: True
    *   `has_mic`: True
    *   `has_touch`: True (Touch screen coordinate grids)
    *   `has_gpu`: True (Mobile GPU / OpenCL fallback)
    *   `has_battery`: True (Tightly monitored battery level)

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 2 cores (utilizing little cores to preserve battery).
*   **Memory Footprint Target:** ≤ 120 MB RAM.
*   **Hard RAM Limit:** 250 MB RAM.
*   **Telemetry Rate (Ticks):** 0.5 Hz (Power-saving mode: ticks every 2 seconds).

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Launches as persistent foreground service, requests permission dialog, boots geolocation listener, registers phone body.
*   **Shutdown Action:** Stops WakeLocks, releases camera hardware, disables location updates.

---

### File: `profiles\android_tablet.md`

# Android Tablet Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for Android tablet devices.

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Android Tablet hardware (screen size ≥ 8 inches).
*   **Available Organs:** Eye (Front/Back cameras), Ear (Built-in mic), Mouth (Built-in Speaker), Hand (Touch Screen), Position (GPS), Motion (IMU).
*   **Available Drivers:** `android.camera2`, `android.audio_record`, `android.touch_input`, `android.location_services`.
*   **Supported Capabilities:**
    *   `has_camera`: True
    *   `has_mic`: True
    *   `has_touch`: True
    *   `has_gpu`: True
    *   `has_battery`: True

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 3 cores.
*   **Memory Footprint Target:** ≤ 150 MB RAM.
*   **Hard RAM Limit:** 300 MB RAM.
*   **Telemetry Rate (Ticks):** 1.0 Hz.

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Initializes screen coordinate maps, sets high-resolution camera streaming target, registers tablet body.
*   **Shutdown Action:** Releases media resources, disconnects socket streams.

---

### File: `profiles\cloud_vm.md`

# Cloud VM Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for Virtual Machines hosted in cloud environments (AWS, GCP, Azure, etc.).

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Linux VMs with virtualized CPU/RAM allocations.
*   **Available Organs:** Eye (Mock visual frame / IP stream), Ear (IP audio stream), Mouth (Null output / RTP stream).
*   **Available Drivers:** `network.rtsp_camera`, `network.rtp_audio`.
*   **Supported Capabilities:**
    *   `has_camera`: True (Remote streams)
    *   `has_mic`: True
    *   `has_touch`: False
    *   `has_gpu`: True (If GPU instance is allocated, e.g. AWS g4dn)
    *   `has_battery`: False

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 4 cores.
*   **Memory Footprint Target:** ≤ 150 MB RAM.
*   **Hard RAM Limit:** 300 MB RAM.
*   **Telemetry Rate (Ticks):** 1.5 Hz.

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Tests local network loopback, resolves remote IP stream targets, registers Cloud VM body.
*   **Shutdown Action:** Safely terminates RTP socket bounds, writes session records to local storage.

---

### File: `profiles\docker.md`

# Docker Container Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for containerized Runtime installations.

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Linux containers running on Docker Engine.
*   **Available Organs:** Eye (Virtual camera device / Video file), Ear (Virtual audio input / audio file), Mouth (Null output / Network stream).
*   **Available Drivers:** `linux.v4l2_camera`, `linux.alsa_audio`.
*   **Supported Capabilities:**
    *   `has_camera`: True (Requires explicit Docker device mapping)
    *   `has_mic`: True
    *   `has_touch`: False
    *   `has_gpu`: True (Requires nvidia-container-toolkit mapping)
    *   `has_battery`: False

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 2 cores (constrained by container runtime variables).
*   **Memory Footprint Target:** ≤ 60 MB RAM.
*   **Hard RAM Limit:** 120 MB RAM.
*   **Telemetry Rate (Ticks):** 1.2 Hz.

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Reads container environment flags, checks mounted `/dev` volumes, registers Docker body.
*   **Shutdown Action:** Gracefully closes open virtual pipelines, flushes standard output logs.

---

### File: `profiles\drone.md`

# Drone Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for unmanned aerial vehicles (UAVs / Drones).

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Quadcopters and multi-rotor flight controllers (Pixhawk, Betaflight ROS node).
*   **Available Organs:** Eye (Gimbal Camera), Ear (None - noise level is too high for microphones), Mouth (Audio alarm buzzer), Position (GPS), Motion (FCU IMU tracking).
*   **Available Drivers:** `ros.camera_topic`, `ros.gps_topic`, `ros.imu_fcu_driver`.
*   **Supported Capabilities:**
    *   `has_camera`: True
    *   `has_mic`: False (Acoustically bypassed)
    *   `has_touch`: False
    *   `has_gpu`: True (Board edge AI processing)
    *   `has_battery`: True (Critical battery cell voltage checks)

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 2 cores (power-budget constrained).
*   **Memory Footprint Target:** ≤ 100 MB RAM.
*   **Hard RAM Limit:** 200 MB RAM.
*   **Telemetry Rate (Ticks):** 4.0 Hz.

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Connects to flight controller serial port (Mavlink node), reads GPS coordinates, verifies connection, registers drone body.
*   **Shutdown Action:** Initiates auto-return-to-home or hover land protocols if the Brain connection drops permanently, closes serial connections.

---

### File: `profiles\gaming_laptop.md`

# Gaming Laptop Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for high-performance Windows/Linux Gaming Laptop devices.

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** High-performance notebooks with dedicated GPUs.
*   **Available Organs:** Eye (Webcam), Ear (Stereo Mic Array), Mouth (Stereo Speakers), Hand (Keyboard/Mouse hooks).
*   **Available Drivers:** `windows.usb_camera`, `linux.v4l2_camera`, `windows.pyaudio_mic`, `windows.win32_keyboard`, `windows.win32_mouse`.
*   **Supported Capabilities:**
    *   `has_camera`: True
    *   `has_mic`: True
    *   `has_touch`: False
    *   `has_gpu`: True (Dedicated GPU acceleration: Nvidia CUDA/DirectX12)
    *   `has_battery`: True

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 4 logical cores.
*   **Memory Footprint Target:** ≤ 250 MB RAM.
*   **Hard RAM Limit:** 500 MB RAM.
*   **Telemetry Rate (Ticks):** 2.0 Hz.

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Locks GPU memory handles, maps CUDA core threads, checks display refresh rate (e.g. 144Hz+), and registers Body.
*   **Shutdown Action:** Releases GPU execution contexts, flushes frame buffers, terminates threads.

---

### File: `profiles\jetson.md`

# Jetson Edge AI Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for Nvidia Jetson family modules (Nano, TX2, Xavier, Orin) running edge-transduction loops.

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Nvidia Jetson boards running Linux.
*   **Available Organs:** Eye (Main MIPI CSI camera or USB camera), Ear (Mic input), Mouth (Built-in Audio jack).
*   **Available Drivers:** `linux.mipi_csi_camera`, `linux.v4l2_camera`, `linux.alsa_audio`.
*   **Supported Capabilities:**
    *   `has_camera`: True
    *   `has_mic`: True
    *   `has_touch`: False
    *   `has_gpu`: True (Dedicated hardware acceleration: NVMM & CUDA channels active)
    *   `has_battery`: False (Usually wall-powered or static battery bank)

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 4 cores.
*   **Memory Footprint Target:** ≤ 400 MB RAM (Shared unified memory with GPU).
*   **Hard RAM Limit:** 800 MB RAM.
*   **Telemetry Rate (Ticks):** 2.5 Hz.

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Initializes Nvidia GStreamer pipeline for MIPI CSI capture, validates CUDA context libraries, registers Jetson body.
*   **Shutdown Action:** De-allocates GPU memory structures, halts GStreamer video captures.

---

### File: `profiles\mini_pc.md`

# Mini PC Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for small form-factor Mini PCs (e.g. Intel NUC, Gigabyte Brix) running Linux or Windows.

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Headless or stationary mini PC boxes.
*   **Available Organs:** Eye (USB camera or RTSP stream), Ear (USB mic or network stream), Mouth (Aux/Bluetooth Speaker).
*   **Available Drivers:** `linux.v4l2_camera`, `linux.alsa_audio`, `windows.usb_camera`.
*   **Supported Capabilities:**
    *   `has_camera`: True (Often via RTSP or USB)
    *   `has_mic`: True
    *   `has_touch`: False
    *   `has_gpu`: False (Default to CPU execution)
    *   `has_battery`: False (Static power supply)

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 2 cores.
*   **Memory Footprint Target:** ≤ 80 MB RAM.
*   **Hard RAM Limit:** 150 MB RAM.
*   **Telemetry Rate (Ticks):** 1.0 Hz.

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Initializes static Ethernet socket handles, checks RTSP stream availability, registers headless body.
*   **Shutdown Action:** Closes socket connections, shuts down audio feeds.

---

### File: `profiles\raspberry_pi.md`

# Raspberry Pi Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for Raspberry Pi modules (Pi 4, Pi 5) running lightweight embedded Linux.

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Raspberry Pi Arm single-board computers.
*   **Available Organs:** Eye (Pi Camera module or USB camera), Ear (USB Microphone), Mouth (Audio Jack / PWM Buzzer).
*   **Available Drivers:** `linux.libcamera`, `linux.v4l2_camera`, `linux.alsa_audio`.
*   **Supported Capabilities:**
    *   `has_camera`: True
    *   `has_mic`: True
    *   `has_touch`: False
    *   `has_gpu`: False (Bypassed due to driver performance limits)
    *   `has_battery`: False

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 2 cores (Arm Cortex cores).
*   **Memory Footprint Target:** ≤ 50 MB RAM.
*   **Hard RAM Limit:** 100 MB RAM.
*   **Telemetry Rate (Ticks):** 1.0 Hz.

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Tests libcamera interface connection, verifies USB sound card settings, registers Pi body.
*   **Shutdown Action:** Releases libcamera resources, flushes local log buffers.

---

### File: `profiles\robot.md`

# Robot Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for Robotic control systems interfacing through ROS/ROS2 node topologies.

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Robotic manipulators, AMR (Autonomous Mobile Robots), and custom mechanical rigs.
*   **Available Organs:** Eye (Stereoscopic / RGB-D Camera topic), Ear (Acoustic Array topic), Mouth (Buzzer/Speaker node), Hand (Robot Arm velocity actuator), Motion (IMU/Odom topic).
*   **Available Drivers:** `ros.camera_topic`, `ros.audio_topic`, `ros.odom_topic`, `ros.cmd_vel_actuator`.
*   **Supported Capabilities:**
    *   `has_camera`: True (Stereo depth-map subscription)
    *   `has_mic`: True
    *   `has_touch`: True (Tactile pressure sensors on manipulator tips)
    *   `has_gpu`: True (CUDA processing nodes active)
    *   `has_battery`: True (Robot battery health node subscription)

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 4 cores.
*   **Memory Footprint Target:** ≤ 300 MB RAM.
*   **Hard RAM Limit:** 600 MB RAM.
*   **Telemetry Rate (Ticks):** 5.0 Hz (Fast feedback loop for obstacle collision checks).

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Initializes ROS2 node contexts, binds `/cmd_vel` publisher, subscribes to `/camera/image_raw`, registers robot body.
*   **Shutdown Action:** Publishes zero-velocity Twist command (`/cmd_vel` ➔ 0.0) to safely stop motors, closes ROS nodes.

---

### File: `profiles\windows_laptop.md`

# Windows Laptop Device Profile (Runtime)
*Version 1.0 — July 2026*

This configuration profile defines the standard constraints, capabilities, and settings for generic Windows Laptop devices.

---

## 1. Profile Mapping & Capabilities

*   **Target Environments:** Windows 10/11 Notebooks.
*   **Available Organs:** Eye (Main webcam), Ear (Build-in microphone), Mouth (TTS Speaker), Hand (Keyboard/Mouse hooks).
*   **Available Drivers:** `windows.usb_camera`, `windows.pyaudio_mic`, `windows.win32_keyboard`, `windows.win32_mouse`.
*   **Supported Capabilities:**
    *   `has_camera`: True
    *   `has_mic`: True
    *   `has_touch`: False
    *   `has_gpu`: True (Default fallback to CPU if discrete card is absent)
    *   `has_battery`: True

---

## 2. Resource Limits & Configuration

*   **CPU Allocation Limit:** Max 2 logical cores.
*   **Memory Footprint Target:** ≤ 100 MB RAM.
*   **Hard RAM Limit:** 250 MB RAM.
*   **Telemetry Rate (Ticks):** 1.2 Hz (1.2 seconds interval).

---

## 3. Startup & Shutdown Policy

*   **Startup Action:** Runs on user login target. Executes hardware checks, requests camera permission, and initiates Gateway connection.
*   **Shutdown Action:** Gracefully closes camera handles, stops audio threads, logs session runtime, and exits.

---

## 15.5. Lifecycle Sequences

### File: `lifecycle\boot_sequence.md`

# Boot Sequence Detailed Lifecycle
*Version 1.0 — SSoT Sequence*

This document outlines the execution loops of the Boot Pipeline.

---

## 1. Pipeline Execution Flow
The Runtime boot process transitions sequentially through 19 stages.
For the master definition of all conditions, timeouts, and rollbacks, refer directly to the `docs/Architecture.md`.

## 2. Ingress Initialization
Upon reaching Stage 11 (Adapter Binding), the Runtime triggers the initialization of udev streams, mapping local visual and auditory channels to input buffers.

---

### File: `lifecycle\recovery_sequence.md`

# Recovery Sequence Detailed Lifecycle
*Version 1.0 — SSoT Sequence*

This document defines the automated recovery loop in case of runtime thread or driver crash.

---

## 1. Fault Detection
The `health_monitor` tracks thread heartbeat checktimes. If a thread exceeds the defined latency limit (see `docs/Error_Model.md`), a fault state is declared.

## 2. Escalation Steps
1.  **Graceful Reset:** Attempt to restart the failing adapter instance thread.
2.  **Driver Recycle:** De-allocate driver variables and perform hard re-open.
3.  **Degraded Mode:** Transition target organ to `Offline` and alert the Executive.

---

### File: `lifecycle\registration_sequence.md`

# Registration Sequence Detailed Lifecycle
*Version 1.0 — SSoT Sequence*

This document defines the connection handshake sequence.

---

## 1. Handshake Exchange
1.  Open socket connection to Connector URL.
2.  Transmit `registration` payload (see `protocol/protocol_spec.md`).
3.  Receive encrypted symmetric session key.
4.  Verify heartbeat pings.

---

### File: `lifecycle\shutdown_sequence.md`

# Shutdown Sequence Detailed Lifecycle
*Version 1.0 — SSoT Sequence*

This document defines the grace period, cleanup routines, and thread termination steps during Runtime shutdown.

---

## 1. Trigger Conditions
*   OS SIGTERM / SIGKILL.
*   User manual override console command.
*   Brain emergency revocation broadcast (see `docs/Security_Model.md`).

## 2. Execution Steps
1.  **De-register:** Send de-registration packet to the Connector.
2.  **Halt Senses:** Stop all adapter capture threads (Eye, Ear).
3.  **Unload Drivers:** Release system handles and DLL pointers.
4.  **Disconnect Sockets:** Close WebSockets securely.
5.  **Flush Logs:** Commit diagnostics buffer to storage files.

---

### File: `lifecycle\update_sequence.md`

# Update Sequence Detailed Lifecycle
*Version 1.0 — SSoT Sequence*

This document defines the updates installation pipeline.

---

## 1. Update Ingestion
1.  Query release manifests URL.
2.  Download update package to secure directory.
3.  Compare SHA-256 binary hash signatures (see `docs/Security_Model.md`).

## 2. Execution & Rollback
*   If signature check fails, discard download.
*   If passes, stop Runtime service, execute silent update installation, boot and test registry.
*   On verification failure, rollback binaries from local backup.

---

## 15.6. Verification Specifications

### File: `verification\coverage.md`

# Verification Coverage Matrix & Reporting
*Version 1.0 — Specifications*

This document outlines the coverage limits and report schemas for Runtime verification checks.

---

## 1. Compliance Coverage Target Matrix
To pass production release audits, the Runtime must satisfy:
*   **Core Modules:** 100% test coverage (Bootstrap, Services, Processes).
*   **Managers & Adapters:** 100% test coverage (Body, Organs, Drivers).
*   **Platform Abstractions:** 85% test coverage (Native OS wraps).

---

## 2. JSON Report Schema
```json
{
  "timestamp": "2026-07-08T10:45:00Z",
  "runtime_id": "rt_e8b93ac8...",
  "verdict": "Certified",
  "score": 100.0,
  "level_checks": {
    "Level 1": "PASS",
    "Level 2": "PASS",
    "Level 3": "PASS",
    "Level 4": "PASS",
    "Level 5": "PASS",
    "Level 6": "PASS",
    "Level 7": "PASS",
    "Level 8": "PASS",
    "Level 9": "PASS",
    "Level 10": "PASS"
  },
  "metrics": {
    "total_coverage": "96.4%",
    "active_adapters": 3,
    "average_latency_ms": 4.2
  }
}
```

---

### File: `verification\levels.md`

# Runtime Verification Levels
*Version 1.0 — SSoT Compliance Standard*

This document defines the ten verification level checks required to certify a platform Runtime.

---

## Level 1: Static Directory Compliance
*   **Check:** Verifies that the folder structure matches exactly the layered layout defined in `docs/Architecture.md`.
*   **Result:** FAIL if any unexpected folder is present in `core/` or if files leak.

## Level 2: Import Sandbox Validation
*   **Check:** Uses AST parsing to scan all imports, throwing errors if any import matches the blacklist defined in `docs/Dependency_Rules.md` (e.g. `systems.*` or `brain.*`).

## Level 3: Interface Signature Audits
*   **Check:** Audits class method signatures of managers and adapters against interfaces defined in specs folders.

## Level 4: Configuration Recovery Audits
*   **Check:** Corrupts the local config files to verify that the config manager safely rewrites default values as mapped in `docs/Error_Model.md`.

## Level 5: OS Permissions Handshakes
*   **Check:** Mocks OS permission denials (Camera/Mic) to ensure the Runtime transitions target organs to `Offline` gracefully.

## Level 6: Capability Scan Accuracy
*   **Check:** Validates that the detected hardware capabilities (resolution, GPU, battery) match the active hardware profiles.

## Level 7: Adapter Frame Rate Benchmarks
*   **Check:** Measures streaming frame rates, ensuring video frame queues maintain ≤ 10ms frame dispatch delay.

## Level 8: Watchdog Auto-Recovery Loops
*   **Check:** Simulates a driver segmentation fault to check if the Watchdog automatically restarts the thread within 500ms.

## Level 9: Socket Connection & Token Key Handshake
*   **Check:** Audits the WebSocket transport layer to verify TLS 1.3 encryption and Session ID token binding.

## Level 10: Resource Leak & Throttling Audits
*   **Check:** Runs the daemon for 1,000 mock cycles to verify memory usage does not exceed the bounds defined in the active profile.

---

### File: `verification\runner.md`

# Runtime Verification Runner Specification
*Version 1.0 — Architectural Blueprint*

## 1. Purpose & Responsibilities
The Master Verification Runner (`MasterRuntimeVerificationRunner`) coordinates the out-of-band execution of all Level 1 to 10 compliance audits on the Runtime layers.
*   **Auto-Discovery:** Scans folders for test files inheriting from `BaseRuntimeVerification`.
*   **Sandboxing:** Runs tests inside isolated threads to monitor thread leakage.
*   **Reporting:** Generates JSON and Markdown compliance scorecards.

## 2. API Design & Execution Flow
*   `MasterRuntimeVerificationRunner.run_all_checks(mode: str) -> bool`
*   `VerificationRegistry.get_registered_checks() -> list`

### Execution Order:
```
Resolve Configurations ➔ Trigger Level 1-5 Checks (Static) ➔ Trigger Level 6-10 Checks (Dynamic/Mock) ➔ Compile Metrics ➔ Export JSON Report
```

---

## 15.7. Installation Examples

### File: `examples\android_install.md`

# Android Installation Example
*Version 1.0 — SSoT Guide*

Refer to `platform/android.md` for core architecture details.

---

## 1. Quick Install Steps
1.  Build package APK `universe_runtime.apk`.
2.  Enable "Install from Unknown Sources" on Android settings.
3.  Install APK and launch App.
4.  Approve Camera and Mic permissions requested in initial dialogs.

---

### File: `examples\docker_install.md`

# Docker Container Installation Example
*Version 1.0 — SSoT Guide*

Refer to `platform/docker.md` for container environment details.

---

## 1. Quick Install Steps
1.  Write `docker-compose.yml` config mapping target sensors `/dev/video0`.
2.  Run build compose container: `docker-compose up -d`.
3.  Verify container is running: `docker ps`.

---

### File: `examples\drone_install.md`

# Drone Installation Example
*Version 1.0 — SSoT Guide*

Refer to `profiles/drone.md` for core flight specs.

---

## 1. Quick Install Steps
1.  Copy compiled companion computer binaries to the onboard board (e.g. Raspberry Pi).
2.  Configure serial MAVLink connection port (typically `/dev/ttyAMA0` at 921600 baud).
3.  Enable flight telemetry service unit.

---

### File: `examples\jetson_install.md`

# Jetson Workstation Installation Example
*Version 1.0 — SSoT Guide*

Refer to `profiles/jetson.md` for Nvidia CUDA architecture details.

---

## 1. Quick Install Steps
1.  Deploy package deb file: `sudo dpkg -i universe-jetson-runtime.deb`.
2.  Verify Nvidia CSI camera pipelines: `gst-inspect-1.0 nvarguscamerasrc`.
3.  Start service daemon: `sudo systemctl start universe-runtime`.

---

### File: `examples\robot_install.md`

# Robot Installation Example (ROS / ROS2)
*Version 1.0 — SSoT Guide*

Refer to `platform/ros.md` for core architecture details.

---

## 1. Quick Install Steps
1.  Clone package to robot colcon workspace: `git clone universe_robot_runtime`.
2.  Build node package: `colcon build --packages-select universe_runtime_node`.
3.  Source setup: `source install/setup.bash`.
4.  Launch node: `ros2 launch universe_runtime_node runtime_launch.py`.

---

### File: `examples\windows_install.md`

# Windows Installation Example
*Version 1.0 — SSoT Guide*

Refer to `platform/windows.md` for core architecture details.

---

## 1. Quick Install Steps
1.  Download `universe_runtime_installer.msi`.
2.  Double-click the MSI file and choose destination path `C:\Program Files\Universe\Runtime`.
3.  Click Install. The setup wizard automatically registers the native Windows Service.
4.  Open Windows Services manager (`services.msc`) and verify `UniverseRuntimeService` is started.

---

## 15.8. Directory READMEs

### File: `README.md`

# ⚙️ Universe #1 Runtime Core

> **The Hardware Transduction and Execution Layer of the Universe #1 Cognitive Platform.**

The **Runtime** is a platform-agnostic, low-level execution engine that manages physical hardware resources on client devices (Laptops, Androids, Robots, IoT nodes) and hooks them safely into the **Connector** layer. It is strictly separate from both the cognitive **Brain** core and the **Connector** logic itself, serving as the bridge to the device's native operating system.

---

## 🎯 Scope Boundaries

To prevent cognitive drift, resource leakage, or security compromises, the Runtime operates under strict functional boundaries:

### What the Runtime DOES
| Responsibility | Description | SSoT Reference |
| :--- | :--- | :--- |
| **OS Autodetect** | Resolves operating system (Windows, Linux, iOS, etc.) | `docs/Architecture.md` |
| **Hardware Discovery** | Scans PCI, USB, and memory controllers for sensors | `docs/specs/hardware_discovery.md` |
| **Capability Profiling** | Maps available resolution, GPU specs, and devices | `capabilities/README.md` |
| **Permission Controls** | Manages OS permissions (microphone, camera, files) | `docs/specs/permission_manager.md` |
| **Life & Process Control** | Spawns background daemons and handles recovery states | `docs/specs/runtime_service.md` |
| **Connector Register** | Handshakes and authenticates the body with the Connector | `protocol/protocol_spec.md` |

### What the Runtime NEVER DOES
| Forbidden Domain | Reason | SSoT Reference |
| :--- | :--- | :--- |
| **Perception Processing** | Feature extraction, YOLO detection, and OCR belong to Brain | [brain_interfaces.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/interfaces/brain_interfaces.py) |
| **Attention Filtering** | Saliency and priority scoring belong strictly to Attention | [attention.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/attention/system.py) |
| **World Modeling** | Entity belief mapping and graphs belong to World Model | [world_model.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/world_model/system.py) |
| **Memory Storage** | Memory consolidation and indexing are managed by LTM | [long_term_memory.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/long_term_memory/system.py) |
| **Decision Selection** | Actions selection policies belong to Decision Engine | [decision.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/decision/system.py) |
| **Learning Updates** | Post-facto error learning belongs to Learning | [learning.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/learning/system.py) |
| **Language Reasoning** | Conversation text parsing belongs to Language | [language.py](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/systems/language/system.py) |

---

## 🏗️ Layered Directory Architecture

The project is structured according to a strict dependency direction where higher layers can import from lower layers, but lower layers cannot reference higher layers:

*   **`docs/`** ➔ Architecture principles, Constitution, Dependency rules, Error definitions, and module specifications.
*   **`core/`** ➔ Low-level runtime loop, bootstrap routines, and OS service controllers.
*   **`platform/`** ➔ OS specific API abstraction mappings.
*   **`managers/`** ➔ Physical resource and transduction managers (Body, Organs, Drivers).
*   **`services/`** ➔ Telemetry loggers, crash recovery loops, and update agents.
*   **`protocol/`** ➔ Communication structures, tokens, and serialization standards.
*   **`verification/`** ➔ Testing runners and compliance validations.
*   **`installers/`** ➔ Service deployment manifest configs.
*   **`profiles/`** ➔ Pre-configured environment targets (Windows laptop, Robot, etc.).
*   **`capabilities/`** ➔ Individual hardware sensor footprints (Camera, GPU, battery, etc.).

---

## 🔄 Single Source of Truth (SSoT) Rules

To maintain developer alignment across multiple platforms, all files within the `Runtime/` workspace must enforce:
1. **Core Concept SSoT:** The 19-stage Boot Pipeline is uniquely owned by `docs/Architecture.md`. Sibling specs must reference it instead of copy-pasting its definitions.
2. **Identity Model SSoT:** All ID specifications (e.g. Runtime ID vs. Device ID) must link directly to `docs/identity_model.md`.
3. **Error Codes SSoT:** Log structures and telemetry codes must map back directly to `docs/Error_Model.md`.

For installation instructions by operating system, refer to the `installers/README.md`.

---

### File: `capabilities\README.md`

# 📂 Hardware Capabilities Layer (`Runtime/capabilities/`)

This directory houses specifications for individual hardware components. Capabilities define specific device characteristics independent of the host operating system.

## 🎯 Responsibilities
*   **Decoupled Modeling:** Modeling hardware components (Camera, Microphone, Touch, GPS, GPU, Battery) separately from OS platform profiles.
*   **Resolution & Limits:** Setting capability bounds (e.g. max resolution, sampling frequency).
*   **Dynamic Discovery:** Querying system calls to resolve capability nodes dynamically at startup.

## 🧭 Concept Separation (Capabilities vs. Profiles)
While **Profiles** represent the target *environment* (such as a Windows Laptop or Raspberry Pi), **Capabilities** represent the specific *hardware resources* available on that device.
For example, two devices running the `windows_laptop` profile may differ because one has a `touch_screen` capability and a `discrete_gpu` capability while the other does not. The Runtime detects these capabilities during the Boot Pipeline and dynamically maps them to the appropriate adapters.

---

### File: `core\README.md`

# 📂 Core Runtime Engine (`Runtime/core/`)

This directory houses the low-level bootstrapping engine, the runtime background service loops, and native OS process daemons.

## 🎯 Responsibilities
*   **System Bootstrapping:** Reading initial hardware footprints and parsing configuration variables.
*   **Lifecycle Management:** Transitions the runtime state machine (Created ➔ Initializing ➔ Running ➔ Stopping ➔ Stopped).
*   **Daemon Control:** Keeps background threads alive and intercepts OS interrupt signals.

## 🧱 Public APIs (Logical Interface)
*   `bootstrap_runtime() -> bool`: Triggers integrity checks and boots managers.
*   `start_daemon() -> void`: Spins execution loop and connects sockets.
*   `shutdown_daemon() -> void`: Tears down drivers and notifies Connector.

## 🔄 Allowed & Forbidden Imports
*   **Allowed:** `Runtime/docs/`, `Runtime/platform/`, `Runtime/managers/`, `Runtime/services/`, `Runtime/protocol/`.
*   **Forbidden:** `systems.*`, `brain.*` (Any cognitive core references).

For details on the startup sequence, refer to `docs/Architecture.md`.

---

### File: `core\events\README.md`

# 📡 Runtime Event Bus (`Runtime/core/events/`)

This directory is reserved for the decoupled messaging infrastructure of the Universe #1 Runtime engine.

## 📂 Reserved Modules

*   `models.py`: Defines the event base structures (`RuntimeEvent` with unique `evt_` prefix IDs) and event priorities.
*   `dispatcher.py`: Event router/dispatcher registry stub.
*   `subscriber.py`: Observer/Listener binding models.
*   `publisher.py`: Event emission helper protocols.

## 📝 Event Flow Implementation Rules

1.  **Immutability:** All events traversing the bus must be instances of `RuntimeEvent` (which are frozen).
2.  **Decoupled Components:** Managers and watchers must not import subscribers directly. Communication is routed exclusively through the dispatcher.
3.  **Low Latency:** Dispatching loops must execute asynchronously using separate threads or task queues to avoid blocking main device operations.

---

### File: `docs\README.md`

# 📂 Runtime Documentation & Global Specifications

This directory holds the global constitutions, architectural patterns, dependency structures, and module-level specifications for the Universe #1 Runtime project.

## 🗂️ Contents

### Global Architecture & Rules
*   `docs/Runtime_Constitution.md`: Supreme governing law for Runtime execution limits, permissions, and security.
*   `docs/Architecture.md`: Architectural layers, process/thread models, and the 19-stage Boot Pipeline.
*   `docs/identity_model.md`: Multi-level identification matrices (Runtime, Device, Installation, Session, Body, Organ IDs).
*   `docs/Dependency_Rules.md`: Allowed/forbidden import patterns and circular dependency limits.
*   `docs/Error_Model.md`: Error codes and execution recovery thresholds.
*   `docs/Compatibility_Matrix.md`: Version compatibility mapping from Brain down to Platform layers.

### Subsystem Specifications (`specs/`)
Detailed specs for each component (configuration, storage, telemetry, drivers, adapters) can be found in the `docs/specs/`.

---

### File: `examples\README.md`

# 📂 Runtime Installation Examples (`Runtime/examples/`)

This directory houses detailed step-by-step installation guides for specific platform configurations.

*   `examples/windows_install.md`
*   `examples/android_install.md`
*   `examples/robot_install.md`
*   `examples/drone_install.md`
*   `examples/jetson_install.md`
*   `examples/docker_install.md`

---

### File: `installers\README.md`

# 📂 Deployment & Installers Guide (`Runtime/installers/`)

This directory houses the deployment templates, service daemon scripts, and installer instructions for each target architecture.

## 🎯 Responsibilities
*   **Daemon Packaging:** Providing native configuration files to register the Runtime as a permanent background service.
*   **Startup hooks:** Configuring scripts to launch the Runtime automatically upon system power on.
*   **Sandbox Isolation:** Enforcing system permissions targets (e.g. creating the `universe_runtime` system user).

## 🗂️ Deployment Specifications
*   `docs/specs/installer.md`
*   `docs/specs/installer.md`
*   `docs/specs/installer.md`

---

### File: `lifecycle\README.md`

# 📂 Runtime Lifecycle Sequences (`Runtime/lifecycle/`)

This directory houses detailed runtime execution lifecycle sequences.

*   `lifecycle/boot_sequence.md` ➔ Step-by-step detail of process bootstrapping.
*   `lifecycle/shutdown_sequence.md` ➔ Safe driver unloading and socket termination.
*   `lifecycle/recovery_sequence.md` ➔ Auto-recycling of crashed threads.
*   `lifecycle/update_sequence.md` ➔ Self-update verification pipeline.
*   `lifecycle/registration_sequence.md` ➔ Token handshake loops.

---

### File: `managers\README.md`

# 📂 Hardware Transduction Managers (`Runtime/managers/`)

This directory coordinates the translation of physical device capabilities into logical components. It serves as the local manager for the Body, Organs, Drivers, and Adapters.

## 🎯 Responsibilities
*   **Body Coordination:** Instantiates the logical Body interface matching the current OS profile.
*   **Organ Management:** Maps and loads the active sensory receptors (Eye, Ear, Mouth, Touch).
*   **Driver & Adapter Binding:** Resolves path drivers and hooks their outputs into the normalized adapter structures.
*   **Permission Verification:** Validates that the OS has granted required access tokens (Camera/Mic) before initializing adapters.

## 🧱 Public APIs (Logical Interface)
*   `register_body(profile_id: str) -> BodyInstance`
*   `bind_adapter(organ_id: str, adapter_type: str) -> bool`
*   `verify_permissions(permissions: list) -> bool`

## 🔄 Allowed & Forbidden Imports
*   **Allowed:** `Runtime/docs/`, `Runtime/platform/`, `Runtime/services/`, `Runtime/protocol/`.
*   **Forbidden:** `systems.*`, `brain.*` (Any direct imports to cognitive systems).

---

### File: `platform\README.md`

# 📂 Platform Abstraction Layer (`Runtime/platform/`)

This directory encapsulates all native operating system calls, system permissions dialogs, and platform-specific execution services, ensuring the `core` remains pure and cross-platform.

## 🎯 Responsibilities
*   **OS Abstractions:** Direct system libraries access (Windows APIs, Linux sysfs, Android permissions).
*   **Security Auditing:** Accessing native keychains/credentials stores for certificate handshakes.
*   **Daemon Scripts:** Defining service installer commands (systemd service, launchd plist, Windows service).

## 🗂️ Supported Platforms
Detailed specifications for each operating system:
*   `platform/windows.md` ➔ Windows API, service registries, and installer manifests.
*   `platform/android.md` ➔ Android permissions mapping and background app limits.
*   `platform/linux.md` ➔ Systemd settings and hardware driver configurations.
*   `platform/macos.md` ➔ Launchd structures and plist installation.
*   `platform/ios.md` ➔ iOS sandbox execution limits.
*   `platform/ros.md` ➔ Robot Operating System node configurations and topics.
*   `platform/docker.md` ➔ Container compose structures and volume mounts.

---

### File: `plugins\README.md`

# 🔌 Runtime Plugins Architecture (`Runtime/plugins/`)

This directory is reserved for custom and enterprise-level extensions to the Universe #1 Runtime engine. Plugins allow extending the platform without modifying core code.

## 📂 Reserved Directory Structure

*   `adapters/` ➔ Custom adapter implementations and `plugin.json` configurations.
*   `camera/` ➔ Custom camera operation overrides.
*   `audio/` ➔ Custom microphone and speaker configurations.
*   `display/` ➔ Custom display profile drivers.
*   `network/` ➔ Custom network stack plugins.
*   `storage/` ➔ Custom disk mount and filesystem plugins.
*   `hardware/` ➔ Custom hardware scanners (e.g., specialized PCIe adapters, GPIO scanners).
*   `drivers/` ➔ Custom driver inspect states (inspected driver config profiles).
*   `devices/` ➔ Custom normalized device mapping descriptors.
*   `profiles/` ➔ Specialized device profile configuration descriptors.
*   `telemetry/` ➔ Custom telemetry loggers and resource tracking sinks.
*   `permissions/` ➔ Custom permissions check overrides.
*   `discovery/` ➔ Custom platform OS resolver plugins.
*   `builders/` ➔ Custom device builder normalization hooks.
*   `filters/` ➔ Custom capability and device index filter wrappers.
*   `validators/` ➔ Custom health inspection diagnostics suites.

## 📝 Extensions Integration Rules

1.  **Strict Interface Compliance:** All custom plugins must inherit from their corresponding core base classes (e.g., `BaseRegistry` in `Runtime/core/registry/base_registry.py`).
2.  **No Core Drift:** Plugins must only import standard python libraries or the defined platform interface models (`Runtime/core/models.py`). Importing `systems.*` or `brain.*` from plugins is strictly prohibited.
3.  **Read-Only Operations:** Custom capabilities and profiles registered by plugins must adhere to the read-only freeze policies.

---

### File: `plugins\adapters\README.md`

# Custom Adapters Plugin Hook

This directory is reserved for enterprise and custom Adapter class overrides.

Every plugin placed in a subdirectory here must contain a `plugin.json` manifest specifying standard metadata, permissions, and entrypoint settings.

---

### File: `profiles\README.md`

# 📂 Environment & Device Profiles (`Runtime/profiles/`)

This directory houses configuration files (Profiles) that define the runtime environments for specific target devices.

## 🎯 Responsibilities
*   **Module Mapping:** Defining which organs, adapters, and drivers are loaded for each profile.
*   **Resource Constraints:** Setting RAM and CPU bounds based on device footprints.
*   **OS Permissions:** Specifying required system permissions.

## 🗂️ Device Profiles
*   `profiles/windows_laptop.md` ➔ Core Windows setup with camera/mic.
*   `profiles/gaming_laptop.md` ➔ High resource availability, active GPU acceleration, no touch support.
*   `profiles/mini_pc.md` ➔ Headless workstation profile with static ethernet.
*   `profiles/android_phone.md` ➔ Mobile camera, audio, geolocation, touch focus, tight battery limits.
*   `profiles/android_tablet.md` ➔ Large display mobile configuration.
*   `profiles/robot.md` ➔ Multi-modal ROS interface node, stereoscopic sight, motor actuators.
*   `profiles/drone.md` ➔ Flight kinematics telemetry, GPS tracking, video feed.
*   `profiles/jetson.md` ➔ Nvidia CUDA hardware acceleration profiles.
*   `profiles/raspberry_pi.md` ➔ Lightweight CPU/RAM boundaries for embedded Linux.
*   `profiles/docker.md` ➔ Containerized environment with virtual networks.
*   `profiles/cloud_vm.md` ➔ Headless cloud server environment.

---

### File: `protocol\README.md`

# 📂 Communication Protocol Specifications (`Runtime/protocol/`)

This directory contains specifications and schemas for the transport packets exchanged between the Runtime, the Connector, and the Brain.

## 🎯 Responsibilities
*   **Packet Serialization:** Translating raw memory parameters into network-safe JSON/byte buffers.
*   **Handshake Negotiation:** Coordinating cryptographic tokens and verifying session keys during connection initialization.
*   **Heartbeat Frequency:** Emitting regular sync packets to notify the Connector that the device remains online.

## 🧱 Public APIs (Logical Interface)
*   `serialize_sensory_payload(payload: SensoryPayload) -> bytes`
*   `parse_incoming_command(data: bytes) -> CommandRequest`
*   `send_heartbeat(session_id: str) -> void`

## 🔗 Specifications
*   The complete schema configurations and parameters are owned by `protocol/protocol_spec.md`.

---

### File: `schemas\README.md`

# 📂 Runtime Message JSON Schemas (`Runtime/schemas/`)

This directory houses JSON Schema definitions for message validation.

*   `schemas/runtime_registration.json`
*   `schemas/heartbeat.json`
*   `schemas/telemetry.json`
*   `schemas/device_info.json`
*   `schemas/body_info.json`
*   `schemas/capability_info.json`
*   `schemas/command.json`
*   `schemas/ack.json`
*   `schemas/health.json`

---

### File: `services\README.md`

# 📂 Support Services & Daemons (`Runtime/services/`)

This directory contains the background utilities responsible for system diagnostics, health monitors, logging, configurations, and auto-updating.

## 🎯 Responsibilities
*   **Health Monitoring:** Running local ping heartbeats to watch process memory and CPU limits.
*   **Telemetry Logging:** Gathering execution metrics and sending error snapshots to diagnostics folders.
*   **Update Engine:** Periodically querying remote release servers for signed packages and verifying updates.
*   **Crash Recovery:** Capturing system-level segmentation faults and cleanly recycling drivers without restarting the Brain.

## 🧱 Public APIs (Logical Interface)
*   `monitor_process_health() -> HealthStatus`
*   `append_telemetry_log(event: TelemetryEvent) -> void`
*   `trigger_crash_recovery(driver_id: str) -> bool`

## 🔄 Allowed & Forbidden Imports
*   **Allowed:** `Runtime/docs/`, `Runtime/platform/`, `Runtime/protocol/`.
*   **Forbidden:** `systems.*`, `brain.*` (All cognitive core dependencies).

---

### File: `verification\README.md`

# 📂 Runtime Verification Framework (`Runtime/verification/`)

This directory contains specifications and configuration scripts for the automated verification and certification of client Runtimes.

## 🎯 Responsibilities
*   **Compliance Verification:** Ensuring the target device runtime meets the strict layer dependencies and SSoT constraints.
*   **Integrity Audits:** Validating that all files match their expected cryptographic hash values.
*   **Performance Benchmark:** Measuring system call latency, driver startup time, and telemetry network delay.

## 🔗 Specifications
*   `verification/runner.md` ➔ The Master Verification Runner design.
*   `verification/levels.md` ➔ The 10 verification level checks.
*   `verification/coverage.md` ➔ The test coverage calculation matrices.

---

