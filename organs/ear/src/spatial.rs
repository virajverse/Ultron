//! Stereo Interaural Time Difference (ITD) azimuth estimation.
//! Sign convention: **positive radians = sound arrives at RIGHT ear FIRST (right leads)**.
//! Returns `None` for mono, uncalibrated spacing, OR dead/silent channel (never fabricates `-90°`!).

const SPEED_OF_SOUND_MPS: f64 = 343.0;
const MIN_CHANNEL_ENERGY: f64 = 1e-8;

/// Estimates sound-source azimuth in radians (`[-pi/2, +pi/2]`, positive = right ear leads)
/// via energy-normalized cross-correlation with parabolic sub-sample interpolation.
pub fn estimate_stereo_azimuth_rad(
    left: &[f64],
    right: &[f64],
    sample_rate_hz: u32,
    mic_spacing_m: Option<f64>,
) -> Option<f64> {
    let d = mic_spacing_m?;
    if !d.is_finite() || d <= 0.0 || sample_rate_hz == 0 {
        return None;
    }
    let n = left.len().min(right.len());
    if n < 8 {
        return None;
    }
    let max_lag = ((d / SPEED_OF_SOUND_MPS) * sample_rate_hz as f64).ceil() as isize;
    if max_lag == 0 || (max_lag as usize) >= n {
        return None;
    }

    // Require BOTH channels to carry energy (blocks dead/unplugged mic fabricating -90 deg!).
    let mut e_left = 0.0f64;
    let mut e_right = 0.0f64;
    for i in 0..n {
        if !left[i].is_finite() || !right[i].is_finite() {
            return None;
        }
        e_left += left[i] * left[i];
        e_right += right[i] * right[i];
    }
    if e_left < MIN_CHANNEL_ENERGY || e_right < MIN_CHANNEL_ENERGY {
        return None;
    }
    let mut corrs = Vec::with_capacity((2 * max_lag + 1) as usize);
    let mut best_idx = 0usize;
    let mut best_corr = f64::NEG_INFINITY;
    for (idx, lag) in (-max_lag..=max_lag).enumerate() {
        let mut sum = 0.0f64;
        let mut el = 0.0f64;
        let mut er = 0.0f64;
        for i in 0..n {
            let li = i as isize + lag;
            if li >= 0 && (li as usize) < n {
                let lv = left[li as usize];
                let rv = right[i];
                sum += lv * rv;
                el += lv * lv;
                er += rv * rv;
            }
        }
        // Exact per-overlap Pearson/cosine normalized cross-correlation (zero edge bias!).
        let denom = (el * er).sqrt();
        let c = if denom > MIN_CHANNEL_ENERGY {
            sum / denom
        } else {
            0.0
        };
        corrs.push(c);
        if c > best_corr {
            best_corr = c;
            best_idx = idx;
        }
    }
    if best_corr <= 0.0 {
        return None;
    }

    // Parabolic sub-sample peak interpolation when strictly interior.
    let frac = if best_idx > 0 && best_idx + 1 < corrs.len() {
        let y0 = corrs[best_idx - 1];
        let y1 = corrs[best_idx];
        let y2 = corrs[best_idx + 1];
        let denom = y0 - 2.0 * y1 + y2;
        if denom.abs() > 1e-12 {
            (0.5 * (y0 - y2) / denom).clamp(-0.5, 0.5)
        } else {
            0.0
        }
    } else {
        0.0
    };
    let best_lag_f = (best_idx as isize - max_lag) as f64 + frac;
    let tau_s = best_lag_f / sample_rate_hz as f64;
    let sin_theta = (SPEED_OF_SOUND_MPS * tau_s / d).clamp(-1.0, 1.0);
    Some(sin_theta.asin())
}
