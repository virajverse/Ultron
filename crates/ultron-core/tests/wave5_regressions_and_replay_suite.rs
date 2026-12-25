//! Wave 5 regression, replay-parity, and safety verification suite.
//!
//! Zero mocks, zero tautologies — exercises real `BrainKernel`, `SingleWorld`,
//! `TheoryOfMind`, `IdentityProfile`, `DecisionEngine`, `EpisodicMemory`,
//! `StructuralCausalModel`, `AttentionSystem`, `GoalSystem`, `MetacognitionEngine`,
//! `meaning`, and `prediction` code paths with strict SHA-256 live-vs-replay parity.

use std::collections::BTreeMap;

use ultron_contracts::{
    AbortPolicy, ActionIntent, ActuationPrimitive, BodyHealth, BodyId, CapabilityAdvertisement,
    CausalSeq, ChannelHealth, DecisionEvent, DecisionRegime, DynamicTelemetry, EntityId,
    EpistemicStatus, EpistemicValue, EpisodeId, EpisodeOutcomeKind, EpisodeRecordEvent,
    FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue, GoalId, GoalOrigin, GoalState,
    IdentityComponentKind, IntentId, KernelError, KernelEvent, ModalitySpec, MonotonicTick,
    ObservationEnvelope, ObservationId, ProvenanceId, Reliability, ReliabilityOrUnknown,
    ReversibilityClass, SafetyBounds, ScmEquationEvent, ScmEquationKind, SelfId, Sha256,
    SignalPayload, StampedEvent, UncertaintyHorizon, WorldStratum, hmac_sha256,
};
use ultron_core::attention::{AttentionDrivers, AttentionSystem};
use ultron_core::consciousness::AwarenessMode;
use ultron_core::decision::DecisionEngine;
use ultron_core::goals::{GoalSystem, ResourceClaim};
use ultron_core::meaning::construct_meaning_structural_with_thresholds;
use ultron_core::memory::EpisodicMemory;
use ultron_core::metacognition::MetacognitionEngine;
use ultron_core::mind::CognitiveRef;
use ultron_core::prediction::{ActionCandidate, PredictedTrajectory, plan_mcts_uct};
use ultron_core::scm::{StructuralCausalModel, StructuralEquation, fit_multivariate_linear};
use ultron_core::self_identity::{CreatorAuthGuard, IdentityProfile};
use ultron_core::tom::TheoryOfMind;
use ultron_core::value::ValueAssessment;
use ultron_core::world::SingleWorld;
use ultron_core::{BrainKernel, InnatePriors};

fn rel(v: f64) -> Reliability {
    Reliability::new(v).expect("valid reliability")
}

fn push_evs(
    log: &mut Vec<(CausalSeq, MonotonicTick, KernelEvent)>,
    seq: &mut CausalSeq,
    tick: MonotonicTick,
    evs: Vec<KernelEvent>,
) {
    for ev in evs {
        log.push((*seq, tick, ev));
        *seq = seq.next();
    }
}

fn reg_body(
    brain: &mut BrainKernel,
    body_id: &str,
    trust: f64,
    channels: &[&str],
    prims: &[&str],
) -> StampedEvent {
    brain.ingest_capability(
        MonotonicTick(0),
        &CapabilityAdvertisement {
            body_identity: BodyId::new(body_id),
            origin_label: body_id.into(),
            trust_tier: rel(trust),
            modalities_observed: channels
                .iter()
                .map(|c| ModalitySpec {
                    channel_name: (*c).into(),
                    reference_frame: "norm".into(),
                    nominal_reliability: ReliabilityOrUnknown::Calibrated(rel(trust)),
                })
                .collect(),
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
        },
    )
}

fn sign_identity(
    secret: &[u8],
    nonce: u64,
    self_id: &SelfId,
    comp: IdentityComponentKind,
    key: &str,
    value: &str,
    ev_count: u32,
    conf: Reliability,
    prov: &str,
) -> [u8; 32] {
    let payload = CreatorAuthGuard::canonical_identity_payload(
        self_id,
        comp,
        key,
        value,
        ev_count,
        conf,
        &ProvenanceId::new(prov),
    );
    let mut msg = Vec::with_capacity(8 + payload.len());
    msg.extend_from_slice(&nonce.to_le_bytes());
    msg.extend_from_slice(&payload);
    hmac_sha256(secret, &msg)
}

fn world_hash(w: &SingleWorld) -> String {
    let mut h = Sha256::new();
    w.hash_into(&mut h);
    h.finalize_hex()
}

fn basic_candidate(
    name: &str,
    rev: ReversibilityClass,
    is_probe: bool,
    is_wait: bool,
) -> ActionCandidate {
    ActionCandidate {
        action_name: name.into(),
        target_summary: "t".into(),
        required_primitive: Some(name.into()),
        context_tags: vec![],
        observed_features: FeatureMap::new(),
        reversibility: rev,
        estimated_effort: 0.2,
        estimated_harm_severity: if rev == ReversibilityClass::Irreversible {
            0.8
        } else {
            0.1
        },
        tier_one_violations: vec![],
        is_epistemic_probe: is_probe,
        is_wait_inaction: is_wait,
        horizon_depth: 1,
    }
}

fn basic_traj(conf: f64, preconds_ok: bool) -> PredictedTrajectory {
    PredictedTrajectory {
        action_name: "a".into(),
        projection: UncertaintyHorizon::Projected {
            outcome: "ok".into(),
            confidence: rel(conf),
            depth: 1,
        },
        preconditions_satisfied: preconds_ok,
        missing_preconditions: if preconds_ok {
            vec![]
        } else {
            vec!["missing".into()]
        },
        expected_info_gain: 0.3,
        expected_goal_progress: 0.5,
    }
}

fn basic_val(name: &str, utility: f64) -> ValueAssessment {
    ValueAssessment {
        action_name: name.into(),
        tier_one_passed: true,
        tier_one_rejection_reasons: vec![],
        utility_score: utility,
        uncertainty_weighted_risk: 0.1,
        value_of_information: 0.0,
        rationale: "ok".into(),
    }
}

