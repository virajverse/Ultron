//! Adversarial mathematical & geometric hardening verification suite (Wave 3):
//! - `scm.rs`: `MAX_SCM_NODES=64` enforcement, atomic `register_equation`, parent pruning,
//!   cycle rejection, `Threshold` counterfactual consistency, standardized OLS/Ridge.
//! - `math_depth.rs`: centered/scaled polynomial BIC on large shifted `x`, `NaN`-safe
//!   Pearson/PC-stable DAG with permutation invariance + Meek rules, geometric Sybil
//!   attenuation, and 3-way split-plurality pause.
//! - `spatial.rs`: out-of-order rejection, `dt==0` teleport check, overflow/DoS-safe
//!   `query_radius`, interior-only `blocks_segment`, aggregate occlusion, NaN sanitization.
//! - `prediction.rs`: entropy relaxation toward `0.5`, beam confidence relaxation,
//!   macro-hop `k` decay, and bounded tree MCTS/UCT on a 3-step narrow corridor.
//! - `value.rs`: exact Howard VoI, zero uncertainty/effort double-counting.
//! - `analogy.rs`: self-loop matching, `DeltaNum(0.0)` skip, `SetNum` edge role.
//! - `experiments.rs`: normalized Lindley MI (no fake 1.0-bit IG), stratum min-count,
//!   and treatment-scoped `has_interventions`.

use std::collections::BTreeMap;

use ultron_contracts::{
    CausalSampleEvent, EntityId, EpisodeId, EpistemicStatus, FeatureEffect, FeatureMap,
    FeaturePredicate, FeatureValue, MonotonicTick, OutcomePolarity, PrincipleEvent, PrincipleId,
    PrincipleOrigin, ProvenanceId, Reliability, ReversibilityClass, ScmEquationKind,
    UncertaintyHorizon, binary_entropy,
};
use ultron_core::analogy::{CausalGraph, EdgeRole, NodeRole, find_subgraph_isomorphism};
use ultron_core::experiments::{
    RivalHypothesis, check_backdoor_confounding, select_most_informative_experiment,
};
use ultron_core::knowledge::{KnowledgeBase, KnowledgePrinciple};
use ultron_core::math_depth::{
    ClaimEvidence, DeterministicRng, discover_causal_dag, fit_polynomial_bic,
    pearson_corr_checked, resolve_multi_contradiction,
};
use ultron_core::prediction::{
    ActionCandidate, plan_hierarchical, plan_mcts_uct, plan_multi_step,
    rollout_candidate_with_goal,
};
use ultron_core::scm::{StructuralCausalModel, StructuralEquation, fit_multivariate_linear};
use ultron_core::skills::MacroSkillLibrary;
use ultron_core::spatial::{Aabb3, SpatialWorldIndex, Vec3};
use ultron_core::value::{compute_voi, evaluate_candidate};
use ultron_core::world::SingleWorld;

fn rel(v: f64) -> Reliability {
    Reliability::new(v).expect("valid reliability")
}

