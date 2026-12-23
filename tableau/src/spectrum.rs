//! Wavetable authoring. Only the resulting octave tables reach the voice loop.
use crate::waves::LEN;
use rustfft::{num_complex::Complex32 as Bin, FftPlanner};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

pub const PARTIALS: usize = 256;
pub const PAGE: usize = 32;

#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
pub enum Transform {
    #[default]
    Stretch,
    Shift,
    Smear,
    Skew,
    Odd,
    Comb,
}
impl Transform {
    // Positive bins only. The inverse restores conjugate symmetry.
    pub fn apply(self, bins: &[Bin]) -> Vec<Bin> {
        let mut out = vec![Bin::default(); PARTIALS + 1];
        for h in 1..=PARTIALS {
            let x = bins[h];
            match self {
                Self::Stretch | Self::Skew | Self::Shift => {
                    let dest = match self {
                        Self::Stretch => (h as f32).powf(1.36).round() as usize,
                        Self::Skew => (h as f32).powf(0.72).round() as usize,
                        _ if h == 1 => 1,
                        _ => h + 7,
                    };
                    if dest <= PARTIALS {
                        out[dest] += x;
                    }
                }
                Self::Smear => {
                    for (offset, gain) in [0.2, 0.55, 1., 0.55, 0.2].into_iter().enumerate() {
                        if (3..=PARTIALS + 2).contains(&(h + offset)) {
                            out[h + offset - 2] += x * gain;
                        }
                    }
                }
                Self::Odd => {
                    if h % 2 == 1 {
                        out[h] = x;
                    }
                }
                Self::Comb => {
                    if h % 4 == 1 {
                        out[h] = x;
                    }
                }
            }
        }
        out
    }
}

pub struct Spectrum(Vec<Bin>);
impl Spectrum {
    pub fn read(row: &[f32]) -> Self {
        let mut bins: Vec<_> = row.iter().map(|&x| Bin::new(x, 0.)).collect();
        FftPlanner::new().plan_fft_forward(LEN).process(&mut bins);
        bins.truncate(LEN / 2 + 1);
        Self(bins)
    }
    pub fn value(&self, h: usize, phase: bool) -> f32 {
        let z = self.0[h];
        if phase {
            if z.norm() < 0.0001 {
                0.
            } else {
                z.arg() / PI
            }
        } else {
            (z.norm() * (2. / LEN as f32)).sqrt().min(1.)
        }
    }
    pub fn stroke(&mut self, phase: bool, from: (usize, f32), to: (usize, f32)) {
        for h in from.0.min(to.0)..=from.0.max(to.0) {
            let t = if from.0 == to.0 {
                1.
            } else {
                h.abs_diff(from.0) as f32 / from.0.abs_diff(to.0) as f32
            };
            let v = from.1 + (to.1 - from.1) * t;
            let z = &mut self.0[h];
            *z = if phase {
                Bin::from_polar(z.norm(), v * PI)
            } else {
                let angle = if z.norm() < 0.0001 {
                    -PI * 0.5
                } else {
                    z.arg()
                };
                Bin::from_polar(v * v * (LEN / 2) as f32, angle)
            };
        }
    }
    pub fn cycle(&self) -> Vec<f32> {
        let mut bins = vec![Bin::default(); LEN];
        for (h, &x) in self.0.iter().enumerate().skip(1) {
            bins[h] = x;
            bins[LEN - h] = x.conj();
        }
        FftPlanner::new().plan_fft_inverse(LEN).process(&mut bins);
        let peak = bins.iter().fold(LEN as f32, |p, x| p.max(x.re.abs()));
        bins.iter().map(|x| x.re / peak).collect()
    }
    pub fn bake(row: &[f32], mode: Transform) -> Vec<f32> {
        Self(mode.apply(&Self::read(row).0)).cycle()
    }
    pub fn tween(rows: &mut [Vec<f32>]) {
        let a = Self::read(&rows[0]);
        let last = rows.len() - 1;
        let b = Self::read(&rows[last]);
        for (j, row) in rows.iter_mut().enumerate().take(last).skip(1) {
            let t = j as f32 / last as f32;
            let bins =
                a.0.iter()
                    .zip(&b.0)
                    .map(|(&x, &y)| {
                        let start = if x.norm() < 0.0001 { y.arg() } else { x.arg() };
                        let end = if y.norm() < 0.0001 { start } else { y.arg() };
                        let delta = (end - start + PI).rem_euclid(TAU) - PI;
                        Bin::from_polar(x.norm() * (1. - t) + y.norm() * t, start + delta * t)
                    })
                    .collect();
            *row = Self(bins).cycle();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tone(h: usize, angle: f32) -> Vec<f32> {
        (0..LEN)
            .map(|i| 0.5 * (TAU * h as f32 * i as f32 / LEN as f32 + angle).cos())
            .collect()
    }

    #[test]
    fn partial_edits_and_transforms() {
        let row = tone(4, 0.5);
        let mut s = Spectrum::read(&row);
        s.stroke(false, (7, 0.5), (5, 0.));
        s.stroke(true, (7, -0.75), (7, -0.75));
        let restored = Spectrum::read(&s.cycle());
        assert!((restored.value(7, true) + 0.75).abs() < 1e-5);
        assert!((restored.value(6, false) - 0.25).abs() < 1e-5);
        assert!((restored.value(4, false).powi(2) - 0.5).abs() < 1e-5);
        for (mode, h) in [
            (Transform::Shift, 11),
            (Transform::Stretch, 7),
            (Transform::Skew, 3),
            (Transform::Smear, 5),
        ] {
            let baked = Spectrum::read(&Spectrum::bake(&row, mode));
            assert!(baked.value(h, false) > 0.4, "{mode:?}");
        }
        for mode in [Transform::Odd, Transform::Comb] {
            assert!(Spectrum::bake(&row, mode).iter().all(|x| x.abs() < 1e-5));
        }
    }
    #[test]
    fn tween_crosses_phase_boundary_without_cancellation() {
        let mut rows = vec![tone(1, PI * 0.9); 5];
        rows[4] = tone(1, -PI * 0.9);
        let original = rows.clone();
        Spectrum::tween(&mut rows);
        assert_eq!(rows[0], original[0]);
        assert_eq!(rows[4], original[4]);
        assert!((rows[2][0] + 0.5).abs() < 1e-5);
    }
}
