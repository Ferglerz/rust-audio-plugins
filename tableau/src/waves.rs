//! The plots and the oscillators use the same phase-aligned tables.
use crate::spectrum::Transform;
use std::{f32::consts::TAU, sync::OnceLock};

pub const LEN: usize = 1024;
const LEVELS: usize = 9;
pub const FRAMES: usize = 5;
type Cycle = [f32; LEN + 1];

/// Move the halfway point of the cycle while leaving the accumulator and
/// hard-sync timing alone. Limit either half to at least 10% of a period.
#[derive(Clone, Copy)]
pub(crate) struct Symmetry {
    pivot: f32,
    first: f32,
    second: f32,
}

impl Default for Symmetry {
    fn default() -> Self {
        Self::new(0.5)
    }
}

impl Symmetry {
    pub fn new(amount: f32) -> Self {
        let pivot = 0.5 + 0.8 * (amount.clamp(0., 1.) - 0.5);
        Self {
            pivot,
            first: 0.5 / pivot,
            second: 0.5 / (1. - pivot),
        }
    }

    #[inline(always)]
    pub fn phase(self, phase: f32) -> f32 {
        if self.pivot == 0.5 {
            phase
        } else if phase < self.pivot {
            phase * self.first
        } else {
            1. - (1. - phase) * self.second
        }
    }

    pub fn peak_rate(self) -> f32 {
        self.first.max(self.second)
    }
}

pub struct Tables(Vec<Cycle>, usize);

impl Tables {
    pub fn cycle(&self, bank: usize, frame: usize) -> &[f32] {
        &self.0[(bank * FRAMES + frame) * LEVELS + LEVELS - 1][..LEN]
    }

    pub fn from_cycles(cycles: &[Vec<f32>], transform: Transform) -> Self {
        let mut tables = Tables(Vec::with_capacity(cycles.len() * LEVELS * 2), cycles.len());
        for row in cycles {
            tables.append(row, None);
        }
        for row in cycles {
            tables.append(row, Some(transform));
        }
        tables
    }

    // Stretch the frequency axis of the upper partials while retaining the
    // fundamental and complex phase. Bake both endpoints into octave levels.
    fn append(&mut self, row: &[f32], transform: Option<Transform>) {
        use rustfft::{num_complex::Complex, FftPlanner};
        let mut planner = FftPlanner::<f32>::new();
        let mut bins: Vec<_> = row.iter().map(|&v| Complex::new(v, 0.)).collect();
        planner.plan_fft_forward(LEN).process(&mut bins);
        if let Some(mode) = transform {
            bins = mode.apply(&bins);
        }
        let inverse = planner.plan_fft_inverse(LEN);
        for level in 0..LEVELS {
            let mut out = vec![Complex::default(); LEN];
            for dest in 1..=1 << level {
                let bin = bins[dest];
                out[dest] = bin;
                out[LEN - dest] = bin.conj();
            }
            inverse.process(&mut out);
            let peak = out
                .iter()
                .fold(LEN as f32 * 0.1, |peak, n| peak.max(n.re.abs()));
            self.0.push(std::array::from_fn(|i| out[i % LEN].re / peak));
        }
    }
}

fn harmonic(bank: usize, frame: usize, h: usize) -> f32 {
    let n = h as f32;
    match (bank, frame) {
        (0, 0) => (h == 1) as u8 as f32,
        (0, 1) if h % 2 == 1 => (if h % 4 == 1 { 1. } else { -1. }) / (n * n),
        (0, 1) => 0.,
        (0, 2) => {
            if h % 2 == 1 {
                1. / n
            } else {
                0.
            }
        }
        (0, 3) => 1. / n,
        (0, _) => (n * 0.47).sin() / n,
        (1, 0) => match h {
            1 => 1.,
            2 => 0.52,
            4 => 0.12,
            _ => 0.,
        },
        (1, 1) => match h {
            1 => 1.,
            3 => -0.45,
            7 => 0.18,
            10 => 0.07,
            _ => 0.,
        },
        (1, 2) => (0.65 + 2.5 * (-0.38 * (n - 5.).powi(2)).exp()) / n.powf(1.32),
        (1, 3) => {
            if h % 3 == 1 {
                1. / n.sqrt()
            } else {
                0.
            }
        }
        (2, _) => {
            if h == 1 {
                1.
            } else {
                ((n * (frame + 1) as f32 * 0.63).cos() * 0.5 + 0.5)
                    * (-0.12 * (n - (3 + frame * 3) as f32).powi(2)).exp()
                    * 0.84
            }
        }
        _ => (0.65 + 3. * (n * 0.23).sin().powi(8)) / n.powf(1.18),
    }
}