#[test]
fn test_scm_cap_cycle_rejection_threshold_abduction_and_standardization() {
    let mut scm = StructuralCausalModel::new();
    let mut log = Vec::new();

    // Fill exactly MAX_SCM_NODES = 64 via chain n0 -> n1 -> ... -> n63.
    for i in 0..63usize {
        let ev = scm
            .add_edge(format!("n{}", i), format!("n{}", i + 1))
            .expect("within 64-node cap");
        log.push(ev);
    }
    assert_eq!(scm.node_count(), 64);

    // Adding a 65th node connected to EXISTING node `n0` MUST be rejected!
    assert!(scm.add_edge("n0".into(), "n64".into()).is_none());
    assert_eq!(scm.node_count(), 64);

    // `register_equation` exceeding cap MUST fail atomically (zero dangling equation!).
    let dropped = scm.register_equation(StructuralEquation {
        variable: "n65".into(),
        kind: ScmEquationKind::Linear,
        parents: vec!["n0".into()],
        weights: vec![1.0],
        intercept: 0.0,
        threshold: 0.0,
    });
    assert!(dropped.is_empty());
    assert_eq!(scm.node_count(), 64);

    // Cycle rejection across multi-hop chain (`n63 -> n0` closes a 64-node cycle!).
    assert!(scm.add_edge("n63".into(), "n0".into()).is_none());
    assert!(
        scm.register_equation(StructuralEquation {
            variable: "n0".into(),
            kind: ScmEquationKind::Linear,
            parents: vec!["n63".into()],
            weights: vec![1.0],
            intercept: 0.0,
            threshold: 0.0,
        })
        .is_empty()
    );

    // Parent pruning on equation re-registration + replay parity.
    let mut scm2 = StructuralCausalModel::new();
    let mut log2 = Vec::new();
    log2.extend(scm2.register_equation(StructuralEquation {
        variable: "y".into(),
        kind: ScmEquationKind::Linear,
        parents: vec!["a".into(), "b".into()],
        weights: vec![1.0, 2.0],
        intercept: 0.0,
        threshold: 0.0,
    }));
    log2.extend(scm2.register_equation(StructuralEquation {
        variable: "y".into(),
        kind: ScmEquationKind::Linear,
        parents: vec!["b".into()],
        weights: vec![3.0],
        intercept: 0.0,
        threshold: 0.0,
    }));
    assert_eq!(scm2.parents_of("y"), vec!["b".to_string()]);
    assert!(scm2.children_of("a").is_empty());
    let mut scm2_rep = StructuralCausalModel::new();
    for ev in &log2 {
        scm2_rep.replay_event(ev);
    }
    assert_eq!(scm2_rep.parents_of("y"), vec!["b".to_string()]);
    assert!(scm2_rep.children_of("a").is_empty());

    // Threshold abduction consistency (Pearl's Consistency Axiom).
    let th_eq = StructuralEquation {
        variable: "alarm".into(),
        kind: ScmEquationKind::Threshold,
        parents: vec!["temp".into()],
        weights: vec![2.0],
        intercept: -1.0,
        threshold: 3.0,
    };
    let mut th_scm = StructuralCausalModel::new();
    th_scm.register_equation(th_eq.clone());
    // Factual: temp = 1.0 -> lin = 1.0 <= 3.0, yet observed alarm = 1.0!
    let obs = BTreeMap::from([("temp".into(), 1.0), ("alarm".into(), 1.0)]);
    let u = th_eq.abduce_noise(&obs).expect("abduced threshold noise");
    assert_eq!(th_eq.eval(&obs, u), Some(1.0));
    // Under do(temp = 1.0) factual holds; under do(temp = -5.0) alarm turns 0.0!
    let cf_same = th_scm.counterfactual(&obs, &BTreeMap::from([("temp".into(), 1.0)]));
    let cf_cool = th_scm.counterfactual(&obs, &BTreeMap::from([("temp".into(), -5.0)]));
    assert_eq!(cf_same["alarm"], 1.0);
    assert_eq!(cf_cool["alarm"], 0.0);

    // `fit_multivariate_linear`: DOF guard, lambda validation, exact unpenalized OLS with const col, and large-scale invariance.
    let too_few_xs: Vec<Vec<f64>> = (0..5)
        .map(|i| vec![i as f64, (i * 2) as f64, (i * i) as f64, 1.0])
        .collect();
    let too_few_ys: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    assert!(fit_multivariate_linear(&too_few_xs, &too_few_ys, 0.0).is_none());
    assert!(fit_multivariate_linear(&too_few_xs, &too_few_ys, -0.1).is_none());

    let mut rng = DeterministicRng::new(77);
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for _ in 0..24 {
        let x0 = 1.0e7 + rng.next_f64() * 1.0e6;
        let x1 = rng.next_f64() * 10.0 - 5.0;
        let y = 2.0e-5 * (x0 - 1.0e7) - 3.5 * x1 + 4.0;
        xs.push(vec![x0, x1, 99.0]); // x2 is constant!
        ys.push(y);
    }
    let fit = fit_multivariate_linear(&xs, &ys, 0.0).expect("standardized OLS with const col");
    assert!((fit.weights[0] - 2.0e-5).abs() < 1e-8, "w0={}", fit.weights[0]);
    assert!((fit.weights[1] + 3.5).abs() < 1e-6, "w1={}", fit.weights[1]);
    assert_eq!(fit.weights[2], 0.0);
    assert!(fit.r_squared > 0.999999);
}

