//! Metacognition & Empirical Calibration (`docs/03 §5`, Laws 2, 18).
//!
//! - Exact **Brier score** (`mean((p - y)^2)`),
//! - **10-bin Expected Calibration Error (ECE)** (`sum((n_b / N) * |avg_p_b - avg_y_b|)`),
//! - **Page-Hinkley / CUSUM concept-drift alarm** detecting mid-run regime shifts,
//! - Self-limitation awareness before high-stakes goals,
//! - Losslessly event-sourced with canonical SHA-256 hashing.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};

use ultron_contracts::{
    CalibrationBucketEvent, EpistemicStatus, KernelEvent, MonotonicTick, Reliability, Sha256,
    TopicBoundaryEvent, safe_clamp,
};

const CUSUM_ALLOWANCE: f64 = 0.25;
const CUSUM_ALARM_THRESHOLD: f64 = 1.6;
const EMA_GAP_ALPHA: f64 = 0.15;
const MAX_TOPICS: usize = 512;

/// Per-topic empirical familiarity tracking (`KnowledgeBoundaryModel`).
#[derive(Clone, Debug, PartialEq)]
pub struct TopicRecord {
    pub topic: String,
    pub encounters: u32,
    pub unknowns: u32,
    pub familiarity_ema: f64,
    pub last_tick: MonotonicTick,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CalibrationBucket {
    pub domain_key: String,
    pub predictions_count: u64,
    pub cumulative_stated_confidence: f64,
    pub cumulative_verified_success: f64,
    pub cumulative_brier: f64,
    pub bin_counts: [u64; 10],
    pub bin_conf_sum: [f64; 10],
    pub bin_acc_sum: [f64; 10],
    pub cusum_pos: f64,
    pub cusum_neg: f64,
    pub ema_gap: f64,
    pub drift_alarm: bool,
    pub threshold_adjustment: f64,
}

impl CalibrationBucket {
    pub fn calibration_gap(&self) -> Option<f64> {
        if self.predictions_count == 0 {
            return None;
        }
        Some(
            (self.cumulative_stated_confidence - self.cumulative_verified_success)
                / (self.predictions_count as f64),
        )
    }

    pub fn brier_score(&self) -> Option<f64> {
        if self.predictions_count == 0 {
            return None;
        }
        Some(self.cumulative_brier / (self.predictions_count as f64))
    }

    /// 10-bin Expected Calibration Error in `[0.0, 1.0]`.
    pub fn expected_calibration_error(&self) -> Option<f64> {
        if self.predictions_count == 0 {
            return None;
        }
        let n = self.predictions_count as f64;
        let mut ece = 0.0;
        for i in 0..10 {
            if self.bin_counts[i] > 0 {
                let nb = self.bin_counts[i] as f64;
                let avg_p = self.bin_conf_sum[i] / nb;
                let avg_y = self.bin_acc_sum[i] / nb;
                ece += (nb / n) * (avg_p - avg_y).abs();
            }
        }
        Some(ece)
    }
}

#[derive(Clone, Debug, Default)]
pub struct MetacognitionEngine {
    buckets: BTreeMap<String, CalibrationBucket>,
    topics: BTreeMap<String, TopicRecord>,
}

impl MetacognitionEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bucket(&self, domain_key: &str) -> Option<&CalibrationBucket> {
        self.buckets.get(domain_key)
    }

    pub fn has_any_drift_alarm(&self) -> bool {
        self.buckets.values().any(|b| b.drift_alarm)
    }

    pub fn topic(&self, topic: &str) -> Option<&TopicRecord> {
        self.topics.get(topic)
    }

    pub fn buckets(&self) -> impl Iterator<Item = &CalibrationBucket> {
        self.buckets.values()
    }

    pub fn bucket_count(&self) -> usize {
        self.buckets.len()
    }

    pub fn topics(&self) -> impl Iterator<Item = &TopicRecord> {
        self.topics.values()
    }