#[test]
fn test_retracted_no_resurrection_epistemic_tightening_and_source_spam_replay() {
    let mut world = SingleWorld::empty();
    let mut log: Vec<(CausalSeq, MonotonicTick, KernelEvent)> = Vec::new();
    let mut seq = CausalSeq(1);

    // 1. Retracted belief stays base_confidence = 0.0 and Stale after staleness decay.
    let e_prem = EntityId::new("prem");
    let e_dep = EntityId::new("dep");
    let evs = world
        .commit_entity(
            seq,
            MonotonicTick(1),
            e_prem.clone(),
            WorldStratum::ExternalEnvironment,
            "active".into(),
            BTreeMap::new(),
            FeatureMap::new(),
            EpistemicStatus::Observed,
            rel(0.90),
            ProvenanceId::new("p1"),
            Some("src_a".into()),
            0.05,
            false,
        )
        .unwrap();
    push_evs(&mut log, &mut seq, MonotonicTick(1), evs);

    let evs = world
        .commit_entity(
            seq,
            MonotonicTick(2),
            e_dep.clone(),
            WorldStratum::ExternalEnvironment,
            "derived".into(),
            BTreeMap::new(),
            FeatureMap::new(),
            EpistemicStatus::Inferred,
            rel(0.85),
            ProvenanceId::new("p2"),
            Some("src_inf".into()),
            0.05,
            false,
        )
        .unwrap();
    push_evs(&mut log, &mut seq, MonotonicTick(2), evs);

    let link_ev = world
        .link_premise_dependency(e_prem.clone(), e_dep.clone())
        .unwrap();
    push_evs(&mut log, &mut seq, MonotonicTick(2), vec![link_ev]);

    let ret_evs = world.retract_belief_cascade(seq, MonotonicTick(3), &e_prem, "premise_invalid");
    assert_eq!(ret_evs.len(), 1);
    push_evs(&mut log, &mut seq, MonotonicTick(3), ret_evs);
    assert_eq!(world.entity(&e_dep).unwrap().base_confidence.get(), 0.0);
    assert_eq!(world.entity(&e_dep).unwrap().confidence.get(), 0.0);
    assert_eq!(world.entity(&e_dep).unwrap().status, EpistemicStatus::Stale);

    let decay_evs = world
        .apply_staleness_decay(seq, MonotonicTick(50), 0.25)
        .unwrap();
    push_evs(&mut log, &mut seq, MonotonicTick(50), decay_evs);
    let dep_after = world.entity(&e_dep).unwrap();
    assert_eq!(dep_after.status, EpistemicStatus::Stale);
    assert_eq!(dep_after.base_confidence.get(), 0.0);
    assert_eq!(dep_after.confidence.get(), 0.0);

    // 2. Epistemic transition tightening: Observed -> Verified requires evidence_beats_existing.
    assert!(
        !EpistemicStatus::Observed.can_transition_to(EpistemicStatus::Verified, false),
        "Observed -> Verified must require beating evidence"
    );
    assert!(
        !EpistemicStatus::Inferred.can_transition_to(EpistemicStatus::Verified, false),
        "Inferred -> Verified must require beating evidence"
    );
    assert!(
        !EpistemicStatus::Verified.can_transition_to(EpistemicStatus::Observed, false),
        "Verified -> Observed must require beating evidence"
    );
    assert!(EpistemicStatus::Observed.can_transition_to(EpistemicStatus::Verified, true));

    // Seed entity with Num(1.000) (canonical_string == "n:1.00").
    let mut f_ex = FeatureMap::new();
    f_ex.insert("temp".into(), FeatureValue::Num(1.000));
    let e_ctr = EntityId::new("ctr");
    let evs = world
        .commit_entity(
            seq,
            MonotonicTick(60),
            e_ctr.clone(),
            WorldStratum::ExternalEnvironment,
            "sensor_x".into(),
            BTreeMap::new(),
            f_ex,
            EpistemicStatus::Observed,
            rel(0.80),
            ProvenanceId::new("p_init"),
            Some("s_good".into()),
            0.0,
            false,
        )
        .unwrap();
    push_evs(&mut log, &mut seq, MonotonicTick(60), evs);

    // 3. Low-conf conflicting spam from same source attenuates to 0.15x on repeat #2+ (and matches replay!).
    let mut f_bad = FeatureMap::new();
    f_bad.insert("temp".into(), FeatureValue::Num(1.004)); // conflicts (> 1e-3*scale) yet canonical_string matches "n:1.00"!
    assert_eq!(
        FeatureValue::Num(1.000).canonical_string(),
        FeatureValue::Num(1.004).canonical_string()
    );
    let c1 = world
        .commit_entity(
            seq,
            MonotonicTick(60),
            e_ctr.clone(),
            WorldStratum::ExternalEnvironment,
            "sensor_x".into(),
            BTreeMap::new(),
            f_bad.clone(),
            EpistemicStatus::Observed,
            rel(0.40),
            ProvenanceId::new("p_spam1"),
            Some("s_spam".into()),
            0.0,
            false,
        )
        .unwrap();
    let cid1 = match &c1[0] {
        KernelEvent::ContradictionOpened(ce) => {
            assert!(
                (ce.incoming_source_weight - 1.0).abs() < 1e-9,
                "first conflict from fresh source gets weight 1.0"
            );
            assert_eq!(ce.existing_feature_value, Some(FeatureValue::Num(1.000)));
            assert_eq!(ce.incoming_feature_value, Some(FeatureValue::Num(1.004)));
            ce.contradiction_id.clone()
        }
        other => panic!("expected ContradictionOpened, got {:?}", other),
    };
    push_evs(&mut log, &mut seq, MonotonicTick(60), c1);

    let c2 = world
        .commit_entity(
            seq,
            MonotonicTick(60),
            e_ctr.clone(),
            WorldStratum::ExternalEnvironment,
            "sensor_x".into(),
            BTreeMap::new(),
            f_bad,
            EpistemicStatus::Observed,
            rel(0.40),
            ProvenanceId::new("p_spam2"),
            Some("s_spam".into()),
            0.0,
            false,
        )
        .unwrap();
    match &c2[0] {
        KernelEvent::ContradictionOpened(ce) => {
            assert!(
                (ce.incoming_source_weight - 0.15).abs() < 1e-9,
                "repeat conflict from same source MUST attenuate to 0.15x, got {}",
                ce.incoming_source_weight
            );
        }
        other => panic!("expected ContradictionOpened, got {:?}", other),
    }
    push_evs(&mut log, &mut seq, MonotonicTick(60), c2);

    // 4. Resolve contradiction with winning_is_incoming = true preserves exact Num(1.004) & log_odds!
    let res_ev = world
        .resolve_contradiction(
            seq,
            MonotonicTick(61),
            &cid1,
            true,
            "incoming_verified_by_check".into(),
        )
        .unwrap();
    push_evs(&mut log, &mut seq, MonotonicTick(61), vec![res_ev]);
    let ent_after = world.entity(&e_ctr).unwrap();
    assert_eq!(
        ent_after.features.get("temp"),
        Some(&FeatureValue::Num(1.004))
    );
    assert!((ent_after.confidence.get() - 0.40).abs() < 1e-9);
    assert!(
        ent_after.log_odds < 0.0,
        "resolved lo should reflect win_conf=0.40, got {}",
        ent_after.log_odds
    );

    // Exact replay parity for the entire World log.
    let mut replayed = SingleWorld::empty();
    for (s, t, ev) in &log {
        replayed.replay_event(*s, *t, ev);
    }
    assert_eq!(world_hash(&world), world_hash(&replayed));
    assert_eq!(
        replayed.entity(&e_ctr).unwrap().features.get("temp"),
        Some(&FeatureValue::Num(1.004))
    );
    assert_eq!(replayed.entity(&e_dep).unwrap().base_confidence.get(), 0.0);

    // Also verify winning_is_incoming = false restores existing Num(1.000) identically.
    let mut w2 = SingleWorld::empty();
    let mut l2 = Vec::new();
    let mut sq = CausalSeq(1);
    let mut fe = FeatureMap::new();
    fe.insert("temp".into(), FeatureValue::Num(1.000));
    let mut fi = FeatureMap::new();
    fi.insert("temp".into(), FeatureValue::Num(1.004));
    let evs = w2
        .commit_entity(
            sq,
            MonotonicTick(1),
            EntityId::new("e2"),
            WorldStratum::ExternalEnvironment,
            "x".into(),
            BTreeMap::new(),
            fe,
            EpistemicStatus::Observed,
            rel(0.85),
            ProvenanceId::new("a"),
            Some("sa".into()),
            0.0,
            false,
        )
        .unwrap();
    push_evs(&mut l2, &mut sq, MonotonicTick(1), evs);
    let cevs = w2
        .commit_entity(
            sq,
            MonotonicTick(1),
            EntityId::new("e2"),
            WorldStratum::ExternalEnvironment,
            "x".into(),
            BTreeMap::new(),
            fi,
            EpistemicStatus::Observed,
            rel(0.45),
            ProvenanceId::new("b"),
            Some("sb".into()),
            0.0,
            false,
        )
        .unwrap();
    let cid2 = match &cevs[0] {
        KernelEvent::ContradictionOpened(c) => c.contradiction_id.clone(),
        _ => panic!("expected contradiction"),
    };
    push_evs(&mut l2, &mut sq, MonotonicTick(1), cevs);
    let rev = w2
        .resolve_contradiction(sq, MonotonicTick(2), &cid2, false, "keep_existing".into())
        .unwrap();
    push_evs(&mut l2, &mut sq, MonotonicTick(2), vec![rev]);
    let mut r2 = SingleWorld::empty();
    for (s, t, ev) in &l2 {
        r2.replay_event(*s, *t, ev);
    }
    assert_eq!(world_hash(&w2), world_hash(&r2));
    assert_eq!(
        r2.entity(&EntityId::new("e2")).unwrap().features.get("temp"),
        Some(&FeatureValue::Num(1.000))
    );
}

