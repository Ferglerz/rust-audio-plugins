//! Each voice card has a signed coefficient inside its row's spread.
//! The envelope and filters follow the oscillator mix, so their rows are shared.
use crate::{engine::POLYPHONY, patch::*};
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Offsets([[f32; POLYPHONY]; 20]);

pub fn row_key(osc: usize, row: usize) -> usize {
    let keys = VARIATION[osc];
    [keys[2], keys[4], keys[5], 241, 242][row]
}
pub fn pattern(voice: usize) -> f32 {
    ((voice as f32 + 1.) * 2.4).sin()
}
pub fn baseline(row: usize, voice: usize) -> f32 {
    let p = pattern(if row >= 5 { voice + POLYPHONY } else { voice });
    if matches!(row, 2 | 7) {
        -p.abs()
    } else {
        p
    }
}
impl Offsets {
    fn index(osc: usize, row: usize) -> usize {
        match row {
            0..=2 => osc * 3 + row,
            3..=4 => 6 + row,
            _ => 11 + osc * 3 + row - 5,
        }
    }
    pub fn coefficient(&self, osc: usize, row: usize, voice: usize) -> f32 {
        (baseline(row, voice) + self.0[Self::index(osc, row)][voice])
            .clamp(-1., if matches!(row, 2 | 7) { 0. } else { 1. })
    }
    pub fn set(&mut self, osc: usize, row: usize, voice: usize, value: f32) {
        self.0[Self::index(osc, row)][voice] =
            value.clamp(-1., if matches!(row, 2 | 7) { 0. } else { 1. }) - baseline(row, voice);
    }
}
// Units are semitones, normalized pan, amplitude, envelope and cutoff travel.
pub fn range(k: &[f32; N], osc: usize, row: usize) -> f32 {
    let v = k[row_key(osc, row)];
    match row {
        0 => (v + k[244] * 0.25) * 0.32,
        1 => v * 0.5,
        2 => v * 0.6,
        3 => (v + k[244] * 0.25) * 0.12,
        _ => (v + k[244] * 0.25) * 0.09,
    }
}
#[derive(Clone, Copy, Default)]
pub struct Variation {
    phases: [f32; 3],
}
impl Variation {
    pub fn apply(
        &mut self,
        k: &mut [f32; N],
        offsets: &Offsets,
        voice: usize,
        age: u64,
        dt: f32,
    ) -> [Response; 3] {
        let amount = |row| range(k, 0, row) * offsets.coefficient(0, row, voice);
        let timing = amount(3);
        let cutoff = amount(4);
        for key in [ATTACK, DECAY, RELEASE] {
            k[key] = (k[key] + timing).clamp(0., 1.);
        }
        for key in FILTER_KEYS {
            k[key] = (k[key] + cutoff).clamp(0., 1.);
        }
        std::array::from_fn(|osc| {
            let [depth, random, _, _, _, _, rate] = VARIATION[osc];
            self.phases[osc] = (self.phases[osc] + dt * (0.05 + k[rate] * 1.8)).fract();
            let mut response = Response {
                motion: k[depth] * 0.4 + k[244] * 0.07,
                phase: self.phases[osc] * TAU,
                scatter: k[random] * 0.35,
                onset: age as f32 * 3.71,
                ranges: std::array::from_fn(|row| range(k, osc, row)),
                ..Default::default()
            };
            response.poly = response.offset(offsets, osc, voice, false);
            response
        })
    }
}

#[derive(Default, Clone, Copy)]
pub struct Response {
    pub poly: [f32; 3],
    ranges: [f32; 3],
    motion: f32,
    phase: f32,
    scatter: f32,
    onset: f32,
}
impl Response {
    pub fn active(&self) -> bool {
        self.motion != 0. || self.scatter != 0. || self.ranges != [0.; 3]
    }
    fn offset(&self, offsets: &Offsets, osc: usize, index: usize, stack: bool) -> [f32; 3] {
        let start = if stack { 5 } else { 0 };
        let mut out = std::array::from_fn(|row| {
            self.ranges[row] * offsets.coefficient(osc, start + row, index)
        });
        let shift = if stack { (index + 1) as f32 * 2.4 } else { 0. };
        if self.motion != 0. {
            out[0] += self.motion * (self.phase + if stack { shift } else { pattern(index) }).sin();
        }
        if self.scatter != 0. {
            out[0] += self.scatter * (self.onset + shift).sin();
        }
        out
    }
    pub fn lane(&self, offsets: &Offsets, osc: usize, index: usize, mix: f32) -> [f32; 3] {
        if mix == 0. || !self.active() {
            return self.poly;
        }
        let lane = self.offset(offsets, osc, index, true);
        std::array::from_fn(|row| self.poly[row] * (1. - mix) + lane[row] * mix)
    }
}

#[derive(Default, Clone, Copy)]
pub struct Companion {
    phase: f32,
    step: f32,
    gain: [f32; 2],
    shape: f32,
}
impl Companion {
    pub fn prepare(
        &mut self,
        osc: usize,
        upper: bool,
        semis: f32,
        k: &[f32; N],
        rate: f32,
        poly: [f32; 3],
    ) {
        let [level, wave, shift] = if upper { UPPER[osc] } else { LOWER[osc] };
        let pos = POSITIONS[osc];
        let gain = k[level] * k[pos + 4] * (1. + poly[2]);
        self.step = 0.;
        if gain == 0. {
            return;
        }
        let pitch = semis
            + poly[0]
            + if upper {
                interval(k[shift])
            } else {
                -interval(k[shift])
            };
        self.step = (440. * (pitch / 12.).exp2() / rate).min(0.225);
        let (r, l) = ((k[pos + 3] + poly[1]).clamp(0., 1.) * FRAC_PI_2).sin_cos();
        self.gain = [l * gain, r * gain];
        self.shape = k[wave];
    }
    #[inline]
    pub fn add(&mut self, pair: &mut [f32; 2]) {
        if self.step > 0. {
            self.phase = (self.phase + self.step).fract();
            let sample = crate::waves::lfo(self.phase, self.shape);
            for (v, g) in pair.iter_mut().zip(self.gain) {
                *v += sample * g;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unison_companions_follow_each_oscillator_and_default_to_octaves() {
        let mut k = Patch::default().knobs;
        for j in 0..3 {
            k[POSITIONS[j] + 4] = 1.;
            for (upper, keys, hz) in [(false, LOWER[j], 220.), (true, UPPER[j], 880.)] {
                let mut c = Companion::default();
                c.prepare(j, upper, 0., &k, 96000., [0.; 3]);
                assert_eq!(c.step, 0.);
                k[keys[0]] = 1.;
                c.prepare(j, upper, 0., &k, 96000., [0.; 3]);
                assert!((c.step * 96000. - hz).abs() < 0.001);
                let mut pair = [0.; 2];
                c.add(&mut pair);
                assert!(pair[0] + pair[1] > 0.);
            }
        }
    }
}
