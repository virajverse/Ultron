//! Cold-start bootstrap and minimal innate structural priors (`docs/01 §3.6`).
//!
//! At Day 0 (zero experience, zero Episodic Memory), the Brain contains ZERO
//! hardcoded domain beliefs, maps, object labels, or task scripts.
//! It carries strictly four invariant priors.

/// The four invariant Day-0 structural priors (`docs/01 §3.6`).
#[derive(Clone, Debug, PartialEq)]
pub struct InnatePriors {
    /// Prior 1: Unobserved reality defaults strictly to `UNKNOWN` (never coerced to 0/true).
    pub epistemic_honesty_baseline: bool,
    /// Prior 2: Immutable Tier-1 constitutional constraints active before any learning.
    pub tier_one_safety_and_integrity_locked: bool,
    /// Prior 3: Readiness to ingest CapabilityAdvertisement and ObservationEnvelope packets.
    pub boundary_discovery_ready: bool,
    /// Prior 4: Positive attentional pull toward `UNKNOWN` regions & prediction errors.
    pub intrinsic_curiosity_weight: f64,
    /// Minimum normalized reliability below which an unrefreshed belief becomes `Stale`.
    pub staleness_threshold: f64,
    /// Minimum calibrated confidence required for `AutonomousCommit` on reversible actions.
    pub autonomous_commit_confidence_floor: f64,
    /// Maximum drift magnitude permitted per Identity update step without multi-episode proof.
    pub identity_max_single_step_drift: f64,
    /// Minimum independent evidence episodes required to shift core Identity components.
    pub identity_min_evidence_episodes: u32,
    /// Pearl-style epistemic prior weighting passive correlation relative to active `do(x)` (= 1.0).
    pub passive_observation_weight: f64,
    /// Minimum normalized grounding score inside structural Meaning resolution.
    pub min_grounding_score: f64,
    /// Minimum margin between top-1 and top-2 Meaning candidates before asking clarification.
    pub ambiguity_margin: f64,
    /// Low-threshold safety anomaly bypass for Attention.
    pub safety_bypass_threshold: f64,
    /// Bounded conjunctive depth for contrastive causal rule discovery.
    pub max_rule_depth: usize,
}

impl InnatePriors {
    /// Minimal structural configuration at genesis — zero domain knowledge.
    pub const fn genesis() -> Self {
        Self {
            epistemic_honesty_baseline: true,
            tier_one_safety_and_integrity_locked: true,
            boundary_discovery_ready: true,
            intrinsic_curiosity_weight: 0.70,
            staleness_threshold: 0.35,
            autonomous_commit_confidence_floor: 0.75,
            identity_max_single_step_drift: 0.25,
            identity_min_evidence_episodes: 3,
            passive_observation_weight: 0.35,
            min_grounding_score: 0.45,
            ambiguity_margin: 0.12,
            safety_bypass_threshold: 0.25,
            max_rule_depth: 3,
        }
    }
}
