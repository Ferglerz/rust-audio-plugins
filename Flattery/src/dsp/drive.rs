use crate::dsp::constants::MAX_LOOKAHEAD;
use pleasant_dsp::units::{db_to_linear, linear_to_db};
use std::f64::consts::{LN_2, TAU};

const SAFETY_KNEE: f64 = 0.9;
const LOOKAHEAD_SECONDS: f64 = 0.0015;
const RELEASE_SECONDS: f64 = 0.080;
const DRIVE_SMOOTH_SECONDS: f64 = 0.015;
const AUTO_GAIN_RMS_SECONDS: f64 = 0.250;
const AUTO_GAIN_SMOOTH_SECONDS: f64 = 0.120;
const AUTO_GAIN_FLOOR_POW: f64 = 3.162_277_660_168_379e-6; // (-55 dBFS)^2
const SILK_LP_HZ: f64 = 9000.0;

#[inline]
fn one_pole_coeff(seconds: f64, sample_rate: f64) -> f64 {
    (-1.0 / (sample_rate * seconds.max(1.0e-6))).exp()
}

#[inline]
fn log_cosh(value: f64) -> f64 {
    let mag = value.abs();
    mag + (-2.0 * mag).exp().ln_1p() - LN_2
}

#[inline]
fn safety_sample(input: f64, ceiling: f64) -> f64 {
    let knee = SAFETY_KNEE * ceiling;
    let mag = input.abs();
    if mag <= knee {
        input
    } else {
        let range = (1.0 - SAFETY_KNEE) * ceiling;
        input.signum() * (knee + range * ((mag - knee) / range).tanh())
    }
}

#[inline]
fn safety_antiderivative(input: f64, ceiling: f64) -> f64 {
    let knee = SAFETY_KNEE * ceiling;
    let mag = input.abs();
    if mag <= knee {
        0.5 * input * input
    } else {
        let range = (1.0 - SAFETY_KNEE) * ceiling;
        0.5 * knee * knee + knee * (mag - knee) + range * range * log_cosh((mag - knee) / range)
    }
}

#[inline]
fn safety_sample_adaa(input: f64, previous: f64, ceiling: f64) -> f64 {
    let knee = SAFETY_KNEE * ceiling;
    if input.abs() <= knee && previous.abs() <= knee {
        return input;
    }
    let diff = input - previous;
    if (diff / ceiling).abs() < 1.0e-4 {
        safety_sample((input + previous) * 0.5, ceiling)
    } else {
        (safety_antiderivative(input, ceiling) - safety_antiderivative(previous, ceiling)) / diff
    }
}

/// First-order ADAA asymmetric tube-style soft-clipper with unity small-signal gain:
///   f(u, b) = (tanh(u + b) - tanh(b)) / (1 - tanh(b)^2)
///   F(u, b) = (log(cosh(u + b)) - u * tanh(b)) / (1 - tanh(b)^2)
/// When `b == 0` this reduces to pure symmetric odd-harmonic `tanh(u)`.
/// When `b > 0` it adds smooth, musical 2nd-order even harmonics without octave-fuzz.
#[inline]
fn saturate_asym_adaa(u: f64, u_prev: f64, bias: f64) -> f64 {
    let tb = bias.tanh();
    let inv_slope = 1.0 / (1.0 - tb * tb).max(1.0e-4);
    let diff = u - u_prev;
    let raw = if diff.abs() < 1.0e-4 {
        let mid = 0.5 * (u + u_prev);
        (mid + bias).tanh() - tb
    } else {
        let f_now = log_cosh(u + bias) - u * tb;
        let f_prev = log_cosh(u_prev + bias) - u_prev * tb;
        (f_now - f_prev) / diff
    };
    raw * inv_slope
}

#[derive(Clone, Copy)]
struct DcBlocker {
    prev_in: f64,
    prev_out: f64,
}

impl Default for DcBlocker {
    fn default() -> Self {
        Self {
            prev_in: 0.0,
            prev_out: 0.0,
        }
    }
}

impl DcBlocker {
    #[inline]
    fn reset(&mut self) {
        self.prev_in = 0.0;
        self.prev_out = 0.0;
    }

