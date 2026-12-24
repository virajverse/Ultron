//! Disk-backed pure-Rust binary inverted token index (`memory_index.bin`, `ULTRIDX1`).
//!
//! - Zero external crates, zero `#![allow(unsafe_code)]`, atomic write+sync+rename.
//! - Indexes episodes (both successes AND failures/mismatches/unknowns!), compressed
//!   summaries, entities, causal principles, contradictions, and health faults.
//! - Unbiased retrieval: NEVER filters out failures or contradictions; returns typed
//!   `kind` + `outcome_status` + `seq` (pointing to archived WAL segment if needed).
//! - Survives cold restarts cleanly without retaining old raw WAL events in RAM.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ultron_contracts::{
    BinDecoder, BinEncoder, CausalSeq, EpisodeOutcomeKind, KernelEvent, MonotonicTick, PortError,
    StampedEvent,
};

use crate::crc::crc32c;

const INDEX_MAGIC: &[u8; 8] = b"ULTRIDX1";
const INDEX_VERSION: u32 = 1;
const INDEX_HEADER_LEN: usize = 20; // magic(8) + ver(4) + payload_len(4) + crc32c(4)
const MAX_INDEX_DOCS: usize = 200_000;
const MAX_INDEX_TOKENS: usize = 32_768;
const MAX_SNIPPET_BYTES: usize = 240;

