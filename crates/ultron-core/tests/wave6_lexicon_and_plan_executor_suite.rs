//! Dynamic adversarial tests for Zero-LLM Lexicon, Closed Multi-Step Plan Executor,
//! Interruptible Intents, and Wave 6 Core Fixes (zero mocks, pure `#![no_std]` kernel).

use std::collections::BTreeMap;

use ultron_contracts::{
    ActionOutcomeReport, ActuationPrimitive, BodyHealth, BodyId, CapabilityAdvertisement,
    ChannelHealth, DynamicTelemetry, EntityId, EpistemicStatus, EpistemicValue, ExecutionStatus,
    FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue, IntentId, ModalitySpec,
    MonotonicTick, ObservationEnvelope, ObservationId, ProvenanceId, RelationId, Reliability,
    ReliabilityOrUnknown, ReversibilityClass, SelfId, SignalPayload, StampedEvent, WorldStratum,
};
use ultron_core::analogy::{CausalGraph, find_subgraph_isomorphism};
use ultron_core::knowledge::derive_quadratic_features;
use ultron_core::learning::{evaluate_prediction_error, guard_constitutional_lock};
use ultron_core::lexicon::LexiconLookup;
use ultron_core::metacognition::MetacognitionEngine;
use ultron_core::prediction::{ActionCandidate, rollout_candidate_with_goal};
use ultron_core::self_evolve::SelfEvolutionEngine;
use ultron_core::memory::EpisodicMemory;
use ultron_core::{BrainKernel, InnatePriors};

fn mk_body(body_id: &str, primitives: &[&str]) -> CapabilityAdvertisement {
    CapabilityAdvertisement {
        body_identity: BodyId::new(body_id),
        origin_label: body_id.to_string(),
        trust_tier: Reliability::new(0.95).unwrap(),
        modalities_observed: vec![ModalitySpec {
            channel_name: "state".to_string(),
            reference_frame: "world".to_string(),
            nominal_reliability: ReliabilityOrUnknown::Calibrated(Reliability::new(0.95).unwrap()),
        }],
        actuation_primitives: primitives
            .iter()
            .map(|p| ActuationPrimitive {
                primitive_name: (*p).to_string(),
                reversibility: ReversibilityClass::Reversible,
                constraint_tags: Vec::new(),
            })
            .collect(),
        dynamic_telemetry: DynamicTelemetry {
            health: BodyHealth::Ready,
            latency_ticks_estimate: Some(1),
            load_ratio: ReliabilityOrUnknown::Calibrated(Reliability::new(0.1).unwrap()),
            energy_ratio: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
            active_faults: Vec::new(),
            reported_at: MonotonicTick(0),
        },
    }
}

fn mk_feat_obs(
    obs_id: &str,
    entity_hint: Option<&str>,
    tick: u64,
    kvs: &[(&str, FeatureValue)],
) -> ObservationEnvelope {
    let mut features = BTreeMap::new();
    for (k, v) in kvs {
        features.insert(
            (*k).to_string(),
            EpistemicValue::known(
                v.clone(),
                EpistemicStatus::Observed,
                Reliability::ONE,
                ProvenanceId::new(obs_id),
                MonotonicTick(tick),
            )
            .unwrap(),
        );
    }
    ObservationEnvelope {
        observation_id: ObservationId::new(obs_id),
        body_identity: BodyId::new("b1"),
        modality_channel: "state".to_string(),
        monotonic_capture_clock: MonotonicTick(tick),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: entity_hint.map(EntityId::new),
            features,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.95).unwrap()),
        channel_health: ChannelHealth::Ok,
    }
}

