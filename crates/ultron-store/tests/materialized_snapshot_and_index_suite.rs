//! Real-disk tests for `ULTRSNP2` materialized snapshots, cold WAL archive rotation
//! with retention caps, and unbiased disk-backed `memory_index.bin` (`ULTRIDX1`).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use ultron_contracts::{
    BodyId, CausalSeq, ChannelHealth, EpisodeId, EpisodeOutcomeKind, EpisodeRecordEvent,
    EpistemicStatus, EpistemicValue, EventLogPort, MonotonicTick, ObservationEnvelope,
    ObservationId, ProvenanceId, Reliability, ReliabilityOrUnknown, SelfId, SignalPayload,
    StampedEvent,
};
use ultron_core::{BrainKernel, InnatePriors};
use ultron_store::{MemoryDocKind, MemorySearchIndex, PersistentBrainStore, load_snapshot_verified};

static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "ultron_store_m2_{}_{}_{}",
            prefix,
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self { path: p }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn mk_obs(id: &str, ent: &str, tick: u64, val: f64) -> ObservationEnvelope {
    let mut features = BTreeMap::new();
    features.insert(
        "valve_psi".to_string(),
        EpistemicValue::known(
            ultron_contracts::FeatureValue::Num(val),
            EpistemicStatus::Observed,
            Reliability::ONE,
            ProvenanceId::new(id),
            MonotonicTick(tick),
        )
        .unwrap(),
    );
    ObservationEnvelope {
        observation_id: ObservationId::new(id),
        body_identity: BodyId::new("b1"),
        modality_channel: "sensors".to_string(),
        monotonic_capture_clock: MonotonicTick(tick),
        delivery_latency_estimate: 0,
        raw_difference_payload: SignalPayload::StructuredFeatures {
            entity_hint: Some(ultron_contracts::EntityId::new(ent)),
            features,
        },
        measurement_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
        channel_health: ChannelHealth::Ok,
    }
}

#[test]
fn test_materialized_ultrsnp2_bounded_size_cold_wal_rotation_and_retention() {
    let dir = TempDir::new("mat_snap");
    let priors = InnatePriors::genesis();
    let (mut brain, ev0) = BrainKernel::genesis(SelfId::new("u-mat"), priors.clone()).unwrap();

    let mut snap_sizes = Vec::new();
    let mut expected_digest = String::new();
    let mut total_events = 1usize;

    {
        let (mut store, _) = PersistentBrainStore::open(&dir.path).unwrap();
        store.set_archive_retention(2, 16 * 1024 * 1024);
        store.append_batch(std::slice::from_ref(&ev0)).unwrap();

        for epoch in 0..5u64 {
            for step in 1..=15u64 {
                let tick = epoch * 15 + step;
                let obs = mk_obs(&format!("o{}", tick), "valve_main", tick, (tick % 7) as f64);
                let (out, _, _) = brain
                    .step(MonotonicTick(tick), &[obs], &[], &[], false)
                    .unwrap();
                store.append_batch(&out.emitted_events).unwrap();
                total_events += out.emitted_events.len();
            }
            let snap = store.save_snapshot_and_compact(&priors, &brain).unwrap();
            assert!(snap.is_materialized);
            let raw = fs::read(store.snapshot_path()).unwrap();
            assert_eq!(&raw[0..8], b"ULTRSNP2");
            snap_sizes.push(raw.len());
            expected_digest = brain.state_digest_hex();
        }
        // Retention cap `max_archived_segments = 2` enforced!
        assert_eq!(store.archived_segment_count(), 2);
        assert!(store.wal().is_empty());
    }

    // Materialized snapshot size stays bounded (epoch 5 is NOT ~5x epoch 1!).
    assert!(
        snap_sizes[4] < snap_sizes[0] * 3,
        "materialized snapshot grew unexpectedly with history: {:?}",
        snap_sizes
    );

    // Cold reopen verifies exact digest parity & readable snapshot.
    let (reopened, report) = PersistentBrainStore::open(&dir.path).unwrap();
    assert!(!report.corrupt_tail_detected);
    let (restored, tail) = reopened.restore_brain(priors).unwrap();
    assert_eq!(tail.len(), 0);
    assert_eq!(restored.state_digest_hex(), expected_digest);
    assert!(total_events > 75);
    assert!(load_snapshot_verified(reopened.snapshot_path()).unwrap().is_materialized);
}

