use nih_plug::prelude::*;

#[derive(Enum, PartialEq, Eq, Clone, Copy, Debug)]
pub enum FftSize {
    #[name = "128"]
    Fft128,
    #[name = "256"]
    Fft256,
    #[name = "512"]
    Fft512,
    #[name = "1024"]
    Fft1024,
    #[name = "2048"]
    Fft2048,
    #[name = "4096"]
    Fft4096,
    #[name = "8192"]
    Fft8192,
}

impl FftSize {
    pub fn size(&self) -> usize {
        match self {
            Self::Fft128 => 128,
            Self::Fft256 => 256,
            Self::Fft512 => 512,
            Self::Fft1024 => 1024,
            Self::Fft2048 => 2048,
            Self::Fft4096 => 4096,
            Self::Fft8192 => 8192,
        }
    }
}

#[derive(Enum, PartialEq, Eq, Clone, Copy, Debug)]
pub enum ProcessDomain {
    #[name = "L/R"]
    LR,
    #[name = "M/S"]
    MS,
}

use crate::strength::StrengthNode;
use nih_plug_vizia::ViziaState;
use std::sync::{Arc, Mutex};

#[derive(Params)]
pub struct FlatteryParams {
    #[persist = "editor-state"]
    pub editor_state: Arc<ViziaState>,

    #[persist = "contrast-nodes"]
    pub nodes: Arc<Mutex<Vec<StrengthNode>>>,

    #[id = "fft_size"]
    pub fft_size: EnumParam<FftSize>,

    #[id = "contrast_db"]
    pub contrast_db: FloatParam,

    #[id = "max_change_db"]
    pub max_change_db: FloatParam,

    #[id = "output_gain_db"]
    pub output_gain_db: FloatParam,

    #[id = "ms_mode"]
    pub ms_mode: EnumParam<ProcessDomain>,

    #[id = "stereo_link"]
    pub stereo_link: FloatParam,

    #[id = "neighbor_radius"]
    pub neighbor_radius: IntParam,

    #[id = "attack_ms"]
    pub attack_ms: FloatParam,

    #[id = "release_ms"]
    pub release_ms: FloatParam,

    #[id = "input_rms_ms"]
    pub input_rms_ms: FloatParam,

    #[id = "min_operate_db"]
    pub min_operate_db: FloatParam,

    #[id = "max_operate_db"]
    pub max_operate_db: FloatParam,

    #[id = "tilt"]
    pub tilt: FloatParam,

    #[id = "tilt_freq_hz"]
    pub tilt_freq_hz: FloatParam,

    #[id = "bypass"]
    pub bypass: BoolParam,
}