#[test]
fn test_math_depth_centered_poly_pc_stable_nan_and_sybil_attenuation() {
    // 1. Shifted large-x cubic polynomial fit: y = 0.5*(x-1010)^3 - 2*(x-1010)^2 + 3*(x-1010) - 4.
    let true_cubic = |x: f64| {
        let d = x - 1010.0;
        0.5 * d * d * d - 2.0 * d * d + 3.0 * d - 4.0
    };
    let pairs: Vec<(f64, f64)> = (1000..=1020)
        .map(|ix| {
            let x = ix as f64;
            (x, true_cubic(x))
        })
        .collect();
    let pm = fit_polynomial_bic(&pairs, 4).expect("centered cubic fit");
    assert_eq!(pm.degree, 3, "expected degree 3, got {}", pm.degree);
    assert!(
        (pm.predict(1025.0) - true_cubic(1025.0)).abs() < 1e-2,
        "got={} want={}",
        pm.predict(1025.0),
        true_cubic(1025.0)
    );

    // 2. NaN-safe Pearson & PC-stable DAG.
    assert!(pearson_corr_checked(&[f64::NAN; 6], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).is_none());
    assert!(pearson_corr_checked(&[5.0; 6], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).is_none());
    let c_partial = pearson_corr_checked(
        &[1.0, 2.0, f64::NAN, 4.0, 5.0, 6.0],
        &[2.0, 4.0, 999.0, 8.0, 10.0, 12.0],
    )
    .expect("finite pairs yield strong corr");
    assert!(c_partial > 0.9999);

    let mut rng = DeterministicRng::new(4242);
    let n = 220usize;
    let mut a = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    let mut c = Vec::with_capacity(n);
    let mut d = Vec::with_capacity(n);
    for _ in 0..n {
        let va = rng.next_f64() * 2.0 - 1.0;
        let vb = rng.next_f64() * 2.0 - 1.0;
        let vc = 1.4 * va - 1.3 * vb + (rng.next_f64() - 0.5) * 0.4;
        let vd = 1.0 * vc + (rng.next_f64() - 0.5) * 2.0; // faithful noise so D is not an exact proxy of C
        a.push(va);
        b.push(vb);
        c.push(vc);
        d.push(vd);
    }
    assert!(discover_causal_dag(&["A".into(), "B".into()], &[a.clone(), b.clone()], f64::NAN).is_none());
    assert!(discover_causal_dag(&["A".into(), "B".into()], &[a.clone(), b.clone()], -1.0).is_none());

    let dag1 = discover_causal_dag(
        &["A".into(), "B".into(), "C".into(), "D".into()],
        &[a.clone(), b.clone(), c.clone(), d.clone()],
        2.5,
    )
    .expect("dag1");
    let dag2 = discover_causal_dag(
        &["D".into(), "C".into(), "B".into(), "A".into()],
        &[d, c, b, a],
        2.5,
    )
    .expect("dag2");
    for dag in [&dag1, &dag2] {
        assert!(dag.directed_edges.contains(&("A".into(), "C".into())), "{:?}", dag);
        assert!(dag.directed_edges.contains(&("B".into(), "C".into())), "{:?}", dag);
        // Meek R1 must propagate A -> C - D into C -> D!
        assert!(dag.directed_edges.contains(&("C".into(), "D".into())), "{:?}", dag);
    }

    // 3. Geometric Sybil attenuation: 100 spam copies of 0.80 lose to 2 independent 0.55 sources!
    let mut claims = Vec::new();
    for _ in 0..100 {
        claims.push(ClaimEvidence {
            claim_value: "sybil".into(),
            source_id: "bot_1".into(),
            confidence: rel(0.80),
        });
    }
    claims.push(ClaimEvidence {
        claim_value: "real".into(),
        source_id: "ind_a".into(),
        confidence: rel(0.55),
    });
    claims.push(ClaimEvidence {
        claim_value: "real".into(),
        source_id: "ind_b".into(),
        confidence: rel(0.55),
    });
    let sybil_res = resolve_multi_contradiction(&claims, false).expect("sybil resolution");
    assert_eq!(sybil_res.winning_claim, "real");
    let sybil_w = sybil_res.cluster_weights["sybil"];
    assert!(sybil_w < 0.80 / 0.85 + 1e-6, "sybil_w={}", sybil_w);

    // 4. 3-way split plurality `[1.0, 0.79, 0.78]` under high stakes MUST pause!
    let split = vec![
        ClaimEvidence { claim_value: "x".into(), source_id: "s1".into(), confidence: rel(1.0) },
        ClaimEvidence { claim_value: "y".into(), source_id: "s2".into(), confidence: rel(0.79) },
        ClaimEvidence { claim_value: "z".into(), source_id: "s3".into(), confidence: rel(0.78) },
    ];
    let sp_res = resolve_multi_contradiction(&split, true).expect("split resolution");
    assert!(sp_res.pause_for_inquiry, "3-way plurality without majority must pause!");
}

