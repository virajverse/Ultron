# ULTRON Cognitive Core — Master Build `TASK.md`

> **Ground Truth:** `E:\ULTRON\docs\00..05` (*The Physics of Intelligence Vol. 1* — 20 Laws, 7-Question Universal Gate)  
> **Forensic Lessons:** `E:\ULTRON\codebase_audit\00_MASTER_AUDIT_AND_CANONICAL_GAP_REPORT.md` (832 files audited, 8,394 ledger rows, 6,845 unique wires)  
> **Language Decision:** **Pure Zero-Dependency Rust (`rustc 1.99.1` / `cargo 1.99.1`)** for the Brain Kernel ("dhancha"). Previous Python prototype (`Brain_Mind`) stays **100% untouched** as read-only reference.  
> **Freeze Rule:** **NO premature freeze!** Kernel stays in `v0.1 -> v0.9` Evolution & Testing Window until real dynamic + unseen-environment verification passes. **Freeze `v1.0` ONLY AFTER testing passes.**

---

## 1. Architecture Lock: Pure Zero-Dep Brain vs Replaceable Periphery

- **Inner Core (`crates/ultron-contracts`, `crates/ultron-core`) — ZERO External Dependencies:**
  - `Cargo.toml` has **zero third-party crates** (`[dependencies]` empty in `contracts`; only `ultron-contracts` in `core`).
  - `#![forbid(unsafe_code)]` + `#![no_std]` with `extern crate alloc;` — compiler literally makes filesystem, sockets, threads, env vars, wall-clock, and random syscalls **impossible** inside the Brain!
  - Fixed laws/physics ("dhancha") live here; ALL learned facts, relations, causal rules, memories, goals, and identity live strictly as **plastic state/events** produced by those laws.
- **Outer Ring (`crates/ultron-store`, `crates/ultron-runtime`, `adapters/`, `bodies/`) — All Dependencies Live Here:**
  - Storage (append-only WAL Event Log), OS monotonic clock, typed channels/IPC (in-proc -> Zenoh/Protobuf when multi-process), Python AI/ML/OS organs (vision/OCR/STT/desktop input), Android native shell (Kotlin), Robot MCU reflexes (`esp-rs`/`no_std` + Pi/Jetson bridge).
  - Swapping DB, IPC, OS, AI model, or Body requires **0 lines changed** in `ultron-contracts` or `ultron-core`.
- **Wasm Bonus:** Because the core is `#![no_std]`, it can compile cleanly to both native and a sandboxed WebAssembly Component (`WASI 0.3` / `WIT`) later with zero rewrite.

---

## 2. Five Audit Mistakes Permanently Banned

1. **No fabricated outcomes:** Never hardcode `"completed"` (legacy `brain.py:265-272`). Action stays incomplete until re-observed Reality returns `ActionOutcomeReport`.
2. **No siloed DBs or RAM-only relations:** Legacy had 40 SQLite handles & lost `world_model` relations on restart (`world_model/system.py:39,74-79,119-170`). Here: **1 append-only Event Log** persisting entities, relations, causal edges, hypotheses, and contradictions.
3. **No silent errors or `UNKNOWN -> 0.0`:** Legacy had `451` `except: pass`, `1,140` `except Exception`, `150` zero-coercions, `20` random sites. Here: Rust `Result` + explicit `EpistemicValue::Unknown` enum (compiler prevents coercing `Unknown` to `0.0`!).
4. **No global blocking lock hub or dual boot paths:** Legacy `executive.py` (6,588 lines) used one `RLock` + two boot paths (`run_ultron.py` vs `boot_manager.py`). Here: **1 Runtime Boot Authority**, immutable `Arc`/snapshot reads, serialized atomic commits.
5. **No boundary semantics or unread failure telemetry:** Legacy `connector_event_bus.py:104-108` filtered word lists, `intent_engine.py:154,323,667` used `startswith` prefixes, and `11` health topics had zero subscribers. Here: pure structural encoding at boundary (`05 §3.1`), Meaning inside Mind (`Law 14`), mandatory `HealthSinkPort`.

---

## 3. Clear Step-by-Step Build Checklist

