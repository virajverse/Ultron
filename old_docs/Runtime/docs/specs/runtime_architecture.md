# Runtime Architecture Specification

## Version 1.0 | Core Implementation Blueprint

---

# CHAPTER 1: Layers & Dependency Rules

The Runtime system is divided into four distinct layers with a strict downward-only dependency chain. Sibling layers may not communicate unless mediated by the Core coordinator:

```
  ┌────────────────────────────────────────────────────────┐
  │  Core Execution Layer (`core/`)                        │
  │   - Bootstrap, Context, Thread Pools, State Machines   │
  └───────────┬────────────────────────────────────────────┘
              │ (imports)
              ▼
  ┌────────────────────────────────────────────────────────┐
  │  Managers Layer (`managers/`)                          │
  │   - Device, Driver, Adapter, and Config Managers       │
  └───────────┬────────────────────────────────────────────┘
              │ (imports)
              ▼
  ┌────────────────────────────────────────────────────────┐
  │  Services Layer (`services/`)                          │
  │   - Diagnostics, Telemetry, Watchdogs, and Updates     │
  └───────────┬────────────────────────────────────────────┘
              │ (imports)
              ▼
  ┌────────────────────────────────────────────────────────┐
  │  Platform Abstraction Layer (`platform/`)              │
  │   - Windows, Linux, Android, iOS, ROS, Docker Mappings │
  └────────────────────────────────────────────────────────┘
```

### 1.1 Dependency Invariants
1. **Core** can import components from any lower layer.
2. **Platform** must remain completely isolated. It is prohibited from importing from `services/`, `managers/`, or `core/`.
3. Sibling managers (e.g. `device_manager` and `driver_manager`) must remain decoupled. Any shared transactions must be coordinated at the `core/` layer.

---

# CHAPTER 2: The 19-Stage Boot Pipeline

When the Runtime daemon starts, it executes a linear, 19-stage boot pipeline to verify configuration, scan the environment, validate OS permissions, bind drivers, and handshake with the Connector.

```mermaid
flowchart TD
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

### 2.1 Boot Stage Specifications

| Stage | Target Timeout | Rollback Trigger / Action | Recovery Path |
| :--- | :---: | :--- | :--- |
| **1. Bootstrap** | 50ms | Basic environment directories fail. | Exit process immediately. |
| **2. Integrity Check** | 100ms | File hash mismatch detected. | Terminate execution (`ERR_RT_005`). |
| **3. Config Load** | 200ms | JSON parse exception encountered. | Inject default system limits. |
| **4. Env Scan** | 500ms | System resources insufficient. | Restrict active pool workers to 1 thread. |
| **5. OS Discovery** | 50ms | Platform unknown or unsupported. | Log warning, use generic Linux settings. |
| **6. HW Discovery** | 1000ms | PCI/USB controllers timeout. | Scan system cached list. |
| **7. Capability Scan**| 500ms | GPU specs fail to resolve. | Revert to CPU-only execution profiles. |
| **8. Profile Resolution**| 100ms | Profile missing from local storage. | Revert to default generic workstation. |
| **9. Permission Check**| 3000ms | OS refuses access permissions. | Disable target adapter, organ `Offline`. |
| **10. Driver Discovery**| 500ms | Unsigned driver binary detected. | Match backup generic emulation driver. |
| **11. Adapter Binding**| 200ms | Memory allocation failure. | Restart binding task up to 3 times. |
| **12. Body Creation** | 100ms | Registry UUID conflict. | Generate new random UUIDv4. |
| **13. Organ Registry**| 200ms | Organ binding crash. | Rollback atomic register transaction. |
| **14. Runtime Ready** | 50ms | Ready event block. | Fire telemetry diagnostics report. |
| **15. Connector Reg**| 1000ms | Connector unreachable. | Switch network interface, retry in 5s. |
| **16. Handshake** | 2000ms | Token validation mismatch. | Reject device registration request. |
| **17. Heartbeat Start**| 100ms | Thread allocation crash. | Launch daemon heartbeat loop. |
| **18. Running** | 50ms | Loop entry crash. | Run full system self-recovery checks. |
| **19. Ingestion Loop**| Continuous | Packet dropped from queue. | Telemetry tracking loop log. |

---

# CHAPTER 3: Watchdog & Recovery Loop Escalation

If a driver thread hangs, or if a physical sensor drops connection, the background Watchdog escalates recovery through **5 progressive levels**:

1. **Level 1 (Garbage Collection):** Invokes garbage collection and clears temporary cache heaps to free memory namespaces.
2. **Level 2 (Cache Invalidation):** Clears prediction indices, resets LTM queues, and releases file descriptors.
3. **Level 3 (Auto-Restart):** Safely restarts non-mandatory driver adapters and restores sensor threads.
4. **Level 4 (Recreate Executor):** Shuts down blocked threads asynchronously and recreates the ThreadPoolExecutor pools.
5. **Level 5 (Safe Degraded Mode):** Disables prediction and learning pipelines, limits thread workers to 1 core, and throttles loop frequency to maintain basic survival availability.

---

# CHAPTER 4: Circuit Breaker States

Sensory adapter health statuses follow a circuit breaker schema to prevent cascading failures:

```
                  ┌─────────────────────────┐
                  │         CLOSED          │◄──────┐
                  │    (Normal Operation)   │       │
                  └────────────┬────────────┘       │
                               │                    │
                  (Failure Limit Exceeded)          │
                               │                    │
                  ┌────────────▼────────────┐       │
                  │          OPEN           │       │ (Test Cycle
                  │   (Bypass Telemetry)    │       │  Successful)
                  └────────────┬────────────┘       │
                               │                    │
                      (Cooldown Timeout)            │
                               │                    │
                  ┌────────────▼────────────┐       │
                  │        HALF_OPEN        ├───────┘
                  │    (Test Execution)     ├───────┐
                  └─────────────────────────┘       │
                                                    │ (Test Cycle
                                                    │  Failed)
                                                    ▼
                                      ┌───────────────────────────┐
                                      │ MANUAL_RECOVERY_REQUIRED  │
                                      │  (Auto-Restarts Locked)   │
                                      └───────────────────────────┘
