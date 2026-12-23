use crate::patch::*;
pub const CORES: [&str; 13] = [
    "Clean", "Ladder", "Diode", "K35", "Vintage", "Comb +", "Comb −", "Damped", "Vowel", "Bank",
    "Harmonic", "Cut warp", "Res warp",
];
pub const SHAPES: [&str; 9] = [
    "Soft", "Hard", "Asym", "Fold", "Rectify", "Diode", "Sine", "Bits", "Drawn",
];
pub const OPS: [&str; 13] = [
    "Manual", "Add", "Multiply", "Min", "Max", "Slew", "Steps", "Hold", "Compare", "Lag", "Curve",
    "Invert", "Bipolar",
];
pub const ENGINES: [&str; 12] = [
    "Table",
    "Sine",
    "Saw",
    "Pulse",
    "Triangle",
    "Noise",
    "Organ",
    "FM",
    "Sample",
    "Granular",
    "Additive",
    "Resynthesis",
];
pub fn pick(n: f32, len: usize) -> usize {
    (n.clamp(0., 1.) * (len - 1) as f32).round() as usize
}
pub fn choices(i: usize) -> Option<&'static [&'static str]> {
    Some(match i {
        143 | 147 | 151 => &[
            "+0", "+1", "+2", "+3", "+4", "+5", "+6", "+7", "+8", "+9", "+10", "+11", "+12",
        ],
        CHAIN_ORDER => &[
            "F1 → F2 → F3",
            "F1 → F3 → F2",
            "F2 → F1 → F3",
            "F2 → F3 → F1",
            "F3 → F1 → F2",
            "F3 → F2 → F1",
        ],
        154 | 161 | TONE3 => &CORES,
        CORE_PAD..CUT3 if (i - CORE_PAD) % 5 < 3 => &CORES,
        PAD3..SEND3 if i - PAD3 < 3 => &CORES,
        157 | 164 | 172 | 351 => &SHAPES,
        175..=177 => &["Cycle", "A", "B", "C", "Self"],
        182 | 189 => &OPS,
        183 | 184 | 190 | 191 => &SOURCES[..19],
        199 => &["Manual", "Loop", "Reverse", "Bounce", "Random", "Free"],
        225 => &[
            "Wood", "Glass", "Metal", "String", "Membrane", "Ceramic", "Custom",
        ],

        200 => &["8 bars", "4 bars", "2 bars", "1 bar", "1/2", "1/4", "1/8"],
        _ => return None,
    })
}
pub fn label(i: usize, n: f32) -> String {
    if let Some(names) = choices(i) {
        return names[pick(n, names.len())].into();
    }
    match i {
        160 | 167 | 354 => format!("+{:.1} ms", 60. * n * n),
        231 => format!("{:+.1} st", 48. * (n - 0.5)),
        236 => format!("{}", 4 + pick(n, 29)),
        248 => format!("{:.2} Hz", 0.05 + 1.8 * n),
        _ => format!("{:.1}%", 100. * n),
    }
}
pub fn help(i: usize) -> &'static str {
    if let Some((_, n)) = engine_control(i) {
        return match n {
            0 | 1 => "Drag the boundaries on the waveform to trim the playback and grain region.",
            2 => "Play the trimmed WAV once or loop it while the note sounds.",
            3 => "Blend stereo sample playback into grains from the same WAV.",
            4 => {
                "Set the grain position inside the trimmed region. Freeze stops the automatic scan."
            }
            5 => "Set each grain’s duration in milliseconds.",
            6 => "Increase the number of overlapping grains.",
            7 => "Randomize the start position of each grain.",
            8 => "Scatter individual grain pitches around the note.",
            9 => "Pull the circles apart to spread the grains across the stereo field.",
            10 => "Set the probability of playing each grain backwards.",
            11 => "Change the envelope applied to each grain.",
            12 => "Slow the grain scan. At 100% the position stays fixed.",
            13 => "Transpose the grains independently of the sample.",
            14 => "Choose how many partials to synthesize, up to 32 per note.",
            15 => "Expand or compress the spacing between partials.",
            16 => "Reduce the level of even harmonics.",
            17 => "Reduce high harmonics relative to the fundamental.",
            18 => "Offset the phase of successive partials.",
            19 => "Fade upper partials faster as the note sounds.",
            20 => "Bend higher partials away from harmonic intervals.",
            21 => "Adjust the brightness of the analyzed peaks.",
            22 => "Drag across the waveform to choose the starting point for resynthesis.",
            23 => "Set the speed and direction of the spectral scan. Center holds one frame.",
            24 => "Smooth changes in the spectrum across frames.",
            25 => "Choose how many spectral peaks to synthesize.",
            26 => "Emphasize rising spectral peaks.",
            _ => "Shift the frequencies of the analyzed peaks together.",
        };
    }
    match variation_key(i){
 DRIFT_MIX.. =>"Blend the played note’s variation with the individual unison lanes. One voice uses the polyphonic pattern alone.",
 416|419|422|425|428|431=>"Set the interval from the oscillator in semitones. Scroll in semitone steps up to two octaves.",
 222|417|420|423|426|429=>"Raise the added voice. Its tuning, level, pan and filter sends follow the oscillator.",
 223|418|421|424|427|430=>"Sweep the added voice from sine through triangle and saw to pulse.",
 TONE..PATHS=>"Choose a core and raise Blend to hear it. Cutoff tunes the core, Type moves the vowel, Return feeds the delayed signal back.",
 PATHS..MATH=>"Adjust the shared filter feedback loop. Cycle uses the original oscillator pairings.",
 MATH..ORBIT=>"Choose inputs and an operation. Route Macro 1 or 2 to use its processed signal on a knob or scene.",
 ORBIT..GRAIN=>"Raise Pad mix to blend scenes by distance. Route modulation to X and Y or record a path.",
 AUX=>"Add noise to the auxiliary filter sends.",
 BODY..DRIFT=>"Raise Body mix and Strike or Bow to excite the resonators. Tune and Tension shape their intervals.",
 238=>"Set the depth of slow pitch movement while a note sounds. Age adds up to 7 cents of extra drift.",
 239=>"Set how far pitch varies at each note start, up to 35 cents sharp or flat.",
 240=>"Set pitch spread for the note and stack patterns. Age adds up to eight cents.",
 241=>"Drag to vary attack, decay and release across all 16 voices. Range includes Age and uses the controls’ full travel.",
 242=>"Drag to vary all three filter cutoffs across all 16 voices. Range includes Age and uses the cutoff controls’ full travel.",
 243=>"Blend in a free-running phase at each note start. At zero each oscillator keeps its normal starting phase.",
 244=>"Add pitch drift and fixed differences in tuning, envelope timing and cutoff. Age still contributes when those amounts are zero.",
 245=>"Add soft saturation to the voice before the amp.",
 246=>"Set pan spread for this oscillator’s notes and stack. Higher bars shift right, lower bars shift left.",
 247=>"Drag to vary oscillator levels across all 16 voices. Lower bars mean quieter voices.",
 248=>"Set how quickly pitch drifts while a note sounds. One hertz is one cycle per second.",
 PLAYBACK..266=>"Edit the selected oscillator's playback and synthesis controls.",
 NETWORK.. =>"Set how much each oscillator modulates the receiving oscillator. Diagonal cells feed an oscillator back into itself.",
 _=>"Draw the transfer function or adjust its nine knots. Select Drawn on a filter or raise Shape mix for the voice."
 }
}
pub fn curve(k: &[f32; N], x: f32) -> f32 {
    let t = (x.clamp(-1., 1.) + 1.) * 4.;
    let i = (t as usize).min(7);
    let a = k[SHAPE + i];
    2. * (a + (k[SHAPE + i + 1] - a) * (t - i as f32)) - 1.
}
#[inline]
pub fn distort(k: &[f32; N], x: f32, amount: f32, kind: f32) -> f32 {
    if amount == 0. {
        return x;
    }
    let a = x * (1. + amount * 12.);
    let y = match pick(kind, 9) {
        0 => a.tanh(),
        1 => a.clamp(-1., 1.),
        2 => (a + 0.45).tanh() - 0.45f32.tanh(),
        3 => 1. - ((a + 1.).rem_euclid(4.) - 2.).abs(),
        4 => a.abs().min(1.),
        5 => a.max(0.).tanh(),
        6 => a.sin(),
        7 => (a.clamp(-1., 1.) * 8.).round() / 8.,
        _ => curve(k, a),
    };
    x + amount * (y - x)
}

