# ULTRON AGI — Architecture, Verified State & Phase-wise Fix Plan
> Audience: any LLM/agent contributor. Read this before touching code.
> Scope: `E:\Taliyo Tech\VirajVerse\Brain_Mind` (systems 437 py / 20 folders / 100 subfolders).
> Rules: no philosophy-change, no loop/Connector/body-logic edits without approval. Every fix needs parse-OK + targeted-proof + gate-regression 10/10.

## 1. What this system is (100 words)

ULTRON is a frozen-core cognitive engine (Brain) + hardware nervous system (Connector) + dynamic bodies (Runtime).
Brain runs a 16-stage cognitive cycle (sense→attend→comprehend→remember→simulate→want→value→decide→speak→act→learn),
sleeps (prune/reflect/compress/dream/curiosity/morning), and evolves parameters across restarts via SQLite stores.
Design law: Brain never changes for hardware; hardware adapts via Connector. LLM is an **external tutor-tool**,
never the cognition engine — language pipeline is offline-first (foundation → tutor → gap).

## 2. Layer map + human analogy

| Layer | Human analogy | Code home |
|---|---|---|
| Senses (Eye/Ear) | Retina/cochlea → V1 | `Runtime/organs/eye|ear`, `Connector/adapters/*` |
| Nervous system | Spinal cord + nerves | `Connector/connector_event_bus.py`, `Runtime/connector/` |
| Perception/Attention/WM/WorldModel | Visual cortex / thalamus gate / scratchpad / atlas+git | `systems/perception|attention|working_memory|world_model` |
| Prediction/Goal/Decision/Value/Causal | Cerebellum / PFC drives / judge / economist / doctor's if-then | `systems/prediction|goal|decision|value|causal_reasoning` |
| Identity/Emotion/Learning/LTM/Metacognition/Maintenance | Ego / limbic / hippocampus / cortex / self-review / sleep | `systems/identity|emotion|learning|long_term_memory|metacognition|maintenance` |
| Language | Broca/Wernicke + inner-speech monitor | `systems/language` (66 py, 16 subfolders — biggest) |
| Executive/Brain/Self/Mind | Prefrontal / skull / autobiography / workspace | `systems/executive`, `brain.py`, `self.py`, `mind.py` |
| Bodies | Any device (laptop/phone) | `Runtime/bodies`, `Runtime/drivers` |
| Self-modification | Epigenetic governor + immune clamps | `systems/self_modification` (store + clamps) |
| Tools (helpers, not brain) | Glasses/microscope | YOLO/MediaPipe/OCR/Whisper/MiniLM (local), Edge-TTS (online w/ offline fallback) |

```mermaid
flowchart LR
    HW[Hardware] --> AD[Connector adapters]
    AD --> ORG[Organs: eye/ear process]
    ORG --> BUS[ConnectorEventBus]
    BUS --> BR1[ConnectorStreamBridge --> Perception]
    BUS --> BR2[RuntimeConnectorBridge --> Executive trigger]
    BR1 --> CYC[16-stage cycle]
    BR2 --> CYC
    CYC --> ACT[Action: mouth/manipulator]
    CYC --> LRN[Learn: LTM + evolution_store]
    LRN -.->|next boot hydrate| CYC
```

## 3. Canonical flows (verified with file:line)

**Sense ingress:** `Connector/adapters/camera.py:158` / `screen.py:314` / `audio.py:228` → `Eye|Ear.process_measurement_stream()` →
` ObservationPacket` → bus → bridges → `Perception.receive_stream_reading` (`systems/perception/system.py:472`).
Screen→Eye needs `connect_eye()` wired in `Runtime/api.py:126` (fixed Phase 2).
**Cognition (16 stages):** `run_cycle` 1–10 (`executive.py:2101+`) + `export_decision` 11–13 (`:4494`) + `process_post_action`
14–16 (`:2928`). Trace path collapses 12–16 (known; use run_cycle for fidelity).
**Learn→persist→evolve→hydrate:** `learning.process_feedback` → LTM WAL queue → sleep drains → `DreamConsolidation` →
`evolution.consolidate_experience` (`executive.py:3214`) → `evolution_store.db` → next-boot `hydrate_subsystems`
(`brain_builder.py:289`). Live proof: 14 params v3 → 17 v6, history 42→167 across runs.
**Boot→ALIVE:** `wake_brain_v3.py:304` → `boot_manager.py:71` 8-phase → 16-probe POST → supervisor → first thought.
Full boot verified live (18.77s, POST 16/16, ALIVE, sleep→re-awake, exit 0).

