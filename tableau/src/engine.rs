use crate::{
    modulation::{ModCache, Settings},
    morph::*,
    patch::*,
    performance::{Expression, Held, Key, Mode, Performance, Setup, Takeover},
    voice::{Channel, PrepareInput, Voice, VoiceCache, BOTH},
    waves::{self, Tables},
};
use pleasant_dsp::instrument::Decimator;

pub const POLYPHONY: usize = 16;
pub const LATENCY: usize = 12;
pub const AUDITION: u8 = 16;
pub(crate) const OVERSAMPLE: usize = 2;
pub const CONTROL: usize = 8;
const AUDIO_VOICE_ID: Option<i32> = Some(-999);

// Mono sums across all playing voices, tapped before the four filter sends.
// The editor reads a snapshot through the same nonblocking channel as the meters.
pub const OSC_HISTORY: usize = 512;

#[derive(Clone, Copy)]
pub struct OscHistory {
    data: [[f32; 3]; OSC_HISTORY],
    next: usize,
}

impl Default for OscHistory {
    fn default() -> Self {
        Self { data: [[0.; 3]; OSC_HISTORY], next: 0 }
    }
}

impl OscHistory {
    pub fn sample(&self, i: usize, osc: usize) -> f32 {
        self.data[(self.next + i) % OSC_HISTORY][osc]
    }
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            orbit: 0.,
            orbit_xy: [0.5, 0.5],
            orbit_dots: [[0.5, 0.5]; POLYPHONY],
            wheels: [0.5, 0.],
            effects: Default::default(),
            knobs: [0.; N],
            depth: [[0.; N]; SOURCES.len()],
            weights: Weights::default(),
            dots: Default::default(),
            modulating: false,
            shared: [0.; SOURCES.len()],
            chord: Default::default(),
            timing: Default::default(),
            shared_timing: Default::default(),
            extra_phases: Default::default(),
            phase: [0.; 2],
            values: [0.; N],
            lfo: [0.; 2],
            sources: [0.; SOURCES.len()],
            peak: [0.; 2],
            osc_history: Default::default(),
            channel_voices: [[0; 2]; 16],
            voices: 0,
            cards: 0,
            moving: false,
            sample_position: [0.; 3],
            note: 60.,
            rate: 48000.,
            input_peaks: [[0.; 2]; 2],
            input_seconds: [0.; 2],
            input_recent: false,
            gate_open: false,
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
    pub orbit_xy: [f32; 2],
    pub orbit_dots: [[f32; 2]; POLYPHONY],
    pub wheels: [f32; 2],
    pub effects: crate::effects::Display,
    pub knobs: [f32; N],
    pub depth: [[f32; N]; SOURCES.len()],
    pub weights: Weights,
    pub dots: [Weights; POLYPHONY],
    pub modulating: bool,
    pub shared: Sources,
    pub chord: crate::chord::Bracket,
    pub extra_phases: [[f32; 6]; 2],
    pub phase: [f32; 2],
    pub values: [f32; N],
    pub lfo: [f32; 2],
    pub sources: [f32; SOURCES.len()],
    pub peak: [f32; 2],
    pub osc_history: OscHistory,
    pub channel_voices: [[u8; 2]; 16],
    pub voices: usize,
    pub cards: u16,
    pub moving: bool,
    pub sample_position: [f32; 3],
    pub note: f32,
    pub rate: f32,
    pub input_peaks: [[f32; 2]; 2],
    pub input_seconds: [f32; 2],
    pub input_recent: bool,
    pub gate_open: bool,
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
        self.orbit_xy = [0.5, 0.5];
        self.orbit_dots = [[0.5, 0.5]; POLYPHONY];
        self.wheels = [0.5, 0.];
        self.effects = Default::default();
        self.knobs.fill(0.);
        for row in &mut self.depth {
            row.fill(0.);
        }
        self.weights = Weights::default();
        self.dots = Default::default();
        self.modulating = false;
        self.shared = [0.; SOURCES.len()];
        self.chord = Default::default();
        self.extra_phases = Default::default();
        self.phase = [0.; 2];
        self.values.fill(0.);
        self.lfo = [0.; 2];
        self.sources = [0.; SOURCES.len()];
        self.peak = [0.; 2];
        self.osc_history = Default::default();
        self.channel_voices = [[0; 2]; 16];
        self.voices = 0;
        self.cards = 0;
        self.moving = false;
        self.sample_position = [0.; 3];
        self.note = 60.;
        self.rate = 48000.;
        self.input_peaks = [[0.; 2]; 2];
        self.input_seconds = [0.; 2];
        self.input_recent = false;
        self.gate_open = false;
        self.has_main_input = false;
        self.has_aux_input = false;
        self.input_midi = [60.; 2];
        self.input_pitch_conf = [0.; 2];
    }
}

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

