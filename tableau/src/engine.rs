use crate::{
    modulation::Settings,
    morph::*,
    patch::*,
    performance::{Expression, Held, Key, Mode, Performance, Setup, Takeover},
    voice::{Channel, Voice, BOTH},
    waves::{self, Tables},
};
use pleasant_dsp::instrument::Decimator;

pub const POLYPHONY: usize = 16;
pub const LATENCY: usize = 12;
pub const AUDITION: u8 = 16;
pub(crate) const OVERSAMPLE: usize = 2;
pub const CONTROL: usize = 8;

impl Default for Frame {
    fn default() -> Self {
        Self {
            orbit: 0.,
            effects: Default::default(),
            knobs: [0.; N],
            depth: [[0.; N]; SOURCES.len()],
            weights: Weights::default(),
            dots: Default::default(),
            modulating: false,
            shared: Sources::default(),
            timing: Default::default(),
            shared_timing: Default::default(),
            extra_phases: Default::default(),
            phase: [0.; 2],
            values: [0.; N],
            lfo: [0.; 2],
            sources: Sources::default(),
            peak: [0.; 2],
            channel_voices: [[0; 2]; 16],
            voices: 0,
            cards: 0,
            moving: false,
            sample_position: [0.; 3],
            note: 60.,
            rate: 48000.,
            input_peaks: [[0.; 2]; 2],
            has_main_input: false,
            has_aux_input: false,
            input_midi: [60.; 2],
            input_pitch_conf: [0.; 2],
        }
    }
}
#[derive(Clone, Copy)]
pub struct Frame {
    pub timing: crate::timing::State,
    pub shared_timing: crate::timing::State,
    pub orbit: f32,
    pub effects: crate::effects::Display,
    pub knobs: [f32; N],
    pub depth: [[f32; N]; SOURCES.len()],
    pub weights: Weights,
    pub dots: [Weights; POLYPHONY],
    pub modulating: bool,
    pub shared: Sources,
    pub extra_phases: [[f32; 6]; 2],
    pub phase: [f32; 2],
    pub values: [f32; N],
    pub lfo: [f32; 2],
    pub sources: [f32; SOURCES.len()],
    pub peak: [f32; 2],
    pub channel_voices: [[u8; 2]; 16],
    pub voices: usize,
    pub cards: u16,
    pub moving: bool,
    pub sample_position: [f32; 3],
    pub note: f32,
    pub rate: f32,
    pub input_peaks: [[f32; 2]; 2],
    pub has_main_input: bool,
    pub has_aux_input: bool,
    pub input_midi: [f32; 2],
    pub input_pitch_conf: [f32; 2],
}

impl Frame {
    pub fn clear(&mut self) {
        self.timing = Default::default();
        self.shared_timing = Default::default();
        self.orbit = 0.;
        self.effects = Default::default();
        self.knobs.fill(0.);
        for row in &mut self.depth {
            row.fill(0.);
        }
        self.weights = Weights::default();
        self.dots = Default::default();
        self.modulating = false;
        self.shared = Sources::default();
        self.extra_phases = Default::default();
        self.phase = [0.; 2];
        self.values.fill(0.);
        self.lfo = [0.; 2];
        self.sources = Sources::default();
        self.peak = [0.; 2];
        self.channel_voices = [[0; 2]; 16];
        self.voices = 0;
        self.cards = 0;
        self.moving = false;
        self.sample_position = [0.; 3];
        self.note = 60.;
        self.rate = 48000.;
        self.input_peaks = [[0.; 2]; 2];
        self.has_main_input = false;
        self.has_aux_input = false;
        self.input_midi = [60.; 2];
        self.input_pitch_conf = [0.; 2];
    }
}

#[derive(Default)]
struct Fade {
    current: Patch,
    target: Patch,
    remaining: usize,
    changing_rows: [bool; SOURCES.len()],
}

fn copy_patch(dst: &mut Patch, src: &Patch) {
    dst.knobs.copy_from_slice(&src.knobs);
    for (d, s) in dst.depth.iter_mut().zip(&src.depth) {
        d.copy_from_slice(s);
    }
}

impl Fade {
    fn set(&mut self, patch: &Patch, duration: Option<usize>) {
        if let Some(samples) = duration {
            if self.target != *patch {
                self.remaining = samples;
                self.changing_rows =
                    std::array::from_fn(|s| self.current.depth[s] != patch.depth[s]);
            }
        } else {
            copy_patch(&mut self.current, patch);
            self.remaining = 0;
        }
        copy_patch(&mut self.target, patch);
    }
    fn advance(&mut self) {
        if self.remaining != 0 {
            if self.remaining <= CONTROL {
                copy_patch(&mut self.current, &self.target);
            } else {
                let t = CONTROL as f32 / self.remaining as f32;
                let blend = |a: &mut [f32; N], b: &[f32; N]| {
                    for (v, x) in a.iter_mut().zip(b) {
                        *v += t * (*x - *v);
                    }
                };
                blend(&mut self.current.knobs, &self.target.knobs);
                for (s, &changing) in self.changing_rows.iter().enumerate() {
                    if changing {
                        blend(&mut self.current.depth[s], &self.target.depth[s]);
                    }
                }
            }
            self.remaining = self.remaining.saturating_sub(CONTROL);
        }
    }
}

