//! Self-Supervised State-Diff & Delayed-Effect Eligibility Traces (`Laws 8, 10, 15, 19`).
//!
//! Eliminates caller spoon-feeding:
//! - `diff_features(before, after)` automatically discovers which Bool/Cat/Num features
//!   changed, computes exact `FeatureEffect`s, and emits a deterministic outcome signature.
//! - `EligibilityBuffer` tracks recent interventions across a bounded temporal window
//!   and uses cross-trial contingency lift `P(E | A) - P(E | ~A)` to uncover delayed
//!   multi-tick causal links (e.g., button at `t=1` flips lamp at `t=4`) without hints!

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    FeatureEffect, FeatureMap, FeatureValue, IntentId, MonotonicTick, Reliability, Sha256,
    safe_clamp, sqrt_no_std,
};

const DEFAULT_NUM_EPSILON: f64 = 1e-4;
const MAX_ELIGIBILITY_ENTRIES: usize = 32;
const MAX_TRACKED_TRIALS: usize = 128;

/// Automatically derived state transition between two raw observations (zero human labels!).
#[derive(Clone, Debug, PartialEq)]
pub struct ObservedDelta {
    pub effects: Vec<FeatureEffect>,
    pub signature: String,
    pub changed_keys: Vec<String>,
    pub is_no_change: bool,
}

/// Diffs two raw `FeatureMap` snapshots strictly from observed values.
/// Non-finite numeric inputs are skipped safely.
pub fn diff_features(before: &FeatureMap, after: &FeatureMap) -> ObservedDelta {
    let mut keys: BTreeSet<&String> = BTreeSet::new();
    for k in before.keys() {
        keys.insert(k);
    }
    for k in after.keys() {
        keys.insert(k);
    }

    let mut effects = Vec::new();
    let mut changed_keys = Vec::new();
    for k in keys {
        match (before.get(k), after.get(k)) {
            (Some(FeatureValue::Bool(a)), Some(FeatureValue::Bool(b))) => {
                if a != b {
                    effects.push(FeatureEffect::SetBool {
                        key: k.clone(),
                        value: *b,
                    });
                    changed_keys.push(k.clone());
                }
            }
            (Some(FeatureValue::Cat(a)), Some(FeatureValue::Cat(b))) => {
                if a != b {
                    effects.push(FeatureEffect::SetCat {
                        key: k.clone(),
                        value: b.clone(),
                    });
                    changed_keys.push(k.clone());
                }
            }
            (Some(FeatureValue::Num(a)), Some(FeatureValue::Num(b))) => {
                if a.is_finite() && b.is_finite() && (*b - *a).abs() > DEFAULT_NUM_EPSILON {
                    let delta = *b - *a;
                    if delta.is_finite() {
                        effects.push(FeatureEffect::DeltaNum {
                            key: k.clone(),
                            delta,
                        });
                        changed_keys.push(k.clone());
                    }
                }
            }
            (None, Some(FeatureValue::Bool(b))) => {
                effects.push(FeatureEffect::SetBool {
                    key: k.clone(),
                    value: *b,
                });
                changed_keys.push(k.clone());
            }
            (None, Some(FeatureValue::Cat(b))) => {
                effects.push(FeatureEffect::SetCat {
                    key: k.clone(),
                    value: b.clone(),
                });
                changed_keys.push(k.clone());
            }
            (None, Some(FeatureValue::Num(b))) if b.is_finite() => {
                effects.push(FeatureEffect::SetNum {
                    key: k.clone(),
                    value: *b,
                });
                changed_keys.push(k.clone());
            }
            (Some(_), None) => {
                effects.push(FeatureEffect::Clear { key: k.clone() });
                changed_keys.push(k.clone());
            }
            // Type change (e.g., Cat -> Num): record new concrete value cleanly.
            (Some(_), Some(FeatureValue::Bool(b))) => {
                effects.push(FeatureEffect::SetBool {
                    key: k.clone(),
                    value: *b,
                });
                changed_keys.push(k.clone());
            }
            (Some(_), Some(FeatureValue::Cat(b))) => {
                effects.push(FeatureEffect::SetCat {
                    key: k.clone(),
                    value: b.clone(),
                });
                changed_keys.push(k.clone());
            }
            (Some(_), Some(FeatureValue::Num(b))) if b.is_finite() => {
                effects.push(FeatureEffect::SetNum {
                    key: k.clone(),
                    value: *b,
                });
                changed_keys.push(k.clone());
            }
            _ => {}
        }
    }

    let is_no_change = effects.is_empty();
    let signature = if is_no_change {
        "NO_CHANGE".to_string()
    } else {
        let mut parts: Vec<String> = effects.iter().map(|e| e.canonical_string()).collect();
        parts.sort();
        parts.join("&")
    };

    ObservedDelta {
        effects,
        signature,
        changed_keys,
        is_no_change,
    }
}

