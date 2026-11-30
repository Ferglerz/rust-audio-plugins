use nih_plug::prelude::*;
use nih_plug_vizia::ViziaState;
use std::sync::Arc;

#[derive(Params)]
pub struct AfterimageParams {
    #[persist = "editor-state"]
    pub editor: Arc<ViziaState>,
    #[id = "decay"]
    pub decay: FloatParam,
    #[id = "melody"]
    pub melody: FloatParam,
    #[id = "motion"]
    pub motion: FloatParam,
    #[id = "mix"]
    pub mix: FloatParam,
}
impl Default for AfterimageParams {
    fn default() -> Self {
        let percent = |name, value| {
            FloatParam::new(name, value, FloatRange::Linear { min: 0., max: 100. })
                .with_unit(" %")
                .with_value_to_string(formatters::v2s_f32_rounded(1))
                .with_smoother(SmoothingStyle::Linear(20.))
        };
        Self {
            editor: ViziaState::new_screen_sized("Afterimage", || {
                (crate::ui::SIZE.0 as u32, crate::ui::SIZE.1 as u32)
            }),
            decay: FloatParam::new(
                "Decay",
                16.,
                FloatRange::Skewed {
                    min: 2.,
                    max: 60.,
                    factor: FloatRange::skew_factor(-1.5),
                },
            )
            .with_unit(" s")
            .with_value_to_string(formatters::v2s_f32_rounded(1))
            .with_smoother(SmoothingStyle::Linear(30.)),
            melody: percent("Melody", 15.),
            motion: percent("Motion", 25.),
            mix: percent("Mix", 30.),
        }
    }
}
impl AfterimageParams {
    pub fn controls(&self) -> [&FloatParam; 4] {
        [&self.decay, &self.melody, &self.motion, &self.mix]
    }
}
