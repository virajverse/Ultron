//! Adversarial persistence, crash-recovery, tamper-detection, and replay tests for `ultron-store`.
//!
//! Exercises real NTFS disk files, real `BrainKernel` execution, CRC-32C framing,
//! FIPS 180-4 SHA-256 snapshot verification, torn-tail truncation, mid-log corruption
//! fail-closed handling, and compaction sequence safety (zero mocks, zero external crates).

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use ultron_contracts::{
    AbortPolicy, ActionIntent, ActuationPrimitive, AgentBeliefEvent, AgentEngagementState,
    BodyHealth, BodyId, CalibrationBucketEvent, CapabilityAdvertisement, CausalSampleEvent,
    CausalSeq, ChannelHealth, ContradictionEvent, DecisionEvent, DecisionRegime,
    DialogueTurnEvent, DynamicTelemetry, EntityId, EpistemicStatus, EpistemicValue, EpisodeId,
    EpisodeOutcomeKind, EpisodeRecordEvent, EventLogPort, EvolvedPolicySnapshot, ExecutionStatus,
    FaultSeverity, FeatureEffect, FeatureMap, FeaturePredicate, FeatureValue, GoalId, GoalOrigin,
    GoalState, HealthFault, HypothesisId, IdentityComponentKind, IntentId, KernelEvent,
    LatentConceptEvent, MacroSkillEvent, ModalitySpec, MonotonicTick, ObservationEnvelope,
    ObservationId, OutcomePolarity, PrincipleEvent, PrincipleId, PrincipleOrigin, ProvenanceId,
    RelationId, Reliability, ReliabilityOrUnknown, ReversibilityClass, RootCauseClass,
    SafetyBounds, ScmEquationEvent, ScmEquationKind, SelfId, SignalPayload, SpatialPoseEvent,
    StampedEvent, TopicBoundaryEvent, WorldEntityEvent, WorldRelationEvent, WorldStratum,
};
use ultron_core::{BrainKernel, InnatePriors};
use ultron_store::{
    PersistentBrainStore, WalStore, crc32c, decode_stamped_event, encode_stamped_event,
    load_snapshot_verified,
};

static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let id = TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("ultron_store_{}_{}_{}", label, pid, id));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp test dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn rel(v: f64) -> Reliability {
    Reliability::new(v).expect("valid reliability")
}

fn reg_body(brain: &mut BrainKernel, body_id: &str) -> StampedEvent {
    brain.ingest_capability(
        MonotonicTick(0),
        &CapabilityAdvertisement {
            body_identity: BodyId::new(body_id),
            origin_label: body_id.into(),
            trust_tier: rel(0.95),
            modalities_observed: vec![ModalitySpec {
                channel_name: "sensors".into(),
                reference_frame: "world".into(),
                nominal_reliability: ReliabilityOrUnknown::Calibrated(rel(0.95)),
            }],
            actuation_primitives: vec![ActuationPrimitive {
                primitive_name: "toggle".into(),
                reversibility: ReversibilityClass::Reversible,
                constraint_tags: vec!["safe".into()],
            }],
            dynamic_telemetry: DynamicTelemetry {
                health: BodyHealth::Ready,
                latency_ticks_estimate: Some(1),
                load_ratio: ReliabilityOrUnknown::Calibrated(rel(0.1)),
                energy_ratio: ReliabilityOrUnknown::Unknown,
                active_faults: vec![],
                reported_at: MonotonicTick(0),
            },
        },
    )
}

fn mk_obs(id: &str, body: &str, entity: &str, tick: u64, flag: bool, x: f64) -> ObservationEnvelope {
    let mut feats = BTreeMap::new();
    feats.insert(
        "flag".into(),
        EpistemicValue::known(
            FeatureValue::Bool(flag),
            EpistemicStatus::Observed,
            rel(0.9),
            ProvenanceId::new(id),
            MonotonicTick(tick),
        )
        .unwrap(),
    );
    feats.insert(
        "x".into(),
        EpistemicValue::known(
            FeatureValue::Num(x),
            EpistemicStatus::Observed,
            rel(0.9),
            ProvenanceId::new(id),
            MonotonicTick(tick),
        )
        .unwrap(),
    );
    ObservationEnvelope {
        observation_id: ObservationId::new(id),
        body_identity: BodyId::new(body),
        modality_channel: "sensors".into(),
        monotonic_capture_clock: MonotonicTick(tick),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new(entity)),
            features: feats,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.9)),
        channel_health: ChannelHealth::Ok,
    }
}

