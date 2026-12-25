//! Append-only, CRC-32C framed Write-Ahead Log (`wal.log`) implementing `EventLogPort`.
//!
//! Guarantees:
//! - Strict header magic + format version + CRC-32C check.
//! - Per-record magic (`EVR1`), length bound, `CausalSeq`, payload, and CRC-32C check.
//! - Strictly monotonic contiguous `CausalSeq` (`seq >= 1`, `seq == prev + 1`).
//! - Explicit crash recovery for torn EOF tails (`open_recover`), while failing closed
//!   on mid-log corruption (zero silent data loss!).
//! - Durable `flush()` + `sync_data()` on appends, atomic rollback on failed `append_batch`.
//! - O(1) seek cursor via `replay_batch(from_seq, max_events)`.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use ultron_contracts::{CausalSeq, EventLogPort, PortError, StampedEvent};

use crate::codec::{
    FORMAT_VERSION, LEGACY_FORMAT_VERSION, MAX_FRAME_BYTES, decode_stamped_event_with_version,
    encode_stamped_event,
};
use crate::crc::crc32c;

const WAL_MAGIC: &[u8; 8] = b"ULTRWAL1";
const FRAME_MAGIC: &[u8; 4] = b"EVR1";
const WAL_HEADER_LEN: usize = 16;
const FRAME_OVERHEAD: usize = 4 + 4 + 8 + 4; // magic + payload_len + seq + crc32c

fn wal_err(detail: impl Into<String>) -> PortError {
    PortError {
        adapter: "ultron-store:wal".to_string(),
        detail: detail.into(),
    }
}

/// Explicit outcome of opening a WAL file (never silently hides torn-tail truncation).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecoveryReport {
    pub valid_events: usize,
    pub truncated_bytes: u64,
    pub corrupt_tail_detected: bool,
    pub first_seq: Option<CausalSeq>,
    pub last_seq: Option<CausalSeq>,
}

/// Durable append-only WAL file backed by Castagnoli CRC-32C framed binary records.
pub struct WalStore {
    path: PathBuf,
    file: Option<File>,
    wal_version: u32,
    base_seq: Option<CausalSeq>,
    last_seq: CausalSeq,
    next_write_offset: u64,
    /// `offsets[i]` is the byte offset of sequence `base_seq + i`.
    offsets: Vec<u64>,
    recovery: RecoveryReport,
}

impl WalStore {
    /// Opens (or creates) a WAL file, truncating strictly a torn EOF tail if present
    /// and recording the truncation explicitly inside `RecoveryReport`.
    pub fn open_recover(path: impl AsRef<Path>) -> Result<(Self, RecoveryReport), PortError> {
        Self::open_inner(path.as_ref(), true)
    }

    /// Opens (or creates) a WAL file in strict mode: fails closed on ANY CRC or tail tear.
    pub fn open_strict(path: impl AsRef<Path>) -> Result<Self, PortError> {
        Self::open_inner(path.as_ref(), false).map(|(w, _)| w)
    }

