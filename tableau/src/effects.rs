//! One stereo insert chain after the oversampled voices. Delay storage is
//! allocated during initialization. Resetting a line invalidates its history.
use crate::input::{InputDesign, ScSource, SpectralMode};
use crate::patch::*;
use pleasant_dsp::filters::BiquadCoefficients;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

mod analog_chorus;
mod spectral_bloom;
mod stereoizer;
mod voice_fx;
pub(crate) use analog_chorus::sweep as analog_chorus_sweep;
use analog_chorus::AnalogChorus;
use spectral_bloom::SpectralBloom;
use stereoizer::Stereoizer;
pub use voice_fx::{
    FxCouplingDisplay, VoiceCoupling, HALO_BIT, SUSTAINER_BIT, SYMPATHY_BIT, VINTAGE_BIT,
};
use voice_fx::{PadHalo, Sustainer, Sympathy, Vintage};

pub const BANDS: usize = 24;
pub const TITLES: [&str; UNITS] = [
    "Chorus",
    "Phaser",
    "Flanger",
    "Delay",
    "Reverb",
    "Compressor",
    "SC Comp",
    "Vocoder",
    "Spectral",
    "Waveshaper",
    "Stereoizer",
    "Pad Halo",
    "Vintage",
    "Sympathy",
    "Sustainer",
];
pub const LABELS: [[&str; 6]; UNITS] = [
    ["Rate", "Depth", "Tap delay", "Stereo", "Feedback", "Mix"],
    ["Sweep rate", "Sweep", "Center", "Phase", "Resonance", "Mix"],
    ["Rate", "Excursion", "Comb delay", "Phase", "Regen", "Mix"],
    [
        "Time",
        "Feedback",
        "Ping-pong",
        "Low cut",
        "High cut",
        "Mix",
    ],
    ["Size", "Decay", "Damping", "Width", "Pre-delay", "Mix"],
    ["Threshold", "Ratio", "Attack", "Release", "Makeup", "Mix"],
    ["Threshold", "Ratio", "Attack", "Release", "SC HPF", "Mix"],
    ["Formant", "Attack", "Release", "Sibilance", "Freeze", "Mix"],
    ["Amount", "Tilt", "Attack", "Release", "Smooth", "Mix"],
    ["Pre gain", "Bias", "Asymmetry", "Crush", "Output", "Mix"],
    ["Delay", "High pass", "Spread", "Width", "Tone", "Mix"],
    ["Bandwidth", "Spread", "Diffusion", "Tilt", "Stereo", "Mix"],
    ["Drift", "Tolerance", "Warmth", "Flutter", "Age", "Mix"],
    ["Couple", "Harmonic", "Damp", "Feedback", "Width", "Mix"],
    ["Drive", "Harmonic", "Bloom", "Threshold", "Tone", "Mix"],
];
pub const ANALOG_CHORUS_LABELS: [&str; 6] = ["Rate", "Depth", "Color", "Width", "Noise", "Mix"];
pub const EQ_LABELS: [&str; 6] = ["Bass", "Frequency", "Gain", "Q", "Treble", "Mix"];

pub const CHORUS: usize = 0;
pub const PHASER: usize = 1;
pub const FLANGER: usize = 2;
pub const DELAY: usize = 3;
pub const REVERB: usize = 4;
pub const COMP: usize = 5;
pub const SC_COMP: usize = 6;
pub const VOCODER: usize = 7;
pub const SPECTRAL: usize = 8;
pub const SHAPER: usize = 9;
pub const STEREOIZER: usize = 10;
pub const PAD_HALO: usize = 11;
pub const VINTAGE: usize = 12;
pub const SYMPATHY: usize = 13;
pub const SUSTAINER: usize = 14;
pub const POWER: usize = 6;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChorusMode {
    #[default]
    Modern,
    AnalogI,
    AnalogII,
    AnalogDual,
}

impl ChorusMode {
    pub const ALL: [Self; 4] = [
        Self::Modern,
        Self::AnalogI,
        Self::AnalogII,
        Self::AnalogDual,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Modern => "Modern",
            Self::AnalogI => "Analog I",
            Self::AnalogII => "Analog II",
            Self::AnalogDual => "Analog Dual",
        }
    }

    pub fn analog_index(self) -> Option<usize> {
        match self {
            Self::Modern => None,
            Self::AnalogI => Some(0),
            Self::AnalogII => Some(1),
            Self::AnalogDual => Some(2),
        }
    }
}

pub fn unit_label(unit: usize, col: usize, mode: ChorusMode) -> &'static str {
    if unit == CHORUS && mode != ChorusMode::Modern {
        ANALOG_CHORUS_LABELS[col]
    } else {
        LABELS[unit][col]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(from = "[usize;UNITS]")]
pub struct Order([usize; UNITS]);
impl Default for Order {
    fn default() -> Self {
        Self([
            CHORUS, PHASER, FLANGER, DELAY, REVERB, COMP, SC_COMP, VOCODER, SPECTRAL, SHAPER,
            STEREOIZER, PAD_HALO, VINTAGE, SYMPATHY, SUSTAINER,
        ])
    }
}
impl From<[usize; UNITS]> for Order {
    fn from(ids: [usize; UNITS]) -> Self {
        if (0..UNITS).all(|i| ids.contains(&i)) {
            Self(ids)
        } else {
            Self::default()
        }
    }
}
impl Order {
    pub fn ids(self) -> [usize; UNITS] {
        self.0
    }
    pub fn slot(self, unit: usize) -> usize {
        self.0.iter().position(|&u| u == unit).unwrap()
    }
    pub fn move_to(&mut self, from: usize, to: usize) {
        if from < to {
            self.0[from..=to].rotate_left(1);
        } else {
            self.0[to..=from].rotate_right(1);
        }
    }
}

type Pair = [f32; 2];
type Params = [f32; STRIDE];

pub(crate) fn eq_scale(index: usize, x: f32) -> f32 {
    match index {
        0 | 2 | 4 => 30. * (x - 0.5),
        1 => 60. * 200f32.powf(x),
        3 => 0.25 * 32f32.powf(x),
        _ => x,
    }
}

pub fn eq_readout(index: usize, x: f32) -> String {
    let v = eq_scale(index, x);
    match index {
        POWER if x == 0. => "Off".into(),
        POWER if x == 1. => "On".into(),
        0 | 2 | 4 => format!("{v:+.1} dB"),
        1 if v >= 1000. => format!("{:.2} k", v * 0.001),
        1 => format!("{v:.0} Hz"),
        3 => format!("{v:.2}"),
        _ => format!("{:.0}%", 100. * v),
    }
}

pub(crate) fn scale_analog_chorus(index: usize, x: f32) -> f32 {
    match index {
        // Rate multiplier (0.50x .. 2.00x)
        0 => (2. * x - 1.).exp2(),
        // Depth excursion scale, leaving at least 0.27 ms of delay at max excursion.
        1 => (2. * x).min(0.25 + 1.5 * x),
        // BBD anti-aliasing / reconstruction Color cutoff (2.2 kHz .. 17.6 kHz)
        2 => 2200. * 8f32.powf(x),
        _ => x,
    }
}

pub(crate) fn scale(unit: usize, index: usize, x: f32) -> f32 {
    match (unit, index) {
        (STEREOIZER, 0) => 2. + 33. * x,
        (STEREOIZER, 1) => 40. * 50f32.powf(x),
        (STEREOIZER, 3) => 2. * x,
        (STEREOIZER, 4) => 1000. * 18f32.powf(x),
        (CHORUS | PHASER | FLANGER, 0) => 0.04 * 200f32.powf(x),
        (CHORUS, 2) => 8. + 22. * x,
        (PHASER, 2) => 80. * 64f32.powf(x),
        (FLANGER, 2) => 0.25 + 7.75 * x,
        (CHORUS | PHASER, 4) => 0.82 * x,
        (FLANGER, 4) => 0.9 * (2. * x - 1.),
        (DELAY, 0) => 10. * 200f32.powf(x),
        (DELAY, 1) => 0.93 * x,
        (DELAY, 3) => 20. * 40f32.powf(x),
        (DELAY, 4) => 1000. * 18f32.powf(x),
        (REVERB, 1) => 0.25 * 48f32.powf(x),
        (REVERB, 4) => 150. * x,
        (COMP, 0) => 60. * (x - 1.),
        (COMP, 1) => 20f32.powf(x),
        (COMP, 2) => 0.2 * 500f32.powf(x),
        (COMP, 3) => 20. * 50f32.powf(x),
        (COMP, 4) => 18. * x,
        (SC_COMP, 0) => 60. * (x - 1.),
        (SC_COMP, 1) => 20f32.powf(x),
        (SC_COMP, 2) => 0.1 * 1000f32.powf(x),
        (SC_COMP, 3) => 10. * 100f32.powf(x),
        (SC_COMP, 4) => 20. * 200f32.powf(x),
        (VOCODER, 0) => 24. * (x - 0.5),
        (VOCODER, 1) => 1. * 150f32.powf(x),
        (VOCODER, 2) => 10. * 120f32.powf(x),
        (SHAPER, 0) => 1. + 8. * x,
        (SHAPER, 1) => 2. * x - 1.,
        (SHAPER, 4) => 2. * x,
        (SPECTRAL, 1) => 2. * x - 1.,
        (SPECTRAL, 2) => 1. * 150f32.powf(x),
        (SPECTRAL, 3) => 10. * 120f32.powf(x),
        (PAD_HALO, 3) => 2. * x - 1.,
        _ => x,
    }
}
// Inverse of patch::effect. Only the two insert blocks belong to the rack.
pub fn parameter(key: usize) -> Option<(usize, usize)> {
    let offset = match key {
        FX..GLIDE => key - FX,
        FX_EXT..FX_END => GLIDE - FX + (key - FX_EXT),
        _ => return None,
    };
    Some((offset / STRIDE, offset % STRIDE))
}

