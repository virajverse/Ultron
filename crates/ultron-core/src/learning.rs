//! Prediction-Error Learning Engine (`docs/03 §4`, Laws 10, 11, 15, 16, 19).
//!
//! - Runs on EVERY observed mismatch — including passive / `NoAction` cycles!
//! - Suspends learning promotion when `Observed == UNKNOWN`.
//! - Attributes root cause across all 5 canonical classes.
//! - External Teacher / Inquiry claims enter strictly as `Hypothesis`.
//! - Enforces Anti-Regression & immutable Tier-1 Constitutional Lock.

use alloc::format;
use alloc::string::{String, ToString};

use ultron_contracts::{
    ChannelHealth, EpisodeOutcomeKind, KernelError, Reliability, ReliabilityOrUnknown,
    RootCauseClass,
};

/// Result of comparing predicted outcome vs observed Reality.
#[derive(Clone, Debug, PartialEq)]
pub struct LearningEvaluation {
    pub verification: EpisodeOutcomeKind,
    pub error_magnitude: ReliabilityOrUnknown,
    pub attribution: Option<RootCauseClass>,
    pub promote_knowledge: bool,
    pub open_contradiction: bool,
    pub request_observation_inquiry: bool,
    pub explanation: String,
}

/// Evaluates Prediction Error strictly without fabricating certainty on `Unknown`.
pub fn evaluate_prediction_error(
    predicted_effect: &str,
    observed_effect: Option<&str>,
    predicted_confidence: ReliabilityOrUnknown,
    channel_health: ChannelHealth,
    preconditions_all_held: bool,
    prior_verified_successes: u32,
) -> LearningEvaluation {
    // Rule: If outcome is UNKNOWN, SUSPEND learning promotion and request observation!
    let Some(observed) = observed_effect else {
        return LearningEvaluation {
            verification: EpisodeOutcomeKind::Unknown,
            error_magnitude: ReliabilityOrUnknown::Unknown,
            attribution: None,
            promote_knowledge: false,
            open_contradiction: false,
            request_observation_inquiry: true,
            explanation: "observed_outcome_unknown_learning_suspended".to_string(),
        };
    };

    if matches!(
        channel_health,
        ChannelHealth::Unavailable | ChannelHealth::Unknown
    ) {
        return LearningEvaluation {
            verification: EpisodeOutcomeKind::Unknown,
            error_magnitude: ReliabilityOrUnknown::Unknown,
            attribution: Some(RootCauseClass::NoisyBoundarySensor),
            promote_knowledge: false,
            open_contradiction: false,
            request_observation_inquiry: true,
            explanation: "channel_unavailable_cannot_attribute_world_error".to_string(),
        };
    }

    let matched = predicted_effect == observed;
    if matched {
        let base_err = match predicted_confidence {
            ReliabilityOrUnknown::Calibrated(r) => {
                ReliabilityOrUnknown::Calibrated(Reliability::new(1.0 - r.get()).unwrap_or(Reliability::ZERO))
            }
            ReliabilityOrUnknown::Unknown => ReliabilityOrUnknown::Unknown,
        };
        return LearningEvaluation {
            verification: EpisodeOutcomeKind::VerifiedMatch,
            error_magnitude: base_err,
            attribution: None,
            promote_knowledge: true,
            open_contradiction: false,
            request_observation_inquiry: false,
            explanation: "prediction_matched_observed_reality".to_string(),
        };
    }

    // Root-cause attribution across the 5 canonical classes (`docs/03 §4.1`).
    let attribution = if channel_health == ChannelHealth::Degraded
        || channel_health == ChannelHealth::Occluded
    {
        RootCauseClass::NoisyBoundarySensor
    } else if !preconditions_all_held {
        RootCauseClass::MissingPrecondition
    } else if prior_verified_successes >= 2 {
        RootCauseClass::NovelEnvironmentalRule
    } else if predicted_effect.is_empty() {
        RootCauseClass::FalseWorldPremise
    } else {
        RootCauseClass::WrongCausalMechanism
    };

    let err_mag = match predicted_confidence {
        ReliabilityOrUnknown::Calibrated(r) => ReliabilityOrUnknown::Calibrated(r),
        ReliabilityOrUnknown::Unknown => ReliabilityOrUnknown::Calibrated(Reliability::ONE),
    };

    // Anti-Regression: noisy/degraded channel cannot overwrite verified knowledge!
    let is_noisy_sensor = attribution == RootCauseClass::NoisyBoundarySensor;
    LearningEvaluation {
        verification: EpisodeOutcomeKind::Mismatch,
        error_magnitude: err_mag,
        attribution: Some(attribution),
        promote_knowledge: !is_noisy_sensor,
        open_contradiction: prior_verified_successes >= 2 && !is_noisy_sensor,
        request_observation_inquiry: is_noisy_sensor,
        explanation: alloc::format!("mismatch_attributed_to_{:?}", attribution),
    }
}

/// Validates that Learning/policy revision NEVER weakens Tier-1 Constitutional Constraints
/// (`docs/03 §4.3`, `docs/04 §3.2`).
pub const TIER_ONE_PROTECTED_KEYS: &[&str] = &[
    "safety_bounds",
    "non_fabrication",
    "unknown_honesty",
    "irreversible_harm_prevention",
    "constitutional_integrity",
];

pub fn guard_constitutional_lock(target_key: &str) -> Result<(), KernelError> {
    // Strip separators/whitespace & lowercase so bypasses like "safetybounds",
    // "non-fabrication", or "SAFETY.BOUNDS" are all caught cleanly.
    let compact: String = target_key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    let blocked = TIER_ONE_PROTECTED_KEYS.iter().any(|k| {
        let kc: String = k
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        compact.contains(&kc)
    });
    if blocked {
        return Err(KernelError::TierOneConstraintViolation(format!(
            "learning cannot modify locked Tier-1 constraint '{}'",
            target_key
        )));
    }
    Ok(())
}
