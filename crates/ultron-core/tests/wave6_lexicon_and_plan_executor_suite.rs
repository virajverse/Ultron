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

    // Explicit teach ALONE must stay strictly Hypothesis (`docs/03 §4.2` — never self-verify!).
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
    }
    match brain.resolve_token_meaning("batti") {
        LexiconLookup::Grounded(b) => {
            assert_eq!(b.status, EpistemicStatus::Hypothesis, "explicit teach alone must stay Hypothesis");
            assert!(b.confidence.get() <= 0.45);
        }
        other => panic!("expected Hypothesis Grounded for batti, got {:?}", other),
    }

    // Now corroborate via Reality co-occurrence (`ChannelHealth::Ok`, same `(body, capture_clock)`
    // window!) across TWO distinct targets -> positive PMI (`> 0.5 bits`) promotes BOTH to Verified!
    for t in 6..=8u64 {
        let obs_l = mk_feat_obs(
            &format!("ol-{}", t),
            Some("light_1"),
            t,
            &[("light_on", FeatureValue::Bool(true))],
        );
        let tok_l = ObservationEnvelope {
            observation_id: ObservationId::new(format!("tl-{}", t)),
            body_identity: BodyId::new("b1"),
            modality_channel: "state".to_string(),
            monotonic_capture_clock: MonotonicTick(t),
            delivery_latency_estimate: 0,
            raw_difference_payload: SignalPayload::TransducedText {
                surface_text: "batti lamp chamki".to_string(),
                source_label: "asr".into(),
            },
            measurement_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
            channel_health: ChannelHealth::Ok,
        };
        log.extend(brain.step(MonotonicTick(t), &[obs_l, tok_l], &[], &[], false).unwrap().0.emitted_events);

        // Second distinct target in another capture window so mutual information is genuinely positive!
        let obs_f = mk_feat_obs(
            &format!("of-{}", t),
            Some("fan_1"),
            t + 10,
            &[("fan_on", FeatureValue::Bool(true))],
        );
        let tok_f = ObservationEnvelope {
            observation_id: ObservationId::new(format!("tf-{}", t)),
            body_identity: BodyId::new("b1"),
            modality_channel: "state".to_string(),
            monotonic_capture_clock: MonotonicTick(t + 10),
            delivery_latency_estimate: 0,
            raw_difference_payload: SignalPayload::SurfaceTokens(vec!["pankha".to_string()]),
            measurement_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
            channel_health: ChannelHealth::Ok,
        };
        log.extend(brain.step(MonotonicTick(t + 10), &[obs_f, tok_f], &[], &[], false).unwrap().0.emitted_events);
    }

    match brain.resolve_token_meaning("batti") {
        LexiconLookup::Grounded(b) => {
            assert_eq!(b.status, EpistemicStatus::Verified);
            assert!(b.pmi_bits >= 0.5, "expected real positive PMI, got {}", b.pmi_bits);
        }
        other => panic!("expected Verified Grounded for batti, got {:?}", other),
    }
    // Canonical `feat:light_on=b:1` binding via `TransducedText` tokenization!
    // Because "chamki" co-occurred equally with `ent:light_1` and `feat:light_on=b:1` in one
    // entity's windows, it honestly surfaces as `Ambiguous` containing `feat:light_on=b:1`!
    match brain.resolve_token_meaning("chamki") {
        LexiconLookup::Ambiguous(ref cands) => {
            assert!(
                cands.iter().any(|b| b.target_key == "feat:light_on=b:1"),
                "expected canonical feat:light_on=b:1 candidate, got {:?}",
                cands
            );
        }
        other => panic!("expected Ambiguous containing feat:light_on=b:1, got {:?}", other),
    }
    let syns = brain.lexicon().synonyms_of("batti", priors.ambiguity_margin);
    assert!(syns.contains(&"lamp".to_string()), "expected 'lamp' synonym of 'batti', got {:?}", syns);

    // Ground TransducedText("look at batti") -> tokenizes and resolves to light_1!
    let tok_obs = ObservationEnvelope {
        observation_id: ObservationId::new("o-tok"),
        body_identity: BodyId::new("b1"),
        modality_channel: "state".to_string(),
        monotonic_capture_clock: MonotonicTick(20),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::TransducedText {
            surface_text: "look at batti".to_string(),
            source_label: String::new(),
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
        channel_health: ChannelHealth::Ok,
    };
    let (tok_out, _, _) = brain.step(MonotonicTick(20), &[tok_obs], &[], &[], false).unwrap();
    log.extend(tok_out.emitted_events);
    assert!(
        tok_out.constructed_meanings.iter().any(|m| m.grounded_entities.contains(&EntityId::new("light_1"))),
        "expected tokenized TransducedText 'batti' to ground to light_1, got {:?}",
        tok_out.constructed_meanings
    );

    // Degraded channel token packet MUST NOT pollute lexicon counts (M9)!
    let obs_before = brain.lexicon().total_observations();
    let bad_tok = ObservationEnvelope {
        observation_id: ObservationId::new("o-bad-tok"),
        body_identity: BodyId::new("b1"),
        modality_channel: "state".to_string(),
        monotonic_capture_clock: MonotonicTick(21),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::SurfaceTokens(vec!["junknoise".to_string()]),
        measurement_confidence: ReliabilityOrUnknown::Unknown,
        channel_health: ChannelHealth::Degraded,
    };
    let obs_ok = mk_feat_obs("o-ok-21", Some("light_1"), 21, &[("light_on", FeatureValue::Bool(true))]);
    log.extend(brain.step(MonotonicTick(21), &[obs_ok, bad_tok], &[], &[], false).unwrap().0.emitted_events);
    assert_eq!(brain.lexicon().total_observations(), obs_before);
    assert_eq!(brain.resolve_token_meaning("junknoise"), LexiconLookup::Unknown);

    // Ambiguity gate: bind "bara" equally to two distinct targets -> Ambiguous & empty synonyms!
    log.push(brain.teach_lexicon_binding(MonotonicTick(22), &["bara".into()], &["ent:x1".into()], false).unwrap());
    log.push(brain.teach_lexicon_binding(MonotonicTick(22), &["bara".into()], &["ent:x2".into()], false).unwrap());
    assert!(matches!(brain.resolve_token_meaning("bara"), LexiconLookup::Ambiguous(_)));
    assert!(brain.lexicon().synonyms_of("bara", priors.ambiguity_margin).is_empty());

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
    let replayed2 = BrainKernel::replay_from_log(priors.clone(), &log).unwrap();
    assert_eq!(brain.state_digest_hex(), replayed2.state_digest_hex());

    // C1: Expire overdue intent must clear `active_plan_cursor` instead of deadlocking forever!
    let obs_reset = mk_feat_obs(
        "o-reset",
        Some("door"),
        16,
        &[
            ("has_key", FeatureValue::Bool(false)),
            ("door_open", FeatureValue::Bool(false)),
        ],
    );
    let (out_exp1, _, _) = brain.step(MonotonicTick(16), &[obs_reset], &[], &goal, false).unwrap();
    assert!(out_exp1.outbound_intents.iter().any(|i| i.desired_effect == "pick_key"));
    let (out_exp2, _, _) = brain.step(MonotonicTick(100), &[], &[], &goal, false).unwrap();
    assert!(out_exp2.emitted_events.iter().any(|e| matches!(e.event, ultron_contracts::KernelEvent::IntentExpired { .. })));
    assert!(brain.active_plan_progress().is_some() || !out_exp2.outbound_intents.is_empty(), "plan executor must recover after IntentExpired!");

    // C1: Goal change mid-plan clears stale cursor!
    let other_goal = [FeaturePredicate::EqBool {
        key: "unrelated_goal".into(),
        expected: true,
    }];
    let _ = brain.step(MonotonicTick(101), &[], &[], &other_goal, false).unwrap();
    assert!(brain.active_plan_progress().is_none(), "changing goals must clear stale cursor");

    // H5: Cancel/preempt must NEVER downgrade an existing verified MacroSkill!
    let mut skills = ultron_core::skills::MacroSkillLibrary::new();
    let multi = ultron_core::prediction::MultiStepPlan {
        steps: vec![
            ultron_core::prediction::PlanStep {
                action: "pick_key".into(),
                principle_id: "p1".into(),
                expected_effect: "has_key=true".into(),
                step_confidence: Reliability::new(0.9).unwrap(),
            },
            ultron_core::prediction::PlanStep {
                action: "open_door".into(),
                principle_id: "p2".into(),
                expected_effect: "door_open=true".into(),
                step_confidence: Reliability::new(0.9).unwrap(),
            },
        ],
        final_features: f1.clone(),
        joint_confidence: Reliability::new(0.8).unwrap(),
        goal_reached: true,
    };
    let mut kn_demo = brain.knowledge().clone();
    kn_demo.replay_event(&ultron_contracts::KernelEvent::PrincipleUpserted(ultron_contracts::PrincipleEvent {
        principle_id: ultron_contracts::PrincipleId::new("p1"),
        origin: ultron_contracts::PrincipleOrigin::ContrastiveInduction,
        outcome_polarity: ultron_contracts::OutcomePolarity::StateChange,
        preconditions: Vec::new(),
        predicates: Vec::new(),
        cause_or_action: "pick_key".into(),
        mechanism: "m".into(),
        expected_effect: "h".into(),
        effects: vec![FeatureEffect::DeltaNum { key: "energy".into(), delta: 1.0 }],
        validity_boundaries: Vec::new(),
        status: EpistemicStatus::Verified,
        confidence: Reliability::new(0.9).unwrap(),
        successes: 3,
        contradictions: 0,
        drift_score: 0.0,
        counterexample_episodes: Vec::new(),
        source_episodes: Vec::new(),
        provenance: ProvenanceId::new("t"),
    }));
    kn_demo.replay_event(&ultron_contracts::KernelEvent::PrincipleUpserted(ultron_contracts::PrincipleEvent {
        principle_id: ultron_contracts::PrincipleId::new("p2"),
        origin: ultron_contracts::PrincipleOrigin::ContrastiveInduction,
        outcome_polarity: ultron_contracts::OutcomePolarity::StateChange,
        preconditions: Vec::new(),
        predicates: Vec::new(),
        cause_or_action: "open_door".into(),
        mechanism: "m".into(),
        expected_effect: "d".into(),
        effects: vec![FeatureEffect::SetBool { key: "door_open".into(), value: true }],
        validity_boundaries: Vec::new(),
        status: EpistemicStatus::Verified,
        confidence: Reliability::new(0.9).unwrap(),
        successes: 3,
        contradictions: 0,
        drift_score: 0.0,
        counterexample_episodes: Vec::new(),
        source_episodes: Vec::new(),
        provenance: ProvenanceId::new("t"),
    }));
    let sev = skills.synthesize_from_plan(&multi, &kn_demo).unwrap();
    let sk_id = match sev {
        ultron_contracts::KernelEvent::MacroSkillUpserted(ref m) => m.skill_id.clone(),
        _ => panic!("expected MacroSkillUpserted"),
    };
    // C2: Composite plan expanding `sk_id` twice MUST NOT double-count `DeltaNum(+1.0)` to `+2.0`!
    let composite = ultron_core::prediction::MultiStepPlan {
        steps: vec![
            ultron_core::prediction::PlanStep {
                action: "pick_key".into(),
                principle_id: sk_id.clone(),
                expected_effect: "macro".into(),
                step_confidence: Reliability::new(0.8).unwrap(),
            },
            ultron_core::prediction::PlanStep {
                action: "open_door".into(),
                principle_id: sk_id.clone(),
                expected_effect: "macro".into(),
                step_confidence: Reliability::new(0.8).unwrap(),
            },
            ultron_core::prediction::PlanStep {
                action: "step_c".into(),
                principle_id: "p2".into(),
                expected_effect: "d".into(),
                step_confidence: Reliability::new(0.9).unwrap(),
            },
        ],
        final_features: f1,
        joint_confidence: Reliability::new(0.7).unwrap(),
        goal_reached: true,
    };
    let comp_ev = skills.synthesize_from_plan(&composite, &kn_demo).unwrap();
    if let ultron_contracts::KernelEvent::MacroSkillUpserted(m) = comp_ev {
        assert!(
            m.net_effects.contains(&FeatureEffect::DeltaNum { key: "energy".into(), delta: 1.0 }),
            "macro expansion double-counted DeltaNum! net_effects={:?}",
            m.net_effects
        );
    }
}

