use nih_plug::context::track::{HostTrackHandler, HostTrackUpdate};
use nih_plug::prelude::*;
use std::sync::{atomic::Ordering, Arc};

mod dsp;
mod network;
mod params;
mod spectral;
mod ui;

pub struct Automixer {
    params: Arc<params::AutomixerParams>,
    registration: network::Registration,
    managed_group: bool,
    engine: dsp::Engine,
    vad: pleasant_voice::SpeechVad,
    spectral: spectral::Spectral,
    spectral_mode: bool,
    sample_rate: f32,
    current_mic: Option<usize>,
}

impl Default for Automixer {
    fn default() -> Self {
        let mut instance = Self::new(&Arc::new(network::Network::default()));
        instance.managed_group = true;
        instance
    }
}

impl Automixer {
    fn new(network: &Arc<network::Network>) -> Self {
        let registration = network.register();
        let params = Arc::new(params::AutomixerParams::new(
            network.params.clone(),
            registration.slot().cloned(),
            registration.token,
        ));
        params.bind(&registration, params.requested_group());
        Self {
            current_mic: params.mic_index(),
            params,
            registration,
            managed_group: false,
            engine: dsp::Engine::default(),
            vad: pleasant_voice::SpeechVad::new(48_000.0),
            sample_rate: 48_000.0,
            spectral: spectral::Spectral::new(48_000.0, 512),
            spectral_mode: false,
        }
    }

    fn prepare_group(&mut self, api: PluginApi) {
        if self.managed_group {
            let (name, saved) = self.params.take_requested_group();
            if let Some(registration) =
                network::register_named(api, &name.key, saved, &self.registration)
            {
                self.registration = registration;
            }
            self.params.bind(&self.registration, name);
        }
        if let Some(index) = self.registration.index {
            self.params.prepare_mic_assignment(
                &self.registration.network,
                index,
                self.registration.token,
            );
        }
    }
}

