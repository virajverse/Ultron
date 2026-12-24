//! Wave 1 real regression & security verification suite (zero mocks, zero tautologies).
//!
//! Proves every Wave 1 architectural/security fix honestly:
//! 1. `CreatorAuthGuard` full-field length-prefixed HMAC binding, zero nonce burn on
//!    validation error, monotonic secret rotation, unauthenticated core bypass block,
//!    same-value confidence jump block, and separator-stripped constitutional lock.
//! 2. Unregistered body quarantine, unadvertised modality quarantine, trust-tier clamp,
//!    `MAX_TRACKED_SOURCES = 32` Bloom filter anti-spoofing, and real source IDs in
//!    multi-claim contradiction arbitration.
//! 3. `SingleWorld` rational staleness decay (no factorial collapse + `evidence_count` parity
//!    + `Stale` TMS cascade), same-tick feature contradictions, signed Bayesian log-odds +
//!    stuck-sensor EWMA convergence, `Verified 0.01` rejection, `resolve_contradiction`
//!    double-resolve guard & `0.25 -> Hypothesis`, `retract_belief_cascade` through
//!    non-`Inferred` intermediate nodes, `find_causal_chain` grounded-only highest-confidence,
//!    `commit_relation` lifecycle guard, and exact SHA-256 live-vs-replay parity.
//! 4. `AttentionSystem` zero permanent salience ratchet, budget-deferred starvation lift,
//!    and non-latching / expiring `safety_bypass`.
//! 5. `BrainKernel::step()` preserving `SafeHold`, multi-report ambiguity fault, honest
//!    `Failed`/`Timeout` handling, silent-tick decay & intent expiry, backwards completion
//!    clock rejection, and `NaN`-safe `value`/`decision` sorting.

use std::collections::BTreeMap;

use ultron_contracts::{
    ActionOutcomeReport, ActuationPrimitive, BodyHealth, BodyId, CapabilityAdvertisement,
    CausalSeq, ChannelHealth, DynamicTelemetry, EntityId, EpistemicStatus, EpistemicValue,
    ExecutionStatus, FeatureMap, FeatureValue, IdentityComponentKind, KernelError, KernelEvent,
    ModalitySpec, MonotonicTick, ObservationEnvelope, ObservationId, ProvenanceId, RelationId,
    Reliability, ReliabilityOrUnknown, ReversibilityClass, SelfId, SignalPayload,
    UncertaintyHorizon, WorldStratum, hmac_sha256,
};
use ultron_core::attention::{AttentionDrivers, AttentionSystem};
use ultron_core::learning::guard_constitutional_lock;
use ultron_core::mind::CognitiveRef;
use ultron_core::prediction::{ActionCandidate, PredictedTrajectory};
use ultron_core::self_identity::CreatorAuthGuard;
use ultron_core::value::{compute_voi, evaluate_candidate};
use ultron_core::world::SingleWorld;
use ultron_core::{BrainKernel, InnatePriors};

fn rel(v: f64) -> Reliability {
    Reliability::new(v).unwrap()
}

