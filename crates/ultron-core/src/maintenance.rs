//! Substrate-free Continuous Internal Consolidation (`docs/03 §4.4`).
//!
//! Triggered strictly by accumulated prediction error, unresolved contradictions,
//! and episodic backlog — ZERO biological sleep hormones or circadian clocks!
//! Performs:
//! - Contrastive rule re-induction (splitting) & duplicate-rule merging,
//! - Counterfactual replay across failures & verified episodes over immutable snapshots,
//! - Preservative episode compression keeping ALL failure IDs within bounded caps.

use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use ultron_contracts::{EpisodeId, EpisodeOutcomeKind, KernelEvent, ProvenanceId};

use crate::knowledge::KnowledgeBase;
use crate::memory::{EpisodicMemory, MAX_PRESERVED_FAILURES};
use crate::world::WorldSnapshot;

#[derive(Clone, Debug, PartialEq)]
pub struct ConsolidationReport {
    pub triggered: bool,
    pub backlog_score: f64,
    pub episodes_reviewed: usize,
    pub principles_promoted: usize,
    pub contradictions_checked: usize,
    pub rules_split: usize,
    pub rules_merged: usize,
    pub events: Vec<KernelEvent>,
}

pub fn compute_backlog_score(
    world: &WorldSnapshot,
    memory: &EpisodicMemory,
    error_accumulator: f64,
) -> f64 {
    let open_ctr = world.open_contradiction_count() as f64;
    let mem_len = memory.all().len() as f64;
    (error_accumulator * 0.45) + (open_ctr * 0.35) + (mem_len / 50.0).min(1.0) * 0.20
}

/// Runs isolated consolidation when `backlog_score >= threshold` or memory exceeds `max_episodes`,
/// tracking `promoted_pairs` persistently across consolidation cycles.
pub fn maybe_consolidate(
    snapshot: &WorldSnapshot,
    memory: &mut EpisodicMemory,
    knowledge: &mut KnowledgeBase,
    error_accumulator: f64,
    threshold: f64,
    max_episodes_before_compress: usize,
    consolidation_seq: u64,
) -> ConsolidationReport {
    let mut local_pairs = alloc::collections::BTreeSet::new();
    maybe_consolidate_with_history(
        snapshot,
        memory,
        knowledge,
        &mut local_pairs,
        error_accumulator,
        threshold,
        max_episodes_before_compress,
        consolidation_seq,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn maybe_consolidate_with_history(
    snapshot: &WorldSnapshot,
    memory: &mut EpisodicMemory,
    knowledge: &mut KnowledgeBase,
    promoted_pairs: &mut alloc::collections::BTreeSet<(alloc::string::String, alloc::string::String)>,
    error_accumulator: f64,
    threshold: f64,
    max_episodes_before_compress: usize,
    consolidation_seq: u64,
) -> ConsolidationReport {
    let score = compute_backlog_score(snapshot, memory, error_accumulator);
    let keep_recent = max_episodes_before_compress / 2;
    let hard_cap = MAX_PRESERVED_FAILURES.saturating_add(keep_recent);
    // Avoid infinite consolidation death spiral when preserved failures alone sit between
    // `max_episodes_before_compress` (160) and `MAX_PRESERVED_FAILURES + keep_recent` (336)!
    let needs_compress = (memory.all().len() > max_episodes_before_compress
        && memory.compressible_non_failure_count(keep_recent) > 0)
        || memory.all().len() > hard_cap;
    if score < threshold && !needs_compress {
        return ConsolidationReport {
            triggered: false,
            backlog_score: score,
            episodes_reviewed: 0,
            principles_promoted: 0,
            contradictions_checked: 0,
            rules_split: 0,
            rules_merged: 0,
            events: Vec::new(),
        };
    }

    let mut reviewed = 0usize;
    let mut promoted = 0usize;
    let mut events = Vec::new();
    let trigger_ep = EpisodeId::new(format!("cons-{}", consolidation_seq));
    let trigger_prov = ProvenanceId::new(format!("consolidation-{}", consolidation_seq));

const MAX_PROMOTED_CONSOLIDATION_PAIRS: usize = 512;

    // Promote unsampled verified episodes once per `(action, outcome)` pair persistently across calls.
    let ep_snapshot: Vec<_> = memory.all().iter().map(|e| e.record.clone()).collect();
    for rec in &ep_snapshot {
        reviewed += 1;
        let pair_key = (
            rec.committed_action_summary.clone(),
            rec.observed_outcome_summary.clone(),
        );
        if rec.verification == EpisodeOutcomeKind::VerifiedMatch
            && !rec.committed_action_summary.is_empty()
            && !rec.observed_outcome_summary.is_empty()
            && knowledge.sample_count(&rec.committed_action_summary) == 0
            && !promoted_pairs.contains(&pair_key)
        {
            if promoted_pairs.len() >= MAX_PROMOTED_CONSOLIDATION_PAIRS {
                if let Some(first) = promoted_pairs.iter().next().cloned() {
                    promoted_pairs.remove(&first);
                }
            }
            promoted_pairs.insert(pair_key);
            let (_pid, pe_ev) = knowledge.generalize_or_reinforce(
                rec.committed_action_summary.clone(),
                "consolidation_replay".to_string(),
                rec.observed_outcome_summary.clone(),
                Vec::new(),
                rec.episode_id.clone(),
                rec.provenance.clone(),
                false,
            );
            events.push(pe_ev);
            promoted += 1;
        }
    }

    let (rules_split, rules_merged, rule_evs) =
        knowledge.consolidate_rules(&trigger_ep, &trigger_prov);
    events.extend(rule_evs);

    // Preservative compression keeping ALL failure/mismatch/unknown IDs intact.
    if needs_compress {
        if let Some(comp_ev) = memory.compress_preserving_failures(
            format!("sum-{}", consolidation_seq),
            keep_recent,
            "backlog_preservative_compression".to_string(),
        ) {
            events.push(comp_ev);
        }
    }

    let ctr_checked = snapshot.open_contradiction_count();
    events.push(KernelEvent::ConsolidationCompleted {
        episodes_reviewed: reviewed,
        principles_promoted: promoted,
        contradictions_checked: ctr_checked,
        rules_split,
        rules_merged,
        trigger_backlog_score: score,
    });

    ConsolidationReport {
        triggered: true,
        backlog_score: score,
        episodes_reviewed: reviewed,
        principles_promoted: promoted,
        contradictions_checked: ctr_checked,
        rules_split,
        rules_merged,
        events,
    }
}
