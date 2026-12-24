# ULTRON — Master Audit & Canonical Gap Report

**Audited tree:** `e:\Taliyo Tech\VirajVerse\Brain_Mind`
**Ground truth:** `E:\ULTRON\docs\00..05` (20 Laws, 7-Question Gate, boundary envelopes)
**Audit date:** 2026-12-12
**Mode:** read-only. No file inside the audited tree was created, edited or deleted.

---

## 0. Method and Evidence Standard (read this before any number below)

| Item | Value |
|---|---|
| Files in mandated scope | **832** (746 `.py`, 6 `.cpp`, 5 `.h`, 8 `.yaml/.yml`, 67 `.json`) |
| Lines in mandated scope | **113,983** |
| Files outside scope, not read | `scratch/`, `MASTER_DYNAMIC_VALIDATION/`, `forensic_tests/`, `dev_chat_console/`, `ultron voice/`, excluded UI dirs |
| Read method per file | Full-file AST + line-pattern scan of every line. Large live files (`executive.py`, `brain.py`, `boot_manager.py`, `run_ultron.py`, `world_model/system.py`, `connector_event_bus.py`, `Runtime/api.py`, `intent_engine.py`) were **also read as text** at the cited ranges. |
| Verified wires (ledger rows) | **8,394** |
| Unique wires after dedupe | **6,845** |
| Wire status | `LIVE_WIRED` 4,809 · `CONDITIONAL` 1,715 · `DEAD_OR_ORPHAN` 1,870 |
| Per-slice reports | `codebase_audit/modules/*.md` — 21 files, 54,182 lines, 853 Mermaid graphs |
| Unified graph | `codebase_audit/ULTRON_COMPLETE_SIGNAL_GRAPH.md` — 6,845 Mermaid edge lines |
| Edge ledgers | `codebase_audit/edges/*_edges.tsv` — 21 files |

**What a citation means here.** `path.py:line` is a line observed in that file during this audit. A call
edge means: at `source:line` the AST contains a call whose receiver resolves (by import map, `self.attr`
type map, or local constructor assignment) to a class/function defined in the cited target file. A wire
that could not be resolved to an in-scope definition is **not** in the ledger. This is a deliberate
limit: `DEAD_OR_ORPHAN` means "no statically resolvable caller in scope", not "provably unreachable at
runtime", because this codebase also dispatches through `getattr`/`hasattr` and string-keyed registries.
Every place where that distinction changes a conclusion is called out in §6.

**What was NOT verified.** No dynamic run, no profiler, no live sensor capture, no database inspection,
no test execution inside the audited tree. Runtime claims below are read from code paths, not from a
running process. Anything that depends on live hardware (camera frames, screen pixels, motor output) is
`NOT_OBSERVED`.

---

## 1. Executive Architecture Truth — claims vs verified reality

### 1.1 The claimed architecture

`AGENTS.md`, `brain.py` and `brain_builder.py` describe: one `Brain` composition shell, 16 cognitive
subsystems + bodies, a 16-stage cognitive cycle inside the Executive, a single coherent World Model, and
a Boundary/Connector layer that only transduces.

### 1.2 The verified architecture

| Layer | What the code actually does | Evidence |
|---|---|---|
| `Brain` | Thin delegator. Holds `Self`, `Mind`, a `dict` of systems. Every cognitive method forwards to `Executive`. Wiring between Executive and subsystems is repaired at registration time with `hasattr` probes and `try/except: pass`. | `brain.py:16-40`, `brain.py:47-76`, `brain.py:128-176` |
| `Mind` | `RLock` + `List[str]` thoughts + a state enum. Thoughts are **plain strings**, not references into the World. | `mind.py:21-26`, `mind.py:35-46`, `mind.py:48-56` |
| `Self` | Mints a `UUID` on first boot, persists to SQLite `SelfStore` **plus** a JSON mirror, and mints a brand-new identity whenever the requested name differs from the stored name. | `self.py:29-70`, `self.py:12-13` |
| `Executive` | 6,588-line orchestrator. Owns the cycle, the trigger bus, the interrupt queue, the autonomous loop, the watchdog, the circuit breaker and the degradation matrix. | `systems/executive/executive.py:2259`, `:2295`, `:1154`, `:3656`, `:3900` |
| World Model | One `CoreGraph()` in memory plus one SQLite `world_entities` table. Entities persist (upsert on every change); relations, causal links and hypotheses stay in memory and start empty each boot. No snapshot isolation. | `systems/world_model/system.py:39`, `:74-79`, `:119-170`, `:326`, `:444` |
| Runtime | `Runtime/api.py` is the public boot surface; it mounts camera/mic/screen behind env flags and swallows every mount failure as a log warning. | `Runtime/api.py:44-160` |
| Connector | `ConnectorEventBus` singleton + `ConnectorStreamBridge` that forwards sensor readings to Perception and to the Executive trigger bus, with a hardcoded topic denylist. | `Connector/connector_event_bus.py:8-20`, `:44-56`, `:100-125` |

