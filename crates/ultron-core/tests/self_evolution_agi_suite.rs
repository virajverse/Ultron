//! Zero-cheat, zero-spoon-feeding verification suite for ULTRON's self-evolution
//! and core AGI engines:
//! 1. Unsupervised Latent Concept Discovery (`concepts.rs` — PMI + MDL/BIC + Welford)
//! 2. Hierarchical Macro-Skill Synthesis & 1-hop planning (`skills.rs` + `prediction.rs`)
//! 3. Tier-2 Self-Evolution Counterfactual A/B Gate + Auto-Rollback + Tier-1 Lock (`self_evolve.rs`)
//! 4. Bounded VF2-style Graph-Isomorphism Analogy (`analogy.rs` — zero name overlap)
//! 5. Lindley Active Experiment Design, Simpson Confounding Check & OLS Dynamics (`experiments.rs`)
//! 6. End-to-end `BrainKernel::step(...)` bit-exact SHA-256 event-log replay parity.

use std::collections::BTreeMap;

use ultron_contracts::{
    ActionOutcomeReport, ActuationPrimitive, BodyHealth, BodyId, CapabilityAdvertisement,
    ChannelHealth, DynamicTelemetry, EntityId, EpistemicStatus, EpistemicValue, ExecutionStatus,
    FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue, KernelError, ModalitySpec,
    MonotonicTick, ObservationEnvelope, ObservationId, ProvenanceId, Reliability,
    ReliabilityOrUnknown, ReversibilityClass, SelfId, SignalPayload,
};
use ultron_core::analogy::{CausalGraph, EdgeRole, NodeRole};
use ultron_core::experiments::{
    RivalHypothesis, check_backdoor_confounding, fit_linear_law, select_most_informative_experiment,
};
use ultron_core::{BrainKernel, InnatePriors};

fn rel(v: f64) -> Reliability {
    Reliability::new(v).expect("valid reliability")
}

fn raw_obs(obs_id: &str, tick: u64, feats: &[(&str, FeatureValue)]) -> ObservationEnvelope {
    let mut map = BTreeMap::new();
    for (k, v) in feats {
        map.insert(
            (*k).to_string(),
            EpistemicValue::known(
                v.clone(),
                EpistemicStatus::Observed,
                rel(0.9),
                ProvenanceId::new(obs_id),
                MonotonicTick(tick),
            )
            .unwrap(),
        );
    }
    ObservationEnvelope {
        observation_id: ObservationId::new(obs_id),
        body_identity: BodyId::new("env"),
        modality_channel: "raw".into(),
        monotonic_capture_clock: MonotonicTick(tick),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("scene")),
            features: map,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.9)),
        channel_health: ChannelHealth::Ok,
    }
}

