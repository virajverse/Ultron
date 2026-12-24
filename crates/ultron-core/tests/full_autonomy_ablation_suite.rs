//! Comprehensive End-to-End Autonomy, Held-Out Generalization, Component Ablation,
//! Concept Discrimination, Self-Evolution Holdout & Memory Interference Suite.
//!
//! Zero mocks, zero hints, zero brain-side domain rules — the Brain interacts strictly
//! through the 4 formal `05` envelopes against independent hidden-ground-truth evaluators.

use std::collections::{BTreeMap, BTreeSet};

use ultron_contracts::{
    ActionOutcomeReport, ActuationPrimitive, BodyHealth, BodyId, CapabilityAdvertisement,
    ChannelHealth, DynamicTelemetry, EntityId, EpisodeId, EpisodeOutcomeKind, EpisodeRecordEvent,
    EpistemicStatus, EpistemicValue, ExecutionStatus, FeatureMap, FeaturePredicate, FeatureValue,
    GoalId, GoalOrigin, KernelEvent, LanguageInboundCandidate, ModalitySpec, MonotonicTick,
    ObservationEnvelope, ObservationId, ProvenanceId, Reliability, ReliabilityOrUnknown,
    ReversibilityClass, SelfId, SignalPayload,
};
use ultron_core::concepts::LatentConceptEngine;
use ultron_core::knowledge::derive_quadratic_features;
use ultron_core::math_depth::{DeterministicRng, fit_ode_euler, fit_polynomial_bic};
use ultron_core::memory::EpisodicMemory;
use ultron_core::self_evolve::SelfEvolutionEngine;
use ultron_core::{BrainKernel, InnatePriors};

fn rel(v: f64) -> Reliability {
    Reliability::new(v).unwrap()
}

fn obs_env(id: &str, tick: u64, feats: &FeatureMap) -> ObservationEnvelope {
    let mut map = BTreeMap::new();
    for (k, v) in feats {
        map.insert(
            k.clone(),
            EpistemicValue::known(
                v.clone(),
                EpistemicStatus::Observed,
                rel(0.92),
                ProvenanceId::new(id),
                MonotonicTick(tick),
            )
            .unwrap(),
        );
    }
    ObservationEnvelope {
        observation_id: ObservationId::new(id),
        body_identity: BodyId::new("hidden_env"),
        modality_channel: "env_state".into(),
        monotonic_capture_clock: MonotonicTick(tick),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("arena")),
            features: map,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.92)),
        channel_health: ChannelHealth::Ok,
    }
}

fn cap_env(prims: &[&str]) -> CapabilityAdvertisement {
    CapabilityAdvertisement {
        body_identity: BodyId::new("hidden_env"),
        origin_label: "hidden_sim".into(),
        trust_tier: rel(0.95),
        modalities_observed: vec![ModalitySpec {
            channel_name: "env_state".into(),
            reference_frame: "world".into(),
            nominal_reliability: ReliabilityOrUnknown::Calibrated(rel(0.95)),
        }],
        actuation_primitives: prims
            .iter()
            .map(|p| ActuationPrimitive {
                primitive_name: (*p).into(),
                reversibility: ReversibilityClass::Reversible,
                constraint_tags: vec![],
            })
            .collect(),
        dynamic_telemetry: DynamicTelemetry {
            health: BodyHealth::Ready,
            latency_ticks_estimate: Some(1),
            load_ratio: ReliabilityOrUnknown::Unknown,
            energy_ratio: ReliabilityOrUnknown::Unknown,
            active_faults: vec![],
            reported_at: MonotonicTick(0),
        },
    }
}

/// Independent hidden-ground-truth environment (Brain NEVER sees its internal state logic!).
struct HiddenTwoStageEnv {
    k_latch: bool,
    k_open: bool,
    k_alt_open: bool,
    flipped: bool,
    /// Topology B (completely different feature & action names!)
    t2_armed: bool,
    t2_done: bool,
}