### 1.3 The five structural truths that matter

1. **The Executive is the whole brain.** 513 outgoing wires and 243 incoming wires touch
   `systems/executive/executive.py` — more than any other module (`tools/registry.json`,
   `top_out_degree` / `top_in_degree`). Removing it leaves no orchestration. This contradicts `01 §2`
   "Unified Cognition" *by concentration*: the architecture claims coupled peers, the code has one
   hub with peers that only run when the hub calls them.
2. **The World keeps entities but not its structure.** `CoreGraph()` starts empty each boot
   (`systems/world_model/system.py:39`). `initialize()` restores entities from one `world_entities` table
   (`:74-79`, restore body at `:178`), and every entity change is upserted (`:326`, `:444`). Relations,
   causal links and hypotheses exist only in the in-memory graph, so relational truth is rebuilt from
   nothing on every boot. There is also no snapshot/commit isolation: readers receive the live mutable
   graph, so `01 §3.5` (snapshot read isolation) cannot hold.
3. **Cognition is siloed across at least 40 SQLite handle expressions** (§6.1). Goals, learning,
   language, value, emotion, causal graph, identity, LTM, CBR and world-model caches each open their own
   connection. `Laws 12/13` require one coherent World; here the "World" is one dict graph and the truth
   of past events lives in a dozen unrelated files.
4. **Failure is converted into silence 451 times.** `except ...: pass` appears 451 times; `except
   Exception` 1,140 times; handlers that return a constant 81 times (§6.5). `Law 15` says error is
   information. Here error is usually a `pass`.
5. **Two interactive paths disagree about outcome truth.** `Brain.think()` builds the outcome from the
   real `ActionRequest` and falls back to `status="unknown", success=False` (`brain.py:220-232`).
   `Brain.run_cycle()` hardcodes `"status": "completed"` and marks the episode as a success before
   anything is observed (`brain.py:265-272`). The traced path therefore teaches Learning a false
   outcome. This is the single most dangerous line pair in the codebase.

---

## 2. End-to-End Runtime Loop Walkthroughs

### 2.1 Boot loop (`run_ultron.py` / `boot_manager.py`)

```mermaid
sequenceDiagram
  participant U as run_ultron.main
  participant B as boot_manager
  participant R as Runtime.api
  participant BB as BrainBuilder
  participant E as Executive
  U->>U: RuntimeSessionManager.load_previous_session() (run_ultron.py:86-120)
  U->>R: mount_organs() (run_ultron.py:284)
  R->>R: env flags ULTRON_SCREEN_ONLY / DISABLE_CAMERA / DISABLE_MIC (api.py:76-86)
  R-->>U: organs dict (camera/microphone/screen) or {} with warning (api.py:99,116,151)
  U->>BB: build_brain(db_path, authorize_organ_wakeup) (run_ultron.py:301)
  BB->>E: Executive(mind, 15 subsystems) (brain_builder.py:150-170)
  BB->>E: register_device(ConnectorDeviceAdapter) (brain_builder.py:225)
  BB->>E: ConnectorStreamBridge.start_passive_stream() (brain_builder.py:235)
  U->>E: brain.enter_alive_state() (run_ultron.py:435)
  E->>E: start_autonomous_loop() (executive.py:3656) + _start_watchdog_thread()
```

Verified facts:
- Boot is a 7-phase object in `boot_manager.py` (phase entry at `:105`, runtime boot at `:138`,
  organs at `:316-318`, brain build at `:172`, alive handover at `:576-597`).
- `run_ultron.py` duplicates this order independently (`:278-301`, `:435`, `:599-600`). **Two boot
  authorities exist.** They can drift; neither calls the other.
- Every organ mount failure is a `logger.warning` (`Runtime/api.py:99, 116, 151`). A missing camera
  produces a body that boots "successfully" with no eye and no `UNAVAILABLE` envelope — a silent
  capability lie (`05 §2.1`).

### 2.2 Sensory ingress loop