## 4. DONE and verified (do not regress)

Mock 40/40 clean; hardcoded-msgs 18/20 (2 `[SIMULATED]` kept); silent-failure critical 20+ (fault+retry+DEGRADED);
temporal index O(1) + UUID normalize; delta-only persist + delete-fault-log; watchdog dynamic threshold + real
lock-detect; honest harness (`sys.exit(failures)`); B6 zero; requirements 58-pinned; primitives re-export;
depth aliases; face gate + YuNet loader; evolution mismatches fixed; JSON cleanup (hot-state→SQLite, atomic
writes, diagnostics cap 20, secrets→`config/` + WS auth).
Gates green (all run with `.venv\Scripts\python.exe`): integration 10/10 (TEST 8 ~2–4s warm, env-dependent),
goal 30/30, language 20/20 offline, Phase 1 (4 scripts) + Phase 2 (5 scripts) proofs, wakeup 8-phase.
**Preserved intentionally:** sleep-bridge direct import (`executive.py:356`), 2 sim messages, frozen-dataclass
replace-pattern. Touch only post-wakeup-stability.

## 5. What MUST be fixed (verified bugs, ordered)

**P0 — Language wiring (LANGUAGE_FIX_NOW.md, 7 items):**
1. `generate_first_thought` always None (`system.py:154-165` wrong fields `raw_text`/str-session, `output_text` vs
   `output.output_text`). Done-state: real string or honest-None.
2. Dangling lookups (`executive/world_model/perception/long_term_memory` never registered) → live-visuals `[]`,
   image-payload None, LTM-fallback dead, `ground_command` blind. Done-state: all resolve in default boot.
3. Context-confusion (`execute(input,context)` vs `input_data.context`) → translation never fires, intent loses WM.
   Done-state: single source.
4. Dead validators/exceptions (prompt/provider/session/schema never called; `SessionNotFoundError`/`ProviderAdapterError`
   never raised). Done-state: every validator has a caller; providers raise specific types.
5. Unread config (7/8 provider fields + 4 base fields; timeout `12s` hardcoded). Done-state: every field read or removed.
6. Budget/health wiring (3/4 states ignored, self-caught exceptions, `getsizeof` RAM, fake GREEN/0). Done-state:
   behavior per state, exceptions propagate typed, real RSS.
7. Misc guards (`None`-derefs, shared-dict leak, dead gate checks 2–3, `except:pass`). Done-state: honest-error/gap.
**P1 — Language muscles (REMAINING_PLAN):** vectors-first routing (29 regex sites), Hindi first-class, thresholds→evolution,
clarification fully on realizer, provider extraction (decision-side tool-protocol FIRST, then cut fallback link —
never cut first or offline gaps go mute).
**P2 — Forensic batch:** world-restore type-loss, WM goal-lock jam, attention novel-boost, metacognition/emotion persist
(done via evolution_store — verify), trace-12-16 stubs, two-loops→one, primitives gap, face wire-or-remove, depth
name truth, local TTS decision, TEST-8 warm timing, dream_drive/human-cap notes, 178 low-guard counters.
**P3 — World proof:** ARC-AGI harness (offline) + novel-task adaptation protocol (unseen task, time-to-competence vs
human + plain-LLM baseline, raw logs). Internal gates are engineering health, NOT AGI proof.

## 6. Definitions (use these words only this way)

- **Policy:** tunable value in config/registry/weights/evolution, changed without code edit. **Hardcoded rule:** literal
  in logic (list/string/number) needing code edit. Only policies may govern behavior.
- **Grounded:** composed from live substrate (entities/context/LTM/realizer), never static literal. **Canned:** fixed
  string returned by keyword match — forbidden for answers (slot-f-strings allowed only as realizer-failure fallback).
- **Gap:** registered `LanguageKnowledgeGap` + honest uncertainty text. **Fake-ack:** banned (`Understood/OK` on unknown).
- **PASS:** real assert on behavior + `sys.exit(failures)`; exact-string asserts banned (circular). Exit code is the certificate.
- **Evolution:** versioned, clamped, history-audited param change via runs. Hand-filled values are NOT evolution.

## 7. Tests to use (all via `.venv\Scripts\python.exe`)

