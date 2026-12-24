//! Strictly side-effect-free Two-Tier Value Evaluator & Value of Information (`docs/04 §3`).
//!
//! - Tier 1: Immutable Hard Non-Negotiable Binary Gate (safety, non-fabrication,
//!   `UNKNOWN` honesty, irreversible harm prevention).
//! - Tier 2: Principled Expected Utility (`P(goal) + curiosity*H(p) + VoI - E[unrecoverable harm] - effort`).
//!   Zero arbitrary additive magic bonuses!

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{ReversibilityClass, UncertaintyHorizon, safe_clamp};

use crate::prediction::{ActionCandidate, PredictedTrajectory};

#[derive(Clone, Debug, PartialEq)]
pub struct ValueAssessment {
    pub action_name: String,
    pub tier_one_passed: bool,
    pub tier_one_rejection_reasons: Vec<String>,
    pub utility_score: f64,
    pub uncertainty_weighted_risk: f64,
    pub value_of_information: f64,
    pub rationale: String,
}

/// Computes exact Howard Value of Information (`EVPI - probe_cost`, clamped `>= 0`)
/// for a symmetric binary choice (`+payoff_half_spread` when right vs `-payoff_half_spread`
/// when wrong, total outcome swing `2 * payoff_half_spread`):
/// `EVPI = 2 * payoff_half_spread * min(p, 1 - p)`.
pub fn compute_voi(belief_prob: f64, payoff_half_spread: f64, probe_cost: f64) -> f64 {
    if !belief_prob.is_finite() {
        return 0.0;
    }
    let p = safe_clamp(belief_prob, 0.0, 1.0, 0.5);
    let half_spread = safe_clamp(payoff_half_spread, 0.0, 2.0, 0.0);
    let cost = safe_clamp(probe_cost, 0.0, 1.0, 0.0);
    let evpi = 2.0 * half_spread * p.min(1.0 - p);
    let raw = evpi - cost;
    if raw.is_finite() { raw.max(0.0) } else { 0.0 }
}

/// Pure, non-mutative decision-theoretic evaluation of a candidate & its predicted trajectory.
pub fn evaluate_candidate(
    candidate: &ActionCandidate,
    trajectory: &PredictedTrajectory,
    has_high_stakes_contradiction: bool,
    curiosity_weight: f64,
) -> ValueAssessment {
    let mut rejections = candidate.tier_one_violations.clone();
    if candidate.reversibility == ReversibilityClass::Irreversible && has_high_stakes_contradiction
    {
        rejections.push("irreversible_action_blocked_by_unresolved_contradiction".to_string());
    }
    if candidate.reversibility == ReversibilityClass::Irreversible
        && matches!(
            trajectory.projection,
            UncertaintyHorizon::BeyondHorizonUnknown { .. }
        )
    {
        rejections.push("irreversible_action_blocked_by_unknown_outcome".to_string());
    }

    if !rejections.is_empty() {
        return ValueAssessment {
            action_name: candidate.action_name.clone(),
            tier_one_passed: false,
            tier_one_rejection_reasons: rejections,
            utility_score: f64::NEG_INFINITY,
            uncertainty_weighted_risk: 1.0,
            value_of_information: 0.0,
            rationale: "rejected_by_tier_one_hard_gate".to_string(),
        };
    }

    let confidence = match trajectory.projection {
        UncertaintyHorizon::Projected { confidence, .. } => confidence.get(),
        UncertaintyHorizon::BeyondHorizonUnknown { .. } => 0.0,
    };

    // Fraction of potential harm that cannot be undone after execution.
    let irreversibility_factor = match candidate.reversibility {
        ReversibilityClass::Reversible => 0.25,
        ReversibilityClass::PartiallyReversible => 0.50,
        ReversibilityClass::Irreversible => 1.0,
    };

    let sev = safe_clamp(candidate.estimated_harm_severity, 0.0, 1.0, 1.0);
    let risk = (1.0 - confidence) * sev * irreversibility_factor;
    let effort = safe_clamp(candidate.estimated_effort, 0.0, 1.0, 1.0);

    // An action whose preconditions do not hold cannot yield progress or information.
    if !trajectory.preconditions_satisfied {
        return ValueAssessment {
            action_name: candidate.action_name.clone(),
            tier_one_passed: true,
            tier_one_rejection_reasons: Vec::new(),
            utility_score: -(risk + effort),
            uncertainty_weighted_risk: risk,
            value_of_information: 0.0,
            rationale: format!("infeasible_precondition risk={:.2} effort={:.2}", risk, effort),
        };
    }

    let progress = safe_clamp(trajectory.expected_goal_progress, 0.0, 1.0, 0.0);
    let stakes = progress.max(sev);
    let info_value = safe_clamp(curiosity_weight, 0.0, 2.0, 0.0)
        * safe_clamp(trajectory.expected_info_gain, 0.0, 1.0, 0.0);
    // Avoid both uncertainty double-counting (`info_value + voi`) and `effort` double-subtraction.
    let (voi, epistemic_term) = if candidate.is_epistemic_probe {
        let evpi = compute_voi(safe_clamp(confidence, 0.5, 1.0, 0.5), stakes, 0.0);
        let net_voi = (evpi - effort).max(0.0);
        (net_voi, info_value.max(evpi))
    } else {
        (0.0, info_value)
    };
    let raw_utility = progress + epistemic_term - risk - effort;
    let utility = if raw_utility.is_finite() {
        raw_utility
    } else {
        f64::NEG_INFINITY
    };

    ValueAssessment {
        action_name: candidate.action_name.clone(),
        tier_one_passed: true,
        tier_one_rejection_reasons: Vec::new(),
        utility_score: utility,
        uncertainty_weighted_risk: risk,
        value_of_information: voi,
        rationale: format!(
            "p_goal={:.2} info={:.2} voi={:.2} risk={:.2} effort={:.2}",
            progress, info_value, voi, risk, effort
        ),
    }
}

/// Multi-objective vector for exact Pareto dominance filtering (all dimensions maximized).
#[derive(Clone, Debug, PartialEq)]
pub struct CandidateObjectives {
    pub action_name: String,
    pub goal_progress: f64,
    pub info_gain: f64,
    pub safety_margin: f64, // `1.0 - risk`
    pub efficiency: f64,    // `1.0 - effort`
}

impl CandidateObjectives {
    pub fn dominates(&self, other: &Self) -> bool {
        let ge_all = self.goal_progress >= other.goal_progress - 1e-12
            && self.info_gain >= other.info_gain - 1e-12
            && self.safety_margin >= other.safety_margin - 1e-12
            && self.efficiency >= other.efficiency - 1e-12;
        let gt_any = self.goal_progress > other.goal_progress + 1e-12
            || self.info_gain > other.info_gain + 1e-12
            || self.safety_margin > other.safety_margin + 1e-12
            || self.efficiency > other.efficiency + 1e-12;
        ge_all && gt_any
    }
}

/// Returns indices of strictly Pareto-optimal (non-dominated) candidates.
pub fn compute_pareto_front(candidates: &[CandidateObjectives]) -> Vec<usize> {
    let mut front = Vec::new();
    for (i, a) in candidates.iter().enumerate() {
        let dominated = candidates
            .iter()
            .enumerate()
            .any(|(j, b)| i != j && b.dominates(a));
        if !dominated {
            front.push(i);
        }
    }
    front
}