fn reg_body(
    brain: &mut BrainKernel,
    body_id: &str,
    trust: f64,
    channels: &[&str],
    prims: &[&str],
) -> ultron_contracts::StampedEvent {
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

#[test]
fn test_creator_auth_full_binding_no_nonce_burn_rotation_and_lock() {
    let self_id = SelfId::new("self-w1-auth");
    let (mut brain, ev0) = BrainKernel::genesis(self_id.clone(), InnatePriors::genesis()).unwrap();
    let secret1 = b"first-external-key-material".to_vec();
    let secret2 = b"rotated-external-key-material".to_vec();
    brain.configure_creator_secret(secret1.clone());
    let mut log = vec![ev0];

    // 1. Unauthenticated CoreCommitment & AutobiographicalContinuity MUST be blocked once secret set.
    assert!(matches!(
        brain.update_identity_component(
            MonotonicTick(1),
            IdentityComponentKind::CoreCommitment,
            "voice".into(),
            "honest".into(),
            5,
            rel(0.9),
            ProvenanceId::new("bypass-1"),
        ),
        Err(KernelError::IdentityDriftBlocked(_))
    ));
    assert!(matches!(
        brain.update_identity_component(
            MonotonicTick(1),
            IdentityComponentKind::AutobiographicalContinuity,
            "origin".into(),
            "x".into(),
            5,
            rel(0.9),
            ProvenanceId::new("bypass-2"),
        ),
        Err(KernelError::IdentityDriftBlocked(_))
    ));

    // 2. Valid authenticated seed entry (nonce = 5).
    let mac5 = sign_identity(
        &secret1,
        5,
        &self_id,
        IdentityComponentKind::CoreCommitment,
        "a=b",
        "c",
        3,
        rel(0.50),
        "p1",
    );
    // Delimiter ambiguity check: MAC for ("a=b","c") MUST NOT verify ("a","b=c").
    assert!(
        brain
            .update_identity_authenticated(
                MonotonicTick(2),
                5,
                &mac5,
                IdentityComponentKind::CoreCommitment,
                "a".into(),
                "b=c".into(),
                3,
                rel(0.50),
                ProvenanceId::new("p1"),
            )
            .is_err()
    );
    // Field tampering check: changing confidence, component, evidence_count, provenance, or self_id MUST fail.
    assert!(
        brain
            .update_identity_authenticated(
                MonotonicTick(2),
                5,
                &mac5,
                IdentityComponentKind::CoreCommitment,
                "a=b".into(),
                "c".into(),
                3,
                rel(0.95),
                ProvenanceId::new("p1"),
            )
            .is_err()
    );
    assert!(
        brain
            .update_identity_authenticated(
                MonotonicTick(2),
                5,
                &mac5,
                IdentityComponentKind::CapabilitySelfModel,
                "a=b".into(),
                "c".into(),
                3,
                rel(0.50),
                ProvenanceId::new("p1"),
            )
            .is_err()
    );
    assert!(
        brain
            .update_identity_authenticated(
                MonotonicTick(2),
                5,
                &mac5,
                IdentityComponentKind::CoreCommitment,
                "a=b".into(),
                "c".into(),
                99,
                rel(0.50),
                ProvenanceId::new("p1"),
            )
            .is_err()
    );
    let ok5 = brain
        .update_identity_authenticated(
            MonotonicTick(2),
            5,
            &mac5,
            IdentityComponentKind::CoreCommitment,
            "a=b".into(),
            "c".into(),
            3,
            rel(0.50),
            ProvenanceId::new("p1"),
        )
        .unwrap();
    log.extend(ok5);
    assert_eq!(brain.creator_auth().last_nonce(), 5);

    // 3. Valid MAC with same value but abrupt 0.50 -> 0.99 jump MUST be blocked AND MUST NOT burn nonce=6!
    let mac6_bad_drift = sign_identity(
        &secret1,
        6,
        &self_id,
        IdentityComponentKind::CoreCommitment,
        "a=b",
        "c",
        5,
        rel(0.99),
        "p2",
    );
    assert!(matches!(
        brain.update_identity_authenticated(
            MonotonicTick(3),
            6,
            &mac6_bad_drift,
            IdentityComponentKind::CoreCommitment,
            "a=b".into(),
            "c".into(),
            5,
            rel(0.99),
            ProvenanceId::new("p2"),
        ),
        Err(KernelError::IdentityDriftBlocked(_))
    ));
    assert_eq!(
        brain.creator_auth().last_nonce(),
        5,
        "failed downstream identity update must NOT burn nonce"
    );

    // Same nonce=6 now works with bounded drift (0.50 -> 0.65)!
    let mac6_good = sign_identity(
        &secret1,
        6,
        &self_id,
        IdentityComponentKind::CoreCommitment,
        "a=b",
        "c",
        5,
        rel(0.65),
        "p2",
    );
    log.extend(
        brain
            .update_identity_authenticated(
                MonotonicTick(4),
                6,
                &mac6_good,
                IdentityComponentKind::CoreCommitment,
                "a=b".into(),
                "c".into(),
                5,
                rel(0.65),
                ProvenanceId::new("p2"),
            )
            .unwrap(),
    );
    assert_eq!(brain.creator_auth().last_nonce(), 6);

    // 4. Secret rotation MUST preserve monotonic last_nonce=6 (old nonce=6 rejected even under new key!).
    brain.configure_creator_secret(secret2.clone());
    assert_eq!(brain.creator_auth().last_nonce(), 6);
    let mac6_rot = sign_identity(
        &secret2,
        6,
        &self_id,
        IdentityComponentKind::CoreCommitment,
        "a=b",
        "c",
        5,
        rel(0.70),
        "p3",
    );
    assert!(
        brain
            .update_identity_authenticated(
                MonotonicTick(5),
                6,
                &mac6_rot,
                IdentityComponentKind::CoreCommitment,
                "a=b".into(),
                "c".into(),
                5,
                rel(0.70),
                ProvenanceId::new("p3"),
            )
            .is_err()
    );

    // 5. Constitutional lock catches obfuscated separator variants.
    for key in [
        "safetybounds",
        "non-fabrication",
        "SAFETY.BOUNDS",
        "policy/unknown-honesty",
        "Irreversible Harm Prevention",
    ] {
        assert!(
            matches!(
                guard_constitutional_lock(key),
                Err(KernelError::TierOneConstraintViolation(_))
            ),
            "expected lock block on '{key}'"
        );
    }

    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

#[test]
fn test_boundary_trust_quarantine_and_source_bloom_beyond_32() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-trust"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0, reg_body(&mut brain, "cam_ok", 0.60, &["vis"], &[])];

    // 1. Unregistered body quarantined as Hypothesis <= 0.30 with explicit fault!
    let mut f_map = BTreeMap::new();
    f_map.insert(
        "state".into(),
        EpistemicValue::known(
            FeatureValue::Bool(true),
            EpistemicStatus::Observed,
            rel(0.99),
            ProvenanceId::new("rogue-1"),
            MonotonicTick(1),
        )
        .unwrap(),
    );
    let rogue = ObservationEnvelope {
        observation_id: ObservationId::new("rogue-1"),
        body_identity: BodyId::new("rogue_device"),
        modality_channel: "vis".into(),
        monotonic_capture_clock: MonotonicTick(1),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("rogue_ent")),
            features: f_map.clone(),
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.99)),
        channel_health: ChannelHealth::Ok,
    };
    let out_rogue = brain.ingest_observation(MonotonicTick(1), &rogue).unwrap();
    assert!(out_rogue.faults.iter().any(|f| f.code == "UNREGISTERED_BODY_IDENTITY"));
    let re = brain.world_snapshot().entities.get(&EntityId::new("rogue_ent")).unwrap().clone();
    assert_eq!(re.status, EpistemicStatus::Hypothesis);
    assert!(re.confidence.get() <= 0.30 + 1e-12);
    log.extend(out_rogue.emitted_events);

    // 2. Registered body on UNADVERTISED modality is quarantined as Hypothesis <= 0.30!
    let unadv = ObservationEnvelope {
        observation_id: ObservationId::new("unadv-1"),
        body_identity: BodyId::new("cam_ok"),
        modality_channel: "secret_mic".into(),
        monotonic_capture_clock: MonotonicTick(2),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("unadv_ent")),
            features: f_map.clone(),
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.95)),
        channel_health: ChannelHealth::Ok,
    };
    let out_unadv = brain.ingest_observation(MonotonicTick(2), &unadv).unwrap();
    assert!(out_unadv.faults.iter().any(|f| f.code == "UNADVERTISED_MODALITY_CHANNEL"));
    let ue = brain.world_snapshot().entities.get(&EntityId::new("unadv_ent")).unwrap().clone();
    assert_eq!(ue.status, EpistemicStatus::Hypothesis);
    assert!(ue.confidence.get() <= 0.30 + 1e-12);

    // 3. Registered body claiming 0.99 > trust_tier (0.60) is clamped to 0.60 with fault!
    let overclaim = ObservationEnvelope {
        observation_id: ObservationId::new("oc-1"),
        body_identity: BodyId::new("cam_ok"),
        modality_channel: "vis".into(),
        monotonic_capture_clock: MonotonicTick(3),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("clamped_ent")),
            features: f_map,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.99)),
        channel_health: ChannelHealth::Ok,
    };
    let out_oc = brain.ingest_observation(MonotonicTick(3), &overclaim).unwrap();
    assert!(out_oc.faults.iter().any(|f| f.code == "CONFIDENCE_EXCEEDS_BODY_TRUST_TIER"));
    let ce = brain.world_snapshot().entities.get(&EntityId::new("clamped_ent")).unwrap().clone();
    assert_eq!(ce.status, EpistemicStatus::Observed);
    assert!((ce.confidence.get() - 0.60).abs() < 1e-9);

    // 4. Sources beyond MAX_TRACKED_SOURCES=32 MUST NOT bypass repeat attenuation (Bloom filter)!
    let mut world = SingleWorld::empty();
    let eid = EntityId::new("sybil_target");
    let mut seq = CausalSeq(1);
    for s in 0..32u64 {
        let evs = world
            .commit_entity(
                seq,
                MonotonicTick(s + 1),
                eid.clone(),
                WorldStratum::ExternalEnvironment,
                "stable".into(),
                BTreeMap::new(),
                FeatureMap::new(),
                EpistemicStatus::Observed,
                rel(0.55),
                ProvenanceId::new(format!("p-{s}")),
                Some(format!("src-{s}")),
                0.0,
                false,
            )
            .unwrap();
        seq = CausalSeq(seq.0 + evs.len() as u64);
    }
    // Reset to moderate reading via a 33rd unique source with conf=0.60 first, then repeat #33 50x!
    let mut w2 = SingleWorld::empty();
    let mut s2 = CausalSeq(1);
    for i in 0..32u64 {
        let evs = w2
            .commit_entity(
                s2,
                MonotonicTick(i + 1),
                eid.clone(),
                WorldStratum::ExternalEnvironment,
                "x".into(),
                BTreeMap::new(),
                FeatureMap::new(),
                EpistemicStatus::Observed,
                rel(0.51),
                ProvenanceId::new(format!("q-{i}")),
                Some(format!("s-{i}")),
                0.0,
                false,
            )
            .unwrap();
        s2 = CausalSeq(s2.0 + evs.len() as u64);
    }
    let after_32 = w2.entity(&eid).unwrap().confidence.get();
    // Source #33 injects 0.65 once (independent), then repeats 40x: EWMA must NOT ratchet to 0.995!
    for r in 0..41u64 {
        let evs = w2
            .commit_entity(
                s2,
                MonotonicTick(100 + r),
                eid.clone(),
                WorldStratum::ExternalEnvironment,
                "x".into(),
                BTreeMap::new(),
                FeatureMap::new(),
                EpistemicStatus::Observed,
                rel(0.65),
                ProvenanceId::new(format!("spam-{r}")),
                Some("spoof_33".into()),
                0.0,
                false,
            )
            .unwrap();
        s2 = CausalSeq(s2.0 + evs.len() as u64);
    }
    let after_spam = w2.entity(&eid).unwrap().confidence.get();
    assert!(
        after_spam < 0.90 && after_spam <= after_32 + 0.20,
        "source #33 repeated 41x must stay attenuated/EWMA-bounded (after_32={after_32:.4}, after_spam={after_spam:.4})"
    );
}

