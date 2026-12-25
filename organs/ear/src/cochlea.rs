//! 64-Band Log-Mel Cochlea DSP, adaptive noise-floor tracking, spectral centroid/flatness,
//! speech-band ratio, and clipping counter (`docs/07 §5`).

use crate::fft::power_spectrum;

pub const MEL_BANDS: usize = 64;

fn hz_to_mel(hz: f64) -> f64 {
    2595.0 * (1.0 + hz / 700.0).log10()
}

fn mel_to_hz(mel: f64) -> f64 {
    700.0 * (10.0f64.powf(mel / 2595.0) - 1.0)
}

#[derive(Clone, Debug, PartialEq)]
pub struct CochleaFeatures {
    pub rms: f64,
    pub rms_db: f64,
    pub zcr: f64,
    pub mel_log_bands: Vec<f64>,
    pub spectral_centroid_hz: f64,
    pub spectral_flatness: f64,
    pub speech_band_ratio: f64,
    pub dominant_freq_hz: f64,
    pub noise_floor_db: f64,
    pub clip_count: u64,
    pub ambient_bucket: &'static str,
}

pub struct CochleaProcessor {
    pub sample_rate_hz: u32,
    pub fft_size: usize,
    filterbank: Vec<Vec<(usize, f64)>>,
    pub noise_floor_db: f64,
    pub total_clip_count: u64,
    initialized: bool,
}

impl CochleaProcessor {
    pub fn new(sample_rate_hz: u32, fft_size: usize) -> Result<Self, String> {
        if sample_rate_hz == 0 || fft_size < 64 || !fft_size.is_power_of_two() {
            return Err("invalid Cochlea sample_rate or fft_size (must be power of two >= 64)".to_string());
        }
        let max_hz = sample_rate_hz as f64 / 2.0;
        let min_mel = hz_to_mel(20.0);
        let max_mel = hz_to_mel(max_hz);
        let num_bins = fft_size / 2 + 1;
        let bin_hz = |k: usize| (k as f64 * sample_rate_hz as f64) / fft_size as f64;

        let pts: Vec<f64> = (0..(MEL_BANDS + 2))
            .map(|m| mel_to_hz(min_mel + (max_mel - min_mel) * (m as f64) / ((MEL_BANDS + 1) as f64)))
            .collect();

        let mut filterbank = Vec::with_capacity(MEL_BANDS);
        for m in 0..MEL_BANDS {
            let f_left = pts[m];
            let f_mid = pts[m + 1];
            let f_right = pts[m + 2];
            let mut weights = Vec::new();
            for k in 0..num_bins {
                let f = bin_hz(k);
                let w = if f >= f_left && f <= f_mid && f_mid > f_left {
                    (f - f_left) / (f_mid - f_left)
                } else if f > f_mid && f <= f_right && f_right > f_mid {
                    (f_right - f) / (f_right - f_mid)
                } else {
                    0.0
                };
                if w > 0.0 {
                    weights.push((k, w));
                }
            }
            if weights.is_empty() {
                // Prevent dead constant `-27.631` Mel bands at low frequencies by binding nearest bin.
                let nearest = ((f_mid * fft_size as f64) / sample_rate_hz as f64)
                    .round()
                    .clamp(0.0, (num_bins - 1) as f64) as usize;
                weights.push((nearest, 1.0));
            }
            filterbank.push(weights);
        }

        Ok(Self {
            sample_rate_hz,
            fft_size,
            filterbank,
            noise_floor_db: -60.0,
            total_clip_count: 0,
            initialized: false,
        })
    }

    pub fn analyze_pcm_i16_le(&mut self, pcm_le: &[u8]) -> Result<CochleaFeatures, String> {
        if pcm_le.len() % 2 != 0 {
            return Err("PCM i16 byte slice must have even length".to_string());
        }
        let mut samples = Vec::with_capacity(pcm_le.len() / 2);
        let mut clip_count = 0u64;
        for c in pcm_le.chunks_exact(2) {
            let s_i16 = i16::from_le_bytes([c[0], c[1]]);
            if s_i16 == i16::MAX || s_i16 == i16::MIN {
                clip_count += 1;
            }
            samples.push(s_i16 as f64 / 32768.0);
        }
        self.total_clip_count += clip_count;
        self.analyze_f64(&samples, clip_count)
    }