pub struct Engine {
    pub cc_values: [Option<f32>; 128],
    rate: f32,
    tables: &'static Tables,
    decimator: Decimator<2>,
    effects: crate::effects::Rack,
    memory: Vec<[crate::filters::Memory; 2]>,
    voices: Box<[Voice]>,
    channels: [Channel; 17],
    performance: Performance,
    keys: Held,
    age: u64,
    phase_clock: f32,
    clock: usize,
    cue: Option<usize>,
    cue_files: [f32; 8],
    cue_fade: usize,
    manual_mix: Box<Fade>,
    cue_only: Box<Fade>,
    scratch_live: Box<Patch>,
    scratch_raw: Box<Patch>,
    scratch_mixed: Box<Patch>,
    scratch_tmp: Box<Patch>,
    tail: usize,
    peak: [f32; 2],
    fall: f32,
    mixer: Mixer,
    sound_routes: SoundRoutes,
    shared: Box<Shared>,
    pub preview: Option<Preview>,
    pub settings: Settings,
    pub input: crate::input::InputBus,
    audio_gate_voice: bool,
    stereo: bool,
    right: Box<[Voice]>,
    right_shared: Box<Shared>,
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        let _ = crate::studio::sin_turns(0.0);
        Self {
            rate,
            cc_values: [None; 128],
            tables: waves::tables(),
            effects: crate::effects::Rack::new(rate),
            decimator: Decimator::new(OVERSAMPLE, rate as f64, LATENCY),
            memory: (0..POLYPHONY).map(|_| Default::default()).collect(),
            voices: vec![Voice::default(); POLYPHONY].into_boxed_slice(),
            channels: Default::default(),
            performance: Setup::default().performance(),
            keys: Held::default(),
            age: 0,
            phase_clock: 0.,
            clock: 0,
            cue: None,
            cue_files: [0.; 8],
            cue_fade: 0,
            manual_mix: Box::default(),
            cue_only: Box::default(),
            scratch_live: Box::default(),
            scratch_raw: Box::default(),
            scratch_mixed: Box::default(),
            scratch_tmp: Box::default(),
            tail: 0,
            peak: [0.; 2],
            fall: (-9. / rate).exp(),
            mixer: Mixer::default(),
            sound_routes: SoundRoutes::default(),
            shared: Box::default(),
            preview: None,
            settings: Settings::default(),
            input: crate::input::InputBus::new(rate),
            audio_gate_voice: false,
            stereo: false,
            right: vec![Voice::default(); POLYPHONY].into_boxed_slice(),
            right_shared: Box::default(),
        }
    }

    pub fn set_io_caps(&mut self, has_main: bool, has_aux: bool) {
        self.input.has_main = has_main;
        self.input.has_aux = has_aux;
    }

    pub fn reset(&mut self) {
        self.decimator.reset();
        self.effects.reset();
        self.input.reset();
        self.audio_gate_voice = false;
        self.voices.fill(Voice::default());
        self.stereo = false;
        self.right.fill(Voice::default());
        self.cc_values.fill(None);
        self.channels.fill(Channel::default());
        self.keys = Held::default();
        self.cue = None;
        self.shared.clear();
        self.right_shared.clear();
        self.mixer.clear();
        self.preview = None;
        self.clock = 0;
        self.phase_clock = 0.;
        self.age = 0;
        self.manual_mix.remaining = 0;
        self.cue_only.remaining = 0;
        self.tail = 0;
        self.peak = [0.; 2];
    }

    fn update_stereo(&mut self, live: &Patch) {
        self.update_stereo_flag(live.knobs[188] > 0. || live.knobs[195] > 0.);
    }
    fn update_stereo_flag(&mut self, patch_stereo: bool) {
        let stereo = patch_stereo
            || self.settings.design.lfos.iter().any(|l| l.stereo != 0)
            || self.settings.design.input.buses.iter().any(|b| b.stereo_env);
        if stereo && !self.stereo {
            self.right.copy_from_slice(&self.voices);
            *self.right_shared = *self.shared;
        } else if !stereo && self.stereo {
            for (voice, right) in self.voices.iter_mut().zip(&self.right) {
                voice.rack.resume_right(&right.rack);
            }
        }
        self.stereo = stereo;
    }
    pub fn live_scratch_mut(&mut self) -> &mut Patch {
        &mut self.scratch_live
    }

    #[inline(never)]
    pub fn isolate(&mut self, bank: &Bank, slot: usize) {
        bank.overlay_into(slot, &bank.base, &mut self.scratch_raw);
        let patch_stereo = self.scratch_raw.knobs[188] > 0. || self.scratch_raw.knobs[195] > 0.;
        self.update_stereo_flag(patch_stereo);
        // No enabled scene targets, including the Orbit pad. Sound routes
        // and the underlying clocks keep running while the editor is soloed.
        self.mixer.clear();
        copy_patch(&mut self.scratch_mixed, &self.scratch_raw);
        self.apply_targets(FIRST + slot, 0.);
    }

    #[inline(never)]
    pub fn configure_live(
        &mut self,
        bank: &Bank,
        cue: usize,
        fade: f32,
        manual: Weights,
        routes: [Route; CONNECTIONS],
    ) {
        let patch_stereo = self.scratch_live.knobs[188] > 0. || self.scratch_live.knobs[195] > 0.;
        self.update_stereo_flag(patch_stereo);
        self.mixer.via = self.settings.design.scene_via;
        self.mixer.maps = self.settings.design.scene;
        self.mixer.update(bank, manual, routes);
        self.mixer.responses = self.settings.design.responses;
        let uses_pad = |p: &Patch| p.knobs[202] > 0. || p.depth.iter().any(|row| row[202] != 0.);
        if uses_pad(&self.scratch_live)
            || uses_pad(&bank.base)
            || bank.slots.iter().flatten().any(|s| {
                s.edits.knobs[202].is_some() || s.edits.depth.iter().any(|r| r[202].is_some())
            })
        {
            if !self.mixer.active {
                for (j, p) in self.mixer.destinations.iter_mut().enumerate() {
                    bank.overlay_into(j, &bank.base, p);
                }
            }
            self.mixer.active = true;
            self.mixer.poly = true;
        }
        // Track both ramps so starting or cancelling an audition mid-fade
        // preserves its progress even with automated manual knobs. The
        // pre-mixed ramp also supports simultaneous live automation.
        bank.resolve_into(
            &self.scratch_live,
            cue,
            [0.; STORED_SLOTS],
            &mut self.scratch_raw,
            &mut self.scratch_tmp,
        );
        if manual.iter().any(|&n| n > 0.) {
            bank.resolve_into(
                &self.scratch_live,
                cue,
                manual,
                &mut self.scratch_mixed,
                &mut self.scratch_tmp,
            );
        } else {
            copy_patch(&mut self.scratch_mixed, &self.scratch_raw);
        }
        self.apply_targets(cue, fade);
    }

    pub fn configure(
        &mut self,
        bank: &Bank,
        live: Patch,
        cue: usize,
        fade: f32,
        manual: Weights,
        routes: [Route; CONNECTIONS],
    ) {
        copy_patch(&mut self.scratch_live, &live);
        self.configure_live(bank, cue, fade, manual, routes);
    }

    #[cfg(test)]
    pub fn target(&mut self, patch: Patch, cue: usize, fade: f32) {
        copy_patch(&mut self.scratch_raw, &patch);
        copy_patch(&mut self.scratch_mixed, &patch);
        self.apply_targets(cue, fade);
    }

    fn apply_targets(&mut self, cue: usize, fade: f32) {
        let duration = self.cue.map(|prior| {
            let ms = if prior != cue { fade_ms(fade) } else { 8. };
            ((self.rate * ms * 0.001).round() as usize).max(1)
        });
        self.cue_only.set(&self.scratch_raw, duration);
        self.manual_mix.set(&self.scratch_mixed, duration);
        let fade = if self.mixer.active {
            &self.cue_only
        } else {
            &self.manual_mix
        };
        self.sound_routes
            .collect(&self.mixer, &fade.current, &fade.target);
        if self.cue != Some(cue) {
            self.cue_fade = duration.unwrap_or(0);
            if self.cue_fade <= 1 {
                self.cue_files = [0.; 8];
                self.cue_files[cue] = 1.;
            }
        }
        self.cue = Some(cue);
    }

    fn ramp(&self) -> &Fade {
        if self.mixer.active {
            &self.cue_only
        } else {
            &self.manual_mix
        }
    }

    pub fn select_structure(&mut self, lib: &crate::assets::Library) {
        self.settings.engines = lib.engines;
        if !lib.capture {
            return;
        }
        let mut chosen = self.cue.unwrap_or(LIVE);
        let weights = if self.mixer.active {
            self.voices
                .iter()
                .filter(|v| v.active)
                .max_by_key(|v| v.age)
                .map_or(self.mixer.manual, |v| v.weights)
        } else {
            self.mixer.manual
        };
        let mut high = 1. - weights.iter().sum::<f32>();
        for (j, w) in weights.into_iter().enumerate() {
            if w > high && self.mixer.enabled[j] {
                chosen = FIRST + j;
                high = w;
            }
        }
        if let Some(t) = lib.snapshot(chosen) {
            t.apply(&mut self.settings.design);
        }
    }
    pub fn set_performance(&mut self, p: Performance) {
        if self.performance.mode != p.mode {
            self.keys = Held::default();
            for v in self.voices.iter_mut().chain(&mut self.right) {
                v.active = false;
            }
        }
        if self.performance.zone != p.zone || self.performance.takeover != p.takeover {
            for v in self.voices.iter_mut().chain(&mut self.right) {
                v.member = None;
            }
        }
        self.performance = p;
        self.settings.amp_mode = p.amp_mode;
        self.settings.touch_persist = p.touch_persist;
    }
    pub fn pressure(&mut self, channel: u8, value: f32) {
        self.channels[channel as usize].pressure = value.clamp(0., 1.);
    }
    pub fn expression(&mut self, channel: u8, note: u8, id: Option<i32>, expr: Expression) {
        for v in self
            .voices
            .iter_mut()
            .chain(self.right.iter_mut().filter(|_| self.stereo))
        {
            if v.active
                && v.member.is_none()
                && v.channel == channel
                && v.note == note
                && (id.is_none() || v.id == id)
            {
                match expr {
                    Expression::Pressure(p) => v.pressure = Some(p.clamp(0., 1.)),
                    Expression::Slide(p) => v.slide = Some(p.clamp(0., 1.)),
                    Expression::Pitch(p) => v.tuning = p.clamp(-120., 120.),
                }
            }
        }
    }
    pub fn note_on(&mut self, channel: u8, note: u8, velocity: f32, id: Option<i32>) {
        let key = Key {
            channel,
            note,
            velocity: velocity.clamp(0., 1.),
            id,
        };
        if self.performance.mode != Mode::Poly {
            self.keys.push(key);
        }
        self.play(key);
    }
    fn play(&mut self, key: Key) {
        let Key {
            channel,
            note,
            velocity,
            id,
        } = key;
        // A reused member channel belongs to the incoming note. Preserve
        // each older note's last member values, including earlier snapshots.
        if self.performance.member(channel) && self.performance.takeover != Takeover::Follow {
            for v in self
                .voices
                .iter_mut()
                .chain(self.right.iter_mut().filter(|_| self.stereo))
            {
                if v.active && v.channel == channel {
                    v.member.get_or_insert(self.channels[channel as usize]);
                }
            }
        }
        let mono = self.performance.mode != Mode::Poly;
        let prior = self
            .voices
            .iter()
            .filter(|v| v.gated())
            .max_by_key(|v| v.age)
            .map(|v| v.played);
        let index = if mono {
            0
        } else {
            self.voices
                .iter()
                .enumerate()
                .position(|(i, v)| !v.active && !(self.stereo && self.right[i].active))
                .or_else(|| {
                    self.voices
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, v)| (v.held, v.age))
                        .map(|(i, _)| i)
                })
                .unwrap_or(0)
        };
        self.age = self.age.wrapping_add(1);
        if !self.voices.iter().any(Voice::gated) {
            self.shared.gate = false;
        }
        self.shared.velocity = velocity.clamp(0., 1.);
        self.shared.note = note;
        self.shared.seed = self.age as u32;
        if self.performance.mode == Mode::Legato && self.voices[index].gated() {
            for v in [&mut self.voices[index], &mut self.right[index]] {
                v.retarget(key, self.age, v.played);
            }
        } else {
            for m in &mut self.memory[index] {
                m.reset();
            }
            let v = &mut self.voices[index];
            *v = Voice::start(note, velocity, channel, id, self.age);
            v.card = index;
            v.free_phase = self.phase_clock;
            v.extra.sync_free(&self.shared.extra, &self.settings);
            if let Some(from) = prior {
                v.retarget(key, self.age, from);
            }
            for (j, lfo) in self.settings.design.lfos.iter().enumerate() {
                if lfo.mode == 1 {
                    v.lfo[j] = self.shared.phase[j];
                }
            }
            if self.stereo {
                self.right[index] = *v;
            }
        }
        if self.clock != 0 {
            if self.mixer.active {
                // A note between control ticks still starts with its own velocity and gate.
                let dt = if self.shared.gate {
                    0.
                } else {
                    (CONTROL - self.clock) as f32 / self.rate
                };
                self.prepare_shared(true, dt);
            }
            self.prepare_voice(index, (CONTROL - self.clock) * OVERSAMPLE);
            self.prepare_effects();
        }
    }

    pub fn note_off(&mut self, channel: u8, note: u8, id: Option<i32>, choke: bool) {
        if self.performance.mode != Mode::Poly {
            let was_current = self
                .keys
                .last()
                .is_some_and(|k| k.matches(channel, note, id));
            self.keys.remove(|k| k.matches(channel, note, id));
            if was_current {
                if let Some(next) = self.keys.last() {
                    self.play(next);
                    return;
                }
            }
        }
        let pedal = self.performance.channel(&self.channels, channel).pedal;
        for v in self
            .voices
            .iter_mut()
            .chain(self.right.iter_mut().filter(|_| self.stereo))
        {
            if v.active && v.channel == channel && v.note == note && (id.is_none() || v.id == id) {
                if self.performance.takeover == Takeover::OnRelease
                    && self.performance.member(channel)
                {
                    v.member.get_or_insert(self.channels[channel as usize]);
                }
                v.held = false;
                if choke {
                    v.active = false;
                } else if !pedal {
                    v.release();
                }
            }
        }
    }

    pub fn bend(&mut self, channel: u8, normalized: f32) {
        self.channels[channel as usize].bend = 4. * normalized - 2.;
    }

    pub fn cc(&mut self, channel: u8, cc: u8, value: f32) {
        if cc < 120 {
            self.cc_values[cc as usize] = Some(value.clamp(0., 1.));
        }
        let state = &mut self.channels[channel as usize];
        match cc {
            1 => {
                state.wheel = value;
                self.shared.wheel = value;
            }
            74 => {
                state.slide = value.clamp(0., 1.);
                return;
            }
            64 => state.pedal = value >= 0.5,
            121 => {
                *state = Channel::default();
                self.shared.wheel = 0.;
            }
            120 | 123 => (),
            _ => return,
        }
        let master = self.performance.zone.master() == Some(channel as usize);
        if matches!(cc, 120 | 123) {
            self.keys
                .remove(|k| k.channel == channel || (master && k.channel < 16));
        }
        for v in self
            .voices
            .iter_mut()
            .chain(self.right.iter_mut().filter(|_| self.stereo))
        {
            if !v.active || (v.channel != channel && !(master && v.channel < 16)) {
                continue;
            }
            if cc == 120 {
                v.active = false;
            }
            if cc == 123 {
                if self.performance.takeover == Takeover::OnRelease
                    && self.performance.member(v.channel)
                {
                    v.member.get_or_insert(self.channels[v.channel as usize]);
                }
                v.held = false;
            }
            if cc == 121 {
                v.member = None;
                v.pressure = None;
                v.slide = None;
                v.tuning = 0.;
            }
            if !self.performance.channel(&self.channels, v.channel).pedal && !v.held {
                v.release();
            }
        }
        if cc == 120 && !self.voices.iter().any(|v| v.active) {
            self.effects.reset();
            self.decimator.reset();
            self.tail = 0;
        }
    }

    pub fn audition(&mut self, key: Option<u8>, velocity: f32) {
        if self.performance.mode != Mode::Poly {
            let old = self.keys.last().filter(|k| k.channel == AUDITION);
            self.keys.remove(|k| k.channel == AUDITION);
            if let Some(note) = key {
                self.note_on(AUDITION, note, velocity, None);
            } else if let Some(k) = old {
                if let Some(next) = self.keys.last() {
                    self.play(next);
                } else {
                    self.note_off(AUDITION, k.note, None, false);
                }
            }
            return;
        }
        for v in self
            .voices
            .iter_mut()
            .chain(self.right.iter_mut().filter(|_| self.stereo))
        {
            if v.channel == AUDITION {
                v.held = false;
                v.release();
            }
        }
        if let Some(note) = key {
            self.note_on(AUDITION, note, velocity, None);
        }
    }

    pub fn held(&self) -> u128 {
        if self.performance.mode != Mode::Poly {
            return self.keys.bits();
        }
        self.voices
            .iter()
            .filter(|v| v.active && v.held)
            .fold(0, |bits, v| bits | 1u128 << v.note)
    }

    pub fn active(&self) -> bool {
        self.tail != 0
            || self.effects.active()
            || self.ramp().remaining != 0
            || self.voices.iter().any(|v| v.active)
            || self.stereo && self.right.iter().any(|v| v.active)
    }

    fn prepare(&mut self) {
        if self.cue_fade > 0 {
            let t = (CONTROL as f32 / self.cue_fade as f32).min(1.);
            for (id, w) in self.cue_files.iter_mut().enumerate() {
                *w += (if self.cue == Some(id) { 1. } else { 0. } - *w) * t;
            }
            self.cue_fade = self.cue_fade.saturating_sub(CONTROL);
        }
        self.manual_mix.advance();
        self.cue_only.advance();
        let gate = self.voices.iter().any(Voice::gated);
        self.prepare_shared(gate, CONTROL as f32 / self.rate);
        for i in 0..POLYPHONY {
            if self.voices[i].active || self.stereo && self.right[i].active {
                self.prepare_voice(i, CONTROL * OVERSAMPLE);
            }
        }
        // A single stereo insert chain follows the newest sounding voice,
        // including its scene weights. Shared sources take over during tails.
        self.prepare_effects();
    }

    fn prepare_effects(&mut self) {
        let k = self
            .voices
            .iter()
            .filter(|v| v.active)
            .max_by_key(|v| v.age)
            .map_or(&self.shared.drivers, |v| &v.values);

        self.effects.prepare(
            k,
            self.settings.design.order,
            &self.settings.design.input,
            self.settings.design.eco,
        );
    }

    fn update_input_usage(&mut self) {
        use crate::assets::Kind;
        use crate::input::{AuxSendSource, BodyExciteSource, InputUsage, ThruMode};
        let d = &self.settings.design.input;
        let mut usage = InputUsage::default();
        // Always analyze when thru/audio-gate uses envelope or pitch, or when
        // any audio modulator source is routed.
        let main_routed = self.ramp().current.depth[MAIN_MOD].iter().any(|&v| v != 0.)
            || self.mixer.routes.iter().enumerate().any(|(k, r)| {
                crate::morph::pair(k).0 == MAIN_MOD && r.active()
            });
        let aux_routed = self.ramp().current.depth[AUX_MOD].iter().any(|&v| v != 0.)
            || self.mixer.routes.iter().enumerate().any(|(k, r)| {
                crate::morph::pair(k).0 == AUX_MOD && r.active()
            });
        if main_routed || d.thru == ThruMode::AudioGate || d.thru == ThruMode::VoiceThru {
            usage.set(InputUsage::MAIN_ANL);
        }
        if aux_routed || (d.thru == ThruMode::AudioGate && d.gate_source != 0) {
            usage.set(InputUsage::AUX_ANL);
        }
        let k = &self.ramp().current.knobs;
        if k[AUDIO_EXT_MAIN] > 0.0001
            || matches!(d.aux_send, AuxSendSource::Main | AuxSendSource::Both)
            || d.body_excite == BodyExciteSource::Main
        {
            usage.set(InputUsage::MAIN_UP);
        }
        if k[AUDIO_EXT_AUX] > 0.0001
            || matches!(d.aux_send, AuxSendSource::Aux | AuxSendSource::Both)
            || d.body_excite == BodyExciteSource::Aux
        {
            usage.set(InputUsage::AUX_UP);
        }
        for (j, engine) in self.settings.engines.iter().enumerate() {
            match engine {
                Kind::LiveIn => usage.set(if j < 3 {
                    InputUsage::MAIN_UP | InputUsage::AUX_UP
                } else {
                    0
                }),
                Kind::LiveCloud => {
                    usage.set(InputUsage::MAIN_RING | InputUsage::AUX_RING);
                }
                _ => (),
            }
        }
        self.input.usage = usage;
    }

    fn prepare_shared(&mut self, gate: bool, dt: f32) {
        let mut expression = [0.; 2];
        if let Some(v) = self
            .voices
            .iter()
            .filter(|v| v.active)
            .max_by_key(|v| v.age)
        {
            let ch = self
                .performance
                .voice_channel(&self.channels, v.channel, v.member);
            expression = [
                v.pressure.unwrap_or(ch.pressure),
                v.slide.unwrap_or(ch.slide),
            ];
        }
        self.shared.sources[PRESSURE..=SLIDE].copy_from_slice(&expression);
        self.right_shared.sources[PRESSURE..=SLIDE].copy_from_slice(&expression);
        let current = if self.mixer.active {
            &self.cue_only.current
        } else {
            &self.manual_mix.current
        };
        if self.stereo {
            let r = &mut self.right_shared;
            r.velocity = self.shared.velocity;
            r.wheel = self.shared.wheel;
            r.note = self.shared.note;
            r.seed = self.shared.seed;
            r.gate = self.shared.gate;
            r.prepare(
                current,
                (&self.mixer, &self.sound_routes),
                gate,
                dt,
                &self.settings,
                true,
                self.input.mod_right,
            );
        }
        self.shared.prepare(
            current,
            (&self.mixer, &self.sound_routes),
            gate,
            dt,
            &self.settings,
            false,
            self.input.mod_left,
        );
    }

    #[inline(never)]
    fn prepare_voice(&mut self, i: usize, stride: usize) {
        let scratch_tmp = &mut *self.scratch_tmp;
        let prepare = |voice: &mut Voice, shared: &Shared, right: bool, tmp: &mut Patch| {
            if !voice.active {
                return;
            }
            let mut channel =
                self.performance
                    .voice_channel(&self.channels, voice.channel, voice.member);
            channel.bend += self.performance.offsets[voice.note as usize];
            let gated = voice.gated();
            let input_mod = if right {
                self.input.mod_right
            } else {
                self.input.mod_left
            };
            voice.sample_sources(channel, &self.settings, right, input_mod);
            let dt = stride as f32 / (self.rate * OVERSAMPLE as f32);
            let drivers = if voice.fresh() {
                &self.cue_only.current.knobs
            } else {
                &voice.values
            };
            voice
                .processor
                .process(drivers, &mut voice.sources, dt, right);
            let ctx = crate::formula::Context {
                key: voice.gesture.key_x,
                dz: voice.gesture.dz,
                gate: voice.gesture.gate,
                env: voice.gesture.energy,
            };
            voice
                .processor
                .generate_with(&self.settings, &mut voice.sources, ctx, dt, gated);
            voice
                .processor
                .evaluate_gestures(&self.settings, &mut voice.sources, ctx, dt);
            voice
                .timing
                .advance(&self.settings.design.timing, &voice.sources, dt);
            let feed = voice.timing.feed(&voice.sources);
            voice.weights = if self.mixer.poly {
                self.mixer
                    .mix_feeds(shared.timing.feed(&shared.sources), Some(feed))
            } else {
                shared.weights
            };
            let design = &self.settings.design;
            voice.cue = self.cue.unwrap_or(LIVE);
            if drivers[202] > 0. {
                voice.orbit = if drivers[201] > 0. {
                    design
                        .pad
                        .advance(voice.orbit, dt, drivers, self.settings.bpm)
                } else {
                    shared.orbit
                };
                design.pad.apply(
                    &mut voice.weights,
                    self.mixer.enabled,
                    drivers,
                    voice.orbit,
                    voice.note,
                );
            }
            // Mirror patch weight normalization, retaining cue tails while a note is held.
            let sum = voice.weights.iter().sum::<f32>();
            voice.files = self.cue_files.map(|w| w * (1. - sum).max(0.));
            for (i, w) in voice.weights.iter().enumerate() {
                voice.files[FIRST + i] += w / sum.max(1.);
            }
            let mut target = if let Some(Preview::Sound(s, k, amount)) = self.preview {
                if self.mixer.poly {
                    copy_patch(tmp, &self.cue_only.current);
                    self.sound_routes.mix_into(
                        tmp,
                        &self.mixer,
                        &self.cue_only.current,
                        voice.weights,
                    );
                } else {
                    copy_patch(tmp, &shared.sound);
                }
                tmp.preview_route(s, k, amount);
                design.modulate(tmp, feed)
            } else if self.mixer.poly {
                self.sound_routes.target(
                    &self.mixer,
                    &self.cue_only.current,
                    voice.weights,
                    feed,
                    design,
                )
            } else {
                self.sound_routes.apply_shared(&shared.sound, feed, design)
            };
            if target[AUDIO] > 0.0001 || target[AUDIO + 1] > 0.0001 {
                if self.mixer.poly {
                    copy_patch(tmp, &self.cue_only.current);
                    self.sound_routes.mix_into(
                        tmp,
                        &self.mixer,
                        &self.cue_only.current,
                        voice.weights,
                    );
                } else {
                    copy_patch(tmp, &shared.sound);
                }
                if let Some(Preview::Sound(s, k, amount)) = self.preview {
                    tmp.preview_route(s, k, amount);
                }
                voice.fast.prepare(
                    tmp,
                    feed,
                    &self.settings,
                    &mut target,
                    self.rate * OVERSAMPLE as f32,
                );
            } else {
                voice.fast.clear();
            }
            if design.eco {
                for j in 0..3 {
                    target[cross(j) + 3] = 0.;
                }
                target[236] = target[236].min(0.28);
                for j in 0..3 {
                    let i = grain(j) + 3;
                    target[i] = target[i].min(0.3);
                }
            }
            voice.prepare(
                target,
                channel,
                self.rate * OVERSAMPLE as f32,
                stride,
                &self.settings,
            );
        };
        prepare(&mut self.voices[i], &self.shared, false, scratch_tmp);
        if self.stereo {
            prepare(&mut self.right[i], &self.right_shared, true, scratch_tmp);
        }
    }

    #[cfg(test)]
    pub fn tick(&mut self) -> [f32; 2] {
        self.tick_with(&crate::assets::Library::default())
    }

    #[cfg(test)]
    pub fn tick_with(&mut self, library: &crate::assets::Library) -> [f32; 2] {
        let mut out = [[0.; 2]];
        self.render_chunk(library, &mut out);
        out[0]
    }

    #[cfg(test)]
    pub fn render(
        &mut self,
        library: &crate::assets::Library,
        span: std::ops::Range<usize>,
        mut write: impl FnMut(usize, [f32; 2]),
    ) {
        let zeros = [[0.; 2]; CONTROL];
        self.render_with_inputs(library, span, |_, _| ([0.; 2], [0.; 2]), |i, p| write(i, p));
        let _ = zeros;
    }

    #[cfg(test)]
    pub fn render_with_inputs(
        &mut self,
        library: &crate::assets::Library,
        span: std::ops::Range<usize>,
        mut read: impl FnMut(usize, usize) -> ([f32; 2], [f32; 2]),
        mut write: impl FnMut(usize, [f32; 2]),
    ) {
        let mut block = [[0.; 2]; CONTROL];
        let mut main_in = [[0.; 2]; CONTROL];
        let mut aux_in = [[0.; 2]; CONTROL];
        let mut start = span.start;
        while start < span.end {
            let n = (span.end - start).min(self.remaining());
            for offset in 0..n {
                let (m, a) = read(start + offset, offset);
                main_in[offset] = m;
                aux_in[offset] = a;
            }
            self.render_chunk_with_inputs(library, &main_in[..n], &aux_in[..n], &mut block[..n]);
            for (offset, &pair) in block[..n].iter().enumerate() {
                write(start + offset, pair);
            }
            start += n;
        }
    }

    pub fn remaining(&self) -> usize {
        CONTROL - self.clock
    }

    // Stay inside one event span and one control interval. Keep each voice's
    // oscillator and filter state hot, preserving the original summation order.
    #[cfg(test)]
    pub fn render_chunk(&mut self, library: &crate::assets::Library, out: &mut [[f32; 2]]) {
        let zeros = [[0.; 2]; CONTROL];
        let n = out.len();
        self.render_chunk_with_inputs(library, &zeros[..n], &zeros[..n], out);
    }

    pub fn render_chunk_with_inputs(
        &mut self,
        library: &crate::assets::Library,
        main_in: &[[f32; 2]],
        aux_in: &[[f32; 2]],
        out: &mut [[f32; 2]],
    ) {
        debug_assert!(!out.is_empty() && out.len() <= self.remaining());
        self.update_input_usage();
        let knobs_now = self.ramp().current.knobs;
        let in_design = self.settings.design.input;
        self.input
            .process_chunk(main_in, aux_in, &knobs_now, &in_design);
        // Handle voice-free VoiceThru / AudioGate virtual voice
        const AUDIO_VOICE_ID: Option<i32> = Some(-999);
        let want_virtual = match in_design.thru {
            crate::input::ThruMode::VoiceThru => true,
            crate::input::ThruMode::AudioGate => self.input.gate_open,
            _ => false,
        };
        if want_virtual && !self.audio_gate_voice {
            let src = usize::from(in_design.gate_source != 0);
            let note = if in_design.gate_pitch && self.input.analyzers[src].confidence > 0.5 {
                self.input.analyzers[src].detected_midi.round().clamp(12., 108.) as u8
            } else {
                60
            };
            self.note_on(AUDITION, note, 1.0, AUDIO_VOICE_ID);
            self.audio_gate_voice = true;
        } else if !want_virtual && self.audio_gate_voice {
            for v in self
                .voices
                .iter_mut()
                .chain(self.right.iter_mut().filter(|_| self.stereo))
            {
                if v.id == AUDIO_VOICE_ID && v.active {
                    v.held = false;
                    v.release();
                }
            }
            self.audio_gate_voice = false;
        } else if want_virtual && in_design.gate_pitch {
            let src = usize::from(in_design.gate_source != 0);
            if self.input.analyzers[src].confidence > 0.55 {
                let target_midi = self.input.analyzers[src].detected_midi;
                for v in self
                    .voices
                    .iter_mut()
                    .chain(self.right.iter_mut().filter(|_| self.stereo))
                {
                    if v.id == AUDIO_VOICE_ID && v.active {
                        v.tuning = (target_midi - v.note as f32).clamp(-48., 48.);
                    }
                }
            }
        }
        if self.clock == 0 {
            self.prepare();
        }
        for _ in 0..out.len() {
            self.phase_clock = (self.phase_clock + 440. / self.rate).fract();
        }
        self.clock = (self.clock + out.len()) % CONTROL;
        let mut buses = [[[0.; 2]; OVERSAMPLE]; CONTROL];
        let mut active = [false; CONTROL];
        // The channel copies have disjoint state. Render each specialization
        // in one pass to avoid bouncing between two oscillator loops.
        let block = &mut buses[..out.len()];
        if self.stereo {
            self.render_side::<0>(library, block, &mut active);
            self.render_side::<1>(library, block, &mut active);
        } else {
            self.render_side::<BOTH>(library, block, &mut active);
        }
        let rack_thru = in_design.thru == crate::input::ThruMode::RackThru
            || knobs_now[IN_THRU_LEVEL] > 0.0001;
        let thru_gain = if in_design.thru == crate::input::ThruMode::RackThru {
            knobs_now[IN_THRU_LEVEL].max(1.0)
        } else {
            knobs_now[IN_THRU_LEVEL]
        };
        for (i, pair) in out.iter_mut().enumerate() {
            if active[i] {
                self.tail = LATENCY * 2 + 1;
            }
            let m = self.input.main_1x[i];
            let a = self.input.aux_1x[i];
            let thru = if rack_thru {
                [m[0] * thru_gain, m[1] * thru_gain]
            } else {
                [0.; 2]
            };
            *pair = self.finish(buses[i], thru, m, a);
        }
    }
    fn render_side<const SIDE: usize>(
        &mut self,
        library: &crate::assets::Library,
        buses: &mut [[[f32; 2]; OVERSAMPLE]],
        active: &mut [bool; CONTROL],
    ) {
        let voices = if SIDE == 1 {
            &mut self.right
        } else {
            &mut self.voices
        };
        let input_slice = self.input.slice();
        let tables_vary = library.table_changes();
        for (v, memory) in voices.iter_mut().zip(&mut self.memory) {
            if !v.active {
                continue;
            }
            // Short spans at MIDI/automation boundaries use the sample loop.
            if SIDE != BOTH
                && v.render_channel::<SIDE>(
                    self.tables,
                    library,
                    buses.as_flattened_mut(),
                    &mut memory[SIDE],
                    tables_vary,
                )
            {
                active.fill(true);
                continue;
            }
            for (frame_idx, (bus, live)) in buses.iter_mut().zip(&mut *active).enumerate() {
                if !v.active {
                    break;
                }
                *live = true;
                for (sub_idx, sum) in bus.iter_mut().enumerate() {
                    if !v.active {
                        break;
                    }
                    let pair = v.tick::<SIDE>(
                        self.tables,
                        library,
                        &self.settings,
                        memory,
                        &input_slice,
                        frame_idx,
                        sub_idx,
                    );
                    if SIDE != 1 {
                        sum[0] += pair[0];
                    }
                    if SIDE != 0 {
                        sum[1] += pair[1];
                    }
                }
            }
        }
    }
    fn finish(
        &mut self,
        bus: [[f32; 2]; OVERSAMPLE],
        thru: [f32; 2],
        main_in: [f32; 2],
        aux_in: [f32; 2],
    ) -> [f32; 2] {
        let has_thru = thru[0].abs() > 1e-6 || thru[1].abs() > 1e-6;
        let dry = if self.tail == 0 && !has_thru {
            if !self.effects.active() && !self.effects.any_running() {
                self.peak = [0.; 2];
                return [0.; 2];
            }
            [0.; 2]
        } else {
            let synth = if self.tail == 0 {
                [0.; 2]
            } else {
                self.tail -= 1;
                for pair in bus {
                    // Linear up to the headroom knee, soft protection on dense chords.
                    self.decimator.push(pair.map(|s| {
                        let x = s * 0.48;
                        let excess = (x.abs() - 0.76).max(0.);
                        (x.clamp(-0.76, 0.76) + x.signum() * 0.22 * excess / (0.22 + excess)) as f64
                    }));
                }
                self.decimator.read::<2>().map(|x| x.clamp(-1., 1.) as f32)
            };
            [synth[0] + thru[0], synth[1] + thru[1]]
        };
        let out = self.effects.tick(dry, main_in, aux_in);
        for (p, y) in self.peak.iter_mut().zip(out) {
            *p = y.abs().max(*p * self.fall);
        }
        out
    }

    pub fn sample_position(&self) -> [f32; 3] {
        self.voices
            .iter()
            .filter(|v| v.active)
            .max_by_key(|v| v.age)
            .map_or([0.; 3], |v| {
                std::array::from_fn(|j| v.generators[j].position)
            })
    }
    #[inline(never)]
    pub fn write_frame(&self, frame: &mut Frame) {
        frame.clear();
        frame.effects = self.effects.display();
        frame.rate = self.rate;
        let ramp = self.ramp();
        frame.knobs.copy_from_slice(&ramp.current.knobs);
        for (dst, src) in frame.depth.iter_mut().zip(&ramp.current.depth) {
            dst.copy_from_slice(src);
        }
        frame.modulating = self.mixer.active;
        frame.shared = self.shared.sources;
        frame.shared_timing = self.shared.timing;
        frame.extra_phases = [self.shared.extra.phases; 2];
        frame.phase = self.shared.phase;
        frame.weights = self.shared.weights;
        frame.values.copy_from_slice(&ramp.current.knobs);
        frame.peak = self.peak;
        frame.moving = ramp.remaining > 0;
        frame.note = 60.;
        frame.input_peaks = self.input.peaks;
        frame.has_main_input = self.input.has_main;
        frame.has_aux_input = self.input.has_aux;
        frame.input_midi = [
            self.input.analyzers[0].detected_midi,
            self.input.analyzers[1].detected_midi,
        ];
        frame.input_pitch_conf = [
            self.input.analyzers[0].confidence,
            self.input.analyzers[1].confidence,
        ];
        let active = self.voices.iter().filter(|v| v.active);
        frame.voices = active.clone().count();
        if frame.voices == 0 && self.effects.active() {
            frame.values[FX..].copy_from_slice(&self.shared.drivers[FX..]);
            frame.knobs[FX..].copy_from_slice(&self.shared.sound.knobs[FX..]);
            frame.moving = true;
        }
        for (dot, voice) in frame.dots.iter_mut().zip(active.clone()) {
            if let Some(counts) = frame.channel_voices.get_mut(voice.channel as usize) {
                counts[usize::from(voice.member.is_some())] += 1;
            }
            frame.cards |= 1 << voice.card;
            *dot = voice.weights;
        }
        if let Some(last) = active.max_by_key(|v| v.age) {
            if self.mixer.active {
                frame.weights = last.weights;
                self.mixer.blend_into(
                    &self.cue_only.current,
                    last.weights,
                    &mut frame.knobs,
                    &mut frame.depth,
                );
                frame.moving = true;
            }
            frame.orbit = last.orbit;
            frame.note = last.effective;
            frame.values = last.values;
            frame.extra_phases[1] = last.extra.phases;
            frame.lfo = last.lfo;
            frame.sources = last.sources;
            frame.timing = last.timing;
        }
    }
    pub fn frame(&self) -> Frame {
        let mut frame = Frame::default();
        self.write_frame(&mut frame);
        frame
    }
}
