//! Production-grade adversarial, zero-hint, blind-transfer, ablation, chaos,
//! and 10,000-tick SHA-256 replay-parity verification suite.
//!
//! Rules honored strictly:
//! - Zero hints or pre-seeded domain answers fed into BrainKernel.
//! - Zero mocks or tautological asserts.
//! - Zero external crates (pure deterministic xorshift64 inside test fixture only).

use std::collections::BTreeMap;

use ultron_contracts::{
    BodyId, ChannelHealth, EntityId, EpistemicStatus, EpistemicValue,
    ExecutionStatus, FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue, KernelError,
    MonotonicTick, ObservationEnvelope, ObservationId, ProvenanceId, RelationId, Reliability,
    ReliabilityOrUnknown, ReversibilityClass, SelfId, Sha256, SignalPayload, WorldStratum,
    binary_entropy, information_gain_binary, kl_bernoulli, logit, safe_exp, safe_ln, sigmoid,
};
use ultron_core::meaning::construct_meaning_structural;
use ultron_core::prediction::ActionCandidate;
use ultron_core::{BrainKernel, InnatePriors};

/// Deterministic test-only PRNG (never inside `src/`).
struct XorShift64(u64);
impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn next_bool(&mut self) -> bool {
        (self.next_u64() & 1) == 1
    }
}

fn rel(v: f64) -> Reliability {
    Reliability::new(v).expect("valid reliability")
}

fn genesis(id: &str) -> (BrainKernel, Vec<ultron_contracts::StampedEvent>) {
    let (k, ev0) = BrainKernel::genesis(SelfId::new(id), InnatePriors::genesis()).unwrap();
    (k, vec![ev0])
}

