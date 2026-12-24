# CBSF Architecture & Technical Documentation
## Universe #1 Cognitive Benchmark & Stress Framework (CBSF)

---
Document Version : 1.0.0
Status : Frozen
Owner : Universe #1
Last Updated : 2026-07-10
---

This document defines the architecture, design, and implementation specifications for the **Universe #1 Cognitive Benchmark & Stress Framework (CBSF)**.

CBSF benchmarks the production behavior. CBSF does not certify business correctness. Business correctness is defined by the expected scenario specifications.

The CBSF is a test-only diagnostic system designed to benchmark and stress-test the production **Brain** and **Connector** subsystems against simulated operating system capabilities. It operates strictly as a non-intrusive observer to assure the production codebase remains free of diagnostic instrumentation.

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

## 1. Core Architecture & Non-Intrusive Event Collection

The CBSF operates as a passive observer. It never intercepts, alters, or wraps the production cognitive execution pipeline. Instead, the Brain publishes standard **Telemetry Events** to the event bus, which are buffered and collected asynchronously.

```
=======================================================================================================
PRODUCTION SUBSYSTEMS (Unaware of CBSF)
=======================================================================================================

Scenario Runner (Triggers Input)
       │
       ▼
     Brain (Processes Ingestion, Inferences, Decisions)
       │
       ├───► [Telemetry Event: Perception Ingested] ──────┐
       ├───► [Telemetry Event: Intent Parsed]             │
       ├───► [Telemetry Event: Decision Approved]         │
       ▼                                                 │
   Connector (Translates Command & Dispatches)           │
       │                                                 │
       ├───► [Telemetry Event: Command Sent] ────┐       │
       ▼                                         │       │
    IRuntime (Unified execution interface)       │       │
       │                                         │       │
       ├───► [Telemetry Event: Runtime ACK] ─┐   │       │
       ▼                                     ▼   ▼       ▼
   Connector ─────────────────────────► [ Telemetry Buffer ]
       │
       ▼
     Brain (Updates Memory & Learning)     [ CBSF Event Collector ]
       │
       └───► [Telemetry Event: Memory Synced]    ▼
                                           [ Latency Profiler ]
                                                 │
                                                 ▼
                                           [ Replay Builder ]
                                                 │
                                                 ▼
                                           [ Scorecard Report ]
```

---

## 2. Telemetry Event Contract & Lifecycle

All telemetry packets emitted during execution follow a strict, standardized JSON contract. Every event generated during a scenario is stamped with a **Correlation ID** representing that specific scenario run to enable unified queries.

### Standard Telemetry Schema:
```json
{
  "event_id": "EVT-8924A21D",
  "correlation_id": "CORR-SCEN-028-17836837",
  "timestamp_ns": 1783683731420000000,
  "schema_version": 1,
  "cycle_id": 2542117,
  "scenario_id": "SCEN-028",
  "severity": "INFO",
  "source": "systems.executive",
  "destination": "Connector.command_router",
  "subsystem": "Brain",
  "stage": "Decision",
  "status": "SUCCESS",
  "payload": {
    "decision_node": "SELECT_WHATSAPP_CHAT",
    "confidence": 0.998
  },
  "latency_ns": 3100000,
  "evidence": ["Calculated confidence 100% based on memory history recall."],
  "metadata": {
    "engine_version": "1.0.0",
    "git_commit": "a1b2c3d4"
  }
}
```

### Telemetry Severity Levels:
To facilitate event logs indexing and replay diagnostics, every telemetry event is tagged with one of the following severity levels:
*   `TRACE`: Micro-step details and execution step checkpoints.
*   `DEBUG`: Variable payloads, memory dumps, and connection states.
*   `INFO`: Normal cognitive transitions, intent recognition, and command dispatches.
*   `WARNING`: Recoverable anomalies, system bottlenecks, and delayed execution responses.
*   `ERROR`: Non-recoverable task failures, resource access denials, or missing applications.
*   `CRITICAL`: Component lockups, thread deadlocks, memory depletion, or security auth failures.

