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
        225 | BODY_B_MATERIAL => &[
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
        231 | BODY_B_TUNE => format!("{:+.1} st", 48. * (n - 0.5)),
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
 BODY_FREQ_DAMP=>"Blend frequency-dependent damping with mode-index damping so higher pitches and overtones decay faster.",
 BODY_FEEDBACK=>"Feed resonator output back through a nonlinear contact shaper for buzz, rattle, or self-resonance.",
 BODY_REL_DAMP=>"Increase resonator damping when a note is released, like a damper felt or hand mute.",
 BODY_B_MATERIAL=>"Select the modal material for Body B when Topology is Parallel or Serial.",
 BODY_B_TUNE=>"Transpose Body B independently of Body A in semitones (±24 st).",
 BODY_COUPLING=>"Cross-couple Body A and Body B. In Serial it drives B from A with soft back-coupling; in Parallel it exchanges energy bidirectionally.",
 BODY_COUPLING_PRESS=>"Add per-note pressure/aftertouch to the effective coupling amount.",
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

pub const ORBIT_POINTS: usize = 96;
pub const GRAVITY_RADIUS: f32 = 0.42;
const ORBIT_JUMP_THRESHOLD: f32 = 0.035;

fn default_orbit_points() -> [[f32; 2]; ORBIT_POINTS] {
    [[0.; 2]; ORBIT_POINTS]
}

fn save_orbit_points<S: serde::Serializer>(
    points: &[[f32; 2]; ORBIT_POINTS],
    s: S,
) -> Result<S::Ok, S::Error> {
    points.as_slice().serialize(s)
}

fn load_orbit_points<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<[[f32; 2]; ORBIT_POINTS], D::Error> {
    let v = Vec::<[f32; 2]>::deserialize(d)?;
    if v.len() > ORBIT_POINTS {
        return Err(serde::de::Error::custom("too many orbit points"));
    }
    let mut out = [[0.; 2]; ORBIT_POINTS];
    out[..v.len()].copy_from_slice(&v);
    Ok(out)
}

#[inline]
fn gravity_falloff(dist: f32, radius: f32) -> f32 {
    if dist >= radius || radius <= 1e-6 {
        return 0.;
    }
    let u = dist / radius;
    1. - u * u * (3. - 2. * u)
}

#[inline]
fn clamp_bend(a: [f32; 2], b: [f32; 2], bend: [f32; 2]) -> [f32; 2] {
    let chord = (b[0] - a[0]).hypot(b[1] - a[1]);
    let max_len = (0.75 * chord).max(0.08).min(0.6);
    let len = bend[0].hypot(bend[1]);
    if len > max_len && len > 1e-6 {
        let s = max_len / len;
        [bend[0] * s, bend[1] * s]
    } else {
        bend
    }
}

#[inline]
fn eval_quad(a: [f32; 2], b: [f32; 2], bend: [f32; 2], u: f32) -> [f32; 2] {
    let c = [0.5 * (a[0] + b[0]) + bend[0], 0.5 * (a[1] + b[1]) + bend[1]];
    let inv = 1. - u;
    let w0 = inv * inv;
    let w1 = 2. * inv * u;
    let w2 = u * u;
    [
        w0 * a[0] + w1 * c[0] + w2 * b[0],
        w0 * a[1] + w1 * c[1] + w2 * b[1],
    ]
}

#[derive(Clone, Copy, Default)]
pub struct OrbitGlide {
    current: [f32; 2],
    prev_target: [f32; 2],
    remaining: f32,
    initialized: bool,
}

impl OrbitGlide {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn trigger(&mut self, duration_s: f32) {
        if self.initialized && duration_s > 0. {
            self.remaining = self.remaining.max(duration_s);
        }
    }

    pub fn position(&self) -> Option<[f32; 2]> {
        self.initialized.then_some(self.current)
    }

    pub fn is_gliding(&self) -> bool {
        self.remaining > 0.
    }

    pub fn step(&mut self, target: [f32; 2], dt: f32, fade_s: f32) -> [f32; 2] {
        if !self.initialized {
            self.current = target;
            self.prev_target = target;
            self.remaining = 0.;
            self.initialized = true;
            return target;
        }
        let jump = (target[0] - self.prev_target[0]).hypot(target[1] - self.prev_target[1]);
        self.prev_target = target;
        if jump > ORBIT_JUMP_THRESHOLD && fade_s > 0.001 {
            let duration = (fade_s * jump.clamp(0.15, 1.0)).max(dt);
            self.remaining = self.remaining.max(duration);
        }
        if self.remaining > 0. {
            let t = (dt / self.remaining).min(1.);
            self.current[0] += t * (target[0] - self.current[0]);
            self.current[1] += t * (target[1] - self.current[1]);
            self.remaining = (self.remaining - dt).max(0.);
        } else {
            self.current = target;
        }
        self.current
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pad {
    pub nodes: [[f32; 2]; SLOTS.len()],
    pub disabled: [bool; SLOTS.len()],
    #[serde(
        serialize_with = "save_orbit_points",
        deserialize_with = "load_orbit_points"
    )]
    pub path: [[f32; 2]; ORBIT_POINTS],
    #[serde(
        default = "default_orbit_points",
        serialize_with = "save_orbit_points",
        deserialize_with = "load_orbit_points"
    )]
    pub bends: [[f32; 2]; ORBIT_POINTS],
    pub count: u8,
    #[serde(default)]
    pub paused: bool,
    #[serde(default)]
    pub closed: bool,
    #[serde(default)]
    pub per_voice: bool,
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
            path: [[0.; 2]; ORBIT_POINTS],
            bends: [[0.; 2]; ORBIT_POINTS],
            count: 0,
            paused: false,
            closed: false,
            per_voice: false,
        }
    }
}
impl Pad {
    pub fn advance_with_speed(&self, phase: f32, dt: f32, speed: f32) -> f32 {
        if self.paused {
            phase
        } else {
            (phase + dt * speed).fract()
        }
    }
    pub fn advance(&self, phase: f32, dt: f32, k: &[f32; N], bpm: f32) -> f32 {
        self.advance_with_speed(phase, dt, pad_speed(k[200], k[199], bpm))
    }

    pub fn segment_count(&self) -> usize {
        let n = (self.count as usize).min(ORBIT_POINTS);
        if n < 2 {
            0
        } else if self.closed {
            n
        } else {
            n - 1
        }
    }

