//! Leaf-spring melody courses and four plucked chord groups.
//! The spring is outside the piano hammer. Contact force enters `step_external`.

use crate::scale::{self, MELODY_COUNT, MELODY_HIGH, MELODY_LOW};
use pleasant_dsp::struck_string::{CourseSpec, LiveCourse};

const MASS: f64 = 0.0018;
const SPRING_K: f64 = 52.;
const SPRING_D: f64 = 0.018;
const PARK: f64 = -0.008;

struct Spring {
    x: f64,
    v: f64,
    surface: [f64; 2],
    moving: bool,
    was_contact: bool,
    hits: u32,
}

impl Default for Spring {
    fn default() -> Self {
        Self {
            x: PARK,
            v: 0.,
            surface: [0., 0.],
            moving: false,
            was_contact: false,
            hits: 0,
        }
    }
}

impl Spring {
    fn strike(&mut self, velocity: f64) {
        self.x = -0.0032;
        self.v = 0.55 + 2.0 * velocity.clamp(0., 1.);
        self.moving = true;
        self.was_contact = false;
        self.hits = 0;
    }

    fn forces(x: f64, surface: [f64; 2], contact_k: f64, contact_lin: f64) -> [f64; 2] {
        let mut force = [0.; 2];
        for i in 0..2 {
            let compression = (x - surface[i]).max(0.);
            force[i] = 0.5 * (contact_k * compression * compression + contact_lin * compression);
        }
        force
    }

    fn kick(&mut self, contact: f64, held: bool, pressure: f64, knob: f64, dt: f64) {
        let target = if held {
            hold_target(pressure, knob)
        } else {
            PARK
        };
        let spring = SPRING_K * (target - self.x) - SPRING_D * self.v;
        self.v += dt * (spring - contact) / MASS;
        self.x += dt * self.v;
        if !self.x.is_finite() || !self.v.is_finite() {
            self.x = PARK;
            self.v = 0.;
        }
        self.v = self.v.clamp(-6., 6.);
        self.x = self.x.clamp(-0.02, 0.003);
        let on = contact > 1e-3;
        if on && !self.was_contact {
            self.hits = self.hits.saturating_add(1);
        }
        self.was_contact = on;
        self.moving = held || self.x > -0.0065 || self.v.abs() > 0.04;
    }
}

fn hold_target(pressure: f64, knob: f64) -> f64 {
    let press = pressure.clamp(0., 1.);
    let knob = knob.clamp(0., 1.);
    let clearance = 0.0024 - press * (0.00155 + 0.0007 * knob);
    -clearance.max(0.0002)
}

struct Voice {
    channel: u8,
    voice: Option<i32>,
    held: bool,
    pressure: f64,
    tuning: f64,
    brightness: f64,
    expression: f64,
    ratio: f64,
    fraction: f64,
    nominal: f64,
    contact_k: f64,
    contact_lin: f64,
}

impl Voice {
    fn from_spec(spec: &CourseSpec) -> Self {
        Self {
            channel: 0,
            voice: None,
            held: false,
            pressure: 0.5,
            tuning: 0.,
            brightness: 0.5,
            expression: 1.,
            ratio: 1.,
            fraction: spec.strike_fraction,
            nominal: spec.strike_fraction,
            contact_k: spec.contact_k,
            contact_lin: spec.contact_linear,
        }
    }
}

struct Mode {
    x: f64,
    v: f64,
    omega2: f64,
    damp: f64,
    gain: f64,
    pan: f64,
}

impl Mode {
    fn new(hz: f64, damp: f64, gain: f64, pan: f64) -> Self {
        let omega = std::f64::consts::TAU * hz;
        Self {
            x: 0.,
            v: 0.,
            omega2: omega * omega,
            damp,
            gain,
            pan,
        }
    }

    fn tick(&mut self, force: f64, dt: f64) -> f64 {
        let acc = force * self.gain - self.omega2 * self.x - self.damp * self.v;
        self.v += acc * dt;
        self.x += self.v * dt;
        if !self.x.is_finite() || !self.v.is_finite() {
            self.x = 0.;
            self.v = 0.;
        }
        self.x
    }
}

