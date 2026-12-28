//! Electric Pianos shares one host, keyboard and output stage across its physical instruments.

use nih_plug::{midi::control_change, prelude::*};
use openwurli_dsp::WurliEngine;
use std::sync::Arc;

#[path = "instruments/baldwin/params.rs"]
pub mod baldwin;
#[path = "instruments/claviset/params.rs"]
pub mod claviset;
#[path = "instruments/duo/params.rs"]
pub mod duo;
#[path = "instruments/elepian/params.rs"]
pub mod elepian;
mod eq_tuning;
mod hohner;
mod key_display;
#[path = "instruments/mk8/params.rs"]
pub mod mk8;
pub mod models;
#[path = "instruments/neo/params.rs"]
pub mod neo;
pub mod params;
pub mod regulation;
#[path = "instruments/road/params.rs"]
pub mod road;
#[path = "instruments/stereovibe/params.rs"]
pub mod stereovibe;
#[path = "instruments/storytone/params.rs"]
pub mod storytone;
pub mod studio;
pub mod sustain_mod;
#[path = "instruments/valente/params.rs"]
pub mod valente;
#[path = "instruments/vibanet/params.rs"]
pub mod vibanet;
#[path = "instruments/vivi/params.rs"]
pub mod vivi;
#[path = "instruments/vv64/params.rs"]
pub mod vv64;
use hohner::Action;
use models::Instrument;
use pianet_n::claviset as claviset_dsp;
pub mod ui;

use params::{GrandModel, OpenWurliUiParams, PianoType};
mod output;
#[path = "instruments/wurli/finish.rs"]
mod wurli_finish;
use wurli_finish::FastFinish;

// Use upstream v0.10's nominal physical volume-pot position. The wrapper's
// Volume remains a linear output control with its existing 50% default.
const ENGINE_VOLUME: f64 = 0.8;
const OUTPUT_VOLUME_REFERENCE: f32 = 0.5;
// Upstream's plugin-level alignment, applied after the physical signal chain.
const OUTPUT_ALIGNMENT_DB: f32 = 12.0;

// The adapter names vary across independently usable instrument crates.
macro_rules! hosted_operation {
    ((age, $age:expr), $engine:expr, [$($held:tt)*], [$($ringing:tt)*]) => { $engine.set_age($age) };
    (reset, $engine:expr, [$($held:tt)*], [$($ringing:tt)*]) => { $engine.reset() };
    (held, $engine:expr, [$($held:tt)*], [$($ringing:tt)*]) => { $engine.$($held)* };
    (ringing, $engine:expr, [$($held:tt)*], [$($ringing:tt)*]) => { $engine.$($ringing)* };
}
macro_rules! dispatch_hosted {
    ($host:expr, $op:tt, $( $model:pat => [$($field:tt)*], [$($held:tt)*], [$($ringing:tt)*]; )*) => {
        match $host.active {
            $( $model => hosted_operation!($op, $host.$($field)*, [$($held)*], [$($ringing)*]), )*
        }
    };
}
macro_rules! instrument_table {
    ($host:expr, $op:tt) => {
        dispatch_hosted!($host, $op,
            Instrument::Piano(PianoType::Wurli) => [engine], [pressed()], [active_voice_count() > 0];
            Instrument::Piano(PianoType::Stage) => [stage], [pressed()], [is_ringing()];
            Instrument::Piano(PianoType::Grand) => [grand], [pressed()], [sounding()];
            Instrument::Clavinet(_) => [d6], [held_notes()], [sounding()];
            Instrument::Reed(m) => [reeds[m as usize]], [pressed()], [sounding()];
            Instrument::Electra => [electra], [held_notes()], [sounding()];
            Instrument::Duo => [duo], [pressed()], [sounding()];
            Instrument::Storytone => [storytone], [held_notes()], [sounding()];
            Instrument::Neo => [neo], [keyboard.held_notes()], [sounding()];
            Instrument::Elepian => [elepian], [pressed()], [sounding()];
            Instrument::Valente => [valente], [pressed()], [sounding()];
            Instrument::Vivi => [vivi], [pressed()], [sounding()];
            Instrument::Vv64 => [vv64], [held_notes()], [sounding()];
            Instrument::StereoVibe => [stereovibe], [held_notes()], [sounding()];
            Instrument::Road => [road], [pressed()], [sounding()];
            Instrument::Baldwin => [baldwin], [held_notes()], [sounding()];
            Instrument::Mk8 => [mk8], [held_notes()], [sounding()];
            Instrument::Vibanet => [vibanet], [held_notes()], [sounding()];
            Instrument::Claviset(i) => [clavisets[i as usize]], [pressed()], [sounding()];
        )
    };
}

struct PianoHost {
    engine_rate: f32,
    wear_reset: u32,
    params: Arc<OpenWurliUiParams>,
    engine: WurliEngine,
    // The last holder cancels and joins the worker. Drop outside the audio callback.
    strike_cache_job: Option<Arc<openwurli_dsp::strike_cache::StrikeCacheJob>>,
    inactive_wurli_settled: bool,
    finish: FastFinish,
    stage: stage73::engine::Stage73Engine,
    grand: cp80::engine::Engine,
    other_grand: cp80::engine::Engine,
    active_grand: GrandModel,
    active: Instrument,
    d6: clavinet_d6::live::Engine,
    reeds: [pianet_n::Engine; pianet_n::Model::ALL.len()],
    electra: electra_piano::live::Engine,
    duo: hohner_duo::Engine,
    storytone: ::storytone::engine::Engine,
    neo: neo_bechstein::Engine,
    elepian: pianet_n::elepian::Engine,
    valente: pianet_n::valente::Engine,
    vivi: pianet_n::vivi::Engine,
    vv64: vintage_vibe_64::live::Engine,
    stereovibe: vintage_vibe_64::live::StereoEngine,
    road: roadmaster::live::Engine,
    road_board_mix: f64,
    baldwin: baldwin_electropiano::Engine,
    mk8: rhodes_mk8::live::Engine,
    vibanet: clavinet_d6::vibanet::Engine,
    clavisets: [claviset_dsp::Engine; 2],
    expression: Option<f32>,
    bass_pedal: bool,
    soft_pedal: bool,
    pedal: bool,
    key_display: key_display::KeyDisplay,
    transition: output::Transition,
    studio: studio::Processor,
}