### Telemetry Event Lifecycle:
To trace data flow checkpoints and identify bottlenecks or event loss, each telemetry event transitions through the following states:

```
    [ CREATED ]      ➔ Instantiated within the Brain or Connector thread context.
         │
         ▼
    [ BUFFERED ]     ➔ Appended to the thread-safe Telemetry Buffer queue.
         │
         ▼
   [ COLLECTED ]     ➔ Dequeued and parsed by the CBSF Event Collector.
         │
         ▼
   [ PROCESSED ]     ➔ Profiled by Latency engine and mapped to replay timeline.
         │
         ▼
    [ ARCHIVED ]     ➔ Written to disk under Timeline/Metrics files.
```

---

## 3. High-Throughput Telemetry Buffer & Time Source

### Buffering
To handle high-stress iterations (up to 10,000 events/sec) without packet drops or blocking the core execution loops, CBSF implements a thread-safe, non-blocking **Telemetry Buffer queue** in `cbsf/core/buffer.py`:

$$\text{Brain / Connector} \longrightarrow \text{Telemetry Dispatch} \longrightarrow \text{Telemetry Buffer (Queue)} \longrightarrow \text{Event Collector} \longrightarrow \text{Replay Generator}$$

### Time Source Constraint
*   **Monotonic Clock**: All latency measurements, timing offsets, and queue budgets are calculated strictly using high-precision monotonic clocks (`time.perf_counter_ns()`).
*   **Wall Clock**: Standard epoch system clocks (`time.time()`) are used exclusively for user-facing metadata, timestamp logs, and report exports. This protects benchmarking outcomes against system time drift or network synchronization updates.

---

## 4. Unified Runtime Interface (`IRuntime`)

The Brain and Connector must never know whether they are communicating with a simple Dummy Runtime, a Digital Twin Runtime, or a Real Runtime. To enforce complete decoupling, all runtime implementations must implement a single unified interface:

```python
class IRuntime(ABC):
    @abstractmethod
    def execute_command(self, action_name: str, payload: Dict[str, Any]) -> RuntimeResult:
        """Executes the target command and returns the execution result context."""
        pass

    @abstractmethod
    def get_capabilities(self) -> RuntimeCapabilities:
        """Exposes the capability profile contract of this runtime."""
        pass

    @abstractmethod
    def get_health(self) -> RuntimeHealth:
        """Exposes dynamic resource telemetry and warning thresholds."""
        pass

    @abstractmethod
    def get_device_state(self) -> RuntimeDeviceState:
        """Exposes active operational telemetry of the target device."""
        pass

    @abstractmethod
    def get_environment(self) -> RuntimeEnvironment:
        """Exposes permanent hardware, system, and kernel parameters."""
        pass
```

The Runtime implementation is selected by the Verification Runner or Production Bootstrap and is completely transparent to the Brain and Connector. The Brain and Connector always communicate only with `IRuntime` and never directly reference any specific runtime implementation.

### Validation Scope
CBSF validates any runtime implementing the `IRuntime` interface, including:
*   **Dummy Runtime**: Lightweight mock interceptor simulating capabilities.
*   **Digital Twin Runtime**: Decoupled virtual OS simulating environment states.
*   **Physical Runtime**: Real production device controls.

### The 5 Logical Blocks of Runtime Decoupling
To enforce a separation of responsibilities, the metadata contract of the runtime layer is structured into five distinct, decoupled structures:
1.  **`RuntimeCapabilities`** (*"What can the device do?"*): The list of supported hardware features.
2.  **`RuntimeHealth`** (*"How healthy is the device?"*): Dynamic performance resource parameters.
3.  **`RuntimeDeviceState`** (*"What state is the device in right now?"*): Transient user-activity and sensor configurations.
4.  **`RuntimeEnvironment`** (*"What is the device's permanent configuration?"*): OS version metadata, architecture layout, and hardware models.
5.  **`RuntimeSession`** (*"What is the identity of this execution run?"*): Unique identifiers to trace concurrent executions.

