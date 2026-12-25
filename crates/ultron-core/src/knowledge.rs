//! Generalized Causal Knowledge & Contrastive Rule Induction (`docs/03 §3`, Laws 7, 19).
//!
//! Zero hardcoded feature names, zero hints:
//! - Learns minimal conjunctive `Vec<FeaturePredicate>` guards via exact Shannon Information Gain.
//! - Discovers numeric midpoint split thresholds (`GtNum` / `LeNum`) automatically.
//! - Rejects uncorrelated distractor features (`IG < MIN_INFO_GAIN_BITS`).
//! - Automatically splits over-broad rules when hidden preconditions separate successes vs failures.
//! - Weights active interventions (`do(action)`) above passive correlations (`1.0` vs `0.35`).
//! - Detects non-stationary mid-run rule flips via sliding-window contradiction drift and
//!   attenuates pre-shift evidence so old rules never permanently trap cognition.
//! - Losslessly event-sourced with canonical SHA-256 state hashing.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    CausalSampleEvent, EpisodeId, EpistemicStatus, FeatureEffect, FeatureMap, FeaturePredicate,
    FeatureValue, KernelEvent, OutcomePolarity, PrincipleEvent, PrincipleId, PrincipleOrigin,
    ProvenanceId, Reliability, Sha256, information_gain_binary, mdl_bic_gain_bits, safe_clamp,
};

const MAX_SAMPLES_PER_ACTION: usize = 288;
const MAX_FLIP_CONTEXTS: usize = 256;
const INTERVENTION_WEIGHT: f64 = 1.0;
const DRIFT_RECENT_WINDOW: usize = 6;
const DRIFT_FLIP_MIN_MISMATCHES: usize = 3;
const MAX_CAT_CANDIDATES: usize = 16;
const MAX_NUM_SPLITS: usize = 24;
const MAX_PAIRWISE_BASE_PREDS: usize = 12;

/// Name-independent structural causal transition signature used for cross-domain
/// analogy transfer (`Law 19` — emits strictly unverified `Hypothesis` priors!).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CausalSchemaSignature {
    pub bool_pred_count: usize,
    pub cat_pred_count: usize,
    pub num_pred_count: usize,
    pub bool_eff_count: usize,
    pub cat_eff_count: usize,
    pub num_eff_count: usize,
    pub flips_bool_to_true: usize,
    pub flips_bool_to_false: usize,
}

impl CausalSchemaSignature {
    pub fn from_rule(predicates: &[FeaturePredicate], effects: &[FeatureEffect]) -> Self {
        let mut s = Self {
            bool_pred_count: 0,
            cat_pred_count: 0,
            num_pred_count: 0,
            bool_eff_count: 0,
            cat_eff_count: 0,
            num_eff_count: 0,
            flips_bool_to_true: 0,
            flips_bool_to_false: 0,
        };
        for p in predicates {
            match p {
                FeaturePredicate::EqBool { .. } => s.bool_pred_count += 1,
                FeaturePredicate::EqCat { .. } | FeaturePredicate::NeCat { .. } => {
                    s.cat_pred_count += 1
                }
                FeaturePredicate::GtNum { .. } | FeaturePredicate::LeNum { .. } => {
                    s.num_pred_count += 1
                }
            }
        }
        for e in effects {
            match e {
                FeatureEffect::SetBool { value, .. } => {
                    s.bool_eff_count += 1;
                    if *value {
                        s.flips_bool_to_true += 1;
                    } else {
                        s.flips_bool_to_false += 1;
                    }
                }
                FeatureEffect::SetCat { .. } => s.cat_eff_count += 1,
                FeatureEffect::SetNum { .. } | FeatureEffect::DeltaNum { .. } => {
                    s.num_eff_count += 1
                }
                FeatureEffect::Clear { .. } => {}
            }
        }
        s
    }

    pub fn from_unfamiliar_observation(features: &FeatureMap, effects: &[FeatureEffect]) -> Self {
        let mut s = Self {
            bool_pred_count: 0,
            cat_pred_count: 0,
            num_pred_count: 0,
            bool_eff_count: 0,
            cat_eff_count: 0,
            num_eff_count: 0,
            flips_bool_to_true: 0,
            flips_bool_to_false: 0,
        };
        for v in features.values() {
            match v {
                FeatureValue::Bool(_) => s.bool_pred_count += 1,
                FeatureValue::Cat(_) => s.cat_pred_count += 1,
                FeatureValue::Num(_) => s.num_pred_count += 1,
            }
        }
        for e in effects {
            match e {
                FeatureEffect::SetBool { value, .. } => {
                    s.bool_eff_count += 1;
                    if *value {
                        s.flips_bool_to_true += 1;
                    } else {
                        s.flips_bool_to_false += 1;
                    }
                }
                FeatureEffect::SetCat { .. } => s.cat_eff_count += 1,
                FeatureEffect::SetNum { .. } | FeatureEffect::DeltaNum { .. } => {
                    s.num_eff_count += 1
                }
                FeatureEffect::Clear { .. } => {}
            }
        }
        s
    }

    /// Returns true if an unfamiliar transition's structural effect profile matches a
    /// verified source schema (ignoring surface feature/action names completely!).
    pub fn effect_shape_matches(&self, other: &Self) -> bool {
        self.bool_eff_count == other.bool_eff_count
            && self.cat_eff_count == other.cat_eff_count
            && self.num_eff_count == other.num_eff_count
            && self.flips_bool_to_true == other.flips_bool_to_true
            && self.flips_bool_to_false == other.flips_bool_to_false
            && (self.bool_eff_count + self.cat_eff_count + self.num_eff_count) > 0
            && other.bool_pred_count >= self.bool_pred_count
            && other.cat_pred_count >= self.cat_pred_count
            && other.num_pred_count >= self.num_pred_count
    }
}

/// Candidate cross-domain analogy hypothesis (always starts as `Hypothesis`, never `Verified`!).
#[derive(Clone, Debug, PartialEq)]
pub struct AnalogyHypothesis {
    pub source_principle_id: PrincipleId,
    pub source_action: String,
    pub target_action: String,
    pub schema: CausalSchemaSignature,
    pub suggested_confidence: Reliability,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KnowledgePrinciple {
    pub id: PrincipleId,
    pub origin: PrincipleOrigin,
    pub outcome_polarity: OutcomePolarity,
    pub preconditions: Vec<String>,
    pub predicates: Vec<FeaturePredicate>,
    pub cause_or_action: String,
    pub mechanism: String,
    pub expected_effect: String,
    pub effects: Vec<FeatureEffect>,
    pub validity_boundaries: Vec<String>,
    pub status: EpistemicStatus,
    pub confidence: Reliability,
    pub successes: u32,
    pub contradictions: u32,
    pub drift_score: f64,
    pub counterexample_episodes: Vec<EpisodeId>,
    pub source_episodes: Vec<EpisodeId>,
    pub provenance: ProvenanceId,
}

impl KnowledgePrinciple {
    /// Returns whether every learned predicate evaluates strictly to `Some(true)`.
    /// Missing or type-mismatched features yield `None` (`UNKNOWN`) and never falsely match.
    pub fn matches_features(&self, features: &FeatureMap) -> bool {
        self.predicates
            .iter()
            .all(|pred| pred.evaluate(features) == Some(true))
    }

    pub fn matches_tags(&self, context_tags: &[String]) -> bool {
        self.preconditions
            .iter()
            .all(|pre| context_tags.iter().any(|t| t == pre))
    }
}

#[derive(Clone, Debug)]
pub struct KnowledgeBase {
    principles: BTreeMap<PrincipleId, KnowledgePrinciple>,
    samples_by_action: BTreeMap<String, Vec<CausalSampleEvent>>,
    regime_epoch: BTreeMap<String, u64>,
    samples_since_flip: BTreeMap<String, usize>,
    flip_context_preds: BTreeMap<String, Vec<FeaturePredicate>>,
    passive_observation_weight: f64,
    max_rule_depth: usize,
    rules_split_count: usize,
    rules_merged_count: usize,
}

impl Default for KnowledgeBase {
    fn default() -> Self {
        Self {
            principles: BTreeMap::new(),
            samples_by_action: BTreeMap::new(),
            regime_epoch: BTreeMap::new(),
            samples_since_flip: BTreeMap::new(),
            flip_context_preds: BTreeMap::new(),
            passive_observation_weight: 0.35,
            max_rule_depth: 3,
            rules_split_count: 0,
            rules_merged_count: 0,
        }
    }
}

impl KnowledgeBase {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_priors(passive_observation_weight: f64, max_rule_depth: usize) -> Self {
        Self {
            passive_observation_weight: safe_clamp(passive_observation_weight, 0.05, 1.0, 0.35),
            max_rule_depth: max_rule_depth.max(1),
            ..Self::default()
        }
    }