impl PianoHost {
    fn new(params: Arc<OpenWurliUiParams>, rate: f32) -> Self {
        Self {
            params,
            engine_rate: rate,
            wear_reset: 0,
            engine: WurliEngine::new(rate.into()),
            strike_cache_job: None,
            inactive_wurli_settled: false,
            finish: FastFinish::new(rate),
            stage: stage73::engine::Stage73Engine::extended(rate.into()),
            grand: cp80::engine::Engine::extended(rate.into()).with_external_volume(),
            other_grand: cp80::engine::Engine::cp70b(rate.into(), true).with_external_volume(),
            active_grand: GrandModel::Cp80,
            active: Instrument::Piano(PianoType::Wurli),
            d6: clavinet_d6::live::Engine::extended(rate.into()).with_external_volume(),
            reeds: Self::reed_engines(rate.into()),
            electra: Self::electra_engine(rate.into()),
            duo: hohner_duo::Engine::extended(rate.into()),
            storytone: Self::storytone_engine(rate.into()),
            neo: Self::neo_engine(rate.into()),
            elepian: Self::elepian_engine(rate.into()),
            valente: Self::valente_engine(rate.into()),
            vivi: Self::vivi_engine(rate.into()),
            vv64: Self::vv64_engine(rate.into()),
            stereovibe: Self::stereovibe_engine(rate.into()),
            road: Self::road_engine(rate.into()),
            road_board_mix: 0.,
            baldwin: Self::baldwin_engine(rate.into()),
            mk8: Self::mk8_engine(rate.into()),
            vibanet: clavinet_d6::vibanet::Engine::vibanet(rate.into(), true),
            clavisets: Self::claviset_engines(rate.into()),
            expression: None,
            bass_pedal: false,
            soft_pedal: false,
            pedal: false,
            key_display: Default::default(),
            transition: Default::default(),
            studio: studio::Processor::new(rate),
        }
    }
}

impl PianoHost {
    fn sync_duo_pedals(&mut self) {
        let (enabled, held) = self.params.sustain_mod.duo.state(self.pedal);
        self.duo.set_sustain_mod(enabled, held);
        self.duo
            .set_controls(self.params.duo.controls(self.pedal && !enabled));
    }
    fn sync_pianet_pedal(&mut self, model: pianet_n::Model) {
        if let Some(config) = self.params.sustain_mod.for_model(Instrument::Reed(model)) {
            let (enabled, held) = config.state(self.pedal);
            self.reeds[model as usize].set_sustain_mod(enabled);
            self.reeds[model as usize].set_sustain(held);
        }
    }
    fn sync_params(&mut self) {
        self.engine.set_volume(ENGINE_VOLUME);
        self.engine
            .set_tremolo_depth(self.params.tremolo_depth.value() as f64);
        self.engine
            .set_speaker_character(self.params.speaker_character.value() as f64);
        // The legacy mlp parameter is hidden and inert, including old saved false values.
        self.engine.set_mlp_enabled(true);
        // Hiss is removed, including native preamp noise in both circuit modes.
        self.engine.set_noise_enabled(false);
        self.engine
            .set_reed_decay(self.params.reed_decay.value() as f64);
        self.engine
            .set_hammer_hardness(self.params.hammer_hardness.value() as f64);
        self.engine
            .set_pickup_drive(self.params.pickup_drive.value() as f64);
        self.engine
            .set_pickup_height_mm(self.params.pickup_height.value() as f64);
        self.engine
            .set_pickup_distance_mm(self.params.regulation.wurli_gap.value().into());
        self.engine
            .set_tremolo_response(self.params.tremolo_response.value() as f64);
    }

    // The wrapper restricts new strikes to the selected compass. Keeping extended
    // geometry prepared lets held keys receive their normal releases after a toggle.
    fn sync_vibanet(&mut self) {
        self.vibanet
            .set_vibanet_controls(self.params.vibanet.controls());
    }
    fn vv64_engine(rate: f64) -> vintage_vibe_64::live::Engine {
        let mut engine = vintage_vibe_64::live::Engine::new(rate);
        engine.set_extended(true);
        engine
    }
    fn sync_vv64(&mut self) {
        self.vv64.set_sustain(self.params.vv64.sustain(self.pedal));
        self.vv64.set_controls(self.params.vv64.controls());
    }

    fn stereovibe_engine(rate: f64) -> vintage_vibe_64::live::StereoEngine {
        let mut engine = vintage_vibe_64::live::StereoEngine::active(rate);
        engine.set_extended(true);
        engine
    }
    fn sync_stereovibe(&mut self) {
        self.stereovibe
            .set_sustain(self.params.stereovibe.sustain(self.pedal));
        self.stereovibe
            .set_controls(self.params.stereovibe.controls());
    }

    fn mk8_engine(rate: f64) -> rhodes_mk8::live::Engine {
        let mut engine = rhodes_mk8::live::Engine::new(rate);
        engine.set_extended(true);
        engine
    }
    fn sync_mk8(&mut self) {
        self.mk8.set_sustain(self.params.mk8.sustain(self.pedal));
        self.mk8.set_controls(self.params.mk8.controls());
        self.mk8.set_fx_controls(self.params.mk8.fx.controls());
    }

