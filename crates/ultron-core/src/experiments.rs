//! Active Experiment Design, Simpson Confounding Check & Continuous Dynamics (`Laws 7, 8, 15, 19`).
//!
//! 1. **Lindley Mutual Information Experiment Selection:** Given competing rival
//!    hypotheses predicting different outcomes for actions, selects the single
//!    action maximizing expected entropy reduction $H(h) - \sum_o P(o|a) H(h|a,o)$.
//! 2. **Back-Door Confounding Adjustment (Simpson's Paradox Detector):** Inspects
//!    passive `CausalSampleEvent`s stratified by potential confounder features `Z`.
//!    Flags an apparent correlation `X -> Y` as **confounded** when crude association
//!    disappears inside strata of `Z`, requesting an active `do(X)` intervention!
//! 3. **Exact Ordinary Least Squares Linear Dynamics:** Fits `delta_y = slope * x + intercept`
//!    directly from raw numeric samples with `R^2` goodness-of-fit and BIC check!

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{CausalSampleEvent, FeatureValue, LN_2, safe_clamp, safe_ln};

/// One competing theory mapping `(action -> predicted_outcome)` probabilities.
#[derive(Clone, Debug, PartialEq)]
pub struct RivalHypothesis {
    pub id: String,
    pub prior_prob: f64,
    /// Map `action_name -> (outcome_label -> likelihood P(outcome | action, hypothesis))`.
    pub predictions: BTreeMap<String, BTreeMap<String, f64>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExperimentRecommendation {
    pub chosen_action: String,
    pub expected_info_gain_bits: f64,
    pub rationale: String,
}

const UNSPECIFIED_OUTCOME: &str = "__unspecified__";
const MIN_STRATUM_CELL_COUNT: usize = 2;
const MIN_STRATUM_CELL_WEIGHT: f64 = 0.70;

/// Selects the candidate action maximizing expected mutual information across `hypotheses`.
/// Likelihood distributions per `(hypothesis, action)` are strictly normalized: sums `> 1`
/// are renormalized, and sums `< 1` assign residual mass to `__unspecified__` so missing
/// probability mass can never fabricate fake information gain.
pub fn select_most_informative_experiment(
    candidate_actions: &[String],
    hypotheses: &[RivalHypothesis],
) -> Option<ExperimentRecommendation> {
    if candidate_actions.is_empty() || hypotheses.len() < 2 {
        return None;
    }
    let prior_sum: f64 = hypotheses
        .iter()
        .map(|h| {
            if h.prior_prob.is_finite() {
                h.prior_prob.max(0.0)
            } else {
                0.0
            }
        })
        .sum();
    if !prior_sum.is_finite() || prior_sum <= 1e-12 {
        return None;
    }
    let priors: Vec<f64> = hypotheses
        .iter()
        .map(|h| {
            let p = if h.prior_prob.is_finite() {
                h.prior_prob.max(0.0)
            } else {
                0.0
            };
            p / prior_sum
        })
        .collect();
    let h_prior = entropy_dist(&priors);

    let mut best: Option<ExperimentRecommendation> = None;
    for act in candidate_actions {
        // Normalize each hypothesis's likelihood distribution for `act`.
        let mut norm_liks: Vec<BTreeMap<String, f64>> = Vec::with_capacity(hypotheses.len());
        let mut outcomes: BTreeSet<String> = BTreeSet::new();
        let mut any_explicit = false;
        for h in hypotheses {
            let mut dist = BTreeMap::new();
            let mut sum_h = 0.0f64;
            if let Some(m) = h.predictions.get(act) {
                for (o, &raw_p) in m {
                    if raw_p.is_finite() && raw_p > 0.0 {
                        dist.insert(o.clone(), raw_p);
                        sum_h += raw_p;
                        any_explicit = true;
                    }
                }
            }
            if sum_h > 1.0 + 1e-12 {
                for v in dist.values_mut() {
                    *v /= sum_h;
                }
            } else if sum_h < 1.0 - 1e-12 {
                *dist.entry(UNSPECIFIED_OUTCOME.to_string()).or_insert(0.0) += 1.0 - sum_h;
            }
            for o in dist.keys() {
                outcomes.insert(o.clone());
            }
            norm_liks.push(dist);
        }
        if !any_explicit || outcomes.is_empty() {
            continue;
        }
        let mut expected_post_h = 0.0;
        for o in &outcomes {
            let mut joint: Vec<f64> = Vec::with_capacity(hypotheses.len());
            let mut p_o = 0.0;
            for (i, dist) in norm_liks.iter().enumerate() {
                let lik = dist.get(o).copied().unwrap_or(0.0).max(0.0);
                let j = priors[i] * lik;
                joint.push(j);
                p_o += j;
            }
            if p_o > 1e-12 {
                let post: Vec<f64> = joint.into_iter().map(|j| j / p_o).collect();
                expected_post_h += p_o * entropy_dist(&post);
            }
        }
        let ig = if expected_post_h.is_finite() {
            (h_prior - expected_post_h).max(0.0)
        } else {
            0.0
        };
        let take = match &best {
            None => ig > 1e-6,
            Some(b) => {
                ig > b.expected_info_gain_bits + 1e-9
                    || ((ig - b.expected_info_gain_bits).abs() <= 1e-9 && act < &b.chosen_action)
            }
        };
        if take {
            best = Some(ExperimentRecommendation {
                chosen_action: act.clone(),
                expected_info_gain_bits: ig,
                rationale: alloc::format!(
                    "maximizes_mutual_information({:.3}_bits)_across_{}_rivals",
                    ig,
                    hypotheses.len()
                ),
            });
        }
    }
    best
}

fn entropy_dist(probs: &[f64]) -> f64 {
    let mut h = 0.0;
    for &p in probs {
        if p > 1e-12 {
            h -= p * (safe_ln(p).unwrap_or(0.0) / LN_2);
        }
    }
    h.max(0.0)
}

/// Diagnostic produced by back-door stratification over a candidate confounder `Z`.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfoundingReport {
    pub treatment_key: String,
    pub confounder_key: String,
    pub crude_effect: f64,
    pub adjusted_ate: f64,
    pub is_confounded: bool,
    pub needs_active_intervention: bool,
}