    fn open_inner(path: &Path, allow_tail_recovery: bool) -> Result<(Self, RecoveryReport), PortError> {
        let existed = path.exists();
        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open(path)
            .map_err(|e| wal_err(format!("open '{}' failed: {}", path.display(), e)))?;

        let file_len = file
            .metadata()
            .map_err(|e| wal_err(format!("stat '{}' failed: {}", path.display(), e)))?
            .len();

        if !existed {
            let hdr = build_wal_header();
            file.write_all(&hdr)
                .map_err(|e| wal_err(format!("write WAL header failed: {}", e)))?;
            file.flush()
                .map_err(|e| wal_err(format!("flush WAL header failed: {}", e)))?;
            file.sync_all()
                .map_err(|e| wal_err(format!("sync WAL header failed: {}", e)))?;
            let report = RecoveryReport::default();
            return Ok((
                Self {
                    path: path.to_path_buf(),
                    file: Some(file),
                    wal_version: FORMAT_VERSION,
                    base_seq: None,
                    last_seq: CausalSeq::ZERO,
                    next_write_offset: WAL_HEADER_LEN as u64,
                    offsets: Vec::new(),
                    recovery: report.clone(),
                },
                report,
            ));
        }

        if file_len < WAL_HEADER_LEN as u64 {
            return Err(wal_err(format!(
                "WAL header truncated/invalid ({} bytes < {})",
                file_len, WAL_HEADER_LEN
            )));
        }

        file.seek(SeekFrom::Start(0))
            .map_err(|e| wal_err(format!("seek header failed: {}", e)))?;
        let mut hdr = [0u8; WAL_HEADER_LEN];
        file.read_exact(&mut hdr)
            .map_err(|e| wal_err(format!("read WAL header failed: {}", e)))?;
        let wal_version = validate_wal_header(&hdr)?;

        let mut offset = WAL_HEADER_LEN as u64;
        let mut base_seq: Option<CausalSeq> = None;
        let mut last_seq = CausalSeq::ZERO;
        let mut offsets = Vec::new();
        let mut truncated_bytes = 0u64;
        let mut corrupt_tail_detected = false;

        while offset < file_len {
            let remaining = file_len - offset;
            if remaining < FRAME_OVERHEAD as u64 {
                if !allow_tail_recovery {
                    return Err(wal_err(format!(
                        "truncated WAL frame tail at offset {} ({} remaining bytes)",
                        offset, remaining
                    )));
                }
                corrupt_tail_detected = true;
                truncated_bytes = remaining;
                break;
            }

            file.seek(SeekFrom::Start(offset))
                .map_err(|e| wal_err(format!("seek frame {} failed: {}", offset, e)))?;
            let mut fhdr = [0u8; 16];
            file.read_exact(&mut fhdr)
                .map_err(|e| wal_err(format!("read frame header failed: {}", e)))?;

            let magic_ok = &fhdr[0..4] == FRAME_MAGIC;
            let payload_len = u32::from_le_bytes([fhdr[4], fhdr[5], fhdr[6], fhdr[7]]) as usize;
            let seq_val = u64::from_le_bytes([
                fhdr[8], fhdr[9], fhdr[10], fhdr[11], fhdr[12], fhdr[13], fhdr[14], fhdr[15],
            ]);

            if !magic_ok || payload_len > MAX_FRAME_BYTES {
                if has_later_frame_magic(&mut file, offset.saturating_add(4), file_len)? {
                    return Err(wal_err(format!(
                        "mid-log corruption detected at offset {} (bad magic/length before later EVR1 frame)",
                        offset
                    )));
                }
                if !allow_tail_recovery {
                    return Err(wal_err(format!(
                        "corrupt WAL frame header at offset {}",
                        offset
                    )));
                }
                corrupt_tail_detected = true;
                truncated_bytes = remaining;
                break;
            }

            let frame_len = (FRAME_OVERHEAD + payload_len) as u64;
            if offset.saturating_add(frame_len) > file_len {
                // Mid-log `payload_len` bit-flip guard: if another EVR1 frame exists after this
                // header, fail closed instead of silently truncating valid subsequent records!
                if has_later_frame_magic(&mut file, offset.saturating_add(4), file_len)? {
                    return Err(wal_err(format!(
                        "mid-log corruption detected at offset {} (inflated payload_len={} before later EVR1 frame)",
                        offset, payload_len
                    )));
                }
                if !allow_tail_recovery {
                    return Err(wal_err(format!(
                        "partial WAL frame at offset {} (need {}, have {})",
                        offset, frame_len, remaining
                    )));
                }
                corrupt_tail_detected = true;
                truncated_bytes = remaining;
                break;
            }

            let mut payload = vec![0u8; payload_len];
            file.read_exact(&mut payload)
                .map_err(|e| wal_err(format!("read frame payload failed: {}", e)))?;
            let mut crc_bytes = [0u8; 4];
            file.read_exact(&mut crc_bytes)
                .map_err(|e| wal_err(format!("read frame crc failed: {}", e)))?;
            let stored_crc = u32::from_le_bytes(crc_bytes);
            let computed_crc = frame_crc(&fhdr, &payload);

            if stored_crc != computed_crc {
                let after = offset.saturating_add(frame_len);
                if after < file_len && has_later_frame_magic(&mut file, after, file_len)? {
                    return Err(wal_err(format!(
                        "mid-log CRC-32C failure at offset {} (expected 0x{:08X}, got 0x{:08X})",
                        offset, computed_crc, stored_crc
                    )));
                }
                if !allow_tail_recovery {
                    return Err(wal_err(format!(
                        "CRC-32C mismatch at EOF frame offset {} (expected 0x{:08X}, got 0x{:08X})",
                        offset, computed_crc, stored_crc
                    )));
                }
                corrupt_tail_detected = true;
                truncated_bytes = remaining;
                break;
            }

            let decoded = decode_stamped_event_with_version(&payload, wal_version)?;
            if decoded.seq.0 != seq_val || seq_val == 0 {
                return Err(wal_err(format!(
                    "frame seq mismatch at offset {} (header {}, payload {})",
                    offset, seq_val, decoded.seq.0
                )));
            }
            if let Some(_b) = base_seq {
                let expected = last_seq.next();
                if decoded.seq != expected {
                    return Err(wal_err(format!(
                        "non-contiguous CausalSeq in WAL: expected {}, found {}",
                        expected.0, decoded.seq.0
                    )));
                }
            } else {
                base_seq = Some(decoded.seq);
            }
            last_seq = decoded.seq;
            offsets.push(offset);
            offset = offset.saturating_add(frame_len);
        }

        if corrupt_tail_detected {
            file.set_len(offset)
                .map_err(|e| wal_err(format!("truncate torn WAL tail failed: {}", e)))?;
            file.sync_all()
                .map_err(|e| wal_err(format!("sync truncated WAL failed: {}", e)))?;
        }

        let report = RecoveryReport {
            valid_events: offsets.len(),
            truncated_bytes,
            corrupt_tail_detected,
            first_seq: base_seq,
            last_seq: if offsets.is_empty() {
                None
            } else {
                Some(last_seq)
            },
        };
        Ok((
            Self {
                path: path.to_path_buf(),
                file: Some(file),
                wal_version,
                base_seq,
                last_seq,
                next_write_offset: offset,
                offsets,
                recovery: report.clone(),
            },
            report,
        ))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn recovery_report(&self) -> &RecoveryReport {
        &self.recovery
    }

    pub fn len(&self) -> usize {
        self.offsets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.offsets.is_empty()
    }

    pub fn first_seq(&self) -> Option<CausalSeq> {
        self.base_seq
    }

    pub fn last_seq(&self) -> Option<CausalSeq> {
        if self.offsets.is_empty() {
            None
        } else {
            Some(self.last_seq)
        }
    }

    pub fn wal_version(&self) -> u32 {
        self.wal_version
    }

    /// Appends a batch of contiguous events with a single durable `sync_data()`.
    /// Fails closed if `self.wal_version != FORMAT_VERSION` to prevent silent v1/v2 frame mixing.
    pub fn append_batch(&mut self, events: &[StampedEvent]) -> Result<(), PortError> {
        if events.is_empty() {
            return Ok(());
        }
        if self.wal_version != FORMAT_VERSION {
            return Err(wal_err(format!(
                "refusing to append v{} frames to legacy v{} WAL; compact/migrate to v{} first",
                FORMAT_VERSION, self.wal_version, FORMAT_VERSION
            )));
        }
        let mut expected_next = self.base_seq.map(|_| self.last_seq.next());
        let mut frames = Vec::with_capacity(events.len());
        for ev in events {
            if ev.seq.0 == 0 {
                return Err(wal_err("CausalSeq(0) cannot be appended to WAL"));
            }
            if let Some(exp) = expected_next {
                if ev.seq != exp {
                    return Err(wal_err(format!(
                        "non-contiguous CausalSeq append: expected {}, got {}",
                        exp.0, ev.seq.0
                    )));
                }
            }
            expected_next = Some(ev.seq.next());
            let payload = encode_stamped_event(ev)?;
            if payload.len() > MAX_FRAME_BYTES {
                return Err(wal_err(format!(
                    "encoded event {} exceeds MAX_FRAME_BYTES ({})",
                    ev.seq.0, MAX_FRAME_BYTES
                )));
            }
            frames.push((ev.seq, encode_frame(ev.seq, &payload)));
        }

        let start_offset = self.next_write_offset;
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| wal_err("WAL file handle is closed"))?;
        if let Err(e) = file.seek(SeekFrom::Start(start_offset)) {
            return Err(wal_err(format!("seek append failed: {}", e)));
        }
        let mut cur_offset = start_offset;
        let mut new_offsets = Vec::with_capacity(frames.len());
        for (_, frame) in &frames {
            if let Err(e) = file.write_all(frame) {
                let _ = file.set_len(start_offset);
                let _ = file.sync_all();
                return Err(wal_err(format!("WAL write_all failed (rolled back): {}", e)));
            }
            new_offsets.push(cur_offset);
            cur_offset = cur_offset.saturating_add(frame.len() as u64);
        }
        if let Err(e) = file.flush() {
            let _ = file.set_len(start_offset);
            let _ = file.sync_all();
            return Err(wal_err(format!("WAL flush failed (rolled back): {}", e)));
        }
        if let Err(e) = file.sync_data() {
            let _ = file.set_len(start_offset);
            let _ = file.sync_all();
            return Err(wal_err(format!("WAL sync_data failed (rolled back): {}", e)));
        }

        if self.base_seq.is_none() {
            self.base_seq = frames.first().map(|(s, _)| *s);
        }
        if let Some((s, _)) = frames.last() {
            self.last_seq = *s;
        }
        self.next_write_offset = cur_offset;
        self.offsets.extend(new_offsets);
        Ok(())
    }

