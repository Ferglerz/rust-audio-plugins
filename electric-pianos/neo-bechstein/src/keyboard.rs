//! The series pickup terminals before the Siemens amplifier.
use crate::action::{Action, HIGH, LOW};
use crate::pickup::{head, Pickups, HEADS};

use pleasant_dsp::struck_keys::{StrikeKeys, StruckAction};

struct Voice {
    action: Action,
    held: bool,
}
impl StruckAction for Voice {
    fn apply_wear(&mut self, wear: pleasant_dsp::wear::Wear) {
        self.action.course.set_wear(wear);
    }
    fn strike_key(&mut self, velocity: f32) {
        self.held = true;
        self.action.strike(velocity);
    }
    fn release(&mut self) {
        self.held = false;
        self.action.release();
    }
    fn sustain(&mut self, down: bool) {
        self.action.sustain(down);
    }
    fn step_output(&mut self, _: f64) -> f64 {
        self.action.sample()
    }
    fn quiet(&self) -> bool {
        !self.held && self.action.quiet()
    }
    fn clear(&mut self) {
        self.action.reset();
        self.held = false;
    }
}

#[derive(Clone, Copy, Default)]
pub struct Terminals {
    pub head_emf_v: [f64; HEADS],
    pub input_v: f64,
}

pub struct Keyboard {
    keys: StrikeKeys<Voice>,
    pickups: Pickups,
    displacement: [f64; 128],
    strings: [usize; 128],
    felt: bool,
}
impl Keyboard {
    pub fn new(rate: f64) -> Self {
        assert!(rate.is_finite() && rate >= 8000.);
        let mut strings = [0; 128];
        let keys = StrikeKeys::new(rate, LOW, HIGH, |n| {
            let action = Action::extended(n, rate).unwrap();
            strings[usize::from(n)] = action.strings;
            Voice {
                action,
                held: false,
            }
        });
        Self {
            keys,
            pickups: Pickups::new(rate),
            displacement: [0.; 128],
            strings,
            felt: false,
        }
    }
    pub fn set_extended(&mut self, enabled: bool) {
        self.keys.set_extended(enabled);
    }

    pub fn set_pickup_gap_mm(&mut self, offset: f64) {
        if self.pickups.set_distance_mm(offset) {
            let mut motion = [0.; HEADS];
            let mut active = self.keys.active_notes();
            while active != 0 {
                let i = active.trailing_zeros() as usize;
                active &= active - 1;
                motion[head(i as u8)] += self.pickups.motion(self.displacement[i], self.strings[i]);
            }
            self.pickups.rebase(motion);
        }
    }

    pub fn note_on(&mut self, n: u8, velocity: f32) {
        self.keys.note_on(n, velocity);
    }
    pub fn note_off(&mut self, n: u8) {
        self.keys.note_off(n);
    }
    pub fn audition(&mut self, n: u8, velocity: f32) {
        self.keys.audition_off();
        self.keys.audition(n, velocity);
    }
    pub fn audition_off(&mut self) {
        self.keys.audition_off();
    }
    pub fn choke(&mut self, n: u8) {
        self.keys.choke(n);
    }
    pub fn held_notes(&self) -> u128 {
        self.keys.held_notes()
    }
    pub fn sounding(&self) -> bool {
        self.keys.active()
    }
    pub(super) fn clear_pickup_tail(&mut self) {
        self.pickups.reset();
    }
    pub fn set_sustain(&mut self, down: bool) {
        self.keys.set_sustain(down);
    }
    pub fn set_felt(&mut self, down: bool) {
        if self.felt != down {
            self.felt = down;
            for v in self.keys.actions_mut() {
                v.action.felt(down);
            }
        }
    }
    pub fn set_age(&mut self, age: pleasant_dsp::wear::Age) {
        self.keys.set_age(age);
    }

    pub fn reset(&mut self) {
        self.set_sustain(false);
        self.set_felt(false);
        self.keys.reset();
        self.displacement.fill(0.);
        self.pickups.reset();
    }
    pub fn sample(&mut self) -> Terminals {
        let mut motion = [0.; HEADS];
        self.keys.begin_frame();
        self.keys.step_sources(|n, x| {
            let i = usize::from(n);
            self.displacement[i] = x;
            motion[head(n)] += self.pickups.motion(x, self.strings[i]);
        });
        self.keys.finish_frame();
        let (head_emf_v, input_v) = self.pickups.tick(motion);
        Terminals {
            head_emf_v,
            input_v,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn covers_all_heads_and_range_changes_preserve_the_native_held_key() {
        let mut k = Keyboard::new(44100.);
        for n in [0, 127] {
            k.note_on(n, 0.8);
        }
        assert_eq!(k.held_notes(), 0);
        k.set_extended(true);
        for n in [0, 21, 127] {
            k.note_on(n, 0.8);
        }
        k.audition(44, 0.8);
        k.note_off(44);
        assert_eq!(k.held_notes(), 1 | 1u128 << 21 | 1u128 << 44 | 1u128 << 127);
        k.audition_off();
        k.set_extended(false);
        assert_eq!(k.held_notes(), 1u128 << 21);
        assert_eq!(head(100), 15);
        assert_eq!(head(101), 16);
        assert_eq!(head(104), 16);
        assert_eq!(head(105), 17);
        assert_eq!(head(127), 17);
    }
    fn energy(felt: bool, sustain: bool, offset: f64) -> [f64; 3] {
        let mut k = Keyboard::new(44100.);
        k.set_felt(felt);
        k.set_sustain(sustain);
        k.set_pickup_gap_mm(offset);
        k.note_on(64, 0.72);
        let mut energies = [0.; 3];
        for i in 0..24000 {
            if i == 12500 {
                k.note_off(64);
            }
            let frame = k.sample();
            for (g, x) in frame.head_emf_v.iter().enumerate() {
                if g != head(64) {
                    assert_eq!(*x, 0.);
                }
            }
            let v = frame.input_v;
            assert!(v.is_finite());
            if i < 5000 {
                energies[0] += v * v;
            } else if (10000..12500).contains(&i) {
                energies[1] += v * v;
            } else if i >= 20000 {
                energies[2] += v * v;
            }
        }
        energies
    }
    #[test]
    fn held_felt_absorbs_energy_and_sustain_lifts_the_separate_key_damper() {
        let ordinary = energy(false, false, 0.);
        let felt = energy(true, false, 0.);
        let sustained = energy(false, true, 0.);
        let farther = energy(false, false, 1.);
        assert!(ordinary[0] > 1e-7);
        // At E4 the soft hammer predominantly excites the fundamental. After
        // 0.25 s, loss at x/L=0.13 predicts an energy ratio near 1.67.
        assert!(
            ordinary[1] > 1.45 * felt[1],
            "held felt ratio {}",
            ordinary[1] / felt[1]
        );
        assert_eq!(ordinary[0], sustained[0]);
        assert!(sustained[2] > 100. * ordinary[2]);
        assert!(farther[0] < ordinary[0] * 0.8);
    }
}
