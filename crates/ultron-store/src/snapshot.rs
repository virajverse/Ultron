//! Atomic, SHA-256 + CRC-32C verified checkpoint snapshot store (`snapshot.bin`).
//!
//! Format `ULTRSNP2` (materialized live state — bounded size independent of total history!):
//! - Header (136 bytes):
//!   - `b"ULTRSNP2"` (8B)
//!   - `format_version: u32` (4B LE, `2`)
//!   - `created_at_seq: u64` (8B LE)
//!   - `created_at_tick: u64` (8B LE)
//!   - `state_digest_hex: [u8; 64]` (64B ASCII hex of `BrainKernel::state_digest_hex()`)
//!   - `payload_len: u64` (8B LE)
//!   - `payload_sha256: [u8; 32]` (32B raw FIPS 180-4 SHA-256 over payload)
//!   - `header_crc32c: u32` (4B LE over bytes 0..132)
//! - Payload:
//!   - `InnatePriors` + `state_len: u64` + `BrainKernel::export_state_bytes()`.
//!
//! Legacy `ULTRSNP1` (full event-list snapshots) remain readable seamlessly for upgrades.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ultron_contracts::{CausalSeq, MonotonicTick, PortError, Sha256, StampedEvent, ct_eq_bytes};
use ultron_core::{BrainKernel, InnatePriors};

use crate::codec::{Decoder, Encoder, FORMAT_VERSION, LEGACY_FORMAT_VERSION, MAX_FRAME_BYTES};
use crate::crc::crc32c;

const SNAPSHOT_MAGIC_V1: &[u8; 8] = b"ULTRSNP1";
const SNAPSHOT_MAGIC_V2: &[u8; 8] = b"ULTRSNP2";
const SNAPSHOT_HEADER_LEN: usize = 136;
const MAX_SNAPSHOT_BYTES: u64 = 256 * 1024 * 1024;

fn snap_err(detail: impl Into<String>) -> PortError {
    PortError {
        adapter: "ultron-store:snapshot".to_string(),
        detail: detail.into(),
    }
}

/// Verified snapshot record returned after passing CRC-32C + SHA-256 checks.
#[derive(Clone, Debug)]
pub struct VerifiedSnapshot {
    pub is_materialized: bool,
    pub created_at_seq: CausalSeq,
    pub created_at_tick: MonotonicTick,
    pub state_digest_hex: String,
    pub priors: InnatePriors,
    /// Populated on `ULTRSNP2` materialized snapshots.
    pub state_bytes: Vec<u8>,
    /// Populated only when reading legacy `ULTRSNP1` event-list snapshots.
    pub events: Vec<StampedEvent>,
}

/// Writes a compact, bounded materialized `ULTRSNP2` snapshot directly from live `BrainKernel`
/// state, verifying round-trip `state_digest_hex()` parity before atomic rename.
pub fn save_materialized_snapshot_atomic(
    path: &Path,
    priors: &InnatePriors,
    brain: &BrainKernel,
    created_at_seq: CausalSeq,
) -> Result<VerifiedSnapshot, PortError> {
    if !priors.epistemic_honesty_baseline || !priors.tier_one_safety_and_integrity_locked {
        return Err(snap_err(
            "refusing to save snapshot with weakened Tier-1 InnatePriors lock flags",
        ));
    }
    if brain.next_seq() != created_at_seq.next() {
        return Err(snap_err(format!(
            "brain next_seq {} does not match created_at_seq {} (expected {})",
            brain.next_seq().0,
            created_at_seq.0,
            created_at_seq.next().0
        )));
    }
    let expected_digest = brain.state_digest_hex();
    let state_bytes = brain.export_state_bytes()?;
    let restored = BrainKernel::restore_from_state_bytes(&state_bytes, priors.clone())
        .map_err(|e| snap_err(format!("snapshot round-trip restore failed: {:?}", e)))?;
    let restored_digest = restored.state_digest_hex();
    if !ct_eq_bytes(expected_digest.as_bytes(), restored_digest.as_bytes()) {
        return Err(snap_err(format!(
            "materialized snapshot digest mismatch before write (live {}, restored {})",
            expected_digest, restored_digest
        )));
    }
    let created_at_tick = brain.last_tick();
    let digest_bytes = expected_digest.as_bytes();
    if digest_bytes.len() != 64 {
        return Err(snap_err("unexpected SHA-256 hex digest length"));
    }

    let mut enc = Encoder::with_capacity(state_bytes.len().saturating_add(256));
    enc.write_priors(priors);
    enc.write_u64(state_bytes.len() as u64);
    enc.write_raw_bytes(&state_bytes);
    let payload = enc.finish();
    if (payload.len() as u64) > MAX_SNAPSHOT_BYTES {
        return Err(snap_err("snapshot payload exceeds MAX_SNAPSHOT_BYTES"));
    }

    write_verified_file(
        path,
        SNAPSHOT_MAGIC_V2,
        FORMAT_VERSION,
        created_at_seq,
        created_at_tick,
        digest_bytes,
        &payload,
    )?;

    Ok(VerifiedSnapshot {
        is_materialized: true,
        created_at_seq,
        created_at_tick,
        state_digest_hex: expected_digest,
        priors: priors.clone(),
        state_bytes,
        events: Vec::new(),
    })
}

