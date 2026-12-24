//! Tier-2 Meta-Learning / Self-Evolution Engine (`docs/03 §4.3`, Laws 10, 11, 15, 16).
//!
//! Strictly obeys the Constitutional Boundary:
//! - **Tier-1 Immutable Lock:** NEVER proposes or applies mutations to safety bounds,
//!   non-fabrication, `UNKNOWN` honesty, irreversible harm prevention, or integrity.
//! - **Tier-2 Self-Evolution:** Diagnoses live calibration/error metrics -> generates
//!   bounded parameter proposals -> runs **isolated counterfactual replay** across real
//!   `EpisodicMemory` outcomes (zero live side effects!) -> promotes strictly via A/B
//!   evidence gate -> monitors post-promotion window and **auto-rolls back** on regression!

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    EpisodeOutcomeKind, EvolvedPolicySnapshot, KernelEvent, ReliabilityOrUnknown,
    Sha256, safe_clamp,
};

use crate::bootstrap::InnatePriors;
use crate::learning::guard_constitutional_lock;
use crate::memory::EpisodicMemory;
use crate::metacognition::MetacognitionEngine;

const MIN_REPLAY_EPISODES: usize = 6;
const MIN_IMPROVEMENT_MARGIN: f64 = 0.01;
const ROLLBACK_REGRESSION_MARGIN: f64 = 0.04;

/// Bounded candidate change to a Tier-2 cognitive policy parameter.
#[derive(Clone, Debug, PartialEq)]
pub struct PolicyProposal {
    pub id: String,
    pub parameter: String,
    pub previous_value: f64,
    pub candidate_value: f64,
    pub rationale: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EvolutionOutcome {
    pub evaluated: bool,
    pub promoted: bool,
    pub rolled_back: bool,
    pub incumbent_score: f64,
    pub candidate_score: f64,
    pub detail: String,
    pub event: Option<KernelEvent>,
}

/// Live evolving Tier-2 policy state + rollback watchdog.
#[derive(Clone, Debug)]
pub struct SelfEvolutionEngine {
    active: EvolvedPolicySnapshot,
    previous_checkpoint: Option<(String, EvolvedPolicySnapshot, f64)>,
    proposal_counter: u64,
    promotions: u64,
    rollbacks: u64,
    rejections: u64,
}

impl SelfEvolutionEngine {
    pub fn from_priors(priors: &InnatePriors) -> Self {
        Self {
            active: EvolvedPolicySnapshot {
                attention_weights: [0.35, 0.28, 0.22, 0.15],
                curiosity_weight: priors.intrinsic_curiosity_weight,
                passive_observation_weight: priors.passive_observation_weight,
                staleness_threshold: priors.staleness_threshold,
                min_grounding_score: priors.min_grounding_score,
                ambiguity_margin: priors.ambiguity_margin,
                commit_floor: priors.autonomous_commit_confidence_floor,
                generation: 0,
            },
            previous_checkpoint: None,
            proposal_counter: 0,
            promotions: 0,
            rollbacks: 0,
            rejections: 0,
        }
    }

    pub fn active_policy(&self) -> &EvolvedPolicySnapshot {
        &self.active
    }

    pub fn promotions(&self) -> u64 {
        self.promotions
    }

    pub fn rollbacks(&self) -> u64 {
        self.rollbacks
    }

    pub fn rejections(&self) -> u64 {
        self.rejections
    }

    /// Explicitly rejects any attempt to self-evolve Tier-1 Constitutional Constraints.
    /// Evaluates one concrete policy snapshot counterfactually over real recorded episodes
    /// without mutating any live Brain state. Higher score = better decision calibration
    /// (lower false-confident commits, better uncertainty caution, preserved verified hits).
    pub fn score_policy_on_episodes(policy: &EvolvedPolicySnapshot, memory: &EpisodicMemory) -> f64 {
        let mut total_utility = 0.0;
        let mut n = 0usize;
        let window_start = memory.all().len().saturating_sub(64);

        for entry in memory.all().iter().skip(window_start) {
            let rec = &entry.record;
            if rec.verification == EpisodeOutcomeKind::Unknown {
                continue;
            }
            let Some(conf) = rec.predicted_confidence.calibrated().map(|r| r.get()) else {
                continue;
            };
            n += 1;
            let matched = rec.verification == EpisodeOutcomeKind::VerifiedMatch;
            let would_commit = conf >= policy.commit_floor;
            let brier = if matched {
                (1.0 - conf) * (1.0 - conf)
            } else {
                conf * conf
            };

            // Proper calibration-aware decision payoff (strictly zero curiosity reward-hack!):
            // - Committing on a verified truth earns `+1 - brier`.
            // - Committing on a mismatch incurs `-2 * conf` (overconfident error penalty).
            // - Cautiously declining (probing) on a mismatch earns fixed `+0.35 * (1 - brier)`.
            // - Over-hesitating on a verified truth loses opportunity relative to calibration.
            let payoff = if would_commit && matched {
                1.0 - brier
            } else if would_commit && !matched {
                -2.0 * conf
            } else if !would_commit && !matched {
                0.35 * (1.0 - brier)
            } else {
                0.25 * (1.0 - conf) - brier * 0.5
            };
            total_utility += payoff;
        }

        if n == 0 {
            0.0
        } else {
            total_utility / (n as f64)
        }
    }

