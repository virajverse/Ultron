# ULTRON Cognitive Core — Brain Status & Remaining Gaps

> **Scope:** Strictly the **Pure Brain Kernel** (`crates/ultron-contracts` + `crates/ultron-core`). Outer store, runtime host, IPC, perception models, surface language adapters, and live organs are intentionally excluded here and tracked separately in [TASK.md](TASK.md).  
> **Ground Truth:** [docs/00..05](docs/00_THE_PHYSICS_OF_INTELLIGENCE_CANON.md) (20 Fundamental Laws & 7-Question Universal Gate)  
> **Verified Build:** **40** `#![no_std]` `#![forbid(unsafe_code)]` Rust source files (`15,128` LOC) · **58/58 tests passing** (`release` `5.23s` + `debug` `14.43s` on 10k chaos soak, `full_autonomy_ablation_suite` `5/5` `0.03s`/`0.12s`, `live_wiring_and_depth_suite` `9/9` `0.55s`/`2.46s`, `memory_ltm_stress_suite` `5/5` `0.01s`/`0.03s`, `0` warnings) · **`0` external crates** in `Cargo.lock` · **`ZERO`** stub/purity/string-coupling hits.  
> **Legacy Isolation:** `Brain_Mind` `.py` files modified: **`0`**.  
> **Spelling Note:** Always written **`ULTRON`** (pronounced "Al-tron").

---

## 1. Quick Snapshot

| Area | Status |
|---|---|
| Pure zero-dependency `#![no_std]` Brain architecture (`ultron-contracts` + `ultron-core`) | **Done & Verified** |
| All 8 verification suites (`agi_full_depth`, `self_evolution_agi`, `autonomous_real_brain`, `brain_laws_verification`, `production_adversarial`, `live_wiring_and_depth`, `memory_ltm_stress`, `full_autonomy_ablation`) | **58/58 Pass** (`0` warnings, release `5.23s` / debug `14.43s` on 10k chaos soak; `full_autonomy_ablation` `5/5` `0.03s` / `0.12s`) |
| Remaining **pure-Brain** depth, live auto-wiring & scalability gaps | **Listed honestly in Section 3 below** |
| Release Freeze | **Not Frozen** (awaits Brain gap sign-off + later live external validation) |

---

## 2. Kya-Kya Ho Gaya Hai (Completed & Verified Inside Pure Brain)

### A. `ultron-contracts` — Pure Boundary & Math Layer (`9` files)
| File | LOC | What It Does |
|---|---:|---|
| [envelopes.rs](crates/ultron-contracts/src/envelopes.rs) | 227 | Four formal `05` envelopes (`CapabilityAdvertisement`, `ObservationEnvelope`, `ActionIntent`, `ActionOutcomeReport`) + language inbound/outbound contracts. |
| [epistemics.rs](crates/ultron-contracts/src/epistemics.rs) | 208 | `EpistemicValue<T>` with explicit `Unknown` (compile-time anti-coercion), 8 epistemic states, validated `Reliability`, rational decay. |
| [events.rs](crates/ultron-contracts/src/events.rs) | 488 | Unified typed `KernelEvent` union (`CausalSample`, `PrincipleOrigin`, `OutcomePolarity`, `ContradictionEvent::incoming_source_weight`, `LatentConcept`, `MacroSkill`, `PolicyEvolved`/`RolledBack`, `SpatialPose`, `ScmEdge`/`Equation`, `AgentBelief`, `TopicBoundary`, `DialogueTurn`, `PremiseDependency`, `BeliefRetracted`, `CreatorAuthNonceAdvanced`). |
| [features.rs](crates/ultron-contracts/src/features.rs) | 186 | Typed `FeatureValue`, `FeatureMap`, `FeaturePredicate`, `FeatureEffect`. |
| [math.rs](crates/ultron-contracts/src/math.rs) | 434 | Pure `#![no_std]` `safe_ln`, `safe_exp`, `logit`, `sigmoid`, `sqrt_no_std`, `binary_entropy`, `kl_bernoulli`, `information_gain_binary`, `mdl_bic_gain_bits`, `Fnv1a64`, NIST `Sha256`, RFC 2104 `hmac_sha256`, constant-time `ct_eq_bytes`. |
| [ids.rs](crates/ultron-contracts/src/ids.rs) | 65 | Strongly typed causal/monotonic/entity/self/goal/intent IDs. |
| [errors.rs](crates/ultron-contracts/src/errors.rs) | 41 | Explicit `KernelError` and mandatory `HealthFault` (zero silent error swallows). |
| [ports.rs](crates/ultron-contracts/src/ports.rs) | 50 | Abstract external port traits (`EventLogPort`, `BodyBoundaryPort`, `HealthSinkPort`, `LanguageCodecPort`). |
| [lib.rs](crates/ultron-contracts/src/lib.rs) | 50 | Crate root & re-exports (`#![no_std]`, `#![forbid(unsafe_code)]`). |

