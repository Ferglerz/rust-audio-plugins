//! Nameboard volume and three pedals of the museum's C 1004.
use nih_plug::prelude::*;
use pianet_n::vivi::Controls;
use std::sync::atomic::{AtomicU32, Ordering};
#[derive(Params)]
pub struct ViviTone {
    #[id = "volume"]
    pub volume: FloatParam,
    #[id = "swell"]
    pub expression: FloatParam,
    #[id = "hold"]
    pub sustain_pedal: BoolParam,
    #[id = "bass"]
    pub bass_pedal: BoolParam,
    midi_expression: AtomicU32,
    midi_sustain: crate::params::MidiPedal,
    midi_bass: crate::params::MidiPedal,
}
impl Default for ViviTone {
    fn default() -> Self {
        let f = |name| {
            FloatParam::new(name, 1., FloatRange::Linear { min: 0., max: 1. })
                .with_value_to_string(formatters::v2s_f32_percentage(0))
                .with_string_to_value(formatters::s2v_f32_percentage())
        };
        Self {
            volume: f("Vivi-Tone Nameboard Volume"),
            expression: f("Vivi-Tone Volume Pedal"),
            sustain_pedal: BoolParam::new("Vivi-Tone Full Sustain", false),
            bass_pedal: BoolParam::new("Vivi-Tone Bass Sustain", false),
            midi_expression: AtomicU32::new(f32::NAN.to_bits()),
            midi_sustain: Default::default(),
            midi_bass: Default::default(),
        }
    }
}
impl ViviTone {
    fn values(&self, v: Option<f32>) -> Controls {
        Controls {
            volume: self.volume.value().into(),
            expression: v.unwrap_or(self.expression.value()).into(),
        }
    }
    pub fn controls(&self, midi: Option<f32>) -> Controls {
        self.midi_expression
            .store(midi.unwrap_or(f32::NAN).to_bits(), Ordering::Relaxed);
        self.values(midi)
    }
    pub fn sustain(&self, down: bool) -> bool {
        self.midi_sustain.update(down, &self.sustain_pedal)
    }
    pub fn bass_sustain(&self, down: bool) -> bool {
        self.midi_bass.update(down, &self.bass_pedal)
    }
    pub fn display_state(&self) -> (Controls, bool, bool) {
        let x = f32::from_bits(self.midi_expression.load(Ordering::Relaxed));
        (
            self.values(x.is_finite().then_some(x)),
            self.midi_sustain.down(&self.sustain_pedal),
            self.midi_bass.down(&self.bass_pedal),
        )
    }
}