/// Backward-compatible snapshot writer (writes `ULTRSNP2` materialized snapshot using the
/// supplied `events` solely to determine `created_at_seq` after verifying digest parity).
pub fn save_snapshot_atomic(
    path: &Path,
    priors: &InnatePriors,
    brain: &BrainKernel,
    events: &[StampedEvent],
) -> Result<VerifiedSnapshot, PortError> {
    let replayed = BrainKernel::replay_from_log(priors.clone(), events)
        .map_err(|e| snap_err(format!("snapshot pre-verify replay failed: {:?}", e)))?;
    let expected_digest = brain.state_digest_hex();
    let replayed_digest = replayed.state_digest_hex();
    if !ct_eq_bytes(expected_digest.as_bytes(), replayed_digest.as_bytes()) {
        return Err(snap_err(format!(
            "snapshot digest mismatch before write (live {}, replayed {})",
            expected_digest, replayed_digest
        )));
    }
    let created_at_seq = events.last().map(|e| e.seq).unwrap_or(CausalSeq::ZERO);
    save_materialized_snapshot_atomic(path, priors, brain, created_at_seq)
}

/// Loads and cryptographically verifies either `ULTRSNP2` (materialized state) or legacy
/// `ULTRSNP1` (full event-list) snapshots (`header_crc32c` + `payload_sha256` + length).
pub fn load_snapshot_verified(path: &Path) -> Result<VerifiedSnapshot, PortError> {
    let mut file = File::open(path)
        .map_err(|e| snap_err(format!("open snapshot '{}' failed: {}", path.display(), e)))?;
    let file_len = file
        .metadata()
        .map_err(|e| snap_err(format!("stat snapshot failed: {}", e)))?
        .len();
    if file_len < SNAPSHOT_HEADER_LEN as u64 {
        return Err(snap_err("snapshot file shorter than header"));
    }

    let mut hdr = [0u8; SNAPSHOT_HEADER_LEN];
    file.read_exact(&mut hdr)
        .map_err(|e| snap_err(format!("read snapshot header failed: {}", e)))?;
    let magic = &hdr[0..8];
    let is_v2 = magic == SNAPSHOT_MAGIC_V2;
    let is_v1 = magic == SNAPSHOT_MAGIC_V1;
    if !is_v2 && !is_v1 {
        return Err(snap_err("invalid snapshot magic bytes"));
    }
    let ver = u32::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]);
    if is_v2 && ver != FORMAT_VERSION && ver != 2 {
        return Err(snap_err(format!(
            "unsupported ULTRSNP2 version {} (expected 2 or {})",
            ver, FORMAT_VERSION
        )));
    }
    if is_v1 && ver != LEGACY_FORMAT_VERSION && ver != 2 && ver != FORMAT_VERSION {
        return Err(snap_err(format!("unsupported ULTRSNP1 version {}", ver)));
    }

    let stored_crc = u32::from_le_bytes([hdr[132], hdr[133], hdr[134], hdr[135]]);
    let computed_crc = crc32c(&hdr[0..132]);
    if stored_crc != computed_crc {
        return Err(snap_err(format!(
            "snapshot header CRC-32C mismatch (expected 0x{:08X}, got 0x{:08X})",
            computed_crc, stored_crc
        )));
    }

    let created_at_seq = CausalSeq(u64::from_le_bytes([
        hdr[12], hdr[13], hdr[14], hdr[15], hdr[16], hdr[17], hdr[18], hdr[19],
    ]));
    let created_at_tick = MonotonicTick(u64::from_le_bytes([
        hdr[20], hdr[21], hdr[22], hdr[23], hdr[24], hdr[25], hdr[26], hdr[27],
    ]));
    let state_digest_hex = String::from_utf8(hdr[28..92].to_vec())
        .map_err(|_| snap_err("snapshot state_digest_hex is not valid UTF-8"))?;
    let payload_len = u64::from_le_bytes([
        hdr[92], hdr[93], hdr[94], hdr[95], hdr[96], hdr[97], hdr[98], hdr[99],
    ]);
    if payload_len > MAX_SNAPSHOT_BYTES {
        return Err(snap_err("snapshot payload exceeds MAX_SNAPSHOT_BYTES"));
    }
    let expected_len = (SNAPSHOT_HEADER_LEN as u64).saturating_add(payload_len);
    if file_len != expected_len {
        return Err(snap_err(format!(
            "snapshot length mismatch (expected {}, found {})",
            expected_len, file_len
        )));
    }
    let stored_sha = &hdr[100..132];

    let mut payload = vec![0u8; payload_len as usize];
    file.read_exact(&mut payload)
        .map_err(|e| snap_err(format!("read snapshot payload failed: {}", e)))?;

    let mut hasher = Sha256::new();
    hasher.update(&payload);
    let computed_sha = hasher.finalize();
    if !ct_eq_bytes(stored_sha, &computed_sha) {
        return Err(snap_err("snapshot payload SHA-256 verification failed"));
    }

    let mut dec = Decoder::new_with_version(&payload, ver);
    let priors = dec.read_priors()?;
    if is_v2 {
        let state_len_u64 = dec.read_u64()?;
        let state_len = usize::try_from(state_len_u64)
            .map_err(|_| snap_err("snapshot state_len overflow"))?;
        let state_bytes = dec.read_raw_bytes(state_len)?.to_vec();
        dec.ensure_eof()?;
        Ok(VerifiedSnapshot {
            is_materialized: true,
            created_at_seq,
            created_at_tick,
            state_digest_hex,
            priors,
            state_bytes,
            events: Vec::new(),
        })
    } else {
        let event_count_u64 = dec.read_u64()?;
        let event_count = usize::try_from(event_count_u64)
            .map_err(|_| snap_err("snapshot event_count overflow"))?;
        let mut events = Vec::with_capacity(event_count.min(4096));
        let mut expected_seq = CausalSeq(1);
        for _ in 0..event_count {
            let ev_len = dec.read_u32()? as usize;
            if ev_len > MAX_FRAME_BYTES {
                return Err(snap_err("snapshot event frame exceeds MAX_FRAME_BYTES"));
            }
            let ev_bytes = dec.read_raw_bytes(ev_len)?;
            let ev = crate::codec::decode_stamped_event_with_version(ev_bytes, ver)?;
            if ev.seq != expected_seq {
                return Err(snap_err(format!(
                    "non-contiguous CausalSeq in snapshot (expected {}, found {})",
                    expected_seq.0, ev.seq.0
                )));
            }
            expected_seq = expected_seq.next();
            events.push(ev);
        }
        dec.ensure_eof()?;
        let last_seq = events.last().map(|e| e.seq).unwrap_or(CausalSeq::ZERO);
        if last_seq != created_at_seq {
            return Err(snap_err(format!(
                "snapshot created_at_seq {} does not match last event seq {}",
                created_at_seq.0, last_seq.0
            )));
        }
        Ok(VerifiedSnapshot {
            is_materialized: false,
            created_at_seq,
            created_at_tick,
            state_digest_hex,
            priors,
            state_bytes: Vec::new(),
            events,
        })
    }
}