- Master: `real_tests/dynamic_executive_integration_test.py` (10/10, honest table + exit code).
- Subsystem: `Forensics/tools/goal_deep_forensic_suite.py` (30/30), `scratch/test_offline_20_questions.py` (20/20 offline).
- Targeted: `scratch/test_phase1_*.py` (4), `scratch/test_phase2_item_*.py` (5), `scratch/test_json_state_*.py` (4),
  `scratch/test_{vector_intent,htn_cbr,phase4_hydrate,phase3_sharir,phase4_live_wakeup}.py`.
- Wakeup: `scratch/test_phase4_live_wakeup_cycle.py` (8-phase + sleep + re-awake).

## 8. Contributor prohibitions (hard rules)

1. No new canned answer branches; no new keyword lists (use vectors + tutor-learn).
2. No `except: pass` on fail paths (log + fault + fallback-path).
3. No fake-GREEN/0 defaults; missing = log + gap/degraded.
4. No lowering timeouts/thresholds to make tests pass; no exact-string asserts.
5. No touching `executive.py:356`, seeds, or loop/Connector/body logic without wakeup-stability + approval.
6. No new `.db` (reuse `evolution_store.db`); no new JSON state (SQLite or tmp→rename atomic).
7. Every fix: parse-OK → targeted-proof → gate 10/10 → next. Gate breaks = stop.

```mermaid
flowchart TD
    P0[Phase 0: wiring LANGUAGE_FIX_NOW 7 items] --> P1[Phase 1: muscles - vectors, Hindi, thresholds, clarifier]
    P1 --> P2[Phase 2: provider extraction - protocol, proof, cut, shift]
    P2 --> P3[Phase 3: forensic batch P2-list]
    P3 --> P4[Phase 4: runs - evolve, hydrate-diff, wakeup-live]
    P4 --> P5[Phase 5: world proof - ARC + novel-task]
```

## 9. Subsystem catalogue (all 20 folders, 437 py, 100 subfolders)

**language (66 py, 16 sub):** orchestrator `system.py` (10-step execute + 7A/7B/7C); pipeline 12 (ingest→semantic→coref→vectors→
intent `0.65+risk`→planner→clarify→prompts→ground→validate→format); foundation L1-L7 (meaning→lexicon→morphology/grammar→
realizer→policy→dialogue→acquisition); providers external (reasoning failover, translation single-key); grounding bridge
offline verb→actuator; history SQLite WAL; validation 7 zero-trust + 4 boolean; budget/health/hooks/config/models/interfaces.
**goal (44 py, 7 sub):** 13-14 seeded sovereign drives + emergent `investigate_*`; registry forest + hierarchy + prioritizer
(weights) + arbiter + HTN/CBR planner + tracker + SQLite `goals.db`; curiosity multiplier on uncertainty.
**decision (40 py, 13 sub):** 15-stage decide (candidates→risk/opp/tradeoff/policy/confidence→evidence→score→safety-veto→
rank→explain→replay-hash); learned-evidence bounded adjust; deterministic replay.
**learning (39 py, 13 sub):** 4 engines (skill/knowledge/policy/concept) + error analysis + dream consolidation + evidence
store (`learning_evidence.db`, PROMOTE_THRESHOLD=3) + retry queue.
**world_model (37 py, 8 sub):** entity continuity (ID/space, not labels), version/rollback 1000, conflict degrade-resolve,
temporal decay, 5 indexes, SQLite `world_memory.db`, do-calculus/counterfactual stubs.
**executive (36 py, 2 sub):** 16-stage orchestration, homeostasis clock, trigger/interrupt buses, watchdog (dynamic threshold +
real lock-detect), sleep cycle (forget/reflect/compress/curiosity/dream/morning), lifecycle manager, device adapter.
**value (34 py, 10 sub):** constraints (hard veto + soft degree) → risk/safety → preference → cost/benefit → tradeoff
(Pareto) → penalized aggregate; weighting registry + `adjust_weight`; degraded-honest fallback.
**identity (32 py, 18 sub):** 10-stage pipeline, drift bound (`0.01/0.95`), LOCKED states, creator-auth, SQLite
`self_identity.db` (7 tables); `audit_decision` vetoes risky actions.
**prediction (27 py, 2 sub):** 6 predictors (motion/human/env/device/state/relation) + ToM belief-tracker + episodic
simulator + confidence fusion + budget fallback; live-calibrated human tables; load-adaptive horizon.
**long_term_memory (23 py, 5 sub):** 3 stores (episodic/semantic/procedural) + 6 indexes + 13-stage acquisition pipeline +
WAL staging queue + abstraction/generalization; `ltm_memory.db`; write-path probe.
**perception (8 py, 6 sub):** sensor/adapter registries (hot-plug), vision (YOLO+OCR budgets) + audio (dB gates) + fusion
(trust×quality) + builder with semantic firewall (`entity_<hash>`, labels never truth).
**emotion (8 py, 1 sub):** PAD + drives + OCEAN, Plutchik map, empathy 75/25 acoustic-first, vocal affect params,
JSON→SQLite mood trajectory (migrated); decay to baseline.
**maintenance (7 py, 0 sub):** dream REM replay, reflection (error>0.25→rules), pruning, compression funnel, risk-gated
curiosity, morning agenda; policy file now exists (`policy.py` + manager).
**metacognition (6 py, 0 sub):** explicit UNKNOWN, calibration (claimed−actual), boundary (≥2 encounters + 0.35),
velocity trends, help-seeking; persists via evolution_store snapshot.
**working_memory (6 py, 0 sub):** reference-handles only (zero-copy), decay-prune, GoalNode lock + terminal auto-unlock,
capacity 2000 + evolve, transactional + disk persist.
**causal_reasoning (4 py, 1 sub):** 22 bootstrap priors + lift-discovery + Hebbian reinforce + sleep decay + Pearl
observe/do/counterfactual + transitive deduction; `causal_memory.db`.
**self_modification (3 py, 0 sub):** `ExperienceEvolutionStore` (versioned params + history + meta/mood tables, WAL) +
`ExperienceEvolutionEngine` (boot-hydrate + sleep-consolidate, EMA + clamps) + constitutional ceilings.
**common (2 py, 0 sub):** RSS estimator + package init only.
**attention (13 py, 2 sub):** 7-score engines (saliency/novelty/priority/goal/identity/WM/confidence) + WTA + starvation
boost + interrupt preemption + transactional rollback.
**primitives (0 py):** EMPTY — canonical re-exports live in `__init__.py` (AtomicPrimitive, PrimitiveRegistry from goal planner).
**Root (2 py):** `brain_builder.py` (15-system build + freeze + hydrate + bridges) + `__init__.py`.

