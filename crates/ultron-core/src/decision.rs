//! Calibrated Decision Commitment, Anytime Deliberation & Intent Correlation (`docs/04 §4`).
//!
//! - Decisions happen strictly inside the coherent World.
//! - Urgency-weighted deliberation budget: never deadlocks; evaluates explicit `NoActionWait`.
//! - Four commitment regimes: `AutonomousCommit`, `EpistemicProbe`, `ClarifyOrInquire`,
//!   `SafeHoldOrAbort` (plus explicit `NoActionWait`).
//! - Preserves full rejection rationale for every losing/blocked candidate.
//! - Tracks every open `IntentId` until a real `ActionOutcomeReport` settles it.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    AbortPolicy, ActionIntent, ActionOutcomeReport, BodyId, DecisionEvent, DecisionRegime,
    FeatureMap, GoalId, IntentId, KernelError, KernelEvent, MonotonicTick,
    Reliability, ReliabilityOrUnknown, ReversibilityClass, SafetyBounds, Sha256,
    UncertaintyHorizon, safe_clamp,
};

use crate::prediction::{ActionCandidate, PredictedTrajectory};
use crate::value::ValueAssessment;

#[derive(Clone, Debug, PartialEq)]
pub struct PendingIntent {
    pub intent: ActionIntent,
    pub parent_goal: Option<GoalId>,
    pub predicted_outcome: Option<String>,
    pub predicted_outcome_summary: String,
    pub predicted_confidence: ReliabilityOrUnknown,
    pub rejected_alternatives: Vec<(String, String)>,
    pub issued_at_tick: MonotonicTick,
    pub context_features: FeatureMap,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecisionOutput {
    pub decision_id: String,
    pub regime: DecisionRegime,
    pub chosen_intent: Option<ActionIntent>,
    pub rejected_alternatives: Vec<(String, String)>,
    pub rationale: String,
    pub event: KernelEvent,
}

#[derive(Clone, Debug, Default)]
pub struct DecisionEngine {
    decision_counter: u64,
    intent_counter: u64,
    pending_intents: BTreeMap<IntentId, PendingIntent>,
    intent_progress: BTreeMap<IntentId, (f64, String)>,
}

impl DecisionEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pending(&self, intent_id: &IntentId) -> Option<&PendingIntent> {
        self.pending_intents.get(intent_id)
    }

    pub fn pending_count(&self) -> usize {
        self.pending_intents.len()
    }

    pub fn pending_all(&self) -> impl Iterator<Item = &PendingIntent> {
        self.pending_intents.values()
    }

    pub fn progress_of(&self, intent_id: &IntentId) -> Option<(f64, &str)> {
        self.intent_progress
            .get(intent_id)
            .map(|(p, n)| (*p, n.as_str()))
    }

    pub fn all_progress(&self) -> &BTreeMap<IntentId, (f64, String)> {
        &self.intent_progress
    }

    /// Records live execution progress in `[0.0, 1.0]` for an open pending intent.
    pub fn report_progress(
        &mut self,
        intent_id: &IntentId,
        progress: f64,
        note: String,
    ) -> Result<KernelEvent, KernelError> {
        if !self.pending_intents.contains_key(intent_id) {
            return Err(KernelError::UnknownIntent(intent_id.as_str().to_string()));
        }
        if !progress.is_finite() || !(0.0..=1.0).contains(&progress) {
            return Err(KernelError::InvalidReliability(format!(
                "intent progress must be finite in [0.0, 1.0], got {}",
                progress
            )));
        }
        self.intent_progress
            .insert(intent_id.clone(), (progress, note.clone()));
        Ok(KernelEvent::IntentProgressUpdated {
            intent_id: intent_id.clone(),
            progress,
            note,
        })
    }

    /// Cancels an active pending intent immediately (cooperative abort queued for the Body).
    pub fn cancel_intent(
        &mut self,
        intent_id: &IntentId,
        reason: String,
    ) -> Result<(PendingIntent, KernelEvent), KernelError> {
        let pending = self
            .pending_intents
            .remove(intent_id)
            .ok_or_else(|| KernelError::UnknownIntent(intent_id.as_str().to_string()))?;
        self.intent_progress.remove(intent_id);
        Ok((
            pending,
            KernelEvent::IntentCancelled {
                intent_id: intent_id.clone(),
                reason,
            },
        ))
    }

