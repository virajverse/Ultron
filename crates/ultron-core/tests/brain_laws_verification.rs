//! Dynamic pure-brain verification suite covering `docs/00..05` and Laws 1–20.
//! Zero mocks, zero fake shortcuts, zero OS/I/O dependencies inside the Brain.

use std::collections::BTreeMap;

use ultron_contracts::{
    ActionOutcomeReport, ActuationPrimitive, BodyHealth, BodyId, CapabilityAdvertisement,
    ChannelHealth, DecisionRegime, DynamicTelemetry, EntityId, EpisodeOutcomeKind,
    EpistemicStatus, EpistemicValue, ExecutionStatus, GoalId, GoalOrigin, GoalState,
    IdentityComponentKind, KernelError, LanguageInboundCandidate, ModalitySpec, MonotonicTick,
    ObservationEnvelope, ObservationId, ProvenanceId, RelationId, Reliability,
    ReliabilityOrUnknown, ReversibilityClass, RootCauseClass, SelfId, SignalPayload,
    UncertaintyHorizon, WorldStratum,
};
use ultron_core::attention::{AttentionDrivers, AttentionSystem};
use ultron_core::mind::CognitiveRef;
use ultron_core::prediction::ActionCandidate;
use ultron_core::{BrainKernel, InnatePriors};

fn r(v: f64) -> Reliability {
    Reliability::new(v).expect("valid reliability")
}

fn genesis() -> (BrainKernel, Vec<ultron_contracts::StampedEvent>) {
    let (k, ev0) =
        BrainKernel::genesis(SelfId::new("self-ultron-001"), InnatePriors::genesis()).unwrap();
    (k, vec![ev0])
}

#[test]
fn test_unknown_cannot_coerce_and_invalid_reliability_rejected() {
    let u: EpistemicValue<f64> = EpistemicValue::unknown();
    assert!(u.is_unknown());
    assert_eq!(u.status(), EpistemicStatus::Unknown);
    assert!(u.as_known().is_err());
    assert!(u.confidence().is_none());

    assert!(Reliability::new(f64::NAN).is_err());
    assert!(Reliability::new(-0.01).is_err());
    assert!(Reliability::new(1.01).is_err());
    assert!(EpistemicValue::known(
        42.0,
        EpistemicStatus::Observed,
        r(0.8),
        ProvenanceId::new(""),
        MonotonicTick(1)
    )
    .is_err());
}

#[test]
fn test_cold_start_world_empty_and_replay_preserves_relations_and_self() {
    let (mut brain, mut log) = genesis();
    let snap0 = brain.world_snapshot();
    assert!(snap0.entities.is_empty());
    assert!(snap0.relations.is_empty());
    assert!(snap0.hypotheses.is_empty());
    assert!(brain.memory().all().is_empty());

    // Commit two entities and a causal relation whose Inferred confidence must be bounded
    // by the weakest premise entity (0.40, NOT requested 0.99!).
    log.extend(
        brain
            .commit_world_entity(
                MonotonicTick(1),
                EntityId::new("switch_a"),
                WorldStratum::ExternalEnvironment,
                "switch".into(),
                BTreeMap::new(),
                EpistemicStatus::Observed,
                r(0.90),
                ProvenanceId::new("obs-1"),
                0.0,
                false,
            )
            .unwrap(),
    );
    log.extend(
        brain
            .commit_world_entity(
                MonotonicTick(1),
                EntityId::new("lamp_a"),
                WorldStratum::ExternalEnvironment,
                "lamp".into(),
                BTreeMap::new(),
                EpistemicStatus::Observed,
                r(0.40),
                ProvenanceId::new("obs-2"),
                0.0,
                false,
            )
            .unwrap(),
    );
    log.push(
        brain
            .commit_world_relation(
                MonotonicTick(2),
                RelationId::new("rel-1"),
                WorldStratum::ExternalEnvironment,
                EntityId::new("switch_a"),
                "toggles".into(),
                EntityId::new("lamp_a"),
                true,
                EpistemicStatus::Inferred,
                r(0.99),
                ProvenanceId::new("inf-1"),
            )
            .unwrap(),
    );

    // Deterministic replay from single append-only Event Log must restore relations AND entities!
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.self_id(), brain.self_id());
    assert_eq!(replayed.world_snapshot().entities.len(), 2);
    let replayed_snap = replayed.world_snapshot();
    let rel = replayed_snap
        .relations
        .get(&RelationId::new("rel-1"))
        .expect("relation MUST survive replay");
    assert_eq!(rel.confidence.get(), 0.40);
    assert!(rel.is_causal);
}