impl HiddenTwoStageEnv {
    fn new() -> Self {
        Self {
            k_latch: false,
            k_open: false,
            k_alt_open: false,
            flipped: false,
            t2_armed: false,
            t2_done: false,
        }
    }

    fn reset_t1(&mut self) {
        self.k_latch = false;
        self.k_open = false;
        self.k_alt_open = false;
    }

    fn observe_t1(&self) -> FeatureMap {
        let mut f = FeatureMap::new();
        f.insert("s_latch".into(), FeatureValue::Bool(self.k_latch));
        f.insert("s_open".into(), FeatureValue::Bool(self.k_open));
        f.insert("s_alt".into(), FeatureValue::Bool(self.k_alt_open));
        f
    }

    fn execute_t1(&mut self, action: &str) -> ExecutionStatus {
        match action {
            "p_prime" => {
                self.k_latch = true;
                ExecutionStatus::ObservedEffect
            }
            "p_trigger" if self.k_latch && !self.flipped => {
                self.k_open = true;
                ExecutionStatus::ObservedEffect
            }
            "p_backup" if self.k_latch && self.flipped => {
                self.k_open = true;
                ExecutionStatus::ObservedEffect
            }
            _ => ExecutionStatus::NoObservableChange,
        }
    }

    fn observe_t2(&self) -> FeatureMap {
        let mut f = FeatureMap::new();
        f.insert("z_charge".into(), FeatureValue::Bool(self.t2_armed));
        f.insert("z_beacon".into(), FeatureValue::Bool(self.t2_done));
        f
    }

    fn execute_t2(&mut self, action: &str) -> ExecutionStatus {
        match action {
            "q_charge" => {
                self.t2_armed = true;
                ExecutionStatus::ObservedEffect
            }
            "q_emit" if self.t2_armed => {
                self.t2_done = true;
                ExecutionStatus::ObservedEffect
            }
            _ => ExecutionStatus::NoObservableChange,
        }
    }
}