pub struct Engine {
    melody: Vec<LiveCourse>,
    springs: Vec<Spring>,
    voices: Vec<Voice>,
    chords: Vec<LiveCourse>,
    modes: [Mode; 4],
    raw_bend: [f32; 16],
    bend_range: f64,
    spring_knob: f64,
    strike_knob: f64,
    level: f64,
    gain: f64,
    dt: f64,
    contact_dt: f64,
    audition: Option<u8>,
    last_note: u8,
    last_x: f32,
    bridge: f64,
}

impl Engine {
    pub fn new(host_rate: f64) -> Self {
        let steps = scale::contact_steps(host_rate);
        let contact_rate = host_rate * steps as f64;
        let melody_specs: Vec<_> = (MELODY_LOW..=MELODY_HIGH).map(scale::melody).collect();
        let voices = melody_specs.iter().map(Voice::from_spec).collect();
        let melody = melody_specs
            .iter()
            .cloned()
            .map(|spec| LiveCourse::at_rates(spec, contact_rate, steps))
            .collect();
        let chords = scale::CHORD_NOTES
            .into_iter()
            .flatten()
            .map(|note| LiveCourse::at_rates(scale::chord_string(note), contact_rate, steps))
            .collect();
        Self {
            melody,
            springs: (0..MELODY_COUNT).map(|_| Spring::default()).collect(),
            voices,
            chords,
            modes: [
                Mode::new(185., 70., 800., -0.35),
                Mode::new(410., 120., 420., 0.4),
                Mode::new(760., 180., 240., -0.2),
                Mode::new(1380., 240., 120., 0.25),
            ],
            raw_bend: [0.5; 16],
            bend_range: 2.,
            spring_knob: 0.5,
            strike_knob: 0.5,
            level: 0.75,
            gain: 0.75,
            dt: 1. / host_rate,
            contact_dt: 1. / contact_rate,
            audition: None,
            last_note: MELODY_LOW,
            last_x: PARK as f32,
            bridge: 0.,
        }
    }

    pub fn set_controls(&mut self, level: f64, spring: f64, strike: f64, bend_range: f64) {
        self.level = level.clamp(0., 1.);
        self.spring_knob = spring.clamp(0., 1.);
        self.strike_knob = strike.clamp(0., 1.);
        self.bend_range = bend_range.clamp(0., 12.);
    }

    pub fn note_on(&mut self, channel: u8, note: u8, velocity: f32, voice: Option<i32>) {
        if velocity <= 0. {
            self.note_off(channel, note, voice);
            return;
        }
        let Some(i) = scale::melody_index(note) else {
            return;
        };
        let key = &mut self.voices[i];
        key.channel = channel.min(15);
        key.voice = voice;
        key.held = true;
        key.pressure = 0.5;
        key.tuning = 0.;
        key.brightness = 0.5;
        key.expression = 1.;
        self.melody[i].lift_damper();
        self.springs[i].strike(f64::from(velocity));
        self.last_note = note;
    }

    pub fn note_off(&mut self, channel: u8, note: u8, voice: Option<i32>) {
        let Some(i) = self.match_voice(channel, note, voice) else {
            return;
        };
        self.voices[i].held = false;
        if self.audition != Some(note) {
            self.melody[i].release();
        }
    }

    pub fn channel_pressure(&mut self, channel: u8, pressure: f32) {
        let pressure = f64::from(pressure.clamp(0., 1.));
        for voice in &mut self.voices {
            if voice.held && voice.channel == channel {
                voice.pressure = pressure;
            }
        }
    }

    pub fn poly_pressure(&mut self, channel: u8, note: u8, voice: Option<i32>, pressure: f32) {
        if let Some(i) = self.match_voice(channel, note, voice) {
            self.voices[i].pressure = f64::from(pressure.clamp(0., 1.));
        }
    }

    pub fn poly_tuning(&mut self, channel: u8, note: u8, voice: Option<i32>, semitones: f32) {
        if let Some(i) = self.match_voice(channel, note, voice) {
            self.voices[i].tuning = f64::from(semitones);
        }
    }