#[test]
fn test_pure_no_std_math_and_nist_sha256_vectors() {
    // Official FIPS 180-4 SHA-256 test vectors.
    let h_empty = Sha256::new().finalize_hex();
    assert_eq!(
        h_empty,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    let mut h_abc = Sha256::new();
    h_abc.update(b"abc");
    assert_eq!(
        h_abc.finalize_hex(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    // ln / exp / logit / sigmoid accuracy.
    assert!((safe_ln(1.0).unwrap()).abs() < 1e-12);
    assert!((safe_ln(core::f64::consts::E).unwrap() - 1.0).abs() < 1e-11);
    assert!(safe_ln(0.0).is_none());
    assert!(safe_ln(-2.0).is_none());
    assert!(safe_ln(f64::NAN).is_none());
    assert!((safe_exp(0.0) - 1.0).abs() < 1e-12);
    assert!((safe_exp(1.0) - core::f64::consts::E).abs() < 1e-11);
    assert!(safe_exp(f64::NAN) == 1.0);

    for p in [0.02, 0.15, 0.5, 0.85, 0.98] {
        let rt = sigmoid(logit(p));
        assert!((rt - p).abs() < 1e-9, "logit/sigmoid failed for {}", p);
    }

    assert!((binary_entropy(0.5) - 1.0).abs() < 1e-9);
    assert!(binary_entropy(0.0) == 0.0);
    assert!(binary_entropy(1.0) == 0.0);
    assert!(kl_bernoulli(0.5, 0.5) < 1e-12);
    assert!(kl_bernoulli(0.9, 0.2) > 0.5);
    assert!((information_gain_binary(10, 0, 0, 10) - 1.0).abs() < 1e-9);
    assert!(information_gain_binary(5, 5, 5, 5) < 1e-9);
}

#[test]
fn test_bayesian_log_odds_multi_source_vs_stuck_sensor_and_multihop_causal_chain() {
    let (mut brain, mut log) = genesis("self-bayes");

    // 1. Snapshot isolation (`Arc` copy-on-write): before snapshot MUST never mutate!
    log.extend(
        brain
            .commit_world_entity(
                MonotonicTick(1),
                EntityId::new("node_a"),
                WorldStratum::ExternalEnvironment,
                "active".into(),
                BTreeMap::new(),
                EpistemicStatus::Observed,
                rel(0.65),
                ProvenanceId::new("s1"),
                0.0,
                false,
            )
            .unwrap(),
    );
    let snap_before = brain.world_snapshot();
    let conf_1 = snap_before
        .entities
        .get(&EntityId::new("node_a"))
        .unwrap()
        .confidence
        .get();

    // Independent source s2 corroborating "active" must raise confidence meaningfully.
    log.extend(
        brain
            .commit_world_entity_with_features(
                MonotonicTick(2),
                EntityId::new("node_a"),
                WorldStratum::ExternalEnvironment,
                "active".into(),
                BTreeMap::new(),
                BTreeMap::new(),
                EpistemicStatus::Observed,
                rel(0.65),
                ProvenanceId::new("s2"),
                Some("sensor-2".into()),
                0.0,
                false,
            )
            .unwrap(),
    );
    let conf_indep = brain
        .world_snapshot()
        .entities
        .get(&EntityId::new("node_a"))
        .unwrap()
        .confidence
        .get();
    assert!(conf_indep > conf_1 + 0.05);
    assert!(conf_indep <= 0.995, "Law 18: never allow perfect 1.0 certainty");
    // Immutable snapshot captured earlier MUST remain unchanged!
    assert_eq!(
        snap_before
            .entities
            .get(&EntityId::new("node_a"))
            .unwrap()
            .confidence
            .get(),
        conf_1
    );

    // Repeating the SAME stuck sensor 15 times must NOT inflate confidence like 15 independent sensors!
    let lo_before_spam = brain
        .world_snapshot()
        .entities
        .get(&EntityId::new("node_a"))
        .unwrap()
        .log_odds;
    for t in 3..18 {
        log.extend(
            brain
                .commit_world_entity_with_features(
                    MonotonicTick(t),
                    EntityId::new("node_a"),
                    WorldStratum::ExternalEnvironment,
                    "active".into(),
                    BTreeMap::new(),
                    BTreeMap::new(),
                    EpistemicStatus::Observed,
                    rel(0.65),
                    ProvenanceId::new(format!("spam-{}", t)),
                    Some("sensor-2".into()),
                    0.0,
                    false,
                )
                .unwrap(),
        );
    }
    let lo_after_spam = brain
        .world_snapshot()
        .entities
        .get(&EntityId::new("node_a"))
        .unwrap()
        .log_odds;
    // Compare delta vs what 15 independent sources would have added (15 * 0.619 = ~9.28!).
    assert!(
        lo_after_spam - lo_before_spam < 2.0,
        "stuck sensor must be strongly attenuated: delta={}",
        lo_after_spam - lo_before_spam
    );

    // Multi-hop causal chain with a cycle (node_a -> node_b -> node_c -> node_a).
    for (id, label) in [("node_b", "mid"), ("node_c", "end")] {
        log.extend(
            brain
                .commit_world_entity(
                    MonotonicTick(20),
                    EntityId::new(id),
                    WorldStratum::ExternalEnvironment,
                    label.into(),
                    BTreeMap::new(),
                    EpistemicStatus::Observed,
                    rel(0.80),
                    ProvenanceId::new("obs-chain"),
                    0.0,
                    false,
                )
                .unwrap(),
        );
    }
    log.push(
        brain
            .commit_world_relation(
                MonotonicTick(21),
                RelationId::new("r1"),
                WorldStratum::ExternalEnvironment,
                EntityId::new("node_a"),
                "drives".into(),
                EntityId::new("node_b"),
                true,
                EpistemicStatus::Verified,
                rel(0.80),
                ProvenanceId::new("c1"),
            )
            .unwrap(),
    );
    log.push(
        brain
            .commit_world_relation(
                MonotonicTick(22),
                RelationId::new("r2"),
                WorldStratum::ExternalEnvironment,
                EntityId::new("node_b"),
                "triggers".into(),
                EntityId::new("node_c"),
                true,
                EpistemicStatus::Verified,
                rel(0.75),
                ProvenanceId::new("c2"),
            )
            .unwrap(),
    );
    log.push(
        brain
            .commit_world_relation(
                MonotonicTick(23),
                RelationId::new("r3-cycle"),
                WorldStratum::ExternalEnvironment,
                EntityId::new("node_c"),
                "loops".into(),
                EntityId::new("node_a"),
                true,
                EpistemicStatus::Verified,
                rel(0.90),
                ProvenanceId::new("c3"),
            )
            .unwrap(),
    );
    let snap = brain.world_snapshot();
    let (chain, joint) = snap
        .find_causal_chain(&EntityId::new("node_a"), &EntityId::new("node_c"), 5)
        .expect("must discover 2-hop causal chain");
    assert_eq!(chain.len(), 2);
    assert!((joint.get() - 0.60).abs() < 1e-9);
    // Unreachable entity returns None cleanly despite cycle.
    assert!(snap
        .find_causal_chain(&EntityId::new("node_a"), &EntityId::new("nonexistent"), 5)
        .is_none());
}

#[test]
fn test_spurious_distractor_rejection_and_numeric_threshold_discovery_zero_hints() {
    let (mut brain, mut log) = genesis("self-causal");
    let mut rng = XorShift64::new(0xDEAD_BEEF_CAFE_1337);
    let colors = ["red", "blue", "green", "amber"];

    // Zero hints: 5 irrelevant distractors + 1 hidden real numeric law: `sensor_m > 50.0 => fault`.
    for i in 0..48u64 {
        let m = 10.0 + rng.next_f64() * 80.0; // 10..90
        let outcome = if m > 50.0 { "fault" } else { "nominal" };
        let mut f: FeatureMap = BTreeMap::new();
        f.insert("sensor_m".into(), FeatureValue::Num(m));
        f.insert(
            "distractor_color".into(),
            FeatureValue::Cat(colors[(rng.next_u64() as usize) % colors.len()].into()),
        );
        f.insert("distractor_flag".into(), FeatureValue::Bool(rng.next_bool()));
        f.insert("distractor_noise".into(), FeatureValue::Num(rng.next_f64() * 500.0));
        f.insert("room_id".into(), FeatureValue::Cat(format!("r_{}", i)));

        log.extend(brain.record_causal_experience(
            MonotonicTick(i + 1),
            "thermal",
            "apply_load",
            f,
            Some("nominal"),
            Some(outcome),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.75)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("obs-{}", i)),
        ));
    }

    // Verify induced rules discovered `sensor_m` near 50.0 and dropped distractors!
    let fault_rules: Vec<_> = brain
        .knowledge()
        .active_principles_for_action("apply_load")
        .into_iter()
        .filter(|p| p.expected_effect == "fault")
        .collect();
    assert!(!fault_rules.is_empty(), "must induce fault rule");
    let best_fault = &fault_rules[0];
    assert!(
        best_fault.predicates.iter().any(|p| match p {
            FeaturePredicate::GtNum { key, threshold } => {
                key == "sensor_m" && *threshold >= 42.0 && *threshold <= 58.0
            }
            _ => false,
        }),
        "must discover numeric threshold near 50.0, got: {:?}",
        best_fault.predicates
    );
    assert!(
        best_fault
            .predicates
            .iter()
            .all(|p| !p.key().starts_with("distractor") && p.key() != "room_id"),
        "must reject distractor/room_id noise, got: {:?}",
        best_fault.predicates
    );

    // Exact replay parity!
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_hidden_precondition_rule_split_and_mid_run_rule_flip_with_cusum_drift() {
    let (mut brain, mut log) = genesis("self-split-flip");

    // Stage 1: hidden precondition split — `action` succeeds when `wet == false`, slips when `wet == true`.
    for i in 0..10u64 {
        let mut f = FeatureMap::new();
        f.insert("grip_ok".into(), FeatureValue::Bool(true));
        f.insert("wet".into(), FeatureValue::Bool(false));
        log.extend(brain.record_causal_experience(
            MonotonicTick(i + 1),
            "motion",
            "step",
            f,
            Some("advance"),
            Some("advance"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.85)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("dry-{}", i)),
        ));
    }
    // Now introduce hidden failure condition!
    for i in 0..10u64 {
        let mut f = FeatureMap::new();
        f.insert("grip_ok".into(), FeatureValue::Bool(true));
        f.insert("wet".into(), FeatureValue::Bool(true));
        log.extend(brain.record_causal_experience(
            MonotonicTick(20 + i),
            "motion",
            "step",
            f,
            Some("advance"),
            Some("slip"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.85)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("wet-{}", i)),
        ));
    }

    let mut dry_q = FeatureMap::new();
    dry_q.insert("grip_ok".into(), FeatureValue::Bool(true));
    dry_q.insert("wet".into(), FeatureValue::Bool(false));
    let mut wet_q = FeatureMap::new();
    wet_q.insert("grip_ok".into(), FeatureValue::Bool(true));
    wet_q.insert("wet".into(), FeatureValue::Bool(true));
    assert_eq!(
        brain.knowledge().match_by_features("step", &dry_q)[0].expected_effect,
        "advance"
    );
    assert_eq!(
        brain.knowledge().match_by_features("step", &wet_q)[0].expected_effect,
        "slip"
    );
    assert!(brain.knowledge().rules_split_count() > 0);

    // Stage 2: Mid-run world rule FLIP on dry ground (`advance` -> `blocked`)!
    for i in 0..8u64 {
        let mut f = FeatureMap::new();
        f.insert("grip_ok".into(), FeatureValue::Bool(true));
        f.insert("wet".into(), FeatureValue::Bool(false));
        log.extend(brain.record_causal_experience(
            MonotonicTick(50 + i),
            "motion",
            "step",
            f,
            Some("advance"),
            Some("blocked"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.92)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("flip-{}", i)),
        ));
    }

    assert!(
        brain.metacognition().bucket("motion").unwrap().drift_alarm,
        "CUSUM drift alarm must fire after repeated overconfident flips"
    );
    assert!(
        brain.knowledge().regime_epoch("step") >= 1,
        "regime_epoch must advance on mid-run rule flip"
    );
    assert_eq!(
        brain.knowledge().match_by_features("step", &dry_q)[0].expected_effect,
        "blocked",
        "must adapt to new flipped reality instead of staying trapped by old pre-flip successes"
    );
}