    pub fn eval_segment(&self, seg: usize, u: f32) -> [f32; 2] {
        let n = (self.count as usize).min(ORBIT_POINTS);
        if n == 0 {
            return [0.5, 0.5];
        }
        if n == 1 {
            return self.path[0];
        }
        let a = self.path[seg % n];
        let b = self.path[(seg + 1) % n];
        eval_quad(a, b, self.bends[seg % n], u)
    }

    pub fn clear_path(&mut self) {
        self.count = 0;
        self.closed = false;
        self.bends = [[0.; 2]; ORBIT_POINTS];
    }

    /// Record a new drawn point. As older strokes accumulate, progressively
    /// simplify the prefix into smooth quadratic Bezier segments.
    pub fn record_point(&mut self, v: [f32; 2]) {
        let n = (self.count as usize).min(ORBIT_POINTS);
        if n == 0 {
            self.path[0] = v;
            self.bends[0] = [0.; 2];
            self.count = 1;
            return;
        }
        let prev = self.path[n - 1];
        if (v[0] - prev[0]).hypot(v[1] - prev[1]) < 0.008 {
            return;
        }
        if n >= ORBIT_POINTS - 8 {
            let prefix = (n * 2 / 3).max(4);
            let target = (n * 2 / 3).max(8);
            self.simplify_range(prefix, target, 0.08);
        }
        let n = (self.count as usize).min(ORBIT_POINTS);
        if n >= ORBIT_POINTS {
            self.simplify_range(n, ORBIT_POINTS * 2 / 3, 1.0);
        }
        let n = (self.count as usize).min(ORBIT_POINTS - 1);
        self.path[n] = v;
        self.bends[n] = [0.; 2];
        self.count = (n + 1) as u8;
        if n >= 2 {
            self.fit_smooth_bend(n - 2);
            self.fit_smooth_bend(n - 1);
        }
    }

    /// Smoothly simplify redundant collinear/low-error knots after drawing
    /// completes while preserving curvature via quadratic Bezier bends.
    pub fn finish_draw(&mut self) {
        let n = (self.count as usize).min(ORBIT_POINTS);
        if n >= 4 {
            self.simplify_range(n, 4, 0.006);
        }
        if self.closed {
            self.update_closing_bend();
        }
    }

    pub fn set_closed(&mut self, closed: bool) {
        self.closed = closed;
        if closed {
            self.update_closing_bend();
        } else if self.count > 0 {
            let last = (self.count as usize).min(ORBIT_POINTS) - 1;
            self.bends[last] = [0.; 2];
        }
    }

    pub fn update_closing_bend(&mut self) {
        let n = (self.count as usize).min(ORBIT_POINTS);
        if n < 2 {
            return;
        }
        if n == 2 {
            self.bends[1] = [0.; 2];
            return;
        }
        let a = self.path[n - 1];
        let b = self.path[0];
        let prev = self.path[n - 2];
        let next = self.path[1];
        // Estimate smooth quadratic bend from outgoing tangent at end and incoming tangent at start.
        let t0 = [a[0] - prev[0], a[1] - prev[1]];
        let t1 = [next[0] - b[0], next[1] - b[1]];
        let bend = [0.22 * (t0[0] - t1[0]), 0.22 * (t0[1] - t1[1])];
        self.bends[n - 1] = clamp_bend(a, b, bend);
    }

    pub fn rebuild_bends(&mut self) {
        let n = (self.count as usize).min(ORBIT_POINTS);
        self.bends = [[0.; 2]; ORBIT_POINTS];
        if n < 3 {
            return;
        }
        for seg in 0..n - 1 {
            self.fit_smooth_bend(seg);
        }
        if self.closed {
            self.update_closing_bend();
        }
    }

    fn fit_smooth_bend(&mut self, seg: usize) {
        let n = (self.count as usize).min(ORBIT_POINTS);
        if seg + 1 >= n {
            return;
        }
        let a = self.path[seg];
        let b = self.path[seg + 1];
        let prev = if seg > 0 { self.path[seg - 1] } else { a };
        let next = if seg + 2 < n { self.path[seg + 2] } else { b };
        // Catmull-Rom midpoint offset converted to quadratic Bezier bend.
        let t0 = [0.5 * (b[0] - prev[0]), 0.5 * (b[1] - prev[1])];
        let t1 = [0.5 * (next[0] - a[0]), 0.5 * (next[1] - a[1])];
        let bend = [0.25 * (t0[0] - t1[0]), 0.25 * (t0[1] - t1[1])];
        self.bends[seg] = clamp_bend(a, b, bend);
    }

    fn simplify_range(&mut self, mut limit: usize, min_count: usize, max_err: f32) {
        let mut n = (self.count as usize).min(ORBIT_POINTS);
        limit = limit.min(n);
        while n > min_count && limit >= 3 {
            let mut best_k = None;
            let mut best_err = f32::INFINITY;
            let mut best_bend = [0.; 2];
            for k in 1..limit - 1 {
                let a = self.path[k - 1];
                let m = self.path[k];
                let b = self.path[k + 1];
                let b0 = self.bends[k - 1];
                let b1 = self.bends[k];
                // Midpoint of the two-segment chain including existing bends.
                let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
                let m_eff = [
                    m[0] + 0.25 * (b0[0] + b1[0]),
                    m[1] + 0.25 * (b0[1] + b1[1]),
                ];
                let cand_bend = clamp_bend(a, b, [2. * (m_eff[0] - mid[0]), 2. * (m_eff[1] - mid[1])]);
                // Measure max deviation at quarter points against the two original segments.
                let q1_old = eval_quad(a, m, b0, 0.5);
                let q2_old = eval_quad(m, b, b1, 0.5);
                let q1_new = eval_quad(a, b, cand_bend, 0.25);
                let q2_new = eval_quad(a, b, cand_bend, 0.75);
                let mid_new = eval_quad(a, b, cand_bend, 0.5);
                let e0 = (q1_old[0] - q1_new[0]).hypot(q1_old[1] - q1_new[1]);
                let e1 = (q2_old[0] - q2_new[0]).hypot(q2_old[1] - q2_new[1]);
                let em = (m[0] - mid_new[0]).hypot(m[1] - mid_new[1]);
                let err = e0.max(e1).max(em);
                if err < best_err {
                    best_err = err;
                    best_k = Some(k);
                    best_bend = cand_bend;
                }
            }
            let Some(k) = best_k else {
                break;
            };
            if best_err > max_err {
                break;
            }
            self.bends[k - 1] = best_bend;
            self.path.copy_within(k + 1..n, k);
            self.bends.copy_within(k + 1..n, k);
            n -= 1;
            limit -= 1;
        }
        self.count = n as u8;
    }

