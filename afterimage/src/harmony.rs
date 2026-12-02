//! Selective loss inside the late reverb. Only a stable change of pitches
//! arms a cut; silence and broadband input do not constitute a new chord.
use crate::{analysis::PEAKS, memory::nearby};
use pleasant_dsp::filters::{BiquadCoefficients, BiquadKind};

#[derive(Clone, Copy, Default)]
struct Cut {
    hz: f32,
    depth: f32,
    remaining: f32,
    b0: f32,
    a1: f32,
    a2: f32,
    z1: [f32; 8],
    z2: [f32; 8],
}

pub struct Harmony {
    rate: f32,
    smoothing: f32,
    chord: [f32; PEAKS],
    candidate: [f32; PEAKS],
    settled: f32,
    cuts: [Cut; PEAKS],
    active: bool,
}

fn contains(chord: &[f32; PEAKS], pitch: f32) -> bool {
    chord.iter().any(|&hz| hz > 0. && nearby(hz, pitch))
}
fn same(a: &[f32; PEAKS], b: &[f32; PEAKS]) -> bool {
    a.iter().filter(|&&f| f > 0.).all(|&f| contains(b, f))
        && b.iter().filter(|&&f| f > 0.).all(|&f| contains(a, f))
}

impl Harmony {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            smoothing: 1. - pleasant_dsp::envelope::coefficient(0.11, 1. / rate as f64) as f32,
            chord: [0.; PEAKS],
            candidate: [0.; PEAKS],
            settled: 0.,
            cuts: [Cut::default(); PEAKS],
            active: false,
        }
    }

    pub fn observe(&mut self, pitches: [f32; PEAKS], dt: f32) {
        for cut in &mut self.cuts {
            cut.remaining = (cut.remaining - dt).max(0.);
            if pitches[0] == 0. || contains(&pitches, cut.hz) {
                cut.remaining = 0.;
            }
        }
        if pitches[0] == 0. {
            self.candidate = [0.; PEAKS];
            self.settled = 0.;
            return;
        }
        if !same(&pitches, &self.candidate) {
            self.settled = 0.;
        }
        self.candidate = pitches;
        self.settled += dt;
        if self.settled < 0.055 {
            return;
        }
        for hz in self.chord {
            if hz == 0. || contains(&pitches, hz) {
                continue;
            }
            if let Some(cut) = self.cuts.iter_mut().find(|c| c.hz > 0. && nearby(c.hz, hz)) {
                cut.remaining = 1.4;
            } else if let Some(cut) = self.cuts.iter_mut().find(|c| c.hz == 0.) {
                let c = BiquadCoefficients::design(
                    BiquadKind::BandPass,
                    hz as f64,
                    0.,
                    13.,
                    self.rate as f64,
                );
                *cut = Cut {
                    hz,
                    remaining: 1.4,
                    b0: c.b[0] as f32,
                    a1: c.a[0] as f32,
                    a2: c.a[1] as f32,
                    ..Default::default()
                };
            }
        }
        self.chord = pitches;
        self.active = self.cuts.iter().any(|c| c.hz > 0.);
    }

    pub fn damp(&mut self, feedback: &mut [f32; 8]) {
        if !self.active {
            return;
        }
        self.active = false;
        for c in &mut self.cuts {
            if c.hz == 0. {
                continue;
            }
            let target = if c.remaining > 0. { 0.18 } else { 0. };
            c.depth += self.smoothing * (target - c.depth);
            if target == 0. && c.depth < 0.0001 {
                c.hz = 0.;
                continue;
            }
            self.active = true;
            for (i, x) in feedback.iter_mut().enumerate() {
                let band = c.b0 * *x + c.z1[i];
                c.z1[i] = crate::flush_tiny(c.z2[i] - c.a1 * band);
                c.z2[i] = crate::flush_tiny(-c.b0 * *x - c.a2 * band);
                *x -= c.depth * band;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saturated_damping_bank_remains_stable_across_chord_changes() {
        let mut harmony = Harmony::new(48000.);
        for base in [200., 400., 800.] {
            harmony.observe(std::array::from_fn(|i| base + 15. * i as f32), 0.06);
        }
        assert_eq!(harmony.cuts.iter().filter(|c| c.hz > 0.).count(), PEAKS);
        let mut feedback = [0.5; 8];
        for _ in 0..2048 {
            harmony.damp(&mut feedback);
        }
        assert!(feedback.iter().all(|v| v.is_finite() && v.abs() <= 1.));
    }
}