#[test]
fn test_blind_held_out_transfer_beats_ablated_baseline_across_5_seeds() {
    let mut total_full_correct = 0usize;
    let mut total_ablated_correct = 0usize;
    let mut total_queries = 0usize;

    // 5 independent deterministic seeds — unseen Set B has ZERO overlapping IDs or distractors!
    for seed in [11u64, 29, 47, 73, 101] {
        let mut rng = XorShift64::new(seed * 997);
        let (mut brain_full, _log) = genesis(&format!("full-{}", seed));
        let (brain_ablated, _) = genesis(&format!("ablated-{}", seed)); // Learning ablated!

        // True hidden law: `(energy > 40.0) && (mode == "turbo") => "surge"` else `"steady"`
        let true_law = |energy: f64, mode: &str| -> &'static str {
            if energy > 40.0 && mode == "turbo" {
                "surge"
            } else {
                "steady"
            }
        };

        // Training Set A (60 random noisy-context episodes with irrelevant distractors).
        for i in 0..60u64 {
            let energy = rng.next_f64() * 80.0;
            let mode = if rng.next_bool() { "turbo" } else { "eco" };
            let outcome = true_law(energy, mode);
            let mut f = FeatureMap::new();
            f.insert("energy".into(), FeatureValue::Num(energy));
            f.insert("mode".into(), FeatureValue::Cat(mode.into()));
            f.insert("train_noise_a".into(), FeatureValue::Num(rng.next_f64() * 1000.0));
            f.insert("train_tag".into(), FeatureValue::Cat(format!("train_{}", i)));

            brain_full.record_causal_experience(
                MonotonicTick(i + 1),
                "core",
                "throttle",
                f,
                Some("steady"),
                Some(outcome),
                vec![],
                ReliabilityOrUnknown::Calibrated(rel(0.7)),
                ChannelHealth::Ok,
                true,
                ProvenanceId::new(format!("tr-{}-{}", seed, i)),
            );
        }

        // Blind Held-Out Set B (80 unseen contexts, ZERO overlap with Set A IDs/distractors!).
        let mut seed_full_ok = 0usize;
        let mut seed_abl_ok = 0usize;
        for j in 0..80u64 {
            let energy = rng.next_f64() * 80.0;
            let mode = if rng.next_bool() { "turbo" } else { "eco" };
            let truth = true_law(energy, mode);
            let mut f = FeatureMap::new();
            f.insert("energy".into(), FeatureValue::Num(energy));
            f.insert("mode".into(), FeatureValue::Cat(mode.into()));
            f.insert("unseen_distractor".into(), FeatureValue::Bool(rng.next_bool()));
            f.insert("unseen_entity".into(), FeatureValue::Cat(format!("test_ent_{}", j)));

            let pred_full = brain_full
                .knowledge()
                .match_by_features("throttle", &f)
                .first()
                .map(|p| p.expected_effect.as_str())
                .unwrap_or("UNKNOWN");
            let pred_abl = brain_ablated
                .knowledge()
                .match_by_features("throttle", &f)
                .first()
                .map(|p| p.expected_effect.as_str())
                .unwrap_or("UNKNOWN");

            if pred_full == truth {
                seed_full_ok += 1;
            }
            if pred_abl == truth {
                seed_abl_ok += 1;
            }
        }
        assert!(
            seed_full_ok >= 68,
            "seed {} held-out transfer accuracy too low: {}/80",
            seed,
            seed_full_ok
        );
        assert_eq!(seed_abl_ok, 0, "ablated zero-learning Brain must stay honest UNKNOWN");
        total_full_correct += seed_full_ok;
        total_ablated_correct += seed_abl_ok;
        total_queries += 80;
    }

    let full_acc = (total_full_correct as f64) / (total_queries as f64);
    assert!(
        full_acc >= 0.88 && total_ablated_correct == 0,
        "held-out transfer={}, ablated={}",
        full_acc,
        total_ablated_correct
    );
}