/// One recent executed action eligible to explain a delayed environmental transition.
#[derive(Clone, Debug, PartialEq)]
pub struct EligibilityEntry {
    pub intent_id: Option<IntentId>,
    pub action: String,
    pub executed_tick: MonotonicTick,
    pub pre_features: FeatureMap,
}

/// Candidate delayed-cause score inferred purely from cross-trial temporal lift.
#[derive(Clone, Debug, PartialEq)]
pub struct DelayedCauseEstimate {
    pub action: String,
    pub effect_signature: String,
    pub estimated_delay_ticks: u64,
    pub causal_lift: f64,
    pub confidence: Reliability,
    pub support_trials: u32,
}

/// Bounded eligibility-trace buffer for unsupervised multi-tick credit assignment.
#[derive(Clone, Debug)]
pub struct EligibilityBuffer {
    window_ticks: u64,
    recent_actions: Vec<EligibilityEntry>,
    /// Bounded history of `(actions_in_window, effect_signature_or_none)` trials (`None` = no change).
    trials: Vec<(BTreeMap<String, u64>, Option<String>)>,
}

impl Default for EligibilityBuffer {
    fn default() -> Self {
        Self::new(6)
    }
}

impl EligibilityBuffer {
    pub fn new(window_ticks: u64) -> Self {
        Self {
            window_ticks: window_ticks.max(1),
            recent_actions: Vec::new(),
            trials: Vec::new(),
        }
    }

    pub fn window_ticks(&self) -> u64 {
        self.window_ticks
    }

    pub fn push_action(
        &mut self,
        intent_id: Option<IntentId>,
        action: String,
        executed_tick: MonotonicTick,
        pre_features: FeatureMap,
    ) {
        self.recent_actions.push(EligibilityEntry {
            intent_id,
            action,
            executed_tick,
            pre_features,
        });
        if self.recent_actions.len() > MAX_ELIGIBILITY_ENTRIES {
            let drain = self.recent_actions.len() - MAX_ELIGIBILITY_ENTRIES;
            self.recent_actions.drain(0..drain);
        }
    }

    /// Prunes actions strictly older than `window_ticks` and returns surviving eligible entries.
    pub fn eligible_at(&self, now_tick: MonotonicTick) -> Vec<&EligibilityEntry> {
        self.recent_actions
            .iter()
            .filter(|e| {
                now_tick >= e.executed_tick
                    && now_tick.elapsed_since(e.executed_tick) <= self.window_ticks
            })
            .collect()
    }

    /// Records an observed state transition (`None` = no observable change) at `now_tick`
    /// paired with every action still inside the causal eligibility window, and computes
    /// the top causal-lift delayed explanation (if supported by >= 2 observations).
    pub fn record_observation_outcome(
        &mut self,
        now_tick: MonotonicTick,
        effect_signature: Option<&str>,
    ) -> Option<DelayedCauseEstimate> {
        let mut active_delays: BTreeMap<String, u64> = BTreeMap::new();
        for e in self.eligible_at(now_tick) {
            let dt = now_tick.elapsed_since(e.executed_tick);
            active_delays
                .entry(e.action.clone())
                .and_modify(|prev| {
                    if dt < *prev {
                        *prev = dt;
                    }
                })
                .or_insert(dt);
        }
        if active_delays.is_empty() {
            return None;
        }
        self.trials
            .push((active_delays, effect_signature.map(ToString::to_string)));
        if self.trials.len() > MAX_TRACKED_TRIALS {
            let drain = self.trials.len() - MAX_TRACKED_TRIALS;
            self.trials.drain(0..drain);
        }
        let target = effect_signature?;
        self.infer_best_cause(target)
    }