    pub fn poly_brightness(&mut self, channel: u8, note: u8, voice: Option<i32>, amount: f32) {
        if let Some(i) = self.match_voice(channel, note, voice) {
            self.voices[i].brightness = f64::from(amount.clamp(0., 1.));
        }
    }

    pub fn poly_expression(&mut self, channel: u8, note: u8, voice: Option<i32>, amount: f32) {
        if let Some(i) = self.match_voice(channel, note, voice) {
            self.voices[i].expression = f64::from(amount.clamp(0., 1.));
        }
    }

    pub fn bend(&mut self, channel: u8, value: f32) {
        if channel < 16 {
            self.raw_bend[channel as usize] = value.clamp(0., 1.);
        }
    }

    pub fn bend_reset(&mut self) {
        self.raw_bend = [0.5; 16];
    }

    /// Pointer audition. Releasing it does not cut a note that MIDI still holds.
    pub fn audition(&mut self, note: Option<u8>, velocity: f32) {
        if let Some(prev) = self.audition.take() {
            if let Some(i) = scale::melody_index(prev) {
                if !self.voices[i].held {
                    self.melody[i].release();
                }
            }
        }
        let note = note.filter(|n| scale::melody_index(*n).is_some());
        self.audition = note;
        if let Some(note) = note {
            let i = scale::melody_index(note).unwrap();
            if !self.voices[i].held {
                self.voices[i].pressure = 0.5;
                self.voices[i].brightness = 0.5;
                self.voices[i].expression = 1.;
                self.melody[i].lift_damper();
                self.springs[i].strike(f64::from(velocity));
            }
            self.last_note = note;
        }
    }

    pub fn sustain(&mut self, down: bool) {
        for course in &mut self.melody {
            course.sustain(down);
        }
    }

    pub fn strum(&mut self, group: usize) {
        if group >= 4 {
            return;
        }
        for course in &mut self.chords[group * 3..group * 3 + 3] {
            course.strike_speed(0.7);
        }
    }

    pub fn release_all(&mut self) {
        for (i, (course, voice)) in self.melody.iter_mut().zip(&mut self.voices).enumerate() {
            voice.held = false;
            if self.audition != Some(MELODY_LOW + i as u8) {
                course.release();
            }
        }
    }

    pub fn choke_note(&mut self, note: u8) {
        let Some(i) = scale::melody_index(note) else {
            return;
        };
        self.voices[i].held = false;
        if self.audition == Some(note) {
            self.audition = None;
        }
        self.springs[i] = Spring::default();
        self.melody[i].clear();
    }

    pub fn choke_all(&mut self) {
        for course in &mut self.melody {
            course.clear();
        }
        for course in &mut self.chords {
            course.clear();
        }
        for spring in &mut self.springs {
            *spring = Spring::default();
        }
        for voice in &mut self.voices {
            voice.held = false;
        }
        for mode in &mut self.modes {
            mode.x = 0.;
            mode.v = 0.;
        }
        self.audition = None;
        self.bridge = 0.;
    }

    pub fn reset(&mut self) {
        self.choke_all();
        self.raw_bend = [0.5; 16];
        self.gain = self.level;
        for voice in &mut self.voices {
            voice.pressure = 0.5;
            voice.tuning = 0.;
            voice.brightness = 0.5;
            voice.expression = 1.;
            voice.ratio = 1.;
            voice.voice = None;
        }
    }

    pub fn pressed(&self) -> u128 {
        let mut mask = 0u128;
        for (i, voice) in self.voices.iter().enumerate() {
            if voice.held {
                mask |= 1u128 << (usize::from(MELODY_LOW) + i);
            }
        }
        if let Some(note) = self.audition {
            mask |= 1u128 << note;
        }
        mask
    }

    pub fn hammer(&self) -> (u8, f32) {
        (self.last_note, self.last_x)
    }