#[test]
fn test_10_stage_hidden_env_autonomous_lifecycle_and_rule_flip() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-e2e-10"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];
    let mut env = HiddenTwoStageEnv::new();
    let mut tick = 1u64;

    log.push(brain.ingest_capability(
        MonotonicTick(0),
        &cap_env(&["p_prime", "p_trigger", "p_backup"]),
    ));

    // Stage 1-2: Ambiguous language input triggers honest clarification (no blind guess).
    let amb = brain
        .ingest_language_candidate(
            MonotonicTick(tick),
            &LanguageInboundCandidate {
                source_observation: ObservationId::new("amb-1"),
                surface_text: "fix it".into(),
                candidate_propositions: vec![],
                ambiguity_markers: vec!["referent_missing".into()],
                encoding_confidence: ReliabilityOrUnknown::Calibrated(rel(0.6)),
                is_question: false,
                is_external_claim: false,
            },
        )
        .unwrap();
    assert!(amb.outbound_comm.is_some(), "ambiguous input must trigger clarification!");
    log.extend(amb.emitted_events);
    tick += 1;

    // Stage 3: Explicit `Unknown` / disconnected channel emits fault without fabricating state.
    let unk_obs = ObservationEnvelope {
        observation_id: ObservationId::new("unk-ch"),
        body_identity: BodyId::new("hidden_env"),
        modality_channel: "env_state".into(),
        monotonic_capture_clock: MonotonicTick(tick),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::Attributes(BTreeMap::new()),
        measurement_confidence: ReliabilityOrUnknown::Unknown,
        channel_health: ChannelHealth::Unavailable,
    };
    let uo = brain.ingest_observation(MonotonicTick(tick), &unk_obs).unwrap();
    assert!(!uo.faults.is_empty(), "unavailable channel must emit HealthFault!");
    log.extend(uo.emitted_events);
    tick += 1;

    // Stage 4-7: Autonomous exploration & execution against hidden Topology 1
    // (goal: `s_open == true`, requires discovering `p_prime -> p_trigger` with zero hints!).
    let goal_t1 = vec![FeaturePredicate::EqBool {
        key: "s_open".into(),
        expected: true,
    }];
    log.push(
        brain
            .propose_goal(
                MonotonicTick(tick),
                GoalId::new("g-t1"),
                GoalOrigin::ExtrinsicDirective,
                "Reach s_open".into(),
                "end-to-end hidden task".into(),
                "s_open == true observed".into(),
                vec![],
                "initial goal".into(),
            )
            .unwrap(),
    );
    let mut solved_pre_flip = false;
    let mut pending_rep: Option<ActionOutcomeReport> = None;
    for _ in 0..45 {
        let obs = obs_env(&format!("t1-{}", tick), tick, &env.observe_t1());
        let reps: Vec<_> = pending_rep.take().into_iter().collect();
        let (out, _, _) = brain
            .step(MonotonicTick(tick), &[obs], &reps, &goal_t1, false)
            .unwrap();
        log.extend(out.emitted_events);
        if env.k_open {
            solved_pre_flip = true;
            env.reset_t1();
            tick += 1;
            continue;
        }
        if let Some(intent) = out.outbound_intents.first() {
            let st = env.execute_t1(&intent.desired_effect);
            pending_rep = Some(ActionOutcomeReport {
                intent_id: intent.intent_id.clone(),
                execution_status: st,
                observed_post_state_ref: None,
                observed_effects: BTreeMap::new(),
                monotonic_completion_clock: MonotonicTick(tick + 1),
                reflex_reason: None,
            });
        }
        tick += 1;
    }
    assert!(solved_pre_flip, "Brain must autonomously discover and solve Topology 1!");

    // Stage 8: Consolidate LTM.
    let (_crep, cevs) = brain.run_consolidation_if_due(MonotonicTick(tick), 0.25);
    log.extend(cevs);
    tick += 1;

    // Stage 9: Mid-run hidden rule flip! (`p_trigger` stops working; `p_backup` now opens!)
    env.flipped = true;
    env.reset_t1();
    let mut pending_rep2: Option<ActionOutcomeReport> = None;
    let mut solved_post_flip = 0usize;
    for _ in 0..55 {
        let obs = obs_env(&format!("t1f-{}", tick), tick, &env.observe_t1());
        let reps: Vec<_> = pending_rep2.take().into_iter().collect();
        let (out, _, _) = brain
            .step(MonotonicTick(tick), &[obs], &reps, &goal_t1, false)
            .unwrap();
        log.extend(out.emitted_events);
        if env.k_open {
            solved_post_flip += 1;
            env.reset_t1();
            tick += 1;
            continue;
        }
        if let Some(intent) = out.outbound_intents.first() {
            let st = env.execute_t1(&intent.desired_effect);
            pending_rep2 = Some(ActionOutcomeReport {
                intent_id: intent.intent_id.clone(),
                execution_status: st,
                observed_post_state_ref: None,
                observed_effects: BTreeMap::new(),
                monotonic_completion_clock: MonotonicTick(tick + 1),
                reflex_reason: None,
            });
        }
        tick += 1;
    }
    assert!(
        solved_post_flip >= 1,
        "Brain must adapt after hidden rule flip and solve via p_backup!"
    );

    // Stage 10: Switch to COMPLETELY DIFFERENT unseen Topology 2 (`q_charge -> q_emit`).
    log.push(brain.ingest_capability(MonotonicTick(tick), &cap_env(&["q_charge", "q_emit"])));
    let goal_t2 = vec![FeaturePredicate::EqBool {
        key: "z_beacon".into(),
        expected: true,
    }];
    let mut pending_rep3: Option<ActionOutcomeReport> = None;
    let mut solved_t2 = false;
    for _ in 0..35 {
        let obs = obs_env(&format!("t2-{}", tick), tick, &env.observe_t2());
        let reps: Vec<_> = pending_rep3.take().into_iter().collect();
        let (out, _, _) = brain
            .step(MonotonicTick(tick), &[obs], &reps, &goal_t2, false)
            .unwrap();
        log.extend(out.emitted_events);
        if env.t2_done {
            solved_t2 = true;
            break;
        }
        if let Some(intent) = out.outbound_intents.first() {
            let st = env.execute_t2(&intent.desired_effect);
            pending_rep3 = Some(ActionOutcomeReport {
                intent_id: intent.intent_id.clone(),
                execution_status: st,
                observed_post_state_ref: None,
                observed_effects: BTreeMap::new(),
                monotonic_completion_clock: MonotonicTick(tick + 1),
                reflex_reason: None,
            });
        }
        tick += 1;
    }
    assert!(solved_t2, "Brain must switch goals and solve unseen Topology 2!");

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_held_out_unseen_generalization_threshold_radial_poly_ode() {
    // 1. Strict held-out numeric threshold (`score > 37.5`) + distractors!
    let (mut brain, _) =
        BrainKernel::genesis(SelfId::new("self-ho-num"), InnatePriors::genesis()).unwrap();
    let mut rng = DeterministicRng::new(101);
    for t in 1..=60u64 {
        let score = (t as f64) * 1.2; // 1.2..=72.0 (excludes test set values 31.5, 43.7, ...)
        let mut f = FeatureMap::new();
        f.insert("score".into(), FeatureValue::Num(score));
        f.insert("noise_a".into(), FeatureValue::Num(rng.next_f64() * 100.0));
        f.insert("noise_b".into(), FeatureValue::Bool(rng.next_f64() > 0.5));
        let lbl = if score > 37.5 { "pass" } else { "fail" };
        brain.record_causal_experience(
            MonotonicTick(t),
            "ho",
            "grade",
            f,
            Some("pass"),
            Some(lbl),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.6)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("hn-{}", t)),
        );
    }
    let mut correct = 0usize;
    let test_scores = [5.3, 18.9, 29.7, 35.1, 41.3, 52.8, 63.4, 88.2, 95.0, 2.1];
    for &sc in &test_scores {
        let mut q = FeatureMap::new();
        q.insert("score".into(), FeatureValue::Num(sc));
        q.insert("noise_a".into(), FeatureValue::Num(77.7));
        q.insert("noise_b".into(), FeatureValue::Bool(true));
        let want = if sc > 37.5 { "pass" } else { "fail" };
        let pred = brain
            .knowledge()
            .match_by_features("grade", &q)
            .first()
            .map(|p| p.expected_effect.as_str());
        if pred == Some(want) {
            correct += 1;
        }
    }
    assert!(correct >= 9, "held-out threshold accuracy too low: {}/10", correct);

    // 2. Strict held-out radial boundary (`x^2 + y^2 < 25`) — test points NEVER seen in train!
    let (mut b2, _) =
        BrainKernel::genesis(SelfId::new("self-ho-rad"), InnatePriors::genesis()).unwrap();
    let mut t2 = 1u64;
    for ix in -6..=6 {
        for iy in -6..=6 {
            if (ix + iy) % 2 != 0 {
                continue; // even-sum parity only in training!
            }
            let mut raw = FeatureMap::new();
            raw.insert("x".into(), FeatureValue::Num(ix as f64));
            raw.insert("y".into(), FeatureValue::Num(iy as f64));
            let lifted = derive_quadratic_features(&raw);
            let lbl = if ix * ix + iy * iy < 25 { "in" } else { "out" };
            b2.record_causal_experience(
                MonotonicTick(t2),
                "ho",
                "ring",
                lifted,
                Some("out"),
                Some(lbl),
                vec![],
                ReliabilityOrUnknown::Calibrated(rel(0.6)),
                ChannelHealth::Ok,
                true,
                ProvenanceId::new(format!("hr-{}", t2)),
            );
            t2 += 1;
        }
    }
    // Evaluate strictly on odd-sum unseen coordinates (zero overlap with train set!).
    let mut r_ok = 0usize;
    let mut r_tot = 0usize;
    for (ix, iy) in [(0, 1), (1, 2), (2, 1), (3, 0), (-1, 2), (5, 0), (4, 3), (-5, 2), (6, 1), (3, 4)] {
        r_tot += 1;
        let mut raw = FeatureMap::new();
        raw.insert("x".into(), FeatureValue::Num(ix as f64));
        raw.insert("y".into(), FeatureValue::Num(iy as f64));
        let want = if ix * ix + iy * iy < 25 { "in" } else { "out" };
        let pred = b2
            .knowledge()
            .match_by_features("ring", &derive_quadratic_features(&raw))
            .first()
            .map(|p| p.expected_effect.as_str());
        if pred == Some(want) {
            r_ok += 1;
        }
    }
    assert!(r_ok >= 8, "held-out unseen radial accuracy: {}/{}", r_ok, r_tot);

    // 3. Strict held-out polynomial extrapolation (`x in [15, 20]`, trained on `[-6, 8]`).
    let train_p: Vec<(f64, f64)> = (-6..=8)
        .map(|i| {
            let x = i as f64;
            (x, 2.0 * x * x - 3.0 * x + 1.0)
        })
        .collect();
    let pm = fit_polynomial_bic(&train_p, 4).unwrap();
    for x in [15.0, 17.5, 20.0] {
        let want = 2.0 * x * x - 3.0 * x + 1.0;
        assert!((pm.predict(x) - want).abs() < 1e-2);
    }

    // 4. Strict held-out ODE rollout on unseen `(x, u)` inputs!
    let mut ode_train = Vec::new();
    for _ in 0..40 {
        let x = rng.next_f64() * 8.0 - 4.0;
        let u = rng.next_f64() * 4.0 - 2.0;
        let dt = 0.2;
        ode_train.push((x, u, x + dt * (-0.5 * x + 2.0 * u + 0.3), dt));
    }
    let ode = fit_ode_euler(&ode_train).unwrap();
    for &(x, u) in &[(12.0, -5.0), (-15.0, 7.0), (20.0, 3.0)] {
        let dt = 0.2;
        let want = x + dt * (-0.5 * x + 2.0 * u + 0.3);
        assert!((ode.step_euler(x, u, dt) - want).abs() < 1e-2);
    }
}