    fn road_engine(rate: f64) -> roadmaster::live::Engine {
        let mut engine = roadmaster::live::Engine::new(rate);
        engine.set_extended(true);
        engine
    }
    fn sync_road(&mut self) {
        self.road.set_sustain(self.params.road.sustain(self.pedal));
    }
    fn baldwin_engine(rate: f64) -> baldwin_electropiano::Engine {
        let mut engine = baldwin_electropiano::Engine::new(rate);
        engine.set_extended(true);
        engine
    }
    fn sync_baldwin(&mut self) {
        let (soft, sustain) = self.params.baldwin.pedals(self.soft_pedal, self.pedal);
        self.baldwin
            .set_controls(self.params.baldwin.volume.value().into(), soft, sustain);
    }
    fn elepian_engine(rate: f64) -> pianet_n::elepian::Engine {
        let mut engine = pianet_n::elepian::Engine::new(rate);
        engine.set_extended(true);
        engine
    }

    fn sync_elepian(&mut self) {
        self.elepian
            .set_sustain(self.params.elepian.sustain(self.pedal));
    }

    fn valente_engine(rate: f64) -> pianet_n::valente::Engine {
        let mut engine = pianet_n::valente::Engine::new(rate);
        engine.set_extended(true);
        engine
    }

    fn sync_valente(&mut self) {
        self.valente.set_controls(self.params.valente.controls());
        self.valente
            .set_sustain(self.params.valente.sustain(self.pedal));
    }

    fn vivi_engine(rate: f64) -> pianet_n::vivi::Engine {
        let mut engine = pianet_n::vivi::Engine::new(rate);
        engine.set_extended(true);
        engine
    }

    fn sync_vivi(&mut self) {
        self.vivi
            .set_controls(self.params.vivi.controls(self.expression));
        self.vivi.set_sustain(self.params.vivi.sustain(self.pedal));
        self.vivi
            .set_bass_sustain(self.params.vivi.bass_sustain(self.bass_pedal));
    }

    fn neo_engine(rate: f64) -> neo_bechstein::Engine {
        let mut engine = neo_bechstein::Engine::new(rate);
        engine.keyboard.set_extended(true);
        engine
    }

    fn sync_neo(&mut self) {
        let (felt, sustain) = self.params.neo.pedals(self.pedal);
        self.neo.keyboard.set_felt(felt);
        self.neo.keyboard.set_sustain(sustain);
        self.neo
            .set_controls(self.params.neo.controls(self.expression.unwrap_or(0.)));
    }

    fn storytone_engine(rate: f64) -> ::storytone::engine::Engine {
        let mut engine = ::storytone::engine::Engine::new(rate);
        engine.set_extended(true);
        engine
    }

    fn electra_engine(rate: f64) -> electra_piano::live::Engine {
        let mut engine = electra_piano::live::Engine::new(rate);
        engine.set_extended(true);
        engine
    }

    fn claviset_engines(rate: f64) -> [claviset_dsp::Engine; 2] {
        use claviset_dsp::Instrument::{Claviset200, Pianotron};
        [Claviset200, Pianotron].map(|which| {
            let mut engine = claviset_dsp::Engine::new(which, rate);
            engine.set_extended(true);
            engine
        })
    }

    fn sync_claviset(&mut self, which: claviset_dsp::Instrument) {
        let engine = &mut self.clavisets[which as usize];
        engine.set_controls(self.params.claviset.controls(which, self.expression));
        if which == claviset_dsp::Instrument::Claviset200 {
            engine.set_sustain(self.params.claviset.sustain(self.pedal));
        }
    }

    fn sync_storytone(&mut self) {
        let (soft, sustain) = self.params.storytone.pedals(self.soft_pedal, self.pedal);
        self.storytone.set_soft(soft);
        self.storytone.set_sustain(sustain);
        self.storytone.set_controls(
            self.params
                .storytone
                .controls(self.expression.unwrap_or(0.)),
        );
    }