    /// Preempts an active pending intent due to a higher-priority goal or safety interrupt.
    pub fn preempt_intent(
        &mut self,
        intent_id: &IntentId,
        preempted_by: String,
    ) -> Result<(PendingIntent, KernelEvent), KernelError> {
        let pending = self
            .pending_intents
            .remove(intent_id)
            .ok_or_else(|| KernelError::UnknownIntent(intent_id.as_str().to_string()))?;
        self.intent_progress.remove(intent_id);
        Ok((
            pending,
            KernelEvent::IntentPreempted {
                intent_id: intent_id.clone(),
                preempted_by,
            },
        ))
    }

    /// Evaluates candidates under an explicit `deliberation_budget_exhausted` flag
    /// (anytime semantics — never deadlocks!) and commits strictly one calibrated regime.
    #[allow(clippy::too_many_arguments)]
    pub fn decide(
        &mut self,
        now_tick: MonotonicTick,
        parent_goal: Option<GoalId>,
        candidates: &[(ActionCandidate, PredictedTrajectory, ValueAssessment)],
        adjusted_commit_floor: f64,
        ambiguity_requires_clarification: bool,
        deliberation_budget_exhausted: bool,
        preferred_body: Option<BodyId>,
    ) -> DecisionOutput {
        self.decide_with_body_resolver(now_tick, parent_goal, candidates,
            adjusted_commit_floor, ambiguity_requires_clarification,
            deliberation_budget_exhausted, |_| preferred_body.clone())
    }

