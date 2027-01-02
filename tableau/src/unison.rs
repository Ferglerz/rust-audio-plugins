//! Each voice card has a signed coefficient inside its row's spread.
//! Oscillator pitch/pan/level rows are per-oscillator; Amp timing is shared;
//! Filter cutoff spread is per-filter (F1, F2, F3).
use crate::{engine::POLYPHONY, patch::*};
use serde::{Deserialize, Serialize};
use std::f32::consts::{FRAC_PI_2, TAU};

/// 0..=8: osc 0..3 x (Pitch, Pan, Level) for notes
/// 9: Amp timing (241)
/// 10..=12: Filter 1/2/3 cutoff spread (FILTER_SPREAD[0..3])
/// 13..=21: osc 0..3 x (Pitch, Pan, Level) for unison stack lanes
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Offsets([[f32; POLYPHONY]; 22]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpreadRow {
    Osc { osc: usize, row: usize, stack: bool },
    AmpTiming,
    FilterCutoff(usize),
}

impl SpreadRow {
    pub fn key(self) -> usize {
        match self {
            Self::Osc { osc, row, .. } => {
                let keys = VARIATION[osc];
                [keys[2], keys[4], keys[5]][row]
            }
            Self::AmpTiming => 241,
            Self::FilterCutoff(j) => FILTER_SPREAD[j],
        }
    }

    pub fn is_level(self) -> bool {
        matches!(self, Self::Osc { row: 2, .. })
    }

    fn slot(self) -> usize {
        match self {
            Self::Osc { osc, row, stack: false } => osc * 3 + row,
            Self::AmpTiming => 9,
            Self::FilterCutoff(j) => 10 + j,
            Self::Osc { osc, row, stack: true } => 13 + osc * 3 + row,
        }
    }
}

pub fn pattern(voice: usize) -> f32 {
    ((voice as f32 + 1.) * 2.4).sin()
}

pub fn baseline(target: SpreadRow, voice: usize) -> f32 {
    let seed = match target {
        SpreadRow::Osc { stack: true, .. } => voice + POLYPHONY,
        SpreadRow::FilterCutoff(j) => voice + j * 5,
        _ => voice,
    };
    let p = pattern(seed);
    if target.is_level() {
        -p.abs()
    } else {
        p
    }
}

impl Offsets {
    pub fn coeff(&self, target: SpreadRow, voice: usize) -> f32 {
        let hi = if target.is_level() { 0. } else { 1. };
        (baseline(target, voice) + self.0[target.slot()][voice]).clamp(-1., hi)
    }

    pub fn set_row(&mut self, target: SpreadRow, voice: usize, value: f32) {
        let hi = if target.is_level() { 0. } else { 1. };
        self.0[target.slot()][voice] = value.clamp(-1., hi) - baseline(target, voice);
    }
}

// Units are semitones, normalized pan, amplitude, envelope and cutoff travel.
pub fn osc_range(k: &[f32; N], osc: usize, row: usize) -> f32 {
    let v = k[SpreadRow::Osc { osc, row, stack: false }.key()];
    match row {
        0 => v * 0.32,
        1 => v * 0.5,
        _ => v * 0.6,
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
        let timing = k[241] * 0.12 * offsets.coeff(SpreadRow::AmpTiming, voice);
        if timing != 0. {
            for a in CONTOURS {
                for key in [a, a + 1, a + 3] {
                    k[key] = (k[key] + timing).clamp(0., 1.);
                }
            }
        }
        for j in 0..FILTERS {
            let spread = k[FILTER_SPREAD[j]];
            if spread != 0. {
                let delta = spread * 0.09 * offsets.coeff(SpreadRow::FilterCutoff(j), voice);
                k[FILTER_KEYS[j]] = (k[FILTER_KEYS[j]] + delta).clamp(0., 1.);
            }
        }
        std::array::from_fn(|osc| {
            let [depth, random, _, _, _, _, rate] = VARIATION[osc];
            self.phases[osc] = (self.phases[osc] + dt * (0.05 + k[rate] * 1.8)).fract();
            let mut response = Response {
                motion: k[depth] * 0.4,
                phase: self.phases[osc] * TAU,
                scatter: k[random] * 0.35,
                onset: age as f32 * 3.71,
                ranges: std::array::from_fn(|row| osc_range(k, osc, row)),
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
        let mut out = std::array::from_fn(|row| {
            self.ranges[row] * offsets.coeff(SpreadRow::Osc { osc, row, stack }, index)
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