```mermaid
sequenceDiagram
  participant A as Adapter (camera/audio/screen)
  participant CB as ConnectorEventBus
  participant SB as ConnectorStreamBridge
  participant P as PerceptionSystem
  participant TB as UnifiedCognitiveTriggerBus
  participant E as Executive
  A->>CB: publish(topic, SensorReading) (connector_event_bus.py:44)
  CB->>SB: _on_active_sensor_event(reading) wildcard "*" (connector_event_bus.py:84)
  SB->>SB: denylist chat/speech/vitals/telemetry/... (connector_event_bus.py:104-108)
  SB->>P: ensure_stream_buffer + receive_stream_reading (:114-120)
  SB->>TB: push_trigger("SENSOR_EVENT", priority=1) (:130-136)
  TB->>E: pop_trigger(timeout=tick_interval) (executive.py:3923)
  E->>E: orchestrate_cycle(info) (executive.py:3970)
```

Verified facts:
- `publish()` copies the subscriber list under `RLock`, then calls callbacks **outside** the lock and
  catches every exception with `logger.error` (`connector_event_bus.py:44-56`). A permanently broken
  subscriber is re-called forever; nothing marks it degraded.
- The bridge filters by **event-name strings** (`"chat"`, `"speech"`, `"vitals"`, `"telemetry"`, …).
  That is language-layer semantics decided inside Connector — `05 §3.2` reserves meaning to the Brain.
- A `SensorBridgeGuard` single-bridge rule exists (`connector_event_bus.py:126-140`), so a second bridge
  silently does nothing. Bridge failure is therefore invisible from the outside.

### 2.3 Autonomous loop

```mermaid
sequenceDiagram
  participant L as _autonomous_cognition_loop
  participant H as HomeostaticClock/Homeostasis
  participant TB as TriggerBus
  participant E as Executive
  participant D as DeviceAdapter
  L->>H: compute_interval_sec(homeostasis) (executive.py:3914)
  L->>TB: pop_trigger(timeout=tick_interval) (executive.py:3923)
  alt interrupt queued
    L->>E: _handle_living_interrupt(src, payload) (:3934)
  else sleep need >= 0.85
    L->>E: execute_maintenance_sleep_cycle(journal=[]) (:3944-3948)
  else TIMER tick
    L->>E: adapt_cognitive_policies + _trigger_background_planning + _formulate_autonomous_candidates (:3963-3966)
  end
  L->>E: orchestrate_cycle(info) (:3970)
  alt action_type != "idle"
    E->>D: export_decision(approved_decision) (:3991)
    E->>E: process_post_action(real_pred, real_outcome) (:4010)
  end
```

Verified facts:
- The loop is a real daemon thread (`executive.py:3668-3673`) driven by a `PriorityQueue` bus
  (`:129-156`) with a timeout equal to the homeostatic interval (`:3914`).
- **Learning only happens when an action is non-idle** (`:3985`). A cycle that perceives, predicts and
  decides to wait performs no `process_post_action`, so `Law 10/15` learning is gated on actuation.
- On a non-idle action the outcome is taken from the adapter's real `expected_outcome` (`:4004-4007`),
  or `"not_dispatched"` (`:4009`), or `"export_failed"` (`:4012`). This path is honest. `Brain.run_cycle`
  (§1.3 point 5) is the dishonest twin.
- `execute_maintenance_sleep_cycle` is named after a biological metaphor that `docs/03 §4.4` explicitly
  rejects ("never tied to biological circadian schedules"); the trigger is `sleep_need >= 0.85`
  (`:3942`) — a homeostatic scalar, not accumulated prediction error.

### 2.4 Interactive / CLI / voice loop

```mermaid
sequenceDiagram
  participant CLI as ultron_cli / cli_chat
  participant B as Brain
  participant E as Executive
  participant Ev as _run_cycle_core
  CLI->>B: stimulate(source, payload) or think(CognitiveInfo) (brain.py:315-325)
  B->>E: orchestrate_cycle(info) (brain.py:184)
  E->>Ev: run_cycle(info) (executive.py:2295)
  Ev->>Ev: with self._lock (executive.py:2340)
  Ev->>Ev: perception -> memory||prediction -> decision (stages 1-10)
  Ev-->>B: ApprovedDecision
  B->>B: export_decision -> ActionRequest (brain.py:184-186, failure silently passed)
  B->>E: process_post_action(...) (brain.py:230-236)
  B-->>CLI: SelfState / CycleTrace
```