    /// Resolve the executing body from the final selected candidate, never a prior ranking.
    #[allow(clippy::too_many_arguments)]
    pub fn decide_with_body_resolver(
        &mut self,
        now_tick: MonotonicTick,
        parent_goal: Option<GoalId>,
        candidates: &[(ActionCandidate, PredictedTrajectory, ValueAssessment)],
        adjusted_commit_floor: f64,
        ambiguity_requires_clarification: bool,
        deliberation_budget_exhausted: bool,
        resolve_body: impl Fn(&ActionCandidate) -> Option<BodyId>,
    ) -> DecisionOutput {
        self.decision_counter = self.decision_counter.saturating_add(1);
        let decision_id = format!("dec-{}", self.decision_counter);

        if ambiguity_requires_clarification {
            let rejected: Vec<(String, String)> = candidates
                .iter()
                .map(|(c, _, _)| (c.action_name.clone(), "deferred_for_clarification".to_string()))
                .collect();
            let ev = KernelEvent::DecisionCommitted(DecisionEvent {
                decision_id: decision_id.clone(),
                parent_goal_ref: parent_goal,
                regime: DecisionRegime::ClarifyOrInquire,
                rationale: "high_ambiguity_requires_clarification_before_guessing".to_string(),
                chosen_intent: None,
                predicted_confidence: ReliabilityOrUnknown::Unknown,
                rejected_alternatives: rejected.clone(),
                context_features: FeatureMap::new(),
            });
            return DecisionOutput {
                decision_id,
                regime: DecisionRegime::ClarifyOrInquire,
                chosen_intent: None,
                rejected_alternatives: rejected,
                rationale: "high_ambiguity_requires_clarification_before_guessing".to_string(),
                event: ev,
            };
        }

        // Partition Tier-1 valid candidates vs rejected ones while recording exact reasons.
        let mut rejected = Vec::new();
        let mut valid: Vec<&(ActionCandidate, PredictedTrajectory, ValueAssessment)> = Vec::new();
        for triple in candidates {
            if triple.2.tier_one_passed {
                valid.push(triple);
            } else {
                rejected.push((
                    triple.0.action_name.clone(),
                    triple.2.tier_one_rejection_reasons.join("; "),
                ));
            }
        }

        if valid.is_empty() {
            let ev = KernelEvent::DecisionCommitted(DecisionEvent {
                decision_id: decision_id.clone(),
                parent_goal_ref: parent_goal,
                regime: DecisionRegime::SafeHoldOrAbort,
                rationale: "no_candidate_passed_tier_one_gate".to_string(),
                chosen_intent: None,
                predicted_confidence: ReliabilityOrUnknown::Unknown,
                rejected_alternatives: rejected.clone(),
                context_features: FeatureMap::new(),
            });
            return DecisionOutput {
                decision_id,
                regime: DecisionRegime::SafeHoldOrAbort,
                chosen_intent: None,
                rejected_alternatives: rejected,
                rationale: "no_candidate_passed_tier_one_gate".to_string(),
                event: ev,
            };
        }

        // Under strict time deadline before convergence, prefer safest reversible probe / wait / hold.
        // Normalize NaN utility to NEG_INFINITY before total_cmp so sorting is strictly panic-free.
        valid.sort_by(|a, b| {
            let ua = if a.2.utility_score.is_nan() {
                f64::NEG_INFINITY
            } else {
                a.2.utility_score
            };
            let ub = if b.2.utility_score.is_nan() {
                f64::NEG_INFINITY
            } else {
                b.2.utility_score
            };
            ub.total_cmp(&ua)
                .then_with(|| a.0.action_name.cmp(&b.0.action_name))
        });

        let chosen_opt = if deliberation_budget_exhausted {
            valid
                .iter()
                .find(|(c, t, _)| {
                    t.preconditions_satisfied
                        && c.reversibility == ReversibilityClass::Reversible
                        && (c.is_epistemic_probe || c.is_wait_inaction)
                })
                .or_else(|| valid.iter().find(|(c, _, _)| c.is_wait_inaction))
                .copied()
        } else {
            Some(valid[0])
        };

        let Some(chosen) = chosen_opt else {
            for other in &valid {
                rejected.push((
                    other.0.action_name.clone(),
                    "deliberation_budget_exhausted_no_safe_fallback".to_string(),
                ));
            }
            let rationale = "deliberation_budget_exhausted_no_safe_reversible_fallback".to_string();
            let ev = KernelEvent::DecisionCommitted(DecisionEvent {
                decision_id: decision_id.clone(),
                parent_goal_ref: parent_goal,
                regime: DecisionRegime::SafeHoldOrAbort,
                rationale: rationale.clone(),
                chosen_intent: None,
                predicted_confidence: ReliabilityOrUnknown::Unknown,
                rejected_alternatives: rejected.clone(),
                context_features: FeatureMap::new(),
            });
            return DecisionOutput {
                decision_id,
                regime: DecisionRegime::SafeHoldOrAbort,
                chosen_intent: None,
                rejected_alternatives: rejected,
                rationale,
                event: ev,
            };
        };

        for other in &valid {
            if other.0.action_name != chosen.0.action_name {
                rejected.push((
                    other.0.action_name.clone(),
                    format!("lower_utility({:.2} < {:.2})", other.2.utility_score, chosen.2.utility_score),
                ));
            }
        }

        let (pred_conf, pred_opt, pred_summary) = match &chosen.1.projection {
            UncertaintyHorizon::Projected {
                outcome, confidence, ..
            } => (
                ReliabilityOrUnknown::Calibrated(*confidence),
                Some(outcome.clone()),
                outcome.clone(),
            ),
            UncertaintyHorizon::BeyondHorizonUnknown { .. } => (
                ReliabilityOrUnknown::Unknown,
                None,
                "unknown_outcome".to_string(),
            ),
        };

        // Determine calibrated commitment regime (`docs/04 §4.2`).
        let (regime, emit_intent, rationale) = if chosen.0.is_wait_inaction {
            (
                DecisionRegime::NoActionWait,
                false,
                "explicit_wait_higher_expected_value_or_deadline_fallback".to_string(),
            )
        } else if !chosen.1.preconditions_satisfied {
            (
                DecisionRegime::SafeHoldOrAbort,
                false,
                format!(
                    "missing_preconditions:{}",
                    chosen.1.missing_preconditions.join(",")
                ),
            )
        } else {
            let conf_val = pred_conf.calibrated().map(|r| r.get()).unwrap_or(0.0);
            if chosen.0.is_epistemic_probe {
                if chosen.0.reversibility == ReversibilityClass::Reversible {
                    (
                        DecisionRegime::EpistemicProbe,
                        true,
                        "reversible_epistemic_probe_to_collapse_uncertainty".to_string(),
                    )
                } else {
                    (
                        DecisionRegime::SafeHoldOrAbort,
                        false,
                        "epistemic_probe_rejected_not_reversible".to_string(),
                    )
                }
            } else if chosen.0.reversibility == ReversibilityClass::Irreversible {
                // Hard safety gate: autonomous irreversible actuation requires explicit confirmation
                // and must never fire below the `0.75` commit floor (`AUD-H05`).
                (
                    DecisionRegime::SafeHoldOrAbort,
                    false,
                    format!(
                        "irreversible_requires_explicit_confirmation(conf={:.2},floor={:.2})",
                        conf_val,
                        adjusted_commit_floor.max(0.75)
                    ),
                )
            } else {
                let required_floor =
                    if chosen.0.reversibility == ReversibilityClass::PartiallyReversible {
                        adjusted_commit_floor.max(0.75)
                    } else {
                        adjusted_commit_floor
                    };
                if conf_val >= required_floor {
                    (
                        DecisionRegime::AutonomousCommit,
                        true,
                        format!(
                            "confidence({:.2}) >= required_floor({:.2})",
                            conf_val, required_floor
                        ),
                    )
                } else {
                    (
                        DecisionRegime::SafeHoldOrAbort,
                        false,
                        format!(
                            "below_commit_floor({:.2} < {:.2})_safe_hold",
                            conf_val, required_floor
                        ),
                    )
                }
            }
        };

        let chosen_intent = if emit_intent {
            self.intent_counter = self.intent_counter.saturating_add(1);
            let iid = IntentId::new(format!("int-{}", self.intent_counter));
            let (params, clean_preconditions, _explicit_body) =
                chosen.0.extract_parameters_and_preconditions();
            let intent = ActionIntent {
                intent_id: iid.clone(),
                desired_effect: chosen.0.action_name.clone(),
                parameters: params,
                preconditions_expected: clean_preconditions,
                predicted_outcome_summary: pred_summary.clone(),
                validity_timeout_ticks: 20,
                reversibility_class: chosen.0.reversibility,
                safety_bounds: SafetyBounds {
                    max_duration_ticks: 20,
                    max_effort_ratio: Reliability::new(safe_clamp(
                        chosen.0.estimated_effort,
                        0.0,
                        1.0,
                        1.0,
                    ))
                    .unwrap_or(Reliability::ONE),
                    allow_irreversible: false,
                    abort_on_reflex: true,
                },
                abort_policy: AbortPolicy::PauseAndReport,
                target_body_selection: resolve_body(&chosen.0),
            };
            self.pending_intents.insert(
                iid,
                PendingIntent {
                    intent: intent.clone(),
                    parent_goal: parent_goal.clone(),
                    predicted_outcome: pred_opt,
                    predicted_outcome_summary: pred_summary,
                    predicted_confidence: pred_conf,
                    rejected_alternatives: rejected.clone(),
                    issued_at_tick: now_tick,
                    context_features: chosen.0.observed_features.clone(),
                },
            );
            Some(intent)
        } else {
            None
        };

        let ev = KernelEvent::DecisionCommitted(DecisionEvent {
            decision_id: decision_id.clone(),
            parent_goal_ref: parent_goal,
            regime,
            rationale: rationale.clone(),
            chosen_intent: chosen_intent.clone(),
            predicted_confidence: pred_conf,
            rejected_alternatives: rejected.clone(),
            context_features: if emit_intent {
                chosen.0.observed_features.clone()
            } else {
                FeatureMap::new()
            },
        });

        DecisionOutput {
            decision_id,
            regime,
            chosen_intent,
            rejected_alternatives: rejected,
            rationale,
            event: ev,
        }
    }