    /// Streams at most `max_events` verified events starting at `>= from_seq` in O(batch) I/O.
    pub fn replay_batch(
        &self,
        from_seq: CausalSeq,
        max_events: usize,
    ) -> Result<Vec<StampedEvent>, PortError> {
        if max_events == 0 || self.offsets.is_empty() {
            return Ok(Vec::new());
        }
        let Some(base) = self.base_seq else {
            return Ok(Vec::new());
        };
        let start_idx = if from_seq.0 <= base.0 {
            0usize
        } else {
            let delta = from_seq.0 - base.0;
            match usize::try_from(delta) {
                Ok(i) if i < self.offsets.len() => i,
                _ => return Ok(Vec::new()),
            }
        };
        let end_idx = start_idx.saturating_add(max_events).min(self.offsets.len());

        let mut reader = File::open(&self.path)
            .map_err(|e| wal_err(format!("open WAL reader failed: {}", e)))?;
        reader
            .seek(SeekFrom::Start(self.offsets[start_idx]))
            .map_err(|e| wal_err(format!("seek WAL reader failed: {}", e)))?;

        let mut out = Vec::with_capacity(end_idx - start_idx);
        for idx in start_idx..end_idx {
            let expected_seq = CausalSeq(base.0.saturating_add(idx as u64));
            let mut fhdr = [0u8; 16];
            reader
                .read_exact(&mut fhdr)
                .map_err(|e| wal_err(format!("read frame header failed: {}", e)))?;
            if &fhdr[0..4] != FRAME_MAGIC {
                return Err(wal_err(format!(
                    "corrupt WAL magic during replay at seq {}",
                    expected_seq.0
                )));
            }
            let payload_len = u32::from_le_bytes([fhdr[4], fhdr[5], fhdr[6], fhdr[7]]) as usize;
            if payload_len > MAX_FRAME_BYTES {
                return Err(wal_err("WAL frame length exceeds MAX_FRAME_BYTES on replay"));
            }
            let seq_val = u64::from_le_bytes([
                fhdr[8], fhdr[9], fhdr[10], fhdr[11], fhdr[12], fhdr[13], fhdr[14], fhdr[15],
            ]);
            let mut payload = vec![0u8; payload_len];
            reader
                .read_exact(&mut payload)
                .map_err(|e| wal_err(format!("read payload failed: {}", e)))?;
            let mut crc_bytes = [0u8; 4];
            reader
                .read_exact(&mut crc_bytes)
                .map_err(|e| wal_err(format!("read crc failed: {}", e)))?;
            let stored_crc = u32::from_le_bytes(crc_bytes);
            let computed_crc = frame_crc(&fhdr, &payload);
            if stored_crc != computed_crc {
                return Err(wal_err(format!(
                    "CRC-32C mismatch replaying seq {} (expected 0x{:08X}, got 0x{:08X})",
                    expected_seq.0, computed_crc, stored_crc
                )));
            }
            let ev = decode_stamped_event_with_version(&payload, self.wal_version)?;
            if ev.seq.0 != seq_val || ev.seq != expected_seq {
                return Err(wal_err(format!(
                    "seq mismatch replaying WAL (expected {}, header {}, payload {})",
                    expected_seq.0, seq_val, ev.seq.0
                )));
            }
            out.push(ev);
        }
        Ok(out)
    }

