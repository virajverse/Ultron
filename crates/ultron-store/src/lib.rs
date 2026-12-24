//! Outer-ring durable persistence crate for the ULTRON Brain Kernel (`docs/05 §1`).
//!
//! Strictly outside `#![no_std]` `ultron-contracts` and `ultron-core`:
//! - Zero external crates (`std` only + `ultron-contracts` + `ultron-core`).
//! - Implements `EventLogPort` over a Castagnoli CRC-32C framed append-only WAL.
//! - Provides bounded, materialized `ULTRSNP2` snapshots (constant live-state size!)
//!   with legacy `ULTRSNP1` read compatibility.
//! - Rotates compacted WAL segments into `archive/wal-<from>-<to>.log` with retention caps.
//! - Maintains a disk-backed binary inverted token index (`memory_index.bin`) for unbiased
//!   long-term memory search across cold restarts.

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
pub use memory_index::{IndexedMemoryDoc, MemoryDocKind, MemorySearchIndex};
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
    max_archived_segments: usize,
    max_archive_bytes: u64,
}

impl PersistentBrainStore {
    /// Opens or creates a persistent store directory, recovering a torn WAL EOF tail
    /// explicitly (check `recovery_report()` or `recovery_faults()` to route to `HealthSinkPort`).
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
        if !wal.is_empty() {
            if let Ok(active_evs) = wal.replay_from(CausalSeq(1)) {
                memory_index.index_events(&active_evs);
            }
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
        self.list_archive_segments().len()
    }

    pub fn archived_total_bytes(&self) -> u64 {
        self.list_archive_segments()
            .into_iter()
            .map(|(_, _, sz, _)| sz)
            .sum()
    }

    /// Unbiased disk-backed long-term memory search across active + archived epochs.
    pub fn search_memory(&self, query: &str, limit: usize) -> Vec<IndexedMemoryDoc> {
        self.memory_index.search(query, limit)
    }

    /// Flushes `memory_index.bin` atomically to disk.
    pub fn flush_memory_index(&self) -> Result<(), PortError> {
        self.memory_index.save_atomic(&self.index_path)
    }

    /// Surfaces any torn-tail truncation as a structured `HealthFault` (`Law 15`: zero silent swallows).
    pub fn recovery_faults(&self, tick: MonotonicTick) -> Vec<HealthFault> {
        if self.recovery_report.corrupt_tail_detected {
            vec![HealthFault {
                subsystem: "ultron-store:wal".to_string(),
                severity: FaultSeverity::Degraded,
                code: "WAL_TAIL_RECOVERED".to_string(),
                detail: format!(
                    "truncated {} bytes from torn WAL tail; {} valid events preserved",
                    self.recovery_report.truncated_bytes, self.recovery_report.valid_events
                ),
                tick,
            }]
        } else {
            Vec::new()
        }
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
    /// Fails closed if `brain` does not match the store's `created_at_seq` or `self_id`.
    pub fn save_snapshot(
        &self,
        priors: &InnatePriors,
        brain: &BrainKernel,
    ) -> Result<VerifiedSnapshot, PortError> {
        let created_at_seq = self
            .wal
            .last_seq()
            .or(self.snapshot_seq)
            .unwrap_or(CausalSeq::ZERO);
        self.verify_brain_matches_store(brain, created_at_seq)?;
        let snap =
            save_materialized_snapshot_atomic(&self.snapshot_path, priors, brain, created_at_seq)?;
        self.memory_index.save_atomic(&self.index_path)?;
        Ok(snap)
    }

    /// Saves a verified materialized `ULTRSNP2` snapshot, persists `memory_index.bin`,
    /// copies the active WAL into a cold segment `archive/wal-<from>-<to>.log`, applies
    /// archive retention caps, and ONLY THEN resets active `wal.log` empty (crash-safe ordering!).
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
        if !active_events.is_empty() {
            self.memory_index.index_events(&active_events);
        }
        let created_at_seq = active_events
            .last()
            .map(|e| e.seq)
            .or(self.snapshot_seq)
            .unwrap_or(CausalSeq::ZERO);
        self.verify_brain_matches_store(brain, created_at_seq)?;

        let snap = save_materialized_snapshot_atomic(
            &self.snapshot_path,
            priors,
            brain,
            created_at_seq,
        )?;
        self.memory_index.save_atomic(&self.index_path)?;

        // Rotate active WAL into immutable cold archive segment before resetting active wal.log.
        if let (Some(first), Some(last)) = (self.wal.first_seq(), self.wal.last_seq()) {
            let seg_name = format!("wal-{:012}-{:012}.log", first.0, last.0);
            let seg_path = self.archive_dir.join(seg_name);
            if !seg_path.exists() {
                let tmp = self.archive_dir.join(format!("wal-{}-{}.tmp", first.0, last.0));
                fs::copy(self.wal.path(), &tmp)
                    .map_err(|e| store_err(format!("archive WAL copy failed: {}", e)))?;
                fs::rename(&tmp, &seg_path).map_err(|e| {
                    let _ = fs::remove_file(&tmp);
                    store_err(format!("archive WAL rename failed: {}", e))
                })?;
            }
            self.prune_archive_segments();
        }

        self.wal.reset_empty_atomic()?;
        self.snapshot_seq = Some(snap.created_at_seq);
        self.recovery_report = RecoveryReport::default();
        Ok(snap)
    }