#[test]
fn test_tom_ooo_replay_and_kernel_cursor_sync_and_safehold_preservation() {
    // 1. TheoryOfMind out-of-order tick < prev matches SHA-256 live vs replay.
    let mut tom = TheoryOfMind::new();
    let e1 = tom
        .record_agent_belief(
            "agent_a",
            "door".into(),
            Some(FeatureValue::Bool(true)),
            EpistemicStatus::Observed,
            rel(0.8),
            MonotonicTick(20),
        )
        .unwrap();
    let e2 = tom
        .record_agent_belief(
            "agent_a",
            "door".into(),
            Some(FeatureValue::Bool(false)),
            EpistemicStatus::Observed,
            rel(0.7),
            MonotonicTick(5), // out-of-order earlier tick!
        )
        .unwrap();
    let mut tom_replay = TheoryOfMind::new();
    tom_replay.replay_event(&e1);
    tom_replay.replay_event(&e2);
    let mut h1 = Sha256::new();
    let mut h2 = Sha256::new();
    tom.hash_into(&mut h1);
    tom_replay.hash_into(&mut h2);
    assert_eq!(h1.finalize_hex(), h2.finalize_hex());
    assert_eq!(
        tom.agent("agent_a").unwrap().last_interaction_tick,
        Some(MonotonicTick(20))
    );

    // 2. Kernel world.current_tick parity when capture_clock != now_tick & link_premise_dependency cursor sync.
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("u-w5"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];
    log.push(reg_body(&mut brain, "b1", 0.9, &["ch"], &["act_a", "act_b"]));

    let mut f_ok = BTreeMap::new();
    f_ok.insert(
        "v".into(),
        EpistemicValue::known(
            FeatureValue::Num(2.0),
            EpistemicStatus::Observed,
            rel(0.9),
            ProvenanceId::new("pv"),
            MonotonicTick(3),
        )
        .unwrap(),
    );
    let obs_shifted = ObservationEnvelope {
        observation_id: ObservationId::new("o1"),
        body_identity: BodyId::new("b1"),
        modality_channel: "ch".into(),
        monotonic_capture_clock: MonotonicTick(3), // lags behind now_tick = 10!
        delivery_latency_estimate: 7,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("obj_a")),
            features: f_ok.clone(),
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.9)),
        channel_health: ChannelHealth::Ok,
    };
    let out1 = brain
        .ingest_observation(MonotonicTick(10), &obs_shifted)
        .unwrap();
    log.extend(out1.emitted_events);
    let obs2 = ObservationEnvelope {
        observation_id: ObservationId::new("o2"),
        body_identity: BodyId::new("b1"),
        modality_channel: "ch".into(),
        monotonic_capture_clock: MonotonicTick(4),
        delivery_latency_estimate: 6,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("obj_b")),
            features: f_ok.clone(),
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.9)),
        channel_health: ChannelHealth::Ok,
    };
    let out2 = brain.ingest_observation(MonotonicTick(11), &obs2).unwrap();
    log.extend(out2.emitted_events);
    if let Some(lev) = brain.link_premise_dependency(
        MonotonicTick(12),
        EntityId::new("obj_a"),
        EntityId::new("obj_b"),
    ) {
        log.push(lev);
    }
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(brain.state_digest_hex(), replayed.state_digest_hex());
    assert_eq!(brain.world_snapshot().at_tick, MonotonicTick(12));

    // 3. [obs_unavailable, obs_ok] inside one step() preserves SafeHold (no mid-tick downgrade!).
    let obs_unavail = ObservationEnvelope {
        observation_id: ObservationId::new("o_down"),
        body_identity: BodyId::new("b1"),
        modality_channel: "ch".into(),
        monotonic_capture_clock: MonotonicTick(13),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::AbsentSignal {
            reason: "cam_lost".into(),
        },
        measurement_confidence: ReliabilityOrUnknown::Unknown,
        channel_health: ChannelHealth::Unavailable,
    };
    let obs_recover = ObservationEnvelope {
        observation_id: ObservationId::new("o_ok"),
        body_identity: BodyId::new("b1"),
        modality_channel: "ch".into(),
        monotonic_capture_clock: MonotonicTick(13),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("obj_a")),
            features: f_ok,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.9)),
        channel_health: ChannelHealth::Ok,
    };
    let (step_out, _, _) = brain
        .step(MonotonicTick(13), &[obs_unavail, obs_recover], &[], &[], false)
        .unwrap();
    assert_eq!(step_out.conscious_state.mode, AwarenessMode::SafeHold);
    log.extend(step_out.emitted_events);
    let replayed2 = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(brain.state_digest_hex(), replayed2.state_digest_hex());
}