impl Default for Fade {
    fn default() -> Self {
        Self {
            current: Patch::default(),
            target: Patch::default(),
            remaining: 0,
            changing_rows: [false; SOURCES.len()],
        }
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
    pre_eq: crate::effects::BusEq,
    effects: crate::effects::Rack,
    post_eq: crate::effects::BusEq,
    coupling: crate::effects::VoiceCoupling,
    memory: Vec<[crate::filters::Memory; 2]>,
    voices: Box<[Voice]>,
    voice_caches: Box<[VoiceCache]>,
    channels: [Channel; 17],
    performance: Performance,
    keys: Held,
    chord: crate::chord::Chord,
    pub prob_excite: crate::prob_excite::ProbExcite,
    age: u64,
    phase_clock: f32,
    clock: usize,
    cue: Option<usize>,
    cue_files: [f32; crate::patch::CUES],
    cue_fade: usize,
    fade_s: f32,
    manual_mix: Box<Fade>,
    cue_only: Box<Fade>,
    scratch_live: Box<Patch>,
    live_revision: Option<(u64, u64)>,
    scratch_raw: Box<Patch>,
    // The manual target is copied into its fade before voice previews run.
    scratch_mixed: Box<Patch>,
    note_mix: Box<SceneMix>,
    tail: usize,
    retiring: bool,
    peak: [f32; 2],
    osc_history: OscHistory,
    fall: f32,
    mixer: Mixer,
    sound_routes: SoundRoutes,
    mod_cache: Box<ModCache>,
    base_gen: u64,
    last_eco: bool,
    last_preview: Option<Preview>,
    active_targets: Box<[f32; N]>,
    shared: Box<Shared>,
    pub preview: Option<Preview>,
    orbit_manual: Option<[f32; 2]>,
    pub settings: Settings,
    pub input: crate::input::InputBus,
    input_prepared: bool,
    audio_gate_voice: bool,
    stereo: bool,
    right: Box<[Voice]>,
    right_caches: Box<[VoiceCache]>,
    right_shared: Box<Shared>,
}

impl Engine {
    pub fn new(rate: f32) -> Self {
        let _ = crate::studio::sin_turns(0.0);
        let _ = crate::modulation::keytrack_mult(60);
        Self {
            rate,
            cc_values: [None; 128],
            tables: waves::tables(),
            pre_eq: Default::default(),
            effects: crate::effects::Rack::new(rate),
            post_eq: Default::default(),
            coupling: Default::default(),
            decimator: Decimator::new(OVERSAMPLE, rate as f64, LATENCY),
            memory: (0..POLYPHONY).map(|_| Default::default()).collect(),
            voices: vec![Voice::default(); POLYPHONY].into_boxed_slice(),
            voice_caches: vec![VoiceCache::default(); POLYPHONY].into_boxed_slice(),
            channels: Default::default(),
            performance: Setup::default().performance(),
            keys: Held::default(),
            chord: Default::default(),
            prob_excite: Default::default(),
            age: 0,
            phase_clock: 0.,
            clock: 0,
            cue: None,
            cue_files: [0.; crate::patch::CUES],
            cue_fade: 0,
            fade_s: fade_ms(0.16) * 0.001,
            manual_mix: Box::default(),
            cue_only: Box::default(),
            scratch_live: Box::default(),
            live_revision: None,
            scratch_raw: Box::default(),
            scratch_mixed: Box::default(),
            note_mix: Box::default(),
            tail: 0,
            retiring: false,
            peak: [0.; 2],
            osc_history: Default::default(),
            fall: (-9. / rate).exp(),
            mixer: Mixer::default(),
            sound_routes: SoundRoutes::default(),
            mod_cache: Box::default(),
            base_gen: 1,
            last_eco: false,
            last_preview: None,
            active_targets: Box::new([0.; N]),
            shared: Box::default(),
            preview: None,
            orbit_manual: None,
            settings: Settings::default(),
            input: crate::input::InputBus::new(rate),
            input_prepared: false,
            audio_gate_voice: false,
            stereo: false,
            right: vec![Voice::default(); POLYPHONY].into_boxed_slice(),
            right_caches: vec![VoiceCache::default(); POLYPHONY].into_boxed_slice(),
            right_shared: Box::default(),
        }
    }

    pub fn set_orbit_manual(&mut self, xy: Option<[f32; 2]>) {
        self.orbit_manual = xy;
    }

    pub fn reset_orbit_phase(&mut self) {
        self.shared.orbit = 0.;
        self.right_shared.orbit = 0.;
        self.shared.orbit_glide.reset();
        self.right_shared.orbit_glide.reset();
        for v in self.voices.iter_mut().chain(&mut self.right) {
            v.orbit = 0.;
            v.orbit_glide.reset();
        }
    }

    pub fn set_io_caps(&mut self, has_main: bool, has_aux: bool) {
        self.input.has_main = has_main;
        self.input.has_aux = has_aux;
    }

    pub fn reset(&mut self) {
        self.decimator.reset();
        self.pre_eq.reset();
        self.effects.reset();
        self.post_eq.reset();
        self.coupling = Default::default();
        self.input.reset();
        self.input_prepared = false;
        self.audio_gate_voice = false;
        self.voices.fill(Voice::default());
        self.voice_caches.fill(VoiceCache::default());
        self.stereo = false;
        self.right.fill(Voice::default());
        self.right_caches.fill(VoiceCache::default());
        self.cc_values.fill(None);
        self.channels.fill(Channel::default());
        self.keys = Held::default();
        self.chord.reset();
        self.prob_excite.reset();
        self.cue = None;
        self.shared.clear();
        self.right_shared.clear();
        self.mixer.clear();
        self.base_gen = self.base_gen.wrapping_add(1);
        self.preview = None;
        self.clock = 0;
        self.phase_clock = 0.;
        self.age = 0;
        self.manual_mix.remaining = 0;
        self.cue_only.remaining = 0;
        self.tail = 0;
        self.retiring = false;
        self.osc_history = Default::default();
        self.peak = [0.; 2];
    }

    pub fn restart_patch(&mut self) {
        let channels = self.channels;
        let cc_values = self.cc_values;
        self.reset();
        self.channels = channels;
        self.cc_values = cc_values;
        self.shared.wheel = cc_values[1].unwrap_or(0.);
        self.right_shared.wheel = self.shared.wheel;
    }

    pub fn inherit_controllers(&mut self, previous: &Self) {
        self.channels = previous.channels;
        self.cc_values = previous.cc_values;
        self.shared.wheel = previous.shared.wheel;
        self.right_shared.wheel = previous.right_shared.wheel;
    }

    pub fn retire_patch(&mut self) {
        self.retiring = true;
        self.set_sc_listen(false);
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
            self.right_caches.copy_from_slice(&self.voice_caches);
            *self.right_shared = *self.shared;
        } else if !stereo && self.stereo {
            for (voice, right) in self.voices.iter_mut().zip(&self.right) {
                voice.rack.resume_right(&right.rack);
            }
        }
        self.stereo = stereo;
    }
    pub fn live_update(&mut self, revision: (u64, u64)) -> Option<&mut Patch> {
        if self.live_revision == Some(revision) {
            return None;
        }
        self.live_revision = Some(revision);
        Some(&mut self.scratch_live)
    }

