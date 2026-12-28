//! Use each engine's own key ownership (including pointer auditions). For
//! actions without an exposed catch mask, follow releases at event boundaries,
//! so pressing the pedal later in the same audio block cannot catch a key.
use super::*;

#[derive(Default)]
pub(super) struct KeyDisplay {
    previous: u128,
    caught: u128,
}

impl PianoHost {
    pub(super) fn observe_keys(&mut self, event: Option<&NoteEvent<()>>) {
        let p = &self.params;
        let panel = match self.active {
            Instrument::Piano(PianoType::Grand) => false,
            Instrument::Electra => p.electra_sustain.value(),
            Instrument::Storytone => p.storytone.sustain.value(),
            Instrument::Neo => p.neo.sustain.value(),
            Instrument::Elepian => p.elepian.sustain_pedal.value(),
            Instrument::Valente => p.valente.sustain_pedal.value(),
            Instrument::Vivi => p.vivi.sustain_pedal.value(),
            Instrument::Vv64 => p.vv64.sustain_pedal.value(),
            Instrument::StereoVibe => p.stereovibe.sustain_pedal.value(),
            Instrument::Road => p.road.sustain_pedal.value(),
            Instrument::Baldwin => p.baldwin.sustain.value(),
            Instrument::Mk8 => p.mk8.sustain_pedal.value(),
            Instrument::Claviset(claviset_dsp::Instrument::Claviset200) => {
                p.claviset.sustain_pedal.value()
            }
            // Dedicated engine masks, or actions with no damper pedal.
            _ => return,
        };
        let rail = if self.active == Instrument::Piano(PianoType::Grand) && self.pedal {
            // Both Grand actions end their damper rails at A6.
            (1u128 << 94) - 1
        } else if self.pedal || panel {
            u128::MAX
        } else if self.active == Instrument::Vivi && (self.bass_pedal || p.vivi.bass_pedal.value())
        {
            u128::MAX >> (127 - pianet_n::vivi::BASS_HIGH)
        } else {
            0
        };
        let held = self.held_notes();
        let keys = &mut self.key_display;
        keys.caught = (keys.caught | keys.previous) & !held & rail;
        keys.previous = held;
        match event {
            Some(NoteEvent::Choke { note, .. }) if *note < 128 => keys.caught &= !(1 << note),
            Some(
                NoteEvent::Choke { .. }
                | NoteEvent::MidiCC {
                    cc: control_change::ALL_SOUND_OFF,
                    ..
                },
            ) => keys.caught = 0,
            _ => {}
        }
    }

    pub(super) fn display_notes(&self, pads: u128) -> (u128, u128) {
        let held = self.held_notes();
        let pedal = match self.active {
            // The five highest native Wurli reeds have no damper pads.
            Instrument::Piano(PianoType::Wurli) => {
                self.engine.playing_notes() & ((1u128 << 92) - 1)
            }
            Instrument::Piano(PianoType::Stage) if self.pedal => self.stage.playing_notes(),
            Instrument::Reed(_) | Instrument::Duo => pads,
            _ => self.key_display.caught,
        };
        (held, pedal & !held)
    }
}
