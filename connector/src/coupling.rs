//! Intra-Body Cross-Organ Coupling Matrix (`docs/07 §4.5`).
//! Co-mounted organs exchange lightweight hardware reflexes locally with zero Brain round-trip.

use crate::negotiation::ThermalTier;
use crate::registry::SenseContext;

#[derive(Clone, Debug, PartialEq)]
pub struct IntraBodySignals {
    pub mouth_speaking: bool,
    pub high_motion_imu: bool,
    pub thermal_tier: ThermalTier,
    pub battery_pct: Option<f64>,
    pub context: SenseContext,
}

impl Default for IntraBodySignals {
    fn default() -> Self {
        Self {
            mouth_speaking: false,
            high_motion_imu: false,
            thermal_tier: ThermalTier::Normal,
            battery_pct: None,
            context: SenseContext::Office,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CouplingDirectives {
    /// Mic enables Acoustic Echo Cancellation / barge-in ducking while Mouth speaks.
    pub mic_aec_active: bool,
    pub mic_duck_threshold_db: f64,
    /// Camera raises shutter speed & blur threshold during IMU/GPS high motion.
    pub camera_fast_shutter_hint: bool,
    pub camera_blur_health_threshold: f64,
    /// Eye teachers & neural TTS throttle under Warm/Hot/Critical or low battery.
    pub throttle_heavy_teachers: bool,
    pub tts_use_lightweight_voice: bool,
    /// Payment/bedroom contexts immediately mask screen/OCR locally.
    pub mask_screen_and_ocr: bool,
}

pub fn evaluate_coupling(sig: &IntraBodySignals) -> CouplingDirectives {
    let low_battery = sig.battery_pct.is_some_and(|p| p < 20.0);
    let thermal_pressure = sig.thermal_tier >= ThermalTier::Hot;
    CouplingDirectives {
        mic_aec_active: sig.mouth_speaking,
        mic_duck_threshold_db: if sig.mouth_speaking { 12.0 } else { 0.0 },
        camera_fast_shutter_hint: sig.high_motion_imu,
        camera_blur_health_threshold: if sig.high_motion_imu { 0.45 } else { 0.2 },
        throttle_heavy_teachers: sig.thermal_tier >= ThermalTier::Warm || low_battery,
        tts_use_lightweight_voice: thermal_pressure || low_battery,
        mask_screen_and_ocr: sig.context.is_privacy_sensitive(),
    }
}