    #[inline(never)]
    pub fn isolate(&mut self, bank: &Bank, slot: usize) {
        copy_patch(&mut self.scratch_raw, bank.scene(slot).unwrap());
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
        self.mixer.configure(
            bank,
            &self.scratch_live,
            self.settings.design.pad.active(&self.scratch_live) || self.orbit_manual.is_some(),
            manual,
            routes,
        );
        self.mixer.responses = self.settings.design.responses;
        // Track both ramps so starting or cancelling an audition mid-fade
        // preserves its progress even with automated manual knobs. The
        // pre-mixed ramp also supports simultaneous live automation.
        bank.resolve_into(
            &self.scratch_live,
            cue,
            [0.; SLOTS.len()],
            &mut self.scratch_raw,
        );
        if manual.iter().any(|&n| n > 0.) {
            bank.resolve_into(&self.scratch_live, cue, manual, &mut self.scratch_mixed);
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
        self.live_revision = None;
        copy_patch(&mut self.scratch_live, &live);
        self.configure_live(bank, cue, fade, manual, routes);
    }

    #[cfg(test)]
    pub fn target(&mut self, patch: Patch, cue: usize, fade: f32) {
        copy_patch(&mut self.scratch_raw, &patch);
        copy_patch(&mut self.scratch_mixed, &patch);
        self.apply_targets(cue, fade);
    }

    fn scene_mixes(&mut self) -> [&mut SceneMix; 3] {
        [&mut self.note_mix, &mut self.shared.mix, &mut self.right_shared.mix]
    }

    fn apply_targets(&mut self, cue: usize, fade: f32) {
        self.fade_s = fade_ms(fade) * 0.001;
        let same_cue = self.cue == Some(cue);
        let prev_xy = [
            self.cue_only.target.knobs[196],
            self.cue_only.target.knobs[197],
        ];
        let next_xy = [self.scratch_raw.knobs[196], self.scratch_raw.knobs[197]];
        let orbit_jump = if same_cue {
            (next_xy[0] - prev_xy[0]).hypot(next_xy[1] - prev_xy[1])
        } else {
            0.
        };
        let duration = self.cue.map(|prior| {
            let ms = if prior != cue { fade_ms(fade) } else { 8. };
            ((self.rate * ms * 0.001).round() as usize).max(1)
        });
        self.cue_only.set(&self.scratch_raw, duration);
        self.manual_mix.set(&self.scratch_mixed, duration);
        if orbit_jump > 0.06 && self.fade_s > 0.008 {
            // Snap the raw X/Y knobs so OrbitGlide owns the full Jump Speed interpolation.
            self.cue_only.current.knobs[196..198].copy_from_slice(&next_xy);
            self.manual_mix.current.knobs[196..198].copy_from_slice(&next_xy);
            let glide_s = self.fade_s * orbit_jump.clamp(0.15, 1.0);
            self.shared.orbit_glide.trigger(glide_s);
            self.right_shared.orbit_glide.trigger(glide_s);
            for v in self.voices.iter_mut().chain(&mut self.right) {
                if v.active {
                    v.orbit_glide.trigger(glide_s);
                }
            }
        }
        for mix in self.scene_mixes() {
            mix.invalidate();
        }
        let fade = if self.mixer.active {
            &self.cue_only
        } else {
            &self.manual_mix
        };
        self.sound_routes
            .collect(&self.mixer, &fade.current, &fade.target);
        self.mod_cache.invalidate_structural();
        self.base_gen = self.base_gen.wrapping_add(1);
        if self.cue != Some(cue) {
            self.cue_fade = duration.unwrap_or(0);
            if self.cue_fade <= 1 {
                self.cue_files = [0.; crate::patch::CUES];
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
        if lib.snapshots.iter().all(Option::is_none) {
            return;
        }
        let weights = if self.mixer.active {
            self.voices
                .iter()
                .filter(|v| v.active)
                .max_by_key(|v| v.age)
                .map_or(self.shared.weights, |v| v.weights)
        } else {
            self.mixer.manual
        };
        let chosen = dominant_cue(self.cue.unwrap_or(LIVE), weights);
        if let Some(t) = lib.snapshot(chosen) {
            t.apply(&mut self.settings.design);
            self.mod_cache.invalidate_structural();
        }
    }
    pub fn set_performance(&mut self, p: Performance) {
        let reselect = self.performance.priority != p.priority && p.mode != Mode::Poly;
        let previous = self.performance.priority;
        if self.performance.mode != p.mode {
            self.keys = Held::default();
            self.chord.reset();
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
        self.settings.glide_mode = p.glide_mode;
        self.settings.glide_curve = p.glide_curve;
        self.settings.amp_mode = p.amp_mode;
        self.settings.touch_persist = p.touch_persist;
        if reselect {
            self.resume_key(self.keys.selected(previous));
        }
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
        if channel != AUDITION || id != AUDIO_VOICE_ID {
            self.chord.press(key);
        }
        if self.performance.mode != Mode::Poly {
            self.keys.push(key);
            if self.keys.selected(self.performance.priority) != Some(key) {
                return;
            }
        }
        self.play(key);
    }
    // Switching priority or removing a held note must not retrigger an
    // unchanged winner. Return true only when another held key took over.
    fn resume_key(&mut self, previous: Option<Key>) -> bool {
        if let Some(next) = self.keys.selected(self.performance.priority) {
            if Some(next) != previous {
                self.play(next);
                return true;
            }
        }
        false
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
        self.chord.assign(key, index, self.age);
        if !self.voices.iter().any(Voice::gated) {
            self.shared.gate = false;
        }
        self.shared.velocity = velocity.clamp(0., 1.);
        self.shared.note = note;
        self.shared.seed = self.age as u32;
        // Snapshot before Mono replaces the voice. Stereo modulation can
        // leave the two sides at different points in their envelopes.
        let overlap = (mono && self.voices[index].gated()).then(|| {
            (
                self.voices[index].overlap_envelopes(&self.performance),
                self.stereo.then(|| self.right[index].overlap_envelopes(&self.performance)),
            )
        });
        if overlap.is_some() && self.performance.mode == Mode::Legato {
            for v in [&mut self.voices[index], &mut self.right[index]] {
                v.retarget(key, self.age, v.played);
            }
        } else {
            for m in &mut self.memory[index] {
                m.reset();
            }
            let v = &mut self.voices[index];
            *v = Voice::start(note, velocity, channel, id, self.age);
            self.voice_caches[index] = VoiceCache::default();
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
                self.right_caches[index] = VoiceCache::default();
            }
        }
        if let Some((left, right)) = overlap {
            self.voices[index].envelopes = left;
            if let Some(right) = right {
                self.right[index].envelopes = right;
            }
        }
        if self.clock != 0 {
            self.sync_mod_cache();
            if self.mixer.active {
                // A note between control ticks still starts with its own velocity and gate.
                let dt = if self.shared.gate {
                    0.
                } else {
                    (CONTROL - self.clock) as f32 / self.rate
                };
                self.prepare_shared(true, dt);
            }
            self.prepare_voice(
                index,
                (CONTROL - self.clock) * OVERSAMPLE,
                self.mod_cache.direct_routes,
                true,
            );
            self.prepare_effects();
        }
    }

    pub fn note_off(&mut self, channel: u8, note: u8, id: Option<i32>, choke: bool) {
        let pedal = self.performance.channel(&self.channels, channel).pedal;
        self.chord.lift(channel, note, id, pedal, choke);
        if self.performance.mode != Mode::Poly {
            let previous = self.keys.selected(self.performance.priority);
            self.keys.remove(|k| k.matches(channel, note, id));
            if self.resume_key(previous) {
                return;
            }
        }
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

    pub fn play_wheels(&mut self, [pitch, modulation]: [Option<f32>; 2]) {
        if let Some(n) = pitch {
            self.bend(AUDITION, n);
        }
        if let Some(n) = modulation {
            self.cc(AUDITION, 1, n);
        }
    }

    pub fn bend(&mut self, channel: u8, normalized: f32) {
        self.channels[channel as usize].bend = 4. * normalized - 2.;
    }

    pub fn cc(&mut self, channel: u8, cc: u8, value: f32) {
        if cc < 120 {
            self.cc_values[cc as usize] = Some(value.clamp(0., 1.));
        }
        if channel != AUDITION && matches!(cc, 1 | 121) {
            // A hardware CC1 movement takes over from the on-screen wheel.
            self.channels[AUDITION as usize].wheel = 0.;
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
        if matches!(cc, 64 | 120 | 121 | 123) {
            self.chord.controller(channel, master, cc, |ch| {
                self.performance.channel(&self.channels, ch).pedal
            });
        }
        if matches!(cc, 120 | 123) {
            let previous = self.keys.selected(self.performance.priority);
            self.keys
                .remove(|k| k.channel == channel || (master && k.channel < 16));
            self.resume_key(previous);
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
            self.pre_eq.reset();
            self.effects.reset();
            self.post_eq.reset();
            self.decimator.reset();
            self.tail = 0;
        }
    }

    pub fn audition(&mut self, key: Option<u8>, velocity: f32) {
        self.chord.controller(AUDITION, false, 123, |_| false);
        if self.performance.mode != Mode::Poly {
            let old = self.keys.selected(self.performance.priority);
            self.keys.remove(|k| k.channel == AUDITION);
            if let Some(note) = key {
                let pressed = Key {
                    channel: AUDITION,
                    note,
                    velocity: velocity.clamp(0., 1.),
                    id: None,
                };
                self.chord.press(pressed);
                self.keys.push(pressed);
            }
            if !self.resume_key(old) && key.is_none() {
                if let Some(k) = old.filter(|k| k.channel == AUDITION) {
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

    pub fn holds(&self, channel: u8, note: u8, id: Option<i32>) -> bool {
        self.chord.holds(channel, note, id)
            || self.keys.contains(channel, note, id)
            || self.voices.iter().any(|v| {
                v.gated() && v.held && v.channel == channel && v.note == note && (id.is_none() || id == v.id)
            })
    }

    pub fn set_sc_listen(&mut self, listen: bool) {
        self.effects.set_sc_listen(listen);
    }

    pub fn active(&self) -> bool {
        self.patch_active()
            || (!self.retiring && self.input.has_main && self.shared.drivers[IN_THRU_LEVEL] > 0.)
            || self.ramp().remaining != 0
    }

    pub fn patch_active(&self) -> bool {
        self.tail != 0
            || self.effects.active()
            || self.voices.iter().any(|v| v.active)
            || self.stereo && self.right.iter().any(|v| v.active)
    }

    fn sync_mod_cache(&mut self) {
        if self.last_eco != self.settings.design.eco || self.last_preview != self.preview {
            self.last_eco = self.settings.design.eco;
            self.last_preview = self.preview;
            self.base_gen = self.base_gen.wrapping_add(1);
        }
        let base_knobs = if self.mixer.active {
            &self.cue_only.current.knobs
        } else {
            &self.manual_mix.current.knobs
        };
        self.mod_cache.sync(
            &self.settings,
            &self.sound_routes,
            &self.mixer,
            base_knobs,
            self.preview,
        );
        self.sound_routes.sync_partition(
            &self.settings.design,
            base_knobs,
            self.mod_cache.design_gen,
        );
    }

    fn prepare(&mut self, bypass: [bool; 3]) {
        if self.cue_fade > 0 {
            let t = (CONTROL as f32 / self.cue_fade as f32).min(1.);
            for (id, w) in self.cue_files.iter_mut().enumerate() {
                *w += (if self.cue == Some(id) { 1. } else { 0. } - *w) * t;
            }
            self.cue_fade = self.cue_fade.saturating_sub(CONTROL);
        }
        let fading = self.manual_mix.remaining != 0 || self.cue_only.remaining != 0;
        self.manual_mix.advance();
        if self.cue_only.remaining != 0 {
            for mix in self.scene_mixes() {
                mix.cue_changed();
            }
        }
        self.cue_only.advance();
        if fading {
            self.base_gen = self.base_gen.wrapping_add(1);
        }
        self.sync_mod_cache();
        // Latch one common snapshot before evaluating any routes. Neither a
        // partial host block nor a mid-tick note event advances these twice.
        let dt = CONTROL as f32 / self.rate;
        let knobs = if self.input_prepared {
            &self.shared.drivers
        } else if self.mixer.active {
            &self.cue_only.current.knobs
        } else {
            &self.manual_mix.current.knobs
        };
        let [size, span] = self.chord.advance(
            &self.voices,
            self.stereo.then_some(&self.right[..]),
            self.settings.design.amp_routing,
            self.settings.design.bypass.sources(bypass),
            knobs,
            dt,
        );
        let gr = self.effects.reduction_source();
        for shared in [&mut self.shared, &mut self.right_shared] {
            shared.sources[CHORD_SIZE] = size;
            shared.sources[CHORD_SPAN] = span;
            shared.sources[GAIN_REDUCTION] = gr;
        }
        if self.settings.design.prob_excite.enabled {
            let mut cands = [crate::prob_excite::Candidate::default(); POLYPHONY];
            let mut count = 0usize;
            for (i, v) in self.voices.iter().enumerate() {
                if v.active && v.gated() {
                    let ch = self
                        .performance
                        .voice_channel(&self.channels, v.channel, v.member);
                    cands[count] = crate::prob_excite::Candidate {
                        voice_index: i,
                        note: v.note,
                        velocity: v.note_velocity(),
                        pressure: v.pressure.unwrap_or(ch.pressure),
                        slide: v.slide.unwrap_or(ch.slide),
                    };
                    count += 1;
                }
            }
            if let Some(ex) = self.prob_excite.advance(
                &self.settings.design.prob_excite,
                &cands[..count],
                size,
                span,
                self.settings.bpm,
                dt,
            ) {
                if let Some(v) = self.voices.get_mut(ex.voice_index) {
                    if v.active && v.gated() {
                        v.excite(ex.target, ex.strength);
                    }
                }
                if self.stereo {
                    if let Some(v) = self.right.get_mut(ex.voice_index) {
                        if v.active && v.gated() {
                            v.excite(ex.target, ex.strength);
                        }
                    }
                }
            }
        }
        let gate = self.voices.iter().any(Voice::gated);
        self.prepare_shared(gate, dt);
        let direct = self.mod_cache.direct_routes;
        let consonance = self.chord_consonance();
        self.coupling = self.effects.voice_coupling(consonance);
        let newest = self
            .voices
            .iter()
            .enumerate()
            .filter(|(_, v)| v.active)
            .max_by_key(|(_, v)| v.age)
            .map(|(i, _)| i);
        for i in 0..POLYPHONY {
            if self.voices[i].active || self.stereo && self.right[i].active {
                self.prepare_voice(i, CONTROL * OVERSAMPLE, direct, newest == Some(i));
            }
        }
        // A single stereo insert chain follows the newest sounding voice,
        // including its scene weights. Shared sources take over during tails.
        self.prepare_effects();
        self.coupling = self.effects.voice_coupling(consonance);
    }

    fn chord_consonance(&self) -> f32 {
        if !self.effects.sympathy_running() {
            return 0.;
        }
        let mut notes = [0u8; POLYPHONY];
        let mut count = 0usize;
        for v in self.voices.iter() {
            if v.active && v.gated() {
                notes[count] = v.note;
                count += 1;
            }
        }
        if count == 0 {
            return 0.;
        }
        if count == 1 {
            return 0.45;
        }
        let mut sum = 0f32;
        let mut pairs = 0u32;
        for a in 0..count {
            for b in (a + 1)..count {
                let semi = notes[a].abs_diff(notes[b]) % 12;
                let w = match semi {
                    0 => 1.0,
                    7 => 0.92,
                    5 => 0.80,
                    3 | 4 => 0.68,
                    8 | 9 => 0.56,
                    2 | 10 => 0.25,
                    _ => 0.12,
                };
                sum += w;
                pairs += 1;
            }
        }
        if pairs == 0 {
            0.45
        } else {
            (sum / pairs as f32).clamp(0., 1.)
        }
    }

    fn prepare_effects(&mut self) {
        let k = self
            .voices
            .iter()
            .filter(|v| v.active)
            .max_by_key(|v| v.age)
            .map_or(&self.shared.drivers, |v| &v.values);

        self.pre_eq.prepare(k, EqBus::PreFx, self.rate);
        self.effects.prepare(
            k,
            self.settings.design.order,
            &self.settings.design.input,
            self.settings.design.chorus_mode,
            self.settings.design.eco,
        );
        self.post_eq.prepare(k, EqBus::PostFx, self.rate);
    }

    fn update_input_usage(&mut self) {
        use crate::assets::Kind;
        use crate::input::{AuxSendSource, BodyExciteSource, InputUsage};
        let d = &self.settings.design.input;
        let mut usage = InputUsage::default();
        // Connected inputs also drive the bus meters, formulas and route previews
        // with no active voices. Pitch detection is still opt-in per bus.
        if self.input.has_main {
            usage.set(InputUsage::MAIN_ANL);
        }
        if self.input.has_aux {
            usage.set(InputUsage::AUX_ANL);
        }
        let k = &self.ramp().current.knobs;
        if k[AUDIO_EXT_MAIN] > 0.0001
            || self.shared.drivers[AUDIO_EXT_MAIN] > 0.0001
            || matches!(d.aux_send, AuxSendSource::Main | AuxSendSource::Both)
            || d.body_excite == BodyExciteSource::Main
        {
            usage.set(InputUsage::MAIN_UP);
        }
        if k[AUDIO_EXT_AUX] > 0.0001
            || self.shared.drivers[AUDIO_EXT_AUX] > 0.0001
            || matches!(d.aux_send, AuxSendSource::Aux | AuxSendSource::Both)
            || d.body_excite == BodyExciteSource::Aux
        {
            usage.set(InputUsage::AUX_UP);
        }
        if self.settings.engines.contains(&Kind::LiveIn) {
            usage.set(InputUsage::MAIN_UP | InputUsage::AUX_UP);
        }
        self.input.usage = usage;
    }

    fn pitch_wheel(&self) -> f32 {
        let master = self.channels[self.performance.zone.master().unwrap_or(0)];
        let panel = self.channels[AUDITION as usize];
        ((master.bend + panel.bend) * 0.5).clamp(-1., 1.)
    }

    fn prepare_shared(&mut self, gate: bool, dt: f32) {
        let mut expression = [0.; 2];
        let newest = self
            .voices
            .iter()
            .filter(|v| v.active)
            .max_by_key(|v| v.age);
        self.shared.sources[GLIDE_VELOCITY] = newest.map_or(0., |v| v.gesture.glide_velocity);
        if let Some(v) = newest {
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
        let pitch = self.pitch_wheel();
        self.shared.sources[PITCH_WHEEL] = pitch;
        self.right_shared.sources[PITCH_WHEEL] = pitch;
        let current = if self.mixer.active {
            &self.cue_only.current
        } else {
            &self.manual_mix.current
        };
        if self.stereo {
            let r = &mut self.right_shared;
            // Stereo modulation can give each side a different glide time.
            r.sources[GLIDE_VELOCITY] = self
                .right
                .iter()
                .filter(|v| v.active)
                .max_by_key(|v| v.age)
                .map_or(0., |v| v.gesture.glide_velocity);
            r.velocity = self.shared.velocity;
            r.wheel = self.shared.wheel;
            r.note = self.shared.note;
            r.seed = self.shared.seed;
            r.gate = self.shared.gate;
            r.prepare(
                current,
                (&self.mixer, &self.sound_routes),
                &self.mod_cache,
                gate,
                dt,
                self.fade_s,
                self.orbit_manual,
                &self.settings,
                true,
                self.input.mod_right,
            );
        }
        self.shared.prepare(
            current,
            (&self.mixer, &self.sound_routes),
            &self.mod_cache,
            gate,
            dt,
            self.fade_s,
            self.orbit_manual,
            &self.settings,
            false,
            self.input.mod_left,
        );
    }

    #[inline(never)]
    fn prepare_voice(&mut self, i: usize, stride: usize, direct: bool, is_newest: bool) {
        let scratch_tmp = &mut *self.scratch_mixed;
        let active_targets = &mut *self.active_targets;
        let mod_cache = &mut *self.mod_cache;
        let base_gen = self.base_gen;
        let full_tick = stride == CONTROL * OVERSAMPLE;
        let mut prepare = |voice: &mut Voice,
                           vc: &mut VoiceCache,
                           shared: &Shared,
                           right: bool,
                           tmp: &mut Patch| {
            if !voice.active {
                return;
            }
            let mask = if !right && is_newest {
                u64::MAX
            } else {
                mod_cache.demand_mask
            };
            let mut channel =
                self.performance
                    .voice_channel(&self.channels, voice.channel, voice.member);
            // The editor bend is independent of member pitch and its range.
            if voice.channel != AUDITION {
                let panel = self.channels[AUDITION as usize];
                channel.bend += panel.bend;
                channel.wheel = channel.wheel.max(panel.wheel);
            }
            // Route wheel travel, independent of MPE bend range, tuning and glide.
            let pitch = if self.performance.member(voice.channel) {
                let member = voice.member.unwrap_or(self.channels[voice.channel as usize]);
                shared.sources[PITCH_WHEEL] + member.bend * 0.5
            } else {
                channel.bend * 0.5
            };
            voice.sources[PITCH_WHEEL] = pitch.clamp(-1., 1.);
            channel.bend += self.performance.offsets[voice.note as usize];
            let gated = voice.gated();
            let input_mod = if right {
                self.input.mod_right
            } else {
                self.input.mod_left
            };
            voice.sample_sources_cached(
                vc,
                channel,
                &self.settings,
                mod_cache,
                shared,
                right,
                input_mod,
                mask,
            );
            voice.sources[CHORD_SIZE..=GAIN_REDUCTION]
                .copy_from_slice(&shared.sources[CHORD_SIZE..=GAIN_REDUCTION]);
            let dt = stride as f32 / (self.rate * OVERSAMPLE as f32);
            let drivers = if voice.fresh() {
                &self.cue_only.current.knobs
            } else {
                &voice.values
            };
            let design = &self.settings.design;
            let orbit_xy = if self.mixer.orbit {
                let independent = design.pad.per_voice || drivers[201] > 0.;
                voice.orbit = if independent {
                    let speed = mod_cache.pad_speed(drivers[200], drivers[199], self.settings.bpm);
                    design.pad.advance_with_speed(voice.orbit, dt, speed)
                } else {
                    shared.orbit
                };
                if !independent && voice.orbit_glide.position().is_none() {
                    voice.orbit_glide = shared.orbit_glide;
                }
                let glide_xy = voice.orbit_glide.step_orbit(
                    &design.pad,
                    drivers,
                    voice.orbit,
                    voice.note,
                    self.orbit_manual,
                    dt,
                    self.fade_s,
                );
                let [jx, jy] =
                    crate::studio::Pad::jitter_offset(voice.orbit, voice.note, drivers[209]);
                let xy = [glide_xy[0] + jx, glide_xy[1] + jy];
                voice
                    .orbit_motion
                    .step(xy, dt, &design.pad, self.mixer.enabled);
                Some(xy)
            } else {
                voice.orbit_glide.reset();
                voice.orbit_motion.reset();
                None
            };
            voice.orbit_motion.write(&mut voice.sources);
            voice
                .processor
                .process_cached(drivers, &mut voice.sources, dt, right, mask);
            let ctx = crate::formula::Context {
                key: voice.gesture.key_x,
                dz: voice.gesture.dz,
                gate: voice.gesture.gate,
                env: voice.gesture.energy,
            };
            let shared_proc = full_tick.then_some((&shared.processor, &shared.sources));
            voice.processor.generate_cached(
                &self.settings,
                mod_cache,
                &mut voice.sources,
                ctx,
                dt,
                gated,
                shared_proc,
                mask,
            );
            voice.processor.evaluate_gestures_cached(
                &self.settings,
                mod_cache,
                &mut voice.sources,
                ctx,
                dt,
                mask,
            );
            if mod_cache.timing_active || !voice.timing.is_empty() {
                voice
                    .timing
                    .advance(&self.settings.design.timing, &voice.sources, dt);
            }
            let feed = voice.timing.feed(&voice.sources);
            voice.cue = self.cue.unwrap_or(LIVE);
            let mut weights = if self.mixer.poly {
                self.mixer.mix_feeds(
                    self.mixer.manual,
                    shared.timing.feed(&shared.sources),
                    Some(feed),
                )
            } else {
                shared.weights
            };
            if let Some(xy) = orbit_xy {
                design.pad.apply_xy(&mut weights, self.mixer.enabled, xy);
            }
            voice.weights = weights;
            // Mirror patch weight normalization, retaining cue tails while a note is held.
            let sum = voice.weights.iter().sum::<f32>();
            voice.files = self.cue_files.map(|w| w * (1. - sum).max(0.));
            for (i, w) in voice.weights.iter().enumerate() {
                voice.files[FIRST + i] += w / sum.max(1.);
            }
            let sound = if self.mixer.poly {
                self.note_mix.mix(
                    &self.sound_routes,
                    &self.mixer,
                    &self.cue_only.current,
                    voice.weights,
                )
            } else {
                shared.sound(&self.manual_mix.current)
            };
            let shared_extra = full_tick.then_some(&shared.extra);
            let use_active_path = !voice.fresh()
                && vc.base_settled
                && vc.base_gen == base_gen
                && self.preview.is_none()
                && !self.sound_routes.is_dense();
            if use_active_path {
                self.sound_routes.apply_active(
                    sound,
                    feed,
                    design,
                    direct,
                    &mut vc.slow_bits,
                    &mut vc.slow_deltas,
                    &mut vc.slow_gen,
                    active_targets,
                );
                let read_k = |k: usize, active: &[f32]| -> f32 {
                    let slot = self.sound_routes.dest_slot[k];
                    if slot != u16::MAX {
                        active[slot as usize]
                    } else {
                        sound.knobs[k]
                    }
                };
                if read_k(AUDIO, active_targets) > 0.0001
                    || read_k(AUDIO + 1, active_targets) > 0.0001
                    || read_k(AUDIO_EXT_MAIN, active_targets) > 0.0001
                    || read_k(AUDIO_EXT_AUX, active_targets) > 0.0001
                {
                    voice.fast.prepare_active(
                        sound,
                        feed,
                        &self.settings,
                        &self.sound_routes,
                        active_targets,
                        self.rate * OVERSAMPLE as f32,
                    );
                } else {
                    voice.fast.clear();
                }
                if design.eco && self.sound_routes.has_eco_dest {
                    let max_voices = voice_value(4);
                    for j in 0..3 {
                        let s = self.sound_routes.dest_slot[stack(j)];
                        if s != u16::MAX {
                            active_targets[s as usize] = active_targets[s as usize].min(max_voices);
                        }
                        let g = self.sound_routes.dest_slot[grain(j) + 3];
                        if g != u16::MAX {
                            active_targets[g as usize] = active_targets[g as usize].min(0.3);
                        }
                    }
                    let b = self.sound_routes.dest_slot[236];
                    if b != u16::MAX {
                        active_targets[b as usize] = active_targets[b as usize].min(0.28);
                    }
                }
                voice.prepare_cached(
                    vc,
                    PrepareInput::Active(
                        self.sound_routes.active_dests(),
                        &active_targets[..self.sound_routes.active_dest_len],
                    ),
                    channel,
                    self.rate * OVERSAMPLE as f32,
                    stride,
                    &self.settings,
                    mod_cache,
                    shared_extra,
                    mask,
                    base_gen,
                    self.sound_routes.has_structural_dest,
                    self.sound_routes.has_adsr_dest,
                    self.sound_routes.has_osc_dest,
                    &self.coupling,
                    right,
                );
            } else {
                // Fast routes need the same unmodulated mix as control routes.
                // Keep temporary audition edits out of the reusable scene.
                let (patch, mut target) =
                    if let Some(Preview::Sound(s, k, amount)) = self.preview {
                        copy_patch(tmp, sound);
                        tmp.preview_route(s, k, amount);
                        (&*tmp, design.modulate(tmp, feed))
                    } else if direct {
                        (sound, self.sound_routes.apply_direct(sound, feed.raw))
                    } else {
                        (sound, self.sound_routes.apply_shared(sound, feed, design))
                    };
                if target[AUDIO] > 0.0001
                    || target[AUDIO + 1] > 0.0001
                    || target[AUDIO_EXT_MAIN] > 0.0001
                    || target[AUDIO_EXT_AUX] > 0.0001
                {
                    voice.fast.prepare(
                        patch,
                        feed,
                        &self.settings,
                        self.preview.is_none().then_some(&self.sound_routes),
                        &mut target,
                        self.rate * OVERSAMPLE as f32,
                    );
                } else {
                    voice.fast.clear();
                }
                if design.eco {
                    let max_voices = voice_value(4);
                    for j in 0..3 {
                        target[stack(j)] = target[stack(j)].min(max_voices);
                    }
                    target[236] = target[236].min(0.28);
                    for j in 0..3 {
                        let i = grain(j) + 3;
                        target[i] = target[i].min(0.3);
                    }
                }
                let settle_gen = if self.preview.is_none() && !self.sound_routes.is_dense() {
                    base_gen
                } else {
                    0
                };
                voice.prepare_cached(
                    vc,
                    PrepareInput::Full(&target, &self.sound_routes.dest_slot),
                    channel,
                    self.rate * OVERSAMPLE as f32,
                    stride,
                    &self.settings,
                    mod_cache,
                    shared_extra,
                    mask,
                    settle_gen,
                    true,
                    true,
                    [true; 3],
                    &self.coupling,
                    right,
                );
            }
        };
        prepare(
            &mut self.voices[i],
            &mut self.voice_caches[i],
            &self.shared,
            false,
            scratch_tmp,
        );
        if self.stereo {
            prepare(
                &mut self.right[i],
                &mut self.right_caches[i],
                &self.right_shared,
                true,
                scratch_tmp,
            );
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
        // Feedback into gain, width or gate uses the preceding control tick.
        let knobs_now = if self.input_prepared {
            self.shared.drivers
        } else {
            self.ramp().current.knobs
        };
        let in_design = self.settings.design.input;
        self.input
            .process_chunk(main_in, aux_in, &knobs_now, &in_design);
        // Handle voice-free VoiceThru / AudioGate virtual voice
        let follow_pitch =
            in_design.thru == crate::input::ThruMode::AudioGate && in_design.gate_pitch;
        let want_virtual = !self.retiring && match in_design.thru {
            crate::input::ThruMode::VoiceThru => true,
            crate::input::ThruMode::AudioGate => self.input.gate_open,
            _ => false,
        };
        if want_virtual && !self.audio_gate_voice {
            let src = usize::from(in_design.gate_source != 0);
            let note = if follow_pitch && self.input.analyzers[src].confidence > 0.5 {
                self.input.analyzers[src].detected_midi.round().clamp(12., 108.) as u8
            } else {
                60
            };
            self.note_on(AUDITION, note, 1.0, AUDIO_VOICE_ID);
            self.audio_gate_voice = true;
        } else if !want_virtual && self.audio_gate_voice {
            let previous = self.keys.selected(self.performance.priority);
            self.keys.remove(|key| key.id == AUDIO_VOICE_ID);
            self.resume_key(previous);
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
        } else if want_virtual && follow_pitch {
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
            self.prepare(library.bypass);
            self.input_prepared = true;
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
        let mut traces = [[0.; 3]; CONTROL];
        // Latch or release true snapshot freeze per live input bus while live capture continues.
        let mut want_freeze = [false; 2];
        for j in 0..3 {
            if library.engines[j] == crate::assets::Kind::LiveCloud {
                let bus = usize::from(library.input_bus[j] != 0);
                if knobs_now[grain(j) + 9] >= 0.5
                    || self.voices.iter().any(|v| v.active && v.values[grain(j) + 9] >= 0.5)
                    || self.right.iter().any(|v| v.active && v.values[grain(j) + 9] >= 0.5)
                {
                    want_freeze[bus] = true;
                }
            }
        }
        for bus in 0..2 {
            self.input.rings[bus].set_snapshot_freeze(want_freeze[bus]);
        }
        if self.stereo {
            self.render_side::<0>(library, block, &mut active, &mut traces);
            self.render_side::<1>(library, block, &mut active, &mut traces);
        } else {
            self.render_side::<BOTH>(library, block, &mut active, &mut traces);
        }
        let thru_gain = if self.retiring { 0. } else { self.shared.drivers[IN_THRU_LEVEL] };
        for (i, pair) in out.iter_mut().enumerate() {
            let history = &mut self.osc_history;
            history.data[history.next] = traces[i];
            history.next = (history.next + 1) % OSC_HISTORY;
            if active[i] {
                self.tail = LATENCY * 2 + 1;
            }
            let m = self.input.main_1x[i];
            let a = self.input.aux_1x[i];
            let thru = [m[0] * thru_gain, m[1] * thru_gain];
            *pair = self.finish(buses[i], thru, m, a);
        }
    }
    fn render_side<const SIDE: usize>(
        &mut self,
        library: &crate::assets::Library,
        buses: &mut [[[f32; 2]; OVERSAMPLE]],
        active: &mut [bool; CONTROL],
        traces: &mut [[f32; 3]; CONTROL],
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
            // Host automation often splits a control interval. Render any
            // complete sub-blocks up to the event, keeping the original
            // frame offsets for traces, input and the scalar remainder.
            let mut offset = 0;
            macro_rules! block {
                ($frames:expr) => {{
                    let end = offset + $frames;
                    let out = buses[offset..end].as_flattened_mut();
                    if !v.render_block::<SIDE, { $frames * OVERSAMPLE }>(
                        self.tables,
                        library,
                        out.try_into().unwrap(),
                        memory,
                        tables_vary,
                        &self.settings,
                        &input_slice,
                        &mut traces[offset..end],
                    ) {
                        break;
                    }
                    active[offset..end].fill(true);
                    offset = end;
                }};
            }
            loop {
                match buses.len() - offset {
                    CONTROL => block!(CONTROL),
                    4.. => block!(4),
                    2.. => block!(2),
                    _ => break,
                }
            }
            for (frame_idx, (bus, live)) in
                buses.iter_mut().zip(&mut *active).enumerate().skip(offset)
            {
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
                        &self.mod_cache,
                        memory,
                        &input_slice,
                        frame_idx,
                        sub_idx,
                        &mut traces[frame_idx],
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
        let pre = self.pre_eq.tick(dry);
        let fx_out = self.effects.tick(pre, main_in, aux_in);
        let out = self.post_eq.tick(fx_out).map(|y| {
            let excess = (y.abs() - 0.94).max(0.);
            y.clamp(-0.94, 0.94) + y.signum() * 0.06 * excess / (0.06 + excess)
        });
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
        frame.wheels = [0.5 + 0.5 * self.pitch_wheel(), self.shared.wheel];
        frame.effects = self.effects.display();
        frame.rate = self.rate;
        let ramp = self.ramp();
        frame.knobs.copy_from_slice(&ramp.current.knobs);
        for (dst, src) in frame.depth.iter_mut().zip(&ramp.current.depth) {
            dst.copy_from_slice(src);
        }
        frame.modulating = self.mixer.active;
        frame.shared = self.shared.sources;
        frame.chord = self.chord.bracket;
        frame.shared_timing = self.shared.timing;
        frame.extra_phases = [self.shared.extra.phases; 2];
        frame.phase = self.shared.phase;
        frame.weights = self.shared.weights;
        frame.orbit = self.shared.orbit;
        let shared_xy = self
            .shared
            .orbit_glide
            .position()
            .unwrap_or([ramp.current.knobs[196], ramp.current.knobs[197]]);
        let [sjx, sjy] = crate::studio::Pad::jitter_offset(
            self.shared.orbit,
            self.shared.note,
            ramp.current.knobs[209].max(self.shared.drivers[209]),
        );
        frame.orbit_xy = [shared_xy[0] + sjx, shared_xy[1] + sjy];
        frame.values.copy_from_slice(&ramp.current.knobs);
        frame.peak = self.peak;
        frame.osc_history = self.osc_history;
        frame.moving = ramp.remaining > 0 || self.shared.orbit_glide.is_gliding();
        frame.note = 60.;
        frame.input_peaks = self.input.peaks;
        frame.input_seconds = std::array::from_fn(|bus| self.input.rings[bus].seconds());
        frame.input_recent = self.input.rings.iter().any(|ring| ring.has_signal());
        frame.gate_open = self.input.gate_open;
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
            let sound = self.shared.sound(&self.manual_mix.current);
            frame.knobs[FX..].copy_from_slice(&sound.knobs[FX..]);
            frame.moving = true;
        }
        for ((dot, orbit_dot), voice) in frame
            .dots
            .iter_mut()
            .zip(frame.orbit_dots.iter_mut())
            .zip(active.clone())
        {
            if let Some(counts) = frame.channel_voices.get_mut(voice.channel as usize) {
                counts[usize::from(voice.member.is_some())] += 1;
            }
            frame.cards |= 1 << voice.card;
            *dot = voice.weights;
            let v_xy = voice
                .orbit_glide
                .position()
                .unwrap_or([voice.values[196], voice.values[197]]);
            let [vjx, vjy] =
                crate::studio::Pad::jitter_offset(voice.orbit, voice.note, voice.values[209]);
            *orbit_dot = [v_xy[0] + vjx, v_xy[1] + vjy];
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
            let last_xy = last.orbit_glide.position().unwrap_or(shared_xy);
            let [ljx, ljy] =
                crate::studio::Pad::jitter_offset(last.orbit, last.note, last.values[209]);
            frame.orbit_xy = [last_xy[0] + ljx, last_xy[1] + ljy];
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