#[test]
fn test_creator_empty_secret_rejected_and_empty_core_identity_guard() {
    let self_id = SelfId::new("u-auth");
    let (mut brain, _ev0) =
        BrainKernel::genesis(self_id.clone(), InnatePriors::genesis()).unwrap();
    let secret = b"real-non-empty-secret-key".to_vec();
    brain.configure_creator_secret(secret.clone());

    // Attempting to rotate to empty secret MUST be ignored (cannot disable HMAC auth!).
    brain.configure_creator_secret(Vec::new());
    let bogus_sig = [0u8; 32];
    let denied = brain.update_identity_authenticated(
        MonotonicTick(1),
        1,
        &bogus_sig,
        IdentityComponentKind::CoreCommitment,
        "safety".into(),
        "keep".into(),
        3,
        rel(0.9),
        ProvenanceId::new("p1"),
    );
    assert!(matches!(denied, Err(KernelError::IdentityDriftBlocked(_))));

    // Original non-empty secret remains active; empty core slot rejects (ev=1, conf=0.90) & (ev=0, conf=0.20).
    let sig_hi = sign_identity(
        &secret,
        1,
        &self_id,
        IdentityComponentKind::CoreCommitment,
        "safety",
        "keep",
        1,
        rel(0.90),
        "p2",
    );
    let err_hi = brain.update_identity_authenticated(
        MonotonicTick(2),
        1,
        &sig_hi,
        IdentityComponentKind::CoreCommitment,
        "safety".into(),
        "keep".into(),
        1,
        rel(0.90),
        ProvenanceId::new("p2"),
    );
    assert!(matches!(err_hi, Err(KernelError::IdentityDriftBlocked(_))));

    let mut id_prof = IdentityProfile::new();
    assert!(matches!(
        id_prof.update_component(
            IdentityComponentKind::CoreCommitment,
            "k".into(),
            "v".into(),
            0,
            rel(0.20),
            ProvenanceId::new("p0"),
            0.25,
            3,
        ),
        Err(KernelError::IdentityDriftBlocked(_))
    ));
    assert!(
        id_prof
            .update_component(
                IdentityComponentKind::CoreCommitment,
                "k".into(),
                "v".into(),
                1,
                rel(0.45),
                ProvenanceId::new("p1"),
                0.25,
                3,
            )
            .is_ok()
    );
}

