//! `ultron-organ-ear` — Transduction-only auditory organ.
//! Enforces `ConsentMatrix` BEFORE publishing raw PCM to the media ring, wires real stereo
//! ITD azimuth localization, preserves raw alarms during AEC ducking, and emits flat features.

#![forbid(unsafe_code)]

pub mod cochlea;
pub mod fft;
pub mod local_ml_sidecar;
pub mod spatial;
pub mod stt;
pub mod vad;

use ultron_connector::consent::{CapabilityKey, PrivacyCheck};
use ultron_connector::coupling::IntraBodySignals;
use ultron_connector::json::{json_escape, json_num};
use ultron_connector::registry::TriggerWhy;
use ultron_connector::wire::{MsgType, now_unix_ns};
use ultron_organ_common::OrganBridgeLink;

use crate::cochlea::{CochleaFeatures, CochleaProcessor};
use crate::spatial::estimate_stereo_azimuth_rad;
use crate::vad::{VadGate, VadState};

pub struct EarOrgan {
    pub cochlea: CochleaProcessor,
    pub vad: VadGate,
    pub link: OrganBridgeLink,
    pub channel_name: String,
    pub mic_spacing_m: Option<f64>,
    pub last_shm_error: Option<String>,
}

impl EarOrgan {
    pub fn new(
        link: OrganBridgeLink,
        channel_name: impl Into<String>,
        sample_rate_hz: u32,
        fft_size: usize,
        mic_spacing_m: Option<f64>,
    ) -> Result<Self, String> {
        Ok(Self {
            cochlea: CochleaProcessor::new(sample_rate_hz, fft_size)?,
            vad: VadGate::default(),
            link,
            channel_name: channel_name.into(),
            mic_spacing_m,
            last_shm_error: None,
        })
    }

    /// Mono PCM chunk entry point (`azimuth_rad` stays honest `null`).
    pub fn process_pcm_chunk(
        &mut self,
        pcm_i16_le: &[u8],
        intra: &IntraBodySignals,
    ) -> Result<(Option<CochleaFeatures>, VadState, String), String> {
        self.process_internal(pcm_i16_le, None, intra, None)
    }

    /// Mono PCM chunk entry point with live foreground window title for privacy masking (`AUD-C03`).
    pub fn process_pcm_chunk_with_title(
        &mut self,
        pcm_i16_le: &[u8],
        intra: &IntraBodySignals,
        active_window_title: Option<&str>,
    ) -> Result<(Option<CochleaFeatures>, VadState, String), String> {
        self.process_internal(pcm_i16_le, None, intra, active_window_title)
    }

    /// Stereo PCM chunk entry point (interleaved `[L, R, L, R, ...]` little-endian `i16`).
    /// Computes real energy-normalized ITD azimuth when `mic_spacing_m` is calibrated.
    pub fn process_stereo_pcm_chunk(
        &mut self,
        interleaved_i16_le: &[u8],
        intra: &IntraBodySignals,
    ) -> Result<(Option<CochleaFeatures>, VadState, Option<f64>, String), String> {
        if interleaved_i16_le.len() % 4 != 0 {
            return Err("interleaved stereo PCM i16 must be multiple of 4 bytes".to_string());
        }
        let frames = interleaved_i16_le.len() / 4;
        let mut left = Vec::with_capacity(frames);
        let mut right = Vec::with_capacity(frames);
        let mut mono_bytes = Vec::with_capacity(frames * 2);
        for c in interleaved_i16_le.chunks_exact(4) {
            let l = i16::from_le_bytes([c[0], c[1]]);
            let r = i16::from_le_bytes([c[2], c[3]]);
            left.push(l as f64 / 32768.0);
            right.push(r as f64 / 32768.0);
            let m = ((l as i32 + r as i32) / 2) as i16;
            mono_bytes.extend_from_slice(&m.to_le_bytes());
        }
        let az = estimate_stereo_azimuth_rad(
            &left,
            &right,
            self.cochlea.sample_rate_hz,
            self.mic_spacing_m,
        );
        let (feat, vad_state, obs) = self.process_internal(&mono_bytes, az, intra, None)?;
        Ok((feat, vad_state, az, obs))
    }