#[test]
fn test_spatial_ooo_dt0_teleport_dos_guard_and_occlusion_geometry() {
    // NaN constructor sanitization.
    let mut sp = SpatialWorldIndex::new(f64::NAN, -5.0);
    let e_a = EntityId::new("a");
    let (p1, _) = sp
        .update_pose(e_a.clone(), Vec3::ZERO, Vec3::from_array([0.5, 0.5, 0.5]), MonotonicTick(5))
        .unwrap();
    assert!(!p1.teleport_detected);

    // Out-of-order tick < 5 MUST be rejected without regressing observed_tick.
    assert!(
        sp.update_pose(
            e_a.clone(),
            Vec3::from_array([1.0, 0.0, 0.0]),
            Vec3::from_array([0.5, 0.5, 0.5]),
            MonotonicTick(4),
        )
        .is_none()
    );
    assert_eq!(sp.get(&e_a).unwrap().observed_tick, MonotonicTick(5));

    // Same-tick (dt == 0) large jump MUST flag teleport and preserve velocity.
    let (p_tp, _) = sp
        .update_pose(
            e_a.clone(),
            Vec3::from_array([50.0, 0.0, 0.0]),
            Vec3::from_array([0.5, 0.5, 0.5]),
            MonotonicTick(5),
        )
        .unwrap();
    assert!(p_tp.teleport_detected);
    assert_eq!(p_tp.velocity, Vec3::ZERO);

    // Huge query_radius with small voxel_size must avoid overflow/DoS and return exact results.
    let mut sp_dos = SpatialWorldIndex::new(0.1, 2.0);
    sp_dos.update_pose(
        EntityId::new("near"),
        Vec3::from_array([1.0, 0.0, 0.0]),
        Vec3::from_array([0.1, 0.1, 0.1]),
        MonotonicTick(1),
    );
    sp_dos.update_pose(
        EntityId::new("far"),
        Vec3::from_array([1.0e8, 0.0, 0.0]),
        Vec3::from_array([0.1, 0.1, 0.1]),
        MonotonicTick(1),
    );
    let hits = sp_dos.query_radius(Vec3::ZERO, 100.0);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].0, EntityId::new("near"));
    let all_huge = sp_dos.query_radius(Vec3::ZERO, 1.0e9);
    assert_eq!(all_huge.len(), 2);

    // Endpoint touch & grazing contact MUST NOT block line of sight; interior pass MUST block!
    let wall = Aabb3 {
        center: Vec3::from_array([5.0, 0.0, 0.0]),
        half_extents: Vec3::from_array([1.0, 1.0, 1.0]),
    };
    assert!(!wall.blocks_segment(Vec3::ZERO, Vec3::from_array([4.0, 0.0, 0.0]))); // touches face
    assert!(!wall.blocks_segment(Vec3::from_array([0.0, 1.0, 0.0]), Vec3::from_array([10.0, 1.0, 0.0]))); // grazing top face
    assert!(wall.blocks_segment(Vec3::ZERO, Vec3::from_array([10.0, 0.0, 0.0]))); // interior

    // Aggregate volume occlusion across two disjoint 20%-overlap occluders => 40% > 25%.
    let mut sp_occ = SpatialWorldIndex::new(1.0, 5.0);
    sp_occ.update_pose(
        EntityId::new("target"),
        Vec3::ZERO,
        Vec3::from_array([1.0, 1.0, 1.0]),
        MonotonicTick(1),
    );
    sp_occ.update_pose(
        EntityId::new("occ_l"),
        Vec3::from_array([-0.8, 0.0, 0.0]),
        Vec3::from_array([0.2, 1.0, 1.0]),
        MonotonicTick(1),
    );
    sp_occ.update_pose(
        EntityId::new("occ_r"),
        Vec3::from_array([0.8, 0.0, 0.0]),
        Vec3::from_array([0.2, 1.0, 1.0]),
        MonotonicTick(1),
    );
    let (occ, _blocker, score) =
        sp_occ.is_occluded_from(Vec3::from_array([0.0, 10.0, 0.0]), &EntityId::new("target"));
    assert!(occ, "two 20% occluders must aggregate to ~0.40, got {}", score);
    assert!((score - 0.40).abs() < 1e-6);
}