use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pad {
    pub nodes: [[f32; 2]; 6],
    pub disabled: [bool; 6],
    pub path: [[f32; 2]; 32],
    pub count: u8,
    #[serde(default)]
    pub paused: bool,
}
impl Default for Pad {
    fn default() -> Self {
        Self {
            nodes: [
                [0.18, 0.22],
                [0.82, 0.22],
                [0.18, 0.78],
                [0.82, 0.78],
                [0.11, 0.73],
                [0.11, 0.27],
            ],
            disabled: [false; 6],
            path: [[0.; 2]; 32],
            count: 0,
            paused: false,
        }
    }
}
impl Pad {
    pub fn advance(&self, phase: f32, dt: f32, k: &[f32; N], bpm: f32) -> f32 {
        if self.paused {
            phase
        } else {
            (phase + dt * pad_speed(k[200], k[199], bpm)).fract()
        }
    }
    pub fn pos(&self, k: &[f32; N], phase: f32) -> [f32; 2] {
        let m = pick(k[199], 6);
        let n = (self.count as usize).min(32);
        if m == 0 || n < 2 {
            return [k[196], k[197]];
        }
        let t = match m {
            2 => 1. - phase,
            3 => 1. - (2. * phase - 1.).abs(),
            4 => ((phase * n as f32).floor() * 0.618034).fract(),
            _ => phase,
        };
        let p = t * (n - 1) as f32;
        let i = (p as usize).min(n - 2);
        std::array::from_fn(|j| {
            (self.path[i][j]
                + (p - i as f32) * (self.path[i + 1][j] - self.path[i][j])
                + k[196 + j]
                - 0.5)
                .clamp(0., 1.)
        })
    }
    pub fn apply(
        &self,
        weights: &mut [f32; 6],
        enabled: [bool; 6],
        k: &[f32; N],
        phase: f32,
        note: u8,
    ) {
        if k[202] <= 0. {
            return;
        }
        let offset = k[201] * (note as f32 / 12.);
        let mut xy = self.pos(k, (phase + offset).fract());
        xy[0] += (phase * 31.416 + note as f32).sin() * k[209] * 0.16;
        xy[1] += (phase * 43.982 + note as f32).cos() * k[209] * 0.16;
        for (i, w) in weights.iter_mut().enumerate() {
            if !enabled[i] || self.disabled[i] {
                continue;
            }
            let r = 0.08 + 0.56 * k[198] + 0.55 * k[203 + i];
            let dist = (xy[0] - self.nodes[i][0]).hypot(xy[1] - self.nodes[i][1]);
            let u = (1. - dist / r).clamp(0., 1.);
            *w = (*w + u * u * (3. - 2. * u) * k[202]).min(1.);
        }
    }
}
pub fn pad_speed(n: f32, mode: f32, bpm: f32) -> f32 {
    if pick(mode, 6) == 5 {
        0.025 * 2f32.powf(8. * n)
    } else {
        bpm / 60. / [32., 16., 8., 4., 2., 1., 0.5][pick(n, 7)]
    }
}