    /// Atomically replaces the WAL file with a fresh empty WAL (used strictly after a
    /// verified snapshot has been fsynced and atomically renamed into place!).
    pub fn reset_empty_atomic(&mut self) -> Result<(), PortError> {
        let tmp_path = temp_wal_path(&self.path);
        let mut tmp = OpenOptions::new()
            .create(true)
            .truncate(true)
            .read(true)
            .write(true)
            .open(&tmp_path)
            .map_err(|e| wal_err(format!("create temp WAL failed: {}", e)))?;
        let write_res: Result<(), PortError> = (|| {
            tmp.write_all(&build_wal_header())
                .map_err(|e| wal_err(format!("write temp WAL header failed: {}", e)))?;
            tmp.flush()
                .map_err(|e| wal_err(format!("flush temp WAL failed: {}", e)))?;
            tmp.sync_all()
                .map_err(|e| wal_err(format!("sync temp WAL failed: {}", e)))?;
            Ok(())
        })();
        drop(tmp);
        if let Err(e) = write_res {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(e);
        }

        // Close existing file handle before atomic rename (required on Windows NTFS).
        drop(self.file.take());
        if let Err(rename_err) = std::fs::rename(&tmp_path, &self.path) {
            let _ = std::fs::remove_file(&tmp_path);
            self.file = OpenOptions::new().read(true).write(true).open(&self.path).ok();
            return Err(wal_err(format!(
                "atomic WAL rename '{}' -> '{}' failed: {}",
                tmp_path.display(),
                self.path.display(),
                rename_err
            )));
        }
        // Reset in-memory cursor immediately after rename succeeds so reopen errors never leave stale state.
        self.base_seq = None;
        self.wal_version = FORMAT_VERSION;
        self.last_seq = CausalSeq::ZERO;
        self.next_write_offset = WAL_HEADER_LEN as u64;
        self.offsets.clear();
        self.recovery = RecoveryReport::default();
        sync_parent_dir(&self.path);
        let reopened = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.path)
            .map_err(|e| wal_err(format!("reopen compacted WAL failed: {}", e)))?;
        self.file = Some(reopened);
        Ok(())
    }
}