### Phase 0 — Cargo Workspace & Purity Gate
- [x] **0.1** Clean pure-brain Cargo workspace created in `E:\ULTRON\` (`ultron-contracts`, `ultron-core` ONLY — outer store/runtime/bodies deferred per `"sirf brain bnana hai abhi"`):
  - `crates/ultron-contracts/` — `#![no_std]`, `#![forbid(unsafe_code)]`, `0` external crates (`Cargo.lock` verified)
  - `crates/ultron-core/` — `#![no_std]`, `#![forbid(unsafe_code)]`, depends ONLY on `ultron-contracts`
- [x] **0.2** Verified zero external deps in `Cargo.lock` (`ultron-contracts`, `ultron-core` only) and `0` matches for `std::`, `unsafe`, `panic!`, `todo!`, `unimplemented!`, `.unwrap(` in `src/**/*.rs`
- [x] **0.3** Recorded [adr/0001-zero-dep-no-std-brain-core.md](adr/0001-zero-dep-no-std-brain-core.md)
- **Pass Criteria:** Clean `cargo build --workspace --release` & `cargo test --workspace --release` (**58/58** pass, `0` warnings, `full_autonomy_ablation_suite`: `0.03s`, `memory_ltm_stress_suite`: `0.01s`, `live_wiring_and_depth_suite`: `0.55s`, `production_adversarial_suite`: `5.23s`), debug (**58/58** pass, `0` warnings, `full_autonomy_ablation_suite`: `0.12s`, `memory_ltm_stress_suite`: `0.03s`, `live_wiring_and_depth_suite`: `2.46s`, `production_adversarial_suite`: `14.43s`); `40` src files (`15,128` LOC), `8` test files (`5,719` LOC), `0` stub/purity/coupling hits, `Brain_Mind` untouched (`0` files modified). See [VERIFICATION_LEDGER.md](VERIFICATION_LEDGER.md).

---

### Phase 1 — Pure Contracts, Epistemic Types & 4 Boundary Envelopes (`docs/05`)
- [x] **1.1** `ultron-contracts/src/epistemics.rs` (`EpistemicValue<T>`, 8 `EpistemicStatus` states, validated `Reliability` + rational `#![no_std]` decay, `MonotonicTick`, `CausalSeq`)
- [x] **1.2** `ultron-contracts/src/envelopes.rs` (`CapabilityAdvertisement`, `ObservationEnvelope`, `ActionIntent`, `ActionOutcomeReport`, `LanguageInboundCandidate`, `LanguageOutboundSpec`)
- [x] **1.3** `ultron-contracts/src/ports.rs` & `events.rs` & `errors.rs` (`EventLogPort`, `BodyBoundaryPort`, `HealthSinkPort`, `LanguageCodecPort`, `KernelEvent`, `HealthFault`, `KernelError`)
- **Pass Criteria:** Compile-time + unit tests confirm invalid/malformed inputs return explicit `Err`, `Unknown` cannot coerce to defaults, zero external deps.

---

### Phase 2 — Single Coherent World, Single Event Log, Self & Identity (`docs/01`)
- [ ] **2.1** Outer Event Store (`crates/ultron-store/`) — *deferred until user asks to build outer layers*
- [x] **2.2** Pure Single Coherent World (`ultron-core/src/world/`) — 3 coupled strata, full event emission & replay, immutable `WorldSnapshot`, weakest-premise `Inferred` bound, occlusion decay -> `Stale`, contradiction preservation/resolution
- [x] **2.3** Cold-Start Bootstrap (`ultron-core/src/bootstrap.rs`, 4 innate priors only)
- [x] **2.4** Invariant `SelfLocus` & drift-guarded `IdentityProfile` (`ultron-core/src/self_identity.rs`)
- **Pass Criteria:** Restart replay test matches entities + relations + causal edges + contradictions + `Self` ID identically; concurrent snapshot test never exposes partial commits; Day-0 starts domain-empty.

---

### Phase 3 — Mind, Consciousness, Attention & Meaning (`docs/02`)
- [x] **3.1** `ultron-core/src/mind.rs` (zero-storage present active workspace using `CognitiveRef`)
- [x] **3.2** `ultron-core/src/consciousness.rs` (present-only unified `ConsciousState`)
- [x] **3.3** `ultron-core/src/attention.rs` (5-driver priority arbitrator, safety bypass, decay, starvation prevention verified)
- [x] **3.4** `ultron-core/src/meaning.rs` (4-binding Meaning construction + ambiguity clarification trigger)
- **Pass Criteria:** Surprise shifts focus; safety bypasses clutter; starvation guard wakes deferred items; same surface symbol yields distinct Meaning under different World states.