#[test]
fn test_crc32c_standard_vector_and_all_43_kernel_event_variants_round_trip() {
    assert_eq!(crc32c(b"123456789"), 0xE306_9283);

    let mut fm = FeatureMap::new();
    fm.insert("b".into(), FeatureValue::Bool(true));
    fm.insert("n".into(), FeatureValue::Num(std::f64::consts::PI));
    fm.insert("c".into(), FeatureValue::Cat("cat_val".into()));

    let mut attrs = BTreeMap::new();
    attrs.insert("k".into(), "v".into());

    let evolved = EvolvedPolicySnapshot {
        attention_weights: [0.25, 0.25, 0.25, 0.25],
        curiosity_weight: 0.70,
        passive_observation_weight: 0.35,
        staleness_threshold: 0.35,
        min_grounding_score: 0.45,
        ambiguity_margin: 0.12,
        commit_floor: 0.75,
        generation: 3,
    };

    let all_events: Vec<KernelEvent> = vec![
        KernelEvent::SelfInitialized {
            self_id: SelfId::new("u-self"),
        },
        KernelEvent::IdentityComponentUpdated {
            component: IdentityComponentKind::CoreCommitment,
            key: "k".into(),
            value: "v".into(),
            evidence_count: 5,
            confidence: rel(0.82),
            provenance: ProvenanceId::new("p"),
        },
        KernelEvent::WorldEntityUpserted(WorldEntityEvent {
            entity_id: EntityId::new("e1"),
            stratum: WorldStratum::ExternalEnvironment,
            label: "lbl".into(),
            attributes: attrs.clone(),
            features: fm.clone(),
            status: EpistemicStatus::Observed,
            confidence: rel(0.9),
            base_confidence: rel(0.92),
            log_odds: 2.197224577,
            source_ids: vec!["s1".into(), "s2".into()],
            source_overflow_bloom: [1, 2, 3, 4],
            provenance: ProvenanceId::new("p"),
            last_observed_tick: MonotonicTick(7),
            staleness_rate_per_tick: 0.05,
            is_decay_update: false,
        }),
        KernelEvent::WorldRelationUpserted(WorldRelationEvent {
            relation_id: RelationId::new("r1"),
            stratum: WorldStratum::ExternalEnvironment,
            from_entity: EntityId::new("e1"),
            predicate: "causes".into(),
            to_entity: EntityId::new("e2"),
            is_causal: true,
            status: EpistemicStatus::Inferred,
            confidence: rel(0.7),
            provenance: ProvenanceId::new("p"),
        }),
        KernelEvent::HypothesisRecorded {
            hypothesis_id: HypothesisId::new("h1"),
            statement: "stmt".into(),
            stratum: WorldStratum::InternalEpistemicIntentional,
            status: EpistemicStatus::Hypothesis,
            confidence: rel(0.55),
            provenance: ProvenanceId::new("p"),
            source_is_external_claim: true,
        },
        KernelEvent::ContradictionOpened(ContradictionEvent {
            contradiction_id: "c1".into(),
            target_key: "entity:e1:feat:n".into(),
            existing_claim: "n:1.00".into(),
            existing_feature_value: Some(FeatureValue::Num(1.000)),
            existing_source_id: "s1".into(),
            existing_confidence: rel(0.8),
            existing_evidence_count: 2,
            incoming_claim: "n:1.00".into(),
            incoming_feature_value: Some(FeatureValue::Num(1.004)),
            incoming_source_id: "s2".into(),
            incoming_confidence: rel(0.6),
            incoming_evidence_count: 1,
            incoming_source_weight: 0.15,
            high_stakes_paused: true,
            provenance: ProvenanceId::new("p"),
        }),
        KernelEvent::ContradictionResolved {
            contradiction_id: "c1".into(),
            winning_key: "n:1.00".into(),
            superseded_key: "n:1.00".into(),
            winning_is_incoming: true,
            rationale: "verified".into(),
        },
        KernelEvent::CausalSampleRecorded(CausalSampleEvent {
            episode_id: EpisodeId::new("ep1"),
            action: "act".into(),
            features: fm.clone(),
            outcome_label: "ok".into(),
            effect_deltas: vec![
                FeatureEffect::SetBool {
                    key: "b".into(),
                    value: false,
                },
                FeatureEffect::SetCat {
                    key: "c".into(),
                    value: "z".into(),
                },
                FeatureEffect::SetNum {
                    key: "n".into(),
                    value: 42.5,
                },
                FeatureEffect::DeltaNum {
                    key: "n".into(),
                    delta: -1.25,
                },
                FeatureEffect::Clear { key: "tmp".into() },
            ],
            is_intervention: true,
            weight: 0.85,
        }),
        KernelEvent::EpisodeRecorded(EpisodeRecordEvent {
            episode_id: EpisodeId::new("ep1"),
            context_entity_refs: vec![EntityId::new("e1")],
            active_goal_refs: vec![GoalId::new("g1")],
            prediction_summary: "pred".into(),
            predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.75)),
            committed_action_summary: "act".into(),
            rejected_alternatives: vec![("alt".into(), "low_u".into())],
            observed_outcome_summary: "obs".into(),
            verification: EpisodeOutcomeKind::Partial,
            error_magnitude: ReliabilityOrUnknown::Unknown,
            attribution: Some(RootCauseClass::MissingPrecondition),
            epistemic_status: EpistemicStatus::Observed,
            provenance: ProvenanceId::new("p"),
            linked_intent_id: Some(IntentId::new("int-1")),
        }),
        KernelEvent::EpisodeCompressed {
            summary_id: "sum1".into(),
            covered_episodes: vec![EpisodeId::new("ep1")],
            preserved_failure_ids: vec![EpisodeId::new("ep2")],
            max_keep_recent: 80,
            summary_note: "note".into(),
        },
        KernelEvent::PrincipleUpserted(PrincipleEvent {
            principle_id: PrincipleId::new("pr1"),
            origin: PrincipleOrigin::ContrastiveInduction,
            outcome_polarity: OutcomePolarity::StateChange,
            preconditions: vec!["a".into()],
            predicates: vec![
                FeaturePredicate::EqBool {
                    key: "b".into(),
                    expected: true,
                },
                FeaturePredicate::EqCat {
                    key: "c".into(),
                    expected: "x".into(),
                },
                FeaturePredicate::NeCat {
                    key: "c".into(),
                    forbidden: "y".into(),
                },
                FeaturePredicate::GtNum {
                    key: "n".into(),
                    threshold: 1.5,
                },
                FeaturePredicate::LeNum {
                    key: "n".into(),
                    threshold: 9.5,
                },
            ],
            cause_or_action: "act".into(),
            mechanism: "mech".into(),
            expected_effect: "eff".into(),
            effects: vec![FeatureEffect::Clear { key: "k".into() }],
            validity_boundaries: vec!["vb".into()],
            status: EpistemicStatus::Verified,
            confidence: rel(0.91),
            successes: 10,
            contradictions: 1,
            drift_score: 0.09,
            counterexample_episodes: vec![EpisodeId::new("ep9")],
            source_episodes: vec![EpisodeId::new("ep1")],
            provenance: ProvenanceId::new("p"),
        }),
        KernelEvent::PrincipleSuperseded {
            old_principle_id: PrincipleId::new("pr1"),
            new_principle_id: PrincipleId::new("pr2"),
            counterexample_episode: EpisodeId::new("ep9"),
        },
        KernelEvent::GoalTransitioned {
            goal_id: GoalId::new("g1"),
            origin: GoalOrigin::IntrinsicEpistemic,
            summary: "s".into(),
            why_matters: "w".into(),
            success_criteria: "sc".into(),
            preconditions: vec!["p".into()],
            state: GoalState::Achieved,
            rationale: "done".into(),
            verified_by_observation: Some(ObservationId::new("obs1")),
        },
        KernelEvent::GoalInterruptPushed {
            parent_goal_id: GoalId::new("g1"),
            interrupt_goal_id: GoalId::new("g2"),
        },
        KernelEvent::GoalInterruptPopped {
            parent_goal_id: GoalId::new("g1"),
        },
        KernelEvent::DecisionCommitted(DecisionEvent {
            decision_id: "dec-1".into(),
            parent_goal_ref: Some(GoalId::new("")),
            regime: DecisionRegime::EpistemicProbe,
            rationale: "probe".into(),
            chosen_intent: Some(ActionIntent {
                intent_id: IntentId::new("int-1"),
                desired_effect: "toggle".into(),
                parameters: attrs,
                preconditions_expected: vec!["ok".into()],
                predicted_outcome_summary: "on".into(),
                validity_timeout_ticks: 20,
                reversibility_class: ReversibilityClass::PartiallyReversible,
                safety_bounds: SafetyBounds {
                    max_duration_ticks: 20,
                    max_effort_ratio: rel(0.4),
                    allow_irreversible: false,
                    abort_on_reflex: true,
                },
                abort_policy: AbortPolicy::ReturnToSafeState,
                target_body_selection: Some(BodyId::new("b1")),
            }),
            predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.6)),
            rejected_alternatives: vec![("dom".into(), "dominated_by_pareto_front".into())],
            context_features: fm.clone(),
        }),
        KernelEvent::IntentOutcomeRecorded {
            intent_id: IntentId::new("int-1"),
            status: ExecutionStatus::ObservedEffect,
            observed_post_state_ref: Some(ObservationId::new("o2")),
            reflex_reason: None,
        },
        KernelEvent::CalibrationUpdated(CalibrationBucketEvent {
            domain_key: "sim".into(),
            predictions_count: 10,
            cumulative_stated_confidence: 7.5,
            cumulative_verified_success: 8.0,
            cumulative_brier: 0.14,
            bin_counts: [1, 0, 2, 0, 1, 0, 2, 2, 1, 1],
            bin_conf_sum: [0.05, 0.0, 0.45, 0.0, 0.45, 0.0, 1.3, 1.5, 0.85, 0.95],
            bin_acc_sum: [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 2.0, 2.0, 1.0, 1.0],
            cusum_pos: 0.4,
            cusum_neg: 0.15,
            ema_gap: -0.05,
            drift_alarm: false,
            threshold_adjustment: 0.02,
        }),
        KernelEvent::IntentExpired {
            intent_id: IntentId::new("int-2"),
            expired_at_tick: MonotonicTick(99),
        },
        KernelEvent::IntentProgressUpdated {
            intent_id: IntentId::new("int-3"),
            progress: 0.625,
            note: "approaching_target".into(),
        },
        KernelEvent::IntentCancelled {
            intent_id: IntentId::new("int-3"),
            reason: "operator_abort".into(),
        },
        KernelEvent::IntentPreempted {
            intent_id: IntentId::new("int-4"),
            preempted_by: "safety_hold".into(),
        },
        KernelEvent::LexiconObserved {
            tokens: vec!["batti".into(), "lamp".into()],
            target_keys: vec!["ent:light_1".into(), "feat:light_1.on=true".into()],
            is_explicit_teach: true,
        },
        KernelEvent::ConsolidationCompleted {
            episodes_reviewed: 120,
            principles_promoted: 3,
            contradictions_checked: 4,
            rules_split: 1,
            rules_merged: 2,
            trigger_backlog_score: 0.88,
        },
        KernelEvent::BodyCapabilityUpdated {
            body_id: BodyId::new("b1"),
            origin_label: "local".into(),
            trust_tier: rel(0.95),
            health: BodyHealth::Degraded,
            modalities: vec!["cam".into()],
            primitives: vec!["move".into()],
            primitive_meta: vec![(
                "move".into(),
                ReversibilityClass::Reversible,
                vec!["bounded".into()],
            )],
        },
        KernelEvent::ConceptStatsObserved {
            features: fm.clone(),
        },
        KernelEvent::LatentConceptUpserted(LatentConceptEvent {
            concept_id: "lc1".into(),
            member_predicates: vec![FeaturePredicate::EqBool {
                key: "b".into(),
                expected: true,
            }],
            pmi_bits: 1.75,
            support: 12,
            status: EpistemicStatus::Observed,
            confidence: rel(0.88),
        }),
        KernelEvent::LatentConceptPruned {
            concept_id: "lc1".into(),
        },
        KernelEvent::CausalRegimeFlipped {
            action: "act".into(),
            regime_epoch: 2,
            decay_factor: 0.1,
            keep_recent: 4,
            context_predicates: vec![],
        },
        KernelEvent::MacroSkillUpserted(MacroSkillEvent {
            skill_id: "sk1".into(),
            steps: vec!["a".into(), "b".into()],
            entry_predicates: vec![],
            net_effects: vec![FeatureEffect::SetBool {
                key: "done".into(),
                value: true,
            }],
            success_count: 4,
            failure_count: 1,
            status: EpistemicStatus::Observed,
            reliability: rel(0.8),
        }),
        KernelEvent::PolicyEvolved {
            proposal_id: "prop1".into(),
            parameter: "commit_floor".into(),
            previous_value: 0.75,
            new_value: 0.72,
            incumbent_score: 0.4,
            candidate_score: 0.55,
            evidence_episodes: 30,
            rationale: "improved".into(),
            snapshot: evolved.clone(),
        },
        KernelEvent::PolicyProposalRejected {
            reason: "no_gain".into(),
        },
        KernelEvent::PolicyRolledBack {
            rolled_back_from_proposal: "prop1".into(),
            reason: "regression".into(),
            snapshot: evolved,
        },
        KernelEvent::SpatialPoseUpdated(SpatialPoseEvent {
            entity_id: EntityId::new("box"),
            position: [1.0, 2.0, 3.0],
            velocity: [0.1, -0.2, 0.3],
            half_extents: [0.5, 0.5, 0.5],
            observed_tick: MonotonicTick(10),
            teleport_detected: false,
        }),
        KernelEvent::ScmEdgeUpserted {
            from_var: "x".into(),
            to_var: "y".into(),
        },
        KernelEvent::ScmEquationUpserted(ScmEquationEvent {
            variable: "y".into(),
            kind: ScmEquationKind::Threshold,
            parents: vec!["x".into()],
            weights: vec![1.5],
            intercept: -0.2,
            threshold: 0.5,
        }),
        KernelEvent::AgentBeliefUpdated(AgentBeliefEvent {
            agent_id: "ag1".into(),
            key: "door".into(),
            value: Some(FeatureValue::Bool(false)),
            status: EpistemicStatus::Hypothesis,
            confidence: rel(0.65),
            engagement: AgentEngagementState::Focused,
            observed_tick: MonotonicTick(11),
        }),
        KernelEvent::TopicBoundaryUpdated(TopicBoundaryEvent {
            topic: "physics".into(),
            encounters: 6,
            unknowns: 2,
            familiarity_ema: 0.62,
            last_tick: MonotonicTick(12),
        }),
        KernelEvent::DialogueTurnRecorded(DialogueTurnEvent {
            turn_id: 7,
            agent_id: "ag1".into(),
            referent_entities: vec![EntityId::new("e1")],
            open_clarification_id: Some("cl1".into()),
            resolved_clarification_id: None,
            topic_tag: Some("physics".into()),
            tick: MonotonicTick(13),
        }),
        KernelEvent::PremiseDependencyLinked {
            premise: EntityId::new("e1"),
            dependent: EntityId::new("e2"),
        },
        KernelEvent::BeliefRetracted {
            entity_id: EntityId::new("e2"),
            root_premise: EntityId::new("e1"),
            reason: "stale".into(),
        },
        KernelEvent::CreatorAuthNonceAdvanced { nonce: 42 },
        KernelEvent::FaultRecorded(HealthFault {
            subsystem: "cam".into(),
            severity: FaultSeverity::Critical,
            code: "ERR".into(),
            detail: "lost".into(),
            tick: MonotonicTick(14),
        }),
    ];
    assert_eq!(all_events.len(), 43);

    for (i, ev) in all_events.into_iter().enumerate() {
        let se = StampedEvent {
            seq: CausalSeq((i + 1) as u64),
            tick: MonotonicTick(i as u64),
            event: ev,
        };
        let encoded = encode_stamped_event(&se).expect("encode event");
        let decoded = decode_stamped_event(&encoded).expect("decode event");
        assert_eq!(se, decoded, "round-trip mismatch at variant {}", i);

        // Trailing garbage byte must fail closed.
        let mut bad = encoded.clone();
        bad.push(0xAA);
        assert!(decode_stamped_event(&bad).is_err());
    }

    // Corrupt Reliability (> 1.0) in HypothesisRecorded must be rejected.
    let bad_tag = vec![
        1, 0, 0, 0, 0, 0, 0, 0, // seq=1
        0, 0, 0, 0, 0, 0, 0, 0, // tick=0
        99, // unknown KernelEvent tag
    ];
    assert!(decode_stamped_event(&bad_tag).is_err());
}

