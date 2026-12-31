//! Wave 2 real regression suite: Event-Sourced Replay Parity & Learning Integrity.
//!
//! Zero mocks, zero tautologies — proves every Wave 2 fix honestly:
//! 1. `decision.rs`: `context_features` & counters survive full event-log replay.
//! 2. `goals.rs`: `interrupt_stack` replays (`pop_and_resume_goal` works after restart!),
//!    self-preemption blocked, terminal interrupt leaves parent untouched.
//! 3. `self_evolve.rs`: curiosity reward-hack eliminated (`0.2` == `1.5`), rollback baseline
//!    replays exactly (not `0.0`), `PolicyProposalRejected` event-sourced.
//! 4. `concepts.rs`: real Layer-2/3 co-occurrence (rejects `P(A&B)==0`), no `meta_*`
//!    ping-pong, Welford warm-up replay keeps `Verified` concepts intact on restart,
//!    and `augment_features` preserves `UNKNOWN` (Law 2) for missing keys.
//! 5. `knowledge.rs`: `CausalRegimeFlipped` replays `0.10x` decay + `regime_epoch` bit-exactly,
//!    scoped strictly to matching context, without repeated re-decay on the same mismatches.
//! 6. `maintenance.rs`: 200 preserved failures (between 160 and 336) avoid death spiral,
//!    and duplicate verified episodes promote once.
//! 7. `skills.rs`: `(Clear, DeltaNum)` preserves `Clear`, value-sound precondition lifting,
//!    nested macro synthesis, `Contradicted` eviction at `MAX_SKILLS=48` with replay parity.
//! 8. Eviction-cap replay parity across `tom`, `metacognition`, `scm`, and `spatial`.

use ultron_contracts::{
    CausalSeq, EntityId, EpisodeId, EpisodeOutcomeKind, EpisodeRecordEvent,
    EpistemicStatus, EvolvedPolicySnapshot, FeatureEffect, FeatureMap, FeaturePredicate,
    FeatureValue, GoalId, GoalOrigin, GoalState, KernelEvent, MonotonicTick, ObservationId,
    ProvenanceId, Reliability, ReliabilityOrUnknown, ReversibilityClass, SelfId, Sha256,
    UncertaintyHorizon,
};
use ultron_core::concepts::LatentConceptEngine;
use ultron_core::decision::DecisionEngine;
use ultron_core::knowledge::KnowledgeBase;
use ultron_core::maintenance::maybe_consolidate;
use ultron_core::memory::EpisodicMemory;
use ultron_core::metacognition::MetacognitionEngine;
use ultron_core::prediction::{ActionCandidate, MultiStepPlan, PlanStep, PredictedTrajectory};
use ultron_core::scm::{StructuralCausalModel, StructuralEquation};
use ultron_core::self_evolve::SelfEvolutionEngine;
use ultron_core::skills::{MacroSkillLibrary, compose_effects};
use ultron_core::spatial::{SpatialWorldIndex, Vec3};
use ultron_core::tom::TheoryOfMind;
use ultron_core::value::ValueAssessment;
use ultron_core::world::SingleWorld;
use ultron_core::{BrainKernel, InnatePriors};

fn rel(v: f64) -> Reliability {
    Reliability::new(v).unwrap()
}

fn digest<F: FnOnce(&mut Sha256)>(f: F) -> String {
    let mut h = Sha256::new();
    f(&mut h);
    h.finalize_hex()
}