    /// Updates bounded LRU per-topic familiarity (`alpha = min(0.3, 1 / encounters)`).
    pub fn record_topic_encounter(
        &mut self,
        topic: &str,
        was_unknown: bool,
        tick: MonotonicTick,
    ) -> KernelEvent {
        if !self.topics.contains_key(topic) && self.topics.len() >= MAX_TOPICS {
            if let Some(oldest) = self
                .topics
                .iter()
                .min_by_key(|(_, t)| t.last_tick.0)
                .map(|(k, _)| k.clone())
            {
                self.topics.remove(&oldest);
            }
        }
        let rec = self
            .topics
            .entry(topic.to_string())
            .or_insert_with(|| TopicRecord {
                topic: topic.to_string(),
                encounters: 0,
                unknowns: 0,
                familiarity_ema: 0.0,
                last_tick: tick,
            });
        rec.encounters = rec.encounters.saturating_add(1);
        rec.last_tick = tick;
        let alpha = (1.0 / (rec.encounters as f64)).min(0.30);
        if was_unknown {
            rec.unknowns = rec.unknowns.saturating_add(1);
            rec.familiarity_ema = safe_clamp(rec.familiarity_ema - 0.10, 0.0, 1.0, 0.0);
        } else {
            rec.familiarity_ema = safe_clamp(
                rec.familiarity_ema + alpha * (1.0 - rec.familiarity_ema),
                0.0,
                1.0,
                0.0,
            );
        }
        KernelEvent::TopicBoundaryUpdated(TopicBoundaryEvent {
            topic: rec.topic.clone(),
            encounters: rec.encounters,
            unknowns: rec.unknowns,
            familiarity_ema: rec.familiarity_ema,
            last_tick: tick,
        })
    }

    /// Honest epistemic boundary check before committing to answers on `topic`.
    pub fn is_within_knowledge_boundary(
        &self,
        topic: &str,
        min_encounters: u32,
        threshold: f64,
    ) -> bool {
        self.topics
            .get(topic)
            .is_some_and(|t| t.encounters >= min_encounters && t.familiarity_ema >= threshold)
    }

    /// Weighted provenance conflict scorer (`Verified > Observed > Inferred > Hypothesis > Unknown`).
    pub fn rank_epistemic_source(
        status: EpistemicStatus,
        confidence: Reliability,
        sensor_quality: Reliability,
    ) -> f64 {
        let src_rank = match status {
            EpistemicStatus::Verified => 1.0,
            EpistemicStatus::Observed => 0.8,
            EpistemicStatus::Inferred => 0.6,
            EpistemicStatus::Hypothesis => 0.4,
            EpistemicStatus::Stale => 0.3,
            EpistemicStatus::Contradicted => 0.2,
            EpistemicStatus::Superseded | EpistemicStatus::Unknown => 0.0,
        };
        0.50 * src_rank + 0.30 * confidence.get() + 0.20 * sensor_quality.get()
    }