### B. `ultron-core` — Cognitive Kernel Engines (`31` files)
| Engine | LOC | Verified Capabilities |
|---|---:|---|
| [kernel.rs](crates/ultron-core/src/kernel.rs) | 3,049 | Unified `BrainKernel`, `genesis`, autonomous `step(...)`, `replay_from_log`, canonical SHA-256 `state_digest_hex()`, auto-TMS cascade, auto-spatial pose update, live Tier-2 policy propagation, all 8 core auto-wirings + **7 autonomous triggers** (`derive_quadratic_features`, `discover_causal_dag`, `check_continuous_confounding`, `fit_polynomial_bic`, `fit_ode_euler`, `plan_mcts_uct`, `auto_resolve_multi_claim_contradictions`). |
| [world/mod.rs](crates/ultron-core/src/world/mod.rs) + [types.rs](crates/ultron-core/src/world/types.rs) | 1,123 | Single Coherent World (3 coupled strata), O(1) `Arc` snapshots, Bayesian log-odds (`0.15x` same-source attenuation), occlusion `Stale` decay, contradiction preservation/resolution (incl. `3+` claims on `Contradicted` entities + bit-exact open-contradiction `log_odds` replay), `resolve_multi_claim_conflict(...)`, bounded archive, cyclic-safe causal chain, **TMS downstream belief retraction cascade**. |
| [math_depth.rs](crates/ultron-core/src/math_depth.rs) | 455 | Pure `#![no_std]` polynomial BIC selection (`fit_polynomial_bic`, rejects linear overfit), Euler linear ODE discovery (`fit_ode_euler`), PC-style causal DAG skeleton & collider v-structure learning (`discover_causal_dag`, Fisher-z pruning), continuous back-door confounding adjustment (`check_continuous_confounding`), `3+`-way source-attenuated contradiction clustering (`resolve_multi_contradiction`), `DeterministicRng` (SplitMix64). *(All auto-triggered from `BrainKernel::step(...)` / `commit_world_entity_with_features` / `ingest_observation`.)* |
| [spatial.rs](crates/ultron-core/src/spatial.rs) | 425 | 3D `Vec3` / `Aabb3`, sparse voxel grid index, volumetric overlap + slab LoS occlusion, velocity estimation, teleport anomaly `HealthFault`, damped kinematic trajectory rollout. |
| [knowledge.rs](crates/ultron-core/src/knowledge.rs) | 1,432 | Contrastive MDL/Schwarz-BIC rule induction, numeric midpoint splits, distractor rejection, rule splitting, mid-run rule flips, **2-way XOR**, **3-bit parity**, **4-bit parity `a ^ b ^ c ^ d`** (`MAX_SAMPLES_PER_ACTION = 288`, sequential cover up to 16 rules), `derive_quadratic_features` (`k^2`, `r2(a,b)` radial boundaries), intervention vs passive weighting. |
| [scm.rs](crates/ultron-core/src/scm.rs) | 491 | Pearl 3-level SCM: transitive BFS (`depth <= 50`), incoming-edge severing `do_surgery()`, exact exogenous-noise abduction counterfactuals, pure `#![no_std]` Gaussian-elimination **multivariate Ridge/OLS**. |
| [autolearn.rs](crates/ultron-core/src/autolearn.rs) | 383 | Label-free `diff_features` (Bool/Cat/Num/Clear) + `EligibilityBuffer` delayed multi-tick credit assignment with finite-sample standard-error lift gating. |
| [concepts.rs](crates/ultron-core/src/concepts.rs) | 650 | Unsupervised latent concept invention (Welford stats + NPMI + MDL/BIC), noise exclusion, `augment_features` injection, **recursive Layer-2 & Layer-3+ `meta_*` concept composition**, empirical promotion (`Hypothesis -> Observed -> Verified`), `prune_stale_concepts()`, dedicated non-starving caps (`L1=24`, `L2=8`, `deep=8`), strict event-sourced SHA-256 replay parity. |
| [skills.rs](crates/ultron-core/src/skills.rs) | 323 | Macro-skill synthesis from multi-step plans (lifts internal effects from entry preconditions, composes net effects, tracks reliability & downgrades on failure). |
| [prediction.rs](crates/ultron-core/src/prediction.rs) | 543 | Single-step rollout (`OutcomePolarity` typed, Shannon `binary_entropy` info-gain), no-op zero-progress rule, deduplicated shared beam engine (`plan_beam_internal` backing `plan_multi_step` + `plan_goal_hierarchical`), and stochastic MDP **`plan_mcts_uct(...)`** with online reward-range-normalized UCB1 (20/20 seeds beat trap). |
| [self_evolve.rs](crates/ultron-core/src/self_evolve.rs) | 436 | Tier-2 meta-learning with empirical `EpisodicMemory` proposals, isolated counterfactual A/B gate, live policy update, promised-score checkpoint **watchdog auto-rollback**, immutable Tier-1 lock. |
| [analogy.rs](crates/ultron-core/src/analogy.rs) | 352 | Bounded VF2-style **subgraph isomorphism** analogy (zero name overlap, bijective node mapping, rejects flipped edge polarity, strictly unverified `Hypothesis`). |
| [experiments.rs](crates/ultron-core/src/experiments.rs) | 295 | Lindley mutual-information active experiment selection, Simpson back-door confounding check (boolean `X`/`Z`), exact univariate OLS linear fit. |
| [tom.rs](crates/ultron-core/src/tom.rs) | 266 | Multi-agent Theory of Mind: arbitrary `AgentId`, Welford engagement inference, isolated per-agent beliefs, false-belief & knowledge-gap detection, 2nd-order belief lookup. |
| [dialogue.rs](crates/ultron-core/src/dialogue.rs) | 190 | Pure Mind-side multi-turn dialogue continuity: referent carryover, topic stack, open/resolved clarification tracking (zero language word-lists). |
| [attention.rs](crates/ultron-core/src/attention.rs) | 311 | 5-driver priority arbitrator, Bayesian surprise, low-threshold safety bypass, decay, starvation lift, **effort budget (`<= 1.0`)**, context-switch cost, **checkpoint preemption stack**. |
| [goals.rs](crates/ultron-core/src/goals.rs) | 333 | 3 goal origins, `Achieved` gated on verified `ObservationId`, deduplicated intrinsic epistemic goals, **nested `GoalStack`**, **resource-contention `GoalArbiter`**. |
| [value.rs](crates/ultron-core/src/value.rs) | 158 | Side-effect-free Tier-1 binary gate, principled Expected Utility + Howard `VoI`, **exact Pareto dominance front**. |
| [decision.rs](crates/ultron-core/src/decision.rs) | 387 | 4 commitment regimes + anytime `NoActionWait`, `Option<String>` predicted outcome, rejection rationale propagation, `intent_id` correlation, expiry & duplicate rejection. |
| [metacognition.rs](crates/ultron-core/src/metacognition.rs) | 348 | Brier score, 10-bin ECE, CUSUM drift alarm, self-limitation check, **bounded LRU per-topic `KnowledgeBoundaryModel`**, weighted provenance ranker. |
| [self_identity.rs](crates/ultron-core/src/self_identity.rs) | 237 | Invariant content-free `SelfLocus`, drift-guarded `IdentityProfile`, **RFC 2104 HMAC-SHA256 `CreatorAuthGuard`** with monotonic nonce anti-replay (external secret never stored in Event Log). |
| [memory.rs](crates/ultron-core/src/memory.rs) | 196 | Causal episode envelope, unbiased retrieval (matches + failures), global-capped preservative compression. |
| [learning.rs](crates/ultron-core/src/learning.rs) | 165 | Prediction-error evaluation, `Unknown` learning suspension, 5 root-cause classes, Anti-Regression, Tier-1 Constitutional Lock. |
| [maintenance.rs](crates/ultron-core/src/maintenance.rs) | 131 | Backlog-driven consolidation (rule re-induction, dedup merge, preservative compression). |
| [meaning.rs](crates/ultron-core/src/meaning.rs) | 262 | 4-binding structural grounding, `feature_signature_similarity`, ambiguity margin clarification gate. |
| [consciousness.rs](crates/ultron-core/src/consciousness.rs) | 101 | Present-only `ConsciousState` + probabilistic noisy-OR `AffectModulation`. |
| [mind.rs](crates/ultron-core/src/mind.rs), [language.rs](crates/ultron-core/src/language.rs), [bootstrap.rs](crates/ultron-core/src/bootstrap.rs), [lib.rs](crates/ultron-core/src/lib.rs) | 219 | Zero-storage `MindFrame`, pure `Language` `Hypothesis` boundary, Day-0 `InnatePriors` (all fields live-wired), crate root. |

