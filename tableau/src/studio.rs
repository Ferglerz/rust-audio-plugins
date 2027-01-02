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
    "Comb +", "Comb −", "String", "Pipe", "Formant", "Galaxy", "Harmonic",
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

fn default_orbit_times() -> [f32; ORBIT_POINTS] {
    [0.; ORBIT_POINTS]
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

fn save_orbit_times<S: serde::Serializer>(
    times: &[f32; ORBIT_POINTS],
    s: S,
) -> Result<S::Ok, S::Error> {
    times.as_slice().serialize(s)
}

fn load_orbit_times<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<[f32; ORBIT_POINTS], D::Error> {
    let v = Vec::<f32>::deserialize(d)?;
    if v.len() > ORBIT_POINTS {
        return Err(serde::de::Error::custom("too many orbit times"));
    }
    let mut out = [0.; ORBIT_POINTS];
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
    let max_len = (0.48 * chord).min(0.45);
    let len = bend[0].hypot(bend[1]);
    if max_len <= 1e-6 {
        [0.; 2]
    } else if len > max_len && len > 1e-6 {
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
    was_manual: bool,
    returning: bool,
    return_start: [f32; 2],
    return_t: f32,
    return_elapsed: f32,
    return_duration: f32,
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
        self.remaining > 0. || self.returning || self.was_manual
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

    /// Step orbit position with optional live manual override.
    /// Manual movement never stops orbit playback; releasing manual control
    /// uses `fade_s` (Jump Speed) to pull from the release point onto the closest
    /// point on the orbit and slide along the orbit into the current moving point.
    #[allow(clippy::too_many_arguments)]
    pub fn step_orbit(
        &mut self,
        pad: &Pad,
        k: &[f32; N],
        phase: f32,
        note: u8,
        manual: Option<[f32; 2]>,
        dt: f32,
        fade_s: f32,
    ) -> [f32; 2] {
        let base_xy = pad.base_xy(k, phase, note);
        if let Some(m_xy) = manual {
            self.returning = false;
            if !self.was_manual {
                if self.initialized && fade_s > 0.001 {
                    let jump = (m_xy[0] - self.current[0]).hypot(m_xy[1] - self.current[1]);
                    if jump > ORBIT_JUMP_THRESHOLD {
                        let duration = (fade_s * jump.clamp(0.15, 1.0)).max(dt);
                        self.remaining = self.remaining.max(duration);
                    }
                }
                self.was_manual = true;
            }
            return self.step(m_xy, dt, fade_s);
        }

        if self.was_manual {
            self.was_manual = false;
            if self.initialized && pad.is_path_playing(k) {
                if fade_s > 0.001 {
                    self.returning = true;
                    self.return_start = self.current;
                    self.return_t = pad.closest_t(k, self.current);
                    self.return_elapsed = 0.;
                    self.return_duration = fade_s.max(dt);
                    self.remaining = 0.;
                } else {
                    self.returning = false;
                    self.remaining = 0.;
                    self.current = base_xy;
                    self.prev_target = base_xy;
                    return self.current;
                }
            }
        }

        if self.returning {
            if !pad.is_path_playing(k) || self.return_duration <= 1e-4 {
                self.returning = false;
                self.current = base_xy;
                self.prev_target = base_xy;
                return self.current;
            }
            self.return_elapsed += dt;
            if self.return_elapsed >= self.return_duration {
                self.returning = false;
                self.current = base_xy;
                self.prev_target = base_xy;
                return self.current;
            }
            let u = (self.return_elapsed / self.return_duration).clamp(0., 1.);
            let rem = (self.return_duration - self.return_elapsed).max(dt);
            if let Some(t_live) = pad.continuous_curve_t(k, phase, note) {
                let mut delta = t_live - self.return_t;
                if pad.closed {
                    delta = (delta + 0.5).rem_euclid(1.0) - 0.5;
                }
                let step_frac = (dt / rem).min(1.0);
                self.return_t += delta * step_frac;
                if pad.closed {
                    self.return_t = self.return_t.rem_euclid(1.0);
                } else {
                    self.return_t = self.return_t.clamp(0., 1.);
                }
                let orbit_pt = pad.eval_at_t(k, self.return_t);
                // Ease-out pull rapidly draws the cursor onto the orbit track from the
                // closest point while `return_t` sweeps it smoothly into the live orbit head.
                let pull = 1. - (1. - u) * (1. - u);
                self.current = [
                    self.return_start[0] + pull * (orbit_pt[0] - self.return_start[0]),
                    self.return_start[1] + pull * (orbit_pt[1] - self.return_start[1]),
                ];
            } else {
                let s = u * u * (3. - 2. * u);
                self.current = [
                    self.return_start[0] + s * (base_xy[0] - self.return_start[0]),
                    self.return_start[1] + s * (base_xy[1] - self.return_start[1]),
                ];
            }
            self.prev_target = base_xy;
            return self.current;
        }

        self.step(base_xy, dt, fade_s)
    }
}

/// Clean-room kinematic modulation extractor for moving Orbit positions.
#[derive(Clone, Copy, Default, Debug)]
pub struct OrbitMotion {
    prev_xy: [f32; 2],
    prev_vel: [f32; 2],
    prev_speed: f32,
    prev_dir: [f32; 2],
    initialized: bool,
    pub speed: f32,
    pub accel: f32,
    pub dir_x: f32,
    pub dir_y: f32,
    pub curvature: f32,
    pub proximity: f32,
}

impl OrbitMotion {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    #[inline]
    pub fn step(
        &mut self,
        xy: [f32; 2],
        dt: f32,
        pad: &Pad,
        enabled: [bool; SLOTS.len()],
    ) {
        if !xy[0].is_finite() || !xy[1].is_finite() || !dt.is_finite() {
            return;
        }
        let mut prox = 0.0f32;
        for (i, node) in pad.nodes.iter().enumerate() {
            if enabled[i] && !pad.disabled[i] {
                let d = (xy[0] - node[0]).hypot(xy[1] - node[1]);
                prox = prox.max(gravity_falloff(d, GRAVITY_RADIUS));
            }
        }
        let prox = prox.clamp(0., 1.);

        if !self.initialized || dt <= 1e-6 {
            self.prev_xy = xy;
            self.prev_vel = [0., 0.];
            self.prev_speed = 0.;
            self.prev_dir = [0., 0.];
            self.proximity = prox;
            self.initialized = true;
            return;
        }

        let dx = xy[0] - self.prev_xy[0];
        let dy = xy[1] - self.prev_xy[1];
        let ds = dx.hypot(dy);
        let vx = dx / dt;
        let vy = dy / dt;
        let raw_speed = ds / dt;

        // Smoothly saturate speed so typical orbits stay expressive without clipping.
        let target_speed = (raw_speed / (raw_speed + 0.75)).clamp(0., 1.);

        let dvx = vx - self.prev_vel[0];
        let dvy = vy - self.prev_vel[1];
        let raw_accel = dvx.hypot(dvy) / dt;
        let target_accel = (raw_accel / (raw_accel + 6.0)).clamp(0., 1.);

        let (target_dir_x, target_dir_y, target_curv) = if raw_speed > 1e-4 {
            let ux = vx / raw_speed;
            let uy = vy / raw_speed;
            let curv = if self.prev_speed > 1e-4 {
                let dux = ux - self.prev_dir[0];
                let duy = uy - self.prev_dir[1];
                let kappa = dux.hypot(duy) / ds.max(1e-3);
                (kappa / (kappa + 8.0)).clamp(0., 1.)
            } else {
                0.
            };
            self.prev_dir = [ux, uy];
            (ux, uy, curv)
        } else {
            (0., 0., 0.)
        };

        let a_speed = dt / (dt + 0.018);
        let a_accel = dt / (dt + 0.025);
        let a_dir = dt / (dt + 0.015);
        let a_curv = dt / (dt + 0.022);
        let a_prox = dt / (dt + 0.010);

        self.speed += a_speed * (target_speed - self.speed);
        self.accel += a_accel * (target_accel - self.accel);
        self.dir_x += a_dir * (target_dir_x - self.dir_x);
        self.dir_y += a_dir * (target_dir_y - self.dir_y);
        self.curvature += a_curv * (target_curv - self.curvature);
        self.proximity += a_prox * (prox - self.proximity);

        self.prev_xy = xy;
        self.prev_vel = [vx, vy];
        self.prev_speed = raw_speed;
    }

    #[inline]
    pub fn write(&self, out: &mut [f32; SOURCES.len()]) {
        out[ORBIT_SPEED] = self.speed.clamp(0., 1.);
        out[ORBIT_ACCEL] = self.accel.clamp(0., 1.);
        out[ORBIT_DIR_X] = self.dir_x.clamp(-1., 1.);
        out[ORBIT_DIR_Y] = self.dir_y.clamp(-1., 1.);
        out[ORBIT_CURVATURE] = self.curvature.clamp(0., 1.);
        out[ORBIT_PROXIMITY] = self.proximity.clamp(0., 1.);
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
    #[serde(
        default = "default_orbit_times",
        serialize_with = "save_orbit_times",
        deserialize_with = "load_orbit_times"
    )]
    pub times: [f32; ORBIT_POINTS],
    #[serde(default)]
    pub recorded_secs: f32,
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
            times: [0.; ORBIT_POINTS],
            recorded_secs: 0.,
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
        self.times = [0.; ORBIT_POINTS];
        self.recorded_secs = 0.;
    }

    pub fn has_recorded_timing(&self) -> bool {
        let n = (self.count as usize).min(ORBIT_POINTS);
        n >= 2 && self.times[n - 1] > 1e-4
    }

    pub fn is_path_playing(&self, k: &[f32; N]) -> bool {
        pick(k[199], 6) != 0 && (self.count as usize).min(ORBIT_POINTS) >= 2
    }

    /// Commit a timestamped recorded drag (`(elapsed_s, [x, y])`) into the pad,
    /// preserving exact speed variations, pauses/holds, and smooth curves.
    pub fn record_timed_stroke(&mut self, raw: &[(f32, [f32; 2])]) {
        self.clear_path();
        if raw.len() < 2 {
            if let Some(&(_, pt)) = raw.first() {
                self.path[0] = pt;
                self.count = 1;
            }
            return;
        }
        let Some(&(t_end, last_xy)) = raw.last() else {
            return;
        };
        let t0 = raw[0].0;
        let total = (t_end - t0).max(0.05);
        // Collapse interior points of strictly stationary holds while preserving
        // exact hold start and hold end timestamps.
        let mut pts: Vec<(f32, [f32; 2], [f32; 2])> = Vec::with_capacity(raw.len());
        for &(t, xy) in raw {
            let tn = ((t - t0) / total).clamp(0., 1.);
            if pts.len() >= 2 {
                let prev = pts[pts.len() - 1];
                let prev2 = pts[pts.len() - 2];
                let d1 = (xy[0] - prev.1[0]).hypot(xy[1] - prev.1[1]);
                let d0 = (prev.1[0] - prev2.1[0]).hypot(prev.1[1] - prev2.1[1]);
                if d0 < 0.0015 && d1 < 0.0015 {
                    if let Some(last_pt) = pts.last_mut() {
                        last_pt.0 = tn;
                    }
                    continue;
                }
            }
            pts.push((tn, xy, [0.; 2]));
        }
        if pts.len() < 2 {
            pts.push((1.0, last_xy, [0.; 2]));
        }
        // Fit initial smooth bends on moving segments; keep stationary holds dead flat.
        for i in 0..pts.len().saturating_sub(1) {
            let a = pts[i].1;
            let b = pts[i + 1].1;
            if (b[0] - a[0]).hypot(b[1] - a[1]) < 0.004 {
                pts[i].2 = [0.; 2];
                continue;
            }
            let prev = if i > 0 { pts[i - 1].1 } else { a };
            let next = if i + 2 < pts.len() { pts[i + 2].1 } else { b };
            let t_in = [0.5 * (b[0] - prev[0]), 0.5 * (b[1] - prev[1])];
            let t_out = [0.5 * (next[0] - a[0]), 0.5 * (next[1] - a[1])];
            pts[i].2 = clamp_bend(a, b, [0.25 * (t_in[0] - t_out[0]), 0.25 * (t_in[1] - t_out[1])]);
        }
        // Spatiotemporal simplification: preserve timing and pauses faithfully while
        // reducing dense mouse-move streams to fit within `ORBIT_POINTS`.
        while pts.len() > ORBIT_POINTS {
            let mut best_k = None;
            let mut best_err = f32::INFINITY;
            let mut best_bend = [0.; 2];
            for k in 1..pts.len() - 1 {
                let (ta, a, b0) = pts[k - 1];
                let (tm, m, b1) = pts[k];
                let (tb, b, _) = pts[k + 1];
                let dt = (tb - ta).max(1e-6);
                let um = ((tm - ta) / dt).clamp(0.02, 0.98);
                let chord_m = [a[0] + um * (b[0] - a[0]), a[1] + um * (b[1] - a[1])];
                let denom = (2. * um * (1. - um)).max(0.15);
                let cand_bend = clamp_bend(
                    a,
                    b,
                    [(m[0] - chord_m[0]) / denom, (m[1] - chord_m[1]) / denom],
                );
                let q1_old = eval_quad(a, m, b0, 0.5);
                let q2_old = eval_quad(m, b, b1, 0.5);
                let q1_new = eval_quad(a, b, cand_bend, 0.5 * um);
                let q2_new = eval_quad(a, b, cand_bend, um + 0.5 * (1. - um));
                let mid_new = eval_quad(a, b, cand_bend, um);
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
            pts[k - 1].2 = best_bend;
            pts.remove(k);
        }
        let n = pts.len().min(ORBIT_POINTS);
        for (i, &(tn, xy, bend)) in pts.iter().take(n).enumerate() {
            self.path[i] = xy;
            self.times[i] = tn;
            self.bends[i] = if i + 1 < n { bend } else { [0.; 2] };
        }
        self.times[0] = 0.;
        self.times[n - 1] = 1.;
        for i in 1..n {
            if self.times[i] < self.times[i - 1] {
                self.times[i] = self.times[i - 1];
            }
        }
        self.count = n as u8;
        self.recorded_secs = total.clamp(0.05, 60.0);
        // Auto-close recorded loops when the endpoint returns very close to the start
        // after tracing a genuine path.
        let mut travel = 0.0f32;
        let mut max_span = 0.0f32;
        for i in 1..n {
            travel += (self.path[i][0] - self.path[i - 1][0])
                .hypot(self.path[i][1] - self.path[i - 1][1]);
            max_span = max_span.max(
                (self.path[i][0] - self.path[0][0]).hypot(self.path[i][1] - self.path[0][1]),
            );
        }
        let end_gap = (self.path[n - 1][0] - self.path[0][0])
            .hypot(self.path[n - 1][1] - self.path[0][1]);
        let auto_close = n >= 3 && travel >= 0.14 && max_span >= 0.09 && end_gap <= 0.085;
        self.set_closed(auto_close);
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

    /// Fraction of the loop period spent on the closing segment for timed closed loops,
    /// proportional to the closing gap vs the recorded path length so playback speed stays uniform.
    pub fn close_time_fraction(&self) -> f32 {
        let n = (self.count as usize).min(ORBIT_POINTS);
        if !self.closed || n < 2 || !self.has_recorded_timing() {
            return 0.;
        }
        let gap = (self.path[n - 1][0] - self.path[0][0])
            .hypot(self.path[n - 1][1] - self.path[0][1]);
        if gap < 0.005 {
            return 0.001;
        }
        let mut path_len = 0.0f32;
        for i in 1..n {
            path_len += (self.path[i][0] - self.path[i - 1][0])
                .hypot(self.path[i][1] - self.path[i - 1][1]);
        }
        if path_len <= 1e-4 {
            return (1.0 / n as f32).clamp(0.02, 0.12);
        }
        (gap / (path_len + gap)).clamp(0.005, 0.28)
    }

    /// Full loop duration in seconds including the proportional closing segment when closed.
    pub fn effective_recorded_secs(&self) -> f32 {
        if self.recorded_secs <= 0. {
            return 0.;
        }
        let close = self.close_time_fraction();
        (self.recorded_secs / (1.0 - close).max(0.5)).clamp(0.05, 60.0)
    }

    pub fn eval_at_t(&self, k: &[f32; N], t: f32) -> [f32; 2] {
        let n = (self.count as usize).min(ORBIT_POINTS);
        if n < 2 {
            return [k[196], k[197]];
        }
        let t = t.clamp(0., 1.);
        let pt = if self.has_recorded_timing() {
            if self.closed {
                let close_frac = self.close_time_fraction();
                let open_span = (1.0 - close_frac).max(1e-4);
                if t >= open_span {
                    let u = ((t - open_span) / close_frac.max(1e-4)).clamp(0., 1.);
                    self.eval_segment(n - 1, u)
                } else {
                    self.eval_timed_open(n, (t / open_span).clamp(0., 1.))
                }
            } else {
                self.eval_timed_open(n, t)
            }
        } else {
            let segs = self.segment_count();
            let p = t * segs as f32;
            let seg = (p as usize).min(segs - 1);
            let u = (p - seg as f32).clamp(0., 1.);
            self.eval_segment(seg, u)
        };
        // Unrestricted 2D space: allow X/Y offset to translate freely without clamping.
        [pt[0] + k[196] - 0.5, pt[1] + k[197] - 0.5]
    }

    fn eval_timed_open(&self, n: usize, t: f32) -> [f32; 2] {
        let times = &self.times[..n];
        if t <= times[0] {
            return self.path[0];
        }
        if t >= times[n - 1] {
            return self.path[n - 1];
        }
        let idx = times.partition_point(|&v| v <= t).saturating_sub(1).min(n - 2);
        let t0 = times[idx];
        let t1 = times[idx + 1];
        let dt = t1 - t0;
        let u = if dt > 1e-6 { ((t - t0) / dt).clamp(0., 1.) } else { 0. };
        self.eval_segment(idx, u)
    }

    /// Curve parameter `t` in `[0, 1]` for continuous playback modes (`None` for Manual/Random).
    pub fn continuous_curve_t(&self, k: &[f32; N], phase: f32, note: u8) -> Option<f32> {
        let m = pick(k[199], 6);
        let n = (self.count as usize).min(ORBIT_POINTS);
        if m == 0 || m == 4 || n < 2 {
            return None;
        }
        let p = (phase + k[201] * (note as f32 / 12.)).fract();
        Some(match m {
            2 => 1. - p,
            3 => 1. - (2. * p - 1.).abs(),
            _ => p,
        })
    }

    /// Find the curve parameter `t` in `[0, 1]` of the closest point on the orbit to `target`.
    pub fn closest_t(&self, k: &[f32; N], target: [f32; 2]) -> f32 {
        let segs = self.segment_count();
        if segs == 0 {
            return 0.;
        }
        let samples = (segs * 8).clamp(48, 256);
        let mut best_t = 0.0f32;
        let mut best_d2 = f32::INFINITY;
        for i in 0..=samples {
            let t = i as f32 / samples as f32;
            let pt = self.eval_at_t(k, t);
            let dx = pt[0] - target[0];
            let dy = pt[1] - target[1];
            let d2 = dx * dx + dy * dy;
            if d2 < best_d2 {
                best_d2 = d2;
                best_t = t;
            }
        }
        // Local golden-section / ternary refinement around the best coarse sample.
        let step = 1.0 / samples as f32;
        let mut lo = (best_t - step).max(0.);
        let mut hi = (best_t + step).min(1.);
        for _ in 0..6 {
            let m1 = lo + (hi - lo) / 3.;
            let m2 = hi - (hi - lo) / 3.;
            let p1 = self.eval_at_t(k, m1);
            let p2 = self.eval_at_t(k, m2);
            let d1 = (p1[0] - target[0]).powi(2) + (p1[1] - target[1]).powi(2);
            let d2 = (p2[0] - target[0]).powi(2) + (p2[1] - target[1]).powi(2);
            if d1 < d2 {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        0.5 * (lo + hi)
    }

    pub fn pos(&self, k: &[f32; N], phase: f32) -> [f32; 2] {
        let m = pick(k[199], 6);
        let n = (self.count as usize).min(ORBIT_POINTS);
        if m == 0 || n < 2 {
            return [k[196], k[197]];
        }
        let t = match m {
            2 => 1. - phase,
            3 => 1. - (2. * phase - 1.).abs(),
            4 => ((phase * n as f32).floor() * 0.618034).fract(),
            _ => phase,
        };
        self.eval_at_t(k, t)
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

/// Inverse of `pad_speed` for Free mode (`mode == 5`), mapping a recorded loop
/// duration in seconds to the exact `knobs[200]` speed value.
pub fn free_orbit_speed_for_secs(secs: f32) -> f32 {
    let hz = (1.0 / secs.max(0.05)).clamp(0.025, 6.4);
    ((hz / 0.025).log2() / 8.0).clamp(0., 1.)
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
        self.process_cached(k, src, dt, right, u64::MAX);
    }

    pub fn process_cached(
        &mut self,
        k: &[f32; N],
        src: &mut crate::morph::Sources,
        dt: f32,
        right: bool,
        mask: u64,
    ) {
        for j in 0..2 {
            if mask & (1u64 << (9 + j)) == 0 {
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
/// Deterministic seed mixer so simultaneous voices and oscillators emit uncorrelated patterns.
#[inline]
pub fn mix_seed(base: u32, salt: u32) -> u32 {
    let mut z = base.wrapping_add(salt.wrapping_mul(0x9e37_79b9));
    z = (z ^ (z >> 16)).wrapping_mul(0x85eb_ca6b);
    z = (z ^ (z >> 13)).wrapping_mul(0xc2b2_ae35);
    let out = z ^ (z >> 16);
    if out == 0 {
        0x9e37_79b9
    } else {
        out
    }
}
/// Filtered stereo feedback return: one-pole lowpass + DC blocker + soft limiter.
#[derive(Clone, Copy, Default)]
pub struct FeedbackFilter {
    lp: [f32; 2],
    hp: [f32; 2],
    prev: [f32; 2],
}
impl FeedbackFilter {
    #[allow(dead_code)]
    #[inline]
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    #[inline]
    pub fn tick(&mut self, input: [f32; 2], cutoff: f32, rate: f32) -> [f32; 2] {
        let fc = 250. * 48.0f32.powf(cutoff.clamp(0., 1.));
        let lp_a = (1. - (-TAU * fc / rate.max(1.)).exp()).clamp(0.01, 0.99);
        let hp_r = (-TAU * 20. / rate.max(1.)).exp().clamp(0.9, 0.9999);
        let mut out = [0.; 2];
        for ch in 0..2 {
            self.lp[ch] += lp_a * (input[ch] - self.lp[ch]);
            let y = self.lp[ch] - self.prev[ch] + hp_r * self.hp[ch];
            self.prev[ch] = self.lp[ch];
            self.hp[ch] = y;
            out[ch] = y.tanh();
        }
        out
    }
}
/// Pre-allocated stereo delay line with filtered feedback return path.
pub struct FeedbackDelay {
    buf: Vec<[f32; 2]>,
    pos: usize,
    filter: FeedbackFilter,
}
impl FeedbackDelay {
    #[allow(dead_code)]
    pub fn new(rate: f32) -> Self {
        let len = ((rate * 0.085).round() as usize).clamp(64, 16_384);
        Self {
            buf: vec![[0.; 2]; len],
            pos: 0,
            filter: FeedbackFilter::default(),
        }
    }
    #[allow(dead_code)]
    pub fn reset(&mut self) {
        self.buf.fill([0.; 2]);
        self.pos = 0;
        self.filter.reset();
    }
    #[inline]
    pub fn tick(&mut self, input: [f32; 2], amount: f32, cutoff: f32, rate: f32) -> [f32; 2] {
        let amt = amount.clamp(0., 0.92);
        if amt <= 0. || self.buf.is_empty() {
            return input;
        }
        let delayed = self.buf[self.pos];
        let mixed = [
            (input[0] + delayed[0] * amt).clamp(-2., 2.),
            (input[1] + delayed[1] * amt).clamp(-2., 2.),
        ];
        self.buf[self.pos] = self.filter.tick(mixed, cutoff, rate);
        self.pos += 1;
        if self.pos == self.buf.len() {
            self.pos = 0;
        }
        mixed
    }
}
#[derive(Default, Clone, Copy)]
struct Grain {
    pos: f32,
    step: f32,
    phase: f32,
    speed: f32,
    pan: f32,
    frozen: bool,
}
#[derive(Default, Clone, Copy)]
pub struct Cloud {
    grains: [Grain; 12],
    seed: u32,
    next: f32,
    cursor: f32,
    slot: usize,
    /// Probability (0..1) of discrete harmonic octave scatter (-1, +1, or +2 octaves).
    pub octave_scatter: f32,
    /// Optional explicit grain spawn timing jitter (0..1), independent of position scatter.
    /// `None` preserves the baseline `0.15 * k[4]` jitter for Granular and LiveCloud.
    pub timing_scatter: Option<f32>,
    /// Grain feedback return amount (0..0.92).
    pub feedback: f32,
    /// Normalized cutoff (0..1) for the feedback return lowpass filter (~250 Hz..12 kHz).
    pub feedback_cutoff: f32,
    fb_filter: FeedbackFilter,
    fb_tap: [f32; 2],
}
impl Cloud {
    pub fn seed(&mut self, seed: u32) {
        self.seed = if seed == 0 { 0x9e37_79b9 } else { seed };
    }
    #[allow(dead_code)]
    pub fn current_seed(&self) -> u32 {
        self.seed
    }
    #[allow(dead_code)]
    pub fn set_live_options(
        &mut self,
        octave_scatter: f32,
        timing_scatter: f32,
        feedback: f32,
        feedback_cutoff: f32,
    ) {
        self.octave_scatter = octave_scatter.clamp(0., 1.);
        self.timing_scatter = Some(timing_scatter.clamp(0., 1.));
        self.feedback = feedback.clamp(0., 0.92);
        self.feedback_cutoff = feedback_cutoff.clamp(0., 1.);
    }
    pub fn seek(&mut self, position: f32) {
        let seed = self.seed;
        let octave_scatter = self.octave_scatter;
        let timing_scatter = self.timing_scatter;
        let feedback = self.feedback;
        let feedback_cutoff = self.feedback_cutoff;
        *self = Self {
            cursor: position,
            seed,
            octave_scatter,
            timing_scatter,
            feedback,
            feedback_cutoff,
            ..Self::default()
        };
    }
    #[inline]
    fn sample_pitch_semitones(&mut self, k: &[f32]) -> f32 {
        let octave_st = if self.octave_scatter > 0. && random(&mut self.seed) < self.octave_scatter {
            let pick = random(&mut self.seed);
            if pick < 0.35 {
                -12.
            } else if pick < 0.85 {
                12.
            } else {
                24.
            }
        } else {
            0.
        };
        48. * (k[10] - 0.5) + k[5] * 24. * (random(&mut self.seed) - 0.5) + octave_st
    }
    #[inline]
    fn next_interval(&mut self, duration: f32, rate: f32, density: f32, pos_scatter: f32) -> f32 {
        let base = duration * rate / density;
        let amount = match self.timing_scatter {
            Some(t) => t * 0.65,
            None => 0.15 * pos_scatter,
        };
        let jitter = amount * (2. * random(&mut self.seed) - 1.);
        (base * (1. + jitter)).max(1.)
    }
    /// Trigger an immediate grain spawn on the next audio sample.
    #[inline]
    pub fn trigger_burst(&mut self) {
        self.next = 0.;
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
            let pitch = self.sample_pitch_semitones(k);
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
                // Envelope speed is strictly pitch-independent.
                phase: 0.,
                speed: 1. / (duration * rate),
                pan: (2. * random(&mut self.seed) - 1.) * k[6],
                frozen: false,
            };
            self.slot = (self.slot + 1) % 12;
            self.next += self.next_interval(duration, rate, density, k[4]);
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
    /// Live granular synthesis reading from the 2s stereo RingBuffer.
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
        self.tick_live_with_feedback::<SIDE>(k, ring, rate, ratio, eco, None)
    }
    /// Live granular synthesis with optional external filtered delay return path.
    /// When `k[9] >= 0.5` and a snapshot is frozen, grains read from the latched
    /// snapshot while continuing to advance at full pitch speed.
    #[inline]
    pub fn tick_live_with_feedback<const SIDE: usize>(
        &mut self,
        k: &[f32],
        ring: &crate::input::RingBuffer,
        rate: f32,
        ratio: f32,
        eco: bool,
        fb_delay: Option<&mut FeedbackDelay>,
    ) -> [f32; 2] {
        let live_len = ring.valid().max(4) as f32;
        let snap_len = if ring.is_snapshot_frozen() {
            ring.snapshot_valid().max(4) as f32
        } else {
            live_len
        };
        let freeze_knob = k[9].clamp(0., 1.);
        let snapshot_mode = freeze_knob >= 0.5;
        let active_len = if snapshot_mode { snap_len } else { live_len };
        let max_delay = (active_len - 2.).max(2.01);
        let drift_scale = if freeze_knob < 0.5 {
            1. - freeze_knob * 2.
        } else {
            1.
        };
        let duration = 0.012 + k[2].powi(2) * 0.48;
        let density = 1. + (if eco { 3. } else { 10. }) * k[3];
        let max_grains = if eco { 4 } else { 12 };
        if self.next <= 0. {
            let lookback = (k[1] * 0.9 + (random(&mut self.seed) - 0.5) * k[4] * 0.4)
                .clamp(0.002, 0.98)
                * active_len;
            let pitch = self.sample_pitch_semitones(k);
            let dir = if random(&mut self.seed) < k[7] {
                -1.
            } else {
                1.
            };
            let play_rate = ratio * (pitch / 12.).exp2() * dir;
            // In snapshot mode the buffer head is stationary, so the grain advances
            // at full pitch speed through the frozen audio. In live mode it drifts
            // relative to the advancing write head.
            let step = if snapshot_mode {
                -play_rate
            } else {
                1. - play_rate
            };
            self.grains[self.slot] = Grain {
                pos: lookback.clamp(2., max_delay),
                step,
                // Envelope speed is strictly pitch-independent.
                phase: 0.,
                speed: 1. / (duration * rate),
                pan: (2. * random(&mut self.seed) - 1.) * k[6],
                frozen: snapshot_mode,
            };
            self.slot = (self.slot + 1) % max_grains;
            self.next += self.next_interval(duration, rate, density, k[4]);
        }
        self.next -= 1.;
        let mut out = [0.; 2];
        for g in &mut self.grains[..max_grains] {
            if g.speed == 0. || g.phase >= 1. {
                continue;
            }
            let win = (PI * g.phase).sin();
            let gain = win * (1. - k[8] + k[8] * win);
            let [left, right] = if g.frozen {
                ring.read_snapshot(g.pos)
            } else {
                ring.read_back(g.pos)
            };
            if SIDE != 1 {
                out[0] += left * gain * (1. - g.pan);
            }
            if SIDE != 0 {
                out[1] += right * gain * (1. + g.pan);
            }
            let step = if g.frozen {
                g.step
            } else {
                g.step * drift_scale
            };
            let g_max = if g.frozen {
                (snap_len - 2.).max(2.01)
            } else {
                (live_len - 2.).max(2.01)
            };
            let next_pos = g.pos + step;
            // Wrap inside the active valid window instead of clamping so pitched grains
            // keep playing cleanly for their full pitch-independent duration.
            g.pos = if !next_pos.is_finite() {
                2.
            } else if next_pos >= 2. && next_pos < g_max {
                next_pos
            } else {
                2. + (next_pos - 2.).rem_euclid((g_max - 2.).max(1e-3))
            };
            g.phase += g.speed;
        }
        let norm = 1. / density.sqrt();
        let wet = [out[0] * norm, out[1] * norm];
        if let Some(delay) = fb_delay {
            delay.tick(wet, self.feedback, self.feedback_cutoff, rate)
        } else if self.feedback > 0. {
            let mixed = [
                (wet[0] + self.fb_tap[0] * self.feedback).clamp(-2., 2.),
                (wet[1] + self.fb_tap[1] * self.feedback).clamp(-2., 2.),
            ];
            self.fb_tap = self.fb_filter.tick(mixed, self.feedback_cutoff, rate);
            mixed
        } else {
            wet
        }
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

pub const BODY_MODES: usize = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BodyMode {
    /// Frequency ratio relative to the profile fundamental.
    pub ratio: f32,
    /// Relative linear modal amplitude (0..=1.0 after peak normalization).
    pub gain: f32,
    /// Estimated modal decay time (RT60, -60 dB) in seconds.
    pub rt60: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BodyProfile {
    pub name: String,
    pub fundamental_hz: f32,
    pub mode_count: usize,
    pub modes: [BodyMode; BODY_MODES],
}

impl BodyProfile {
    pub fn valid(&self) -> bool {
        self.fundamental_hz.is_finite()
            && (20.0..=20000.0).contains(&self.fundamental_hz)
            && (1..=BODY_MODES).contains(&self.mode_count)
            && self.modes[..self.mode_count].iter().all(|m| {
                m.ratio.is_finite()
                    && (0.05..=64.0).contains(&m.ratio)
                    && m.gain.is_finite()
                    && (0.0..=2.0).contains(&m.gain)
                    && m.rt60.is_finite()
                    && (0.002..=60.0).contains(&m.rt60)
            })
    }

    /// Analyze captured stereo PCM into up to 32 tracked resonant modes with
    /// parabolic frequency estimation and per-partial RT60 decay regression.
    pub fn from_pcm(pcm: &[[i16; 2]], rate: u32, name: String) -> Result<Self, &'static str> {
        use rustfft::{num_complex::Complex32, FftPlanner};

        if !(8000..=192000).contains(&rate) {
            return Err("Capture requires 8–192 kHz");
        }
        if pcm.len() < 512 {
            return Err("Capture too short for body analysis");
        }

        let mono: Vec<f32> = pcm
            .iter()
            .map(|&[l, r]| (l as f32 + r as f32) / 65536.0)
            .collect();
        let max_abs = mono.iter().fold(0.0f32, |a, &x| a.max(x.abs()));
        if max_abs < 1e-4 {
            return Err("Silent input");
        }

        // Choose window size balancing frequency and temporal decay resolution.
        let size: usize = if mono.len() >= 4096 { 2048 } else { 1024 };
        let hop: usize = ((mono.len().saturating_sub(size)) / 96).clamp(size / 8, size / 2);
        let rate_f = rate as f32;
        let window: Vec<f32> = (0..size)
            .map(|i| 0.5 * (1.0 - (TAU * i as f32 / size as f32).cos()))
            .collect();
        let win_sum: f32 = window.iter().sum();

        // Compute frame starts spanning the capture.
        let mut frame_starts = Vec::new();
        let mut pos = 0usize;
        while pos + size <= mono.len() {
            frame_starts.push(pos);
            pos += hop;
        }
        if frame_starts.is_empty() {
            frame_starts.push(0);
        }
        // If only a single full frame fits, pad it cleanly.
        if frame_starts.len() < 2 {
            return Err("Capture too short for decay tracking");
        }

        let fft = FftPlanner::new().plan_fft_forward(size);
        let mut buf = vec![Complex32::new(0.0, 0.0); size];
        let mut mag_db = vec![0.0f32; size / 2 + 1];
        let min_bin = ((40.0 * size as f32 / rate_f).ceil() as usize).max(1);
        let max_bin = (size / 2 - 1).min(((rate_f * 0.45) * size as f32 / rate_f) as usize);

        // Locate global peak spectral level across frames to establish noise floor.
        let mut frame_peaks: Vec<Vec<(f32, f32)>> = Vec::with_capacity(frame_starts.len());
        let mut frame_rms: Vec<f32> = Vec::with_capacity(frame_starts.len());
        let mut global_max_db = -140.0f32;

        for &start in &frame_starts {
            let mut sum_sq = 0.0f32;
            for i in 0..size {
                let s = mono.get(start + i).copied().unwrap_or(0.0);
                sum_sq += s * s;
                buf[i] = Complex32::new(s * window[i], 0.0);
            }
            frame_rms.push((sum_sq / size as f32).sqrt());
            fft.process(&mut buf);

            for (k, c) in buf[..=size / 2].iter().enumerate() {
                let norm = (c.norm() * 2.0 / win_sum.max(1.0)).max(1e-7);
                mag_db[k] = 20.0 * norm.log10();
            }

            let mut frame_max = -140.0f32;
            let mut raw = Vec::new();
            for k in min_bin..max_bin {
                let beta = mag_db[k];
                let alpha = mag_db[k - 1];
                let gamma = mag_db[k + 1];
                if beta > alpha && beta >= gamma {
                    let denom = alpha - 2.0 * beta + gamma;
                    let p = if denom.abs() > 1e-6 {
                        (0.5 * (alpha - gamma) / denom).clamp(-0.5, 0.5)
                    } else {
                        0.0
                    };
                    let freq = (k as f32 + p) * rate_f / size as f32;
                    let db = beta - 0.25 * (alpha - gamma) * p;
                    if db > frame_max {
                        frame_max = db;
                    }
                    raw.push((freq, db));
                }
            }
            if frame_max > global_max_db {
                global_max_db = frame_max;
            }
            // Keep top 48 peaks per frame to bound tracking work.
            raw.sort_by(|a, b| b.1.total_cmp(&a.1));
            raw.truncate(48);
            frame_peaks.push(raw);
        }

        let noise_floor_db = global_max_db - 66.0;
        let peak_rms = frame_rms.iter().copied().fold(0.0f32, f32::max);
        let onset_frame = frame_rms
            .iter()
            .position(|&r| r >= peak_rms * 0.15)
            .unwrap_or(0);

        struct Track {
            points: Vec<(f32, f32, f32)>, // (time_s, freq_hz, amp_db)
            last_freq: f32,
            last_db: f32,
            missed: usize,
        }

        let mut active: Vec<Track> = Vec::new();
        let mut finished: Vec<Track> = Vec::new();

        for (fi, peaks) in frame_peaks.iter().enumerate().skip(onset_frame) {
            let t = (frame_starts[fi] - frame_starts[onset_frame]) as f32 / rate_f;
            let filtered: Vec<(f32, f32)> = peaks
                .iter()
                .copied()
                .filter(|&(_, db)| db >= noise_floor_db)
                .collect();
            let mut used = vec![false; filtered.len()];

            // Match strongest active tracks first.
            let mut order: Vec<usize> = (0..active.len()).collect();
            order.sort_by(|&a, &b| active[b].last_db.total_cmp(&active[a].last_db));

            for ti in order {
                let track = &mut active[ti];
                let tol = (track.last_freq * 0.035).max(18.0);
                let mut best: Option<(usize, f32)> = None;
                for (pi, &(freq, _)) in filtered.iter().enumerate() {
                    if used[pi] {
                        continue;
                    }
                    let diff = (freq - track.last_freq).abs();
                    if diff <= tol && best.is_none_or(|(_, bd)| diff < bd) {
                        best = Some((pi, diff));
                    }
                }
                if let Some((pi, _)) = best {
                    used[pi] = true;
                    let (freq, db) = filtered[pi];
                    track.last_freq = 0.75 * track.last_freq + 0.25 * freq;
                    track.last_db = db;
                    track.missed = 0;
                    track.points.push((t, freq, db));
                } else {
                    track.missed += 1;
                }
            }

            // Retire lost tracks.
            let mut i = 0;
            while i < active.len() {
                if active[i].missed > 2 {
                    finished.push(active.swap_remove(i));
                } else {
                    i += 1;
                }
            }

            // Spawn new tracks for unmatched peaks.
            for (pi, &(freq, db)) in filtered.iter().enumerate() {
                if !used[pi] {
                    active.push(Track {
                        points: vec![(t, freq, db)],
                        last_freq: freq,
                        last_db: db,
                        missed: 0,
                    });
                }
            }
        }
        finished.extend(active);

        struct Candidate {
            freq: f32,
            amp_lin: f32,
            rt60: f32,
            score: f32,
        }

        let mut candidates = Vec::new();
        for track in finished {
            if track.points.len() < 3 {
                continue;
            }
            let Some((peak_idx, &(_, _, peak_db))) = track
                .points
                .iter()
                .enumerate()
                .max_by(|a, b| a.1 .2.total_cmp(&b.1 .2))
            else {
                continue;
            };
            let decay_floor = (peak_db - 48.0).max(noise_floor_db + 6.0);
            let decay_pts: Vec<(f32, f32)> = track.points[peak_idx..]
                .iter()
                .copied()
                .take_while(|&(_, _, db)| db >= decay_floor)
                .map(|(t, _, db)| (t, db))
                .collect();

            // Amplitude-weighted frequency estimate over the track.
            let (mut wsum, mut fsum) = (0.0f64, 0.0f64);
            for &(_, f, db) in &track.points {
                let w = 10.0f64.powf((db - peak_db) as f64 / 20.0);
                wsum += w;
                fsum += w * f as f64;
            }
            let freq_est = (fsum / wsum.max(1e-12)) as f32;
            if !(30.0..=rate_f * 0.45).contains(&freq_est) {
                continue;
            }

            // OLS linear regression on log-magnitude (dB) vs time (s) for RT60.
            let rt60 = if decay_pts.len() >= 3 {
                let n = decay_pts.len() as f64;
                let mean_t = decay_pts.iter().map(|&(t, _)| t as f64).sum::<f64>() / n;
                let mean_db = decay_pts.iter().map(|&(_, db)| db as f64).sum::<f64>() / n;
                let mut num = 0.0f64;
                let mut den = 0.0f64;
                for &(t, db) in &decay_pts {
                    let dt = t as f64 - mean_t;
                    num += dt * (db as f64 - mean_db);
                    den += dt * dt;
                }
                if den > 1e-9 {
                    let slope = num / den; // dB / s
                    if slope < -0.5 {
                        (-60.0 / slope).clamp(0.01, 20.0) as f32
                    } else {
                        12.0
                    }
                } else {
                    1.0
                }
            } else {
                let Some(&(t1, _, last_db)) = track.points.last() else {
                    continue;
                };
                let t0 = track.points[peak_idx].0;
                let dt = (t1 - t0).max(0.01);
                let drop = (peak_db - last_db).max(3.0);
                (dt * 60.0 / drop).clamp(0.02, 12.0)
            };

            let amp_lin = 10.0f32.powf((peak_db - global_max_db) / 20.0);
            let score = amp_lin * rt60.sqrt();
            candidates.push(Candidate {
                freq: freq_est,
                amp_lin,
                rt60,
                score,
            });
        }

        if candidates.is_empty() {
            return Err("No resonant modes detected");
        }

        // Select top candidates with deduplication so sidelobes do not steal mode slots.
        candidates.sort_by(|a, b| b.score.total_cmp(&a.score));
        let mut selected: Vec<Candidate> = Vec::with_capacity(BODY_MODES);
        for c in candidates {
            if selected
                .iter()
                .any(|s| ((c.freq - s.freq).abs() / s.freq.max(1.0)) < 0.025)
            {
                continue;
            }
            selected.push(c);
            if selected.len() == BODY_MODES {
                break;
            }
        }

        if selected.is_empty() {
            return Err("No resonant modes detected");
        }

        selected.sort_by(|a, b| a.freq.total_cmp(&b.freq));

        // Use lowest strong mode as playable fundamental reference.
        let peak_amp = selected
            .iter()
            .fold(0.0f32, |a, c| a.max(c.amp_lin))
            .max(1e-6);
        let fundamental_hz = selected
            .iter()
            .find(|c| c.amp_lin >= peak_amp * 0.18 && c.freq >= 45.0)
            .or_else(|| selected.first())
            .map_or(261.6256, |c| c.freq)
            .clamp(20.0, 20000.0);

        let mut modes = [BodyMode::default(); BODY_MODES];
        for (slot, c) in modes.iter_mut().zip(selected.iter()) {
            *slot = BodyMode {
                ratio: (c.freq / fundamental_hz).clamp(0.125, 32.0),
                gain: (c.amp_lin / peak_amp).clamp(0.0, 1.0),
                rt60: c.rt60.clamp(0.01, 20.0),
            };
        }

        Ok(Self {
            name,
            fundamental_hz,
            mode_count: selected.len(),
            modes,
        })
    }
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

fn parametric_body_mode(k: &[f32; N], i: usize) -> BodyMode {
    let n = i as f32 + 1.;
    let ratio = body_mode_ratio(k[225], i, k[233]);
    let gain = ((n * (0.5 + 0.49 * k[235]) * PI).sin() / n.powf(1.35 - k[232])).abs();
    let base_time = 0.03 + 16. * k[228].powi(2);
    let fd = k[BODY_FREQ_DAMP].clamp(0., 1.);
    let tune = (4. * (k[231] - 0.5)).exp2();
    let freq_scale = (ratio * tune).max(0.1).powf(1.25);
    let damp_scale = n * (1. - fd) + freq_scale * fd;
    let rt60 = (base_time / (1. + k[229] * damp_scale * 0.65)).max(0.002);
    BodyMode { ratio, gain, rt60 }
}

fn morph_body_mode(a: BodyMode, b: BodyMode, t: f32) -> BodyMode {
    let ra = a.ratio.max(0.05);
    let rb = b.ratio.max(0.05);
    let da = a.rt60.max(0.002);
    let db = b.rt60.max(0.002);
    BodyMode {
        ratio: (ra.ln() + t * (rb.ln() - ra.ln())).exp(),
        gain: a.gain + t * (b.gain - a.gain),
        rt60: (da.ln() + t * (db.ln() - da.ln())).exp(),
    }
}

/// Blend resonator modes across the live profile and active Slide/Orbit scenes.
/// Returns `(modes, mode_count)`.
pub fn morph_body_modes(
    k: &[f32; N],
    library: &crate::assets::Library,
    cue: usize,
    weights: &[f32; SLOTS.len()],
) -> ([BodyMode; BODY_MODES], usize) {
    let base_prof = library.body_at(cue);
    let mut count = base_prof.map_or(BODY_MODES, |p| p.mode_count);
    let mut modes = std::array::from_fn(|i| {
        if let Some(p) = base_prof {
            if i < p.mode_count {
                p.modes[i]
            } else {
                BodyMode::default()
            }
        } else {
            parametric_body_mode(k, i)
        }
    });

    blend_steps(*weights, |scene_idx, amount| {
        let target_prof = library.body_at(FIRST + scene_idx);
        let t = amount.unwrap_or(1.0);
        let target_count = target_prof.map_or(BODY_MODES, |p| p.mode_count);
        let next_count = count.max(target_count).min(BODY_MODES);
        for (i, mode) in modes[..next_count].iter_mut().enumerate() {
            let target = if let Some(p) = target_prof {
                if i < p.mode_count {
                    p.modes[i]
                } else {
                    BodyMode {
                        ratio: mode.ratio.max(1.0),
                        gain: 0.0,
                        rt60: mode.rt60.max(0.02),
                    }
                }
            } else {
                parametric_body_mode(k, i)
            };
            let current = if i < count {
                *mode
            } else {
                BodyMode {
                    ratio: target.ratio.max(1.0),
                    gain: 0.0,
                    rt60: target.rt60.max(0.02),
                }
            };
            *mode = if amount.is_none() {
                target
            } else {
                morph_body_mode(current, target, t)
            };
        }
        count = if amount.is_none() {
            target_count
        } else {
            next_count
        };
    });

    (modes, count)
}

pub fn body_mode_preview_for(
    k: &[f32; N],
    i: usize,
    body_b: bool,
    profile: Option<&BodyProfile>,
) -> BodyModePreview {
    if !body_b {
        if let Some(p) = profile {
            let m = if i < p.mode_count {
                p.modes[i]
            } else {
                return BodyModePreview {
                    ratio: 1.0,
                    gain: 0.0,
                    decay_weight: 0.0,
                };
            };
            let n = i as f32 + 1.;
            let fd = k[BODY_FREQ_DAMP].clamp(0., 1.);
            let tune = (4. * (k[231] - 0.5)).exp2();
            let freq_scale = (m.ratio * tune).max(0.1).powf(1.25);
            let damp_scale = n * (1. - fd) + freq_scale * fd;
            let decay_scale = (4. * (k[228] - 0.5)).exp2();
            let rt60 =
                (m.rt60 * decay_scale / (1. + k[229] * damp_scale * 0.65)).clamp(0.002, 20.0);
            let decay_weight = (rt60 / (rt60 + 0.5)).clamp(0.0, 1.0);
            let gain = m.gain * (m.ratio.max(0.5)).powf((k[232] - 0.5) * 0.8);
            return BodyModePreview {
                ratio: m.ratio,
                gain,
                decay_weight,
            };
        }
    }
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
    captured_key: u64,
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
    sympathy_exc: f32,
    bow_boost: f32,
    decay_boost: f32,
}
fn fill_body_modes(
    modes: &mut [Mode],
    material: f32,
    base: f32,
    k: &[f32; N],
    rate: f32,
    released: bool,
    decay_eff: f32,
) {
    if modes.is_empty() {
        return;
    }
    let stiffness = k[233];
    let fd = k[BODY_FREQ_DAMP].clamp(0., 1.);
    let rel_damp = k[BODY_REL_DAMP].clamp(0., 1.);
    let base_time = 0.03 + 16. * decay_eff.powi(2);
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
        let decay_eff = (k[228] + self.decay_boost).clamp(0., 1.);
        // Strike, bow, feedback, coupling and mix change excitation, not mode coefficients.
        let inputs = [
            hz,
            rate,
            k[225],
            decay_eff,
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
        if self.captured_key == 0
            && self.count_a == count_a
            && self.count_b == count_b
            && self.mode_inputs == inputs
        {
            return;
        }
        self.captured_key = 0;
        self.count_a = count_a;
        self.count_b = count_b;
        self.mode_inputs = inputs;
        let base_a = hz * (4. * (k[231] - 0.5)).exp2();
        let base_b = hz * (4. * (k[BODY_B_TUNE] - 0.5)).exp2();
        fill_body_modes(&mut self.modes[..count_a], k[225], base_a, k, rate, released, decay_eff);
        fill_body_modes(
            &mut self.modes[count_a..count_a + count_b],
            k[BODY_B_MATERIAL],
            base_b,
            k,
            rate,
            released,
            decay_eff,
        );
    }

    /// Inject an external strike/impact impulse into the physical resonator.
    #[inline]
    pub fn strike(&mut self, strength: f32) {
        if strength > 0. {
            self.restrike = self.restrike.max(strength.clamp(0., 1.));
        }
    }

    /// Inject bounded voice-coupled Sympathy excitation/decay and Sustainer bow boost.
    #[inline]
    pub fn set_voice_coupling(&mut self, sympathy_exc: f32, bow_boost: f32, decay_boost: f32) {
        self.sympathy_exc = if sympathy_exc.is_finite() {
            sympathy_exc.clamp(-0.6, 0.6)
        } else {
            0.
        };
        self.bow_boost = if bow_boost.is_finite() {
            bow_boost.clamp(0., 0.45)
        } else {
            0.
        };
        self.decay_boost = if decay_boost.is_finite() {
            decay_boost.clamp(0., 0.15)
        } else {
            0.
        };
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_modes_captured(
        &mut self,
        k: &[f32; N],
        hz: f32,
        rate: f32,
        eco: bool,
        released: bool,
        topology: BodyTopology,
        library: &crate::assets::Library,
        cue: usize,
        weights: &[f32; SLOTS.len()],
    ) {
        let mut key = 0xcbf29ce484222325u64;
        key = mix_u64(key, cue as u32);
        key = mix_u64(key, u32::from(eco));
        key = mix_u64(key, topology as u32);
        key = mix_u64(key, k[236].to_bits());
        for &w in weights {
            key = mix_u64(key, w.to_bits());
        }
        let ptr_mix = library.body_at(cue).map_or(0usize, |p| p as *const _ as usize);
        key = mix_u64(key, ptr_mix as u32);
        key = mix_u64(key, (ptr_mix >> 32) as u32);
        for i in 0..SLOTS.len() {
            if weights[i] > 0. {
                let p = library.body_at(FIRST + i).map_or(0usize, |p| p as *const _ as usize);
                key = mix_u64(key, p as u32);
                key = mix_u64(key, (p >> 32) as u32);
            }
        }
        let key = key.max(1);

        let rel_flag = if released { 1. } else { 0. };
        let topo_flag = topology as u8 as f32;
        let decay_eff = (k[228] + self.decay_boost).clamp(0., 1.);
        let inputs = [
            hz,
            rate,
            k[225],
            decay_eff,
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
        if self.captured_key == key && self.mode_inputs == inputs {
            return;
        }
        let total = if eco {
            (4 + pick(k[236], 29)).min(12)
        } else {
            4 + pick(k[236], 29)
        };
        let (budget_a, count_b) = topology.split_budget(total);
        let (morphed, morphed_count) = morph_body_modes(k, library, cue, weights);
        let count_a = budget_a.min(morphed_count.max(1));
        self.captured_key = key;
        self.count_a = count_a;
        self.count_b = count_b;
        self.mode_inputs = inputs;

        let base_a = hz * (4. * (k[231] - 0.5)).exp2();
        let stiffness = k[233];
        let b = 0.045 * stiffness * stiffness;
        let fd = k[BODY_FREQ_DAMP].clamp(0., 1.);
        let rel_damp = k[BODY_REL_DAMP].clamp(0., 1.);
        let decay_scale = (4. * (decay_eff - 0.5)).exp2();
        let tilt = (k[232] - 0.5) * 0.8;
        let mut sum_sq = 0f32;
        for (i, mode) in self.modes[..count_a].iter_mut().enumerate() {
            let n = i as f32 + 1.;
            let m = morphed[i];
            let ratio = m.ratio * (1. + b * (n - 1.).powi(2)).sqrt();
            let freq = base_a * ratio;
            let angle = TAU * (freq / rate).min(0.46);
            let freq_scale = (freq / 261.6256).max(0.1).powf(1.25);
            let damp_scale = n * (1. - fd) + freq_scale * fd;
            let mut time = m.rt60.max(0.002) * decay_scale / (1. + k[229] * damp_scale * 0.65);
            if released && rel_damp > 0.0001 {
                let rel_rate = 1. + 24. * rel_damp * rel_damp * (1. + 0.35 * (n - 1.).min(8.));
                time /= rel_rate;
            }
            let decay = (-6.91 / (time.max(0.002) * rate)).exp();
            let (s, c) = angle.sin_cos();
            mode.a = c * decay;
            mode.b = s * decay;
            mode.gain = if freq < rate * 0.45 {
                let g = m.gain * (m.ratio.max(0.5)).powf(tilt);
                sum_sq += g * g;
                g
            } else {
                0.
            };
        }
        let norm = 1.15 / sum_sq.sqrt().max(0.5);
        for mode in &mut self.modes[..count_a] {
            mode.gain *= norm;
        }
        if count_b > 0 {
            let base_b = hz * (4. * (k[BODY_B_TUNE] - 0.5)).exp2();
            fill_body_modes(
                &mut self.modes[count_a..count_a + count_b],
                k[BODY_B_MATERIAL],
                base_b,
                k,
                rate,
                released,
                decay_eff,
            );
        }
    }

    #[cfg(test)]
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
        self.tick_expressive_with_body(
            k,
            input,
            ext_exciter,
            hz,
            rate,
            dz,
            touch_mode,
            eco,
            released,
            topology,
            pressure,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tick_expressive_with_body(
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
        body_source: Option<(&crate::assets::Library, usize, &[f32; SLOTS.len()])>,
    ) -> f32 {
        if k[BODY] == 0. {
            return input;
        }
        if self.until == 0
            || released != self.was_released
            || self.mode_inputs[12] != topology as u8 as f32
        {
            self.was_released = released;
            if let Some((library, cue, weights)) = body_source {
                self.prepare_modes_captured(
                    k, hz, rate, eco, released, topology, library, cue, weights,
                );
            } else {
                self.prepare_modes(k, hz, rate, eco, released, topology);
            }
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
        let bow = (k[227] + self.bow_boost).clamp(0., 1.);
        let symp = self.sympathy_exc;
        self.sympathy_exc = 0.;
        self.bow_boost = 0.;
        self.decay_boost = 0.;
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
            + 0.18 * symp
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
fn capture_body_tracks_partials_and_rt60_decays() {
    let rate = 48000u32;
    let len = (rate * 2) as usize;
    let freqs = [220.0f32, 605.0, 1180.0, 1890.0, 2740.0];
    let amps = [1.0f32, 0.7, 0.5, 0.3, 0.15];
    let rt60s = [1.8f32, 1.2, 0.7, 0.4, 0.25];

    let pcm: Vec<[i16; 2]> = (0..len)
        .map(|i| {
            let t = i as f32 / rate as f32;
            let attack = (t / 0.002).min(1.0);
            let mut s = 0.0f32;
            for ((&f, &a), &rt60) in freqs.iter().zip(&amps).zip(&rt60s) {
                s += a * (-6.907755 * t / rt60).exp() * (TAU * f * t).sin();
            }
            let v = (attack * s * 0.32 * 32767.0).round().clamp(-32768.0, 32767.0) as i16;
            [v, v]
        })
        .collect();

    let profile = BodyProfile::from_pcm(&pcm, rate, "Test ping".into()).expect("profile");
    assert!(profile.valid());
    assert!(
        (profile.fundamental_hz - 220.0).abs() / 220.0 < 0.02,
        "expected ~220 Hz fundamental, got {}",
        profile.fundamental_hz
    );
    assert!(
        profile.mode_count >= 5,
        "expected >= 5 modes, got {}",
        profile.mode_count
    );

    for (idx, ((&f, &a), &rt60)) in freqs.iter().zip(&amps).zip(&rt60s).enumerate() {
        let expected_ratio = f / freqs[0];
        let matched = profile.modes[..profile.mode_count]
            .iter()
            .min_by(|m1, m2| {
                (m1.ratio - expected_ratio)
                    .abs()
                    .total_cmp(&(m2.ratio - expected_ratio).abs())
            })
            .expect("matched mode");
        assert!(
            (matched.ratio - expected_ratio).abs() / expected_ratio < 0.025,
            "mode {idx}: expected ratio {expected_ratio:.3}, got {:.3}",
            matched.ratio
        );
        assert!(
            (matched.gain - a).abs() < 0.2,
            "mode {idx}: expected gain {a:.3}, got {:.3}",
            matched.gain
        );
        assert!(
            (matched.rt60 - rt60).abs() / rt60 < 0.30,
            "mode {idx}: expected rt60 {rt60:.3}s, got {:.3}s",
            matched.rt60
        );
    }
}

#[test]
fn capture_body_rejects_silent_and_morphs_across_scenes() {
    let silent = vec![[0i16; 2]; 8192];
    assert!(BodyProfile::from_pcm(&silent, 48000, "Silent".into()).is_err());

    let mut lib = crate::assets::Library::default();
    let mut prof_a = BodyProfile {
        name: "Body A".into(),
        fundamental_hz: 220.0,
        mode_count: 2,
        modes: [BodyMode::default(); BODY_MODES],
    };
    prof_a.modes[0] = BodyMode {
        ratio: 1.0,
        gain: 1.0,
        rt60: 1.0,
    };
    prof_a.modes[1] = BodyMode {
        ratio: 2.0,
        gain: 0.4,
        rt60: 0.5,
    };

    let mut prof_b = BodyProfile {
        name: "Body B".into(),
        fundamental_hz: 220.0,
        mode_count: 2,
        modes: [BodyMode::default(); BODY_MODES],
    };
    prof_b.modes[0] = BodyMode {
        ratio: 1.0,
        gain: 0.6,
        rt60: 4.0,
    };
    prof_b.modes[1] = BodyMode {
        ratio: 4.0,
        gain: 1.0,
        rt60: 2.0,
    };

    lib.body = Some(std::sync::Arc::new(prof_a));
    lib.store(0, &crate::modulation::Design::default());
    std::sync::Arc::make_mut(lib.snapshots[0].as_mut().unwrap()).body =
        Some(std::sync::Arc::new(prof_b));

    let k = Patch::default().knobs;
    let mut weights = [0.0f32; SLOTS.len()];
    weights[0] = 0.5;
    let (morphed, count) = morph_body_modes(&k, &lib, 0, &weights);
    assert_eq!(count, 2);
    // Log-midpoint of 2.0 and 4.0 is sqrt(8) ~= 2.828.
    assert!((morphed[1].ratio - 8.0f32.sqrt()).abs() < 0.02);
    // Linear midpoint of 0.4 and 1.0 is 0.7.
    assert!((morphed[1].gain - 0.7).abs() < 0.02);
    // Log-midpoint of 0.5 and 2.0 is 1.0.
    assert!((morphed[1].rt60 - 1.0).abs() < 0.02);

    // Verify resonator renders finite output while morphing across Slide/Orbit weights
    // in both Single and Coupled Dual (Parallel/Serial) topologies.
    let mut body = Body::default();
    let mut mk = k;
    mk[BODY] = 1.0;
    mk[226] = 0.6;
    mk[228] = 0.5;
    mk[229] = 0.0;
    mk[236] = 1.0;
    mk[BODY_COUPLING] = 0.6;
    let mut energy = 0.0f32;
    for i in 0..8000 {
        weights[0] = (i as f32 / 8000.0).clamp(0.0, 1.0);
        let topo = if i < 4000 {
            BodyTopology::Single
        } else {
            BodyTopology::Parallel
        };
        let y = body.tick_expressive_with_body(
            &mk,
            0.0,
            0.0,
            220.0,
            48000.0,
            0.0,
            false,
            false,
            false,
            topo,
            0.5,
            Some((&lib, 0, &weights)),
        );
        assert!(y.is_finite());
        energy += y.abs();
    }
    assert!(energy > 10.0, "expected audible morphed body output, got {energy}");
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
fn capture_body_generate_examples() {
    use rustfft::{num_complex::Complex32, FftPlanner};

    let out_dir = std::env::temp_dir().join("tableau-examples/capture-body");
    std::fs::create_dir_all(&out_dir).expect("create output dir");

    let rate = 48000u32;
    let sr = rate as f32;

    // Synthesize a 2s resonant glass/chime object ping with distinct inharmonic modes & RT60s.
    let src_len = (rate * 2) as usize;
    let freqs = [261.63f32, 718.0, 1342.0, 2110.0, 2985.0, 4120.0, 5490.0];
    let amps = [1.0f32, 0.72, 0.58, 0.36, 0.24, 0.14, 0.08];
    let rt60s = [1.9f32, 1.35, 0.92, 0.58, 0.36, 0.22, 0.14];
    let mut seed = 0x1234_5678u32;
    let source_pcm: Vec<[i16; 2]> = (0..src_len)
        .map(|i| {
            let t = i as f32 / sr;
            let attack = (t / 0.0015).min(1.0);
            let click = (2.0 * random(&mut seed) - 1.0) * 0.25 * (-t * 400.0).exp();
            let mut l = click;
            let mut r = click;
            for (idx, ((&f, &a), &rt60)) in freqs.iter().zip(&amps).zip(&rt60s).enumerate() {
                let env = a * (-6.907755 * t / rt60).exp();
                let spread = if idx % 2 == 0 { 0.999 } else { 1.001 };
                l += env * (TAU * f * t).sin();
                r += env * (TAU * f * spread * t).sin();
            }
            let norm = 0.26;
            [
                (attack * l * norm * 32767.0).round().clamp(-32768.0, 32767.0) as i16,
                (attack * r * norm * 32767.0).round().clamp(-32768.0, 32767.0) as i16,
            ]
        })
        .collect();

    let profile =
        BodyProfile::from_pcm(&source_pcm, rate, "Glass ping".into()).expect("capture profile");

    let mut lib = crate::assets::Library::default();
    lib.body = Some(std::sync::Arc::new(profile.clone()));

    let write_wav = |name: &str, samples: &[[i16; 2]]| {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(out_dir.join(name), spec).expect("wav writer");
        for &[l, r] in samples {
            w.write_sample(l).unwrap();
            w.write_sample(r).unwrap();
        }
        w.finalize().unwrap();
    };

    let render_sequence = |captured: bool| -> Vec<[i16; 2]> {
        // 4 struck notes (C3, G3, C4, E4; 0.8s each) + 1 bowed sustained note (A3; 1.5s)
        let notes: &[(f32, usize, f32)] = &[
            (130.81, (sr * 0.8) as usize, 0.0),
            (196.00, (sr * 0.8) as usize, 0.0),
            (261.63, (sr * 0.8) as usize, 0.0),
            (329.63, (sr * 0.8) as usize, 0.0),
            (220.00, (sr * 1.5) as usize, 0.55),
        ];
        let total = notes.iter().map(|&(_, n, _)| n).sum();
        let mut out = Vec::with_capacity(total);
        let weights = [0.0f32; SLOTS.len()];
        let mut k = Patch::default().knobs;
        k[BODY] = 1.0;
        k[225] = 1.0 / 6.0; // Glass material for stock comparison
        k[228] = 0.5;
        k[229] = 0.08;
        k[BODY_FREQ_DAMP] = 0.35;
        k[231] = 0.5;
        k[232] = 0.5;
        k[233] = 0.0;
        k[235] = 0.5;
        k[236] = 1.0;
        k[BODY_REL_DAMP] = 0.3;

        for (note_idx, &(hz, frames, bow)) in notes.iter().enumerate() {
            k[226] = if bow > 0.0 { 0.25 } else { 0.72 };
            k[227] = bow;
            let mut body_l = Body::default();
            let mut body_r = Body::default();
            body_r.seed = 0x9e37_79b9 ^ (note_idx as u32);
            let rel_at = (frames as f32 * 0.82) as usize;
            for i in 0..frames {
                let released = i >= rel_at;
                let src = captured.then_some((&lib, 0, &weights));
                let l = body_l.tick_expressive_with_body(
                    &k,
                    0.0,
                    0.0,
                    hz,
                    sr,
                    0.0,
                    false,
                    false,
                    released,
                    BodyTopology::Single,
                    0.0,
                    src,
                );
                let r = body_r.tick_expressive_with_body(
                    &k,
                    0.0,
                    0.0,
                    hz * 1.0012,
                    sr,
                    0.0,
                    false,
                    false,
                    released,
                    BodyTopology::Single,
                    0.0,
                    src,
                );
                out.push([
                    (l * 0.75 * 32767.0).round().clamp(-32768.0, 32767.0) as i16,
                    (r * 0.75 * 32767.0).round().clamp(-32768.0, 32767.0) as i16,
                ]);
            }
        }
        out
    };

    let before_pcm = render_sequence(false);
    let after_pcm = render_sequence(true);

    write_wav("source.wav", &source_pcm);
    write_wav("before.wav", &before_pcm);
    write_wav("after.wav", &after_pcm);

    let stats = |pcm: &[[i16; 2]]| -> (f32, f32) {
        let mut peak = 0.0f32;
        let mut sum_sq = 0.0f64;
        for &[l, r] in pcm {
            let fl = l as f32 / 32768.0;
            let fr = r as f32 / 32768.0;
            peak = peak.max(fl.abs()).max(fr.abs());
            sum_sq += (fl * fl + fr * fr) as f64;
        }
        let rms = (sum_sq / (pcm.len() * 2) as f64).sqrt() as f32;
        (
            20.0 * peak.max(1e-7).log10(),
            20.0 * rms.max(1e-7).log10(),
        )
    };

    // Compare FFT log-magnitude spectrum on the C4 note (note index 2).
    let c4_offset = (sr * 1.6) as usize;
    let fft_len = 8192;
    let fft = FftPlanner::new().plan_fft_forward(fft_len);
    let spec_vec = |pcm: &[[i16; 2]], offset: usize| -> Vec<f32> {
        let mut buf: Vec<Complex32> = (0..fft_len)
            .map(|i| {
                let [l, r] = pcm.get(offset + i).copied().unwrap_or([0, 0]);
                let w = 0.5 * (1.0 - (TAU * i as f32 / fft_len as f32).cos());
                Complex32::new(((l as f32 + r as f32) / 65536.0) * w, 0.0)
            })
            .collect();
        fft.process(&mut buf);
        let max_m = buf[1..fft_len / 2]
            .iter()
            .fold(1e-7f32, |a, c| a.max(c.norm()));
        buf[1..fft_len / 2]
            .iter()
            .map(|c| (20.0 * (c.norm() / max_m).max(1e-4).log10() + 80.0).max(0.0))
            .collect()
    };
    let cosine = |a: &[f32], b: &[f32]| -> f32 {
        let mut dot = 0.0f64;
        let mut na = 0.0f64;
        let mut nb = 0.0f64;
        for (&x, &y) in a.iter().zip(b) {
            dot += (x * y) as f64;
            na += (x * x) as f64;
            nb += (y * y) as f64;
        }
        (dot / (na.sqrt() * nb.sqrt()).max(1e-12)) as f32
    };
    let s_src = spec_vec(&source_pcm, 0);
    let s_bef = spec_vec(&before_pcm, c4_offset);
    let s_aft = spec_vec(&after_pcm, c4_offset);

    let (src_pk, src_rms) = stats(&source_pcm);
    let (bef_pk, bef_rms) = stats(&before_pcm);
    let (aft_pk, aft_rms) = stats(&after_pcm);

    println!(
        "CAPTURE_BODY_METRICS: modes={} f0={:.2}Hz src=({:.2}dBpk/{:.2}dBrms) before=({:.2}dBpk/{:.2}dBrms cos={:.4}) after=({:.2}dBpk/{:.2}dBrms cos={:.4})",
        profile.mode_count,
        profile.fundamental_hz,
        src_pk,
        src_rms,
        bef_pk,
        bef_rms,
        cosine(&s_src, &s_bef),
        aft_pk,
        aft_rms,
        cosine(&s_src, &s_aft),
    );
    for (i, m) in profile.modes[..profile.mode_count].iter().enumerate() {
        println!(
            "  mode[{i}]: ratio={:.4} ({:.1}Hz) gain={:.3} rt60={:.3}s",
            m.ratio,
            m.ratio * profile.fundamental_hz,
            m.gain,
            m.rt60
        );
    }
}

#[test]
#[ignore]
fn coupled_res_render_examples() {
    let dir = std::env::temp_dir().join("tableau-examples/coupled-res");
    std::fs::create_dir_all(&dir).expect("create example dir");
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
        mask: u64,
    ) {
        let mut evaluated = 0u8;
        for (j, g) in settings.design.gestures.iter().enumerate() {
            let src_id = EXPRESSION_SOURCES[j];
            if mask & (1u64 << src_id) == 0 {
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
        mask: u64,
    ) {
        for (j, g) in settings.design.generators.iter().enumerate() {
            if g.mode == 0 || (mask & (1u64 << (11 + j)) == 0) {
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

#[cfg(test)]
mod orbit_loop_tests {
    use super::*;

    #[test]
    fn orbit_auto_closes_when_endpoint_returns_near_start() {
        let mut pad = Pad::default();
        let mut closed_loop = Vec::new();
        for i in 0..=24 {
            let t = i as f32 * 0.1;
            let a = (i as f32 / 24.) * std::f32::consts::TAU * 0.96;
            closed_loop.push((t, [0.5 + 0.3 * a.cos(), 0.5 + 0.3 * a.sin()]));
        }
        pad.record_timed_stroke(&closed_loop);
        assert!(pad.closed, "near-closed recorded stroke should auto-close");
        let close_frac = pad.close_time_fraction();
        assert!(
            close_frac > 0. && close_frac < 0.12,
            "proportional closing fraction should stay modest, got {close_frac}"
        );

        let open_line = vec![(0.0, [0.1, 0.2]), (0.5, [0.5, 0.5]), (1.0, [0.9, 0.8])];
        pad.record_timed_stroke(&open_line);
        assert!(!pad.closed, "open stroke should stay open");
    }

    #[test]
    fn orbit_tiny_chord_bend_never_spikes() {
        let b = clamp_bend([0.5, 0.5], [0.501, 0.5], [0.25, 0.25]);
        assert!(
            b[0].hypot(b[1]) <= 0.001,
            "tiny chord bend must stay proportional to chord, got {b:?}"
        );
    }
}