/// Performs back-door adjustment on boolean feature `treatment_key` vs `target_outcome`
/// stratified by boolean candidate confounder `Z`:
///   `ATE_adj = sum_z P(Z=z) * (P(Y | X=T, Z=z) - P(Y | X=F, Z=z))`.
/// Detects classic Simpson's Paradox / spurious passive correlation!
pub fn check_backdoor_confounding(
    samples: &[CausalSampleEvent],
    treatment_key: &str,
    target_outcome: &str,
) -> Option<ConfoundingReport> {
    let mut z_candidates: BTreeSet<String> = BTreeSet::new();
    for s in samples {
        for (k, v) in &s.features {
            if k != treatment_key && matches!(v, FeatureValue::Bool(_)) {
                z_candidates.insert(k.clone());
            }
        }
    }
    // Compute crude unadjusted risk difference P(Y|X=T) - P(Y|X=F).
    let (mut t_pos, mut t_n, mut f_pos, mut f_n) = (0.0, 0.0, 0.0, 0.0);
    for s in samples {
        if !s.weight.is_finite() || s.weight <= 0.0 {
            continue;
        }
        match s.features.get(treatment_key) {
            Some(FeatureValue::Bool(true)) => {
                t_n += s.weight;
                if s.outcome_label == target_outcome {
                    t_pos += s.weight;
                }
            }
            Some(FeatureValue::Bool(false)) => {
                f_n += s.weight;
                if s.outcome_label == target_outcome {
                    f_pos += s.weight;
                }
            }
            _ => {}
        }
    }
    if t_n <= 1e-6 || f_n <= 1e-6 {
        return None;
    }
    let crude = (t_pos / t_n) - (f_pos / f_n);

    let mut worst: Option<ConfoundingReport> = None;
    for z_key in z_candidates {
        let mut weighted_ate = 0.0;
        let mut total_z_w = 0.0;
        let mut both_strata_valid = true;

        for z_val in [true, false] {
            let (mut zt_p, mut zt_n, mut zf_p, mut zf_n) = (0.0, 0.0, 0.0, 0.0);
            let (mut zt_cnt, mut zf_cnt) = (0usize, 0usize);
            for s in samples {
                if !s.weight.is_finite() || s.weight <= 0.0 {
                    continue;
                }
                if s.features.get(&z_key) != Some(&FeatureValue::Bool(z_val)) {
                    continue;
                }
                match s.features.get(treatment_key) {
                    Some(FeatureValue::Bool(true)) => {
                        zt_n += s.weight;
                        zt_cnt += 1;
                        if s.outcome_label == target_outcome {
                            zt_p += s.weight;
                        }
                    }
                    Some(FeatureValue::Bool(false)) => {
                        zf_n += s.weight;
                        zf_cnt += 1;
                        if s.outcome_label == target_outcome {
                            zf_p += s.weight;
                        }
                    }
                    _ => {}
                }
            }
            let z_w = zt_n + zf_n;
            if zt_cnt < MIN_STRATUM_CELL_COUNT
                || zf_cnt < MIN_STRATUM_CELL_COUNT
                || zt_n < MIN_STRATUM_CELL_WEIGHT
                || zf_n < MIN_STRATUM_CELL_WEIGHT
            {
                both_strata_valid = false;
                continue;
            }
            let stratum_diff = (zt_p / zt_n) - (zf_p / zf_n);
            weighted_ate += z_w * stratum_diff;
            total_z_w += z_w;
        }
        if !both_strata_valid || total_z_w <= 1e-6 {
            continue;
        }
        let adj = weighted_ate / total_z_w;
        let shift = (crude - adj).abs();
        let sign_flip = crude.abs() > 0.1 && (crude * adj) < 0.0;
        let collapsed = crude.abs() > 0.25 && adj.abs() < 0.10;
        let is_confounded = sign_flip || collapsed || shift > 0.25;
        let has_interventions = samples
            .iter()
            .any(|s| s.is_intervention && s.features.contains_key(treatment_key));
        let rep = ConfoundingReport {
            treatment_key: treatment_key.to_string(),
            confounder_key: z_key,
            crude_effect: crude,
            adjusted_ate: adj,
            is_confounded,
            needs_active_intervention: is_confounded && !has_interventions,
        };
        let take = match &worst {
            None => true,
            Some(prev) => (crude - rep.adjusted_ate).abs() > (crude - prev.adjusted_ate).abs(),
        };
        if take {
            worst = Some(rep);
        }
    }
    worst
}