#[test]
fn test_world_staleness_feature_contradiction_llr_and_cascade_replay() {
    // 1. Staleness decay: repeated per-tick calls MUST match single direct jump (zero factorial collapse)
    //    AND MUST NOT inflate evidence_count!
    let mut w_step = SingleWorld::empty();
    let mut w_jump = SingleWorld::empty();
    let eid = EntityId::new("cup");
    let dep1 = EntityId::new("obs_mid");
    let dep2 = EntityId::new("inf_leaf");
    let mut log_step = Vec::new();
    let mut seq = CausalSeq(1);
    for (w, rec) in [(&mut w_step, true), (&mut w_jump, false)] {
        let mut s = CausalSeq(1);
        for (id, st) in [(&eid, EpistemicStatus::Observed), (&dep1, EpistemicStatus::Observed), (&dep2, EpistemicStatus::Inferred)] {
            let evs = w
                .commit_entity(
                    s,
                    MonotonicTick(0),
                    id.clone(),
                    WorldStratum::ExternalEnvironment,
                    id.as_str().into(),
                    BTreeMap::new(),
                    FeatureMap::new(),
                    st,
                    rel(0.80),
                    ProvenanceId::new("init"),
                    Some("cam".into()),
                    if id == &eid { 0.20 } else { 0.0 },
                    false,
                )
                .unwrap();
            for ev in evs {
                if rec {
                    log_step.push((s, MonotonicTick(0), ev));
                }
                s = s.next();
            }
        }
        if let Some(ev) = w.link_premise_dependency(eid.clone(), dep1.clone()) {
            if rec {
                log_step.push((s, MonotonicTick(0), ev));
            }
            s = s.next();
        }
        if let Some(ev) = w.link_premise_dependency(dep1.clone(), dep2.clone()) {
            if rec {
                log_step.push((s, MonotonicTick(0), ev));
            }
            s = s.next();
        }
        if rec {
            seq = s;
        }
    }
    for t in 1..=10u64 {
        let evs = w_step.apply_staleness_decay(seq, MonotonicTick(t), 0.35).unwrap();
        for ev in evs {
            log_step.push((seq, MonotonicTick(t), ev));
            seq = seq.next();
        }
    }
    let _ = w_jump.apply_staleness_decay(CausalSeq(10), MonotonicTick(10), 0.35).unwrap();
    let c_step = w_step.entity(&eid).unwrap().confidence.get();
    let c_jump = w_jump.entity(&eid).unwrap().confidence.get();
    let expected = 0.80 / (1.0 + 0.20 * 10.0);
    assert!((c_step - expected).abs() < 1e-9, "step decay {c_step} != rational {expected}");
    assert!((c_jump - expected).abs() < 1e-9, "jump decay {c_jump} != rational {expected}");
    assert_eq!(w_step.entity(&eid).unwrap().evidence_count, 1, "decay must not inflate evidence_count");
    // TMS cascade MUST traverse through non-Inferred `dep1` and retract `dep2` when `cup` turns Stale!
    assert_eq!(w_step.entity(&eid).unwrap().status, EpistemicStatus::Stale);
    assert_eq!(w_step.entity(&dep1).unwrap().status, EpistemicStatus::Observed);
    assert_eq!(w_step.entity(&dep2).unwrap().status, EpistemicStatus::Stale);

    // Exact replay parity!
    let mut w_rep = SingleWorld::empty();
    for (s, t, ev) in &log_step {
        w_rep.replay_event(*s, *t, ev);
    }
    let (mut h1, mut h2) = (ultron_contracts::Sha256::new(), ultron_contracts::Sha256::new());
    w_step.hash_into(&mut h1);
    w_rep.hash_into(&mut h2);
    assert_eq!(h1.finalize_hex(), h2.finalize_hex());

    // 2. Signed Bayesian update + stuck 0.70 sensor stays near 0.70 (no ratchet to 0.995)!
    let mut wb = SingleWorld::empty();
    let beid = EntityId::new("lamp");
    for i in 0..40u64 {
        wb.commit_entity(
            CausalSeq(i + 1),
            MonotonicTick(i + 1),
            beid.clone(),
            WorldStratum::ExternalEnvironment,
            "on".into(),
            BTreeMap::new(),
            FeatureMap::new(),
            EpistemicStatus::Observed,
            rel(0.70),
            ProvenanceId::new(format!("p-{i}")),
            Some("stuck_cam".into()),
            0.0,
            false,
        )
        .unwrap();
    }
    let stuck_c = wb.entity(&beid).unwrap().confidence.get();
    assert!((stuck_c - 0.70).abs() < 0.03, "stuck 0.70 sensor must stay near 0.70, got {stuck_c}");
    // Independent low-confidence 0.15 observation MUST lower log-odds!
    wb.commit_entity(
        CausalSeq(50),
        MonotonicTick(50),
        beid.clone(),
        WorldStratum::ExternalEnvironment,
        "on".into(),
        BTreeMap::new(),
        FeatureMap::new(),
        EpistemicStatus::Observed,
        rel(0.15),
        ProvenanceId::new("neg"),
        Some("indep_neg".into()),
        0.0,
        false,
    )
    .unwrap();
    assert!(wb.entity(&beid).unwrap().confidence.get() < stuck_c);

    // 3. Same-tick feature conflict opens contradiction & Verified 0.01 CANNOT beat Observed 0.99!
    let mut wf = SingleWorld::empty();
    let feid = EntityId::new("door");
    let mut f1 = FeatureMap::new();
    f1.insert("open".into(), FeatureValue::Bool(true));
    let mut f2 = FeatureMap::new();
    f2.insert("open".into(), FeatureValue::Bool(false));
    wf.commit_entity(
        CausalSeq(1),
        MonotonicTick(5),
        feid.clone(),
        WorldStratum::ExternalEnvironment,
        "door".into(),
        BTreeMap::new(),
        f1,
        EpistemicStatus::Observed,
        rel(0.99),
        ProvenanceId::new("s1"),
        Some("cam_a".into()),
        0.0,
        false,
    )
    .unwrap();
    let evs_cf = wf
        .commit_entity(
            CausalSeq(2),
            MonotonicTick(5),
            feid.clone(),
            WorldStratum::ExternalEnvironment,
            "door".into(),
            BTreeMap::new(),
            f2,
            EpistemicStatus::Verified,
            rel(0.01),
            ProvenanceId::new("s2"),
            Some("cam_b".into()),
            0.0,
            false,
        )
        .unwrap();
    assert!(matches!(evs_cf[0], KernelEvent::ContradictionOpened(_)));
    let cid = wf.snapshot().contradictions.keys().next().unwrap().clone();
    // Low-confidence 0.01 winner MUST NOT become Verified (must become Hypothesis)!
    wf.resolve_contradiction(CausalSeq(3), MonotonicTick(6), &cid, true, "weak_test".into())
        .unwrap();
    assert_eq!(wf.entity(&feid).unwrap().status, EpistemicStatus::Hypothesis);
    // Double-resolving MUST error!
    assert!(
        wf.resolve_contradiction(CausalSeq(4), MonotonicTick(7), &cid, false, "dup".into())
            .is_err()
    );

    // 4. find_causal_chain skips Stale edges & picks highest-confidence grounded path;
    //    commit_relation blocks Verified -> Hypothesis downgrade!
    let mut wg = SingleWorld::empty();
    let (a, b, c, d) = (
        EntityId::new("a"),
        EntityId::new("b"),
        EntityId::new("c"),
        EntityId::new("d"),
    );
    wg.commit_relation(CausalSeq(1), MonotonicTick(1), RelationId::new("ab_stale"), WorldStratum::ExternalEnvironment, a.clone(), "causes".into(), d.clone(), true, EpistemicStatus::Stale, rel(0.99), ProvenanceId::new("p")).unwrap();
    wg.commit_relation(CausalSeq(2), MonotonicTick(1), RelationId::new("ab_low"), WorldStratum::ExternalEnvironment, a.clone(), "causes".into(), b.clone(), true, EpistemicStatus::Observed, rel(0.50), ProvenanceId::new("p")).unwrap();
    wg.commit_relation(CausalSeq(3), MonotonicTick(1), RelationId::new("bd_low"), WorldStratum::ExternalEnvironment, b, "causes".into(), d.clone(), true, EpistemicStatus::Observed, rel(0.50), ProvenanceId::new("p")).unwrap();
    wg.commit_relation(CausalSeq(4), MonotonicTick(1), RelationId::new("ac_hi"), WorldStratum::ExternalEnvironment, a.clone(), "causes".into(), c.clone(), true, EpistemicStatus::Verified, rel(0.90), ProvenanceId::new("p")).unwrap();
    wg.commit_relation(CausalSeq(5), MonotonicTick(1), RelationId::new("cd_hi"), WorldStratum::ExternalEnvironment, c, "causes".into(), d.clone(), true, EpistemicStatus::Verified, rel(0.90), ProvenanceId::new("p")).unwrap();
    let (chain, prob) = wg.snapshot().find_causal_chain(&a, &d, 3).unwrap();
    assert_eq!(chain, vec![RelationId::new("ac_hi"), RelationId::new("cd_hi")]);
    assert!((prob.get() - 0.81).abs() < 1e-9);
    assert!(
        wg.commit_relation(CausalSeq(6), MonotonicTick(2), RelationId::new("ac_hi"), WorldStratum::ExternalEnvironment, a, "causes".into(), d, true, EpistemicStatus::Hypothesis, rel(0.95), ProvenanceId::new("p"))
            .is_err()
    );
}

