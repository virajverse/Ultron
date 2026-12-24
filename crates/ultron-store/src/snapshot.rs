//! Atomic, SHA-256 + CRC-32C verified checkpoint snapshot store (`snapshot.bin`).
//!
//! Layout:
//! - Header (136 bytes):
//!   - `b"ULTRSNP1"` (8B)
//!   - `format_version: u32` (4B LE)
//!   - `created_at_seq: u64` (8B LE)
//!   - `created_at_tick: u64` (8B LE)
//!   - `state_digest_hex: [u8; 64]` (64B ASCII hex of `BrainKernel::state_digest_hex()`)
//!   - `payload_len: u64` (8B LE)
//!   - `payload_sha256: [u8; 32]` (32B raw FIPS 180-4 SHA-256 over payload)
//!   - `header_crc32c: u32` (4B LE over bytes 0..132)
//! - Payload:
//!   - `InnatePriors` + `events_count: u64` + length-prefixed `StampedEvent` frames.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ultron_contracts::{
    CausalSeq, MonotonicTick, PortError, Sha256, StampedEvent, ct_eq_bytes,
};
use ultron_core::{BrainKernel, InnatePriors};

use crate::codec::{Decoder, Encoder, FORMAT_VERSION, MAX_FRAME_BYTES};
use crate::crc::crc32c;

const SNAPSHOT_MAGIC: &[u8; 8] = b"ULTRSNP1";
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
    pub created_at_seq: CausalSeq,
    pub created_at_tick: MonotonicTick,
    pub state_digest_hex: String,
    pub priors: InnatePriors,
    pub events: Vec<StampedEvent>,
}

/// Serializes, verifies live replay digest, fsyncs to a temp file, and atomically
/// replaces `path`. Fails closed before touching `path` if the digest disagrees.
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
    let created_at_tick = events.last().map(|e| e.tick).unwrap_or(MonotonicTick::ZERO);
    let digest_bytes = expected_digest.as_bytes();
    if digest_bytes.len() != 64 {
        return Err(snap_err("unexpected SHA-256 hex digest length"));
    }

    let mut enc = Encoder::with_capacity(events.len().saturating_mul(128).min(65536));
    enc.write_priors(priors);
    enc.write_u64(events.len() as u64);
    for ev in events {
        let mut ev_enc = Encoder::new();
        ev_enc.write_stamped_event(ev)?;
        let bytes = ev_enc.finish();
        if bytes.len() > MAX_FRAME_BYTES {
            return Err(snap_err("snapshot event exceeds MAX_FRAME_BYTES"));
        }
        enc.write_u32(bytes.len() as u32);
        enc.write_raw_bytes(&bytes);
    }
    let payload = enc.finish();
    if (payload.len() as u64) > MAX_SNAPSHOT_BYTES {
        return Err(snap_err("snapshot payload exceeds MAX_SNAPSHOT_BYTES"));
    }

    let mut hasher = Sha256::new();
    hasher.update(&payload);
    let payload_sha256 = hasher.finalize();

    let mut hdr = [0u8; SNAPSHOT_HEADER_LEN];
    hdr[0..8].copy_from_slice(SNAPSHOT_MAGIC);
    hdr[8..12].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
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
    tmp.write_all(&hdr)
        .map_err(|e| snap_err(format!("write snapshot header failed: {}", e)))?;
    tmp.write_all(&payload)
        .map_err(|e| snap_err(format!("write snapshot payload failed: {}", e)))?;
    tmp.flush()
        .map_err(|e| snap_err(format!("flush temp snapshot failed: {}", e)))?;
    tmp.sync_all()
        .map_err(|e| snap_err(format!("sync temp snapshot failed: {}", e)))?;
    drop(tmp);

    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        snap_err(format!(
            "atomic rename '{}' -> '{}' failed: {}",
            tmp_path.display(),
            path.display(),
            e
        ))
    })?;

    Ok(VerifiedSnapshot {
        created_at_seq,
        created_at_tick,
        state_digest_hex: expected_digest,
        priors: priors.clone(),
        events: events.to_vec(),
    })
}

/// Loads and cryptographically verifies a snapshot file (`header_crc32c` + `payload_sha256`
/// + exact file length + full `Decoder` validation).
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
    if &hdr[0..8] != SNAPSHOT_MAGIC {
        return Err(snap_err("invalid snapshot magic bytes"));
    }
    let ver = u32::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]);
    if ver != FORMAT_VERSION {
        return Err(snap_err(format!(
            "unsupported snapshot format version {} (expected {})",
            ver, FORMAT_VERSION
        )));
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

    let mut dec = Decoder::new(&payload);
    let priors = dec.read_priors()?;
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
        let ev = crate::codec::decode_stamped_event(ev_bytes)?;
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
        created_at_seq,
        created_at_tick,
        state_digest_hex,
        priors,
        events,
    })
}

fn temp_snapshot_path(path: &Path) -> PathBuf {
    let pid = std::process::id();
    let mut p = path.as_os_str().to_os_string();
    p.push(format!(".{}.tmp", pid));
    PathBuf::from(p)
}