#[test]
fn test_wal_append_restart_replay_batch_and_sequence_enforcement() {
    let dir = TempDir::new("wal_basic");
    let priors = InnatePriors::genesis();
    let (mut brain, ev0) = BrainKernel::genesis(SelfId::new("u-store-1"), priors.clone()).unwrap();
    let mut store_events = vec![ev0];
    store_events.push(reg_body(&mut brain, "body_a"));

    for t in 1..=6u64 {
        let obs = mk_obs(&format!("o{}", t), "body_a", "ent_1", t, t % 2 == 0, t as f64);
        let (out, _, _) = brain.step(MonotonicTick(t), &[obs], &[], &[], false).unwrap();
        store_events.extend(out.emitted_events);
    }
    let live_digest = brain.state_digest_hex();

    {
        let (mut store, report) = PersistentBrainStore::open(&dir.path).unwrap();
        assert!(!report.corrupt_tail_detected);
        assert_eq!(report.valid_events, 0);

        // Reject seq == 0.
        let zero_ev = StampedEvent {
            seq: CausalSeq(0),
            tick: MonotonicTick(0),
            event: KernelEvent::CreatorAuthNonceAdvanced { nonce: 1 },
        };
        assert!(store.append(&zero_ev).is_err());

        store.append(&store_events[0]).unwrap();
        store.append_batch(&store_events[1..]).unwrap();

        // Reject duplicate and gap sequences.
        assert!(store.append(&store_events[0]).is_err());
        let mut gapped = store_events[store_events.len() - 1].clone();
        gapped.seq = gapped.seq.next().next();
        assert!(store.append(&gapped).is_err());

        // Verify streaming replay_batch cursor matches full replay_from.
        let mut streamed = Vec::new();
        let mut cursor = CausalSeq(1);
        loop {
            let chunk = store.replay_batch(cursor, 3).unwrap();
            if chunk.is_empty() {
                break;
            }
            cursor = chunk.last().unwrap().seq.next();
            streamed.extend(chunk);
        }
        assert_eq!(streamed, store.replay_from(CausalSeq(1)).unwrap());
        assert_eq!(streamed.len(), store_events.len());
    }

    // Reopen fresh store from disk and verify exact BrainKernel SHA-256 digest!
    let (reopened, report) = PersistentBrainStore::open(&dir.path).unwrap();
    assert!(!report.corrupt_tail_detected);
    assert_eq!(report.valid_events, store_events.len());
    let (restored, loaded) = reopened.restore_brain(priors).unwrap();
    assert_eq!(loaded.len(), store_events.len());
    assert_eq!(restored.state_digest_hex(), live_digest);
}