#[derive(Default, Clone, Copy)]
pub struct Processor {
    phases: [f32; 2],
    gate: bool,
    value: [f32; 2],
    prev: [f32; 2],
}
impl Processor {
    pub fn process(&mut self, k: &[f32; N], src: &mut crate::morph::Sources, dt: f32, right: bool) {
        for j in 0..2 {
            let i = MATH + j * 7;
            let op = pick(k[i], OPS.len());
            if op == 0 {
                continue;
            }
            let a = src[pick(k[i + 1], 19)];
            let b = src[pick(k[i + 2], 19)];
            let old = self.value[j];
            let mut x = match op {
                1 => a + b,
                2 => a * b,
                3 => a.min(b),
                4 => a.max(b),
                5 => a,
                6 => a,
                7 => {
                    if b > 0.5 && self.prev[j] <= 0.5 {
                        a
                    } else {
                        old
                    }
                }
                8 => {
                    if a > b {
                        1.
                    } else {
                        0.
                    }
                }
                9 => a,
                10 => curve(k, a),
                11 => 1. - a,
                _ => 2. * a - 1.,
            };
            self.prev[j] = b;
            if op == 6 || k[i + 5] > 0. {
                let steps = 1. + (k[i + 5] * 31.).round();
                x = (x * steps).round() / steps;
            }
            let lag = k[i + 4].powi(2) * 2. + if op == 5 || op == 9 { 0.025 } else { 0. };
            if lag > 0. {
                let delta = x - old;
                x = old
                    + if op == 5 {
                        delta.clamp(-dt / lag, dt / lag)
                    } else {
                        delta * dt / (dt + lag)
                    };
            }
            self.value[j] = x;
            src[9 + j] = (x * (1. + 3. * k[i + 3]) + if right { k[i + 6] } else { -k[i + 6] })
                .clamp(-1., 1.);
        }
    }
}
#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Responses(pub [[u8; 17]; 32]);
impl Responses {
    pub fn map(&self, mode: u8, x: f32) -> f32 {
        let Some(row) = self.0.get(mode.wrapping_sub(5) as usize) else {
            return crate::modulation::remap(mode, x);
        };
        let t = x.abs().min(1.) * 16.;
        let i = (t as usize).min(15);
        ((row[i] as f32 + (row[i + 1] as f32 - row[i] as f32) * (t - i as f32)) / 255.).copysign(x)
    }
}