    pub fn pos(&self, k: &[f32; N], phase: f32) -> [f32; 2] {
        let m = pick(k[199], 6);
        let n = (self.count as usize).min(ORBIT_POINTS);
        if m == 0 || n < 2 {
            return [k[196], k[197]];
        }
        let segs = self.segment_count();
        let t = match m {
            2 => 1. - phase,
            3 => 1. - (2. * phase - 1.).abs(),
            4 => ((phase * n as f32).floor() * 0.618034).fract(),
            _ => phase,
        };
        let p = t * segs as f32;
        let seg = (p as usize).min(segs - 1);
        let u = (p - seg as f32).clamp(0., 1.);
        let pt = self.eval_segment(seg, u);
        // Unrestricted 2D space: allow X/Y offset to translate freely without clamping.
        [pt[0] + k[196] - 0.5, pt[1] + k[197] - 0.5]
    }

    pub fn jitter_offset(phase: f32, note: u8, jitter: f32) -> [f32; 2] {
        if jitter == 0. {
            return [0., 0.];
        }
        const INV_TAU: f32 = 1.0 / std::f32::consts::TAU;
        [
            sin_turns((phase * 31.416 + note as f32) * INV_TAU) * jitter * 0.16,
            sin_turns((phase * 43.982 + note as f32) * INV_TAU + 0.25) * jitter * 0.16,
        ]
    }

    pub fn base_xy(&self, k: &[f32; N], phase: f32, note: u8) -> [f32; 2] {
        let offset = k[201] * (note as f32 / 12.);
        self.pos(k, (phase + offset).fract())
    }

    pub fn xy(&self, k: &[f32; N], phase: f32, note: u8) -> [f32; 2] {
        let mut xy = self.base_xy(k, phase, note);
        let [jx, jy] = Self::jitter_offset(phase, note, k[209]);
        xy[0] += jx;
        xy[1] += jy;
        xy
    }

    pub fn active(&self, p: &Patch) -> bool {
        let k = &p.knobs;
        let moved_inward = self
            .nodes
            .iter()
            .zip(self.disabled)
            .any(|(node, off)| {
                !off && (node[0] - 0.5).hypot(node[1] - 0.5) < GRAVITY_RADIUS - 1e-4
            });
        k[196] != 0.5
            || k[197] != 0.5
            || k[209] != 0.
            || moved_inward
            || (self.count >= 2 && pick(k[199], 6) != 0)
            || p.depth
                .iter()
                .any(|r| [196, 197, 199, 209].iter().any(|&i| r[i] != 0.))
    }

    /// Distance-based 2D gravity field: each planet pulls smoothly from anywhere
    /// in 2D space without polygon clamping or two-ray restrictions.
    #[cfg(test)]
    pub fn weights_at(&self, xy: [f32; 2]) -> crate::morph::Weights {
        self.weights_at_with_gravity(xy, [0.; SLOTS.len()])
    }

    pub fn weights_at_with_gravity(
        &self,
        xy: [f32; 2],
        gravity: crate::morph::Weights,
    ) -> crate::morph::Weights {
        std::array::from_fn(|i| {
            let g = gravity[i].clamp(0., 1.);
            let d = (xy[0] - self.nodes[i][0]).hypot(xy[1] - self.nodes[i][1]);
            let prox = gravity_falloff(d, GRAVITY_RADIUS);
            let well = if prox > 0. && g > 0. {
                prox.powf(1. / (1. + 2. * g))
            } else {
                prox
            };
            (g + (1. - g) * well).clamp(0., 1.)
        })
    }

    pub fn apply_xy(
        &self,
        weights: &mut crate::morph::Weights,
        enabled: [bool; SLOTS.len()],
        xy: [f32; 2],
    ) {
        let gravity = *weights;
        let combined = self.weights_at_with_gravity(xy, gravity);
        for (i, w) in weights.iter_mut().enumerate() {
            if !enabled[i] {
                *w = 0.;
            } else if !self.disabled[i] {
                *w = combined[i];
            }
        }
    }

    pub fn apply(
        &self,
        weights: &mut crate::morph::Weights,
        enabled: [bool; SLOTS.len()],
        k: &[f32; N],
        phase: f32,
        note: u8,
    ) {
        let xy = self.xy(k, phase, note);
        self.apply_xy(weights, enabled, xy);
    }
}
pub fn pad_speed(n: f32, mode: f32, bpm: f32) -> f32 {
    if pick(mode, 6) == 5 {
        0.025 * 2f32.powf(8. * n)
    } else {
        bpm / 60. / [32., 16., 8., 4., 2., 1., 0.5][pick(n, 7)]
    }
}

#[inline(always)]
fn mix_u64(mut h: u64, v: u32) -> u64 {
    h ^= v as u64;
    h.wrapping_mul(0x100000001b3)
}

#[derive(Clone, Copy)]
pub struct Processor {
    pub phases: [f32; 2],
    pub last_t: [f32; 2],
    gate: bool,
    value: [f32; 2],
    prev: [f32; 2],
    gesture_y: [f32; EXPRESSION_SOURCES.len()],
    gen_speed_key: [u64; 2],
    gen_speed_hz: [f32; 2],
    gen_phase_key: [u32; 2],
    gen_gen: [u32; 2],
    gen_val: [f32; 2],
    gesture_key: [u64; EXPRESSION_SOURCES.len()],
    gesture_raw: [f32; EXPRESSION_SOURCES.len()],
    gesture_settled: u8,
    math_key: [u64; 2],
    math_out: [f32; 2],
    math_settled: u8,
}
impl Default for Processor {
    fn default() -> Self {
        Self {
            phases: [0.; 2],
            last_t: [f32::NAN; 2],
            gate: false,
            value: [0.; 2],
            prev: [0.; 2],
            gesture_y: [0.; EXPRESSION_SOURCES.len()],
            gen_speed_key: [u64::MAX; 2],
            gen_speed_hz: [0.; 2],
            gen_phase_key: [u32::MAX; 2],
            gen_gen: [u32::MAX; 2],
            gen_val: [0.; 2],
            gesture_key: [u64::MAX; EXPRESSION_SOURCES.len()],
            gesture_raw: [0.; EXPRESSION_SOURCES.len()],
            gesture_settled: 0,
            math_key: [u64::MAX; 2],
            math_out: [0.; 2],
            math_settled: 0,
        }
    }
}
impl Processor {
    #[allow(dead_code)]
    pub fn process(&mut self, k: &[f32; N], src: &mut crate::morph::Sources, dt: f32, right: bool) {
        self.process_cached(k, src, dt, right, u32::MAX);
    }