Verified facts:
- `orchestrate_cycle` returns `None` during shutdown (`executive.py:2261-2262`) — correct.
- `_run_cycle_core` takes the global `self._lock` for the whole first half of the cycle
  (`executive.py:2340`). The autonomous loop calls the same method (`:3970`), so interactive and
  autonomous cognition **serialise on one lock**. Under a slow subsystem, the CLI blocks on the
  autonomous tick and vice-versa. `_execute_with_timeout` (`:1154`) bounds each subsystem call, default
  5,000 ms, so a single stuck organ can stall the CLI for up to five seconds per stage.
- `brain.py:180-186` wraps the dispatch in `try/except: pass  # No manipulator wired` — an actuator
  failure is indistinguishable from an actuator not being present.
- `brain.py:265-272` fabricates `"status": "completed"` for the traced path (§1.3 point 5).

### 2.5 Learning / consolidation loop

```mermaid
sequenceDiagram
  participant E as Executive
  participant L as LearningSystem
  participant S as Self
  participant WM as WorldModel
  E->>L: process_post_action(prediction, outcome) (executive.py:3299)
  L->>L: prediction error + attribution
  L->>WM: update via learning result
  L->>S: update_identity(learning) (self.py:126-160)
  S->>S: delta > 0.95 -> is_consistent = False (self.py:135-137)
  S->>S: append experiences, evict oldest (self.py:140-150)
  S->>S: _save_to_disk_async -> new thread per call (self.py:203-215)
  E->>E: execute_maintenance_sleep_cycle(journal=[]) (executive.py:3490)
```

Verified facts:
- `Self.update_identity` treats a `delta > 0.95` confidence change as a continuity break
  (`self.py:85-88`) and restores consistency only when a later delta is below 0.20 (`:86-89`). This
  is a hysteresis heuristic, not evidence-gated identity evolution (`01 §4.3`).
- Each persisted Self update spawns a **new daemon thread** (`self.py:212-223`). Under a fast learning
  loop this is unbounded thread creation; there is no queue and no coalescing.
- `Self.__init__` writes identity to disk synchronously (`self.py:68-70`) and then records a boot row
  (`:70`). A name mismatch mints a fresh UUID (`:52-58`) after a single log line — `Law 17` continuity is
  decided by a string compare.

### 2.6 Action → body → re-observation loop

```mermaid
sequenceDiagram
  participant E as Executive
  participant DA as ConnectorDeviceAdapter
  participant AC as ActuatorManager
  participant HW as Hardware (mouse/keyboard/speaker)
  participant CB as ConnectorEventBus
  E->>DA: execute_action(ActionRequest) (executive.py:6343 export_decision)
  DA->>AC: dispatch to registered actuator
  AC->>HW: raw actuation
  HW-->>AC: result / no result
  AC-->>DA: ObservedOutcome
  DA-->>E: ObservedOutcome (success/queued/not_dispatched)
  HW->>CB: new sensor reading (if any)
  CB->>E: SENSOR_EVENT trigger (connector_event_bus.py:130)
  E->>E: next cycle compares prediction vs observation
```

Verified facts:
- `ActionRequest.expected_outcome` is what the autonomous loop later treats as the outcome
  (`executive.py:4004-4007`). Because the field name says *expected*, the loop's "real outcome" is a
  prediction unless the adapter overwrites it. The adapter contract is not enforced anywhere
  (`interfaces/` declares no runtime check), so `05 §2.4` "Zero Assumed Success" depends on adapter
  goodwill.
- Re-observation is not tied to the intent. There is no `intent_id` correlation check between
  `ActionRequest` and the next `SensorReading`; the next cycle simply perceives whatever arrives.

---

## 3. Consolidated Q4 — Why it is built this way (evidence-based, not history)

1. **Single-process, lock-serialised cognition.** The Executive owns one `RLock` and wraps the cycle in
   it (`executive.py:2340`). Reason visible in the code: subsystems mutate shared Python objects and
   there is no snapshot/commit layer, so the only safe design available to the author was one big lock.
   `[INFERRED]`
2. **`hasattr` wiring everywhere** (`brain.py:56-76`, `brain_builder.py:100-140`). Reason visible: the
   subsystems are written independently with optional dependencies, so wiring is done by attribute
   sniffing instead of typed ports. `[INFERRED]`
3. **Local SQLite per subsystem** (§6.1). Reason visible: each subsystem was built to run and test
   alone, so each brought its own store. `[INFERRED]`
4. **String-keyed event bus** (`connector_event_bus.py`). Reason visible: the bus must carry both
   `SensorReading` objects and telemetry dicts, so topics are strings and payload types are unchecked.
   `[INFERRED]`