use crate::assets::Clip;
use std::f32::consts::{PI, TAU};
pub fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}
#[derive(Default, Clone, Copy)]
struct Grain {
    pos: f32,
    step: f32,
    phase: f32,
    speed: f32,
    pan: f32,
}
#[derive(Default, Clone, Copy)]
pub struct Cloud {
    grains: [Grain; 12],
    seed: u32,
    next: f32,
    cursor: f32,
    slot: usize,
}
impl Cloud {
    pub fn seek(&mut self, position: f32) {
        *self = Self {
            cursor: position,
            ..Self::default()
        }
    }
    #[inline]
    pub fn tick<const SIDE: usize>(
        &mut self,
        k: &[f32],
        clip: &Clip,
        rate: f32,
        ratio: f32,
        range: (usize, usize),
    ) -> [f32; 2] {
        let (start, n) = range;
        let duration = 0.012 + k[2].powi(2) * 0.48;
        let density = 1. + 10. * k[3];
        if self.next <= 0. {
            let pos = (k[1] + self.cursor + (random(&mut self.seed) - 0.5) * k[4]).rem_euclid(1.);
            let pitch = 48. * (k[10] - 0.5) + k[5] * 24. * (random(&mut self.seed) - 0.5);
            let step = clip.rate as f32 / rate
                * ratio
                * (pitch / 12.).exp2()
                * if random(&mut self.seed) < k[7] {
                    -1.
                } else {
                    1.
                };
            self.grains[self.slot] = Grain {
                pos: pos * n as f32,
                step,
                phase: 0.,
                speed: 1. / (duration * rate),
                pan: (2. * random(&mut self.seed) - 1.) * k[6],
            };
            self.slot = (self.slot + 1) % 12;
            self.next +=
                duration * rate / density * (1. + 0.15 * k[4] * (2. * random(&mut self.seed) - 1.));
        }
        self.next -= 1.;
        self.cursor = (self.cursor + (1. - k[9]) * clip.rate as f32 / (rate * n as f32)).fract();
        let mut out = [0.; 2];
        for g in &mut self.grains {
            if g.speed == 0. || g.phase >= 1. {
                continue;
            }
            let win = (PI * g.phase).sin();
            let gain = win * (1. - k[8] + k[8] * win);
            // Trimming can shorten the loop while a grain is playing.
            // Only wrap on a boundary crossing, never divide for an in-range tap.
            let index = g.pos as usize;
            let a = if index < n { index } else { index % n };
            let b = if a + 1 == n { 0 } else { a + 1 };
            let frac = g.pos.fract();
            let [left, right] = clip.pcm[start + a].map(f32::from);
            let [next_left, next_right] = clip.pcm[start + b].map(f32::from);
            if SIDE != 1 {
                out[0] += (left + frac * (next_left - left)) * gain * (1. - g.pan)
            }
            if SIDE != 0 {
                out[1] += (right + frac * (next_right - right)) * gain * (1. + g.pan)
            }
            let pos = g.pos + g.step;
            g.pos = if pos >= 0. && pos < n as f32 {
                pos
            } else {
                pos.rem_euclid(n as f32)
            };
            g.phase += g.speed;
        }
        out.map(|x| x / (32768. * density.sqrt()))
    }
}
#[derive(Clone, Copy, Default)]
struct Mode {
    x: f32,
    y: f32,
    a: f32,
    b: f32,
    gain: f32,
}
#[derive(Default)]
pub struct Body {
    modes: [Mode; 32],
    seed: u32,
    age: f32,
    count: usize,
    until: usize,
}
impl Body {
    pub fn tick(&mut self, k: &[f32; N], input: f32, hz: f32, rate: f32) -> f32 {
        if k[BODY] == 0. {
            return input;
        }
        if self.until == 0 {
            let m = pick(k[225], 7);
            let mut rng = 97;
            let base = hz * (4. * (k[231] - 0.5)).exp2();
            self.count = 4 + pick(k[236], 29);
            for (i, mode) in self.modes[..self.count].iter_mut().enumerate() {
                let n = i as f32 + 1.;
                let ratio = match m {
                    0 => n.powf(1.24),
                    1 => n.powf(1.51),
                    2 => n * (1. + 0.27 * random(&mut rng)),
                    3 => n,
                    4 => n.sqrt(),
                    5 => n.powf(1.36),
                    _ => n.powf(0.6 + k[230]),
                };
                let freq = base * ratio * (1. + k[233] * 0.015 * n * n + k[230] * 0.013 * n);
                let angle = TAU * (freq / rate).min(0.46);
                let time =
                    (0.03 + 8. * k[228].powi(2)) * (1. + k[234] * 2.) / (1. + k[229] * n * 0.65);
                let decay = (-6.91 / (time * rate)).exp();
                let (s, c) = angle.sin_cos();
                mode.a = c * decay;
                mode.b = s * decay;
                mode.gain = if freq < rate * 0.45 {
                    (n * (0.5 + 0.49 * k[235]) * PI).sin() / n.powf(1.35 - k[232])
                } else {
                    0.
                };
            }
            self.until = 32;
        }
        self.until -= 1;
        let noise = 2. * random(&mut self.seed) - 1.;
        let hit = if self.age == 0. { k[226] } else { 0. };
        let x = hit
            + 0.04 * input
            + noise
                * (k[227] * 0.004
                    + k[226] * 0.06 * (1. - self.age / (0.001 + k[237] * 0.04)).max(0.));
        self.age += 1. / rate;
        let mut y = 0.;
        for mode in &mut self.modes[..self.count] {
            let a = mode.x * mode.a - mode.y * mode.b + x * mode.gain;
            mode.y = mode.x * mode.b + mode.y * mode.a;
            mode.x = a;
            y += mode.y;
        }
        input + k[BODY] * ((y * 0.5).tanh() - input)
    }
}

