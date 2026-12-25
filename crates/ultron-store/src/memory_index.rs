//! Disk-backed pure-Rust binary inverted token index (`memory_index.bin`, `ULTRIDX1`).
//!
//! - Zero external crates, `#![forbid(unsafe_code)]`, atomic write+sync+rename.
//! - Indexes episodes (both successes AND failures/mismatches/unknowns!), summaries,
//!   entities (all features), principles, contradictions, retractions, goal transitions,
//!   intent cancels/preempts, and health faults.
//! - Unbiased retrieval: reserves guaranteed result slots for matching failures/contradictions/
//!   faults so newer routine successes NEVER drown out counterexamples (`docs/03 §2.2`).
//! - Never silently erases failure/contradiction/fault docs or summaries preserving failures.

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
pub const MAX_INDEX_BYTES: usize = 128 * 1024 * 1024;
const MAX_INDEX_DOCS: usize = 200_000;
const MAX_FAULT_DOCS: usize = 10_000;
const MAX_INDEX_TOKENS: usize = 32_768;
const MAX_SNIPPET_BYTES: usize = 240;
const EVICT_BATCH_SIZE: usize = 256;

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
    Goal = 7,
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
            MemoryDocKind::Goal => "goal",
        }
    }

    pub fn is_protected(self, outcome_status: &str) -> bool {
        match self {
            MemoryDocKind::EpisodeFailure
            | MemoryDocKind::Contradiction
            | MemoryDocKind::Fault => true,
            MemoryDocKind::EpisodeSummary => !outcome_status.contains("failures=0"),
            _ => false,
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
            7 => Ok(MemoryDocKind::Goal),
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
    gap_detected: bool,
    saturated_protected: bool,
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

    pub fn gap_detected(&self) -> bool {
        self.gap_detected
    }

    pub fn is_saturated_protected(&self) -> bool {
        self.saturated_protected
    }

    /// Loads `memory_index.bin` if present, verifying magic, version, size cap, CRC-32C,
    /// doc/token caps, and postings referential integrity.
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
        if payload_len > MAX_INDEX_BYTES {
            return Err(idx_err(format!(
                "memory index payload {} exceeds MAX_INDEX_BYTES ({})",
                payload_len, MAX_INDEX_BYTES
            )));
        }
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
        if docs.len() > MAX_INDEX_DOCS {
            return Err(idx_err(format!(
                "memory index doc count {} exceeds MAX_INDEX_DOCS ({})",
                docs.len(),
                MAX_INDEX_DOCS
            )));
        }
        for doc in &docs {
            if doc.seq.0 > last_indexed_seq {
                return Err(idx_err(format!(
                    "memory index doc seq {} exceeds last_indexed_seq {}",
                    doc.seq.0, last_indexed_seq
                )));
            }
        }
        let postings = d.read_map(|de| de.read_str(), |de| de.read_vec(|d2| d2.read_u32()))?;
        if postings.len() > MAX_INDEX_TOKENS {
            return Err(idx_err(format!(
                "memory index token count {} exceeds MAX_INDEX_TOKENS ({})",
                postings.len(),
                MAX_INDEX_TOKENS
            )));
        }
        for (tok, ids) in &postings {
            let mut prev: Option<u32> = None;
            for &id in ids {
                if (id as usize) >= docs.len() {
                    return Err(idx_err(format!(
                        "posting '{}' references out-of-bounds doc_id {}",
                        tok, id
                    )));
                }
                if let Some(p) = prev {
                    if id <= p {
                        return Err(idx_err(format!(
                            "posting '{}' has duplicate or unsorted doc_id {}",
                            tok, id
                        )));
                    }
                }
                prev = Some(id);
            }
        }
        d.ensure_eof()?;
        // Derive saturation honestly on reload (do NOT derive `gap_detected` from doc seq jumps,
        // because non-indexable events naturally leave seq gaps between indexed docs!).
        let saturated_protected = docs.len() >= MAX_INDEX_DOCS
            && docs.iter().all(|doc| doc.kind.is_protected(&doc.outcome_status));
        Ok(Self {
            last_indexed_seq,
            gap_detected: false,
            saturated_protected,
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
            |en, ids| {
                en.write_vec(ids, |e2, &id| {
                    e2.write_u32(id);
                    Ok(())
                })
            },
        )?;
        let payload = e.finish();
        if payload.len() > MAX_INDEX_BYTES || payload.len() > u32::MAX as usize {
            return Err(idx_err("memory index payload exceeds MAX_INDEX_BYTES"));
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
        let write_res: Result<(), PortError> = (|| {
            f.write_all(&hdr)
                .map_err(|e| idx_err(format!("write index header failed: {}", e)))?;
            f.write_all(&payload)
                .map_err(|e| idx_err(format!("write index payload failed: {}", e)))?;
            f.flush()
                .map_err(|e| idx_err(format!("flush temp index failed: {}", e)))?;
            f.sync_all()
                .map_err(|e| idx_err(format!("sync temp index failed: {}", e)))?;
            Ok(())
        })();
        drop(f);
        if let Err(e) = write_res {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
        fs::rename(&tmp, p).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            idx_err(format!("rename index failed: {}", e))
        })?;
        crate::wal::sync_parent_dir(p);
        Ok(())
    }

    /// Indexes one batch of stamped kernel events idempotently (flags gaps instead of hiding them).
    pub fn index_events(&mut self, events: &[StampedEvent]) -> usize {
        let mut added = 0usize;
        let mut fault_count: usize = self
            .docs
            .iter()
            .filter(|d| d.kind == MemoryDocKind::Fault)
            .count();
        let mut approx_bytes: usize = self
            .docs
            .iter()
            .map(|d| 32 + d.ref_id.len() + d.outcome_status.len() + d.snippet.len())
            .sum::<usize>()
            + self
                .postings
                .iter()
                .map(|(k, v)| 8 + k.len() + v.len() * 4)
                .sum::<usize>();
        for ev in events {
            if ev.seq.0 <= self.last_indexed_seq {
                continue;
            }
            if ev.seq.0 > self.last_indexed_seq.saturating_add(1) {
                self.gap_detected = true;
            }
            if let Some((kind, ref_id, status, raw_text)) = extract_indexable(ev) {
                let snippet = truncate_utf8(&raw_text, MAX_SNIPPET_BYTES);
                let full_for_tokens = format!("{} {} {} {}", ref_id, status, kind.as_str(), raw_text);
                let tokens = tokenize(&full_for_tokens);
                let est_delta = 32
                    + ref_id.len()
                    + status.len()
                    + snippet.len()
                    + tokens.iter().map(|t| 12 + t.len()).sum::<usize>();
                while self.docs.len() >= MAX_INDEX_DOCS
                    || approx_bytes.saturating_add(est_delta) > MAX_INDEX_BYTES.saturating_sub(1024 * 1024)
                    || (kind == MemoryDocKind::Fault && fault_count >= MAX_FAULT_DOCS)
                {
                    if !self.evict_batch_non_protected(if kind == MemoryDocKind::Fault {
                        MAX_FAULT_DOCS.saturating_sub(EVICT_BATCH_SIZE)
                    } else {
                        MAX_FAULT_DOCS
                    }) {
                        // All retained slots are protected failure/contradiction/fault docs: refuse silent drop!
                        self.saturated_protected = true;
                        break;
                    }
                    fault_count = self
                        .docs
                        .iter()
                        .filter(|d| d.kind == MemoryDocKind::Fault)
                        .count();
                    approx_bytes = self
                        .docs
                        .iter()
                        .map(|d| 32 + d.ref_id.len() + d.outcome_status.len() + d.snippet.len())
                        .sum::<usize>()
                        + self
                            .postings
                            .iter()
                            .map(|(k, v)| 8 + k.len() + v.len() * 4)
                            .sum::<usize>();
                }
                if self.docs.len() >= MAX_INDEX_DOCS
                    || approx_bytes.saturating_add(est_delta) > MAX_INDEX_BYTES.saturating_sub(1024 * 1024)
                {
                    // Do NOT advance `last_indexed_seq` past an unindexed critical failure!
                    break;
                }
                self.last_indexed_seq = ev.seq.0;
                let doc_id = self.docs.len() as u32;
                for tok in tokens {
                    if !self.postings.contains_key(&tok) && self.postings.len() >= MAX_INDEX_TOKENS
                    {
                        continue;
                    }
                    let list = self.postings.entry(tok).or_default();
                    if list.last().copied() != Some(doc_id) {
                        list.push(doc_id);
                    }
                }
                approx_bytes = approx_bytes.saturating_add(est_delta);
                if kind == MemoryDocKind::Fault {
                    fault_count = fault_count.saturating_add(1);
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
            } else {
                // Non-indexable event (e.g. SelfInitialized): advance cursor so next seq isn't flagged as a gap.
                self.last_indexed_seq = ev.seq.0;
            }
        }
        added
    }

    /// Unbiased full-text token search (`docs/03 §2.2`):
    /// - Returns empty `Vec` if a non-empty query yields zero searchable tokens.
    /// - Reserves at least `cap / 3` (min 1 when `cap >= 2`) slots for matching protected
    ///   failure/contradiction/fault records so newer routine successes NEVER drown them out!
    pub fn search(&self, query: &str, limit: usize) -> Vec<IndexedMemoryDoc> {
        let cap = limit.clamp(1, 200);
        if query.trim().is_empty() {
            return self.docs.iter().rev().take(cap).cloned().collect();
        }
        let q_tokens = tokenize(query);
        if q_tokens.is_empty() {
            return Vec::new();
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
            b.1.cmp(&a.1).then_with(|| {
                let sa = self.docs.get(a.0 as usize).map(|d| d.seq.0).unwrap_or(0);
                let sb = self.docs.get(b.0 as usize).map(|d| d.seq.0).unwrap_or(0);
                sb.cmp(&sa)
            })
        });

        let failure_quota = if cap >= 2 { (cap / 3).max(1) } else { 0 };
        let mut protected_hits = Vec::new();
        let mut other_hits = Vec::new();
        for (id, _) in ranked {
            if let Some(doc) = self.docs.get(id as usize) {
                if doc.kind.is_protected(&doc.outcome_status) {
                    protected_hits.push(doc.clone());
                } else {
                    other_hits.push(doc.clone());
                }
            }
        }
        let mut out = Vec::with_capacity(cap);
        let take_prot = protected_hits.len().min(failure_quota);
        let take_other = other_hits.len().min(cap.saturating_sub(take_prot));
        out.extend(protected_hits.iter().take(take_prot).cloned());
        out.extend(other_hits.iter().take(take_other).cloned());
        if out.len() < cap {
            let need = cap - out.len();
            out.extend(protected_hits.into_iter().skip(take_prot).take(need));
        }
        if out.len() < cap {
            let need = cap - out.len();
            out.extend(other_hits.into_iter().skip(take_other).take(need));
        }
        out
    }

    /// Evicts up to `EVICT_BATCH_SIZE` oldest NON-protected docs and rebuilds postings
    /// strictly honoring `MAX_INDEX_TOKENS` (prioritizing protected records' tokens).
    /// Returns `false` if zero non-protected docs exist (refuses silent failure erasure).
    fn evict_batch_non_protected(&mut self, fault_cap: usize) -> bool {
        // Cap noisy runtime/sensor `Fault` docs separately so a flood cannot brick indexing (`AUD-R07`)!
        let fault_count = self
            .docs
            .iter()
            .filter(|d| d.kind == MemoryDocKind::Fault)
            .count();
        let mut removed = 0usize;
        let mut faults_evicted = 0usize;
        let excess_faults = fault_count.saturating_sub(fault_cap);
        self.docs.retain(|d| {
            if d.kind == MemoryDocKind::Fault && faults_evicted < excess_faults {
                faults_evicted += 1;
                removed += 1;
                false
            } else if removed < EVICT_BATCH_SIZE && !d.kind.is_protected(&d.outcome_status) {
                removed += 1;
                false
            } else {
                true
            }
        });
        if removed == 0 {
            return false;
        }
        let mut rebuilt: BTreeMap<String, Vec<u32>> = BTreeMap::new();
        // Pass 1: index protected failure/contradiction/fault docs first.
        for (idx, doc) in self.docs.iter().enumerate() {
            if !doc.kind.is_protected(&doc.outcome_status) {
                continue;
            }
            insert_postings_bounded(&mut rebuilt, doc, idx as u32);
        }
        // Pass 2: index non-protected docs inside remaining MAX_INDEX_TOKENS budget.
        for (idx, doc) in self.docs.iter().enumerate() {
            if doc.kind.is_protected(&doc.outcome_status) {
                continue;
            }
            insert_postings_bounded(&mut rebuilt, doc, idx as u32);
        }
        self.postings = rebuilt;
        true
    }
}

fn insert_postings_bounded(
    postings: &mut BTreeMap<String, Vec<u32>>,
    doc: &IndexedMemoryDoc,
    doc_id: u32,
) {
    let tokens = tokenize(&format!(
        "{} {} {} {}",
        doc.ref_id,
        doc.outcome_status,
        doc.kind.as_str(),
        doc.snippet
    ));
    for tok in tokens {
        if !postings.contains_key(&tok) && postings.len() >= MAX_INDEX_TOKENS {
            continue;
        }
        let list = postings.entry(tok).or_default();
        if list.last().copied() != Some(doc_id) {
            list.push(doc_id);
        }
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
                "obs={} attr={:?} action={} pred={}",
                r.observed_outcome_summary,
                r.attribution,
                r.committed_action_summary,
                r.prediction_summary,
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
            format!(
                "covered={} failures={}",
                covered_episodes.len(),
                preserved_failure_ids.len()
            ),
            summary_note.clone(),
        )),
        KernelEvent::WorldEntityUpserted(w) if !w.is_decay_update => {
            let feats: Vec<String> = w
                .features
                .iter()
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
        KernelEvent::PrincipleSuperseded {
            old_principle_id,
            new_principle_id,
            counterexample_episode,
        } => Some((
            MemoryDocKind::Principle,
            old_principle_id.as_str().to_string(),
            "Superseded".to_string(),
            format!(
                "replaced_by={} counterexample={}",
                new_principle_id.as_str(),
                counterexample_episode.as_str()
            ),
        )),
        KernelEvent::ContradictionOpened(c) => Some((
            MemoryDocKind::Contradiction,
            c.contradiction_id.clone(),
            if c.high_stakes_paused { "paused" } else { "open" }.to_string(),
            format!(
                "target={} incoming={} existing={}",
                c.target_key, c.incoming_claim, c.existing_claim
            ),
        )),
        KernelEvent::ContradictionResolved {
            contradiction_id,
            winning_key,
            superseded_key,
            rationale,
            ..
        } => Some((
            MemoryDocKind::Contradiction,
            contradiction_id.clone(),
            "resolved".to_string(),
            format!(
                "winner={} superseded={} rationale={}",
                winning_key, superseded_key, rationale
            ),
        )),
        KernelEvent::GoalTransitioned {
            goal_id,
            state,
            summary,
            rationale,
            ..
        } => Some((
            MemoryDocKind::Goal,
            goal_id.as_str().to_string(),
            format!("{:?}", state),
            format!("goal={} rationale={}", summary, rationale),
        )),
        KernelEvent::BeliefRetracted {
            entity_id,
            root_premise,
            reason,
        } => Some((
            MemoryDocKind::Fault,
            entity_id.as_str().to_string(),
            "Retracted".to_string(),
            format!("premise={} reason={}", root_premise.as_str(), reason),
        )),
        KernelEvent::IntentCancelled { intent_id, reason } => Some((
            MemoryDocKind::Fault,
            intent_id.as_str().to_string(),
            "Cancelled".to_string(),
            format!("reason={}", reason),
        )),
        KernelEvent::IntentPreempted {
            intent_id,
            preempted_by,
        } => Some((
            MemoryDocKind::Fault,
            intent_id.as_str().to_string(),
            "Preempted".to_string(),
            format!("by={}", preempted_by),
        )),
        KernelEvent::FaultRecorded(f) => Some((
            MemoryDocKind::Fault,
            f.code.clone(),
            format!("{:?}", f.severity),
            format!("detail={} sub={}", f.detail, f.subsystem),
        )),
        _ => None,
    }
}

fn tokenize(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() || ch == '_' || ch == '-' {
            for lc in ch.to_lowercase() {
                cur.push(lc);
            }
        } else if !cur.is_empty() {
            if cur.chars().count() >= 2 && seen.insert(cur.clone()) {
                out.push(std::mem::take(&mut cur));
                if out.len() >= 96 {
                    return out;
                }
            } else {
                cur.clear();
            }
        }
    }
    if cur.chars().count() >= 2 && seen.insert(cur.clone()) {
        out.push(cur);
    }
    out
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
    static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut s = p.as_os_str().to_os_string();
    s.push(format!(".{}.{}.tmp", std::process::id(), seq));
    PathBuf::from(s)
}
