# Universe #1 Mission Control: Live Verification Console Specification

## 1. System Vision & Core Purpose

This user interface is **not** being built for client demonstrations. It is **not** a marketing dashboard, a production consumer UI, or a standard technical debugger. 

This UI is a **Live Verification Console**. Its primary objective is to visually verify, inspect, and benchmark the execution behavior of the AI **Brain**, **Connector**, and **Runtime** subsystems.

> **"Nothing should happen inside Universe #1 without this console being able to explain it."**

### Core Verification Principles:
1. **Truth Over Visuals**: Beauty is secondary. Truth, observability, replayability, and correctness are primary. Every visual element must exist to verify, debug, benchmark, or explain the cognitive cycle. No decorative elements or fake metrics.
2. **Absolute Verification**: If the verification stage fails or is incomplete, the cycle status is strictly marked as **FAILED**. Under no circumstances will the console report a false positive ("fake success").
3. **Non-Intrusive Observation**: The UI never connects directly to the Brain. It consumes broadcasted state packets unidirectionally:
   $$\text{Brain} \longrightarrow \text{Telemetry Gateway} \longrightarrow \text{Verification Console (UI)}$$
   This guarantees that the monitoring layer never blocks, delays, or alters the execution of the cognitive cycle.

---

## 2. Observer Layout Panels & Developer HUD

To accommodate both human-grade storytelling and protocol-grade sequencing, the layout is split into two visual systems: the **Verification Console Layout** and the **Developer HUD (Heads-Up Display)**.

### 2.1 Simulation Status Badge
Displayed at the top of the interface:
```
┌──────────────────────────────────────────────────────────┐
│ STATUS: SIMULATION MODE (Dummy Runtime Active)           │
├──────────────────────────────────────────────────────────┤
│ • Brain:     REAL                                        │
│ • Connector: REAL                                        │
│ • Runtime:   SIMULATED (Dummy OS Environment)            │
└──────────────────────────────────────────────────────────┘
```

### 2.2 Developer HUD Overlay
A toggleable overlay panel displaying raw protocol diagnostics and verification state variables:
```
┌────────────────────────────────────────────────────────────────────────┐
│ 🛠️ DEVELOPER HUD (HEADS-UP DISPLAY) OVERLAY                            │
├────────────────────────────────────────────────────────────────────────┤
│ Current Mission ID:       #A18F92D                                     │
│ Cognitive Cycle ID:       #2,542,117                                   │
│ Event Sequence Number:    #000342                                      │
│ Packet Number:            #10492                                       │
│ Telemetry Health:         100% (Steady Tick Rate)                      │
│ Unknown Events Count:     0                                            │
│ State Transition Status:  🟢 VALID                                     │
│ Event Order Validator:    🟢 PASS                                      │
│ Verification Coverage:    100%                                         │
│ Session Duration:         00:42:15                                     │
└────────────────────────────────────────────────────────────────────────┘
```

### 2.3 Anomaly Simulation Inputs
A testing widget enabling manual fault injection and UI toggles:
*   `[ Fail Next Command ]` $\rightarrow$ Simulates verified execution failure.
*   `[ Disconnect Phone ]` $\rightarrow$ Drops adapter ADB/socket connection.
*   `[ Crash Runtime ]` $\rightarrow$ Simulates process termination.
*   `[ Slow Network ]` $\rightarrow$ Injects 3000ms latency into handshakes.
*   `[ Permission Denied ]` $\rightarrow$ Simulates refusal of OS accessibility request.

---

## 3. Runtime Verification Philosophy

The cognitive architecture guarantees that the **Brain** and the **Connector** are *always real*. 
The execution **Runtime** operates in one of two modes:
1. **Dummy Runtime (Simulation)**: Simulated OS environment that responds to commands based on state modeling.
2. **Real Runtime (Future)**: Real operating system accessibility APIs (Android ADB, Windows Automation, Linux terminal adapters).

