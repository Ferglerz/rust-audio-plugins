//! Voiced approximations, with a shared LP → BP → HP control. Each corner
//! owns its state in Core. Model coefficients can be shared by both channels.
use super::{Coeff, Complex32, Core};
use crate::studio::{
    CORE_CEM3320, CORE_IR3109, CORE_OTA, CORE_SEM, CORE_SSM2040, CORE_TRANSISTOR,
};

pub(super) const SEM: usize = CORE_SEM;
const TRANSISTOR: usize = CORE_TRANSISTOR;
const IR3109: usize = CORE_IR3109;
const CEM3320: usize = CORE_CEM3320;
const SSM2040: usize = CORE_SSM2040;
pub(super) const OTA: usize = CORE_OTA;

#[derive(Clone, Copy, Default)]
pub(super) enum Classic {
    #[default]
    Off,
    Sem(Coeff),
    Ota(Coeff),
    Curtis(Coeff, Coeff),
    Cascade {
        g: f32,
        pole: f32,
        feedback: f32,
        third: f32,
        gain: f32,
        norm: f32,
        mode: f32,
        bridge: f32,
    },
}

// Smooth current limiting with unity small-signal gain. Limit the argument
// before the polynomial turns upwards, including under external feedback.
#[inline]
fn limit(x: f32) -> f32 {
    let x = x.clamp(-3., 3.);
    x * (27. + x * x) / (27. + 9. * x * x)
}

impl Classic {
    pub(super) fn new(kind: usize, g: f32, res: f32, mode: f32, bridge: f32) -> Self {
        // g is the prewarped cutoff, tan(pi * frequency / processing rate).
        match kind {
            SEM => Self::Sem(Coeff::new(g, 1.46 - 1.33 * res, mode, bridge)),
            OTA => Self::Ota(Coeff::new(g, 1.89 - 1.84 * res.sqrt(), mode, bridge)),
            // Two staggered pole pairs. Let the first carry most of the
            // resonance and soften its peak before the second.
            CEM3320 => Self::Curtis(
                Coeff::new(0.96 * g, 0.92 - 0.86 * res, mode, bridge),
                Coeff::new(1.06 * g, 1.84 - 0.56 * res, mode, bridge),
            ),
            TRANSISTOR | IR3109 | SSM2040 => {
                // Four trapezoidal one-poles. The ladder loses low end as
                // emphasis rises. The other two restore some passband gain.
                // A third-pole tap moves the IR resonance higher.
                let (feedback, third, gain) = match kind {
                    TRANSISTOR => (4.14 * res, 0., 1. + 0.5 * res),
                    IR3109 => (4.92 * res, 0.22, 1. + 2.65 * res),
                    _ => (4.07 * res * res, 0., 1. + 1.65 * res * res),
                };
                let pole = g / (1. + g);
                let direct = pole.powi(3) * (pole + third * (1. - pole));
                Self::Cascade {
                    g,
                    pole,
                    feedback,
                    third,
                    gain,
                    norm: (1. + feedback * direct).recip(),
                    mode,
                    bridge,
                }
            }
            _ => Self::Off,
        }
    }

    pub(super) fn process<const LEN: usize>(
        self,
        core: &mut Core,
        input: &[f32; LEN],
    ) -> [f32; LEN] {
        match self {
            Self::Off => *input,
            Self::Sem(coeff) => std::array::from_fn(|i| {
                let x = coeff.tick(&mut core.bands[0], limit(input[i])).0;
                2. * limit(0.5 * x)
            }),
            Self::Ota(coeff) => std::array::from_fn(|i| {
                // Reduce Q as the bandpass current increases.
                let band = core.bands[0].s1;
                let loss = 0.5 * band * (1. - (1. + 4. * band * band).recip());
                let x = coeff.tick(&mut core.bands[0], limit(input[i] - loss)).0;
                limit(x)
            }),
            Self::Curtis(a, b) => std::array::from_fn(|i| {
                let x = a.tick(&mut core.bands[0], input[i]).0;
                let y = b.tick(&mut core.bands[1], 1.5 * limit(x / 1.5)).0;
                2. * limit(0.5 * y)
            }),
            Self::Cascade {
                pole,
                feedback,
                third,
                gain,
                norm,
                mode,
                bridge,
                ..
            } => std::array::from_fn(|i| {
                // The return is affine in the input. Take out its current
                // sample term analytically, then limit the loop excitation.
                let s = &mut core.poles;
                let b3 = (1. - pole) * (s[2] + pole * (s[1] + pole * s[0]));
                let b4 = (1. - pole) * s[3] + pole * b3;
                let returned = b4 + third * (b3 - b4);
                let u = (gain * input[i] - feedback * returned) * norm;
                let x = match core.kind {
                    TRANSISTOR => limit(u),
                    IR3109 => 2. * limit(0.5 * u),
                    // Slightly unequal headroom on the two half cycles.
                    _ if u > 0. => 1.5 * limit(u / 1.5),
                    _ => limit(u),
                };
                let mut v = x;
                let [a, b, c, d]: [f32; 4] = std::array::from_fn(|j| {
                    let delta = pole * (v - s[j]);
                    v = s[j] + delta;
                    s[j] = v + delta;
                    v
                });
                // Pole mixing: L^4, 4 L^2 (1-L)^2 and (1-L)^4.
                let band = 4. * (b - 2. * c + d);
                let high = x - 4. * (a + c) + 6. * b + d;
                let [w_lp, w_bp, w_hp] = crate::waves::shape_weights(mode, bridge);
                w_lp * d + w_bp * band + w_hp * high
            }),
        }
    }

