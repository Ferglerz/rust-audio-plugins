mod analysis;
mod engine;
mod harmony;
mod image;
mod linger;
mod link;
mod memory;
mod params;
mod phrase;
mod space;
mod ui;

use engine::{Engine, History, Settings, ROWS};
use nih_plug::prelude::*;
use params::AfterimageParams;
use std::sync::Arc;

pub struct Afterimage {
    params: Arc<AfterimageParams>,
    history: Arc<History>,
    engine: Option<Engine>,
}
fn flush_tiny(x: f32) -> f32 {
    pleasant_dsp::flush_below_f32(x, 1e-20)
}

impl Default for Afterimage {
    fn default() -> Self {
        Self {
            params: Arc::default(),
            history: Arc::new(History::new(ROWS)),
            engine: None,
        }
    }
}
const fn layout(channels: u32) -> AudioIOLayout {
    AudioIOLayout {
        main_input_channels: NonZeroU32::new(channels),
        main_output_channels: NonZeroU32::new(channels),
        ..AudioIOLayout::const_default()
    }
}

impl Plugin for Afterimage {
    const NAME: &'static str = "Afterimage";
    const VENDOR: &'static str = "Fergler";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[layout(2), layout(1)];
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();
    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }
    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        ui::create(self.params.clone(), self.history.clone())
    }
    fn initialize(
        &mut self,
        layout: &AudioIOLayout,
        config: &BufferConfig,
        _: &mut impl InitContext<Self>,
    ) -> bool {
        let mut engine = Engine::new(config.sample_rate, self.history.clone());
        let connected = engine.reconnect(self.engine.as_mut());
        self.params.link_full.store(!connected, std::sync::atomic::Ordering::Release);
        engine.mono_output = layout.main_output_channels == NonZeroU32::new(1);
        self.engine = Some(engine);
        true
    }
    fn reset(&mut self) {
        if let Some(engine) = &mut self.engine {
            engine.reset();
        }
    }
    fn process(
        &mut self,
        buffer: &mut Buffer,
        _: &mut AuxiliaryBuffers,
        _: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let _denormal_guard = pleasant_rt::DenormalGuard::enter();
        let Some(engine) = &mut self.engine else {
            return ProcessStatus::Normal;
        };
        engine.set_metering(self.params.editor.is_open());
        let focus = self.params.focus.value();
        let mut decay = self.params.decay.value();
        for mut frame in buffer.iter_samples() {
            decay = self.params.decay.smoothed.next();
            let settings = Settings {
                decay,
                melody: self.params.melody.smoothed.next() * 0.01,
                motion: self.params.motion.smoothed.next() * 0.01,
                clear: self.params.clear.smoothed.next() * 0.01,
                bloom: self.params.bloom.smoothed.next() * 0.01,
                mix: self.params.mix.smoothed.next() * 0.01,
                focus,
            };
            let mut channels = frame.iter_mut();
            let Some(l) = channels.next() else {
                continue;
            };
            if let Some(r) = channels.next() {
                [*l, *r] = engine.tick([*l, *r], settings);
            } else {
                let [left, right] = engine.tick([*l, *l], settings);
                *l = if settings.mix == 0. {
                    left
                } else {
                    0.5 * left + 0.5 * right
                };
            }
        }
        pleasant_plugin::output_status(false, engine.tail_samples(decay.max(self.params.decay.value())))
    }
}
impl ClapPlugin for Afterimage {
    const CLAP_ID: &'static str = "com.fergler.afterimage";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Granular reverb shaped by the pitches and rhythm of your input");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Reverb,
        ClapFeature::Mono,
        ClapFeature::Stereo,
    ];
}
impl Vst3Plugin for Afterimage {
    const VST3_CLASS_ID: [u8; 16] = *b"FerglerAfterimg1";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Reverb];
}
nih_export_clap!(Afterimage);
nih_export_vst3!(Afterimage);

#[cfg(test)]
mod tests;