pub fn readout_with_mode(key: usize, x: f32, chorus_mode: ChorusMode) -> String {
    let Some((u, i)) = parameter(key) else {
        return format!("{:.0}%", 100. * x);
    };
    if u == CHORUS && chorus_mode != ChorusMode::Modern {
        let v = scale_analog_chorus(i, x);
        return match i {
            POWER if x == 0. => "Off".into(),
            POWER if x == 1. => "On".into(),
            0 | 1 => format!("{v:.2}×"),
            2 if v >= 1000. => format!("{:.2} k", v * 0.001),
            2 => format!("{v:.0} Hz"),
            _ => format!("{:.0}%", 100. * v),
        };
    }
    readout(key, x)
}

pub fn readout(key: usize, x: f32) -> String {
    let Some((u, i)) = parameter(key) else {
        return format!("{:.0}%", 100. * x);
    };
    let v = scale(u, i, x);
    match (u, i) {
        (_, POWER) if x == 0. => "Off".into(),
        (_, POWER) if x == 1. => "On".into(),
        (CHORUS | PHASER | FLANGER, 0) => format!("{v:.2} Hz"),
        (PHASER, 2) | (DELAY, 3 | 4) | (SC_COMP, 4) | (STEREOIZER, 1 | 4)
            if v >= 1000. =>
        {
            format!("{:.2} k", v * 0.001)
        }
        (PHASER, 2) | (DELAY, 3 | 4) | (SC_COMP, 4) | (STEREOIZER, 1 | 4) => {
            format!("{v:.0} Hz")
        }
        (FLANGER, 2) | (COMP | SC_COMP, 2) | (STEREOIZER, 0) if v < 10. => format!("{v:.2} ms"),
        (CHORUS | FLANGER, 2)
        | (DELAY, 0)
        | (REVERB, 4)
        | (COMP | SC_COMP | SPECTRAL, 2 | 3)
        | (VOCODER, 1 | 2)
        | (STEREOIZER, 0) => time_label(v),
        (PHASER | FLANGER, 3) => format!("{:.0}°", 180. * v),
        (REVERB, 1) => format!("{v:.2} s"),
        (COMP, 0 | 4) | (SC_COMP, 0) => format!("{v:+.1} dB"),
        (COMP | SC_COMP, 1) => format!("{v:.1}:1"),
        (VOCODER, 0) => format!("{v:+.1} st"),
        (SHAPER, 0 | 4) => format!("{v:.2}×"),
        (SHAPER, 1) | (SPECTRAL, 1) | (PAD_HALO, 3) => format!("{:+.0}%", v * 100.),
        _ => format!("{:.0}%", 100. * v),
    }
}

struct Line<const C: usize> {
    data: Vec<[f32; C]>,
    head: usize,
    valid: usize,
}
impl<const C: usize> Line<C> {
    fn new(samples: f32) -> Self {
        Self {
            data: vec![[0.; C]; samples.ceil() as usize + 3],
            head: 0,
            valid: 0,
        }
    }
    fn reset(&mut self) {
        self.valid = 0;
        self.head = 0;
    }
    fn read(&self, delay: f32, ch: usize) -> f32 {
        let t = delay.clamp(1., (self.data.len() - 2) as f32);
        let n = t as usize;
        if self.valid < n {
            return 0.;
        }
        let i = if self.head >= n {
            self.head - n
        } else {
            self.head + self.data.len() - n
        };
        let a = self.data[i][ch];
        let b = if self.valid == n {
            0.
        } else {
            self.data[if i == 0 { self.data.len() - 1 } else { i - 1 }][ch]
        };
        a + (b - a) * (t - n as f32)
    }
    fn push(&mut self, sample: [f32; C]) {
        self.data[self.head] = sample;
        self.valid = (self.valid + 1).min(self.data.len());
        self.head += 1;
        if self.head == self.data.len() {
            self.head = 0;
        }
    }
}

fn pole(hz: f32, sr: f32) -> f32 {
    1. - (-TAU * hz.min(sr * 0.45) / sr).exp()
}
fn follow(state: &mut f32, input: f32, a: f32) -> f32 {
    *state += a * (input - *state);
    *state
}
fn amp(db: f32) -> f32 {
    (db / 6.0206).exp2()
}

struct ModDelay {
    line: Line<2>,
    phase: f32,
}
impl ModDelay {
    fn new(rate: f32) -> Self {
        Self {
            line: Line::new(rate * 0.06),
            phase: 0.,
        }
    }
    fn tick(&mut self, x: Pair, p: Params, sr: f32, chorus: bool) -> Pair {
        let base = p[2] * sr * 0.001;
        let depth = base * p[1] * if chorus { 0.45 } else { 0.94 };
        let y = std::array::from_fn(|ch| {
            let phase = self.phase + ch as f32 * 0.5 * p[3];
            let tap = |phase: f32| {
                self.line
                    .read(base + depth * crate::studio::sin_turns(phase), ch)
            };
            if chorus {
                0.5 * (tap(phase) + tap(phase + 2.1 / TAU))
            } else {
                tap(phase)
            }
        });
        self.line.push(std::array::from_fn(|ch| {
            (x[ch] + p[4] * y[ch]).clamp(-6., 6.)
        }));
        self.phase = (self.phase + p[0] / sr).fract();
        y
    }
}

#[derive(Default)]
struct Phaser {
    stage: [[f32; 6]; 2],
    last: Pair,
    phase: f32,
}
impl Phaser {
    fn tick(&mut self, x: Pair, p: Params, sr: f32) -> Pair {
        for (ch, input) in x.into_iter().enumerate() {
            let sine = (TAU * self.phase + ch as f32 * PI * p[3]).sin();
            let hz = (p[2] * (p[1] * 3. * sine).exp2()).clamp(15., sr * 0.43);
            let g = (PI * hz / sr).tan();
            let a = (g - 1.) / (g + 1.);
            let mut v = (input + self.last[ch] * p[4]).clamp(-6., 6.);
            for state in &mut self.stage[ch] {
                let out = a * v + *state;
                *state = v - a * out;
                v = out;
            }
            self.last[ch] = v;
        }
        self.phase = (self.phase + p[0] / sr).fract();
        self.last
    }
}

struct Echo {
    line: Line<2>,
    bass: Pair,
    treble: Pair,
    time: f32,
}
impl Echo {
    fn new(rate: f32) -> Self {
        Self {
            line: Line::new(rate * 2.),
            bass: [0.; 2],
            treble: [0.; 2],
            time: 0.,
        }
    }
    fn tick(&mut self, x: Pair, p: Params) -> Pair {
        if self.line.valid == 0 {
            self.time = p[0];
        }
        let t = follow(&mut self.time, p[0], 0.003);
        let y: Pair = std::array::from_fn(|ch| {
            let wet = self.line.read(t, ch);
            let hp = wet - follow(&mut self.bass[ch], wet, p[3]);
            follow(&mut self.treble[ch], hp, p[4])
        });
        // At full ping-pong, launch the mid signal on the left. Crossfeed
        // alone would leave centered input centered for every repeat.
        let mid = 0.5 * (x[0] + x[1]);
        let launch = [x[0] + p[2] * (mid - x[0]), x[1] * (1. - p[2])];
        self.line.push(std::array::from_fn(|ch| {
            let feedback = y[ch] + p[2] * (y[1 - ch] - y[ch]);
            (launch[ch] + p[1] * feedback).clamp(-6., 6.)
        }));
        y
    }
}

// Eight unequal delays with an orthogonal Householder feedback matrix.
// Each line's attenuation is set by its length and the requested RT60.
const LENGTHS: [f32; 8] = [
    0.0199, 0.0241, 0.0277, 0.0307, 0.0331, 0.0379, 0.0419, 0.0463,
];
struct Room {
    pre: Line<2>,
    lines: [Line<1>; 8],
    times: [f32; 8],
    taps: [f32; 8],
    loss: [f32; 8],
    lp: [f32; 8],
    pre_time: f32,
}
impl Room {
    fn new(sr: f32) -> Self {
        Self {
            pre: Line::new(0.151 * sr),
            lines: LENGTHS.map(|s| Line::new(1.6 * s * sr)),
            times: [0.; 8],
            taps: [0.; 8],
            loss: [0.; 8],
            lp: [0.; 8],
            pre_time: 0.,
        }
    }
    fn prepare(&mut self, p: &mut Params, sr: f32) {
        for (i, length) in LENGTHS.into_iter().enumerate() {
            let seconds = length * (0.45 + p[0] * 1.1);
            self.times[i] = seconds * sr;
            self.loss[i] = (-6.907755 * seconds / p[1]).exp();
        }
        p[2] = pole(17500. * 0.04f32.powf(p[2]), sr);
        p[4] *= sr * 0.001;
    }
    fn tick(&mut self, x: Pair, p: Params) -> Pair {
        if self.pre.valid == 0 {
            self.pre_time = p[4];
            self.taps = self.times;
        }
        let t = follow(&mut self.pre_time, p[4], 0.003);
        let input: Pair =
            std::array::from_fn(|ch| if t < 1. { x[ch] } else { self.pre.read(t, ch) });
        self.pre.push(x);
        let mut sum = 0.;
        let mut side = 0.;
        for i in 0..8 {
            let t = follow(&mut self.taps[i], self.times[i], 0.003);
            let sample = self.lines[i].read(t, 0);
            let y = follow(&mut self.lp[i], sample, p[2]);
            sum += y;
            side += if i % 4 < 2 { y } else { -y };
        }
        for i in 0..8 {
            let injection = if i < 4 { input[i % 2] } else { -input[i % 2] };
            let v = injection * 0.5 + (self.lp[i] - sum * 0.25) * self.loss[i];
            self.lines[i].push([v.clamp(-8., 8.)]);
        }
        [0.35 * (sum + p[3] * side), 0.35 * (sum - p[3] * side)]
    }
    fn reset(&mut self) {
        self.pre.reset();
        for line in &mut self.lines {
            line.reset();
        }
        self.lp = [0.; 8];
    }
}

