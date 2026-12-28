//! External line or miked-combo voicings. The cabinet is a resonant, band
//! limited transfer after the nonlinear stage, never part of the dry piano.
use super::{Rig, Setup};
use crate::OUTPUT_VOLUME_REFERENCE;
use nih_plug::prelude::*;
use pleasant_dsp::filters::{BiquadCoefficients as Coeff, BiquadKind, TransposedDirectForm2};

struct Circuit {
    input: Coeff,
    voicing: Coeff,
    cone: Coeff,
    rolloff: Coeff,
    drive: f64,
    level: f64,
}

impl Circuit {
    fn new(rig: Rig, rate: f64) -> Self {
        use BiquadKind::*;
        let filter = |kind, hz, db, q| Coeff::design(kind, hz, db, q, rate);
        // Generic starting points, independent of any particular amp model.
        match rig {
            Rig::Console => Self {
                input: filter(LowCut, 18., 0., 0.707),
                voicing: filter(HighShelf, 8500., 0.7, 0.7),
                cone: Coeff::IDENTITY,
                rolloff: Coeff::IDENTITY,
                drive: 0.75,
                level: 1.,
            },
            Rig::Clean => Self {
                input: filter(LowCut, 65., 0., 0.94),
                voicing: filter(Bell, 510., -3.5, 0.78),
                cone: filter(Bell, 2300., 2.2, 1.2),
                rolloff: filter(HighCut, 4800., 0., 0.67),
                drive: 1.4,
                level: 1.12,
            },
            Rig::Driven => Self {
                input: filter(LowCut, 84., 0., 0.85),
                voicing: filter(Bell, 760., 2.1, 0.95),
                cone: filter(Bell, 1650., 2.8, 1.3),
                rolloff: filter(HighCut, 3650., 0., 0.72),
                drive: 6.5,
                level: 1.32,
            },
        }
    }
}

#[derive(Default)]
struct Channel {
    filters: [TransposedDirectForm2; 4],
    last: f64,
}

impl Channel {
    fn sample(&mut self, x: f64, c: &Circuit) -> f64 {
        let x = self.filters[0].process(x, c.input);
        let x = self.filters[1].process(x, c.voicing) * c.drive;
        // First-order antiderivative antialiasing of x / sqrt(1 + x²).
        // Rationalizing the difference avoids cancellation at equal inputs.
        let prev = std::mem::replace(&mut self.last, x);
        let shaped = (x + prev) / ((1. + x * x).sqrt() + (1. + prev * prev).sqrt());
        let cone = self.filters[2].process(shaped, c.cone);
        self.filters[3].process(cone, c.rolloff) * (c.level / c.drive)
    }
}

pub(crate) struct Processor {
    circuits: [Circuit; 3],
    channels: [Channel; 2],
    source: Option<usize>,
    rig: Option<Rig>,
    gain: [f64; 2],
    target: [f64; 2],
    smoothing: f64,
    tail: u32,
}

impl Processor {
    pub fn new(rate: f32) -> Self {
        Self {
            circuits: Rig::ALL.map(|rig| Circuit::new(rig, rate.into())),
            channels: Default::default(),
            source: None,
            rig: None,
            gain: [1.; 2],
            target: [1.; 2],
            smoothing: 1. - (-1. / (0.005 * f64::from(rate))).exp(),
            tail: (rate * 0.2).ceil() as u32,
        }
    }

    pub fn reset(&mut self) {
        self.source = None;
        self.rig = None;
        self.channels = Default::default();
    }

    pub fn tail_samples(&self) -> u32 {
        if self.rig.is_some() {
            self.tail
        } else {
            0
        }
    }

    /// Return true when the host should start its existing de-click ramp.
    /// Use the physical source, not the storage slot. Lock/unlock therefore
    /// preserves the filter history, even in the middle of a sustained note.
    pub fn prepare(&mut self, source: usize, setup: &Setup) -> bool {
        let rig = setup.enabled.value().then(|| setup.rig.value());
        let changing = self.source != Some(source) || rig != self.rig;
        let ramp = changing && self.source.is_some() && (rig.is_some() || self.rig.is_some());
        if rig.is_some() {
            self.target = [&setup.input, &setup.output].map(|p| {
                let db = p.value();
                if db.is_finite() {
                    f64::from(util::db_to_gain(db.clamp(-12., 12.)))
                } else {
                    1.
                }
            });
        }
        if changing {
            self.channels = Default::default();
            self.gain = self.target;
            self.rig = rig;
            self.source = Some(source);
        }
        ramp
    }

    #[inline]
    pub fn process(&mut self, frame: [f32; 2]) -> [f32; 2] {
        let Some(rig) = self.rig else { return frame };
        let circuit = &self.circuits[rig.to_index()];
        for (g, target) in self.gain.iter_mut().zip(self.target) {
            *g += (target - *g) * self.smoothing;
        }
        // The host compensates for the master pot before this point. Drive
        // the external gear at calibrated playback level, then undo that scale.
        let reference = f64::from(OUTPUT_VOLUME_REFERENCE);
        let input = self.gain[0] * reference;
        let output = self.gain[1] / reference;
        std::array::from_fn(|i| {
            let x = f64::from(pleasant_dsp::finite_or_zero(frame[i])) * input;
            (self.channels[i].sample(x, circuit) * output) as f32
        })
    }
}