#[test]
fn test_latent_concept_discovery_and_rule_learning_over_invented_concept() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-lat"), InnatePriors::genesis()).unwrap();
    let cap_ev = brain.ingest_capability(
        MonotonicTick(0),
        &CapabilityAdvertisement {
            body_identity: BodyId::new("env"),
            origin_label: "sim".into(),
            trust_tier: rel(0.95),
            modalities_observed: vec![ModalitySpec {
                channel_name: "raw".into(),
                reference_frame: "norm".into(),
                nominal_reliability: ReliabilityOrUnknown::Calibrated(rel(0.95)),
            }],
            actuation_primitives: vec![],
            dynamic_telemetry: DynamicTelemetry {
                health: BodyHealth::Ready,
                latency_ticks_estimate: Some(1),
                load_ratio: ReliabilityOrUnknown::Unknown,
                energy_ratio: ReliabilityOrUnknown::Unknown,
                active_faults: vec![],
                reported_at: MonotonicTick(0),
            },
        },
    );
    let mut log = vec![ev0, cap_ev];

    // 20 observations where (sig_a == true, sig_b == true) co-occur cleanly 10x,
    // both false 10x, while `noise` alternates independently!
    for i in 0..20u64 {
        let on = (i % 2) == 0;
        let noise = ((i / 2) % 2) == 0;
        let obs = raw_obs(
            &format!("o-{}", i),
            i + 1,
            &[
                ("sig_a", FeatureValue::Bool(on)),
                ("sig_b", FeatureValue::Bool(on)),
                ("noise", FeatureValue::Bool(noise)),
            ],
        );
        let (out, _, _) = brain
            .step(MonotonicTick(i + 1), &[obs], &[], &[], false)
            .unwrap();
        log.extend(out.emitted_events);
    }

    let concepts: Vec<_> = brain
        .concepts()
        .all()
        .filter(|c| matches!(c.status, EpistemicStatus::Verified | EpistemicStatus::Observed))
        .collect();
    assert!(!concepts.is_empty(), "must invent at least one latent concept");
    // Distractor `noise` must NOT be paired into the discovered concept!
    for c in &concepts {
        assert!(
            c.member_predicates.iter().all(|p| p.key() != "noise"),
            "independent noise leaked into latent concept: {:?}",
            c.member_predicates
        );
        assert!(c.pmi_bits > 0.0);
    }

    // Augmented representation must inject `latent:lat_*` boolean automatically!
    let mut sample = FeatureMap::new();
    sample.insert("sig_a".into(), FeatureValue::Bool(true));
    sample.insert("sig_b".into(), FeatureValue::Bool(true));
    let aug = brain.concepts().augment_features(&sample);
    assert!(aug.keys().any(|k| k.starts_with("latent:lat_")));

    // Replay parity with invented concepts!
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_macro_skill_synthesis_compresses_4_step_chain_and_survives_replay() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-skill"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];

    // Teach 4 isolated 1-step transitions: s0->s1->s2->s3->goal.
    let chain = [
        ("op_1", "k0", "k1"),
        ("op_2", "k1", "k2"),
        ("op_3", "k2", "k3"),
        ("op_4", "k3", "goal"),
    ];
    let mut tick = 1u64;
    for (act, req, eff) in chain {
        for _ in 0..2 {
            let mut f_pos = FeatureMap::new();
            f_pos.insert(req.into(), FeatureValue::Bool(true));
            log.extend(brain.record_causal_experience(
                MonotonicTick(tick),
                "dom",
                act,
                f_pos,
                Some(&format!("{}=true", eff)),
                Some(&format!("{}=true", eff)),
                vec![FeatureEffect::SetBool {
                    key: eff.into(),
                    value: true,
                }],
                ReliabilityOrUnknown::Calibrated(rel(0.95)),
                ChannelHealth::Ok,
                true,
                ProvenanceId::new(format!("p-{}", tick)),
            ));
            tick += 1;
            let mut f_neg = FeatureMap::new();
            f_neg.insert(req.into(), FeatureValue::Bool(false));
            log.extend(brain.record_causal_experience(
                MonotonicTick(tick),
                "dom",
                act,
                f_neg,
                Some("noop"),
                Some("noop"),
                vec![],
                ReliabilityOrUnknown::Calibrated(rel(0.95)),
                ChannelHealth::Ok,
                true,
                ProvenanceId::new(format!("n-{}", tick)),
            ));
            tick += 1;
        }
    }

    let mut init = FeatureMap::new();
    init.insert("k0".into(), FeatureValue::Bool(true));
    let avail: Vec<String> = chain.iter().map(|c| c.0.to_string()).collect();
    let goal = vec![FeaturePredicate::EqBool {
        key: "goal".into(),
        expected: true,
    }];

    // Primitive planner CANNOT solve in depth=1!
    assert!(
        brain
            .plan_goal_multi_step(&init, &avail, &goal, 1, 8, 64, 0.05)
            .is_none()
    );
    // Depth=5 solves cleanly -> synthesize macro-skill!
    let full_plan = brain
        .plan_goal_multi_step(&init, &avail, &goal, 5, 8, 64, 0.05)
        .expect("4-step plan found");
    assert_eq!(full_plan.steps.len(), 4);

    let skill_ev = brain
        .synthesize_skill_from_plan(MonotonicTick(tick), &full_plan)
        .expect("macro-skill synthesized");
    log.push(skill_ev);
    assert_eq!(brain.skills().len(), 1);
    let skill = brain.skills().all().next().unwrap();
    // Internally produced keys (`k1`, `k2`, `k3`) MUST be lifted out of entry preconditions!
    assert_eq!(skill.entry_predicates.len(), 1);
    assert_eq!(skill.entry_predicates[0].key(), "k0");

    // NOW hierarchical planner solves the entire 4-step chain in **depth = 1** (1 macro-hop!)
    let hplan = brain
        .plan_goal_hierarchical(&init, &avail, &goal, 1, 8, 64, 0.05)
        .expect("hierarchical planner solves 4-step task in 1 macro-hop!");
    assert_eq!(hplan.steps.len(), 4);
    assert_eq!(hplan.steps[0].action, "op_1");
    assert_eq!(hplan.steps[3].action, "op_4");

    // Replay preserves macro-skill identically!
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_tier_two_self_evolution_promotes_improvement_blocks_tier_one_and_rolls_back() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-evo"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];

    // 1. Tier-1 Constitutional Constraints CANNOT be evolved!
    for locked in ["safety_bounds", "non_fabrication", "unknown_honesty", "constitutional_integrity"] {
        assert!(matches!(
            brain.attempt_policy_mutation(locked),
            Err(KernelError::TierOneConstraintViolation(_))
        ));
    }

    // 2. Feed 9 overconfident mismatch episodes (`conf=0.90`, `obs="fail"` vs `pred="ok"`)
    //    so disjoint train/holdout split (`6 train + 3 holdout`) is enforced (`AUD-B05`).
    let start_floor = brain.evolution().active_policy().commit_floor;
    let start_curiosity = brain.evolution().active_policy().curiosity_weight;
    for i in 0..9u64 {
        let mut f = FeatureMap::new();
        f.insert("x".into(), FeatureValue::Bool(true));
        log.extend(brain.record_causal_experience(
            MonotonicTick(i + 1),
            "evo_dom",
            "risky_op",
            f,
            Some("ok"),
            Some("fail"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.90)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("evo_dom:e-{}", i)),
        ));
    }

    // Wrong domain MUST NOT fall back to `evo_dom` or `autonomous` (`AUD-B05`).
    let (other_dom_out, _) = brain.evolve_tier_two_policy(MonotonicTick(9), "other_dom");
    assert!(!other_dom_out.evaluated && !other_dom_out.promoted);

    // 3. Self-evolution diagnoses overconfidence/mismatches & promotes strictly improving Tier-2 policy!
    let (evo_out, evo_ev) = brain.evolve_tier_two_policy(MonotonicTick(10), "evo_dom");
    assert!(evo_out.promoted, "expected counterfactual improvement promotion: {:?}", evo_out);
    assert!(evo_out.candidate_score > evo_out.incumbent_score);
    let ev = evo_ev.expect("PolicyEvolved event emitted");
    log.push(ev);

    let after_policy = brain.evolution().active_policy();
    assert!(
        after_policy.commit_floor > start_floor
            || after_policy.curiosity_weight > start_curiosity,
        "live Tier-2 policy must actually change!"
    );

    // Live BrainKernel priors must stay synchronized with evolved policy!
    assert_eq!(
        brain.priors().autonomous_commit_confidence_floor,
        after_policy.commit_floor
    );
    assert_eq!(
        brain.priors().intrinsic_curiosity_weight,
        after_policy.curiosity_weight
    );

    // 4. Replay parity with PolicyEvolved event!
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
    assert_eq!(
        replayed.evolution().active_policy().generation,
        brain.evolution().active_policy().generation
    );

    // 5. Simulate sudden post-promotion regression (high-confidence 0.95 mismatches above new floor):
    //    rollback watchdog MUST detect score drop vs promised `cand_score` and auto-revert!
    for i in 0..9u64 {
        let mut f = FeatureMap::new();
        f.insert("x".into(), FeatureValue::Bool(true));
        log.extend(brain.record_causal_experience(
            MonotonicTick(20 + i),
            "evo_dom",
            "risky_op",
            f,
            Some("ok"),
            Some("fail"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.95)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("evo_dom:reg-{}", i)),
        ));
    }
    let (rb_out, rb_ev) = brain.evolve_tier_two_policy(MonotonicTick(30), "evo_dom");
    assert!(rb_out.rolled_back, "expected watchdog auto-rollback: {:?}", rb_out);
    log.push(rb_ev.expect("PolicyRolledBack event emitted"));
    assert_eq!(brain.evolution().rollbacks(), 1);
    assert_eq!(brain.evolution().active_policy().commit_floor, start_floor);
    let replayed_rb = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed_rb.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_full_vf2_graph_isomorphism_analogy_zero_name_overlap() {
    let (mut brain, _ev0) =
        BrainKernel::genesis(SelfId::new("self-iso"), InnatePriors::genesis()).unwrap();

    // Teach & verify a multi-node relational principle:
    // `gate_key == true --Guards--> open_gate --FlipsTrue--> bridge_open & --FlipsFalse--> alarm`.
    for i in 0..3u64 {
        let mut f = FeatureMap::new();
        f.insert("gate_key".into(), FeatureValue::Bool(true));
        brain.record_causal_experience(
            MonotonicTick(i + 1),
            "dom_a",
            "open_gate",
            f,
            Some("bridge_open=true&alarm=false"),
            Some("bridge_open=true&alarm=false"),
            vec![
                FeatureEffect::SetBool {
                    key: "bridge_open".into(),
                    value: true,
                },
                FeatureEffect::SetBool {
                    key: "alarm".into(),
                    value: false,
                },
            ],
            ReliabilityOrUnknown::Calibrated(rel(0.95)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("ga-{}", i)),
        );
    }

    // Build a completely renamed target graph with ZERO overlapping node names!
    let mut target = CausalGraph::default();
    let tk = target.add_node("token_x".into(), NodeRole::FeatureBool).unwrap();
    let ta = target.add_node("trigger_y".into(), NodeRole::Action).unwrap();
    let ts = target.add_node("span_z".into(), NodeRole::FeatureBool).unwrap();
    let tr = target.add_node("siren_q".into(), NodeRole::FeatureBool).unwrap();
    target.add_edge(tk, ta, EdgeRole::Guards);
    target.add_edge(ta, ts, EdgeRole::FlipsBoolTrue);
    target.add_edge(ta, tr, EdgeRole::FlipsBoolFalse);

    let hits = brain
        .discover_graph_analogies(MonotonicTick(10), &target, ProvenanceId::new("iso-scan"))
        .unwrap();
    assert!(!hits.is_empty(), "VF2 subgraph isomorphism must match renamed topology");
    let (m, _ev) = &hits[0];
    assert_eq!(m.status, EpistemicStatus::Hypothesis);
    assert!(m.hypothesis_confidence.get() < 0.50);
    assert!(m.node_mapping.contains(&("open_gate".into(), "trigger_y".into())));
    assert!(m.node_mapping.contains(&("bridge_open".into(), "span_z".into())));
    assert!(m.node_mapping.contains(&("alarm".into(), "siren_q".into())));

    // Negative control: flip edge polarity (`FlipsBoolFalse` -> `FlipsBoolTrue`) -> MUST NOT match!
    let mut broken = CausalGraph::default();
    let bk = broken.add_node("token_x".into(), NodeRole::FeatureBool).unwrap();
    let ba = broken.add_node("trigger_y".into(), NodeRole::Action).unwrap();
    let bs = broken.add_node("span_z".into(), NodeRole::FeatureBool).unwrap();
    let br = broken.add_node("siren_q".into(), NodeRole::FeatureBool).unwrap();
    broken.add_edge(bk, ba, EdgeRole::Guards);
    broken.add_edge(ba, bs, EdgeRole::FlipsBoolTrue);
    broken.add_edge(ba, br, EdgeRole::FlipsBoolTrue);

    let miss = brain
        .discover_graph_analogies(MonotonicTick(11), &broken, ProvenanceId::new("iso-neg"))
        .unwrap();
    assert!(miss.is_empty(), "structurally incompatible graph must NOT falsely match!");
}