#[test]
fn test_zero_llm_lexicon_synonym_convergence_ambiguity_and_replay_parity() {
    let priors = InnatePriors::genesis();
    let (mut brain, ev0) = BrainKernel::genesis(SelfId::new("u-lex"), priors.clone()).unwrap();
    let mut log: Vec<StampedEvent> = vec![ev0];

    let cap = mk_body("b1", &["toggle"]);
    log.push(brain.ingest_capability(MonotonicTick(1), &cap));

    // Seed World entity light_1.
    let obs = mk_feat_obs(
        "o1",
        Some("light_1"),
        2,
        &[("light_on", FeatureValue::Bool(true))],
    );
    log.extend(brain.step(MonotonicTick(2), &[obs], &[], &[], false).unwrap().0.emitted_events);

    // Unknown word before teaching must NOT guess.
    assert_eq!(brain.resolve_token_meaning("kuchbhi"), LexiconLookup::Unknown);

    // Teach "batti" and "lamp" onto the exact same canonical target -> emergent synonym convergence!
    for t in 3..=5u64 {
        let e1 = brain
            .teach_lexicon_binding(
                MonotonicTick(t),
                &["Batti!".to_string()],
                &["ent:light_1".to_string()],
                true,
            )
            .unwrap();
        log.push(e1);
        let e2 = brain
            .teach_lexicon_binding(
                MonotonicTick(t),
                &["lamp".to_string()],
                &["ent:light_1".to_string()],
                true,
            )
            .unwrap();
        log.push(e2);
        let e3 = brain
            .teach_lexicon_binding(
                MonotonicTick(t),
                &["chamki".to_string()],
                &["feat:light_on=true".to_string()],
                true,
            )
            .unwrap();
        log.push(e3);
    }

    match brain.resolve_token_meaning("batti") {
        LexiconLookup::Grounded(b) => {
            assert_eq!(b.status, EpistemicStatus::Verified);
            assert!(b.pmi_bits >= 0.0);
        }
        other => panic!("expected Grounded for batti, got {:?}", other),
    }
    let syns = brain.lexicon().synonyms_of("batti");
    assert!(syns.contains(&"lamp".to_string()), "expected 'lamp' synonym of 'batti', got {:?}", syns);

    // Ground SurfaceTokens(["batti"]) via Meaning engine -> resolves directly to light_1!
    let tok_obs = ObservationEnvelope {
        observation_id: ObservationId::new("o-tok"),
        body_identity: BodyId::new("b1"),
        modality_channel: "state".to_string(),
        monotonic_capture_clock: MonotonicTick(6),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::SurfaceTokens(vec!["batti".to_string()]),
        measurement_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
        channel_health: ChannelHealth::Ok,
    };
    let (tok_out, _, _) = brain.step(MonotonicTick(6), &[tok_obs], &[], &[], false).unwrap();
    log.extend(tok_out.emitted_events);
    let grounded = &tok_out.constructed_meanings[0];
    assert!(
        grounded.grounded_entities.contains(&EntityId::new("light_1")),
        "expected batti to ground to light_1, got {:?}",
        grounded
    );

    // Ambiguity gate: bind "bara" equally to two distinct targets -> Ambiguous!
    log.push(brain.teach_lexicon_binding(MonotonicTick(7), &["bara".into()], &["ent:x1".into()], true).unwrap());
    log.push(brain.teach_lexicon_binding(MonotonicTick(7), &["bara".into()], &["ent:x2".into()], true).unwrap());
    assert!(matches!(brain.resolve_token_meaning("bara"), LexiconLookup::Ambiguous(_)));

    // Exact bit-for-bit SHA-256 replay parity (plus materialized state snapshot parity!).
    let replayed = BrainKernel::replay_from_log(priors.clone(), &log).unwrap();
    assert_eq!(brain.state_digest_hex(), replayed.state_digest_hex());
    let snap_bytes = brain.export_state_bytes().unwrap();
    let restored = BrainKernel::restore_from_state_bytes(&snap_bytes, priors).unwrap();
    assert_eq!(brain.state_digest_hex(), restored.state_digest_hex());
}