#[test]
fn test_decision_safety_guards_pareto_tier1_preservation_and_hash_sensitivity() {
    let mut dec = DecisionEngine::new();

    // 1. Irreversible candidate marked as epistemic probe MUST SafeHoldOrAbort (no intent emitted!).
    let irrev_probe = (
        basic_candidate("nuke_probe", ReversibilityClass::Irreversible, true, false),
        basic_traj(0.40, true),
        basic_val("nuke_probe", 0.9),
    );
    let out1 = dec.decide(
        MonotonicTick(1),
        None,
        &[irrev_probe],
        0.75,
        false,
        false,
        None,
    );
    assert_eq!(out1.regime, DecisionRegime::SafeHoldOrAbort);
    assert!(out1.chosen_intent.is_none());

    // 2. Budget exhausted with ONLY irreversible/infeasible candidate MUST SafeHoldOrAbort.
    let irrev_only = (
        basic_candidate("risky_op", ReversibilityClass::Irreversible, false, false),
        basic_traj(0.95, true),
        basic_val("risky_op", 0.99),
    );
    let out2 = dec.decide(
        MonotonicTick(2),
        None,
        &[irrev_only],
        0.75,
        false,
        true,
        None,
    );
    assert_eq!(out2.regime, DecisionRegime::SafeHoldOrAbort);
    assert!(out2.chosen_intent.is_none());

    // 3. Budget exhausted picks feasible reversible probe over higher-utility irreversible op.
    let mut dec2 = DecisionEngine::new();
    let rev_probe = (
        basic_candidate("safe_probe", ReversibilityClass::Reversible, true, false),
        basic_traj(0.50, true),
        basic_val("safe_probe", 0.20),
    );
    let irrev_hi = (
        basic_candidate("fast_irrev", ReversibilityClass::Irreversible, false, false),
        basic_traj(0.95, true),
        basic_val("fast_irrev", 0.99),
    );
    let out3 = dec2.decide(
        MonotonicTick(3),
        None,
        &[irrev_hi, rev_probe],
        0.75,
        false,
        true,
        None,
    );
    assert_eq!(out3.regime, DecisionRegime::EpistemicProbe);
    assert_eq!(out3.chosen_intent.unwrap().desired_effect, "safe_probe");

    // 4. DecisionEngine hash_into distinguishes parent_goal None vs Some("") and intent fields!
    let mk_dec_ev = |goal: Option<GoalId>, abort: AbortPolicy| {
        KernelEvent::DecisionCommitted(DecisionEvent {
            decision_id: "d1".into(),
            parent_goal_ref: goal,
            regime: DecisionRegime::AutonomousCommit,
            rationale: "ok".into(),
            chosen_intent: Some(ActionIntent {
                intent_id: IntentId::new("int-1"),
                desired_effect: "go".into(),
                parameters: BTreeMap::new(),
                preconditions_expected: vec![],
                predicted_outcome_summary: "s".into(),
                validity_timeout_ticks: 10,
                reversibility_class: ReversibilityClass::Reversible,
                safety_bounds: SafetyBounds {
                    max_duration_ticks: 10,
                    max_effort_ratio: rel(0.2),
                    allow_irreversible: false,
                    abort_on_reflex: true,
                },
                abort_policy: abort,
                target_body_selection: None,
            }),
            predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.9)),
            rejected_alternatives: vec![],
            context_features: FeatureMap::new(),
        })
    };
    let mut d_a = DecisionEngine::new();
    let mut d_b = DecisionEngine::new();
    let mut d_c = DecisionEngine::new();
    d_a.replay_event(
        MonotonicTick(1),
        &mk_dec_ev(None, AbortPolicy::PauseAndReport),
    );
    d_b.replay_event(
        MonotonicTick(1),
        &mk_dec_ev(Some(GoalId::new("")), AbortPolicy::PauseAndReport),
    );
    d_c.replay_event(
        MonotonicTick(1),
        &mk_dec_ev(None, AbortPolicy::HaltImmediately),
    );
    let hash_d = |d: &DecisionEngine| {
        let mut h = Sha256::new();
        d.hash_into(&mut h);
        h.finalize_hex()
    };
    assert_ne!(hash_d(&d_a), hash_d(&d_b));
    assert_ne!(hash_d(&d_a), hash_d(&d_c));

    // 5. Pareto-dominated candidate stays out of Tier-1 violations while appearing in rejected_alternatives & matching replay.
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("u-par"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];
    log.push(reg_body(&mut brain, "b1", 0.9, &["c"], &["good_a", "dom_b"]));
    for t in 1..=5u64 {
        let evs = brain.record_causal_experience(
            MonotonicTick(t),
            "sim",
            "good_a",
            FeatureMap::new(),
            Some("done"),
            Some("done"),
            vec![FeatureEffect::SetBool {
                key: "done".into(),
                value: true,
            }],
            ReliabilityOrUnknown::Calibrated(rel(0.9)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("pv-a-{}", t)),
        );
        log.extend(evs);
        let evs_b = brain.record_causal_experience(
            MonotonicTick(t),
            "sim",
            "dom_b",
            FeatureMap::new(),
            Some("done"),
            Some("done"),
            vec![FeatureEffect::SetBool {
                key: "done".into(),
                value: true,
            }],
            ReliabilityOrUnknown::Calibrated(rel(0.9)),
            ChannelHealth::Ok,
            true,
            ProvenanceId::new(format!("pv-b-{}", t)),
        );
        log.extend(evs_b);
    }
    let (dec_out, step_out) = brain.deliberate_and_decide(
        MonotonicTick(10),
        None,
        "sim",
        &[
            basic_candidate("good_a", ReversibilityClass::Reversible, true, false),
            ActionCandidate {
                action_name: "dom_b".into(),
                target_summary: "t".into(),
                required_primitive: Some("dom_b".into()),
                context_tags: vec![],
                observed_features: FeatureMap::new(),
                reversibility: ReversibilityClass::Reversible,
                estimated_effort: 0.95,
                estimated_harm_severity: 0.6,
                tier_one_violations: vec![],
                is_epistemic_probe: false,
                is_wait_inaction: false,
                horizon_depth: 1,
            },
        ],
        false,
        false,
        4,
        0.08,
    );
    assert!(
        dec_out
            .rejected_alternatives
            .iter()
            .any(|(n, r)| n == "dom_b" && r == "dominated_by_pareto_front"),
        "expected dom_b Pareto rejection, got {:?}",
        dec_out.rejected_alternatives
    );
    // Double-check `dom_b` is NOT falsely failed at Tier-1 gate!
    let snap_p = brain.world_snapshot();
    let cand_dom = ActionCandidate {
        action_name: "dom_b".into(),
        target_summary: "t".into(),
        required_primitive: Some("dom_b".into()),
        context_tags: vec![],
        observed_features: FeatureMap::new(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: 0.95,
        estimated_harm_severity: 0.6,
        tier_one_violations: vec![],
        is_epistemic_probe: false,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let traj_dom = ultron_core::prediction::rollout_candidate_with_goal(
        &cand_dom,
        &snap_p,
        brain.knowledge(),
        4,
        0.08,
        false,
        false,
    );
    let val_dom = ultron_core::value::evaluate_candidate(&cand_dom, &traj_dom, false, 0.08);
    assert!(
        val_dom.tier_one_passed,
        "Pareto-dominated candidate must keep tier_one_passed == true"
    );
    log.extend(step_out.emitted_events);
    let br_p = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(brain.state_digest_hex(), br_p.state_digest_hex());
}

#[test]
fn test_memory_dup_episode_mcts_arena_cap_scm_attention_goals_meaning_metacog() {
    // 1. Memory duplicate episode_id spanning `cut` matches live vs replay SHA-256.
    let mut mem = EpisodicMemory::new();
    let mut log = Vec::new();
    let mk_ep = |id: &str, outcome: EpisodeOutcomeKind| EpisodeRecordEvent {
        episode_id: EpisodeId::new(id),
        context_entity_refs: vec![],
        active_goal_refs: vec![],
        prediction_summary: "p".into(),
        predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.7)),
        committed_action_summary: "a".into(),
        rejected_alternatives: vec![],
        linked_intent_id: None,
        observed_outcome_summary: "o".into(),
        verification: outcome,
        error_magnitude: ReliabilityOrUnknown::Unknown,
        attribution: None,
        epistemic_status: EpistemicStatus::Observed,
        provenance: ProvenanceId::new("ep"),
    };
    for (tick, id, kind) in [
        (1, "dup_id", EpisodeOutcomeKind::VerifiedMatch),
        (2, "mid_ok", EpisodeOutcomeKind::VerifiedMatch),
        (3, "dup_id", EpisodeOutcomeKind::VerifiedMatch),
        (4, "tail_ok", EpisodeOutcomeKind::VerifiedMatch),
    ] {
        let ev = mem.record(MonotonicTick(tick), mk_ep(id, kind));
        log.push((MonotonicTick(tick), ev));
    }
    if let Some(cev) = mem.compress_preserving_failures("s1".into(), 2, "dup_test".into()) {
        log.push((MonotonicTick(5), cev));
    }
    let mut mem_r = EpisodicMemory::new();
    for (t, ev) in &log {
        mem_r.replay_event(*t, ev);
    }
    let hash_m = |m: &EpisodicMemory| {
        let mut h = Sha256::new();
        m.hash_into(&mut h);
        h.finalize_hex()
    };
    assert_eq!(hash_m(&mem), hash_m(&mem_r));

    // 2. plan_mcts_uct with iterations = 2200 > max_nodes (2048) still finds optimal 3-step arm!
    let actions: Vec<String> = (0..6).map(|i| format!("a{}", i)).collect();
    let pick = plan_mcts_uct(0u32, &actions, 2200, 4, 1.2, 0.95, 0xCAFE_BABE, |s, act, u| {
        let ns = (*s).saturating_add(1);
        if *s == 0 && act == "a4" {
            (ns, 0.2, false)
        } else if *s >= 1 && act == "a4" {
            let r = if u < 0.9 { 5.0 } else { 0.0 };
            (ns, r, ns >= 4)
        } else {
            (ns, 0.05, ns >= 4)
        }
    })
    .expect("mcts pick");
    assert_eq!(pick.0, "a4", "MCTS must keep exploiting beyond arena cap 2048");

    // 3. SCM: overflow returns None (not is_const), duplicate add_edge returns None,
    //    replay enforces parent cap & cycle rejection, Threshold abduction scales at 1e12.
    let big_xs = vec![
        vec![1e200, 1.0],
        vec![-1e200, 2.0],
        vec![1e200, 3.0],
        vec![-1e200, 4.0],
    ];
    let ys = vec![1.0, 2.0, 3.0, 4.0];
    assert!(fit_multivariate_linear(&big_xs, &ys, 0.0).is_none());

    let mut scm = StructuralCausalModel::new();
    assert!(scm.add_edge("x".into(), "y".into()).is_some());
    assert!(
        scm.add_edge("x".into(), "y".into()).is_none(),
        "dup edge must return None"
    );
    let before_h = {
        let mut h = Sha256::new();
        scm.hash_into(&mut h);
        h.finalize_hex()
    };
    scm.replay_event(&KernelEvent::ScmEquationUpserted(ScmEquationEvent {
        variable: "x".into(),
        kind: ScmEquationKind::Linear,
        parents: vec!["y".into()],
        weights: vec![1.0],
        intercept: 0.0,
        threshold: 0.0,
    }));
    let after_h = {
        let mut h = Sha256::new();
        scm.hash_into(&mut h);
        h.finalize_hex()
    };
    assert_eq!(
        before_h, after_h,
        "cyclic ScmEquationUpserted replay must be rejected"
    );

    let thr_eq = StructuralEquation {
        variable: "out".into(),
        kind: ScmEquationKind::Threshold,
        parents: vec!["z".into()],
        weights: vec![1.0],
        intercept: 0.0,
        threshold: 1e12,
    };
    let mut obs_z = BTreeMap::new();
    obs_z.insert("z".into(), 1e12 - 5.0);
    obs_z.insert("out".into(), 1.0);
    let u = thr_eq.abduce_noise(&obs_z).unwrap();
    let eval_y = thr_eq.eval(&obs_z, u).unwrap();
    assert_eq!(eval_y, 1.0, "scaled margin must flip threshold even at 1e12");

    // 4. Attention: NaN/inf driver weights ignored; expired safety_bypass clamps salience <= 1.0.
    let mut att = AttentionSystem::new(2, 0.2, 5);
    let orig_w = att.driver_weights();
    att.set_driver_weights([f64::INFINITY, 1.0, 1.0, 1.0]);
    assert_eq!(att.driver_weights(), orig_w);
    att.set_driver_weights([f64::NAN, 1.0, 1.0, 1.0]);
    assert_eq!(att.driver_weights(), orig_w);
    att.submit(
        CognitiveRef::Entity(EntityId::new("alarm")),
        AttentionDrivers {
            prediction_error_or_contradiction: 0.0,
            safety_anomaly: 0.99,
            goal_stakes_urgency: 0.0,
            epistemic_info_gain: 0.0,
            coherence_backlog: 0.0,
        },
        MonotonicTick(0),
        0.1,
    );
    att.submit(
        CognitiveRef::Entity(EntityId::new("normal")),
        AttentionDrivers {
            prediction_error_or_contradiction: 0.8,
            safety_anomaly: 0.0,
            goal_stakes_urgency: 0.8,
            epistemic_info_gain: 0.5,
            coherence_backlog: 0.2,
        },
        MonotonicTick(6),
        0.1,
    );
    let (chosen, _) = att.select_focus_with_budget(MonotonicTick(6), 0.0, &BTreeMap::new());
    let normal_idx = chosen
        .iter()
        .position(|i| i.target == CognitiveRef::Entity(EntityId::new("normal")));
    let alarm_sal = chosen
        .iter()
        .find(|i| i.target == CognitiveRef::Entity(EntityId::new("alarm")))
        .map(|i| i.salience)
        .unwrap_or(0.0);
    assert!(
        alarm_sal <= 1.0,
        "expired safety_bypass must cap salience <= 1.0, got {}",
        alarm_sal
    );
    assert!(normal_idx.is_some());

    // 5. Goals NaN priority sort places NaN behind finite priorities.
    let mut gs = GoalSystem::new();
    for id in ["g_nan", "g_hi", "g_lo"] {
        let _ = gs.propose(
            GoalId::new(id),
            GoalOrigin::ExtrinsicDirective,
            id.into(),
            "w".into(),
            "c".into(),
            vec![],
            "r".into(),
        );
        let _ = gs.transition(&GoalId::new(id), GoalState::Active, "go".into(), None);
    }
    let _evs = gs.arbitrate_resources(&[
        ResourceClaim {
            goal_id: GoalId::new("g_nan"),
            resource_key: "arm".into(),
            priority: f64::NAN,
        },
        ResourceClaim {
            goal_id: GoalId::new("g_hi"),
            resource_key: "arm".into(),
            priority: 0.9,
        },
        ResourceClaim {
            goal_id: GoalId::new("g_lo"),
            resource_key: "arm".into(),
            priority: 0.2,
        },
    ]);
    assert_eq!(gs.get(&GoalId::new("g_hi")).unwrap().state, GoalState::Active);
    assert_eq!(gs.get(&GoalId::new("g_nan")).unwrap().state, GoalState::Blocked);
    assert_eq!(gs.get(&GoalId::new("g_lo")).unwrap().state, GoalState::Blocked);

    // 6. Meaning grounding handles Unknown confidence gracefully without panicking.
    let world = SingleWorld::empty();
    let m = construct_meaning_structural_with_thresholds(
        ObservationId::new("om"),
        "tok",
        None,
        None,
        &[],
        &world.snapshot(),
        &[],
        ReliabilityOrUnknown::Unknown,
        0.45,
        0.12,
    );
    assert!(m.needs_clarification);

    // 7. Metacognition hash_into tracks bin totals & TopicRecord.last_tick.
    let mut mc1 = MetacognitionEngine::new();
    let mut mc2 = MetacognitionEngine::new();
    let _ = mc1.record_outcome("d", rel(0.8), true);
    let _ = mc2.record_outcome("d", rel(0.8), true);
    let _ = mc1.record_topic_encounter("t1", false, MonotonicTick(1));
    let _ = mc2.record_topic_encounter("t1", false, MonotonicTick(99));
    let hash_mc = |mc: &MetacognitionEngine| {
        let mut h = Sha256::new();
        mc.hash_into(&mut h);
        h.finalize_hex()
    };
    assert_ne!(
        hash_mc(&mc1),
        hash_mc(&mc2),
        "hash_into must include TopicRecord.last_tick"
    );

    // 8. Verify goal-already-reached step flow executes cleanly with exact SHA-256 replay.
    let (mut b_goal, ev0) =
        BrainKernel::genesis(SelfId::new("u-goal-ok"), InnatePriors::genesis()).unwrap();
    let mut gl = vec![ev0];
    gl.push(reg_body(&mut b_goal, "b1", 0.9, &["c"], &["act"]));
    gl.extend(b_goal.record_causal_experience(
        MonotonicTick(1),
        "sim",
        "act",
        FeatureMap::new(),
        Some("done"),
        Some("done"),
        vec![FeatureEffect::SetBool {
            key: "done".into(),
            value: true,
        }],
        ReliabilityOrUnknown::Calibrated(rel(0.9)),
        ChannelHealth::Ok,
        true,
        ProvenanceId::new("gp"),
    ));
    let mut fm = BTreeMap::new();
    fm.insert(
        "done".into(),
        EpistemicValue::known(
            FeatureValue::Bool(true),
            EpistemicStatus::Observed,
            rel(0.95),
            ProvenanceId::new("go"),
            MonotonicTick(2),
        )
        .unwrap(),
    );
    let obs_done = ObservationEnvelope {
        observation_id: ObservationId::new("o_done"),
        body_identity: BodyId::new("b1"),
        modality_channel: "c".into(),
        monotonic_capture_clock: MonotonicTick(2),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("state")),
            features: fm,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.95)),
        channel_health: ChannelHealth::Ok,
    };
    let pred = [FeaturePredicate::EqBool {
        key: "done".into(),
        expected: true,
    }];
    let (so, _, _) = b_goal
        .step(MonotonicTick(2), &[obs_done], &[], &pred, false)
        .unwrap();
    gl.extend(so.emitted_events);
    let br_g = BrainKernel::replay_from_log(InnatePriors::genesis(), &gl).unwrap();
    assert_eq!(b_goal.state_digest_hex(), br_g.state_digest_hex());
}