## 10. Hardcoded inventory summary (where chatbot-fat lives)

Senses: dB-gates, trust-weights, detector budgets, near/far meters, switch-cost, urgency gates, GoalNode-lock rule,
top-K templates, belief-weights, decay tables, spatial grids. Thought: intent-map numbers, horizons, 4-method library +
word-chains, sovereign scores, CBR weights, candidate/risk/evidence formulas, 22 causal links + bins. Heart-mind: scoring
formulas, Plutchik/Big5/keyword lists, vocal maps, doctrine strings, 3 prompt templates + identity prompt, 8 canned
clarifications, RISK_MAP + thresholds, stopwords/safety lists. Learning: engine rates/windows/caps, retrieval weights +
alias map, bins/decays, risk keywords + canned steps. Control: sim strings, 16-verb map + 10-noop, telemetry fallback MB,
scattered magic numbers, leak/health literals, wiring literals (`cam_0`, `production`). Rule: each becomes policy
(config/registry/weights/evolution + clamp) or learned (tutor→store), in P1/P4 order above.

## 11. Acceptance criteria per phase (done = all true)

**Phase 0:** `generate_first_thought` returns real-or-honest-None on both inputs; all 4 providers resolve in default boot;
single context source (translation fires, intent sees WM); every validator has ≥1 caller; providers raise typed errors;
every config field read-or-removed; WARNING+ states act; no self-caught typed exceptions; zero `except:pass` on fail paths.
**Phase 1:** novel verb understood with zero code change (vector-first proof); Hindi morphology + lexicon + detection live;
thresholds move via `tune_*` + evolution keys; clarification via realizer by default; greetings composed not canned.
**Phase 2:** tool-protocol (decision approves → tool runs → learn-back stored → repeat needs no tool) proven on 3+ gaps;
then pipeline fallback-link removed; `providers/` moved out; offline gaps still honest (no muteness).
**Phase 3:** world-restore keeps types/coords; WM never jams (100-goal soak); novelty boosted; meta/emotion survive reboot;
16-trace complete; one loop; primitives documented; face decided; depth truthful; TTS decided; TEST-8 warm <5s.
**Phase 4:** 3+ live runs show version/evidence growth + hydrate-diff notes; wakeup-live certificate (8/8 + thought +
SleepReport + exit 0).
**Phase 5:** ARC table (offline, labeled) + novel-task protocol run once end-to-end with baselines + raw logs.