    #[inline]
    fn process(&mut self, input: f64, r: f64) -> f64 {
        let out = input - self.prev_in + r * self.prev_out;
        self.prev_in = input;
        self.prev_out = if out.is_finite() && !out.is_subnormal() {
            out
        } else {
            0.0
        };
        self.prev_out
    }
}

struct PeakDeque {
    ring: Vec<(u64, f64)>,
    head: usize,
    len: usize,
    sample_index: u64,
    window: usize,
}

impl PeakDeque {
    fn new(window: usize) -> Self {
        Self {
            ring: vec![(0, 0.0); MAX_LOOKAHEAD],
            head: 0,
            len: 0,
            sample_index: 0,
            window: window.clamp(1, MAX_LOOKAHEAD),
        }
    }

    fn set_window(&mut self, window: usize) {
        let window = window.clamp(1, MAX_LOOKAHEAD);
        if self.window != window {
            self.window = window;
            self.reset();
        }
    }

    fn reset(&mut self) {
        self.head = 0;
        self.len = 0;
        self.sample_index = 0;
    }

    #[inline]
    fn push(&mut self, value: f64) -> f64 {
        let value = value.max(0.0);
        let index = self.sample_index;
        self.sample_index += 1;
        let cap = MAX_LOOKAHEAD;
        let window = self.window as u64;

        while self.len > 0 {
            let (front_idx, _) = self.ring[self.head];
            if index.saturating_sub(front_idx) >= window {
                self.head = (self.head + 1) & (cap - 1);
                self.len -= 1;
            } else {
                break;
            }
        }
        while self.len > 0 {
            let back = (self.head + self.len - 1) & (cap - 1);
            if self.ring[back].1 <= value {
                self.len -= 1;
            } else {
                break;
            }
        }
        let back = (self.head + self.len) & (cap - 1);
        self.ring[back] = (index, value);
        self.len += 1;
        self.ring[self.head].1
    }
}

/// Zero-allocation pre-leveled ADAA asymmetric Warm / symmetric Grit saturator,
/// 10 Hz DC blocker, silk high-end harmonic taming, stereo-linked lookahead safety
/// ceiling limiter, and post-limiter RMS auto-gain.
pub struct DriveLimiter {
    sample_rate: f64,
    lookahead: usize,
    delay: Vec<[f64; 2]>,
    write_pos: usize,
    peak_deque: PeakDeque,
    gain: f64,
    smoothed_drive: f64,
    last_ceiling_db: f64,
    ceiling_lin: f64,
    prev_u: [f64; 2],
    prev_safe: [f64; 2],
    silk_lp: [f64; 2],
    dc_l: DcBlocker,
    dc_r: DcBlocker,
    dry_rms_pow: f64,
    wet_rms_pow: f64,
    auto_trim: f64,
    attack_coeff: f64,
    release_coeff: f64,
    drive_coeff: f64,
    dc_r_coeff: f64,
    silk_lp_coeff: f64,
    rms_coeff: f64,
    auto_smooth_coeff: f64,
    reduction_db: f64,
    out_peak: f64,
}