#[test]
fn test_multistep_planning_discovers_3_step_chain_strictly_from_experience() {
    let (mut brain, mut log) = genesis("self-plan");
    let mut tick = 1u64;

    // Feed ONLY isolated single-step empirical experiences (with distractors!).
    // 1. unlock_latch: latch_locked==true -> latch_locked=false
    for i in 0..3 {
        let mut f = FeatureMap::new();
        f.insert("latch_locked".into(), FeatureValue::Bool(true));
        f.insert("noise".into(), FeatureValue::Num(i as f64 * 17.0));
        log.extend(brain.record_causal_experience(
            MonotonicTick(tick),
            "plant",
            "unlock_latch",
            f,
            Some("latch_open"),
            Some("latch_open"),
            vec![FeatureEffect::SetBool {
                key: "latch_locked".into(),
                value: false,
            }],
            ReliabilityOrUnknown::Calibrated(rel(0.85)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("p1-{}", i)),
        ));
        tick += 1;
    }
    // 2. turn_valve: latch_locked==false & valve_open==false -> valve_open=true
    for i in 0..3 {
        let mut f = FeatureMap::new();
        f.insert("latch_locked".into(), FeatureValue::Bool(false));
        f.insert("valve_open".into(), FeatureValue::Bool(false));
        log.extend(brain.record_causal_experience(
            MonotonicTick(tick),
            "plant",
            "turn_valve",
            f,
            Some("valve_opened"),
            Some("valve_opened"),
            vec![FeatureEffect::SetBool {
                key: "valve_open".into(),
                value: true,
            }],
            ReliabilityOrUnknown::Calibrated(rel(0.85)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("p2-{}", i)),
        ));
        tick += 1;
    }
    // Add counterexample when latch still locked so rule learns precondition `latch_locked == false`!
    for i in 0..3 {
        let mut f = FeatureMap::new();
        f.insert("latch_locked".into(), FeatureValue::Bool(true));
        f.insert("valve_open".into(), FeatureValue::Bool(false));
        log.extend(brain.record_causal_experience(
            MonotonicTick(tick),
            "plant",
            "turn_valve",
            f,
            Some("valve_opened"),
            Some("jammed"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.85)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("p2-neg-{}", i)),
        ));
        tick += 1;
    }
    // 3. ignite_core: valve_open==true -> core_running=true (counterexample when valve_open==false)
    for i in 0..3 {
        let mut f = FeatureMap::new();
        f.insert("valve_open".into(), FeatureValue::Bool(true));
        f.insert("core_running".into(), FeatureValue::Bool(false));
        log.extend(brain.record_causal_experience(
            MonotonicTick(tick),
            "plant",
            "ignite_core",
            f,
            Some("core_lit"),
            Some("core_lit"),
            vec![FeatureEffect::SetBool {
                key: "core_running".into(),
                value: true,
            }],
            ReliabilityOrUnknown::Calibrated(rel(0.90)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("p3-{}", i)),
        ));
        tick += 1;
    }
    for i in 0..3 {
        let mut f = FeatureMap::new();
        f.insert("valve_open".into(), FeatureValue::Bool(false));
        f.insert("core_running".into(), FeatureValue::Bool(false));
        log.extend(brain.record_causal_experience(
            MonotonicTick(tick),
            "plant",
            "ignite_core",
            f,
            Some("core_lit"),
            Some("starved"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.90)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("p3-neg-{}", i)),
        ));
        tick += 1;
    }

    let mut init = FeatureMap::new();
    init.insert("latch_locked".into(), FeatureValue::Bool(true));
    init.insert("valve_open".into(), FeatureValue::Bool(false));
    init.insert("core_running".into(), FeatureValue::Bool(false));

    let actions = vec![
        "ignite_core".into(),
        "turn_valve".into(),
        "unlock_latch".into(),
    ];
    let goal = vec![FeaturePredicate::EqBool {
        key: "core_running".into(),
        expected: true,
    }];

    let plan = brain
        .plan_goal_multi_step(&init, &actions, &goal, 5, 8, 64, 0.05)
        .expect("Brain must synthesize 3-step plan strictly from learned causal rules");
    let seq: Vec<&str> = plan.steps.iter().map(|s| s.action.as_str()).collect();
    assert_eq!(seq, vec!["unlock_latch", "turn_valve", "ignite_core"]);
    assert!(plan.goal_reached);
    assert!(plan.joint_confidence.get() > 0.30 && plan.joint_confidence.get() < 1.0);

    // Horizon too short -> explicit None (`BeyondHorizonUnknown`, never guesses!).
    assert!(brain
        .plan_goal_multi_step(&init, &actions, &goal, 2, 8, 64, 0.05)
        .is_none());
}

