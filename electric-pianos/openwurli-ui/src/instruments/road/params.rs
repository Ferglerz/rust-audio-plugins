//! Listening paths and original mechanical damper pedal.
use nih_plug::prelude::*;
#[derive(Params)]
pub struct RoadTone {
    #[id = "board"]
    pub board: BoolParam,
    #[id = "hold"]
    pub sustain_pedal: BoolParam,
    midi: crate::params::MidiPedal,
}
impl Default for RoadTone {
    fn default() -> Self {
        Self {
            board: BoolParam::new("Roadmaster Soundboard Monitor", false),
            sustain_pedal: BoolParam::new("Roadmaster Damper Pedal", false),
            midi: Default::default(),
        }
    }
}
impl RoadTone {
    pub fn sustain(&self, midi: bool) -> bool {
        self.midi.update(midi, &self.sustain_pedal)
    }
    pub fn display_state(&self) -> (bool, bool) {
        (self.board.value(), self.midi.down(&self.sustain_pedal))
    }
}