---

## IRuntime Metadata Models & Telemetry Schema

### 1. Runtime Capabilities Contract
To prevent the Brain from making hardcoded assumptions about target environments, each runtime must expose a structured `RuntimeCapabilities` profile:
```python
@dataclass
class RuntimeCapabilities:
    supports_touch: bool
    supports_keyboard: bool
    supports_camera: bool
    supports_screen: bool
    supports_microphone: bool
    supports_filesystem: bool
    supports_network: bool
    supports_bluetooth: bool
    supports_gps: bool
    supports_notifications: bool
```

### 2. Runtime Health Monitoring
Runtimes expose dynamic performance metrics via a unified `RuntimeHealth` block:
```python
@dataclass
class RuntimeHealth:
    status: str  # "HEALTHY", "WARNING", "DEGRADED", "FAILED"
    latency_ms: float
    memory_usage_mb: float
    cpu_utilization_pct: float
    connected_devices: List[str]
    errors: List[str]
    warnings: List[str]
```

### 3. Runtime Device State Structure
The active operational configuration snapshot is collected via `RuntimeDeviceState`:
```python
@dataclass
class RuntimeDeviceState:
    device_name: str
    device_type: str
    connection_status: str
    battery_level: float
    charging: bool
    battery_temperature: float
    connectivity: RuntimeConnectivity
    application_state: RuntimeApplicationState
    resources: RuntimeResources
    security: RuntimeSecurity
    motion: RuntimeMotion
    external_devices: RuntimeDevices
    awareness: RuntimeAwareness
    sensors: RuntimeSensorSnapshot
```

#### Sub-State Components:
```python
@dataclass
class RuntimeSensorSnapshot:
    accelerometer: Tuple[float, float, float]
    gyroscope: Tuple[float, float, float]
    magnetometer: Tuple[float, float, float]
    light_sensor_lux: float
    proximity_sensor_cm: float
    barometer_hpa: float
    gps_coordinates: Tuple[float, float, float]
    compass_heading: float
    temperature_c: float
    humidity_pct: float
    nfc_active: bool
    fingerprint_available: bool
    face_unlock_available: bool
    camera_status: str       # "IDLE", "STREAMING", "BLOCKED"
    microphone_status: str   # "IDLE", "RECORDING", "MUTED"

@dataclass
class RuntimeConnectivity:
    wifi_connected: bool
    wifi_signal_dbm: int
    mobile_data_active: bool
    is_5g_connected: bool
    bluetooth_active: bool
    hotspot_active: bool
    vpn_active: bool
    usb_debugging_active: bool
    adb_connected: bool

@dataclass
class RuntimeApplicationState:
    foreground_app: str
    background_apps: List[str]
    recent_apps: List[str]
    permission_status: Dict[str, str]
    notification_count: int
    current_activity: str
    current_window: str
    accessibility_tree_loaded: bool

@dataclass
class RuntimeResources:
    battery_charge_pct: float
    cpu_cores_usage: List[float]
    gpu_utilization_pct: float
    ram_available_mb: float
    disk_available_gb: float
    thermal_zones_c: Dict[str, float]
    power_mode: str          # "BATTERY_SAVER", "BALANCED", "PERFORMANCE"
    charging_wattage: float

@dataclass
class RuntimeSecurity:
    device_locked: bool
    biometric_enabled: bool
    screen_lock_enabled: bool
    encryption_enabled: bool
    usb_restricted: bool
    developer_options_active: bool
    unknown_sources_allowed: bool
    is_rooted: bool

@dataclass
class RuntimeMotion:
    is_moving: bool
    motion_type: str        # "STATIONARY", "WALKING", "VEHICLE"
    rotation_deg_s: float
    speed_m_s: float
    heading_deg: float
    altitude_m: float

@dataclass
class RuntimeDevices:
    keyboard_connected: bool
    mouse_connected: bool
    gamepad_connected: bool
    printer_connected: bool
    smart_tv_connected: bool
    speaker_active: bool
    headphones_active: bool
    robot_arm_active: bool
    drone_connected: bool
    iot_devices: List[str]

@dataclass
class RuntimeAwareness:
    current_user: str
    current_task: str
    current_context: str
    last_action: str
    current_focus: str
    expected_next_action: str
```