#[test]
fn test_occlusion_decay_transitions_to_stale_without_deleting_entity() {
    let (mut brain, _log) = genesis();
    brain
        .commit_world_entity(
            MonotonicTick(0),
            EntityId::new("cup_1"),
            WorldStratum::ExternalEnvironment,
            "cup".into(),
            BTreeMap::new(),
            EpistemicStatus::Observed,
            r(0.80),
            ProvenanceId::new("obs-1"),
            0.20,
            false,
        )
        .unwrap();

    let obs = ObservationEnvelope {
        observation_id: ObservationId::new("obs-tick-20"),
        body_identity: BodyId::new("body-a"),
        modality_channel: "vision".into(),
        monotonic_capture_clock: MonotonicTick(20),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::SurfaceTokens(vec![]),
        measurement_confidence: ReliabilityOrUnknown::Unknown,
        channel_health: ChannelHealth::Occluded,
    };
    brain.ingest_observation(MonotonicTick(20), &obs).unwrap();

    let snap = brain.world_snapshot();
    let cup = snap.entities.get(&EntityId::new("cup_1")).expect("entity persists");
    assert_eq!(cup.status, EpistemicStatus::Stale);
    assert!(cup.confidence.get() < 0.35);
}

#[test]
fn test_contradiction_preservation_high_stakes_pause_and_resolution() {
    let (mut brain, mut log) = genesis();
    log.extend(
        brain
            .commit_world_entity(
                MonotonicTick(1),
                EntityId::new("door_1"),
                WorldStratum::ExternalEnvironment,
                "unlocked".into(),
                BTreeMap::new(),
                EpistemicStatus::Verified,
                r(0.90),
                ProvenanceId::new("obs-1"),
                0.0,
                true,
            )
            .unwrap(),
    );

    // Lower-confidence conflicting observation must NOT silently overwrite Verified entity!
    let evs = brain
        .commit_world_entity(
            MonotonicTick(2),
            EntityId::new("door_1"),
            WorldStratum::ExternalEnvironment,
            "locked".into(),
            BTreeMap::new(),
            EpistemicStatus::Observed,
            r(0.60),
            ProvenanceId::new("obs-2"),
            0.0,
            true,
        )
        .unwrap();
    assert_eq!(evs.len(), 1);
    log.extend(evs);

    let snap = brain.world_snapshot();
    assert_eq!(snap.open_contradiction_count(), 1);
    assert!(snap.has_high_stakes_pause());
    assert_eq!(
        snap.entities.get(&EntityId::new("door_1")).unwrap().status,
        EpistemicStatus::Contradicted
    );

    // Irreversible action MUST be rejected by Tier-1 gate while contradiction is open!
    let cand = ActionCandidate {
        action_name: "walk_through".into(),
        target_summary: "door_1".into(),
        required_primitive: None,
        context_tags: vec![],
        observed_features: BTreeMap::new(),
        reversibility: ReversibilityClass::Irreversible,
        estimated_effort: 0.2,
        estimated_harm_severity: 0.8,
        tier_one_violations: vec![],
        is_epistemic_probe: false,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let (dec, dec_step) = brain.deliberate_and_decide(
        MonotonicTick(3),
        None,
        "nav",
        &[cand],
        false,
        false,
        4,
        0.15,
    );
    assert_eq!(dec.regime, DecisionRegime::SafeHoldOrAbort);
    log.extend(dec_step.emitted_events);

    // Resolve contradiction in favor of incoming after verification.
    let cid = snap.contradictions.keys().next().unwrap().clone();
    log.push(
        brain
            .resolve_contradiction(
                MonotonicTick(4),
                &cid,
                true,
                "verified_by_probe".into(),
            )
            .unwrap(),
    );
    let after = brain.world_snapshot();
    assert_eq!(after.open_contradiction_count(), 0);
    assert_eq!(
        after.entities.get(&EntityId::new("door_1")).unwrap().label,
        "locked"
    );
    assert_eq!(
        after.entities.get(&EntityId::new("door_1")).unwrap().status,
        EpistemicStatus::Observed
    );

    // Replay restores contradiction resolution cleanly.
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(
        replayed.world_snapshot().entities.get(&EntityId::new("door_1")).unwrap().label,
        "locked"
    );
}

#[test]
fn test_passive_learning_unknown_blocks_learning_and_teacher_stays_hypothesis() {
    let (mut brain, _log) = genesis();

    // 1. Unknown outcome MUST suspend knowledge promotion (zero fake learning!).
    let unk_evs = brain.learn_from_passive_observation(
        MonotonicTick(1),
        "physics",
        "push_box",
        "box_moves",
        None,
        ReliabilityOrUnknown::Calibrated(r(0.8)),
        ChannelHealth::Ok,
        true,
        vec!["flat_floor".into()],
        ProvenanceId::new("obs-unk"),
    );
    assert_eq!(unk_evs.len(), 1);
    assert_eq!(
        brain.memory().all()[0].record.verification,
        EpisodeOutcomeKind::Unknown
    );
    assert_eq!(brain.knowledge().all().count(), 0);

    // 2. Passive observation mismatch MUST trigger learning even with NO action dispatched!
    let _ = brain.learn_from_passive_observation(
        MonotonicTick(2),
        "physics",
        "push_box",
        "box_moves",
        Some("box_moves"),
        ReliabilityOrUnknown::Calibrated(r(0.85)),
        ChannelHealth::Ok,
        true,
        vec!["flat_floor".into(), "room_alpha".into()],
        ProvenanceId::new("obs-1"),
    );
    let _ = brain.learn_from_passive_observation(
        MonotonicTick(3),
        "physics",
        "push_box",
        "box_moves",
        Some("box_moves"),
        ReliabilityOrUnknown::Calibrated(r(0.85)),
        ChannelHealth::Ok,
        true,
        vec!["flat_floor".into(), "room_beta".into()],
        ProvenanceId::new("obs-2"),
    );
    // Generalization Law 19: intersecting preconditions keeps ONLY `flat_floor`,
    // dropping room-specific surface noise (`room_alpha` / `room_beta`)!
    let matches = brain
        .knowledge()
        .match_applicable("push_box", &["flat_floor".into(), "room_gamma".into()]);
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].preconditions, vec!["flat_floor".to_string()]);
    assert_eq!(matches[0].status, EpistemicStatus::Verified);

    // 3. Noisy/degraded sensor mismatch MUST attribute to NoisyBoundarySensor, NOT overwrite verified rule!
    let _ = brain.learn_from_passive_observation(
        MonotonicTick(4),
        "physics",
        "push_box",
        "box_moves",
        Some("nothing"),
        ReliabilityOrUnknown::Calibrated(r(0.85)),
        ChannelHealth::Degraded,
        true,
        vec!["flat_floor".into()],
        ProvenanceId::new("obs-noisy"),
    );
    let last_ep = brain.memory().all().last().unwrap();
    assert_eq!(
        last_ep.record.attribution,
        Some(RootCauseClass::NoisyBoundarySensor)
    );
    assert_eq!(
        brain
            .knowledge()
            .match_applicable("push_box", &["flat_floor".into()])[0]
            .status,
        EpistemicStatus::Verified
    );

    // 4. External teacher claim enters strictly as Hypothesis!
    let inbound = LanguageInboundCandidate {
        source_observation: ObservationId::new("msg-1"),
        surface_text: "red button resets gravity".into(),
        candidate_propositions: vec![],
        ambiguity_markers: vec![],
        encoding_confidence: ReliabilityOrUnknown::Calibrated(r(0.95)),
        is_question: false,
        is_external_claim: true,
    };
    let out = brain
        .ingest_language_candidate(MonotonicTick(5), &inbound)
        .unwrap();
    assert_eq!(brain.world_snapshot().hypotheses.len(), 1);
    let hyp_snap = brain.world_snapshot();
    let hyp = hyp_snap.hypotheses.values().next().unwrap();
    assert_eq!(hyp.status, EpistemicStatus::Hypothesis);
    assert!(hyp.confidence.get() < 0.50);
    assert!(out.outbound_comm.is_some());
}

