//! Adversarial Long-Term Memory (LTM), Consolidation & Event-Sourced Replay Stress Suite.
//!
//! Tests real subsystems without mocks or shortcuts:
//! 1. Unbiased episodic retrieval across multiple compression rounds with custom `max_keep_recent`.
//! 2. `SingleWorld` `superseded_archive` parity on stronger conflicting label overwrites + 512 cap.
//! 3. Auto-pruning stale latent concepts during `BrainKernel::run_consolidation_if_due` + replay.
//! 4. Consolidation promoting verified LTM episodes into `KnowledgeBase` while keeping failures.
//! 5. Macro-skill LTM reliability downgrade from `Verified -> Contradicted` + replay parity.
//! 6. 900-episode 100%-failure/`Unknown` flood staying strictly bounded + zero fake promotions.

use std::collections::BTreeMap;

use ultron_contracts::{
    EntityId, EpisodeId, EpisodeOutcomeKind, EpisodeRecordEvent, EpistemicStatus, FeatureEffect,
    FeatureMap, FeatureValue, KernelEvent, MonotonicTick, ProvenanceId, Reliability,
    ReliabilityOrUnknown, SelfId, WorldStratum,
};
use ultron_core::concepts::LatentConceptEngine;
use ultron_core::knowledge::KnowledgeBase;
use ultron_core::memory::EpisodicMemory;
use ultron_core::prediction::{MultiStepPlan, PlanStep};
use ultron_core::skills::MacroSkillLibrary;
use ultron_core::world::SingleWorld;
use ultron_core::{BrainKernel, InnatePriors};

fn rel(v: f64) -> Reliability {
    Reliability::new(v).unwrap()
}

fn make_ep(id: &str, action: &str, outcome: &str, ver: EpisodeOutcomeKind) -> EpisodeRecordEvent {
    EpisodeRecordEvent {
        episode_id: EpisodeId::new(id),
        context_entity_refs: vec![],
        active_goal_refs: vec![],
        prediction_summary: format!("pred_{}", outcome),
        predicted_confidence: ReliabilityOrUnknown::Calibrated(rel(0.8)),
        committed_action_summary: action.into(),
        rejected_alternatives: vec![],
        observed_outcome_summary: outcome.into(),
        verification: ver,
        error_magnitude: if ver == EpisodeOutcomeKind::VerifiedMatch {
            ReliabilityOrUnknown::Calibrated(rel(0.0))
        } else if ver == EpisodeOutcomeKind::Unknown {
            ReliabilityOrUnknown::Unknown
        } else {
            ReliabilityOrUnknown::Calibrated(rel(1.0))
        },
        attribution: None,
        epistemic_status: if ver == EpisodeOutcomeKind::Unknown {
            EpistemicStatus::Unknown
        } else {
            EpistemicStatus::Observed
        },
        provenance: ProvenanceId::new(id),
        linked_intent_id: None,
    }
}