fn write_verified_file(
    path: &Path,
    magic: &[u8; 8],
    version: u32,
    created_at_seq: CausalSeq,
    created_at_tick: MonotonicTick,
    digest_bytes: &[u8],
    payload: &[u8],
) -> Result<(), PortError> {
    let mut hasher = Sha256::new();
    hasher.update(payload);
    let payload_sha256 = hasher.finalize();

    let mut hdr = [0u8; SNAPSHOT_HEADER_LEN];
    hdr[0..8].copy_from_slice(magic);
    hdr[8..12].copy_from_slice(&version.to_le_bytes());
    hdr[12..20].copy_from_slice(&created_at_seq.0.to_le_bytes());
    hdr[20..28].copy_from_slice(&created_at_tick.0.to_le_bytes());
    hdr[28..92].copy_from_slice(digest_bytes);
    hdr[92..100].copy_from_slice(&(payload.len() as u64).to_le_bytes());
    hdr[100..132].copy_from_slice(&payload_sha256);
    let header_crc = crc32c(&hdr[0..132]);
    hdr[132..136].copy_from_slice(&header_crc.to_le_bytes());

    let tmp_path = temp_snapshot_path(path);
    let mut tmp = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&tmp_path)
        .map_err(|e| snap_err(format!("create temp snapshot failed: {}", e)))?;
    let write_res: Result<(), PortError> = (|| {
        tmp.write_all(&hdr)
            .map_err(|e| snap_err(format!("write snapshot header failed: {}", e)))?;
        tmp.write_all(payload)
            .map_err(|e| snap_err(format!("write snapshot payload failed: {}", e)))?;
        tmp.flush()
            .map_err(|e| snap_err(format!("flush temp snapshot failed: {}", e)))?;
        tmp.sync_all()
            .map_err(|e| snap_err(format!("sync temp snapshot failed: {}", e)))?;
        Ok(())
    })();
    drop(tmp);
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }

    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        snap_err(format!(
            "atomic rename '{}' -> '{}' failed: {}",
            tmp_path.display(),
            path.display(),
            e
        ))
    })?;
    crate::wal::sync_parent_dir(path);
    Ok(())
}

fn temp_snapshot_path(path: &Path) -> PathBuf {
    static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut p = path.as_os_str().to_os_string();
    p.push(format!(".{}.{}.tmp", pid, seq));
    PathBuf::from(p)
}
