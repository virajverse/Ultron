//! Five-driver Attention arbitrator & reference-only Working Focus (`docs/02 §3`).
//!
//! Balances: (1) Prediction error & contradiction magnitude, (2) Safety / critical
//! anomaly low-threshold bypass, (3) Active goal stakes & urgency, (4) Epistemic
//! information gain (Curiosity), and (5) Internal coherence backlog — with salience
//! decay and starvation prevention.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use ultron_contracts::{MonotonicTick, kl_bernoulli, safe_clamp};

use crate::mind::CognitiveRef;

/// Computes normalized Bayesian surprise (`[0.0, 1.0]`) from `D_KL(Bern(posterior) || Bern(prior))`.
pub fn bayesian_surprise(prior_prob: f64, posterior_prob: f64) -> f64 {
    let kl = kl_bernoulli(posterior_prob, prior_prob);
    // Monotone bounded saturation without exp: kl / (1 + kl).
    safe_clamp(kl / (1.0 + kl), 0.0, 1.0, 0.0)
}

/// Five universal Attention driver inputs (`docs/02 §3.2`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttentionDrivers {
    pub prediction_error_or_contradiction: f64,
    pub safety_anomaly: f64,
    pub goal_stakes_urgency: f64,
    pub epistemic_info_gain: f64,
    pub coherence_backlog: f64,
}

impl AttentionDrivers {
    /// Safety anomaly bypass threshold (low-threshold safeguard — never drop novel critical signals).
    pub const SAFETY_BYPASS_THRESHOLD: f64 = 0.25;

    pub fn is_safety_bypass(&self) -> bool {
        self.safety_anomaly >= Self::SAFETY_BYPASS_THRESHOLD
    }

    pub fn is_safety_bypass_at(&self, threshold: f64) -> bool {
        self.safety_anomaly.is_finite() && self.safety_anomaly >= safe_clamp(threshold, 0.0, 1.0, Self::SAFETY_BYPASS_THRESHOLD)
    }

    pub fn composite_score(&self, curiosity_weight: f64) -> f64 {
        self.composite_score_at(curiosity_weight, Self::SAFETY_BYPASS_THRESHOLD)
    }

    pub fn composite_score_at(&self, curiosity_weight: f64, safety_threshold: f64) -> f64 {
        self.composite_score_weighted(
            curiosity_weight,
            safety_threshold,
            [0.35, 0.28, 0.22, 0.15],
        )
    }

    pub fn composite_score_weighted(
        &self,
        curiosity_weight: f64,
        safety_threshold: f64,
        weights: [f64; 4],
    ) -> f64 {
        let pe = safe_clamp(self.prediction_error_or_contradiction, 0.0, 1.0, 0.0);
        let sa = safe_clamp(self.safety_anomaly, 0.0, 1.0, 0.0);
        let gu = safe_clamp(self.goal_stakes_urgency, 0.0, 1.0, 0.0);
        let ig = safe_clamp(self.epistemic_info_gain, 0.0, 1.0, 0.0);
        let cb = safe_clamp(self.coherence_backlog, 0.0, 1.0, 0.0);
        if self.is_safety_bypass_at(safety_threshold) {
            // Safety dominates routine clutter while still ordering multiple hazards.
            return 10.0 + sa * 2.0 + pe * 0.5;
        }
        pe * weights[0]
            + gu * weights[1]
            + ig * (weights[2] * safe_clamp(curiosity_weight, 0.0, 2.0, 0.0))
            + cb * weights[3]
    }
}

/// Active focus entry pointing strictly by reference (zero duplicate World copies).
#[derive(Clone, Debug, PartialEq)]
pub struct FocusItem {
    pub target: CognitiveRef,
    pub salience: f64,
    pub safety_bypass: bool,
    pub last_touched_tick: MonotonicTick,
    pub waiting_ticks: u64,
    pub was_deferred: bool,
    pub deferred_rounds: u64,
}

/// Bounded Attention & Working Focus arbitrator with decay, starvation prevention,
/// effort-sum budgeting (`<= 1.0`), context-switch penalty, and interrupt checkpoint stack.
#[derive(Clone, Debug)]
pub struct AttentionSystem {
    focus_capacity: usize,
    decay_rate_per_tick: f64,
    starvation_threshold_ticks: u64,
    safety_bypass_threshold: f64,
    driver_weights: [f64; 4],
    effort_budget: f64,
    switch_cost_base: f64,
    last_top_target: Option<CognitiveRef>,
    checkpoints: Vec<Vec<FocusItem>>,
    items: BTreeMap<CognitiveRef, FocusItem>,
}