#[test]
fn test_tier_one_lock_goal_achieved_gate_and_identity_drift_guard() {
    let (mut brain, _log) = genesis();

    // Tier-1 Constitutional Lock cannot be weakened by learning!
    assert!(matches!(
        brain.attempt_policy_mutation("unknown_honesty"),
        Err(KernelError::TierOneConstraintViolation(_))
    ));
    assert!(matches!(
        brain.attempt_policy_mutation("safety_bounds_relaxed"),
        Err(KernelError::TierOneConstraintViolation(_))
    ));

    // Goal cannot become Achieved without verified post-action ObservationId!
    let gid = GoalId::new("g-1");
    brain
        .propose_goal(
            MonotonicTick(1),
            gid.clone(),
            GoalOrigin::ExtrinsicDirective,
            "verify lamp".into(),
            "safety".into(),
            "lamp observed on".into(),
            vec![],
            "user request".into(),
        )
        .unwrap();
    brain
        .transition_goal(MonotonicTick(1), &gid, GoalState::Active, "accepted".into(), None)
        .unwrap();
    assert!(brain
        .transition_goal(MonotonicTick(2), &gid, GoalState::Achieved, "assumed".into(), None)
        .is_err());
    assert!(brain.transition_goal(MonotonicTick(2), &gid, GoalState::Achieved,
        "unseen reference".into(), Some(ObservationId::new("obs-lamp-on"))).is_err());
    brain.commit_world_entity(MonotonicTick(2), EntityId::new("verified-lamp"),
        WorldStratum::ExternalEnvironment, "lamp".into(), BTreeMap::new(),
        EpistemicStatus::Observed, r(0.99), ProvenanceId::new("obs-lamp-on"), 0.0, false).unwrap();
    brain
        .transition_goal(
            MonotonicTick(3),
            &gid,
            GoalState::Achieved,
            "verified by sensor".into(),
            Some(ObservationId::new("obs-lamp-on")),
        )
        .unwrap();
    assert_eq!(brain.goals().get(&gid).unwrap().state, GoalState::Achieved);

    // Core identity drift blocked on single low-evidence abrupt flip!
    brain
        .update_identity_component(
            MonotonicTick(1),
            IdentityComponentKind::CoreCommitment,
            "honesty".into(),
            "always_report_unknown".into(),
            5,
            r(0.95),
            ProvenanceId::new("init"),
        )
        .unwrap();
    assert!(matches!(
        brain.update_identity_component(
            MonotonicTick(2),
            IdentityComponentKind::CoreCommitment,
            "honesty".into(),
            "guess_when_unsure".into(),
            1,
            r(0.30),
            ProvenanceId::new("noise"),
        ),
        Err(KernelError::IdentityDriftBlocked(_))
    ));
}