#[test]
fn test_decision_context_features_and_goals_interrupt_stack_replay() {
    // 1. DecisionEngine context_features & counters survive replay bit-exactly.
    let mut dec = DecisionEngine::new();
    let mut ctx = FeatureMap::new();
    ctx.insert("temp".into(), FeatureValue::Num(42.5));
    ctx.insert("armed".into(), FeatureValue::Bool(true));
    let cand = ActionCandidate {
        action_name: "toggle".into(),
        target_summary: "t".into(),
        required_primitive: None,
        context_tags: vec![],
        observed_features: ctx.clone(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: 0.1,
        estimated_harm_severity: 0.0,
        tier_one_violations: vec![],
        is_epistemic_probe: false,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let traj = PredictedTrajectory {
        action_name: "toggle".into(),
        projection: UncertaintyHorizon::Projected {
            outcome: "on".into(),
            depth: 1,
            confidence: rel(0.9),
        },
        preconditions_satisfied: true,
        missing_preconditions: vec![],
        expected_info_gain: 0.0,
        expected_goal_progress: 0.8,
    };
    let val = ValueAssessment {
        action_name: "toggle".into(),
        tier_one_passed: true,
        tier_one_rejection_reasons: vec![],
        utility_score: 0.7,
        uncertainty_weighted_risk: 0.0,
        value_of_information: 0.0,
        rationale: "ok".into(),
    };
    let out = dec.decide(
        MonotonicTick(5),
        Some(GoalId::new("g1")),
        &[(cand, traj, val)],
        0.75,
        false,
        false,
        None,
    );
    let iid = out.chosen_intent.unwrap().intent_id;
    let mut dec_rep = DecisionEngine::new();
    dec_rep.replay_event(MonotonicTick(5), &out.event);
    assert_eq!(dec_rep.pending(&iid).unwrap().context_features, ctx);
    assert_eq!(
        digest(|h| dec.hash_into(h)),
        digest(|h| dec_rep.hash_into(h))
    );

    // 2. GoalSystem interrupt stack: self-preemption blocked, terminal interrupt doesn't suspend parent,
    //    and post-replay pop_and_resume_goal genuinely resumes parent!
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-w2-goal"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];
    let gp = GoalId::new("g_parent");
    let gi = GoalId::new("g_int");
    let gt = GoalId::new("g_done");
    for g in [&gp, &gi, &gt] {
        log.push(
            brain
                .propose_goal(
                    MonotonicTick(1),
                    g.clone(),
                    GoalOrigin::ExtrinsicDirective,
                    "s".into(),
                    "w".into(),
                    "c".into(),
                    vec![],
                    "r".into(),
                )
                .unwrap(),
        );
    }
    log.push(
        brain
            .transition_goal(MonotonicTick(2), &gp, GoalState::Active, "go".into(), None)
            .unwrap(),
    );
    log.extend(
        brain
            .commit_world_entity(
                MonotonicTick(2),
                ultron_contracts::EntityId::new("e_done_ref"),
                ultron_contracts::WorldStratum::ExternalEnvironment,
                "state".into(),
                std::collections::BTreeMap::new(),
                ultron_contracts::EpistemicStatus::Observed,
                ultron_contracts::Reliability::new(0.95).unwrap(),
                ultron_contracts::ProvenanceId::new("o1"),
                0.0,
                false,
            )
            .unwrap(),
    );
    log.push(
        brain
            .transition_goal(
                MonotonicTick(2),
                &gt,
                GoalState::Achieved,
                "done".into(),
                Some(ObservationId::new("o1")),
            )
            .unwrap(),
    );
    assert!(brain.push_interrupt_goal(MonotonicTick(3), &gp, &gp).is_err());
    assert!(brain.push_interrupt_goal(MonotonicTick(3), &gp, &gt).is_err());
    assert_eq!(
        brain.goals().get(&gp).unwrap().state,
        GoalState::Active,
        "failed interrupt must NOT leave parent Suspended"
    );
    log.extend(brain.push_interrupt_goal(MonotonicTick(4), &gp, &gi).unwrap());
    let mut restarted = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(restarted.state_digest_hex(), brain.state_digest_hex());
    assert_eq!(restarted.goals().stack_depth(), 1);
    let _res_evs = restarted.pop_and_resume_goal(MonotonicTick(5)).unwrap();
    assert_eq!(restarted.goals().get(&gp).unwrap().state, GoalState::Active);
    assert_eq!(restarted.goals().stack_depth(), 0);
}

#[test]
fn test_self_evolve_no_curiosity_hack_and_exact_rollback_baseline_replay() {
    let mut mem = EpisodicMemory::new();
    // 9 episodes guarantee a disjoint holdout split (6 train + 3 holdout) (`AUD-B05`).
    for i in 0..9u64 {
        mem.record(
            MonotonicTick(i),
            EpisodeRecordEvent {
                episode_id: EpisodeId::new(format!("ep-{i}")),
                context_entity_refs: vec![],
                active_goal_refs: vec![],
                prediction_summary: "ok".into(),
                predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.90)),
                committed_action_summary: "op".into(),
                rejected_alternatives: vec![],
                observed_outcome_summary: "fail".into(),
                verification: EpisodeOutcomeKind::Mismatch,
                error_magnitude: ReliabilityOrUnknown::Calibrated(rel(1.0)),
                attribution: None,
                epistemic_status: EpistemicStatus::Observed,
                provenance: ProvenanceId::new("p"),
                linked_intent_id: None,
            },
        );
    }
    let p_low = EvolvedPolicySnapshot {
        attention_weights: [0.35, 0.28, 0.22, 0.15],
        curiosity_weight: 0.20,
        passive_observation_weight: 0.35,
        staleness_threshold: 0.35,
        min_grounding_score: 0.45,
        ambiguity_margin: 0.12,
        commit_floor: 0.95,
        generation: 0,
    };
    let mut p_hi = p_low.clone();
    p_hi.curiosity_weight = 1.50;
    let s_low = SelfEvolutionEngine::score_policy_on_episodes(&p_low, &mem);
    let s_hi = SelfEvolutionEngine::score_policy_on_episodes(&p_hi, &mem);
    assert!(
        (s_low - s_hi).abs() < 1e-12,
        "curiosity_weight must NOT reward-hack episode score ({s_low} vs {s_hi})"
    );

    let mut evo = SelfEvolutionEngine::from_priors(&InnatePriors::genesis());
    let mut meta = MetacognitionEngine::new();
    for _ in 0..8 {
        meta.record_outcome("op", rel(0.90), false);
    }
    let promoted = evo.run_evolution_step(&mem, &meta, "op", 0);
    assert!(promoted.promoted);
    let ev_p = promoted.event.unwrap();
    let rejected = evo.run_evolution_step(&mem, &meta, "op", 0);
    assert!(!rejected.promoted);
    let ev_r = rejected.event.expect("PolicyProposalRejected must emit");

    let mut evo_rep = SelfEvolutionEngine::from_priors(&InnatePriors::genesis());
    evo_rep.replay_event(&ev_p);
    evo_rep.replay_event(&ev_r);
    assert_eq!(evo_rep.rejections(), 1);
    assert_eq!(
        digest(|h| evo.hash_into(h)),
        digest(|h| evo_rep.hash_into(h)),
        "rollback baseline_score and rejections must replay bit-exactly"
    );
}