fn eq_bands(row: &[f32]) -> [pleasant_eq::BandSettings; 3] {
    use pleasant_eq::{BandSettings, EqShape::*};
    let shelf = std::f64::consts::FRAC_1_SQRT_2;
    let bands = [
        (LowShelf, 140., shelf),
        (
            Bell,
            eq_scale(1, row[1]) as f64,
            eq_scale(3, row[3]) as f64,
        ),
        (HighShelf, 5700., shelf),
    ];
    std::array::from_fn(|i| {
        let (shape, frequency_hz, q) = bands[i];
        BandSettings {
            shape,
            frequency_hz,
            q,
            gain_db: eq_scale(i * 2, row[i * 2]) as f64,
            ..Default::default()
        }
    })
}

pub struct EqResponse {
    sr: f32,
    bands: [BiquadCoefficients; 3],
}
impl EqResponse {
    pub fn new(row: &[f32], sr: f32) -> Self {
        Self {
            sr,
            bands: {
                eq_bands(row).map(|band| {
                    BiquadCoefficients::design(
                        band.shape.biquad_kind(),
                        band.frequency_hz,
                        band.gain_db,
                        band.q,
                        sr as f64,
                    )
                })
            },
        }
    }
    pub fn magnitude(&self, hz: f32, mix: f32) -> f32 {
        // Parallel dry/wet addition must include phase as well as gain.
        use rustfft::num_complex::Complex64;
        let bands = &self.bands;
        let z = Complex64::from_polar(1., -std::f64::consts::TAU * (hz / self.sr).min(0.49) as f64);
        let one = Complex64::new(1., 0.);
        let mut wet = one;
        for b in bands {
            wet *= (b.b[0] + z * (b.b[1] + z * b.b[2])) / (one + z * (b.a[0] + z * b.a[1]));
        }
        (one + (wet - one) * mix as f64).norm() as f32
    }
}

#[derive(Default)]
struct PleasantEq {
    bands: Option<[pleasant_eq::BandCoefficients; 3]>,
    last: [f32; 5],
    filters: [[[pleasant_dsp::filters::TransposedDirectForm2; 4]; 3]; 2],
}
impl PleasantEq {
    fn prepare(&mut self, row: &[f32], sr: f32) {
        if self.bands.is_some() && row[..5] == self.last {
            return;
        }
        self.last.copy_from_slice(&row[..5]);
        self.bands = Some(
            eq_bands(row).map(|band| pleasant_eq::BandCoefficients::prepare(&band, sr as f64)),
        );
    }
    fn reset(&mut self) {
        self.filters = Default::default();
    }
    fn tick(&mut self, input: Pair) -> Pair {
        let Some(bands) = &self.bands else {
            return input;
        };
        std::array::from_fn(|ch| {
            let mut v = input[ch] as f64;
            for (band, state) in bands.iter().zip(&mut self.filters[ch]) {
                v = band.process(state, v);
            }
            v as f32
        })
    }
}

/// Zero-allocation stereo 3-band EQ used for Flow Pre-FX / Post-FX buses
/// and Delay / Reverb wet-input Pre-EQ stages.
#[derive(Default)]
pub struct BusEq {
    eq: PleasantEq,
    smooth: [f32; STRIDE],
    mix: f32,
    running: bool,
    initialized: bool,
}

impl BusEq {
    pub fn reset(&mut self) {
        self.eq.reset();
        self.running = false;
        self.initialized = false;
        self.mix = 0.;
    }

    pub fn prepare(&mut self, k: &[f32; N], slot: EqBus, sr: f32) {
        let base = eq_base(slot);
        let smoothing = (8. / (sr * 0.004)).min(1.);
        let was_running = self.running;
        let mut changed = !self.initialized || !was_running;
        for (v, &target) in self.smooth.iter_mut().zip(&k[base..base + STRIDE]) {
            let next = if !self.initialized || (*v - target).abs() < 1e-5 {
                target
            } else {
                *v + smoothing * (target - *v)
            };
            if next != *v {
                *v = next;
                changed = true;
            }
        }
        let mix = (self.smooth[5] * self.smooth[POWER]).clamp(0., 1.);
        self.mix = mix;
        if mix <= 1e-6 {
            if was_running {
                self.eq.reset();
                self.running = false;
            }
            self.initialized = true;
            return;
        }
        self.running = true;
        if changed {
            self.eq.prepare(&self.smooth, sr);
        }
        self.initialized = true;
    }

    #[inline]
    pub fn tick(&mut self, input: Pair) -> Pair {
        if !self.running {
            return input;
        }
        let wet = self.eq.tick(input);
        let m = self.mix;
        std::array::from_fn(|ch| (input[ch] + m * (wet[ch] - input[ch])).clamp(-8., 8.))
    }
}
#[derive(Default)]
struct Compressor {
    gain_reduction: f32,
}
impl Compressor {
    fn tick(&mut self, x: Pair, p: Params) -> Pair {
        let peak = x[0].abs().max(x[1].abs()).max(1e-8);
        let over = (20. * peak.log10() - p[0]).max(0.);
        let target = over * (1. - 1. / p[1]);
        let speed = if target > self.gain_reduction {
            p[2]
        } else {
            p[3]
        };
        let gain = amp(p[4] - follow(&mut self.gain_reduction, target, speed));
        x.map(|v| v * gain)
    }
}

/// Zero-latency 24-band (12 in Eco) 4-pole cascaded SVF bandpass bank.
#[derive(Clone, Copy)]
struct BandCell {
    g: f32,
    k: f32,
    norm: f32,
    s: [[f32; 2]; 2], // 2 cascaded stages, each (s1, s2)
}
impl Default for BandCell {
    fn default() -> Self {
        Self {
            g: 0.1,
            k: 0.35,
            norm: 1.,
            s: [[0.; 2]; 2],
        }
    }
}
impl BandCell {
    #[inline]
    fn configure(&mut self, hz: f32, q: f32, sr: f32) {
        let g = (PI * (hz / sr).min(0.43)).tan();
        let k = 1. / q.max(0.5);
        self.g = g;
        self.k = k;
        self.norm = (1. + g * (g + k)).recip();
    }
    #[inline]
    fn reset(&mut self) {
        self.s = [[0.; 2]; 2];
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let mut v = x;
        for stage in &mut self.s {
            let hp = (v - (self.k + self.g) * stage[0] - stage[1]) * self.norm;
            let bp = self.g * hp + stage[0];
            stage[0] = self.g * hp + bp;
            let lp = self.g * bp + stage[1];
            stage[1] = self.g * bp + lp;
            v = bp * self.k;
        }
        v
    }
}

struct BandBank {
    cells: [[BandCell; BANDS]; 2],
    count: usize,
    last_eco: bool,
    configured: bool,
}
impl BandBank {
    fn new(sr: f32) -> Self {
        let mut bank = Self {
            cells: [[BandCell::default(); BANDS]; 2],
            count: BANDS,
            last_eco: false,
            configured: false,
        };
        bank.configure(sr, false);
        bank
    }
    fn configure(&mut self, sr: f32, eco: bool) {
        if self.configured && self.last_eco == eco {
            return;
        }
        self.configured = true;
        self.last_eco = eco;
        self.count = if eco { 12 } else { BANDS };
        let q = if eco { 2.8 } else { 4.8 };
        let lo = 80.0f32;
        let hi = 12000.0f32.min(sr * 0.42);
        let ratio = (hi / lo).max(1.1);
        for b in 0..self.count {
            let t = b as f32 / (self.count - 1).max(1) as f32;
            let hz = lo * ratio.powf(t);
            for ch in 0..2 {
                self.cells[ch][b].configure(hz, q, sr);
            }
        }
    }
    fn reset(&mut self) {
        for ch in &mut self.cells {
            for c in ch {
                c.reset();
            }
        }
    }
}

#[derive(Default)]
struct SidechainComp {
    hpf: Pair,
    detector: Pair,
    gain_reduction: f32,
}
impl SidechainComp {
    fn tick(
        &mut self,
        x: Pair,
        main_in: Pair,
        aux_in: Pair,
        p: Params,
        input: &InputDesign,
    ) -> Pair {
        let det = match input.sc_source {
            ScSource::Aux => aux_in,
            ScSource::Main => main_in,
            ScSource::SelfBus => x,
            ScSource::Both => [
                0.5 * (main_in[0] + aux_in[0]),
                0.5 * (main_in[1] + aux_in[1]),
            ],
        };
        self.detector = std::array::from_fn(|ch| {
            let lp = follow(&mut self.hpf[ch], det[ch], p[4]);
            det[ch] - lp
        });
        let peak = self.detector[0].abs().max(self.detector[1].abs()).max(1e-8);
        let over = (20. * peak.log10() - p[0]).max(0.);
        let target = over * (1. - 1. / p[1]);
        let speed = if target > self.gain_reduction {
            p[2]
        } else {
            p[3]
        };
        let gain = amp(-follow(&mut self.gain_reduction, target, speed));
        x.map(|v| v * gain)
    }
}