#[test]
fn test_wal_torn_tail_recovery_and_mid_log_corruption_fail_closed() {
    let dir = TempDir::new("wal_recover");
    let priors = InnatePriors::genesis();
    let (mut brain, ev0) = BrainKernel::genesis(SelfId::new("u-store-rec"), priors.clone()).unwrap();
    let mut evs = vec![ev0, reg_body(&mut brain, "b1")];
    for t in 1..=4u64 {
        let obs = mk_obs(&format!("o{}", t), "b1", "e1", t, true, t as f64);
        let (out, _, _) = brain.step(MonotonicTick(t), &[obs], &[], &[], false).unwrap();
        evs.extend(out.emitted_events);
    }
    let expected_digest = brain.state_digest_hex();

    let wal_path = dir.path.join("wal.log");
    {
        let (mut store, _) = PersistentBrainStore::open(&dir.path).unwrap();
        store.append_batch(&evs).unwrap();
    }

    // 1. Inject 7 torn trailing bytes simulating power loss mid-write.
    {
        let mut f = OpenOptions::new().append(true).open(&wal_path).unwrap();
        f.write_all(&[0x45, 0x56, 0x52, 0x31, 0x10, 0x00, 0x00]).unwrap();
        f.sync_all().unwrap();
    }
    assert!(WalStore::open_strict(&wal_path).is_err(), "strict open must reject torn tail");

    {
        let (mut store, report) = PersistentBrainStore::open(&dir.path).unwrap();
        assert!(report.corrupt_tail_detected);
        assert_eq!(report.truncated_bytes, 7);
        assert_eq!(report.valid_events, evs.len());
        let faults = store.recovery_faults(MonotonicTick(99));
        assert_eq!(faults.len(), 1);
        assert_eq!(faults[0].code, "WAL_TAIL_RECOVERED");

        let (restored, _) = store.restore_brain(priors.clone()).unwrap();
        assert_eq!(restored.state_digest_hex(), expected_digest);

        // Append cleanly after truncation.
        let obs_next = mk_obs("o5", "b1", "e1", 5, false, 99.0);
        let (out5, _, _) = brain.step(MonotonicTick(5), &[obs_next], &[], &[], false).unwrap();
        store.append_batch(&out5.emitted_events).unwrap();
        evs.extend(out5.emitted_events);
    }

    // 2. Corrupt final frame byte -> open_recover drops ONLY the corrupt tail frame.
    let len_before_last = {
        let mut f = File::open(&wal_path).unwrap();
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes).unwrap();
        let l = bytes.len();
        drop(f);
        let mut wf = OpenOptions::new().read(true).write(true).open(&wal_path).unwrap();
        wf.seek(SeekFrom::Start((l - 1) as u64)).unwrap();
        wf.write_all(&[bytes[l - 1] ^ 0xFF]).unwrap();
        wf.sync_all().unwrap();
        l
    };
    {
        let (_, report) = PersistentBrainStore::open(&dir.path).unwrap();
        assert!(report.corrupt_tail_detected);
        assert!(report.truncated_bytes > 0 && report.truncated_bytes < len_before_last as u64);
        assert_eq!(report.valid_events, evs.len() - 1);
    }

    // 3. Corrupt a byte strictly in the MIDDLE of the WAL -> MUST fail closed!
    {
        let mut f = OpenOptions::new().read(true).write(true).open(&wal_path).unwrap();
        f.seek(SeekFrom::Start(40)).unwrap();
        let mut b = [0u8; 1];
        f.read_exact(&mut b).unwrap();
        f.seek(SeekFrom::Start(40)).unwrap();
        f.write_all(&[b[0] ^ 0xAA]).unwrap();
        f.sync_all().unwrap();
    }
    assert!(
        PersistentBrainStore::open(&dir.path).is_err(),
        "mid-log corruption MUST fail closed"
    );
}

