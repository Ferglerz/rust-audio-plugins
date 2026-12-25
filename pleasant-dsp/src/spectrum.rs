/// Damian analyzer fall: 3 dB per 2048-sample FFT frame.
pub const SPECTRUM_FALL_DB_PER_FRAME: f32 = 3.0;
pub const SPECTRUM_FALL_REF_SAMPLES: f32 = 2048.0;

/// Seven-tap spatial smoothing kernel.
pub const SPECTRUM_SMOOTH_WEIGHTS: [f64; 7] = [0.01, 0.06, 0.24, 0.38, 0.24, 0.06, 0.01];

pub fn peak_hold(old: f32, new: f32, fall_db: f32) -> f32 {
    new.max(old - fall_db)
}

pub fn spectrum_fall_db(frame_samples: f32) -> f32 {
    SPECTRUM_FALL_DB_PER_FRAME * (frame_samples / SPECTRUM_FALL_REF_SAMPLES).max(0.0)
}

pub fn smooth_bins(raw: &[f64], out: &mut [f64]) {
    smooth(raw, out, |value| value, |value| value);
}

pub fn smooth_bins_f32(raw: &[f32], out: &mut [f32]) {
    smooth(raw, out, |value| value as f64, |value| value as f32);
}

/// Fill `window` with a periodic Hann window.
pub fn fill_hann_window_f32(window: &mut [f32]) {
    let n = window.len();
    if n == 0 {
        return;
    }
    let scale = std::f32::consts::TAU / n as f32;
    for (i, slot) in window.iter_mut().enumerate() {
        *slot = 0.5 * (1.0 - (scale * i as f32).cos());
    }
}

/// Fill `window` with a periodic Hann window.
pub fn fill_hann_window_f64(window: &mut [f64]) {
    let n = window.len();
    if n == 0 {
        return;
    }
    let scale = std::f64::consts::TAU / n as f64;
    for (i, slot) in window.iter_mut().enumerate() {
        *slot = 0.5 * (1.0 - (scale * i as f64).cos());
    }
}

/// Unpack bin `k` from a complex FFT of `left + i * right` into `(left[k], right[k])`.
#[inline]
pub fn unpack_dual_real_fft_f32(bins: &[(f32, f32)], k: usize) -> ((f32, f32), (f32, f32)) {
    let n = bins.len();
    let nk = if k == 0 { 0 } else { n - k };
    let zk = bins[k];
    let znk = bins[nk];
    let left = (0.5 * (zk.0 + znk.0), 0.5 * (zk.1 - znk.1));
    let right = (0.5 * (zk.1 + znk.1), -0.5 * (zk.0 - znk.0));
    (left, right)
}

/// Unpack bin `k` from a complex FFT of `left + i * right` into `(left[k], right[k])`.
#[inline]
pub fn unpack_dual_real_fft_f64(bins: &[(f64, f64)], k: usize) -> ((f64, f64), (f64, f64)) {
    let n = bins.len();
    let nk = if k == 0 { 0 } else { n - k };
    let zk = bins[k];
    let znk = bins[nk];
    let left = (0.5 * (zk.0 + znk.0), 0.5 * (zk.1 - znk.1));
    let right = (0.5 * (zk.1 + znk.1), -0.5 * (zk.0 - znk.0));
    (left, right)
}

fn smooth<T: Copy>(
    raw: &[T],
    out: &mut [T],
    to_f64: impl Fn(T) -> f64,
    from_f64: impl Fn(f64) -> T,
) {
    let count = raw.len().min(out.len());
    if count == 0 {
        return;
    }
    let last = (count - 1) as isize;
    for (bin, destination) in out.iter_mut().take(count).enumerate() {
        let mut sum = 0.0;
        let mut weight_sum = 0.0;
        for (offset, &weight) in SPECTRUM_SMOOTH_WEIGHTS.iter().enumerate() {
            let index = (bin as isize + offset as isize - 3).clamp(0, last) as usize;
            sum += to_f64(raw[index]) * weight;
            weight_sum += weight;
        }
        *destination = from_f64(sum / weight_sum);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peak_hold_captures_and_falls() {
        assert!((peak_hold(-12.0, -6.0, 3.0) + 6.0).abs() < f32::EPSILON);
        assert!((peak_hold(-6.0, -20.0, 3.0) + 9.0).abs() < f32::EPSILON);
    }

    #[test]
    fn fall_matches_damian_at_reference_hop() {
        assert!((spectrum_fall_db(2048.0) - 3.0).abs() < 1.0e-6);
        assert!((spectrum_fall_db(256.0) - 0.375).abs() < 1.0e-6);
    }

    #[test]
    fn spatial_smooth_preserves_flat_signal() {
        let raw = [4.0_f64; 8];
        let mut out = [0.0; 8];
        smooth_bins(&raw, &mut out);
        for value in out {
            assert!((value - 4.0).abs() < 1.0e-9);
        }
    }

    #[test]
    fn hann_window_and_dual_real_unpack_match_dft() {
        let mut w = [0.0_f64; 8];
        fill_hann_window_f64(&mut w);
        assert!(w[0].abs() < 1.0e-12);
        assert!((w[4] - 1.0).abs() < 1.0e-12);
        assert!((w[1] - w[7]).abs() < 1.0e-12);
        assert!((w[2] - w[6]).abs() < 1.0e-12);

        let mut wf = [0.0_f32; 8];
        fill_hann_window_f32(&mut wf);
        assert!((wf[4] - 1.0).abs() < 1.0e-6);

        let left = [1.0_f64, -2.0, 0.5, 3.0];
        let right = [-0.5_f64, 1.5, 2.0, -1.0];
        let dft = |re: &[f64], im: &[f64]| -> Vec<(f64, f64)> {
            let n = re.len();
            (0..n)
                .map(|k| {
                    let mut sr = 0.0;
                    let mut si = 0.0;
                    for t in 0..n {
                        let angle = -std::f64::consts::TAU * (k * t) as f64 / n as f64;
                        let (s, c) = angle.sin_cos();
                        sr += re[t] * c - im[t] * s;
                        si += re[t] * s + im[t] * c;
                    }
                    (sr, si)
                })
                .collect()
        };
        let packed = dft(&left, &right);
        let l_ref = dft(&left, &[0.0; 4]);
        let r_ref = dft(&right, &[0.0; 4]);
        for k in 0..4 {
            let (lu, ru) = unpack_dual_real_fft_f64(&packed, k);
            assert!((lu.0 - l_ref[k].0).abs() < 1.0e-10);
            assert!((lu.1 - l_ref[k].1).abs() < 1.0e-10);
            assert!((ru.0 - r_ref[k].0).abs() < 1.0e-10);
            assert!((ru.1 - r_ref[k].1).abs() < 1.0e-10);
        }
    }
}