#[test]
fn test_structural_grounding_without_labels_and_ambiguity_margin_gate() {
    let (mut brain, _log) = genesis("self-ground");

    // Two opaque entities (`x91`, `x92`) with NO matching label tokens!
    let mut f1 = FeatureMap::new();
    f1.insert("mass".into(), FeatureValue::Num(10.0));
    f1.insert("shape".into(), FeatureValue::Cat("cylinder".into()));
    let mut f2 = FeatureMap::new();
    f2.insert("mass".into(), FeatureValue::Num(10.2));
    f2.insert("shape".into(), FeatureValue::Cat("cylinder".into()));
    let mut f3 = FeatureMap::new();
    f3.insert("mass".into(), FeatureValue::Num(90.0));
    f3.insert("shape".into(), FeatureValue::Cat("cube".into()));

    for (id, f) in [("x91", f1), ("x92", f2), ("x93", f3)] {
        brain
            .commit_world_entity_with_features(
                MonotonicTick(1),
                EntityId::new(id),
                WorldStratum::ExternalEnvironment,
                "opaque".into(),
                BTreeMap::new(),
                f,
                EpistemicStatus::Observed,
                rel(0.9),
                ProvenanceId::new(id),
                None,
                0.0,
                false,
            )
            .unwrap();
    }

    let snap = brain.world_snapshot();
    // Query matching x93 purely by structural features -> resolves cleanly!
    let mut q_cube = FeatureMap::new();
    q_cube.insert("mass".into(), FeatureValue::Num(88.0));
    q_cube.insert("shape".into(), FeatureValue::Cat("cube".into()));
    let m_cube = construct_meaning_structural(
        ObservationId::new("o-cube"),
        "",
        None,
        Some(&q_cube),
        &[],
        &snap,
        &[],
        ReliabilityOrUnknown::Calibrated(rel(0.9)),
    );
    assert!(!m_cube.needs_clarification);
    assert_eq!(m_cube.grounded_entities, vec![EntityId::new("x93")]);

    // Query matching x91 & x92 nearly identically -> MUST refuse to guess & request clarification!
    let mut q_cyl = FeatureMap::new();
    q_cyl.insert("mass".into(), FeatureValue::Num(10.1));
    q_cyl.insert("shape".into(), FeatureValue::Cat("cylinder".into()));
    let m_amb = construct_meaning_structural(
        ObservationId::new("o-amb"),
        "",
        None,
        Some(&q_cyl),
        &[],
        &snap,
        &[],
        ReliabilityOrUnknown::Calibrated(rel(0.9)),
    );
    assert!(m_amb.needs_clarification);
    assert!(matches!(m_amb.confidence, ReliabilityOrUnknown::Unknown));
}