    fn handle_event(&mut self, event: &NoteEvent<()>) {
        if let NoteEvent::MidiCC { cc, value, .. } = *event {
            match cc {
                control_change::DAMPER_PEDAL => self.pedal = value >= 0.5,
                11 => self.expression = Some(value.clamp(0., 1.)),
                66 => self.bass_pedal = value >= 0.5,
                67 => self.soft_pedal = value >= 0.5,
                control_change::RESET_ALL_CONTROLLERS => {
                    self.pedal = false;
                    self.soft_pedal = false;
                    self.bass_pedal = false;
                    self.expression = None;
                }
                _ => {}
            }
            if matches!(cc, 64 | 121) {
                self.params.sustain_mod.update_midi(self.pedal);
            }
            if matches!(cc, 64 | 67 | 121) {
                self.params.electra_pedals.store(
                    u8::from(self.pedal) | (u8::from(self.soft_pedal) << 1),
                    std::sync::atomic::Ordering::Relaxed,
                );
            }
        }
        if let NoteEvent::NoteOn { note, velocity, .. } = *event {
            if velocity > 0. {
                if !self.params.key_range().contains(&note) {
                    return;
                }
                self.params.keyboard.attack(note);
            }
        }
        macro_rules! dispatch_notes {
            ($engine:expr) => {
                hohner::dispatch(
                    event,
                    self.params.key_range(),
                    |note, action| match action {
                        Action::Down(v) => $engine.note_on(note, v),
                        Action::Up => $engine.note_off(note),
                        Action::Choke => $engine.choke(note),
                    },
                )
            };
        }
        macro_rules! dispatch_sustain_notes {
            ($engine:expr, $field:ident) => {{
                if matches!(event, NoteEvent::MidiCC { cc: 64 | 121, .. }) {
                    $engine.set_sustain(self.params.$field.sustain(self.pedal));
                }
                dispatch_notes!($engine)
            }};
        }
        match self.active {
            Instrument::Piano(PianoType::Stage) => {
                return stage73::dispatch(&mut self.stage, event)
            }
            Instrument::Piano(PianoType::Grand) => {
                return cp80::plugin::dispatch(&mut self.grand, *event)
            }
            Instrument::Clavinet(_) => return dispatch_notes!(self.d6),
            Instrument::Vv64 => return dispatch_sustain_notes!(self.vv64, vv64),
            Instrument::StereoVibe => return dispatch_sustain_notes!(self.stereovibe, stereovibe),
            Instrument::Road => {
                if matches!(event, NoteEvent::MidiCC { cc: 120, .. })
                    || matches!(event, NoteEvent::Choke { note, .. } if *note > 127)
                {
                    self.road.all_sound_off();
                    return;
                }
                return dispatch_sustain_notes!(self.road, road);
            }
            Instrument::Baldwin => {
                if matches!(
                    event,
                    NoteEvent::MidiCC {
                        cc: 64 | 67 | 121,
                        ..
                    }
                ) {
                    self.sync_baldwin();
                }
                return dispatch_notes!(self.baldwin);
            }
            Instrument::Mk8 => return dispatch_sustain_notes!(self.mk8, mk8),
            Instrument::Vibanet => {
                return dispatch_notes!(self.vibanet);
            }
            Instrument::Elepian => return dispatch_sustain_notes!(self.elepian, elepian),
            Instrument::Valente => return dispatch_sustain_notes!(self.valente, valente),
            Instrument::Vivi => {
                if matches!(
                    event,
                    NoteEvent::MidiCC {
                        cc: 11 | 64 | 66 | 121,
                        ..
                    }
                ) {
                    self.sync_vivi();
                }
                return dispatch_notes!(self.vivi);
            }
            Instrument::Neo => {
                if matches!(
                    event,
                    NoteEvent::MidiCC {
                        cc: 11 | 64 | 121,
                        ..
                    }
                ) {
                    self.sync_neo();
                }
                return dispatch_notes!(self.neo.keyboard);
            }
            Instrument::Claviset(which) => {
                if matches!(
                    event,
                    NoteEvent::MidiCC {
                        cc: 11 | 64 | 121,
                        ..
                    }
                ) {
                    self.sync_claviset(which);
                }
                let engine = &mut self.clavisets[which as usize];
                return dispatch_notes!(engine);
            }
            Instrument::Storytone => {
                if matches!(
                    event,
                    NoteEvent::MidiCC {
                        cc: 11 | 64 | 67 | 121,
                        ..
                    }
                ) {
                    self.sync_storytone();
                }
                return dispatch_notes!(self.storytone);
            }
            Instrument::Duo => {
                if matches!(event, NoteEvent::MidiCC { cc: 64 | 121, .. }) {
                    self.sync_duo_pedals();
                }
                return dispatch_notes!(self.duo);
            }
            Instrument::Electra => {
                if matches!(event, NoteEvent::MidiCC { .. }) {
                    self.electra
                        .set_sustain(self.pedal || self.params.electra_sustain.value());
                    self.electra
                        .set_controls(self.params.electra_controls(self.soft_pedal));
                }
                return dispatch_notes!(self.electra);
            }
            Instrument::Reed(m) => {
                if matches!(event, NoteEvent::MidiCC { cc: 64 | 121, .. }) {
                    self.sync_pianet_pedal(m);
                }

                let engine = &mut self.reeds[m as usize];
                return dispatch_notes!(engine);
            }
            Instrument::Piano(PianoType::Wurli) => {}
        }
        match event {
            // CLAP's wildcard key (-1) arrives as 255 through NIH-plug.
            NoteEvent::NoteOn { note, .. } if *note > 127 => {}
            NoteEvent::NoteOff { note, .. } if *note > 127 => {
                self.engine.release_all_keys();
            }
            NoteEvent::NoteOn { note, velocity, .. } if *velocity == 0.0 => {
                self.engine.note_off_extended(*note)
            }
            NoteEvent::NoteOn { note, velocity, .. } if self.params.key_range().contains(note) => {
                self.engine.note_on_extended(*note, *velocity)
            }
            // Always release the exact pitch, even if Extended Notes was
            // disabled while it was held. Ignored pitches cannot release an end key.
            NoteEvent::NoteOff { note, .. } => self.engine.note_off_extended(*note),
            NoteEvent::Choke { note, .. } if *note > 127 => self.engine.all_sound_off(),
            NoteEvent::Choke { note, .. } => self.engine.choke_extended(*note),
            NoteEvent::MidiCC { cc, .. } if *cc == control_change::ALL_SOUND_OFF => {
                self.engine.all_sound_off();
            }
            NoteEvent::MidiCC { cc, .. }
                if *cc == control_change::ALL_NOTES_OFF || (124..=127).contains(cc) =>
            {
                self.engine.release_all_keys();
            }
            NoteEvent::MidiCC { cc, .. } if *cc == control_change::RESET_ALL_CONTROLLERS => {
                self.engine.set_sustain(false);
            }
            NoteEvent::MidiCC { cc, value, .. } if *cc == control_change::DAMPER_PEDAL => {
                self.engine.set_sustain(*value >= 0.5)
            }
            _ => {}
        }
    }

