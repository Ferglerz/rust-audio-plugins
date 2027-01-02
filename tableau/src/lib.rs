mod assets;
mod audio_rate;
mod biosphere;
mod chord;
mod effects;
mod engine;
mod filters;
mod formula;
mod generators;
mod input;
mod modulation;
mod morph;
mod params;
mod patch;
mod performance;
mod playback;
mod prob_excite;
mod program;
mod spectral_pad;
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
use parking_lot::{Mutex, RwLock};
use pleasant_ui::playable_keyboard::KeyboardLink;
use std::sync::Arc;

#[derive(Default)]
struct Monitor {
    sc_listen: std::sync::atomic::AtomicBool,
    learn: std::sync::atomic::AtomicUsize,
    orbit_phase_reset: std::sync::atomic::AtomicU64,
    orbit_manual: RwLock<Option<[f32; 2]>>,
    histories: RwLock<[Option<Arc<input::CaptureHistory>>; 2]>,
    retired_library: Mutex<Option<assets::Library>>,
    keyboard: Arc<KeyboardLink>,
    wheels: Mutex<[Option<f32>; 2]>,
    frame: RwLock<Frame>,
    trace: RwLock<ui::scope::Trace>,
    preview: RwLock<Option<morph::Preview>>,
}

#[derive(Default)]
pub struct Tableau {
    controls: Arc<Controls>,
    monitor: Arc<Monitor>,
    synth: Option<playback::Playback>,
}