#[test]
fn test_memory_unbiased_retrieval_after_multi_round_compression_custom_keep() {
    let mut mem_live = EpisodicMemory::new();
    let mut log: Vec<(MonotonicTick, KernelEvent)> = Vec::new();

    for i in 0..600u64 {
        let ver = if i % 20 == 0 {
            EpisodeOutcomeKind::Mismatch
        } else if i % 33 == 0 {
            EpisodeOutcomeKind::Unknown
        } else if i % 50 == 0 {
            EpisodeOutcomeKind::Partial
        } else {
            EpisodeOutcomeKind::VerifiedMatch
        };
        let ep = make_ep(&format!("ep-{}", i), "act_Valve", &format!("out_{}", i % 4), ver);
        let ev = mem_live.record(MonotonicTick(i), ep);
        log.push((MonotonicTick(i), ev));
        if (i + 1) % 100 == 0 {
            // Custom `max_keep_recent = 25` (NOT default 80!) must replay identically!
            if let Some(cev) = mem_live.compress_preserving_failures(
                format!("sum-{}", i),
                25,
                "custom_keep_round".into(),
            ) {
                log.push((MonotonicTick(i), cev));
            }
        }
    }

    assert!(mem_live.all().len() <= 256 + 25);
    assert!(mem_live.summaries().len() <= 64);

    // Unbiased case-insensitive retrieval must surface ALL 4 outcome kinds with zero duplicates!
    let hits = mem_live.retrieve_unbiased("act_valve");
    assert!(hits.iter().any(|e| e.record.verification == EpisodeOutcomeKind::VerifiedMatch));
    assert!(hits.iter().any(|e| e.record.verification == EpisodeOutcomeKind::Mismatch));
    assert!(hits.iter().any(|e| e.record.verification == EpisodeOutcomeKind::Partial));
    assert!(hits.iter().any(|e| e.record.verification == EpisodeOutcomeKind::Unknown));
    let mut seen_ids = std::collections::BTreeSet::new();
    for e in mem_live.all() {
        assert!(seen_ids.insert(e.record.episode_id.clone()), "duplicate episode id!");
    }
    // Every single one of the 25 most-recent episodes (ep-575..=ep-599) must survive intact!
    for i in 575..600u64 {
        let want = EpisodeId::new(format!("ep-{}", i));
        assert!(seen_ids.contains(&want), "recent episode {} lost during compression!", i);
    }

    let mut mem_rep = EpisodicMemory::new();
    for (t, ev) in &log {
        mem_rep.replay_event(*t, ev);
    }
    let mut h1 = ultron_contracts::Sha256::new();
    let mut h2 = ultron_contracts::Sha256::new();
    mem_live.hash_into(&mut h1);
    mem_rep.hash_into(&mut h2);
    assert_eq!(h1.finalize_hex(), h2.finalize_hex(), "custom max_keep_recent replay diverged!");
}

#[test]
fn test_world_archive_label_override_replay_and_cap_512() {
    let mut w_live = SingleWorld::empty();
    let mut log = Vec::new();
    let eid = EntityId::new("sensor_tag");

    let mut seq = ultron_contracts::CausalSeq(1);
    // 560 strictly stronger conflicting claims resolved explicitly exercise BOTH
    // contradiction preservation (`AUD-B03`) AND `superseded_archive` 512 cap + replay parity!
    for i in 0..560u64 {
        let conf = 0.50 + (i as f64) * 0.0008;
        let status = EpistemicStatus::Observed;
        let evs = w_live
            .commit_entity(
                seq,
                MonotonicTick(i + 1),
                eid.clone(),
                WorldStratum::ExternalEnvironment,
                format!("label_{}", i),
                BTreeMap::new(),
                FeatureMap::new(),
                status,
                rel(conf.min(0.99)),
                ProvenanceId::new(format!("p-{}", i)),
                Some(format!("src-{}", i)),
                0.0,
                false,
            )
            .unwrap();
        let mut ctr_id = None;
        for ev in evs {
            if let KernelEvent::ContradictionOpened(ref ce) = ev {
                ctr_id = Some(ce.contradiction_id.clone());
            }
            log.push((seq, MonotonicTick(i + 1), ev));
            seq = seq.next();
        }
        if let Some(cid) = ctr_id {
            let rev = w_live
                .resolve_contradiction(
                    seq,
                    MonotonicTick(i + 1),
                    &cid,
                    true,
                    "corroborated_override".into(),
                )
                .unwrap();
            log.push((seq, MonotonicTick(i + 1), rev));
            seq = seq.next();
        }
    }
    assert_eq!(w_live.superseded_archive().len(), 512);
    assert_eq!(w_live.superseded_archive().last().unwrap().1, "label_558");

    let mut w_rep = SingleWorld::empty();
    for (s, t, ev) in &log {
        w_rep.replay_event(*s, *t, ev);
    }
    let mut h1 = ultron_contracts::Sha256::new();
    let mut h2 = ultron_contracts::Sha256::new();
    w_live.hash_into(&mut h1);
    w_rep.hash_into(&mut h2);
    assert_eq!(h1.finalize_hex(), h2.finalize_hex(), "superseded_archive replay diverged!");
}