pub(crate) fn copy_file_synced(src: &Path, dst: &Path) -> Result<(), PortError> {
    let mut inp = File::open(src)
        .map_err(|e| wal_err(format!("open archive source '{}' failed: {}", src.display(), e)))?;
    let mut out = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(dst)
        .map_err(|e| wal_err(format!("create archive temp '{}' failed: {}", dst.display(), e)))?;
    let res: Result<(), PortError> = (|| {
        std::io::copy(&mut inp, &mut out)
            .map_err(|e| wal_err(format!("copy archive WAL failed: {}", e)))?;
        out.flush()
            .map_err(|e| wal_err(format!("flush archive WAL failed: {}", e)))?;
        out.sync_all()
            .map_err(|e| wal_err(format!("sync archive WAL failed: {}", e)))?;
        Ok(())
    })();
    drop(out);
    if let Err(e) = res {
        let _ = std::fs::remove_file(dst);
        return Err(e);
    }
    Ok(())
}

pub(crate) fn sync_parent_dir(path: &Path) {
    #[cfg(unix)]
    {
        if let Some(parent) = path.parent() {
            if let Ok(dir) = File::open(parent) {
                let _ = dir.sync_all();
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

impl EventLogPort for WalStore {
    fn append(&mut self, event: &StampedEvent) -> Result<(), PortError> {
        self.append_batch(std::slice::from_ref(event))
    }

    fn replay_from(&self, from_seq: CausalSeq) -> Result<Vec<StampedEvent>, PortError> {
        self.replay_batch(from_seq, self.offsets.len())
    }
}

fn build_wal_header() -> [u8; WAL_HEADER_LEN] {
    let mut hdr = [0u8; WAL_HEADER_LEN];
    hdr[0..8].copy_from_slice(WAL_MAGIC);
    hdr[8..12].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
    let crc = crc32c(&hdr[0..12]);
    hdr[12..16].copy_from_slice(&crc.to_le_bytes());
    hdr
}

fn validate_wal_header(hdr: &[u8; WAL_HEADER_LEN]) -> Result<u32, PortError> {
    if &hdr[0..8] != WAL_MAGIC {
        return Err(wal_err("invalid WAL magic bytes"));
    }
    let ver = u32::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]);
    if ver != FORMAT_VERSION && ver != 2 && ver != LEGACY_FORMAT_VERSION {
        return Err(wal_err(format!(
            "unsupported WAL format version {} (expected {}, 2, or {})",
            ver, LEGACY_FORMAT_VERSION, FORMAT_VERSION
        )));
    }
    let stored_crc = u32::from_le_bytes([hdr[12], hdr[13], hdr[14], hdr[15]]);
    let computed_crc = crc32c(&hdr[0..12]);
    if stored_crc != computed_crc {
        return Err(wal_err(format!(
            "WAL header CRC-32C mismatch (expected 0x{:08X}, got 0x{:08X})",
            computed_crc, stored_crc
        )));
    }
    Ok(ver)
}

fn encode_frame(seq: CausalSeq, payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(FRAME_OVERHEAD + payload.len());
    frame.extend_from_slice(FRAME_MAGIC);
    frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    frame.extend_from_slice(&seq.0.to_le_bytes());
    let crc = frame_crc(&frame, payload);
    frame.extend_from_slice(payload);
    frame.extend_from_slice(&crc.to_le_bytes());
    frame
}

fn frame_crc(header_16: &[u8], payload: &[u8]) -> u32 {
    let c1 = crc32c(header_16);
    crate::crc::crc32c_update(c1, payload)
}

fn has_later_frame_magic(file: &mut File, start: u64, file_len: u64) -> Result<bool, PortError> {
    if start >= file_len {
        return Ok(false);
    }
    file.seek(SeekFrom::Start(start))
        .map_err(|e| wal_err(format!("seek scan failed: {}", e)))?;
    let mut buf = [0u8; 4096];
    let mut overlap = [0u8; 3];
    let mut overlap_len = 0usize;
    let mut pos = start;
    while pos < file_len {
        let to_read = ((file_len - pos) as usize).min(buf.len());
        let n = file
            .read(&mut buf[..to_read])
            .map_err(|e| wal_err(format!("scan read failed: {}", e)))?;
        if n == 0 {
            break;
        }
        let mut window = Vec::with_capacity(overlap_len + n);
        window.extend_from_slice(&overlap[..overlap_len]);
        window.extend_from_slice(&buf[..n]);
        if window.windows(4).any(|w| w == FRAME_MAGIC) {
            return Ok(true);
        }
        let tail = window.len().min(3);
        overlap[..tail].copy_from_slice(&window[window.len() - tail..]);
        overlap_len = tail;
        pos = pos.saturating_add(n as u64);
    }
    Ok(false)
}

fn temp_wal_path(path: &Path) -> PathBuf {
    static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut p = path.as_os_str().to_os_string();
    p.push(format!(".compact.{}.{}.tmp", pid, seq));
    PathBuf::from(p)
}
