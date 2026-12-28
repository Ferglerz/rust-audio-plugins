//! One external signal path, downstream of the instruments' own electronics.
//! Only the selected setup runs. Each instance saves the other settings as
//! ordinary host parameters, including the working copy for a locked comparison.

mod processor;
#[cfg(test)]
mod tests;
pub(super) use processor::Processor;

use crate::{
    models::{ClavinetModel, Instrument},
    params::{GrandModel, OpenWurliUiParams, PianoType},
};
use nih_plug::prelude::*;
use pianet_n::{claviset::Instrument as Claviset, Model as Reed};
use stage73::era::Era;

#[derive(Enum, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Rig {
    #[default]
    #[id = "clean"]
    #[name = "Clean combo"]
    Clean,
    #[id = "drive"]
    #[name = "Driven combo"]
    Driven,
    #[id = "desk"]
    #[name = "Console"]
    Console,
}

impl Rig {
    pub const ALL: [Self; 3] = [Self::Clean, Self::Driven, Self::Console];
}

#[derive(Params)]
pub struct Setup {
    #[id = "on"]
    pub enabled: BoolParam,
    #[id = "rig"]
    pub rig: EnumParam<Rig>,
    #[id = "input"]
    pub input: FloatParam,
    #[id = "output"]
    pub output: FloatParam,
}

impl Setup {
    fn new(name: &str) -> Self {
        let trim = |label: &str| {
            FloatParam::new(
                format!("{name} {label}"),
                0.,
                FloatRange::Linear {
                    min: -12.,
                    max: 12.,
                },
            )
            .with_step_size(0.1)
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1))
        };
        Self {
            enabled: BoolParam::new(format!("{name} Studio"), false),
            rig: EnumParam::new(format!("{name} Setup"), Rig::Clean),
            input: trim("Studio Input"),
            output: trim("Studio Output"),
        }
    }

    pub fn trim(&self, output: bool) -> &FloatParam {
        if output {
            &self.output
        } else {
            &self.input
        }
    }
}

// The slot number is part of the host parameter ID. This table is independent
// of the order of the tabs, popup groups and action drawings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Source {
    Piano(Instrument),
    Stage(Era),
    Grand(GrandModel),
}

use Source::{Grand, Piano, Stage};
const SOURCES: [Source; 32] = [
    Piano(Instrument::Piano(PianoType::Wurli)),
    Stage(Era::Sparkletop),
    Stage(Era::EarlyI),
    Stage(Era::MidI),
    Stage(Era::LateI),
    Stage(Era::MarkII),
    Stage(Era::MarkV),
    Grand(GrandModel::Cp80),
    Grand(GrandModel::Cp70B),
    Piano(Instrument::Clavinet(ClavinetModel::D6)),
    Piano(Instrument::Clavinet(ClavinetModel::E7)),
    Piano(Instrument::Duo),
    Piano(Instrument::Reed(Reed::N)),
    Piano(Instrument::Reed(Reed::C)),
    Piano(Instrument::Reed(Reed::L)),
    Piano(Instrument::Reed(Reed::T)),
    Piano(Instrument::Reed(Reed::Cembalet)),
    Piano(Instrument::Reed(Reed::CembaletN)),
    Piano(Instrument::Electra),
    Piano(Instrument::Claviset(Claviset::Claviset200)),
    Piano(Instrument::Claviset(Claviset::Pianotron)),
    Piano(Instrument::Storytone),
    Piano(Instrument::Vivi),
    Piano(Instrument::Neo),
    Piano(Instrument::Elepian),
    Piano(Instrument::Road),
    Piano(Instrument::Baldwin),
    Piano(Instrument::Mk8),
    Piano(Instrument::Vv64),
    Piano(Instrument::StereoVibe),
    Piano(Instrument::Vibanet),
    Piano(Instrument::Valente),
];

pub const COMPARISON: usize = SOURCES.len();