    pub fn sounding(&self) -> bool {
        self.audition.is_some()
            || self.springs.iter().any(|spring| spring.moving)
            || self.melody.iter().any(|course| !course.quiet(1e-5))
            || self.chords.iter().any(|course| !course.quiet(1e-5))
            || self
                .modes
                .iter()
                .any(|mode| mode.x.abs() + mode.v.abs() > 1e-4)
    }

    pub fn sample(&mut self) -> [f32; 2] {
        let mut force = 0.;
        for i in 0..MELODY_COUNT {
            let active = self.driving(i) || self.springs[i].moving;
            if !active && self.melody[i].quiet(1e-7) {
                continue;
            }
            force += self.tick_melody(i);
        }
        for course in &mut self.chords {
            if course.quiet(1e-7) {
                continue;
            }
            force += course.host_sample();
        }
        let follow = 1. - (-std::f64::consts::TAU * 35. * self.dt).exp();
        let low = self.bridge + follow * (force - self.bridge);
        self.bridge = low;
        let direct = (force - low) * 0.035;
        let mut left = direct;
        let mut right = direct;
        for mode in &mut self.modes {
            let x = mode.tick(force, self.dt);
            left += x * (0.75 - 0.25 * mode.pan);
            right += x * (0.75 + 0.25 * mode.pan);
        }
        let target = self.level;
        self.gain += (target - self.gain) * 0.01;
        let shape = |x: f64| (x * self.gain).tanh() as f32;
        [shape(left), shape(right)]
    }

    fn tick_melody(&mut self, i: usize) -> f64 {
        self.apply_voice(i);
        let held = self.driving(i);
        if !held && !self.springs[i].moving {
            return self.melody[i].host_sample();
        }
        let steps = self.melody[i].contact_steps();
        let dt = self.contact_dt;
        let knob = self.spring_knob;
        let pressure = self.voices[i].pressure;
        let scale = 0.4 + 0.6 * self.voices[i].expression.clamp(0., 1.);
        let contact_k = self.voices[i].contact_k * scale;
        let contact_lin = self.voices[i].contact_lin * scale;
        let mut readout = 0.;
        for _ in 0..steps {
            let surface = self.springs[i].surface;
            let x = self.springs[i].x;
            let force = Spring::forces(x, surface, contact_k, contact_lin);
            self.springs[i].kick(force[0] + force[1], held, pressure, knob, dt);
            let (sample, surface) = self.melody[i].step_external(force);
            self.springs[i].surface = surface;
            readout = sample;
        }
        self.last_note = MELODY_LOW + i as u8;
        self.last_x = self.springs[i].x as f32;
        readout
    }

    fn driving(&self, i: usize) -> bool {
        self.voices[i].held || self.audition == Some(MELODY_LOW + i as u8)
    }

    fn apply_voice(&mut self, i: usize) {
        let semis = self.semitones(i);
        let ratio = 2f64.powf(semis / 12.).clamp(0.25, 4.);
        if (ratio - self.voices[i].ratio).abs() > 1e-5 {
            self.melody[i].set_pitch_ratio(ratio);
            self.voices[i].ratio = ratio;
        }
        let fraction = self.strike_fraction(i);
        if (fraction - self.voices[i].fraction).abs() > 1e-5 {
            self.melody[i].set_strike_fraction(fraction);
            self.voices[i].fraction = fraction;
        }
    }

    fn semitones(&self, i: usize) -> f64 {
        let voice = &self.voices[i];
        let channel = usize::from(voice.channel);
        let member = if voice.channel == 0 {
            0.
        } else {
            bend_semitones(self.raw_bend[channel], self.bend_range)
        };
        let manager = bend_semitones(self.raw_bend[0], self.bend_range);
        (manager + member + voice.tuning).clamp(-self.bend_range, self.bend_range)
    }

    fn strike_fraction(&self, i: usize) -> f64 {
        let voice = &self.voices[i];
        let center = voice.nominal + (self.strike_knob - 0.5) * 0.08;
        let offset = (voice.brightness - 0.5) * 0.24;
        (center + offset).clamp(0.04, 0.46)
    }