#[test]
fn test_intent_expiry_and_duplicate_outcome_rejection() {
    let (mut brain, mut log) = genesis("self-exp");
    let cand = ActionCandidate {
        action_name: "peek".into(),
        target_summary: "box".into(),
        required_primitive: None,
        context_tags: vec![],
        observed_features: BTreeMap::new(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: 0.1,
        estimated_harm_severity: 0.0,
        tier_one_violations: vec![],
        is_epistemic_probe: true,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let (dec, step) = brain.deliberate_and_decide(
        MonotonicTick(1),
        None,
        "explore",
        &[cand],
        false,
        false,
        3,
        0.1,
    );
    log.extend(step.emitted_events);
    let intent = dec.chosen_intent.unwrap();
    assert_eq!(brain.pending_intent_count(), 1);

    // Advance past validity timeout (20 ticks) via observation!
    let obs = ObservationEnvelope {
        observation_id: ObservationId::new("o-late"),
        body_identity: BodyId::new("b1"),
        modality_channel: "vis".into(),
        monotonic_capture_clock: MonotonicTick(30),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::SurfaceTokens(vec![]),
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.8)),
        channel_health: ChannelHealth::Ok,
    };
    let out = brain.ingest_observation(MonotonicTick(30), &obs).unwrap();
    log.extend(out.emitted_events);
    assert_eq!(brain.pending_intent_count(), 0);

    // Late phantom outcome report MUST be rejected!
    let late_rep = ultron_contracts::ActionOutcomeReport {
        intent_id: intent.intent_id,
        execution_status: ExecutionStatus::ObservedEffect,
        observed_post_state_ref: Some(ObservationId::new("o-late")),
        observed_effects: BTreeMap::new(),
        monotonic_completion_clock: MonotonicTick(31),
        reflex_reason: None,
    };
    assert!(matches!(
        brain.ingest_outcome_and_learn(
            MonotonicTick(31),
            "explore",
            &late_rep,
            Some("ok"),
            vec![],
            ChannelHealth::Ok,
            true
        ),
        Err(KernelError::UnknownIntent(_))
    ));

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_passive_correlation_outweighed_by_active_intervention() {
    let (mut brain, _log) = genesis("self-interv");
    // 5 passive observational samples correlating `temp_high -> ok` (weight 0.35 each = 1.75)
    for i in 0..5u64 {
        let mut f = FeatureMap::new();
        f.insert("mode".into(), FeatureValue::Cat("alpha".into()));
        brain.record_causal_experience(
            MonotonicTick(i + 1),
            "lab",
            "mix",
            f,
            Some("ok"),
            Some("ok"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.5)),
            ChannelHealth::Ok,
            false, // passive only!
            ProvenanceId::new(format!("pass-{}", i)),
        );
    }
    // 3 real active interventions (`do(mix)`) yielding `boom` (weight 1.0 each = 3.0!)
    for i in 0..3u64 {
        let mut f = FeatureMap::new();
        f.insert("mode".into(), FeatureValue::Cat("alpha".into()));
        brain.record_causal_experience(
            MonotonicTick(10 + i),
            "lab",
            "mix",
            f,
            Some("ok"),
            Some("boom"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.8)),
            ChannelHealth::Ok,
            true, // real intervention!
            ProvenanceId::new(format!("int-{}", i)),
        );
    }

    let mut q = FeatureMap::new();
    q.insert("mode".into(), FeatureValue::Cat("alpha".into()));
    let top = brain.knowledge().match_by_features("mix", &q);
    assert!(!top.is_empty());
    assert_eq!(top[0].expected_effect, "boom");
}