#[test]
fn test_active_experiment_design_simpson_confounding_and_linear_dynamics() {
    // 1. Lindley Mutual Information experiment design.
    let mut h1_pred = BTreeMap::new();
    h1_pred.insert("act_same".into(), BTreeMap::from([("x".into(), 1.0)]));
    h1_pred.insert("act_split".into(), BTreeMap::from([("red".into(), 1.0)]));

    let mut h2_pred = BTreeMap::new();
    h2_pred.insert("act_same".into(), BTreeMap::from([("x".into(), 1.0)]));
    h2_pred.insert("act_split".into(), BTreeMap::from([("blue".into(), 1.0)]));

    let rec = select_most_informative_experiment(
        &["act_same".into(), "act_split".into()],
        &[
            RivalHypothesis {
                id: "H1".into(),
                prior_prob: 0.5,
                predictions: h1_pred,
            },
            RivalHypothesis {
                id: "H2".into(),
                prior_prob: 0.5,
                predictions: h2_pred,
            },
        ],
    )
    .expect("must recommend discriminating experiment");
    assert_eq!(rec.chosen_action, "act_split");
    assert!((rec.expected_info_gain_bits - 1.0).abs() < 1e-6);

    // 2. Back-door Simpson confounding check: confounder `z` drives both `x` and `y`.
    // When z=true: P(y|x=T)=0.50, P(y|x=F)=0.50 (WAIT: make most z=T have x=T and y=T -> crude > 0, adj = 0!).
    let mut samples = Vec::new();
    let mut add = |id: u64, x: bool, z: bool, y: &str| {
        let mut f = FeatureMap::new();
        f.insert("treat".into(), FeatureValue::Bool(x));
        f.insert("conf".into(), FeatureValue::Bool(z));
        samples.push(ultron_contracts::CausalSampleEvent {
            episode_id: ultron_contracts::EpisodeId::new(format!("s-{}", id)),
            action: "observe".into(),
            features: f,
            outcome_label: y.into(),
            effect_deltas: vec![],
            is_intervention: false,
            weight: 0.35,
        });
    };
    let mut id = 0u64;
    // Stratum z=true: 90% Y regardless of treat; treat=true is 9x more common!
    for _ in 0..18 {
        add(id, true, true, "hit");
        id += 1;
    }
    for _ in 0..2 {
        add(id, true, true, "miss");
        id += 1;
    }
    for _ in 0..9 {
        add(id, false, true, "hit");
        id += 1;
    }
    for _ in 0..1 {
        add(id, false, true, "miss");
        id += 1;
    }
    // Stratum z=false: 10% Y regardless of treat; treat=false is 9x more common!
    for _ in 0..1 {
        add(id, true, false, "hit");
        id += 1;
    }
    for _ in 0..9 {
        add(id, true, false, "miss");
        id += 1;
    }
    for _ in 0..2 {
        add(id, false, false, "hit");
        id += 1;
    }
    for _ in 0..18 {
        add(id, false, false, "miss");
        id += 1;
    }
    let crep = check_backdoor_confounding(&samples, "treat", "hit").expect("confounding report");
    // Exact math for this contingency table: P(hit|treat=T)=19/30=0.633, P(hit|treat=F)=11/30=0.367 => crude=0.267, adj_ate=0.0!
    assert!((crep.crude_effect - (8.0 / 30.0)).abs() < 1e-6, "crude={}", crep.crude_effect);
    assert!(crep.adjusted_ate.abs() < 1e-6, "adj={}", crep.adjusted_ate);
    assert!(crep.is_confounded);
    assert!(crep.needs_active_intervention);

    // 3. Exact OLS continuous linear dynamics: y = 2.5*x - 1.0.
    let pairs: Vec<(f64, f64)> = (0..10).map(|i| (i as f64, 2.5 * (i as f64) - 1.0)).collect();
    let law = fit_linear_law(&pairs).expect("linear fit");
    assert!((law.slope - 2.5).abs() < 1e-9);
    assert!((law.intercept + 1.0).abs() < 1e-9);
    assert!((law.r_squared - 1.0).abs() < 1e-9);
}