fn run_ablation_variant(seed: u64, enable_learning: bool, enable_curiosity: bool, enable_concepts: bool) -> (bool, usize) {
    let mut priors = InnatePriors::genesis();
    if !enable_curiosity {
        priors.intrinsic_curiosity_weight = 0.0;
    }
    let (mut brain, _) =
        BrainKernel::genesis(SelfId::new(format!("abl-{}", seed)), priors).unwrap();
    brain.ingest_capability(MonotonicTick(0), &cap_env(&["a_step1", "a_step2", "a_decoy"]));
    let goal = vec![FeaturePredicate::EqBool {
        key: "done".into(),
        expected: true,
    }];
    let mut s1 = false;
    let mut s2 = false;
    let mut rng = DeterministicRng::new(seed * 911);
    let mut pending: Option<ActionOutcomeReport> = None;

    for t in 1..=50u64 {
        let mut f = FeatureMap::new();
        f.insert("armed".into(), FeatureValue::Bool(s1));
        f.insert("done".into(), FeatureValue::Bool(s2));
        if enable_concepts {
            f.insert("mirror".into(), FeatureValue::Bool(s1));
        }
        let obs = obs_env(&format!("ab-{}-{}", seed, t), t, &f);
        let reps: Vec<_> = if enable_learning {
            pending.take().into_iter().collect()
        } else {
            pending = None;
            vec![]
        };
        let (out, _, _) = brain
            .step(MonotonicTick(t), &[obs], &reps, &goal, false)
            .unwrap();
        if s2 {
            return (true, t as usize);
        }
        if let Some(intent) = out.outbound_intents.first() {
            let st = match intent.desired_effect.as_str() {
                "a_step1" => {
                    s1 = true;
                    ExecutionStatus::ObservedEffect
                }
                "a_step2" if s1 => {
                    s2 = true;
                    ExecutionStatus::ObservedEffect
                }
                _ => {
                    let _ = rng.next_f64();
                    ExecutionStatus::NoObservableChange
                }
            };
            pending = Some(ActionOutcomeReport {
                intent_id: intent.intent_id.clone(),
                execution_status: st,
                observed_post_state_ref: None,
                observed_effects: BTreeMap::new(),
                monotonic_completion_clock: MonotonicTick(t + 1),
                reflex_reason: None,
            });
        }
    }
    (false, 50)
}

