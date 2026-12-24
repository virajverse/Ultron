//! Outer-ring durable persistence crate for the ULTRON Brain Kernel (`docs/05 §1`).
//!
//! Strictly outside `#![no_std]` `ultron-contracts` and `ultron-core`:
//! - Zero external crates (`std` only + `ultron-contracts` + `ultron-core`).
//! - Implements `EventLogPort` over a Castagnoli CRC-32C framed append-only WAL.
//! - Provides atomic, SHA-256 + CRC-32C verified checkpoint snapshots and compaction.
//! - Preserves exact bit-level `BrainKernel::state_digest_hex()` across restarts.

#![forbid(unsafe_code)]

pub mod codec;
pub mod crc;
pub mod snapshot;
pub mod wal;

use std::fs;
use std::path::{Path, PathBuf};

use ultron_contracts::{
    CausalSeq, EventLogPort, FaultSeverity, HealthFault, MonotonicTick, PortError, StampedEvent,
    ct_eq_bytes,
};
use ultron_core::{BrainKernel, InnatePriors};

pub use codec::{FORMAT_VERSION, decode_stamped_event, encode_stamped_event};
pub use crc::{crc32c, crc32c_update};
pub use snapshot::{VerifiedSnapshot, load_snapshot_verified, save_snapshot_atomic};
pub use wal::{RecoveryReport, WalStore};

const WAL_FILENAME: &str = "wal.log";
const SNAPSHOT_FILENAME: &str = "snapshot.bin";

fn store_err(detail: impl Into<String>) -> PortError {
    PortError {
        adapter: "ultron-store".to_string(),
        detail: detail.into(),
    }
}

/// High-level durable Brain store owning `wal.log` and `snapshot.bin` inside one directory.
pub struct PersistentBrainStore {
    dir: PathBuf,
    wal: WalStore,
    snapshot_path: PathBuf,
    snapshot_seq: Option<CausalSeq>,
    recovery_report: RecoveryReport,
}

impl PersistentBrainStore {
    /// Opens or creates a persistent store directory, recovering a torn WAL EOF tail
    /// explicitly (check `recovery_report()` or `recovery_faults()` to route to `HealthSinkPort`).
    pub fn open(dir: impl AsRef<Path>) -> Result<(Self, RecoveryReport), PortError> {
        let dir_path = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir_path)
            .map_err(|e| store_err(format!("create_dir_all '{}' failed: {}", dir_path.display(), e)))?;
        let wal_path = dir_path.join(WAL_FILENAME);
        let snapshot_path = dir_path.join(SNAPSHOT_FILENAME);
        let (wal, recovery_report) = WalStore::open_recover(&wal_path)?;
        let snapshot_seq = if snapshot_path.exists() {
            Some(load_snapshot_verified(&snapshot_path)?.created_at_seq)
        } else {
            None
        };
        Ok((
            Self {
                dir: dir_path,
                wal,
                snapshot_path,
                snapshot_seq,
                recovery_report: recovery_report.clone(),
            },
            recovery_report,
        ))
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

    pub fn recovery_report(&self) -> &RecoveryReport {
        &self.recovery_report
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
    /// duplicates relative to any previously compacted snapshot sequence.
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
        self.wal.append_batch(events)
    }

    /// Streams at most `max_events` verified WAL entries starting at `>= from_seq`.
    pub fn replay_batch(
        &self,
        from_seq: CausalSeq,
        max_events: usize,
    ) -> Result<Vec<StampedEvent>, PortError> {
        self.wal.replay_batch(from_seq, max_events)
    }

    /// Merges any existing verified snapshot baseline with the WAL tail, checks digest parity
    /// against `brain`, and atomically writes `snapshot.bin`.
    pub fn save_snapshot(
        &self,
        priors: &InnatePriors,
        brain: &BrainKernel,
    ) -> Result<VerifiedSnapshot, PortError> {
        let combined = self.collect_full_verified_events()?;
        save_snapshot_atomic(&self.snapshot_path, priors, brain, &combined)
    }

    /// Saves a verified atomic snapshot FIRST, then compacts `wal.log` to an empty WAL
    /// (crash-safe ordering: if killed before rename, old snapshot + WAL stay intact!).
    pub fn save_snapshot_and_compact(
        &mut self,
        priors: &InnatePriors,
        brain: &BrainKernel,
    ) -> Result<VerifiedSnapshot, PortError> {
        let snap = self.save_snapshot(priors, brain)?;
        self.wal.reset_empty_atomic()?;
        self.snapshot_seq = Some(snap.created_at_seq);
        self.recovery_report = RecoveryReport::default();
        Ok(snap)
    }

    /// Restores and cryptographically verifies `BrainKernel` from `snapshot.bin` (if present)
    /// plus any subsequent contiguous WAL entries.
    pub fn restore_brain(
        &self,
        fallback_priors: InnatePriors,
    ) -> Result<(BrainKernel, Vec<StampedEvent>), PortError> {
        if self.snapshot_path.exists() {
            let snap = load_snapshot_verified(&self.snapshot_path)?;
            let baseline_brain =
                BrainKernel::replay_from_log(snap.priors.clone(), &snap.events).map_err(|e| {
                    store_err(format!("snapshot baseline replay failed: {:?}", e))
                })?;
            let baseline_digest = baseline_brain.state_digest_hex();
            if !ct_eq_bytes(
                baseline_digest.as_bytes(),
                snap.state_digest_hex.as_bytes(),
            ) {
                return Err(store_err(format!(
                    "snapshot digest verification failed (stored {}, replayed {})",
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
            let mut combined = snap.events;
            combined.extend(tail);
            let brain = BrainKernel::replay_from_log(snap.priors, &combined)
                .map_err(|e| store_err(format!("post-snapshot replay failed: {:?}", e)))?;
            Ok((brain, combined))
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

    fn collect_full_verified_events(&self) -> Result<Vec<StampedEvent>, PortError> {
        if self.snapshot_path.exists() {
            let snap = load_snapshot_verified(&self.snapshot_path)?;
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
            let mut combined = snap.events;
            combined.extend(tail);
            Ok(combined)
        } else {
            self.wal.replay_from(CausalSeq(1))
        }
    }
}

impl EventLogPort for PersistentBrainStore {
    fn append(&mut self, event: &StampedEvent) -> Result<(), PortError> {
        self.append_batch(std::slice::from_ref(event))
    }

    fn replay_from(&self, from_seq: CausalSeq) -> Result<Vec<StampedEvent>, PortError> {
        if self.snapshot_path.exists() {
            let snap = load_snapshot_verified(&self.snapshot_path)?;
            let mut out: Vec<StampedEvent> = snap
                .events
                .into_iter()
                .filter(|e| e.seq.0 >= from_seq.0)
                .collect();
            let tail_from = if from_seq.0 > snap.created_at_seq.0 {
                from_seq
            } else {
                snap.created_at_seq.next()
            };
            let tail = self.wal.replay_from(tail_from)?;
            out.extend(tail);
            Ok(out)
        } else {
            self.wal.replay_from(from_seq)
        }
    }
}
