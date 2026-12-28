//! Stereo BBD-style chorus. Timing references and the three measured ranges
//! are in https://github.com/pendragon-andyh/Juno60/blob/master/Chorus/README.md.
//! The input and reconstruction filters and overload curve are approximations.
use super::{follow, pole, Line, Pair, Params};

const RATES: [f32; 3] = [0.513, 0.863, 9.75];
const CENTRE_MS: [f32; 3] = [3.505, 3.505, 3.5];

// Delay displacement in ms. I+II runs a short, fast common sweep, preserving
// the stereo input. I and II move the two delay lines in opposite directions.
pub(crate) fn sweep(mode: usize, phase: f32, depth: f32) -> Pair {
    let triangle = 1. - 4. * ((phase + 0.25).fract() - 0.5).abs();
    if mode == 2 {
        [0.2 * depth * triangle; 2]
    } else {
        let v = 1.845 * depth * triangle;
        [v, -v]
    }
}

#[derive(Default)]
struct State {
    dc: Pair,
    band: [Pair; 2],
    output: Pair,
    phases: [f32; 3],
    weights: [f32; 3],
    depth: f32,
    noise_gate: f32,
    seed: u32,
    started: bool,
}

pub(super) struct JChorus {
    line: Line<2>,
    state: State,
    samples_per_ms: f32,
    increments: [f32; 3],
    hp: f32,
    lp: f32,
    smooth: f32,
    release: f32,
}