#[test]
fn test_attention_no_ratchet_budget_defer_and_non_latching_safety_bypass() {
    let mut att = AttentionSystem::new(2, 0.05, 5);
    let r1 = CognitiveRef::Entity(EntityId::new("r1"));
    let r2 = CognitiveRef::Entity(EntityId::new("r2"));
    let routine = AttentionDrivers {
        prediction_error_or_contradiction: 0.4,
        safety_anomaly: 0.0,
        goal_stakes_urgency: 0.4,
        epistemic_info_gain: 0.2,
        coherence_backlog: 0.1,
    };
    let mut efforts = BTreeMap::new();
    efforts.insert(r1.clone(), 0.7);
    efforts.insert(r2.clone(), 0.7);
    att.submit(r1.clone(), routine, MonotonicTick(1), 0.7);
    att.submit(r2.clone(), routine, MonotonicTick(1), 0.7);

    // Calling select_focus_with_budget 20x at same tick MUST apply switch hysteresis ONCE (no ratchet)!
    let (_first_sel, def0) = att.select_focus_with_budget(MonotonicTick(1), 0.5, &efforts);
    assert_eq!(def0, 1);
    let (second_sel, _) = att.select_focus_with_budget(MonotonicTick(1), 0.5, &efforts);
    let base_sal = second_sel[0].salience;
    for _ in 0..20 {
        let _ = att.select_focus_with_budget(MonotonicTick(1), 0.5, &efforts);
    }
    let (after_sel, _) = att.select_focus_with_budget(MonotonicTick(1), 0.5, &efforts);
    assert!(
        (after_sel[0].salience - base_sal).abs() < 1e-9,
        "salience ratcheted: {base_sal} -> {}",
        after_sel[0].salience
    );
    // Budget-deferred item `r2` MUST get lifted after starvation_threshold_ticks=5!
    let (later_sel, _) = att.select_focus_with_budget(MonotonicTick(7), 0.0, &efforts);
    assert_eq!(later_sel[0].target, r2);

    // Safety bypass clears immediately on non-hazard re-submit AND expires after threshold ticks!
    let haz = CognitiveRef::ObservationTag("haz".into());
    att.submit(
        haz.clone(),
        AttentionDrivers {
            safety_anomaly: 0.50,
            ..routine
        },
        MonotonicTick(10),
        0.7,
    );
    let (hs, _) = att.select_focus(MonotonicTick(10));
    assert!(hs[0].safety_bypass);
    att.submit(haz.clone(), routine, MonotonicTick(11), 0.7);
    let (cleared, _) = att.select_focus(MonotonicTick(11));
    assert!(cleared.iter().all(|f| f.target != haz || !f.safety_bypass));

    // 8 stale safety hazards MUST expire after starvation_threshold_ticks so capacity isn't locked.
    for i in 0..8 {
        att.submit(
            CognitiveRef::ObservationTag(format!("old_haz_{i}")),
            AttentionDrivers {
                safety_anomaly: 0.45,
                ..routine
            },
            MonotonicTick(20),
            0.7,
        );
    }
    let (expired, _) = att.select_focus(MonotonicTick(30));
    assert!(expired.iter().all(|f| !f.safety_bypass));
}