    /// Updates Brier score, 10-bin ECE, CUSUM drift alarm, and threshold adjustment
    /// strictly from empirically verified (non-`Unknown`) outcomes.
    pub fn record_outcome(
        &mut self,
        domain_key: &str,
        stated_confidence: Reliability,
        verified_success: bool,
    ) -> KernelEvent {
        const MAX_CALIBRATION_BUCKETS: usize = 256;
        if !self.buckets.contains_key(domain_key) && self.buckets.len() >= MAX_CALIBRATION_BUCKETS {
            if let Some(evict_key) = self
                .buckets
                .iter()
                .min_by(|a, b| {
                    a.1.predictions_count
                        .cmp(&b.1.predictions_count)
                        .then_with(|| a.0.cmp(b.0))
                })
                .map(|(k, _)| k.clone())
            {
                self.buckets.remove(&evict_key);
            }
        }
        let b = self
            .buckets
            .entry(domain_key.to_string())
            .or_insert_with(|| CalibrationBucket {
                domain_key: domain_key.to_string(),
                predictions_count: 0,
                cumulative_stated_confidence: 0.0,
                cumulative_verified_success: 0.0,
                cumulative_brier: 0.0,
                bin_counts: [0; 10],
                bin_conf_sum: [0.0; 10],
                bin_acc_sum: [0.0; 10],
                cusum_pos: 0.0,
                cusum_neg: 0.0,
                ema_gap: 0.0,
                drift_alarm: false,
                threshold_adjustment: 0.0,
            });
        let p = stated_confidence.get();
        let y = if verified_success { 1.0 } else { 0.0 };
        let brier_i = (p - y) * (p - y);
        let bin = ((p * 10.0) as usize).min(9);

        b.predictions_count = b.predictions_count.saturating_add(1);
        b.cumulative_stated_confidence += p;
        b.cumulative_verified_success += y;
        b.cumulative_brier += brier_i;
        b.bin_counts[bin] = b.bin_counts[bin].saturating_add(1);
        b.bin_conf_sum[bin] += p;
        b.bin_acc_sum[bin] += y;

        // Two-sided CUSUM tracking BOTH overconfidence `(p - y)` and underconfidence `(y - p)`
        // + bounded exponential moving average gap so adaptation never freezes over long runs!
        // Halve the tripped accumulator on alarm so alarms clear cleanly once predictions recalibrate
        // instead of latching for 34+ perfect outcomes!
        let residual = p - y;
        b.cusum_pos = (b.cusum_pos + residual - CUSUM_ALLOWANCE).max(0.0).min(10.0);
        b.cusum_neg = (b.cusum_neg - residual - CUSUM_ALLOWANCE).max(0.0).min(10.0);
        let over_alarm = b.cusum_pos >= CUSUM_ALARM_THRESHOLD;
        let under_alarm = b.cusum_neg >= CUSUM_ALARM_THRESHOLD;
        let clear_band = CUSUM_ALARM_THRESHOLD * 0.5;
        let prev_alarm = b.drift_alarm;
        b.drift_alarm = over_alarm
            || under_alarm
            || (prev_alarm && (b.cusum_pos >= clear_band || b.cusum_neg >= clear_band));

        if b.predictions_count == 1 || !b.ema_gap.is_finite() {
            b.ema_gap = residual;
        } else {
            b.ema_gap = (1.0 - EMA_GAP_ALPHA) * b.ema_gap + EMA_GAP_ALPHA * residual;
        }
        let drift_penalty = if over_alarm && under_alarm {
            if b.cusum_pos >= b.cusum_neg { 0.06 } else { -0.04 }
        } else if over_alarm || (b.drift_alarm && b.cusum_pos >= b.cusum_neg && b.cusum_pos >= clear_band) {
            0.12
        } else if under_alarm || (b.drift_alarm && b.cusum_neg >= clear_band) {
            -0.06
        } else {
            0.0
        };
        if over_alarm {
            b.cusum_pos *= 0.5;
        }
        if under_alarm {
            b.cusum_neg *= 0.5;
        }
        b.threshold_adjustment = safe_clamp(b.ema_gap * 0.5 + drift_penalty, -0.10, 0.23, 0.0);

        KernelEvent::CalibrationUpdated(CalibrationBucketEvent {
            domain_key: b.domain_key.clone(),
            predictions_count: b.predictions_count,
            cumulative_stated_confidence: b.cumulative_stated_confidence,
            cumulative_verified_success: b.cumulative_verified_success,
            cumulative_brier: b.cumulative_brier,
            bin_counts: b.bin_counts,
            bin_conf_sum: b.bin_conf_sum,
            bin_acc_sum: b.bin_acc_sum,
            cusum_pos: b.cusum_pos,
            cusum_neg: b.cusum_neg,
            ema_gap: b.ema_gap,
            drift_alarm: b.drift_alarm,
            threshold_adjustment: b.threshold_adjustment,
        })
    }