---

### Phase 4 — Memory, Knowledge, Prediction-Error Learning & Metacognition (`docs/03`)
- [x] **4.1** `ultron-core/src/memory.rs` (causal episode envelope, unbiased retrieval, preservative compression keeping failure IDs)
- [x] **4.2** `ultron-core/src/knowledge.rs` (generalized causal principles via precondition intersection across environments)
- [x] **4.3** `ultron-core/src/learning.rs` (passive + active mismatch, `Unknown` suspension, 5 root-cause classes, teacher `Hypothesis` gate, Anti-Regression + Tier-1 Constitutional Lock)
- [x] **4.4** `ultron-core/src/maintenance.rs` (backlog-driven consolidation, isolated snapshot replay)
- [x] **4.5** `ultron-core/src/metacognition.rs` (empirical over/under-confidence calibration + self-limitation check)
- **Pass Criteria:** Passive mismatch updates World; `Unknown` outcome blocks fake learning; teacher claim stays `Hypothesis` until verified; Tier-1 mutation attempt fails explicitly; overconfidence calibration narrows commitment margins.

---

### Phase 5 — Prediction, Goals, Value, Decision, Language Boundary & Single Runtime (`docs/04`)
- [x] **5.1** `ultron-core/src/prediction.rs` (online anticipation + bounded-horizon counterfactual rollout -> `BeyondHorizonUnknown`)
- [x] **5.2** `ultron-core/src/goals.rs` (3 origins, lifecycle, `Achieved` gated on verified `ObservationId`)
- [x] **5.3** `ultron-core/src/value.rs` (side-effect-free immutable Tier-1 hard gate + Tier-2 uncertainty-weighted risk)
- [x] **5.4** `ultron-core/src/decision.rs` (anytime deliberation + explicit `NoActionWait`, 4 regimes, rejection rationale propagation into `PendingIntent`/Episodes, strict `intent_id` correlation)
- [x] **5.5** `ultron-core/src/language.rs` (pure translation boundary; external claims strictly `Hypothesis`, zero actuation routing)
- [x] **5.5b** `ultron-core/src/kernel.rs` (`BrainKernel` unified autonomous `step(...)`, `autolearn.rs`, `concepts.rs` + recursive Layer-2/Layer-3+ `meta_*` & event-sourced replay, `skills.rs` + `plan_hierarchical`, `self_evolve.rs` Tier-2 A/B gate + rollback, `analogy.rs` VF2 graph isomorphism, `experiments.rs` Lindley MI + Simpson confounding + OLS, `spatial.rs` 3D voxel/AABB/teleport/kinematics, `scm.rs` Pearl 3-level SCM + `do()` surgery + abduction + multivariate Ridge/OLS, `math_depth.rs` polynomial BIC + Euler linear ODE + PC-style DAG collider + continuous confounding + `3+`-way contradiction clustering, `tom.rs` Theory of Mind, `dialogue.rs` multi-turn continuity, `goals.rs` `GoalStack`/`GoalArbiter`, `attention.rs` effort budget/checkpoints, `value.rs` Pareto front, `world` TMS auto-retraction cascade + multi-claim conflict API, `metacognition` per-topic boundary, `self_identity` RFC 4231 HMAC-SHA256 creator auth, 4-bit parity MDL/BIC + quadratic radial lift, reward-normalized MCTS/UCT planner, deterministic `replay_from_log` verified across 20 seeds)
- [ ] **5.6** Single Outer Runtime Host (`crates/ultron-runtime/`) — *deferred until user asks to build outer layers*
- **Pass Criteria:** Full closed-loop headless core test passes with zero `unwrap`/panics, zero orphan fault events, strict `intent_id` correlation, and honest `Unknown` outputs.

---

### Phase 6 — Stage 1 Body: Simulated Sandbox (Evolution & Torture-Test Window `v0.1 -> v0.9`)
- [ ] **6.1** Build `bodies/sandbox_sim/` speaking **strictly the 4 `05` envelopes** (zero Brain shortcuts, zero hints):
  - Occluded/hidden objects, noisy/degraded/disconnected sensors, delayed/failed actuation, unexpected mid-run rule flips, local safety cutoff (`LocalReflexOverride`)