---

## 3. Kya-Kya Abhi BACHA Hai (Strictly Pure-Brain Gaps Only)

### A. Real Mathematical / Algorithmic Depth Upgrades & Auto-Triggers — **DONE & VERIFIED (Standard Algorithms, Zero-Dep `#![no_std]` Rust)**
All 6 areas implemented AND **auto-triggered live inside `BrainKernel`**, verified in [live_wiring_and_depth_suite.rs](crates/ultron-core/tests/live_wiring_and_depth_suite.rs) (`9/9` release `0.43s` / debug `2.31s`). Note: well-known textbook algorithms implemented from first principles; `SelfEvolutionEngine` optimizes bounded Tier-2 parameters (it does not rewrite Rust source code or invent brand-new algorithms at runtime).
1. [x] **Polynomial BIC & Linear ODE Auto-Discovery (`math_depth.rs` -> `kernel.rs::run_continuous_discovery`):** auto-runs on bounded numeric stream (`>= 12` rows, every `8` new rows) and emits deduplicated `poly_law:` / `ode_law:` `HypothesisRecorded` events. *Remaining nuance:* sinusoidal/rational/nonlinear ODE discovery remains open.
2. [x] **4-Bit Parity & Auto Radial/Quadratic Feature Lift (`knowledge.rs` -> `kernel.rs::step`):** `4-bit parity a ^ b ^ c ^ d` (`MAX_SAMPLES_PER_ACTION = 288`, covering up to 16 rules) + automatic `derive_quadratic_features` in `step()` whenever `>= 2` finite numeric features appear (proven to induce a `quad:*` rule end-to-end). *Remaining nuance:* `5-way+` parity remains open.
3. [x] **Recursive Layer-3+ Concept Stacks, Promotion & Pruning (`concepts.rs`):** dedicated non-starving caps (`L1=24`, `L2=8`, `deep=8`), empirical `Hypothesis -> Observed -> Verified` promotion, `prune_stale_concepts()`, strict event-sourced SHA-256 replay parity.
4. [x] **PC-Style Causal DAG Discovery & Continuous Confounding Auto-Check (`math_depth.rs` -> `kernel.rs::run_continuous_discovery`):** auto-emits `ScmEdgeUpserted` (`dag-<a>-><b>`) + `CONTINUOUS_CONFOUNDING_DETECTED` fault & intrinsic deconfounding goal on strong confounding. *Remaining nuance:* higher-order conditioning (`|S| >= 2`) & front-door/IV remain open.
5. [x] **Stochastic MDP MCTS/UCT Auto-Fallback (`prediction.rs` -> `kernel.rs::generate_autonomous_candidates_with_full_plan`):** deduplicated beam engine (`plan_beam_internal`) + automatic deterministic-seed `plan_mcts_uct(...)` fallback when a goal is active and deterministic beam search finds no guaranteed plan. *Remaining nuance:* POMDP belief-state MCTS, continuous trajectory optimization, and multi-agent game-theoretic planning remain open.
6. [x] **Multi-Way (`3+`) Contradiction Auto-Arbitration (`math_depth.rs` + `world/mod.rs` -> `kernel.rs::auto_resolve_multi_claim_contradictions`):** auto-clusters `3+` competing claims on both `ingest_observation` and `commit_world_entity_with_features`, attenuates same-source spam (`0.15x`), auto-resolves clear winners, and pauses + spawns epistemic goal on high-stakes ties. Fixed `Contradicted` claim acceptance + `ContradictionEvent::incoming_source_weight` replay parity.