    /// Correlates an `ActionOutcomeReport` strictly by `intent_id` (`docs/05 §2.4`).
    /// Rejects unknown/unmatched intent IDs so phantom success reports cannot corrupt Learning!
    pub fn settle_outcome(
        &mut self,
        report: &ActionOutcomeReport,
    ) -> Result<(PendingIntent, KernelEvent), KernelError> {
        let pending_issued = self
            .pending_intents
            .get(&report.intent_id)
            .ok_or_else(|| KernelError::UnknownIntent(report.intent_id.as_str().to_string()))?
            .issued_at_tick;
        if report.monotonic_completion_clock.0 < pending_issued.0 {
            return Err(KernelError::InvalidReliability(format!(
                "outcome completion tick {} precedes intent issued tick {}",
                report.monotonic_completion_clock.0, pending_issued.0
            )));
        }
        let pending = self
            .pending_intents
            .remove(&report.intent_id)
            .ok_or_else(|| KernelError::UnknownIntent(report.intent_id.as_str().to_string()))?;
        self.intent_progress.remove(&report.intent_id);
        let ev = KernelEvent::IntentOutcomeRecorded {
            intent_id: report.intent_id.clone(),
            status: report.execution_status,
            observed_post_state_ref: report.observed_post_state_ref.clone(),
            reflex_reason: report.reflex_reason.clone(),
        };
        Ok((pending, ev))
    }