    /// Runs one full self-evolution cycle:
    /// 1. Check rollback watchdog if a recent promotion regressed live score.
    /// 2. Diagnose weakest calibration/mismatch signal and synthesize a bounded Tier-2 proposal.
    /// 3. Evaluate incumbent vs candidate counterfactually on `EpisodicMemory`.
    /// 4. Promote ONLY if candidate clears `MIN_IMPROVEMENT_MARGIN` and passes Tier-1 lock!
    pub fn run_evolution_step(
        &mut self,
        memory: &EpisodicMemory,
        metacognition: &MetacognitionEngine,
        domain_key: &str,
        _open_contradictions: usize,
    ) -> EvolutionOutcome {
        let scored_eps = memory
            .all()
            .iter()
            .filter(|e| {
                e.record.verification != EpisodeOutcomeKind::Unknown
                    && matches!(e.record.predicted_confidence, ReliabilityOrUnknown::Calibrated(_))
            })
            .count();

        if scored_eps < MIN_REPLAY_EPISODES {
            return EvolutionOutcome {
                evaluated: false,
                promoted: false,
                rolled_back: false,
                incumbent_score: 0.0,
                candidate_score: 0.0,
                detail: format!("insufficient_episodes({}<{})", scored_eps, MIN_REPLAY_EPISODES),
                event: None,
            };
        }

        let incumbent_score = Self::score_policy_on_episodes(&self.active, memory);
        let domain_scored_eps = memory
            .all()
            .iter()
            .rev()
            .take(64)
            .filter(|e| {
                e.record.verification != EpisodeOutcomeKind::Unknown
                    && matches!(e.record.predicted_confidence, ReliabilityOrUnknown::Calibrated(_))
                    && (domain_key == "autonomous"
                        || e.record.provenance.as_str().contains(domain_key)
                        || e.record.committed_action_summary.contains(domain_key))
            })
            .count();
        let _ = domain_scored_eps;

        // 1. Rollback watchdog: compare incumbent vs pre-promotion baseline strictly on
        //    the bounded recent window (64 episodes) so ancient history cannot mask regressions.
        if let Some((prop_id, prev_snap, baseline_score)) = self.previous_checkpoint.clone() {
            if incumbent_score + ROLLBACK_REGRESSION_MARGIN < baseline_score {
                self.active = prev_snap.clone();
                self.previous_checkpoint = None;
                self.rollbacks = self.rollbacks.saturating_add(1);
                let reason = format!(
                    "post_promotion_regression({:.3}<{:.3})",
                    incumbent_score, baseline_score
                );
                return EvolutionOutcome {
                    evaluated: true,
                    promoted: false,
                    rolled_back: true,
                    incumbent_score,
                    candidate_score: baseline_score,
                    detail: reason.clone(),
                    event: Some(KernelEvent::PolicyRolledBack {
                        rolled_back_from_proposal: prop_id,
                        reason,
                        snapshot: self.active.clone(),
                    }),
                };
            }
        }

        // 2. Synthesize targeted bounded Tier-2 proposals from live empirical diagnostics.
        let (mean_bias, has_drift) = metacognition
            .bucket(domain_key)
            .map(|b| (b.calibration_gap().unwrap_or(0.0), b.drift_alarm))
            .unwrap_or((0.0, false));

        let mut proposals: Vec<(PolicyProposal, EvolvedPolicySnapshot)> = Vec::new();

        // Proposal A: Derive candidate `commit_floor` directly from empirical `EpisodicMemory`
        // (no fixed magic step and no unevaluated theatre parameters!): test just above overconfident
        // mismatches when biased high, or at underconfident verified hits when biased low.
        let mut candidate_floors: Vec<f64> = Vec::new();
        if mean_bias > 0.05 || has_drift {
            let mut fail_confs: Vec<f64> = memory
                .all()
                .iter()
                .filter(|e| e.record.verification == EpisodeOutcomeKind::Mismatch)
                .filter_map(|e| e.record.predicted_confidence.calibrated().map(|r| r.get()))
                .filter(|&c| c >= self.active.commit_floor)
                .collect();
            fail_confs.sort_by(|a, b| a.total_cmp(b));
            if let Some(&max_fail) = fail_confs.last() {
                candidate_floors.push(safe_clamp(max_fail + 0.01, 0.45, 0.96, self.active.commit_floor));
            }
            if let Some(&med_fail) = fail_confs.get(fail_confs.len() / 2) {
                candidate_floors.push(safe_clamp(med_fail + 0.01, 0.45, 0.96, self.active.commit_floor));
            }
        } else if mean_bias < -0.05 {
            let mut ok_confs: Vec<f64> = memory
                .all()
                .iter()
                .filter(|e| e.record.verification == EpisodeOutcomeKind::VerifiedMatch)
                .filter_map(|e| e.record.predicted_confidence.calibrated().map(|r| r.get()))
                .filter(|&c| c < self.active.commit_floor)
                .collect();
            ok_confs.sort_by(|a, b| a.total_cmp(b));
            if let Some(&min_ok) = ok_confs.first() {
                candidate_floors.push(safe_clamp(min_ok - 0.01, 0.45, 0.96, self.active.commit_floor));
            }
        }
        candidate_floors.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        for next_val in candidate_floors {
            if (next_val - self.active.commit_floor).abs() > 1e-6 {
                let mut cand = self.active.clone();
                cand.commit_floor = next_val;
                cand.generation = self.active.generation.saturating_add(1);
                proposals.push((
                    PolicyProposal {
                        id: format!("evo-{}", self.proposal_counter + 1),
                        parameter: "commit_floor".to_string(),
                        previous_value: self.active.commit_floor,
                        candidate_value: next_val,
                        rationale: format!(
                            "empirical_calibration_threshold(bias={:.3},drift={})",
                            mean_bias, has_drift
                        ),
                    },
                    cand,
                ));
            }
        }

        // Always test a modest opposite probe on `commit_floor` only when no bias diagnostic fired.
        if proposals.is_empty() {
            let next_val = safe_clamp(self.active.commit_floor + 0.05, 0.45, 0.96, self.active.commit_floor);
            if (next_val - self.active.commit_floor).abs() > 1e-6 {
                let mut cand = self.active.clone();
                cand.commit_floor = next_val;
                cand.generation = self.active.generation.saturating_add(1);
                proposals.push((
                    PolicyProposal {
                        id: format!("evo-{}", self.proposal_counter + 1),
                        parameter: "commit_floor".to_string(),
                        previous_value: self.active.commit_floor,
                        candidate_value: next_val,
                        rationale: "periodic_counterfactual_sensitivity_check".to_string(),
                    },
                    cand,
                ));
            }
        }

        // 3. Pick best strictly improving candidate via counterfactual replay.
        let mut best: Option<(PolicyProposal, EvolvedPolicySnapshot, f64)> = None;
        for (prop, cand_snap) in proposals {
            if guard_constitutional_lock(&prop.parameter).is_err() {
                continue;
            }
            let cand_score = Self::score_policy_on_episodes(&cand_snap, memory);
            if cand_score >= incumbent_score + MIN_IMPROVEMENT_MARGIN {
                let take = match &best {
                    None => true,
                    Some((_, _, prev_score)) => cand_score > *prev_score + 1e-9,
                };
                if take {
                    best = Some((prop, cand_snap, cand_score));
                }
            }
        }

        if let Some((prop, cand_snap, cand_score)) = best {
            self.proposal_counter = self.proposal_counter.saturating_add(1);
            let prop_id = format!("evo-{}", self.proposal_counter);
            // Checkpoint rollback target at the PROMISED `cand_score` (not worse old score!).
            self.previous_checkpoint = Some((prop_id.clone(), self.active.clone(), cand_score));
            self.active = cand_snap.clone();
            self.promotions = self.promotions.saturating_add(1);
            let detail = prop.rationale.clone();
            EvolutionOutcome {
                evaluated: true,
                promoted: true,
                rolled_back: false,
                incumbent_score,
                candidate_score: cand_score,
                detail,
                event: Some(KernelEvent::PolicyEvolved {
                    proposal_id: prop_id,
                    parameter: prop.parameter,
                    previous_value: prop.previous_value,
                    new_value: prop.candidate_value,
                    incumbent_score,
                    candidate_score: cand_score,
                    evidence_episodes: scored_eps,
                    rationale: prop.rationale,
                    snapshot: cand_snap,
                }),
            }
        } else {
            self.rejections = self.rejections.saturating_add(1);
            let reason = "no_candidate_beat_incumbent_above_margin".to_string();
            EvolutionOutcome {
                evaluated: true,
                promoted: false,
                rolled_back: false,
                incumbent_score,
                candidate_score: incumbent_score,
                detail: reason.clone(),
                event: Some(KernelEvent::PolicyProposalRejected { reason }),
            }
        }
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        match event {
            KernelEvent::PolicyEvolved {
                snapshot,
                proposal_id,
                candidate_score,
                ..
            } => {
                // Restore exact promoted `candidate_score` baseline (never hardcoded `0.0`!).
                self.previous_checkpoint =
                    Some((proposal_id.clone(), self.active.clone(), *candidate_score));
                self.active = snapshot.clone();
                self.promotions = self.promotions.saturating_add(1);
                if let Some(n) = proposal_id.strip_prefix("evo-") {
                    if let Ok(v) = n.parse::<u64>() {
                        if v > self.proposal_counter {
                            self.proposal_counter = v;
                        }
                    }
                }
            }
            KernelEvent::PolicyProposalRejected { .. } => {
                self.rejections = self.rejections.saturating_add(1);
            }
            KernelEvent::PolicyRolledBack { snapshot, .. } => {
                self.active = snapshot.clone();
                self.previous_checkpoint = None;
                self.rollbacks = self.rollbacks.saturating_add(1);
            }
            _ => {}
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.active.generation);
        for w in self.active.attention_weights {
            h.update_f64(w);
        }
        h.update_f64(self.active.curiosity_weight);
        h.update_f64(self.active.passive_observation_weight);
        h.update_f64(self.active.staleness_threshold);
        h.update_f64(self.active.min_grounding_score);
        h.update_f64(self.active.ambiguity_margin);
        h.update_f64(self.active.commit_floor);
        h.update_u64(self.proposal_counter);
        h.update_u64(self.promotions);
        h.update_u64(self.rollbacks);
        h.update_u64(self.rejections);
        match &self.previous_checkpoint {
            None => h.update_u64(0),
            Some((pid, snap, base)) => {
                h.update_u64(1);
                h.update_str(pid);
                h.update_u64(snap.generation);
                h.update_f64(snap.commit_floor);
                h.update_f64(*base);
            }
        }
    }