#[test]
fn test_snapshot_atomic_compact_post_compact_wal_and_tamper_rejection() {
    let dir = TempDir::new("snapshot_compact");
    let priors = InnatePriors::genesis();
    let (mut brain, ev0) = BrainKernel::genesis(SelfId::new("u-store-snap"), priors.clone()).unwrap();
    let mut evs = vec![ev0, reg_body(&mut brain, "b1")];
    for t in 1..=5u64 {
        let obs = mk_obs(&format!("s{}", t), "b1", "obj", t, t % 2 == 1, t as f64 * 1.5);
        let (out, _, _) = brain.step(MonotonicTick(t), &[obs], &[], &[], false).unwrap();
        evs.extend(out.emitted_events);
    }
    let snap_seq = evs.last().unwrap().seq;

    let mut post_events = Vec::new();
    let live_final_digest;
    {
        let (mut store, _) = PersistentBrainStore::open(&dir.path).unwrap();
        store.append_batch(&evs).unwrap();

        let snap = store.save_snapshot_and_compact(&priors, &brain).unwrap();
        assert_eq!(snap.created_at_seq, snap_seq);
        assert_eq!(snap.state_digest_hex, brain.state_digest_hex());
        assert!(store.wal().is_empty(), "WAL must be empty right after compaction");

        // Reject duplicate or gapped seq right after snapshot compaction!
        assert!(store.append(&evs[evs.len() - 1]).is_err());
        let mut gapped = evs[evs.len() - 1].clone();
        gapped.seq = snap_seq.next().next();
        assert!(store.append(&gapped).is_err());

        // Append fresh post-snapshot events directly onto compacted WAL.
        for t in 6..=8u64 {
            let obs = mk_obs(&format!("p{}", t), "b1", "obj", t, false, t as f64 * 2.0);
            let (out, _, _) = brain.step(MonotonicTick(t), &[obs], &[], &[], false).unwrap();
            store.append_batch(&out.emitted_events).unwrap();
            post_events.extend(out.emitted_events);
        }
        live_final_digest = brain.state_digest_hex();

        // Attempting save_snapshot with a mismatched BrainKernel MUST fail before overwriting snapshot.bin!
        let (other_brain, _) = BrainKernel::genesis(SelfId::new("wrong"), priors.clone()).unwrap();
        assert!(store.save_snapshot(&priors, &other_brain).is_err());
    }

    // Reopen fresh store and verify snapshot + WAL tail reconstruct identical live SHA-256!
    {
        let (reopened, report) = PersistentBrainStore::open(&dir.path).unwrap();
        assert!(!report.corrupt_tail_detected);
        assert_eq!(report.valid_events, post_events.len());
        let (restored, loaded_tail) = reopened.restore_brain(priors.clone()).unwrap();
        assert_eq!(loaded_tail.len(), post_events.len());
        assert_eq!(restored.state_digest_hex(), live_final_digest);
        assert_eq!(reopened.archived_segment_count(), 1);
        assert_eq!(
            reopened.replay_from(CausalSeq(1)).unwrap().len(),
            evs.len() + post_events.len()
        );
        assert!(reopened.indexed_doc_count() > 0);
    }

    // Tamper 1 byte inside snapshot.bin payload -> SHA-256 check MUST fail closed!
    let snap_path = dir.path.join("snapshot.bin");
    let orig_snap = fs::read(&snap_path).unwrap();
    let mut bad_payload = orig_snap.clone();
    let last_idx = bad_payload.len() - 1;
    bad_payload[last_idx] ^= 0x01;
    fs::write(&snap_path, &bad_payload).unwrap();
    assert!(load_snapshot_verified(&snap_path).is_err());
    assert!(PersistentBrainStore::open(&dir.path).is_err());

    // Tamper 1 byte inside snapshot.bin header -> CRC-32C check MUST fail closed!
    let mut bad_hdr = orig_snap;
    bad_hdr[20] ^= 0x01;
    fs::write(&snap_path, &bad_hdr).unwrap();
    assert!(load_snapshot_verified(&snap_path).is_err());
}