struct Vocoder {
    mod_bank: BandBank,
    car_bank: BandBank,
    env: [[f32; BANDS]; 2],
    frozen: [[f32; BANDS]; 2],
    sib_lp: Pair,
    display_bands: [f32; BANDS],
    display_frozen: [f32; BANDS],
}
impl Vocoder {
    fn new(sr: f32) -> Self {
        Self {
            mod_bank: BandBank::new(sr),
            car_bank: BandBank::new(sr),
            env: [[0.; BANDS]; 2],
            frozen: [[0.; BANDS]; 2],
            sib_lp: [0.; 2],
            display_bands: [0.; BANDS],
            display_frozen: [0.; BANDS],
        }
    }
    fn reset(&mut self) {
        self.mod_bank.reset();
        self.car_bank.reset();
        self.env = [[0.; BANDS]; 2];
        self.frozen = [[0.; BANDS]; 2];
        self.sib_lp = [0.; 2];
        self.display_bands = [0.; BANDS];
        self.display_frozen = [0.; BANDS];
    }
    fn tick(
        &mut self,
        x: Pair,
        main_in: Pair,
        aux_in: Pair,
        p: Params,
        sr: f32,
        input: &InputDesign,
        eco: bool,
    ) -> Pair {
        self.mod_bank.configure(sr, eco);
        self.car_bank.configure(sr, eco);
        let [carrier, modulator] = input.vocoder_routing.sources(x, main_in, aux_in);
        let count = self.mod_bank.count;
        let atk = p[1];
        let rel = p[2];
        let sib = p[3];
        let freeze = p[4].clamp(0., 1.);
        let shift = p[0] * (count as f32 / 24.) * 0.35; // semitones to band shift
        let sib_a = pole(4500., sr);
        let mono_mod = 0.5 * (modulator[0] + modulator[1]);
        let mut out = [0.; 2];
        let ch_count = if input.vocoder_stereo { 2 } else { 1 };
        for ch in 0..ch_count {
            let m_in = if input.vocoder_stereo {
                modulator[ch]
            } else {
                mono_mod
            };
            for b in 0..count {
                let mb = self.mod_bank.cells[ch][b].tick(m_in).abs() * 3.5;
                let e = &mut self.env[ch][b];
                let c = if mb > *e { atk } else { rel };
                *e += c * (mb - *e);
                let hold_rate = (1. - freeze) * 0.05;
                self.frozen[ch][b] += hold_rate * (*e - self.frozen[ch][b]);
            }
        }
        if !input.vocoder_stereo {
            self.env[1] = self.env[0];
            self.frozen[1] = self.frozen[0];
        }
        let norm = (count as f32 / 6.).sqrt().max(1.);
        for ch in 0..2 {
            let mut sum = 0.;
            for b in 0..count {
                let cb = self.car_bank.cells[ch][b].tick(carrier[ch]);
                let src = (b as f32 - shift).clamp(0., (count - 1) as f32);
                let i0 = src as usize;
                let i1 = (i0 + 1).min(count - 1);
                let frac = src - i0 as f32;
                let live_e = self.env[ch][i0] + (self.env[ch][i1] - self.env[ch][i0]) * frac;
                let frz_e =
                    self.frozen[ch][i0] + (self.frozen[ch][i1] - self.frozen[ch][i0]) * frac;
                let env = live_e + freeze * (frz_e - live_e);
                sum += cb * env.min(3.);
            }
            let m_src = if input.vocoder_stereo {
                modulator[ch]
            } else {
                mono_mod
            };
            let lp = follow(&mut self.sib_lp[ch], m_src, sib_a);
            let hp = m_src - lp;
            out[ch] = (sum * norm + hp * sib * 0.85).clamp(-6., 6.);
        }
        for b in 0..BANDS {
            let idx = (b * count / BANDS).min(count - 1);
            let e = 0.5 * (self.env[0][idx] + self.env[1][idx]);
            let f = 0.5 * (self.frozen[0][idx] + self.frozen[1][idx]);
            self.display_bands[b] = e.clamp(0., 1.);
            self.display_frozen[b] = f.clamp(0., 1.);
        }
        out
    }
}

struct SpectralCarver {
    synth_bank: BandBank,
    ext_bank: BandBank,
    ext_env: [[f32; BANDS]; 2],
    syn_env: [[f32; BANDS]; 2],
    bloom: SpectralBloom,
    last_mode: SpectralMode,
    display_bands: [f32; BANDS],
}
impl SpectralCarver {
    fn new(sr: f32) -> Self {
        Self {
            synth_bank: BandBank::new(sr),
            ext_bank: BandBank::new(sr),
            ext_env: [[0.; BANDS]; 2],
            syn_env: [[0.; BANDS]; 2],
            bloom: SpectralBloom::new(sr),
            last_mode: SpectralMode::Carve,
            display_bands: [0.; BANDS],
        }
    }
    fn reset(&mut self) {
        self.synth_bank.reset();
        self.ext_bank.reset();
        self.ext_env = [[0.; BANDS]; 2];
        self.syn_env = [[0.; BANDS]; 2];
        self.bloom.reset();
        self.display_bands = [0.; BANDS];
    }
    fn tick(
        &mut self,
        x: Pair,
        main_in: Pair,
        aux_in: Pair,
        p: Params,
        sr: f32,
        input: &InputDesign,
        eco: bool,
    ) -> Pair {
        if input.spectral_mode != self.last_mode {
            if input.spectral_mode == SpectralMode::Bloom || self.last_mode == SpectralMode::Bloom {
                self.bloom.reset();
            }
            self.last_mode = input.spectral_mode;
        }
        if input.spectral_mode == SpectralMode::Bloom {
            let out = self.bloom.tick(x, main_in, aux_in, p, input);
            self.display_bands = self.bloom.display_bands;
            return out;
        }
        self.synth_bank.configure(sr, eco);
        self.ext_bank.configure(sr, eco);
        let ext = if input.spectral_source == 0 {
            aux_in
        } else {
            main_in
        };
        let count = self.synth_bank.count;
        let amount = p[0];
        let tilt = p[1];
        let atk = p[2];
        let rel = p[3];
        let smooth = p[4];
        let mut s_bands = [[0.; BANDS]; 2];
        for ch in 0..2 {
            for b in 0..count {
                let sb = self.synth_bank.cells[ch][b].tick(x[ch]);
                s_bands[ch][b] = sb;
                let eb = self.ext_bank.cells[ch][b].tick(ext[ch]).abs() * 3.5;
                let e = &mut self.ext_env[ch][b];
                *e += (if eb > *e { atk } else { rel }) * (eb - *e);
                let sa = sb.abs() * 2.5;
                let se = &mut self.syn_env[ch][b];
                *se += (if sa > *se { atk } else { rel }) * (sa - *se);
            }
        }
        let norm = (count as f32 / 8.).sqrt().max(1.);
        let mut out = [0.; 2];
        for ch in 0..2 {
            let mut sum = 0.;
            for b in 0..count {
                let pos = (b as f32 / (count - 1).max(1) as f32) * 2. - 1.;
                let weight = (1. + tilt * pos * 0.7).clamp(0.1, 2.0);
                let mut e = self.ext_env[ch][b];
                if smooth > 0. {
                    let prev = self.ext_env[ch][b.saturating_sub(1)];
                    let next = self.ext_env[ch][(b + 1).min(count - 1)];
                    e += smooth * (0.5 * (prev + next) - e);
                }
                let gain = match input.spectral_mode {
                    SpectralMode::Carve => (1. - amount * weight * e * 1.4).clamp(0.05, 1.0),
                    SpectralMode::Imprint => {
                        let target = (e * weight * 1.5).clamp(0., 2.5);
                        1. + amount * (target - 1.)
                    }
                    SpectralMode::Cross => {
                        let se = self.syn_env[ch][b];
                        let cross = (e * (1. + se) * weight).clamp(0., 2.5);
                        1. + amount * (cross - 1.)
                    }
                    SpectralMode::Bloom => unreachable!(),
                };
                sum += s_bands[ch][b] * gain;
                if ch == 0 {
                    let idx = b * BANDS / count;
                    if idx < BANDS {
                        self.display_bands[idx] = e.clamp(0., 1.);
                    }
                }
            }
            out[ch] = (sum * norm).clamp(-6., 6.);
        }
        out
    }
}

#[derive(Clone, Copy)]
pub struct Display {
    pub phases: [f32; 3],
    pub analog_chorus_phase: f32,
    pub levels: [f32; UNITS],
    pub reduction: f32,
    pub sc_reduction: f32,
    pub sc_key: f32,
    /// Level entering the vocoder slot after all earlier inserts.
    pub vocoder_input: f32,
    pub vocoder_bands: [f32; BANDS],
    pub vocoder_frozen: [f32; BANDS],
    pub spectral_bands: [f32; BANDS],
    pub coupling: FxCouplingDisplay,
    pub tail: bool,
}
impl Default for Display {
    fn default() -> Self {
        Self {
            phases: [0.; 3],
            analog_chorus_phase: 0.,
            levels: [0.; UNITS],
            reduction: 0.,
            sc_reduction: 0.,
            sc_key: 0.,
            vocoder_input: 0.,
            vocoder_bands: [0.; BANDS],
            vocoder_frozen: [0.; BANDS],
            spectral_bands: [0.; BANDS],
            coupling: FxCouplingDisplay::default(),
            tail: false,
        }
    }
}
pub struct Rack {
    sr: f32,
    chorus: ModDelay,
    analog_chorus: AnalogChorus,
    chorus_mode: ChorusMode,
    chorus_blend: f32,
    analog_chorus_params: Params,
    stereoizer: Stereoizer,
    pad_halo: PadHalo,
    vintage: Vintage,
    sympathy: Sympathy,
    sustainer: Sustainer,
    phaser: Phaser,
    flanger: ModDelay,
    delay: Echo,
    delay_pre_eq: BusEq,
    room: Room,
    reverb_pre_eq: BusEq,
    compressor: Compressor,
    sc_comp: SidechainComp,
    sc_listen: bool,
    listen_mix: f32,
    vocoder: Vocoder,
    spectral: SpectralCarver,
    curve: [f32; 9],
    input: InputDesign,
    eco: bool,
    params: [Params; UNITS],
    smooth: [Params; UNITS],
    running: [bool; UNITS],
    order: Order,
    requested: Order,
    fade: f32,
    tail: usize,
    hold: usize,
    initialized: bool,
    meters: Display,
    fall: f32,
}
impl Rack {
    pub fn new(sr: f32) -> Self {
        Self {
            sr,
            chorus: ModDelay::new(sr),
            analog_chorus: AnalogChorus::new(sr),
            chorus_mode: ChorusMode::default(),
            chorus_blend: 0.,
            analog_chorus_params: [0.; STRIDE],
            stereoizer: Stereoizer::new(sr),
            pad_halo: PadHalo::new(sr),
            vintage: Vintage::new(sr),
            sympathy: Sympathy::new(sr),
            sustainer: Sustainer::new(sr),
            phaser: Phaser::default(),
            flanger: ModDelay::new(sr),
            delay: Echo::new(sr),
            delay_pre_eq: BusEq::default(),
            room: Room::new(sr),
            reverb_pre_eq: BusEq::default(),
            compressor: Compressor::default(),
            sc_comp: SidechainComp::default(),
            sc_listen: false,
            listen_mix: 0.,
            vocoder: Vocoder::new(sr),
            spectral: SpectralCarver::new(sr),
            curve: [0.; 9],
            input: InputDesign::default(),
            eco: false,
            params: [[0.; STRIDE]; UNITS],
            smooth: [[0.; STRIDE]; UNITS],
            running: [false; UNITS],
            order: Order::default(),
            requested: Order::default(),
            fade: 1.,
            tail: 0,
            hold: 0,
            initialized: false,
            meters: Default::default(),
            fall: (-9. / sr).exp(),
        }
    }
    // Same full scale as the rack meter. Reduction already follows the
    // stereo detector's attack and release, before makeup and wet/dry mix.
    pub fn reduction_source(&self) -> f32 {
        if self.running[COMP] {
            (self.compressor.gain_reduction / 24.).clamp(0., 1.)
        } else {
            0.
        }
    }