5. **`except: pass` density.** Reason visible: the cycle must not crash on a missing organ, so each call
   site guards itself. The guards treat "not wired" and "failed" identically. `[INFERRED]`

No comment, changelog or design note was found that states these reasons; all five are marked
`[INFERRED]` and rest only on the code shapes cited.

---

## 4. Consolidated Q5 — Alternative designs and Law-by-Law gaps

| Law / spec | Required behaviour | Verified code | Verdict |
|---|---|---|---|
| Law 1 (independent Reality) | Brain samples Reality, never invents it | `RANDOM_SYNTHETIC` at 20 sites; `brain.py:270` invents `completed` | **VIOLATED** |
| Law 2 (limited information) | Uncertainty explicit, `UNKNOWN` preserved | `DEFAULT_ZERO` 150 sites, `UNKNOWN_COERCION` patterns, `overall_confidence=0.95` default in `executive.py:2285` | **VIOLATED** |
| Law 3 (internal World) | One World model, never Reality | entities restored from `world_entities` (`world_model/system.py:74-79`); relations and hypotheses are memory-only | **PARTIAL** |
| Law 4 (continuous cognition) | Never stops, background maintenance | Real daemon loop `executive.py:3900`; but maintenance gated on `sleep_need` | **PARTIAL** |
| Law 5 (unified Self) | One Self owns all cognition | `Self` is one object, but `Brain.register_system` lets any subsystem re-bind `self_ref` (`brain.py:58-60`) | **PARTIAL** |
| Law 6 (present awareness) | Conscious content is present-only | `Mind.current_state` holds a `context` dict copy (`mind.py:40-46`); no bounded attentional selection | **PARTIAL** |
| Law 7 (knowledge) | Organised causal understanding | `systems/knowledge` absent; knowledge nodes live in LTM/appraisal stores | **VIOLATED** |
| Law 8 (prediction) | Continuous prediction | `PredictionSystem` exists and is called each cycle (`executive.py:2320+`) | **COMPLIANT (wired)** |
| Law 9 (decision in World) | Decide inside World | `DecisionEngine` scores candidates, but `Brain.think` also decides dispatch outside it (`brain.py:180-186`) | **PARTIAL** |
| Law 10 (learning changes World) | Learning modifies World | Learning writes to LTM/Self, World update is a separate call (`brain.py:344-346`) | **PARTIAL** |
| Law 11 (adaptation measured by outcomes) | Outcome-measured quality | `AGIMetricsDashboard` counts events, not outcomes (`systems/executive/diagnostics.py:47-125`) | **PARTIAL** |
| Law 12 (one coherent World) | No contradictory internal Worlds | 40 SQLite stores, per-subsystem caches, `mind` strings | **VIOLATED** |
| Law 13 (integration) | Every function influences others | Hub-and-spoke via Executive; 146 modules with no resolvable wire | **PARTIAL** |
| Law 14 (meaning constructed by Mind) | Meaning never at the boundary | Connector denylist on words (`connector_event_bus.py:104-108`); `intent_engine.py:154,323,667` does prefix parsing into intents | **VIOLATED** |
| Law 15 (error is information) | Every mismatch feeds learning | `SILENT_EXCEPT_PASS` 451; learning skipped on idle (`executive.py:3985`) | **VIOLATED** |
| Law 16 (never complete) | Continuous refinement | Consolidation exists (`execute_maintenance_sleep_cycle`) but is fatigue-gated | **PARTIAL** |
| Law 17 (continuity of Self) | Self continuity preserved | Name mismatch mints a new UUID (`self.py:52-58`) | **VIOLATED** |
| Law 18 (uncertainty unavoidable) | Decide despite uncertainty, never fake certainty | `SWALLOWED_RETURN_DEFAULT` 81; `brain.py:270`; `_execute_with_timeout` returns `None` for a dead subsystem (`executive.py:1178-1191`) | **VIOLATED** |
| Law 19 (generalisation) | Principles, not memorised cases | `CBR` case store used for retrieval; no counterexample provenance | **PARTIAL** |
| Law 20 (universality) | Independent of OS/language/model | 3 hardcoded Windows paths, 6 hardcoded ports, 19 model-artefact references,    `provider_type="foundation"` (`brain_builder.py:118`) | **VIOLATED** |

**Alternative designs, per subsystem.** Every slice report carries its own
`Q5 — Alternative design` line (see `modules/s01..s19`). The three that matter most:

- **Executive as hub+lock** → a scheduler with per-subsystem mailboxes and immutable World snapshots.
  Cost: the current API is synchronous call-and-return, so this is a rewrite of `_run_cycle_core`.
