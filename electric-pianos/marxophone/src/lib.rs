//! Marxophone: a fretless zither played with reiterating leaf-spring hammers.
mod engine;
mod scale;
mod ui;

use engine::Engine;
use nih_plug::midi::control_change;
use nih_plug::prelude::*;
use nih_plug_vizia::ViziaState;
use pleasant_ui::playable_keyboard::KeyboardLink;
use scale::{MELODY_HIGH, MELODY_LOW};
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use std::sync::Arc;

#[derive(Params)]
pub struct Parameters {
    pub keyboard: Arc<KeyboardLink>,
    pub chords: Arc<AtomicU8>,
    pub hammer_note: Arc<AtomicU8>,
    pub hammer_x: Arc<AtomicU32>,
    #[persist = "editor-state"]
    pub editor: Arc<ViziaState>,
    #[id = "level"]
    pub level: FloatParam,
    #[id = "spring"]
    pub spring: FloatParam,
    #[id = "strike"]
    pub strike: FloatParam,
    #[id = "bend"]
    pub bend: FloatParam,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            keyboard: Arc::default(),
            chords: Arc::new(AtomicU8::new(0)),
            hammer_note: Arc::new(AtomicU8::new(MELODY_LOW)),
            hammer_x: Arc::new(AtomicU32::new((-0.008f32).to_bits())),
            editor: ViziaState::new_screen_sized("Marxophone", || {
                (ui::SIZE.0 as u32, ui::SIZE.1 as u32)
            }),
            level: percent("Level", 0.75),
            spring: percent("Spring", 0.5),
            strike: percent("Strike", 0.5),
            bend: FloatParam::new("Bend", 2., FloatRange::Linear { min: 0., max: 12. })
                .with_step_size(0.1)
                .with_unit(" st"),
        }
    }
}

fn percent(name: &'static str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0., max: 1. })
        .with_unit(" %")
        .with_value_to_string(formatters::v2s_f32_percentage(0))
        .with_string_to_value(formatters::s2v_f32_percentage())
}

pub struct Marxophone {
    params: Arc<Parameters>,
    engine: Engine,
}

impl Default for Marxophone {
    fn default() -> Self {
        Self {
            params: Arc::default(),
            engine: Engine::new(44_100.),
        }
    }
}

impl Marxophone {
    fn controls(&mut self) {
        self.engine.set_controls(
            f64::from(self.params.level.value()),
            f64::from(self.params.spring.value()),
            f64::from(self.params.strike.value()),
            f64::from(self.params.bend.value()),
        );
    }

    fn handle(&mut self, event: NoteEvent<()>) {
        match event {
            NoteEvent::NoteOn {
                channel,
                note,
                velocity,
                voice_id,
                ..
            } => {
                if velocity > 0. && (MELODY_LOW..=MELODY_HIGH).contains(&note) {
                    self.params.keyboard.attack(note);
                }
                self.engine.note_on(channel, note, velocity, voice_id);
            }
            NoteEvent::NoteOff { note, .. } if note > 127 => self.engine.release_all(),
            NoteEvent::NoteOff {
                channel,
                note,
                voice_id,
                ..
            } => self.engine.note_off(channel, note, voice_id),
            NoteEvent::Choke { note, .. } if note > 127 => self.engine.choke_all(),
            NoteEvent::Choke { note, .. } => self.engine.choke_note(note),
            NoteEvent::PolyPressure {
                channel,
                note,
                pressure,
                voice_id,
                ..
            } => self.engine.poly_pressure(channel, note, voice_id, pressure),
            NoteEvent::MidiChannelPressure {
                channel, pressure, ..
            } => self.engine.channel_pressure(channel, pressure),
            NoteEvent::PolyTuning {
                channel,
                note,
                tuning,
                voice_id,
                ..
            } => self.engine.poly_tuning(channel, note, voice_id, tuning),
            NoteEvent::PolyBrightness {
                channel,
                note,
                brightness,
                voice_id,
                ..
            } => self
                .engine
                .poly_brightness(channel, note, voice_id, brightness),
            NoteEvent::PolyExpression {
                channel,
                note,
                expression,
                voice_id,
                ..
            } => self
                .engine
                .poly_expression(channel, note, voice_id, expression),
            NoteEvent::MidiPitchBend { channel, value, .. } => self.engine.bend(channel, value),
            NoteEvent::MidiCC {
                cc: control_change::DAMPER_PEDAL,
                value,
                ..
            } => self.engine.sustain(value >= 0.5),
            NoteEvent::MidiCC {
                cc: control_change::RESET_ALL_CONTROLLERS,
                ..
            } => {
                self.engine.sustain(false);
                self.engine.bend_reset();
            }
            NoteEvent::MidiCC {
                cc: control_change::ALL_SOUND_OFF,
                ..
            } => self.engine.choke_all(),
            NoteEvent::MidiCC { cc: 123..=127, .. } => self.engine.release_all(),
            _ => {}
        }
    }
}

impl Plugin for Marxophone {
    const NAME: &'static str = "Marxophone";
    const VENDOR: &'static str = "Fergler";
    const URL: &'static str = "https://github.com/Ferglerz/rust-audio-plugins";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        ui::create(self.params.clone())
    }

    fn initialize(
        &mut self,
        _: &AudioIOLayout,
        config: &BufferConfig,
        ctx: &mut impl InitContext<Self>,
    ) -> bool {
        if !config.sample_rate.is_finite()
            || config.sample_rate < 22_050.
            || config.sample_rate > 384_000.
        {
            return false;
        }
        self.engine = Engine::new(f64::from(config.sample_rate));
        self.controls();
        self.engine.reset();
        ctx.set_latency_samples(0);
        true
    }

    fn reset(&mut self) {
        self.engine.reset();
        self.params.keyboard.publish(|| 0);
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _: &mut AuxiliaryBuffers,
        ctx: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        self.controls();
        self.params
            .keyboard
            .drain_auditions(MELODY_LOW..=MELODY_HIGH, |note, velocity| {
                self.engine.audition(note, velocity);
            });
        let bits = self.params.chords.swap(0, Ordering::Relaxed);
        for group in 0..4 {
            if bits & (1 << group) != 0 {
                self.engine.strum(group);
            }
        }
        let frames = buffer.samples();
        let [left, right, ..] = buffer.as_slice() else {
            return ProcessStatus::Normal;
        };
        pleasant_dsp::instrument::render_event_spans(
            self,
            frames,
            || ctx.next_event(),
            NoteEvent::timing,
            |plugin, event| plugin.handle(*event),
            |plugin, span| {
                for (l, r) in left[span.clone()].iter_mut().zip(&mut right[span]) {
                    [*l, *r] = plugin.engine.sample();
                }
            },
        );
        let (note, x) = self.engine.hammer();
        self.params.hammer_note.store(note, Ordering::Relaxed);
        self.params.hammer_x.store(x.to_bits(), Ordering::Relaxed);
        self.params.keyboard.publish(|| self.engine.pressed());
        if self.engine.sounding() {
            ProcessStatus::KeepAlive
        } else {
            ProcessStatus::Tail(16_384)
        }
    }
}

impl ClapPlugin for Marxophone {
    const CLAP_ID: &'static str = "com.fergler.marxophone";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Physically modeled Marxophone with per-note pitch, pressure, and brightness");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::Instrument, ClapFeature::Synthesizer];
}

impl Vst3Plugin for Marxophone {
    const VST3_CLASS_ID: [u8; 16] = *b"FergMarxophone01";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_clap!(Marxophone);
#[allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]
mod vst3_export {
    use super::*;
    nih_export_vst3!(Marxophone);
}