pub const BINS: usize = 24;
#[derive(Default)]
pub struct Analysis {
    frames: Vec<[[f32; 2]; BINS]>,
}
impl Analysis {
    pub fn new(pcm: &[[i16; 2]], rate: u32) -> Self {
        use rustfft::{num_complex::Complex32, FftPlanner};
        const SIZE: usize = 2048;
        let fft = FftPlanner::new().plan_fft_forward(SIZE);
        let count = (pcm.len() / 512).clamp(2, 256);
        let mut frames = Vec::with_capacity(count);
        for j in 0..count {
            let start = j * pcm.len().saturating_sub(SIZE) / (count - 1);
            let mut bins: Vec<_> = (0..SIZE)
                .map(|i| {
                    let [a, b] = pcm.get(start + i).copied().unwrap_or_default();
                    Complex32::new(
                        (a as f32 + b as f32) / 65536.
                            * (PI * i as f32 / SIZE as f32).sin().powi(2),
                        0.,
                    )
                })
                .collect();
            fft.process(&mut bins);
            let mut peaks: Vec<_> = (1..SIZE / 2)
                .filter(|&i| {
                    bins[i].norm_sqr() > bins[i - 1].norm_sqr()
                        && bins[i].norm_sqr() >= bins[i + 1].norm_sqr()
                })
                .collect();
            peaks.sort_by(|&a, &b| bins[b].norm_sqr().total_cmp(&bins[a].norm_sqr()));
            peaks.truncate(BINS);
            peaks.sort();
            frames.push(std::array::from_fn(|i| {
                if let Some(&b) = peaks.get(i) {
                    [
                        b as f32 * rate as f32 / SIZE as f32,
                        bins[b].norm() * 4. / SIZE as f32,
                    ]
                } else {
                    [0.; 2]
                }
            }));
        }
        Self { frames }
    }
}
impl Analysis {
    pub fn at(&self, n: f32) -> Option<&[[f32; 2]; BINS]> {
        self.frames
            .get((n * self.frames.len().saturating_sub(1) as f32) as usize)
    }
}
#[derive(Default, Clone, Copy)]
pub struct Partials {
    phases: [f32; 32],
    steps: [f32; 32],
    gains: [f32; 32],
    age: f32,
    until: usize,
    count: usize,
}
impl Partials {
    pub fn tick(&mut self, k: &[f32], hz: f32, rate: f32) -> f32 {
        if self.until == 0 {
            self.count = 1 + pick(k[0], 32);
            for i in 0..self.count {
                let n = (i + 1) as f32;
                let f = hz * n.powf(0.5 + k[1]) * (1. + 0.004 * k[6] * n * n);
                if f >= rate * 0.47 {
                    self.count = i;
                    break;
                }
                self.steps[i] = f / rate;
                self.gains[i] = (if i % 2 == 1 { 1. - k[2] } else { 1. })
                    * n.powf(-0.5 - k[3])
                    * (-self.age * n * k[5]).exp();
            }
            self.until = 32;
        }
        self.until -= 1;
        self.age += 1. / rate;
        let mut y = 0.;
        for i in 0..self.count {
            y += self.gains[i] * (TAU * (self.phases[i] + k[4] * i as f32)).sin();
            self.phases[i] = (self.phases[i] + self.steps[i]).fract();
        }
        y * 0.32
    }
}
#[derive(Default, Clone, Copy)]
pub struct Scan {
    phases: [f32; BINS],
    rates: [f32; BINS],
    levels: [f32; BINS],
    until: usize,
    count: usize,
}
impl Scan {
    pub fn tick(&mut self, k: &[f32], clip: &Clip, hz: f32, rate: f32, pos: f32) -> f32 {
        let frames = &clip.analysis.frames;
        if frames.is_empty() {
            return 0.;
        }
        if self.until == 0 {
            let p = pos * (frames.len() - 1) as f32;
            let idx = p as usize;
            self.count = 1 + pick(k[4], BINS);
            for j in 0..self.count {
                let [f, a] = frames[idx][j];
                let [f2, b] = frames[(idx + 1).min(frames.len() - 1)][j];
                let freq =
                    (f + (f2 - f) * p.fract()) * (hz / 261.6256) * (4. * (k[6] - 0.5)).exp2();
                self.rates[j] = (freq / rate).min(0.47);
                let tilt = ((j + 1) as f32).powf(k[0] - 0.5);
                let level = if freq < 0.47 * rate {
                    (a + (b - a) * p.fract() + k[5] * (b - a).max(0.) * 3.) * tilt
                } else {
                    0.
                };
                self.levels[j] += (level - self.levels[j]) * (1. - 0.995 * k[3]);
            }
            self.until = 32;
        }
        self.until -= 1;
        let mut y = 0.;
        for i in 0..self.count {
            y += self.levels[i] * (TAU * self.phases[i]).sin();
            self.phases[i] = (self.phases[i] + self.rates[i]).fract();
        }
        y
    }
}