    pub fn sympathy_running(&self) -> bool {
        self.running[SYMPATHY]
    }

    pub fn voice_coupling(&self, consonance: f32) -> VoiceCoupling {
        let mut active_mask = 0u8;
        if self.running[PAD_HALO] {
            active_mask |= HALO_BIT;
        }
        if self.running[VINTAGE] {
            active_mask |= VINTAGE_BIT;
        }
        if self.running[SYMPATHY] {
            active_mask |= SYMPATHY_BIT;
        }
        if self.running[SUSTAINER] {
            active_mask |= SUSTAINER_BIT;
        }
        if active_mask == 0 {
            return VoiceCoupling::default();
        }
        let mut c = VoiceCoupling {
            active_mask,
            ..Default::default()
        };
        if active_mask & HALO_BIT != 0 {
            let p = self.params[PAD_HALO];
            let wet = p[5].clamp(0., 1.);
            c.halo_wet = wet;
            c.halo_phase_spread = (p[4] * p[2] * 0.5).clamp(0., 0.5);
            c.halo_detune_cents = (p[0] * (0.4 + 0.6 * p[1]) * 22.).clamp(0., 24.);
            c.halo_tilt = p[3].clamp(-1., 1.);
        }
        if active_mask & VINTAGE_BIT != 0 {
            let p = self.params[VINTAGE];
            c.vintage_wet = p[5].clamp(0., 1.);
            c.vintage_drift = p[0].clamp(0., 1.);
            c.vintage_tolerance = p[1].clamp(0., 1.);
            c.vintage_env_var = (0.4 * p[1] + 0.6 * p[4]).clamp(0., 1.);
            c.vintage_phase_loose = (0.5 * p[0] + 0.5 * p[3]).clamp(0., 1.);
        }
        if active_mask & SYMPATHY_BIT != 0 {
            let p = self.params[SYMPATHY];
            c.sympathy_wet = p[5].clamp(0., 1.);
            c.sympathy_consonance = consonance.clamp(0., 1.);
            c.sympathy_couple = (p[0] * (0.5 + 0.5 * p[3]) * p[5]).clamp(0., 1.);
            c.sympathy_excite = self.sympathy.bus_excite();
        }
        if active_mask & SUSTAINER_BIT != 0 {
            let p = self.params[SUSTAINER];
            let wet = p[5].clamp(0., 1.);
            let bloom = self.sustainer.bloom();
            let ot = self.sustainer.overtone();
            c.sustainer_wet = wet;
            c.sustainer_env = self.sustainer.env().clamp(0., 1.);
            c.sustainer_overtone = ot;
            // Strictly bounded AGC nudges so closed-loop feedback never runs away.
            c.sustainer_fm = (bloom * p[1] * wet * 0.25).clamp(0., 0.25);
            c.sustainer_drive = (bloom * p[0] * wet * 0.35).clamp(0., 0.35);
            c.sustainer_bow = (bloom * (0.4 + 0.6 * p[2]) * wet * 0.45).clamp(0., 0.45);
        }
        c
    }