impl AttentionSystem {
    pub fn new(
        focus_capacity: usize,
        decay_rate_per_tick: f64,
        starvation_threshold_ticks: u64,
    ) -> Self {
        Self {
            focus_capacity: focus_capacity.max(1),
            decay_rate_per_tick: decay_rate_per_tick.max(0.0),
            starvation_threshold_ticks: starvation_threshold_ticks.max(1),
            safety_bypass_threshold: AttentionDrivers::SAFETY_BYPASS_THRESHOLD,
            driver_weights: [0.35, 0.28, 0.22, 0.15],
            effort_budget: 1.0,
            switch_cost_base: 0.05,
            last_top_target: None,
            checkpoints: Vec::new(),
            items: BTreeMap::new(),
        }
    }

    /// Saves current focus state onto bounded preemption stack before critical interrupt.
    pub fn push_checkpoint(&mut self) {
        if self.checkpoints.len() >= 16 {
            self.checkpoints.remove(0);
        }
        let snap: Vec<FocusItem> = self.items.values().cloned().collect();
        self.checkpoints.push(snap);
    }

    /// Restores prior focus state from preemption stack after critical interrupt clears.
    pub fn restore_checkpoint(&mut self) -> bool {
        let Some(prev) = self.checkpoints.pop() else {
            return false;
        };
        self.items.clear();
        for it in prev {
            self.items.insert(it.target.clone(), it);
        }
        true
    }

    pub fn checkpoint_depth(&self) -> usize {
        self.checkpoints.len()
    }

    /// Selects bounded items respecting `effort_budget` (default `1.0`) — effort per non-safety
    /// item defaults to `1 / focus_capacity`, safety bypasses are never dropped for budget.
    /// Applies context-switch hysteresis strictly to the ephemeral ranking score (never mutating
    /// live `salience`), and marks budget-dropped items as deferred for starvation lifting.
    pub fn select_focus_with_budget(
        &mut self,
        now_tick: MonotonicTick,
        fatigue: f64,
        item_effort: &BTreeMap<CognitiveRef, f64>,
    ) -> (Vec<FocusItem>, usize) {
        let switch_pen =
            self.switch_cost_base * (1.0 + safe_clamp(fatigue, 0.0, 1.0, 0.0) * 2.0);
        let bonus = self.last_top_target.clone().map(|t| (t, switch_pen));
        let ranked = self.decay_and_rank(now_tick, bonus.as_ref());
        let default_eff = 1.0 / (self.focus_capacity.max(1) as f64);
        let mut used = 0.0;
        let mut chosen = Vec::new();
        let mut deferred = 0usize;
        for (idx, it) in ranked.into_iter().enumerate() {
            let cost = safe_clamp(
                item_effort.get(&it.target).copied().unwrap_or(default_eff),
                0.0,
                1.0,
                default_eff,
            );
            let fits_cap = idx < self.focus_capacity || it.safety_bypass;
            let fits_budget = it.safety_bypass || used + cost <= self.effort_budget + 1e-9;
            if fits_cap && fits_budget {
                used += cost;
                if let Some(live) = self.items.get_mut(&it.target) {
                    live.waiting_ticks = 0;
                    live.was_deferred = false;
                    live.deferred_rounds = 0;
                }
                chosen.push(it);
            } else {
                deferred += 1;
                if let Some(live) = self.items.get_mut(&it.target) {
                    live.was_deferred = true;
                    live.deferred_rounds = live.deferred_rounds.saturating_add(1);
                }
            }
        }
        self.last_top_target = chosen.first().map(|c| c.target.clone());
        (chosen, deferred)
    }

    pub fn with_safety_threshold(mut self, threshold: f64) -> Self {
        self.safety_bypass_threshold =
            safe_clamp(threshold, 0.0, 1.0, AttentionDrivers::SAFETY_BYPASS_THRESHOLD);
        self
    }

    pub fn set_driver_weights(&mut self, weights: [f64; 4]) {
        if !weights.iter().all(|w| w.is_finite()) {
            return;
        }
        let sum: f64 = weights.iter().map(|w| w.max(0.0)).sum();
        if sum.is_finite() && sum > 1e-9 {
            self.driver_weights = [
                weights[0].max(0.0) / sum,
                weights[1].max(0.0) / sum,
                weights[2].max(0.0) / sum,
                weights[3].max(0.0) / sum,
            ];
        }
    }

    pub fn driver_weights(&self) -> [f64; 4] {
        self.driver_weights
    }