impl Plugin for Tableau {
    const NAME: &'static str = "Tableau";
    const VENDOR: &'static str = "Fergler";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            aux_input_ports: &[new_nonzero_u32(2)],
            names: PortNames {
                layout: Some("Stereo + Aux"),
                main_input: Some("Main In"),
                main_output: Some("Main Out"),
                aux_inputs: &["Aux / Sidechain"],
                ..PortNames::const_default()
            },
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_output_channels: NonZeroU32::new(2),
            aux_input_ports: &[new_nonzero_u32(2)],
            names: PortNames {
                layout: Some("Synth + Sidechain"),
                aux_inputs: &["Aux / Sidechain"],
                ..PortNames::const_default()
            },
            ..AudioIOLayout::const_default()
        },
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

    fn task_executor(&mut self) -> TaskExecutor<Self> {
        let monitor = self.monitor.clone();
        Box::new(move |()| {
            let library = monitor.retired_library.lock().take();
            drop(library);
        })
    }

    fn filter_state(state: &mut PluginState) {
        // Never apply an unrelated host layout, even on a reused instance.
        if state.version != Self::VERSION || !state.fields.contains_key("t48_scenes") {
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
        layout: &AudioIOLayout,
        config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        if !config.sample_rate.is_finite() || config.sample_rate < 8000. {
            return false;
        }
        let mut synth = playback::Playback::new(
            config.sample_rate,
            layout.main_input_channels.is_some(),
            !layout.aux_input_ports.is_empty(),
        );
        synth.publish_histories(&self.monitor);
        {
            let mut frame = self.monitor.frame.write();
            frame.clear();
            frame.has_main_input = synth.current.input.has_main;
            frame.has_aux_input = synth.current.input.has_aux;
        }
        self.synth = Some(synth);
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
            frame.clear();
            if let Some(synth) = &self.synth {
                frame.has_main_input = synth.current.input.has_main;
                frame.has_aux_input = synth.current.input.has_aux;
            }
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let Some(synth) = self.synth.as_mut() else {
            return ProcessStatus::Normal;
        };
        let controls = &self.controls;
        // Never wait for an editor edit or host state save. Keep the last
        // complete target and retry on the next processing boundary.
        let bpm = context
            .transport()
            .tempo
            .map(pleasant_dsp::tempo::valid_bpm)
            .unwrap_or(120.)
            .min(999.) as f32;
        if synth.update(controls, &self.monitor, bpm) {
            context.execute_background(());
        }
        let keyboard = &self.monitor.keyboard;

        let aux_slices: Option<(&[f32], &[f32])> = aux.inputs.first().and_then(|b| {
            let s = b.as_slice_immutable();
            match s.len() {
                n if n >= 2 => Some((&s[0][..], &s[1][..])),
                1 => Some((&s[0][..], &s[0][..])),
                _ => None,
            }
        });
        let Some((left, other)) = buffer.as_slice().split_first_mut() else {
            return ProcessStatus::Normal;
        };
        if let Some(mut pending) = self.monitor.wheels.try_lock() {
            let wheels = std::mem::take(&mut *pending);
            drop(pending);
            if wheels != [None; 2] {
                for engine in synth.engines() {
                    engine.play_wheels(wheels);
                }
            }
        }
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
                    s.current.note_on(channel, note, velocity, voice_id);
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
                } => s.engines().for_each(|engine| engine.pressure(channel, pressure)),
                NoteEvent::PolyPressure {
                    channel,
                    note,
                    voice_id,
                    pressure,
                    ..
                } => s.engines().for_each(|engine| engine.expression(
                    channel,
                    note,
                    voice_id,
                    performance::Expression::Pressure(pressure),
                )),
                NoteEvent::PolyBrightness {
                    channel,
                    note,
                    voice_id,
                    brightness,
                    ..
                } => s.engines().for_each(|engine| engine.expression(
                    channel,
                    note,
                    voice_id,
                    performance::Expression::Slide(brightness),
                )),
                NoteEvent::PolyTuning {
                    channel,
                    note,
                    voice_id,
                    tuning,
                    ..
                } => s.engines().for_each(|engine| engine.expression(
                    channel,
                    note,
                    voice_id,
                    performance::Expression::Pitch(tuning),
                )),
                NoteEvent::MidiPitchBend { channel, value, .. } => {
                    s.engines().for_each(|engine| engine.bend(channel, value))
                }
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
                    s.engines().for_each(|engine| engine.cc(channel, cc, value))
                }
                _ => (),
            },
            |s, span| {
                let has_main = s.current.input.has_main;
                let mut main_in = [[0.; 2]; engine::CONTROL];
                let mut aux_in = [[0.; 2]; engine::CONTROL];
                let mut block = [[0.; 2]; engine::CONTROL];
                let mut start = span.start;
                if let Some(right) = other.first_mut() {
                    while start < span.end {
                        let n = (span.end - start).min(s.remaining());
                        for offset in 0..n {
                            let i = start + offset;
                            main_in[offset] = if has_main {
                                [left[i], right[i]]
                            } else {
                                [0.; 2]
                            };
                            aux_in[offset] = aux_slices.map_or([0.; 2], |(al, ar)| [al[i], ar[i]]);
                        }
                        s.render(&main_in[..n], &aux_in[..n], &mut block[..n]);
                        for (offset, &pair) in block[..n].iter().enumerate() {
                            let i = start + offset;
                            [left[i], right[i]] = pair;
                        }
                        start += n;
                    }
                } else {
                    while start < span.end {
                        let n = (span.end - start).min(s.remaining());
                        for offset in 0..n {
                            let i = start + offset;
                            main_in[offset] = if has_main { [left[i]; 2] } else { [0.; 2] };
                            aux_in[offset] = aux_slices.map_or([0.; 2], |(al, ar)| [al[i], ar[i]]);
                        }
                        s.render(&main_in[..n], &aux_in[..n], &mut block[..n]);
                        for (offset, &[l, r]) in block[..n].iter().enumerate() {
                            left[start + offset] = 0.5 * (l + r);
                        }
                        start += n;
                    }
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
                synth.current.write_frame(&mut frame);
                frame.sample_position = synth.current.sample_position();
            }
        }
        pleasant_plugin::output_status(
            synth.active() || synth.current.settings.design.input.thru != input::ThruMode::Midi,
            0,
        )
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

#[cfg(test)]
mod tests;