impl FlatteryParams {
    pub fn process_settings(&self) -> crate::dsp::EngineSettings {
        crate::dsp::EngineSettings {
            contrast_db: self.contrast_db.value() as f64,
            max_change_db: self.max_change_db.value() as f64,
            fft_size: self.fft_size.value().size(),
            bypassed: self.bypass.value(),
            tilt: self.tilt.value() as f64,
            tilt_frequency_hz: self.tilt_freq_hz.value() as f64,
            output_gain_db: self.output_gain_db.value() as f64,
            mid_side: self.ms_mode.value() == ProcessDomain::MS,
            input_rms_ms: self.input_rms_ms.value() as f64,
            minimum_operating_db: self.min_operate_db.value() as f64,
            maximum_operating_db: self.max_operate_db.value() as f64,
            stereo_link: self.stereo_link.value() as f64,
            neighbor_radius: self.neighbor_radius.value() as usize,
            attack_ms: self.attack_ms.value() as f64,
            release_ms: self.release_ms.value() as f64,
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
            fft_size: EnumParam::new("FFT Size", FftSize::Fft512),

            contrast_db: FloatParam::new(
                "Overall contrast",
                0.0,
                FloatRange::Linear {
                    min: -crate::strength::CONTRAST_RANGE_DB as f32,
                    max: crate::strength::CONTRAST_RANGE_DB as f32,
                },
            )
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            max_change_db: FloatParam::new(
                "Max change",
                12.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 48.0,
                },
            )
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            output_gain_db: FloatParam::new(
                "Output Gain",
                0.0,
                FloatRange::Linear {
                    min: -12.0,
                    max: 12.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(20.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(2)),

            ms_mode: EnumParam::new("Process Domain", ProcessDomain::MS),

            stereo_link: FloatParam::new(
                "Stereo Link",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 100.0,
                },
            )
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),

            neighbor_radius: IntParam::new(
                "Neighbor Radius",
                1,
                IntRange::Linear { min: 1, max: 12 },
            ),

            attack_ms: FloatParam::new(
                "Attack",
                2.0,
                FloatRange::Skewed {
                    min: 0.1,
                    max: 200.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_unit(" ms")
            .with_value_to_string(Arc::new(|v| {
                if v < 10.0 {
                    format!("{:.1}", v)
                } else {
                    format!("{:.0}", v)
                }
            })),

            release_ms: FloatParam::new(
                "Release",
                30.0,
                FloatRange::Skewed {
                    min: 1.0,
                    max: 2000.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_unit(" ms")
            .with_value_to_string(Arc::new(|v| {
                if v < 10.0 {
                    format!("{:.1}", v)
                } else {
                    format!("{:.0}", v)
                }
            })),

            input_rms_ms: FloatParam::new(
                "Input RMS",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 10.0,
                },
            )
            .with_unit(" ms")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            min_operate_db: FloatParam::new(
                "Operate Min",
                -120.0,
                FloatRange::Linear {
                    min: -120.0,
                    max: 0.0,
                },
            )
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            max_operate_db: FloatParam::new(
                "Operate Max",
                0.0,
                FloatRange::Linear {
                    min: -120.0,
                    max: 0.0,
                },
            )
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            tilt: FloatParam::new(
                "Tilt",
                0.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 100.0,
                },
            )
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),

            tilt_freq_hz: FloatParam::new(
                "Tilt Freq",
                1800.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 20000.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_unit(" Hz")
            .with_value_to_string(formatters::v2s_f32_rounded(0)),

            bypass: BoolParam::new("Bypass", false),
        }
    }
}

/// The old curves weighted upward and downward corrections independently. Use
/// their mean for the signed contrast curve and its shared gain cap.
pub(crate) fn migrate_state(state: &mut PluginState) {
    use crate::strength::CONTRAST_RANGE_DB;
    use nih_plug::wrapper::state::ParamValue;
    use pleasant_dsp::units::linear_to_db;
    #[derive(serde::Deserialize)]
    struct OldNode {
        freq: f64,
        q: f64,
        weight: f64,
        #[serde(default = "crate::strength::default_node_radius")]
        radius: usize,
    }

    if !state.params.contains_key("strength_boost")
        && !state.fields.contains_key("cut-nodes")
        && !state.fields.contains_key("boost-nodes")
    {
        return;
    }
    let mut take = |key: &str, fallback| match state.params.remove(key) {
        Some(ParamValue::F32(v)) if v.is_finite() => f64::from(v),
        _ => fallback,
    };
    let boost_cap = take("max_boost_db", 12.0);
    let cut_cap = take("max_cut_db", 12.0);
    let cap = (boost_cap + cut_cap) * 0.5;
    let strength_boost = take("strength_boost", 35.0);
    let strength_cut = take("strength_cut", 35.0);
    let boost = if boost_cap > 0.0 {
        strength_boost * 0.005
    } else {
        0.0
    };
    let cut = if cut_cap > 0.0 {
        strength_cut * 0.005
    } else {
        0.0
    };
    let sign = if matches!(
        state.params.remove("amplify_mode"),
        Some(ParamValue::I32(1))
    ) {
        1.0
    } else {
        -1.0
    };
    let base_ratio = 1.0 + sign * (boost + cut);
    let to_db = |ratio| linear_to_db(ratio).clamp(-CONTRAST_RANGE_DB, CONTRAST_RANGE_DB);
    let base_db = to_db(base_ratio);
    state
        .params
        .entry("contrast_db".into())
        .or_insert(ParamValue::F32(base_db as f32));
    state
        .params
        .entry("max_change_db".into())
        .or_insert(ParamValue::F32(cap as f32));
    state.params.remove("low_cut_hz");
    state.params.remove("high_cut_hz");
    let mut nodes = Vec::new();
    for (key, strength) in [("boost-nodes", boost), ("cut-nodes", cut)] {
        if let Some(old) = state
            .fields
            .remove(key)
            .and_then(|json| serde_json::from_str::<Vec<OldNode>>(&json).ok())
        {
            for old_node in old {
                let db = to_db(base_ratio + sign * strength * (old_node.weight - 1.0)) - base_db;
                let mut node = StrengthNode::new(nodes.len() as u64 + 1, old_node.freq, db);
                node.q = old_node.q;
                node.radius = old_node.radius;
                node.sanitize();
                nodes.push(node);
            }
        }
    }
    if let Ok(json) = serde_json::to_string(&nodes) {
        state.fields.entry("contrast-nodes".into()).or_insert(json);
    }
}