The Verification Console and the Brain behave identically under both runtime models. The only difference is where the execution result originates.

> [!IMPORTANT]
> **Golden Rule of Simulation:**
> **The Dummy Runtime must never generate fake success responses. Every simulated execution must produce a realistic outcome, and that outcome must be validated against the expected result before being reported to the Brain. The Brain must receive the same response structure regardless of whether the Runtime is simulated or real.**

### 3.1 Dummy Runtime Execution Flow
Rather than returning an instant "OK", the Dummy Runtime simulates each functional step of the task before performing verification:
*   **Mission: Open WhatsApp**
    1. Parse command payload.
    2. Simulate device wake-up and home screen state.
    3. Verify target window handler creation: `WhatsApp Window Open`.
    4. Confirm outcome. Return state payload.
*   **Mission: Send Hello to Aman**
    1. Verify current context: `WhatsApp Open = True`.
    2. Simulate contact search query: `Chat Found = True`.
    3. Input characters: `Message Typed = "Hello"`.
    4. Trigger target input handler: `Message Sent = True`.
    5. Perform accessibility verification state check. Return success.

### 3.2 Unified Telemetry Payload to Brain
Whether the runtime is simulated or real, the payload packet returned to the [Connector](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/Connector) and processed by the [Brain](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/brain.py) must remain identical:

```json
{
  "status": "SUCCESS",
  "verified": true,
  "device": "Android",
  "execution_time": 0.21,
  "reason": "Target application successfully active and visible."
}
```

---

## 4. Outcome Verification Model

For every execution cycle, the Verification Console compares the **Expected Outcome** against the **Actual Outcome**. 

```
┌─────────────────┐       ┌─────────────────┐       ┌─────────────────┐
│    EXPECTED     │ ───►  │     ACTUAL      │ ───►  │     RESULT      │
│  State Query    │       │ Telemetry State │       │   PASS / FAIL   │
└─────────────────┘       └─────────────────┘       └─────────────────┘
```

### 4.1 Visual 3-Box Component
Every active task outputs a direct comparison card containing three distinct visual boxes:

*   **Example 1: Open Chrome (Success)**
    *   `Expected`: `Chrome Running`
    *   `Actual`: `Chrome Running`
    *   `Result`: `PASS`
*   **Example 2: Close Chrome (Failure)**
    *   `Expected`: `Chrome Closed`
    *   `Actual`: `Chrome Still Running`
    *   `Result`: `FAIL`

### 4.2 Smart Verification & State Convergence
If the system is already in the target state when a command is issued, the verification logic must handle it intelligently rather than retrying:
*   *Command*: `Open Chrome` (while Chrome is already open)
*   *Expected state*: `Chrome Running`
*   *Actual state*: `Chrome Already Running`
*   *Decision*: `PASS`
*   *Reason returned to Brain*: `"Target application already running. Desired state already converged."`

### 4.3 Human vs. Technical Verification UI Examples

| Scenario | Mode | Expected | Actual | Result | Diagnostics / Reason |
|---|---|---|---|---|---|
| **Chrome Launch** | Human | `"Chrome should be open."` | `"Chrome is open."` | `Success` | `Converged in 0.12s` |
| **Chrome Launch** | Engineer | `CHROME_PROCESS_ACTIVE` | `CHROME_PID_3924_ACTIVE` | `PASS` | `Target state converged.` |
| **Send Message** | Human | `"Message delivered."` | `"Message typed only."` | `Failed` | `Send button not pressed.` |
| **Send Message** | Engineer | `MESSAGE_STATUS_SENT` | `INPUT_TEXT_POPULATED_ONLY` | `FAIL` | `VERIFY_STATE_TIMEOUT: BTN_SEND_CLICK` |

---

## 5. Confidence, Explanation & Cognitive Heartbeat

Every task execution ends with a summary panel mapping verification metrics, explanation logs, and execution sources:

