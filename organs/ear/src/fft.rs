//! Zero-dependency IEEE-754 Radix-2 Cooley-Tukey FFT with Hann windowing.

use std::f64::consts::PI;

pub fn hann_window(len: usize) -> Vec<f64> {
    if len <= 1 {
        return vec![1.0; len];
    }
    (0..len)
        .map(|n| 0.5 * (1.0 - (2.0 * PI * n as f64 / (len - 1) as f64).cos()))
        .collect()
}

/// In-place iterative radix-2 DIT FFT. `re.len()` MUST be a power of two equal to `im.len()`.
pub fn fft_in_place(re: &mut [f64], im: &mut [f64]) -> Result<(), String> {
    let n = re.len();
    if n == 0 || n != im.len() || !n.is_power_of_two() {
        return Err("FFT length must be a matching non-zero power of two".to_string());
    }
    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    // Butterfly stages
    let mut len = 2usize;
    while len <= n {
        let ang = -2.0 * PI / (len as f64);
        let wlen_re = ang.cos();
        let wlen_im = ang.sin();
        for start in (0..n).step_by(len) {
            let mut w_re = 1.0f64;
            let mut w_im = 0.0f64;
            for k in 0..(len / 2) {
                let u_re = re[start + k];
                let u_im = im[start + k];
                let v_re = re[start + k + len / 2] * w_re - im[start + k + len / 2] * w_im;
                let v_im = re[start + k + len / 2] * w_im + im[start + k + len / 2] * w_re;
                re[start + k] = u_re + v_re;
                im[start + k] = u_im + v_im;
                re[start + k + len / 2] = u_re - v_re;
                im[start + k + len / 2] = u_im - v_im;
                let next_re = w_re * wlen_re - w_im * wlen_im;
                let next_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_re;
                w_im = next_im;
            }
        }
        len <<= 1;
    }
    Ok(())
}

/// Real-signal power spectrum (`|X[k]|^2`) for bins `0..=n/2`.
pub fn power_spectrum(samples: &[f64], apply_hann: bool) -> Result<Vec<f64>, String> {
    let n = samples.len();
    if n == 0 || !n.is_power_of_two() {
        return Err("power_spectrum requires power-of-two sample count".to_string());
    }
    let mut re = if apply_hann {
        let w = hann_window(n);
        samples.iter().zip(w).map(|(s, win)| s * win).collect::<Vec<_>>()
    } else {
        samples.to_vec()
    };
    let mut im = vec![0.0f64; n];
    fft_in_place(&mut re, &mut im)?;
    let bins = n / 2 + 1;
    Ok((0..bins).map(|k| re[k] * re[k] + im[k] * im[k]).collect())
}