```

* **CLOSED:** Subsystem is healthy; all data packets flow normally.
* **OPEN:** Consecutive failure threshold exceeded; telemetry stream is bypassed directly to degradation stub fallbacks to avoid blocking threads.
* **HALF_OPEN:** Cooldown period expires; runs a single test execution cycle. If successful, transitions to `CLOSED`. If it fails, returns to `OPEN`.
* **MANUAL_RECOVERY_REQUIRED:** Maximum recovery budget exceeded; auto-restarts are locked to prevent recursive crashing loops.

---

# CHAPTER 5: Diagnostics & Errors Matrix

### Severity Classifications
* **FATAL:** System cannot boot or continue execution (e.g. hash integrity check fails, kernel panic). Shuts down all adapter threads, flushes buffers, and exits with status code `1`.
* **RECOVERABLE:** A single non-vital sensor or adapter fails (e.g. webcam disconnects). Watchdog attempts re-discovery.
* **RETRYABLE:** Socket timeouts or queue buffer overflows. Telemetry packets are buffered locally while connection retries.
* **WARNING:** High latency or elevated resource usage. Triggers garbage collection and lowers polling rates.
* **TIMEOUT:** Subsystem fails to respond. Resets connections and drops corrupted packages.

### Diagnostic Error Codes
* **ERR_RT_001 (Permission Denied):** OS refuses access to Camera or Mic. Target organ transitions to `Offline`.
* **ERR_RT_002 (Unsupported Hardware):** Hardware detected but lacks required parameters. Disables capability mapping.
* **ERR_RT_003 (Driver Missing):** Driver binaries not found for discovered device ID. Fallback to Simulated Mock Adapter mode.
* **ERR_RT_004 (Protocol Mismatch):** Connector version does not match API bounds. Suspend handshake and log warning.
* **ERR_RT_005 (Integrity Compromise):** Binary hash signature validation fails at startup. Triggers **FATAL** exit immediately.
* **ERR_RT_006 (Network Loss):** WebSocket connection lost. Buffer telemetry locally.
