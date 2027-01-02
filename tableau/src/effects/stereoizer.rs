//! High-passed Haas / Mid-Side stereoizer.
//!
//! Adds a delayed, band-limited copy of the mid signal in opposite polarity to
//! left and right. Because the added side energy cancels identically in `L + R`,
//! mono fold-down stays free of comb coloration while stereo width opens cleanly.
use super::{Pair, Params};

pub(super) struct Stereoizer {
    buf: Vec<f32>,
    head: usize,
    valid: usize,
    hp_lp: f32,
    tone_lp: f32,
}

impl Stereoizer {
    pub(super) fn new(sr: f32) -> Self {
        let len = (sr * 0.040).ceil() as usize + 4;
        Self {
            buf: vec![0.; len],
            head: 0,
            valid: 0,
            hp_lp: 0.,
            tone_lp: 0.,
        }
    }

    pub(super) fn reset(&mut self) {
        self.buf.fill(0.);
        self.head = 0;
        self.valid = 0;
        self.hp_lp = 0.;
        self.tone_lp = 0.;
    }

    fn read(&self, delay: f32) -> f32 {
        let len = self.buf.len();
        let max_d = (len - 2) as f32;
        let d = delay.clamp(1., max_d);
        let whole = d.floor() as usize;
        if whole >= self.valid {
            return 0.;
        }
        let frac = d - whole as f32;
        let i0 = (self.head + len - whole) % len;
        let i1 = if whole + 1 >= self.valid {
            i0
        } else {
            (self.head + len - whole - 1) % len
        };
        let a = self.buf[i0];
        let b = self.buf[i1];
        a + frac * (b - a)
    }

    pub(super) fn tick(&mut self, x: Pair, p: Params) -> Pair {
        let mid = 0.5 * (x[0] + x[1]);
        let side = 0.5 * (x[0] - x[1]);
        let len = self.buf.len();
        self.head = (self.head + 1) % len;
        self.buf[self.head] = mid;
        if self.valid < len {
            self.valid += 1;
        }
        let delayed = self.read(p[0]);
        self.hp_lp += p[1] * (delayed - self.hp_lp);
        let hp = delayed - self.hp_lp;
        self.tone_lp += p[4] * (hp - self.tone_lp);
        let out_side = p[3] * (side + 0.65 * p[2] * self.tone_lp);
        [mid + out_side, mid - out_side]
    }
}

#[cfg(test)]
mod tests {
    use crate::effects::{ChorusMode, Order, Rack, POWER, STEREOIZER};
    use crate::input::InputDesign;
    use crate::patch::{effect, Patch};
    use std::f32::consts::TAU;

    const SR: f32 = 48000.;

    #[test]
    fn stereoizer_widens_mono_and_folds_back_cleanly() {
        let mut rack = Rack::new(SR);
        let mut k = Patch::default().knobs;
        let base = effect(STEREOIZER);
        k[base + POWER] = 1.;
        k[base + 2] = 0.85; // Spread
        k[base + 3] = 0.5; // 100% width
        k[base + 5] = 1.; // Full wet
        let mut side_energy = 0f32;
        let mut mid_err = 0f32;
        pleasant_test::assert_no_allocations_or_frees(|| {
            rack.prepare(
                &k,
                Order::default(),
                &InputDesign::default(),
                ChorusMode::Modern,
                false,
            );
            for i in 0..4096 {
                let s = (i as f32 * TAU * 660. / SR).sin() * 0.4;
                let y = rack.tick([s, s], [0.; 2], [0.; 2]);
                assert!(y[0].is_finite() && y[1].is_finite());
                if i > 1200 {
                    side_energy += (y[0] - y[1]).abs();
                    mid_err = mid_err.max((0.5 * (y[0] + y[1]) - s).abs());
                }
            }
        });
        assert!(side_energy > 20., "expected stereo spread, got {side_energy}");
        assert!(mid_err < 1e-4, "expected mono-compatible mid sum, got {mid_err}");
    }
}