    pub fn submit(
        &mut self,
        target: CognitiveRef,
        drivers: AttentionDrivers,
        tick: MonotonicTick,
        curiosity_weight: f64,
    ) {
        let score = drivers.composite_score_weighted(
            curiosity_weight,
            self.safety_bypass_threshold,
            self.driver_weights,
        );
        let safety_bypass = drivers.is_safety_bypass_at(self.safety_bypass_threshold);
        if let Some(existing) = self.items.get_mut(&target) {
            // Never permanently latch `safety_bypass` once a hazard clears on fresh submit!
            existing.salience = score;
            existing.safety_bypass = safety_bypass;
            existing.last_touched_tick = tick;
            existing.waiting_ticks = 0;
        } else {
            const MAX_ATTENTION_ITEMS: usize = 256;
            if self.items.len() >= MAX_ATTENTION_ITEMS {
                // Evict lowest-salience non-safety item first; fall back to oldest item if full of bypasses.
                let victim = self
                    .items
                    .iter()
                    .filter(|(_, it)| !it.safety_bypass)
                    .min_by(|a, b| {
                        a.1.salience
                            .total_cmp(&b.1.salience)
                            .then_with(|| a.1.last_touched_tick.0.cmp(&b.1.last_touched_tick.0))
                    })
                    .or_else(|| {
                        self.items
                            .iter()
                            .min_by_key(|(_, it)| it.last_touched_tick.0)
                    })
                    .map(|(k, _)| k.clone());
                if let Some(vk) = victim {
                    self.items.remove(&vk);
                }
            }
            self.items.insert(
                target.clone(),
                FocusItem {
                    target,
                    salience: score,
                    safety_bypass,
                    last_touched_tick: tick,
                    waiting_ticks: 0,
                    was_deferred: false,
                    deferred_rounds: 0,
                },
            );
        }
    }

    fn decay_and_rank(
        &mut self,
        now_tick: MonotonicTick,
        prev_top_bonus: Option<&(CognitiveRef, f64)>,
    ) -> Vec<FocusItem> {
        let mut to_remove = Vec::new();
        for (k, item) in self.items.iter_mut() {
            let elapsed = now_tick.elapsed_since(item.last_touched_tick);
            if elapsed > 0 {
                // Unrefreshed safety bypasses expire after `starvation_threshold_ticks` so
                // stale faults cannot permanently exhaust `focus_capacity`.
                if item.safety_bypass && elapsed >= self.starvation_threshold_ticks {
                    item.safety_bypass = false;
                    item.salience = item.salience.min(1.0);
                }
                if !item.safety_bypass {
                    let denom = 1.0 + self.decay_rate_per_tick * (elapsed as f64);
                    item.salience = safe_clamp(item.salience / denom, 0.0, 100.0, 0.0);
                    if item.was_deferred {
                        item.waiting_ticks = item.waiting_ticks.saturating_add(elapsed);
                    }
                    item.last_touched_tick = now_tick;
                }
            }
            if item.salience < 0.01
                && !item.safety_bypass
                && (!item.was_deferred || item.waiting_ticks < self.starvation_threshold_ticks)
            {
                to_remove.push(k.clone());
            }
        }
        for k in to_remove {
            self.items.remove(&k);
        }

        // Ephemeral ranking lifts (starvation prevention + switch hysteresis) never mutate live salience.
        let mut ranked: Vec<FocusItem> = self.items.values().cloned().collect();
        for item in &mut ranked {
            if !item.safety_bypass {
                if let Some((prev_ref, pen)) = prev_top_bonus {
                    if &item.target == prev_ref {
                        item.salience = safe_clamp(item.salience + *pen, 0.0, 100.0, item.salience);
                    }
                }
                if item.was_deferred && item.waiting_ticks >= self.starvation_threshold_ticks {
                    item.salience += 0.90 + (item.deferred_rounds as f64) * 0.25;
                }
            }
            if !item.salience.is_finite() {
                item.salience = 0.0;
            }
        }
        ranked.sort_by(|a, b| {
            b.safety_bypass
                .cmp(&a.safety_bypass)
                .then_with(|| b.salience.total_cmp(&a.salience))
                .then_with(|| a.target.cmp(&b.target))
        });
        ranked
    }

    /// Decays salience smoothly, tracks waiting age strictly for deferred items,
    /// enforces starvation lift, and returns the bounded conscious subset plus deferred count.
    pub fn select_focus(&mut self, now_tick: MonotonicTick) -> (Vec<FocusItem>, usize) {
        let ranked = self.decay_and_rank(now_tick, None);
        let selected_len = ranked.len().min(self.focus_capacity);
        let deferred_len = ranked.len().saturating_sub(selected_len);
        let selected: Vec<FocusItem> = ranked.iter().take(selected_len).cloned().collect();
        for (idx, item) in ranked.iter().enumerate() {
            if let Some(live) = self.items.get_mut(&item.target) {
                if idx < selected_len {
                    live.waiting_ticks = 0;
                    live.was_deferred = false;
                    live.deferred_rounds = 0;
                } else {
                    live.was_deferred = true;
                    live.deferred_rounds = live.deferred_rounds.saturating_add(1);
                }
            }
        }
        (selected, deferred_len)
    }

    pub fn active_count(&self) -> usize {
        self.items.len()
    }
}
