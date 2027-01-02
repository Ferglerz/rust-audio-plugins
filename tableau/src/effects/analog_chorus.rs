//! Stereo BBD-style analog chorus engine with three classic sweep modes
//! (`Analog I`, `Analog II`, `Analog Dual`) plus adjustable BBD reconstruction
//! tone (`Color`), stereo width, and signal-gated clock noise.
use super::{follow, pole, Line, Pair};

const RATES: [f32; 3] = [0.513, 0.863, 9.75];
const CENTRE_MS: [f32; 3] = [3.505, 3.505, 3.5];

/// Delay displacement in milliseconds. Mode 2 (`Analog Dual`) runs a short,
/// fast common sweep preserving the stereo image; modes 0 and 1 (`Analog I`
/// and `Analog II`) modulate the two delay lines in opposite directions.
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

pub(super) struct AnalogChorus {
    line: Line<2>,
    state: State,
    samples_per_ms: f32,
    increments: [f32; 3],
    hp: f32,
    smooth: f32,
    release: f32,
}

impl AnalogChorus {
    pub(super) fn new(sr: f32) -> Self {
        Self {
            line: Line::new(sr * 0.007),
            state: State::default(),
            samples_per_ms: sr * 0.001,
            increments: RATES.map(|hz| hz / sr),
            hp: pole(45., sr),
            smooth: 1. - (-1. / (0.006 * sr)).exp(),
            release: (-1. / (0.045 * sr)).exp(),
        }
    }

    pub(super) fn phase(&self, mode: usize) -> f32 {
        self.state.phases[mode.min(2)]
    }

    pub(super) fn reset(&mut self) {
        self.line.reset();
        self.state = State::default();
    }

    /// `mode`: 0 = Analog I, 1 = Analog II, 2 = Analog Dual.
    /// `rate_scale`: 0.5..=2.0 multiplier on native mode rate.
    /// `depth_scale`: 0.0..=1.75 excursion scale.
    /// `lp`: one-pole coefficient for BBD anti-aliasing and reconstruction filters (`Color`).
    /// `width`: 0.0..=1.0 stereo width.
    /// `noise_amt`: 0.0..=1.0 clock hiss level.
    pub(super) fn tick(
        &mut self,
        input: Pair,
        mode: usize,
        rate_scale: f32,
        depth_scale: f32,
        lp: f32,
        width: f32,
        noise_amt: f32,
    ) -> Pair {
        let mode = mode.min(2);
        let s = &mut self.state;
        if !s.started {
            s.weights[mode] = 1.;
            s.depth = depth_scale;
            s.started = true;
        }
        let mut charge = [0.; 2];
        for ch in 0..2 {
            let ac = input[ch] - follow(&mut s.dc[ch], input[ch], self.hp);
            let x = follow(&mut s.band[0][ch], ac, lp);
            let filtered = follow(&mut s.band[1][ch], x, lp);
            charge[ch] = 2. * (0.5 * filtered).tanh();
        }
        // Crossfade running taps instead of jumping the read heads.
        follow(&mut s.depth, depth_scale, self.smooth);
        let mut wet = [0.; 2];
        for (i, weight) in s.weights.iter_mut().enumerate() {
            let phase = s.phases[i];
            s.phases[i] = (phase + self.increments[i] * rate_scale).fract();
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
        let noise = 0.005 * noise_amt * noise_amt * s.noise_gate;
        for (ch, v) in wet.iter_mut().enumerate() {
            if noise > 0. {
                *v += noise * (2. * crate::studio::random(&mut s.seed) - 1.);
            }
            *v = follow(&mut s.output[ch], *v, lp);
        }
        let mid = 0.5 * (wet[0] + wet[1]);
        wet.map(|v| mid + width * (v - mid))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::{ChorusMode, Order, Rack, CHORUS, POWER};
    use crate::input::InputDesign;
    use crate::patch::{effect, Patch};
    use std::f32::consts::TAU;

    #[test]
    fn analog_chorus_taps_and_mono_fold_down_follow_each_mode_at_host_rates() {
        let mut k = Patch::default().knobs;
        let base = effect(CHORUS);
        k[base + POWER] = 1.;
        k[base] = 0.5; // 1.0x rate
        k[base + 1] = 0.5; // 1.0x depth
        k[base + 2] = 0.75; // ~10.5 kHz BBD color
        k[base + 3] = 1.0; // full stereo width
        k[base + 4] = 0.0; // no noise
        k[base + 5] = 0.45; // mix
        let input = InputDesign::default();
        let modes = [
            ChorusMode::AnalogI,
            ChorusMode::AnalogII,
            ChorusMode::AnalogDual,
        ];
        for sr in [44100., 48000., 96000.] {
            let mut rack = Rack::new(sr);
            let mut deltas = [0.; 3];
            let mut previous = Vec::with_capacity(sr as usize);
            for (mode_idx, mode) in modes.into_iter().enumerate() {
                rack.reset();
                rack.prepare(&k, Order::default(), &input, mode, false);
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
                    if mode_idx == 0 {
                        previous.push(l);
                    } else {
                        deltas[mode_idx] += (l - previous[n]).powi(2);
                        previous[n] = l;
                    }
                }
                assert!(
                    (0.15..1.1).contains(&(mono / power)),
                    "{sr}, mode {mode_idx}"
                );
                if mode_idx == 2 {
                    assert_eq!(stereo, 0.);
                } else {
                    assert!(stereo > power * 0.05);
                }
                assert!(
                    (rack.display().analog_chorus_phase - RATES[mode_idx].fract()).abs() < 0.003
                );
            }
            assert!(deltas[1] > 1. && deltas[2] > 1.);
        }
    }

    #[test]
    fn unified_chorus_switches_modes_without_allocations_and_releases_cleanly() {
        let mut k = Patch::default().knobs;
        let base = effect(CHORUS);
        k[base + POWER] = 1.;
        k[base] = 0.5;
        k[base + 1] = 0.5;
        k[base + 2] = 0.75;
        k[base + 3] = 1.0;
        k[base + 5] = 1.0;
        let sr = 48000.;
        let mut rack = Rack::new(sr);
        let input = InputDesign::default();
        let order = Order::default();
        let sequence = [
            ChorusMode::AnalogI,
            ChorusMode::AnalogDual,
            ChorusMode::AnalogII,
            ChorusMode::Modern,
            ChorusMode::AnalogI,
        ];
        pleasant_test::assert_no_allocations_or_frees(|| {
            let mut last = 0.;
            for i in 0..30000 {
                let mode = sequence[i / 6000];
                if i % 8 == 0 {
                    rack.prepare(&k, order, &input, mode, false);
                }
                let x = 0.2 * (TAU * 220. * i as f32 / sr).sin();
                let [y, _] = rack.tick([x; 2], [0.; 2], [0.; 2]);
                assert!(y.is_finite());
                if i % 6000 > 300 {
                    assert!((y - last).abs() < 0.05, "jump at i={i}: {y} vs {last}");
                }
                last = y;
            }
            k[base + 4] = 1.; // noise
            for n in 0..48000 {
                if n % 8 == 0 {
                    rack.prepare(&k, order, &input, ChorusMode::AnalogI, false);
                }
                let x = if n < 4000 { 0.1 } else { 0. };
                let y = rack.tick([x; 2], [0.; 2], [0.; 2]);
                assert!(y.into_iter().all(f32::is_finite));
            }
            assert!(!rack.active());
            rack.reset();
            rack.prepare(&k, order, &input, ChorusMode::AnalogI, false);
            assert_eq!(rack.tick([0.; 2], [0.; 2], [0.; 2]), [0.; 2]);
        });
    }
}