### B. Autonomous Loop Auto-Wiring Inside `BrainKernel::step(...)` (`kernel.rs`) — **DONE & VERIFIED (20 Seeds + 48/48 Tests)**
All 8 core auto-wirings + all 7 math/planning/conflict auto-triggers are active inside `BrainKernel` (`48/48` release + debug pass, `0` warnings, `ZERO` purity/coupling hits):
1. [x] `skills.synthesize_from_plan(...)` — auto-fires in `step()` once an active multi-step plan's goal holds in Reality.
2. [x] `experiments::select_most_informative_experiment(...)` — auto-fires in `generate_autonomous_candidates_with_full_plan()` when rival rules disagree with no active goal plan.
3. [x] `analogy::match_principle_to_graph(...)` (VF2) — auto-fires in `step()` alongside effect-shape analogies on novel observed deltas (strictly `Hypothesis`).
4. [x] `experiments::check_backdoor_confounding(...)` — auto-fires in `step()` on boolean context features; emits `CONFOUNDING_DETECTED_NEEDS_INTERVENTION` fault + intrinsic deconfounding goal.
5. [x] `value::compute_pareto_front(...)` — auto-filters Tier-1 valid candidates inside `deliberate_and_decide_with_plan()` while preserving exact rejection provenance.
6. [x] `tom` / `dialogue` / per-topic `metacognition` — auto-updated in `ingest_observation()` and `ingest_language_candidate()` (including `dialogue.recent_referents` carryover into `focus_entities`).
7. [x] `attention.select_focus_with_budget(...)` + `push_checkpoint()` / `restore_checkpoint()` — live inside `build_awareness()` on entering/exiting `SafeHold`.
8. [x] `self_evolve.rs` — now proposes bounded counterfactual updates for `passive_observation_weight`, `staleness_threshold`, `min_grounding_score`, and `ambiguity_margin` alongside `commit_floor`, `curiosity_weight`, and `attention_weights`.