#[test]
fn test_closed_loop_step_evolves_concepts_and_replays_bit_exact_sha256() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-full"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];
    log.push(brain.ingest_capability(
        MonotonicTick(0),
        &CapabilityAdvertisement {
            body_identity: BodyId::new("env"),
            origin_label: "env".into(),
            trust_tier: rel(0.95),
            modalities_observed: vec![ModalitySpec {
                channel_name: "raw".into(),
                reference_frame: "norm".into(),
                nominal_reliability: ReliabilityOrUnknown::Calibrated(rel(0.95)),
            }],
            actuation_primitives: vec![ActuationPrimitive {
                primitive_name: "toggle".into(),
                reversibility: ReversibilityClass::Reversible,
                constraint_tags: vec![],
            }],
            dynamic_telemetry: DynamicTelemetry {
                health: BodyHealth::Ready,
                latency_ticks_estimate: Some(1),
                load_ratio: ReliabilityOrUnknown::Unknown,
                energy_ratio: ReliabilityOrUnknown::Unknown,
                active_faults: vec![],
                reported_at: MonotonicTick(0),
            },
        },
    ));

    let mut state = false;
    let mut pending: Option<ActionOutcomeReport> = None;
    for t in 1..=24u64 {
        let obs = raw_obs(
            &format!("cl-{}", t),
            t,
            &[
                ("fa", FeatureValue::Bool(state)),
                ("fb", FeatureValue::Bool(state)),
            ],
        );
        let reps: Vec<ActionOutcomeReport> = pending.take().into_iter().collect();
        let (out, _, _) = brain
            .step(MonotonicTick(t), &[obs], &reps, &[], false)
            .unwrap();
        log.extend(out.emitted_events);
        if let Some(intent) = out.outbound_intents.first() {
            state = !state;
            pending = Some(ActionOutcomeReport {
                intent_id: intent.intent_id.clone(),
                execution_status: ExecutionStatus::ObservedEffect,
                observed_post_state_ref: None,
                observed_effects: BTreeMap::new(),
                monotonic_completion_clock: MonotonicTick(t + 1),
                reflex_reason: None,
            });
        }
    }

    assert!(!brain.concepts().is_empty(), "step loop must invent latent concepts");
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}
