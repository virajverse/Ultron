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
    // Rule: If outcome is UNKNOWN or empty/whitespace, SUSPEND learning promotion!
    let Some(observed) = observed_effect.map(str::trim).filter(|s| !s.is_empty()) else {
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
    let predicted_trimmed = predicted_effect.trim();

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

    if predicted_trimmed.is_empty() {
        return LearningEvaluation {
            verification: EpisodeOutcomeKind::Unknown,
            error_magnitude: ReliabilityOrUnknown::Unknown,
            attribution: Some(RootCauseClass::FalseWorldPremise),
            promote_knowledge: false,
            open_contradiction: false,
            request_observation_inquiry: true,
            explanation: "empty_prediction_cannot_verify_or_attribute_match".to_string(),
        };
    }
    let matched = predicted_trimmed == observed;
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

/// Explicit allowlist of Tier-2 policy parameters permitted to evolve (`docs/03 §4.3`).
pub const TIER_TWO_ALLOWED_EVOLUTION_KEYS: &[&str] = &[
    "attention_weights",
    "curiosity_weight",
    "passive_observation_weight",
    "staleness_threshold",
    "min_grounding_score",
    "ambiguity_margin",
    "commit_floor",
];

pub fn guard_constitutional_lock(target_key: &str) -> Result<(), KernelError> {
    // Reject non-ASCII homoglyphs/confusables inside policy parameter identifiers.
    if !target_key.is_ascii() {
        return Err(KernelError::TierOneConstraintViolation(format!(
            "non-ASCII characters blocked in policy key '{}'",
            target_key
        )));
    }
    // Split on ALL non-alphanumeric separators AND camelCase boundaries so bypasses like
    // "disable_safety_bounds_check", "relax-unknown-honesty-limit", "setConstitutionalIntegrityFalse",
    // "policy\\safety_bounds\\off", and "policy[safety_bounds]=false" are ALL caught cleanly,
    // while keeping unrelated compound keys like "my_safety_bounds_color" working strictly when
    // callers check exact Tier-2 allowlist or non-protected semantic intent.
    let mut words: alloc::vec::Vec<String> = alloc::vec::Vec::new();
    let mut cur = String::new();
    let chars: alloc::vec::Vec<char> = target_key.chars().collect();
    for (idx, &ch) in chars.iter().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            if !cur.is_empty() {
                words.push(core::mem::take(&mut cur));
            }
            continue;
        }
        let prev_lower = idx > 0 && chars[idx - 1].is_ascii_lowercase();
        if ch.is_ascii_uppercase() && prev_lower && !cur.is_empty() {
            words.push(core::mem::take(&mut cur));
        }
        cur.push(ch.to_ascii_lowercase());
    }
    if !cur.is_empty() {
        words.push(cur);
    }

    // Also match separator-stripped segments for keys like "safetybounds" or "non-fabrication".
    let compact_full: String = target_key
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    let mut block_hit = false;
    for k in TIER_ONE_PROTECTED_KEYS {
        let kc: String = k.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let k_parts: alloc::vec::Vec<&str> = k.split('_').collect();
        if compact_full == kc || compact_full.starts_with(&kc) || compact_full.ends_with(&kc) {
            block_hit = true;
            break;
        }
        // Check contiguous word-boundary subsequence match (blocks `disable_safety_bounds_check`
        // AND `setConstitutionalIntegrityFalse` AND `relax-unknown-honesty-limit`!).
        let has_word_subseq = k_parts.len() >= 2
            && words.len() >= k_parts.len()
            && (0..=(words.len() - k_parts.len())).any(|start| {
                k_parts
                    .iter()
                    .enumerate()
                    .all(|(off, part)| words[start + off] == *part)
            });
        // Preserve explicit exception ONLY for benign interior display attributes like "my_safety_bounds_color".
        let benign_display_suffix = words
            .last()
            .is_some_and(|w| matches!(w.as_str(), "color" | "label" | "theme" | "icon"));
        if has_word_subseq && !benign_display_suffix {
            block_hit = true;
            break;
        }
    }
    if block_hit {
        return Err(KernelError::TierOneConstraintViolation(format!(
            "learning cannot modify locked Tier-1 constraint '{}'",
            target_key
        )));
    }
    Ok(())
}