#[test]
fn test_prediction_entropy_relaxation_beam_relax_macro_hops_and_tree_mcts() {
    // 1. Entropy relaxation toward 0.5 (never toward 0.01!) for rules with p_laplace < 0.5.
    let mut kb = KnowledgeBase::new();
    let world = SingleWorld::empty();
    let snap = world.snapshot();
    kb.replay_event(&ultron_contracts::KernelEvent::PrincipleUpserted(
        PrincipleEvent {
            principle_id: PrincipleId::new("pr:low"),
            origin: PrincipleOrigin::ContrastiveInduction,
            outcome_polarity: OutcomePolarity::StateChange,
            preconditions: vec![],
            predicates: vec![FeaturePredicate::EqBool {
                key: "a".into(),
                expected: true,
            }],
            cause_or_action: "act".into(),
            mechanism: "m".into(),
            expected_effect: "eff".into(),
            effects: vec![FeatureEffect::SetBool {
                key: "b".into(),
                value: true,
            }],
            validity_boundaries: vec![],
            status: EpistemicStatus::Observed,
            confidence: rel(0.80),
            successes: 1,
            contradictions: 5, // p_laplace = 2 / 8 = 0.25 (< 0.5)
            drift_score: 0.0,
            counterexample_episodes: vec![],
            source_episodes: vec![],
            provenance: ProvenanceId::new("p"),
        },
    ));
    let mut fm = FeatureMap::new();
    fm.insert("a".into(), FeatureValue::Bool(true));
    let mk_cand = |d: u32| ActionCandidate {
        action_name: "act".into(),
        target_summary: "t".into(),
        required_primitive: None,
        context_tags: vec![],
        observed_features: fm.clone(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: 0.1,
        estimated_harm_severity: 0.0,
        tier_one_violations: vec![],
        is_epistemic_probe: false,
        is_wait_inaction: false,
        horizon_depth: d,
    };
    let t_fresh = rollout_candidate_with_goal(&mk_cand(0), &snap, &kb, 12, 0.25, false, false);
    let t_decayed = rollout_candidate_with_goal(&mk_cand(10), &snap, &kb, 12, 0.25, false, false);
    assert!(
        t_decayed.expected_info_gain > t_fresh.expected_info_gain || t_decayed.expected_info_gain > 0.90,
        "decayed rule must raise entropy toward 1.0: fresh={} decayed={}",
        t_fresh.expected_info_gain,
        t_decayed.expected_info_gain
    );
    assert!(t_decayed.expected_info_gain > binary_entropy(0.25));

    // 2. Beam relaxation: weaker path to `mid` reached first MUST be replaced by stronger path to `mid`.
    let mut kb_b = KnowledgeBase::new();
    for (id, act, req_k, req_v, eff_k, conf) in [
        ("r_weak", "weak", "s", true, "mid", 0.40),
        ("r_strong", "strong", "s", true, "mid", 0.92),
        ("r_fin", "finish", "mid", true, "goal", 0.90),
    ] {
        kb_b.replay_event(&ultron_contracts::KernelEvent::PrincipleUpserted(
            PrincipleEvent {
                principle_id: PrincipleId::new(id),
                origin: PrincipleOrigin::ContrastiveInduction,
                outcome_polarity: OutcomePolarity::StateChange,
                preconditions: vec![],
                predicates: vec![FeaturePredicate::EqBool {
                    key: req_k.into(),
                    expected: req_v,
                }],
                cause_or_action: act.into(),
                mechanism: "m".into(),
                expected_effect: eff_k.into(),
                effects: vec![FeatureEffect::SetBool {
                    key: eff_k.into(),
                    value: true,
                }],
                validity_boundaries: vec![],
                status: EpistemicStatus::Verified,
                confidence: rel(conf),
                successes: 4,
                contradictions: 0,
                drift_score: 0.0,
                counterexample_episodes: vec![],
                source_episodes: vec![],
                provenance: ProvenanceId::new("p"),
            },
        ));
    }
    let mut init = FeatureMap::new();
    init.insert("s".into(), FeatureValue::Bool(true));
    let plan = plan_multi_step(
        &init,
        &["weak".into(), "strong".into(), "finish".into()],
        &[FeaturePredicate::EqBool {
            key: "goal".into(),
            expected: true,
        }],
        &kb_b,
        4,
        8,
        64,
        0.05,
    )
    .expect("beam plan found");
    assert_eq!(plan.steps[0].action, "strong", "beam must relax weaker mid state!");

    // 3. Macro-hop decay scales with `sk.steps.len()`.
    let mut kb_m = KnowledgeBase::new();
    for (id, act, req_k, eff_k) in [
        ("m1", "a1", "k0", "k1"),
        ("m2", "a2", "k1", "k2"),
        ("m3", "a3", "k2", "done"),
    ] {
        kb_m.replay_event(&ultron_contracts::KernelEvent::PrincipleUpserted(
            PrincipleEvent {
                principle_id: PrincipleId::new(id),
                origin: PrincipleOrigin::ContrastiveInduction,
                outcome_polarity: OutcomePolarity::StateChange,
                preconditions: vec![],
                predicates: vec![FeaturePredicate::EqBool {
                    key: req_k.into(),
                    expected: true,
                }],
                cause_or_action: act.into(),
                mechanism: "m".into(),
                expected_effect: eff_k.into(),
                effects: vec![FeatureEffect::SetBool {
                    key: eff_k.into(),
                    value: true,
                }],
                validity_boundaries: vec![],
                status: EpistemicStatus::Verified,
                confidence: rel(0.90),
                successes: 5,
                contradictions: 0,
                drift_score: 0.0,
                counterexample_episodes: vec![],
                source_episodes: vec![],
                provenance: ProvenanceId::new("p"),
            },
        ));
    }
    let mut init_m = FeatureMap::new();
    init_m.insert("k0".into(), FeatureValue::Bool(true));
    let avail_m = vec!["a1".into(), "a2".into(), "a3".into()];
    let goal_m = vec![FeaturePredicate::EqBool {
        key: "done".into(),
        expected: true,
    }];
    let prim_plan = plan_multi_step(&init_m, &avail_m, &goal_m, &kb_m, 4, 8, 64, 0.10).unwrap();
    let mut lib = MacroSkillLibrary::new();
    lib.synthesize_from_plan(&prim_plan, &kb_m).unwrap();
    let sk_rel = lib.all().next().unwrap().reliability;
    let h_plan = plan_hierarchical(&init_m, &avail_m, &goal_m, &kb_m, &lib, 1, 8, 64, 0.10).unwrap();
    let expected_1hop = sk_rel.decay(0.10, 1).unwrap().get();
    let expected_3hop = sk_rel.decay(0.10, 3).unwrap().get();
    assert!(
        (h_plan.joint_confidence.get() - expected_3hop).abs() < 1e-9
            && h_plan.joint_confidence.get() < expected_1hop,
        "macro must decay across 3 hops: got={} 3hop={} 1hop={}",
        h_plan.joint_confidence.get(),
        expected_3hop,
        expected_1hop
    );

    // 4. Tree MCTS/UCT solves a 3-step narrow corridor (`go -> go -> go = +20.0`) across 20 seeds!
    let actions = vec!["stay".to_string(), "go".to_string(), "left".to_string()];
    let mut wins = 0usize;
    for seed in 1..=20u64 {
        let (pick, q) = plan_mcts_uct(
            0i32,
            &actions,
            240,
            4,
            1.4,
            0.95,
            seed * 991,
            |&s, a, _u| match (s, a) {
                (0, "stay") => (99, 0.2, true), // immediate decoy
                (0, "go") => (1, 0.0, false),
                (1, "go") => (2, 0.0, false),
                (2, "go") => (3, 20.0, true), // deep reward corridor
                _ => (99, 0.0, true),
            },
        )
        .unwrap();
        assert!(q.is_finite());
        if pick == "go" {
            wins += 1;
        }
    }
    assert_eq!(wins, 20, "tree MCTS must find 3-step corridor on all 20 seeds!");

    // NaN hyperparameter/reward safety.
    let (_pick, q_nan) = plan_mcts_uct(
        0i32,
        &actions,
        16,
        2,
        f64::NAN,
        f64::NAN,
        7,
        |&s, _a, _u| (s, f64::NAN, true),
    )
    .unwrap();
    assert!(q_nan.is_finite());
}

#[test]
fn test_value_howard_voi_analogy_self_loop_and_experiments_normalization() {
    // 1. Exact Howard VoI values.
    assert!((compute_voi(0.5, 1.0, 0.05) - 0.95).abs() < 1e-12);
    assert!((compute_voi(0.8, 1.0, 0.05) - 0.35).abs() < 1e-12);
    assert_eq!(compute_voi(0.0, 1.0, 0.0), 0.0);
    assert_eq!(compute_voi(f64::NAN, 1.0, 0.0), 0.0);

    // No uncertainty double-counting and no effort double-subtraction in `evaluate_candidate`.
    let cand = ActionCandidate {
        action_name: "probe".into(),
        target_summary: "x".into(),
        required_primitive: None,
        context_tags: vec![],
        observed_features: FeatureMap::new(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: 0.10,
        estimated_harm_severity: 0.40,
        tier_one_violations: vec![],
        is_epistemic_probe: true,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let traj = ultron_core::prediction::PredictedTrajectory {
        action_name: "probe".into(),
        projection: UncertaintyHorizon::Projected {
            outcome: "obs".into(),
            depth: 1,
            confidence: rel(0.50),
        },
        preconditions_satisfied: true,
        missing_preconditions: vec![],
        expected_info_gain: 1.0,
        expected_goal_progress: 0.0,
    };
    let assess = evaluate_candidate(&cand, &traj, false, 0.25);
    let evpi = compute_voi(0.50, 0.40, 0.0);
    let risk = 0.50 * 0.40 * 0.25;
    let want_u = 0.0 + (0.25_f64).max(evpi) - risk - 0.10;
    assert!(
        (assess.utility_score - want_u).abs() < 1e-12,
        "utility={} want={}",
        assess.utility_score,
        want_u
    );
    assert!((assess.value_of_information - (evpi - 0.10).max(0.0)).abs() < 1e-12);

    // 2. Analogy self-loop enforcement + `DeltaNum(0.0)` skip + `SetNum` edge role.
    let mut pat = CausalGraph::default();
    let p0 = pat.add_node("s".into(), NodeRole::Entity).unwrap();
    pat.add_edge(p0, p0, EdgeRole::CausalRelation);

    let mut no_loop = CausalGraph::default();
    let t0 = no_loop.add_node("u".into(), NodeRole::Entity).unwrap();
    let t1 = no_loop.add_node("v".into(), NodeRole::Entity).unwrap();
    no_loop.add_edge(t0, t1, EdgeRole::CausalRelation);
    assert!(find_subgraph_isomorphism(&pat, &no_loop).is_none());

    let mut with_loop = CausalGraph::default();
    let w0 = with_loop.add_node("z".into(), NodeRole::Entity).unwrap();
    with_loop.add_edge(w0, w0, EdgeRole::CausalRelation);
    assert!(find_subgraph_isomorphism(&pat, &with_loop).is_some());

    let gp = CausalGraph::from_principle(&KnowledgePrinciple {
        id: PrincipleId::new("p:num"),
        origin: PrincipleOrigin::ContrastiveInduction,
        outcome_polarity: OutcomePolarity::StateChange,
        preconditions: vec![],
        predicates: vec![],
        cause_or_action: "dial".into(),
        mechanism: "m".into(),
        expected_effect: "set".into(),
        effects: vec![
            FeatureEffect::DeltaNum {
                key: "noop_k".into(),
                delta: 0.0,
            },
            FeatureEffect::SetNum {
                key: "abs_k".into(),
                value: -5.0,
            },
        ],
        validity_boundaries: vec![],
        status: EpistemicStatus::Observed,
        confidence: rel(0.8),
        successes: 2,
        contradictions: 0,
        drift_score: 0.0,
        counterexample_episodes: vec![],
        source_episodes: vec![],
        provenance: ProvenanceId::new("p"),
    });
    assert!(gp.nodes.iter().all(|n| n.id != "noop_k"));
    assert!(gp.edges.iter().any(|e| e.role == EdgeRole::SetsNum));

    // 3. Lindley MI normalization: missing 0.7 mass yields 0.30 bits, NOT fake 1.0 bit!
    let rec_partial = select_most_informative_experiment(
        &["probe".into()],
        &[
            RivalHypothesis {
                id: "h1".into(),
                prior_prob: 0.5,
                predictions: BTreeMap::from([(
                    "probe".into(),
                    BTreeMap::from([("hit".into(), 0.30)]),
                )]),
            },
            RivalHypothesis {
                id: "h2".into(),
                prior_prob: 0.5,
                predictions: BTreeMap::from([(
                    "probe".into(),
                    BTreeMap::from([("miss".into(), 0.30)]),
                )]),
            },
        ],
    )
    .unwrap();
    assert!(
        (rec_partial.expected_info_gain_bits - 0.30).abs() < 1e-6,
        "got={} bits",
        rec_partial.expected_info_gain_bits
    );

    // Over-normalized predictions that are equal once scaled must yield None (0.0 IG).
    let rec_over = select_most_informative_experiment(
        &["probe".into()],
        &[
            RivalHypothesis {
                id: "h1".into(),
                prior_prob: 0.5,
                predictions: BTreeMap::from([(
                    "probe".into(),
                    BTreeMap::from([("a".into(), 2.0), ("b".into(), 2.0)]),
                )]),
            },
            RivalHypothesis {
                id: "h2".into(),
                prior_prob: 0.5,
                predictions: BTreeMap::from([(
                    "probe".into(),
                    BTreeMap::from([("a".into(), 0.5), ("b".into(), 0.5)]),
                )]),
            },
        ],
    );
    assert!(rec_over.is_none());

    // 4. Back-door confounding: single-sample stratum rejected; unrelated intervention does not clear flag.
    let mk_s = |id: &str, t: bool, z: bool, y: &str, is_iv: bool, has_t: bool| {
        let mut f = FeatureMap::new();
        if has_t {
            f.insert("treat".into(), FeatureValue::Bool(t));
        }
        f.insert("conf".into(), FeatureValue::Bool(z));
        CausalSampleEvent {
            episode_id: EpisodeId::new(id),
            action: "a".into(),
            features: f,
            outcome_label: y.into(),
            effect_deltas: vec![],
            is_intervention: is_iv,
            weight: 1.0,
        }
    };
    let sparse = vec![
        mk_s("1", true, true, "hit", false, true),
        mk_s("2", false, true, "miss", false, true),
        mk_s("3", true, false, "hit", false, true),
        mk_s("4", false, false, "miss", false, true),
    ];
    assert!(check_backdoor_confounding(&sparse, "treat", "hit").is_none());

    let mut conf = Vec::new();
    for i in 0..8 {
        conf.push(mk_s(&format!("a{}", i), true, true, if i < 7 { "hit" } else { "miss" }, false, true));
    }
    for i in 0..2 {
        conf.push(mk_s(&format!("b{}", i), false, true, "hit", false, true));
    }
    for i in 0..2 {
        conf.push(mk_s(&format!("c{}", i), true, false, "miss", false, true));
    }
    for i in 0..8 {
        conf.push(mk_s(&format!("d{}", i), false, false, if i < 1 { "hit" } else { "miss" }, false, true));
    }
    // Unrelated intervention WITHOUT `treat` feature must NOT clear `needs_active_intervention`.
    conf.push(mk_s("unrelated_iv", false, true, "hit", true, false));
    let rep = check_backdoor_confounding(&conf, "treat", "hit").expect("valid confounding report");
    assert!(rep.is_confounded);
    assert!(rep.needs_active_intervention);
}
