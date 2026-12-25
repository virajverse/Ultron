//! Outer-ring durable persistence crate for the ULTRON Brain Kernel (`docs/05 §1`).
//!
//! Strictly outside `#![no_std]` `ultron-contracts` and `ultron-core`:
//! - Zero external crates (`std` only + `ultron-contracts` + `ultron-core`).
//! - Implements `EventLogPort` over a Castagnoli CRC-32C framed append-only WAL.
//! - Provides bounded, materialized `ULTRSNP2` snapshots with legacy `ULTRSNP1` read fallback.
//! - Rotates compacted WAL segments into `archive/wal-<from>-<to>.log` with synced durability
//!   and post-reset retention pruning.
//! - Maintains a disk-backed binary inverted token index (`memory_index.bin`) with guaranteed
//!   failure-result quota and zero silent swallows (`Law 15`).

#![forbid(unsafe_code)]

pub mod codec;
pub mod crc;
pub mod memory_index;
pub mod snapshot;
pub mod wal;

use std::fs;
use std::path::{Path, PathBuf};

use ultron_contracts::{
    CausalSeq, EventLogPort, FaultSeverity, HealthFault, MonotonicTick, PortError, StampedEvent,
    ct_eq_bytes,
};
use ultron_core::{BrainKernel, InnatePriors};

pub use codec::{
    FORMAT_VERSION, LEGACY_FORMAT_VERSION, decode_stamped_event, decode_stamped_event_with_version,
    encode_stamped_event,
};
pub use crc::{crc32c, crc32c_update};
pub use memory_index::{IndexedMemoryDoc, MAX_INDEX_BYTES, MemoryDocKind, MemorySearchIndex};
pub use snapshot::{
    VerifiedSnapshot, load_snapshot_verified, save_materialized_snapshot_atomic,
    save_snapshot_atomic,
};
pub use wal::{RecoveryReport, WalStore};

const WAL_FILENAME: &str = "wal.log";
const SNAPSHOT_FILENAME: &str = "snapshot.bin";
const MEMORY_INDEX_FILENAME: &str = "memory_index.bin";
const ARCHIVE_DIRNAME: &str = "archive";
pub const DEFAULT_MAX_ARCHIVED_SEGMENTS: usize = 64;
pub const DEFAULT_MAX_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;
const OPEN_INDEX_STREAM_BATCH: usize = 256;

fn store_err(detail: impl Into<String>) -> PortError {
    PortError {
        adapter: "ultron-store".to_string(),
        detail: detail.into(),
    }
}

/// High-level durable Brain store owning `wal.log`, `snapshot.bin`, `memory_index.bin`,
/// and cold rotated WAL segments under `archive/`.
pub struct PersistentBrainStore {
    dir: PathBuf,
    wal: WalStore,
    snapshot_path: PathBuf,
    index_path: PathBuf,
    archive_dir: PathBuf,
    memory_index: MemorySearchIndex,
    snapshot_seq: Option<CausalSeq>,
    recovery_report: RecoveryReport,
    index_faults: Vec<HealthFault>,
    max_archived_segments: usize,
    max_archive_bytes: u64,
}

