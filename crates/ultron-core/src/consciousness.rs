//! Emergent Affect & Conscious Awareness (`docs/02 §2`, `docs/04 §5.4`, Law 6).
//!
//! Present-only, attention-gated, non-storage view unifying current experience while
//! `Self` remains invariant across operational shifts.
//! `AffectModulation` emerges purely from error load, uncertainty pressure, and goal stakes
//! (zero fake biological hormones or drama!).

use alloc::string::String;
use alloc::vec::Vec;

use ultron_contracts::{MonotonicTick, SelfId, safe_clamp};

use crate::mind::CognitiveRef;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AwarenessMode {
    ActiveInteractive,
    FocusedDeliberation,
    BackgroundMaintenance,
    SafeHold,
}

/// Emergent operational modulation (`docs/04 §5.4`) derived from cognitive pressures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AffectModulation {
    /// Higher when error load or high-stakes contradiction is active -> favors safe probes/holds.
    pub caution_bias: f64,
    /// Higher when uncertainty/curiosity dominates low-risk context -> favors epistemic probes.
    pub exploration_drive: f64,
    /// Overall processing alertness derived from urgency + mismatch magnitude.
    pub arousal: f64,
}

impl AffectModulation {
    /// Probabilistic noisy-OR composition of error load, urgency, and contradiction pressure.
    /// Zero arbitrary linear magic weights — strictly bounded in `[0, 1]`.
    pub fn emerge(error_load: f64, urgency: f64, has_open_contradiction: bool) -> Self {
        let e = safe_clamp(error_load, 0.0, 1.0, 0.0);
        let u = safe_clamp(urgency, 0.0, 1.0, 0.0);
        let base_pressure = 1.0 - (1.0 - e) * (1.0 - u);
        let caution_bias = if has_open_contradiction {
            1.0
        } else {
            base_pressure
        };
        let exploration_drive = safe_clamp(e * (1.0 - u), 0.0, 1.0, 0.0);
        let arousal = if has_open_contradiction {
            1.0
        } else {
            base_pressure
        };
        Self {
            caution_bias,
            exploration_drive,
            arousal,
        }
    }
}

/// Snapshot of what is presently accessible to the Mind.
#[derive(Clone, Debug, PartialEq)]
pub struct ConsciousState {
    pub self_id: SelfId,
    pub tick: MonotonicTick,
    pub mode: AwarenessMode,
    pub accessible_refs: Vec<CognitiveRef>,
    pub active_error_load: f64,
    pub urgency_level: f64,
    pub affect: AffectModulation,
    pub background_items_deferred: usize,
    pub note: String,
}

impl ConsciousState {
    #[allow(clippy::too_many_arguments)]
    pub fn synthesize(
        self_id: SelfId,
        tick: MonotonicTick,
        mode: AwarenessMode,
        accessible_refs: Vec<CognitiveRef>,
        active_error_load: f64,
        urgency_level: f64,
        background_items_deferred: usize,
        note: String,
    ) -> Self {
        let err = safe_clamp(active_error_load, 0.0, 1.0, 0.0);
        let urg = safe_clamp(urgency_level, 0.0, 1.0, 0.0);
        let affect = AffectModulation::emerge(err, urg, mode == AwarenessMode::SafeHold);
        Self {
            self_id,
            tick,
            mode,
            accessible_refs,
            active_error_load: err,
            urgency_level: urg,
            affect,
            background_items_deferred,
            note,
        }
    }
}