### 4. Runtime Environment Configuration
Static configuration parameters are defined via `RuntimeEnvironment`:
```python
@dataclass
class RuntimeEnvironment:
    os_name: str
    os_version: str
    api_level: int
    device_model: str
    manufacturer: str
    cpu_architecture: str
    ram_size_gb: float
    gpu_model: str
    display_resolution: Tuple[int, int]
    refresh_rate_hz: int
    system_language: str
    timezone: str
    region: str
    kernel_version: str
```

### 5. Runtime Session Management
To allow parallel testing loops on concurrent machines without log overlap, each benchmark run assigns a unique **Runtime Session ID**:

$$\text{Runtime ID} \longrightarrow \text{Runtime Session ID} \longrightarrow \text{Scenario ID} \longrightarrow \text{Telemetry Events}$$

---

## Runtime Inspection Rule

Runtime inspection APIs are intended exclusively for verification, benchmarking, replay generation, diagnostics, and certification.

Production cognitive execution must never depend on Runtime inspection data unless explicitly required by the execution logic. CBSF may query `RuntimeCapabilities`, `RuntimeState`, `RuntimeHealth`, `RuntimeDeviceState`, `RuntimeEnvironment`, and `RuntimeSession` to validate execution outcomes and collect measurable evidence. The Brain and Connector must remain independent of these diagnostic interfaces.

---

## 5. Configurable Latency Budgets

Subsystem latency thresholds are externalized into a configuration JSON file (`cbsf/config/latency_budgets.json`) to allow dynamic tuning without modifying code:

```json
{
  "latency_budget": {
    "Perception": 5,
    "Language": 5,
    "Intent": 5,
    "Executive": 5,
    "Decision": 10,
    "Connector": 5,
    "DummyRuntime": 2,
    "MemorySync": 5,
    "TotalCycle": 40
  }
}
```

---

## 6. Scenario Library Schema, Dependencies & Tags

Scenario files in `cbsf/config/benchmark_scenarios.json` follow a strict schema, including scenario dependency identifiers and standardized tag keywords (`VOICE`, `MEMORY`, `DECISION`, `CONNECTOR`, `RECOVERY`, `FAILURE`, `STRESS`, `NETWORK`, `SECURITY`, `MULTI_STEP`) for robust search indexing:

```json
{
  "scenario_id": "SCEN-022",
  "dependencies": ["SCEN-021"],
  "difficulty": "MEDIUM",
  "priority": "HIGH",
  "tags": ["CONNECTOR", "RECOVERY", "FAILURE"],
  "input_command": "Open WhatsApp and tell Aman I will be late",
  "expected_intent": "SEND_MESSAGE",
  "expected_decision": "SELECT_WHATSAPP_CHAT",
  "expected_connector_payload": {
    "app": "WhatsApp",
    "contact": "Aman",
    "message": "I will be late"
  },
  "expected_runtime_result": "SIMULATED_SUCCESS",
  "expected_memory_update": {
    "last_messaged_contact": "Aman",
    "active_context": "WHATSAPP_CHAT_ACTIVE"
  }
}
```

---

## 7. Multi-Format Replay Output & Indexing

### Replay Directory Layout
For every benchmark execution, the framework generates a detailed diagnostic folder under `cbsf/history/replays/<scenario_id>/`:

```
cbsf/history/replays/<scenario_id>/
├── Timeline.md         # Step-by-step trace mapping active nodes (green = PASS, red = FAIL)
├── Timeline.json       # Chronological event packet log containing raw payload variables
├── Metrics.json        # Jitter stats, CPU/RAM, Thread Count, Handle Count, Queue Size
├── Summary.md          # Text summary compiling decisions, latency, and recommendations
└── Evidence/           # Physical evidence directory
    ├── manifest.json   # Integrity file containing SHA-256 hashes of all stored evidence files
    ├── packet.json     # Intercepted packet schemas
    ├── ocr.json        # Mock/Actual OCR boundaries
    ├── screen.png      # Mock screen layout frame
    ├── adb.txt         # Mock ADB terminal stream
    └── tree.json       # Mock Accessibility DOM structure
```

### Global Replay Index
A central registry file `cbsf/history/replays/index.json` is automatically generated/updated on every run to catalog and query runs:
```json
[
  {
    "scenario_id": "SCEN-022",
    "timestamp": "2026-07-10T09:05:00Z",
    "score": 98.5,
    "result": "PASS"
  }
]
```

---

## 8. Benchmark Profiles & Run Manifests

### Run Profiles
The framework supports scaling execution runs via three distinct profiles:
*   **Fast**: Executes a select group of 20 scenarios (smoke verification).
*   **Balanced**: Executes the standard 100 scenario suite (coverage benchmark).
*   **Deep**: Executes a thorough 1000+ scenario loop (regression soak check).

### Run Manifest & Version Compatibility Check
Every execution run starts by generating a metadata manifest block capturing environment configurations and verifying compatibility matrix states:

*   **System Details**: `Python Version`, `Operating System (OS)`, `CPU Cores`, `RAM Size`, `Git Commit Hash`, and `Execution Timestamp`.
*   **Version Declarations**: `Brain Version`, `Connector Version`, `Runtime Version`, `Scenario Version`, `CBSF Version`, and `Latency Config Version`.
*   **Compatibility Resolver**: A strict version comparison logic asserts:
    ```
    Brain:      1.2.0
    Connector:  1.1.4
    CBSF:       1.0.0
    Compatibility Status: Compatible = YES
    ```
    If incompatible versions are loaded, the runner terminates immediately with a blocking configuration warning before loading scenarios.

---

## 9. 15 Levels of CBSF Verification

The diagnostic pipeline verifies system features across 15 distinct, tiered categories:

1.  **Level 1: Evidence-Based Verification**: Every `PASS` status is accompanied by explicit physical evidence (e.g. Foreground App matched, Window Title verified, or OCR boundaries converged).
2.  **Level 2: Cognitive Reasoning Replay**: Replay timeline packets capture the full logical justification chain ("Why did the Brain take this decision?") from Input to Intent slot matching and rule priorities.
3.  **Level 3: Visual Diff Engine**: Compares the expected window layout coordinate map against actual rendering outputs, generating specific delta logs (e.g., target chat clicked skipped).
4.  **Level 4: Automatic Root Cause Analysis**: When execution fails, the analysis engine automatically categorizes the root failure (Brain, Connector, Runtime, Environment, Scenario, or Configuration) and outputs recovery suggestions.
5.  **Level 5: Cognitive Timeline Graph**: Exports topological execution graphs tracking component state passes, timing budgets, and warnings.
6.  **Level 6: Scenario Coverage**: Measures testing coverage percentages across subsystems (Brain Coverage, Connector, Runtime, and Decision Engine).
7.  **Level 7: Mutation Testing**: Automatically injects simulated bugs (e.g., stripping parameter variables or changing states) to verify if the Brain detects and reports the failure.
8.  **Level 8: Cognitive Memory Drift**: Runs identical commands 1000 times consecutively to verify if internal memory weights cause decision drifting.
9.  **Level 9: Resource Leak Graph**: Captures memory and thread allocations per subsystem over long loops to isolate potential allocations leakage.
10. **Level 10: Determinism Verification**: Assures that same inputs generate identical decisions, latency jitter ranges, confidence rates, and outputs.
11. **Level 11: Cognitive Regression**: Automatically compares execution accuracy ratings between different Brain builds, warning if scores degrade.
12. **Level 12: Runtime Capability Matrix**: Programmatically generates a capability matrix across platforms (Android, Windows, macOS, Linux, and Robot).
13. **Level 13: Cross Runtime Verification**: Runs identical scenarios across multiple runtimes (Dummy, Twin, Real) to compare execution variances.
14. **Level 14: Cognitive Heatmap**: Maps operational node hotspots to identify the most heavily loaded paths (Decision, Memory, Prediction) for targeted optimization.
15. **Level 15: Continuous Certification**: Evaluates scores across modules and compiles Gold/Silver/Bronze continuous integration certificates.