/// Each setup is a complete unit. Reject a missing or invalid unit as a
/// whole, so loading a project over an active instance cannot inherit its
/// recording chain, trims or comparison lock. Never write back on recall.
pub(super) fn validate_state(state: &mut PluginState) {
    use nih_plug::wrapper::state::ParamValue::{Bool, String as Id, F32};
    let params = &mut state.params;
    for slot in 0..=COMPARISON {
        let [on, rig, input, output] = ["on", "rig", "input", "output"].map(|field| {
            if slot == COMPARISON {
                format!("studio_comparison_{field}")
            } else {
                format!("studio_{field}_{}", slot + 1)
            }
        });
        let trim_ok =
            |id: &str| matches!(params.get(id), Some(F32(v)) if (-12.0..=12.0).contains(v));
        let valid = matches!(params.get(&on), Some(Bool(_)))
            && matches!(params.get(&rig),Some(Id(id)) if Rig::ids().unwrap().contains(&id.as_str()))
            && trim_ok(&input)
            && trim_ok(&output);
        if !valid {
            params.insert(on, Bool(false));
            params.insert(
                rig,
                Id(Rig::ids().unwrap()[Rig::default().to_index()].into()),
            );
            params.insert(input, F32(0.));
            params.insert(output, F32(0.));
        }
        if slot == COMPARISON && (!valid || !matches!(params.get("studio_lock"), Some(Bool(_)))) {
            params.insert("studio_lock".into(), Bool(false));
        }
    }
}

pub fn name(slot: usize) -> &'static str {
    match SOURCES[slot] {
        Piano(model) => model.label(),
        Stage(era) => Era::variants()[era.to_index()],
        Grand(model) => GrandModel::variants()[model.to_index()],
    }
}

impl OpenWurliUiParams {
    pub(crate) fn studio_slot(&self, instrument: Instrument) -> usize {
        let source = match instrument {
            Instrument::Piano(PianoType::Stage) => Stage(self.stage.era.value()),
            Instrument::Piano(PianoType::Grand) => Grand(self.grand_model.value()),
            model => Piano(model),
        };
        SOURCES
            .iter()
            .position(|s| *s == source)
            .expect("every piano has a Studio setup")
    }
}

#[derive(Params)]
pub struct Bank {
    #[nested(array, group = "Piano")]
    slots: [Setup; SOURCES.len()],
    #[nested(id_prefix = "comparison", group = "Comparison")]
    comparison: Setup,
    #[id = "lock"]
    pub locked: BoolParam,
}

impl Default for Bank {
    fn default() -> Self {
        Self {
            slots: std::array::from_fn(|i| Setup::new(name(i))),
            comparison: Setup::new("Locked"),
            // Lock is a compound editor gesture. Automating a bare flag would
            // skip the copy. The individual setups themselves are automatable.
            locked: BoolParam::new("Studio Lock", false).hide(),
        }
    }
}

impl Bank {
    pub fn active(&self, slot: usize) -> usize {
        if self.locked.value() {
            COMPARISON
        } else {
            slot
        }
    }

    pub fn setup(&self, slot: usize) -> &Setup {
        if slot == COMPARISON {
            &self.comparison
        } else {
            &self.slots[slot]
        }
    }

    #[cfg(test)]
    pub(crate) fn test_setup_mut(&mut self, slot: usize) -> &mut Setup {
        if slot == COMPARISON {
            &mut self.comparison
        } else {
            &mut self.slots[slot]
        }
    }

    // Populate the inactive destination before switching the audio reader.
    // Neither selection changes nor loading a project executes this gesture.
    pub fn toggle_lock(&self, slot: usize, mut set: impl FnMut(ParamPtr, f32)) {
        let locked = self.locked.value();
        let (from, to) = if locked {
            (&self.comparison, &self.slots[slot])
        } else {
            (&self.slots[slot], &self.comparison)
        };
        set(to.rig.as_ptr(), from.rig.unmodulated_normalized_value());
        set(to.input.as_ptr(), from.input.unmodulated_normalized_value());
        set(
            to.output.as_ptr(),
            from.output.unmodulated_normalized_value(),
        );
        set(
            to.enabled.as_ptr(),
            from.enabled.unmodulated_normalized_value(),
        );
        set(
            self.locked.as_ptr(),
            self.locked.preview_normalized(!locked),
        );
    }
}