    pub fn get(&self, id: &PrincipleId) -> Option<&KnowledgePrinciple> {
        self.principles.get(id)
    }

    pub fn all(&self) -> impl Iterator<Item = &KnowledgePrinciple> {
        self.principles.values()
    }

    pub fn active_principles_for_action(&self, action: &str) -> Vec<&KnowledgePrinciple> {
        self.principles
            .values()
            .filter(|p| p.status != EpistemicStatus::Superseded && p.cause_or_action == action)
            .collect()
    }

    pub fn rules_split_count(&self) -> usize {
        self.rules_split_count
    }

    pub fn rules_merged_count(&self) -> usize {
        self.rules_merged_count
    }

    pub fn sample_count(&self, action: &str) -> usize {
        self.samples_by_action
            .get(action)
            .map(|v| v.len())
            .unwrap_or(0)
    }

    pub fn samples_for_action(&self, action: &str) -> &[CausalSampleEvent] {
        self.samples_by_action
            .get(action)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    pub fn set_passive_observation_weight(&mut self, weight: f64) {
        self.passive_observation_weight = safe_clamp(weight, 0.05, 1.0, 0.35);
    }

    pub fn passive_observation_weight(&self) -> f64 {
        self.passive_observation_weight
    }

    pub fn regime_epoch(&self, action: &str) -> u64 {
        self.regime_epoch.get(action).copied().unwrap_or(0)
    }

    pub fn match_applicable(
        &self,
        cause_or_action: &str,
        context_tags: &[String],
    ) -> Vec<&KnowledgePrinciple> {
        self.principles
            .values()
            .filter(|p| p.status != EpistemicStatus::Superseded)
            .filter(|p| p.cause_or_action == cause_or_action)
            .filter(|p| p.matches_tags(context_tags))
            .collect()
    }

    /// Finds active principles whose learned `FeaturePredicate`s hold on `features`,
    /// preferring more specific (higher predicate count) and higher-confidence rules.
    pub fn match_by_features(
        &self,
        action: &str,
        features: &FeatureMap,
    ) -> Vec<&KnowledgePrinciple> {
        let mut hits: Vec<&KnowledgePrinciple> = self
            .principles
            .values()
            .filter(|p| p.status != EpistemicStatus::Superseded)
            .filter(|p| p.cause_or_action == action)
            .filter(|p| p.matches_features(features))
            .collect();
        hits.sort_by(|a, b| {
            let tier = |s: EpistemicStatus| match s {
                EpistemicStatus::Verified | EpistemicStatus::Observed => 2u8,
                EpistemicStatus::Inferred | EpistemicStatus::Hypothesis => 1u8,
                _ => 0u8,
            };
            tier(b.status)
                .cmp(&tier(a.status))
                .then_with(|| b.predicates.len().cmp(&a.predicates.len()))
                .then_with(|| {
                    b.confidence
                        .get()
                        .partial_cmp(&a.confidence.get())
                        .unwrap_or(core::cmp::Ordering::Equal)
                })
                .then_with(|| a.id.cmp(&b.id))
        });
        hits
    }

    /// Tag-based reinforcement retained for simple symbolic/legacy compatibility.
    #[allow(clippy::too_many_arguments)]
    pub fn generalize_or_reinforce(
        &mut self,
        cause_or_action: String,
        mechanism: String,
        expected_effect: String,
        observed_preconditions: Vec<String>,
        episode_id: EpisodeId,
        provenance: ProvenanceId,
        matched_reality: bool,
    ) -> (PrincipleId, KernelEvent) {
        let pid = PrincipleId::new(format!(
            "pr:{}=>{}",
            cause_or_action.to_lowercase(),
            expected_effect.to_lowercase()
        ));

        let updated = if let Some(existing) = self.principles.get_mut(&pid) {
            if matched_reality {
                existing.successes = existing.successes.saturating_add(1);
                if !observed_preconditions.is_empty() {
                    let intersected: Vec<String> = existing
                        .preconditions
                        .iter()
                        .filter(|p| observed_preconditions.contains(p))
                        .cloned()
                        .collect();
                    if !intersected.is_empty() || existing.preconditions.is_empty() {
                        existing.preconditions = intersected;
                    }
                }
                existing.source_episodes.push(episode_id);
                let total = (existing.successes + existing.contradictions) as f64;
                // Laplace smoothing keeps certainty strictly inside (0.0, 1.0) per Law 18.
                existing.confidence =
                    Reliability::new((existing.successes as f64 + 1.0) / (total + 2.0))
                        .unwrap_or(existing.confidence);
                if existing.successes >= 2 && existing.contradictions == 0 {
                    existing.status = EpistemicStatus::Verified;
                } else if existing.status == EpistemicStatus::Contradicted
                    && existing.successes > existing.contradictions
                {
                    existing.status = EpistemicStatus::Observed;
                }
            } else {
                existing.contradictions = existing.contradictions.saturating_add(1);
                existing.counterexample_episodes.push(episode_id);
                let total = (existing.successes + existing.contradictions) as f64;
                existing.confidence =
                    Reliability::new((existing.successes as f64 + 1.0) / (total + 2.0))
                        .unwrap_or(existing.confidence);
                existing.status = EpistemicStatus::Contradicted;
            }
            existing.drift_score = (existing.contradictions as f64)
                / ((existing.successes + existing.contradictions).max(1) as f64);
            existing.clone()
        } else {
            let (successes, contradictions, status, conf, counters, sources) = if matched_reality {
                (
                    1,
                    0,
                    EpistemicStatus::Observed,
                    Reliability::new(0.65).unwrap_or(Reliability::ZERO),
                    Vec::new(),
                    alloc::vec![episode_id],
                )
            } else {
                (
                    0,
                    1,
                    EpistemicStatus::Contradicted,
                    Reliability::new(0.20).unwrap_or(Reliability::ZERO),
                    alloc::vec![episode_id],
                    Vec::new(),
                )
            };
            let p = KnowledgePrinciple {
                id: pid.clone(),
                origin: PrincipleOrigin::TagReinforced,
                outcome_polarity: OutcomePolarity::StateChange,
                preconditions: observed_preconditions,
                predicates: Vec::new(),
                cause_or_action,
                mechanism,
                expected_effect,
                effects: Vec::new(),
                validity_boundaries: alloc::vec!["empirical_only".to_string()],
                status,
                confidence: conf,
                successes,
                contradictions,
                drift_score: if matched_reality { 0.0 } else { 1.0 },
                counterexample_episodes: counters,
                source_episodes: sources,
                provenance,
            };
            self.principles.insert(pid.clone(), p.clone());
            p
        };

        (pid, principle_to_event(&updated))
    }

    /// Records a raw contrastive observation/intervention sample and runs exact
    /// Shannon Information-Gain rule induction + automatic splitting + drift recovery!
    #[allow(clippy::too_many_arguments)]
    pub fn observe_causal_sample(
        &mut self,
        episode_id: EpisodeId,
        action: String,
        features: FeatureMap,
        outcome_label: String,
        effect_deltas: Vec<FeatureEffect>,
        is_intervention: bool,
        provenance: ProvenanceId,
    ) -> Vec<KernelEvent> {
        let mut emitted = Vec::new();
        let weight = if is_intervention {
            INTERVENTION_WEIGHT
        } else {
            self.passive_observation_weight
        };

        let sample = CausalSampleEvent {
            episode_id: episode_id.clone(),
            action: action.clone(),
            features: features.clone(),
            outcome_label: outcome_label.clone(),
            effect_deltas,
            is_intervention,
            weight,
        };
        emitted.push(KernelEvent::CausalSampleRecorded(sample.clone()));

        let active_matches: Vec<(PrincipleId, String, u32)> = self
            .match_by_features(&action, &features)
            .into_iter()
            .filter(|p| {
                matches!(
                    p.status,
                    EpistemicStatus::Verified | EpistemicStatus::Observed
                )
            })
            .map(|p| (p.id.clone(), p.expected_effect.clone(), p.successes))
            .collect();

        let buf_len = {
            let buf = self.samples_by_action.entry(action.clone()).or_default();
            buf.push(sample.clone());
            if buf.len() > MAX_SAMPLES_PER_ACTION {
                let drain = buf.len() - MAX_SAMPLES_PER_ACTION;
                buf.drain(0..drain);
            }
            buf.len()
        };
        let since_flip_val = self.advance_flip_counters(&sample.action, &sample.features);

        // Detect non-stationary mid-run rule flip scoped strictly to the violating rule's context,
        // and gated per `(action, context_sig)` so a flip in one context NEVER suppresses
        // drift detection in an unrelated context!
        let mut flip_preds: Option<Vec<FeaturePredicate>> = None;
        for (pid, expected_eff, prior_succ) in &active_matches {
            if *expected_eff != outcome_label && *prior_succ >= 2 {
                let rule_preds = self
                    .principles
                    .get(pid)
                    .map(|p| p.predicates.clone())
                    .unwrap_or_default();
                let ctx_key = flip_context_key(&action, &rule_preds);
                let ctx_since = self
                    .samples_since_flip
                    .get(&ctx_key)
                    .copied()
                    .unwrap_or(since_flip_val);
                if ctx_since < DRIFT_FLIP_MIN_MISMATCHES {
                    continue;
                }
                let recent_mismatches = self
                    .samples_by_action
                    .get(&action)
                    .map(|b| {
                        b.iter()
                            .rev()
                            .filter(|s| {
                                rule_preds
                                    .iter()
                                    .all(|pr| pr.evaluate(&s.features) == Some(true))
                            })
                            .take(DRIFT_RECENT_WINDOW)
                            .filter(|s| s.outcome_label != *expected_eff)
                            .count()
                    })
                    .unwrap_or(0);
                if recent_mismatches >= DRIFT_FLIP_MIN_MISMATCHES {
                    flip_preds = Some(rule_preds);
                    break;
                }
            }
        }

        if let Some(ctx_preds) = flip_preds {
            let next_epoch = self.regime_epoch(&action).saturating_add(1);
            let keep_recent = DRIFT_RECENT_WINDOW.min(buf_len);
            self.apply_regime_flip(&action, next_epoch, 0.10, keep_recent, &ctx_preds);
            emitted.push(KernelEvent::CausalRegimeFlipped {
                action: action.clone(),
                regime_epoch: next_epoch,
                decay_factor: 0.10,
                keep_recent,
                context_predicates: ctx_preds,
            });
        }

        let induce_evs = self.induce_rules_for_action(&action, &episode_id, &provenance);
        emitted.extend(induce_evs);
        emitted
    }

    fn advance_flip_counters(&mut self, action: &str, features: &FeatureMap) -> usize {
        let base_key = flip_context_key(action, &[]);
        let since_flip_val = {
            let since_flip = self
                .samples_since_flip
                .entry(base_key.clone())
                .or_insert(DRIFT_FLIP_MIN_MISMATCHES);
            *since_flip = since_flip.saturating_add(1);
            *since_flip
        };
        let ctx_prefix = format!("{}:{}|", action.len(), action);
        let matching_ctx_keys: Vec<String> = self
            .flip_context_preds
            .iter()
            .filter(|(ck, preds)| {
                ck.starts_with(&ctx_prefix)
                    && preds.iter().all(|pr| pr.evaluate(features) == Some(true))
            })
            .map(|(ck, _)| ck.clone())
            .collect();
        for ck in matching_ctx_keys {
            if let Some(cnt) = self.samples_since_flip.get_mut(&ck) {
                *cnt = cnt.saturating_add(1);
            }
        }
        since_flip_val
    }

    fn apply_regime_flip(
        &mut self,
        action: &str,
        regime_epoch: u64,
        decay_factor: f64,
        keep_recent: usize,
        context_predicates: &[FeaturePredicate],
    ) {
        self.regime_epoch.insert(action.to_string(), regime_epoch);
        let ctx_key = flip_context_key(action, context_predicates);
        if !self.samples_since_flip.contains_key(&ctx_key)
            && self.samples_since_flip.len() >= MAX_FLIP_CONTEXTS
        {
            if let Some(evict_key) = self
                .samples_since_flip
                .iter()
                .max_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.cmp(b.0)))
                .map(|(k, _)| k.clone())
            {
                self.samples_since_flip.remove(&evict_key);
                self.flip_context_preds.remove(&evict_key);
            }
        }
        self.samples_since_flip.insert(ctx_key.clone(), 0);
        if !context_predicates.is_empty() {
            self.flip_context_preds
                .insert(ctx_key, context_predicates.to_vec());
        }
        if let Some(buf) = self.samples_by_action.get_mut(action) {
            let len = buf.len();
            for s in buf.iter_mut().take(len.saturating_sub(keep_recent)) {
                let matches_ctx = context_predicates.is_empty()
                    || context_predicates
                        .iter()
                        .all(|pr| pr.evaluate(&s.features) == Some(true));
                if matches_ctx {
                    s.weight *= decay_factor;
                }
            }
        }
    }