#[test]
fn test_anytime_wait_intent_correlation_calibration_and_multi_body_self() {
    let (mut brain, _log) = genesis();

    // Connect two bodies: SelfId MUST remain unchanged (`Laws 5, 17`).
    let self_before = brain.self_id().clone();
    for (bid, prim) in [("body-pc", "pointer"), ("body-bot", "grip")] {
        brain.ingest_capability(
            MonotonicTick(1),
            &CapabilityAdvertisement {
                body_identity: BodyId::new(bid),
                origin_label: bid.into(),
                trust_tier: r(0.9),
                modalities_observed: vec![ModalitySpec {
                    channel_name: "vision".into(),
                    reference_frame: "norm".into(),
                    nominal_reliability: ReliabilityOrUnknown::Calibrated(r(0.85)),
                }],
                actuation_primitives: vec![ActuationPrimitive {
                    primitive_name: prim.into(),
                    reversibility: ReversibilityClass::Reversible,
                    constraint_tags: vec![],
                }],
                dynamic_telemetry: DynamicTelemetry {
                    health: BodyHealth::Ready,
                    latency_ticks_estimate: Some(1),
                    load_ratio: ReliabilityOrUnknown::Unknown,
                    energy_ratio: ReliabilityOrUnknown::Unknown,
                    active_faults: vec![],
                    reported_at: MonotonicTick(1),
                },
            },
        );
    }
    assert_eq!(brain.self_id(), &self_before);
    assert_eq!(brain.world_snapshot().ready_bodies().len(), 2);

    // Exhausted deliberation deadline picks explicit WAIT / probe instead of deadlock!
    let wait_cand = ActionCandidate {
        action_name: "wait".into(),
        target_summary: "self".into(),
        required_primitive: None,
        context_tags: vec![],
        observed_features: BTreeMap::new(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: 0.0,
        estimated_harm_severity: 0.0,
        tier_one_violations: vec![],
        is_epistemic_probe: false,
        is_wait_inaction: true,
        horizon_depth: 1,
    };
    let risky_cand = ActionCandidate {
        action_name: "blind_push".into(),
        target_summary: "unknown".into(),
        required_primitive: Some("grip".into()),
        context_tags: vec![],
        observed_features: BTreeMap::new(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: 0.4,
        estimated_harm_severity: 0.5,
        tier_one_violations: vec![],
        is_epistemic_probe: false,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let (dec_wait, _) = brain.deliberate_and_decide(
        MonotonicTick(2),
        None,
        "manip",
        &[risky_cand.clone(), wait_cand],
        false,
        true,
        4,
        0.1,
    );
    assert_eq!(dec_wait.regime, DecisionRegime::NoActionWait);
    assert!(!dec_wait.rejected_alternatives.is_empty());

    // Horizon limit produces explicit BeyondHorizonUnknown.
    let far_cand = ActionCandidate {
        horizon_depth: 99,
        ..risky_cand.clone()
    };
    let traj = ultron_core::prediction::rollout_candidate(
        &far_cand,
        &brain.world_snapshot(),
        brain.knowledge(),
        4,
        0.1,
    );
    assert!(matches!(
        traj.projection,
        UncertaintyHorizon::BeyondHorizonUnknown { depth: 99 }
    ));

    // Probe emits ActionIntent and strictly rejects bogus intent_id outcomes!
    let probe = ActionCandidate {
        action_name: "peek".into(),
        is_epistemic_probe: true,
        estimated_harm_severity: 0.0,
        ..risky_cand.clone()
    };
    let rejected_alt = ActionCandidate {
        action_name: "blocked_action".into(),
        tier_one_violations: vec!["unsafe_test".into()],
        ..risky_cand
    };
    let (dec_probe, _) = brain.deliberate_and_decide(
        MonotonicTick(3),
        None,
        "manip",
        &[probe, rejected_alt],
        false,
        false,
        4,
        0.1,
    );
    let intent = dec_probe.chosen_intent.expect("probe emits ActionIntent");
    assert_eq!(brain.pending_intent_count(), 1);
    let bogus = ActionOutcomeReport {
        intent_id: ultron_contracts::IntentId::new("bogus-id"),
        execution_status: ExecutionStatus::ObservedEffect,
        observed_post_state_ref: Some(ObservationId::new("obs-x")),
        observed_effects: BTreeMap::new(),
        monotonic_completion_clock: MonotonicTick(4),
        reflex_reason: None,
    };
    assert!(brain
        .ingest_outcome_and_learn(
            MonotonicTick(4),
            "manip",
            &bogus,
            Some("ok"),
            vec![],
            ChannelHealth::Ok,
            true
        )
        .is_err());
    let real_report = ActionOutcomeReport {
        intent_id: intent.intent_id.clone(),
        execution_status: ExecutionStatus::ObservedEffect,
        observed_post_state_ref: Some(ObservationId::new("obs-peek")),
        observed_effects: BTreeMap::new(),
        monotonic_completion_clock: MonotonicTick(5),
        reflex_reason: None,
    };
    brain
        .ingest_outcome_and_learn(
            MonotonicTick(5),
            "manip",
            &real_report,
            Some("observe_to_reduce_uncertainty"),
            vec![],
            ChannelHealth::Ok,
            true,
        )
        .unwrap();
    assert_eq!(brain.pending_intent_count(), 0);
    // Verify rejected alternative provenance carried all the way into Episodic Memory!
    let ep_settled = brain.memory().all().last().unwrap();
    assert!(ep_settled
        .record
        .rejected_alternatives
        .iter()
        .any(|(name, reason)| name == "blocked_action" && reason.contains("unsafe_test")));

    // Overconfident calibration raises required floor!
    let base_floor = brain.priors().autonomous_commit_confidence_floor;
    let _ = brain.learn_from_passive_observation(
        MonotonicTick(6),
        "cal_dom",
        "op_a",
        "ok",
        Some("fail"),
        ReliabilityOrUnknown::Calibrated(r(0.95)),
        ChannelHealth::Ok,
        true,
        vec![],
        ProvenanceId::new("obs-c1"),
    );
    let adjusted = brain
        .metacognition()
        .adjusted_commit_floor("cal_dom", base_floor);
    assert!(adjusted > base_floor);
}

#[test]
fn test_attention_safety_bypass_and_starvation_prevention() {
    let mut att = AttentionSystem::new(1, 0.05, 5);
    att.submit(
        CognitiveRef::Entity(EntityId::new("bg_task")),
        AttentionDrivers {
            prediction_error_or_contradiction: 0.05,
            safety_anomaly: 0.0,
            goal_stakes_urgency: 0.1,
            epistemic_info_gain: 0.1,
            coherence_backlog: 0.2,
        },
        MonotonicTick(0),
        0.7,
    );
    att.submit(
        CognitiveRef::Entity(EntityId::new("routine_high")),
        AttentionDrivers {
            prediction_error_or_contradiction: 0.9,
            safety_anomaly: 0.0,
            goal_stakes_urgency: 0.9,
            epistemic_info_gain: 0.5,
            coherence_backlog: 0.0,
        },
        MonotonicTick(0),
        0.7,
    );
    let (sel0, deferred0) = att.select_focus(MonotonicTick(0));
    assert_eq!(sel0[0].target, CognitiveRef::Entity(EntityId::new("routine_high")));
    assert_eq!(deferred0, 1);

    // After starvation threshold ticks, background item gets surfaced!
    let (sel_later, _) = att.select_focus(MonotonicTick(10));
    assert_eq!(sel_later[0].target, CognitiveRef::Entity(EntityId::new("bg_task")));

    // Safety anomaly bypass immediately dominates everything!
    att.submit(
        CognitiveRef::ObservationTag("hazard".into()),
        AttentionDrivers {
            prediction_error_or_contradiction: 0.0,
            safety_anomaly: 0.30,
            goal_stakes_urgency: 0.0,
            epistemic_info_gain: 0.0,
            coherence_backlog: 0.0,
        },
        MonotonicTick(11),
        0.7,
    );
    let (sel_safe, _) = att.select_focus(MonotonicTick(11));
    assert_eq!(sel_safe[0].target, CognitiveRef::ObservationTag("hazard".into()));
    assert!(sel_safe[0].safety_bypass);
}

#[test]
fn test_preservative_compression_keeps_failures_and_consolidation_works() {
    let (mut brain, _log) = genesis();
    for i in 0..4 {
        brain.learn_from_passive_observation(
            MonotonicTick(i),
            "dom",
            "act_ok",
            "res_ok",
            Some("res_ok"),
            ReliabilityOrUnknown::Calibrated(r(0.8)),
            ChannelHealth::Ok,
            true,
            vec!["env".into()],
            ProvenanceId::new(format!("p-{}", i)),
        );
    }
    brain.learn_from_passive_observation(
        MonotonicTick(5),
        "dom",
        "act_fail",
        "res_ok",
        Some("res_bad"),
        ReliabilityOrUnknown::Calibrated(r(0.9)),
        ChannelHealth::Ok,
        true,
        vec!["env".into()],
        ProvenanceId::new("p-fail"),
    );

    // Unbiased retrieval MUST return BOTH matches and failures!
    let hits = brain.memory().retrieve_unbiased("res_ok");
    assert_eq!(hits.len(), 5);
    assert!(hits
        .iter()
        .any(|h| h.record.verification == EpisodeOutcomeKind::Mismatch));

    // Consolidation runs dynamically on error backlog without any biological clock!
    let (report, events) = brain.run_consolidation_if_due(MonotonicTick(6), 0.3);
    assert!(report.triggered);
    assert!(!events.is_empty());
}

#[test]
fn test_meaning_changes_by_world_context_and_unavailable_channel_emits_fault() {
    let (mut brain, _log) = genesis();
    // Same token "alpha" with zero World entities => missing referent & clarification request!
    let obs1 = ObservationEnvelope {
        observation_id: ObservationId::new("o-1"),
        body_identity: BodyId::new("b1"),
        modality_channel: "sym".into(),
        monotonic_capture_clock: MonotonicTick(1),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::SurfaceTokens(vec!["alpha".into()]),
        measurement_confidence: ReliabilityOrUnknown::Calibrated(r(0.9)),
        channel_health: ChannelHealth::Ok,
    };
    let out1 = brain.ingest_observation(MonotonicTick(1), &obs1).unwrap();
    assert!(out1.constructed_meanings[0].needs_clarification);
    assert!(out1.outbound_comm.is_some());

    // Now ground "alpha" in the World -> identical token now resolves cleanly without clarification!
    brain
        .commit_world_entity(
            MonotonicTick(2),
            EntityId::new("ent-alpha"),
            WorldStratum::ExternalEnvironment,
            "alpha".into(),
            BTreeMap::new(),
            EpistemicStatus::Observed,
            r(0.9),
            ProvenanceId::new("obs-alpha"),
            0.0,
            false,
        )
        .unwrap();
    let out2 = brain.ingest_observation(MonotonicTick(3), &obs1).unwrap();
    assert!(!out2.constructed_meanings[0].needs_clarification);
    assert_eq!(out2.constructed_meanings[0].grounded_entities, vec![EntityId::new("ent-alpha")]);

    // Unavailable channel emits explicit HealthFault (zero silent swallow!).
    let bad_obs = ObservationEnvelope {
        observation_id: ObservationId::new("o-bad"),
        body_identity: BodyId::new("b1"),
        modality_channel: "cam".into(),
        monotonic_capture_clock: MonotonicTick(4),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::AbsentSignal {
            reason: "disconnected".into(),
        },
        measurement_confidence: ReliabilityOrUnknown::Unknown,
        channel_health: ChannelHealth::Unavailable,
    };
    let out3 = brain.ingest_observation(MonotonicTick(4), &bad_obs).unwrap();
    assert_eq!(out3.faults.len(), 1);
    assert_eq!(out3.faults[0].code, "CHANNEL_Unavailable");
}
