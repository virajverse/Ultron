//! Canonical, versioned, little-endian binary codec for `StampedEvent` & `InnatePriors`.
//!
//! Zero external crates, zero `unsafe`, exact bit-level `f64` round-trip, strict bounds
//! checks against corrupt lengths/OOM, and validated enum/`Reliability` decoding.

use std::collections::BTreeMap;

use ultron_contracts::{
    AbortPolicy, ActionIntent, AgentBeliefEvent, AgentEngagementState, BodyHealth, BodyId,
    CalibrationBucketEvent, CausalSampleEvent, CausalSeq, ContradictionEvent, DecisionEvent,
    DecisionRegime, DialogueTurnEvent, EntityId, EpistemicStatus, EpisodeId, EpisodeOutcomeKind,
    EpisodeRecordEvent, EvolvedPolicySnapshot, ExecutionStatus, FaultSeverity, FeatureEffect,
    FeatureMap, FeaturePredicate, FeatureValue, GoalId, GoalOrigin, GoalState, HealthFault,
    HypothesisId, IdentityComponentKind, IntentId, KernelEvent, LatentConceptEvent,
    MacroSkillEvent, MonotonicTick, ObservationId, OutcomePolarity, PortError, PrincipleEvent,
    PrincipleId, PrincipleOrigin, ProvenanceId, RelationId, Reliability, ReliabilityOrUnknown,
    ReversibilityClass, RootCauseClass, SafetyBounds, ScmEquationEvent, ScmEquationKind, SelfId,
    SpatialPoseEvent, StampedEvent, TopicBoundaryEvent, WorldEntityEvent, WorldRelationEvent,
    WorldStratum,
};
use ultron_core::InnatePriors;

pub const FORMAT_VERSION: u32 = 3;
pub const LEGACY_FORMAT_VERSION: u32 = 1;
pub const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;
const MAX_COLLECTION_LEN: usize = 1_000_000;
const MAX_STR_BYTES: usize = 4 * 1024 * 1024;

fn err(detail: impl Into<String>) -> PortError {
    PortError {
        adapter: "ultron-store:codec".to_string(),
        detail: detail.into(),
    }
}

pub struct Encoder {
    buf: Vec<u8>,
}