    pub fn analyze_f64(&mut self, raw_samples: &[f64], clip_count: u64) -> Result<CochleaFeatures, String> {
        if raw_samples.is_empty() {
            return Err("empty audio chunk".to_string());
        }
        let rms = (raw_samples.iter().map(|s| s * s).sum::<f64>() / raw_samples.len() as f64).sqrt();
        let rms_db = 20.0 * rms.max(1e-6).log10();

        let mut zc = 0usize;
        for w in raw_samples.windows(2) {
            if (w[0] >= 0.0 && w[1] < 0.0) || (w[0] < 0.0 && w[1] >= 0.0) {
                zc += 1;
            }
        }
        let zcr = zc as f64 / raw_samples.len().max(1) as f64;

        // Zero-pad or take last `fft_size` samples cleanly.
        let mut frame = vec![0.0f64; self.fft_size];
        if raw_samples.len() >= self.fft_size {
            frame.copy_from_slice(&raw_samples[raw_samples.len() - self.fft_size..]);
        } else {
            frame[..raw_samples.len()].copy_from_slice(raw_samples);
        }

        let spec = power_spectrum(&frame, true)?;
        let total_energy: f64 = spec.iter().sum::<f64>();
        let mut weighted_freq = 0.0f64;
        let mut speech_energy = 0.0f64;
        let mut log_sum = 0.0f64;
        let mut peak_bin = 0usize;
        let mut peak_val = 0.0f64;
        for (k, &e) in spec.iter().enumerate() {
            let hz = (k as f64 * self.sample_rate_hz as f64) / self.fft_size as f64;
            weighted_freq += hz * e;
            if (300.0..=3400.0).contains(&hz) {
                speech_energy += e;
            }
            log_sum += e.max(1e-18).ln();
            if e > peak_val {
                peak_val = e;
                peak_bin = k;
            }
        }
        let spectral_centroid_hz = if total_energy > 1e-12 {
            weighted_freq / total_energy
        } else {
            0.0
        };
        let geom_mean = (log_sum / spec.len() as f64).exp();
        let arith_mean = (total_energy / spec.len() as f64).max(1e-18);
        let spectral_flatness = (geom_mean / arith_mean).clamp(0.0, 1.0);
        let speech_band_ratio = if total_energy > 1e-12 {
            (speech_energy / total_energy).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let dominant_freq_hz = if peak_bin > 0 && peak_bin + 1 < spec.len() {
            let y0 = spec[peak_bin - 1].max(1e-18).ln();
            let y1 = spec[peak_bin].max(1e-18).ln();
            let y2 = spec[peak_bin + 1].max(1e-18).ln();
            let denom = y0 - 2.0 * y1 + y2;
            let shift = if denom.abs() > 1e-12 {
                (0.5 * (y0 - y2) / denom).clamp(-0.5, 0.5)
            } else {
                0.0
            };
            ((peak_bin as f64 + shift) * self.sample_rate_hz as f64) / self.fft_size as f64
        } else {
            (peak_bin as f64 * self.sample_rate_hz as f64) / self.fft_size as f64
        };

        let mut mel_log_bands = Vec::with_capacity(MEL_BANDS);
        for band in &self.filterbank {
            let mut sum = 0.0f64;
            for &(k, w) in band {
                sum += spec[k] * w;
            }
            mel_log_bands.push((sum + 1e-12).ln());
        }

        // Minimum-statistics noise-floor tracking: clamp digital silence to -90 dB and
        // freeze upward adaptation during loud speech/alarms so SNR never collapses!
        let clamped_db = rms_db.max(-90.0);
        if !self.initialized {
            self.noise_floor_db = clamped_db.min(-18.0);
            self.initialized = true;
        } else if clamped_db < self.noise_floor_db {
            self.noise_floor_db = 0.35 * clamped_db + 0.65 * self.noise_floor_db;
        } else if clamped_db <= self.noise_floor_db + 10.0 {
            self.noise_floor_db = 0.01 * clamped_db + 0.99 * self.noise_floor_db;
        }

        let ambient_bucket = if self.noise_floor_db < -48.0 {
            "quiet_room"
        } else if self.noise_floor_db > -28.0 {
            "noisy_room"
        } else {
            "normal_room"
        };

        Ok(CochleaFeatures {
            rms,
            rms_db,
            zcr,
            mel_log_bands,
            spectral_centroid_hz,
            spectral_flatness,
            speech_band_ratio,
            dominant_freq_hz,
            noise_floor_db: self.noise_floor_db,
            clip_count,
            ambient_bucket,
        })
    }
}