    pub fn adjusted_commit_floor(&self, domain_key: &str, base_floor: f64) -> f64 {
        let adj = self
            .buckets
            .get(domain_key)
            .map(|b| b.threshold_adjustment)
            .unwrap_or(0.0);
        safe_clamp(base_floor + adj, 0.40, 0.98, 0.75)
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        match event {
            KernelEvent::CalibrationUpdated(cb) => {
                self.buckets.insert(
                    cb.domain_key.clone(),
                    CalibrationBucket {
                        domain_key: cb.domain_key.clone(),
                        predictions_count: cb.predictions_count,
                        cumulative_stated_confidence: cb.cumulative_stated_confidence,
                        cumulative_verified_success: cb.cumulative_verified_success,
                        cumulative_brier: cb.cumulative_brier,
                        bin_counts: cb.bin_counts,
                        bin_conf_sum: cb.bin_conf_sum,
                        bin_acc_sum: cb.bin_acc_sum,
                        cusum_pos: cb.cusum_pos,
                        cusum_neg: cb.cusum_neg,
                        ema_gap: cb.ema_gap,
                        drift_alarm: cb.drift_alarm,
                        threshold_adjustment: cb.threshold_adjustment,
                    },
                );
            }
            KernelEvent::TopicBoundaryUpdated(tb) => {
                if !self.topics.contains_key(&tb.topic) && self.topics.len() >= MAX_TOPICS {
                    if let Some(oldest) = self
                        .topics
                        .iter()
                        .min_by_key(|(_, t)| t.last_tick.0)
                        .map(|(k, _)| k.clone())
                    {
                        self.topics.remove(&oldest);
                    }
                }
                self.topics.insert(
                    tb.topic.clone(),
                    TopicRecord {
                        topic: tb.topic.clone(),
                        encounters: tb.encounters,
                        unknowns: tb.unknowns,
                        familiarity_ema: tb.familiarity_ema,
                        last_tick: tb.last_tick,
                    },
                );
            }
            _ => {}
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.buckets.len() as u64);
        for (k, b) in &self.buckets {
            h.update_str(k);
            h.update_u64(b.predictions_count);
            h.update_f64(b.cumulative_stated_confidence);
            h.update_f64(b.cumulative_verified_success);
            h.update_f64(b.cumulative_brier);
            for i in 0..10 {
                h.update_u64(b.bin_counts[i]);
                h.update_f64(b.bin_conf_sum[i]);
                h.update_f64(b.bin_acc_sum[i]);
            }
            h.update_f64(b.cusum_pos);
            h.update_f64(b.cusum_neg);
            h.update_f64(b.ema_gap);
            h.update_bool(b.drift_alarm);
            h.update_f64(b.threshold_adjustment);
        }
        h.update_u64(self.topics.len() as u64);
        for (k, t) in &self.topics {
            h.update_str(k);
            h.update_u64(t.encounters as u64);
            h.update_u64(t.unknowns as u64);
            h.update_f64(t.familiarity_ema);
            h.update_u64(t.last_tick.0);
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_map(
            &self.buckets,
            |en, k| en.write_str(k),
            |en, b| {
                en.write_str(&b.domain_key)?;
                en.write_u64(b.predictions_count);
                en.write_f64(b.cumulative_stated_confidence);
                en.write_f64(b.cumulative_verified_success);
                en.write_f64(b.cumulative_brier);
                for i in 0..10 {
                    en.write_u64(b.bin_counts[i]);
                    en.write_f64(b.bin_conf_sum[i]);
                    en.write_f64(b.bin_acc_sum[i]);
                }
                en.write_f64(b.cusum_pos);
                en.write_f64(b.cusum_neg);
                en.write_f64(b.ema_gap);
                en.write_bool(b.drift_alarm);
                en.write_f64(b.threshold_adjustment);
                Ok(())
            },
        )?;
        e.write_map(
            &self.topics,
            |en, k| en.write_str(k),
            |en, t| {
                en.write_str(&t.topic)?;
                en.write_u32(t.encounters);
                en.write_u32(t.unknowns);
                en.write_f64(t.familiarity_ema);
                en.write_u64(t.last_tick.0);
                Ok(())
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let buckets = d.read_map(
            |de| de.read_str(),
            |de| {
                let domain_key = de.read_str()?;
                let predictions_count = de.read_u64()?;
                let cumulative_stated_confidence = de.read_finite_f64()?;
                let cumulative_verified_success = de.read_finite_f64()?;
                let cumulative_brier = de.read_finite_f64()?;
                let mut bin_counts = [0u64; 10];
                let mut bin_conf_sum = [0.0f64; 10];
                let mut bin_acc_sum = [0.0f64; 10];
                for i in 0..10 {
                    bin_counts[i] = de.read_u64()?;
                    bin_conf_sum[i] = de.read_finite_f64()?;
                    bin_acc_sum[i] = de.read_finite_f64()?;
                }
                Ok(CalibrationBucket {
                    domain_key,
                    predictions_count,
                    cumulative_stated_confidence,
                    cumulative_verified_success,
                    cumulative_brier,
                    bin_counts,
                    bin_conf_sum,
                    bin_acc_sum,
                    cusum_pos: de.read_finite_f64()?,
                    cusum_neg: de.read_finite_f64()?,
                    ema_gap: de.read_finite_f64()?,
                    drift_alarm: de.read_bool()?,
                    threshold_adjustment: de.read_finite_f64()?,
                })
            },
        )?;
        let topics = d.read_map(
            |de| de.read_str(),
            |de| {
                Ok(TopicRecord {
                    topic: de.read_str()?,
                    encounters: de.read_u32()?,
                    unknowns: de.read_u32()?,
                    familiarity_ema: de.read_finite_f64()?,
                    last_tick: MonotonicTick(de.read_u64()?),
                })
            },
        )?;
        Ok(Self { buckets, topics })
    }
}