#[test]
fn test_10000_tick_chaos_soak_bounded_memory_and_exact_sha256_replay_parity() {
    let (mut brain, mut log) = genesis("self-soak-10k");
    let mut rng = XorShift64::new(0x5041_5448_2026_1224);
    let mut faults_seen = 0usize;
    let mut consolidations = 0usize;

    for tick in 1..=10_000u64 {
        let t = MonotonicTick(tick);
        let roll = rng.next_u64() % 10;

        if roll < 5 {
            // Structured feature observation (including Unknown & NaN-defense!).
            let mut f = BTreeMap::new();
            let raw_val = if tick % 137 == 0 {
                f64::NAN // adversarial NaN must never poison state!
            } else {
                rng.next_f64() * 100.0
            };
            f.insert(
                "load".into(),
                EpistemicValue::known(
                    FeatureValue::Num(raw_val),
                    EpistemicStatus::Observed,
                    rel(0.8),
                    ProvenanceId::new(format!("p-{}", tick)),
                    t,
                )
                .unwrap(),
            );
            f.insert("missing_sensor".into(), EpistemicValue::unknown());
            let ch = if tick % 53 == 0 {
                ChannelHealth::Unavailable
            } else if tick % 29 == 0 {
                ChannelHealth::Degraded
            } else {
                ChannelHealth::Ok
            };
            let obs = ObservationEnvelope {
                observation_id: ObservationId::new(format!("obs-{}", tick)),
                body_identity: BodyId::new("soak-body"),
                modality_channel: "telemetry".into(),
                monotonic_capture_clock: t,
                delivery_latency_estimate: tick % 4,
                raw_difference_payload: SignalPayload::StructuredFeatures {
                    entity_hint: Some(EntityId::new(format!("ent_{}", tick % 12))),
                    features: f,
                },
                measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.75)),
                channel_health: ch,
            };
            let out = brain.ingest_observation(t, &obs).unwrap();
            faults_seen += out.faults.len();
            log.extend(out.emitted_events);
        } else if roll < 8 {
            // Contrastive causal sample with occasional sensor outage!
            let load = rng.next_f64() * 100.0;
            let mut f = FeatureMap::new();
            f.insert("load".into(), FeatureValue::Num(load));
            f.insert("noise".into(), FeatureValue::Bool(rng.next_bool()));
            let out_label = if tick > 6_000 {
                // Mid-soak regime flip!
                if load > 45.0 { "safe" } else { "trip" }
            } else if load > 55.0 {
                "trip"
            } else {
                "safe"
            };
            let ch = if tick % 41 == 0 {
                ChannelHealth::Degraded
            } else {
                ChannelHealth::Ok
            };
            log.extend(brain.record_causal_experience(
                t,
                "soak",
                "act",
                f,
                Some("safe"),
                Some(out_label),
                vec![],
                ReliabilityOrUnknown::Calibrated(rel(0.75)),
                ch,
                true,
                ProvenanceId::new(format!("ce-{}", tick)),
            ));
        } else {
            let (rep, evs) = brain.run_consolidation_if_due(t, 0.8);
            if rep.triggered {
                consolidations += 1;
                log.extend(evs);
            }
        }
    }

    assert!(faults_seen > 50, "must honestly emit faults on Unavailable channels");
    assert!(consolidations > 0, "backlog consolidation must trigger during 10k soak");
    // Bounded memory check: episodic buffer must stay far below 10,000!
    assert!(
        brain.memory().all().len() < 1_000,
        "memory leaked across 10k ticks: {}",
        brain.memory().all().len()
    );
    // Zero NaN confidences anywhere inside World!
    let snap = brain.world_snapshot();
    for ent in snap.entities.values() {
        assert!(ent.confidence.get().is_finite());
        assert!(ent.log_odds.is_finite());
    }
    // Exact SHA-256 live-vs-replay equivalence across ALL events!
    let live_digest = brain.state_digest_hex();
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    let replay_digest = replayed.state_digest_hex();
    assert_eq!(
        live_digest, replay_digest,
        "10,000-tick replay SHA-256 digest mismatch!"
    );

    // Dropping one event must cause replay_from_log to fail loudly (zero silent corruption!).
    let mut broken_log = log.clone();
    broken_log.remove(5);
    assert!(BrainKernel::replay_from_log(InnatePriors::genesis(), &broken_log).is_err());

    // Brier score & ECE must stay strictly finite in [0, 1].
    let cal = brain.metacognition().bucket("soak").unwrap();
    let brier = cal.brier_score().unwrap();
    let ece = cal.expected_calibration_error().unwrap();
    assert!((0.0..=1.0).contains(&brier));
    assert!((0.0..=1.0).contains(&ece));

    // Verify NaN numeric features were rejected at ingest boundary (never stored as NaN!).
    for ent in snap.entities.values() {
        for fv in ent.features.values() {
            if let FeatureValue::Num(n) = fv {
                assert!(n.is_finite(), "NaN slipped into WorldEntity features!");
            }
        }
    }

    // Verify mid-soak regime flip actually adapted: post-6000 law is `load > 45.0 => safe`!
    let mut hi = FeatureMap::new();
    hi.insert("load".into(), FeatureValue::Num(80.0));
    let mut lo = FeatureMap::new();
    lo.insert("load".into(), FeatureValue::Num(15.0));
    let hi_pred = brain.knowledge().match_by_features("act", &hi)[0].expected_effect.clone();
    let lo_pred = brain.knowledge().match_by_features("act", &lo)[0].expected_effect.clone();
    assert_eq!(hi_pred, "safe", "must adapt to post-6000 high-load=safe rule");
    assert_eq!(lo_pred, "trip", "must adapt to post-6000 low-load=trip rule");
    assert!(brain.knowledge().regime_epoch("act") >= 1);
}