    fn reed_engines(rate: f64) -> [pianet_n::Engine; pianet_n::Model::ALL.len()] {
        pianet_n::Model::ALL.map(|m| {
            let mut e = pianet_n::Engine::new(m, rate);
            e.set_extended(true);
            e.set_early_output_gains(1., output::early_local_gain(m));
            e
        })
    }

    fn reset_selected_piano(&mut self) {
        if self.active != Instrument::Piano(PianoType::Wurli) {
            instrument_table!(self, reset);
        }
    }

    fn select(&mut self, next: Instrument) {
        let grand_model = self.params.grand_model.value();
        let swap_grands =
            next == Instrument::Piano(PianoType::Grand) && grand_model != self.active_grand;
        if self.active == next && !swap_grands {
            return;
        }
        if self.active == Instrument::Piano(PianoType::Wurli) {
            self.engine.clear_keys();
            self.inactive_wurli_settled = false;
            self.finish.reset();
        } else {
            self.reset_selected_piano();
        }
        if swap_grands {
            std::mem::swap(&mut self.grand, &mut self.other_grand);
            self.active_grand = grand_model;
        }
        self.active = next;
        self.key_display = Default::default();
        match next {
            Instrument::Piano(PianoType::Wurli) => self.engine.set_sustain(self.pedal),
            Instrument::Piano(PianoType::Stage) => self.stage.sustain(self.pedal),
            Instrument::Piano(PianoType::Grand) => self.grand.sustain(self.pedal),
            Instrument::Storytone => self.sync_storytone(),
            Instrument::Neo => self.sync_neo(),
            Instrument::Elepian => self.sync_elepian(),
            Instrument::Valente => self.sync_valente(),
            Instrument::Vivi => self.sync_vivi(),
            Instrument::Vv64 => self.sync_vv64(),
            Instrument::StereoVibe => self.sync_stereovibe(),
            Instrument::Road => self.sync_road(),
            Instrument::Baldwin => self.sync_baldwin(),
            Instrument::Mk8 => self.sync_mk8(),
            Instrument::Vibanet => self.sync_vibanet(),
            Instrument::Claviset(which) => self.sync_claviset(which),
            Instrument::Electra => self
                .electra
                .set_sustain(self.pedal || self.params.electra_sustain.value()),
            Instrument::Clavinet(_) | Instrument::Reed(_) | Instrument::Duo => {}
        }
        self.transition.start(self.engine_rate);
    }