#[test]
fn test_disk_backed_memory_index_unbiased_across_restart_and_tamper_rejected() {
    let dir = TempDir::new("mem_idx");
    let priors = InnatePriors::genesis();
    let (brain, ev0) = BrainKernel::genesis(SelfId::new("u-idx"), priors.clone()).unwrap();

    let ep_ok = StampedEvent {
        seq: CausalSeq(2),
        tick: MonotonicTick(2),
        event: ultron_contracts::KernelEvent::EpisodeRecorded(EpisodeRecordEvent {
            episode_id: EpisodeId::new("ep-ok-1"),
            context_entity_refs: Vec::new(),
            active_goal_refs: Vec::new(),
            prediction_summary: "valve_pressure_ok".into(),
            predicted_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.8).unwrap()),
            committed_action_summary: "open_valve".into(),
            rejected_alternatives: Vec::new(),
            observed_outcome_summary: "valve_pressure_ok".into(),
            verification: EpisodeOutcomeKind::VerifiedMatch,
            error_magnitude: ReliabilityOrUnknown::Calibrated(Reliability::new(0.2).unwrap()),
            attribution: None,
            epistemic_status: EpistemicStatus::Verified,
            provenance: ProvenanceId::new("idx-t"),
            linked_intent_id: None,
        }),
    };
    let ep_fail = StampedEvent {
        seq: CausalSeq(3),
        tick: MonotonicTick(3),
        event: ultron_contracts::KernelEvent::EpisodeRecorded(EpisodeRecordEvent {
            episode_id: EpisodeId::new("ep-fail-1"),
            context_entity_refs: Vec::new(),
            active_goal_refs: Vec::new(),
            prediction_summary: "valve_pressure_ok".into(),
            predicted_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
            committed_action_summary: "open_valve".into(),
            rejected_alternatives: Vec::new(),
            observed_outcome_summary: "valve_jammed_leak".into(),
            verification: EpisodeOutcomeKind::Mismatch,
            error_magnitude: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
            attribution: None,
            epistemic_status: EpistemicStatus::Contradicted,
            provenance: ProvenanceId::new("idx-t"),
            linked_intent_id: None,
        }),
    };

    {
        let (mut store, _) = PersistentBrainStore::open(&dir.path).unwrap();
        let mut replay_b = brain.clone();
        store.append_batch(&[ev0, ep_ok.clone(), ep_fail.clone()]).unwrap();
        replay_b.apply_tail_events(&[ep_ok, ep_fail]).unwrap();
        store.save_snapshot_and_compact(&priors, &replay_b).unwrap();
        assert!(store.wal().is_empty());
    }

    // Reopen fresh store (active WAL is EMPTY!) -> unbiased disk-backed index still finds BOTH!
    let (reopened, _) = PersistentBrainStore::open(&dir.path).unwrap();
    assert!(reopened.wal().is_empty());
    let hits = reopened.search_memory("open_valve", 10);
    assert!(hits.iter().any(|d| d.kind == MemoryDocKind::EpisodeOk && d.ref_id == "ep-ok-1"));
    assert!(
        hits.iter().any(|d| d.kind == MemoryDocKind::EpisodeFailure && d.ref_id == "ep-fail-1"),
        "search must be unbiased and return failures too: {:?}",
        hits
    );
    assert!(reopened.replay_from(CausalSeq(1)).unwrap().len() == 3);

    // Tamper 1 byte of memory_index.bin -> CRC-32C check MUST fail closed!
    let idx_path = dir.path.join("memory_index.bin");
    let mut bytes = fs::read(&idx_path).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 0x55;
    fs::write(&idx_path, &bytes).unwrap();
    assert!(MemorySearchIndex::load_or_empty(&idx_path).is_err());
}