    pub fn display(&self) -> Display {
        let halo_amount = if self.running[PAD_HALO] {
            self.params[PAD_HALO][5].clamp(0., 1.)
        } else {
            0.
        };
        let vintage_amount = if self.running[VINTAGE] {
            self.params[VINTAGE][5].clamp(0., 1.)
        } else {
            0.
        };
        let sympathy_amount = if self.running[SYMPATHY] {
            self.params[SYMPATHY][5].clamp(0., 1.)
        } else {
            0.
        };
        let sustainer_amount = if self.running[SUSTAINER] {
            self.params[SUSTAINER][5].clamp(0., 1.)
        } else {
            0.
        };
        Display {
            phases: [self.chorus.phase, self.phaser.phase, self.flanger.phase],
            analog_chorus_phase: self
                .analog_chorus
                .phase(self.chorus_mode.analog_index().unwrap_or(0)),
            reduction: self.compressor.gain_reduction,
            sc_reduction: self.sc_comp.gain_reduction,
            vocoder_bands: self.vocoder.display_bands,
            vocoder_frozen: self.vocoder.display_frozen,
            spectral_bands: self.spectral.display_bands,
            coupling: FxCouplingDisplay {
                halo_amount,
                halo_phase: self.pad_halo.phase(),
                vintage_amount,
                vintage_drift: if vintage_amount > 0. {
                    self.vintage.drift_signal()
                } else {
                    0.
                },
                sympathy_amount,
                sympathy_pulse: if sympathy_amount > 0. {
                    self.sympathy.pulse()
                } else {
                    0.
                },
                sustainer_amount,
                sustainer_bloom: if sustainer_amount > 0. {
                    self.sustainer.bloom()
                } else {
                    0.
                },
            },
            tail: self.active(),
            ..self.meters
        }
    }
    fn clear(&mut self, u: usize) {
        match u {
            STEREOIZER => self.stereoizer.reset(),
            PAD_HALO => self.pad_halo.reset(),
            VINTAGE => self.vintage.reset(),
            SYMPATHY => self.sympathy.reset(),
            SUSTAINER => self.sustainer.reset(),
            CHORUS => {
                self.chorus.line.reset();
                self.chorus.phase = 0.;
                self.analog_chorus.reset();
            }
            PHASER => self.phaser = Phaser::default(),
            FLANGER => {
                self.flanger.line.reset();
                self.flanger.phase = 0.;
            }
            DELAY => {
                self.delay.line.reset();
                self.delay.bass = [0.; 2];
                self.delay.treble = [0.; 2];
                self.delay_pre_eq.reset();
            }
            REVERB => {
                self.room.reset();
                self.reverb_pre_eq.reset();
            }
            COMP => self.compressor = Compressor::default(),
            SC_COMP => {
                self.sc_comp = SidechainComp::default();
                self.meters.sc_key = 0.;
            }
            VOCODER => {
                self.vocoder.reset();
                self.meters.vocoder_input = 0.;
            }
            SPECTRAL => self.spectral.reset(),
            SHAPER => (),
            _ => unreachable!(),
        }
        self.meters.levels[u] = 0.;
    }
    pub fn reset(&mut self) {
        for u in 0..UNITS {
            self.clear(u);
        }
        self.tail = 0;
        self.initialized = false;
        self.running.fill(false);
        self.fade = 1.;
        self.chorus_blend = if self.chorus_mode == ChorusMode::Modern {
            0.
        } else {
            1.
        };
        self.sc_listen = false;
        self.listen_mix = 0.;
    }
    pub fn set_sc_listen(&mut self, listen: bool) {
        self.sc_listen = listen;
    }
    fn monitoring(&self) -> bool {
        self.sc_listen || self.listen_mix > 0.
    }
    pub fn active(&self) -> bool {
        self.tail > 0 || self.monitoring()
    }
    pub fn any_running(&self) -> bool {
        self.running.contains(&true)
    }
    pub fn prepare(
        &mut self,
        k: &[f32; N],
        order: Order,
        input: &InputDesign,
        chorus_mode: ChorusMode,
        eco: bool,
    ) {
        let chorus_mode_changed = self.chorus_mode != chorus_mode;
        self.chorus_mode = chorus_mode;
        if !self.initialized {
            self.chorus_blend = if chorus_mode == ChorusMode::Modern {
                0.
            } else {
                1.
            };
        }
        self.requested = order;
        self.input = *input;
        self.eco = eco;
        if !self.initialized || !self.active() {
            self.order = order;
            self.fade = 1.;
        }
        let sr = self.sr;
        let smoothing = (8. / (sr * 0.004)).min(1.);
        for (point, &target) in self.curve.iter_mut().zip(&k[SHAPE..SHAPE + 9]) {
            if self.initialized && (*point - target).abs() >= 1e-5 {
                *point += smoothing * (target - *point);
            } else {
                *point = target;
            }
        }
        self.delay_pre_eq.prepare(k, EqBus::DelayPre, sr);
        self.reverb_pre_eq.prepare(k, EqBus::ReverbPre, sr);
        let monitoring = self.monitoring();
        for u in 0..UNITS {
            let base = effect(u);
            let was_running = self.running[u];
            let mut changed = !self.initialized || !was_running || (u == CHORUS && chorus_mode_changed);
            let row = &mut self.smooth[u];
            for (v, &target) in row.iter_mut().zip(&k[base..base + STRIDE]) {
                let next = if !self.initialized || (*v - target).abs() < 1e-5 {
                    target
                } else {
                    *v + smoothing * (target - *v)
                };
                if next != *v {
                    *v = next;
                    changed = true;
                }
            }
            if row[POWER] * row[5] <= 1e-6 && !(u == SC_COMP && monitoring) {
                if was_running {
                    self.clear(u);
                    self.running[u] = false;
                }
                continue;
            }
            self.running[u] = true;
            if !changed {
                continue;
            }
            let mut p: Params = std::array::from_fn(|i| scale(u, i, row[i]));
            p[5] *= p[POWER];
            match u {
                CHORUS => {
                    let mut ap: Params = std::array::from_fn(|i| scale_analog_chorus(i, row[i]));
                    ap[2] = pole(ap[2], sr);
                    ap[5] *= ap[POWER];
                    self.analog_chorus_params = ap;
                }
                SHAPER => {
                    if p[3] > 0. {
                        p[3] = (14. - 12. * p[3]).exp2();
                    }
                }
                DELAY => {
                    p[0] *= sr * 0.001;
                    p[3] = pole(p[3], sr);
                    p[4] = pole(p[4], sr);
                }
                REVERB => self.room.prepare(&mut p, sr),
                COMP => {
                    p[2] = 1. - (-1000. / (sr * p[2])).exp();
                    p[3] = 1. - (-1000. / (sr * p[3])).exp();
                }
                SC_COMP => {
                    p[2] = 1. - (-1000. / (sr * p[2])).exp();
                    p[3] = 1. - (-1000. / (sr * p[3])).exp();
                    p[4] = pole(p[4], sr);
                }
                VOCODER => {
                    p[1] = 1. - (-1000. / (sr * p[1])).exp();
                    p[2] = 1. - (-1000. / (sr * p[2])).exp();
                }
                SPECTRAL => {
                    p[2] = 1. - (-1000. / (sr * p[2])).exp();
                    p[3] = 1. - (-1000. / (sr * p[3])).exp();
                }
                STEREOIZER => {
                    p[0] *= sr * 0.001;
                    p[1] = pole(p[1], sr);
                    p[4] = pole(p[4], sr);
                }
                _ => (),
            }
            self.params[u] = p;
        }
        self.hold = (sr
            * if self.running[DELAY] {
                2.1
            } else if self.running[REVERB]
                || self.running[PAD_HALO]
                || self.running[SYMPATHY]
                || self.running[SUSTAINER]
                || (self.running[SPECTRAL] && self.input.spectral_mode == SpectralMode::Bloom)
            {
                0.35
            } else {
                0.12
            }) as usize;
        if !self.running.contains(&true) {
            self.tail = 0;
            self.meters.vocoder_input = 0.;
        }
        self.initialized = true;
    }
    pub fn tick(&mut self, input: Pair, main_in: Pair, aux_in: Pair) -> Pair {
        if !self.running.contains(&true) {
            return input;
        }
        // Fade briefly to dry during a reorder. Delay histories stay with
        // their units and no insert is ever processed twice in a frame.
        let step = 1. / (self.sr * 0.004);
        if self.order != self.requested {
            self.fade = (self.fade - step).max(0.);
            if self.fade == 0. {
                self.order = self.requested;
            }
        } else {
            self.fade = (self.fade + step).min(1.);
        }
        let mut x = input;
        let mut level = x[0].abs().max(x[1].abs());
        for u in self.order.ids() {
            // Show available sources even when the vocoder itself is bypassed.
            if u == VOCODER {
                let peak = x[0].abs().max(x[1].abs());
                self.meters.vocoder_input = peak.max(self.meters.vocoder_input * self.fall);
            }
            if !self.running[u] {
                continue;
            }
            let p = self.params[u];
            let wet = match u {
                SHAPER => {
                    // Subtract the response at silence so bias or a raised middle
                    // point cannot sustain a rack tail indefinitely.
                    let transfer = |sample: f32| {
                        let a = sample * p[0] + p[1];
                        let y = crate::studio::curve_value(&self.curve, a + 0.8 * p[2] * a.abs());
                        if p[3] > 0. {
                            (y * p[3]).round() / p[3]
                        } else {
                            y
                        }
                    };
                    let zero = transfer(0.);
                    x.map(|v| (transfer(v) - zero) * p[4])
                }
                CHORUS => {
                    let target_blend = if self.chorus_mode == ChorusMode::Modern {
                        0.
                    } else {
                        1.
                    };
                    if self.chorus_blend < target_blend {
                        self.chorus_blend = (self.chorus_blend + step).min(1.);
                    } else if self.chorus_blend > target_blend {
                        self.chorus_blend = (self.chorus_blend - step).max(0.);
                    }
                    let ap = self.analog_chorus_params;
                    let analog_mode = self.chorus_mode.analog_index().unwrap_or(0);
                    if self.chorus_blend <= 0. {
                        self.chorus.tick(x, p, self.sr, true)
                    } else if self.chorus_blend >= 1. {
                        self.analog_chorus
                            .tick(x, analog_mode, ap[0], ap[1], ap[2], ap[3], ap[4])
                    } else {
                        let m = self.chorus.tick(x, p, self.sr, true);
                        let a = self
                            .analog_chorus
                            .tick(x, analog_mode, ap[0], ap[1], ap[2], ap[3], ap[4]);
                        let b = self.chorus_blend;
                        [m[0] + b * (a[0] - m[0]), m[1] + b * (a[1] - m[1])]
                    }
                }
                STEREOIZER => self.stereoizer.tick(x, p),
                PAD_HALO => self.pad_halo.tick(x, p, self.sr),
                VINTAGE => self.vintage.tick(x, p, self.sr),
                SYMPATHY => self.sympathy.tick(x, p, self.sr),
                SUSTAINER => self.sustainer.tick(x, p, self.sr),
                PHASER => self.phaser.tick(x, p, self.sr),
                FLANGER => self.flanger.tick(x, p, self.sr, false),
                DELAY => {
                    let wet_in = self.delay_pre_eq.tick(x);
                    self.delay.tick(wet_in, p)
                }
                REVERB => {
                    let wet_in = self.reverb_pre_eq.tick(x);
                    self.room.tick(wet_in, p)
                }
                COMP => self.compressor.tick(x, p),
                SC_COMP => {
                    let out = self.sc_comp.tick(x, main_in, aux_in, p, &self.input);
                    let [l, r] = self.sc_comp.detector;
                    self.meters.sc_key = l.abs().max(r.abs()).max(self.meters.sc_key * self.fall);
                    out
                }
                VOCODER => self
                    .vocoder
                    .tick(x, main_in, aux_in, p, self.sr, &self.input, self.eco),
                SPECTRAL => {
                    self.spectral
                        .tick(x, main_in, aux_in, p, self.sr, &self.input, self.eco)
                }
                _ => unreachable!(),
            };
            let activity = wet[0].abs().max(wet[1].abs());
            level = level.max(activity);
            self.meters.levels[u] = activity.max(self.meters.levels[u] * self.fall);
            x = std::array::from_fn(|ch| (x[ch] + p[5] * (wet[ch] - x[ch])).clamp(-8., 8.));
        }
        if level > 1e-5 {
            self.tail = self.hold;
        } else if self.tail > 0 {
            self.tail -= 1;
            if self.tail == 0 {
                for u in 0..UNITS {
                    if u != SC_COMP || !self.monitoring() {
                        self.clear(u);
                    }
                }
            }
        }
        // Audition the post-HPF key independently of bypass and mix. Tap it
        // only at the output so it never gets recorded in downstream delays.
        self.listen_mix = if self.sc_listen {
            (self.listen_mix + step).min(1.)
        } else {
            (self.listen_mix - step).max(0.)
        };
        std::array::from_fn(|ch| {
            let normal = input[ch] + self.fade * (x[ch] - input[ch]);
            let y = normal + self.listen_mix * (self.sc_comp.detector[ch] - normal);
            let excess = (y.abs() - 0.94).max(0.);
            y.clamp(-0.94, 0.94) + y.signum() * 0.06 * excess / (0.06 + excess)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::VocoderRouting;
    const SR: f32 = 48000.;
    fn enabled(u: usize) -> [f32; N] {
        let mut k = Patch::default().knobs;
        k[effect(u) + POWER] = 1.;
        k
    }
    #[test]
    fn phase_controls_cover_half_a_cycle_and_chorus_keeps_its_width() {
        for unit in [PHASER, FLANGER] {
            for (n, degrees) in [(0., 0), (0.25, 45), (0.5, 90), (0.75, 135), (1., 180)] {
                assert_eq!(readout(effect(unit) + 3, n), format!("{degrees}°"));
            }
        }
        assert_eq!(readout(effect(CHORUS) + 3, 0.65), "65%");
        assert_eq!(unit_label(CHORUS, 2, ChorusMode::Modern), "Tap delay");
        assert_eq!(unit_label(CHORUS, 2, ChorusMode::AnalogI), "Color");
        assert_eq!(unit_label(CHORUS, 4, ChorusMode::Modern), "Feedback");
        assert_eq!(unit_label(CHORUS, 4, ChorusMode::AnalogII), "Noise");
    }
    #[test]
    fn every_unit_processes_bypasses_and_resets() {
        let mut rack = Rack::new(SR);
        let id = InputDesign::default();
        for u in 0..UNITS {
            let mut k = enabled(u);
            if u == DELAY {
                k[effect(u)] = 0.3;
            }
            let mut difference = 0.;
            for wet in [true, false] {
                rack.reset();
                if !wet {
                    k[effect(u) + 5] = 0.;
                }
                rack.prepare(&k, Order::default(), &id, ChorusMode::Modern, false);
                for i in 0..12000 {
                    let x = (i as f32 * TAU * 313. / SR).sin() * 0.4;
                    let a = (i as f32 * TAU * 477. / SR).sin() * 0.5;
                    let y = rack.tick([x, -x * 0.4], [x * 0.5, -x * 0.5], [a, a * 0.8]);
                    if wet {
                        difference += (y[0] - x).abs();
                    } else {
                        assert_eq!(y, [x, -x * 0.4]);
                    }
                }
            }
            assert!(difference > 0.1, "{}", TITLES[u]);
            rack.reset();
            rack.prepare(&enabled(u), Order::default(), &id, ChorusMode::Modern, false);
            for _ in 0..20000 {
                assert_eq!(rack.tick([0.; 2], [0.; 2], [0.; 2]), [0.; 2]);
            }
        }
    }

    #[test]
    fn waveshaper_uses_shared_points_and_respects_order_and_silence() {
        let mut k = enabled(SHAPER);
        let base = effect(SHAPER);
        let input = InputDesign::default();
        let mut rack = Rack::new(SR);
        k[base] = 0.;
        k[SHAPE + 5] = 0.9;
        rack.prepare(&k, Order::default(), &input, ChorusMode::Modern, false);
        let out = rack.tick([0.25, -0.25], [0.; 2], [0.; 2]);
        assert!((out[0] - 0.8).abs() < 1e-5);
        assert!((out[1] + 0.25).abs() < 1e-5);
        k[base + 1] = 0.62;
        k[base + 2] = 0.27;
        k[base + 3] = 0.34;
        k[SHAPE + 4] = 0.2;
        rack.reset();
        rack.prepare(&k, Order::default(), &input, ChorusMode::Modern, false);
        assert_eq!(rack.tick([0.; 2], [0.; 2], [0.; 2]), [0.; 2]);
        assert!(!rack.active());

        k[effect(COMP) + POWER] = 1.;
        k[effect(COMP)] = 0.3;
        let mut order = Order::default();
        let mut outputs = [0.; 2];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for sum in &mut outputs {
                rack.reset();
                rack.prepare(&k, order, &input, ChorusMode::Modern, false);
                for i in 0..4096 {
                    let v = (i as f32 * TAU * 80. / SR).sin() * 0.3;
                    *sum += rack.tick([v; 2], [0.; 2], [0.; 2])[0].abs();
                }
                order.move_to(order.slot(SHAPER), 0);
            }
        });
        assert!((outputs[0] - outputs[1]).abs() > 1.);
    }

    #[test]
    fn sidechain_comp_ducks_from_aux_independently_of_main() {
        let mut rack = Rack::new(SR);
        let mut k = enabled(SC_COMP);
        k[effect(SC_COMP)] = 0.25; // low threshold
        k[effect(SC_COMP) + 1] = 0.9; // high ratio
        k[effect(SC_COMP) + 2] = 0.1; // fast attack
        let id = InputDesign {
            sc_source: ScSource::Aux,
            ..Default::default()
        };
        rack.prepare(&k, Order::default(), &id, ChorusMode::Modern, false);
        let mut quiet = 0f32;
        for _ in 0..6000 {
            quiet = rack.tick([0.5; 2], [0.5; 2], [0.; 2])[0];
        }
        assert!(rack.display().sc_reduction < 1.0);
        let mut ducked = 0f32;
        for i in 0..6000 {
            let aux = (i as f32 * TAU * 120. / SR).sin() * 0.8;
            ducked = rack.tick([0.5; 2], [0.5; 2], [aux; 2])[0];
        }
        assert!(rack.display().sc_reduction > 8.0);
        assert!(ducked.abs() < quiet.abs());
    }

    #[test]
    fn vocoder_supports_all_routings_eco_and_zero_allocs() {
        let mut rack = Rack::new(SR);
        let k = enabled(VOCODER);
        for routing in VocoderRouting::ALL {
            for eco in [false, true] {
                rack.reset();
                let id = InputDesign {
                    vocoder_routing: routing,
                    vocoder_stereo: !eco,
                    ..Default::default()
                };
                let mut energy = 0.;
                pleasant_test::assert_no_allocations_or_frees(|| {
                    rack.prepare(&k, Order::default(), &id, ChorusMode::Modern, eco);
                    for i in 0..2048 {
                        let synth = (i as f32 * TAU * 220. / SR).sin() * 0.5;
                        let main = (i as f32 * TAU * 330. / SR).sin() * 0.5;
                        let aux = (i as f32 * TAU * 660. / SR).sin() * 0.5;
                        let y = rack.tick([synth; 2], [main; 2], [aux; 2]);
                        assert!(y[0].is_finite() && y[1].is_finite());
                        energy += y[0].abs();
                    }
                });
                assert!(energy > 0.1, "{routing:?} eco={eco}");
            }
        }
    }

    #[test]
    fn spectral_carver_modes_run_zero_alloc_and_modify_signal() {
        let mut rack = Rack::new(SR);
        let mut k = enabled(SPECTRAL);
        k[effect(SPECTRAL)] = 0.85;
        for mode in SpectralMode::ALL {
            rack.reset();
            let id = InputDesign {
                spectral_mode: mode,
                ..Default::default()
            };
            let mut diff = 0.;
            pleasant_test::assert_no_allocations_or_frees(|| {
                rack.prepare(&k, Order::default(), &id, ChorusMode::Modern, false);
                for i in 0..4096 {
                    let s = (i as f32 * TAU * 440. / SR).sin() * 0.5;
                    let a = (i as f32 * TAU * 440. / SR).sin() * 0.8;
                    let y = rack.tick([s; 2], [0.; 2], [a; 2]);
                    assert!(y[0].is_finite());
                    diff += (y[0] - s).abs();
                }
            });
            assert!(diff > 0.5, "{mode:?}");
        }
    }

    #[test]
    fn spectral_bloom_isolates_shared_energy_and_sustains_stereo_tail() {
        let mut k = enabled(SPECTRAL);
        let s = effect(SPECTRAL);
        k[s] = 1.0; // Amount
        k[s + 2] = 0.2; // Attack
        k[s + 3] = 0.8; // Release
        k[s + 4] = 0.15; // Smooth
        k[s + 5] = 1.0; // Mix
        let id = InputDesign {
            spectral_mode: SpectralMode::Bloom,
            spectral_source: 0,
            ..Default::default()
        };

        let run_case = |aux_hz: f32| {
            let mut rack = Rack::new(SR);
            rack.prepare(&k, Order::default(), &id, ChorusMode::Modern, false);
            let burst_len = 24000;
            for i in 0..burst_len {
                let main = (i as f32 * TAU * 440. / SR).sin() * 0.5;
                let aux = (i as f32 * TAU * aux_hz / SR).sin() * 0.6;
                let _ = rack.tick([main; 2], [0.; 2], [aux; 2]);
            }
            let mut tail_rms = 0.0f32;
            let mut stereo_diff = 0.0f32;
            let tail_len = 48000;
            for _ in 0..tail_len {
                let y = rack.tick([0.; 2], [0.; 2], [0.; 2]);
                assert!(y[0].is_finite() && y[1].is_finite());
                tail_rms += 0.5 * (y[0] * y[0] + y[1] * y[1]);
                stereo_diff += (y[0] - y[1]).abs();
            }
            ((tail_rms / tail_len as f32).sqrt(), stereo_diff / tail_len as f32)
        };

        let (shared_rms, shared_stereo_diff) = run_case(440.0);
        let (disjoint_rms, _) = run_case(1730.0);

        assert!(shared_rms > 0.01, "expected audible hovering tail, got {shared_rms}");
        assert!(
            shared_rms > disjoint_rms * 5.0,
            "expected shared energy isolation: shared={shared_rms}, disjoint={disjoint_rms}"
        );
        assert!(
            shared_stereo_diff > 0.005,
            "expected independent stereo phase cloud, got {shared_stereo_diff}"
        );

        // Non-finite inputs must be sanitized and never poison the bloom memory bins.
        let mut nan_rack = Rack::new(SR);
        nan_rack.prepare(&k, Order::default(), &id, ChorusMode::Modern, false);
        let y0 = nan_rack.tick([0.2; 2], [0.; 2], [f32::NAN; 2]);
        assert!(y0[0].is_finite() && y0[1].is_finite());
        let _ = nan_rack.tick([f32::NAN; 2], [0.; 2], [f32::INFINITY; 2]);
        let mut nan_tail_peak = 0.0f32;
        for _ in 0..4096 {
            let y = nan_rack.tick([0.; 2], [0.; 2], [0.; 2]);
            assert!(y[0].is_finite() && y[1].is_finite());
            nan_tail_peak = nan_tail_peak.max(y[0].abs()).max(y[1].abs());
        }
        assert!(nan_tail_peak < 1e-4, "NaN input poisoned bloom tail: {nan_tail_peak}");
    }

    #[test]
    #[ignore]
    fn render_spectral_bloom_examples() {
        use std::fs;
        use std::path::Path;
        let out_dir = std::env::temp_dir().join("tableau-examples/spectral-bloom");

        let saw_wave = |phase: f32, harmonics: usize| -> f32 {
            let mut sum = 0.0;
            for h in 1..=harmonics {
                sum += (phase * h as f32).sin() / h as f32;
            }
            sum * 0.55
        };

        let synth_chord = |t: f32, dur: f32| -> [f32; 2] {
            if t >= dur {
                return [0.0, 0.0];
            }
            let freqs = [110.0f32, 164.81, 196.0, 261.63, 493.88];
            let atk = (t / 0.12).min(1.0);
            let rel = ((dur - t) / 0.25).clamp(0.0, 1.0);
            let env = atk * atk * rel * rel;
            let (mut l, mut r) = (0.0, 0.0);
            for (i, &f) in freqs.iter().enumerate() {
                let detune = 1.0 + (i as f32 - 2.0) * 0.0022;
                let s_l = saw_wave(TAU * f * detune * t, 10);
                let s_r = saw_wave(TAU * f * (2.0 - detune) * t, 10);
                let pan = i as f32 / (freqs.len() - 1) as f32;
                l += s_l * (1.0 - pan * 0.45);
                r += s_r * (0.55 + pan * 0.45);
            }
            let g = 0.18 * env;
            [l * g, r * g]
        };

        let synth_formant_burst = |t: f32, start: f32, dur: f32| -> [f32; 2] {
            if t < start || t >= start + dur {
                return [0.0, 0.0];
            }
            let u = t - start;
            let atk = (u / 0.08).min(1.0);
            let rel = ((dur - u) / 0.18).clamp(0.0, 1.0);
            let env = atk * rel;
            let sweep = (u / dur).clamp(0.0, 1.0);
            let f1 = 420.0 + 380.0 * (sweep * PI).sin();
            let f2 = 980.0 + 620.0 * sweep;
            let f3 = 2350.0 - 250.0 * sweep;
            let f0 = 220.0;
            let mut v = 0.0;
            for h in 1..=16 {
                let fh = f0 * h as f32;
                let r1 = (-((fh - f1) / 140.0).powi(2)).exp();
                let r2 = (-((fh - f2) / 210.0).powi(2)).exp() * 0.8;
                let r3 = (-((fh - f3) / 320.0).powi(2)).exp() * 0.45;
                v += (TAU * fh * t).sin() * (r1 + r2 + r3) / (1.0 + 0.08 * h as f32);
            }
            let s = v * 0.42 * env;
            [s, s]
        };

        let render = |mode: SpectralMode, total_secs: f32, chord_dur: f32| -> Vec<[f32; 2]> {
            let n = (total_secs * SR) as usize;
            let mut k = Patch::default().knobs;
            let s = effect(SPECTRAL);
            k[s + POWER] = 1.0;
            k[s] = 0.85;
            k[s + 1] = 0.55;
            k[s + 2] = 0.32;
            k[s + 3] = 0.88;
            k[s + 4] = 0.25;
            k[s + 5] = 1.0;
            let id = InputDesign {
                spectral_mode: mode,
                spectral_source: 0,
                ..Default::default()
            };
            let mut rack = Rack::new(SR);
            rack.prepare(&k, Order::default(), &id, ChorusMode::Modern, false);
            let mut out = Vec::with_capacity(n);
            for i in 0..n {
                let t = i as f32 / SR;
                let main = synth_chord(t, chord_dur);
                let aux = synth_formant_burst(t, 0.45, 0.95);
                out.push(rack.tick(main, [0.0, 0.0], aux));
            }
            out
        };

        let write_wav = |path: &Path, samples: &[[f32; 2]]| {
            let spec = hound::WavSpec {
                channels: 2,
                sample_rate: SR as u32,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let mut writer = hound::WavWriter::create(path, spec).expect("create wav");
            for &[l, r] in samples {
                writer
                    .write_sample((l.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                    .expect("write L");
                writer
                    .write_sample((r.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                    .expect("write R");
            }
            writer.finalize().expect("finalize wav");
        };

        let report = |label: &str, samples: &[[f32; 2]], chord_dur: f32| {
            let mut peak = 0.0f32;
            let (mut full_e, mut act_e, mut t1_e, mut t2_e, mut sdiff) = (0.0f64, 0.0, 0.0, 0.0, 0.0);
            let (mut act_n, mut t1_n, mut t2_n) = (0usize, 0, 0);
            for (i, &[l, r]) in samples.iter().enumerate() {
                let t = i as f32 / SR;
                peak = peak.max(l.abs()).max(r.abs());
                let e = 0.5 * (l as f64 * l as f64 + r as f64 * r as f64);
                full_e += e;
                if t < chord_dur {
                    act_e += e;
                    act_n += 1;
                } else if t < 4.0 {
                    t1_e += e;
                    t1_n += 1;
                    sdiff += (l - r).abs() as f64;
                } else {
                    t2_e += e;
                    t2_n += 1;
                }
            }
            let rms = |e: f64, n: usize| (e / n.max(1) as f64).sqrt();
            let db = |v: f64| 20.0 * v.max(1e-7).log10();
            println!(
                "{label}: peak={:.3} ({:.1} dB) full_rms={:.4} ({:.1} dB) active_rms={:.4} ({:.1} dB) tail_2_4={:.5} ({:.1} dB) tail_4_6={:.5} ({:.1} dB) stereo_diff_tail={:.5}",
                peak,
                db(peak as f64),
                rms(full_e, samples.len()),
                db(rms(full_e, samples.len())),
                rms(act_e, act_n),
                db(rms(act_e, act_n)),
                rms(t1_e, t1_n),
                db(rms(t1_e, t1_n)),
                rms(t2_e, t2_n),
                db(rms(t2_e, t2_n)),
                sdiff / t1_n.max(1) as f64,
            );
        };

        fs::create_dir_all(&out_dir).expect("mkdir out");
        let before = render(SpectralMode::Cross, 6.0, 2.0);
        let after = render(SpectralMode::Bloom, 6.0, 2.0);
        write_wav(&out_dir.join("before.wav"), &before);
        write_wav(&out_dir.join("after.wav"), &after);
        report("before (Cross)", &before, 2.0);
        report("after  (Bloom)", &after, 2.0);
    }

    #[test]
    fn delay_arrives_on_time_crosses_sides_and_stops() {
        let mut k = enabled(DELAY);
        let d = effect(DELAY);
        k[d] = 0.;
        k[d + 2] = 1.;
        k[d + 5] = 1.;
        let mut rack = Rack::new(SR);
        rack.prepare(&k, Order::default(), &InputDesign::default(), ChorusMode::Modern, false);
        for i in 0..144000 {
            let y = rack.tick([if i == 0 { 0.5 } else { 0. }; 2], [0.; 2], [0.; 2]);
            if i < 480 {
                assert_eq!(y, [0.; 2]);
            }
            if i == 480 {
                assert!(y[0] > 0.1);
                assert_eq!(y[1], 0.);
            }
            if i == 960 {
                assert!(y[1] > 0.02);
            }
        }
        assert!(!rack.active());
    }

    #[test]
    fn reverb_outputs_stereo_tail_and_decays() {
        let mut rack = Rack::new(SR);
        let mut k = enabled(REVERB);
        k[effect(REVERB) + 1] = 0.25;
        k[effect(REVERB) + 5] = 1.;
        rack.prepare(&k, Order::default(), &InputDesign::default(), ChorusMode::Modern, false);
        rack.tick([1.; 2], [0.; 2], [0.; 2]);
        let mut stereo = 0.;
        for i in 1..96000 {
            let y = rack.tick([0.; 2], [0.; 2], [0.; 2]);
            if i > 3000 && i < 16000 {
                stereo += (y[0] - y[1]).abs();
            }
        }
        assert!(stereo > 0.2);
        assert!(!rack.active());
    }

    #[test]
    fn bus_eq_response_matches_partial_mix_and_channels_are_independent() {
        let mut eq = BusEq::default();
        let mut k = Patch::default().knobs;
        let base = eq_base(EqBus::PreFx);
        k[base..base + 7].copy_from_slice(&[0.68, 0.45, 0.12, 0.4, 0.65, 0.73, 1.0]);
        let plot = EqResponse::new(&k[base..], SR);
        for hz in [93.75, 750., 6000.] {
            eq.reset();
            let mut power = 0.;
            pleasant_test::assert_no_allocations_or_frees(|| {
                eq.prepare(&k, EqBus::PreFx, SR);
                for i in 0..8192 {
                    let x = (TAU * hz * (i % 512) as f32 / SR).sin();
                    let [a, b] = eq.tick([x * 0.1, 0.]);
                    assert_eq!(b, 0.);
                    if i >= 4096 {
                        power += a * a;
                    }
                }
            });
            assert!(
                ((power / 2048.).sqrt() * 10. - plot.magnitude(hz, 0.73)).abs() < 0.001,
                "{hz}"
            );
        }
    }

    #[test]
    fn delay_and_reverb_pre_eq_filter_wet_input_only_leaving_dry_untouched() {
        let id = InputDesign::default();
        for (unit, slot) in [(DELAY, EqBus::DelayPre), (REVERB, EqBus::ReverbPre)] {
            let mut k = enabled(unit);
            k[effect(unit) + 5] = 0.0; // 0% wet -> pure dry
            let pre = eq_base(slot);
            k[pre] = 0.0; // -15 dB bass cut
            k[pre + 4] = 1.0; // +15 dB treble boost
            k[pre + POWER] = 1.0;
            let mut rack = Rack::new(SR);
            rack.prepare(&k, Order::default(), &id, ChorusMode::Modern, false);
            for i in 0..1024 {
                let x = (TAU * 90. * i as f32 / SR).sin() * 0.3;
                let y = rack.tick([x; 2], [0.; 2], [0.; 2]);
                assert_eq!(y, [x; 2], "dry must be untouched for unit {}", TITLES[unit]);
            }

            // Now 100% wet: compare bass energy with Pre EQ off vs -15 dB bass cut
            k[effect(unit) + 5] = 1.0;
            if unit == DELAY {
                k[effect(DELAY)] = 0.0; // 10 ms
            }
            let measure = |knobs: &[f32; N]| {
                let mut r = Rack::new(SR);
                let mut e = 0.0f32;
                pleasant_test::assert_no_allocations_or_frees(|| {
                    r.prepare(knobs, Order::default(), &id, ChorusMode::Modern, false);
                    for i in 0..8192 {
                        let x = (TAU * 70. * i as f32 / SR).sin() * 0.25;
                        let y = r.tick([x; 2], [0.; 2], [0.; 2]);
                        if i >= 2048 {
                            e += y[0] * y[0];
                        }
                    }
                });
                e
            };
            let mut k_off = k;
            k_off[pre + POWER] = 0.0;
            let e_off = measure(&k_off);
            let e_cut = measure(&k);
            assert!(
                e_cut < e_off * 0.35,
                "expected wet bass attenuation for {}: cut={e_cut} vs off={e_off}",
                TITLES[unit]
            );
        }
    }

    #[test]
    fn compressor_is_stereo_linked() {
        let mut k = enabled(COMP);
        k[effect(COMP) + 4] = 0.;
        let mut rack = Rack::new(SR);
        rack.prepare(&k, Order::default(), &InputDesign::default(), ChorusMode::Modern, false);
        for _ in 0..12000 {
            let y = rack.tick([0.7, 0.07], [0.; 2], [0.; 2]);
            assert!((y[0] - 10. * y[1]).abs() < 1e-5);
        }
        assert!(rack.display().reduction > 10.);
    }

    #[test]
    fn live_reorder_changes_the_signal_and_rejects_bad_orders() {
        assert_eq!(Order::from([6; UNITS]), Order::default());
        let mut rack = Rack::new(SR);
        let mut k = enabled(SHAPER);
        k[effect(SHAPER)] = 0.9;
        k[effect(COMP) + POWER] = 1.;
        k[effect(COMP)] = 0.65;
        k[effect(COMP) + 1] = 0.8;
        k[effect(COMP) + 4] = 0.;
        k[effect(COMP) + 5] = 1.;
        let mut order = Order::default();
        let mut peaks = [0f32; 2];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for peak in &mut peaks {
                rack.prepare(&k, order, &InputDesign::default(), ChorusMode::Modern, false);
                for i in 0..24000 {
                    let y = rack.tick([0.1; 2], [0.; 2], [0.; 2]);
                    if i > 22000 {
                        *peak = peak.max(y[0]);
                    }
                }
                order.move_to(order.slot(SHAPER), 0);
            }
        });
        assert!((peaks[0] - peaks[1]).abs() > 0.02);
    }
}