### C. Remaining Heuristics, Replay Parity & Fixed Memory Ceilings
1. **Remaining Explicit Linear Weights (Not Yet Self-Evolved / Derived):**
   - `attention.rs`: default simplex `[0.35, 0.28, 0.22, 0.15]` (evolvable by `self_evolve.rs`, not yet initialized from data).
   - `meaning.rs`: signal weights (`0.85`, `0.65`, `0.70`, `0.18`, `0.15`).
   - `maintenance.rs`: backlog formula weights (`0.45`, `0.35`, `0.20`).
   - `learning.rs`: `TIER_ONE_PROTECTED_KEYS` uses fail-closed substring matching (intentional safety conservatism, could move to strict typed `TierOneConstraint` enum).
2. **Ephemeral State Not Hashed / Replayed in `state_digest_hex()`:**
   - `eligibility`, `last_observed_features`, `attention` checkpoint stack & `last_top_target`, `knowledge.rules_split_count` / `rules_merged_count` telemetry counters, and `concepts` running Welford raw counts/pair histograms (only discovered concepts, samples, episodes, rules, skills, policy, spatial poses, SCM, ToM, dialogue, topic boundaries, and auth nonce replay bit-exactly).
3. **Compile-Time Fixed Capacity Bounds (Currently Hardcoded Constants):**

