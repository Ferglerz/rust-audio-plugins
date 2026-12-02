use crate::strength::{StrengthNode, CONTRAST_RANGE_DB};
use pleasant_ui::graph::{AxisMapping, LogFrequencyAxis};

pub const WINDOW_W: f32 = 1160.0;
pub const CONTENT_H: f32 = 648.0;
pub const WINDOW_H: f32 = CONTENT_H + pleasant_ui::draw::TOOLTIP_HEIGHT;
pub const EDGE_PAD: f32 = 38.0;
pub const GRAPH_X: f32 = 60.0;
pub const GRAPH_Y: f32 = 115.0;
pub const GRAPH_W: f32 = 818.0;
pub const GRAPH_H: f32 = 410.0;
pub const SIDE_X: f32 = 910.0;
pub const BAND_ROW_Y: f32 = GRAPH_Y + GRAPH_H + 47.0;
pub const FREQ_AXIS: LogFrequencyAxis = LogFrequencyAxis {
    minimum_hz: 20.0,
    maximum_hz: 20_000.0,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphLayout {
    pub gx: f32,
    pub gy: f32,
    pub gw: f32,
    pub gh: f32,
    pub min_freq: f64,
    pub max_freq: f64,
}

impl Default for GraphLayout {
    fn default() -> Self {
        Self {
            gx: GRAPH_X,
            gy: GRAPH_Y,
            gw: GRAPH_W,
            gh: GRAPH_H,
            min_freq: FREQ_AXIS.minimum_hz,
            max_freq: FREQ_AXIS.maximum_hz,
        }
    }
}

impl GraphLayout {
    pub fn center_y(&self) -> f32 {
        self.gy + self.gh * 0.5
    }

    pub fn zero_y(&self) -> f32 {
        self.db_to_y(0.0)
    }

    pub fn in_graph(&self, x: f32, y: f32) -> bool {
        x >= self.gx && x <= self.gx + self.gw && y >= self.gy && y <= self.gy + self.gh
    }

    pub fn freq_to_x(&self, freq: f64) -> f32 {
        let pos = LogFrequencyAxis {
            minimum_hz: self.min_freq,
            maximum_hz: self.max_freq,
        }
        .value_to_position(freq) as f32;
        self.gx + pos * self.gw
    }

    pub fn x_to_freq(&self, x: f32) -> f64 {
        let pos = ((x - self.gx) / self.gw).clamp(0.0, 1.0) as f64;
        LogFrequencyAxis {
            minimum_hz: self.min_freq,
            maximum_hz: self.max_freq,
        }
        .position_to_value(pos)
    }

    pub fn db_to_y(&self, db: f64) -> f32 {
        let span = 2.0 * CONTRAST_RANGE_DB;
        let t = (CONTRAST_RANGE_DB - db) / span;
        self.gy + t as f32 * self.gh
    }

    pub(super) fn node_y(&self, node: &StrengthNode, overall: f64) -> f32 {
        self.db_to_y((node.gain_db + overall).clamp(-CONTRAST_RANGE_DB, CONTRAST_RANGE_DB))
    }

    pub fn y_to_db(&self, y: f32) -> f64 {
        let t = ((y - self.gy) / self.gh.max(1.0)) as f64;
        CONTRAST_RANGE_DB * (1.0 - 2.0 * t)
    }

    pub fn mag_to_y(&self, db: f64) -> f32 {
        let norm = ((db + 120.0) / 120.0).clamp(0.0, 1.0);
        (self.gy + self.gh) - norm as f32 * (self.gh * 0.5)
    }

    pub fn y_to_mag(&self, y: f32) -> f64 {
        let norm = ((self.gy + self.gh - y) / (self.gh * 0.5)).clamp(0.0, 1.0);
        -120.0 + norm as f64 * 120.0
    }
}

mod bins;
pub(crate) use bins::BinStripes;
mod draw;
pub(crate) use draw::{band_color, CurveCache};
mod hit;