impl Plugin for Automixer {
    const NAME: &'static str = "Automixer";
    const VENDOR: &'static str = "Fergler";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }
    fn host_track_handler(&self) -> Option<HostTrackHandler> {
        let params = self.params.clone();
        let managed = self.managed_group;
        let token = self.registration.token;
        Some(Arc::new(move |update| {
            let membership = params.membership.load();
            if matches!(update, HostTrackUpdate::Prepare) {
                if !managed {
                    if let Some(member) = membership.as_ref() {
                        if let Some(index) = member.index {
                            params.prepare_mic_assignment(&member.network, index, token);
                        }
                    }
                }
                return;
            }
            let mut labels = params.host_labels.lock().unwrap_or_else(|e| e.into_inner());
            match update {
                HostTrackUpdate::Name(name) => {
                    labels.name = name
                        .map(|name| name.trim().to_owned())
                        .filter(|name| !name.is_empty());
                }
                HostTrackUpdate::HardwareInput(input) => labels.input = input,
                HostTrackUpdate::Prepare => unreachable!(),
            }
            let membership = params.membership.load();
            if let Some(member) = membership.as_ref() {
                if let Some(index) = member.index {
                    let slot = &member.network.slots[index];
                    if slot.owner.load(Ordering::Acquire) == member.token {
                        *slot.labels.lock().unwrap_or_else(|e| e.into_inner()) = labels.clone();
                    }
                }
            }
        }))
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        ui::create(self.params.clone())
    }
    fn initialize(
        &mut self,
        layout: &AudioIOLayout,
        config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        self.prepare_group(context.plugin_api());
        self.sample_rate = config.sample_rate;
        self.engine = dsp::Engine::new(config.sample_rate, config.max_buffer_size);
        self.spectral = spectral::Spectral::with_channels(
            config.sample_rate,
            config.max_buffer_size,
            layout
                .main_output_channels
                .map_or(2, |channels| channels.get() as usize),
        );
        self.spectral_mode = !self.registration.network.params.spectral_bypass.value();
        self.vad.set_sample_rate(config.sample_rate as f64);
        let vad_enabled = self.params.mic_index().is_some_and(|mic| {
            self.registration.network.params.assist.value() > 0.0
                && !self.params.bypassed()
                && self.registration.network.params.mics[mic].is_voice()
        });
        self.vad.start_worker_enabled(vad_enabled);
        context.set_latency_samples(if self.spectral_mode {
            spectral::FFT_SIZE as u32
        } else {
            0
        });
        self.reset();
        true
    }
    fn reset(&mut self) {
        self.engine.reset();
        self.spectral.reset();
        self.vad.reset();
        if let Some(slot) = self.registration.slot() {
            slot.withdraw();
            slot.state.store(network::WAITING, Ordering::Relaxed);
        }
    }
    fn deactivate(&mut self) {
        if let Some(slot) = self.registration.slot() {
            slot.withdraw();
            slot.state.store(network::WAITING, Ordering::Relaxed);
        }
        self.vad.set_enabled(false);
    }
    fn process(
        &mut self,
        buffer: &mut Buffer,
        _: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let _denormal_guard = pleasant_rt::DenormalGuard::enter();
        let spectral_mode = !self.registration.network.params.spectral_bypass.value();
        if spectral_mode != self.spectral_mode {
            self.spectral_mode = spectral_mode;
            self.reset();
            context.set_latency_samples(if spectral_mode {
                spectral::FFT_SIZE as u32
            } else {
                0
            });
        }
        let settings = dsp::Settings::from_params(&self.registration.network.params);
        let assigned = self.params.mic_index();
        let mic = assigned.unwrap_or(0);
        let mut spectral_settings =
            spectral::Settings::from_params(&self.registration.network.params, mic);
        if assigned != self.current_mic {
            self.reset();
            self.current_mic = assigned;
        }
        let bypass = self.params.bypassed() || assigned.is_none();
        let voice = self.registration.network.params.mics[mic].is_voice();
        self.engine
            .set_drums(self.registration.network.params.mics[mic].is_drums());
        if bypass {
            if let Some(slot) = self.registration.slot() {
                slot.withdraw();
            }
        }
        self.vad
            .set_enabled(settings.assist > 0.0 && !bypass && voice);
        let samples = buffer.samples();
        let channels = buffer.channels().max(1) as f64;
        let mut next_event = context.next_event();
        for (index, mut frame) in buffer.iter_samples().enumerate() {
            while let Some(event) = next_event {
                if event.timing() > index as u32 {
                    break;
                }
                if let NoteEvent::MidiCC {
                    channel, cc, value, ..
                } = event
                {
                    self.registration.network.params.midi(channel, cc, value);
                }
                context.send_event(event);
                next_event = context.next_event();
            }
            let mut power = 0.0;
            let mut mono = 0.0_f32;
            for sample in frame.iter_mut() {
                if !sample.is_finite() {
                    *sample = 0.0;
                }
                power += (*sample as f64).powi(2);
                if sample.abs() > mono.abs() {
                    mono = *sample;
                }
            }
            self.vad.push_sample(mono.clamp(-16.0, 16.0));
            let power = power / channels;
            if self.engine.analyze(power) {
                if let Some(slot) = self.registration.slot() {
                    self.engine.control(
                        &self.registration.network,
                        slot,
                        mic,
                        if voice { self.vad.speech_env() } else { 0.0 },
                        bypass,
                        voice,
                        settings,
                    );
                }
            }
            let gain = self.engine.gain(settings, voice, bypass);
            if spectral_mode {
                let mut input = [0.0; 2];
                for (ch, sample) in frame.iter_mut().enumerate() {
                    input[ch] = *sample;
                }
                if channels == 1.0 {
                    input[1] = input[0];
                }
                spectral_settings.gain = gain;
                let output = self.spectral.process(
                    input,
                    &self.registration.network,
                    self.registration.slot().map(Arc::as_ref),
                    mic,
                    bypass,
                    spectral_settings,
                );
                for (ch, sample) in frame.iter_mut().enumerate() {
                    *sample = output[ch];
                }
            } else {
                self.engine.analyze_output(power * f64::from(gain).powi(2));
                for sample in frame.iter_mut() {
                    *sample *= gain;
                }
            }
        }
        // Preserve events in empty buffers and any boundary events supplied by the host.
        while let Some(event) = next_event {
            if let NoteEvent::MidiCC {
                channel, cc, value, ..
            } = event
            {
                self.registration.network.params.midi(channel, cc, value);
            }
            context.send_event(event);
            next_event = context.next_event();
        }
        self.vad.end_block(samples as f32 / self.sample_rate);
        if let Some(slot) = self.registration.slot() {
            slot.updated_ms
                .store(self.registration.network.now_ms(), Ordering::Relaxed);
            slot.vad_ready.store(self.vad.ready(), Ordering::Relaxed);
            slot.chorus_mix
                .store(self.engine.chorus_mix.value, Ordering::Relaxed);
        }
        pleasant_plugin::output_status(false, if self.spectral_mode { spectral::FFT_SIZE as u32 } else { 0 })
    }
}

impl ClapPlugin for Automixer {
    const CLAP_ID: &'static str = "com.fergler.automixer";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Linked microphone gain sharing and chorus protection");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Utility,
        ClapFeature::Mono,
        ClapFeature::Stereo,
    ];
}
impl Vst3Plugin for Automixer {
    const VST3_CLASS_ID: [u8; 16] = *b"FerglerAutomixer";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Dynamics];
}
nih_export_clap!(Automixer);
nih_export_vst3!(Automixer);

#[cfg(test)]
mod tests;