| Bound | Current Value | File |
|---|---:|---|
| `max_rule_depth` | `3` | [bootstrap.rs](crates/ultron-core/src/bootstrap.rs) |
| `MAX_SAMPLES_PER_ACTION` | `288` | [knowledge.rs](crates/ultron-core/src/knowledge.rs) |
| `MAX_LAYER1_CONCEPTS` / `MAX_LAYER2_CONCEPTS` / `MAX_DEEP_CONCEPTS` | `24` / `8` / `8` | [concepts.rs](crates/ultron-core/src/concepts.rs) |
| `MAX_SKILLS` | `48` | [skills.rs](crates/ultron-core/src/skills.rs) |
| `MAX_ISO_NODES` | `16` | [analogy.rs](crates/ultron-core/src/analogy.rs) |
| `MAX_SCM_NODES` | `64` | [scm.rs](crates/ultron-core/src/scm.rs) |
| `MAX_SPATIAL_ENTITIES` | `256` | [spatial.rs](crates/ultron-core/src/spatial.rs) |
| `MAX_AGENTS` | `32` | [tom.rs](crates/ultron-core/src/tom.rs) |
| `MAX_TOPICS` | `512` | [metacognition.rs](crates/ultron-core/src/metacognition.rs) |
| `MAX_DIALOGUE_TURNS` | `64` | [dialogue.rs](crates/ultron-core/src/dialogue.rs) |
| `MAX_ELIGIBILITY_ENTRIES` | `32` | [autolearn.rs](crates/ultron-core/src/autolearn.rs) |
| `MAX_PRESERVED_FAILURES` | `256` | [memory.rs](crates/ultron-core/src/memory.rs) |
| `MAX_SUPERSEDED_ARCHIVE` | `512` | [world/mod.rs](crates/ultron-core/src/world/mod.rs) |

4. **Portability Target Check:** `x86_64-pc-windows-msvc` verified; `wasm32` target is not yet installed/compiled on this host.

---

> **Out-of-Scope Note (deferred until after Brain completion):** Persistent disk WAL store, single runtime host, IPC, perception transducers, surface language adapter, live organs (`Eye`/`Ear`/`Mouth`/`Hand`), and real-world Mode A/B verification are intentionally kept outside this pure-Brain status document.

---

## 4. Remaining Pure-Brain Polish & Next Phase
1. **Optional Pure-Brain Polish (Section 3C + Advanced Research Scope):** replay Welford/concept histograms (and `numeric_history` if mid-window cold-restart continuity is desired), move `TIER_ONE_PROTECTED_KEYS` to typed enum, compile-verify `wasm32` once target is installed, and note open research frontiers (`|S| >= 2` PC conditioning, sinusoidal/nonlinear ODEs, POMDPs, and sandboxed program synthesis for genuinely new algorithms — outside fixed `#![no_std]` core).
2. **Outer Ring (when requested):** `ultron-store` (WAL), `ultron-runtime`, IPC, perception/language adapters, live organs, and Mode A/B real-world validation prior to formal freeze.