```
┌────────────────────────────────────────────────────────────────────────┐
│ 🌟 CONFIDENCE & EXPLANATION PANEL                                      │
├────────────────────────────────────────────────────────────────────────┤
│ Mission ID:          #A18F92D                                          │
│ Brain Cycles Total:  2,542,116       | Current Cycle ID: 2,542,117      │
│ Expected Outcome:    WhatsApp should become active.                    │
│ Actual Outcome:      WhatsApp became active.                           │
│ Confidence Rate:     100%                                              │
│ Verification State:  🟢 PASS                                           │
│                                                                        │
│ Why? (Brain Explanation)                                               │
│ "I used WhatsApp because you usually message Aman there."              │
│                                                                        │
│ Confidence Timeline:                                                   │
│ [Understanding: 98%] ──► [Planning: 95%] ──► [Decision: 100%]          │
│                                                                        │
│ Simulation Source:   Dummy Android Runtime                             │
└────────────────────────────────────────────────────────────────────────┘
```
*When switching to a real OS connection, only the last metadata line updates (`Simulation Source: Real Android Runtime`). The logic structures of the Brain, Connector, and UI elements remain unchanged.*

---

## 6. Task Execution, Queueing & Live Graph Mapping

### 6.1 Command Queue Management
The system processes sequential instructions using a prioritized execution queue visualizer.
*   **State Transitions**: `Waiting` $\rightarrow$ `Running` $\rightarrow$ `Completed` | `Cancelled`.
*   **Visual Queue**:
    ```
    [ Running ] Open Chrome (Task #402)
    [ Waiting ] Open VSCode (Task #403)
    [ Waiting ] Open WhatsApp (Task #404)
    [ Waiting ] Shutdown Laptop (Task #405)
    ```

### 6.2 Parallel Tasks Monitoring
Displays concurrent executions on multiple distinct targets in real-time.
```
┌────────────────────────────────────────────────────────────────────────┐
│ 📱 MULTI-TARGET PARALLEL RUNS                                          │
├────────────────────────────────────────────────────────────────────────┤
│ Laptop:  [ Running ]   Mission: Copy Code Files (Progress: 40%)        │
│ Phone:   [ Completed ] Mission: Open WhatsApp                          │
│ Robot:   [ Waiting ]   Mission: Grab Coffee Mug                        │
└────────────────────────────────────────────────────────────────────────┘
```

### 6.3 Cancellation & Safe Rollback
*   Triggered when the user says `"Stop"` or `"Cancel current mission"`.
*   The UI updates status immediately: `Mission Cancelled`.
*   **Safe Rollback Engine**: The UI monitors rollback checkpoints as the runtime reverts changes to restore stable environmental states:
    ```
    [Rollback] Terminating Chrome window... [OK]
    [Rollback] Restoring focus to previous app... [OK]
    [Rollback] Rollback Completed. System safe.
    ```

### 6.4 Pause / Resume State Machine
*   If user says `"Pause"`, progress freezes: `Brain: PAUSED` and `Runtime: PAUSED`.
*   If user says `"Continue"`, execution resumes from the exact frozen step.

### 6.5 Granular Progress Tracker
For long-duration operations (like file copy, app installs, or database transfers), the console renders a real-time progress bar mapping:
`Copy File: 0% ──► 20% ──► 40% ──► 80% ──► 100% [Completed]`

### 6.6 Multi-Step Mission & Verification Tree
Renders granular subtasks linearly and checks them off as each succeeds:
*   `Goal: Send Message to Aman`
    1.  `[PASS]` Open Chrome
    2.  `[PASS]` Open Gmail
    3.  `[PASS]` Authenticate/Login
    4.  `[PASS]` Compose Email
    5.  `[PASS]` Send
    6.  `[PASS]` Verify Delivery

### 6.7 Dependency Tree
Renders hierarchical requirements pathfinding node mappings before starting execution:
```
[Send Message]
   └── [Need Phone]
         └── [Need WhatsApp]
               └── [Need Chat]
                     └── [Need Keyboard]
                           └── [Need Send Button]
```