    /// Runs contrastive Information-Gain induction across all samples for `action`,
    /// splitting over-broad rules and superseding stale ones with provenance.
    pub fn induce_rules_for_action(
        &mut self,
        action: &str,
        trigger_episode: &EpisodeId,
        provenance: &ProvenanceId,
    ) -> Vec<KernelEvent> {
        let samples = match self.samples_by_action.get(action) {
            Some(s) if !s.is_empty() => s.clone(),
            _ => return Vec::new(),
        };

        let mut distinct_outcomes: BTreeSet<String> = BTreeSet::new();
        for s in &samples {
            distinct_outcomes.insert(s.outcome_label.clone());
        }

        let prev_active_ids: BTreeSet<PrincipleId> = self
            .principles
            .values()
            .filter(|p| {
                p.cause_or_action == action
                    && p.origin == PrincipleOrigin::ContrastiveInduction
                    && p.status != EpistemicStatus::Superseded
            })
            .map(|p| p.id.clone())
            .collect();

        let mut emitted = Vec::new();
        let mut next_active_ids: BTreeSet<PrincipleId> = BTreeSet::new();
        let epoch = self.regime_epoch(action);

        for target_outcome in &distinct_outcomes {
            let groups = induce_predicates_for_outcome(&samples, target_outcome, self.max_rule_depth);
            for group in groups {
                if group.total_w < 1e-6 {
                    continue;
                }
                let ratio = safe_clamp(group.pos_w / group.total_w, 0.05, 0.99, 0.5);
                let pred_sig = if group.predicates.is_empty() {
                    "unconditional".to_string()
                } else {
                    let mut parts: Vec<String> = group
                        .predicates
                        .iter()
                        .map(|p| p.canonical_string())
                        .collect();
                    parts.sort();
                    parts.join("&")
                };
                let pid = PrincipleId::new(format!(
                    "cr:{}:{}->{}",
                    action.to_lowercase(),
                    pred_sig,
                    target_outcome.to_lowercase()
                ));
                let status = if !group.counter_eps.is_empty() && ratio < 0.65 {
                    EpistemicStatus::Contradicted
                } else if group.pos_w >= 2.0 && ratio >= 0.80 {
                    EpistemicStatus::Verified
                } else {
                    EpistemicStatus::Observed
                };
                let conf = Reliability::new(ratio).unwrap_or(Reliability::ZERO);
                let pre_strings: Vec<String> = group
                    .predicates
                    .iter()
                    .map(|p| p.canonical_string())
                    .collect();
                let drift = if !group.counter_eps.is_empty() {
                    (group.counter_eps.len() as f64)
                        / ((group.src_eps.len() + group.counter_eps.len()).max(1) as f64)
                } else {
                    0.0
                };

                let polarity = if group.effects.is_empty() {
                    OutcomePolarity::NoChange
                } else {
                    OutcomePolarity::StateChange
                };
                let p = KnowledgePrinciple {
                    id: pid.clone(),
                    origin: PrincipleOrigin::ContrastiveInduction,
                    outcome_polarity: polarity,
                    preconditions: pre_strings,
                    predicates: group.predicates,
                    cause_or_action: action.to_string(),
                    mechanism: "contrastive_info_gain_induction".to_string(),
                    expected_effect: target_outcome.clone(),
                    effects: group.effects,
                    validity_boundaries: alloc::vec![format!("regime_epoch:{}", epoch)],
                    status,
                    confidence: conf,
                    successes: group.src_eps.len() as u32,
                    contradictions: group.counter_eps.len() as u32,
                    drift_score: drift,
                    counterexample_episodes: group.counter_eps,
                    source_episodes: group.src_eps,
                    provenance: provenance.clone(),
                };
                if !prev_active_ids.contains(&pid) && !prev_active_ids.is_empty() {
                    self.rules_split_count = self.rules_split_count.saturating_add(1);
                }
                self.principles.insert(pid.clone(), p.clone());
                next_active_ids.insert(pid);
                emitted.push(principle_to_event(&p));
            }
        }

        // Supersede older rules only with a replacement targeting the same outcome.
        for old_id in prev_active_ids {
            if !next_active_ids.contains(&old_id) {
                let old_outcome = self.principles.get(&old_id).map(|p| p.expected_effect.clone());
                let replacement = next_active_ids
                    .iter()
                    .find(|nid| {
                        self.principles
                            .get(*nid)
                            .map(|p| Some(p.expected_effect.clone()) == old_outcome)
                            .unwrap_or(false)
                    })
                    .cloned();
                if let Some(rep_id) = replacement {
                    if let Some(sup_ev) =
                        self.supersede(&old_id, &rep_id, trigger_episode.clone())
                    {
                        emitted.push(sup_ev);
                    }
                }
            }
        }

        emitted
    }