#[test]
fn test_stale_concept_pruning_event_sourced_and_auto_wired_in_consolidation() {
    // 1. Standalone engine event-sourced prune parity.
    let mut eng = LatentConceptEngine::new();
    let mut c_log = Vec::new();
    for i in 0..16u64 {
        let on = i % 2 == 0;
        let mut f = FeatureMap::new();
        f.insert("x".into(), FeatureValue::Bool(on));
        f.insert("y".into(), FeatureValue::Bool(on));
        c_log.extend(eng.observe(&f));
    }
    assert!(!eng.is_empty());
    // Break correlation so concept degrades to `Stale`.
    for i in 0..32u64 {
        let mut f = FeatureMap::new();
        f.insert("x".into(), FeatureValue::Bool(i % 2 == 0));
        f.insert("y".into(), FeatureValue::Bool((i / 2) % 2 == 0));
        c_log.extend(eng.observe(&f));
    }
    let prune_evs = eng.prune_stale_concepts();
    assert!(
        prune_evs
            .iter()
            .any(|e| matches!(e, KernelEvent::LatentConceptPruned { .. })),
        "expected LatentConceptPruned event"
    );
    c_log.extend(prune_evs);

    let mut eng_rep = LatentConceptEngine::new();
    for ev in &c_log {
        eng_rep.replay_event(ev);
    }
    let mut h1 = ultron_contracts::Sha256::new();
    let mut h2 = ultron_contracts::Sha256::new();
    eng.hash_into(&mut h1);
    eng_rep.hash_into(&mut h2);
    assert_eq!(h1.finalize_hex(), h2.finalize_hex(), "pruned concepts replay diverged!");

    // 2. End-to-end auto-pruning during `BrainKernel::run_consolidation_if_due(...)`.
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-prune-auto"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];
    let mut t = 1u64;
    for i in 0..16u64 {
        let on = i % 2 == 0;
        let mut f = FeatureMap::new();
        f.insert("x".into(), FeatureValue::Bool(on));
        f.insert("y".into(), FeatureValue::Bool(on));
        let (out, _, _) = brain
            .step(MonotonicTick(t), &[obs_feats(&format!("c1-{}", t), t, f)], &[], &[], false)
            .unwrap();
        log.extend(out.emitted_events);
        t += 1;
    }
    for i in 0..32u64 {
        let mut f = FeatureMap::new();
        f.insert("x".into(), FeatureValue::Bool(i % 2 == 0));
        f.insert("y".into(), FeatureValue::Bool((i / 2) % 2 == 0));
        let (out, _, _) = brain
            .step(MonotonicTick(t), &[obs_feats(&format!("c2-{}", t), t, f)], &[], &[], false)
            .unwrap();
        log.extend(out.emitted_events);
        t += 1;
    }
    let (rep, cons_evs) = brain.run_consolidation_if_due(MonotonicTick(t), 0.0);
    assert!(rep.triggered);
    log.extend(cons_evs);
    assert!(
        !brain.concepts().all().any(|c| c.status == EpistemicStatus::Stale),
        "consolidation must auto-prune Stale concepts!"
    );
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());
}