## 12. Glossary (one meaning each)

AGI-ready: passes Phases 0–4 gates + offline proofs. Grounded: built from live substrate. Canned: static literal by
keyword — forbidden for answers. Gap: registered unknown + honest text. Fake-ack: banned. Policy: tunable without code
edit. Hardcoded rule: literal in logic — must migrate. Evolution: versioned+clamped+audited change via runs.
PASS: behavior assert + `sys.exit(failures)`. Certificate: gate table + exit code + raw log.

## 13. 16-stage cycle table (execution order, verified)

| # | Stage | Call | File |
|---|---|---|---|
| 1 | Perceive | `perception.perceive` | `executive.py:2188` |
| 2 | Attend | `attention.focus` | `:2278` |
| 3 | Understand | `perception.understand` | `:2284` |
| 4 | WM load | `working_memory.update/get_state` | `:2298` |
| 5 | LTM retrieve | `long_term_memory.retrieve` | `:2335` |
| 6 | World sync | `world_model.update_from_perception + synchronize` | `:2342-2344` |
| 7 | Predict | `prediction.predict` | `:2345` |
| 8 | Goals | `goals.evaluate_goals` | `:2365` |
| 9 | Values + affect | `values.evaluate_values` + `emotion.evaluate_affective_bias` | `:2371-2381` |
| 10 | Decide | scheduler→arbitrator→validator→counterfactual→`decision.decide` | `:2416-2522` |
| 11 | Identity audit | `identity.audit_decision` (fail → idle) | `:4751` |
| 12 | Language | `language.execute` + tri-state approve/warn/reject | `:4794` |
| 13 | Act | `device_adapter.execute_action` → mouth/manipulator | `:4857` |
| 14 | Outcome | `ObservedOutcome` collect | `:3189+` |
| 15 | Learn | `learning.process_feedback` + causal/meta/emotion observers | `:3189-3297` |
| 16 | Persist | LTM store + world update + identity verify | `:3200-3218` |
Note: `orchestrate_cycle_with_trace` collapses 12–16 (stubs, ~0ms). Full fidelity only via
`run_cycle` + `export_decision` + `process_post_action` (paths `brain.py:220`, `cognitive_orchestrator.py:257`).

## 14. Boot→ALIVE table (verified live, 18.77s)

| Phase | Work | Proof |
|---|---|---|
| 1 Runtime | bootstrap + devices + organs register | stage log PASS |
| 2 Brain build | 15 systems topo-sort + freeze + hydrate | `Production Brain ... frozen` |
| 3 Audit | 10 systems presence | 10/10 READY |
| 4 Restore | identity + goals + pending prediction | counts logged |
| 5 Organs | camera/mic/screen + Eye/Ear + mouth/manipulator | mounted log |
| 6 POST | 16 probes | 16/16 PASS |
| 7 ALIVE | supervisor + telemetry bridge + trigger attach | `ULTRON STATE: ALIVE` |
| 8 First cycle | live frame (19–76KB) → error 0.05 → 16 stages → first thought | thought text logged |
Then: live cycles (~1.5–4s) → sleep (forget/reflect/compress/curiosity/dream/morning + evolution) → SleepReport →
re-awake READY → clean shutdown, exit 0.

## 15. Connector & organs map (verified)

Sense: `camera.py:158` / `screen.py:314` / `audio.py:228` capture → `Eye|Ear.process_measurement_stream()` →
`ObservationPacket` → `EventBus.publish` → `ConnectorStreamBridge` (→Perception) + `RuntimeConnectorBridge`
(wildcard `*` → `SENSOR_EVENT` p1, `TIMER` p5; denylist chat/speech/vitals anti-loop) → Executive trigger.
Act: `export_decision` → `ConnectorDeviceAdapter` (speech `speak()` vs motor `_ACTION_MAP`) → `ActuatorManager.dispatch`
→ drivers `write()`. Guard: `SensorBridgeGuard` single-primary (no double flood). Mouth: Edge-TTS online (5s) →
SAPI5 fallback. Manipulator: dormant-by-default, wake-token, emergency-stop, verify-tolerance, journal.
Eye pipeline: retina C++ → YOLO/MediaPipe/OCR teachers → ByteTrack ReID → physics → cortex; face YuNet gated-off
by default. Ear: Mel-64 → ITD/ILD → fingerprint → tracker → faster-whisper offline. Bodies: identity/telemetry split,
laptop vs Android profiles, capability renegotiation. Law: `Runtime/core/adapters/*` refuse direct ingress
(`Ingress must use Connector`).