pub fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut data = Vec::with_capacity(6 * FRAMES * LEVELS);
        let sine: [f32; LEN] = std::array::from_fn(|i| (TAU * i as f32 / LEN as f32).sin());
        for bank in 0..3 {
            for frame in 0..FRAMES {
                let mut wave = [0.; LEN + 1];
                for h in 1..=1 << (LEVELS - 1) {
                    let gain = harmonic(bank, frame, h);
                    for (i, y) in wave.iter_mut().enumerate() {
                        *y += gain * sine[(i * h) % LEN];
                    }
                    if h.is_power_of_two() {
                        let peak = wave.iter().fold(0_f32, |a, &y| a.max(y.abs()));
                        data.push(wave.map(|x| x / peak.max(0.01)));
                    }
                }
            }
        }
        let mut tables = Tables(data, FRAMES);
        for bank in 0..3 {
            for frame in 0..FRAMES {
                let row = tables.cycle(bank, frame).to_vec();
                tables.append(&row, Some(Transform::Stretch));
            }
        }
        tables
    })
}

#[derive(Default, Clone, Copy)]
pub struct Wave {
    position: f32,
    first: usize,
    blend: f32,
    brightness: f32,
}

impl Wave {
    #[inline(always)]
    pub fn in_bank(mut self, bank: usize, tables: &Tables) -> Self {
        if tables.1 != FRAMES {
            let p = self.position.clamp(0., 1.) * (tables.1 - 1) as f32;
            let frame = (p as usize).min(tables.1 - 2);
            self.first = frame * LEVELS + self.first % LEVELS;
            self.blend = p - frame as f32;
        }
        Self {
            first: self.first + bank * FRAMES * LEVELS,
            ..self
        }
    }

    pub fn new(bank: usize, position: f32, hz: f32, sample_rate: f32) -> Self {
        let p = position.clamp(0., 1.) * (FRAMES - 1) as f32;
        let frame = (p as usize).min(FRAMES - 2);
        // Fade in each octave only when its highest partial fits below Nyquist.
        let level = ((0.48 * sample_rate / hz).log2() - 1.).clamp(0., (LEVELS - 1) as f32);
        let index = (level as usize).min(LEVELS - 2);
        Self {
            position,
            first: (bank * FRAMES + frame) * LEVELS + index,
            blend: p - frame as f32,
            brightness: level - index as f32,
        }
    }

    #[inline(always)]
    pub fn warped(self, tables: &Tables, phase: f32, spectral: f32, warp: f32) -> f32 {
        let phase = phase + warp * 0.95 * phase * (1. - phase);
        // Both spectral endpoints use the same adjacent phase samples.
        // At the cycle boundary the integer wraps and the fractional part is zero.
        let x = phase * LEN as f32;
        let index = x as usize;
        let t = x - index as f32;
        let j = index % LEN;
        let a = self.at(tables, j, t);
        if spectral <= 0. {
            return a;
        }
        let stretched = Self {
            first: self.first + tables.0.len() / 2,
            ..self
        };
        a + spectral * (stretched.at(tables, j, t) - a)
    }

    #[inline(always)]
    fn at(self, tables: &Tables, j: usize, t: f32) -> f32 {
        let sample = |index: usize| {
            let cycle = &tables.0[index];
            cycle[j] + t * (cycle[j + 1] - cycle[j])
        };
        let read = |i| {
            let lower = sample(i);
            lower + self.brightness * (sample(i + 1) - lower)
        };
        let a = read(self.first);
        a + self.blend * (read(self.first + LEVELS) - a)
    }
}

#[inline(always)]
pub fn lfo(phase: f32, shape: f32) -> f32 {
    let tri = 1. - 4. * ((phase + 0.25).fract() - 0.5).abs();
    let saw = 2. * (phase + 0.5).fract() - 1.;
    let x = shape * 3.;
    if x < 1. {
        let sine = crate::studio::sin_turns(phase);
        sine + x * (tri - sine)
    } else if x < 2. {
        tri + (x - 1.) * (saw - tri)
    } else {
        saw + (x - 2.) * ((if phase < 0.5 { 1. } else { -1. }) - saw)
    }
}

// A power-of-two period permits exact binary reduction without fmod.
#[inline(always)]
pub(crate) fn fold(y: f32) -> f32 {
    let z = y + 1.;
    let r = z - (z * 0.25).trunc() * 4.;
    1. - ((if r < 0. { r + 4. } else { r }) - 2.).abs()
}

/// All curves are odd functions. The dry endpoint is an exact bypass.
/// The fold uses a bounded triangle so overdriving a resonant filter stays finite.
#[inline(always)]
pub fn shape(x: f32, drive: f32, curve: f32, bridge: f32) -> f32 {
    if drive <= 0. {
        return x;
    }
    let y = x * (1. + 8. * drive * drive);
    let hard = y.clamp(-1., 1.);
    let wet = if bridge > 0. {
        let [a, b, c] = shape_weights(curve, bridge);
        a * (y / (1. + y.abs())) + b * hard + c * fold(y)
    } else if curve < 0.5 {
        let soft = y / (1. + y.abs());
        soft + curve * 2. * (hard - soft)
    } else {
        hard + (curve * 2. - 1.) * (fold(y) - hard)
    };
    x + (wet - x) * (drive * 3.).min(1.)
}

// At X, interpolate vertically between the original Soft–Clip–Fold edge
// and the straight Soft–Fold edge. All modulation stays inside the triangle.
#[inline(always)]
pub fn shape_weights(x: f32, bridge: f32) -> [f32; 3] {
    let half_clip = x.min(1. - x) * (1. - bridge);
    [1. - x - half_clip, 2. * half_clip, x - half_clip]
}