fn obs_feats(obs_id: &str, tick: u64, raw: FeatureMap) -> ultron_contracts::ObservationEnvelope {
    let mut features = BTreeMap::new();
    for (k, v) in raw {
        features.insert(
            k,
            ultron_contracts::EpistemicValue::known(
                v,
                EpistemicStatus::Observed,
                rel(0.9),
                ProvenanceId::new(obs_id),
                MonotonicTick(tick),
            )
            .unwrap(),
        );
    }
    ultron_contracts::ObservationEnvelope {
        observation_id: ultron_contracts::ObservationId::new(obs_id),
        body_identity: ultron_contracts::BodyId::new("env"),
        modality_channel: "raw".into(),
        monotonic_capture_clock: MonotonicTick(tick),
        delivery_latency_estimate: 0,
        raw_difference_payload: ultron_contracts::SignalPayload::StructuredFeatures {
            entity_hint: Some(EntityId::new("scene")),
            features,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(rel(0.9)),
        channel_health: ultron_contracts::ChannelHealth::Ok,
    }
}

#[test]
fn test_consolidation_promotes_ltm_and_macro_skill_downgrade_replay() {
    let (mut brain, ev0) =
        BrainKernel::genesis(SelfId::new("self-cons-ltm"), InnatePriors::genesis()).unwrap();
    let mut log = vec![ev0];
    // Feed 180 experiences mixing verified match, mismatch, and unknown!
    for t in 1..=180u64 {
        let obs = if t % 10 == 0 {
            None // Unknown
        } else if t % 7 == 0 {
            Some("wrong_eff")
        } else {
            Some("ok_eff")
        };
        let pred = Some("ok_eff");
        let ch = if obs.is_none() {
            ultron_contracts::ChannelHealth::Unknown
        } else {
            ultron_contracts::ChannelHealth::Ok
        };
        log.extend(brain.record_causal_experience(
            MonotonicTick(t),
            "ltm",
            "op_a",
            FeatureMap::new(),
            pred,
            obs,
            vec![],
            ReliabilityOrUnknown::Calibrated(rel(0.75)),
            ch,
            true,
            ProvenanceId::new(format!("ltm-{}", t)),
        ));
    }
    let (report, cons_evs) = brain.run_consolidation_if_due(MonotonicTick(181), 0.5);
    assert!(report.triggered);
    log.extend(cons_evs);
    assert!(brain.memory().all().len() <= 256 + 80);
    assert!(!brain.memory().summaries().is_empty());
    let replayed = BrainKernel::replay_from_log(InnatePriors::genesis(), &log).unwrap();
    assert_eq!(replayed.state_digest_hex(), brain.state_digest_hex());

    // Direct proof that `maintenance::maybe_consolidate` actually promotes an un-sampled
    // verified LTM episode into `KnowledgeBase` (`principles_promoted == 1`)!
    let mut mem_p = EpisodicMemory::new();
    mem_p.record(
        MonotonicTick(1),
        make_ep("ep-promote-1", "ltm_only_op", "ltm_gain", EpisodeOutcomeKind::VerifiedMatch),
    );
    let mut kb_p = KnowledgeBase::new();
    let snap_p = SingleWorld::empty().snapshot();
    let cons_rep = ultron_core::maintenance::maybe_consolidate(
        &snap_p,
        &mut mem_p,
        &mut kb_p,
        1.5,
        0.5,
        160,
        1,
    );
    assert!(cons_rep.triggered);
    assert_eq!(cons_rep.principles_promoted, 1);
    assert!(
        kb_p.all()
            .any(|p| p.cause_or_action == "ltm_only_op" && p.expected_effect == "ltm_gain"),
        "expected consolidated LTM episode promoted into KnowledgeBase!"
    );

    // Macro-skill LTM downgrade (`Verified -> Contradicted`) + replay parity.
    let mut kb = KnowledgeBase::new();
    let evs1 = kb.observe_causal_sample(
        EpisodeId::new("s1"),
        "step_a".into(),
        FeatureMap::new(),
        "mid".into(),
        vec![FeatureEffect::SetBool { key: "m".into(), value: true }],
        true,
        ProvenanceId::new("p1"),
    );
    let p1_id = evs1
        .iter()
        .find_map(|e| match e {
            KernelEvent::PrincipleUpserted(p) => Some(p.principle_id.as_str().to_string()),
            _ => None,
        })
        .unwrap();
    let evs2 = kb.observe_causal_sample(
        EpisodeId::new("s2"),
        "step_b".into(),
        FeatureMap::new(),
        "done".into(),
        vec![FeatureEffect::SetBool { key: "d".into(), value: true }],
        true,
        ProvenanceId::new("p2"),
    );
    let p2_id = evs2
        .iter()
        .find_map(|e| match e {
            KernelEvent::PrincipleUpserted(p) => Some(p.principle_id.as_str().to_string()),
            _ => None,
        })
        .unwrap();

    let plan = MultiStepPlan {
        steps: vec![
            PlanStep {
                action: "step_a".into(),
                principle_id: p1_id,
                expected_effect: "mid".into(),
                step_confidence: rel(0.9),
            },
            PlanStep {
                action: "step_b".into(),
                principle_id: p2_id,
                expected_effect: "done".into(),
                step_confidence: rel(0.9),
            },
        ],
        final_features: FeatureMap::new(),
        joint_confidence: rel(0.81),
        goal_reached: true,
    };

    let mut lib = MacroSkillLibrary::new();
    let mut sk_log = Vec::new();
    sk_log.push(lib.synthesize_from_plan(&plan, &kb).unwrap());
    sk_log.push(lib.synthesize_from_plan(&plan, &kb).unwrap());
    assert_eq!(lib.get("skill_0").unwrap().status, EpistemicStatus::Verified);
    // Two failures drop reliability to 2/4 = 0.50 (< 0.65) -> `Contradicted`!
    sk_log.push(lib.record_outcome("skill_0", false).unwrap());
    sk_log.push(lib.record_outcome("skill_0", false).unwrap());
    assert_eq!(lib.get("skill_0").unwrap().status, EpistemicStatus::Contradicted);
    assert!(lib.applicable(&FeatureMap::new()).is_empty());

    let mut lib_rep = MacroSkillLibrary::new();
    for ev in &sk_log {
        lib_rep.replay_event(ev);
    }
    let mut h1 = ultron_contracts::Sha256::new();
    let mut h2 = ultron_contracts::Sha256::new();
    lib.hash_into(&mut h1);
    lib_rep.hash_into(&mut h2);
    assert_eq!(h1.finalize_hex(), h2.finalize_hex(), "macro-skill replay diverged!");
}

#[test]
fn test_episodic_compression_under_900_failure_and_unknown_flood() {
    let mut mem = EpisodicMemory::new();
    let mut log = Vec::new();
    for i in 0..900u64 {
        let ver = if i % 2 == 0 {
            EpisodeOutcomeKind::Mismatch
        } else {
            EpisodeOutcomeKind::Unknown
        };
        let ev = mem.record(
            MonotonicTick(i),
            make_ep(&format!("f-{}", i), "act", "bad", ver),
        );
        log.push((MonotonicTick(i), ev));
        if (i + 1) % 160 == 0 {
            if let Some(cev) =
                mem.compress_preserving_failures(format!("fs-{}", i), 80, "flood".into())
            {
                log.push((MonotonicTick(i), cev));
            }
            assert!(
                mem.all().len() <= 256 + 80,
                "post-compression cap violated at i={}: len={}",
                i,
                mem.all().len()
            );
        }
    }
    // At most 100 uncompressed episodes arrived after the last compression (at i=799).
    assert!(mem.all().len() <= 256 + 80 + 100);
    assert!(mem.summaries().len() <= 64);
    assert!(
        mem.all()
            .iter()
            .all(|e| e.record.verification != EpisodeOutcomeKind::VerifiedMatch)
    );
    let mut mem_rep = EpisodicMemory::new();
    for (t, ev) in &log {
        mem_rep.replay_event(*t, ev);
    }
    let mut h1 = ultron_contracts::Sha256::new();
    let mut h2 = ultron_contracts::Sha256::new();
    mem.hash_into(&mut h1);
    mem_rep.hash_into(&mut h2);
    assert_eq!(h1.finalize_hex(), h2.finalize_hex(), "flood replay diverged!");
}