    fn render_stereo(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        next: impl FnMut() -> Option<NoteEvent<()>>,
    ) {
        let model = self.params.instrument();
        let changed = self.active != model;
        self.select(model);
        let params = self.params.clone();
        // This identity follows the physical model even when Studio is locked.
        let age = pleasant_dsp::wear::Age::new(
            params.age.value(),
            params.studio_slot(model) as u32,
            self.wear_reset,
        );
        instrument_table!(self, (age, age));
        let pickups = regulation::PickupControls::new(&params, model);
        if changed {
            pickups.snap();
        }
        self.set_pickups(pickups.frame(false));
        let range = self.params.key_range();
        match self.active {
            Instrument::Piano(PianoType::Wurli) => {
                self.sync_params();
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| self.engine.audition(n, v));
            }
            Instrument::Piano(PianoType::Stage) => {
                self.stage.set_controls(self.params.stage_controls());
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| self.stage.audition(n, v));
            }
            Instrument::Electra => {
                self.electra
                    .set_controls(self.params.electra_controls(self.soft_pedal));
                self.electra
                    .set_sustain(self.pedal || self.params.electra_sustain.value());
                self.params.keyboard.drain_auditions(range, |n, v| match n {
                    Some(n) => self.electra.audition(n, v),
                    None => self.electra.audition_off(),
                });
            }
            Instrument::Claviset(which) => {
                self.sync_claviset(which);
                let engine = &mut self.clavisets[which as usize];
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| engine.audition(n, v));
            }
            Instrument::Vv64 => {
                self.sync_vv64();
                self.params.keyboard.drain_auditions(range, |n, v| match n {
                    Some(note) => self.vv64.audition(note, v),
                    None => self.vv64.audition_off(),
                });
            }
            Instrument::StereoVibe => {
                self.sync_stereovibe();
                self.params.keyboard.drain_auditions(range, |n, v| match n {
                    Some(note) => self.stereovibe.audition(note, v),
                    None => self.stereovibe.audition_off(),
                });
            }
            Instrument::Road => {
                self.sync_road();
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| self.road.audition(n, v));
            }
            Instrument::Baldwin => {
                self.sync_baldwin();
                self.params.keyboard.drain_auditions(range, |n, v| match n {
                    Some(note) => self.baldwin.audition(note, v),
                    None => self.baldwin.audition_off(),
                });
            }
            Instrument::Mk8 => {
                self.sync_mk8();
                self.params.keyboard.drain_auditions(range, |n, v| match n {
                    Some(note) => self.mk8.audition(note, v),
                    None => self.mk8.audition_off(),
                });
            }
            Instrument::Vibanet => {
                self.sync_vibanet();
                self.params.keyboard.drain_auditions(range, |n, v| match n {
                    Some(note) => self.vibanet.audition(note, v),
                    None => self.vibanet.audition_off(),
                });
            }
            Instrument::Elepian => {
                self.sync_elepian();
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| self.elepian.audition(n, v));
            }
            Instrument::Valente => {
                self.sync_valente();
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| self.valente.audition(n, v));
            }
            Instrument::Vivi => {
                self.sync_vivi();
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| self.vivi.audition(n, v));
            }
            Instrument::Neo => {
                self.sync_neo();
                let keyboard = &mut self.neo.keyboard;
                self.params.keyboard.drain_auditions(range, |n, v| match n {
                    Some(n) => keyboard.audition(n, v),
                    None => keyboard.audition_off(),
                });
            }
            Instrument::Storytone => {
                self.sync_storytone();
                self.params.keyboard.drain_auditions(range, |n, v| match n {
                    Some(n) => self.storytone.audition(n, v),
                    None => self.storytone.audition_off(),
                });
            }
            Instrument::Duo => {
                self.sync_duo_pedals();
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| self.duo.audition(n, v));
            }
            Instrument::Clavinet(m) => {
                use clavinet_d6::panel::Board;
                self.d6.set_board(match m {
                    models::ClavinetModel::D6 => Board::D6,
                    models::ClavinetModel::E7 => Board::E7,
                });
                self.d6.set_power(self.params.clavinet_e7_power.value());
                let p = &self.params.d6;
                let wiring = if p.invert_da.value() {
                    clavinet_d6::Wiring::DaSubtracts
                } else {
                    clavinet_d6::Wiring::DaAdds
                };
                self.d6.set_controls(
                    p.pickup.value().selector(),
                    wiring,
                    p.mask(),
                    self.params.volume.value().into(),
                    if p.mute.value() { 1. } else { 0. },
                );
                self.params
                    .keyboard
                    .drain_auditions(range, |note, vel| match note {
                        Some(n) => self.d6.audition(n, vel),
                        None => self.d6.audition_off(),
                    });
            }
            Instrument::Reed(m) => {
                self.sync_pianet_pedal(m);
                let engine = &mut self.reeds[m as usize];
                use pianet_n::{early::Monitor, Model};
                if matches!(m, Model::C | Model::L) {
                    let monitor = match (m, self.params.early_local_output.value()) {
                        (Model::C, true) => Monitor::Phones,
                        (Model::L, true) => Monitor::Speakers,
                        _ => Monitor::External,
                    };
                    engine.set_early_monitor(monitor);
                }
                if m != pianet_n::Model::T {
                    let (swell, vibrato) = self.params.reed_controls();
                    engine.set_n_controls(swell.value(), vibrato.value());
                }
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| engine.audition(n, v));
            }
            Instrument::Piano(PianoType::Grand) => {
                self.grand.set(self.params.grand_controls());
                self.params
                    .keyboard
                    .drain_auditions(range, |n, v| self.grand.audition(n, v));
            }
        }
        self.sync_eq();
        self.observe_keys(None);
        pleasant_dsp::instrument::render_event_spans(
            self,
            left.len(),
            next,
            NoteEvent::timing,
            |host, event| {
                host.handle_event(event);
                host.observe_keys(Some(event));
            },
            |plugin, span| {
                let (l, r) = (&mut left[span.clone()], &mut right[span]);
                let mut moving = 0;
                while moving < l.len() && pickups.is_moving() {
                    plugin.set_pickups(pickups.frame(true));
                    plugin.render_audio(&mut l[moving..=moving], &mut r[moving..=moving]);
                    moving += 1;
                }
                if moving < l.len() {
                    plugin.render_audio(&mut l[moving..], &mut r[moving..]);
                }
            },
        );
        let slot = params.studio_slot(self.active);
        let setup = params.studio.setup(params.studio.active(slot));
        if self.studio.prepare(slot, setup) {
            self.transition.start(self.engine_rate);
        }
        let gain = output::trim(self.active, self.active_grand) / OUTPUT_VOLUME_REFERENCE;
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.studio.process([*l * gain, *r * gain]);
            let frame = self.transition.apply(frame);
            let volume = self.params.volume.smoothed.next();
            *l = frame[0] * volume;
            *r = frame[1] * volume;
        }
        self.params.keyboard.publish_with_pedal(|| {
            let pads = match self.active {
                Instrument::Reed(m) => self.reeds[m as usize].caught_pads(),
                Instrument::Duo => self.duo.caught_pads(),
                _ => 0,
            };
            self.params.sustain_mod.publish_catches(pads);
            self.display_notes(pads)
        });
    }

    fn set_pickups(&mut self, [gap, bridge, reed, pad, alignment]: [f32; 5]) {
        match self.active {
            Instrument::Piano(_) => {}
            Instrument::Clavinet(_) => self.d6.set_pickup_distance_mm(gap.into(), bridge.into()),
            Instrument::Claviset(which) => {
                self.clavisets[which as usize].set_pickup_distance_mm(gap)
            }
            Instrument::Electra => self.electra.set_pickup_gap_mm(gap.into()),
            Instrument::Duo => {
                self.duo
                    .set_pickup_distance_mm(gap.into(), bridge.into(), reed.into());
                self.duo.set_pad_release_noise(pad.into());
            }
            Instrument::Reed(m) => {
                self.reeds[m as usize].set_pickup_distance_mm(gap);
                if !m.is_cembalet() {
                    self.reeds[m as usize].set_pad_release(pad);
                }
            }
            Instrument::Storytone => self.storytone.set_pickup_gap_mm(gap.into()),
            Instrument::Neo => self.neo.keyboard.set_pickup_gap_mm(gap.into()),
            Instrument::Elepian => {
                self.elepian.set_pickup_distance_mm(gap);
                self.elepian.set_controls(pianet_n::elepian::Controls {
                    alignment_mm: alignment.into(),
                    ..self.params.elepian.controls()
                });
            }
            Instrument::Vv64 => self.vv64.set_pickup_gap_mm(gap.into()),
            Instrument::StereoVibe => self.stereovibe.set_pickup_gap_mm(gap.into()),
            Instrument::Road => {
                self.road
                    .set_pickup_distance_mm([gap.into(), bridge.into(), reed.into()])
            }
            Instrument::Baldwin => self.baldwin.set_pickup_position_mm(gap.into()),
            Instrument::Mk8 => self.mk8.set_pickup_gap_mm(gap.into()),
            Instrument::Vibanet => self
                .vibanet
                .set_pickup_distance_mm(gap.into(), bridge.into()),
            Instrument::Valente => self.valente.set_pickup_distance_mm(gap),
            Instrument::Vivi => self.vivi.set_pickup_distance_mm(gap),
        }
    }

    fn render_audio(&mut self, l: &mut [f32], r: &mut [f32]) {
        match self.active {
            Instrument::Piano(PianoType::Wurli) => {
                self.engine.render(l);
                self.finish_output(l);
            }
            Instrument::Piano(PianoType::Stage) => {
                self.stage.render_stereo(l, r);
                return;
            }
            Instrument::Duo => self.duo.render(l),
            Instrument::StereoVibe => {
                self.stereovibe.render_stereo(l, r);
                return;
            }
            Instrument::Road => {
                let target = f64::from(self.params.road.board.value());
                let board_step = 44100. / (128. * f64::from(self.engine_rate));
                for y in l.iter_mut() {
                    let o = self.road.next_outputs();
                    self.road_board_mix +=
                        (target - self.road_board_mix).clamp(-board_step, board_step);
                    let board = o.board_m_s * 0.5127;
                    *y = (o.jack_v + self.road_board_mix * (board - o.jack_v)) as f32;
                }
            }
            Instrument::Mk8 => {
                self.mk8.render_stereo(l, r);
                return;
            }
            Instrument::Piano(PianoType::Grand) => {
                for (l, r) in l.iter_mut().zip(r) {
                    [*l, *r] = self.grand.sample();
                }
                return;
            }
            Instrument::Claviset(which) => self.clavisets[which as usize].render(l),
            Instrument::Reed(m) => self.reeds[m as usize].render(l),
            Instrument::Vv64 => self.vv64.render(l),
            Instrument::Baldwin => self.baldwin.render(l),
            Instrument::Vibanet => self.vibanet.render(l),
            Instrument::Elepian => self.elepian.render(l),
            Instrument::Valente => self.valente.render(l),
            Instrument::Vivi => self.vivi.render(l),
            Instrument::Neo => self.neo.render(l),
            Instrument::Storytone => self.storytone.render(l),
            Instrument::Electra => self.electra.render(l),
            Instrument::Clavinet(_) => self.d6.render(l),
        }
        r.copy_from_slice(l);
    }

    fn held_notes(&self) -> u128 {
        instrument_table!(self, held)
    }

    fn finish_output(&mut self, output: &mut [f32]) {
        let alignment = util::db_to_gain(OUTPUT_ALIGNMENT_DB);
        for s in output.iter_mut() {
            *s *= alignment;
        }
        self.finish.process(output, self.params.rail_sag.value());
    }

    fn latency(&self) -> u32 {
        self.params.instrument().latency()
    }
}