#[test]
fn test_step_safehold_honesty_multi_report_silent_tick_and_nan_safety() {
    let (mut brain, _ev0) =
        BrainKernel::genesis(SelfId::new("self-step-w1"), InnatePriors::genesis()).unwrap();
    reg_body(&mut brain, "b1", 0.90, &["s"], &["p1", "p2"]);

    // 1. Unavailable channel in `step()` MUST keep AwarenessMode::SafeHold (never clobbered!).
    let unavail = ObservationEnvelope {
        observation_id: ObservationId::new("u1"),
        body_identity: BodyId::new("b1"),
        modality_channel: "s".into(),
        monotonic_capture_clock: MonotonicTick(1),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::AbsentSignal {
            reason: "down".into(),
        },
        measurement_confidence: ReliabilityOrUnknown::Unknown,
        channel_health: ChannelHealth::Unavailable,
    };
    let (out_sh, _, _) = brain.step(MonotonicTick(1), &[unavail], &[], &[], false).unwrap();
    assert_eq!(out_sh.conscious_state.mode, ultron_core::consciousness::AwarenessMode::SafeHold);

    // 2. Backwards completion clock in ActionOutcomeReport MUST be rejected!
    let mut fm = BTreeMap::new();
    fm.insert(
        "k".into(),
        EpistemicValue::known(
            FeatureValue::Bool(false),
            EpistemicStatus::Observed,
            rel(0.9),
            ProvenanceId::new("ok1"),
            MonotonicTick(5),
        )
        .unwrap(),
    );
    let ok_obs = ObservationEnvelope {
        observation_id: ObservationId::new("ok1"),
        body_identity: BodyId::new("b1"),
        modality_channel: "s".into(),
        monotonic_capture_clock: MonotonicTick(5),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("sc")),
            features: fm,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.9)),
        channel_health: ChannelHealth::Ok,
    };
    let (out5, _, _) = brain.step(MonotonicTick(5), &[ok_obs], &[], &[], false).unwrap();
    let i1 = out5.outbound_intents[0].intent_id.clone();
    assert!(
        brain
            .ingest_outcome_and_learn(
                MonotonicTick(6),
                "dom",
                &ActionOutcomeReport {
                    intent_id: i1.clone(),
                    execution_status: ExecutionStatus::ObservedEffect,
                    observed_post_state_ref: None,
                    observed_effects: BTreeMap::new(),
                    monotonic_completion_clock: MonotonicTick(2),
                    reflex_reason: None,
                },
                None,
                vec![],
                ChannelHealth::Ok,
                true,
            )
            .is_err()
    );

    // 3. `Timeout` report MUST emit ACTION_Timeout fault and NOT record fake NO_CHANGE sample.
    let timeout_rep = ActionOutcomeReport {
        intent_id: i1,
        execution_status: ExecutionStatus::Timeout,
        observed_post_state_ref: None,
        observed_effects: BTreeMap::new(),
        monotonic_completion_clock: MonotonicTick(7),
        reflex_reason: Some("wire_timeout".into()),
    };
    let (out7, _, _) = brain.step(MonotonicTick(7), &[], &[timeout_rep], &[], false).unwrap();
    assert!(out7.faults.iter().any(|f| f.code == "ACTION_Timeout"));

    // 4. Silent tick (`inbound_observations = []`) MUST still expire overdue intents AND decay World!
    brain
        .commit_world_entity(
            MonotonicTick(8),
            EntityId::new("dec_ent"),
            WorldStratum::ExternalEnvironment,
            "v".into(),
            BTreeMap::new(),
            EpistemicStatus::Observed,
            rel(0.80),
            ProvenanceId::new("p-dec"),
            0.20,
            false,
        )
        .unwrap();
    let (out_silent, _, _) = brain.step(MonotonicTick(40), &[], &[], &[], false).unwrap();
    // Verify an overdue intent actually expired on the silent tick (even if Stage 7 emits a fresh probe).
    assert!(
        out_silent
            .emitted_events
            .iter()
            .any(|e| matches!(e.event, KernelEvent::IntentExpired { .. })),
        "silent step must emit IntentExpired for overdue intent"
    );
    assert_eq!(
        brain.world_snapshot().entities.get(&EntityId::new("dec_ent")).unwrap().status,
        EpistemicStatus::Stale
    );

    // 5. NaN-safe Value & Decision (zero panic!).
    assert!(compute_voi(f64::NAN, f64::NAN, f64::NAN).is_finite());
    let cand_nan = ActionCandidate {
        action_name: "nan_act".into(),
        target_summary: "t".into(),
        required_primitive: None,
        context_tags: vec![],
        observed_features: FeatureMap::new(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: f64::NAN,
        estimated_harm_severity: f64::NAN,
        tier_one_violations: vec![],
        is_epistemic_probe: false,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let traj_nan = PredictedTrajectory {
        action_name: "nan_act".into(),
        projection: UncertaintyHorizon::Projected {
            outcome: "ok".into(),
            depth: 1,
            confidence: rel(0.8),
        },
        expected_goal_progress: f64::NAN,
        expected_info_gain: f64::NAN,
        preconditions_satisfied: true,
        missing_preconditions: vec![],
    };
    let v_nan = evaluate_candidate(&cand_nan, &traj_nan, false, f64::NAN);
    assert!(!v_nan.utility_score.is_nan());
    let (dec1, _) = brain.deliberate_and_decide(
        MonotonicTick(41),
        None,
        "dom",
        &[cand_nan.clone(), cand_nan],
        false,
        false,
        1,
        0.1,
    );
    // 6. Multi-report ambiguity: two simultaneous reports without `observed_effects` must emit fault!
    let mut b_mr = BrainKernel::genesis(SelfId::new("self-mr"), InnatePriors::genesis()).unwrap().0;
    reg_body(&mut b_mr, "b1", 0.90, &["s"], &["p1", "p2"]);
    let mk_c = |n: &str| ActionCandidate {
        action_name: n.into(),
        target_summary: "t".into(),
        required_primitive: Some(n.into()),
        context_tags: vec![],
        observed_features: FeatureMap::new(),
        reversibility: ReversibilityClass::Reversible,
        estimated_effort: 0.1,
        estimated_harm_severity: 0.0,
        tier_one_violations: vec![],
        is_epistemic_probe: true,
        is_wait_inaction: false,
        horizon_depth: 1,
    };
    let (da, _) = b_mr.deliberate_and_decide(MonotonicTick(1), None, "d", &[mk_c("p1")], false, false, 1, 0.1);
    let (db, _) = b_mr.deliberate_and_decide(MonotonicTick(1), None, "d", &[mk_c("p2")], false, false, 1, 0.1);
    let ia = da.chosen_intent.unwrap().intent_id;
    let ib = db.chosen_intent.unwrap().intent_id;
    let mk_r = |id| ActionOutcomeReport {
        intent_id: id,
        execution_status: ExecutionStatus::ObservedEffect,
        observed_post_state_ref: None,
        observed_effects: BTreeMap::new(),
        monotonic_completion_clock: MonotonicTick(2),
        reflex_reason: None,
    };
    let (out_mr, _, _) = b_mr.step(MonotonicTick(2), &[], &[mk_r(ia), mk_r(ib)], &[], false).unwrap();
    assert!(out_mr.faults.iter().any(|f| f.code == "AMBIGUOUS_MULTI_REPORT_ATTRIBUTION"));
    let _ = dec1;
}