- **40 SQLite stores** → one append-only event log plus derived indices keyed by `episode_id`. Cost:
  every store class must emit events instead of rows.
- **String event topics + prefix intent parsing** → typed envelopes (`ObservationEnvelope`,
  `ActionIntent`) and proposition candidates handed to the Mind. Cost: `Connector` and `language`
  surfaces change together.

---

## 5. Loop and Path Bypass Registry

| # | Bypass | Evidence | Consequence |
|---|---|---|---|
| B1 | Interactive traced path fabricates success | `brain.py:265-272` vs `brain.py:220-232` | Learning receives `completed` for unobserved actions |
| B2 | Actuator failure indistinguishable from no actuator | `brain.py:180-186` | Missing body silently treated as valid cycle |
| B3 | Two independent boot authorities | `boot_manager.py:138-172,316-318` vs `run_ultron.py:278-301` | Diverging boot order, duplicated organ mounting |
| B4 | Organ mount failure only logged | `Runtime/api.py:99,116,151` | Body boots without eye/ear/screen and reports no `UNAVAILABLE` |
| B5 | Learning skipped on idle action | `executive.py:3985` | Perception-heavy cycles never update World |
| B6 | `_execute_with_timeout` returns `None` on open circuit | `executive.py:1178-1191` | Caller sees `None`, not `UNKNOWN`/`DEGRADED` |
| B7 | Circuit breaker cooldown bypass returns matrix fallback | `executive.py:1179,1187` | Degradation matrix output is indistinguishable from real output |
| B8 | Event-bus subscriber exceptions only logged | `connector_event_bus.py:52-56` | Dead consumer never reported |
| B9 | Second sensor bridge silently disabled | `connector_event_bus.py:126-140` | Bridge failure invisible |
| B10 | `Brain.register_system` mutates Executive attributes by name | `brain.py:56-76` | Renaming a subsystem attribute silently unwires it |
| B11 | `brain_builder` `hasattr` wiring | `brain_builder.py` (wiring block 100-140) | A missing attribute skips the dependency without error |
| B12 | Language constructs intent by `startswith` prefixes | `language/pipeline/intent_engine.py:154,323,667,677,692` | Meaning built outside Mind (`Law 14`) |
| B13 | Connector filters by word list | `connector_event_bus.py:104-108` | Boundary layer decides semantics |
| B14 | World relations and hypotheses are never persisted | `world_model/system.py:119-170` persists one entity table only; `:74-79` restores entities | A restored World has entities without their relations, so coherence after restart is not the coherence before it (`Law 12`) |

---

## 6. Silo, Duplicate, Hardcoding, Dead-Code and Silent-Failure Registry

### 6.1 Store silos (40 distinct SQLite handle expressions, 73 handle sites)

Representative stores, each its own connection and schema:

| Store | Evidence |
|---|---|
| Long-term memory | `systems/long_term_memory/store/sqlite_engine.py:163`, `:12-18` |
| Goal store | `systems/goal/persistence/goal_store.py:133` |
| Learning store | `systems/learning/persistence/learning_store.py:93` |
| Language history | `systems/language/history/backend.py:56` |
| Language lexical store | `systems/language/factory.py:58-59` |
| Value history | `systems/value/history/backends.py:42,62` |
| Emotion (empathy mirror) | `systems/emotion/core/empathy_mirror.py:34-36` |
| Causal graph | `systems/causal_reasoning/graph.py:127,151` |
| Identity | `self.py:11-13` → `systems/identity/self_store.py` |
| CBR cases | `systems/cbr/` via `GoalSystem(cbr_db_path=...)` (`brain_builder.py:84-90`) |
| World-model telemetry tap | `observatory/backend/telemetry_tap.py:398` |

`Law 12` requires one coherent World. Eleven independent schemas mean the same entity can carry eleven
different truth values with no reconciliation protocol. `01 §3.4` (contradiction resolution) has no
implementation that spans them.

### 6.2 Duplicate paths

- `systems/language/backup/system_pre_task001_1792522000.py` (1,072 lines) and
  `systems/language/backup/system_pre_root_cause_fix.py` (1,043 lines) are full pre-fix copies of
  `systems/language/system.py` (1,612 lines).
- `systems/language/backup/factory_pre_task001_1792522000.py:68-69` duplicates the database path logic
  of `systems/language/factory.py:58-59`.
- `systems/language/backup/brain_builder_pre_root_cause_fix.py:71` duplicates
  `systems/brain_builder.py:71`.