    pub(crate) fn write_state(&self, e: &mut ultron_contracts::BinEncoder) -> Result<(), ultron_contracts::PortError> {
        let write_snap = |en: &mut ultron_contracts::BinEncoder, s: &EvolvedPolicySnapshot| {
            for w in s.attention_weights {
                en.write_f64(w);
            }
            en.write_f64(s.curiosity_weight);
            en.write_f64(s.passive_observation_weight);
            en.write_f64(s.staleness_threshold);
            en.write_f64(s.min_grounding_score);
            en.write_f64(s.ambiguity_margin);
            en.write_f64(s.commit_floor);
            en.write_u64(s.generation);
        };
        write_snap(e, &self.active);
        e.write_opt(&self.previous_checkpoint, |en, (pid, snap, base)| {
            en.write_str(pid)?;
            write_snap(en, snap);
            en.write_f64(*base);
            Ok(())
        })?;
        e.write_u64(self.proposal_counter);
        e.write_u64(self.promotions);
        e.write_u64(self.rollbacks);
        e.write_u64(self.rejections);
        Ok(())
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let read_snap = |de: &mut ultron_contracts::BinDecoder<'_>| -> Result<EvolvedPolicySnapshot, ultron_contracts::PortError> {
            Ok(EvolvedPolicySnapshot {
                attention_weights: [de.read_f64()?, de.read_f64()?, de.read_f64()?, de.read_f64()?],
                curiosity_weight: de.read_f64()?,
                passive_observation_weight: de.read_f64()?,
                staleness_threshold: de.read_f64()?,
                min_grounding_score: de.read_f64()?,
                ambiguity_margin: de.read_f64()?,
                commit_floor: de.read_f64()?,
                generation: de.read_u64()?,
            })
        };
        let active = read_snap(d)?;
        let previous_checkpoint = d.read_opt(|de| {
            Ok((de.read_str()?, read_snap(de)?, de.read_f64()?))
        })?;
        Ok(Self {
            active,
            previous_checkpoint,
            proposal_counter: d.read_u64()?,
            promotions: d.read_u64()?,
            rollbacks: d.read_u64()?,
            rejections: d.read_u64()?,
        })
    }
}
