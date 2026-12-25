use crate::strength::StrengthNode;
use nih_plug::prelude::*;
use nih_plug_vizia::ViziaState;
use std::sync::{Arc, Mutex};

#[derive(Enum, PartialEq, Eq, Clone, Copy, Debug)]
pub enum Quality {
    #[name = "Low Latency"]
    LowLat,
    #[name = "Normal"]
    Normal,
    #[name = "High Res"]
    HighRes,
}

impl Quality {
    pub fn fft_size(&self) -> usize {
        match self {
            Self::LowLat => 512,
            Self::Normal => 1024,
            Self::HighRes => 2048,
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            Self::LowLat => "Low Lat",
            Self::Normal => "Normal",
            Self::HighRes => "High Res",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::LowLat => Self::Normal,
            Self::Normal => Self::HighRes,
            Self::HighRes => Self::LowLat,
        }
    }

    pub fn as_norm(&self) -> f32 {
        match self {
            Self::LowLat => 0.0,
            Self::Normal => 0.5,
            Self::HighRes => 1.0,
        }
    }
}

#[derive(Params)]
pub struct FlatteryParams {
    #[persist = "editor-state"]
    pub editor_state: Arc<ViziaState>,

    #[persist = "curve-nodes"]
    pub nodes: Arc<Mutex<Vec<StrengthNode>>>,

    #[id = "amount"]
    pub amount: FloatParam,

    #[id = "drive"]
    pub drive: FloatParam,

    #[id = "color"]
    pub color: FloatParam,

    #[id = "space"]
    pub space: FloatParam,

    #[id = "speed"]
    pub speed: FloatParam,

    #[id = "tilt"]
    pub tilt: FloatParam,

    #[id = "ceiling_db"]
    pub ceiling_db: FloatParam,

    #[id = "mix"]
    pub mix: FloatParam,

    #[id = "quality"]
    pub quality: EnumParam<Quality>,

    #[id = "auto_gain"]
    pub auto_gain: BoolParam,

    #[id = "delta"]
    pub delta: BoolParam,

    #[id = "bypass"]
    pub bypass: BoolParam,
}

impl FlatteryParams {
    pub fn process_settings(&self) -> crate::dsp::EngineSettings {
        crate::dsp::EngineSettings {
            fft_size: self.quality.value().fft_size(),
            amount: f64::from(self.amount.value()) * 0.01,
            drive: f64::from(self.drive.value()) * 0.01,
            color: f64::from(self.color.value()) * 0.01,
            space: f64::from(self.space.value()) * 0.01,
            speed: f64::from(self.speed.value()) * 0.01,
            tilt_db: f64::from(self.tilt.value()),
            ceiling_db: f64::from(self.ceiling_db.value()),
            mix: f64::from(self.mix.value()) * 0.01,
            auto_gain: self.auto_gain.value(),
            delta: self.delta.value(),
            bypassed: self.bypass.value(),
        }
    }
}

impl Default for FlatteryParams {
    fn default() -> Self {
        Self {
            editor_state: ViziaState::new_screen_sized("Flattery", || {
                (
                    crate::ui::graph::WINDOW_W as u32,
                    crate::ui::graph::WINDOW_H as u32,
                )
            }),
            nodes: Arc::new(Mutex::new(Vec::new())),

            amount: FloatParam::new(
                "Flatten / Emphasize",
                -25.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 100.0,
                },
            )
            .with_value_to_string(Arc::new(|v| {
                if v <= -0.5 {
                    format!("Flat {:.0}%", -v)
                } else if v >= 0.5 {
                    format!("Emph {:.0}%", v)
                } else {
                    "0%".into()
                }
            })),

            drive: FloatParam::new(
                "Drive",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 100.0,
                },
            )
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),

            color: FloatParam::new(
                "Color",
                0.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 100.0,
                },
            )
            .with_value_to_string(Arc::new(|v| {
                if v <= -0.5 {
                    format!("Warm {:.0}%", -v)
                } else if v >= 0.5 {
                    format!("Grit {:.0}%", v)
                } else {
                    "Bal".into()
                }
            })),

            space: FloatParam::new(
                "Space",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 100.0,
                },
            )
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),

            speed: FloatParam::new(
                "Speed",
                50.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 100.0,
                },
            )
            .with_value_to_string(Arc::new(|v| {
                if v < 34.0 {
                    format!("Slow {:.0}%", v)
                } else if v < 67.0 {
                    format!("Med {:.0}%", v)
                } else {
                    format!("Fast {:.0}%", v)
                }
            })),

            tilt: FloatParam::new(
                "Tilt",
                -3.0,
                FloatRange::Linear {
                    min: -6.0,
                    max: 3.0,
                },
            )
            .with_unit(" dB/oct")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            ceiling_db: FloatParam::new(
                "Ceiling",
                -0.3,
                FloatRange::Linear {
                    min: -12.0,
                    max: 0.0,
                },
            )
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            mix: FloatParam::new(
                "Mix",
                100.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 100.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(15.0))
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),

            quality: EnumParam::new("Quality", Quality::Normal),
            auto_gain: BoolParam::new("Auto Gain", true),
            delta: BoolParam::new("Delta", false),
            bypass: BoolParam::new("Bypass", false),
        }
    }
}