---

## 10. The 7 Core Engines of CBSF

To ensure clean independent evolution, the CBSF is split into seven distinct modular engines:

```
                            CBSF System Boundary
                                     │
    ┌───────────────┬────────────────┼───────────────┬───────────────┐
    ▼               ▼                ▼               ▼               ▼
[Scenario       [Telemetry       [Benchmark      [Stress         [Evidence
 Engine]         Engine]          Engine]         Engine]         Engine]
    │               │                │               │               │
    └───────────────┴────────────────┼───────────────┴───────────────┘
                                     ▼
                        ┌─────────────────────────┐
                        │   [Analysis Engine]     │  ◄── (Root Cause Tracker)
                        └────────────┬────────────┘
                                     ▼
                       [Certification Engine]
```

1.  **Scenario Engine**: Parses configuration library parameters, resolves scenario dependency graphs, and prepares host execution sandboxes.
2.  **Telemetry Engine**: Manages the high-throughput Telemetry Buffer queue, validating standard schemas, timestamps, and Correlation IDs.
3.  **Benchmark Engine**: Executes accuracy profiles, cognitive consistency trials, and regression scorecards.
4.  **Stress Engine**: Manages warm-up pipelines, latency jitter stats, GC loops, and threshold abort limits.
5.  **Evidence Engine**: Captures OCR snapshots, Accessibility trees, hashes manifests, and maps Visual Diff mismatches.
6.  **Analysis Engine**: Performs non-intrusive event collections, identifies bottleneck hops, classifies failure root-causes, and suggests debugging paths.
7.  **Certification Engine**: Renders cognitive heatmaps, computes resource leak graphs, and exports continuous scorecards.

### Key Target: Evidence + Root Cause Analysis
The **Evidence Engine** and **Analysis Engine** represent the core diagnostic capabilities of Universe #1. They verify that the framework does not merely log a failure, but systematically answers:
*   *Where* the pipeline failed (e.g. Connector.Translation).
*   *Why* the pipeline failed (e.g. contact parameter slot missing).
*   *Who* caused the failure (e.g. Brain parsed query incorrectly).
*   *What* evidence supports the verdict (e.g. Accessibility tree missing WhatsApp chat window handle).
*   *How* to reproduce the bug (using replay database timeline steps).

---

## 11. Scenario Execution Contract & Result Objects

### Scenario Execution States:
During a run, the scenario's active execution transitions through standard states, enabling precise progress tracking:

```
    [ PENDING ]     ➔ Waiting in the queue.
         │
         ▼
    [ RUNNING ]     ➔ Actively executing on the Brain & Connector.
         │
         ▼
  [ VALIDATING ]    ➔ Comparing actual outcomes against expected assertions.
         │
  ┌──────┼──────┐
  ▼      ▼      ▼
[COMPLETED] [FAILED] [ABORTED]
```

### Scenario Execution Loop:
Every scenario execution loop follows the same rigid contract:

$$\text{Load} \longrightarrow \text{Setup} \longrightarrow \text{Execute} \longrightarrow \text{Observe} \longrightarrow \text{Collect Evidence} \longrightarrow \text{Validate} \longrightarrow \text{Cleanup} \longrightarrow \text{Report}$$