impl PersistentBrainStore {
    /// Opens or creates a persistent store directory, recovering a torn WAL EOF tail
    /// explicitly and streaming any unindexed active WAL events into `memory_index`
    /// without silently swallowing errors (`Law 15`).
    pub fn open(dir: impl AsRef<Path>) -> Result<(Self, RecoveryReport), PortError> {
        let dir_path = dir.as_ref().to_path_buf();
        let archive_dir = dir_path.join(ARCHIVE_DIRNAME);
        fs::create_dir_all(&archive_dir)
            .map_err(|e| store_err(format!("create_dir_all '{}' failed: {}", archive_dir.display(), e)))?;
        let wal_path = dir_path.join(WAL_FILENAME);
        let snapshot_path = dir_path.join(SNAPSHOT_FILENAME);
        let index_path = dir_path.join(MEMORY_INDEX_FILENAME);
        let (wal, recovery_report) = WalStore::open_recover(&wal_path)?;
        let snapshot_seq = if snapshot_path.exists() {
            Some(load_snapshot_verified(&snapshot_path)?.created_at_seq)
        } else {
            None
        };
        let mut memory_index = MemorySearchIndex::load_or_empty(&index_path)?;
        let mut index_faults = Vec::new();

        // Backfill from cold archives if memory_index lagged behind snapshot_seq (crash recovery).
        if let Some(snap_seq) = snapshot_seq {
            if memory_index.last_indexed_seq() < snap_seq.0 {
                let start_seq = CausalSeq(memory_index.last_indexed_seq().saturating_add(1));
                let segs = list_archive_segments_strict(&archive_dir)?;
                for (_, to, _, seg_path) in segs {
                    if to < start_seq.0 {
                        continue;
                    }
                    let aw = WalStore::open_strict(&seg_path)?;
                    let mut cursor = start_seq;
                    loop {
                        let batch = aw.replay_batch(cursor, OPEN_INDEX_STREAM_BATCH)?;
                        if batch.is_empty() {
                            break;
                        }
                        if let Some(last) = batch.last() {
                            cursor = last.seq.next();
                        }
                        memory_index.index_events(&batch);
                    }
                }
                if memory_index.last_indexed_seq() < snap_seq.0 {
                    index_faults.push(HealthFault {
                        subsystem: "ultron-store:memory_index".to_string(),
                        severity: FaultSeverity::Warning,
                        code: "MEMORY_INDEX_BEHIND_SNAPSHOT".to_string(),
                        detail: format!(
                            "indexed seq {} < snapshot seq {} after archive backfill",
                            memory_index.last_indexed_seq(),
                            snap_seq.0
                        ),
                        tick: MonotonicTick::ZERO,
                    });
                }
            }
        }

        // Stream remaining active WAL entries into memory_index (propagating any decode/CRC error!).
        if !wal.is_empty() {
            let mut cursor = CausalSeq(memory_index.last_indexed_seq().saturating_add(1));
            loop {
                let batch = wal.replay_batch(cursor, OPEN_INDEX_STREAM_BATCH)?;
                if batch.is_empty() {
                    break;
                }
                if let Some(last) = batch.last() {
                    cursor = last.seq.next();
                }
                memory_index.index_events(&batch);
            }
        }
        if memory_index.gap_detected() {
            index_faults.push(HealthFault {
                subsystem: "ultron-store:memory_index".to_string(),
                severity: FaultSeverity::Warning,
                code: "MEMORY_INDEX_SEQ_GAP".to_string(),
                detail: "detected sequence gap while indexing events".to_string(),
                tick: MonotonicTick::ZERO,
            });
        }
        if memory_index.is_saturated_protected() {
            index_faults.push(HealthFault {
                subsystem: "ultron-store:memory_index".to_string(),
                severity: FaultSeverity::Degraded,
                code: "MEMORY_INDEX_PROTECTED_SATURATED".to_string(),
                detail: "all memory_index slots hold protected failure/contradiction/fault docs".to_string(),
                tick: MonotonicTick::ZERO,
            });
        }

        Ok((
            Self {
                dir: dir_path,
                wal,
                snapshot_path,
                index_path,
                archive_dir,
                memory_index,
                snapshot_seq,
                recovery_report: recovery_report.clone(),
                index_faults,
                max_archived_segments: DEFAULT_MAX_ARCHIVED_SEGMENTS,
                max_archive_bytes: DEFAULT_MAX_ARCHIVE_BYTES,
            },
            recovery_report,
        ))
    }