## 16. Full test catalog (run order, all `.venv\Scripts\python.exe`)

1. `scratch/test_phase1_items_1_and_3.py`, `test_phase1_item_2_security.py`, `test_phase1_item_4_post_probes.py`
2. `scratch/test_phase2_item_{5,6,7,8}_*.py`, `test_phase2_item4_emotion_prediction.py`
3. `scratch/test_{vector_intent_and_realizer,htn_cbr_learned,phase4_hydrate_and_consolidation,phase3_sharir_faisle}.py`
4. `scratch/test_json_state_{1,2,3,4}_*.py`, `scratch/test_offline_20_questions.py` (20/20 offline)
5. `scratch/test_phase4_live_wakeup_cycle.py` (8-phase + sleep + re-awake)
6. `real_tests/dynamic_executive_integration_test.py` (10/10 honest table + `sys.exit(failures)`)
7. `Forensics/tools/goal_deep_forensic_suite.py` (30/30)
Rule: targeted first, gate last; any red = stop, fix, rerun all.

## 17. Contributor verification protocol (how to check any claim)

1. `grep` the exact string/symbol in repo; record `file:line` (never trust memory).
2. `read` surrounding ±20 lines for context (guards, fallbacks, callers).
3. Run the related proof script via `.venv` python; record table + exit code (0 = pass).
4. For behavior claims, write a throwaway probe under `C:\Users\FEARLESS\AppData\Local\Temp\opencode` (never in repo):
   real classes, real DBs, asserts with `sys.exit`; synthetic inputs disclosed in output.
5. Report format per item: `file:line` + current-behavior + verdict (CONFIRMED-BUG / FALSE-POSITIVE /
   DESIGN-INTENT) + proof (command + result). No verdict without executed proof.
Banned: `assert True`, exact-string asserts on own literals, timeout/threshold inflation to pass, `except:pass`
in probes, exit-0-by-construction harnesses.

## 18. Known residual risks (do not hide)

TEST-8 latency varies 2–15s by env (cold models, 7645-entity DB, network TTS) — always report with `*env-dependent`.
`authorize_organ` checks format, not body-auth; DefaultSecurityProvider falls back to dev master key without env —
label as obfuscation until AES-GCM + mandatory env. Face dormant by default. `primitives/` re-export only.
Trace path 12–16 stubs (use run_cycle). Boot Phase-4/8 legacy literals remain alongside engine paths. Metacognition
RAM-only between sleeps; emotion snapshot file as DB backup. These are accepted; changing them needs plan update here.

## 19. Phase 0 item sheets (LANGUAGE_FIX_NOW — each with location + done-proof)

0.1 `generate_first_thought` (`system.py:154-165`): construct `LanguageInput(raw_message=..., session_id=UUID(...),
cycle_id=...)`; read `res.output.output_text`. Proof: valid input → non-empty; broken input → honest None, no crash.
0.2 Dangling lookups (`system.py:124,126,332,433,503,726`): register `executive/world_model/perception/long_term_memory`
in factory (or lazy-wire with log+gap on miss). Proof: `get_provider(...) is not None` in default boot; camera frame
yields non-empty `live_visual_entities` on hardware, honestly-empty headless.
0.3 Context-confusion (`system.py:234,594,634`): single source (`input_data.context`); translation fires on locale
mismatch; intent sees WM/entities. Proof: non-default locale → translated output; parse result carries entities.
0.4 Dead validators: wire prompt/provider/session/schema validators into pipeline (or doc UNWIRED); providers raise
`ProviderAdapterError` preserving messages. Proof: bad input → typed exception (generic-`Exception` catch = FAIL).
0.5 Unread config: every field read or removed; timeout from config (not `12s` literal). Proof: change value → behavior
changes (e.g. smaller timeout → faster fail). Never inflate timeouts to pass.
0.6 Budget/health: WARNING/SIMPLIFIED/DEGRADED each trigger distinct behavior; typed exceptions propagate (no
self-catch); real RSS (psutil) or honest `unmeasured`; YELLOW handled downstream. Proof: force each state, observe.
0.7 Misc guards: `None`-safe derefs; no shared-dict leak (copy on write); gate checks all IMPLEMENTED or tagged
DEFERRED; no `except:pass` on fail paths. Proof: hostile inputs → honest-error/gap, never crash-or-silence.