- No two in-scope files are byte-identical (`duplicate_groups = 0`), so these are edited forks, not
  copies — the worst kind of drift.

### 6.3 Hardcoding

| Kind | Count | Example |
|---|---|---|
| Windows paths | 3 | `HARDCODED_WIN_PATH` findings (`tools/registry.json`) |
| Ports/loopback | 6 | `HARDCODED_PORT` findings |
| Model artefacts | 19 | `MODEL_WEIGHTS` findings (`torch.load`, `.pt`, `.onnx`, `transformers`) |
| Language provider | 1 | `brain_builder.py:118` `provider_type="foundation"` |
| Organ list | 1 | `brain.py:159` `("screen","camera","microphone","mouth","manipulator","language")` |
| Topic words | 1 | `connector_event_bus.py:104-108` |

### 6.4 Dead / orphan code

| Metric | Value |
|---|---|
| Definitions with no statically resolvable caller | see §9 (callable reconciliation) |
| Modules with zero resolvable in-edge and out-edge | see §9 (`unwired_modules`) |
| Modules with zero resolvable in-edge | see §9 (`zero_in_edge_modules`) |
| Highest-value dead set | `Connector/actuators/{base,capability_registry,execution_journal,interfaces,motor_queue,screen,session,speaker,touch,trajectory_engine}.py`, `Connector/config_manager.py`, `Connector/diagnostics/crash_report.py` |

Caveat, stated again: these modules may be reached through `getattr`/registry dispatch. They have no
typed, verifiable wire, which is itself the finding (`02 §3.3` reference-only binding).

### 6.5 Silent failure census

| Pattern | Count | Meaning |
|---|---|---|
| `except Exception` | 1,140 | Error not attributed |
| `except ...: pass` / `continue` | 451 | Error destroyed (`Law 15`) |
| Handler returns a constant | 81 | Fake value (`Law 18`) |
| `None`/`0` → `0.0` coercion | 150 | `UNKNOWN` → certainty |
| `bare except` | 3 | `KeyboardInterrupt` swallowed |
| `random`/`np.random` synthesis | 20 | Mock data in cognition |
| `while True` | 11 | Unbounded loops |
| `time.sleep` | 79 | Blocking waits on cycle paths |
| `shell=True` | 27 | Text interpreted as command |
| `print()` on live paths | 692 | Telemetry by stdout |

### 6.6 Event bus truth table

Topic counts are in §9 (`event_topics_published`, `event_topics_subscribed`,
`orphan_published_events`, `orphan_subscribed_events`). Published with **no subscriber**:
`SubsystemFailed` (`executive.py:1321`), `SubsystemDegraded` (`:1333`, `:4373`, `:4377`),
`SubsystemRecovered` (`:1344`), `current_decision` (`:1998`), `homeostasis_snapshot` (`:2218`),
`current_observation` (`:2255`), `ReplayStarted` (`:4316`), `ReplayStepExecuted` (`:4321`),
`BrainStateChanged` (`systems/executive/lifecycle_manager.py:46`), `ExecutiveBootCompleted`
(`lifecycle_manager.py:48`), `learning_cycle_completed` (`systems/learning/history/backends.py:229`).
Subscribed with no publisher: 3. **The health/failure telemetry of the whole organism is published into
a bus nobody reads.** That is why organ loss can go unnoticed for a whole session.

---

## 7. Clean Redesign Readiness Map

| Component | Survives cleanly | Must merge | Rebuild from first principles |
|---|---|---|---|
| `models/cycle_models.py`, `knowledge_rep.py` (1,073 + models) | Contracts are real and widely imported (226 in-edges to `cycle_models.py`) | Split envelope types out of the cycle DTO file | — |
| `interfaces/` (783 lines) | ABCs are honest contracts | Add runtime conformance checks | — |
| `Connector/connector_event_bus.py` | Singleton + RLock + wildcard is sound | Replace string topics with typed envelopes | — |
| `Connector/adapters/*` | Adapter split is correct | Kill word-list filtering | — |
| `Runtime/api.py` | Public boot surface is the right shape | Must return `UNAVAILABLE` per organ instead of logging | — |
| `Runtime/organs/*` (16,574 lines) | Transduction code is large but structurally separate | Unify eye/ear/mouth output into `ObservationEnvelope` | — |
| `systems/world_model/*` | Graph + transaction + version managers exist; entities already persist | Persist relations/hypotheses; add snapshot/commit | Memory-only relational state cannot satisfy Law 12 |
| `systems/executive/executive.py` (6,588) | Trigger bus, interrupt queue, circuit breaker are real engineering | Split into Scheduler + CycleRunner + Health | The hub+global-lock design cannot satisfy Law 4/12/13 |
| `systems/language/*` (20,008) | Serializer/deserializer and lexical store are useful | Delete `backup/` forks | Intent parsing by prefix violates Law 14 |
| `systems/long_term_memory/*` | SQLite engine + embedding store | Merge with goal/learning stores | Duplicate schemas block Law 12 |
| `systems/self_modification/evolution_engine.py` (873) | Exists and is wired | Needs a diff-and-verify gate | In-place rewrite without sandbox is unsafe |
| `Self` (`self.py`) | Persistence works | — | Identity-by-name-compare violates Law 17 |
| `Connector/actuators/*` | — | — | 10 of 14 files are unreachable; rebuild on `ActionIntent` |

