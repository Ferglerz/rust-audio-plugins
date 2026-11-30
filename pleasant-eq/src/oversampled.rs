const OVERSAMPLING_FACTOR: usize = 4;
// Each linear-phase FIR contributes 32 host samples of group delay.
const FILTER_DELAY: usize = 32;
const PHASE_LENGTH: usize = 2 * FILTER_DELAY;
const CENTER: usize = FILTER_DELAY * OVERSAMPLING_FACTOR;
const TAPS: usize = 2 * CENTER + 1;
const HISTORY: usize = PHASE_LENGTH + 1;
type Stereo = [f64; 2];

fn kernel() -> [f64; TAPS] {
    let mut kernel = std::array::from_fn(|index| {
        let time = index as f64 - CENTER as f64;
        let cutoff = 0.11875;
        let sinc = if time == 0.0 {
            2.0 * cutoff
        } else {
            (std::f64::consts::TAU * cutoff * time).sin() / (std::f64::consts::PI * time)
        };
        let phase = std::f64::consts::TAU * index as f64 / (TAPS - 1) as f64;
        sinc * (0.42 - 0.5 * phase.cos() + 0.08 * (2.0 * phase).cos())
    });
    let sum: f64 = kernel.iter().sum();
    for coefficient in &mut kernel {
        *coefficient /= sum;
    }
    kernel
}

struct PhaseWeights {
    phase_zero: f64,
    phase_two: f64,
    odd_mean: f64,
    odd_difference: f64,
}

/// Four-times oversampling shell. Expensive filter processing is supplied by caller.
pub struct OversampledEq {
    kernel: [f64; CENTER + 1],
    weights: [PhaseWeights; FILTER_DELAY],
    // Mirror both rings so every convolution sees a contiguous newest-first window.
    up: [Stereo; 2 * HISTORY],
    down: [Stereo; 2 * HISTORY * OVERSAMPLING_FACTOR],
    position: usize,
}

impl OversampledEq {
    pub fn new() -> Self {
        let kernel = kernel();
        let weights = std::array::from_fn(|i| {
            let k = i * OVERSAMPLING_FACTOR;
            PhaseWeights {
                phase_zero: kernel[k],
                phase_two: kernel[k + 2],
                odd_mean: (kernel[k + 1] + kernel[k + 3]) * 0.5,
                odd_difference: (kernel[k + 1] - kernel[k + 3]) * 0.5,
            }
        });
        Self {
            kernel: std::array::from_fn(|i| kernel[i]),
            weights,
            up: [[0.0; 2]; 2 * HISTORY],
            down: [[0.0; 2]; 2 * HISTORY * OVERSAMPLING_FACTOR],
            position: 0,
        }
    }

    fn interpolate(&self) -> [Stereo; OVERSAMPLING_FACTOR] {
        let history = &self.up[self.position..self.position + HISTORY];
        let mut zero = [0.0; 2];
        let mut two = [0.0; 2];
        let mut odd_sum = [0.0; 2];
        let mut odd_difference = [0.0; 2];
        // Phases 0 and 2 are each symmetric. Phases 1 and 3 are time
        // reversals: their mean uses paired sums, their difference paired differences.
        for (i, weights) in self.weights.iter().enumerate() {
            for ch in 0..2 {
                let newest = history[i][ch];
                let opposite = history[PHASE_LENGTH - 1 - i][ch];
                let pair = newest + opposite;
                zero[ch] += weights.phase_zero * (newest + history[PHASE_LENGTH - i][ch]);
                two[ch] += weights.phase_two * pair;
                odd_sum[ch] += weights.odd_mean * pair;
                odd_difference[ch] += weights.odd_difference * (newest - opposite);
            }
        }
        [
            std::array::from_fn(|ch| {
                zero[ch] + self.kernel[CENTER] * history[PHASE_LENGTH / 2][ch]
            }),
            std::array::from_fn(|ch| odd_sum[ch] + odd_difference[ch]),
            two,
            std::array::from_fn(|ch| odd_sum[ch] - odd_difference[ch]),
        ]
    }