### Scenario Result Schema:
Every run outputs a validated `ScenarioResult` object to populate reports:
```json
{
  "scenario_id": "SCEN-022",
  "status": "PASS",
  "latency_ms": 18.25,
  "evidence": ["WhatsApp chat window active", "Message sent successfully"],
  "warnings": ["Memory load reached 1.1GB"],
  "failure_type": null,
  "overall_score": 98.5
}
```

---

## 12. Freeze Awareness & System Registry

The CBSF is aware of the **Freeze Registry** (e.g. `Docs/Freeze Registry.md`).

*   During setup and environment checks, the orchestrator inspects the freeze state of all target modules.
*   **Freeze Enforcement Verification Rule**: Frozen modules must remain completely unmodified. The verifier performs AST and source hashes verification checks. If any code changes or unauthorized API overrides are detected on a frozen component, verification immediately triggers a blocking failure state (`Exit Code: 3`).

---

## 13. Cleanup Phase & Exit Codes

### Cleanup Phase
Before closing, the runner triggers a clean system teardown to restore base state:
*   Destroys active mock adapter instances.
*   Joins background execution threads.
*   Closes temporary file handles.
*   Flushes memory cache structures.
*   Releases socket/client connections.

### Failure Classification
Any failed result is categorized to isolate bugs:
*   `Functional`: Target logic or state validation failure.
*   `Performance`: Exceeded target latency budgets.
*   `Environment`: Missing system bindings or device offline.
*   `Configuration`: Mismatched version registries, version drift, or unauthorized freeze overrides.
*   `Regression`: Broken behaviour on previously frozen module.
*   `Timeout`: Command execution reached watchdog limit.
*   `Resource`: Exceeded thread, socket, or memory leak bounds.

### CLI Exit Codes
*   `0`: **PASS** (Correctness >95% and latency within budges)
*   `1`: **Accuracy Mismatch** (Brain selected incorrect intent or decision)
*   `2`: **Latency Threshold Violation** (Exceeded P95/P99 latency budget)
*   `3`: **Resource Alert / Freeze Violation** (Memory leak bounds violated or code modification detected on frozen components)
*   `4`: **Configuration/Dependency Error** (Missing schemas or environment setup issues)

---

## Runtime Compatibility Rule

All Runtime implementations must implement the `IRuntime` contract. This guarantees that:
*   Brain remains unchanged.
*   Connector remains unchanged.
*   Verification Scenarios remain unchanged.
*   CBSF remains unchanged.
*   CVCF remains unchanged.

Changing Runtime implementations must never require modifications to higher cognitive layers. The Runtime layer is the only interchangeable execution boundary within the Universe #1 architecture.

---

## Architectural Boundary

Production subsystems (Brain, Connector, and Runtime) remain independent of testing logic. The CBSF exists only during diagnostic sessions and is completely isolated from production.

```
                    Development / Testing Environment

                         [Scenario Runner]
                                │
                                ▼
                       [Brain Under Test]
                                │
                                ▼
                     [Connector Under Test]
                                │
                                ▼
                             [IRuntime]
                                │
                                ▼
                     [Connector Under Test]
                                │
                                ▼
                       [Brain Under Test]
                                │
                     (Publishes Telemetry)
                                │
                                ▼
                     [ CBSF Event Collector ] (Passive)
                                │
      ┌─────────────────────────┼─────────────────────────┐
      ▼                         ▼                         ▼
[Latency Profiler]     [Metrics Aggregator]      [Replay Generator]
                                │
                                ▼
                   [ Unified Scorecard Report ]
                                │
                                ▼
                   [ Verification Runner Stops ]
```

---

## Golden Principle

The CBSF never changes production behavior. It only observes production behavior. Every metric is derived from measurable evidence. Every report must be reproducible. Every replay must be deterministic.