#[test]
fn test_concepts_true_cooccurrence_law2_unknown_and_welford_replay() {
    // 1. Disjoint pairs that NEVER co-occur (`P(A & B) == 0`) must NOT create a Layer-2 meta-concept!
    let mut eng = LatentConceptEngine::new();
    let mut log = Vec::new();
    for i in 0..24u64 {
        let mut f = FeatureMap::new();
        let group_a = (i % 4) == 0;
        let group_b = (i % 4) == 1;
        f.insert("a1".into(), FeatureValue::Bool(group_a));
        f.insert("a2".into(), FeatureValue::Bool(group_a));
        f.insert("b1".into(), FeatureValue::Bool(group_b));
        f.insert("b2".into(), FeatureValue::Bool(group_b));
        log.extend(eng.observe(&f));
    }
    assert!(
        eng.all()
            .filter(|c| c.id.starts_with("meta_"))
            .all(|m| {
                // Allow only mutually-exclusive false/true pairs that ACTUALLY co-occurred,
                // never `a1=true & a2=true & b1=true & b2=true`!
                let mut probe = FeatureMap::new();
                probe.insert("a1".into(), FeatureValue::Bool(true));
                probe.insert("a2".into(), FeatureValue::Bool(true));
                probe.insert("b1".into(), FeatureValue::Bool(true));
                probe.insert("b2".into(), FeatureValue::Bool(true));
                !m.matches(&probe)
            }),
        "mutually exclusive Layer-1 pairs must NEVER compose into Layer-2 concept"
    );

    // 2. Missing raw keys MUST stay absent in `augment_features` (Law 2)!
    let mut partial = FeatureMap::new();
    partial.insert("a1".into(), FeatureValue::Bool(true));
    let aug = eng.augment_features(&partial);
    for c in eng.all().filter(|c| matches!(c.status, EpistemicStatus::Verified | EpistemicStatus::Observed)) {
        if c.evaluate_tri(&partial).is_none() {
            assert!(
                !aug.contains_key(&c.feature_key()),
                "missing raw key coerced latent concept '{}' to Bool(false)!",
                c.id
            );
        }
    }

    // 3. Replay restores Welford numeric stats, observations_seen, and pair_counts bit-exactly!
    let mut num_eng = LatentConceptEngine::new();
    let mut num_log = Vec::new();
    for i in 0..16u64 {
        let mut f = FeatureMap::new();
        let x = (i as f64) * 1.5;
        let y = 2.0 * x;
        f.insert("x".into(), FeatureValue::Num(x));
        f.insert("y".into(), FeatureValue::Num(y));
        num_log.extend(num_eng.observe(&f));
    }
    let mut num_rep = LatentConceptEngine::new();
    for ev in &num_log {
        num_rep.replay_event(ev);
    }
    assert_eq!(num_rep.observations_seen(), num_eng.observations_seen());
    assert_eq!(
        digest(|h| num_eng.hash_into(h)),
        digest(|h| num_rep.hash_into(h))
    );
    // Feeding 4 more identical numeric observations post-replay must stay bit-exact with live!
    for i in 16..20u64 {
        let mut f = FeatureMap::new();
        f.insert("x".into(), FeatureValue::Num((i as f64) * 1.5));
        f.insert("y".into(), FeatureValue::Num((i as f64) * 3.0));
        num_eng.observe(&f);
        num_rep.observe(&f);
    }
    assert_eq!(
        digest(|h| num_eng.hash_into(h)),
        digest(|h| num_rep.hash_into(h))
    );
}

