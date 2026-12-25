use crate::dsp::constants::MAX_BINS;
use pleasant_eq::{BandCoefficients, BandSettings, EqShape};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub const AMOUNT_RANGE_PCT: f64 = 100.0;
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
    /// Signed offset in percent: negative flattens peaks, positive emphasizes contrast.
    pub amount_pct: f64,
    pub shape: BandShape,
    pub enabled: bool,
    pub q: f64,
}

impl StrengthNode {
    pub fn new(id: u64, freq: f64, amount_pct: f64) -> Self {
        let mut node = Self {
            id,
            freq,
            amount_pct,
            shape: BandShape::Bell,
            enabled: true,
            q: DEFAULT_NODE_Q,
        };
        node.sanitize();
        node
    }

    pub fn sanitize(&mut self) {
        if !self.freq.is_finite() {
            self.freq = 1000.0;
        }
        self.freq = self.freq.clamp(20.0, 20_000.0);
        if !self.amount_pct.is_finite() {
            self.amount_pct = 0.0;
        }
        self.amount_pct = self.amount_pct.clamp(-AMOUNT_RANGE_PCT, AMOUNT_RANGE_PCT);
        if !self.q.is_finite() {
            self.q = DEFAULT_NODE_Q;
        }
        self.q = self.q.clamp(MIN_NODE_Q, MAX_NODE_Q);
    }

    pub fn coefficients(&self) -> BandCoefficients {
        let kind = match self.shape {
            BandShape::Bell => EqShape::Bell,
            BandShape::LowShelf => EqShape::LowShelf,
            BandShape::HighShelf => EqShape::HighShelf,
        };
        // Map +/-100% <-> +/-24 dB for pleasant_eq's response curve shapes.
        BandCoefficients::prepare(
            &BandSettings {
                shape: kind,
                frequency_hz: self.freq,
                gain_db: self.amount_pct * 0.24,
                q: self.q,
                ..BandSettings::default()
            },
            CURVE_RATE,
        )
    }
}

pub fn next_node_id(nodes: &[StrengthNode]) -> u64 {
    nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1
}

pub fn response_pct(coefficients: &[BandCoefficients], freq: f64) -> f64 {
    let db: f64 = coefficients
        .iter()
        .map(|c| c.response_db(freq.min(CURVE_RATE * 0.5), CURVE_RATE))
        .sum();
    (db / 0.24).clamp(-AMOUNT_RANGE_PCT, AMOUNT_RANGE_PCT)
}

/// Precomputed signed Flatten/Emphasize offset curve prepared off the audio thread.
#[derive(Debug, Default)]
pub struct PreparedStrengthCurve {
    nodes: Arc<[StrengthNode]>,
    coefficients: Box<[BandCoefficients]>,
    prepared_bin_hz: f64,
    offsets: Box<[f64]>,
    pub is_all_zero: bool,
}

impl PreparedStrengthCurve {
    pub fn new(nodes: Arc<[StrengthNode]>) -> Self {
        let coefficients: Box<[BandCoefficients]> = nodes
            .iter()
            .filter(|n| n.enabled)
            .map(StrengthNode::coefficients)
            .collect();
        let is_all_zero = nodes.iter().all(|n| !n.enabled || n.amount_pct.abs() < 1e-6);
        Self {
            nodes,
            coefficients,
            prepared_bin_hz: 0.0,
            offsets: Box::new([]),
            is_all_zero,
        }
    }

    pub(crate) fn for_grid(nodes: Arc<[StrengthNode]>, fft_size: usize, sample_rate: f64) -> Self {
        let mut curve = Self::new(nodes);
        if curve.is_all_zero || fft_size < 2 || !sample_rate.is_finite() || sample_rate <= 0.0 {
            curve.is_all_zero = true;
            return curve;
        }
        let count = (fft_size / 2 + 1).min(MAX_BINS);
        let bin_hz = sample_rate / fft_size as f64;
        let mut offsets = vec![0.0; count].into_boxed_slice();
        curve.fill_bin_offsets(count, bin_hz, &mut offsets);
        curve.offsets = offsets;
        curve.prepared_bin_hz = bin_hz;
        curve
    }

    pub fn nodes(&self) -> &[StrengthNode] {
        &self.nodes
    }

    /// Fills `out[0..bin_count]` with signed offsets in `[-1.0, 1.0]`.
    pub fn fill_bin_offsets(&self, bin_count: usize, bin_hz: f64, out: &mut [f64]) {
        let n = bin_count.min(out.len());
        if self.is_all_zero || self.coefficients.is_empty() {
            out[..n].fill(0.0);
            return;
        }
        if bin_hz == self.prepared_bin_hz && n <= self.offsets.len() {
            out[..n].copy_from_slice(&self.offsets[..n]);
            return;
        }
        for (k, slot) in out.iter_mut().take(n).enumerate() {
            let freq = (k as f64 * bin_hz).clamp(1.0, CURVE_RATE * 0.5);
            *slot = (response_pct(&self.coefficients, freq) / AMOUNT_RANGE_PCT).clamp(-1.0, 1.0);
        }
    }
}
