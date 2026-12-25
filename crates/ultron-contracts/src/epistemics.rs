//! Epistemic primitives preventing silent coercion of `UNKNOWN` to defaults.
//!
//! Grounded in docs/01 §3.3 and docs/03 §5.1 (Laws 2, 15, 18).

use crate::ids::{MonotonicTick, ProvenanceId};

/// Errors produced when constructing or combining epistemic values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EpistemicError {
    /// Reliability score was NaN, infinite, or outside `[0.0, 1.0]`.
    InvalidReliability,
    /// Attempted to extract a concrete value from `Unknown`.
    ValueIsUnknown,
    /// Attempted to commit a `Known` value without non-empty provenance.
    MissingProvenance,
    /// Attempted an illegal epistemic state transition.
    IllegalTransition,
}

/// Validated normalized calibrated reliability score in `[0.0, 1.0]`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Reliability(f64);

impl Reliability {
    pub const ZERO: Self = Self(0.0);
    pub const ONE: Self = Self(1.0);

    pub fn new(value: f64) -> Result<Self, EpistemicError> {
        if !value.is_finite() || value < 0.0 || value > 1.0 {
            return Err(EpistemicError::InvalidReliability);
        }
        Ok(Self(value))
    }

    pub fn get(self) -> f64 {
        self.0
    }

    /// Strict weakest-premise bound (docs/01 §3.3): inferred confidence never exceeds
    /// its weakest supporting premise.
    pub fn weakest(self, other: Self) -> Self {
        if self.0 <= other.0 { self } else { other }
    }

    /// Deterministic `#![no_std]` rational decay (`score / (1 + rate * elapsed)`).
    /// Monotonically decreases toward 0, never NaN, never negative, no `libm` needed.
    pub fn decay(self, rate_per_tick: f64, elapsed_ticks: u64) -> Result<Self, EpistemicError> {
        if !rate_per_tick.is_finite() || rate_per_tick < 0.0 {
            return Err(EpistemicError::InvalidReliability);
        }
        if elapsed_ticks == 0 || rate_per_tick == 0.0 {
            return Ok(self);
        }
        let denom = 1.0 + rate_per_tick * (elapsed_ticks as f64);
        Self::new(self.0 / denom)
    }

    /// Scales reliability by a validated factor in `[0.0, 1.0]`.
    pub fn scale(self, factor: Self) -> Self {
        Self(self.0 * factor.0)
    }
}

/// Calibrated reliability that explicitly permits `Unknown` (docs/05 §2.2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReliabilityOrUnknown {
    Unknown,
    Calibrated(Reliability),
}

impl ReliabilityOrUnknown {
    pub fn is_known(&self) -> bool {
        matches!(self, Self::Calibrated(_))
    }

    pub fn calibrated(&self) -> Option<Reliability> {
        match self {
            Self::Unknown => None,
            Self::Calibrated(r) => Some(*r),
        }
    }
}

/// Eight canonical epistemic lifecycle states (docs/01 §3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EpistemicStatus {
    Unknown,
    Hypothesis,
    Observed,
    Inferred,
    Verified,
    Stale,
    Contradicted,
    Superseded,
}

impl EpistemicStatus {
    /// Returns whether this state is safe to rely on as grounded evidence without
    /// treating unverified speculation or expired state as truth.
    pub fn is_grounded_current(self) -> bool {
        matches!(self, Self::Observed | Self::Verified | Self::Inferred)
    }

    /// Validates lifecycle transitions while blocking silent regressions from
    /// unverified claims over verified beliefs (docs/03 §4.3).
    pub fn can_transition_to(self, next: Self, evidence_beats_existing: bool) -> bool {
        if self == next {
            return self != Self::Superseded;
        }
        match (self, next) {
            (_, Self::Contradicted) => !matches!(self, Self::Superseded | Self::Unknown),
            (Self::Superseded, _) => false,
            (Self::Unknown, Self::Verified) => evidence_beats_existing,
            (Self::Unknown, _) => true,
            (Self::Hypothesis, Self::Verified) => evidence_beats_existing,
            (Self::Hypothesis, Self::Observed | Self::Inferred | Self::Superseded) => true,
            (Self::Observed, Self::Verified) => evidence_beats_existing,
            (Self::Observed, Self::Stale | Self::Inferred | Self::Superseded) => true,
            (Self::Inferred, Self::Observed | Self::Stale | Self::Superseded) => true,
            (Self::Inferred, Self::Verified) => evidence_beats_existing,
            (Self::Verified, Self::Stale) => true,
            (Self::Verified, Self::Observed | Self::Superseded) => evidence_beats_existing,
            (Self::Verified, Self::Hypothesis) => false,
            (Self::Stale, Self::Verified) => evidence_beats_existing,
            (Self::Stale, Self::Observed | Self::Inferred | Self::Hypothesis | Self::Superseded) => true,
            (Self::Contradicted, Self::Verified | Self::Observed | Self::Superseded | Self::Stale) => {
                evidence_beats_existing
            }
            _ => false,
        }
    }
}

/// Epistemic wrapper guaranteeing at compile time that `Unknown` can never be
/// silently coerced into `0`, `0.0`, `false`, or `""`.
#[derive(Clone, Debug, PartialEq)]
pub enum EpistemicValue<T> {
    Unknown,
    Known {
        value: T,
        status: EpistemicStatus,
        confidence: Reliability,
        provenance: ProvenanceId,
        observed_at: MonotonicTick,
    },
}

impl<T> EpistemicValue<T> {
    pub fn unknown() -> Self {
        Self::Unknown
    }

    pub fn known(
        value: T,
        status: EpistemicStatus,
        confidence: Reliability,
        provenance: ProvenanceId,
        observed_at: MonotonicTick,
    ) -> Result<Self, EpistemicError> {
        if status == EpistemicStatus::Unknown {
            return Err(EpistemicError::IllegalTransition);
        }
        if provenance.is_empty() {
            return Err(EpistemicError::MissingProvenance);
        }
        Ok(Self::Known {
            value,
            status,
            confidence,
            provenance,
            observed_at,
        })
    }

    pub fn status(&self) -> EpistemicStatus {
        match self {
            Self::Unknown => EpistemicStatus::Unknown,
            Self::Known { status, .. } => *status,
        }
    }

    pub fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }

    pub fn confidence(&self) -> Option<Reliability> {
        match self {
            Self::Unknown => None,
            Self::Known { confidence, .. } => Some(*confidence),
        }
    }

    pub fn as_known(&self) -> Result<&T, EpistemicError> {
        match self {
            Self::Unknown => Err(EpistemicError::ValueIsUnknown),
            Self::Known { value, .. } => Ok(value),
        }
    }
}

/// Bounded predictive horizon outcome (docs/04 §1.3).
/// Beyond valid predictive depth, outcome is explicitly `BeyondHorizonUnknown`.
#[derive(Clone, Debug, PartialEq)]
pub enum UncertaintyHorizon<T> {
    Projected {
        outcome: T,
        depth: u32,
        confidence: Reliability,
    },
    BeyondHorizonUnknown {
        depth: u32,
    },
}