    fn match_voice(&self, channel: u8, note: u8, voice: Option<i32>) -> Option<usize> {
        let i = scale::melody_index(note)?;
        let key = &self.voices[i];
        if let Some(id) = voice {
            return (key.voice == Some(id)).then_some(i);
        }
        (key.channel == channel).then_some(i)
    }
}

fn bend_semitones(raw: f32, range: f64) -> f64 {
    (f64::from(raw) - 0.5) * 2. * range
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(engine: &mut Engine, seconds: f64) -> Vec<[f32; 2]> {
        let n = (seconds * (1. / engine.dt)) as usize;
        (0..n).map(|_| engine.sample()).collect()
    }

    fn rms(audio: &[[f32; 2]]) -> f64 {
        if audio.is_empty() {
            return 0.;
        }
        let sum: f64 = audio
            .iter()
            .map(|frame| f64::from(frame[0]) * f64::from(frame[0]))
            .sum();
        (sum / audio.len() as f64).sqrt()
    }

    fn bursts(audio: &[f32]) -> usize {
        let mut count = 0;
        let mut hot = false;
        let mut env = 0.;
        for sample in audio {
            env = env * 0.995 + sample.abs() as f64;
            let on = env > 0.02;
            if on && !hot {
                count += 1;
            }
            hot = on;
        }
        count
    }

    #[test]
    fn held_note_bounces_and_pressure_shortens_the_gap() {
        let mut light = Engine::new(48_000.);
        light.note_on(1, 67, 0.8, Some(3));
        light.poly_pressure(1, 67, Some(3), 0.12);
        let light_audio = render(&mut light, 0.45);
        let mut firm = Engine::new(48_000.);
        firm.note_on(1, 67, 0.8, Some(3));
        firm.poly_pressure(1, 67, Some(3), 0.95);
        let firm_audio = render(&mut firm, 0.45);
        assert!(light.springs[7].hits >= 2, "hits {}", light.springs[7].hits);
        assert!(
            firm.springs[7].hits > light.springs[7].hits,
            "firm {} light {}",
            firm.springs[7].hits,
            light.springs[7].hits
        );
        assert!(light_audio
            .iter()
            .all(|f| f[0].is_finite() && f[1].is_finite()));
        let peak = firm_audio.iter().map(|f| f[0].abs()).fold(0f32, f32::max);
        assert!(peak > 1e-4, "peak {peak} hits {}", firm.springs[7].hits);
    }

    #[test]
    fn release_damps_below_a_held_note() {
        let mut held = Engine::new(48_000.);
        held.note_on(0, 64, 0.7, None);
        let _ = render(&mut held, 0.55);
        let held_tail = render(&mut held, 0.2);
        let mut released = Engine::new(48_000.);
        released.note_on(0, 64, 0.7, None);
        let _ = render(&mut released, 0.2);
        released.note_off(0, 64, None);
        let _ = render(&mut released, 0.25);
        let released_tail = render(&mut released, 0.2);
        assert!(
            rms(&released_tail) < rms(&held_tail) * 0.45,
            "released {} held {}",
            rms(&released_tail),
            rms(&held_tail)
        );
    }

    #[test]
    fn tuning_raises_the_fundamental_and_brightness_changes_the_edge() {
        let mut plain = Engine::new(48_000.);
        plain.note_on(2, 69, 0.75, Some(1));
        let plain_audio = render(&mut plain, 0.5);
        let mut bent = Engine::new(48_000.);
        bent.set_controls(0.75, 0.5, 0.5, 12.);
        bent.note_on(2, 69, 0.75, Some(1));
        bent.poly_tuning(2, 69, Some(1), 1.);
        let bent_audio = render(&mut bent, 0.5);
        let hz = |audio: &[[f32; 2]]| dominant_hz(&audio[4000..], 48_000., 440.);
        let plain_hz = hz(&plain_audio);
        let bent_hz = hz(&bent_audio);
        let ratio = bent_hz / plain_hz;
        assert!(
            (ratio - 2f64.powf(1. / 12.)).abs() < 0.03,
            "ratio {ratio} plain {plain_hz} bent {bent_hz}"
        );
        let mut dark = Engine::new(48_000.);
        dark.note_on(2, 69, 0.75, Some(1));
        dark.poly_brightness(2, 69, Some(1), 0.);
        let dark_audio = render(&mut dark, 0.2);
        let mut bright = Engine::new(48_000.);
        bright.note_on(2, 69, 0.75, Some(1));
        bright.poly_brightness(2, 69, Some(1), 1.);
        let bright_audio = render(&mut bright, 0.2);
        let edge = |audio: &[[f32; 2]]| {
            audio
                .windows(2)
                .map(|w| (w[1][0] - w[0][0]).abs() as f64)
                .sum::<f64>()
                / audio
                    .iter()
                    .map(|f| f[0].abs() as f64)
                    .sum::<f64>()
                    .max(1e-9)
        };
        assert!(
            edge(&bright_audio) > edge(&dark_audio) * 1.04,
            "bright {} dark {}",
            edge(&bright_audio),
            edge(&dark_audio)
        );
    }

    #[test]
    fn channel_bend_and_pressure_follow_mpe_voices() {
        let mut engine = Engine::new(48_000.);
        engine.set_controls(0.75, 0.5, 0.5, 2.);
        engine.note_on(0, 60, 0.5, None);
        engine.note_on(3, 72, 0.5, Some(9));
        engine.bend(3, 0.75);
        engine.channel_pressure(3, 0.2);
        assert!(engine.semitones(0).abs() < 1e-6);
        assert!((engine.semitones(12) - 1.).abs() < 1e-6);
        assert!((engine.voices[12].pressure - 0.2).abs() < 1e-6);
        assert!((engine.voices[0].pressure - 0.5).abs() < 1e-6);
        engine.bend(0, 1.);
        assert!((engine.semitones(0) - 2.).abs() < 1e-6);
        assert!((engine.semitones(12) - 2.).abs() < 1e-6);
        engine.poly_pressure(3, 72, Some(8), 0.9);
        assert!((engine.voices[12].pressure - 0.2).abs() < 1e-6);
        engine.poly_tuning(3, 72, Some(9), 1.);
        assert!((engine.semitones(12) - 2.).abs() < 1e-6);
    }

    #[test]
    fn chord_pluck_is_finite_and_does_not_reiterate() {
        let mut engine = Engine::new(48_000.);
        engine.strum(0);
        let audio = render(&mut engine, 0.4);
        assert!(audio.iter().all(|f| f[0].is_finite() && f[1].is_finite()));
        assert!(audio.iter().any(|f| f[0].abs() > 1e-4));
        assert_eq!(engine.springs.iter().map(|s| s.hits).sum::<u32>(), 0);
        let mono: Vec<f32> = audio.iter().map(|f| f[0]).collect();
        assert!(bursts(&mono) <= 2, "bursts {}", bursts(&mono));
        let peak_at = audio
            .iter()
            .enumerate()
            .max_by(|a, b| a.1[0].abs().total_cmp(&b.1[0].abs()))
            .map(|(i, _)| i)
            .unwrap_or(0);
        assert!(peak_at < 4_800, "peak sample {peak_at}");
    }

    fn dominant_hz(audio: &[[f32; 2]], rate: f64, hint: f64) -> f64 {
        let corr = |lag: usize| {
            let mut sum = 0.;
            let mut i = 0;
            while i + lag < audio.len() {
                sum += f64::from(audio[i][0]) * f64::from(audio[i + lag][0]);
                i += 2;
            }
            sum
        };
        let min = (rate / (hint * 1.2)) as usize;
        let max = (rate / (hint * 0.85)) as usize;
        let mut best = min;
        let mut best_c = f64::MIN;
        for lag in min..=max {
            let c = corr(lag);
            if c > best_c {
                best_c = c;
                best = lag;
            }
        }
        let (y0, y1, y2) = (corr(best - 1), best_c, corr(best + 1));
        let denom = y0 - 2. * y1 + y2;
        let shift = if denom.abs() > 1e-9 {
            (0.5 * (y0 - y2) / denom).clamp(-0.5, 0.5)
        } else {
            0.
        };
        rate / (best as f64 + shift)
    }
}
