//! Causal Episodic Memory projection (`docs/03 §2`).
//!
//! Derived strictly from the single Event Log (zero separate databases!).
//! Bounded on long soaks while preserving failure evidence and counterexamples.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use ultron_contracts::{
    EpisodeId, EpisodeOutcomeKind, EpisodeRecordEvent, KernelEvent, MonotonicTick, Sha256,
};

pub const MAX_RETAINED_SUMMARIES: usize = 64;
pub const MAX_PRESERVED_FAILURES: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub struct EpisodeEntry {
    pub tick: MonotonicTick,
    pub record: EpisodeRecordEvent,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompressedSummary {
    pub summary_id: String,
    pub covered_episodes: Vec<EpisodeId>,
    pub preserved_failure_ids: Vec<EpisodeId>,
    pub summary_note: String,
}

#[derive(Clone, Debug, Default)]
pub struct EpisodicMemory {
    episodes: Vec<EpisodeEntry>,
    summaries: Vec<CompressedSummary>,
}

impl EpisodicMemory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, tick: MonotonicTick, record: EpisodeRecordEvent) -> KernelEvent {
        let ev = KernelEvent::EpisodeRecorded(record.clone());
        self.episodes.push(EpisodeEntry { tick, record });
        ev
    }

    pub fn all(&self) -> &[EpisodeEntry] {
        &self.episodes
    }

    pub fn summaries(&self) -> &[CompressedSummary] {
        &self.summaries
    }

    /// Counts non-failure episodes strictly older than `max_keep_recent` so maintenance
    /// never loops infinitely when preserved failures alone exceed `max_episodes_before_compress`.
    pub fn compressible_non_failure_count(&self, max_keep_recent: usize) -> usize {
        let cut = self.episodes.len().saturating_sub(max_keep_recent);
        self.episodes
            .iter()
            .take(cut)
            .filter(|e| e.record.verification == EpisodeOutcomeKind::VerifiedMatch)
            .count()
    }

    /// Unbiased retrieval (`docs/03 §2.2`): returns BOTH confirming successes AND
    /// contradicting failures/mismatches matching `query` — never filters out failures.
    pub fn retrieve_unbiased(&self, query_token: &str) -> Vec<&EpisodeEntry> {
        let q = query_token.to_lowercase();
        let mut hits = Vec::new();
        for entry in &self.episodes {
            let r = &entry.record;
            let matches = r.prediction_summary.to_lowercase().contains(&q)
                || r.committed_action_summary.to_lowercase().contains(&q)
                || r.observed_outcome_summary.to_lowercase().contains(&q)
                || r.context_entity_refs
                    .iter()
                    .any(|e| e.as_str().to_lowercase().contains(&q));
            if matches {
                hits.push(entry);
            }
        }
        hits
    }

    /// Preservative compression (`docs/03 §2.3`): summarizes old routine episodes while
    /// preserving failure/mismatch/unknown episodes up to `MAX_PRESERVED_FAILURES`.
    pub fn compress_preserving_failures(
        &mut self,
        summary_id: String,
        max_keep_recent: usize,
        summary_note: String,
    ) -> Option<KernelEvent> {
        if self.episodes.len() <= max_keep_recent {
            return None;
        }
        let cut = self.episodes.len().saturating_sub(max_keep_recent);
        let tail_ids: BTreeSet<EpisodeId> = self.episodes[cut..]
            .iter()
            .map(|e| e.record.episode_id.clone())
            .collect();
        let slice = &self.episodes[..cut];
        let mut covered = Vec::new();
        let mut preserved_failures = Vec::new();
        for entry in slice {
            if !tail_ids.contains(&entry.record.episode_id) {
                covered.push(entry.record.episode_id.clone());
            }
        }
        for entry in slice.iter().rev() {
            if matches!(
                entry.record.verification,
                EpisodeOutcomeKind::Mismatch
                    | EpisodeOutcomeKind::Partial
                    | EpisodeOutcomeKind::Unknown
            ) && preserved_failures.len() < MAX_PRESERVED_FAILURES
            {
                preserved_failures.push(entry.record.episode_id.clone());
            }
        }
        preserved_failures.reverse();
        let preserve_set: BTreeSet<EpisodeId> = preserved_failures.iter().cloned().collect();
        let drop_set: BTreeSet<EpisodeId> = covered.iter().cloned().collect();
        let mut retained = Vec::new();
        for (idx, entry) in self.episodes.drain(..).enumerate() {
            if idx >= cut
                || !drop_set.contains(&entry.record.episode_id)
                || preserve_set.contains(&entry.record.episode_id)
            {
                retained.push(entry);
            }
        }
        // Global hard cap even under 100%-failure adversarial floods (keep most recent)
        // and explicitly annotate summary_note so failure eviction is never silent (`AUD-H06i`).
        let mut summary_note = summary_note;
        if retained.len() > MAX_PRESERVED_FAILURES + max_keep_recent {
            let overflow = retained.len() - (MAX_PRESERVED_FAILURES + max_keep_recent);
            retained.drain(0..overflow);
            summary_note = alloc::format!("{} [evicted_oldest_failures={}]", summary_note, overflow);
        }
        self.episodes = retained;

        self.summaries.push(CompressedSummary {
            summary_id: summary_id.clone(),
            covered_episodes: covered.clone(),
            preserved_failure_ids: preserved_failures.clone(),
            summary_note: summary_note.clone(),
        });
        if self.summaries.len() > MAX_RETAINED_SUMMARIES {
            let drain = self.summaries.len() - MAX_RETAINED_SUMMARIES;
            self.summaries.drain(0..drain);
        }

        Some(KernelEvent::EpisodeCompressed {
            summary_id,
            covered_episodes: covered,
            preserved_failure_ids: preserved_failures,
            max_keep_recent,
            summary_note,
        })
    }

    pub fn replay_event(&mut self, tick: MonotonicTick, event: &KernelEvent) {
        match event {
            KernelEvent::EpisodeRecorded(rec) => {
                self.episodes.push(EpisodeEntry {
                    tick,
                    record: rec.clone(),
                });
            }
            KernelEvent::EpisodeCompressed {
                summary_id,
                covered_episodes,
                preserved_failure_ids,
                max_keep_recent,
                summary_note,
            } => {
                self.summaries.push(CompressedSummary {
                    summary_id: summary_id.clone(),
                    covered_episodes: covered_episodes.clone(),
                    preserved_failure_ids: preserved_failure_ids.clone(),
                    summary_note: summary_note.clone(),
                });
                if self.summaries.len() > MAX_RETAINED_SUMMARIES {
                    let drain = self.summaries.len() - MAX_RETAINED_SUMMARIES;
                    self.summaries.drain(0..drain);
                }
                let preserve: BTreeSet<&EpisodeId> = preserved_failure_ids.iter().collect();
                let drop_set: BTreeSet<&EpisodeId> = covered_episodes.iter().collect();
                self.episodes.retain(|e| {
                    !drop_set.contains(&e.record.episode_id)
                        || preserve.contains(&e.record.episode_id)
                });
                let max_cap = MAX_PRESERVED_FAILURES + *max_keep_recent;
                if self.episodes.len() > max_cap {
                    let overflow = self.episodes.len() - max_cap;
                    self.episodes.drain(0..overflow);
                }
            }
            _ => {}
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.episodes.len() as u64);
        for e in &self.episodes {
            let r = &e.record;
            h.update_u64(e.tick.0);
            h.update_str(r.episode_id.as_str());
            h.update_str(&r.prediction_summary);
            match r.predicted_confidence {
                ultron_contracts::ReliabilityOrUnknown::Unknown => h.update_u64(0),
                ultron_contracts::ReliabilityOrUnknown::Calibrated(rel) => {
                    h.update_u64(1);
                    h.update_f64(rel.get());
                }
            }
            h.update_str(&r.committed_action_summary);
            h.update_str(&r.observed_outcome_summary);
            h.update_u64(r.verification as u64);
            match r.error_magnitude {
                ultron_contracts::ReliabilityOrUnknown::Unknown => h.update_u64(0),
                ultron_contracts::ReliabilityOrUnknown::Calibrated(rel) => {
                    h.update_u64(1);
                    h.update_f64(rel.get());
                }
            }
            h.update_u64(r.attribution.map(|a| a as u64 + 1).unwrap_or(0));
            h.update_u64(r.epistemic_status as u64);
            h.update_str(r.provenance.as_str());
            h.update_str(r.linked_intent_id.as_ref().map(|i| i.as_str()).unwrap_or(""));
            h.update_u64(r.context_entity_refs.len() as u64);
            for er in &r.context_entity_refs {
                h.update_str(er.as_str());
            }
            h.update_u64(r.active_goal_refs.len() as u64);
            for gr in &r.active_goal_refs {
                h.update_str(gr.as_str());
            }
            h.update_u64(r.rejected_alternatives.len() as u64);
            for (a, b) in &r.rejected_alternatives {
                h.update_str(a);
                h.update_str(b);
            }
        }
        h.update_u64(self.summaries.len() as u64);
        for s in &self.summaries {
            h.update_str(&s.summary_id);
            h.update_str(&s.summary_note);
            h.update_u64(s.covered_episodes.len() as u64);
            for id in &s.covered_episodes {
                h.update_str(id.as_str());
            }
            h.update_u64(s.preserved_failure_ids.len() as u64);
            for id in &s.preserved_failure_ids {
                h.update_str(id.as_str());
            }
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        use ultron_contracts::RootCauseClass;
        e.write_vec(&self.episodes, |en, ep| {
            en.write_u64(ep.tick.0);
            let r = &ep.record;
            en.write_str(r.episode_id.as_str())?;
            en.write_vec(&r.context_entity_refs, |e2, x| e2.write_str(x.as_str()))?;
            en.write_vec(&r.active_goal_refs, |e2, x| e2.write_str(x.as_str()))?;
            en.write_str(&r.prediction_summary)?;
            en.write_rel_or_unknown(&r.predicted_confidence);
            en.write_str(&r.committed_action_summary)?;
            en.write_vec(&r.rejected_alternatives, |e2, (a, b)| {
                e2.write_str(a)?;
                e2.write_str(b)
            })?;
            en.write_str(&r.observed_outcome_summary)?;
            en.write_u8(match r.verification {
                EpisodeOutcomeKind::VerifiedMatch => 0,
                EpisodeOutcomeKind::Mismatch => 1,
                EpisodeOutcomeKind::Partial => 2,
                EpisodeOutcomeKind::Unknown => 3,
            });
            en.write_rel_or_unknown(&r.error_magnitude);
            en.write_opt(&r.attribution, |e2, a| {
                e2.write_u8(match a {
                    RootCauseClass::FalseWorldPremise => 0,
                    RootCauseClass::MissingPrecondition => 1,
                    RootCauseClass::WrongCausalMechanism => 2,
                    RootCauseClass::NoisyBoundarySensor => 3,
                    RootCauseClass::NovelEnvironmentalRule => 4,
                });
                Ok(())
            })?;
            en.write_status(r.epistemic_status);
            en.write_str(r.provenance.as_str())?;
            en.write_opt(&r.linked_intent_id, |e2, x| e2.write_str(x.as_str()))
        })?;
        e.write_vec(&self.summaries, |en, s| {
            en.write_str(&s.summary_id)?;
            en.write_vec(&s.covered_episodes, |e2, x| e2.write_str(x.as_str()))?;
            en.write_vec(&s.preserved_failure_ids, |e2, x| e2.write_str(x.as_str()))?;
            en.write_str(&s.summary_note)
        })
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        use ultron_contracts::{IntentId, ProvenanceId, RootCauseClass};
        let episodes = d.read_vec(|de| {
            let tick = MonotonicTick(de.read_u64()?);
            let episode_id = EpisodeId::new(de.read_str()?);
            let context_entity_refs =
                de.read_vec(|d2| Ok(ultron_contracts::EntityId::new(d2.read_str()?)))?;
            let active_goal_refs =
                de.read_vec(|d2| Ok(ultron_contracts::GoalId::new(d2.read_str()?)))?;
            let prediction_summary = de.read_str()?;
            let predicted_confidence = de.read_rel_or_unknown()?;
            let committed_action_summary = de.read_str()?;
            let rejected_alternatives =
                de.read_vec(|d2| Ok((d2.read_str()?, d2.read_str()?)))?;
            let observed_outcome_summary = de.read_str()?;
            let verification = match de.read_u8()? {
                0 => EpisodeOutcomeKind::VerifiedMatch,
                1 => EpisodeOutcomeKind::Mismatch,
                2 => EpisodeOutcomeKind::Partial,
                3 => EpisodeOutcomeKind::Unknown,
                other => {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".into(),
                        detail: alloc::format!("invalid EpisodeOutcomeKind {}", other),
                    });
                }
            };
            let error_magnitude = de.read_rel_or_unknown()?;
            let attribution = de.read_opt(|d2| match d2.read_u8()? {
                0 => Ok(RootCauseClass::FalseWorldPremise),
                1 => Ok(RootCauseClass::MissingPrecondition),
                2 => Ok(RootCauseClass::WrongCausalMechanism),
                3 => Ok(RootCauseClass::NoisyBoundarySensor),
                4 => Ok(RootCauseClass::NovelEnvironmentalRule),
                other => Err(ultron_contracts::PortError {
                    adapter: "ultron-core".into(),
                    detail: alloc::format!("invalid RootCauseClass {}", other),
                }),
            })?;
            let epistemic_status = de.read_status()?;
            let provenance = ProvenanceId::new(de.read_str()?);
            let linked_intent_id = de.read_opt(|d2| Ok(IntentId::new(d2.read_str()?)))?;
            Ok(EpisodeEntry {
                tick,
                record: EpisodeRecordEvent {
                    episode_id,
                    context_entity_refs,
                    active_goal_refs,
                    prediction_summary,
                    predicted_confidence,
                    committed_action_summary,
                    rejected_alternatives,
                    observed_outcome_summary,
                    verification,
                    error_magnitude,
                    attribution,
                    epistemic_status,
                    provenance,
                    linked_intent_id,
                },
            })
        })?;
        let summaries = d.read_vec(|de| {
            let summary_id = de.read_str()?;
            let covered_episodes = de.read_vec(|d2| Ok(EpisodeId::new(d2.read_str()?)))?;
            let preserved_failure_ids = de.read_vec(|d2| Ok(EpisodeId::new(d2.read_str()?)))?;
            if preserved_failure_ids.len() > MAX_PRESERVED_FAILURES {
                return Err(ultron_contracts::PortError {
                    adapter: "ultron-core".into(),
                    detail: "summary preserved_failure_ids exceeds MAX_PRESERVED_FAILURES".into(),
                });
            }
            Ok(CompressedSummary {
                summary_id,
                covered_episodes,
                preserved_failure_ids,
                summary_note: de.read_str()?,
            })
        })?;
        if summaries.len() > MAX_RETAINED_SUMMARIES {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "memory summaries exceed MAX_RETAINED_SUMMARIES".into(),
            });
        }
        Ok(Self {
            episodes,
            summaries,
        })
    }
}