#[test]
fn test_closed_plan_executor_interruptible_intents_and_progress_replay() {
    let priors = InnatePriors::genesis();
    let (mut brain, ev0) = BrainKernel::genesis(SelfId::new("u-plan"), priors.clone()).unwrap();
    let mut log = vec![ev0];
    log.push(brain.ingest_capability(MonotonicTick(1), &mk_body("b1", &["pick_key", "open_door"])));

    // Seed verified 2-step causal chain: pick_key -> has_key=true; open_door (needs has_key) -> door_open=true.
    let mut f0 = FeatureMap::new();
    f0.insert("has_key".into(), FeatureValue::Bool(false));
    f0.insert("door_open".into(), FeatureValue::Bool(false));
    let mut f1 = f0.clone();
    f1.insert("has_key".into(), FeatureValue::Bool(true));

    for i in 0..3u64 {
        log.extend(brain.record_causal_experience_with_intent(
            MonotonicTick(2 + i),
            "sim",
            "pick_key",
            f0.clone(),
            Some("has_key=true"),
            Some("has_key=true"),
            vec![FeatureEffect::SetBool { key: "has_key".into(), value: true }],
            ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("seed-pk-{}", i)),
            Some(IntentId::new(format!("seed-int-pk-{}", i))),
        ));
        // Contrastive negative samples so Brain genuinely discovers `has_key == true` precondition!
        log.extend(brain.record_causal_experience_with_intent(
            MonotonicTick(2 + i),
            "sim",
            "open_door",
            f0.clone(),
            Some("door_open=true"),
            Some("door_no_change"),
            vec![],
            ReliabilityOrUnknown::Calibrated(Reliability::new(0.6).unwrap()),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("seed-od-neg-{}", i)),
            Some(IntentId::new(format!("seed-int-od-neg-{}", i))),
        ));
        log.extend(brain.record_causal_experience_with_intent(
            MonotonicTick(5 + i),
            "sim",
            "open_door",
            f1.clone(),
            Some("door_open=true"),
            Some("door_open=true"),
            vec![FeatureEffect::SetBool { key: "door_open".into(), value: true }],
            ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("seed-od-{}", i)),
            Some(IntentId::new(format!("seed-int-od-{}", i))),
        ));
    }
    // Verify `linked_intent_id` actually persisted in EpisodicMemory!
    assert_eq!(
        brain.memory().all()[0].record.linked_intent_id,
        Some(IntentId::new("seed-int-pk-0"))
    );

    // Trigger step with goal door_open=true -> dispatches step 1 (`pick_key`) and opens cursor.
    let obs0 = mk_feat_obs(
        "o-start",
        Some("door"),
        10,
        &[
            ("has_key", FeatureValue::Bool(false)),
            ("door_open", FeatureValue::Bool(false)),
        ],
    );
    let goal = [FeaturePredicate::EqBool {
        key: "door_open".into(),
        expected: true,
    }];
    let (out1, _, _) = brain.step(MonotonicTick(10), &[obs0], &[], &goal, false).unwrap();
    log.extend(out1.emitted_events);
    let intent1 = out1.outbound_intents.first().expect("expected step 1 intent").clone();
    assert_eq!(intent1.desired_effect, "pick_key");
    // No macro skill synthesized before both steps actually executed!
    assert_eq!(brain.skills().len(), 0);

    // Invalid progress rejected cleanly!
    assert!(brain.report_intent_progress(MonotonicTick(11), &intent1.intent_id, 1.5, "bad".into()).is_err());
    assert!(brain.report_intent_progress(MonotonicTick(11), &intent1.intent_id, f64::NAN, "bad".into()).is_err());

    // Valid progress tracked and replayed.
    let pev = brain
        .report_intent_progress(MonotonicTick(11), &intent1.intent_id, 0.5, "reaching".into())
        .unwrap();
    log.push(pev);
    assert_eq!(brain.pending_intent_progress(&intent1.intent_id), Some((0.5, "reaching")));

    // Cancel intent -> removes pending intent and aborts active plan cursor.
    let cevs = brain
        .cancel_intent(MonotonicTick(12), &intent1.intent_id, "user_stop".into())
        .unwrap();
    log.extend(cevs);
    assert_eq!(brain.pending_intent_count(), 0);
    assert!(brain.active_plan_progress().is_none());

    // Verify exact replay parity after progress + cancel.
    let replayed = BrainKernel::replay_from_log(priors.clone(), &log).unwrap();
    assert_eq!(brain.state_digest_hex(), replayed.state_digest_hex());
    // Re-run step 1 -> succeed step 1 -> verify cursor advances to step 2 (`open_door`).
    let (out2, _, _) = brain.step(MonotonicTick(13), &[], &[], &goal, false).unwrap();
    log.extend(out2.emitted_events);
    let i_s1 = out2.outbound_intents.first().expect("expected pick_key").clone();
    let rep1 = ActionOutcomeReport {
        intent_id: i_s1.intent_id.clone(),
        execution_status: ExecutionStatus::ObservedEffect,
        observed_post_state_ref: Some(ObservationId::new("o-after-1")),
        observed_effects: BTreeMap::from([("has_key".into(), "true".into())]),
        monotonic_completion_clock: MonotonicTick(14),
        reflex_reason: None,
    };
    let obs1 = mk_feat_obs(
        "o-after-1",
        Some("door"),
        14,
        &[
            ("has_key", FeatureValue::Bool(true)),
            ("door_open", FeatureValue::Bool(false)),
        ],
    );
    let (out3, _, _) = brain.step(MonotonicTick(14), &[obs1], &[rep1], &goal, false).unwrap();
    log.extend(out3.emitted_events);
    let i_s2 = out3.outbound_intents.first().expect("expected open_door");
    assert_eq!(i_s2.desired_effect, "open_door");
    // Now preempt step 2 -> verifies preempt removes pending intent & keeps replay parity.
    log.extend(
        brain
            .preempt_intent(MonotonicTick(15), &i_s2.intent_id, "safety_alert".into())
            .unwrap(),
    );
    let replayed2 = BrainKernel::replay_from_log(priors, &log).unwrap();
    assert_eq!(brain.state_digest_hex(), replayed2.state_digest_hex());
}