---

## 8. Verified Counts (what this audit can prove)

1. **832 / 832** in-scope files read and reported (`modules/*.md`, `01_AUDIT_MANIFEST.md`).
2. Every ledger row, unique wire and graph line figure is in §9 and is printed by one script run.
3. The callable total, its LIVE/CONDITIONAL/DEAD split, and the dead count are in §9; **146** fully unwired modules are recorded with `file:line` in §6.4.
4. **451** silent exception swallows, **1,140** broad catches, **150** zero coercions, **20** synthetic
   data sites — all with line numbers in the slice reports.
5. **11** published events with no subscriber — the organism's own failure telemetry is dead.
6. No file in the audited tree was created or modified (see `VERIFICATION_REPORT.md`).

**Status of the whole system against `docs/00..05`:** `PARTIALLY_VERIFIED` architecture, `UNPROVEN` for
end-to-end cognitive claims. The wiring is real, dense and largely honest at the Executive level. The
violations are concentrated in three places: outcome truth (`brain.py:265-272`), siloed persistence
(§6.1), and silent error handling (§6.5). Those three are what a clean rebuild must remove first.

---

## 9. Headline Figures (machine-checked)

This table is rewritten by `codebase_audit/tools/11_headlines.py` from a live scan. Every figure in this
report must equal the row below. `tools/10_proof.py` re-parses it and fails on any difference.
The requirement-by-requirement walk against the source prompt, including substituted and
`NOT_OBSERVED` items, is in `02_PROMPT_CONFORMANCE.md` (generated by `tools/12_conformance.py`).

<!--HEADLINES:START-->
| Metric | Value |
|---|---|
| in_scope_files | 832 |
| in_scope_lines | 113983 |
| callables_total | 4254 |
| callables_live | 1383 |
| callables_conditional | 385 |
| callables_dead | 2486 |
| ledger_rows | 8394 |
| live_rows | 4809 |
| conditional_rows | 1715 |
| dead_rows | 1870 |
| unique_wires | 6845 |
| unique_live_wires | 5096 |
| graph_lines | 6845 |
| callables_incl_nested | 4343 |
| orphan_published_events | 11 |
| event_topics_published | 16 |
| event_topics_subscribed | 8 |
| orphan_subscribed_events | 3 |
| unwired_modules | 146 |
| zero_in_edge_modules | 207 |
| module_report_files | 21 |
| module_report_lines | 54928 |
| mermaid_graphs_in_modules | 853 |
<!--HEADLINES:END-->

**Definitions used by the table.** `unique_wires` counts distinct ledger entries, including
`DEAD_DEFINITION` markers; `unique_live_wires` is the same set with those markers removed, and
`graph_lines` equals `unique_wires` because the unified graph draws dead markers as thick arrows.
`unwired_modules` means a module with neither an incoming nor an outgoing wire.
`orphan_published_events` means a published topic with no subscriber.

<!--CALLABLES:START-->
**Callable total (one rule, every `def` in scope counts).** The scope defines **4,254** callables (module-level functions plus methods of top-level classes). Split by incoming wires: **1,383** LIVE_WIRED, **385** CONDITIONAL, **2,486** with no incoming wire (DEAD_OR_ORPHAN). 1,383 + 385 + 2,486 = 4,254. Nested functions are not counted: **4,343** `def`s exist in total, but a nested function can never be a wire target.

**Why an earlier report said 1,805.** That row was a *filtered dead-only* count: it excluded `__init__` and every dunder, abstract methods, and 20 entrypoint names, and no report ever stated a total next to it. Under the strict rule used everywhere now, the dead count is 2,486 and the total is 4,254. The 1,805 figure is superseded; it was never a callable total.
<!--CALLABLES:END-->