pub const GENERATOR_MODES: [&str; 6] = ["Manual", "Loop", "One shot", "Gated", "Steps", "Formula"];
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Generator {
    pub formula: crate::formula::Formula,
    pub mode: u8,
    pub points: [u8; 17],
    pub sync: bool,
}
impl Default for Generator {
    fn default() -> Self {
        Self {
            mode: 0,
            formula: Default::default(),
            points: std::array::from_fn(|i| ((1. - (i as f32 / 8. - 1.).abs()) * 255.) as u8),
            sync: false,
        }
    }
}
impl Generator {
    pub fn sample(&self, t: f32) -> f32 {
        let p = t.clamp(0., 1.) * 16.;
        let i = (p as usize).min(15);
        let a = self.points[i] as f32;
        (a + if self.mode == 4 {
            0.
        } else {
            (self.points[i + 1] as f32 - a) * (p - i as f32)
        }) / 255.
    }
}
impl Processor {
    pub fn generate(
        &mut self,
        settings: &crate::modulation::Settings,
        src: &mut crate::morph::Sources,
        dt: f32,
        gate: bool,
    ) {
        for (j, g) in settings.design.generators.iter().enumerate() {
            if g.mode == 0 {
                continue;
            }
            let speed = src[11 + j];
            let step = dt
                * if g.sync {
                    pad_speed(speed, 0., settings.bpm)
                } else {
                    rate(speed)
                };
            let phase = &mut self.phases[j];
            if gate && !self.gate {
                *phase = 0.;
            }
            let t = *phase;
            src[11 + j] = if g.mode == 5 {
                g.formula.evaluate(t, g.sample(t), src)
            } else {
                g.sample(t)
            };
            *phase = match g.mode {
                2 => (t + step).min(1.),
                3 if gate => (t + step).min(0.75),
                3 => (t + step).min(1.),
                _ => (t + step).fract(),
            };
        }
        self.gate = gate;
    }
}