fn idx_err(detail: impl Into<String>) -> PortError {
    PortError {
        adapter: "ultron-store:memory_index".to_string(),
        detail: detail.into(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryDocKind {
    EpisodeOk = 0,
    EpisodeFailure = 1,
    EpisodeSummary = 2,
    WorldEntity = 3,
    Principle = 4,
    Contradiction = 5,
    Fault = 6,
}

impl MemoryDocKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MemoryDocKind::EpisodeOk => "episode_ok",
            MemoryDocKind::EpisodeFailure => "episode_failure",
            MemoryDocKind::EpisodeSummary => "episode_summary",
            MemoryDocKind::WorldEntity => "world_entity",
            MemoryDocKind::Principle => "principle",
            MemoryDocKind::Contradiction => "contradiction",
            MemoryDocKind::Fault => "fault",
        }
    }

    fn from_u8(v: u8) -> Result<Self, PortError> {
        match v {
            0 => Ok(MemoryDocKind::EpisodeOk),
            1 => Ok(MemoryDocKind::EpisodeFailure),
            2 => Ok(MemoryDocKind::EpisodeSummary),
            3 => Ok(MemoryDocKind::WorldEntity),
            4 => Ok(MemoryDocKind::Principle),
            5 => Ok(MemoryDocKind::Contradiction),
            6 => Ok(MemoryDocKind::Fault),
            other => Err(idx_err(format!("invalid MemoryDocKind tag {}", other))),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexedMemoryDoc {
    pub seq: CausalSeq,
    pub tick: MonotonicTick,
    pub kind: MemoryDocKind,
    pub ref_id: String,
    pub outcome_status: String,
    pub snippet: String,
}

#[derive(Clone, Debug, Default)]
pub struct MemorySearchIndex {
    last_indexed_seq: u64,
    docs: Vec<IndexedMemoryDoc>,
    postings: BTreeMap<String, Vec<u32>>,
}

impl MemorySearchIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn doc_count(&self) -> usize {
        self.docs.len()
    }

    pub fn token_count(&self) -> usize {
        self.postings.len()
    }

    pub fn last_indexed_seq(&self) -> u64 {
        self.last_indexed_seq
    }

    /// Loads `memory_index.bin` if present, verifying magic, version, length, and CRC-32C.
    pub fn load_or_empty(path: impl AsRef<Path>) -> Result<Self, PortError> {
        let p = path.as_ref();
        if !p.exists() {
            return Ok(Self::new());
        }
        let mut f = File::open(p)
            .map_err(|e| idx_err(format!("open '{}' failed: {}", p.display(), e)))?;
        let file_len = f
            .metadata()
            .map_err(|e| idx_err(format!("stat index failed: {}", e)))?
            .len();
        if file_len < INDEX_HEADER_LEN as u64 {
            return Err(idx_err("memory index shorter than header"));
        }
        let mut hdr = [0u8; INDEX_HEADER_LEN];
        f.read_exact(&mut hdr)
            .map_err(|e| idx_err(format!("read index header failed: {}", e)))?;
        if &hdr[0..8] != INDEX_MAGIC {
            return Err(idx_err("invalid memory index magic"));
        }
        let ver = u32::from_le_bytes([hdr[8], hdr[9], hdr[10], hdr[11]]);
        if ver != INDEX_VERSION {
            return Err(idx_err(format!("unsupported memory index version {}", ver)));
        }
        let payload_len = u32::from_le_bytes([hdr[12], hdr[13], hdr[14], hdr[15]]) as usize;
        let stored_crc = u32::from_le_bytes([hdr[16], hdr[17], hdr[18], hdr[19]]);
        if file_len != (INDEX_HEADER_LEN as u64) + (payload_len as u64) {
            return Err(idx_err("memory index length mismatch"));
        }
        let mut payload = vec![0u8; payload_len];
        f.read_exact(&mut payload)
            .map_err(|e| idx_err(format!("read index payload failed: {}", e)))?;
        let computed = crc32c(&payload);
        if computed != stored_crc {
            return Err(idx_err(format!(
                "memory index CRC-32C mismatch (expected 0x{:08X}, got 0x{:08X})",
                computed, stored_crc
            )));
        }

        let mut d = BinDecoder::new(&payload);
        let last_indexed_seq = d.read_u64()?;
        let docs = d.read_vec(|de| {
            Ok(IndexedMemoryDoc {
                seq: CausalSeq(de.read_u64()?),
                tick: MonotonicTick(de.read_u64()?),
                kind: MemoryDocKind::from_u8(de.read_u8()?)?,
                ref_id: de.read_str()?,
                outcome_status: de.read_str()?,
                snippet: de.read_str()?,
            })
        })?;
        let postings = d.read_map(
            |de| de.read_str(),
            |de| de.read_vec(|d2| d2.read_u32()),
        )?;
        d.ensure_eof()?;
        Ok(Self {
            last_indexed_seq,
            docs,
            postings,
        })
    }

    /// Atomically persists the inverted token index with CRC-32C integrity protection.
    pub fn save_atomic(&self, path: impl AsRef<Path>) -> Result<(), PortError> {
        let p = path.as_ref();
        let mut e = BinEncoder::with_capacity(4096);
        e.write_u64(self.last_indexed_seq);
        e.write_vec(&self.docs, |en, doc| {
            en.write_u64(doc.seq.0);
            en.write_u64(doc.tick.0);
            en.write_u8(doc.kind as u8);
            en.write_str(&doc.ref_id)?;
            en.write_str(&doc.outcome_status)?;
            en.write_str(&doc.snippet)
        })?;
        e.write_map(
            &self.postings,
            |en, k| en.write_str(k),
            |en, ids| en.write_vec(ids, |e2, &id| {
                e2.write_u32(id);
                Ok(())
            }),
        )?;
        let payload = e.finish();
        if payload.len() > u32::MAX as usize {
            return Err(idx_err("memory index payload exceeds u32 max"));
        }
        let crc = crc32c(&payload);
        let mut hdr = [0u8; INDEX_HEADER_LEN];
        hdr[0..8].copy_from_slice(INDEX_MAGIC);
        hdr[8..12].copy_from_slice(&INDEX_VERSION.to_le_bytes());
        hdr[12..16].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        hdr[16..20].copy_from_slice(&crc.to_le_bytes());

        let tmp = temp_index_path(p);
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp)
            .map_err(|e| idx_err(format!("create temp index failed: {}", e)))?;
        f.write_all(&hdr)
            .map_err(|e| idx_err(format!("write index header failed: {}", e)))?;
        f.write_all(&payload)
            .map_err(|e| idx_err(format!("write index payload failed: {}", e)))?;
        f.flush()
            .map_err(|e| idx_err(format!("flush temp index failed: {}", e)))?;
        f.sync_all()
            .map_err(|e| idx_err(format!("sync temp index failed: {}", e)))?;
        drop(f);
        fs::rename(&tmp, p).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            idx_err(format!("rename index failed: {}", e))
        })?;
        Ok(())
    }

    /// Indexes one batch of stamped kernel events idempotently (skips `seq <= last_indexed_seq`).
    pub fn index_events(&mut self, events: &[StampedEvent]) -> usize {
        let mut added = 0usize;
        for ev in events {
            if ev.seq.0 <= self.last_indexed_seq {
                continue;
            }
            self.last_indexed_seq = ev.seq.0;
            if let Some((kind, ref_id, status, raw_text)) = extract_indexable(ev) {
                if self.docs.len() >= MAX_INDEX_DOCS {
                    self.evict_oldest_non_failure();
                }
                let doc_id = self.docs.len() as u32;
                let snippet = truncate_utf8(&raw_text, MAX_SNIPPET_BYTES);
                let tokens = tokenize(&format!("{} {} {} {}", ref_id, status, kind.as_str(), snippet));
                for tok in tokens {
                    if !self.postings.contains_key(&tok) && self.postings.len() >= MAX_INDEX_TOKENS {
                        continue;
                    }
                    let list = self.postings.entry(tok).or_default();
                    if list.last().copied() != Some(doc_id) {
                        list.push(doc_id);
                    }
                }
                self.docs.push(IndexedMemoryDoc {
                    seq: ev.seq,
                    tick: ev.tick,
                    kind,
                    ref_id,
                    outcome_status: status,
                    snippet,
                });
                added += 1;
            }
        }
        added
    }

    /// Unbiased full-text token search returning BOTH matching successes AND failures,
    /// ranked by distinct matched query tokens, then recency (`seq` descending).
    pub fn search(&self, query: &str, limit: usize) -> Vec<IndexedMemoryDoc> {
        let cap = limit.clamp(1, 200);
        let q_tokens = tokenize(query);
        if q_tokens.is_empty() {
            return self
                .docs
                .iter()
                .rev()
                .take(cap)
                .cloned()
                .collect();
        }
        let mut scores: BTreeMap<u32, usize> = BTreeMap::new();
        for tok in q_tokens {
            if let Some(ids) = self.postings.get(&tok) {
                for &doc_id in ids {
                    *scores.entry(doc_id).or_insert(0) += 1;
                }
            }
        }
        let mut ranked: Vec<(u32, usize)> = scores.into_iter().collect();
        ranked.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| {
                    let sa = self.docs.get(a.0 as usize).map(|d| d.seq.0).unwrap_or(0);
                    let sb = self.docs.get(b.0 as usize).map(|d| d.seq.0).unwrap_or(0);
                    sb.cmp(&sa)
                })
        });
        ranked
            .into_iter()
            .take(cap)
            .filter_map(|(id, _)| self.docs.get(id as usize).cloned())
            .collect()
    }

    fn evict_oldest_non_failure(&mut self) {
        let drop_idx = self
            .docs
            .iter()
            .position(|d| {
                !matches!(
                    d.kind,
                    MemoryDocKind::EpisodeFailure | MemoryDocKind::Contradiction | MemoryDocKind::Fault
                )
            })
            .unwrap_or(0);
        if self.docs.is_empty() {
            return;
        }
        self.docs.remove(drop_idx);
        let mut rebuilt: BTreeMap<String, Vec<u32>> = BTreeMap::new();
        for (idx, doc) in self.docs.iter().enumerate() {
            let tokens = tokenize(&format!(
                "{} {} {} {}",
                doc.ref_id,
                doc.outcome_status,
                doc.kind.as_str(),
                doc.snippet
            ));
            for tok in tokens {
                rebuilt.entry(tok).or_default().push(idx as u32);
            }
        }
        self.postings = rebuilt;
    }
}