    pub fn set_archive_retention(&mut self, max_segments: usize, max_bytes: u64) {
        self.max_archived_segments = max_segments;
        self.max_archive_bytes = max_bytes;
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn wal(&self) -> &WalStore {
        &self.wal
    }

    pub fn snapshot_path(&self) -> &Path {
        &self.snapshot_path
    }

    pub fn index_path(&self) -> &Path {
        &self.index_path
    }

    pub fn archive_dir(&self) -> &Path {
        &self.archive_dir
    }

    pub fn snapshot_seq(&self) -> Option<CausalSeq> {
        self.snapshot_seq
    }

    pub fn recovery_report(&self) -> &RecoveryReport {
        &self.recovery_report
    }

    pub fn indexed_doc_count(&self) -> usize {
        self.memory_index.doc_count()
    }

    pub fn archived_segment_count(&self) -> usize {
        list_archive_segments_strict(&self.archive_dir)
            .map(|v| v.len())
            .unwrap_or(0)
    }

    pub fn archived_total_bytes(&self) -> u64 {
        list_archive_segments_strict(&self.archive_dir)
            .map(|v| v.into_iter().map(|(_, _, sz, _)| sz).sum())
            .unwrap_or(0)
    }

    /// Unbiased disk-backed long-term memory search across active + archived epochs.
    pub fn search_memory(&self, query: &str, limit: usize) -> Vec<IndexedMemoryDoc> {
        self.memory_index.search(query, limit)
    }

    /// Flushes `memory_index.bin` atomically to disk.
    pub fn flush_memory_index(&self) -> Result<(), PortError> {
        self.memory_index.save_atomic(&self.index_path)
    }

    /// Surfaces torn-tail truncation and index integrity faults explicitly (`Law 15`).
    pub fn recovery_faults(&self, tick: MonotonicTick) -> Vec<HealthFault> {
        let mut out = Vec::new();
        if self.recovery_report.corrupt_tail_detected {
            out.push(HealthFault {
                subsystem: "ultron-store:wal".to_string(),
                severity: FaultSeverity::Degraded,
                code: "WAL_TAIL_RECOVERED".to_string(),
                detail: format!(
                    "truncated {} bytes from torn WAL tail; {} valid events preserved",
                    self.recovery_report.truncated_bytes, self.recovery_report.valid_events
                ),
                tick,
            });
        }
        for f in &self.index_faults {
            let mut copy = f.clone();
            copy.tick = tick;
            out.push(copy);
        }
        out
    }

    /// Appends a contiguous event batch with a single durable fsync, rejecting gaps or
    /// duplicates relative to any previously compacted snapshot sequence, and indexes them.
    pub fn append_batch(&mut self, events: &[StampedEvent]) -> Result<(), PortError> {
        if let (Some(snap_seq), Some(first)) = (self.snapshot_seq, events.first()) {
            if self.wal.is_empty() && first.seq != snap_seq.next() {
                return Err(store_err(format!(
                    "append seq {} does not follow snapshot seq {} (expected {})",
                    first.seq.0,
                    snap_seq.0,
                    snap_seq.next().0
                )));
            }
        }
        self.wal.append_batch(events)?;
        self.memory_index.index_events(events);
        if self.memory_index.gap_detected()
            && !self.index_faults.iter().any(|f| f.code == "MEMORY_INDEX_SEQ_GAP")
        {
            self.index_faults.push(HealthFault {
                subsystem: "ultron-store:memory_index".to_string(),
                severity: FaultSeverity::Warning,
                code: "MEMORY_INDEX_SEQ_GAP".to_string(),
                detail: "detected sequence gap while indexing appended events".to_string(),
                tick: events.last().map(|e| e.tick).unwrap_or(MonotonicTick::ZERO),
            });
        }
        if self.memory_index.is_saturated_protected()
            && !self
                .index_faults
                .iter()
                .any(|f| f.code == "MEMORY_INDEX_PROTECTED_SATURATED")
        {
            self.index_faults.push(HealthFault {
                subsystem: "ultron-store:memory_index".to_string(),
                severity: FaultSeverity::Degraded,
                code: "MEMORY_INDEX_PROTECTED_SATURATED".to_string(),
                detail: "all memory_index slots hold protected failure/contradiction/fault docs"
                    .to_string(),
                tick: events.last().map(|e| e.tick).unwrap_or(MonotonicTick::ZERO),
            });
        }
        Ok(())
    }

    /// Streams at most `max_events` verified active WAL entries starting at `>= from_seq`.
    pub fn replay_batch(
        &self,
        from_seq: CausalSeq,
        max_events: usize,
    ) -> Result<Vec<StampedEvent>, PortError> {
        self.wal.replay_batch(from_seq, max_events)
    }

    /// Saves a compact materialized `ULTRSNP2` snapshot without compacting or rotating `wal.log`.
    /// Updates `self.snapshot_seq` on success and fails closed on mismatched `brain` or `priors`.
    pub fn save_snapshot(
        &mut self,
        priors: &InnatePriors,
        brain: &BrainKernel,
    ) -> Result<VerifiedSnapshot, PortError> {
        let created_at_seq = self
            .wal
            .last_seq()
            .or(self.snapshot_seq)
            .unwrap_or(CausalSeq::ZERO);
        let active_events = if !self.wal.is_empty() {
            self.wal.replay_from(CausalSeq(1))?
        } else {
            Vec::new()
        };
        self.verify_brain_matches_store(priors, brain, created_at_seq, &active_events)?;
        let snap =
            save_materialized_snapshot_atomic(&self.snapshot_path, priors, brain, created_at_seq)?;
        self.memory_index.save_atomic(&self.index_path)?;
        self.snapshot_seq = Some(snap.created_at_seq);
        Ok(snap)
    }

    /// Saves a verified materialized `ULTRSNP2` snapshot, persists `memory_index.bin`,
    /// copies active `wal.log` into a synced cold segment `archive/wal-<from>-<to>.log`,
    /// resets active `wal.log` empty, and ONLY THEN prunes old archived segments.
    pub fn save_snapshot_and_compact(
        &mut self,
        priors: &InnatePriors,
        brain: &BrainKernel,
    ) -> Result<VerifiedSnapshot, PortError> {
        let active_events = if !self.wal.is_empty() {
            self.wal.replay_from(CausalSeq(1))?
        } else {
            Vec::new()
        };
        let created_at_seq = active_events
            .last()
            .map(|e| e.seq)
            .or(self.snapshot_seq)
            .unwrap_or(CausalSeq::ZERO);
        self.verify_brain_matches_store(priors, brain, created_at_seq, &active_events)?;
        if !active_events.is_empty() {
            self.memory_index.index_events(&active_events);
        }

        let snap = save_materialized_snapshot_atomic(
            &self.snapshot_path,
            priors,
            brain,
            created_at_seq,
        )?;
        self.memory_index.save_atomic(&self.index_path)?;

        // Rotate active WAL into a synced cold archive segment before resetting active wal.log.
        if let (Some(first), Some(last)) = (self.wal.first_seq(), self.wal.last_seq()) {
            let existing_segs = list_archive_segments_strict(&self.archive_dir)?;
            // Only skip archiving if a covering segment actually passes strict WAL integrity check.
            let already_covered = existing_segs.iter().any(|(f, t, _, p)| {
                *f <= first.0 && *t >= last.0 && WalStore::open_strict(p).is_ok()
            });
            if !already_covered {
                let seg_name = format!("wal-{:012}-{:012}.log", first.0, last.0);
                let seg_path = self.archive_dir.join(seg_name);
                let need_write = if seg_path.exists() {
                    WalStore::open_strict(&seg_path).is_err()
                } else {
                    true
                };
                if need_write {
                    static ARCH_SEQ: std::sync::atomic::AtomicU64 =
                        std::sync::atomic::AtomicU64::new(1);
                    let seq = ARCH_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let tmp = self.archive_dir.join(format!(
                        "wal-{}-{}.{}.{}.tmp",
                        first.0,
                        last.0,
                        std::process::id(),
                        seq
                    ));
                    wal::copy_file_synced(self.wal.path(), &tmp)?;
                    fs::rename(&tmp, &seg_path).map_err(|e| {
                        let _ = fs::remove_file(&tmp);
                        store_err(format!("archive WAL rename failed: {}", e))
                    })?;
                    wal::sync_parent_dir(&seg_path);
                }
            }
        }

        self.wal.reset_empty_atomic()?;
        self.snapshot_seq = Some(snap.created_at_seq);
        self.recovery_report = RecoveryReport::default();
        // Prune old archive segments strictly AFTER active wal.log reset succeeded!
        self.prune_archive_segments()?;
        Ok(snap)
    }

    /// Restores and cryptographically verifies `BrainKernel` from `snapshot.bin` (`ULTRSNP2`
    /// materialized state or legacy `ULTRSNP1` event list) plus the active WAL tail only.
    pub fn restore_brain(
        &self,
        fallback_priors: InnatePriors,
    ) -> Result<(BrainKernel, Vec<StampedEvent>), PortError> {
        if self.snapshot_path.exists() {
            let snap = load_snapshot_verified(&self.snapshot_path)?;
            if !snap.priors.epistemic_honesty_baseline
                || !snap.priors.tier_one_safety_and_integrity_locked
            {
                return Err(store_err(
                    "snapshot InnatePriors weakened Tier-1 lock flags",
                ));
            }
            let mut brain = if snap.is_materialized {
                BrainKernel::restore_from_state_bytes(&snap.state_bytes, snap.priors.clone())
                    .map_err(|e| store_err(format!("materialized snapshot restore failed: {:?}", e)))?
            } else {
                BrainKernel::replay_from_log(snap.priors.clone(), &snap.events)
                    .map_err(|e| store_err(format!("legacy snapshot replay failed: {:?}", e)))?
            };
            if brain.next_seq() != snap.created_at_seq.next() {
                return Err(store_err(format!(
                    "snapshot created_at_seq {} disagrees with restored brain next_seq {}",
                    snap.created_at_seq.0,
                    brain.next_seq().0
                )));
            }
            let baseline_digest = brain.state_digest_hex();
            if !ct_eq_bytes(baseline_digest.as_bytes(), snap.state_digest_hex.as_bytes()) {
                return Err(store_err(format!(
                    "snapshot digest verification failed (stored {}, restored {})",
                    snap.state_digest_hex, baseline_digest
                )));
            }
            // Reject stale/divergent active WAL whose latest entry precedes the snapshot seq.
            if let Some(wal_last) = self.wal.last_seq() {
                if wal_last.0 < snap.created_at_seq.0 {
                    return Err(store_err(format!(
                        "active WAL last seq {} lags behind snapshot seq {}",
                        wal_last.0, snap.created_at_seq.0
                    )));
                }
            }
            let tail_start = snap.created_at_seq.next();
            let tail = self.wal.replay_from(tail_start)?;
            if let Some(first_tail) = tail.first() {
                if first_tail.seq != tail_start {
                    return Err(store_err(format!(
                        "sequence gap between snapshot seq {} and WAL tail seq {}",
                        snap.created_at_seq.0, first_tail.seq.0
                    )));
                }
            }
            if !tail.is_empty() {
                brain
                    .apply_tail_events(&tail)
                    .map_err(|e| store_err(format!("post-snapshot tail apply failed: {:?}", e)))?;
            }
            Ok((brain, tail))
        } else {
            let events = self.wal.replay_from(CausalSeq(1))?;
            if events.is_empty() {
                return Err(store_err("store contains neither snapshot nor WAL events"));
            }
            let brain = BrainKernel::replay_from_log(fallback_priors, &events)
                .map_err(|e| store_err(format!("WAL-only replay failed: {:?}", e)))?;
            Ok((brain, events))
        }
    }

    fn verify_brain_matches_store(
        &self,
        priors: &InnatePriors,
        brain: &BrainKernel,
        created_at_seq: CausalSeq,
        active_events: &[StampedEvent],
    ) -> Result<(), PortError> {
        if !priors.epistemic_honesty_baseline || !priors.tier_one_safety_and_integrity_locked {
            return Err(store_err(
                "refusing to persist snapshot with weakened Tier-1 InnatePriors lock flags",
            ));
        }
        if brain.next_seq() != created_at_seq.next() {
            return Err(store_err(format!(
                "brain next_seq {} does not match store tail {} (expected {})",
                brain.next_seq().0,
                created_at_seq.0,
                created_at_seq.next().0
            )));
        }
        if self.snapshot_path.exists() {
            let existing = load_snapshot_verified(&self.snapshot_path)?;
            if &existing.priors != priors {
                return Err(store_err(
                    "priors mismatch against existing verified snapshot",
                ));
            }
            let mut baseline = if existing.is_materialized {
                BrainKernel::restore_from_state_bytes(&existing.state_bytes, existing.priors.clone())
                    .map_err(|e| store_err(format!("verify baseline restore failed: {:?}", e)))?
            } else {
                BrainKernel::replay_from_log(existing.priors.clone(), &existing.events)
                    .map_err(|e| store_err(format!("verify baseline replay failed: {:?}", e)))?
            };
            if baseline.self_id() != brain.self_id() {
                return Err(store_err(format!(
                    "brain self_id '{}' does not match snapshot self_id '{}'",
                    brain.self_id().as_str(),
                    baseline.self_id().as_str()
                )));
            }
            let tail_start = existing.created_at_seq.next();
            let tail: Vec<StampedEvent> = active_events
                .iter()
                .filter(|e| e.seq.0 >= tail_start.0)
                .cloned()
                .collect();
            if !tail.is_empty() {
                baseline
                    .apply_tail_events(&tail)
                    .map_err(|e| store_err(format!("verify tail apply failed: {:?}", e)))?;
            }
            let exp = baseline.state_digest_hex();
            let got = brain.state_digest_hex();
            if !ct_eq_bytes(exp.as_bytes(), got.as_bytes()) {
                return Err(store_err(format!(
                    "brain digest mismatch against store (expected {}, got {})",
                    exp, got
                )));
            }
        } else if !active_events.is_empty() {
            // Verify genesis WAL replays cleanly to the exact same self_id and state digest.
            let replayed = BrainKernel::replay_from_log(priors.clone(), active_events)
                .map_err(|e| store_err(format!("verify genesis WAL replay failed: {:?}", e)))?;
            if replayed.self_id() != brain.self_id() {
                return Err(store_err(format!(
                    "brain self_id '{}' does not match WAL self_id '{}'",
                    brain.self_id().as_str(),
                    replayed.self_id().as_str()
                )));
            }
            let exp = replayed.state_digest_hex();
            let got = brain.state_digest_hex();
            if !ct_eq_bytes(exp.as_bytes(), got.as_bytes()) {
                return Err(store_err(format!(
                    "brain digest mismatch against WAL (expected {}, got {})",
                    exp, got
                )));
            }
        }
        Ok(())
    }

    fn prune_archive_segments(&self) -> Result<(), PortError> {
        let mut segs = list_archive_segments_strict(&self.archive_dir)?;
        let mut total_bytes: u64 = segs.iter().map(|s| s.2).sum();
        while !segs.is_empty()
            && (segs.len() > self.max_archived_segments || total_bytes > self.max_archive_bytes)
        {
            let old = segs.remove(0);
            total_bytes = total_bytes.saturating_sub(old.2);
            fs::remove_file(&old.3).map_err(|e| {
                store_err(format!(
                    "failed to prune archive segment '{}': {}",
                    old.3.display(),
                    e
                ))
            })?;
        }
        Ok(())
    }
}

fn list_archive_segments_strict(archive_dir: &Path) -> Result<Vec<(u64, u64, u64, PathBuf)>, PortError> {
    let rd = fs::read_dir(archive_dir)
        .map_err(|e| store_err(format!("read archive dir '{}' failed: {}", archive_dir.display(), e)))?;
    let mut segs = Vec::new();
    for entry_res in rd {
        let entry = entry_res
            .map_err(|e| store_err(format!("read archive dir entry failed: {}", e)))?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if let Some(rest) = name.strip_prefix("wal-").and_then(|s| s.strip_suffix(".log")) {
            if let Some((a, b)) = rest.split_once('-') {
                if let (Ok(from), Ok(to)) = (a.parse::<u64>(), b.parse::<u64>()) {
                    let sz = entry
                        .metadata()
                        .map_err(|e| store_err(format!("stat archive '{}' failed: {}", path.display(), e)))?
                        .len();
                    segs.push((from, to, sz, path));
                }
            }
        }
    }
    segs.sort_by_key(|s| (s.0, s.1));
    Ok(segs)
}

impl EventLogPort for PersistentBrainStore {
    fn append(&mut self, event: &StampedEvent) -> Result<(), PortError> {
        self.append_batch(std::slice::from_ref(event))
    }