impl DriveLimiter {
    pub fn new(sample_rate: f64) -> Self {
        let mut s = Self {
            sample_rate: 0.0,
            lookahead: 1,
            delay: vec![[0.0; 2]; MAX_LOOKAHEAD],
            write_pos: 0,
            peak_deque: PeakDeque::new(1),
            gain: 1.0,
            smoothed_drive: 0.0,
            last_ceiling_db: -0.3,
            ceiling_lin: db_to_linear(-0.3),
            prev_u: [0.0; 2],
            prev_safe: [0.0; 2],
            silk_lp: [0.0; 2],
            dc_l: DcBlocker::default(),
            dc_r: DcBlocker::default(),
            dry_rms_pow: 0.0,
            wet_rms_pow: 0.0,
            auto_trim: 1.0,
            attack_coeff: 0.0,
            release_coeff: 0.0,
            drive_coeff: 0.0,
            dc_r_coeff: 0.999,
            silk_lp_coeff: 0.5,
            rms_coeff: 0.999,
            auto_smooth_coeff: 0.999,
            reduction_db: 0.0,
            out_peak: 0.0,
        };
        s.set_sample_rate(sample_rate);
        s
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        let srate = if sample_rate.is_finite() && sample_rate > 0.0 {
            sample_rate
        } else {
            48_000.0
        };
        if self.sample_rate.to_bits() == srate.to_bits() {
            return;
        }
        self.sample_rate = srate;
        let lookahead = (LOOKAHEAD_SECONDS * srate)
            .round()
            .clamp(1.0, (MAX_LOOKAHEAD - 1) as f64) as usize;
        self.lookahead = lookahead;
        self.peak_deque.set_window(lookahead);
        self.attack_coeff = one_pole_coeff(LOOKAHEAD_SECONDS / 3.0, srate);
        self.release_coeff = one_pole_coeff(RELEASE_SECONDS, srate);
        self.drive_coeff = one_pole_coeff(DRIVE_SMOOTH_SECONDS, srate);
        self.dc_r_coeff = (-TAU * 10.0 / srate).exp();
        self.silk_lp_coeff = (-TAU * SILK_LP_HZ / srate).exp();
        self.rms_coeff = one_pole_coeff(AUTO_GAIN_RMS_SECONDS, srate);
        self.auto_smooth_coeff = one_pole_coeff(AUTO_GAIN_SMOOTH_SECONDS, srate);
        self.reset();
    }

    #[inline]
    pub fn latency(&self) -> usize {
        self.lookahead
    }

    #[inline]
    pub fn reduction_db(&self) -> f64 {
        self.reduction_db
    }

    #[inline]
    pub fn take_out_peak_db(&mut self) -> f64 {
        let p = self.out_peak;
        self.out_peak = 0.0;
        linear_to_db(p)
    }

    pub fn reset(&mut self) {
        self.delay.fill([0.0; 2]);
        self.write_pos = 0;
        self.peak_deque.reset();
        self.gain = 1.0;
        self.smoothed_drive = 0.0;
        self.prev_u = [0.0; 2];
        self.prev_safe = [0.0; 2];
        self.silk_lp = [0.0; 2];
        self.dc_l.reset();
        self.dc_r.reset();
        self.dry_rms_pow = 0.0;
        self.wet_rms_pow = 0.0;
        self.auto_trim = 1.0;
        self.reduction_db = 0.0;
        self.out_peak = 0.0;
    }