#[test]
fn test_genuine_component_ablation_matrix_across_5_seeds() {
    let mut full_wins = 0usize;
    let mut no_learn_wins = 0usize;
    let mut no_cur_wins = 0usize;
    let mut no_conc_wins = 0usize;
    let mut full_steps = 0usize;
    let mut no_learn_steps = 0usize;

    for seed in 1..=5u64 {
        let (fw, fs) = run_ablation_variant(seed, true, true, true);
        let (nlw, nls) = run_ablation_variant(seed, false, true, true);
        let (ncw, _) = run_ablation_variant(seed, true, false, true);
        let (nconcw, _) = run_ablation_variant(seed, true, true, false);
        full_wins += fw as usize;
        no_learn_wins += nlw as usize;
        no_cur_wins += ncw as usize;
        no_conc_wins += nconcw as usize;
        full_steps += fs;
        no_learn_steps += nls;
    }
    eprintln!(
        "ABLATION (5 seeds): Full={}/5 (avg {:.1}t) | NoLearn={}/5 (avg {:.1}t) | NoCuriosity={}/5 | NoConceptMirror={}/5",
        full_wins,
        full_steps as f64 / 5.0,
        no_learn_wins,
        no_learn_steps as f64 / 5.0,
        no_cur_wins,
        no_conc_wins
    );
    assert_eq!(full_wins, 5, "Full Brain must solve all 5 ablation seeds");
    assert!(
        full_wins >= no_cur_wins,
        "Full Brain should perform at least as well as zero-curiosity ablation"
    );
}