## 20. Phase 1 item sheets (muscles)

1.1 Vectors-first: MiniLM similarity decides in `intent_engine`, `semantic_interpreter`, `reference_resolver`;
keywords become prefilter/boost metadata. Proof: novel verb (absent from all lists) → correct category + tutor-learned
verb persisted; repeat needs zero tutor.
1.2 Hindi first-class: Hindi morphology rules + HI lexicon seeds + store-based detection (wordlist deleted). Proof:
Hindi queries route HI without wordlist; OOV Hindi word → gap → tutor → store → reuse.
1.3 Thresholds→evolution: every numeric gate gets `tune_*` + evolution key (vector-threshold pattern). Proof: tune call
moves behavior; key present in `evolution_store.db` after run.
1.4 Clarifier on realizer: default path composes via `DeterministicLanguageRealizer`; f-string only on realizer
failure (logged). Proof: force realizer error → fallback string + warning logged.
1.5 Greetings composed: `Hello/Namaste` via realizer with speaker + identity from stores. Proof: rename agent in store →
greeting uses new name with zero code change.
1.6 Docs: `provider_type` semantics + order-inversion documented in config docstring. Proof: doc matches code.

## 21. Full census table (verified counts)

| Folder | .py | Subfolders | Stores |
|---|---|---|---|
| language | 66 | 16 | `language_history.db` |
| goal | 44 | 7 | `goals.db`, `cbr_cases.db` |
| decision | 40 | 13 | `decision_history.db` |
| learning | 39 | 13 | `learning_evidence.db` |
| world_model | 37 | 8 | `world_memory.db` |
| executive | 36 | 2 | `persistent_session.json`, `runtime_session.json` |
| value | 34 | 10 | — |
| identity | 32 | 18 | via `Runtime/core/self_identity.db` |
| prediction | 27 | 2 | — |
| long_term_memory | 23 | 5 | `ltm_memory.db` |
| attention | 13 | 2 | — |
| perception | 8 | 6 | face ONNX (dormant) |
| emotion | 8 | 1 | via `evolution_store.db` `mood_trajectory` |
| maintenance | 7 | 0 | via evolution + LTM/world/goals |
| metacognition | 6 | 0 | via `evolution_store.db` snapshot |
| working_memory | 6 | 0 | workspace JSON (atomic writes) |
| causal_reasoning | 4 | 1 | `causal_memory.db` |
| self_modification | 3 | 0 | `evolution_store.db` (params + history + meta + mood) |
| common | 2 | 0 | — |
| primitives | 0 | 0 | re-export package |
| root | 2 | — | builder + init |
| **Total** | **437** | **100** | 10+ SQLite + JSON config only |

## 22. Hardcoded inventory by area (migrate-or-learn each)

Senses: dB gates (`-40/-20`), trust weights, detector budgets (40/25ms), `entity_<hash>`, `explorer.exe`, `0.5/2.0m`,
switch-cost `0.15`, urgency `0.85`, WTA strings, GoalNode-lock rule, top-5 template, belief weights, decay tables,
1m grid. Thought: intent numbers, horizons (5/10/30s, 120s silence), 4-method library + word chains, sovereign scores,
CBR `0.45/0.35`, candidate/risk/evidence formulas, 22 causal links + bins, `0.65/0.28` gates, salience ladders.
Heart-mind: value formulas, Plutchik/Big5/keyword lists, vocal maps, doctrine strings, 3 prompt templates + identity
prompt, 8 clarifications, RISK_MAP, stopwords/safety lists, emotion configs. Learning: engine rates/windows/caps,
retrieval weights + 8-alias map, bins/decays, Hindi canned answers, risk keywords + canned steps. Control: sim
strings, 16-verb map + 10-noop, telemetry fallback MB, scattered magic numbers, leak/health literals, wiring literals.
Migration rule: policy-able → config/registry/weights/evolution + clamp; learnable (words/verbs/patterns) →
tutor→store with zero code change; neither → delete + doc why.

## 23. Evolution & runs protocol (P0-2 closure)

