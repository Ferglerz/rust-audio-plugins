use super::{
    dc_block_sample, smooth_asymmetric_square, Excitation, HarmonicParams, HarmonicProcessor,
};
use crate::dsp::dsp_utils::{decode_stereo, encode_stereo};
use crate::params::HarmonicQuality;
use pleasant_eq::OversampledEq;

type Stereo = [f64; 2];
const FIR_DELAY: usize = 64;

fn blend(a: Stereo, b: Stereo, t: f64) -> Stereo {
    if t == 0.0 {
        a
    } else if t == 1.0 {
        b
    } else {
        std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
    }
}

#[derive(Clone, Copy, Default)]
struct History {
    clean: Stereo,
    audition: Stereo,
    excitation: Option<Excitation>,
    mid_side: bool,
}

pub(crate) struct HarmonicStage {
    low: HarmonicProcessor,
    high: OversampledEq,
    high_dc: Stereo,
    high_tail: usize,
    history: [History; FIR_DELAY],
    position: usize,
    quality: HarmonicQuality,
    high_mix: f64,
    fade_step: f64,
    started: bool,
    low_mid_side: bool,
}

impl HarmonicStage {
    pub fn new(srate: f64) -> Self {
        let high = OversampledEq::new();
        assert_eq!(high.latency_samples() as usize, FIR_DELAY);
        Self {
            low: HarmonicProcessor::new(srate),
            high,
            high_dc: [0.0; 2],
            high_tail: 0,
            history: [History::default(); FIR_DELAY],
            position: 0,
            quality: HarmonicQuality::LowLatency,
            high_mix: 0.0,
            fade_step: 1.0 / (srate * 0.01).round().max(1.0),
            started: false,
            low_mid_side: false,
        }
    }

    pub fn set_quality(&mut self, quality: HarmonicQuality) {
        self.quality = quality;
        if !self.started {
            self.high_mix = f64::from(quality == HarmonicQuality::HighQuality);
        }
    }

    pub fn latency_samples(&self) -> u32 {
        if self.quality == HarmonicQuality::HighQuality {
            self.high.latency_samples()
        } else {
            0
        }
    }

    pub fn reset(&mut self) {
        self.low.reset();
        self.clear_high();
        self.history.fill(History::default());
        self.position = 0;
        self.started = false;
        self.set_quality(self.quality);
    }

    fn clear_high(&mut self) {
        self.high.reset();
        self.high_tail = 0;
        self.high_dc = [0.0; 2];
    }

    pub fn flush_denormals(&mut self) {
        self.low.flush_denormals();
        for value in &mut self.high_dc {
            super::flush_denormal(value);
        }
    }

    pub fn process(
        &mut self,
        clean: Stereo,
        audition: Stereo,
        mid_side: bool,
        settings: Option<&HarmonicParams>,
        modulation: (f64, f64),
        sample_rate: f64,
    ) -> (Stereo, Stereo) {
        self.started = true;
        self.high_mix = match self.quality {
            HarmonicQuality::LowLatency => (self.high_mix - self.fade_step).max(0.0),
            HarmonicQuality::HighQuality => (self.high_mix + self.fade_step).min(1.0),
        };
        let excitation = settings.and_then(|p| Excitation::new(p, modulation.0, modulation.1));
        let delayed = self.history[self.position];
        // The interpolation FIR takes half the round-trip delay. Control values
        // must meet the same sample at the nonlinear stage, including M/S edits.
        let at_shaper = self.history[(self.position + FIR_DELAY / 2) % FIR_DELAY];
        self.history[self.position] = History {
            clean,
            audition,
            excitation,
            mid_side,
        };
        self.position = (self.position + 1) % FIR_DELAY;

        let mut immediate = clean;
        if mid_side != self.low_mid_side {
            self.low.reset();
            self.low_mid_side = mid_side;
        }
        if self.high_mix < 1.0 {
            let encoded = encode_stereo(clean, mid_side);
            let wet = decode_stereo(
                std::array::from_fn(|ch| self.low.residual(ch, encoded[ch], excitation)),
                mid_side,
            );
            for ch in 0..2 {
                if wet[ch] != 0.0 {
                    immediate[ch] += wet[ch];
                }
            }
        } else if self.low.running[0] {
            self.low.reset();
        }

        let mut aligned = delayed.clean;
        if self.high_mix > 0.0 && (excitation.is_some() || self.high_tail > 0) {
            if excitation.is_some() {
                self.high_tail = 2 * FIR_DELAY + 1;
            }
            let wet = self.high.process(clean, sample_rate, |x, _| {
                at_shaper.excitation.map_or([0.0; 2], |e| {
                    decode_stereo(
                        encode_stereo(x, at_shaper.mid_side)
                            .map(|v| e.shape(v, smooth_asymmetric_square)),
                        at_shaper.mid_side,
                    )
                })
            });
            for ch in 0..2 {
                let delta = dc_block_sample(wet[ch], &mut self.high_dc[ch], self.low.dc_coeff);
                if delayed.excitation.is_some() {
                    aligned[ch] += delta;
                }
            }
            self.high_tail -= 1;
            if self.high_tail == 0 {
                self.clear_high();
            }
        } else if self.high_tail > 0 {
            self.clear_high();
        }
        (
            blend(immediate, aligned, self.high_mix),
            blend(audition, delayed.audition, self.high_mix),
        )
    }
}