### 6.8 Alternative Plan Branching (Plan A/B/C)
If a primary path fails, the console visually depicts failover to fallback strategies:
```
[Plan A: Chrome] ────► 🔴 FAIL (Chrome Binary Not Found)
      │
      ▼
[Plan B: Firefox] ───► 🟢 PASS (Firefox active)
      │
      ▼
[Plan C: Edge] ──────► ⚪ Not Needed (Plan B converged)
```

### 6.9 Live Cognitive Graph Visualizer
The central screen renders a live dynamic node graph showing the active path of the cognitive process:
```
[Voice Input] ──► [Perception] ──► [Memory Recall] ──► [Prediction] ──► [Decision] ──► [Connector] ──► [Runtime]
```
Nodes pulse while executing logic, and green telemetry packets are animated moving across the lines between components.

### 6.10 Live Architecture Map
Renders the complete physical pathing from the high-level Brain down to the exact action execution line:
```
[Brain Container] ──► [EventBus Connector] ──► [Android Runtime] ──► [ADB Adapter] ──► [WhatsApp Process] ──► [Target Chat]
```

---

## 7. Subsystem Safety, State Validation & Watchdogs

### 7.1 State Transition Validator
This background parser monitors sequential execution logic. If any required stage is skipped, the UI immediately raises a warning:
*   *Correct Sequence*: `Listening` $\rightarrow$ `Understanding` $\rightarrow$ `Planning` $\rightarrow$ `Decision` $\rightarrow$ `Execution` $\rightarrow$ `Verification`
*   *Anomalous Jump*: `Listening` $\rightarrow$ `Execution`
*   *Console Alert*: `⚠️ INVALID STATE TRANSITION: Planned states skipped.`

### 7.2 Event Dependency Validator (Sequencing Check)
Enforces logical ordering rules. If a dependency payload arrives out of order, the validator flags the error:
*   *Dependency Rule*: Verification cannot execute unless the runtime reports execution completion.
*   *Anomalous Order*: Verification telemetry frame arrives before Connector acknowledges command dispatch.
*   *Console Alert*: `🚨 SEQUENCE ERROR: Verification payload received before Execution confirmation.`

### 7.3 Unknown Event Handler
If the Brain emits an unrecognized telemetry event (due to backend updates), the UI console handles it gracefully without crashing:
`❓ Unknown Event [EVENT_XYZ_TRIGGERED] Stored Successfully. Waiting Mapping...`

### 7.4 Telemetry Loss Detection Watchdog
A watchdog timer monitors incoming WebSocket signals. If no ticks are received for > 200ms, the display notifies the user without crashing the interface:
`🟡 Warning: Waiting for Brain... No telemetry received within 200ms.`

### 7.5 Clock Synchronization Monitor
Measures time differences and drift skew across the system boundaries:
*   `Brain offset`: `+1ms`
*   `Connector offset`: `0ms`
*   `Runtime offset`: `-3ms` (Synchronization: Stable)

---

## 8. Verification Coverage, Benchmarks & Analytics

### 8.1 Verification Coverage Meter
Displays coverage metrics indicating what percentage of the execution chain was actively tested and verified:
```
┌──────────────────────────────────────────────────────────┐
│ 📊 VERIFICATION COVERAGE METER                           │
├──────────────────────────────────────────────────────────┤
│ • Overall Mission Verification: 100%                     │
│ • Brain Subsystem Check:        100%                     │
│ • Connector Translators:        100%                     │
│ • Runtime Executions:           100%                     │
│ • Outcome Verifications:        100%                     │
│ • Recovery Fallback Tests:      100% (or N/A)            │
└──────────────────────────────────────────────────────────┘
```

### 8.2 Delay & Latency Benchmarks (Live)
Provides detailed millisecond execution breakdowns across boundaries:
*   `Brain Latency`: `35ms`
*   `Connector Latency`: `8ms`
*   `Runtime Latency`: `12ms`
*   `Total Latency`: `55ms`