    #[inline]
    pub fn process(
        &mut self,
        wet: [f64; 2],
        dry_total_aligned: [f64; 2],
        drive: f64,
        color: f64,
        ceiling_db: f64,
        auto_gain: bool,
    ) -> [f64; 2] {
        let drive_target = drive.clamp(0.0, 1.0);
        let color = color.clamp(-1.0, 1.0);
        self.smoothed_drive =
            self.drive_coeff * self.smoothed_drive + (1.0 - self.drive_coeff) * drive_target;
        if (self.smoothed_drive - drive_target).abs() < 1.0e-6 {
            self.smoothed_drive = drive_target;
        }

        if ceiling_db.to_bits() != self.last_ceiling_db.to_bits() {
            self.last_ceiling_db = ceiling_db;
            self.ceiling_lin = db_to_linear(ceiling_db).max(1.0e-6);
        }
        let ceiling = self.ceiling_lin;

        // ADAA asymmetric Warm / symmetric Grit saturation + 10 Hz DC blocker + silk harmonic LP
        let sat = if self.smoothed_drive > 1.0e-5 {
            let d = self.smoothed_drive;
            let drive_gain = db_to_linear(24.0 * d);
            let warm_w = (0.5 - 0.5 * color).clamp(0.0, 1.0);
            let bias = 0.38 * warm_w * d;
            let grit_scale = 1.0 + 0.45 * (1.0 - warm_w);
            let makeup = 1.0 + 0.35 * d;
            let peak_norm = 1.0 / (1.0 + 0.5 * bias.tanh());
            let in_scale = drive_gain * grit_scale / ceiling;
            let out_scale = ceiling * makeup * peak_norm;

            let u0 = wet[0] * in_scale;
            let u1 = wet[1] * in_scale;
            let y0 = saturate_asym_adaa(u0, self.prev_u[0], bias) * out_scale;
            let y1 = saturate_asym_adaa(u1, self.prev_u[1], bias) * out_scale;
            self.prev_u = [u0, u1];

            let dc0 = self.dc_l.process(y0, self.dc_r_coeff);
            let dc1 = self.dc_r.process(y1, self.dc_r_coeff);

            // Silk high-end de-emphasis applied strictly to the generated harmonic delta
            let h0 = dc0 - wet[0];
            let h1 = dc1 - wet[1];
            let lp = self.silk_lp_coeff;
            self.silk_lp[0] = lp * self.silk_lp[0] + (1.0 - lp) * h0;
            self.silk_lp[1] = lp * self.silk_lp[1] + (1.0 - lp) * h1;
            [
                wet[0] + self.silk_lp[0] * 0.65 + h0 * 0.35,
                wet[1] + self.silk_lp[1] * 0.65 + h1 * 0.35,
            ]
        } else {
            self.prev_u = [0.0; 2];
            self.silk_lp = [0.0; 2];
            self.dc_l.reset();
            self.dc_r.reset();
            wet
        };

        // Stereo-linked lookahead safety ceiling limiter
        let mask = MAX_LOOKAHEAD - 1;
        let read_pos = (self.write_pos + MAX_LOOKAHEAD - self.lookahead) & mask;
        let delayed = self.delay[read_pos];
        self.delay[self.write_pos] = sat;
        self.write_pos = (self.write_pos + 1) & mask;

        let future_peak = sat[0].abs().max(sat[1].abs());
        let window_peak = self.peak_deque.push(future_peak);
        let target_gain = if window_peak > ceiling {
            ceiling / window_peak
        } else {
            1.0
        };
        let gc = if target_gain < self.gain {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.gain = gc * self.gain + (1.0 - gc) * target_gain;
        if self.gain < 1.0 {
            self.reduction_db = -20.0 * self.gain.log10();
        } else {
            self.gain = 1.0;
            self.reduction_db = 0.0;
        }

        let limited = [delayed[0] * self.gain, delayed[1] * self.gain];
        let clipped = [
            safety_sample_adaa(limited[0], self.prev_safe[0], ceiling),
            safety_sample_adaa(limited[1], self.prev_safe[1], ceiling),
        ];
        self.prev_safe = limited;

        // Post-limiter RMS auto-gain so Drive genuinely works the ceiling limiter
        let out = if auto_gain {
            let dry_pow = 0.5
                * (dry_total_aligned[0] * dry_total_aligned[0]
                    + dry_total_aligned[1] * dry_total_aligned[1]);
            let wet_pow = 0.5 * (clipped[0] * clipped[0] + clipped[1] * clipped[1]);
            let c = self.rms_coeff;
            self.dry_rms_pow = c * self.dry_rms_pow + (1.0 - c) * dry_pow;
            self.wet_rms_pow = c * self.wet_rms_pow + (1.0 - c) * wet_pow;
            let target_trim = if self.dry_rms_pow > AUTO_GAIN_FLOOR_POW && self.wet_rms_pow > 1e-12
            {
                (self.dry_rms_pow / self.wet_rms_pow)
                    .sqrt()
                    .clamp(0.125_892_54, 3.981_071_71) // [-18 dB, +12 dB]
            } else {
                1.0
            };
            let sc = self.auto_smooth_coeff;
            self.auto_trim = sc * self.auto_trim + (1.0 - sc) * target_trim;
            let scaled = [clipped[0] * self.auto_trim, clipped[1] * self.auto_trim];
            if self.auto_trim > 1.0 {
                [
                    safety_sample(scaled[0], ceiling),
                    safety_sample(scaled[1], ceiling),
                ]
            } else {
                scaled
            }
        } else {
            self.auto_trim = 1.0;
            clipped
        };

        let peak = out[0].abs().max(out[1].abs());
        if peak > self.out_peak {
            self.out_peak = peak;
        }
        out
    }
}
