use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BiquadKind {
    Bell,
    LowCut,
    HighCut,
    Notch,
    BandPass,
    LowShelf,
    HighShelf,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiquadCoefficients {
    pub b: [f64; 3],
    pub a: [f64; 2],
}

/// Unit-circle coordinates shared by all stages evaluated at one frequency.
#[derive(Clone, Copy)]
pub struct ResponsePoint {
    sin1: f64,
    cos1: f64,
    sin2: f64,
    cos2: f64,
}

impl ResponsePoint {
    pub fn new(frequency_hz: f64, sample_rate: f64) -> Self {
        let angular = 2.0 * PI * frequency_hz / sample_rate.max(1.0);
        let (sin1, cos1) = angular.sin_cos();
        let cos2 = 2.0 * cos1 * cos1 - 1.0;
        let sin2 = 2.0 * sin1 * cos1;
        Self {
            sin1,
            cos1,
            sin2,
            cos2,
        }
    }
}

/// Linearly interpolates normalized biquad coefficients between filter designs.
#[derive(Clone, Copy, Debug)]
pub struct CoefficientRamp {
    current: BiquadCoefficients,
    target: BiquadCoefficients,
    step: BiquadCoefficients,
    remaining: usize,
}

impl CoefficientRamp {
    pub const fn new(initial: BiquadCoefficients) -> Self {
        Self {
            current: initial,
            target: initial,
            step: BiquadCoefficients {
                a: [0.0; 2],
                b: [0.0; 3],
            },
            remaining: 0,
        }
    }

    pub fn current(&self) -> BiquadCoefficients {
        self.current
    }

    pub fn is_smoothing(&self) -> bool {
        self.remaining > 0
    }

    pub fn set_target(&mut self, target: BiquadCoefficients, samples: usize) {
        if samples == 0 {
            *self = Self::new(target);
        } else if self.target != target {
            self.target = target;
            if self.current == target {
                self.remaining = 0;
                return;
            }
            self.remaining = samples;
            let fraction = 1.0 / samples as f64;
            self.step = BiquadCoefficients {
                b: std::array::from_fn(|i| (target.b[i] - self.current.b[i]) * fraction),
                a: std::array::from_fn(|i| (target.a[i] - self.current.a[i]) * fraction),
            };
        }
    }

    /// Advance once per audio frame. One set of coefficients serves all channels.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> BiquadCoefficients {
        if self.remaining > 0 {
            self.remaining -= 1;
            if self.remaining == 0 {
                self.current = self.target;
            } else {
                for (value, step) in self.current.b.iter_mut().zip(self.step.b) {
                    *value += step;
                }
                for (value, step) in self.current.a.iter_mut().zip(self.step.a) {
                    *value += step;
                }
            }
        }
        self.current
    }
}

impl BiquadCoefficients {
    pub const IDENTITY: Self = Self {
        b: [1.0, 0.0, 0.0],
        a: [0.0, 0.0],
    };