### 8.3 Latency Comparison Component
Compares current performance with historical latency marks to verify optimizations:
*   *Command*: `Open Chrome`
*   *Yesterday*: `320 ms`
*   *Today*: `190 ms` (`40.6% Improvement`)

---

## 9. Anomaly & Testing Engines

### 9.1 Fault Injection Engine
A developer panel enabling simulated physical interruptions to test engine resilience:
*   `Phone Lost` $\rightarrow$ Simulates immediate connection loss. Checks if Brain pauses and prompts retry.
*   `Network Lost` $\rightarrow$ Cuts off adapter communications. Checks if Connector catches transport errors.
*   `Runtime Crash` $\rightarrow$ Terminates simulated runtime. Checks if Safe Rollback executes.

### 9.2 Scenario Runner
Allows triggering batch automated tests. A single click executes 1000+ scenarios and generates metrics:
```
Scenario: Open WhatsApp ──► Disconnect Phone ──► Reconnect ──► Retry ──► Verify ──► PASS
[ Run Automated Test Suite (1200 Scenarios) ] 
Current Run: Scenario #412/1200 [ Running... ]
```

---

## 10. Session Recording, Replay & Storage Specs

### 10.1 Packet-Level Event Recorder
Saves raw WebSocket data packets. Replaying reads directly from this serialized database:
*   *Event Data Snap*:
    ```json
    { "timestamp": 1783683731.42, "event": "INTENT_CLASSIFICATION", "cycle": 2542117 }
    ```

### 10.2 Failure Screenshot Recorder
The system automatically captures and saves the interface screenshot frame whenever any task fails.
*   *Fail Record Saved*: `[10:12:15] Task #A18F92D FAILED. Screenshot captured: e:/Taliyo Tech/VirajVerse/Brain_Mind/dist/screenshot_A18F92D.png`

### 10.3 Timeline Movie & Replay
A horizontal movie timeline with scrubbing control. Dragging the slider pauses live frames and replays the exact state coordinates matching that timestamp.
*   *Sequence*: `10:11:11 Voice Input` $\rightarrow$ `10:11:12 Thinking` $\rightarrow$ `10:11:13 Execution` $\rightarrow$ `10:11:14 Verified`

### 10.4 Search, Filters & Export
*   **Search EVERYTHING**: Input parses and returns logs, replays, and mission details containing queries (e.g. searching `"Aman"` returns all WhatsApp chat logs, verify events, and past commands referencing Aman).
*   **Logs Filters**: Toggles to filter timeline lists: `[x] Errors` | `[x] Warnings` | `[x] Recovery` | `[x] Success`.
*   **Failure Replay Mode**: Scrub selector that locks only to failed commands in the history database.
*   **Session Export**: Single-click downloads history records format options: `[ Export JSON ]` | `[ Export Markdown ]` | `[ Export CSV ]`.

---

## 11. Architectural Data Flow & Payload Schemas

### 11.1 Telemetry Client Pipeline

```mermaid
graph TD
    A[Cognitive Engine Class: brain.py] -->|Post Events| B[EventBus Pub/Sub]
    B -->|Subscribe & Filter| C[Gateway Server: brain_ws_server.py]
    C -->|Broadcast JSON Over WS| D[Verification Console UI]
    D -->|Render Live Flow & Checklist| E[12 UI Sections]
```

### 11.2 Telemetry Payload Sample
```json
{
  "cpu_usage_pct": 12.4,
  "ram_usage_mb": 5120.0,
  "tick_count": 521,
  "events_today": 1542,
  "commands_today": 231,
  "success_today": 228,
  "fail_today": 3,
  "brain_latency_ms": 35,
  "connector_latency_ms": 8,
  "runtime_latency_ms": 12,
  "active_locks": ["camera"],
  "simulation_mode": {
    "runtime": "simulated",
    "phone": "simulated"
  }
}
```
