//! Pitched areas that keep ringing get turned down. A new pitch is left alone.
//! The same pitch stays down until its ring falls quiet, then it can build again.
use crate::{analysis::PEAKS, memory::nearby};
use pleasant_dsp::filters::{BiquadCoefficients, BiquadKind};

const RING: f32 = 0.7;
const FLOOR: f32 = 0.00045;
const MAX_DEPTH: f32 = 0.72;
const Q: f64 = 12.;

#[derive(Clone, Copy)]
struct Slot {
    hz: f32,
    age: f32,
    quiet: f32,
    env: f32,
    depth: f32,
    latch: f32,
    in_chord: bool,
    held: bool,
    cooled: bool,
    b0: f32,
    a1: f32,
    a2: f32,
    z1: [f32; 8],
    z2: [f32; 8],
    input_z1: [f32; 2],
    input_z2: [f32; 2],
}
impl Default for Slot {
    fn default() -> Self {
        Self {
            hz: 0.,
            age: 0.,
            quiet: 0.,
            env: 0.,
            depth: 0.,
            latch: 0.,
            in_chord: false,
            held: false,
            cooled: false,
            b0: 0.,
            a1: 0.,
            a2: 0.,
            z1: [0.; 8],
            z2: [0.; 8],
            input_z1: [0.; 2],
            input_z2: [0.; 2],
        }
    }
}
impl Slot {
    fn tune(&mut self, hz: f32, rate: f32) {
        let coefficients =
            BiquadCoefficients::design(BiquadKind::BandPass, hz as f64, 0., Q, rate as f64);
        self.hz = hz;
        self.b0 = coefficients.b[0] as f32;
        self.a1 = coefficients.a[0] as f32;
        self.a2 = coefficients.a[1] as f32;
    }

    fn free(&mut self) {
        *self = Self::default();
    }
}

pub struct Linger {
    slots: [Slot; PEAKS],
    env_mix: f32,
    depth_mix: f32,
    dt: f32,
    rate: f32,
}
impl Linger {
    pub fn new(rate: f32) -> Self {
        let dt = 1. / rate;
        let mix = |seconds| 1. - pleasant_dsp::envelope::coefficient(seconds, dt as f64) as f32;
        Self {
            slots: [Slot::default(); PEAKS],
            env_mix: mix(0.008),
            depth_mix: mix(0.045),
            dt,
            rate,
        }
    }

    pub fn reset(&mut self) {
        self.slots.fill(Slot::default());
    }

    pub fn observe(&mut self, pitches: [f32; PEAKS]) {
        let mut claimed = [false; PEAKS];
        for pitch in pitches.into_iter().filter(|hz| *hz > 0.) {
            if let Some(index) = self
                .slots
                .iter()
                .enumerate()
                .find(|(index, slot)| !claimed[*index] && slot.hz > 0. && nearby(slot.hz, pitch))
                .map(|(index, _)| index)
            {
                claimed[index] = true;
                let slot = &mut self.slots[index];
                slot.in_chord = true;
                if (slot.hz - pitch).abs() > slot.hz * 0.02 {
                    slot.tune(pitch, self.rate);
                }
            } else if let Some(index) = self
                .slots
                .iter()
                .enumerate()
                .find(|(index, slot)| !claimed[*index] && slot.hz == 0.)
                .map(|(index, _)| index)
            {
                claimed[index] = true;
                self.slots[index].free();
                self.slots[index].tune(pitch, self.rate);
                self.slots[index].in_chord = true;
            }
        }
        for (index, slot) in self.slots.iter_mut().enumerate() {
            if !claimed[index] {
                slot.in_chord = false;
            }
        }
    }

    /// Grain level for a pitch. 1 while the area is open, lower while it is held down.
    pub fn gain(&self, hz: f32) -> f32 {
        let cut = self
            .slots
            .iter()
            .filter(|slot| slot.hz > 0. && nearby(slot.hz, hz))
            .map(|slot| slot.depth / MAX_DEPTH)
            .fold(0., f32::max);
        1. - cut * 0.75
    }

    /// Peak normalized damping depth across active linger slots (0..1) for UI metering.
    pub fn activity(&self) -> f32 {
        self.slots
            .iter()
            .filter(|slot| slot.hz > 0.)
            .map(|slot| (slot.depth / MAX_DEPTH).clamp(0., 1.))
            .fold(0., f32::max)
    }

    /// Keep a held pitch from entering the reverb again until it has recovered.
    pub fn attenuate_input(&mut self, input: &mut [f32; 2]) {
        for slot in &mut self.slots {
            if slot.hz == 0. {
                continue;
            }
            for (i, sample) in input.iter_mut().enumerate() {
                let band = slot.b0 * *sample + slot.input_z1[i];
                slot.input_z1[i] = crate::flush_tiny(slot.input_z2[i] - slot.a1 * band);
                slot.input_z2[i] = crate::flush_tiny(-slot.b0 * *sample - slot.a2 * band);
                if slot.depth > 0. {
                    *sample -= slot.depth * band;
                }
            }
        }
    }

    pub fn damp(&mut self, feedback: &mut [f32; 8], amount: f32) {
        let amount = if amount.is_finite() {
            amount.clamp(0., 1.)
        } else {
            0.
        };
        if amount == 0.
            && self
                .slots
                .iter()
                .all(|slot| slot.hz == 0. && slot.depth == 0.)
        {
            return;
        }
        for slot in &mut self.slots {
            if slot.hz == 0. && slot.depth == 0. {
                continue;
            }
            let mut level = 0f32;
            let mut bands = [0.; 8];
            if slot.hz > 0. {
                for (i, sample) in feedback.iter().enumerate() {
                    let band = slot.b0 * *sample + slot.z1[i];
                    slot.z1[i] = crate::flush_tiny(slot.z2[i] - slot.a1 * band);
                    slot.z2[i] = crate::flush_tiny(-slot.b0 * *sample - slot.a2 * band);
                    bands[i] = band;
                    level = level.max(band.abs());
                }
                slot.env += self.env_mix * (level - slot.env);
                let audible = slot.env > FLOOR;
                if audible && !slot.cooled {
                    slot.age += self.dt;
                }
                if !slot.held && !slot.cooled && slot.age >= RING && audible {
                    slot.held = true;
                    slot.latch = slot.env;
                }
                if slot.held {
                    slot.latch = slot.latch.max(slot.env);
                    let fallen = slot.env < (slot.latch * 0.12).max(FLOOR);
                    if !slot.in_chord && fallen {
                        slot.quiet += self.dt;
                        if slot.quiet >= 0.04 {
                            slot.held = false;
                            slot.cooled = true;
                            slot.age = 0.;
                            slot.quiet = 0.;
                            slot.latch = 0.;
                        }
                    } else {
                        slot.quiet = 0.;
                    }
                } else if slot.in_chord && audible {
                    // A new attack after the ring fell can build again.
                    slot.cooled = false;
                }
            }
            let target = if slot.held { amount * MAX_DEPTH } else { 0. };
            slot.depth += self.depth_mix * (target - slot.depth);
            if target == 0. && slot.depth < 1e-5 {
                slot.depth = 0.;
            }
            if slot.depth > 0. {
                for (sample, band) in feedback.iter_mut().zip(bands) {
                    *sample -= slot.depth * band;
                }
            }
            if slot.cooled && !slot.in_chord && slot.depth == 0. {
                slot.free();
            }
        }
    }
}