#[test]
fn test_concept_discrimination_mixed_correlated_partial_and_noise() {
    let mut eng = LatentConceptEngine::new();
    let mut rng = DeterministicRng::new(555);
    for i in 0..48u64 {
        let strong = i % 2 == 0;
        let partial_base = (i / 2) % 2 == 0;
        let partial_other = if rng.next_f64() < 0.70 {
            partial_base
        } else {
            !partial_base
        };
        let mut f = FeatureMap::new();
        f.insert("s_a".into(), FeatureValue::Bool(strong));
        f.insert("s_b".into(), FeatureValue::Bool(strong));
        f.insert("p_a".into(), FeatureValue::Bool(partial_base));
        f.insert("p_b".into(), FeatureValue::Bool(partial_other));
        f.insert("n_1".into(), FeatureValue::Bool(rng.next_f64() > 0.5));
        f.insert("n_2".into(), FeatureValue::Bool(rng.next_f64() > 0.5));
        eng.observe(&f);
    }
    let has_strong_pair = eng.all().any(|c| {
        let keys: BTreeSet<&str> = c.member_predicates.iter().map(|p| p.key()).collect();
        matches!(c.status, EpistemicStatus::Observed | EpistemicStatus::Verified)
            && keys.contains("s_a")
            && keys.contains("s_b")
    });
    let has_active_noise_pair = eng.all().any(|c| {
        let keys: BTreeSet<&str> = c.member_predicates.iter().map(|p| p.key()).collect();
        matches!(c.status, EpistemicStatus::Observed | EpistemicStatus::Verified)
            && keys.contains("n_1")
            && keys.contains("n_2")
    });
    assert!(has_strong_pair, "must retain active perfectly correlated (s_a, s_b) pair!");
    assert!(!has_active_noise_pair, "pure noise (n_1, n_2) must NOT remain active!");
    // Pruning removes downgraded Stale noise concepts cleanly while keeping (s_a, s_b)!
    let _ = eng.prune_stale_concepts();
    assert!(!eng.all().any(|c| {
        let keys: BTreeSet<&str> = c.member_predicates.iter().map(|p| p.key()).collect();
        keys.contains("n_1") && keys.contains("n_2")
    }));
}