    fn decimate(&self, start: usize) -> Stereo {
        let history = &self.down[start..start + TAPS];
        // Independent accumulators let the CPU overlap successive multiply-adds.
        const LANES: usize = 4;
        let mut partial = [[0.0; 2]; LANES];
        let (groups, _) = self.kernel[..CENTER].as_chunks::<LANES>();
        for (group, coefficients) in groups.iter().enumerate() {
            for lane in 0..LANES {
                let i = group * LANES + lane;
                for ch in 0..2 {
                    partial[lane][ch] +=
                        coefficients[lane] * (history[i][ch] + history[TAPS - 1 - i][ch]);
                }
            }
        }
        let mut output = history[CENTER].map(|x| x * self.kernel[CENTER]);
        for sum in partial {
            for ch in 0..2 {
                output[ch] += sum[ch];
            }
        }
        output
    }

    pub fn process(
        &mut self,
        input: [f64; 2],
        sample_rate: f64,
        mut process_oversampled: impl FnMut([f64; 2], f64) -> [f64; 2],
    ) -> [f64; 2] {
        let pos = self.position;
        let input = input.map(|x| x * OVERSAMPLING_FACTOR as f64);
        self.up[pos] = input;
        self.up[pos + HISTORY] = input;

        // Call the processor in chronological order, then read at phase zero
        // to preserve the decimation timing of the original filter.
        let phase_zero = pos * OVERSAMPLING_FACTOR + OVERSAMPLING_FACTOR - 1;
        for (phase, frame) in self.interpolate().into_iter().enumerate() {
            let sample = process_oversampled(frame, sample_rate * OVERSAMPLING_FACTOR as f64);
            let index = phase_zero - phase;
            self.down[index] = sample;
            self.down[index + HISTORY * OVERSAMPLING_FACTOR] = sample;
        }
        self.position = if pos == 0 { HISTORY - 1 } else { pos - 1 };
        self.decimate(phase_zero)
    }

    pub fn reset(&mut self) {
        self.up.fill([0.0; 2]);
        self.down.fill([0.0; 2]);
        self.position = 0;
    }

    pub const fn latency_samples(&self) -> u32 {
        (2 * CENTER / OVERSAMPLING_FACTOR) as u32
    }
}

impl Default for OversampledEq {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_phases_and_decimated_output_match_direct_convolution_after_wrap_and_reset() {
        let h = kernel();
        let mut eq = OversampledEq::new();
        let input: Vec<Stereo> = (0..4 * HISTORY)
            .map(|i| {
                let t = i as f64;
                [(t * 2.1).sin() + (t * 0.41).cos(), (t * 0.73).cos() * 0.47]
            })
            .collect();
        for rate in [44_100.0, 96_000.0] {
            eq.reset();
            let mut shaped = Vec::new();
            for (i, &frame) in input.iter().enumerate() {
                let got = eq.process(frame, rate, |actual, high_rate| {
                    assert_eq!(high_rate, rate * 4.0);
                    let n = shaped.len();
                    let mut reference = [0.0; 2];
                    for k in (n % 4..=n.min(TAPS - 1)).step_by(4) {
                        for ch in 0..2 {
                            reference[ch] += h[k] * 4.0 * input[(n - k) / 4][ch];
                        }
                    }
                    for ch in 0..2 {
                        assert!(
                            (actual[ch] - reference[ch]).abs() < 2e-13,
                            "phase sample {n}"
                        );
                    }
                    let shape = |x: f64| x * x + 0.13 * x + (n % 7) as f64 * 0.01;
                    shaped.push(reference.map(shape));
                    actual.map(shape)
                });
                assert_eq!(shaped.len(), 4 * (i + 1));
                let n = 4 * i;
                for (ch, sample) in got.iter().enumerate() {
                    let expected: f64 = h
                        .iter()
                        .take(n + 1)
                        .enumerate()
                        .map(|(k, c)| c * shaped[n - k][ch])
                        .sum();
                    assert!((sample - expected).abs() < 2e-13, "decimated sample {i}");
                }
            }
        }
    }
}