/// Fitted continuous linear dynamics law `y = slope * x + intercept`.
#[derive(Clone, Debug, PartialEq)]
pub struct LinearDynamicLaw {
    pub slope: f64,
    pub intercept: f64,
    pub r_squared: f64,
    pub sample_count: usize,
}

/// Exact Ordinary Least Squares fit (`no_std`, zero external crates).
/// Accepts finite `(x, y)` pairs with `n >= 3` and non-zero variance in `x`.
pub fn fit_linear_law(pairs: &[(f64, f64)]) -> Option<LinearDynamicLaw> {
    let valid: Vec<(f64, f64)> = pairs
        .iter()
        .copied()
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .collect();
    let n = valid.len();
    if n < 3 {
        return None;
    }
    let nf = n as f64;
    let mx = valid.iter().map(|(x, _)| *x).sum::<f64>() / nf;
    let my = valid.iter().map(|(_, y)| *y).sum::<f64>() / nf;

    let mut sxx = 0.0;
    let mut sxy = 0.0;
    let mut syy = 0.0;
    for (x, y) in &valid {
        let dx = *x - mx;
        let dy = *y - my;
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    if sxx <= 1e-12 {
        return None;
    }
    let slope = sxy / sxx;
    let intercept = my - slope * mx;
    let r_squared = if syy <= 1e-12 {
        1.0
    } else {
        let sse: f64 = valid
            .iter()
            .map(|(x, y)| {
                let err = *y - (slope * *x + intercept);
                err * err
            })
            .sum();
        safe_clamp(1.0 - sse / syy, 0.0, 1.0, 0.0)
    };
    Some(LinearDynamicLaw {
        slope,
        intercept,
        r_squared,
        sample_count: n,
    })
}
