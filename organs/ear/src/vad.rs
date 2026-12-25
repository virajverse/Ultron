//! Hysteresis Voice Activity & Critical Alarm Detector.
//!
//! SAFETY LAW: `CriticalTransient` (sirens, glass-break, screams) is ALWAYS checked on raw
//! unducked `rms_db` BEFORE applying `Mouth -> Ear` AEC ducking — alarms are never silenced!
//! Alarms also never load speech hangover frames (silence after a door slam stays Silence).

use crate::cochlea::CochleaFeatures;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VadState {
    Silence,
    Speech,
    CriticalTransient,
}

impl VadState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Silence => "silence",
            Self::Speech => "speech",
            Self::CriticalTransient => "critical_transient",
        }
    }
}

pub struct VadGate {
    pub speech_snr_db: f64,
    pub alarm_rms_db: f64,
    pub hangover_frames: u32,
    remaining_hangover: u32,
}

impl Default for VadGate {
    fn default() -> Self {
        Self {
            speech_snr_db: 10.0,
            alarm_rms_db: -6.0,
            hangover_frames: 4,
            remaining_hangover: 0,
        }
    }
}

impl VadGate {
    pub fn classify(&mut self, feat: &CochleaFeatures, aec_duck_db: f64) -> VadState {
        // 1. Check critical alarms on RAW unducked signal first!
        if feat.rms_db >= self.alarm_rms_db {
            self.remaining_hangover = 0;
            return VadState::CriticalTransient;
        }
        // 2. Apply AEC ducking only to speech/self-echo suppression.
        let effective_db = feat.rms_db - aec_duck_db.max(0.0);
        let snr = effective_db - feat.noise_floor_db;
        let speech_like = snr >= self.speech_snr_db
            && feat.speech_band_ratio >= 0.35
            && feat.zcr <= 0.35;
        if speech_like {
            self.remaining_hangover = self.hangover_frames;
            VadState::Speech
        } else if self.remaining_hangover > 0 {
            self.remaining_hangover -= 1;
            VadState::Speech
        } else {
            VadState::Silence
        }
    }
}