Store: `evolution_store.db` (`subsystem_evolved_parameters` version+evidence+rationale, `evolution_history`,
`metacognition_snapshot`, `mood_trajectory`), WAL. Each sleep: `consolidate_experience(subsystems, journal)` writes
deltas; each boot: `hydrate_subsystems` applies (log counts; observed `emotion 3, mood 1, goal 25, causal 3,
identity 3, language 1, maintenance 11-12`). Protocol: 3–4 live sensory runs → 1 sleep → snapshot counts →
diff-note (`params/version/evidence` growth). Hand-filled values are NOT evolution — runs only. PAD drift
(`pleasure 0.0→0.111→0.045` observed) is the canary: if it never moves across runs, evolution is broken.

## 24. Provider extraction protocol (P2 — order is law)

Why: LLM inside language = mind begging by code-path. Doctor must prescribe; pharmacy stays outside.
Step 1 — tool-protocol (decision/learning side): new `tools/external_llm.py`-style module OUTSIDE `systems/language`
with approve→invoke→learn-back→store API; decision calls it only on registered gap + memory-miss; every use logged
with rationale. Proof: 3+ gaps resolved end-to-end (gap → tool → store → repeat needs zero tool).
Step 2 — learn-back proof: repeat query served from store (`source=foundation`, zero network). Packet-capture or
offline-run (unplug network) proves no hidden calls.
Step 3 — cut fallback link: remove Step-7B call from `system.py` (keep `provider_type` config for tool module, not
pipeline). Proof: offline gaps stay honest (gap text, never mute); online gaps route via tool-protocol only.
Step 4 — shift folder: move `providers/` out of `systems/language`; language imports must not reference it (grep
`providers.reasoning|providers.translation` inside `systems/language` → zero hits). Proof: grep + full gate green.
NEVER cut first (Step 3 before Step 1 bricks offline gaps). NEVER keep the name `fallback` (rename
`external-tutor-tool`). Move API-key loading + WS key-guard with it; leave no key-trace in language.

## 25. Forensic batch item sheets (P3)

World-restore: migrate `spatial_json` column first (ALTER TABLE, guard), then restore type/coords/occlusion=1.0;
`EntityType(bad)` → OBJECT fallback. Proof: seeded HUMAN at (12.5,45.0,3.2) survives restart.
WM jam: `update_node_status` on terminal states + locked-skip counter; soak 100 goals, desk never jams. Proof: counter
moves, completed goals evictable.
Novelty-boost: `novelty*0.75` cap `0.6` via tunable params (not inline magic). Proof: novelty 0→0.0, 0.5→0.375, 1.0→0.6.
Meta/emotion persist: tables in evolution store (done) — verify across cold reboot. Trace: enumerate all 16 with
`canonical_16_stages` flag + legacy mode preserved. Loops: alias-delegate + deprecation log; verify no double-start
(2 cycles, 1 decision stream). Primitives: re-export + no import cycle (import test). Face: gate default-off +
YuNet loader + budget; decision wire-OR-remove (no zombie files). Depth: truthful name + alias chain intact.
TTS: decision doc (local weights vs SAPI5-last-resort). TEST-8: profile warm, keep `*env-dependent` note always.

## 26. World-proof protocol (P5 — the only external certificate)

ARC-AGI (offline puzzles): run foundation-mode only; report pass-rate + per-task traces; tutor-assisted runs labeled
separately, never mixed. BBH-lite subset: same split. Novel-task adaptation (strongest claim): unseen task
(game/screen/tool) → time-to-first-success → time-to-human-parity, vs human baseline AND vs plain-LLM agent on identical
tasks, video/log artifacts. Internal gates stay engineering-health, never cited as AGI proof. Offline runs unplugged
(or firewall-blocked endpoints) to prove zero hidden calls. Publish methodology + raw logs + baselines, or number
does not count.

## 27. State & secrets policy (JSON cleanup, keep holding)

Hot-mutable state lives in SQLite only (`evolution_store`, LTM, goals, history DBs). JSON only for static
config/schemas with tmp→rename atomic writes + `schema_version`. Diagnostics capped (latest 20, auto-prune).
Secrets never in repo (`config/` + env override only); WS key-mutations require valid token (fail-closed when env set;
document dev-fallback explicitly, never silently). `ERR_RT_005`-class mismatch must never recur: any file the system
rewrites is excluded from static checksums or checksummed after write within the same transaction.