- [ ] **6.2** Cold-Start Generalization Scenarios:
  - **A (Curiosity):** Unknown map explored solely from intrinsic `Unknown` pull
  - **B (Permanence):** Occluded/disappeared object decays to `Stale`, zero hallucination
  - **C (Rule Flip):** Mid-run rule change triggers Prediction Error -> `Contradicted` -> `EpistemicProbe` -> Knowledge revision -> success
  - **D (Transfer — `Law 19`):** Brand-new unseen map/layout solved via generalized causal principles with **zero code edits**
  - **E (Fault Isolation):** Sensor disconnect mid-task -> `Unavailable`, zero crash, zero fake success, safe fallback
  - **F (Multi-Turn Revision):** Teacher claim stays `Hypothesis`, tested empirically, contradicts old rule -> `Superseded` with full provenance
- **Pass Criteria:** All 6 scenarios pass honestly with full 7-tier causal provenance logs. Fix **only fundamental kernel law bugs** found here — **never** add simulator-specific hacks!

---

### Phase 7 — Real-World Pluggable Bodies (Proves Law 20 With Zero Brain Edits)
- [ ] **7.1 Stage 2 — Digital PC Body (`bodies/pc_desktop/`):**
  - Dumb Eye (screen/accessibility/pluggable detector structural primitives + calibrated confidence + DPI awareness + monotonic clock — zero meaning/decisions)
  - Ear/Text (timestamped surface symbols + encoding confidence)
  - Hand (bounded executor + post-action re-observe returning honest `ObservedEffect | NoObservableChange | Unknown`)
  - Optional Mouth output; prove unseen desktop app task + recovery from missed action with zero app-specific hardcoding
- [ ] **7.2 Stage 3 — Mobile Body (`bodies/android_companion/`):** Kotlin thin shell -> `05` envelopes over Zenoh/IPC; Cross-Body test (observe on Mobile -> decide in single World -> act on PC under 1 `Self` ID)
- [ ] **7.3 Stage 4 — Physical Robot Body (`bodies/robot_bridge/`):** ESP32/STM32 (`esp-rs` `no_std`) local protective reflexes (`LocalReflexOverride` without waiting for Brain) + Pi/Jetson bridge translating ROS 2/serial <-> `05` envelopes
- **Pass Criteria:** Adding, swapping, or disconnecting any Body produces **zero edits** in `ultron-contracts` or `ultron-core`.

---

### Phase 8 — Hard Verification Gate & **`v1.0 FROZEN` Birth Lock** (`docs/05 §4`)
- [ ] **8.1** Complete 3-Mode Verification (`tests/verification/`):
  - *Mode A (Passive Live):* Extended undisturbed closed-loop soak
  - *Mode B (Controlled Novel Intervention):* Unseen sandbox rules + unseen PC app layouts, zero hints
  - *Mode C (Structural Audit):* Zero external deps in `contracts`/`core`, `#![no_std]` + `#![forbid(unsafe_code)]`, zero silent error swallows, zero `Unknown -> 0.0`, single Event Log, zero orphan failure events
- [ ] **8.2** Publish honest Verification Ledger using strictly `PROVEN | PARTIALLY_VERIFIED | UNPROVEN | FAILED | NOT_OBSERVED | OUT_OF_SCOPE` (full 7-tier causal provenance)
- [ ] **8.3 Formal Freeze (`v1.0 FROZEN`):** ONLY after 8.1 & 8.2 pass cleanly, tag release, record binary + Wasm (`WASI 0.3`) SHA-256 hashes, and lock `ultron-contracts` + `ultron-core` ("dhancha" frozen — all future growth happens inside plastic World/Memory/Knowledge/Identity state!).

---

## 4. Two Tiny Decisions Before Starting Phase 0
1. **Fresh `git init` inside `E:\ULTRON\`?** *(Recommended: YES — clean history, `Brain_Mind` untouched.)*
2. **Stage 1 Sandbox Simulator language:** Pure **Rust** (`bodies/sandbox_sim/`, zero extra toolchain) or **Python** (extra proof of cross-language IPC right away)? *(Recommended: Rust in-workspace first for fast tight testing in Phase 6, then prove cross-language Python body in Phase 7.1!)*