    fn process_internal(
        &mut self,
        mono_pcm_le: &[u8],
        azimuth_rad: Option<f64>,
        intra: &IntraBodySignals,
        active_window_title: Option<&str>,
    ) -> Result<(Option<CochleaFeatures>, VadState, String), String> {
        let ts = now_unix_ns();
        self.last_shm_error = None;

        // 1. Consent gate FIRST using live `intra.context` + `mask_screen_and_ocr`!
        let coup = self.link.coupling_now(intra);
        if coup.mask_screen_and_ocr {
            let obs = self.link.build_absent_observation(
                "audio_field",
                &self.channel_name,
                CapabilityKey::MicAmbient,
                "Occluded",
                "privacy_masked",
                "wasapi_pcm",
                ts,
                false,
            );
            return Ok((None, VadState::Silence, obs));
        }
        match self.link.check_capture_consent_in_context(
            CapabilityKey::MicAmbient,
            intra.context,
            active_window_title,
        ) {
            PrivacyCheck::Permitted => {}
            PrivacyCheck::Masked {
                channel_health,
                reason,
            } => {
                let obs = self.link.build_absent_observation(
                    "audio_field",
                    &self.channel_name,
                    CapabilityKey::MicAmbient,
                    channel_health,
                    reason,
                    "wasapi_pcm",
                    ts,
                    false,
                );
                return Ok((None, VadState::Silence, obs));
            }
            PrivacyCheck::Denied { reason } => {
                let obs = self.link.build_absent_observation(
                    "audio_field",
                    &self.channel_name,
                    CapabilityKey::MicAmbient,
                    "Unavailable",
                    reason,
                    "wasapi_pcm",
                    ts,
                    false,
                );
                return Ok((None, VadState::Silence, obs));
            }
        }

        // 2. Permitted -> Cochlea DSP + VAD + media ring (surface errors honestly).
        let feat = self.cochlea.analyze_pcm_i16_le(mono_pcm_le)?;
        let vad_state = self.vad.classify(&feat, coup.mic_duck_threshold_db);

        if let Err(e) = self.link.publish_raw_media(
            CapabilityKey::MicAmbient,
            intra.context,
            None,
            MsgType::PcmAudio,
            2,
            ts,
            mono_pcm_le,
        ) {
            self.last_shm_error = Some(e);
        }

        let is_crit = vad_state == VadState::CriticalTransient;
        let why = if is_crit {
            TriggerWhy::SafetyReflex
        } else if vad_state == VadState::Speech {
            TriggerWhy::MotionSalience // No wake-word model wired yet — do not claim WakeWord!
        } else {
            TriggerWhy::PeriodicDiff
        };
        let mel_mean = feat.mel_log_bands.iter().sum::<f64>() / feat.mel_log_bands.len().max(1) as f64;
        let az_json = azimuth_rad.map(json_num).unwrap_or_else(|| "null".to_string());
        let features = format!(
            "{{\"vad_state\":{},\"rms_db\":{},\"noise_floor_db\":{},\"zcr\":{},\"mel_energy_mean\":{},\"centroid_hz\":{},\"dominant_freq_hz\":{},\"speech_band_ratio\":{},\"spectral_flatness\":{},\"clip_count\":{},\"ducking_active\":{},\"ambient_bucket\":{},\"azimuth_rad\":{},\"elevation_rad\":null}}",
            json_escape(vad_state.as_str()),
            json_num(feat.rms_db),
            json_num(feat.noise_floor_db),
            json_num(feat.zcr),
            json_num(mel_mean),
            json_num(feat.spectral_centroid_hz),
            json_num(feat.dominant_freq_hz),
            json_num(feat.speech_band_ratio),
            json_num(feat.spectral_flatness),
            feat.clip_count,
            coup.mic_aec_active,
            json_escape(feat.ambient_bucket),
            az_json,
        );
        let obs = self.link.build_observation(
            "audio_field",
            &self.channel_name,
            CapabilityKey::MicAmbient,
            None,
            ts,
            None,
            why,
            "wasapi_pcm",
            features,
            is_crit,
        )?;
        Ok((Some(feat), vad_state, obs))
    }

    /// Formats a fallible `TranscriptHypothesis` for `POST /language/inbound` (strictly `is_external_claim: true`,
    /// enforcing live `MicStt` consent and privacy masking BEFORE emitting any transcript text!).
    pub fn build_language_inbound_json(
        &self,
        hyp: &crate::stt::TranscriptHypothesis,
        intra: &IntraBodySignals,
    ) -> Result<String, String> {
        self.build_language_inbound_json_with_title(hyp, intra, None)
    }

    pub fn build_language_inbound_json_with_title(
        &self,
        hyp: &crate::stt::TranscriptHypothesis,
        intra: &IntraBodySignals,
        active_window_title: Option<&str>,
    ) -> Result<String, String> {
        let coup = self.link.coupling_now(intra);
        if coup.mask_screen_and_ocr {
            return Err("transcript blocked by privacy_masked context".to_string());
        }
        // Check BOTH MicAmbient AND MicStt (`AUD-H19`) with live window title!
        for cap in [CapabilityKey::MicAmbient, CapabilityKey::MicStt] {
            match self
                .link
                .check_capture_consent_in_context(cap, intra.context, active_window_title)
            {
                PrivacyCheck::Permitted => {}
                PrivacyCheck::Masked { reason, .. } | PrivacyCheck::Denied { reason } => {
                    return Err(format!("transcript blocked by consent/privacy: {}", reason));
                }
            }
        }
        let conf_json = hyp
            .confidence
            .filter(|c| c.is_finite())
            .map(|c| json_num(c.clamp(0.0, 1.0)))
            .unwrap_or_else(|| "null".to_string());
        let src_obs = format!("ear_stt_{}_{}", self.link.identity.body_id, now_unix_ns());
        Ok(format!(
            "{{\"source_observation\":{},\"surface_text\":{},\"candidate_propositions\":[],\"ambiguity_markers\":[],\"encoding_confidence\":{},\"is_question\":false,\"is_external_claim\":true}}",
            json_escape(&src_obs),
            json_escape(&hyp.text),
            conf_json,
        ))
    }
}