    // Linearize at silence. The plot includes the return path and the phase
    // of all taps so blends sum correctly even near a cancellation.
    pub(super) fn response(self, w: f32) -> Complex32 {
        match self {
            Self::Off => Complex32::new(1., 0.),
            Self::Sem(c) | Self::Ota(c) => c.response(w).0,
            Self::Curtis(a, b) => a.response(w).0 * b.response(w).0,
            Self::Cascade {
                g,
                feedback,
                third,
                gain,
                mode,
                bridge,
                ..
            } => {
                let one = Complex32::new(1., 0.);
                let l = one / Complex32::new(1., w / g);
                let h = one - l;
                let low = l * l * l * l;
                let band = l * l * h * h * 4.;
                let high = h * h * h * h;
                let [w_lp, w_bp, w_hp] = crate::waves::shape_weights(mode, bridge);
                let output = low * w_lp + band * w_bp + high * w_hp;
                let returned = low + (l * l * l - low) * third;
                output * gain / (one + returned * feedback)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::{Memory, Rack, Section};
    use crate::patch::*;
    use crate::studio::{core_value, CORES};
    use std::f32::consts::TAU;

    #[test]
    fn classic_plots_follow_audio_including_mixed_corners() {
        let mut k = Patch::default().knobs;
        k[CUTOFF] = 0.61;
        k[RES] = 0.66;
        k[MIX] = 0.;
        let mut memory = Memory::default();
        let rate = 96000.;
        for kind in SEM..=OTA {
            assert_eq!(readout(TONE, core_value(kind)), CORES[kind]);
            for mixed in [false, true] {
                let [x, y] = core_axes(0);
                k[x] = if mixed { 0.72 } else { 0. };
                k[y] = if mixed { 0.37 } else { 0. };
                k[WET] = if mixed { 0.81 } else { 1. };
                for (n, key) in core_corners(0).into_iter().enumerate() {
                    k[key] = core_value(SEM + (kind - SEM + n) % 6);
                }
                for mode in [0., 0.25, 0.5, 0.75, 1.] {
                    k[MODE] = mode;
                    let section = Section::new(&k, 0, 60., rate);
                    for hz in [375., 1500., 6000.] {
                        let mut rack = Rack::default();
                        rack.prepare(&k, &k, 60., rate);
                        memory.reset();
                        let mut power = 0.;
                        for block in 0..512 {
                            let mut buses = [[0.; 16]; FILTERS];
                            for (j, x) in buses[0].iter_mut().enumerate() {
                                let t = ((16 * block + j) % 256) as f32 / rate;
                                *x = 0.0001 * (TAU * t * hz).sin();
                            }
                            rack.process_channel(&k, &mut buses, 0, &mut memory);
                            if block >= 256 {
                                power += buses[0].iter().map(|x| x * x).sum::<f32>();
                            }
                        }
                        let gain = (power / 2048.).sqrt() * 10000.;
                        let plot = section.magnitude(hz, rate, &k, 0);
                        assert!(
                            (gain - plot).abs() < 0.001,
                            "{kind} {mode} {mixed} {hz} {gain} vs {plot}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn classic_sweeps_are_distinct_and_bounded_under_feedback() {
        let mut k = Patch::default().knobs;
        let mut memory = Memory::default();
        k[TONE + 4] = 1.;
        k[RES] = 1.;
        k[TRACK] = 1.;
        for rate in [88200., 96000., 192000.] {
            let mut signatures: Vec<[f32; 4096]> = Vec::new();
            for kind in SEM..=OTA {
                k[TONE] = core_value(kind);
                let mut rack = Rack::default();
                let mut render = [0.; 4096];
                memory.reset();
                pleasant_test::assert_no_allocations_or_frees(|| {
                    for (i, block) in render.chunks_exact_mut(16).enumerate() {
                        k[CUTOFF] = i as f32 / 255.;
                        k[MODE] = (i % 33) as f32 / 32.;
                        rack.prepare(&k, &k, 72., rate);
                        let mut buses = [[0.; 16]; FILTERS];
                        for (j, sample) in buses[0].iter_mut().enumerate() {
                            *sample = 0.5 * (TAU * 440. * (16 * i + j) as f32 / rate).sin();
                        }
                        rack.process_channel(&k, &mut buses, 0, &mut memory);
                        block.copy_from_slice(&buses[0]);
                    }
                });
                assert!(
                    render.iter().all(|x| x.is_finite() && x.abs() < 12.),
                    "{kind} {rate}"
                );
                let norm = render.iter().map(|x| x * x).sum::<f32>().sqrt();
                assert!(norm > 0.01);
                let normalized = render.map(|x| x / norm);
                for prev in &signatures {
                    let difference = normalized
                        .iter()
                        .zip(prev)
                        .map(|(a, b)| (a - b).powi(2))
                        .sum::<f32>();
                    assert!(difference > 0.001, "{kind} {rate}");
                }
                signatures.push(normalized);
            }
        }
    }
}
