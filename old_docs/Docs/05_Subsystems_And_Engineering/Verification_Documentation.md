# Universe #1 Brain Verification Framework & Specifications

This document defines the core architecture, verification philosophy, and security guidelines governing the Universe #1 Brain Verification Framework.

---

## ⚖️ Verification Philosophy

The verification framework operates under five fundamental invariants:
1. **Verification never changes architecture**: The code/architectural boundaries are only inspected, never modified.
2. **Verification only evaluates architecture**: The structure, interface boundaries, and lifecycle states are evaluated against specifications.
3. **Verification never modifies runtime**: Verification tools do not alter runtime configurations, variables, or execution pathways of active production systems.
4. **Verification only reports compliance**: The suite reports on how compliant the target systems are with the core rules, budgets, and security principles.
5. **Verification must remain deterministic**: Under the same input context and components, the checks must yield consistent, repeatable results.

---

## 🧵 Dynamic Thread Budgeting

The Brain is a highly modular, multi-threaded system where worker pools and background services are instantiated dynamically. Rather than comparing active thread counts against a hardcoded limit, the framework calculates the expected thread budget dynamically:

$$\text{Expected Threads} = \text{Base Infrastructure} + \sum \text{Registered Subsystem Budgets} + \text{Safety Margin}$$

### 1. Base Infrastructure Threads
Exposed centrally via `ConfigurationManager`:
* `expected_base_threads` (Default: `5`): Includes MainThread, EventBusWorker, BrainWatchdog, and base pool runners.

### 2. Registered Subsystem Budgets
Each cognitive subsystem (`ICognitiveSystem`) exposes its background thread consumption via either a class-level static attribute (`THREAD_BUDGET`) or a dynamic query method (`get_thread_budget()`).
* **Executive**: Exposes `THREAD_BUDGET = 3` (watchdog, scheduler, and event processors).
* **Perception**: Exposes `get_thread_budget() = 1 + executor_max_workers` (1 heartbeat thread + dynamic sensor workers).
* **Prediction**: Exposes `get_thread_budget() = worker_count` (spawns E2E prediction helpers).

### 3. Safety Margin
* `thread_safety_margin` (Default: `4`): Absorbs standard OS/virtual machine thread context switches and scheduling jitter.

Warnings are triggered if and only if:
$$\text{Actual Threads} > \text{Expected Threads} + \text{Safety Margin}$$

---

## 🛡️ Approved Constitutional Exception Registry

Subsystems are isolated by strict Zero-Trust boundaries. However, certain high-level components require interaction with standard library dependencies. Rather than producing generic warnings, the framework classifies APIs into four distinct safety levels:

### 1. Security Classification Levels
* **APPROVED**: Core constitutional components required for system execution (no warning/failure).
* **RESTRICTED / CONDITIONAL**: Borderline APIs. Allowed if explicitly declared in the subsystem's manifest `allowed_dangerous_apis`, otherwise reports a warning.
* **DENIED**: Extremely high-risk APIs. Blocked unless whitelisted explicitly by registry policy.

### 2. Constitutional Registry Definition
The registry rules are loaded dynamically from the `SecurityVerifier` manifest settings:

| API / Module | Status | Purpose / Justification |
| :--- | :--- | :--- |
| `sqlite3` | **APPROVED** | **Persistent Storage**: The Goal system requires local database storage to persist goal hierarchy nodes; the Learning system requires it to record feedback snapshots. |
| `ctypes` | **APPROVED** | **OS Diagnostics**: Used by the Value and Learning systems to perform recursive RAM memory estimations in production. |
| `threading` | **APPROVED** | **Runtime Coordination**: Required to synchronize multi-threaded loops and locks. |
| `queue` | **APPROVED** | **Event Bus**: Required to handle pub/sub dispatches. |
| `gc` | **APPROVED** | **Recovery**: Essential for reclaiming heap space during degraded states. |
| `time` | **APPROVED** | **Timing**: Required for execution latency measurements. |
| `socket` / `urllib` / `requests` | **CONDITIONAL** | **Network Connection**: Requires explicit declaration in subsystem registry. |
| `yaml` / `shelve` | **CONDITIONAL** | **Deserialization**: Restricted to prevent arbitrary class instantiations. |
| `eval` / `exec` / `compile` | **DENIED** | **Dynamic Code Execution**: Forbidden from use in standard cognitive execution paths. |
| `subprocess` / `os.system` | **DENIED** | **OS Execution**: Forbidden. Spawning shell commands is restricted. |
| `shell=True` | **DENIED** | **Command Injection Risk**: Evaluated in calls to prevent remote command injections. |