    /// Computes exact cross-trial causal lift `P(effect | action in window) - P(effect | action absent)`
    /// across ALL recorded trials — automatically separating true delayed causes from distractors!
    pub fn infer_best_cause(&self, target_effect: &str) -> Option<DelayedCauseEstimate> {
        let mut all_actions: BTreeSet<String> = BTreeSet::new();
        for (map, _) in &self.trials {
            for a in map.keys() {
                all_actions.insert(a.clone());
            }
        }

        let mut best: Option<DelayedCauseEstimate> = None;
        for act in all_actions {
            let mut n_with = 0u32;
            let mut e_with = 0u32;
            let mut n_without = 0u32;
            let mut e_without = 0u32;
            let mut delay_sum = 0u64;
            let mut delay_hits = 0u64;

            for (map, eff) in &self.trials {
                let matched = eff.as_deref() == Some(target_effect);
                if let Some(&dt) = map.get(&act) {
                    n_with += 1;
                    if matched {
                        e_with += 1;
                        delay_sum = delay_sum.saturating_add(dt);
                        delay_hits = delay_hits.saturating_add(1);
                    }
                } else {
                    n_without += 1;
                    if matched {
                        e_without += 1;
                    }
                }
            }

            if e_with < 2 {
                continue;
            }
            let p_with = (e_with as f64) / (n_with.max(1) as f64);
            let p_without = if n_without > 0 {
                (e_without as f64) / (n_without as f64)
            } else {
                0.0
            };
            let lift = p_with - p_without;
            // Require strictly positive lift exceeding finite-sample standard error (no magic 0.15!).
            let n_w = n_with.max(1) as f64;
            let n_wo = n_without.max(1) as f64;
            let se = if n_without > 0 {
                let p_pool = ((e_with + e_without) as f64) / ((n_with + n_without).max(1) as f64);
                let var = (p_pool * (1.0 - p_pool) * (1.0 / n_w + 1.0 / n_wo)).max(0.0);
                sqrt_no_std(var)
            } else {
                // Conservative finite-sample SE when no negative-control trials exist (`AUD-M17`).
                0.5 / sqrt_no_std(n_w).max(1.0)
            };
            if lift <= se.max(1e-6) {
                continue;
            }
            let avg_delay = if delay_hits > 0 {
                delay_sum / delay_hits
            } else {
                0
            };
            // Confidence = empirical conditional probability attenuated by lag-window decay `1/(1 + lag/window)`.
            let lag_attenuation = 1.0 / (1.0 + (avg_delay as f64) / (self.window_ticks.max(1) as f64));
            let conf_raw = safe_clamp(p_with * lag_attenuation, 0.0, 0.99, 0.0);
            let cand = DelayedCauseEstimate {
                action: act,
                effect_signature: target_effect.to_string(),
                estimated_delay_ticks: avg_delay,
                causal_lift: lift,
                confidence: Reliability::new(conf_raw).unwrap_or(Reliability::ZERO),
                support_trials: e_with,
            };
            let take = match &best {
                None => true,
                Some(b) => {
                    cand.causal_lift > b.causal_lift + 1e-6
                        || ((cand.causal_lift - b.causal_lift).abs() <= 1e-6
                            && cand.confidence.get() > b.confidence.get())
                        || ((cand.causal_lift - b.causal_lift).abs() <= 1e-6
                            && (cand.confidence.get() - b.confidence.get()).abs() <= 1e-6
                            && cand.action < b.action)
                }
            };
            if take {
                best = Some(cand);
            }
        }
        best
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.window_ticks);
        h.update_u64(self.recent_actions.len() as u64);
        for e in &self.recent_actions {
            match &e.intent_id {
                Some(id) => {
                    h.update_u64(1);
                    h.update_str(id.as_str());
                }
                None => h.update_u64(0),
            }
            h.update_str(&e.action);
            h.update_u64(e.executed_tick.0);
            h.update_u64(e.pre_features.len() as u64);
            for (k, v) in &e.pre_features {
                h.update_str(k);
                h.update_str(&v.canonical_string());
            }
        }
        h.update_u64(self.trials.len() as u64);
        for (m, eff) in &self.trials {
            h.update_str(eff.as_deref().unwrap_or(""));
            h.update_u64(m.len() as u64);
            for (k, v) in m {
                h.update_str(k);
                h.update_u64(*v);
            }
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_u64(self.window_ticks);
        e.write_vec(&self.recent_actions, |en, entry| {
            en.write_opt(&entry.intent_id, |e2, id| e2.write_str(id.as_str()))?;
            en.write_str(&entry.action)?;
            en.write_u64(entry.executed_tick.0);
            en.write_feature_map(&entry.pre_features)
        })?;
        e.write_vec(&self.trials, |en, (m, eff)| {
            en.write_map(m, |e2, k| e2.write_str(k), |e2, &v| {
                e2.write_u64(v);
                Ok(())
            })?;
            en.write_opt(eff, |e2, s| e2.write_str(s))
        })
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let window_ticks = d.read_u64()?;
        if window_ticks == 0 {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "eligibility window_ticks must be >= 1".into(),
            });
        }
        let recent_actions = d.read_vec(|de| {
            Ok(EligibilityEntry {
                intent_id: de.read_opt(|d2| Ok(IntentId::new(d2.read_str()?)))?,
                action: de.read_str()?,
                executed_tick: MonotonicTick(de.read_u64()?),
                pre_features: de.read_feature_map()?,
            })
        })?;
        let trials = d.read_vec(|de| {
            let m = de.read_map(|d2| d2.read_str(), |d2| d2.read_u64())?;
            let eff = de.read_opt(|d2| d2.read_str())?;
            Ok((m, eff))
        })?;
        if recent_actions.len() > MAX_ELIGIBILITY_ENTRIES || trials.len() > MAX_TRACKED_TRIALS {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "eligibility buffer exceeds configured bounds".into(),
            });
        }
        Ok(Self {
            window_ticks,
            recent_actions,
            trials,
        })
    }
}
