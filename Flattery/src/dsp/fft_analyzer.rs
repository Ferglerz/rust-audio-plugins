use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};
use std::sync::Arc;

type Complex64 = Complex<f64>;

pub struct FftAnalyzer {
    pub fft_size: usize,
    fft: Arc<dyn Fft<f64>>,
    window: Vec<f64>,
    packed: Vec<Complex64>,
    scratch: Vec<Complex64>,
    pub mag_l: Vec<f64>,
    pub mag_r: Vec<f64>,
    rms_state_l: Vec<f64>,
    rms_state_r: Vec<f64>,
}

impl FftAnalyzer {
    pub fn new(fft_size: usize) -> Self {
        let mut planner = FftPlanner::new();
        let fft = planner.plan_fft_forward(fft_size);
        let scratch = vec![Complex64::default(); fft.get_inplace_scratch_len()];
        let window = Self::make_hann_window(fft_size);
        let half = fft_size / 2;

        Self {
            fft_size,
            fft,
            window,
            packed: vec![Complex64::default(); fft_size],
            scratch,
            mag_l: vec![0.0; half],
            mag_r: vec![0.0; half],
            rms_state_l: vec![0.0; half],
            rms_state_r: vec![0.0; half],
        }
    }

    pub fn reset(&mut self) {
        self.packed.fill(Complex64::default());
        self.mag_l.fill(0.0);
        self.mag_r.fill(0.0);
        self.rms_state_l.fill(0.0);
        self.rms_state_r.fill(0.0);
    }

    fn make_hann_window(n: usize) -> Vec<f64> {
        let mut w = vec![0.0; n];
        let inv_n = 1.0 / (n.saturating_sub(1).max(1) as f64);
        for (i, item) in w.iter_mut().enumerate() {
            let x = 2.0 * std::f64::consts::PI * i as f64 * inv_n;
            *item = 0.5 * (1.0 - x.cos());
        }
        // Normalize for 50% overlap
        let hop = n / 2;
        let mut sum = 0.0;
        for i in 0..hop {
            sum += w[i] + w[(i + hop) % n];
        }
        let avg_sum = sum / hop.max(1) as f64;
        let norm = 1.0 / avg_sum.max(1e-9);
        for x in &mut w {
            *x *= norm;
        }
        w
    }

    pub fn analyze(
        &mut self,
        samples_l: &[f64],
        samples_r: &[f64],
        is_ms: bool,
        input_rms_ms: f64,
        frame_dt: f64,
    ) {
        let n = self.fft_size;
        let half = n / 2;
        // A complex transform of L + iR contains both real spectra.
        for (i, sample) in self.packed.iter_mut().enumerate() {
            let (l, r) = (samples_l[i], samples_r[i]);
            let (a, b) = if is_ms {
                (0.5 * (l + r), 0.5 * (l - r))
            } else {
                (l, r)
            };
            *sample = Complex64::new(a, b) * self.window[i];
        }
        self.fft
            .process_with_scratch(&mut self.packed, &mut self.scratch);
        let inv_n = 1.0 / n as f64;
        let rms_mix = if input_rms_ms > 0.001 {
            Some(1.0 - (-frame_dt / (input_rms_ms * 0.001)).exp())
        } else {
            None
        };
        for k in 0..half {
            let a = self.packed[k];
            let b = self.packed[if k == 0 { 0 } else { n - k }].conj();
            let left = ((a + b) * inv_n).norm_sqr();
            let right = ((a - b) * inv_n).norm_sqr();
            let (left, right) = if let Some(mix) = rms_mix {
                self.rms_state_l[k] += (left - self.rms_state_l[k]) * mix;
                self.rms_state_r[k] += (right - self.rms_state_r[k]) * mix;
                (self.rms_state_l[k], self.rms_state_r[k])
            } else {
                (left, right)
            };
            self.mag_l[k] = left.max(0.0).sqrt();
            self.mag_r[k] = right.max(0.0).sqrt();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_spectrum_matches_independent_real_transforms() {
        let n = 128;
        let l: Vec<_> = (0..n).map(|i| 0.07 + (i as f64 * 0.133).sin()).collect();
        let r: Vec<_> = (0..n).map(|i| -0.23 + (i as f64 * 0.51).cos()).collect();
        let fft = FftPlanner::new().plan_fft_forward(n);
        for ms in [false, true] {
            for rms in [0.0_f64, 8.0] {
                let mut analyzer = FftAnalyzer::new(n);
                analyzer.analyze(&l, &r, ms, rms, 0.005);
                for channel in 0..2 {
                    let mut expected: Vec<_> = (0..n)
                        .map(|i| {
                            let sample = match (ms, channel) {
                                (true, 0) => (l[i] + r[i]) * 0.5,
                                (true, _) => (l[i] - r[i]) * 0.5,
                                (false, 0) => l[i],
                                (false, _) => r[i],
                            };
                            Complex64::new(sample * analyzer.window[i], 0.0)
                        })
                        .collect();
                    fft.process(&mut expected);
                    let scale = if rms > 0.0 {
                        (1.0 - (-5.0 / rms).exp()).sqrt()
                    } else {
                        1.0
                    };
                    let mag = if channel == 0 {
                        &analyzer.mag_l
                    } else {
                        &analyzer.mag_r
                    };
                    for (&actual, expected) in mag.iter().zip(expected) {
                        assert!((actual - expected.norm() * 2.0 / n as f64 * scale).abs() < 1e-12);
                    }
                }
            }
        }
    }
}