    fn replay_from(&self, from_seq: CausalSeq) -> Result<Vec<StampedEvent>, PortError> {
        let mut out: Vec<StampedEvent> = Vec::new();
        for (_from, to, _sz, seg_path) in list_archive_segments_strict(&self.archive_dir)? {
            if to < from_seq.0 {
                continue;
            }
            let wal = WalStore::open_strict(&seg_path)?;
            let evs = wal.replay_from(from_seq)?;
            for ev in evs {
                match out.last() {
                    None => out.push(ev),
                    Some(prev) if ev.seq == prev.seq.next() => out.push(ev),
                    Some(prev) if ev.seq <= prev.seq => {} // deduplicate overlapping crash-retry segment
                    Some(prev) => {
                        return Err(store_err(format!(
                            "sequence gap in archive replay: expected {}, got {}",
                            prev.seq.next().0,
                            ev.seq.0
                        )));
                    }
                }
            }
        }
        let active_from = out.last().map(|e| e.seq.next()).unwrap_or(from_seq);
        let tail = self.wal.replay_from(active_from)?;
        for ev in tail {
            if let Some(prev) = out.last() {
                if ev.seq != prev.seq.next() {
                    return Err(store_err(format!(
                        "sequence gap between archive seq {} and active WAL seq {}",
                        prev.seq.0, ev.seq.0
                    )));
                }
            }
            out.push(ev);
        }
        Ok(out)
    }
}