impl JChorus {
    pub(super) fn new(sr: f32) -> Self {
        Self {
            line: Line::new(sr * 0.007),
            state: State::default(),
            samples_per_ms: sr * 0.001,
            increments: RATES.map(|hz| hz / sr),
            hp: pole(45., sr),
            lp: pole(10500., sr),
            smooth: 1. - (-1. / (0.006 * sr)).exp(),
            release: (-1. / (0.045 * sr)).exp(),
        }
    }
    pub(super) fn phase(&self, mode: usize) -> f32 {
        self.state.phases[mode]
    }
    pub(super) fn reset(&mut self) {
        self.line.reset();
        self.state = State::default();
    }
    pub(super) fn tick(&mut self, input: Pair, p: Params) -> Pair {
        let mode = p[0] as usize;
        let s = &mut self.state;
        if !s.started {
            s.weights[mode] = 1.;
            s.depth = p[2];
            s.started = true;
        }
        let mut charge = [0.; 2];
        for ch in 0..2 {
            let ac = input[ch] - follow(&mut s.dc[ch], input[ch], self.hp);
            let x = follow(&mut s.band[0][ch], ac, self.lp);
            let filtered = follow(&mut s.band[1][ch], x, self.lp);
            charge[ch] = 2. * (0.5 * filtered).tanh();
        }
        // Crossfade running taps instead of jumping the read heads. The slow
        // depth trim also prevents a staircase when modulated at control rate.
        follow(&mut s.depth, p[2], self.smooth);
        let mut wet = [0.; 2];
        for (i, weight) in s.weights.iter_mut().enumerate() {
            let phase = s.phases[i];
            s.phases[i] = (phase + self.increments[i] * p[1]).fract();
            follow(weight, f32::from(i == mode), self.smooth);
            if *weight < 1e-6 {
                *weight = 0.;
                continue;
            }
            let offsets = sweep(i, phase, s.depth);
            for ch in 0..2 {
                let delay = self.samples_per_ms * (CENTRE_MS[i] + offsets[ch]);
                wet[ch] += *weight * self.line.read(delay, ch);
            }
        }
        self.line.push(charge);
        // Keep hiss out of silence and let the rack release after note-off.
        let peak = input[0].abs().max(input[1].abs());
        s.noise_gate = (s.noise_gate * self.release).max((peak * 40.).min(1.));
        let noise = 0.005 * p[4] * p[4] * s.noise_gate;
        for (ch, v) in wet.iter_mut().enumerate() {
            if noise > 0. {
                *v += noise * (2. * crate::studio::random(&mut s.seed) - 1.);
            }
            *v = follow(&mut s.output[ch], *v, self.lp);
        }
        let mid = 0.5 * (wet[0] + wet[1]);
        wet.map(|v| mid + p[3] * (v - mid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::{Order, Rack, CHORUS, J_CHORUS, J_MODE, POWER};
    use crate::input::InputDesign;
    use crate::patch::{effect, Patch};
    use std::f32::consts::TAU;

    #[test]
    fn j_chorus_taps_and_mono_fold_down_follow_each_mode_at_host_rates() {
        let mut k = Patch::default().knobs;
        k[J_MODE + POWER] = 1.;
        let input = InputDesign::default();
        for sr in [44100., 48000., 96000.] {
            let mut rack = Rack::new(sr);
            let mut deltas = [0.; 3];
            let mut previous = Vec::with_capacity(sr as usize);
            for mode in 0..3 {
                k[J_MODE] = mode as f32 * 0.5;
                rack.reset();
                rack.prepare(&k, Order::default(), &input, false);
                let mut power = 0.;
                let mut mono = 0.;
                let mut stereo = 0.;
                for n in 0..sr as usize {
                    let t = TAU * n as f32 / sr;
                    let x = 0.1 * ((220. * t).sin() + (330. * t).sin() + (554. * t).sin());
                    let [l, r] = rack.tick([x; 2], [0.; 2], [0.; 2]);
                    power += x * x;
                    mono += (0.5 * (l + r)).powi(2);
                    stereo += (l - r).powi(2);
                    if mode == 0 {
                        previous.push(l);
                    } else {
                        deltas[mode] += (l - previous[n]).powi(2);
                        previous[n] = l;
                    }
                }
                assert!((0.15..1.1).contains(&(mono / power)), "{sr}, mode {mode}");
                if mode == 2 {
                    assert_eq!(stereo, 0.);
                } else {
                    assert!(stereo > power * 0.05);
                }
                assert!((rack.display().j_phase - RATES[mode].fract()).abs() < 0.003);
            }
            assert!(deltas[1] > 1. && deltas[2] > 1.);
        }
    }

    #[test]
    fn j_chorus_changes_modes_without_jumps_and_releases_with_hiss() {
        let mut k = Patch::default().knobs;
        k[J_MODE + POWER] = 1.;
        k[J_MODE + 5] = 1.;
        let sr = 48000.;
        let mut rack = Rack::new(sr);
        let input = InputDesign::default();
        let order = Order::default();
        pleasant_test::assert_no_allocations_or_frees(|| {
            let mut last = 0.;
            for i in 0..24000 {
                if i % 8 == 0 {
                    k[J_MODE] = [0., 1., 0.5, 0.][i / 6000];
                    rack.prepare(&k, order, &input, false);
                }
                let x = 0.2 * (TAU * 220. * i as f32 / sr).sin();
                let [y, _] = rack.tick([x; 2], [0.; 2], [0.; 2]);
                assert!((y - last).abs() < 0.01);
                last = y;
            }
            k[J_MODE + 4] = 1.;
            k[effect(CHORUS) + POWER] = 1.;
            for n in 0..48000 {
                if n % 8 == 0 {
                    rack.prepare(&k, order, &input, false);
                }
                let x = if n < 4000 { 0.1 } else { 0. };
                let y = rack.tick([x; 2], [0.; 2], [0.; 2]);
                assert!(y.into_iter().all(f32::is_finite));
                if n == 3000 {
                    assert!(rack.running[CHORUS] && rack.running[J_CHORUS]);
                    assert_ne!(rack.display().phases[CHORUS], rack.display().j_phase);
                }
            }
            assert!(!rack.active());
            rack.reset();
            rack.prepare(&k, order, &input, false);
            assert_eq!(rack.tick([0.; 2], [0.; 2], [0.; 2]), [0.; 2]);
        });
    }
}