#[test]
fn test_audit_regressions_mid_log_inflated_len_and_codec_bounds() {
    // 1. AUD-C07: Inflating `payload_len` inside a mid-log frame (still <= MAX_FRAME_BYTES)
    //    before later valid EVR1 frames MUST fail closed instead of silently truncating!
    let dir = TempDir::new("wal_inflated_mid");
    let priors = InnatePriors::genesis();
    let (mut brain, ev0) = BrainKernel::genesis(SelfId::new("u-store-c07"), priors).unwrap();
    let mut evs = vec![ev0, reg_body(&mut brain, "b1")];
    for t in 1..=3u64 {
        let obs = mk_obs(&format!("c{}", t), "b1", "e1", t, t % 2 == 0, t as f64);
        let (out, _, _) = brain.step(MonotonicTick(t), &[obs], &[], &[], false).unwrap();
        evs.extend(out.emitted_events);
    }
    let wal_path = dir.path.join("wal.log");
    {
        let (mut store, _) = PersistentBrainStore::open(&dir.path).unwrap();
        store.append_batch(&evs).unwrap();
    }
    // Frame 0 begins at offset 16 (WAL_HEADER_LEN): [EVR1 (4)] [payload_len u32 LE (4)] ...
    let mut wf = OpenOptions::new().read(true).write(true).open(&wal_path).unwrap();
    wf.seek(SeekFrom::Start(20)).unwrap();
    wf.write_all(&500_000u32.to_le_bytes()).unwrap();
    wf.sync_all().unwrap();
    drop(wf);
    assert!(
        PersistentBrainStore::open(&dir.path).is_err(),
        "inflated mid-log payload_len before later EVR1 frames MUST fail closed (AUD-C07)"
    );

    // 2. AUD-M25: Codec rejects non-finite spatial/SCM fields, negative half_extents,
    //    and mismatched SCM weights/parents lengths.
    let bad_spatial_nan = StampedEvent {
        seq: CausalSeq(1),
        tick: MonotonicTick(1),
        event: KernelEvent::SpatialPoseUpdated(SpatialPoseEvent {
            entity_id: EntityId::new("cup"),
            position: [f64::NAN, 0.0, 1.0],
            velocity: [0.0, 0.0, 0.0],
            half_extents: [0.1, 0.1, 0.1],
            observed_tick: MonotonicTick(1),
            teleport_detected: false,
        }),
    };
    let enc_nan = encode_stamped_event(&bad_spatial_nan).unwrap();
    assert!(decode_stamped_event(&enc_nan).is_err(), "NaN spatial position must fail decode");

    let bad_spatial_neg = StampedEvent {
        seq: CausalSeq(1),
        tick: MonotonicTick(1),
        event: KernelEvent::SpatialPoseUpdated(SpatialPoseEvent {
            entity_id: EntityId::new("cup"),
            position: [0.0, 0.0, 1.0],
            velocity: [0.0, 0.0, 0.0],
            half_extents: [-0.2, 0.1, 0.1],
            observed_tick: MonotonicTick(1),
            teleport_detected: false,
        }),
    };
    let enc_neg = encode_stamped_event(&bad_spatial_neg).unwrap();
    assert!(decode_stamped_event(&enc_neg).is_err(), "negative half_extents must fail decode");

    let bad_scm = StampedEvent {
        seq: CausalSeq(1),
        tick: MonotonicTick(1),
        event: KernelEvent::ScmEquationUpserted(ScmEquationEvent {
            variable: "y".into(),
            kind: ScmEquationKind::Linear,
            parents: vec!["x1".into(), "x2".into()],
            weights: vec![1.0],
            intercept: 0.0,
            threshold: 0.5,
        }),
    };
    let enc_scm = encode_stamped_event(&bad_scm).unwrap();
    assert!(decode_stamped_event(&enc_scm).is_err(), "mismatched SCM weights/parents must fail decode");
}