    /// Expires overdue pending intents whose validity timeout passed with zero outcome report,
    /// returning `IntentExpired` events so phantom late reports can never corrupt Learning.
    pub fn expire_overdue(&mut self, now_tick: MonotonicTick) -> Vec<KernelEvent> {
        let overdue: Vec<IntentId> = self
            .pending_intents
            .iter()
            .filter(|(_, p)| {
                now_tick.elapsed_since(p.issued_at_tick) > p.intent.validity_timeout_ticks
            })
            .map(|(id, _)| id.clone())
            .collect();
        let mut events = Vec::new();
        for id in overdue {
            self.pending_intents.remove(&id);
            self.intent_progress.remove(&id);
            events.push(KernelEvent::IntentExpired {
                intent_id: id,
                expired_at_tick: now_tick,
            });
        }
        events
    }

    pub fn replay_event(&mut self, tick: MonotonicTick, event: &KernelEvent) {
        match event {
            KernelEvent::DecisionCommitted(de) => {
                if let Some(n) = de.decision_id.strip_prefix("dec-") {
                    if let Ok(v) = n.parse::<u64>() {
                        if v > self.decision_counter {
                            self.decision_counter = v;
                        }
                    }
                } else {
                    self.decision_counter = self.decision_counter.saturating_add(1);
                }
                if let Some(intent) = &de.chosen_intent {
                    if let Some(n) = intent.intent_id.as_str().strip_prefix("int-") {
                        if let Ok(v) = n.parse::<u64>() {
                            if v > self.intent_counter {
                                self.intent_counter = v;
                            }
                        }
                    } else {
                        self.intent_counter = self.intent_counter.saturating_add(1);
                    }
                    let pred_opt = match de.predicted_confidence {
                        ReliabilityOrUnknown::Calibrated(_) => {
                            Some(intent.predicted_outcome_summary.clone())
                        }
                        ReliabilityOrUnknown::Unknown => None,
                    };
                    self.pending_intents.insert(
                        intent.intent_id.clone(),
                        PendingIntent {
                            intent: intent.clone(),
                            parent_goal: de.parent_goal_ref.clone(),
                            predicted_outcome: pred_opt,
                            predicted_outcome_summary: intent.predicted_outcome_summary.clone(),
                            predicted_confidence: de.predicted_confidence,
                            rejected_alternatives: de.rejected_alternatives.clone(),
                            issued_at_tick: tick,
                            context_features: de.context_features.clone(),
                        },
                    );
                }
            }
            KernelEvent::IntentOutcomeRecorded { intent_id, .. }
            | KernelEvent::IntentExpired { intent_id, .. }
            | KernelEvent::IntentCancelled { intent_id, .. }
            | KernelEvent::IntentPreempted { intent_id, .. } => {
                self.pending_intents.remove(intent_id);
                self.intent_progress.remove(intent_id);
            }
            KernelEvent::IntentProgressUpdated {
                intent_id,
                progress,
                note,
            } => {
                if self.pending_intents.contains_key(intent_id) {
                    self.intent_progress
                        .insert(intent_id.clone(), (*progress, note.clone()));
                }
            }
            _ => {}
        }
    }