    /// Cross-domain structural analogy lookup (`Law 19`):
    /// Given a novel action + unfamiliar raw features & observed effects, finds `Verified`
    /// source principles sharing the exact name-independent transition shape so the Brain
    /// can emit unverified `Hypothesis` priors instead of starting blind!
    pub fn find_structural_analogies(
        &self,
        novel_action: &str,
        novel_features: &FeatureMap,
        novel_effects: &[FeatureEffect],
    ) -> Vec<AnalogyHypothesis> {
        if novel_effects.is_empty() {
            return Vec::new();
        }
        let target_schema =
            CausalSchemaSignature::from_unfamiliar_observation(novel_features, novel_effects);
        let mut out = Vec::new();
        for p in self.principles.values() {
            if p.status != EpistemicStatus::Verified || p.cause_or_action == novel_action {
                continue;
            }
            if p.effects.is_empty() {
                continue;
            }
            let src_schema = CausalSchemaSignature::from_rule(&p.predicates, &p.effects);
            if src_schema.effect_shape_matches(&target_schema) {
                let hyp_conf =
                    Reliability::new(safe_clamp(p.confidence.get() * 0.40, 0.15, 0.45, 0.15))
                        .unwrap_or(Reliability::ZERO);
                out.push(AnalogyHypothesis {
                    source_principle_id: p.id.clone(),
                    source_action: p.cause_or_action.clone(),
                    target_action: novel_action.to_string(),
                    schema: src_schema,
                    suggested_confidence: hyp_conf,
                });
            }
        }
        out
    }

    /// Re-runs induction across all observed actions during consolidation and merges
    /// duplicate active principles with identical `(action, effect, predicates)`.
    pub fn consolidate_rules(&mut self, trigger_episode: &EpisodeId, provenance: &ProvenanceId) -> (usize, usize, Vec<KernelEvent>) {
        let before_splits = self.rules_split_count;
        let actions: Vec<String> = self.samples_by_action.keys().cloned().collect();
        let mut emitted = Vec::new();
        for act in actions {
            emitted.extend(self.induce_rules_for_action(&act, trigger_episode, provenance));
        }

        // Merge redundant active rules sharing exact `(action, expected_effect, predicate_keys)`.
        let mut seen: BTreeMap<(String, String, Vec<String>), PrincipleId> = BTreeMap::new();
        let mut to_supersede = Vec::new();
        for (pid, p) in &self.principles {
            if p.status == EpistemicStatus::Superseded {
                continue;
            }
            let mut pk: Vec<String> = p.predicates.iter().map(|x| x.canonical_string()).collect();
            pk.sort();
            let sig = (p.cause_or_action.clone(), p.expected_effect.clone(), pk);
            if let Some(keeper) = seen.get(&sig) {
                to_supersede.push((pid.clone(), keeper.clone()));
            } else {
                seen.insert(sig, pid.clone());
            }
        }
        let mut merged = 0usize;
        for (dup, keeper) in to_supersede {
            if let Some(ev) = self.supersede(&dup, &keeper, trigger_episode.clone()) {
                emitted.push(ev);
                merged += 1;
                self.rules_merged_count = self.rules_merged_count.saturating_add(1);
            }
        }

        let splits_delta = self.rules_split_count.saturating_sub(before_splits);
        (splits_delta, merged, emitted)
    }