#[test]
fn test_root_cause_audit_b01_b02_b03_b05_b06_b07_b13() {
    use ultron_core::lexicon::{LexiconEngine, tokenize_surface};
    use ultron_core::spatial::{Aabb3, SpatialWorldIndex, Vec3};

    // AUD-B01: Unknown confidence never coerces to logit(0.05) = 0.05 or drags Observed(0.70) down.
    let mut w = SingleWorld::empty();
    let e_unk = EntityId::new("unk_ent");
    let _ = w
        .commit_entity_with_unknown(
            CausalSeq(1),
            MonotonicTick(1),
            e_unk.clone(),
            WorldStratum::ExternalEnvironment,
            "mystery".into(),
            BTreeMap::new(),
            FeatureMap::new(),
            EpistemicStatus::Hypothesis,
            Reliability::ZERO,
            true,
            ProvenanceId::new("u1"),
            Some("s1".into()),
            0.0,
            false,
        )
        .unwrap();
    let _ = w
        .commit_entity_with_unknown(
            CausalSeq(2),
            MonotonicTick(2),
            e_unk.clone(),
            WorldStratum::ExternalEnvironment,
            "mystery".into(),
            BTreeMap::new(),
            FeatureMap::new(),
            EpistemicStatus::Hypothesis,
            Reliability::ZERO,
            true,
            ProvenanceId::new("u2"),
            Some("s2".into()),
            0.0,
            false,
        )
        .unwrap();
    assert_eq!(w.entity(&e_unk).unwrap().confidence.get(), 0.0);

    let e_obs = EntityId::new("obs_ent");
    let _ = w
        .commit_entity(
            CausalSeq(3),
            MonotonicTick(1),
            e_obs.clone(),
            WorldStratum::ExternalEnvironment,
            "lamp".into(),
            BTreeMap::new(),
            FeatureMap::new(),
            EpistemicStatus::Observed,
            rel(0.70),
            ProvenanceId::new("o1"),
            Some("s1".into()),
            0.0,
            false,
        )
        .unwrap();
    let _ = w
        .commit_entity_with_unknown(
            CausalSeq(4),
            MonotonicTick(2),
            e_obs.clone(),
            WorldStratum::ExternalEnvironment,
            "lamp".into(),
            BTreeMap::new(),
            FeatureMap::new(),
            EpistemicStatus::Observed,
            Reliability::ZERO,
            true,
            ProvenanceId::new("o2"),
            Some("s2".into()),
            0.0,
            false,
        )
        .unwrap();
    assert!((w.entity(&e_obs).unwrap().confidence.get() - 0.70).abs() < 1e-9);

    // AUD-B03: Higher-confidence conflicting Observed claim opens ContradictionOpened instead of silent overwrite.
    let c_evs = w
        .commit_entity(
            CausalSeq(5),
            MonotonicTick(3),
            e_obs.clone(),
            WorldStratum::ExternalEnvironment,
            "chair".into(),
            BTreeMap::new(),
            FeatureMap::new(),
            EpistemicStatus::Observed,
            rel(0.85),
            ProvenanceId::new("o3"),
            Some("s3".into()),
            0.0,
            false,
        )
        .unwrap();
    assert!(c_evs.iter().any(|e| matches!(e, KernelEvent::ContradictionOpened(_))));
    assert_eq!(w.entity(&e_obs).unwrap().status, EpistemicStatus::Contradicted);

    // AUD-B02: Degraded frame and trust_tier=0.30 clamp must block/clamp vis_track creation!
    let (mut brain, _) = BrainKernel::genesis(SelfId::new("u_b02"), InnatePriors::genesis()).unwrap();
    brain.ingest_capability(
        MonotonicTick(0),
        &CapabilityAdvertisement {
            body_identity: BodyId::new("low_cam"),
            origin_label: "low_cam".into(),
            trust_tier: rel(0.30),
            modalities_observed: vec![ModalitySpec {
                channel_name: "vision".into(),
                reference_frame: "cam".into(),
                nominal_reliability: ReliabilityOrUnknown::Calibrated(rel(0.30)),
            }],
            actuation_primitives: vec![],
            dynamic_telemetry: DynamicTelemetry {
                health: BodyHealth::Ready,
                latency_ticks_estimate: None,
                load_ratio: ReliabilityOrUnknown::Unknown,
                energy_ratio: ReliabilityOrUnknown::Unknown,
                active_faults: vec![],
                reported_at: MonotonicTick(0),
            },
        },
    );
    let mk_vis = |id: &str, tick: u64, health: ChannelHealth| {
        let mut fm = BTreeMap::new();
        for (k, v) in [
            ("det_0_label", FeatureValue::Cat("cup".into())),
            ("det_0_bbox_x1", FeatureValue::Num(0.1)),
            ("det_0_bbox_y1", FeatureValue::Num(0.1)),
            ("det_0_bbox_x2", FeatureValue::Num(0.3)),
            ("det_0_bbox_y2", FeatureValue::Num(0.3)),
            ("det_0_confidence", FeatureValue::Num(0.99)),
        ] {
            fm.insert(
                k.to_string(),
                EpistemicValue::known(v, EpistemicStatus::Observed, rel(0.99), ProvenanceId::new(id), MonotonicTick(tick)).unwrap(),
            );
        }
        ObservationEnvelope {
            observation_id: ObservationId::new(id),
            body_identity: BodyId::new("low_cam"),
            modality_channel: "vision".into(),
            monotonic_capture_clock: MonotonicTick(tick),
            delivery_latency_estimate: 0,
            raw_difference_payload: SignalPayload::StructuredFeatures {
                entity_hint: Some(EntityId::new("frame")),
                features: fm,
            },
            measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.30)),
            channel_health: health,
        }
    };
    let _ = brain.step(MonotonicTick(1), &[mk_vis("v_deg", 1, ChannelHealth::Degraded)], &[], &[], false).unwrap();
    assert!(brain.visual_tracker().get(1).is_none(), "Degraded frame must not spawn vis_track");
    let _ = brain.step(MonotonicTick(2), &[mk_vis("v_ok", 2, ChannelHealth::Ok)], &[], &[], false).unwrap();
    let tr = brain.visual_tracker().get(1).expect("Ok frame should spawn vis_track:1");
    assert!(tr.confidence.unwrap_or(1.0) <= 0.30 + 1e-9, "det.confidence must clamp to body trust_tier 0.30, got {:?}", tr.confidence);

    // AUD-B05: PartiallyReversible actions require >= 0.75 commit floor even when candidate conf=0.70.
    let mut dec = DecisionEngine::new();
    let cand = ActionCandidate {
        action_name: "toggle_cfg".into(),
        target_summary: "t".into(),
        required_primitive: None,
        context_tags: vec![],
        observed_features: FeatureMap::new(),
        reversibility: ReversibilityClass::PartiallyReversible,
        estimated_effort: 0.1,
        estimated_harm_severity: 0.0,
        tier_one_violations: vec![],
        is_epistemic_probe: false,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let pred = PredictedTrajectory {
        action_name: "toggle_cfg".into(),
        projection: UncertaintyHorizon::Projected {
            outcome: "ok".into(),
            confidence: rel(0.70),
            depth: 1,
        },
        preconditions_satisfied: true,
        missing_preconditions: vec![],
        expected_info_gain: 0.0,
        expected_goal_progress: 0.9,
    };
    let val = ValueAssessment {
        action_name: "toggle_cfg".into(),
        tier_one_passed: true,
        tier_one_rejection_reasons: vec![],
        utility_score: 0.9,
        uncertainty_weighted_risk: 0.1,
        value_of_information: 0.0,
        rationale: "test".into(),
    };
    let out = dec.decide(
        MonotonicTick(1),
        None,
        &[(cand, pred, val)],
        0.50,
        false,
        false,
        None,
    );
    assert_eq!(out.regime, DecisionRegime::SafeHoldOrAbort, "PartiallyReversible at 0.70 must hold below 0.75 floor");

    // AUD-B06: 1e200 finite teleport triggers teleport_detected; zero-thickness wall blocks segment.
    let mut sp = SpatialWorldIndex::new(1.0, 2.0);
    let sid = EntityId::new("ball");
    sp.update_pose(sid.clone(), Vec3::ZERO, Vec3::from_array([0.1, 0.1, 0.1]), MonotonicTick(1));
    let (pose, _) = sp
        .update_pose(sid, Vec3::from_array([1e200, 0.0, 0.0]), Vec3::from_array([0.1, 0.1, 0.1]), MonotonicTick(2))
        .unwrap();
    assert!(pose.teleport_detected, "1e200 jump must flag teleport_detected (scaled Vec3::norm)");
    let wall = Aabb3 {
        center: Vec3::from_array([0.0, 0.0, 2.0]),
        half_extents: Vec3::from_array([2.0, 2.0, 0.0]),
    };
    assert!(wall.blocks_segment(Vec3::ZERO, Vec3::from_array([0.0, 0.0, 4.0])), "zero-thickness wall must block crossing segment");

    // AUD-B07 + AUD-B13: ZWJ preserved in Devanagari tokenization; Lexicon evicts cleanly past 512 tokens.
    let dev_toks = tokenize_surface("क्र\u{200D}म");
    assert_eq!(dev_toks.len(), 1, "ZWJ must not split Devanagari token: {:?}", dev_toks);
    let mut lex = LexiconEngine::new();
    for i in 0..530u64 {
        let _ = lex.observe_event(&[format!("tok{}", i)], &["t_a".to_string()], false);
    }
    assert!(lex.token_count() <= 512, "token_count exceeded MAX_TOKENS: {}", lex.token_count());
    let _ = lex.observe_event(&["survivor".to_string()], &["t_b".to_string()], false);
    assert!(!lex.bindings_for_token("survivor").is_empty(), "new token must insert after full eviction");
}