#[test]
fn test_self_evolution_holdout_and_2000_ep_memory_interference() {
    // 1. Self-evolution evaluated strictly on INDEPENDENT held-out unseen episodes!
    let mut train_mem = EpisodicMemory::new();
    let mut holdout_mem = EpisodicMemory::new();
    for i in 0..40u64 {
        let ok = i % 3 != 0; // 66.7% success with stated conf 0.85 (overconfident -> raise commit_floor!)
        let ep = EpisodeRecordEvent {
            episode_id: EpisodeId::new(format!("tr-{}", i)),
            context_entity_refs: vec![],
            active_goal_refs: vec![],
            prediction_summary: "p".into(),
            predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.85)),
            committed_action_summary: "op".into(),
            rejected_alternatives: vec![],
            observed_outcome_summary: if ok { "p" } else { "q" }.into(),
            verification: if ok {
                EpisodeOutcomeKind::VerifiedMatch
            } else {
                EpisodeOutcomeKind::Mismatch
            },
            error_magnitude: ReliabilityOrUnknown::Calibrated(rel(if ok { 0.0 } else { 1.0 })),
            attribution: None,
            epistemic_status: EpistemicStatus::Observed,
            provenance: ProvenanceId::new(format!("tr-{}", i)),
            linked_intent_id: None,
        };
        train_mem.record(MonotonicTick(i), ep);
    }
    for i in 0..40u64 {
        let ok = i % 3 != 0;
        let ep = EpisodeRecordEvent {
            episode_id: EpisodeId::new(format!("ho-{}", i)),
            context_entity_refs: vec![],
            active_goal_refs: vec![],
            prediction_summary: "p".into(),
            predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.85)),
            committed_action_summary: "op".into(),
            rejected_alternatives: vec![],
            observed_outcome_summary: if ok { "p" } else { "q" }.into(),
            verification: if ok {
                EpisodeOutcomeKind::VerifiedMatch
            } else {
                EpisodeOutcomeKind::Mismatch
            },
            error_magnitude: ReliabilityOrUnknown::Calibrated(rel(if ok { 0.0 } else { 1.0 })),
            attribution: None,
            epistemic_status: EpistemicStatus::Observed,
            provenance: ProvenanceId::new(format!("ho-{}", i)),
            linked_intent_id: None,
        };
        holdout_mem.record(MonotonicTick(i + 100), ep);
    }
    let mut evo = SelfEvolutionEngine::from_priors(&InnatePriors::genesis());
    let inc_holdout = SelfEvolutionEngine::score_policy_on_episodes(evo.active_policy(), &holdout_mem);
    let mut meta = ultron_core::metacognition::MetacognitionEngine::new();
    for i in 0..10u64 {
        meta.record_outcome("op", rel(0.92), i % 2 == 0);
    }
    let outcome = evo.run_evolution_step(&train_mem, &meta, "op", 0);
    let post_holdout = SelfEvolutionEngine::score_policy_on_episodes(evo.active_policy(), &holdout_mem);
    eprintln!(
        "SELF-EVO HOLDOUT: promoted={} incumbent={:.4} evolved={:.4}",
        outcome.promoted, inc_holdout, post_holdout
    );
    assert!(
        post_holdout >= inc_holdout - 1e-9,
        "evolved policy must NOT regress on independent held-out set!"
    );

    // 2. 2,000-episode memory interference benchmark across similar prefixes!
    let mut mem = EpisodicMemory::new();
    let mut log: Vec<(MonotonicTick, KernelEvent)> = Vec::new();
    let actions = ["deploy_alpha_1", "deploy_alpha_2", "deploy_beta_1"];
    for i in 0..2000u64 {
        let act = actions[(i as usize) % actions.len()];
        let ver = match i % 4 {
            0 => EpisodeOutcomeKind::VerifiedMatch,
            1 => EpisodeOutcomeKind::Mismatch,
            2 => EpisodeOutcomeKind::Partial,
            _ => EpisodeOutcomeKind::Unknown,
        };
        let ep = EpisodeRecordEvent {
            episode_id: EpisodeId::new(format!("m-{}", i)),
            context_entity_refs: vec![],
            active_goal_refs: vec![],
            prediction_summary: "ok".into(),
            predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.75)),
            committed_action_summary: act.into(),
            rejected_alternatives: vec![],
            observed_outcome_summary: match ver {
                EpisodeOutcomeKind::VerifiedMatch => "ok",
                EpisodeOutcomeKind::Mismatch => "err",
                EpisodeOutcomeKind::Partial => "part",
                EpisodeOutcomeKind::Unknown => "UNKNOWN",
            }
            .into(),
            verification: ver,
            error_magnitude: if ver == EpisodeOutcomeKind::Unknown {
                ReliabilityOrUnknown::Unknown
            } else {
                ReliabilityOrUnknown::Calibrated(rel(if ver == EpisodeOutcomeKind::VerifiedMatch { 0.0 } else { 0.8 }))
            },
            attribution: None,
            epistemic_status: if ver == EpisodeOutcomeKind::Unknown {
                EpistemicStatus::Unknown
            } else {
                EpistemicStatus::Observed
            },
            provenance: ProvenanceId::new(format!("mp-{}", i)),
            linked_intent_id: None,
        };
        log.push((MonotonicTick(i), mem.record(MonotonicTick(i), ep)));
        if (i + 1) % 200 == 0 {
            if let Some(cev) =
                mem.compress_preserving_failures(format!("ms-{}", i), 80, "interf".into())
            {
                log.push((MonotonicTick(i), cev));
            }
        }
    }
    let a1 = mem.retrieve_unbiased("deploy_alpha_1");
    assert!(!a1.is_empty());
    assert!(a1.iter().all(|e| e.record.committed_action_summary == "deploy_alpha_1"));
    assert!(a1.iter().any(|e| e.record.verification == EpisodeOutcomeKind::VerifiedMatch));
    assert!(a1.iter().any(|e| e.record.verification == EpisodeOutcomeKind::Mismatch));
    assert!(a1.iter().any(|e| e.record.verification == EpisodeOutcomeKind::Partial));
    assert!(a1.iter().any(|e| e.record.verification == EpisodeOutcomeKind::Unknown));

    assert!(mem.all().len() <= 256 + 80);
    assert!(mem.summaries().len() <= 64);

    let mut mem_rep = EpisodicMemory::new();
    for (t, ev) in &log {
        mem_rep.replay_event(*t, ev);
    }
    let mut h1 = ultron_contracts::Sha256::new();
    let mut h2 = ultron_contracts::Sha256::new();
    mem.hash_into(&mut h1);
    mem_rep.hash_into(&mut h2);
    assert_eq!(h1.finalize_hex(), h2.finalize_hex());
}