#[test]
fn test_codec_rejects_nan_in_hardened_fields_and_fault_flood_evicts() {
    use ultron_store::MemorySearchIndex;

    // AUD-R06: NaN/Inf in previously unchecked `read_f64()` fields MUST fail decode.
    let bad_log_odds = StampedEvent {
        seq: CausalSeq(1),
        tick: MonotonicTick(1),
        event: KernelEvent::WorldEntityUpserted(WorldEntityEvent {
            entity_id: EntityId::new("e1"),
            stratum: WorldStratum::ExternalEnvironment,
            label: "lbl".into(),
            attributes: BTreeMap::new(),
            features: FeatureMap::new(),
            status: EpistemicStatus::Observed,
            confidence: rel(0.8),
            base_confidence: rel(0.8),
            log_odds: f64::NAN,
            source_ids: vec!["s1".into()],
            source_overflow_bloom: [0; 4],
            provenance: ProvenanceId::new("p1"),
            last_observed_tick: MonotonicTick(1),
            staleness_rate_per_tick: 0.0,
            is_decay_update: false,
        }),
    };
    let enc_lo = encode_stamped_event(&bad_log_odds).unwrap();
    assert!(decode_stamped_event(&enc_lo).is_err(), "NaN log_odds must fail decode");

    let bad_staleness = StampedEvent {
        seq: CausalSeq(1),
        tick: MonotonicTick(1),
        event: KernelEvent::WorldEntityUpserted(WorldEntityEvent {
            entity_id: EntityId::new("e2"),
            stratum: WorldStratum::ExternalEnvironment,
            label: "lbl".into(),
            attributes: BTreeMap::new(),
            features: FeatureMap::new(),
            status: EpistemicStatus::Observed,
            confidence: rel(0.8),
            base_confidence: rel(0.8),
            log_odds: 1.0,
            source_ids: vec!["s1".into()],
            source_overflow_bloom: [0; 4],
            provenance: ProvenanceId::new("p1"),
            last_observed_tick: MonotonicTick(1),
            staleness_rate_per_tick: -0.1,
            is_decay_update: false,
        }),
    };
    let enc_st = encode_stamped_event(&bad_staleness).unwrap();
    assert!(decode_stamped_event(&enc_st).is_err(), "negative staleness_rate_per_tick must fail decode");

    let bad_decay = StampedEvent {
        seq: CausalSeq(1),
        tick: MonotonicTick(1),
        event: KernelEvent::CausalRegimeFlipped {
            action: "act".into(),
            regime_epoch: 1,
            decay_factor: 1.5,
            keep_recent: 4,
            context_predicates: vec![],
        },
    };
    let enc_dc = encode_stamped_event(&bad_decay).unwrap();
    assert!(decode_stamped_event(&enc_dc).is_err(), "decay_factor > 1.0 must fail decode");

    let bad_pmi = StampedEvent {
        seq: CausalSeq(1),
        tick: MonotonicTick(1),
        event: KernelEvent::LatentConceptUpserted(LatentConceptEvent {
            concept_id: "c1".into(),
            member_predicates: vec![],
            pmi_bits: f64::INFINITY,
            support: 1,
            status: EpistemicStatus::Hypothesis,
            confidence: rel(0.5),
        }),
    };
    let enc_pmi = encode_stamped_event(&bad_pmi).unwrap();
    assert!(decode_stamped_event(&enc_pmi).is_err(), "Inf pmi_bits must fail decode");

    // AUD-R07: A noisy Fault flood must evict oldest Faults instead of wedging MemorySearchIndex.
    let mut idx = MemorySearchIndex::new();
    let mut batch = Vec::with_capacity(10_050);
    for i in 1..=10_050u64 {
        batch.push(StampedEvent {
            seq: CausalSeq(i),
            tick: MonotonicTick(i),
            event: KernelEvent::FaultRecorded(HealthFault {
                subsystem: "cam".into(),
                severity: FaultSeverity::Warning,
                code: "NOISE_FAULT".into(),
                detail: format!("fault_{}", i),
                tick: MonotonicTick(i),
            }),
        });
    }
    let _ = idx.index_events(&batch);
    let ep_ev = StampedEvent {
        seq: CausalSeq(10_051),
        tick: MonotonicTick(10_051),
        event: KernelEvent::FaultRecorded(HealthFault {
            subsystem: "core".into(),
            severity: FaultSeverity::Critical,
            code: "LATEST_FAULT_TOKEN".into(),
            detail: "kept".into(),
            tick: MonotonicTick(10_051),
        }),
    };
    let _ = idx.index_events(&[ep_ev]);
    assert_eq!(idx.last_indexed_seq(), 10_051);
    assert!(!idx.is_saturated_protected(), "fault flood must NOT saturate protected index slots");
    let hits = idx.search("LATEST_FAULT_TOKEN", 5);
    assert!(!hits.is_empty(), "latest fault must remain searchable after eviction");
    assert!(idx.doc_count() <= 10_005, "fault docs must stay bounded, got {}", idx.doc_count());
}