    /// Appends post-selection rejections (e.g., Pareto-dominated candidates) to a pending intent
    /// so `pending_intents` mirrors `DecisionEvent::rejected_alternatives` across replay.
    pub fn append_rejected_alternatives(
        &mut self,
        intent_id: Option<&IntentId>,
        extra: &[(String, String)],
    ) {
        if extra.is_empty() {
            return;
        }
        if let Some(iid) = intent_id {
            if let Some(pending) = self.pending_intents.get_mut(iid) {
                pending.rejected_alternatives.extend(extra.iter().cloned());
            }
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.decision_counter);
        h.update_u64(self.intent_counter);
        h.update_u64(self.pending_intents.len() as u64);
        for (id, p) in &self.pending_intents {
            h.update_str(id.as_str());
            h.update_str(&p.intent.desired_effect);
            h.update_u64(p.intent.parameters.len() as u64);
            for (pk, pv) in &p.intent.parameters {
                h.update_str(pk);
                h.update_str(pv);
            }
            h.update_u64(p.intent.preconditions_expected.len() as u64);
            for pre in &p.intent.preconditions_expected {
                h.update_str(pre);
            }
            h.update_u64(p.intent.validity_timeout_ticks);
            h.update_u64(p.intent.reversibility_class as u64);
            h.update_u64(p.intent.safety_bounds.max_duration_ticks);
            h.update_f64(p.intent.safety_bounds.max_effort_ratio.get());
            h.update_bool(p.intent.safety_bounds.allow_irreversible);
            h.update_bool(p.intent.safety_bounds.abort_on_reflex);
            h.update_u64(p.intent.abort_policy as u64);
            h.update_bool(p.intent.target_body_selection.is_some());
            if let Some(b) = &p.intent.target_body_selection {
                h.update_str(b.as_str());
            }
            h.update_u64(p.issued_at_tick.0);
            h.update_bool(p.parent_goal.is_some());
            if let Some(g) = &p.parent_goal {
                h.update_str(g.as_str());
            }
            h.update_bool(p.predicted_outcome.is_some());
            if let Some(o) = &p.predicted_outcome {
                h.update_str(o);
            }
            h.update_str(&p.intent.predicted_outcome_summary);
            h.update_str(&p.predicted_outcome_summary);
            match p.predicted_confidence {
                ReliabilityOrUnknown::Unknown => h.update_u64(0),
                ReliabilityOrUnknown::Calibrated(r) => {
                    h.update_u64(1);
                    h.update_f64(r.get());
                }
            }
            h.update_u64(p.rejected_alternatives.len() as u64);
            for (a, b) in &p.rejected_alternatives {
                h.update_str(a);
                h.update_str(b);
            }
            h.update_u64(p.context_features.len() as u64);
            for (fk, fv) in &p.context_features {
                h.update_str(fk);
                h.update_str(&fv.canonical_string());
            }
        }
        h.update_u64(self.intent_progress.len() as u64);
        for (id, (prog, note)) in &self.intent_progress {
            h.update_str(id.as_str());
            h.update_f64(*prog);
            h.update_str(note);
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_u64(self.decision_counter);
        e.write_u64(self.intent_counter);
        e.write_map(
            &self.pending_intents,
            |en, id| en.write_str(id.as_str()),
            |en, p| {
                let i = &p.intent;
                en.write_str(i.intent_id.as_str())?;
                en.write_str(&i.desired_effect)?;
                en.write_map(&i.parameters, |e2, k| e2.write_str(k), |e2, v| e2.write_str(v))?;
                en.write_vec(&i.preconditions_expected, |e2, s| e2.write_str(s))?;
                en.write_str(&i.predicted_outcome_summary)?;
                en.write_u64(i.validity_timeout_ticks);
                en.write_u8(match i.reversibility_class {
                    ReversibilityClass::Reversible => 0,
                    ReversibilityClass::PartiallyReversible => 1,
                    ReversibilityClass::Irreversible => 2,
                });
                en.write_u64(i.safety_bounds.max_duration_ticks);
                en.write_rel(i.safety_bounds.max_effort_ratio);
                en.write_bool(i.safety_bounds.allow_irreversible);
                en.write_bool(i.safety_bounds.abort_on_reflex);
                en.write_u8(match i.abort_policy {
                    AbortPolicy::HaltImmediately => 0,
                    AbortPolicy::ReturnToSafeState => 1,
                    AbortPolicy::PauseAndReport => 2,
                });
                en.write_opt(&i.target_body_selection, |e2, b| e2.write_str(b.as_str()))?;
                en.write_opt(&p.parent_goal, |e2, g| e2.write_str(g.as_str()))?;
                en.write_opt(&p.predicted_outcome, |e2, s| e2.write_str(s))?;
                en.write_str(&p.predicted_outcome_summary)?;
                en.write_rel_or_unknown(&p.predicted_confidence);
                en.write_vec(&p.rejected_alternatives, |e2, (a, b)| {
                    e2.write_str(a)?;
                    e2.write_str(b)
                })?;
                en.write_u64(p.issued_at_tick.0);
                en.write_feature_map(&p.context_features)
            },
        )?;
        e.write_map(
            &self.intent_progress,
            |en, id| en.write_str(id.as_str()),
            |en, (prog, note)| {
                en.write_f64(*prog);
                en.write_str(note)
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let decision_counter = d.read_u64()?;
        let intent_counter = d.read_u64()?;
        let pending_intents = d.read_map(
            |de| Ok(IntentId::new(de.read_str()?)),
            |de| {
                let intent_id = IntentId::new(de.read_str()?);
                let desired_effect = de.read_str()?;
                let parameters = de.read_map(|d2| d2.read_str(), |d2| d2.read_str())?;
                let preconditions_expected = de.read_vec(|d2| d2.read_str())?;
                let predicted_outcome_summary_i = de.read_str()?;
                let validity_timeout_ticks = de.read_u64()?;
                let reversibility_class = match de.read_u8()? {
                    0 => ReversibilityClass::Reversible,
                    1 => ReversibilityClass::PartiallyReversible,
                    2 => ReversibilityClass::Irreversible,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".into(),
                            detail: alloc::format!("invalid ReversibilityClass {}", other),
                        });
                    }
                };
                let safety_bounds = SafetyBounds {
                    max_duration_ticks: de.read_u64()?,
                    max_effort_ratio: de.read_rel()?,
                    allow_irreversible: de.read_bool()?,
                    abort_on_reflex: de.read_bool()?,
                };
                let abort_policy = match de.read_u8()? {
                    0 => AbortPolicy::HaltImmediately,
                    1 => AbortPolicy::ReturnToSafeState,
                    2 => AbortPolicy::PauseAndReport,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".into(),
                            detail: alloc::format!("invalid AbortPolicy {}", other),
                        });
                    }
                };
                let target_body_selection =
                    de.read_opt(|d2| Ok(BodyId::new(d2.read_str()?)))?;
                let parent_goal = de.read_opt(|d2| Ok(GoalId::new(d2.read_str()?)))?;
                let predicted_outcome = de.read_opt(|d2| d2.read_str())?;
                let predicted_outcome_summary = de.read_str()?;
                let predicted_confidence = de.read_rel_or_unknown()?;
                let rejected_alternatives =
                    de.read_vec(|d2| Ok((d2.read_str()?, d2.read_str()?)))?;
                let issued_at_tick = MonotonicTick(de.read_u64()?);
                let context_features = de.read_feature_map()?;
                Ok(PendingIntent {
                    intent: ActionIntent {
                        intent_id,
                        desired_effect,
                        parameters,
                        preconditions_expected,
                        predicted_outcome_summary: predicted_outcome_summary_i,
                        validity_timeout_ticks,
                        reversibility_class,
                        safety_bounds,
                        abort_policy,
                        target_body_selection,
                    },
                    parent_goal,
                    predicted_outcome,
                    predicted_outcome_summary,
                    predicted_confidence,
                    rejected_alternatives,
                    issued_at_tick,
                    context_features,
                })
            },
        )?;
        let intent_progress = d.read_map(
            |de| Ok(IntentId::new(de.read_str()?)),
            |de| {
                let p = de.read_finite_f64()?;
                if !(0.0..=1.0).contains(&p) {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".into(),
                        detail: "intent_progress out of [0,1] bounds".into(),
                    });
                }
                Ok((p, de.read_str()?))
            },
        )?;
        Ok(Self {
            decision_counter,
            intent_counter,
            pending_intents,
            intent_progress,
        })
    }
}