    /// Restores and cryptographically verifies `BrainKernel` from `snapshot.bin` (`ULTRSNP2`
    /// materialized state or legacy `ULTRSNP1` event list) plus the active WAL tail only!
    pub fn restore_brain(
        &self,
        fallback_priors: InnatePriors,
    ) -> Result<(BrainKernel, Vec<StampedEvent>), PortError> {
        if self.snapshot_path.exists() {
            let snap = load_snapshot_verified(&self.snapshot_path)?;
            let mut brain = if snap.is_materialized {
                BrainKernel::restore_from_state_bytes(&snap.state_bytes, snap.priors.clone())
                    .map_err(|e| store_err(format!("materialized snapshot restore failed: {:?}", e)))?
            } else {
                BrainKernel::replay_from_log(snap.priors.clone(), &snap.events)
                    .map_err(|e| store_err(format!("legacy snapshot replay failed: {:?}", e)))?
            };
            let baseline_digest = brain.state_digest_hex();
            if !ct_eq_bytes(baseline_digest.as_bytes(), snap.state_digest_hex.as_bytes()) {
                return Err(store_err(format!(
                    "snapshot digest verification failed (stored {}, restored {})",
                    snap.state_digest_hex, baseline_digest
                )));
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
        brain: &BrainKernel,
        created_at_seq: CausalSeq,
    ) -> Result<(), PortError> {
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
            let tail = self.wal.replay_from(existing.created_at_seq.next())?;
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
        }
        Ok(())
    }

    fn list_archive_segments(&self) -> Vec<(u64, u64, u64, PathBuf)> {
        let Ok(rd) = fs::read_dir(&self.archive_dir) else {
            return Vec::new();
        };
        let mut segs = Vec::new();
        for entry in rd.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if let Some(rest) = name.strip_prefix("wal-").and_then(|s| s.strip_suffix(".log")) {
                if let Some((a, b)) = rest.split_once('-') {
                    if let (Ok(from), Ok(to)) = (a.parse::<u64>(), b.parse::<u64>()) {
                        let sz = entry.metadata().map(|m| m.len()).unwrap_or(0);
                        segs.push((from, to, sz, path));
                    }
                }
            }
        }
        segs.sort_by_key(|s| (s.0, s.1));
        segs
    }

    fn prune_archive_segments(&self) {
        let mut segs = self.list_archive_segments();
        let mut total_bytes: u64 = segs.iter().map(|s| s.2).sum();
        while !segs.is_empty()
            && (segs.len() > self.max_archived_segments || total_bytes > self.max_archive_bytes)
        {
            let old = segs.remove(0);
            total_bytes = total_bytes.saturating_sub(old.2);
            let _ = fs::remove_file(old.3);
        }
    }
}

impl EventLogPort for PersistentBrainStore {
    fn append(&mut self, event: &StampedEvent) -> Result<(), PortError> {
        self.append_batch(std::slice::from_ref(event))
    }

    fn replay_from(&self, from_seq: CausalSeq) -> Result<Vec<StampedEvent>, PortError> {
        let mut out = Vec::new();
        for (_from, to, _sz, seg_path) in self.list_archive_segments() {
            if to < from_seq.0 {
                continue;
            }
            if let Ok(wal) = WalStore::open_strict(&seg_path) {
                if let Ok(evs) = wal.replay_from(from_seq) {
                    for ev in evs {
                        if out.last().is_none_or(|prev: &StampedEvent| ev.seq > prev.seq) {
                            out.push(ev);
                        }
                    }
                }
            }
        }
        let active_from = out
            .last()
            .map(|e| e.seq.next())
            .unwrap_or(from_seq);
        let tail = self.wal.replay_from(active_from)?;
        out.extend(tail);
        Ok(out)
    }
}