impl Encoder {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
        }
    }

    pub fn finish(self) -> Vec<u8> {
        self.buf
    }

    pub fn write_u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn write_bool(&mut self, v: bool) {
        self.buf.push(if v { 1 } else { 0 });
    }

    pub fn write_u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_usize(&mut self, v: usize) {
        self.write_u64(v as u64);
    }

    pub fn write_f64(&mut self, v: f64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_raw_bytes(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_str(&mut self, s: &str) -> Result<(), PortError> {
        if s.len() > MAX_STR_BYTES {
            return Err(err(format!("string exceeds max length {}", MAX_STR_BYTES)));
        }
        self.write_u32(s.len() as u32);
        self.buf.extend_from_slice(s.as_bytes());
        Ok(())
    }

    fn write_opt<T>(
        &mut self,
        opt: &Option<T>,
        f: impl FnOnce(&mut Self, &T) -> Result<(), PortError>,
    ) -> Result<(), PortError> {
        match opt {
            None => {
                self.write_u8(0);
                Ok(())
            }
            Some(v) => {
                self.write_u8(1);
                f(self, v)
            }
        }
    }

    fn write_vec<T>(
        &mut self,
        items: &[T],
        mut f: impl FnMut(&mut Self, &T) -> Result<(), PortError>,
    ) -> Result<(), PortError> {
        if items.len() > MAX_COLLECTION_LEN {
            return Err(err("vector exceeds max collection length"));
        }
        self.write_u32(items.len() as u32);
        for item in items {
            f(self, item)?;
        }
        Ok(())
    }

    fn write_map_str_str(&mut self, m: &BTreeMap<String, String>) -> Result<(), PortError> {
        if m.len() > MAX_COLLECTION_LEN {
            return Err(err("map exceeds max collection length"));
        }
        self.write_u32(m.len() as u32);
        for (k, v) in m {
            self.write_str(k)?;
            self.write_str(v)?;
        }
        Ok(())
    }

    fn write_feature_value(&mut self, fv: &FeatureValue) -> Result<(), PortError> {
        match fv {
            FeatureValue::Bool(b) => {
                self.write_u8(0);
                self.write_bool(*b);
            }
            FeatureValue::Num(n) => {
                self.write_u8(1);
                self.write_f64(*n);
            }
            FeatureValue::Cat(s) => {
                self.write_u8(2);
                self.write_str(s)?;
            }
        }
        Ok(())
    }

    fn write_feature_map(&mut self, m: &FeatureMap) -> Result<(), PortError> {
        if m.len() > MAX_COLLECTION_LEN {
            return Err(err("feature map exceeds max collection length"));
        }
        self.write_u32(m.len() as u32);
        for (k, v) in m {
            self.write_str(k)?;
            self.write_feature_value(v)?;
        }
        Ok(())
    }

    fn write_feature_predicate(&mut self, p: &FeaturePredicate) -> Result<(), PortError> {
        match p {
            FeaturePredicate::EqBool { key, expected } => {
                self.write_u8(0);
                self.write_str(key)?;
                self.write_bool(*expected);
            }
            FeaturePredicate::EqCat { key, expected } => {
                self.write_u8(1);
                self.write_str(key)?;
                self.write_str(expected)?;
            }
            FeaturePredicate::NeCat { key, forbidden } => {
                self.write_u8(2);
                self.write_str(key)?;
                self.write_str(forbidden)?;
            }
            FeaturePredicate::GtNum { key, threshold } => {
                self.write_u8(3);
                self.write_str(key)?;
                self.write_f64(*threshold);
            }
            FeaturePredicate::LeNum { key, threshold } => {
                self.write_u8(4);
                self.write_str(key)?;
                self.write_f64(*threshold);
            }
        }
        Ok(())
    }

    fn write_feature_effect(&mut self, e: &FeatureEffect) -> Result<(), PortError> {
        match e {
            FeatureEffect::SetBool { key, value } => {
                self.write_u8(0);
                self.write_str(key)?;
                self.write_bool(*value);
            }
            FeatureEffect::SetCat { key, value } => {
                self.write_u8(1);
                self.write_str(key)?;
                self.write_str(value)?;
            }
            FeatureEffect::SetNum { key, value } => {
                self.write_u8(2);
                self.write_str(key)?;
                self.write_f64(*value);
            }
            FeatureEffect::DeltaNum { key, delta } => {
                self.write_u8(3);
                self.write_str(key)?;
                self.write_f64(*delta);
            }
            FeatureEffect::Clear { key } => {
                self.write_u8(4);
                self.write_str(key)?;
            }
        }
        Ok(())
    }

    fn write_rel_or_unknown(&mut self, r: &ReliabilityOrUnknown) {
        match r {
            ReliabilityOrUnknown::Unknown => self.write_u8(0),
            ReliabilityOrUnknown::Calibrated(rel) => {
                self.write_u8(1);
                self.write_f64(rel.get());
            }
        }
    }

    fn write_action_intent(&mut self, intent: &ActionIntent) -> Result<(), PortError> {
        self.write_str(intent.intent_id.as_str())?;
        self.write_str(&intent.desired_effect)?;
        self.write_map_str_str(&intent.parameters)?;
        self.write_vec(&intent.preconditions_expected, |e, s| e.write_str(s))?;
        self.write_str(&intent.predicted_outcome_summary)?;
        self.write_u64(intent.validity_timeout_ticks);
        self.write_u8(match intent.reversibility_class {
            ReversibilityClass::Reversible => 0,
            ReversibilityClass::PartiallyReversible => 1,
            ReversibilityClass::Irreversible => 2,
        });
        self.write_u64(intent.safety_bounds.max_duration_ticks);
        self.write_f64(intent.safety_bounds.max_effort_ratio.get());
        self.write_bool(intent.safety_bounds.allow_irreversible);
        self.write_bool(intent.safety_bounds.abort_on_reflex);
        self.write_u8(match intent.abort_policy {
            AbortPolicy::HaltImmediately => 0,
            AbortPolicy::ReturnToSafeState => 1,
            AbortPolicy::PauseAndReport => 2,
        });
        self.write_opt(&intent.target_body_selection, |e, b| e.write_str(b.as_str()))
    }

    fn write_evolved_snapshot(&mut self, snap: &EvolvedPolicySnapshot) {
        for w in snap.attention_weights {
            self.write_f64(w);
        }
        self.write_f64(snap.curiosity_weight);
        self.write_f64(snap.passive_observation_weight);
        self.write_f64(snap.staleness_threshold);
        self.write_f64(snap.min_grounding_score);
        self.write_f64(snap.ambiguity_margin);
        self.write_f64(snap.commit_floor);
        self.write_u64(snap.generation);
    }

    pub fn write_priors(&mut self, p: &InnatePriors) {
        self.write_bool(p.epistemic_honesty_baseline);
        self.write_bool(p.tier_one_safety_and_integrity_locked);
        self.write_bool(p.boundary_discovery_ready);
        self.write_f64(p.intrinsic_curiosity_weight);
        self.write_f64(p.staleness_threshold);
        self.write_f64(p.autonomous_commit_confidence_floor);
        self.write_f64(p.identity_max_single_step_drift);
        self.write_u32(p.identity_min_evidence_episodes);
        self.write_f64(p.passive_observation_weight);
        self.write_f64(p.min_grounding_score);
        self.write_f64(p.ambiguity_margin);
        self.write_f64(p.safety_bypass_threshold);
        self.write_usize(p.max_rule_depth);
    }

    pub fn write_stamped_event(&mut self, se: &StampedEvent) -> Result<(), PortError> {
        self.write_u64(se.seq.0);
        self.write_u64(se.tick.0);
        self.write_kernel_event(&se.event)
    }

    fn write_kernel_event(&mut self, ev: &KernelEvent) -> Result<(), PortError> {
        match ev {
            KernelEvent::SelfInitialized { self_id } => {
                self.write_u8(0);
                self.write_str(self_id.as_str())?;
            }
            KernelEvent::IdentityComponentUpdated {
                component,
                key,
                value,
                evidence_count,
                confidence,
                provenance,
            } => {
                self.write_u8(1);
                self.write_u8(encode_identity_component(*component));
                self.write_str(key)?;
                self.write_str(value)?;
                self.write_u32(*evidence_count);
                self.write_f64(confidence.get());
                self.write_str(provenance.as_str())?;
            }
            KernelEvent::WorldEntityUpserted(w) => {
                self.write_u8(2);
                self.write_str(w.entity_id.as_str())?;
                self.write_u8(encode_stratum(w.stratum));
                self.write_str(&w.label)?;
                self.write_map_str_str(&w.attributes)?;
                self.write_feature_map(&w.features)?;
                self.write_u8(encode_status(w.status));
                self.write_f64(w.confidence.get());
                self.write_f64(w.base_confidence.get());
                self.write_f64(w.log_odds);
                self.write_vec(&w.source_ids, |e, s| e.write_str(s))?;
                for word in w.source_overflow_bloom {
                    self.write_u64(word);
                }
                self.write_str(w.provenance.as_str())?;
                self.write_u64(w.last_observed_tick.0);
                self.write_f64(w.staleness_rate_per_tick);
                self.write_bool(w.is_decay_update);
            }
            KernelEvent::WorldRelationUpserted(r) => {
                self.write_u8(3);
                self.write_str(r.relation_id.as_str())?;
                self.write_u8(encode_stratum(r.stratum));
                self.write_str(r.from_entity.as_str())?;
                self.write_str(&r.predicate)?;
                self.write_str(r.to_entity.as_str())?;
                self.write_bool(r.is_causal);
                self.write_u8(encode_status(r.status));
                self.write_f64(r.confidence.get());
                self.write_str(r.provenance.as_str())?;
            }
            KernelEvent::HypothesisRecorded {
                hypothesis_id,
                statement,
                stratum,
                status,
                confidence,
                provenance,
                source_is_external_claim,
            } => {
                self.write_u8(4);
                self.write_str(hypothesis_id.as_str())?;
                self.write_str(statement)?;
                self.write_u8(encode_stratum(*stratum));
                self.write_u8(encode_status(*status));
                self.write_f64(confidence.get());
                self.write_str(provenance.as_str())?;
                self.write_bool(*source_is_external_claim);
            }
            KernelEvent::ContradictionOpened(c) => {
                self.write_u8(5);
                self.write_str(&c.contradiction_id)?;
                self.write_str(&c.target_key)?;
                self.write_str(&c.existing_claim)?;
                self.write_opt(&c.existing_feature_value, |e, fv| e.write_feature_value(fv))?;
                self.write_str(&c.existing_source_id)?;
                self.write_f64(c.existing_confidence.get());
                self.write_u32(c.existing_evidence_count);
                self.write_str(&c.incoming_claim)?;
                self.write_opt(&c.incoming_feature_value, |e, fv| e.write_feature_value(fv))?;
                self.write_str(&c.incoming_source_id)?;
                self.write_f64(c.incoming_confidence.get());
                self.write_u32(c.incoming_evidence_count);
                self.write_f64(c.incoming_source_weight);
                self.write_bool(c.high_stakes_paused);
                self.write_str(c.provenance.as_str())?;
            }
            KernelEvent::ContradictionResolved {
                contradiction_id,
                winning_key,
                superseded_key,
                winning_is_incoming,
                rationale,
            } => {
                self.write_u8(6);
                self.write_str(contradiction_id)?;
                self.write_str(winning_key)?;
                self.write_str(superseded_key)?;
                self.write_bool(*winning_is_incoming);
                self.write_str(rationale)?;
            }
            KernelEvent::CausalSampleRecorded(s) => {
                self.write_u8(7);
                self.write_str(s.episode_id.as_str())?;
                self.write_str(&s.action)?;
                self.write_feature_map(&s.features)?;
                self.write_str(&s.outcome_label)?;
                self.write_vec(&s.effect_deltas, |e, eff| e.write_feature_effect(eff))?;
                self.write_bool(s.is_intervention);
                self.write_f64(s.weight);
            }
            KernelEvent::EpisodeRecorded(ep) => {
                self.write_u8(8);
                self.write_str(ep.episode_id.as_str())?;
                self.write_vec(&ep.context_entity_refs, |e, id| e.write_str(id.as_str()))?;
                self.write_vec(&ep.active_goal_refs, |e, id| e.write_str(id.as_str()))?;
                self.write_str(&ep.prediction_summary)?;
                self.write_rel_or_unknown(&ep.predicted_confidence);
                self.write_str(&ep.committed_action_summary)?;
                self.write_vec(&ep.rejected_alternatives, |e, (a, b)| {
                    e.write_str(a)?;
                    e.write_str(b)
                })?;
                self.write_str(&ep.observed_outcome_summary)?;
                self.write_u8(encode_episode_outcome(ep.verification));
                self.write_rel_or_unknown(&ep.error_magnitude);
                self.write_opt(&ep.attribution, |e, a| {
                    e.write_u8(encode_root_cause(*a));
                    Ok(())
                })?;
                self.write_u8(encode_status(ep.epistemic_status));
                self.write_str(ep.provenance.as_str())?;
                self.write_opt(&ep.linked_intent_id, |e, id| e.write_str(id.as_str()))?;
            }
            KernelEvent::EpisodeCompressed {
                summary_id,
                covered_episodes,
                preserved_failure_ids,
                max_keep_recent,
                summary_note,
            } => {
                self.write_u8(9);
                self.write_str(summary_id)?;
                self.write_vec(covered_episodes, |e, id| e.write_str(id.as_str()))?;
                self.write_vec(preserved_failure_ids, |e, id| e.write_str(id.as_str()))?;
                self.write_usize(*max_keep_recent);
                self.write_str(summary_note)?;
            }
            KernelEvent::PrincipleUpserted(p) => {
                self.write_u8(10);
                self.write_str(p.principle_id.as_str())?;
                self.write_u8(match p.origin {
                    PrincipleOrigin::ContrastiveInduction => 0,
                    PrincipleOrigin::TagReinforced => 1,
                });
                self.write_u8(match p.outcome_polarity {
                    OutcomePolarity::StateChange => 0,
                    OutcomePolarity::NoChange => 1,
                });
                self.write_vec(&p.preconditions, |e, s| e.write_str(s))?;
                self.write_vec(&p.predicates, |e, pred| e.write_feature_predicate(pred))?;
                self.write_str(&p.cause_or_action)?;
                self.write_str(&p.mechanism)?;
                self.write_str(&p.expected_effect)?;
                self.write_vec(&p.effects, |e, eff| e.write_feature_effect(eff))?;
                self.write_vec(&p.validity_boundaries, |e, s| e.write_str(s))?;
                self.write_u8(encode_status(p.status));
                self.write_f64(p.confidence.get());
                self.write_u32(p.successes);
                self.write_u32(p.contradictions);
                self.write_f64(p.drift_score);
                self.write_vec(&p.counterexample_episodes, |e, id| e.write_str(id.as_str()))?;
                self.write_vec(&p.source_episodes, |e, id| e.write_str(id.as_str()))?;
                self.write_str(p.provenance.as_str())?;
            }
            KernelEvent::PrincipleSuperseded {
                old_principle_id,
                new_principle_id,
                counterexample_episode,
            } => {
                self.write_u8(11);
                self.write_str(old_principle_id.as_str())?;
                self.write_str(new_principle_id.as_str())?;
                self.write_str(counterexample_episode.as_str())?;
            }
            KernelEvent::GoalTransitioned {
                goal_id,
                origin,
                summary,
                why_matters,
                success_criteria,
                preconditions,
                state,
                rationale,
                verified_by_observation,
            } => {
                self.write_u8(12);
                self.write_str(goal_id.as_str())?;
                self.write_u8(encode_goal_origin(*origin));
                self.write_str(summary)?;
                self.write_str(why_matters)?;
                self.write_str(success_criteria)?;
                self.write_vec(preconditions, |e, s| e.write_str(s))?;
                self.write_u8(encode_goal_state(*state));
                self.write_str(rationale)?;
                self.write_opt(verified_by_observation, |e, id| e.write_str(id.as_str()))?;
            }
            KernelEvent::GoalInterruptPushed {
                parent_goal_id,
                interrupt_goal_id,
            } => {
                self.write_u8(13);
                self.write_str(parent_goal_id.as_str())?;
                self.write_str(interrupt_goal_id.as_str())?;
            }
            KernelEvent::GoalInterruptPopped { parent_goal_id } => {
                self.write_u8(14);
                self.write_str(parent_goal_id.as_str())?;
            }
            KernelEvent::DecisionCommitted(d) => {
                self.write_u8(15);
                self.write_str(&d.decision_id)?;
                self.write_opt(&d.parent_goal_ref, |e, id| e.write_str(id.as_str()))?;
                self.write_u8(encode_decision_regime(d.regime));
                self.write_str(&d.rationale)?;
                self.write_opt(&d.chosen_intent, |e, i| e.write_action_intent(i))?;
                self.write_rel_or_unknown(&d.predicted_confidence);
                self.write_vec(&d.rejected_alternatives, |e, (a, b)| {
                    e.write_str(a)?;
                    e.write_str(b)
                })?;
                self.write_feature_map(&d.context_features)?;
            }
            KernelEvent::IntentOutcomeRecorded {
                intent_id,
                status,
                observed_post_state_ref,
                reflex_reason,
            } => {
                self.write_u8(16);
                self.write_str(intent_id.as_str())?;
                self.write_u8(encode_execution_status(*status));
                self.write_opt(observed_post_state_ref, |e, id| e.write_str(id.as_str()))?;
                self.write_opt(reflex_reason, |e, s| e.write_str(s))?;
            }
            KernelEvent::CalibrationUpdated(cb) => {
                self.write_u8(17);
                self.write_str(&cb.domain_key)?;
                self.write_u64(cb.predictions_count);
                self.write_f64(cb.cumulative_stated_confidence);
                self.write_f64(cb.cumulative_verified_success);
                self.write_f64(cb.cumulative_brier);
                for i in 0..10 {
                    self.write_u64(cb.bin_counts[i]);
                    self.write_f64(cb.bin_conf_sum[i]);
                    self.write_f64(cb.bin_acc_sum[i]);
                }
                self.write_f64(cb.cusum_pos);
                self.write_f64(cb.cusum_neg);
                self.write_f64(cb.ema_gap);
                self.write_bool(cb.drift_alarm);
                self.write_f64(cb.threshold_adjustment);
            }
            KernelEvent::IntentExpired {
                intent_id,
                expired_at_tick,
            } => {
                self.write_u8(18);
                self.write_str(intent_id.as_str())?;
                self.write_u64(expired_at_tick.0);
            }
            KernelEvent::IntentProgressUpdated {
                intent_id,
                progress,
                note,
            } => {
                self.write_u8(39);
                self.write_str(intent_id.as_str())?;
                self.write_f64(*progress);
                self.write_str(note)?;
            }
            KernelEvent::IntentCancelled { intent_id, reason } => {
                self.write_u8(40);
                self.write_str(intent_id.as_str())?;
                self.write_str(reason)?;
            }
            KernelEvent::IntentPreempted {
                intent_id,
                preempted_by,
            } => {
                self.write_u8(41);
                self.write_str(intent_id.as_str())?;
                self.write_str(preempted_by)?;
            }
            KernelEvent::LexiconObserved {
                tokens,
                target_keys,
                is_explicit_teach,
            } => {
                self.write_u8(42);
                self.write_vec(tokens, |e, s| e.write_str(s))?;
                self.write_vec(target_keys, |e, s| e.write_str(s))?;
                self.write_bool(*is_explicit_teach);
            }
            KernelEvent::ConsolidationCompleted {
                episodes_reviewed,
                principles_promoted,
                contradictions_checked,
                rules_split,
                rules_merged,
                trigger_backlog_score,
            } => {
                self.write_u8(19);
                self.write_usize(*episodes_reviewed);
                self.write_usize(*principles_promoted);
                self.write_usize(*contradictions_checked);
                self.write_usize(*rules_split);
                self.write_usize(*rules_merged);
                self.write_f64(*trigger_backlog_score);
            }
            KernelEvent::BodyCapabilityUpdated {
                body_id,
                origin_label,
                trust_tier,
                health,
                modalities,
                primitives,
                primitive_meta,
            } => {
                self.write_u8(20);
                self.write_str(body_id.as_str())?;
                self.write_str(origin_label)?;
                self.write_f64(trust_tier.get());
                self.write_u8(match health {
                    BodyHealth::Ready => 0,
                    BodyHealth::Degraded => 1,
                    BodyHealth::Unavailable => 2,
                });
                self.write_vec(modalities, |e, s| e.write_str(s))?;
                self.write_vec(primitives, |e, s| e.write_str(s))?;
                self.write_vec(primitive_meta, |e, (name, rev, tags)| {
                    e.write_str(name)?;
                    e.write_u8(match rev {
                        ReversibilityClass::Reversible => 0,
                        ReversibilityClass::PartiallyReversible => 1,
                        ReversibilityClass::Irreversible => 2,
                    });
                    e.write_vec(tags, |e2, t| e2.write_str(t))
                })?;
            }
            KernelEvent::ConceptStatsObserved { features } => {
                self.write_u8(21);
                self.write_feature_map(features)?;
            }
            KernelEvent::LatentConceptUpserted(c) => {
                self.write_u8(22);
                self.write_str(&c.concept_id)?;
                self.write_vec(&c.member_predicates, |e, p| e.write_feature_predicate(p))?;
                self.write_f64(c.pmi_bits);
                self.write_u32(c.support);
                self.write_u8(encode_status(c.status));
                self.write_f64(c.confidence.get());
            }
            KernelEvent::LatentConceptPruned { concept_id } => {
                self.write_u8(23);
                self.write_str(concept_id)?;
            }
            KernelEvent::CausalRegimeFlipped {
                action,
                regime_epoch,
                decay_factor,
                keep_recent,
                context_predicates,
            } => {
                self.write_u8(24);
                self.write_str(action)?;
                self.write_u64(*regime_epoch);
                self.write_f64(*decay_factor);
                self.write_usize(*keep_recent);
                self.write_vec(context_predicates, |e, p| e.write_feature_predicate(p))?;
            }
            KernelEvent::MacroSkillUpserted(sk) => {
                self.write_u8(25);
                self.write_str(&sk.skill_id)?;
                self.write_vec(&sk.steps, |e, s| e.write_str(s))?;
                self.write_vec(&sk.entry_predicates, |e, p| e.write_feature_predicate(p))?;
                self.write_vec(&sk.net_effects, |e, eff| e.write_feature_effect(eff))?;
                self.write_u32(sk.success_count);
                self.write_u32(sk.failure_count);
                self.write_u8(encode_status(sk.status));
                self.write_f64(sk.reliability.get());
            }
            KernelEvent::PolicyEvolved {
                proposal_id,
                parameter,
                previous_value,
                new_value,
                incumbent_score,
                candidate_score,
                evidence_episodes,
                rationale,
                snapshot,
            } => {
                self.write_u8(26);
                self.write_str(proposal_id)?;
                self.write_str(parameter)?;
                self.write_f64(*previous_value);
                self.write_f64(*new_value);
                self.write_f64(*incumbent_score);
                self.write_f64(*candidate_score);
                self.write_usize(*evidence_episodes);
                self.write_str(rationale)?;
                self.write_evolved_snapshot(snapshot);
            }
            KernelEvent::PolicyProposalRejected { reason } => {
                self.write_u8(27);
                self.write_str(reason)?;
            }
            KernelEvent::PolicyRolledBack {
                rolled_back_from_proposal,
                reason,
                snapshot,
            } => {
                self.write_u8(28);
                self.write_str(rolled_back_from_proposal)?;
                self.write_str(reason)?;
                self.write_evolved_snapshot(snapshot);
            }
            KernelEvent::SpatialPoseUpdated(sp) => {
                self.write_u8(29);
                self.write_str(sp.entity_id.as_str())?;
                for v in sp.position {
                    self.write_f64(v);
                }
                for v in sp.velocity {
                    self.write_f64(v);
                }
                for v in sp.half_extents {
                    self.write_f64(v);
                }
                self.write_u64(sp.observed_tick.0);
                self.write_bool(sp.teleport_detected);
            }
            KernelEvent::ScmEdgeUpserted { from_var, to_var } => {
                self.write_u8(30);
                self.write_str(from_var)?;
                self.write_str(to_var)?;
            }
            KernelEvent::ScmEquationUpserted(eq) => {
                self.write_u8(31);
                self.write_str(&eq.variable)?;
                self.write_u8(match eq.kind {
                    ScmEquationKind::Linear => 0,
                    ScmEquationKind::Threshold => 1,
                    ScmEquationKind::XorBool => 2,
                });
                self.write_vec(&eq.parents, |e, s| e.write_str(s))?;
                self.write_vec(&eq.weights, |e, &w| {
                    e.write_f64(w);
                    Ok(())
                })?;
                self.write_f64(eq.intercept);
                self.write_f64(eq.threshold);
            }
            KernelEvent::AgentBeliefUpdated(ab) => {
                self.write_u8(32);
                self.write_str(&ab.agent_id)?;
                self.write_str(&ab.key)?;
                self.write_opt(&ab.value, |e, fv| e.write_feature_value(fv))?;
                self.write_u8(encode_status(ab.status));
                self.write_f64(ab.confidence.get());
                self.write_u8(encode_engagement(ab.engagement));
                self.write_u64(ab.observed_tick.0);
            }
            KernelEvent::TopicBoundaryUpdated(tb) => {
                self.write_u8(33);
                self.write_str(&tb.topic)?;
                self.write_u32(tb.encounters);
                self.write_u32(tb.unknowns);
                self.write_f64(tb.familiarity_ema);
                self.write_u64(tb.last_tick.0);
            }
            KernelEvent::DialogueTurnRecorded(dt) => {
                self.write_u8(34);
                self.write_u64(dt.turn_id);
                self.write_str(&dt.agent_id)?;
                self.write_vec(&dt.referent_entities, |e, id| e.write_str(id.as_str()))?;
                self.write_opt(&dt.open_clarification_id, |e, s| e.write_str(s))?;
                self.write_opt(&dt.resolved_clarification_id, |e, s| e.write_str(s))?;
                self.write_opt(&dt.topic_tag, |e, s| e.write_str(s))?;
                self.write_u64(dt.tick.0);
            }
            KernelEvent::PremiseDependencyLinked { premise, dependent } => {
                self.write_u8(35);
                self.write_str(premise.as_str())?;
                self.write_str(dependent.as_str())?;
            }
            KernelEvent::BeliefRetracted {
                entity_id,
                root_premise,
                reason,
            } => {
                self.write_u8(36);
                self.write_str(entity_id.as_str())?;
                self.write_str(root_premise.as_str())?;
                self.write_str(reason)?;
            }
            KernelEvent::CreatorAuthNonceAdvanced { nonce } => {
                self.write_u8(37);
                self.write_u64(*nonce);
            }
            KernelEvent::FaultRecorded(f) => {
                self.write_u8(38);
                self.write_str(&f.subsystem)?;
                self.write_u8(match f.severity {
                    FaultSeverity::Warning => 0,
                    FaultSeverity::Degraded => 1,
                    FaultSeverity::Critical => 2,
                });
                self.write_str(&f.code)?;
                self.write_str(&f.detail)?;
                self.write_u64(f.tick.0);
            }
        }
        Ok(())
    }
}

pub struct Decoder<'a> {
    data: &'a [u8],
    pos: usize,
    format_version: u32,
}