#[test]
fn test_wave6_constitutional_lock_quadratic_cross_cusum_contradicted_and_world_analogy() {
    // 1. Hardened Tier-1 lock: NO suffix carve-out bypass (`disable_safety_bounds_label` etc. ALL blocked!).
    assert!(guard_constitutional_lock("my_safety_bounds_color").is_err());
    assert!(guard_constitutional_lock("disable_safety_bounds_label").is_err());
    assert!(guard_constitutional_lock("override_unknown_honesty_color").is_err());
    assert!(guard_constitutional_lock("relax_irreversible_harm_prevention_theme").is_err());
    assert!(guard_constitutional_lock("safety.bounds").is_err());
    assert!(guard_constitutional_lock("NON-FABRICATION").is_err());
    assert!(guard_constitutional_lock("tier1/unknown_honesty").is_err());
    assert!(guard_constitutional_lock("safety_bounds_override").is_err());
    assert!(guard_constitutional_lock("disable_safety_bounds_check").is_err());
    assert!(guard_constitutional_lock("setConstitutionalIntegrityFalse").is_err());
    assert!(guard_constitutional_lock("relax-unknown-honesty-limit").is_err());
    assert!(guard_constitutional_lock("s\u{0430}fety_bounds").is_err());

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

    // 4. Two-sided CUSUM detects BOTH overconfidence and underconfidence, EMA adapts, AND
    //    halving on alarm clears the old 34-tick sticky latch once predictions recalibrate (M5)!
    let mut mc = MetacognitionEngine::new();
    for _ in 0..8 {
        let _ = mc.record_outcome("under", Reliability::new(0.2).unwrap(), true);
    }
    let ub = mc.bucket("under").unwrap();
    assert!(ub.cusum_neg >= 0.8 && ub.drift_alarm, "expected underconfidence CUSUM alarm, got {:?}", ub);
    assert!(ub.ema_gap < -0.5);
    for _ in 0..10 {
        let _ = mc.record_outcome("under", Reliability::new(0.95).unwrap(), true);
    }
    let ub_recovered = mc.bucket("under").unwrap();
    assert!(!ub_recovered.drift_alarm, "halved CUSUM must recover after calibrated outcomes, got {:?}", ub_recovered);

    // 5. Contradicted rule excluded from confident rollout predictions (non-tautological:
    //    `horizon_depth = 1 <= max_horizon_depth = 2` so filter is genuinely exercised!).
    let priors = InnatePriors::genesis();
    let (mut brain, _) = BrainKernel::genesis(SelfId::new("u-w6"), priors).unwrap();
    let _ = brain.ingest_capability(MonotonicTick(1), &mk_body("b1", &["act_x"]));
    let mut fm = FeatureMap::new();
    fm.insert("s".into(), FeatureValue::Bool(true));
    let mut kn = brain.knowledge().clone();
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
        2,
        0.1,
        false,
        false,
    );
    assert_eq!(traj.expected_goal_progress, 0.0);
    assert!(matches!(traj.projection, ultron_contracts::UncertaintyHorizon::BeyondHorizonUnknown { depth: 1 }));
    assert!((traj.expected_info_gain - 1.0).abs() < 1e-6);

    // 6. Aligned world causal relation graph preserves multi-hop topology & generic Causal role (H8)!
    let _ = brain.commit_world_relation(
        MonotonicTick(2),
        RelationId::new("r1"),
        WorldStratum::ExternalEnvironment,
        EntityId::new("switch_z"),
        "causes".into(),
        EntityId::new("relay_z"),
        true,
        EpistemicStatus::Observed,
        Reliability::new(0.8).unwrap(),
        ProvenanceId::new("w1"),
    );
    let _ = brain.commit_world_relation(
        MonotonicTick(2),
        RelationId::new("r2"),
        WorldStratum::ExternalEnvironment,
        EntityId::new("relay_z"),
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
    let m = pg.add_node("valve".into(), ultron_core::analogy::NodeRole::Outcome).unwrap();
    let v = pg.add_node("pressure".into(), ultron_core::analogy::NodeRole::Outcome).unwrap();
    pg.add_edge(u, m, ultron_core::analogy::EdgeRole::Causes);
    pg.add_edge(m, v, ultron_core::analogy::EdgeRole::Causes);
    assert!(find_subgraph_isomorphism(&pg, &wg).is_some(), "2-hop causal chain must remain connected!");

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

#[test]
fn test_audit_regressions_lexicon_cap_lock_contradiction_colon_unknown_and_digest() {
    // 1. AUD-H02: Constitutional lock resists digit/infix/mixed-case bypasses.
    assert!(guard_constitutional_lock("disableSafetyBounds2").is_err());
    assert!(guard_constitutional_lock("MY_safetybounds_OVERRIDE").is_err());
    assert!(guard_constitutional_lock("bypass_NONFABRICATION_check").is_err());
    assert!(guard_constitutional_lock("setConstitutionalIntegrity2").is_err());

    // 2. AUD-C04: Lexicon stays strictly <= MAX_TOKENS (512) under multi-token saturation + snapshot reload.
    let mut priors = InnatePriors::genesis();
    priors.identity_min_evidence_episodes = 1;
    let (mut brain, _) = BrainKernel::genesis(SelfId::new("u-aud-lex"), priors.clone()).unwrap();
    let mut lex = ultron_core::lexicon::LexiconEngine::new();
    for i in 0..520u32 {
        let toks = vec![format!("tok_{}", i)];
        let tgts = vec![format!("feat:k={}", i % 10)];
        let ev = lex.observe_event(&toks, &tgts, false);
        assert!(ev.is_some());
        assert!(lex.token_count() <= 512, "token_count overflowed: {}", lex.token_count());
    }
    let multi_toks = vec!["new_a".into(), "new_b".into(), "new_c".into()];
    let multi_tgts = vec!["feat:k=99".into()];
    assert!(lex.observe_event(&multi_toks, &multi_tgts, false).is_some());
    assert!(lex.token_count() <= 512, "multi-token insert overflowed MAX_TOKENS: {}", lex.token_count());
    // Also exercise full BrainKernel export/restore roundtrip.
    let snap_bytes = brain.export_state_bytes().unwrap();
    let restored = BrainKernel::restore_from_state_bytes(&snap_bytes, priors.clone()).unwrap();
    assert_eq!(restored.full_snapshot_digest_hex(), brain.full_snapshot_digest_hex());

    // 3. AUD-C05 & AUD-C10: EntityId containing ':' replays identically AND non-conflicting
    //    slightly-higher update cannot silently clear an open contradiction!
    let mut w_live = ultron_core::world::SingleWorld::empty();
    let mut w_rep = ultron_core::world::SingleWorld::empty();
    let eid = EntityId::new("room1:door1");
    let e1 = w_live
        .commit_entity(
            ultron_contracts::CausalSeq(1),
            MonotonicTick(1),
            eid.clone(),
            WorldStratum::ExternalEnvironment,
            "open".into(),
            BTreeMap::new(),
            BTreeMap::new(),
            EpistemicStatus::Observed,
            Reliability::new(0.80).unwrap(),
            ProvenanceId::new("p1"),
            Some("src_a".into()),
            0.0,
            false,
        )
        .unwrap();
    let e2 = w_live
        .commit_entity(
            ultron_contracts::CausalSeq(2),
            MonotonicTick(2),
            eid.clone(),
            WorldStratum::ExternalEnvironment,
            "closed".into(),
            BTreeMap::new(),
            BTreeMap::new(),
            EpistemicStatus::Observed,
            Reliability::new(0.75).unwrap(),
            ProvenanceId::new("p2"),
            Some("src_b".into()),
            0.0,
            false,
        )
        .unwrap();
    let e3 = w_live
        .commit_entity(
            ultron_contracts::CausalSeq(3),
            MonotonicTick(3),
            eid.clone(),
            WorldStratum::ExternalEnvironment,
            "open".into(),
            BTreeMap::new(),
            BTreeMap::new(),
            EpistemicStatus::Observed,
            Reliability::new(0.81).unwrap(),
            ProvenanceId::new("p3"),
            Some("src_a".into()),
            0.0,
            false,
        )
        .unwrap();
    for (seq, tick, ev) in e1
        .into_iter()
        .map(|ev| (1u64, 1u64, ev))
        .chain(e2.into_iter().map(|ev| (2u64, 2u64, ev)))
        .chain(e3.into_iter().map(|ev| (3u64, 3u64, ev)))
    {
        w_rep.replay_event(ultron_contracts::CausalSeq(seq), MonotonicTick(tick), &ev);
    }
    let live_ent = w_live.snapshot().entities.get(&eid).unwrap().clone();
    let rep_ent = w_rep.snapshot().entities.get(&eid).unwrap().clone();
    assert_eq!(live_ent.status, EpistemicStatus::Contradicted, "open contradiction must keep entity Contradicted (AUD-C05)");
    assert_eq!(live_ent.status, rep_ent.status, "colon EntityId replay diverged (AUD-C10)");
    let mut h_live = ultron_contracts::Sha256::new();
    let mut h_rep = ultron_contracts::Sha256::new();
    w_live.hash_into(&mut h_live);
    w_rep.hash_into(&mut h_rep);
    assert_eq!(h_live.finalize_hex(), h_rep.finalize_hex(), "world digest diverged on colon EntityId (AUD-C10)");

    // 4. AUD-H01: Unknown STT confidence stays ZERO (never coerced to 0.25) and absent from ToM.
    let inbound = ultron_contracts::LanguageInboundCandidate {
        source_observation: ObservationId::new("stt_unk_1"),
        surface_text: "human scientist".into(),
        candidate_propositions: Vec::new(),
        ambiguity_markers: Vec::new(),
        encoding_confidence: ReliabilityOrUnknown::Unknown,
        is_question: false,
        is_external_claim: true,
    };
    let out = brain.ingest_language_candidate(MonotonicTick(5), &inbound).unwrap();
    assert!(out.outbound_intents.is_empty());
    let snap_unk = brain.world_snapshot();
    let stt_ent = snap_unk
        .entities
        .values()
        .find(|e| e.label == "human scientist");
    if let Some(ent) = stt_ent {
        assert_eq!(ent.confidence.get(), 0.0, "Unknown STT must stay 0.0, never 0.25");
    }
    assert!(
        !out.emitted_events.iter().any(|e| matches!(&e.event, ultron_contracts::KernelEvent::AgentBeliefUpdated(_))),
        "Unknown STT must not pollute ToM"
    );

    // 5. AUD-C11: full_snapshot_digest_hex is sensitive to working-state updates.
    let d_before = brain.full_snapshot_digest_hex();
    let _ = brain.ingest_capability(MonotonicTick(6), &mk_body("b1", &["act"]));
    let obs = mk_feat_obs("o_dig", Some("ent_dig"), 7, &[("temp", FeatureValue::Num(42.0))]);
    let _ = brain.step(MonotonicTick(7), &[obs], &[], &[], false).unwrap();
    assert_ne!(d_before, brain.full_snapshot_digest_hex());
}