fn extract_indexable(ev: &StampedEvent) -> Option<(MemoryDocKind, String, String, String)> {
    match &ev.event {
        KernelEvent::EpisodeRecorded(r) => {
            let kind = if r.verification == EpisodeOutcomeKind::VerifiedMatch {
                MemoryDocKind::EpisodeOk
            } else {
                MemoryDocKind::EpisodeFailure
            };
            let status = format!("{:?}", r.verification);
            let txt = format!(
                "action={} pred={} obs={} attr={:?}",
                r.committed_action_summary,
                r.prediction_summary,
                r.observed_outcome_summary,
                r.attribution
            );
            Some((kind, r.episode_id.as_str().to_string(), status, txt))
        }
        KernelEvent::EpisodeCompressed {
            summary_id,
            covered_episodes,
            preserved_failure_ids,
            summary_note,
            ..
        } => Some((
            MemoryDocKind::EpisodeSummary,
            summary_id.clone(),
            format!("covered={} failures={}", covered_episodes.len(), preserved_failure_ids.len()),
            summary_note.clone(),
        )),
        KernelEvent::WorldEntityUpserted(w) if !w.is_decay_update => {
            let feats: Vec<String> = w
                .features
                .iter()
                .take(8)
                .map(|(k, v)| format!("{}={}", k, v.canonical_string()))
                .collect();
            Some((
                MemoryDocKind::WorldEntity,
                w.entity_id.as_str().to_string(),
                format!("{:?}", w.status),
                format!("label={} {}", w.label, feats.join(" ")),
            ))
        }
        KernelEvent::PrincipleUpserted(p) => Some((
            MemoryDocKind::Principle,
            p.principle_id.as_str().to_string(),
            format!("{:?}", p.status),
            format!(
                "action={} effect={} mech={}",
                p.cause_or_action, p.expected_effect, p.mechanism
            ),
        )),
        KernelEvent::ContradictionOpened(c) => Some((
            MemoryDocKind::Contradiction,
            c.contradiction_id.clone(),
            if c.high_stakes_paused { "paused" } else { "open" }.to_string(),
            format!(
                "target={} existing={} incoming={}",
                c.target_key, c.existing_claim, c.incoming_claim
            ),
        )),
        KernelEvent::FaultRecorded(f) => Some((
            MemoryDocKind::Fault,
            f.code.clone(),
            format!("{:?}", f.severity),
            format!("sub={} {}", f.subsystem, f.detail),
        )),
        _ => None,
    }
}

fn tokenize(text: &str) -> Vec<String> {
    let mut set = BTreeSet::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            cur.push(ch.to_ascii_lowercase());
        } else if !cur.is_empty() {
            if cur.len() >= 2 {
                set.insert(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        }
    }
    if cur.len() >= 2 {
        set.insert(cur);
    }
    set.into_iter().take(48).collect()
}

fn truncate_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

fn temp_index_path(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_os_string();
    s.push(format!(".{}.tmp", std::process::id()));
    PathBuf::from(s)
}