    pub fn design(
        kind: BiquadKind,
        frequency_hz: f64,
        gain_db: f64,
        q: f64,
        sample_rate: f64,
    ) -> Self {
        let sample_rate = sample_rate.max(1.0);
        let angular = 2.0 * PI * frequency_hz.clamp(5.0, sample_rate * 0.45) / sample_rate;
        let (sin, cos) = angular.sin_cos();
        let alpha = sin / (2.0 * q.clamp(0.15, 18.0));
        let (b0, b1, b2, a0, a1, a2) = match kind {
            BiquadKind::Bell => {
                let amplitude = 10.0_f64.powf(gain_db / 40.0);
                let inv_amp = 1.0 / amplitude;
                (
                    1.0 + alpha * amplitude,
                    -2.0 * cos,
                    1.0 - alpha * amplitude,
                    1.0 + alpha * inv_amp,
                    -2.0 * cos,
                    1.0 - alpha * inv_amp,
                )
            }
            BiquadKind::LowCut => (
                (1.0 + cos) * 0.5,
                -(1.0 + cos),
                (1.0 + cos) * 0.5,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
            BiquadKind::HighCut => (
                (1.0 - cos) * 0.5,
                1.0 - cos,
                (1.0 - cos) * 0.5,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
            BiquadKind::Notch => (1.0, -2.0 * cos, 1.0, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
            BiquadKind::BandPass => (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
            BiquadKind::LowShelf | BiquadKind::HighShelf => {
                let amplitude = 10.0_f64.powf(gain_db / 40.0);
                let beta = 2.0 * amplitude.sqrt() * alpha;
                if kind == BiquadKind::LowShelf {
                    (
                        amplitude * ((amplitude + 1.0) - (amplitude - 1.0) * cos + beta),
                        2.0 * amplitude * ((amplitude - 1.0) - (amplitude + 1.0) * cos),
                        amplitude * ((amplitude + 1.0) - (amplitude - 1.0) * cos - beta),
                        (amplitude + 1.0) + (amplitude - 1.0) * cos + beta,
                        -2.0 * ((amplitude - 1.0) + (amplitude + 1.0) * cos),
                        (amplitude + 1.0) + (amplitude - 1.0) * cos - beta,
                    )
                } else {
                    (
                        amplitude * ((amplitude + 1.0) + (amplitude - 1.0) * cos + beta),
                        -2.0 * amplitude * ((amplitude - 1.0) + (amplitude + 1.0) * cos),
                        amplitude * ((amplitude + 1.0) + (amplitude - 1.0) * cos - beta),
                        (amplitude + 1.0) - (amplitude - 1.0) * cos + beta,
                        2.0 * ((amplitude - 1.0) - (amplitude + 1.0) * cos),
                        (amplitude + 1.0) - (amplitude - 1.0) * cos - beta,
                    )
                }
            }
        };
        let inv_a0 = 1.0 / a0;
        Self {
            b: [b0 * inv_a0, b1 * inv_a0, b2 * inv_a0],
            a: [a1 * inv_a0, a2 * inv_a0],
        }
    }

    /// Design Flattery's legacy bell from a linear center gain.
    ///
    /// This keeps its wider Q range and unity behavior separate from `design()`.
    pub fn design_peak_linear(
        frequency_hz: f64,
        gain_linear: f64,
        q: f64,
        sample_rate: f64,
    ) -> Self {
        let sample_rate = sample_rate.max(1.0);
        let angular = 2.0 * PI * frequency_hz / sample_rate;
        let (sin, cos) = angular.sin_cos();
        let alpha = sin / (2.0 * q.max(0.01));
        let amplitude = gain_linear.max(1.0e-9).sqrt();
        let inverse_amplitude = 1.0 / amplitude;
        let b0 = 1.0 + alpha * amplitude;
        let b1 = -2.0 * cos;
        let b2 = 1.0 - alpha * amplitude;
        let a0 = 1.0 + alpha * inverse_amplitude;
        let a1 = -2.0 * cos;
        let a2 = 1.0 - alpha * inverse_amplitude;
        Self {
            b: [b0 / a0, b1 / a0, b2 / a0],
            a: [a1 / a0, a2 / a0],
        }
    }

    pub fn response_db(self, frequency_hz: f64, sample_rate: f64) -> f64 {
        self.response_at(ResponsePoint::new(frequency_hz, sample_rate))
    }

    pub fn response_at(self, point: ResponsePoint) -> f64 {
        let ResponsePoint {
            sin1,
            cos1,
            sin2,
            cos2,
        } = point;
        let real = self.b[0] + self.b[1] * cos1 + self.b[2] * cos2;
        let imaginary = -self.b[1] * sin1 - self.b[2] * sin2;
        let denominator_real = 1.0 + self.a[0] * cos1 + self.a[1] * cos2;
        let denominator_imaginary = -self.a[0] * sin1 - self.a[1] * sin2;
        10.0 * ((real * real + imaginary * imaginary).max(1.0e-24)
            / (denominator_real * denominator_real + denominator_imaginary * denominator_imaginary)
                .max(1.0e-24))
        .log10()
    }

    pub fn as_direct_form_array(self) -> [f64; 5] {
        [self.b[0], self.b[1], self.b[2], self.a[0], self.a[1]]
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TransposedDirectForm2 {
    z1: f64,
    z2: f64,
}

impl TransposedDirectForm2 {
    #[inline(always)]
    pub fn process(&mut self, input: f64, coefficients: BiquadCoefficients) -> f64 {
        let output = coefficients.b[0] * input + self.z1;
        self.z1 = coefficients.b[1] * input - coefficients.a[0] * output + self.z2;
        self.z2 = coefficients.b[2] * input - coefficients.a[1] * output;
        if output.is_finite() {
            if self.z1.is_subnormal() {
                self.z1 = 0.0;
            }
            if self.z2.is_subnormal() {
                self.z2 = 0.0;
            }
            if output.is_subnormal() { 0.0 } else { output }
        } else {
            self.reset();
            0.0
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn is_finite(&self) -> bool {
        self.z1.is_finite() && self.z2.is_finite()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DirectForm1 {
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl DirectForm1 {
    #[inline(always)]
    pub fn process(&mut self, input: f64, coefficients: BiquadCoefficients) -> f64 {
        self.process_with_recovery(input, coefficients, 0.0)
    }

    /// The recovery value seeds the newest input and output on a nonfinite result.
    #[inline(always)]
    pub fn process_with_recovery(
        &mut self,
        input: f64,
        coefficients: BiquadCoefficients,
        recovery: f64,
    ) -> f64 {
        let output =
            coefficients.b[0] * input + coefficients.b[1] * self.x1 + coefficients.b[2] * self.x2
                - coefficients.a[0] * self.y1
                - coefficients.a[1] * self.y2;
        if !output.is_finite() {
            self.reset();
            let recovery = if recovery.is_finite() { recovery } else { 0.0 };
            self.x1 = recovery;
            self.y1 = recovery;
            return recovery;
        }
        let output = if output.is_subnormal() { 0.0 } else { output };
        self.x2 = self.x1;
        self.x1 = input;
        self.y2 = self.y1;
        self.y1 = output;
        output
    }

    pub fn flush_below(&mut self, threshold: f64) {
        for sample in [&mut self.x1, &mut self.x2, &mut self.y1, &mut self.y2] {
            if sample.abs() < threshold {
                *sample = 0.0;
            }
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// First-order RC lowpass / highpass filter with subnormal flushing.
#[derive(Clone, Copy, Debug, Default)]
pub struct OnePole {
    state: f64,
    coeff: f64,
}

impl OnePole {
    pub fn from_cutoff(cutoff_hz: f64, sample_rate: f64) -> Self {
        let mut filter = Self::default();
        filter.set_cutoff(cutoff_hz, sample_rate);
        filter
    }

    pub fn set_cutoff(&mut self, cutoff_hz: f64, sample_rate: f64) {
        self.coeff = (-TAU * cutoff_hz.max(0.0) / sample_rate.max(1.0)).exp();
    }

    #[inline(always)]
    pub fn process_lp(&mut self, input: f64) -> f64 {
        let next = input + self.coeff * (self.state - input);
        self.state = if next.is_finite() && !next.is_subnormal() {
            next
        } else {
            0.0
        };
        self.state
    }

    #[inline(always)]
    pub fn process_hp(&mut self, input: f64) -> f64 {
        input - self.process_lp(input)
    }

    pub fn reset(&mut self) {
        self.state = 0.0;
    }
}

/// First-order DC-blocking highpass filter.
#[derive(Clone, Copy, Debug, Default)]
pub struct DcBlocker {
    x1: f64,
    y1: f64,
    r: f64,
}

impl DcBlocker {
    pub fn new(sample_rate: f64) -> Self {
        Self::from_cutoff(5.0, sample_rate)
    }

    pub fn from_cutoff(cutoff_hz: f64, sample_rate: f64) -> Self {
        Self {
            x1: 0.0,
            y1: 0.0,
            r: (-TAU * cutoff_hz.max(0.0) / sample_rate.max(1.0)).exp(),
        }
    }

    #[inline(always)]
    pub fn process(&mut self, input: f64) -> f64 {
        let y = input - self.x1 + self.r * self.y1;
        let y = if y.is_finite() && !y.is_subnormal() {
            y
        } else {
            0.0
        };
        self.x1 = input;
        self.y1 = y;
        y
    }

    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coefficient_ramp_retargets_from_the_last_sample_and_settles_exactly() {
        let initial = BiquadCoefficients::IDENTITY;
        let target = BiquadCoefficients {
            a: [0.25, 0.5],
            b: [2.0, 3.0, 4.0],
        };
        let mut ramp = CoefficientRamp::new(initial);
        ramp.set_target(target, 4);
        assert_eq!(ramp.next().b[0], 1.25);
        ramp.set_target(target, 4);
        assert_eq!(ramp.next().b[0], 1.5);
        ramp.set_target(initial, 2);
        assert_eq!(ramp.next().b[0], 1.25);
        assert_eq!(ramp.next(), initial);
        assert!(!ramp.is_smoothing());
        ramp.set_target(target, 0);
        assert_eq!(ramp.current(), target);
        assert!(!ramp.is_smoothing());
    }

    #[test]
    fn bell_center_matches_requested_gain() {
        let coefficients =
            BiquadCoefficients::design(BiquadKind::Bell, 1_000.0, 12.0, 0.707, 48_000.0);
        assert!((coefficients.response_db(1_000.0, 48_000.0) - 12.0).abs() < 1.0e-9);
    }

    #[test]
    fn state_topologies_share_impulse_response() {
        let coefficients =
            BiquadCoefficients::design(BiquadKind::Bell, 3_000.0, -6.0, 2.0, 48_000.0);
        let mut direct = DirectForm1::default();
        let mut transposed = TransposedDirectForm2::default();
        for index in 0..128 {
            let input = if index == 0 { 1.0 } else { 0.0 };
            let difference =
                direct.process(input, coefficients) - transposed.process(input, coefficients);
            assert!(difference.abs() < 1.0e-12);
        }
    }

    #[test]
    fn transposed_df2_flushes_subnormals() {
        let coefficients =
            BiquadCoefficients::design(BiquadKind::LowCut, 80.0, 0.0, 0.707, 48_000.0);
        let mut filter = TransposedDirectForm2::default();
        filter.z1 = f64::MIN_POSITIVE * 0.25;
        filter.z2 = f64::MIN_POSITIVE * 0.25;
        let out = filter.process(0.0, coefficients);
        assert_eq!(out, 0.0);
        assert_eq!(filter.z1, 0.0);
        assert_eq!(filter.z2, 0.0);
    }

    #[test]
    fn one_pole_attenuates_high_on_lp_and_dc_on_hp() {
        let mut lp = OnePole::from_cutoff(500.0, 48_000.0);
        let mut hp = OnePole::from_cutoff(200.0, 48_000.0);
        let mut last_hp = 1.0;
        for _ in 0..4_000 {
            last_hp = hp.process_hp(1.0);
        }
        assert!(last_hp.abs() < 1.0e-6);

        let mut peak = 0.0_f64;
        for i in 0..2_000 {
            let x = if i % 2 == 0 { 1.0 } else { -1.0 };
            let y = lp.process_lp(x);
            if i > 1_000 {
                peak = peak.max(y.abs());
            }
        }
        assert!(peak < 0.05);
    }

    #[test]
    fn dc_blocker_removes_dc_and_passes_ac() {
        let mut dc = DcBlocker::new(48_000.0);
        let mut last = 1.0;
        for _ in 0..24_000 {
            last = dc.process(1.0);
        }
        assert!(last.abs() < 1.0e-3);

        dc.reset();
        let mut peak = 0.0_f64;
        for i in 0..4_000 {
            let x = (TAU * 1_000.0 * i as f64 / 48_000.0).sin();
            let y = dc.process(x);
            if i > 2_000 {
                peak = peak.max(y.abs());
            }
        }
        assert!(peak > 0.99);
    }
}
