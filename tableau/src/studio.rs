use crate::patch::*;
pub const CORE_SVF_12: usize = 0;
pub const CORE_CASCADE_24: usize = 1;
#[allow(dead_code)]
pub const CORE_NOTCH: usize = 2;
pub const CORE_BELL: usize = 3;
pub const CORE_SEM: usize = 4;
pub const CORE_TRANSISTOR: usize = 5;
pub const CORE_IR3109: usize = 6;
pub const CORE_CEM3320: usize = 7;
pub const CORE_SSM2040: usize = 8;
pub const CORE_OTA: usize = 9;
pub const CORE_DIODE: usize = 10;
pub const CORE_K35: usize = 11;
pub const CORE_COMB_PLUS: usize = 12;
pub const CORE_COMB_MINUS: usize = 13;
pub const CORE_STRING: usize = 14;
pub const CORE_PIPE: usize = 15;
pub const CORE_FORMANT: usize = 16;
pub const CORE_BANK: usize = 17;
pub const CORE_HARMONIC: usize = 18;
pub const CORE_CUT_WARP: usize = 19;
pub const CORE_RES_WARP: usize = 20;

pub const CORES: [&str; 21] = [
    "SVF 12", "Cascade 24", "Notch", "Bell",
    "SEM", "Transistor", "IR3109", "CEM3320", "SSM2040", "OTA", "Diode", "K35",
    "Comb +", "Comb −", "String", "Pipe", "Formant", "Bank", "Harmonic",
    "Cut warp", "Res warp",
];
pub const fn core_value(index: usize) -> f32 {
    index as f32 / (CORES.len() - 1) as f32
}
pub const SHAPES: [&str; 11] = [
    "Soft", "Hard", "Asym", "Fold", "Rectify", "Diode", "Sine", "Bits", "Drawn",
    "Overload", "Slew",
];
pub const MEMORYLESS_SHAPES: usize = 9;
pub const OPS: [&str; 13] = [
    "Manual", "Add", "Multiply", "Min", "Max", "Slew", "Steps", "Hold", "Compare", "Lag", "Curve",
    "Invert", "Bipolar",
];
pub const ENGINES: [&str; 13] = [
    "Table",
    "Sine",
    "Saw",
    "Pulse",
    "Triangle",
    "Noise",
    "Sampler",
    "Additive",
    "Resynthesis",
    "DSF",
    "Live In",
    "Live Cloud",
    "Basic",
];
pub fn pick(n: f32, len: usize) -> usize {
    (n.clamp(0., 1.) * (len - 1) as f32).round() as usize
}
pub fn choices(i: usize) -> Option<&'static [&'static str]> {
    Some(match i {
        crate::effects::J_MODE => &crate::effects::J_MODES,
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
        157 | 164 | 351 => &SHAPES,
        172 => &SHAPES[..MEMORYLESS_SHAPES],
        175..=177 => &["Cycle", "A", "B", "C", "Self"],
        182 | 189 => &OPS,
        183 | 184 | 190 | 191 => &SOURCES,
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
 IN_MAIN_GAIN|IN_AUX_GAIN=>"Set the input gain for this stereo bus (0 dB at center, mute at bottom, +24 dB at top).",
 IN_MAIN_WIDTH|IN_AUX_WIDTH=>"Adjust stereo width for this input bus (0% mono, 100% unchanged, 200% wide).",
 IN_THRU_LEVEL=>"Mix the Primary stereo input straight into the Effects Rack even with zero MIDI notes held.",
 IN_GATE_THRESH=>"Set the threshold for Audio Gate mode to open and hold a voice automatically.",
 BODY_EXT_EXCITE=>"Feed the selected external audio input into the 32-mode physical resonator as a live exciter.",
 AUDIO_EXT_MAIN=>"Scale 2x upsampled Primary audio as an audio-rate modulation source inside the voice loop.",
 AUDIO_EXT_AUX=>"Scale 2x upsampled Auxiliary audio as an audio-rate modulation source inside the voice loop.",
 i if OSC_SYMMETRY.contains(&i) =>"Stretch the first or second half of each cycle without changing pitch. 50% keeps the original waveform.",
 i if OSC_TRACK.contains(&i) =>"Set oscillator pitch tracking around A4. At 100% it follows notes, bend and glide. At 0% Pitch tunes a fixed frequency.",
 i if WAVE_X.contains(&i) =>"Mix Sine and Saw on the left with Triangle and Pulse on the right.",
 i if WAVE_Y.contains(&i) =>"Mix Sine and Triangle at the top with Saw and Pulse at the bottom.",
 i if FILTER_MODE_Y.contains(&i) =>"Pull down from the LP–BP–HP ridge toward a direct LP + HP bridge.",
 i if FILTER_SPREAD.contains(&i) =>"Drag to vary this filter’s cutoff across all 16 voices.",
 NOISE_PM..NOISE_END =>"Route phase, FM or ring modulation between Noise and the oscillators. The modulation tap is before Level.",
 FX_EXT..FX_END =>"Adjust the insert effect. Power scales Mix continuously and clears history when bypassed.",
 416|419|422|425|428|431=>"Set the interval from the oscillator in semitones. Scroll in semitone steps up to two octaves.",
 222|417|420|423|426|429=>"Raise the added voice. Its tuning, level, pan and filter sends follow the oscillator.",
 223|418|421|424|427|430=>"Sweep the added voice from sine through triangle and saw to pulse.",
 TONE..PATHS=>"Blend between four filter cores on the quadrant pad. Drive saturates pre or post filter; Return feeds the delayed signal back.",
 PATHS..MATH=>"Adjust the shared filter feedback loop. Cycle uses the original oscillator pairings.",
 MATH..ORBIT=>"Choose inputs and an operation. Route Macro 1 or 2 to use its processed signal on a knob or scene.",
 ORBIT..GRAIN=>"Move from the centre towards a scene to blend it in. Modulate X and Y or record a path.",
 AUX=>"Set the level of the noise or audio input routed through Feed.",
 BODY..DRIFT=>"Raise Mix and Strike or Bow to excite the resonators. Tune and Stiffness shape their intervals.",
 238=>"Set the depth of slow pitch movement while a note sounds.",
 239=>"Set how far pitch varies at each note start, up to 35 cents sharp or flat.",
 240=>"Set pitch spread for the note and stack patterns.",
 241=>"Drag to vary attack, decay and release across all 16 voices.",
 243=>"Blend in a free-running phase at each note start. At zero each oscillator keeps its normal starting phase.",
 246=>"Set pan spread for this oscillator’s notes and stack. Higher bars shift right, lower bars shift left.",
 247=>"Drag to vary oscillator levels across all 16 voices. Lower bars mean quieter voices.",
 248=>"Set how quickly pitch drifts while a note sounds. One hertz is one cycle per second.",
 PLAYBACK..266=>"Edit the selected oscillator's playback and synthesis controls.",
 NETWORK.. =>"Set how much each oscillator modulates the receiving oscillator. Diagonal cells feed an oscillator back into itself.",
 _=>"Draw the transfer function or adjust its nine knots. Select Drawn on a filter or enable Waveshaper in Effects."
 }
}
pub fn curve(k: &[f32; N], x: f32) -> f32 {
    curve_value(&k[SHAPE..SHAPE + 9], x)
}
pub fn curve_value(points: &[f32], x: f32) -> f32 {
    let t = (x.clamp(-1., 1.) + 1.) * 4.;
    let i = (t as usize).min(7);
    let a = points[i];
    2. * (a + (points[i + 1] - a) * (t - i as f32)) - 1.
}
#[inline]
pub fn distort(k: &[f32; N], x: f32, amount: f32, kind: f32) -> f32 {
    distort_choice(k, x, amount, pick(kind, MEMORYLESS_SHAPES))
}
#[inline]
pub fn distort_choice(k: &[f32; N], x: f32, amount: f32, kind: usize) -> f32 {
    if amount == 0. {
        return x;
    }
    let a = x * (1. + amount * 12.);
    let y = match kind {
        0 => a.tanh(),
        1 => a.clamp(-1., 1.),
        2 => (a + 0.45).tanh() - 0.45f32.tanh(),
        3 => crate::waves::fold(a),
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
    pub nodes: [[f32; 2]; SLOTS.len()],
    pub disabled: [bool; SLOTS.len()],
    pub path: [[f32; 2]; 32],
    pub count: u8,
    #[serde(default)]
    pub paused: bool,
}
impl Default for Pad {
    fn default() -> Self {
        Self {
            // Clockwise, starting at twelve o'clock on a circle of radius 0.42.
            nodes: [
                [0.5, 0.08],
                [0.89944, 0.37021],
                [0.74687, 0.83979],
                [0.25313, 0.83979],
                [0.10056, 0.37021],
            ],
            disabled: [false; SLOTS.len()],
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
    pub fn active(&self, p: &Patch) -> bool {
        let k = &p.knobs;
        k[196] != 0.5
            || k[197] != 0.5
            || k[209] != 0.
            || (self.count >= 2 && pick(k[199], 6) != 0)
            || p.depth
                .iter()
                .any(|r| [196, 197, 199, 209].iter().any(|&i| r[i] != 0.))
    }

    // Resolve the cursor in the triangle between centre and the planets
    // either side of it. The two coefficients are also distances along
    // the spokes. Project points outside the polygon onto its boundary.
    pub fn weights_at(&self, xy: [f32; 2]) -> crate::morph::Weights {
        let [x, y] = xy.map(|v| v - 0.5);
        let mut weights = [0.; SLOTS.len()];
        if x == 0. && y == 0. {
            return weights;
        }
        // Nodes can be rearranged. Pick the closest ray on each side.
        let mut sides = [None; 2];
        let mut best = [f32::NEG_INFINITY; 2];
        for (i, node) in self.nodes.iter().enumerate() {
            let [a, b] = node.map(|v| v - 0.5);
            let det = a * y - b * x;
            let dot = x * a + y * b;
            if det.abs() < 1e-7 && dot > 0. {
                weights[i] = (dot / (a * a + b * b)).min(1.);
                return weights;
            }
            let side = usize::from(det < 0.);
            let score = dot / det.abs();
            if score > best[side] {
                best[side] = score;
                sides[side] = Some((i, a, b));
            }
        }
        if let [Some((i, a, b)), Some((j, c, d))] = sides {
            let det = a * d - b * c;
            if det > 1e-7 {
                let u = x * d - y * c;
                let v = a * y - b * x;
                let scale = det.max(u + v);
                weights[i] = u / scale;
                weights[j] = v / scale;
            }
        }
        weights
    }

    pub fn point(&self, weights: crate::morph::Weights) -> [f32; 2] {
        let total = weights.iter().sum::<f32>().max(1.);
        std::array::from_fn(|axis| {
            0.5 + self
                .nodes
                .iter()
                .zip(weights)
                .map(|(node, w)| (node[axis] - 0.5) * w)
                .sum::<f32>()
                / total
        })
    }

    pub fn apply(
        &self,
        weights: &mut crate::morph::Weights,
        enabled: [bool; SLOTS.len()],
        k: &[f32; N],
        phase: f32,
        note: u8,
    ) {
        let offset = k[201] * (note as f32 / 12.);
        let mut xy = self.pos(k, (phase + offset).fract());
        if k[209] != 0. {
            xy[0] += (phase * 31.416 + note as f32).sin() * k[209] * 0.16;
            xy[1] += (phase * 43.982 + note as f32).cos() * k[209] * 0.16;
        }
        let orbit = self.weights_at(xy);
        for (i, w) in weights.iter_mut().enumerate() {
            if enabled[i] && !self.disabled[i] {
                *w = (*w + orbit[i]).min(1.);
            }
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
    gesture_y: [f32; EXPRESSION_SOURCES.len()],
}
impl Processor {
    pub fn process(&mut self, k: &[f32; N], src: &mut crate::morph::Sources, dt: f32, right: bool) {
        for j in 0..2 {
            let i = MATH + j * 7;
            let op = pick(k[i], OPS.len());
            if op == 0 {
                continue;
            }
            let a = src[pick(k[i + 1], SOURCES.len())];
            let b = src[pick(k[i + 2], SOURCES.len())];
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
    /// Live granular synthesis reading directly from the 2s stereo RingBuffer.
    /// `k` is `&k[grain(j)..]` (Cloud, Position, Size, Density, Scatter, Detune,
    /// Width, Reverse, Window, Freeze, Grain pitch).
    #[inline]
    pub fn tick_live<const SIDE: usize>(
        &mut self,
        k: &[f32],
        ring: &crate::input::RingBuffer,
        rate: f32,
        ratio: f32,
        eco: bool,
    ) -> [f32; 2] {
        let len = ring.len().max(2) as f32;
        let duration = 0.012 + k[2].powi(2) * 0.48;
        let density = 1. + (if eco { 3. } else { 10. }) * k[3];
        let max_grains = if eco { 4 } else { 12 };
        if self.next <= 0. {
            let lookback = (k[1] * 0.9 + (random(&mut self.seed) - 0.5) * k[4] * 0.4)
                .clamp(0.002, 0.98)
                * len;
            let pitch = 48. * (k[10] - 0.5) + k[5] * 24. * (random(&mut self.seed) - 0.5);
            let step = ratio
                * (pitch / 12.).exp2()
                * if random(&mut self.seed) < k[7] {
                    -1.
                } else {
                    1.
                };
            self.grains[self.slot] = Grain {
                pos: lookback,
                step: 1. - step, // drift relative to advancing write head
                phase: 0.,
                speed: 1. / (duration * rate),
                pan: (2. * random(&mut self.seed) - 1.) * k[6],
            };
            self.slot = (self.slot + 1) % max_grains;
            self.next +=
                duration * rate / density * (1. + 0.15 * k[4] * (2. * random(&mut self.seed) - 1.));
        }
        self.next -= 1.;
        let mut out = [0.; 2];
        for g in &mut self.grains[..max_grains] {
            if g.speed == 0. || g.phase >= 1. {
                continue;
            }
            let win = (PI * g.phase).sin();
            let gain = win * (1. - k[8] + k[8] * win);
            let [left, right] = ring.read_back(g.pos);
            if SIDE != 1 {
                out[0] += left * gain * (1. - g.pan);
            }
            if SIDE != 0 {
                out[1] += right * gain * (1. + g.pan);
            }
            // Freeze slows write-head drift so grains dwell on the same slice
            let next_pos = g.pos + g.step * (1. - k[9]);
            g.pos = next_pos.clamp(2., len - 2.);
            g.phase += g.speed;
        }
        out.map(|x| x / density.sqrt())
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyPlace {
    #[default]
    PostFilters,
    PreFilters,
    Parallel,
}
impl BodyPlace {
    pub const ALL: [Self; 3] = [Self::PostFilters, Self::PreFilters, Self::Parallel];
    pub fn label(self) -> &'static str {
        match self {
            Self::PostFilters => "Post-filters",
            Self::PreFilters => "Pre-filters",
            Self::Parallel => "Parallel",
        }
    }
}
fn material_ratio(material: usize, n: f32, tension: f32, jitter: f32) -> f32 {
    match material {
        0 => n.powf(1.24),
        1 => n.powf(1.51),
        2 => n * (1. + 0.27 * jitter),
        3 => n,
        4 => n.sqrt(),
        5 => n.powf(1.36),
        _ => n.powf(0.6 + tension),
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
    mode_inputs: [f32; 9],
    seed: u32,
    age: f32,
    count: usize,
    until: usize,
    last_y: f32,
    prev_y: f32,
    mallet_lp: f32,
    prev_dz: f32,
    restrike: f32,
}
impl Body {
    fn prepare_modes(&mut self, k: &[f32; N], hz: f32, rate: f32, eco: bool) {
        let raw_count = 4 + pick(k[236], 29);
        let count = if eco { raw_count.min(12) } else { raw_count };
        // Strike, bow and mix change the excitation, not the mode coefficients.
        let inputs = [
            hz, rate, k[225], k[228], k[229], k[231], k[232], k[233], k[235],
        ];
        if self.count == count && self.mode_inputs == inputs {
            return;
        }
        self.count = count;
        self.mode_inputs = inputs;
        let pos = k[225].clamp(0., 1.) * 6.;
        let m0 = (pos as usize).min(5);
        let frac = pos - m0 as f32;
        let base = hz * (4. * (k[231] - 0.5)).exp2();
        let stiffness = k[233];
        for (i, mode) in self.modes[..self.count].iter_mut().enumerate() {
            let n = i as f32 + 1.;
            let jitter = (((i as u32).wrapping_mul(2654435761) >> 8) as f32) / 16777216.;
            let r0 = material_ratio(m0, n, stiffness, jitter);
            let r1 = material_ratio(m0 + 1, n, stiffness, jitter);
            let ratio = r0 + (r1 - r0) * frac;
            let freq = base * ratio * (1. + stiffness * (0.015 * n * n + 0.013 * n));
            let angle = TAU * (freq / rate).min(0.46);
            let time = (0.03 + 16. * k[228].powi(2)) / (1. + k[229] * n * 0.65);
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
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tick_expressive(
        &mut self,
        k: &[f32; N],
        input: f32,
        ext_exciter: f32,
        hz: f32,
        rate: f32,
        dz: f32,
        touch_mode: bool,
        eco: bool,
    ) -> f32 {
        if k[BODY] == 0. {
            return input;
        }
        if self.until == 0 {
            self.prepare_modes(k, hz, rate, eco);
            self.until = 32;
        }
        self.until -= 1;
        let noise = 2. * random(&mut self.seed) - 1.;
        if touch_mode && dz > 0.25 && self.prev_dz <= 0.25 {
            self.restrike = (dz * k[226]).clamp(0., 1.);
        }
        self.prev_dz = dz;
        let hit = if self.age == 0. { k[226] } else { 0. } + self.restrike;
        self.restrike = 0.;
        let attack_coeff = 1. - 0.96 * k[237];
        let strike_noise = noise
            * k[226]
            * 0.06
            * (1. - self.age / (0.001 + k[237] * 0.04)).max(0.);
        self.mallet_lp += attack_coeff * ((hit + strike_noise) - self.mallet_lp);
        let bow = k[227];
        let bow_drive = if bow > 0.0001 {
            let vel = (self.last_y - self.prev_y).clamp(-4., 4.);
            let bow_vel = 0.25 + 0.9 * bow;
            let dv = bow_vel - vel;
            let friction = (bow * 0.12 * dv / (0.12 + 6. * dv * dv)).clamp(-0.6, 0.6);
            let rosin = noise * bow * (0.002 + 0.006 * dv.abs().min(1.));
            friction + rosin
        } else {
            0.
        };
        let x = (self.mallet_lp + 0.04 * input + 0.25 * k[BODY_EXT_EXCITE] * ext_exciter + bow_drive)
            .tanh();
        self.age += 1. / rate;
        let mut y = 0.;
        for mode in &mut self.modes[..self.count] {
            let a = mode.x * mode.a - mode.y * mode.b + x * mode.gain;
            mode.y = mode.x * mode.b + mode.y * mode.a;
            mode.x = a;
            y += mode.y;
        }
        self.prev_y = self.last_y;
        self.last_y = y;
        input + k[BODY] * ((y * 0.5).tanh() - input)
    }
}

#[test]
fn body_modes_match_uncached_refreshes_across_control_changes() {
    let mut cached = Body::default();
    let mut reference = Body::default();
    let mut k = Patch::default().knobs;
    k[BODY] = 0.7;
    k[236] = 1.;
    for i in 0..1200 {
        if i % 64 == 11 {
            let key = [225, 228, 229, 231, 232, 233, 235, 236][i / 64 % 8];
            k[key] = 0.73 - 0.0004 * i as f32;
        }
        let hz = if i < 683 { 110. } else { 220. };
        let sr = if i < 812 { 96000. } else { 88200. };
        let tick = |body: &mut Body| {
            body.tick_expressive(&k, 0.4, 0., hz, sr, 0., false, (321..565).contains(&i))
        };
        reference.mode_inputs = [0.; 9];
        assert_eq!(tick(&mut cached).to_bits(), tick(&mut reference).to_bits(), "tick {i}");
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
const SINE_LUT_LEN: usize = 2048;

#[inline(always)]
pub(crate) fn sin_turns(turns: f32) -> f32 {
    static LUT: std::sync::OnceLock<[f32; SINE_LUT_LEN + 1]> = std::sync::OnceLock::new();
    let lut = LUT.get_or_init(|| {
        std::array::from_fn(|i| {
            if i == SINE_LUT_LEN {
                0.0
            } else {
                (TAU * i as f32 / SINE_LUT_LEN as f32).sin()
            }
        })
    });
    let wrapped = turns - turns.floor();
    let pos = wrapped * SINE_LUT_LEN as f32;
    let idx = (pos as usize) & (SINE_LUT_LEN - 1);
    let frac = pos - idx as f32;
    lut[idx] + frac * (lut[idx + 1] - lut[idx])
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
            y += self.gains[i] * sin_turns(self.phases[i] + k[4] * i as f32);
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
            y += self.levels[i] * sin_turns(self.phases[i]);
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
pub const GESTURE_DRIVERS: [&str; 8] = [
    "Pressure (Z)",
    "Strike (dZ)",
    "Slide (Y)",
    "Key (X)",
    "Velocity",
    "Env 1",
    "LFO 1",
    "Voice energy",
];
pub const GESTURE_COMBINES: [&str; 4] = ["Multiply", "Add", "Gate", "Invert"];
pub const SLIDE_SWEEP: usize = 6;
pub const VELOCITY_CURVE: usize = 7;
pub const GESTURE_RECIPES: [&str; 8] = [
    "Bow Swell",
    "Strike vs Bow",
    "Keyboard Tilt",
    "Pressure × Slide",
    "Touch Vibrato",
    "Resonance Duck",
    "Slide Sweep",
    "Velocity Curve",
];
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GestureSpec {
    pub driver: u8,
    pub curve: f32,
    pub key_tilt: f32,
    pub slide_mod: f32,
    pub combine: u8,
    pub rise: u8,
    pub persist: u8,
}
impl Default for GestureSpec {
    fn default() -> Self {
        Self::recipe(0)
    }
}
impl GestureSpec {
    pub fn recipe(index: usize) -> Self {
        match index % GESTURE_RECIPES.len() {
            0 => Self {
                driver: 0,
                curve: 0.72,
                key_tilt: 0.42,
                slide_mod: 0.5,
                combine: 0,
                rise: 4,
                persist: 8,
            }, // Bow Swell
            1 => Self {
                driver: 1,
                curve: 0.35,
                key_tilt: 0.5,
                slide_mod: 0.5,
                combine: 0,
                rise: 1,
                persist: 7,
            }, // Strike vs Bow
            2 => Self {
                driver: 3,
                curve: 0.5,
                key_tilt: 0.5,
                slide_mod: 0.5,
                combine: 0,
                rise: 0,
                persist: 0,
            }, // Keyboard Tilt
            3 => Self {
                driver: 0,
                curve: 0.65,
                key_tilt: 0.5,
                slide_mod: 1.0,
                combine: 0,
                rise: 6,
                persist: 9,
            }, // Pressure × Slide
            4 => Self {
                driver: 6,
                curve: 0.5,
                key_tilt: 0.5,
                slide_mod: 0.5,
                combine: 2,
                rise: 3,
                persist: 6,
            }, // Touch Vibrato
            VELOCITY_CURVE => Self {
                driver: 4,
                curve: 0.65,
                key_tilt: 0.5,
                slide_mod: 0.5,
                combine: 0,
                rise: 0,
                persist: 0,
            },
            SLIDE_SWEEP => Self {
                driver: 2,
                curve: 0.5,
                key_tilt: 0.5,
                slide_mod: 0.5,
                combine: 0,
                rise: 4,
                persist: 8,
            },
            _ => Self {
                driver: 7,
                curve: 0.45,
                key_tilt: 0.5,
                slide_mod: 0.5,
                combine: 3,
                rise: 4,
                persist: 8,
            }, // Resonance Duck
        }
    }
    pub fn evaluate_raw(self, src: &crate::morph::Sources, ctx: crate::formula::Context) -> f32 {
        let base = match self.driver {
            0 => src[PRESSURE],
            1 => ctx.dz,
            2 => src[SLIDE],
            3 => ctx.key,
            4 => src[3],
            5 => src[2],
            6 => (src[0] + 1.) * 0.5,
            _ => ctx.env,
        }
        .clamp(0., 1.);
        let exp = (2. * (self.curve.clamp(0., 1.) - 0.5) * 2.).exp2();
        let shaped = base.powf(exp);
        let tilt_amt = (self.key_tilt - 0.5) * 2.;
        let key_scale = if tilt_amt >= 0. {
            1. - tilt_amt * (1. - ctx.key)
        } else {
            1. + tilt_amt * ctx.key
        };
        let slide_amt = (self.slide_mod - 0.5) * 2.;
        let slide_val = if slide_amt >= 0. {
            1. - slide_amt * (1. - src[SLIDE])
        } else {
            1. + slide_amt * src[SLIDE]
        };
        let out = match self.combine {
            1 => (shaped + 0.5 * (src[SLIDE] * slide_amt.max(0.) + ctx.key * tilt_amt.max(0.)))
                .clamp(0., 1.),
            2 => shaped * if src[PRESSURE] > 0.15 { src[PRESSURE] } else { 0. },
            3 => (1. - shaped) * key_scale,
            _ => shaped * key_scale * slide_val,
        };
        out.clamp(0., 1.)
    }
    pub fn to_formula_string(self) -> String {
        let d = match self.driver {
            0 => "z",
            1 => "dz",
            2 => "s",
            3 => "key",
            4 => "v",
            5 => "e1",
            6 => "(.5+.5*l1)",
            _ => "env",
        };
        let exp = (2. * (self.curve.clamp(0., 1.) - 0.5) * 2.).exp2();
        let shaped = if (exp - 1.).abs() < 0.05 {
            d.to_string()
        } else {
            format!("pow({d},{exp:.2})")
        };
        match self.combine {
            2 => format!("{shaped}*z*(z>.15)"),
            3 => format!("1-{shaped}"),
            1 => format!("{shaped}+.5*s"),
            _ => {
                let mut expr = shaped;
                let tilt_amt = (self.key_tilt - 0.5) * 2.;
                if tilt_amt.abs() > 0.05 {
                    let s = if tilt_amt > 0. {
                        format!("mix(1,key,{tilt_amt:.2})")
                    } else {
                        format!("mix(1,1-key,{:.2})", -tilt_amt)
                    };
                    expr = format!("{expr}*{s}");
                }
                let slide_amt = (self.slide_mod - 0.5) * 2.;
                if slide_amt.abs() > 0.05 {
                    let s = if slide_amt > 0. {
                        format!("mix(1,s,{slide_amt:.2})")
                    } else {
                        format!("mix(1,1-s,{:.2})", -slide_amt)
                    };
                    expr = format!("{expr}*{s}");
                }
                expr
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ExpressionMode {
    Direct,
    Shaped,
    Formula,
}
impl ExpressionMode {
    pub const ALL: [Self; 3] = [Self::Direct, Self::Shaped, Self::Formula];
    pub const LABELS: [&'static str; 3] = ["Direct", "Shaped", "Formula"];
}
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GestureGenerator {
    pub mode: ExpressionMode,
    pub spec: GestureSpec,
    pub formula: crate::formula::Formula,
    pub recipe: u8,
}
impl Default for GestureGenerator {
    fn default() -> Self {
        let spec = GestureSpec::recipe(0);
        Self {
            mode: ExpressionMode::Direct,
            spec,
            formula: crate::formula::Formula::compile(&spec.to_formula_string())
                .unwrap_or_default(),
            recipe: 0,
        }
    }
}
impl GestureGenerator {
    pub fn apply_recipe(&mut self, index: usize) {
        self.recipe = (index % GESTURE_RECIPES.len()) as u8;
        self.spec = GestureSpec::recipe(index);
        self.mode = ExpressionMode::Shaped;
        if let Ok(f) = crate::formula::Formula::compile(&self.spec.to_formula_string()) {
            self.formula = f;
        }
    }
    pub fn valid(&self) -> bool {
        (0. ..=1.).contains(&self.spec.curve)
            && (0. ..=1.).contains(&self.spec.key_tilt)
            && (0. ..=1.).contains(&self.spec.slide_mod)
            && (self.recipe as usize) < GESTURE_RECIPES.len()
            && (self.spec.driver as usize) < GESTURE_DRIVERS.len()
            && (self.spec.combine as usize) < GESTURE_COMBINES.len()
    }
    pub fn evaluate_raw(
        &self,
        phase: f32,
        src: &crate::morph::Sources,
        ctx: crate::formula::Context,
    ) -> f32 {
        if self.mode == ExpressionMode::Formula {
            self.formula.evaluate_with(phase, 0., src, ctx)
        } else {
            self.spec.evaluate_raw(src, ctx)
        }
    }
}
impl Processor {
    pub fn evaluate_gestures(
        &mut self,
        settings: &crate::modulation::Settings,
        src: &mut crate::morph::Sources,
        ctx: crate::formula::Context,
        dt: f32,
    ) {
        for (j, g) in settings.design.gestures.iter().enumerate() {
            if g.mode == ExpressionMode::Direct {
                self.gesture_y[j] = src[EXPRESSION_SOURCES[j]];
                continue;
            }
            let target = g.evaluate_raw(self.phases[0], src, ctx);
            let old = self.gesture_y[j];
            let ms = if target < old {
                crate::timing::TIMES[g.spec.persist as usize % crate::timing::TIMES.len()]
            } else {
                crate::timing::TIMES[g.spec.rise as usize % crate::timing::TIMES.len()]
            };
            let next = if ms == 0 {
                target
            } else {
                old + (target - old) * (dt / (dt + 0.001 * ms as f32))
            };
            self.gesture_y[j] = next.clamp(0., 1.);
        }
        // Every expression reads the same input frame, even across sources.
        for (id, output) in EXPRESSION_SOURCES.into_iter().zip(self.gesture_y) {
            src[id] = output;
        }
    }
    #[cfg(test)]
    pub fn generate(
        &mut self,
        settings: &crate::modulation::Settings,
        src: &mut crate::morph::Sources,
        dt: f32,
        gate: bool,
    ) {
        self.generate_with(
            settings,
            src,
            crate::formula::Context {
                key: src[KEY_SOURCE],
                dz: src[STRIKE_SOURCE],
                gate: if gate { 1. } else { 0. },
                env: 0.,
            },
            dt,
            gate,
        );
    }
    pub fn generate_with(
        &mut self,
        settings: &crate::modulation::Settings,
        src: &mut crate::morph::Sources,
        ctx: crate::formula::Context,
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
                g.formula.evaluate_with(t, g.sample(t), src, ctx)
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

// Resolve legacy Cycle and explicit self assignments to the same three sources.
pub fn modulator(i: usize, n: f32) -> usize {
    match pick(n, 5) {
        0 => (i + 1) % 3,
        4 => i,
        n => n - 1,
    }
}