// Scanning a plugin only needs its parameters. Instrument storage is constructed
// at the negotiated rate before the first audio callback.
pub struct OpenWurliUi {
    state: HostState,
}
enum HostState {
    Uninitialized(Arc<OpenWurliUiParams>),
    Ready(Box<PianoHost>),
}
impl Default for OpenWurliUi {
    fn default() -> Self {
        Self {
            state: HostState::Uninitialized(Arc::new(OpenWurliUiParams::default())),
        }
    }
}
impl OpenWurliUi {
    fn parameters(&self) -> &Arc<OpenWurliUiParams> {
        match &self.state {
            HostState::Uninitialized(params) => params,
            HostState::Ready(host) => &host.params,
        }
    }
}
impl Plugin for OpenWurliUi {
    const NAME: &'static str = "Electric Pianos";
    const VENDOR: &'static str = "Fergler";
    const URL: &'static str = "https://github.com/Ferglerz/rust-audio-plugins";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.parameters().clone()
    }

    fn filter_state(state: &mut PluginState) {
        use nih_plug::wrapper::state::ParamValue;
        studio::validate_state(state);
        state.params.remove("cpu_mode");
        state.params.remove("grand_frame_ring");
        regulation::restore_missing(state);
        sustain_mod::Settings::restore_missing(state);
        // A preset saved before the new output paths can be loaded over an
        // instance with either path enabled.
        pleasant_plugin::backfill_state(
            state,
            &[
                ("age", ParamValue::F32(0.)),
                ("stage_peterson", ParamValue::Bool(false)),
                ("stage_peterson_hz", ParamValue::F32(5.)),
                ("stage_peterson_depth", ParamValue::F32(0.7)),
                ("stage_peterson_volume", ParamValue::F32(1.)),
                ("stage_peterson_bass", ParamValue::F32(0.5)),
                ("stage_peterson_treble", ParamValue::F32(0.5)),
                ("model_bank", ParamValue::String("original".into())),
                ("electra_enable", ParamValue::Bool(false)),
                ("claviset_model", ParamValue::String("off".into())),
                ("vv64_enable", ParamValue::Bool(false)),
                ("stereovibe_enable", ParamValue::Bool(false)),
                ("road_enable", ParamValue::Bool(false)),
                ("baldwin_enable", ParamValue::Bool(false)),
                ("mk8_enable", ParamValue::Bool(false)),
                ("mk8_fx_fitted", ParamValue::Bool(false)),
                ("vibanet_enable", ParamValue::Bool(false)),
                ("elepian_enable", ParamValue::Bool(false)),
                ("valente_enable", ParamValue::Bool(false)),
                ("vivi_enable", ParamValue::Bool(false)),
                ("neo_enable", ParamValue::Bool(false)),
                ("storytone_enable", ParamValue::Bool(false)),
                ("duo_enable", ParamValue::Bool(false)),
                ("clavinet_model", ParamValue::String("d6".into())),
                ("early_reed_model", ParamValue::String("pianet_n".into())),
                ("pianet_revision", ParamValue::String("n".into())),
                ("clavinet_e7_power", ParamValue::Bool(true)),
                ("grand_model", ParamValue::String("cp80".into())),
                ("stage_panel_vol", ParamValue::F32(1.)),
                (
                    "stage_cable_pf",
                    ParamValue::F32(stage73::circuit::DEFAULT_CABLE_PF as f32),
                ),
                ("piano_type", ParamValue::String("wurli".into())),
            ],
        );
        // NIH-plug restores plain floats without clamping them to the range.
        if let Some(nih_plug::wrapper::state::ParamValue::F32(drive)) =
            state.params.get_mut("pickup_drive")
        {
            *drive = drive.clamp(0.5, params::PICKUP_DRIVE_MAX);
        }
        // A previous preset can be restored over an already voiced instance.
        let height = state
            .params
            .entry("pickup_height".into())
            .or_insert(ParamValue::F32(0.0));
        let limit = openwurli_dsp::pickup::MAX_HEIGHT_TRIM_MM as f32;
        *height = match height {
            ParamValue::F32(mm) if mm.is_finite() => ParamValue::F32(mm.clamp(-limit, limit)),
            _ => ParamValue::F32(0.0),
        };
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        let rate = buffer_config.sample_rate;
        if !(22050.0..=384000.0).contains(&rate) {
            return false;
        }
        self.parameters()
            .display_rate
            .store(rate.round() as u32, std::sync::atomic::Ordering::Relaxed);
        if !matches!(&self.state, HostState::Ready(host) if host.engine_rate == rate) {
            self.state =
                HostState::Ready(Box::new(PianoHost::new(self.parameters().clone(), rate)));
        }
        let HostState::Ready(host) = &mut self.state else {
            return false;
        };
        host.select(host.params.instrument());
        host.stage.set_controls(host.params.stage_controls());
        host.grand.set(host.params.grand_controls());
        _context.set_latency_samples(host.latency());
        host.inactive_wurli_settled = false;
        host.engine
            .ensure_buffer_capacity(buffer_config.max_buffer_size as usize);
        host.sync_params();
        host.strike_cache_job = host.engine.use_shared_strike_cache();
        self.reset();
        true
    }

    fn deactivate(&mut self) {
        if let HostState::Ready(host) = &mut self.state {
            host.strike_cache_job = None;
        }
    }

    fn reset(&mut self) {
        let HostState::Ready(host) = &mut self.state else {
            return;
        };
        let wurli = Instrument::Piano(PianoType::Wurli);
        // Inactive engines pick up the new generation on their next block.
        host.wear_reset = host.wear_reset.wrapping_add(1);
        let inactive = host.active != wurli && host.params.instrument() != wurli;
        // An inactive Wurli receives neither audio nor controls. Its first reset
        // clears the previous performance and leaves the analog circuits settled.
        if !inactive || !host.inactive_wurli_settled {
            host.engine.reset();
            host.inactive_wurli_settled = inactive;
        }
        // A transport reset may follow an era or panel change before the
        // next audio block. Start from the requested circuit, without ramping
        // across the first attack from the previous piano's settings.
        match host.active {
            Instrument::Piano(PianoType::Stage) => {
                host.stage.set_controls(host.params.stage_controls())
            }
            Instrument::Piano(PianoType::Grand) => host.grand.set(host.params.grand_controls()),
            _ => {}
        }
        host.reset_selected_piano();
        host.road_board_mix = f64::from(host.params.road.board.value());
        host.expression = None;
        host.soft_pedal = false;
        host.bass_pedal = false;
        host.params
            .electra_pedals
            .store(0, std::sync::atomic::Ordering::Relaxed);
        host.transition = Default::default();
        host.studio.reset();
        host.key_display = Default::default();
        host.pedal = false;
        host.params.sustain_mod.update_midi(false);
        host.params.sustain_mod.publish_catches(0);
        host.finish.reset();
        host.params.keyboard.publish(|| 0);
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        ui::create(self.parameters().clone())
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let _denormal_guard = pleasant_rt::DenormalGuard::enter();
        let HostState::Ready(host) = &mut self.state else {
            return ProcessStatus::Normal;
        };
        if host.active != host.params.instrument() {
            context.set_latency_samples(host.latency());
        }
        let [left, right, ..] = buffer.as_slice() else {
            return ProcessStatus::Normal;
        };
        host.render_stereo(left, right, || context.next_event());
        let ringing = instrument_table!(host, ringing);
        let tail = if host.active == Instrument::Piano(PianoType::Grand) {
            16384
        } else {
            0
        };
        pleasant_plugin::output_status(ringing, tail.max(host.studio.tail_samples()))
    }
}

impl ClapPlugin for OpenWurliUi {
    const CLAP_ID: &'static str = "com.fergler.openwurli-ui";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("OpenWurli, Stage 73, Electric Grand, Clavinet, Pianet and Cembalet");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Custom("electric-piano"),
    ];
}

impl Vst3Plugin for OpenWurliUi {
    const VST3_CLASS_ID: [u8; 16] = *b"FergOpenWurliUI_";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_clap!(OpenWurliUi);
// Upstream's Rust 1.99 compatibility allowance for the framework's VST3
// export macro; keep it scoped to the export rather than the whole crate.
#[allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]
mod vst3_export {
    use super::*;
    nih_export_vst3!(OpenWurliUi);
}

#[cfg(test)]
mod tests;
