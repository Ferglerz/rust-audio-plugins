use crate::params::Quality;
use crate::strength::{BandShape, StrengthNode};

#[derive(Clone, Copy)]
pub struct PresetNode {
    pub freq: f64,
    pub amount_pct: f64,
    pub q: f64,
    pub shape: BandShape,
}

#[derive(Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    pub amount_pct: f32,
    pub drive_pct: f32,
    pub color_pct: f32,
    pub space_pct: f32,
    pub speed_pct: f32,
    pub tilt_db: f32,
    pub ceiling_db: f32,
    pub mix_pct: f32,
    pub quality: Quality,
    pub auto_gain: bool,
    pub nodes: &'static [PresetNode],
}

impl Preset {
    pub fn build_nodes(&self) -> Vec<StrengthNode> {
        self.nodes
            .iter()
            .enumerate()
            .map(|(i, pn)| {
                let mut node = StrengthNode::new(i as u64 + 1, pn.freq, pn.amount_pct);
                node.q = pn.q;
                node.shape = pn.shape;
                node.sanitize();
                node
            })
            .collect()
    }
}

const MIX_SPACE_NODES: &[PresetNode] = &[PresetNode {
    freq: 110.0,
    amount_pct: 20.0,
    q: 0.7,
    shape: BandShape::LowShelf,
}];

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "Clean Limit",
        amount_pct: -25.0,
        drive_pct: 0.0,
        color_pct: 0.0,
        space_pct: 0.0,
        speed_pct: 55.0,
        tilt_db: -3.0,
        ceiling_db: -0.3,
        mix_pct: 100.0,
        quality: Quality::Normal,
        auto_gain: true,
        nodes: &[],
    },
    Preset {
        name: "Mix Space",
        amount_pct: -40.0,
        drive_pct: 10.0,
        color_pct: -30.0,
        space_pct: 55.0,
        speed_pct: 45.0,
        tilt_db: -2.5,
        ceiling_db: -0.3,
        mix_pct: 100.0,
        quality: Quality::Normal,
        auto_gain: true,
        nodes: MIX_SPACE_NODES,
    },
    Preset {
        name: "Warm Density",
        amount_pct: -55.0,
        drive_pct: 35.0,
        color_pct: -60.0,
        space_pct: 20.0,
        speed_pct: 65.0,
        tilt_db: -3.5,
        ceiling_db: -0.3,
        mix_pct: 100.0,
        quality: Quality::Normal,
        auto_gain: true,
        nodes: &[],
    },
    Preset {
        name: "Harmonic Push",
        amount_pct: -45.0,
        drive_pct: 65.0,
        color_pct: 35.0,
        space_pct: 30.0,
        speed_pct: 75.0,
        tilt_db: -2.0,
        ceiling_db: -0.3,
        mix_pct: 85.0,
        quality: Quality::Normal,
        auto_gain: true,
        nodes: &[],
    },
    Preset {
        name: "Spectral Punch",
        amount_pct: 40.0,
        drive_pct: 30.0,
        color_pct: 50.0,
        space_pct: 35.0,
        speed_pct: 80.0,
        tilt_db: -2.5,
        ceiling_db: -0.3,
        mix_pct: 100.0,
        quality: Quality::Normal,
        auto_gain: true,
        nodes: &[],
    },
    Preset {
        name: "Neutral",
        amount_pct: 0.0,
        drive_pct: 0.0,
        color_pct: 0.0,
        space_pct: 0.0,
        speed_pct: 50.0,
        tilt_db: -3.0,
        ceiling_db: 0.0,
        mix_pct: 100.0,
        quality: Quality::Normal,
        auto_gain: true,
        nodes: &[],
    },
];