    pub fn supersede(
        &mut self,
        old_id: &PrincipleId,
        new_id: &PrincipleId,
        counterexample_episode: EpisodeId,
    ) -> Option<KernelEvent> {
        let old = self.principles.get_mut(old_id)?;
        old.status = EpistemicStatus::Superseded;
        if !old.counterexample_episodes.contains(&counterexample_episode) {
            old.counterexample_episodes
                .push(counterexample_episode.clone());
        }
        Some(KernelEvent::PrincipleSuperseded {
            old_principle_id: old_id.clone(),
            new_principle_id: new_id.clone(),
            counterexample_episode,
        })
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        match event {
            KernelEvent::CausalSampleRecorded(sample) => {
                let buf = self
                    .samples_by_action
                    .entry(sample.action.clone())
                    .or_default();
                buf.push(sample.clone());
                if buf.len() > MAX_SAMPLES_PER_ACTION {
                    let drain = buf.len() - MAX_SAMPLES_PER_ACTION;
                    buf.drain(0..drain);
                }
                let _ = self.advance_flip_counters(&sample.action, &sample.features);
            }
            KernelEvent::CausalRegimeFlipped {
                action,
                regime_epoch,
                decay_factor,
                keep_recent,
                context_predicates,
            } => {
                self.apply_regime_flip(
                    action,
                    *regime_epoch,
                    *decay_factor,
                    *keep_recent,
                    context_predicates,
                );
            }
            KernelEvent::PrincipleUpserted(pe) => {
                if let Some(ep_str) = pe
                    .validity_boundaries
                    .iter()
                    .find_map(|b| b.strip_prefix("regime_epoch:"))
                {
                    if let Ok(ep) = ep_str.parse::<u64>() {
                        if ep > 0 {
                            self.regime_epoch.insert(pe.cause_or_action.clone(), ep);
                        }
                    }
                }
                self.principles.insert(
                    pe.principle_id.clone(),
                    KnowledgePrinciple {
                        id: pe.principle_id.clone(),
                        origin: pe.origin,
                        outcome_polarity: pe.outcome_polarity,
                        preconditions: pe.preconditions.clone(),
                        predicates: pe.predicates.clone(),
                        cause_or_action: pe.cause_or_action.clone(),
                        mechanism: pe.mechanism.clone(),
                        expected_effect: pe.expected_effect.clone(),
                        effects: pe.effects.clone(),
                        validity_boundaries: pe.validity_boundaries.clone(),
                        status: pe.status,
                        confidence: pe.confidence,
                        successes: pe.successes,
                        contradictions: pe.contradictions,
                        drift_score: pe.drift_score,
                        counterexample_episodes: pe.counterexample_episodes.clone(),
                        source_episodes: pe.source_episodes.clone(),
                        provenance: pe.provenance.clone(),
                    },
                );
            }
            KernelEvent::PrincipleSuperseded {
                old_principle_id,
                counterexample_episode,
                ..
            } => {
                if let Some(old) = self.principles.get_mut(old_principle_id) {
                    old.status = EpistemicStatus::Superseded;
                    if !old.counterexample_episodes.contains(counterexample_episode) {
                        old.counterexample_episodes
                            .push(counterexample_episode.clone());
                    }
                }
            }
            _ => {}
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_f64(self.passive_observation_weight);
        h.update_u64(self.max_rule_depth as u64);
        h.update_u64(self.regime_epoch.len() as u64);
        for (act, ep) in &self.regime_epoch {
            h.update_str(act);
            h.update_u64(*ep);
        }
        h.update_u64(self.samples_since_flip.len() as u64);
        for (act, cnt) in &self.samples_since_flip {
            h.update_str(act);
            h.update_u64(*cnt as u64);
        }
        h.update_u64(self.flip_context_preds.len() as u64);
        for (ck, preds) in &self.flip_context_preds {
            h.update_str(ck);
            h.update_u64(preds.len() as u64);
            for p in preds {
                h.update_str(&p.canonical_string());
            }
        }
        h.update_u64(self.principles.len() as u64);
        for (id, p) in &self.principles {
            h.update_str(id.as_str());
            h.update_u64(p.origin as u64);
            h.update_u64(p.outcome_polarity as u64);
            h.update_str(&p.cause_or_action);
            h.update_str(&p.mechanism);
            h.update_str(&p.expected_effect);
            h.update_u64(p.status as u64);
            h.update_f64(p.confidence.get());
            h.update_f64(p.drift_score);
            h.update_u64(p.successes as u64);
            h.update_u64(p.contradictions as u64);
            h.update_str(p.provenance.as_str());
            h.update_u64(p.preconditions.len() as u64);
            for pre in &p.preconditions {
                h.update_str(pre);
            }
            h.update_u64(p.validity_boundaries.len() as u64);
            for vb in &p.validity_boundaries {
                h.update_str(vb);
            }
            h.update_u64(p.predicates.len() as u64);
            for pr in &p.predicates {
                h.update_str(&pr.canonical_string());
            }
            h.update_u64(p.effects.len() as u64);
            for ef in &p.effects {
                h.update_str(&ef.canonical_string());
            }
            h.update_u64(p.source_episodes.len() as u64);
            for ep in &p.source_episodes {
                h.update_str(ep.as_str());
            }
            h.update_u64(p.counterexample_episodes.len() as u64);
            for ep in &p.counterexample_episodes {
                h.update_str(ep.as_str());
            }
        }
        h.update_u64(self.samples_by_action.len() as u64);
        for (act, buf) in &self.samples_by_action {
            h.update_str(act);
            h.update_u64(buf.len() as u64);
            for s in buf {
                h.update_str(s.episode_id.as_str());
                h.update_str(&s.outcome_label);
                h.update_bool(s.is_intervention);
                h.update_f64(s.weight);
                h.update_u64(s.features.len() as u64);
                for (fk, fv) in &s.features {
                    h.update_str(fk);
                    h.update_str(&fv.canonical_string());
                }
                h.update_u64(s.effect_deltas.len() as u64);
                for ef in &s.effect_deltas {
                    h.update_str(&ef.canonical_string());
                }
            }
        }
    }
}

struct InducedGroup {
    predicates: Vec<FeaturePredicate>,
    pos_w: f64,
    total_w: f64,
    effects: Vec<FeatureEffect>,
    src_eps: Vec<EpisodeId>,
    counter_eps: Vec<EpisodeId>,
}

/// Pure greedy contrastive Information-Gain rule inducer (`no_std`, zero hints).
/// Finds minimal predicate conjunctions separating `target_outcome` from other outcomes
/// using finite-sample MDL/Schwarz-BIC significance (zero arbitrary IG cutoff!).
fn induce_predicates_for_outcome(
    samples: &[CausalSampleEvent],
    target_outcome: &str,
    max_rule_depth: usize,
) -> Vec<InducedGroup> {
    let mut active: Vec<&CausalSampleEvent> = samples.iter().collect();
    let mut groups = Vec::new();
    let mut covered_pos_eps: BTreeSet<EpisodeId> = BTreeSet::new();

    // Sequential covering: peel off pure rules until all positive instances are explained
    // (handles disjunctive OR / split hidden-variable / multi-bit parity rules naturally!).
    let max_cover_rules = if max_rule_depth >= 4 { 16 } else { 8 };
    for _rule_idx in 0..max_cover_rules {
        let pos_total_w: f64 = active
            .iter()
            .filter(|s| s.outcome_label == target_outcome && !covered_pos_eps.contains(&s.episode_id))
            .map(|s| s.weight)
            .sum();
        if pos_total_w < 0.25 {
            break;
        }

        let mut subset = active.clone();
        let mut chosen_preds: Vec<FeaturePredicate> = Vec::new();

        for _depth in 0..max_rule_depth {
            let (pw, nw) = weighted_counts(&subset, target_outcome);
            let total = pw + nw;
            if total < 1e-6 || nw <= 0.05 || (pw / total) >= 0.92 {
                break;
            }
            if let Some(best_preds) =
                find_best_split_or_pair(&subset, target_outcome, &chosen_preds, max_rule_depth)
            {
                let next_subset: Vec<&CausalSampleEvent> = subset
                    .iter()
                    .copied()
                    .filter(|s| best_preds.iter().all(|bp| bp.evaluate(&s.features) == Some(true)))
                    .collect();
                let (npw, nnw) = weighted_counts(&next_subset, target_outcome);
                if npw < 0.20 || (npw / (npw + nnw)) <= (pw / total) + 0.01 {
                    break;
                }
                for bp in best_preds {
                    chosen_preds.push(bp);
                }
                subset = next_subset;
            } else {
                break;
            }
        }

        let (pos_w, neg_w) = weighted_counts(&subset, target_outcome);
        let total_w = pos_w + neg_w;
        if pos_w < 0.20 || total_w < 1e-6 {
            break;
        }

        // Keep majority effect deltas observed on matching positive samples.
        let mut effect_counts: BTreeMap<String, (u32, FeatureEffect)> = BTreeMap::new();
        let mut src_eps = Vec::new();
        let mut counter_eps = Vec::new();
        for s in &subset {
            if s.outcome_label == target_outcome {
                src_eps.push(s.episode_id.clone());
                covered_pos_eps.insert(s.episode_id.clone());
                for ef in &s.effect_deltas {
                    let key = ef.canonical_string();
                    effect_counts
                        .entry(key)
                        .and_modify(|(c, _)| *c += 1)
                        .or_insert((1, ef.clone()));
                }
            } else {
                counter_eps.push(s.episode_id.clone());
            }
        }
        let effects: Vec<FeatureEffect> = effect_counts
            .into_values()
            .filter(|(c, _)| *c >= (src_eps.len() / 2).max(1) as u32)
            .map(|(_, ef)| ef)
            .collect();

        groups.push(InducedGroup {
            predicates: chosen_preds.clone(),
            pos_w,
            total_w,
            effects,
            src_eps,
            counter_eps,
        });

        // Remove covered positives to check if a second disjunctive rule is needed.
        if chosen_preds.is_empty() {
            break;
        }
        let prev_len = active.len();
        active.retain(|s| {
            !(s.outcome_label == target_outcome
                && chosen_preds.iter().all(|p| p.evaluate(&s.features) == Some(true)))
        });
        if active.len() == prev_len {
            break;
        }
    }

    groups
}

fn weighted_counts(subset: &[&CausalSampleEvent], target: &str) -> (f64, f64) {
    let mut pw = 0.0;
    let mut nw = 0.0;
    for s in subset {
        if s.outcome_label == target {
            pw += s.weight;
        } else {
            nw += s.weight;
        }
    }
    (pw, nw)
}

fn find_best_split(
    subset: &[&CausalSampleEvent],
    target: &str,
    already_used: &[FeaturePredicate],
) -> Option<(FeaturePredicate, f64)> {
    let mut keys: BTreeSet<String> = BTreeSet::new();
    for s in subset {
        for k in s.features.keys() {
            keys.insert(k.clone());
        }
    }

    // Include `quad:*` features in the multiple-testing Bonferroni penalty (`AUD-H06f`).
    let f_count = keys.len().max(1) as f64;
    let f_penalty_bits = ultron_contracts::safe_ln(f_count).unwrap_or(0.0) / ultron_contracts::LN_2;
    let mut best: Option<(FeaturePredicate, f64)> = None;

    for key in keys {
        if already_used.iter().any(|p| p.key() == key) {
            continue;
        }

        let mut has_bool = false;
        let mut cats: BTreeSet<String> = BTreeSet::new();
        let mut nums: Vec<f64> = Vec::new();
        for s in subset {
            if let Some(val) = s.features.get(&key) {
                match val {
                    FeatureValue::Bool(_) => has_bool = true,
                    FeatureValue::Cat(c) => {
                        if cats.len() < MAX_CAT_CANDIDATES {
                            cats.insert(c.clone());
                        }
                    }
                    FeatureValue::Num(n) if n.is_finite() => nums.push(*n),
                    FeatureValue::Num(_) => {}
                }
            }
        }

        let mut candidates: Vec<FeaturePredicate> = Vec::new();
        if has_bool {
            candidates.push(FeaturePredicate::EqBool {
                key: key.clone(),
                expected: true,
            });
            candidates.push(FeaturePredicate::EqBool {
                key: key.clone(),
                expected: false,
            });
        }
        for c in cats {
            candidates.push(FeaturePredicate::EqCat {
                key: key.clone(),
                expected: c,
            });
        }
        if nums.len() >= 2 {
            nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
            nums.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
            let pairs = nums.len().saturating_sub(1);
            let stride = if pairs > MAX_NUM_SPLITS {
                (pairs + MAX_NUM_SPLITS - 1) / MAX_NUM_SPLITS
            } else {
                1
            };
            let mut idx = 0usize;
            while idx < pairs {
                let mid = nums[idx] + 0.5 * (nums[idx + 1] - nums[idx]);
                if !mid.is_finite() {
                    idx += stride;
                    continue;
                }
                candidates.push(FeaturePredicate::GtNum {
                    key: key.clone(),
                    threshold: mid,
                });
                candidates.push(FeaturePredicate::LeNum {
                    key: key.clone(),
                    threshold: mid,
                });
                idx += stride;
            }
        }

        for pred in candidates {
            let mut pt = 0.0;
            let mut nt = 0.0;
            let mut pf = 0.0;
            let mut nf = 0.0;
            for s in subset {
                match pred.evaluate(&s.features) {
                    Some(true) => {
                        if s.outcome_label == target {
                            pt += s.weight;
                        } else {
                            nt += s.weight;
                        }
                    }
                    Some(false) => {
                        if s.outcome_label == target {
                            pf += s.weight;
                        } else {
                            nf += s.weight;
                        }
                    }
                    None => {}
                }
            }
            if pt + nt < 0.25 || pf + nf < 0.25 {
                continue;
            }
            // Scale weighted contingency counts cleanly to integer-comparable counts (x100) for exact IG.
            let ig = information_gain_binary(
                (pt * 100.0) as u64,
                (nt * 100.0) as u64,
                (pf * 100.0) as u64,
                (nf * 100.0) as u64,
            );
            let total_w = pt + nt + pf + nf;
            let net_bits = mdl_bic_gain_bits(ig, total_w, 1) - 0.25 * f_penalty_bits;
            if net_bits > 0.0 {
                let pos_rate_t = pt / (pt + nt);
                let pos_rate_f = pf / (pf + nf);
                // Prefer the branch predicate whose TRUE side actually enriches `target`.
                if pos_rate_t > pos_rate_f {
                    let take = match &best {
                        None => true,
                        Some((bp, bnet)) => {
                            net_bits > *bnet + 1e-6
                                || ((net_bits - *bnet).abs() <= 1e-6
                                    && pred.canonical_string() < bp.canonical_string())
                        }
                    };
                    if take {
                        best = Some((pred, net_bits));
                    }
                }
            }
        }
    }

    best
}

/// Tries single-feature MDL/BIC-significant split first; if NO single feature compresses
/// the outcome (classic XOR / parity / balanced 2-feature interaction), searches depth-2 pairs.
fn find_best_split_or_pair(
    subset: &[&CausalSampleEvent],
    target: &str,
    already_used: &[FeaturePredicate],
    max_rule_depth: usize,
) -> Option<Vec<FeaturePredicate>> {
    if already_used.len() >= max_rule_depth {
        return None;
    }
    if let Some((single, _ig)) = find_best_split(subset, target, already_used) {
        return Some(alloc::vec![single]);
    }
    if already_used.len() + 2 > max_rule_depth {
        return None;
    }

    // Collect bounded discrete predicates (Bool & low-cardinality Cat) for pairwise interaction search.
    let mut keys: BTreeSet<String> = BTreeSet::new();
    for s in subset {
        for k in s.features.keys() {
            keys.insert(k.clone());
        }
    }
    // Include `quad:*` features in pairwise multiple-testing penalty too.
    let f_count = keys.len().max(1) as f64;
    let f_penalty_bits = ultron_contracts::safe_ln(f_count).unwrap_or(0.0) / ultron_contracts::LN_2;
    let mut atoms: Vec<FeaturePredicate> = Vec::new();
    for key in keys {
        if already_used.iter().any(|p| p.key() == key) {
            continue;
        }
        let mut has_bool = false;
        let mut cats: BTreeSet<String> = BTreeSet::new();
        for s in subset {
            if let Some(val) = s.features.get(&key) {
                match val {
                    FeatureValue::Bool(_) => has_bool = true,
                    FeatureValue::Cat(c) => {
                        if cats.len() < 4 {
                            cats.insert(c.clone());
                        }
                    }
                    FeatureValue::Num(_) => {}
                }
            }
        }
        if has_bool {
            atoms.push(FeaturePredicate::EqBool {
                key: key.clone(),
                expected: true,
            });
            atoms.push(FeaturePredicate::EqBool {
                key: key.clone(),
                expected: false,
            });
        }
        for c in cats {
            atoms.push(FeaturePredicate::EqCat {
                key: key.clone(),
                expected: c,
            });
        }
        if atoms.len() >= MAX_PAIRWISE_BASE_PREDS {
            break;
        }
    }
    atoms.truncate(MAX_PAIRWISE_BASE_PREDS);

    let mut best_pair: Option<((FeaturePredicate, FeaturePredicate), f64)> = None;
    for i in 0..atoms.len() {
        for j in (i + 1)..atoms.len() {
            if atoms[i].key() == atoms[j].key() {
                continue;
            }
            let (mut pt, mut nt, mut pf, mut nf) = (0.0, 0.0, 0.0, 0.0);
            for s in subset {
                let b1 = atoms[i].evaluate(&s.features);
                let b2 = atoms[j].evaluate(&s.features);
                match (b1, b2) {
                    (Some(true), Some(true)) => {
                        if s.outcome_label == target {
                            pt += s.weight;
                        } else {
                            nt += s.weight;
                        }
                    }
                    (Some(_), Some(_)) => {
                        if s.outcome_label == target {
                            pf += s.weight;
                        } else {
                            nf += s.weight;
                        }
                    }
                    _ => {}
                }
            }
            if pt + nt < 0.25 || pf + nf < 0.25 {
                continue;
            }
            let ig = information_gain_binary(
                (pt * 100.0) as u64,
                (nt * 100.0) as u64,
                (pf * 100.0) as u64,
                (nf * 100.0) as u64,
            );
            let total_w = pt + nt + pf + nf;
            let net_bits = mdl_bic_gain_bits(ig, total_w, 2) - 0.25 * 2.0 * f_penalty_bits;
            if net_bits > 0.0 {
                let pos_rate_t = pt / (pt + nt);
                let pos_rate_f = pf / (pf + nf);
                if pos_rate_t > pos_rate_f {
                    let take = match &best_pair {
                        None => true,
                        Some((_, bnet)) => net_bits > *bnet + 1e-6,
                    };
                    if take {
                        best_pair = Some(((atoms[i].clone(), atoms[j].clone()), net_bits));
                    }
                }
            }
        }
    }
    if let Some((p1, p2)) = best_pair.map(|(pair, _)| pair) {
        return Some(alloc::vec![p1, p2]);
    }
    if already_used.len() + 3 > max_rule_depth {
        return None;
    }

    // Depth-3 bounded triple interaction search (e.g. 3-bit parity `a ^ b ^ c`) under
    // exact finite-sample MDL/Schwarz-BIC penalty (`added_params = 3`).
    let tri_len = atoms.len().min(8);
    let mut best_triple: Option<((FeaturePredicate, FeaturePredicate, FeaturePredicate), f64)> =
        None;
    for i in 0..tri_len {
        for j in (i + 1)..tri_len {
            if atoms[i].key() == atoms[j].key() {
                continue;
            }
            for k in (j + 1)..tri_len {
                if atoms[k].key() == atoms[i].key() || atoms[k].key() == atoms[j].key() {
                    continue;
                }
                let (mut pt, mut nt, mut pf, mut nf) = (0.0, 0.0, 0.0, 0.0);
                for s in subset {
                    let b1 = atoms[i].evaluate(&s.features);
                    let b2 = atoms[j].evaluate(&s.features);
                    let b3 = atoms[k].evaluate(&s.features);
                    match (b1, b2, b3) {
                        (Some(true), Some(true), Some(true)) => {
                            if s.outcome_label == target {
                                pt += s.weight;
                            } else {
                                nt += s.weight;
                            }
                        }
                        (Some(_), Some(_), Some(_)) => {
                            if s.outcome_label == target {
                                pf += s.weight;
                            } else {
                                nf += s.weight;
                            }
                        }
                        _ => {}
                    }
                }
                if pt + nt < 0.25 || pf + nf < 0.25 {
                    continue;
                }
                let ig = information_gain_binary(
                    (pt * 100.0) as u64,
                    (nt * 100.0) as u64,
                    (pf * 100.0) as u64,
                    (nf * 100.0) as u64,
                );
                let total_w = pt + nt + pf + nf;
                let net_bits = mdl_bic_gain_bits(ig, total_w, 3) - 0.25 * 3.0 * f_penalty_bits;
                if net_bits > 0.0 {
                    let pos_rate_t = pt / (pt + nt);
                    let pos_rate_f = pf / (pf + nf);
                    if pos_rate_t > pos_rate_f {
                        let take = match &best_triple {
                            None => true,
                            Some((_, bnet)) => net_bits > *bnet + 1e-6,
                        };
                        if take {
                            best_triple = Some(((atoms[i].clone(), atoms[j].clone(), atoms[k].clone()), net_bits));
                        }
                    }
                }
            }
        }
    }
    if let Some((p1, p2, p3)) = best_triple.map(|(t, _)| t) {
        return Some(alloc::vec![p1, p2, p3]);
    }
    if already_used.len() + 4 > max_rule_depth {
        return None;
    }

    // Depth-4 bounded interaction search (e.g., 4-bit parity `a ^ b ^ c ^ d`) under
    // exact finite-sample MDL/Schwarz-BIC penalty (`added_params = 4`).
    let quad_len = atoms.len().min(8);
    let mut best_quad: Option<(
        (FeaturePredicate, FeaturePredicate, FeaturePredicate, FeaturePredicate),
        f64,
    )> = None;
    for i in 0..quad_len {
        for j in (i + 1)..quad_len {
            if atoms[i].key() == atoms[j].key() {
                continue;
            }
            for k in (j + 1)..quad_len {
                if atoms[k].key() == atoms[i].key() || atoms[k].key() == atoms[j].key() {
                    continue;
                }
                for l in (k + 1)..quad_len {
                    if atoms[l].key() == atoms[i].key()
                        || atoms[l].key() == atoms[j].key()
                        || atoms[l].key() == atoms[k].key()
                    {
                        continue;
                    }
                    let (mut pt, mut nt, mut pf, mut nf) = (0.0, 0.0, 0.0, 0.0);
                    for s in subset {
                        match (
                            atoms[i].evaluate(&s.features),
                            atoms[j].evaluate(&s.features),
                            atoms[k].evaluate(&s.features),
                            atoms[l].evaluate(&s.features),
                        ) {
                            (Some(true), Some(true), Some(true), Some(true)) => {
                                if s.outcome_label == target {
                                    pt += s.weight;
                                } else {
                                    nt += s.weight;
                                }
                            }
                            (Some(_), Some(_), Some(_), Some(_)) => {
                                if s.outcome_label == target {
                                    pf += s.weight;
                                } else {
                                    nf += s.weight;
                                }
                            }
                            _ => {}
                        }
                    }
                    if pt + nt < 0.25 || pf + nf < 0.25 {
                        continue;
                    }
                    let ig = information_gain_binary(
                        (pt * 100.0) as u64,
                        (nt * 100.0) as u64,
                        (pf * 100.0) as u64,
                        (nf * 100.0) as u64,
                    );
                    let total_w = pt + nt + pf + nf;
                    let net_bits = mdl_bic_gain_bits(ig, total_w, 4) - 0.25 * 4.0 * f_penalty_bits;
                    if net_bits > 0.0 {
                        let pos_rate_t = pt / (pt + nt);
                        let pos_rate_f = pf / (pf + nf);
                        if pos_rate_t > pos_rate_f {
                            let take = match &best_quad {
                                None => true,
                                Some((_, bnet)) => net_bits > *bnet + 1e-6,
                            };
                            if take {
                                best_quad = Some((
                                    (
                                        atoms[i].clone(),
                                        atoms[j].clone(),
                                        atoms[k].clone(),
                                        atoms[l].clone(),
                                    ),
                                    net_bits,
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    best_quad.map(|((p1, p2, p3, p4), _)| alloc::vec![p1, p2, p3, p4])
}

/// Derives bounded radial/quadratic numeric features (`k^2` and `a*b`, `a^2+b^2`)
/// so standard midpoint splitting can automatically separate circular/diagonal boundaries!
/// Prioritizes non-zero / larger-magnitude coordinates (or explicit `priority_keys` from
/// rolling variance in `BrainKernel`) so alphabetical distractors never starve active axes.
pub fn derive_quadratic_features(raw: &FeatureMap) -> FeatureMap {
    derive_quadratic_features_with_priority(raw, &[])
}

pub fn derive_quadratic_features_with_priority(
    raw: &FeatureMap,
    priority_keys: &[String],
) -> FeatureMap {
    let mut out = raw.clone();
    let mut candidates: Vec<(String, f64, bool)> = raw
        .iter()
        .filter_map(|(k, v)| match v {
            FeatureValue::Num(n) if n.is_finite() && !k.starts_with("quad:") => {
                let prio = priority_keys.iter().any(|p| p == k);
                Some((k.clone(), *n, prio))
            }
            _ => None,
        })
        .collect();
    candidates.sort_by(|a, b| {
        b.2.cmp(&a.2)
            .then_with(|| b.1.abs().total_cmp(&a.1.abs()))
            .then_with(|| a.0.cmp(&b.0))
    });
    let nums: Vec<(String, f64)> = candidates
        .into_iter()
        .take(4)
        .map(|(k, v, _)| (k, v))
        .collect();
    for i in 0..nums.len() {
        let sq = nums[i].1 * nums[i].1;
        if sq.is_finite() {
            out.insert(format!("quad:{}^2", nums[i].0), FeatureValue::Num(sq));
        }
        for j in (i + 1)..nums.len() {
            // Canonical alphabetical pair ordering so `quad:a*b` / `quad:r2(a,b)` never flip
            // names when relative magnitudes change!
            let ((k1, v1), (k2, v2)) = if nums[i].0 <= nums[j].0 {
                (&nums[i], &nums[j])
            } else {
                (&nums[j], &nums[i])
            };
            let prod = v1 * v2;
            if prod.is_finite() {
                out.insert(format!("quad:{}*{}", k1, k2), FeatureValue::Num(prod));
            }
            let r2 = v1 * v1 + v2 * v2;
            if r2.is_finite() {
                out.insert(format!("quad:r2({},{})", k1, k2), FeatureValue::Num(r2));
            }
        }
    }
    out
}

impl KnowledgeBase {
    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_f64(self.passive_observation_weight);
        e.write_usize(self.max_rule_depth);
        e.write_usize(self.rules_split_count);
        e.write_usize(self.rules_merged_count);
        e.write_map(&self.regime_epoch, |en, k| en.write_str(k), |en, &v| {
            en.write_u64(v);
            Ok(())
        })?;
        e.write_map(&self.samples_since_flip, |en, k| en.write_str(k), |en, &v| {
            en.write_usize(v);
            Ok(())
        })?;
        e.write_map(
            &self.flip_context_preds,
            |en, k| en.write_str(k),
            |en, vec| en.write_vec(vec, |e2, p| e2.write_feature_predicate(p)),
        )?;
        e.write_map(
            &self.principles,
            |en, id| en.write_str(id.as_str()),
            |en, p| {
                en.write_str(p.id.as_str())?;
                en.write_u8(match p.origin {
                    PrincipleOrigin::ContrastiveInduction => 0,
                    PrincipleOrigin::TagReinforced => 1,
                });
                en.write_u8(match p.outcome_polarity {
                    OutcomePolarity::StateChange => 0,
                    OutcomePolarity::NoChange => 1,
                });
                en.write_vec(&p.preconditions, |e2, s| e2.write_str(s))?;
                en.write_vec(&p.predicates, |e2, pr| e2.write_feature_predicate(pr))?;
                en.write_str(&p.cause_or_action)?;
                en.write_str(&p.mechanism)?;
                en.write_str(&p.expected_effect)?;
                en.write_vec(&p.effects, |e2, ef| e2.write_feature_effect(ef))?;
                en.write_vec(&p.validity_boundaries, |e2, s| e2.write_str(s))?;
                en.write_status(p.status);
                en.write_rel(p.confidence);
                en.write_u32(p.successes);
                en.write_u32(p.contradictions);
                en.write_f64(p.drift_score);
                en.write_vec(&p.counterexample_episodes, |e2, x| e2.write_str(x.as_str()))?;
                en.write_vec(&p.source_episodes, |e2, x| e2.write_str(x.as_str()))?;
                en.write_str(p.provenance.as_str())
            },
        )?;
        e.write_map(
            &self.samples_by_action,
            |en, k| en.write_str(k),
            |en, vec| {
                en.write_vec(vec, |e2, s| {
                    e2.write_str(s.episode_id.as_str())?;
                    e2.write_str(&s.action)?;
                    e2.write_feature_map(&s.features)?;
                    e2.write_str(&s.outcome_label)?;
                    e2.write_vec(&s.effect_deltas, |e3, ef| e3.write_feature_effect(ef))?;
                    e2.write_bool(s.is_intervention);
                    e2.write_f64(s.weight);
                    Ok(())
                })
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let passive_observation_weight = d.read_finite_f64()?;
        let max_rule_depth = d.read_usize()?;
        if !(0.01..=1.0).contains(&passive_observation_weight) || max_rule_depth == 0 {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "invalid knowledge base priors in snapshot".into(),
            });
        }
        let rules_split_count = d.read_usize()?;
        let rules_merged_count = d.read_usize()?;
        let regime_epoch = d.read_map(|de| de.read_str(), |de| de.read_u64())?;
        let samples_since_flip = d.read_map(|de| de.read_str(), |de| de.read_usize())?;
        let flip_context_preds = d.read_map(
            |de| de.read_str(),
            |de| de.read_vec(|d2| d2.read_feature_predicate()),
        )?;
        if samples_since_flip.len() > MAX_FLIP_CONTEXTS
            || flip_context_preds.len() > MAX_FLIP_CONTEXTS
        {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "flip context map exceeds MAX_FLIP_CONTEXTS".into(),
            });
        }
        let principles = d.read_map(
            |de| Ok(PrincipleId::new(de.read_str()?)),
            |de| {
                let id = PrincipleId::new(de.read_str()?);
                let origin = match de.read_u8()? {
                    0 => PrincipleOrigin::ContrastiveInduction,
                    1 => PrincipleOrigin::TagReinforced,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".into(),
                            detail: alloc::format!("invalid PrincipleOrigin {}", other),
                        });
                    }
                };
                let outcome_polarity = match de.read_u8()? {
                    0 => OutcomePolarity::StateChange,
                    1 => OutcomePolarity::NoChange,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".into(),
                            detail: alloc::format!("invalid OutcomePolarity {}", other),
                        });
                    }
                };
                Ok(KnowledgePrinciple {
                    id,
                    origin,
                    outcome_polarity,
                    preconditions: de.read_vec(|d2| d2.read_str())?,
                    predicates: de.read_vec(|d2| d2.read_feature_predicate())?,
                    cause_or_action: de.read_str()?,
                    mechanism: de.read_str()?,
                    expected_effect: de.read_str()?,
                    effects: de.read_vec(|d2| d2.read_feature_effect())?,
                    validity_boundaries: de.read_vec(|d2| d2.read_str())?,
                    status: de.read_status()?,
                    confidence: de.read_rel()?,
                    successes: de.read_u32()?,
                    contradictions: de.read_u32()?,
                    drift_score: de.read_finite_f64()?,
                    counterexample_episodes: de
                        .read_vec(|d2| Ok(EpisodeId::new(d2.read_str()?)))?,
                    source_episodes: de.read_vec(|d2| Ok(EpisodeId::new(d2.read_str()?)))?,
                    provenance: ProvenanceId::new(de.read_str()?),
                })
            },
        )?;
        let samples_by_action = d.read_map(
            |de| de.read_str(),
            |de| {
                de.read_vec(|d2| {
                    Ok(CausalSampleEvent {
                        episode_id: EpisodeId::new(d2.read_str()?),
                        action: d2.read_str()?,
                        features: d2.read_feature_map()?,
                        outcome_label: d2.read_str()?,
                        effect_deltas: d2.read_vec(|d3| d3.read_feature_effect())?,
                        is_intervention: d2.read_bool()?,
                        weight: {
                            let w = d2.read_finite_f64()?;
                            if w < 0.0 {
                                return Err(ultron_contracts::PortError {
                                    adapter: "ultron-core".into(),
                                    detail: "negative causal sample weight".into(),
                                });
                            }
                            w
                        },
                    })
                })
            },
        )?;
        if samples_by_action
            .values()
            .any(|v| v.len() > MAX_SAMPLES_PER_ACTION)
        {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "samples_by_action exceeds MAX_SAMPLES_PER_ACTION".into(),
            });
        }
        Ok(Self {
            principles,
            samples_by_action,
            regime_epoch,
            samples_since_flip,
            flip_context_preds,
            passive_observation_weight,
            max_rule_depth,
            rules_split_count,
            rules_merged_count,
        })
    }
}

fn flip_context_key(action: &str, preds: &[FeaturePredicate]) -> String {
    if preds.is_empty() {
        return format!("{}:{}", action.len(), action);
    }
    let mut parts: Vec<String> = preds.iter().map(|p| p.canonical_string()).collect();
    parts.sort();
    format!("{}:{}|{}", action.len(), action, parts.join("&"))
}

fn principle_to_event(p: &KnowledgePrinciple) -> KernelEvent {
    KernelEvent::PrincipleUpserted(PrincipleEvent {
        principle_id: p.id.clone(),
        origin: p.origin,
        outcome_polarity: p.outcome_polarity,
        preconditions: p.preconditions.clone(),
        predicates: p.predicates.clone(),
        cause_or_action: p.cause_or_action.clone(),
        mechanism: p.mechanism.clone(),
        expected_effect: p.expected_effect.clone(),
        effects: p.effects.clone(),
        validity_boundaries: p.validity_boundaries.clone(),
        status: p.status,
        confidence: p.confidence,
        successes: p.successes,
        contradictions: p.contradictions,
        drift_score: p.drift_score,
        counterexample_episodes: p.counterexample_episodes.clone(),
        source_episodes: p.source_episodes.clone(),
        provenance: p.provenance.clone(),
    })
}