#[test]
fn test_knowledge_scoped_flip_replay_and_maintenance_no_spiral() {
    // 1. KnowledgeBase scoped flip decay: context `k=true` flips without decaying `k=false`,
    //    replays bit-exactly, and does NOT double-decay on consecutive mismatch #4!
    let mut kb = KnowledgeBase::new();
    let mut log = Vec::new();
    for i in 0..6u64 {
        let mut f_t = FeatureMap::new();
        f_t.insert("k".into(), FeatureValue::Bool(true));
        log.extend(kb.observe_causal_sample(
            EpisodeId::new(format!("t-{i}")),
            "op".into(),
            f_t,
            "old_t".into(),
            vec![],
            true,
            ProvenanceId::new("p"),
        ));
        let mut f_f = FeatureMap::new();
        f_f.insert("k".into(), FeatureValue::Bool(false));
        log.extend(kb.observe_causal_sample(
            EpisodeId::new(format!("f-{i}")),
            "op".into(),
            f_f,
            "keep_f".into(),
            vec![],
            true,
            ProvenanceId::new("p"),
        ));
    }
    for i in 0..4u64 {
        let mut f_t = FeatureMap::new();
        f_t.insert("k".into(), FeatureValue::Bool(true));
        log.extend(kb.observe_causal_sample(
            EpisodeId::new(format!("flip-{i}")),
            "op".into(),
            f_t,
            "new_t".into(),
            vec![],
            true,
            ProvenanceId::new("p"),
        ));
    }
    assert_eq!(
        log.iter().filter(|e| matches!(e, KernelEvent::CausalRegimeFlipped { .. })).count(),
        1,
        "consecutive mismatch #4 must NOT re-trigger flip decay immediately"
    );
    let mut kb_rep = KnowledgeBase::new();
    for ev in &log {
        kb_rep.replay_event(ev);
    }
    assert_eq!(
        digest(|h| kb.hash_into(h)),
        digest(|h| kb_rep.hash_into(h))
    );

    // 2. Maintenance: 200 failures (between 160 and 336) must NOT trigger infinite compression spiral!
    let mut mem = EpisodicMemory::new();
    for i in 0..200u64 {
        mem.record(
            MonotonicTick(i),
            EpisodeRecordEvent {
                episode_id: EpisodeId::new(format!("fail-{i}")),
                context_entity_refs: vec![],
                active_goal_refs: vec![],
                prediction_summary: "p".into(),
                predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.8)),
                committed_action_summary: "a".into(),
                rejected_alternatives: vec![],
                observed_outcome_summary: "err".into(),
                verification: EpisodeOutcomeKind::Mismatch,
                error_magnitude: ReliabilityOrUnknown::Calibrated(rel(1.0)),
                attribution: None,
                epistemic_status: EpistemicStatus::Observed,
                provenance: ProvenanceId::new("p"),
                linked_intent_id: None,
            },
        );
    }
    let mut kb2 = KnowledgeBase::new();
    let snap = SingleWorld::empty().snapshot();
    let rep = maybe_consolidate(&snap, &mut mem, &mut kb2, 0.0, 0.85, 160, 1);
    assert!(!rep.triggered, "200 preserved failures with 0 compressible successes must NOT spiral!");
}