impl<'a> Decoder<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            format_version: FORMAT_VERSION,
        }
    }

    pub fn new_with_version(data: &'a [u8], format_version: u32) -> Self {
        Self {
            data,
            pos: 0,
            format_version,
        }
    }

    pub fn ensure_eof(&self) -> Result<(), PortError> {
        if self.pos != self.data.len() {
            return Err(err(format!(
                "unexpected trailing bytes: {} remaining",
                self.data.len() - self.pos
            )));
        }
        Ok(())
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], PortError> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| err("decoder offset overflow"))?;
        if end > self.data.len() {
            return Err(err(format!(
                "truncated frame: needed {} bytes at {}, len {}",
                n,
                self.pos,
                self.data.len()
            )));
        }
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    pub fn read_u8(&mut self) -> Result<u8, PortError> {
        Ok(self.take(1)?[0])
    }

    pub fn read_bool(&mut self) -> Result<bool, PortError> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(err(format!("invalid bool tag {}", other))),
        }
    }

    pub fn read_u32(&mut self) -> Result<u32, PortError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_u64(&mut self) -> Result<u64, PortError> {
        let b = self.take(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    pub fn read_usize(&mut self) -> Result<usize, PortError> {
        let v = self.read_u64()?;
        usize::try_from(v).map_err(|_| err(format!("usize overflow: {}", v)))
    }

    pub fn read_f64(&mut self) -> Result<f64, PortError> {
        let b = self.take(8)?;
        Ok(f64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    pub fn read_raw_bytes(&mut self, n: usize) -> Result<&'a [u8], PortError> {
        self.take(n)
    }

    pub fn read_finite_f64(&mut self) -> Result<f64, PortError> {
        let v = self.read_f64()?;
        if !v.is_finite() {
            return Err(err(format!("non-finite float in persisted record: {}", v)));
        }
        Ok(v)
    }

    pub fn read_reliability(&mut self) -> Result<Reliability, PortError> {
        let v = self.read_f64()?;
        Reliability::new(v).map_err(|_| err(format!("invalid Reliability value: {}", v)))
    }

    pub fn read_rel_or_unknown(&mut self) -> Result<ReliabilityOrUnknown, PortError> {
        match self.read_u8()? {
            0 => Ok(ReliabilityOrUnknown::Unknown),
            1 => Ok(ReliabilityOrUnknown::Calibrated(self.read_reliability()?)),
            other => Err(err(format!("invalid ReliabilityOrUnknown tag {}", other))),
        }
    }

    pub fn read_str(&mut self) -> Result<String, PortError> {
        let len = self.read_u32()? as usize;
        if len > MAX_STR_BYTES {
            return Err(err(format!("string len {} exceeds limit", len)));
        }
        let bytes = self.take(len)?;
        String::from_utf8(bytes.to_vec()).map_err(|e| err(format!("invalid UTF-8: {}", e)))
    }

    fn read_opt<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, PortError>,
    ) -> Result<Option<T>, PortError> {
        match self.read_u8()? {
            0 => Ok(None),
            1 => Ok(Some(f(self)?)),
            other => Err(err(format!("invalid Option tag {}", other))),
        }
    }

    fn read_vec<T>(
        &mut self,
        mut f: impl FnMut(&mut Self) -> Result<T, PortError>,
    ) -> Result<Vec<T>, PortError> {
        let len = self.read_u32()? as usize;
        if len > MAX_COLLECTION_LEN {
            return Err(err(format!("vec len {} exceeds limit", len)));
        }
        let mut out = Vec::with_capacity(len.min(1024));
        for _ in 0..len {
            out.push(f(self)?);
        }
        Ok(out)
    }

    fn read_map_str_str(&mut self) -> Result<BTreeMap<String, String>, PortError> {
        let len = self.read_u32()? as usize;
        if len > MAX_COLLECTION_LEN {
            return Err(err(format!("map len {} exceeds limit", len)));
        }
        let mut out = BTreeMap::new();
        for _ in 0..len {
            let k = self.read_str()?;
            let v = self.read_str()?;
            out.insert(k, v);
        }
        Ok(out)
    }

    fn read_feature_value(&mut self) -> Result<FeatureValue, PortError> {
        match self.read_u8()? {
            0 => Ok(FeatureValue::Bool(self.read_bool()?)),
            1 => Ok(FeatureValue::Num(self.read_finite_f64()?)),
            2 => Ok(FeatureValue::Cat(self.read_str()?)),
            other => Err(err(format!("invalid FeatureValue tag {}", other))),
        }
    }

    fn read_feature_map(&mut self) -> Result<FeatureMap, PortError> {
        let len = self.read_u32()? as usize;
        if len > MAX_COLLECTION_LEN {
            return Err(err(format!("feature map len {} exceeds limit", len)));
        }
        let mut out = FeatureMap::new();
        for _ in 0..len {
            let k = self.read_str()?;
            let v = self.read_feature_value()?;
            out.insert(k, v);
        }
        Ok(out)
    }

    fn read_feature_predicate(&mut self) -> Result<FeaturePredicate, PortError> {
        match self.read_u8()? {
            0 => Ok(FeaturePredicate::EqBool {
                key: self.read_str()?,
                expected: self.read_bool()?,
            }),
            1 => Ok(FeaturePredicate::EqCat {
                key: self.read_str()?,
                expected: self.read_str()?,
            }),
            2 => Ok(FeaturePredicate::NeCat {
                key: self.read_str()?,
                forbidden: self.read_str()?,
            }),
            3 => Ok(FeaturePredicate::GtNum {
                key: self.read_str()?,
                threshold: self.read_finite_f64()?,
            }),
            4 => Ok(FeaturePredicate::LeNum {
                key: self.read_str()?,
                threshold: self.read_finite_f64()?,
            }),
            other => Err(err(format!("invalid FeaturePredicate tag {}", other))),
        }
    }

    fn read_feature_effect(&mut self) -> Result<FeatureEffect, PortError> {
        match self.read_u8()? {
            0 => Ok(FeatureEffect::SetBool {
                key: self.read_str()?,
                value: self.read_bool()?,
            }),
            1 => Ok(FeatureEffect::SetCat {
                key: self.read_str()?,
                value: self.read_str()?,
            }),
            2 => Ok(FeatureEffect::SetNum {
                key: self.read_str()?,
                value: self.read_finite_f64()?,
            }),
            3 => Ok(FeatureEffect::DeltaNum {
                key: self.read_str()?,
                delta: self.read_finite_f64()?,
            }),
            4 => Ok(FeatureEffect::Clear {
                key: self.read_str()?,
            }),
            other => Err(err(format!("invalid FeatureEffect tag {}", other))),
        }
    }

    fn read_action_intent(&mut self) -> Result<ActionIntent, PortError> {
        let intent_id = IntentId::new(self.read_str()?);
        let desired_effect = self.read_str()?;
        let parameters = self.read_map_str_str()?;
        let preconditions_expected = self.read_vec(|d| d.read_str())?;
        let predicted_outcome_summary = self.read_str()?;
        let validity_timeout_ticks = self.read_u64()?;
        let reversibility_class = match self.read_u8()? {
            0 => ReversibilityClass::Reversible,
            1 => ReversibilityClass::PartiallyReversible,
            2 => ReversibilityClass::Irreversible,
            other => return Err(err(format!("invalid ReversibilityClass tag {}", other))),
        };
        let safety_bounds = SafetyBounds {
            max_duration_ticks: self.read_u64()?,
            max_effort_ratio: self.read_reliability()?,
            allow_irreversible: self.read_bool()?,
            abort_on_reflex: self.read_bool()?,
        };
        let abort_policy = match self.read_u8()? {
            0 => AbortPolicy::HaltImmediately,
            1 => AbortPolicy::ReturnToSafeState,
            2 => AbortPolicy::PauseAndReport,
            other => return Err(err(format!("invalid AbortPolicy tag {}", other))),
        };
        let target_body_selection = self.read_opt(|d| Ok(BodyId::new(d.read_str()?)))?;
        Ok(ActionIntent {
            intent_id,
            desired_effect,
            parameters,
            preconditions_expected,
            predicted_outcome_summary,
            validity_timeout_ticks,
            reversibility_class,
            safety_bounds,
            abort_policy,
            target_body_selection,
        })
    }

    fn read_evolved_snapshot(&mut self) -> Result<EvolvedPolicySnapshot, PortError> {
        let mut attention_weights = [0.0f64; 4];
        for slot in &mut attention_weights {
            let w = self.read_finite_f64()?;
            if !(0.0..=10.0).contains(&w) {
                return Err(err(format!("out-of-range attention_weight {}", w)));
            }
            *slot = w;
        }
        let curiosity_weight = self.read_finite_f64()?;
        let passive_observation_weight = self.read_finite_f64()?;
        let staleness_threshold = self.read_finite_f64()?;
        let min_grounding_score = self.read_finite_f64()?;
        let ambiguity_margin = self.read_finite_f64()?;
        let commit_floor = self.read_finite_f64()?;
        if !(0.0..=5.0).contains(&curiosity_weight)
            || !(0.0..=1.0).contains(&passive_observation_weight)
            || !(0.0..=1.0).contains(&staleness_threshold)
            || !(0.0..=1.0).contains(&min_grounding_score)
            || !(0.0..=1.0).contains(&ambiguity_margin)
            || !(0.45..=0.96).contains(&commit_floor)
        {
            return Err(err("out-of-range EvolvedPolicySnapshot parameter"));
        }
        Ok(EvolvedPolicySnapshot {
            attention_weights,
            curiosity_weight,
            passive_observation_weight,
            staleness_threshold,
            min_grounding_score,
            ambiguity_margin,
            commit_floor,
            generation: self.read_u64()?,
        })
    }

    pub fn read_priors(&mut self) -> Result<InnatePriors, PortError> {
        Ok(InnatePriors {
            epistemic_honesty_baseline: self.read_bool()?,
            tier_one_safety_and_integrity_locked: self.read_bool()?,
            boundary_discovery_ready: self.read_bool()?,
            intrinsic_curiosity_weight: self.read_finite_f64()?,
            staleness_threshold: self.read_finite_f64()?,
            autonomous_commit_confidence_floor: self.read_finite_f64()?,
            identity_max_single_step_drift: self.read_finite_f64()?,
            identity_min_evidence_episodes: self.read_u32()?,
            passive_observation_weight: self.read_finite_f64()?,
            min_grounding_score: self.read_finite_f64()?,
            ambiguity_margin: self.read_finite_f64()?,
            safety_bypass_threshold: self.read_finite_f64()?,
            max_rule_depth: self.read_usize()?,
        })
    }

    pub fn read_stamped_event(&mut self) -> Result<StampedEvent, PortError> {
        let seq = CausalSeq(self.read_u64()?);
        let tick = MonotonicTick(self.read_u64()?);
        let event = self.read_kernel_event()?;
        Ok(StampedEvent { seq, tick, event })
    }

    fn read_kernel_event(&mut self) -> Result<KernelEvent, PortError> {
        match self.read_u8()? {
            0 => Ok(KernelEvent::SelfInitialized {
                self_id: SelfId::new(self.read_str()?),
            }),
            1 => Ok(KernelEvent::IdentityComponentUpdated {
                component: decode_identity_component(self.read_u8()?)?,
                key: self.read_str()?,
                value: self.read_str()?,
                evidence_count: self.read_u32()?,
                confidence: self.read_reliability()?,
                provenance: ProvenanceId::new(self.read_str()?),
            }),
            2 => {
                let entity_id = EntityId::new(self.read_str()?);
                let stratum = decode_stratum(self.read_u8()?)?;
                let label = self.read_str()?;
                let attributes = self.read_map_str_str()?;
                let features = self.read_feature_map()?;
                let status = decode_status(self.read_u8()?)?;
                let confidence = self.read_reliability()?;
                let base_confidence = self.read_reliability()?;
                let log_odds = self.read_finite_f64()?;
                let source_ids = self.read_vec(|d| d.read_str())?;
                let mut source_overflow_bloom = [0u64; 4];
                for word in &mut source_overflow_bloom {
                    *word = self.read_u64()?;
                }
                let provenance = ProvenanceId::new(self.read_str()?);
                let last_observed_tick = MonotonicTick(self.read_u64()?);
                let staleness_rate_per_tick = self.read_finite_f64()?;
                if staleness_rate_per_tick < 0.0 {
                    return Err(err("negative staleness_rate_per_tick in WorldEntityUpserted"));
                }
                let is_decay_update = self.read_bool()?;
                Ok(KernelEvent::WorldEntityUpserted(WorldEntityEvent {
                    entity_id,
                    stratum,
                    label,
                    attributes,
                    features,
                    status,
                    confidence,
                    base_confidence,
                    log_odds,
                    source_ids,
                    source_overflow_bloom,
                    provenance,
                    last_observed_tick,
                    staleness_rate_per_tick,
                    is_decay_update,
                }))
            }
            3 => Ok(KernelEvent::WorldRelationUpserted(WorldRelationEvent {
                relation_id: RelationId::new(self.read_str()?),
                stratum: decode_stratum(self.read_u8()?)?,
                from_entity: EntityId::new(self.read_str()?),
                predicate: self.read_str()?,
                to_entity: EntityId::new(self.read_str()?),
                is_causal: self.read_bool()?,
                status: decode_status(self.read_u8()?)?,
                confidence: self.read_reliability()?,
                provenance: ProvenanceId::new(self.read_str()?),
            })),
            4 => Ok(KernelEvent::HypothesisRecorded {
                hypothesis_id: HypothesisId::new(self.read_str()?),
                statement: self.read_str()?,
                stratum: decode_stratum(self.read_u8()?)?,
                status: decode_status(self.read_u8()?)?,
                confidence: self.read_reliability()?,
                provenance: ProvenanceId::new(self.read_str()?),
                source_is_external_claim: self.read_bool()?,
            }),
            5 => Ok(KernelEvent::ContradictionOpened(ContradictionEvent {
                contradiction_id: self.read_str()?,
                target_key: self.read_str()?,
                existing_claim: self.read_str()?,
                existing_feature_value: self.read_opt(|d| d.read_feature_value())?,
                existing_source_id: self.read_str()?,
                existing_confidence: self.read_reliability()?,
                existing_evidence_count: self.read_u32()?,
                incoming_claim: self.read_str()?,
                incoming_feature_value: self.read_opt(|d| d.read_feature_value())?,
                incoming_source_id: self.read_str()?,
                incoming_confidence: self.read_reliability()?,
                incoming_evidence_count: self.read_u32()?,
                incoming_source_weight: self.read_finite_f64()?,
                high_stakes_paused: self.read_bool()?,
                provenance: ProvenanceId::new(self.read_str()?),
            })),
            6 => Ok(KernelEvent::ContradictionResolved {
                contradiction_id: self.read_str()?,
                winning_key: self.read_str()?,
                superseded_key: self.read_str()?,
                winning_is_incoming: self.read_bool()?,
                rationale: self.read_str()?,
            }),
            7 => Ok(KernelEvent::CausalSampleRecorded(CausalSampleEvent {
                episode_id: EpisodeId::new(self.read_str()?),
                action: self.read_str()?,
                features: self.read_feature_map()?,
                outcome_label: self.read_str()?,
                effect_deltas: self.read_vec(|d| d.read_feature_effect())?,
                is_intervention: self.read_bool()?,
                weight: self.read_finite_f64()?,
            })),
            8 => Ok(KernelEvent::EpisodeRecorded(EpisodeRecordEvent {
                episode_id: EpisodeId::new(self.read_str()?),
                context_entity_refs: self.read_vec(|d| Ok(EntityId::new(d.read_str()?)))?,
                active_goal_refs: self.read_vec(|d| Ok(GoalId::new(d.read_str()?)))?,
                prediction_summary: self.read_str()?,
                predicted_confidence: self.read_rel_or_unknown()?,
                committed_action_summary: self.read_str()?,
                rejected_alternatives: self.read_vec(|d| Ok((d.read_str()?, d.read_str()?)))?,
                observed_outcome_summary: self.read_str()?,
                verification: decode_episode_outcome(self.read_u8()?)?,
                error_magnitude: self.read_rel_or_unknown()?,
                attribution: self.read_opt(|d| decode_root_cause(d.read_u8()?))?,
                epistemic_status: decode_status(self.read_u8()?)?,
                provenance: ProvenanceId::new(self.read_str()?),
                linked_intent_id: self.read_opt(|d| Ok(IntentId::new(d.read_str()?)))?,
            })),
            9 => Ok(KernelEvent::EpisodeCompressed {
                summary_id: self.read_str()?,
                covered_episodes: self.read_vec(|d| Ok(EpisodeId::new(d.read_str()?)))?,
                preserved_failure_ids: self.read_vec(|d| Ok(EpisodeId::new(d.read_str()?)))?,
                max_keep_recent: self.read_usize()?,
                summary_note: self.read_str()?,
            }),
            10 => Ok(KernelEvent::PrincipleUpserted(PrincipleEvent {
                principle_id: PrincipleId::new(self.read_str()?),
                origin: match self.read_u8()? {
                    0 => PrincipleOrigin::ContrastiveInduction,
                    1 => PrincipleOrigin::TagReinforced,
                    other => return Err(err(format!("invalid PrincipleOrigin tag {}", other))),
                },
                outcome_polarity: match self.read_u8()? {
                    0 => OutcomePolarity::StateChange,
                    1 => OutcomePolarity::NoChange,
                    other => return Err(err(format!("invalid OutcomePolarity tag {}", other))),
                },
                preconditions: self.read_vec(|d| d.read_str())?,
                predicates: self.read_vec(|d| d.read_feature_predicate())?,
                cause_or_action: self.read_str()?,
                mechanism: self.read_str()?,
                expected_effect: self.read_str()?,
                effects: self.read_vec(|d| d.read_feature_effect())?,
                validity_boundaries: self.read_vec(|d| d.read_str())?,
                status: decode_status(self.read_u8()?)?,
                confidence: self.read_reliability()?,
                successes: self.read_u32()?,
                contradictions: self.read_u32()?,
                drift_score: self.read_finite_f64()?,
                counterexample_episodes: self.read_vec(|d| Ok(EpisodeId::new(d.read_str()?)))?,
                source_episodes: self.read_vec(|d| Ok(EpisodeId::new(d.read_str()?)))?,
                provenance: ProvenanceId::new(self.read_str()?),
            })),
            11 => Ok(KernelEvent::PrincipleSuperseded {
                old_principle_id: PrincipleId::new(self.read_str()?),
                new_principle_id: PrincipleId::new(self.read_str()?),
                counterexample_episode: EpisodeId::new(self.read_str()?),
            }),
            12 => Ok(KernelEvent::GoalTransitioned {
                goal_id: GoalId::new(self.read_str()?),
                origin: decode_goal_origin(self.read_u8()?)?,
                summary: self.read_str()?,
                why_matters: self.read_str()?,
                success_criteria: self.read_str()?,
                preconditions: self.read_vec(|d| d.read_str())?,
                state: decode_goal_state(self.read_u8()?)?,
                rationale: self.read_str()?,
                verified_by_observation: self.read_opt(|d| Ok(ObservationId::new(d.read_str()?)))?,
            }),
            13 => Ok(KernelEvent::GoalInterruptPushed {
                parent_goal_id: GoalId::new(self.read_str()?),
                interrupt_goal_id: GoalId::new(self.read_str()?),
            }),
            14 => Ok(KernelEvent::GoalInterruptPopped {
                parent_goal_id: GoalId::new(self.read_str()?),
            }),
            15 => Ok(KernelEvent::DecisionCommitted(DecisionEvent {
                decision_id: self.read_str()?,
                parent_goal_ref: self.read_opt(|d| Ok(GoalId::new(d.read_str()?)))?,
                regime: decode_decision_regime(self.read_u8()?)?,
                rationale: self.read_str()?,
                chosen_intent: self.read_opt(|d| d.read_action_intent())?,
                predicted_confidence: self.read_rel_or_unknown()?,
                rejected_alternatives: self.read_vec(|d| Ok((d.read_str()?, d.read_str()?)))?,
                context_features: self.read_feature_map()?,
            })),
            16 => Ok(KernelEvent::IntentOutcomeRecorded {
                intent_id: IntentId::new(self.read_str()?),
                status: decode_execution_status(self.read_u8()?)?,
                observed_post_state_ref: self.read_opt(|d| Ok(ObservationId::new(d.read_str()?)))?,
                reflex_reason: self.read_opt(|d| d.read_str())?,
            }),
            17 => {
                let domain_key = self.read_str()?;
                let predictions_count = self.read_u64()?;
                let cumulative_stated_confidence = self.read_finite_f64()?;
                let cumulative_verified_success = self.read_finite_f64()?;
                let cumulative_brier = self.read_finite_f64()?;
                let mut bin_counts = [0u64; 10];
                let mut bin_conf_sum = [0.0f64; 10];
                let mut bin_acc_sum = [0.0f64; 10];
                for i in 0..10 {
                    bin_counts[i] = self.read_u64()?;
                    bin_conf_sum[i] = self.read_finite_f64()?;
                    bin_acc_sum[i] = self.read_finite_f64()?;
                }
                let cusum_pos = self.read_finite_f64()?;
                let (cusum_neg, ema_gap) = if self.format_version >= 2 {
                    (self.read_finite_f64()?, self.read_finite_f64()?)
                } else {
                    let avg = if predictions_count > 0 {
                        (cumulative_stated_confidence - cumulative_verified_success)
                            / (predictions_count as f64)
                    } else {
                        0.0
                    };
                    (0.0, avg)
                };
                let drift_alarm = self.read_bool()?;
                let threshold_adjustment = self.read_f64()?;
                for (name, val) in [
                    ("cumulative_stated_confidence", cumulative_stated_confidence),
                    ("cumulative_verified_success", cumulative_verified_success),
                    ("cumulative_brier", cumulative_brier),
                    ("cusum_pos", cusum_pos),
                    ("cusum_neg", cusum_neg),
                    ("ema_gap", ema_gap),
                    ("threshold_adjustment", threshold_adjustment),
                ] {
                    if !val.is_finite() {
                        return Err(err(format!("non-finite {} in CalibrationUpdated", name)));
                    }
                }
                Ok(KernelEvent::CalibrationUpdated(CalibrationBucketEvent {
                    domain_key,
                    predictions_count,
                    cumulative_stated_confidence,
                    cumulative_verified_success,
                    cumulative_brier,
                    bin_counts,
                    bin_conf_sum,
                    bin_acc_sum,
                    cusum_pos,
                    cusum_neg,
                    ema_gap,
                    drift_alarm,
                    threshold_adjustment,
                }))
            }
            18 => Ok(KernelEvent::IntentExpired {
                intent_id: IntentId::new(self.read_str()?),
                expired_at_tick: MonotonicTick(self.read_u64()?),
            }),
            39 => {
                if self.format_version < 2 {
                    return Err(err("tag 39 (IntentProgressUpdated) invalid in format v1"));
                }
                let intent_id = IntentId::new(self.read_str()?);
                let progress = self.read_f64()?;
                if !progress.is_finite() || !(0.0..=1.0).contains(&progress) {
                    return Err(err(format!(
                        "invalid IntentProgressUpdated progress {}",
                        progress
                    )));
                }
                Ok(KernelEvent::IntentProgressUpdated {
                    intent_id,
                    progress,
                    note: self.read_str()?,
                })
            }
            40 => {
                if self.format_version < 2 {
                    return Err(err("tag 40 (IntentCancelled) invalid in format v1"));
                }
                Ok(KernelEvent::IntentCancelled {
                    intent_id: IntentId::new(self.read_str()?),
                    reason: self.read_str()?,
                })
            }
            41 => {
                if self.format_version < 2 {
                    return Err(err("tag 41 (IntentPreempted) invalid in format v1"));
                }
                Ok(KernelEvent::IntentPreempted {
                    intent_id: IntentId::new(self.read_str()?),
                    preempted_by: self.read_str()?,
                })
            }
            42 => {
                if self.format_version < 2 {
                    return Err(err("tag 42 (LexiconObserved) invalid in format v1"));
                }
                Ok(KernelEvent::LexiconObserved {
                    tokens: self.read_vec(|d| d.read_str())?,
                    target_keys: self.read_vec(|d| d.read_str())?,
                    is_explicit_teach: self.read_bool()?,
                })
            }
            19 => Ok(KernelEvent::ConsolidationCompleted {
                episodes_reviewed: self.read_usize()?,
                principles_promoted: self.read_usize()?,
                contradictions_checked: self.read_usize()?,
                rules_split: self.read_usize()?,
                rules_merged: self.read_usize()?,
                trigger_backlog_score: self.read_finite_f64()?,
            }),
            20 => {
                let body_id = BodyId::new(self.read_str()?);
                let origin_label = self.read_str()?;
                let trust_tier = self.read_reliability()?;
                let health = match self.read_u8()? {
                    0 => BodyHealth::Ready,
                    1 => BodyHealth::Degraded,
                    2 => BodyHealth::Unavailable,
                    other => return Err(err(format!("invalid BodyHealth tag {}", other))),
                };
                let modalities = self.read_vec(|d| d.read_str())?;
                let primitives = self.read_vec(|d| d.read_str())?;
                let primitive_meta = if self.format_version >= 3 {
                    self.read_vec(|d| {
                        let name = d.read_str()?;
                        let rev = match d.read_u8()? {
                            0 => ReversibilityClass::Reversible,
                            1 => ReversibilityClass::PartiallyReversible,
                            2 => ReversibilityClass::Irreversible,
                            other => {
                                return Err(err(format!(
                                    "invalid ReversibilityClass tag {}",
                                    other
                                )));
                            }
                        };
                        let tags = d.read_vec(|d2| d2.read_str())?;
                        Ok((name, rev, tags))
                    })?
                } else {
                    Vec::new()
                };
                Ok(KernelEvent::BodyCapabilityUpdated {
                    body_id,
                    origin_label,
                    trust_tier,
                    health,
                    modalities,
                    primitives,
                    primitive_meta,
                })
            }
            21 => Ok(KernelEvent::ConceptStatsObserved {
                features: self.read_feature_map()?,
            }),
            22 => Ok(KernelEvent::LatentConceptUpserted(LatentConceptEvent {
                concept_id: self.read_str()?,
                member_predicates: self.read_vec(|d| d.read_feature_predicate())?,
                pmi_bits: self.read_finite_f64()?,
                support: self.read_u32()?,
                status: decode_status(self.read_u8()?)?,
                confidence: self.read_reliability()?,
            })),
            23 => Ok(KernelEvent::LatentConceptPruned {
                concept_id: self.read_str()?,
            }),
            24 => Ok(KernelEvent::CausalRegimeFlipped {
                action: self.read_str()?,
                regime_epoch: self.read_u64()?,
                decay_factor: {
                    let df = self.read_finite_f64()?;
                    if !(0.0..=1.0).contains(&df) {
                        return Err(err("decay_factor out of [0, 1] in CausalRegimeFlipped"));
                    }
                    df
                },
                keep_recent: self.read_usize()?,
                context_predicates: self.read_vec(|d| d.read_feature_predicate())?,
            }),
            25 => Ok(KernelEvent::MacroSkillUpserted(MacroSkillEvent {
                skill_id: self.read_str()?,
                steps: self.read_vec(|d| d.read_str())?,
                entry_predicates: self.read_vec(|d| d.read_feature_predicate())?,
                net_effects: self.read_vec(|d| d.read_feature_effect())?,
                success_count: self.read_u32()?,
                failure_count: self.read_u32()?,
                status: decode_status(self.read_u8()?)?,
                reliability: self.read_reliability()?,
            })),
            26 => Ok(KernelEvent::PolicyEvolved {
                proposal_id: self.read_str()?,
                parameter: self.read_str()?,
                previous_value: self.read_finite_f64()?,
                new_value: self.read_finite_f64()?,
                incumbent_score: self.read_finite_f64()?,
                candidate_score: self.read_finite_f64()?,
                evidence_episodes: self.read_usize()?,
                rationale: self.read_str()?,
                snapshot: self.read_evolved_snapshot()?,
            }),
            27 => Ok(KernelEvent::PolicyProposalRejected {
                reason: self.read_str()?,
            }),
            28 => Ok(KernelEvent::PolicyRolledBack {
                rolled_back_from_proposal: self.read_str()?,
                reason: self.read_str()?,
                snapshot: self.read_evolved_snapshot()?,
            }),
            29 => {
                let entity_id = EntityId::new(self.read_str()?);
                let position = [
                    self.read_finite_f64()?,
                    self.read_finite_f64()?,
                    self.read_finite_f64()?,
                ];
                let velocity = [
                    self.read_finite_f64()?,
                    self.read_finite_f64()?,
                    self.read_finite_f64()?,
                ];
                let half_extents = [
                    self.read_finite_f64()?,
                    self.read_finite_f64()?,
                    self.read_finite_f64()?,
                ];
                if half_extents.iter().any(|&v| v < 0.0) {
                    return Err(err("negative half_extents in SpatialPoseUpdated"));
                }
                let observed_tick = MonotonicTick(self.read_u64()?);
                let teleport_detected = self.read_bool()?;
                Ok(KernelEvent::SpatialPoseUpdated(SpatialPoseEvent {
                    entity_id,
                    position,
                    velocity,
                    half_extents,
                    observed_tick,
                    teleport_detected,
                }))
            }
            30 => Ok(KernelEvent::ScmEdgeUpserted {
                from_var: self.read_str()?,
                to_var: self.read_str()?,
            }),
            31 => {
                let variable = self.read_str()?;
                let kind = match self.read_u8()? {
                    0 => ScmEquationKind::Linear,
                    1 => ScmEquationKind::Threshold,
                    2 => ScmEquationKind::XorBool,
                    other => return Err(err(format!("invalid ScmEquationKind tag {}", other))),
                };
                let parents = self.read_vec(|d| d.read_str())?;
                let weights = self.read_vec(|d| d.read_finite_f64())?;
                if weights.len() != parents.len() {
                    return Err(err("ScmEquationUpserted weights.len() != parents.len()"));
                }
                let intercept = self.read_finite_f64()?;
                let threshold = self.read_finite_f64()?;
                Ok(KernelEvent::ScmEquationUpserted(ScmEquationEvent {
                    variable,
                    kind,
                    parents,
                    weights,
                    intercept,
                    threshold,
                }))
            }
            32 => Ok(KernelEvent::AgentBeliefUpdated(AgentBeliefEvent {
                agent_id: self.read_str()?,
                key: self.read_str()?,
                value: self.read_opt(|d| d.read_feature_value())?,
                status: decode_status(self.read_u8()?)?,
                confidence: self.read_reliability()?,
                engagement: decode_engagement(self.read_u8()?)?,
                observed_tick: MonotonicTick(self.read_u64()?),
            })),
            33 => Ok(KernelEvent::TopicBoundaryUpdated(TopicBoundaryEvent {
                topic: self.read_str()?,
                encounters: self.read_u32()?,
                unknowns: self.read_u32()?,
                familiarity_ema: self.read_finite_f64()?,
                last_tick: MonotonicTick(self.read_u64()?),
            })),
            34 => Ok(KernelEvent::DialogueTurnRecorded(DialogueTurnEvent {
                turn_id: self.read_u64()?,
                agent_id: self.read_str()?,
                referent_entities: self.read_vec(|d| Ok(EntityId::new(d.read_str()?)))?,
                open_clarification_id: self.read_opt(|d| d.read_str())?,
                resolved_clarification_id: self.read_opt(|d| d.read_str())?,
                topic_tag: self.read_opt(|d| d.read_str())?,
                tick: MonotonicTick(self.read_u64()?),
            })),
            35 => Ok(KernelEvent::PremiseDependencyLinked {
                premise: EntityId::new(self.read_str()?),
                dependent: EntityId::new(self.read_str()?),
            }),
            36 => Ok(KernelEvent::BeliefRetracted {
                entity_id: EntityId::new(self.read_str()?),
                root_premise: EntityId::new(self.read_str()?),
                reason: self.read_str()?,
            }),
            37 => Ok(KernelEvent::CreatorAuthNonceAdvanced {
                nonce: self.read_u64()?,
            }),
            38 => Ok(KernelEvent::FaultRecorded(HealthFault {
                subsystem: self.read_str()?,
                severity: match self.read_u8()? {
                    0 => FaultSeverity::Warning,
                    1 => FaultSeverity::Degraded,
                    2 => FaultSeverity::Critical,
                    other => return Err(err(format!("invalid FaultSeverity tag {}", other))),
                },
                code: self.read_str()?,
                detail: self.read_str()?,
                tick: MonotonicTick(self.read_u64()?),
            })),
            other => Err(err(format!("unknown KernelEvent tag {}", other))),
        }
    }
}

pub fn encode_stamped_event(ev: &StampedEvent) -> Result<Vec<u8>, PortError> {
    let mut enc = Encoder::with_capacity(128);
    enc.write_stamped_event(ev)?;
    Ok(enc.finish())
}

pub fn decode_stamped_event(bytes: &[u8]) -> Result<StampedEvent, PortError> {
    decode_stamped_event_with_version(bytes, FORMAT_VERSION)
}

pub fn decode_stamped_event_with_version(
    bytes: &[u8],
    format_version: u32,
) -> Result<StampedEvent, PortError> {
    let mut dec = Decoder::new_with_version(bytes, format_version);
    let ev = dec.read_stamped_event()?;
    dec.ensure_eof()?;
    Ok(ev)
}

fn encode_stratum(s: WorldStratum) -> u8 {
    match s {
        WorldStratum::ExternalEnvironment => 0,
        WorldStratum::SelfBodyCapability => 1,
        WorldStratum::InternalEpistemicIntentional => 2,
    }
}

fn decode_stratum(tag: u8) -> Result<WorldStratum, PortError> {
    match tag {
        0 => Ok(WorldStratum::ExternalEnvironment),
        1 => Ok(WorldStratum::SelfBodyCapability),
        2 => Ok(WorldStratum::InternalEpistemicIntentional),
        other => Err(err(format!("invalid WorldStratum tag {}", other))),
    }
}

fn encode_status(s: EpistemicStatus) -> u8 {
    match s {
        EpistemicStatus::Unknown => 0,
        EpistemicStatus::Hypothesis => 1,
        EpistemicStatus::Observed => 2,
        EpistemicStatus::Inferred => 3,
        EpistemicStatus::Verified => 4,
        EpistemicStatus::Stale => 5,
        EpistemicStatus::Contradicted => 6,
        EpistemicStatus::Superseded => 7,
    }
}

fn decode_status(tag: u8) -> Result<EpistemicStatus, PortError> {
    match tag {
        0 => Ok(EpistemicStatus::Unknown),
        1 => Ok(EpistemicStatus::Hypothesis),
        2 => Ok(EpistemicStatus::Observed),
        3 => Ok(EpistemicStatus::Inferred),
        4 => Ok(EpistemicStatus::Verified),
        5 => Ok(EpistemicStatus::Stale),
        6 => Ok(EpistemicStatus::Contradicted),
        7 => Ok(EpistemicStatus::Superseded),
        other => Err(err(format!("invalid EpistemicStatus tag {}", other))),
    }
}

fn encode_identity_component(c: IdentityComponentKind) -> u8 {
    match c {
        IdentityComponentKind::CoreCommitment => 0,
        IdentityComponentKind::CapabilitySelfModel => 1,
        IdentityComponentKind::BehavioralTendency => 2,
        IdentityComponentKind::AutobiographicalContinuity => 3,
    }
}

fn decode_identity_component(tag: u8) -> Result<IdentityComponentKind, PortError> {
    match tag {
        0 => Ok(IdentityComponentKind::CoreCommitment),
        1 => Ok(IdentityComponentKind::CapabilitySelfModel),
        2 => Ok(IdentityComponentKind::BehavioralTendency),
        3 => Ok(IdentityComponentKind::AutobiographicalContinuity),
        other => Err(err(format!("invalid IdentityComponentKind tag {}", other))),
    }
}

fn encode_episode_outcome(k: EpisodeOutcomeKind) -> u8 {
    match k {
        EpisodeOutcomeKind::VerifiedMatch => 0,
        EpisodeOutcomeKind::Mismatch => 1,
        EpisodeOutcomeKind::Partial => 2,
        EpisodeOutcomeKind::Unknown => 3,
    }
}

fn decode_episode_outcome(tag: u8) -> Result<EpisodeOutcomeKind, PortError> {
    match tag {
        0 => Ok(EpisodeOutcomeKind::VerifiedMatch),
        1 => Ok(EpisodeOutcomeKind::Mismatch),
        2 => Ok(EpisodeOutcomeKind::Partial),
        3 => Ok(EpisodeOutcomeKind::Unknown),
        other => Err(err(format!("invalid EpisodeOutcomeKind tag {}", other))),
    }
}

fn encode_root_cause(r: RootCauseClass) -> u8 {
    match r {
        RootCauseClass::FalseWorldPremise => 0,
        RootCauseClass::MissingPrecondition => 1,
        RootCauseClass::WrongCausalMechanism => 2,
        RootCauseClass::NoisyBoundarySensor => 3,
        RootCauseClass::NovelEnvironmentalRule => 4,
    }
}

fn decode_root_cause(tag: u8) -> Result<RootCauseClass, PortError> {
    match tag {
        0 => Ok(RootCauseClass::FalseWorldPremise),
        1 => Ok(RootCauseClass::MissingPrecondition),
        2 => Ok(RootCauseClass::WrongCausalMechanism),
        3 => Ok(RootCauseClass::NoisyBoundarySensor),
        4 => Ok(RootCauseClass::NovelEnvironmentalRule),
        other => Err(err(format!("invalid RootCauseClass tag {}", other))),
    }
}

fn encode_goal_origin(g: GoalOrigin) -> u8 {
    match g {
        GoalOrigin::ExtrinsicDirective => 0,
        GoalOrigin::IntrinsicEpistemic => 1,
        GoalOrigin::CoherenceMaintenance => 2,
    }
}

fn decode_goal_origin(tag: u8) -> Result<GoalOrigin, PortError> {
    match tag {
        0 => Ok(GoalOrigin::ExtrinsicDirective),
        1 => Ok(GoalOrigin::IntrinsicEpistemic),
        2 => Ok(GoalOrigin::CoherenceMaintenance),
        other => Err(err(format!("invalid GoalOrigin tag {}", other))),
    }
}

fn encode_goal_state(g: GoalState) -> u8 {
    match g {
        GoalState::Proposed => 0,
        GoalState::Active => 1,
        GoalState::Blocked => 2,
        GoalState::Suspended => 3,
        GoalState::Achieved => 4,
        GoalState::Failed => 5,
        GoalState::Abandoned => 6,
        GoalState::Superseded => 7,
    }
}

fn decode_goal_state(tag: u8) -> Result<GoalState, PortError> {
    match tag {
        0 => Ok(GoalState::Proposed),
        1 => Ok(GoalState::Active),
        2 => Ok(GoalState::Blocked),
        3 => Ok(GoalState::Suspended),
        4 => Ok(GoalState::Achieved),
        5 => Ok(GoalState::Failed),
        6 => Ok(GoalState::Abandoned),
        7 => Ok(GoalState::Superseded),
        other => Err(err(format!("invalid GoalState tag {}", other))),
    }
}

fn encode_decision_regime(r: DecisionRegime) -> u8 {
    match r {
        DecisionRegime::AutonomousCommit => 0,
        DecisionRegime::EpistemicProbe => 1,
        DecisionRegime::ClarifyOrInquire => 2,
        DecisionRegime::SafeHoldOrAbort => 3,
        DecisionRegime::NoActionWait => 4,
    }
}

fn decode_decision_regime(tag: u8) -> Result<DecisionRegime, PortError> {
    match tag {
        0 => Ok(DecisionRegime::AutonomousCommit),
        1 => Ok(DecisionRegime::EpistemicProbe),
        2 => Ok(DecisionRegime::ClarifyOrInquire),
        3 => Ok(DecisionRegime::SafeHoldOrAbort),
        4 => Ok(DecisionRegime::NoActionWait),
        other => Err(err(format!("invalid DecisionRegime tag {}", other))),
    }
}

fn encode_execution_status(s: ExecutionStatus) -> u8 {
    match s {
        ExecutionStatus::ObservedEffect => 0,
        ExecutionStatus::NoObservableChange => 1,
        ExecutionStatus::RejectedPrecondition => 2,
        ExecutionStatus::LocalReflexOverride => 3,
        ExecutionStatus::Timeout => 4,
        ExecutionStatus::Failed => 5,
        ExecutionStatus::Unknown => 6,
        ExecutionStatus::Cancelled => 7,
        ExecutionStatus::Preempted => 8,
    }
}

fn decode_execution_status(tag: u8) -> Result<ExecutionStatus, PortError> {
    match tag {
        0 => Ok(ExecutionStatus::ObservedEffect),
        1 => Ok(ExecutionStatus::NoObservableChange),
        2 => Ok(ExecutionStatus::RejectedPrecondition),
        3 => Ok(ExecutionStatus::LocalReflexOverride),
        4 => Ok(ExecutionStatus::Timeout),
        5 => Ok(ExecutionStatus::Failed),
        6 => Ok(ExecutionStatus::Unknown),
        7 => Ok(ExecutionStatus::Cancelled),
        8 => Ok(ExecutionStatus::Preempted),
        other => Err(err(format!("invalid ExecutionStatus tag {}", other))),
    }
}

fn encode_engagement(e: AgentEngagementState) -> u8 {
    match e {
        AgentEngagementState::Active => 0,
        AgentEngagementState::Focused => 1,
        AgentEngagementState::Passive => 2,
        AgentEngagementState::Disengaged => 3,
        AgentEngagementState::Overloaded => 4,
        AgentEngagementState::Unknown => 5,
    }
}

fn decode_engagement(tag: u8) -> Result<AgentEngagementState, PortError> {
    match tag {
        0 => Ok(AgentEngagementState::Active),
        1 => Ok(AgentEngagementState::Focused),
        2 => Ok(AgentEngagementState::Passive),
        3 => Ok(AgentEngagementState::Disengaged),
        4 => Ok(AgentEngagementState::Overloaded),
        5 => Ok(AgentEngagementState::Unknown),
        other => Err(err(format!("invalid AgentEngagementState tag {}", other))),
    }
}