#[test]
fn test_memory_index_failure_quota_under_newer_successes_and_legacy_v1_wal_refuses_v2_append() {
    let dir = TempDir::new("quota_v1");
    let idx_path = dir.path.join("memory_index.bin");
    let mut idx = MemorySearchIndex::new();
    let fail_ev = StampedEvent {
        seq: CausalSeq(1),
        tick: MonotonicTick(1),
        event: ultron_contracts::KernelEvent::EpisodeRecorded(EpisodeRecordEvent {
            episode_id: EpisodeId::new("ep-old-fail"),
            context_entity_refs: Vec::new(),
            active_goal_refs: Vec::new(),
            prediction_summary: "p".into(),
            predicted_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
            committed_action_summary: "open_valve".into(),
            rejected_alternatives: Vec::new(),
            observed_outcome_summary: "boom".into(),
            verification: EpisodeOutcomeKind::Mismatch,
            error_magnitude: ReliabilityOrUnknown::Calibrated(Reliability::new(0.9).unwrap()),
            attribution: None,
            epistemic_status: EpistemicStatus::Contradicted,
            provenance: ProvenanceId::new("q"),
            linked_intent_id: None,
        }),
    };
    idx.index_events(std::slice::from_ref(&fail_ev));
    for i in 2..=60u64 {
        let ok_ev = StampedEvent {
            seq: CausalSeq(i),
            tick: MonotonicTick(i),
            event: ultron_contracts::KernelEvent::EpisodeRecorded(EpisodeRecordEvent {
                episode_id: EpisodeId::new(format!("ep-ok-{}", i)),
                context_entity_refs: Vec::new(),
                active_goal_refs: Vec::new(),
                prediction_summary: "p".into(),
                predicted_confidence: ReliabilityOrUnknown::Calibrated(Reliability::new(0.8).unwrap()),
                committed_action_summary: "open_valve".into(),
                rejected_alternatives: Vec::new(),
                observed_outcome_summary: "fine".into(),
                verification: EpisodeOutcomeKind::VerifiedMatch,
                error_magnitude: ReliabilityOrUnknown::Calibrated(Reliability::new(0.2).unwrap()),
                attribution: None,
                epistemic_status: EpistemicStatus::Verified,
                provenance: ProvenanceId::new("q"),
                linked_intent_id: None,
            }),
        };
        idx.index_events(std::slice::from_ref(&ok_ev));
    }
    idx.save_atomic(&idx_path).unwrap();
    // Search with tiny limit=5 -> H5 failure quota MUST keep `ep-old-fail` visible!
    let top5 = idx.search("open_valve", 5);
    assert!(
        top5.iter().any(|d| d.ref_id == "ep-old-fail"),
        "59 newer successes drowned out old failure in top-5 search: {:?}",
        top5
    );

    // Store C1: Craft a valid empty legacy v1 WAL (`ULTRWAL1`, version=1, CRC-32C) -> append_batch MUST refuse!
    let wal_path = dir.path.join("wal.log");
    let mut hdr = Vec::with_capacity(16);
    hdr.extend_from_slice(b"ULTRWAL1");
    hdr.extend_from_slice(&1u32.to_le_bytes());
    let crc = ultron_store::crc32c(&hdr[0..12]);
    hdr.extend_from_slice(&crc.to_le_bytes());
    fs::write(&wal_path, &hdr).unwrap();
    let mut wal = ultron_store::WalStore::open_strict(&wal_path).unwrap();
    assert!(wal.append_batch(&[fail_ev]).is_err(), "legacy v1 WAL must refuse v2 append");
}