    pub fn process_cached(
        &mut self,
        k: &[f32; N],
        src: &mut crate::morph::Sources,
        dt: f32,
        right: bool,
        mask: u32,
    ) {
        for j in 0..2 {
            if mask & (1u32 << (9 + j)) == 0 {
                continue;
            }
            let i = MATH + j * 7;
            let op = pick(k[i], OPS.len());
            if op == 0 {
                continue;
            }
            let a = src[pick(k[i + 1], SOURCES.len())];
            let b = src[pick(k[i + 2], SOURCES.len())];
            let mut key = 0xcbf29ce484222325u64;
            key = mix_u64(key, (op as u32) | ((right as u32) << 8));
            key = mix_u64(key, a.to_bits());
            key = mix_u64(key, b.to_bits());
            key = mix_u64(key, k[i + 3].to_bits());
            key = mix_u64(key, k[i + 4].to_bits());
            key = mix_u64(key, k[i + 5].to_bits());
            key = mix_u64(key, k[i + 6].to_bits());
            if op != 10 && (self.math_settled & (1 << j) != 0) && self.math_key[j] == key {
                src[9 + j] = self.math_out[j];
                continue;
            }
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
            let target_x = x;
            let lag = k[i + 4].powi(2) * 2. + if op == 5 || op == 9 { 0.025 } else { 0. };
            if lag > 0. {
                let delta = x - old;
                x = if delta.abs() <= 1e-7 {
                    x
                } else {
                    old + if op == 5 {
                        delta.clamp(-dt / lag, dt / lag)
                    } else {
                        delta * dt / (dt + lag)
                    }
                };
            }
            self.value[j] = x;
            let out = (x * (1. + 3. * k[i + 3]) + if right { k[i + 6] } else { -k[i + 6] })
                .clamp(-1., 1.);
            src[9 + j] = out;
            self.math_key[j] = key;
            self.math_out[j] = out;
            if op != 10 && (x - target_x).abs() <= 1e-7 {
                self.math_settled |= 1 << j;
            } else {
                self.math_settled &= !(1 << j);
            }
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
        // Tuned wooden bar (marimba-like free-free bar progression)
        0 => ((n + 0.5) / 1.5).powf(1.88),
        // Crystalline glass bar / chime
        1 => ((n + 0.5) / 1.5).powf(1.62),
        // Stiff metallic plate / bell with deterministic modal split
        2 => n.powf(1.32) * (1. + 0.14 * jitter),
        // Ideal harmonic string
        3 => n,
        // Circular drumhead (Weyl-law Bessel-zero approximation)
        4 => 1. + 0.57 * (n - 1.).powf(0.76) * (1. + 0.03 * (n * 2.3).sin()),
        // Hollow ceramic vessel / shell
        5 => 1. + 1.12 * (n - 1.).powf(1.22),
        // Continuous custom morph
        _ => n.powf(0.6 + tension),
    }
}

fn body_mode_ratio(material_pos: f32, i: usize, stiffness: f32) -> f32 {
    let n = i as f32 + 1.;
    let pos = material_pos.clamp(0., 1.) * 6.;
    let m0 = (pos as usize).min(5);
    let frac = pos - m0 as f32;
    let jitter = (((i as u32).wrapping_mul(2654435761) >> 8) as f32) / 16777216.;
    let r0 = material_ratio(m0, n, stiffness, jitter);
    let r1 = material_ratio(m0 + 1, n, stiffness, jitter);
    let ratio = r0 + (r1 - r0) * frac;
    let b = 0.045 * stiffness * stiffness;
    ratio * (1. + b * (n - 1.).powi(2)).sqrt()
}

pub struct BodyModePreview {
    pub ratio: f32,
    pub gain: f32,
    pub decay_weight: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyTopology {
    #[default]
    Single,
    Parallel,
    Serial,
}
impl BodyTopology {
    pub const ALL: [Self; 3] = [Self::Single, Self::Parallel, Self::Serial];
    pub fn label(self) -> &'static str {
        match self {
            Self::Single => "Single",
            Self::Parallel => "Parallel",
            Self::Serial => "Serial",
        }
    }
    pub fn split_budget(self, total: usize) -> (usize, usize) {
        match self {
            Self::Single => (total, 0),
            Self::Parallel | Self::Serial => {
                let a = total.div_ceil(2);
                (a, total - a)
            }
        }
    }
}

pub fn body_mode_preview_for(k: &[f32; N], i: usize, body_b: bool) -> BodyModePreview {
    let n = i as f32 + 1.;
    let material = if body_b { k[BODY_B_MATERIAL] } else { k[225] };
    let tune_knob = if body_b { k[BODY_B_TUNE] } else { k[231] };
    let ratio = body_mode_ratio(material, i, k[233]);
    let raw_gain = ((n * (0.5 + 0.49 * k[235]) * PI).sin() / n.powf(1.35 - k[232])).abs();
    let fd = k[BODY_FREQ_DAMP].clamp(0., 1.);
    let tune = (4. * (tune_knob - 0.5)).exp2();
    let freq_scale = (ratio * tune).max(0.1).powf(1.25);
    let damp_scale = n * (1. - fd) + freq_scale * fd;
    let decay_weight = 1. / (1. + k[229] * damp_scale * 0.65);
    BodyModePreview {
        ratio: ratio * tune / (4. * (k[231] - 0.5)).exp2().max(1e-3),
        gain: raw_gain,
        decay_weight,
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
    mode_inputs: [f32; 15],
    seed: u32,
    age: f32,
    count_a: usize,
    count_b: usize,
    until: usize,
    last_y: f32,
    last_y_a: f32,
    last_y_b: f32,
    prev_y: f32,
    mallet_lp: f32,
    prev_dz: f32,
    restrike: f32,
    was_released: bool,
}
fn fill_body_modes(
    modes: &mut [Mode],
    material: f32,
    base: f32,
    k: &[f32; N],
    rate: f32,
    released: bool,
) {
    if modes.is_empty() {
        return;
    }
    let stiffness = k[233];
    let fd = k[BODY_FREQ_DAMP].clamp(0., 1.);
    let rel_damp = k[BODY_REL_DAMP].clamp(0., 1.);
    let base_time = 0.03 + 16. * k[228].powi(2);
    let mut sum_sq = 0f32;
    for (i, mode) in modes.iter_mut().enumerate() {
        let n = i as f32 + 1.;
        let ratio = body_mode_ratio(material, i, stiffness);
        let freq = base * ratio;
        let angle = TAU * (freq / rate).min(0.46);
        let freq_scale = (freq / 261.6256).max(0.1).powf(1.25);
        let damp_scale = n * (1. - fd) + freq_scale * fd;
        let mut time = base_time / (1. + k[229] * damp_scale * 0.65);
        if released && rel_damp > 0.0001 {
            let rel_rate = 1. + 24. * rel_damp * rel_damp * (1. + 0.35 * (n - 1.).min(8.));
            time /= rel_rate;
        }
        let decay = (-6.91 / (time.max(0.002) * rate)).exp();
        let (s, c) = angle.sin_cos();
        mode.a = c * decay;
        mode.b = s * decay;
        mode.gain = if freq < rate * 0.45 {
            let g = (n * (0.5 + 0.49 * k[235]) * PI).sin() / n.powf(1.35 - k[232]);
            sum_sq += g * g;
            g
        } else {
            0.
        };
    }
    let norm = 1.15 / sum_sq.sqrt().max(0.5);
    for mode in modes {
        mode.gain *= norm;
    }
}
impl Body {
    fn prepare_modes(
        &mut self,
        k: &[f32; N],
        hz: f32,
        rate: f32,
        eco: bool,
        released: bool,
        topology: BodyTopology,
    ) {
        let raw_count = 4 + pick(k[236], 29);
        let total = if eco { raw_count.min(12) } else { raw_count };
        let (count_a, count_b) = topology.split_budget(total);
        let rel_flag = if released { 1. } else { 0. };
        let topo_flag = topology as u8 as f32;
        // Strike, bow, feedback, coupling and mix change excitation, not mode coefficients.
        let inputs = [
            hz,
            rate,
            k[225],
            k[228],
            k[229],
            k[BODY_FREQ_DAMP],
            k[231],
            k[232],
            k[233],
            k[235],
            k[BODY_REL_DAMP],
            rel_flag,
            topo_flag,
            k[BODY_B_MATERIAL],
            k[BODY_B_TUNE],
        ];
        if self.count_a == count_a && self.count_b == count_b && self.mode_inputs == inputs {
            return;
        }
        self.count_a = count_a;
        self.count_b = count_b;
        self.mode_inputs = inputs;
        let base_a = hz * (4. * (k[231] - 0.5)).exp2();
        let base_b = hz * (4. * (k[BODY_B_TUNE] - 0.5)).exp2();
        fill_body_modes(&mut self.modes[..count_a], k[225], base_a, k, rate, released);
        fill_body_modes(
            &mut self.modes[count_a..count_a + count_b],
            k[BODY_B_MATERIAL],
            base_b,
            k,
            rate,
            released,
        );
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
        released: bool,
        topology: BodyTopology,
        pressure: f32,
    ) -> f32 {
        if k[BODY] == 0. {
            return input;
        }
        if self.until == 0 || released != self.was_released || self.mode_inputs[12] != topology as u8 as f32 {
            self.was_released = released;
            self.prepare_modes(k, hz, rate, eco, released, topology);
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
        let fb = k[BODY_FEEDBACK].clamp(0., 1.);
        let fb_drive = if fb > 0.0001 {
            let f = (fb * 1.6 * self.last_y).tanh();
            let contact = f.max(0.).powf(1. + 1.4 * fb);
            0.32 * fb * (0.55 * f + 0.45 * contact)
        } else {
            0.
        };
        let x = (self.mallet_lp
            + 0.04 * input
            + 0.25 * k[BODY_EXT_EXCITE] * ext_exciter
            + bow_drive
            + fb_drive)
            .tanh();
        self.age += 1. / rate;
        let eff_coupling =
            (k[BODY_COUPLING] + k[BODY_COUPLING_PRESS] * pressure.clamp(0., 1.)).clamp(0., 1.);
        let split = self.count_a;
        let end = split + self.count_b;
        let y = match topology {
            BodyTopology::Single => {
                let mut y_a = 0.;
                for mode in &mut self.modes[..split] {
                    let a = mode.x * mode.a - mode.y * mode.b + x * mode.gain;
                    mode.y = mode.x * mode.b + mode.y * mode.a;
                    mode.x = a;
                    y_a += mode.y;
                }
                self.last_y_a = y_a;
                self.last_y_b = 0.;
                y_a
            }
            BodyTopology::Parallel => {
                // Keep bidirectional modal coupling calibrated to the resonator's
                // excitation scale (~0.04x) so energy trades cleanly without runaway.
                let c_feed = 0.014 * eff_coupling;
                let drive_a = (x + c_feed * (self.last_y_b * 0.5).tanh()).tanh();
                let drive_b = (x + c_feed * (self.last_y_a * 0.5).tanh()).tanh();
                let mut y_a = 0.;
                for mode in &mut self.modes[..split] {
                    let a = mode.x * mode.a - mode.y * mode.b + drive_a * mode.gain;
                    mode.y = mode.x * mode.b + mode.y * mode.a;
                    mode.x = a;
                    y_a += mode.y;
                }
                let mut y_b = 0.;
                for mode in &mut self.modes[split..end] {
                    let a = mode.x * mode.a - mode.y * mode.b + drive_b * mode.gain;
                    mode.y = mode.x * mode.b + mode.y * mode.a;
                    mode.x = a;
                    y_b += mode.y;
                }
                self.last_y_a = y_a;
                self.last_y_b = y_b;
                0.70710677 * (y_a + y_b)
            }
            BodyTopology::Serial => {
                let drive_a = (x + 0.008 * eff_coupling * (self.last_y_b * 0.5).tanh()).tanh();
                let mut y_a = 0.;
                for mode in &mut self.modes[..split] {
                    let a = mode.x * mode.a - mode.y * mode.b + drive_a * mode.gain;
                    mode.y = mode.x * mode.b + mode.y * mode.a;
                    mode.x = a;
                    y_a += mode.y;
                }
                let drive_b = (0.05 * eff_coupling * (y_a * 0.5).tanh()).tanh();
                let mut y_b = 0.;
                for mode in &mut self.modes[split..end] {
                    let a = mode.x * mode.a - mode.y * mode.b + drive_b * mode.gain;
                    mode.y = mode.x * mode.b + mode.y * mode.a;
                    mode.x = a;
                    y_b += mode.y;
                }
                self.last_y_a = y_a;
                self.last_y_b = y_b;
                y_a * (1. - 0.5 * eff_coupling) + y_b * (0.75 * eff_coupling)
            }
        };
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
            let key = [
                225,
                228,
                229,
                BODY_FREQ_DAMP,
                231,
                232,
                233,
                235,
                236,
                BODY_REL_DAMP,
                BODY_B_MATERIAL,
                BODY_B_TUNE,
            ][i / 64 % 12];
            k[key] = 0.73 - 0.0004 * i as f32;
        }
        let hz = if i < 683 { 110. } else { 220. };
        let sr = if i < 812 { 96000. } else { 88200. };
        let released = i >= 900;
        let topology = BodyTopology::ALL[(i / 350) % 3];
        let tick = |body: &mut Body| {
            body.tick_expressive(
                &k,
                0.4,
                0.,
                hz,
                sr,
                0.,
                false,
                (321..565).contains(&i),
                released,
                topology,
                0.25,
            )
        };
        reference.mode_inputs[0] = 0.;
        assert_eq!(tick(&mut cached).to_bits(), tick(&mut reference).to_bits(), "tick {i}");
    }
}

#[test]
fn body_freq_damp_release_damp_and_feedback_behave_as_expected() {
    let sr = 48000.;
    // 1. Frequency-dependent damping decays high notes faster than low notes.
    let tail_energy = |hz: f32, fd: f32, rel_damp: f32, release_at: usize| {
        let mut body = Body::default();
        let mut k = Patch::default().knobs;
        k[BODY] = 1.;
        k[225] = 0.5; // String
        k[226] = 0.35; // Strike (avoid output tanh saturation)
        k[228] = 0.25; // Decay
        k[229] = 0.7; // Damping
        k[BODY_FREQ_DAMP] = fd;
        k[BODY_REL_DAMP] = rel_damp;
        let mut energy = 0f32;
        for i in 0..12000 {
            let y = body.tick_expressive(
                &k,
                0.,
                0.,
                hz,
                sr,
                0.,
                false,
                false,
                i >= release_at,
                BodyTopology::Single,
                0.,
            );
            assert!(y.is_finite());
            if i >= 6000 {
                energy += y.abs();
            }
        }
        energy
    };
    let low_fd = tail_energy(110., 1., 0., 20000);
    let high_fd = tail_energy(880., 1., 0., 20000);
    assert!(
        high_fd < low_fd * 0.7,
        "expected high pitch to damp faster with freq damp: low={low_fd}, high={high_fd}"
    );

    // 2. Release damping mutes the tail once released.
    let held = tail_energy(220., 0.5, 0.85, 20000);
    let muted = tail_energy(220., 0.5, 0.85, 2000);
    assert!(
        muted < held * 0.25,
        "expected release damp to mute tail: held={held}, muted={muted}"
    );

    // 3. Feedback stays finite and adds sustained energy.
    let mut fb_body = Body::default();
    let mut k = Patch::default().knobs;
    k[BODY] = 1.;
    k[226] = 0.8;
    k[228] = 0.5;
    k[BODY_FEEDBACK] = 1.0;
    let mut peak = 0f32;
    for _ in 0..8000 {
        let y = fb_body.tick_expressive(
            &k,
            0.,
            0.,
            220.,
            sr,
            0.,
            false,
            false,
            false,
            BodyTopology::Single,
            0.,
        );
        assert!(y.is_finite() && y.abs() <= 1.05);
        peak = peak.max(y.abs());
    }
    assert!(peak > 0.1, "expected feedback body output, got {peak}");
}

#[test]
fn coupled_dual_resonator_shared_budget_topologies_and_pressure() {
    let sr = 48000.;
    // 1. Shared mode budget strictly bounds total active modes in full and eco.
    for total in [4usize, 12, 17, 32] {
        for topo in BodyTopology::ALL {
            let (a, b) = topo.split_budget(total);
            assert_eq!(a + b, total);
            assert!(a + b <= 32);
            if topo != BodyTopology::Single {
                assert!(a >= 2 && b >= 2);
            }
        }
    }

    // 2. Serial with coupling=0 matches Body A output; coupling>0 drives Body B and stays finite.
    let mut k = Patch::default().knobs;
    k[BODY] = 1.;
    k[225] = 3. / 6.; // String
    k[BODY_B_MATERIAL] = 0.; // Wood
    k[BODY_B_TUNE] = 0.5 + 7. / 48.; // +7 st
    k[226] = 0.6;
    k[228] = 0.45;
    k[229] = 0.25;
    k[236] = 1.; // 32 total -> 16 A + 16 B
    let mut render = |topo: BodyTopology, coupling: f32, press_depth: f32, press: f32| {
        let mut body = Body::default();
        k[BODY_COUPLING] = coupling;
        k[BODY_COUPLING_PRESS] = press_depth;
        k[BODY_FEEDBACK] = if coupling == 1. { 0.85 } else { 0. };
        let mut out = Vec::with_capacity(2048);
        for _ in 0..2048 {
            let y = body.tick_expressive(
                &k, 0., 0., 220., sr, 0., false, false, false, topo, press,
            );
            assert!(y.is_finite() && y.abs() <= 1.05);
            out.push(y);
        }
        (body.count_a, body.count_b, out)
    };
    let (ca0, cb0, ser0) = render(BodyTopology::Serial, 0., 0., 0.);
    let (ca1, cb1, ser1) = render(BodyTopology::Serial, 0.8, 0., 0.);
    let (_, _, ser_press) = render(BodyTopology::Serial, 0., 0.8, 1.);
    assert_eq!((ca0, cb0), (16, 16));
    assert_eq!((ca1, cb1), (16, 16));
    // Pressure-to-coupling produces bit-identical trajectory to setting coupling directly.
    assert_eq!(ser1, ser_press);
    let diff_ser: f32 = ser0.iter().zip(&ser1).map(|(a, b)| (a - b).abs()).sum();
    assert!(diff_ser > 1.0, "expected serial coupling to change output: {diff_ser}");

    // 3. Parallel exchanges energy between A and B when coupling rises.
    let (_, _, par0) = render(BodyTopology::Parallel, 0., 0., 0.);
    let (_, _, par1) = render(BodyTopology::Parallel, 1., 0., 0.);
    let diff_par: f32 = par0.iter().zip(&par1).map(|(a, b)| (a - b).abs()).sum();
    assert!(diff_par > 1.0, "expected parallel coupling to change output: {diff_par}");

    // 4. Independent Body B tuning alters output spectrum.
    let mut b_low = Body::default();
    let mut b_high = Body::default();
    k[BODY_FEEDBACK] = 0.;
    k[BODY_COUPLING] = 0.75;
    k[BODY_COUPLING_PRESS] = 0.;
    k[BODY_B_TUNE] = 0.25; // -12 st
    let mut diff_tune = 0f32;
    for _ in 0..1024 {
        let y0 = b_low.tick_expressive(
            &k, 0., 0., 220., sr, 0., false, false, false, BodyTopology::Parallel, 0.,
        );
        k[BODY_B_TUNE] = 0.75; // +12 st
        let y1 = b_high.tick_expressive(
            &k, 0., 0., 220., sr, 0., false, false, false, BodyTopology::Parallel, 0.,
        );
        k[BODY_B_TUNE] = 0.25;
        diff_tune += (y0 - y1).abs();
    }
    assert!(diff_tune > 1.0, "expected Body B tune to change output: {diff_tune}");
}

#[test]
#[ignore]
fn coupled_res_render_examples() {
    let dir = std::path::Path::new(
        "/Users/ferg/.gemini/antigravity/brain/2d64a176-2a86-4b13-a31c-a387c4a323ab/scratch/examples/coupled-res",
    );
    std::fs::create_dir_all(dir).expect("create example dir");
    let sr = 48000u32;
    let total_samples = (sr * 4) as usize;
    let notes: [(usize, f32); 4] = [
        (0, 220.0),              // A3
        (sr as usize, 261.6256), // C4
        (sr as usize * 2, 329.6276), // E4
        (sr as usize * 3, 440.0),    // A4
    ];
    let write_wav = |name: &str, samples: &[[f32; 2]]| {
        let path = dir.join(name);
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: sr,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(&path, spec).expect("wav create");
        for &[l, r] in samples {
            let sl = (l.clamp(-1.0, 1.0) * 32767.0) as i16;
            let sr_s = (r.clamp(-1.0, 1.0) * 32767.0) as i16;
            w.write_sample(sl).expect("write L");
            w.write_sample(sr_s).expect("write R");
        }
        w.finalize().expect("wav finalize");
        path
    };
    let render_case = |topo: BodyTopology,
                       mat_a: f32,
                       mat_b: f32,
                       tune_b_st: f32,
                       coupling: f32,
                       press_depth: f32| {
        let mut k = Patch::default().knobs;
        k[BODY] = 1.0;
        k[225] = mat_a;
        k[226] = 0.72; // Strike
        k[227] = 0.0;  // Pure struck transient for clear modal comparison
        k[228] = 0.42; // Decay
        k[229] = 0.28; // Damping
        k[BODY_FREQ_DAMP] = 0.45;
        k[231] = 0.5;  // Body A tune 0 st
        k[232] = 0.62; // Brightness
        k[233] = 0.18; // Stiffness
        k[BODY_FEEDBACK] = 0.08;
        k[235] = 0.34; // Pickup
        k[236] = 1.0;  // Full 32-mode shared budget
        k[237] = 0.22; // Mallet hardness
        k[BODY_REL_DAMP] = 0.35;
        k[BODY_B_MATERIAL] = mat_b;
        k[BODY_B_TUNE] = (0.5 + tune_b_st / 48.0).clamp(0.0, 1.0);
        k[BODY_COUPLING] = coupling;
        k[BODY_COUPLING_PRESS] = press_depth;
        let mut out = vec![[0.0f32; 2]; total_samples];
        for (idx, &(start, hz)) in notes.iter().enumerate() {
            let pan = [-0.35f32, 0.28, -0.22, 0.38][idx];
            let gl = ((1.0 - pan) * 0.5).sqrt();
            let gr = ((1.0 + pan) * 0.5).sqrt();
            let mut body_l = Body::default();
            let mut body_r = Body::default();
            let note_len = sr as usize + sr as usize / 2;
            let end = (start + note_len).min(total_samples);
            for i in start..end {
                let t = (i - start) as f32 / sr as f32;
                let released = t > 0.72;
                let pressure = if released {
                    0.0
                } else {
                    (t / 0.65).clamp(0.0, 1.0)
                };
                // Slight L/R tuning offset (2.5 cents) for natural stereo image.
                let l = body_l.tick_expressive(
                    &k, 0.0, 0.0, hz * 0.9986, sr as f32, 0.0, true, false, released, topo,
                    pressure,
                );
                let r = body_r.tick_expressive(
                    &k, 0.0, 0.0, hz * 1.0014, sr as f32, 0.0, true, false, released, topo,
                    pressure,
                );
                out[i][0] += l * gl * 0.68;
                out[i][1] += r * gr * 0.68;
            }
        }
        out
    };
    let stats = |buf: &[[f32; 2]]| {
        let mut peak = 0.0f32;
        let mut sq = 0.0f64;
        let mut diff_lr = 0.0f64;
        let mut hf = 0.0f64;
        let mut tot = 0.0f64;
        let mut prev_m = 0.0f32;
        for &[l, r] in buf {
            peak = peak.max(l.abs()).max(r.abs());
            sq += (l * l + r * r) as f64;
            diff_lr += ((l - r) * (l - r)) as f64;
            let m = 0.5 * (l + r);
            hf += ((m - prev_m) * (m - prev_m)) as f64;
            tot += (m * m) as f64;
            prev_m = m;
        }
        let rms = (sq / (2 * buf.len()) as f64).sqrt();
        let stereo_diff = (diff_lr / buf.len() as f64).sqrt();
        let zcr_bright = (hf / tot.max(1e-12)).sqrt();
        (peak, rms, stereo_diff, zcr_bright)
    };
    let rms_diff = |a: &[[f32; 2]], b: &[[f32; 2]]| {
        let sq: f64 = a
            .iter()
            .zip(b)
            .map(|(x, y)| {
                let d0 = x[0] - y[0];
                let d1 = x[1] - y[1];
                (d0 * d0 + d1 * d1) as f64
            })
            .sum();
        (sq / (2 * a.len()) as f64).sqrt()
    };

    // Before: single-body String (32 modes)
    let before = render_case(BodyTopology::Single, 3.0 / 6.0, 0.0, 0.0, 0.0, 0.0);
    // After Serial: String A (16 modes) -> Wood Body B (16 modes, -12 st, pressure-coupled)
    let after_serial = render_case(BodyTopology::Serial, 3.0 / 6.0, 0.0, -12.0, 0.62, 0.32);
    // After Parallel: String/Tine A (16 modes) + Metal Bar B (16 modes, +7 st, pressure-coupled)
    let after_parallel = render_case(BodyTopology::Parallel, 3.0 / 6.0, 2.0 / 6.0, 7.0, 0.55, 0.35);

    let p_b = write_wav("before.wav", &before);
    let p_s = write_wav("after_serial.wav", &after_serial);
    let p_p = write_wav("after_parallel.wav", &after_parallel);

    let sb = stats(&before);
    let ss = stats(&after_serial);
    let sp = stats(&after_parallel);
    println!("before:         peak={:.4} rms={:.4} lr_diff={:.4} bright={:.4} path={}", sb.0, sb.1, sb.2, sb.3, p_b.display());
    println!("after_serial:   peak={:.4} rms={:.4} lr_diff={:.4} bright={:.4} diff_vs_before={:.4} path={}", ss.0, ss.1, ss.2, ss.3, rms_diff(&before, &after_serial), p_s.display());
    println!("after_parallel: peak={:.4} rms={:.4} lr_diff={:.4} bright={:.4} diff_vs_before={:.4} path={}", sp.0, sp.1, sp.2, sp.3, rms_diff(&before, &after_parallel), p_p.display());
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
    #[cfg(test)]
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
    #[cfg(test)]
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
    #[cfg(test)]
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

    pub fn evaluate_gestures_cached(
        &mut self,
        settings: &crate::modulation::Settings,
        cache: &crate::modulation::ModCache,
        src: &mut crate::morph::Sources,
        ctx: crate::formula::Context,
        dt: f32,
        mask: u32,
    ) {
        let mut evaluated = 0u8;
        for (j, g) in settings.design.gestures.iter().enumerate() {
            let src_id = EXPRESSION_SOURCES[j];
            if mask & (1u32 << src_id) == 0 {
                continue;
            }
            evaluated |= 1 << j;
            if g.mode == ExpressionMode::Direct {
                self.gesture_y[j] = src[src_id];
                self.gesture_settled |= 1 << j;
                continue;
            }
            let gc = &cache.gestures[j];
            let target = if g.mode == ExpressionMode::Shaped {
                let base = match g.spec.driver {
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
                let mut key = 0xcbf29ce484222325u64;
                key = mix_u64(key, base.to_bits());
                key = mix_u64(key, ctx.key.to_bits());
                key = mix_u64(key, src[SLIDE].to_bits());
                if g.spec.combine == 2 {
                    key = mix_u64(key, src[PRESSURE].to_bits());
                }
                key = mix_u64(key, gc.gen);
                if self.gesture_key[j] == key {
                    if self.gesture_settled & (1 << j) != 0 {
                        continue;
                    }
                    self.gesture_raw[j]
                } else {
                    let v = gc.evaluate_shaped(base, ctx.key, src[SLIDE], src[PRESSURE]);
                    self.gesture_key[j] = key;
                    self.gesture_raw[j] = v;
                    self.gesture_settled &= !(1 << j);
                    v
                }
            } else {
                // ExpressionMode::Formula
                if g.formula.is_constant() {
                    g.formula.constant()
                } else if gc.use_lut {
                    gc.sample_lut(self.phases[0])
                } else {
                    g.formula.evaluate_with(self.phases[0], 0., src, ctx)
                }
            };
            let old = self.gesture_y[j];
            let ms = if target < old {
                crate::timing::TIMES[g.spec.persist as usize % crate::timing::TIMES.len()]
            } else {
                crate::timing::TIMES[g.spec.rise as usize % crate::timing::TIMES.len()]
            };
            let next = if ms == 0 || (target - old).abs() <= 1e-7 {
                if g.mode == ExpressionMode::Shaped || g.formula.is_constant() {
                    self.gesture_settled |= 1 << j;
                } else {
                    self.gesture_settled &= !(1 << j);
                }
                target
            } else {
                self.gesture_settled &= !(1 << j);
                old + (target - old) * (dt / (dt + 0.001 * ms as f32))
            };
            self.gesture_y[j] = next.clamp(0., 1.);
        }
        // Every expression reads the same input frame, even across sources.
        for (j, id) in EXPRESSION_SOURCES.into_iter().enumerate() {
            if evaluated & (1 << j) != 0 {
                src[id] = self.gesture_y[j];
            }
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
    #[allow(dead_code)]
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
            self.last_t[j] = t;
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

    #[allow(clippy::too_many_arguments)]
    pub fn generate_cached(
        &mut self,
        settings: &crate::modulation::Settings,
        cache: &crate::modulation::ModCache,
        src: &mut crate::morph::Sources,
        ctx: crate::formula::Context,
        dt: f32,
        gate: bool,
        shared: Option<(&Self, &crate::morph::Sources)>,
        mask: u32,
    ) {
        for (j, g) in settings.design.generators.iter().enumerate() {
            if g.mode == 0 || (mask & (1u32 << (11 + j)) == 0) {
                continue;
            }
            let speed = src[11 + j];
            let speed_key = mix_u64(
                mix_u64(speed.to_bits() as u64, settings.bpm.to_bits()),
                g.sync as u32,
            );
            if self.gen_speed_key[j] != speed_key {
                self.gen_speed_key[j] = speed_key;
                self.gen_speed_hz[j] = if g.sync {
                    pad_speed(speed, 0., settings.bpm)
                } else {
                    rate(speed)
                };
            }
            let step = dt * self.gen_speed_hz[j];
            let phase = &mut self.phases[j];
            if gate && !self.gate {
                *phase = 0.;
            }
            let t = *phase;
            self.last_t[j] = t;
            let gc = &cache.generators[j];
            let val = if g.mode == 5 {
                if g.formula.is_constant() {
                    g.formula.constant()
                } else if gc.use_lut {
                    let tb = t.to_bits();
                    if tb == self.gen_phase_key[j] && self.gen_gen[j] == gc.gen {
                        self.gen_val[j]
                    } else {
                        let v = gc.sample_lut(t);
                        self.gen_phase_key[j] = tb;
                        self.gen_gen[j] = gc.gen;
                        self.gen_val[j] = v;
                        v
                    }
                } else {
                    let mut reused = None;
                    if !g.formula.uses_ctx() {
                        if let Some((sh_proc, sh_src)) = shared {
                            if t.to_bits() == sh_proc.last_t[j].to_bits() {
                                let mut deps = g.formula.source_mask();
                                let mut same = true;
                                while deps != 0 {
                                    let s = deps.trailing_zeros() as usize;
                                    deps &= deps - 1;
                                    if src[s].to_bits() != sh_src[s].to_bits() {
                                        same = false;
                                        break;
                                    }
                                }
                                if same {
                                    reused = Some(sh_src[11 + j]);
                                }
                            }
                        }
                    }
                    reused.unwrap_or_else(|| g.formula.evaluate_with(t, g.sample(t), src, ctx))
                }
            } else {
                let tb = t.to_bits();
                if tb == self.gen_phase_key[j] && self.gen_gen[j] == gc.gen {
                    self.gen_val[j]
                } else {
                    let v = g.sample(t);
                    self.gen_phase_key[j] = tb;
                    self.gen_gen[j] = gc.gen;
                    self.gen_val[j] = v;
                    v
                }
            };
            src[11 + j] = val;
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
