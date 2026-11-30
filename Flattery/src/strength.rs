use pleasant_dsp::units::db_to_linear;
use pleasant_eq::{BandCoefficients, BandSettings, EqShape};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub const CONTRAST_RANGE_DB: f64 = 24.0;
// The control contour is independent of the audio sample rate and FFT resolution.
pub(crate) const CURVE_RATE: f64 = 96_000.0;
pub const NODE_HIT_R: f32 = 16.0;
pub const MIN_NODE_Q: f64 = 0.15;
pub const MAX_NODE_Q: f64 = 18.0;
pub const DEFAULT_NODE_Q: f64 = 1.0;

pub fn q_to_norm(q: f64) -> f64 {
    let q = q.clamp(MIN_NODE_Q, MAX_NODE_Q);
    (q.ln() - MIN_NODE_Q.ln()) / (MAX_NODE_Q.ln() - MIN_NODE_Q.ln())
}

pub fn norm_to_q(norm: f64) -> f64 {
    let norm = norm.clamp(0.0, 1.0);
    (MIN_NODE_Q.ln() + norm * (MAX_NODE_Q.ln() - MIN_NODE_Q.ln())).exp()
}

pub fn default_node_radius() -> usize {
    1
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BandShape {
    Bell,
    LowShelf,
    HighShelf,
}

impl BandShape {
    pub fn next(self) -> Self {
        match self {
            Self::Bell => Self::LowShelf,
            Self::LowShelf => Self::HighShelf,
            Self::HighShelf => Self::Bell,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Bell => "Bell",
            Self::LowShelf => "Low shelf",
            Self::HighShelf => "High shelf",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StrengthNode {
    pub id: u64,
    pub freq: f64,
    pub gain_db: f64,
    pub shape: BandShape,
    pub enabled: bool,
    pub q: f64,
    pub radius: usize,
}

impl StrengthNode {
    pub fn new(id: u64, freq: f64, gain_db: f64) -> Self {
        let mut node = Self {
            id,
            freq,
            gain_db,
            shape: BandShape::Bell,
            enabled: true,
            q: DEFAULT_NODE_Q,
            radius: default_node_radius(),
        };
        node.sanitize();
        node
    }

    pub fn sanitize(&mut self) {
        if !self.freq.is_finite() {
            self.freq = 1000.0;
        }
        self.freq = self.freq.clamp(20.0, 20000.0);
        if !self.gain_db.is_finite() {
            self.gain_db = 0.0;
        }
        self.gain_db = self.gain_db.clamp(-CONTRAST_RANGE_DB, CONTRAST_RANGE_DB);
        if !self.q.is_finite() {
            self.q = DEFAULT_NODE_Q;
        }
        self.q = self.q.clamp(MIN_NODE_Q, MAX_NODE_Q);
        self.radius = self.radius.clamp(1, 12);
    }
}

pub fn next_node_id(nodes: &[StrengthNode]) -> u64 {
    nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1
}

impl StrengthNode {
    pub fn coefficients(&self) -> BandCoefficients {
        let kind = match self.shape {
            BandShape::Bell => EqShape::Bell,
            BandShape::LowShelf => EqShape::LowShelf,
            BandShape::HighShelf => EqShape::HighShelf,
        };
        BandCoefficients::prepare(
            &BandSettings {
                shape: kind,
                frequency_hz: self.freq,
                gain_db: self.gain_db,
                q: self.q,
                ..BandSettings::default()
            },
            CURVE_RATE,
        )
    }
}

pub fn response_db(coefficients: &[BandCoefficients], freq: f64) -> f64 {
    coefficients
        .iter()
        .map(|c| c.response_db(freq.min(CURVE_RATE * 0.5), CURVE_RATE))
        .sum()
}

/// A published curve keeps weight summation in persisted order and prepares a
/// separate, stable frequency order for radius interpolation off the audio thread.
#[derive(Debug, Default)]
pub struct PreparedStrengthCurve {
    nodes: Arc<[StrengthNode]>,
    radius_order: Box<[usize]>,
    coefficients: Box<[BandCoefficients]>,
}

impl PreparedStrengthCurve {
    pub fn new(nodes: Arc<[StrengthNode]>) -> Self {
        let radius_order = sorted_radius_indices(&nodes);
        Self {
            coefficients: nodes
                .iter()
                .filter(|n| n.enabled)
                .map(StrengthNode::coefficients)
                .collect(),
            nodes,
            radius_order,
        }
    }

    pub fn nodes(&self) -> &[StrengthNode] {
        &self.nodes
    }

    pub fn fill_bin_weights(&self, bin_count: usize, bin_hz: f64, out: &mut [f64]) {
        for (k, slot) in out.iter_mut().take(bin_count).enumerate() {
            *slot = db_to_linear(
                response_db(&self.coefficients, (k as f64 + 0.5) * bin_hz).clamp(-120.0, 120.0),
            );
        }
    }

    pub fn radius_at(&self, freq: f64, default_radius: usize) -> f64 {
        radius_at_ordered(&self.nodes, &self.radius_order, freq, default_radius)
    }

    pub fn fill_bin_radii(
        &self,
        bin_count: usize,
        bin_hz: f64,
        default_radius: usize,
        out: &mut [usize],
    ) {
        fill_ordered_bin_radii(
            &self.nodes,
            &self.radius_order,
            bin_count,
            bin_hz,
            default_radius,
            out,
        );
    }
}

fn sorted_radius_indices(nodes: &[StrengthNode]) -> Box<[usize]> {
    let mut order: Vec<_> = (0..nodes.len()).filter(|&i| nodes[i].enabled).collect();
    // Stable sorting preserves the old interpolation behavior at duplicate frequencies.
    order.sort_by(|&a, &b| {
        nodes[a]
            .freq
            .partial_cmp(&nodes[b].freq)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    order.into_boxed_slice()
}

/// Interpolate radius between nodes in log-frequency space using smoothstep.
/// For repeated evaluation, prepare a `PreparedStrengthCurve` off the audio thread.
pub fn radius_at(nodes: &[StrengthNode], freq: f64, default_radius: usize) -> f64 {
    radius_at_ordered(nodes, &sorted_radius_indices(nodes), freq, default_radius)
}

fn radius_at_ordered(
    nodes: &[StrengthNode],
    order: &[usize],
    freq: f64,
    default_radius: usize,
) -> f64 {
    if order.is_empty() {
        return default_radius as f64;
    }

    let first = &nodes[order[0]];
    let last = &nodes[order[order.len() - 1]];
    if freq <= first.freq {
        return first.radius as f64;
    }
    if freq >= last.freq {
        return last.radius as f64;
    }

    for pair in order.windows(2) {
        let n0 = &nodes[pair[0]];
        let n1 = &nodes[pair[1]];
        if freq >= n0.freq && freq <= n1.freq {
            let f0_ln = n0.freq.ln();
            let f1_ln = n1.freq.ln();
            let t = if (f1_ln - f0_ln).abs() < 1e-6 {
                0.0
            } else {
                ((freq.ln() - f0_ln) / (f1_ln - f0_ln)).clamp(0.0, 1.0)
            };
            let smooth_t = t * t * (3.0 - 2.0 * t);
            return n0.radius as f64 + (n1.radius as f64 - n0.radius as f64) * smooth_t;
        }
    }

    last.radius as f64
}

pub fn fill_bin_radii(
    nodes: &[StrengthNode],
    bin_count: usize,
    bin_hz: f64,
    default_radius: usize,
    out: &mut [usize],
) {
    fill_ordered_bin_radii(
        nodes,
        &sorted_radius_indices(nodes),
        bin_count,
        bin_hz,
        default_radius,
        out,
    );
}

fn fill_ordered_bin_radii(
    nodes: &[StrengthNode],
    order: &[usize],
    bin_count: usize,
    bin_hz: f64,
    default_radius: usize,
    out: &mut [usize],
) {
    let n = bin_count.min(out.len());
    for (k, slot) in out.iter_mut().enumerate().take(n) {
        let freq = (k as f64 + 0.5) * bin_hz;
        let r = radius_at_ordered(nodes, order, freq, default_radius).round();
        *slot = (r as usize).clamp(1, 12);
    }
}
