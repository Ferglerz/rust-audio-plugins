//! One stereo insert chain after the oversampled voices. Delay storage is
//! allocated during initialization. Resetting a line invalidates its history.
use crate::patch::*;
use pleasant_dsp::filters::BiquadCoefficients;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

pub const TITLES: [&str; UNITS] = [
    "Chorus",
    "Phaser",
    "Flanger",
    "Delay",
    "Reverb",
    "EQ",
    "Compressor",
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
    ["Bass", "Frequency", "Gain", "Q", "Treble", "Mix"],
    ["Threshold", "Ratio", "Attack", "Release", "Makeup", "Mix"],
];
pub const CHORUS: usize = 0;
pub const PHASER: usize = 1;
pub const FLANGER: usize = 2;
pub const DELAY: usize = 3;
pub const REVERB: usize = 4;
pub const EQ: usize = 5;
pub const COMP: usize = 6;
pub const POWER: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(from = "[usize;UNITS]")]
pub struct Order([usize; UNITS]);
impl Default for Order {
    fn default() -> Self {
        Self([CHORUS, PHASER, FLANGER, DELAY, REVERB, EQ, COMP])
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

pub(crate) fn scale(unit: usize, index: usize, x: f32) -> f32 {
    match (unit, index) {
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
        (EQ, 0 | 2 | 4) => 30. * (x - 0.5),
        (EQ, 1) => 60. * 200f32.powf(x),
        (EQ, 3) => 0.25 * 32f32.powf(x),
        (COMP, 0) => 60. * (x - 1.),
        (COMP, 1) => 20f32.powf(x),
        (COMP, 2) => 0.2 * 500f32.powf(x),
        (COMP, 3) => 20. * 50f32.powf(x),
        (COMP, 4) => 18. * x,
        _ => x,
    }
}
pub fn readout(key: usize, x: f32) -> String {
    let u = (key - FX) / STRIDE;
    let i = (key - FX) % STRIDE;
    let v = scale(u, i, x);
    match (u, i) {
        (_, POWER) if x == 0. => "Off".into(),
        (_, POWER) if x == 1. => "On".into(),
        (CHORUS | PHASER | FLANGER, 0) => format!("{v:.2} Hz"),
        (PHASER, 2) | (DELAY, 3 | 4) | (EQ, 1) if v >= 1000. => format!("{:.2} k", v * 0.001),
        (PHASER, 2) | (DELAY, 3 | 4) | (EQ, 1) => format!("{v:.0} Hz"),
        (FLANGER, 2) | (COMP, 2) if v < 10. => format!("{v:.2} ms"),
        (CHORUS | FLANGER, 2) | (DELAY, 0) | (REVERB, 4) | (COMP, 2 | 3) => time_label(v),
        (REVERB, 1) => format!("{v:.2} s"),
        (EQ, 0 | 2 | 4) | (COMP, 0 | 4) => format!("{v:+.1} dB"),
        (EQ, 3) => format!("{v:.2}"),
        (COMP, 1) => format!("{v:.1}:1"),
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
            let phase = TAU * self.phase + ch as f32 * PI * p[3];
            let tap = |phase: f32| self.line.read(base + depth * phase.sin(), ch);
            if chorus {
                0.5 * (tap(phase) + tap(phase + 2.1))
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

// Both models use the original seven destinations, including their scene
// depths, so switching models does not remap any automation.
fn eq_bands(row: &[f32]) -> [pleasant_eq::BandSettings; 3] {
    use pleasant_eq::{BandSettings, EqShape::*};
    let shelf = std::f64::consts::FRAC_1_SQRT_2;
    let bands = [
        (LowShelf, 140., shelf),
        (
            Bell,
            scale(EQ, 1, row[1]) as f64,
            scale(EQ, 3, row[3]) as f64,
        ),
        (HighShelf, 5700., shelf),
    ];
    std::array::from_fn(|i| {
        let (shape, frequency_hz, q) = bands[i];
        BandSettings {
            shape,
            frequency_hz,
            q,
            gain_db: scale(EQ, i * 2, row[i * 2]) as f64,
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

#[derive(Default, Clone, Copy)]
pub struct Display {
    pub phases: [f32; 3],
    pub levels: [f32; UNITS],
    pub reduction: f32,
    pub tail: bool,
}
pub struct Rack {
    sr: f32,
    chorus: ModDelay,
    phaser: Phaser,
    flanger: ModDelay,
    delay: Echo,
    room: Room,
    pleasant: PleasantEq,
    compressor: Compressor,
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
            phaser: Phaser::default(),
            flanger: ModDelay::new(sr),
            delay: Echo::new(sr),
            room: Room::new(sr),
            pleasant: Default::default(),
            compressor: Compressor::default(),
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
    pub fn display(&self) -> Display {
        Display {
            phases: [self.chorus.phase, self.phaser.phase, self.flanger.phase],
            reduction: self.compressor.gain_reduction,
            tail: self.active(),
            ..self.meters
        }
    }
    fn clear(&mut self, u: usize) {
        match u {
            CHORUS => {
                self.chorus.line.reset();
                self.chorus.phase = 0.;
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
            }
            REVERB => self.room.reset(),
            EQ => {
                self.pleasant.filters = Default::default();
            }
            COMP => self.compressor = Compressor::default(),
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
    }
    pub fn active(&self) -> bool {
        self.tail > 0
    }
    pub fn prepare(&mut self, k: &[f32; N], order: Order) {
        self.requested = order;
        if !self.initialized || !self.active() {
            self.order = order;
            self.fade = 1.;
        }
        let sr = self.sr;
        let smoothing = (8. / (sr * 0.004)).min(1.);
        for u in 0..UNITS {
            let base = effect(u);
            let row = &mut self.smooth[u];
            for (v, &target) in row.iter_mut().zip(&k[base..]) {
                if !self.initialized || (*v - target).abs() < 1e-5 {
                    *v = target;
                } else {
                    *v += smoothing * (target - *v);
                }
            }
            if row[POWER] * row[5] <= 1e-6 {
                if self.running[u] {
                    self.clear(u);
                    self.running[u] = false;
                }
                continue;
            }
            self.running[u] = true;
            let mut p: Params = std::array::from_fn(|i| scale(u, i, row[i]));
            p[5] *= p[POWER];
            match u {
                DELAY => {
                    p[0] *= sr * 0.001;
                    p[3] = pole(p[3], sr);
                    p[4] = pole(p[4], sr);
                }
                REVERB => self.room.prepare(&mut p, sr),
                EQ => self.pleasant.prepare(row, sr),
                COMP => {
                    p[2] = 1. - (-1000. / (sr * p[2])).exp();
                    p[3] = 1. - (-1000. / (sr * p[3])).exp();
                }
                _ => (),
            }
            self.params[u] = p;
        }
        self.hold = (sr
            * if self.running[DELAY] {
                2.1
            } else if self.running[REVERB] {
                0.35
            } else {
                0.12
            }) as usize;
        if !self.running.contains(&true) {
            self.tail = 0;
        }
        self.initialized = true;
    }
    pub fn tick(&mut self, input: Pair) -> Pair {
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
            if !self.running[u] {
                continue;
            }
            let p = self.params[u];
            let wet = match u {
                CHORUS => self.chorus.tick(x, p, self.sr, true),
                PHASER => self.phaser.tick(x, p, self.sr),
                FLANGER => self.flanger.tick(x, p, self.sr, false),
                DELAY => self.delay.tick(x, p),
                REVERB => self.room.tick(x, p),
                EQ => self.pleasant.tick(x),
                COMP => self.compressor.tick(x, p),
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
                    self.clear(u);
                }
            }
        }
        std::array::from_fn(|ch| {
            let y = input[ch] + self.fade * (x[ch] - input[ch]);
            let excess = (y.abs() - 0.94).max(0.);
            y.clamp(-0.94, 0.94) + y.signum() * 0.06 * excess / (0.06 + excess)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48000.;
    fn enabled(u: usize) -> [f32; N] {
        let mut k = Patch::default().knobs;
        k[effect(u) + POWER] = 1.;
        if u == EQ {
            k[effect(u)] = 0.8;
        }
        k
    }
    #[test]
    fn every_unit_processes_bypasses_and_resets() {
        let mut rack = Rack::new(SR);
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
                rack.prepare(&k, Order::default());
                for i in 0..12000 {
                    let x = (i as f32 * TAU * 313. / SR).sin() * 0.4;
                    let y = rack.tick([x, -x * 0.4]);
                    if wet {
                        difference += (y[0] - x).abs();
                    } else {
                        assert_eq!(y, [x, -x * 0.4]);
                    }
                }
            }
            assert!(difference > 1., "{}", TITLES[u]);
            rack.reset();
            rack.prepare(&enabled(u), Order::default());
            for _ in 0..20000 {
                assert_eq!(rack.tick([0.; 2]), [0.; 2]);
            }
        }
    }

    #[test]
    fn delay_arrives_on_time_crosses_sides_and_stops() {
        let mut k = enabled(DELAY);
        let d = effect(DELAY);
        k[d] = 0.;
        k[d + 2] = 1.;
        k[d + 5] = 1.;
        let mut rack = Rack::new(SR);
        rack.prepare(&k, Order::default());
        for i in 0..144000 {
            let y = rack.tick([if i == 0 { 0.5 } else { 0. }; 2]);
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
        rack.prepare(&k, Order::default());
        rack.tick([1.; 2]);
        let mut stereo = 0.;
        for i in 1..96000 {
            let y = rack.tick([0.; 2]);
            if i > 3000 && i < 16000 {
                stereo += (y[0] - y[1]).abs();
            }
        }
        assert!(stereo > 0.2);
        assert!(!rack.active());
    }

    #[test]
    fn bank_and_eq_response_matches_partial_mix_and_channels_are_independent() {
        let mut rack = Rack::new(SR);
        let mut k = enabled(EQ);
        let row = &mut k[effect(EQ)..];
        row[..6].copy_from_slice(&[0.68, 0.45, 0.12, 0.4, 0.65, 0.73]);
        let plot = EqResponse::new(row, SR);
        for hz in [93.75, 750., 6000.] {
            rack.reset();
            let mut power = 0.;
            pleasant_test::assert_no_allocations_or_frees(|| {
                rack.prepare(&k, Order::default());
                for i in 0..8192 {
                    let x = (TAU * hz * (i % 512) as f32 / SR).sin();
                    // Stay below the post-rack safety limiter when measuring EQ gain.
                    let [a, b] = rack.tick([x * 0.1, 0.]);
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
    fn compressor_is_stereo_linked() {
        let mut k = enabled(COMP);
        k[effect(COMP) + 4] = 0.;
        let mut rack = Rack::new(SR);
        rack.prepare(&k, Order::default());
        for _ in 0..12000 {
            let y = rack.tick([0.7, 0.07]);
            assert!((y[0] - 10. * y[1]).abs() < 1e-5);
        }
        assert!(rack.display().reduction > 10.);
    }

    #[test]
    fn live_reorder_changes_the_signal_and_rejects_bad_orders() {
        assert_eq!(Order::from([6; 7]), Order::default());
        let mut rack = Rack::new(SR);
        let mut k = enabled(EQ);
        k[effect(COMP) + POWER] = 1.;
        let mut order = Order::default();
        let mut peaks = [0f32; 2];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for peak in &mut peaks {
                rack.prepare(&k, order);
                for i in 0..24000 {
                    let y = rack.tick([0.1; 2]);
                    if i > 22000 {
                        *peak = peak.max(y[0]);
                    }
                }
                order.move_to(6, 0);
            }
        });
        assert!((peaks[0] - peaks[1]).abs() > 0.02);
    }
}