#[test]
fn test_duplicate_outcome_rejected_voi_prefers_probe_and_failure_flood_bounded() {
    let (mut brain, mut log) = genesis("self-hard");

    // 1. Valid settle followed by duplicate replay of the same OutcomeReport MUST fail loudly.
    let probe_cand = ActionCandidate {
        action_name: "probe_cell".into(),
        target_summary: "cell".into(),
        required_primitive: None,
        context_tags: vec![],
        observed_features: BTreeMap::new(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: 0.05,
        estimated_harm_severity: 0.0,
        tier_one_violations: vec![],
        is_epistemic_probe: true,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let (dec, step) = brain.deliberate_and_decide(
        MonotonicTick(1),
        None,
        "voi",
        &[probe_cand],
        false,
        false,
        3,
        0.1,
    );
    log.extend(step.emitted_events);
    let iid = dec.chosen_intent.unwrap().intent_id;
    let rep = ultron_contracts::ActionOutcomeReport {
        intent_id: iid.clone(),
        execution_status: ExecutionStatus::ObservedEffect,
        observed_post_state_ref: Some(ObservationId::new("o-1")),
        observed_effects: BTreeMap::new(),
        monotonic_completion_clock: MonotonicTick(2),
        reflex_reason: None,
    };
    let s1 = brain
        .ingest_outcome_and_learn(
            MonotonicTick(2),
            "voi",
            &rep,
            Some("observe_to_reduce_uncertainty"),
            vec![],
            ChannelHealth::Ok,
            true,
        )
        .unwrap();
    log.extend(s1.emitted_events);
    assert!(matches!(
        brain.ingest_outcome_and_learn(
            MonotonicTick(3),
            "voi",
            &rep,
            Some("observe_to_reduce_uncertainty"),
            vec![],
            ChannelHealth::Ok,
            true
        ),
        Err(KernelError::UnknownIntent(_))
    ));

    // 2. VoI math: high uncertainty + high stakes beats certainty or zero-stakes probe.
    let voi_uncertain = ultron_core::value::compute_voi(0.5, 1.0, 0.05);
    let voi_certain = ultron_core::value::compute_voi(0.99, 1.0, 0.05);
    let voi_costly = ultron_core::value::compute_voi(0.5, 0.2, 0.5);
    assert!(voi_uncertain > 0.8);
    assert!(voi_certain < 0.05);
    assert_eq!(voi_costly, 0.0);

    // 3. 100%-failure adversarial flood still keeps EpisodicMemory strictly bounded!
    for i in 0..700u64 {
        let mut f = FeatureMap::new();
        f.insert("x".into(), FeatureValue::Num((i % 10) as f64));
        log.extend(brain.record_causal_experience(
            MonotonicTick(10 + i),
            "flood",
            "try_bad",
            f,
            Some("ok"),
            Some("fail"),
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.9)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("fl-{}", i)),
        ));
        if i % 100 == 99 {
            let (_r, ce) = brain.run_consolidation_if_due(MonotonicTick(10 + i), 0.5);
            log.extend(ce);
        }
    }
    assert!(
        brain.memory().all().len() <= 400,
        "100%-failure flood exceeded bound: {}",
        brain.memory().all().len()
    );
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}
