mod assets;
mod audio_rate;
mod effects;
mod engine;
mod filters;
mod formula;
mod generators;
mod modulation;
mod morph;
mod params;
mod patch;
mod performance;
mod program;
mod spectrum;
mod studio;
mod timing;
mod ui;
mod unison;
mod voice;
mod waves;

use engine::Frame;
use nih_plug::prelude::*;
use params::Controls;
use parking_lot::RwLock;
use pleasant_ui::playable_keyboard::KeyboardLink;
use std::sync::Arc;

#[derive(Default)]
struct Monitor {
    learn: std::sync::atomic::AtomicUsize,
    keyboard: Arc<KeyboardLink>,
    frame: RwLock<Frame>,
    trace: RwLock<ui::scope::Trace>,
    preview: RwLock<Option<morph::Preview>>,
}

#[derive(Default)]
struct Tableau {
    controls: Arc<Controls>,
    monitor: Arc<Monitor>,
    synth: Option<Box<engine::Engine>>,
}

impl Plugin for Tableau {
    const NAME: &'static str = "Tableau";
    const VENDOR: &'static str = "Fergler";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn filter_state(state: &mut PluginState) {
        // Never apply an unrelated host layout, even on a reused instance.
        if state.version != Self::VERSION || !state.fields.contains_key("t32_scenes") {
            let clean = Controls::default();
            state.params.clear();
            for (id, ptr, _) in clean.param_map() {
                use nih_plug::prelude::ParamPtr;
                use nih_plug::wrapper::state::ParamValue;
                let value = unsafe {
                    match ptr {
                        ParamPtr::BoolParam(p) => ParamValue::Bool((*p).value()),
                        ParamPtr::IntParam(p) => ParamValue::I32((*p).value()),
                        ParamPtr::FloatParam(p) => ParamValue::F32((*p).value()),
                        _ => continue,
                    }
                };
                state.params.insert(id, value);
            }
            state.fields = clean.serialize_fields();
            state.version = Self::VERSION.into();
        } else if !state.params.contains_key("t32_v_417") {
            // Old 0.32 instances stored Live separately from the scene bank.
            // Initialise all appended controls, including on reused instances.
            use nih_plug::wrapper::state::ParamValue;
            use patch::*;
            let initial = Patch::default();
            for &key in &DESTINATIONS[ORIGINAL_N..] {
                let src = variation_key(key);
                let mut add = |prefix: &str, default: f32| {
                    let source = format!("{prefix}_{}", CHANNEL[src] + 1);
                    let value = match state.params.get(&source) {
                        Some(ParamValue::F32(n)) if src != key => *n,
                        _ => default,
                    };
                    state.params.insert(
                        format!("{prefix}_{}", CHANNEL[key] + 1),
                        ParamValue::F32(value),
                    );
                };
                add("t32_v", initial.knobs[key]);
                for s in 1..=SOURCES.len() {
                    add(&format!("t32_d_{s}"), 0.);
                }
            }
        }
    }

    fn params(&self) -> Arc<dyn Params> {
        self.controls.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        ui::create(self.controls.clone(), self.monitor.clone())
    }

    fn initialize(
        &mut self,
        _: &AudioIOLayout,
        config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        if !config.sample_rate.is_finite() || config.sample_rate < 8000. {
            return false;
        }
        self.synth = Some(Box::new(engine::Engine::new(config.sample_rate)));
        context.set_latency_samples(engine::LATENCY as u32);
        true
    }

    fn reset(&mut self) {
        if let Some(engine) = self.synth.as_mut() {
            engine.reset();
        }
        self.monitor.keyboard.publish(|| 0);
        if let Some(mut trace) = self.monitor.trace.try_write() {
            trace.clear();
        }
        if let Some(mut frame) = self.monitor.frame.try_write() {
            *frame = Frame::default();
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let Some(synth) = self.synth.as_mut() else {
            return ProcessStatus::Normal;
        };
        let controls = &self.controls;
        // Never wait for an editor edit or host state save. Keep the last
        // complete target and retry on the next processing boundary.
        let preview = self
            .monitor
            .preview
            .try_read()
            .map_or(synth.preview, |v| *v);
        synth.settings.bpm = context
            .transport()
            .tempo
            .filter(|n| n.is_finite() && *n > 0.)
            .unwrap_or(120.)
            .min(999.) as f32;
        controls.update_engine(synth, preview);
        let keyboard = &self.monitor.keyboard;

        let Some((left, other)) = buffer.as_slice().split_first_mut() else {
            return ProcessStatus::Normal;
        };
        let library = controls.library.try_read();
        let fallback = assets::Library::default();
        let library = library.as_deref().unwrap_or(&fallback);
        synth.select_structure(library);
        keyboard.drain_auditions(0..=127, |key, velocity| {
            synth.audition(key, velocity);
        });
        pleasant_dsp::instrument::render_event_spans(
            synth,
            left.len(),
            || context.next_event(),
            NoteEvent::timing,
            |s, e| match *e {
                NoteEvent::NoteOn {
                    note,
                    velocity,
                    channel,
                    voice_id,
                    ..
                } if velocity > 0. => {
                    keyboard.attack(note);
                    s.note_on(channel, note, velocity, voice_id);
                }
                NoteEvent::NoteOn {
                    note,
                    channel,
                    voice_id,
                    ..
                }
                | NoteEvent::NoteOff {
                    note,
                    channel,
                    voice_id,
                    ..
                } => s.note_off(channel, note, voice_id, false),
                NoteEvent::Choke {
                    note,
                    channel,
                    voice_id,
                    ..
                } => s.note_off(channel, note, voice_id, true),
                NoteEvent::MidiChannelPressure {
                    channel, pressure, ..
                } => s.pressure(channel, pressure),
                NoteEvent::PolyPressure {
                    channel,
                    note,
                    voice_id,
                    pressure,
                    ..
                } => s.expression(
                    channel,
                    note,
                    voice_id,
                    performance::Expression::Pressure(pressure),
                ),
                NoteEvent::PolyBrightness {
                    channel,
                    note,
                    voice_id,
                    brightness,
                    ..
                } => s.expression(
                    channel,
                    note,
                    voice_id,
                    performance::Expression::Slide(brightness),
                ),
                NoteEvent::PolyTuning {
                    channel,
                    note,
                    voice_id,
                    tuning,
                    ..
                } => s.expression(
                    channel,
                    note,
                    voice_id,
                    performance::Expression::Pitch(tuning),
                ),
                NoteEvent::MidiPitchBend { channel, value, .. } => s.bend(channel, value),
                NoteEvent::MidiCC {
                    channel, cc, value, ..
                } => {
                    use std::sync::atomic::Ordering;
                    if cc < 120 && self.monitor.learn.load(Ordering::Relaxed) != 0 {
                        if let Some(mut d) = controls.design.try_write() {
                            let slot = self.monitor.learn.swap(0, Ordering::Relaxed);
                            if let Some(v) = d.midi.get_mut(slot.wrapping_sub(1)) {
                                *v = cc + 1;
                            }
                        }
                    }
                    s.cc(channel, cc, value)
                }
                _ => (),
            },
            |s, span| {
                if let Some(right) = other.first_mut() {
                    s.render(library, span, |i, pair| [left[i], right[i]] = pair);
                } else {
                    s.render(library, span, |i, [l, r]| left[i] = 0.5 * (l + r));
                }
            },
        );
        keyboard.publish(|| synth.held());
        if controls.editor.is_open() {
            if let Some(mut trace) = self.monitor.trace.try_write() {
                let right = other.first().map_or(&left[..], |r| &r[..]);
                for (&l, &r) in left.iter().zip(right) {
                    trace.push([l, r]);
                }
            }
            if let Some(mut frame) = self.monitor.frame.try_write() {
                *frame = synth.frame();
                frame.sample_position = synth.sample_position();
            }
        }
        if synth.active() {
            ProcessStatus::KeepAlive
        } else {
            ProcessStatus::Normal
        }
    }
}

impl ClapPlugin for Tableau {
    const CLAP_ID: &'static str = "com.fergler.tableau";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Multi-engine synthesizer with scene morphing");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
        ClapFeature::Mono,
    ];
}
impl Vst3Plugin for Tableau {
    const VST3_CLASS_ID: [u8; 16] = *b"FerglerTableau01";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_clap!(Tableau);
nih_export_vst3!(Tableau);

#[cfg(all(test, not(feature = "debug-alloc")))]
mod contract {
    pleasant_test::audio_contract!(super::Tableau);
}

#[cfg(test)]
mod tests;