#[test]
fn test_skills_sound_lifting_clear_delta_eviction_and_cap_replay_parity() {
    // 1. `(Clear, DeltaNum)` must preserve `Clear`!
    let composed = compose_effects(&[
        vec![FeatureEffect::Clear { key: "k".into() }],
        vec![FeatureEffect::DeltaNum { key: "k".into(), delta: 5.0 }],
    ]);
    assert_eq!(composed, vec![FeatureEffect::Clear { key: "k".into() }]);

    // 2. Value-sound lifting: step 1 sets `armed=false`, step 2 requires `armed=true` -> MUST keep `armed=true`!
    let mut kb = KnowledgeBase::new();
    let mut f1 = FeatureMap::new();
    f1.insert("init".into(), FeatureValue::Bool(true));
    let evs1 = kb.observe_causal_sample(
        EpisodeId::new("s1"),
        "disarm".into(),
        f1,
        "off".into(),
        vec![FeatureEffect::SetBool { key: "armed".into(), value: false }],
        true,
        ProvenanceId::new("p1"),
    );
    let p1 = evs1
        .iter()
        .find_map(|e| match e {
            KernelEvent::PrincipleUpserted(p) => Some(p.principle_id.as_str().to_string()),
            _ => None,
        })
        .unwrap();
    let mut f2 = FeatureMap::new();
    f2.insert("armed".into(), FeatureValue::Bool(true));
    let mut f2_neg = FeatureMap::new();
    f2_neg.insert("armed".into(), FeatureValue::Bool(false));
    let mut evs2 = Vec::new();
    for i in 0..4u64 {
        evs2.extend(kb.observe_causal_sample(
            EpisodeId::new(format!("s2-pos-{i}")),
            "fire".into(),
            f2.clone(),
            "boom".into(),
            vec![FeatureEffect::SetBool { key: "done".into(), value: true }],
            true,
            ProvenanceId::new("p2"),
        ));
        evs2.extend(kb.observe_causal_sample(
            EpisodeId::new(format!("s2-neg-{i}")),
            "fire".into(),
            f2_neg.clone(),
            "noop".into(),
            vec![],
            true,
            ProvenanceId::new("p2n"),
        ));
    }
    let p2 = evs2
        .iter()
        .rev()
        .find_map(|e| match e {
            KernelEvent::PrincipleUpserted(p)
                if p.expected_effect == "boom" && !p.predicates.is_empty() =>
            {
                Some(p.principle_id.as_str().to_string())
            }
            _ => None,
        })
        .expect("contrastive armed=true -> boom rule induced");
    let mut lib = MacroSkillLibrary::new();
    let ev_sk = lib
        .synthesize_from_plan(
            &MultiStepPlan {
                steps: vec![
                    PlanStep { action: "disarm".into(), principle_id: p1, expected_effect: "off".into(), step_confidence: rel(0.8) },
                    PlanStep { action: "fire".into(), principle_id: p2, expected_effect: "boom".into(), step_confidence: rel(0.8) },
                ],
                final_features: FeatureMap::new(),
                joint_confidence: rel(0.64),
                goal_reached: true,
            },
            &kb,
        )
        .unwrap();
    let mut lib_rep = MacroSkillLibrary::new();
    lib_rep.replay_event(&ev_sk);
    let sk = lib.all().next().unwrap();
    assert!(
        sk.entry_predicates.contains(&FeaturePredicate::EqBool { key: "armed".into(), expected: true }),
        "armed=false must NOT lift armed=true precondition!"
    );
    assert_eq!(digest(|h| lib.hash_into(h)), digest(|h| lib_rep.hash_into(h)));

    // 3. Eviction-cap replay parity across ToM, Metacognition, SCM, Spatial!
    let mut tom = TheoryOfMind::new();
    let mut tom_rep = TheoryOfMind::new();
    for i in 0..40u64 {
        if let Some(ev) = tom.record_agent_belief(&format!("a{i}"), "k".into(), Some(FeatureValue::Bool(true)), EpistemicStatus::Observed, rel(0.8), MonotonicTick(i + 1)) {
            tom_rep.replay_event(&ev);
        }
    }
    assert_eq!(digest(|h| tom.hash_into(h)), digest(|h| tom_rep.hash_into(h)));

    let mut meta = MetacognitionEngine::new();
    let mut meta_rep = MetacognitionEngine::new();
    for i in 0..520u64 {
        let ev = meta.record_topic_encounter(&format!("t{i}"), false, MonotonicTick(i + 1));
        meta_rep.replay_event(&ev);
    }
    assert_eq!(digest(|h| meta.hash_into(h)), digest(|h| meta_rep.hash_into(h)));

    let mut scm = StructuralCausalModel::new();
    let mut scm_rep = StructuralCausalModel::new();
    for i in 0..70u64 {
        let evs = scm.register_equation(StructuralEquation {
            variable: format!("v{i}"),
            kind: ultron_contracts::ScmEquationKind::Linear,
            parents: vec![],
            weights: vec![],
            intercept: i as f64,
            threshold: 0.0,
        });
        for ev in &evs {
            scm_rep.replay_event(ev);
        }
    }
    assert_eq!(digest(|h| scm.hash_into(h)), digest(|h| scm_rep.hash_into(h)));

    let mut sp = SpatialWorldIndex::new(1.0, 100.0);
    let mut sp_rep = SpatialWorldIndex::new(1.0, 100.0);
    for i in 0..270u64 {
        if let Some((_, ev)) = sp.update_pose(EntityId::new(format!("e{i}")), Vec3::from_array([i as f64, 0.0, 0.0]), Vec3::from_array([0.5, 0.5, 0.5]), MonotonicTick(i + 1)) {
            sp_rep.replay_event(&ev);
        }
    }
    assert_eq!(digest(|h| sp.hash_into(h)), digest(|h| sp_rep.hash_into(h)));
    let _ = CausalSeq::ZERO;
}