#[test]
fn test_wave6_constitutional_lock_quadratic_cross_cusum_contradicted_and_world_analogy() {
    // 1. Tightened Tier-1 lock: unrelated interior substring allowed, variants blocked.
    assert!(guard_constitutional_lock("my_safety_bounds_color").is_ok());
    assert!(guard_constitutional_lock("safety.bounds").is_err());
    assert!(guard_constitutional_lock("NON-FABRICATION").is_err());
    assert!(guard_constitutional_lock("tier1/unknown_honesty").is_err());
    assert!(guard_constitutional_lock("safety_bounds_override").is_err());

    // 2. Empty prediction + empty observation MUST NOT fabricate VerifiedMatch.
    let ev_empty = evaluate_prediction_error(
        "",
        Some(""),
        ReliabilityOrUnknown::Calibrated(Reliability::new(0.8).unwrap()),
        ChannelHealth::Ok,
        true,
        0,
    );
    assert_ne!(ev_empty.verification, ultron_contracts::EpisodeOutcomeKind::VerifiedMatch);

    // 3. Quadratic feature lift includes `quad:a*b` cross-term.
    let mut raw = FeatureMap::new();
    raw.insert("a".into(), FeatureValue::Num(3.0));
    raw.insert("b".into(), FeatureValue::Num(-4.0));
    let lifted = derive_quadratic_features(&raw);
    assert_eq!(lifted.get("quad:a*b"), Some(&FeatureValue::Num(-12.0)));

    // 4. Two-sided CUSUM detects BOTH overconfidence and underconfidence + EMA adapts.
    let mut mc = MetacognitionEngine::new();
    for _ in 0..8 {
        let _ = mc.record_outcome("under", Reliability::new(0.2).unwrap(), true);
    }
    let ub = mc.bucket("under").unwrap();
    assert!(ub.cusum_neg >= 1.6 && ub.drift_alarm, "expected underconfidence CUSUM alarm");
    assert!(ub.ema_gap < -0.5);

    // 5. Contradicted rule excluded from confident rollout predictions.
    let priors = InnatePriors::genesis();
    let (mut brain, _) = BrainKernel::genesis(SelfId::new("u-w6"), priors).unwrap();
    let _ = brain.ingest_capability(MonotonicTick(1), &mk_body("b1", &["act_x"]));
    let mut fm = FeatureMap::new();
    fm.insert("s".into(), FeatureValue::Bool(true));
    // Force contradictory outcome history so principle is Contradicted or low confidence.
    let mut kn = brain.knowledge().clone();
    let (_pid, _ev) = kn.generalize_or_reinforce(
        "act_x".into(),
        "test".into(),
        "boom".into(),
        Vec::new(),
        ultron_contracts::EpisodeId::new("e1"),
        ProvenanceId::new("p1"),
        true,
    );
    kn.replay_event(&ultron_contracts::KernelEvent::PrincipleUpserted(
        ultron_contracts::PrincipleEvent {
            principle_id: ultron_contracts::PrincipleId::new("p-bad"),
            origin: ultron_contracts::PrincipleOrigin::TagReinforced,
            outcome_polarity: ultron_contracts::OutcomePolarity::StateChange,
            preconditions: Vec::new(),
            predicates: Vec::new(),
            cause_or_action: "act_y".into(),
            mechanism: "broken".into(),
            expected_effect: "fake_win".into(),
            effects: Vec::new(),
            validity_boundaries: Vec::new(),
            status: EpistemicStatus::Contradicted,
            confidence: Reliability::new(0.9).unwrap(),
            successes: 5,
            contradictions: 5,
            drift_score: 0.9,
            counterexample_episodes: Vec::new(),
            source_episodes: Vec::new(),
            provenance: ProvenanceId::new("p-bad"),
        },
    ));
    let traj = rollout_candidate_with_goal(
        &ActionCandidate {
            action_name: "act_y".into(),
            target_summary: "test".into(),
            required_primitive: Some("act_x".into()),
            observed_features: fm.clone(),
            context_tags: Vec::new(),
            is_epistemic_probe: false,
            is_wait_inaction: false,
            horizon_depth: 1,
            estimated_effort: 0.1,
            estimated_harm_severity: 0.0,
            tier_one_violations: Vec::new(),
            reversibility: ReversibilityClass::Reversible,
        },
        &brain.world_snapshot(),
        &kn,
        0,
        0.1,
        false,
        false,
    );
    assert_eq!(traj.expected_goal_progress, 0.0);

    // 6. Aligned world causal relation graph matches principle graph via VF2 isomorphism!
    let _ = brain.commit_world_relation(
        MonotonicTick(2),
        RelationId::new("r1"),
        WorldStratum::ExternalEnvironment,
        EntityId::new("switch_z"),
        "causes".into(),
        EntityId::new("fan_z"),
        true,
        EpistemicStatus::Observed,
        Reliability::new(0.8).unwrap(),
        ProvenanceId::new("w1"),
    );
    let wg = CausalGraph::from_world_aligned(&brain.world_snapshot());
    let mut pg = CausalGraph::default();
    let u = pg.add_node("pump".into(), ultron_core::analogy::NodeRole::Action).unwrap();
    let v = pg.add_node("pressure".into(), ultron_core::analogy::NodeRole::FeatureBool).unwrap();
    pg.add_edge(u, v, ultron_core::analogy::EdgeRole::FlipsBoolTrue);
    assert!(find_subgraph_isomorphism(&pg, &wg).is_some());

    // 7. Per-entity `last_entity_features` stays isolated across entities!
    let oa = mk_feat_obs("oa", Some("ent_a"), 3, &[("temp", FeatureValue::Num(10.0))]);
    let ob = mk_feat_obs("ob", Some("ent_b"), 3, &[("temp", FeatureValue::Num(99.0))]);
    let _ = brain.step(MonotonicTick(3), &[oa, ob], &[], &[], false).unwrap();
    assert_eq!(
        brain.last_entity_features(&EntityId::new("ent_a")).unwrap().get("temp"),
        Some(&FeatureValue::Num(10.0))
    );
    assert_eq!(
        brain.last_entity_features(&EntityId::new("ent_b")).unwrap().get("temp"),
        Some(&FeatureValue::Num(99.0))
    );

    // 8. `SelfEvolutionEngine` scoring uses bounded 64-episode tail window.
    let mut mem = EpisodicMemory::new();
    for i in 0..80u64 {
        mem.record(
            MonotonicTick(i),
            ultron_contracts::EpisodeRecordEvent {
                episode_id: ultron_contracts::EpisodeId::new(format!("e{}", i)),
                context_entity_refs: Vec::new(),
                active_goal_refs: Vec::new(),
                prediction_summary: "p".into(),
                predicted_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.85).unwrap()),
                committed_action_summary: "a".into(),
                rejected_alternatives: Vec::new(),
                observed_outcome_summary: if i < 64 { "p".into() } else { "fail".into() },
                verification: if i < 64 {
                    ultron_contracts::EpisodeOutcomeKind::VerifiedMatch
                } else {
                    ultron_contracts::EpisodeOutcomeKind::Mismatch
                },
                error_magnitude: ReliabilityOrUnknown::Calibrated(Reliability::new(0.1).unwrap()),
                attribution: None,
                epistemic_status: EpistemicStatus::Observed,
                provenance: ProvenanceId::new("se"),
                linked_intent_id: None,
            },
        );
    }
    let evo = SelfEvolutionEngine::from_priors(&InnatePriors::genesis());
    let score = SelfEvolutionEngine::score_policy_on_episodes(evo.active_policy(), &mem);
    assert!(score < 0.85, "recent 16 failures inside 64-ep window must pull score down, got {}", score);
}
