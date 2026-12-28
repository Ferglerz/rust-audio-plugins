//! F1–E7 Hohner console, 680209 auxiliary output and speaker terminals.
use crate::circuit::{group, winding_sign, Controls, Output, Panel};
use crate::fork::{Fork, ForkSpec, KEYS};

pub const LOW: u8 = 29;
pub const HIGH: u8 = 100;

pub fn scale(note: u8) -> Option<ForkSpec> {
    if !(LOW..=HIGH).contains(&note) {
        return None;
    }
    if let Some(spec) = KEYS.iter().find(|s| s.note == note) {
        return Some(*spec);
    }
    let [lo, hi] = if note < KEYS[1].note {
        [KEYS[0], KEYS[1]]
    } else {
        [KEYS[1], KEYS[2]]
    };
    // Positive physical quantities interpolate as power laws of frequency.
    // Beyond the outer anchors the same slopes are provisional extrapolations.
    let t = (f64::from(note) - f64::from(lo.note)) / f64::from(hi.note - lo.note);
    let fit = |a: f64, b: f64| a * (b / a).powf(t);
    Some(ForkSpec {
        note,
        tip_mass: fit(lo.tip_mass, hi.tip_mass),
        return_mass: fit(lo.return_mass, hi.return_mass),
        return_ratio: fit(lo.return_ratio, hi.return_ratio),
        coupling: fit(lo.coupling, hi.coupling),
        hammer_mass: fit(lo.hammer_mass, hi.hammer_mass),
        contact_k: fit(lo.contact_k, hi.contact_k),
        field_width: fit(lo.field_width, hi.field_width),
        magnet_polarity: 1.,
        ring_t60: fit(lo.ring_t60, hi.ring_t60),
        damped_t60: fit(lo.damped_t60, hi.damped_t60),
    })
}

pub fn hammer_speed(velocity: f32) -> f64 {
    // A reversible controller convention, since the source has no MIDI data.
    1.7 * f64::from(velocity.clamp(0., 1.))
}

use pleasant_dsp::filters::{BiquadCoefficients, TransposedDirectForm2};
use pleasant_dsp::struck_keys::{StrikeKeys, StruckAction};

impl StruckAction for Fork {
    fn apply_wear(&mut self, wear: pleasant_dsp::wear::Wear) {
        self.wear(wear);
    }
    fn strike_key(&mut self, v: f32) {
        self.strike(hammer_speed(v));
    }
    fn release(&mut self) {
        self.release();
    }
    fn sustain(&mut self, down: bool) {
        self.sustain(down);
    }
    fn clear(&mut self) {
        self.clear();
    }
    fn quiet(&self) -> bool {
        self.at_rest()
    }
    fn reposition(&mut self, gap: f64) {
        self.set_pickup_gap_mm(gap * 1000.);
    }
    fn step_output(&mut self, _: f64) -> f64 {
        self.substep().2
    }
}

pub struct Engine {
    keys: StrikeKeys<Fork>,
    groups: [usize; 128],
    panel: Panel,
    signs: [f64; 128],
    substeps: usize,
    filters: [[TransposedDirectForm2; 3]; 7],
    coefficients: [BiquadCoefficients; 3],
    active_groups: u8,
    phase: u8,
    tail: bool,
}
impl Engine {
    pub fn new(rate: f64) -> Self {
        let substeps = (176400. / rate).ceil().max(4.) as usize;
        Self {
            substeps,
            signs: std::array::from_fn(|i| winding_sign((i as u8).clamp(LOW, HIGH))),
            coefficients: Fork::antialias_coefficients(rate, rate * substeps as f64),
            filters: Default::default(),
            active_groups: 0,
            keys: StrikeKeys::new(rate, LOW, HIGH, |n| {
                let mut spec = scale(n.clamp(LOW, HIGH)).unwrap();
                spec.note = n;
                Fork::new(spec, rate)
            }),
            groups: std::array::from_fn(|n| group((n as u8).clamp(LOW, HIGH)).unwrap()),
            panel: Panel::new(rate, Controls::default()),
            phase: 0,
            tail: false,
        }
    }
    pub fn set_age(&mut self, age: pleasant_dsp::wear::Age) {
        self.keys.set_age(age);
    }

    pub fn reset(&mut self) {
        self.keys.reset();
        self.filters = Default::default();
        self.active_groups = 0;
        self.phase = 0;
        self.tail = false;
        self.panel.reset();
    }
    pub fn set_controls(&mut self, controls: Controls) {
        self.panel.set_controls(controls);
    }
    pub fn set_extended(&mut self, enabled: bool) {
        self.keys.set_extended(enabled);
    }
    pub fn set_pickup_gap_mm(&mut self, offset: f64) {
        self.keys.set_pickup_gap_mm(offset);
    }
    pub fn set_sustain(&mut self, down: bool) {
        self.keys.set_sustain(down);
    }
    pub fn note_on(&mut self, n: u8, v: f32) {
        self.keys.note_on(n, v);
    }
    pub fn note_off(&mut self, n: u8) {
        self.keys.note_off(n);
    }
    pub fn audition(&mut self, n: u8, v: f32) {
        self.keys.audition(n, v);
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
        self.keys.active() || self.tail
    }

    /// Advance one sample and observe both electrical terminals without
    /// normalization, clipping, DC blocking or an extra call to the engine.
    pub fn next_outputs(&mut self) -> Output {
        if !self.sounding() {
            return Output::default();
        }
        let mut groups = [0.; 7];
        self.phase = self.phase.wrapping_add(1);
        self.keys.begin_frame();
        for _ in 0..self.substeps {
            groups.fill(0.);
            let mut present = 0u8;
            self.keys.step_sources(|n, emf| {
                let i = usize::from(n);
                let g = self.groups[i];
                present |= 1 << g;
                groups[g] += emf * self.signs[i];
            });
            let mut retired = self.active_groups & !present;
            while retired != 0 {
                self.filters[retired.trailing_zeros() as usize] = Default::default();
                retired &= retired - 1;
            }
            self.active_groups = present;
            while present != 0 {
                let g = present.trailing_zeros() as usize;
                present &= present - 1;
                for (filter, coefficient) in self.filters[g].iter_mut().zip(self.coefficients) {
                    groups[g] = filter.process(groups[g], coefficient);
                }
            }
        }
        self.keys.finish_frame();
        let out = self.panel.tick(groups);
        self.tail = self.keys.active() || self.phase != 0 || !self.panel.at_rest();
        if !self.tail {
            self.panel.reset();
        }
        out
    }

    pub fn render(&mut self, out: &mut [f32]) {
        for frame in out {
            *frame = self.next_outputs().auxiliary_v as f32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fork::KEYS;

    #[test]
    fn anchor_transfers_match_the_offline_forks_at_three_rates() {
        for rate in [44100., 48000., 96000.] {
            let mut engine = Engine::new(rate);
            for k in KEYS {
                engine.reset();
                let mut fork = Fork::new(k, rate);
                let mut panel = Panel::new(rate, Controls::default());
                fork.strike(0.85);
                engine.note_on(k.note, 0.5);
                for i in 0..10000 {
                    if i == 3000 {
                        fork.sustain(true);
                        engine.set_sustain(true);
                    }
                    if i == 4000 {
                        fork.release();
                        engine.note_off(k.note);
                    }
                    if i == 5000 {
                        let p = Controls {
                            soft_pedal: true,
                            ..Default::default()
                        };
                        panel.set_controls(p);
                        engine.set_controls(p);
                    }
                    if i == 6500 {
                        fork.sustain(false);
                        engine.set_sustain(false);
                    }
                    let mut groups = [0.; 7];
                    groups[group(k.note).unwrap()] = fork.tick().pickup_v;
                    let expected = panel.tick(groups);
                    let actual = engine.next_outputs();
                    assert_eq!(actual.auxiliary_v, expected.auxiliary_v);
                    assert_eq!(actual.speaker_v, expected.speaker_v);
                }
                engine.set_controls(Controls::default());
            }
        }
    }

    #[test]
    fn each_key_and_group_boundary_produces_both_physical_outputs() {
        for rate in [8000., 44100., 48000., 96000.] {
            let mut engine = Engine::new(rate);
            for note in LOW..=HIGH {
                engine.reset();
                engine.note_on(note, 1.);
                let mut peak = [0_f64; 2];
                for _ in 0..(rate * 0.025) as usize {
                    let x = engine.next_outputs();
                    assert!(x.auxiliary_v.is_finite() && x.speaker_v.is_finite());
                    peak[0] = peak[0].max(x.auxiliary_v.abs());
                    peak[1] = peak[1].max(x.speaker_v.abs());
                }
                assert!(
                    peak[0] > 1e-5 && peak[1] > 1e-4,
                    "missing output on {note} at {rate}"
                );
            }
            engine.reset();
            engine.note_on(LOW - 1, 1.);
            engine.note_on(HIGH + 1, 1.);
            engine.note_on(65, f32::NAN);
            assert_eq!(engine.held_notes(), 0);
            assert_eq!(engine.next_outputs().auxiliary_v, 0.);
        }
    }

    #[test]
    fn host_and_audition_share_the_action_and_release_their_own_keys() {
        let mut e = Engine::new(48000.);
        e.note_on(53, 0.3);
        e.audition(53, 0.7);
        e.note_off(53);
        assert_eq!(e.held_notes(), 1u128 << 53);
        e.audition(54, 0.8);
        e.note_on(54, 0.5);
        e.audition_off();
        assert_eq!(e.held_notes(), 1u128 << 54);
        e.set_sustain(true);
        e.note_off(54);
        assert_eq!(e.held_notes(), 0);
        assert!(e.sounding());
        let mut x = [0_f32; 128];
        e.render(&mut x);
        assert!(x.iter().any(|v| v.abs() > 1e-5));
        e.choke(53);
        e.choke(54);
        e.set_sustain(false);
        for _ in 0..3000 {
            e.render(&mut x);
            if !e.sounding() {
                break;
            }
        }
        assert!(!e.sounding(), "post-choke electrical tail still active");
        e.note_on(54, 0.7);
        e.render(&mut x);
        e.reset();
        e.render(&mut x);
        assert!(x.iter().all(|v| *v == 0.));
    }
}

#[cfg(test)]
mod extended_tests {
    use super::*;

    #[test]
    fn full_midi_forks_tune_to_each_event_and_disabling_keeps_native_notes() {
        let mut engine = Engine::new(48000.);
        engine.note_on(0, 0.5);
        engine.audition(127, 0.5);
        assert_eq!(engine.held_notes(), 0);
        engine.set_extended(true);
        for n in [0u8, 127] {
            engine.reset();
            engine.note_on(n, 0.75);
            let f = 440. * 2_f64.powf((f64::from(n) - 69.) / 12.);
            let mut bins = [(0_f64, 0_f64); 3];
            for i in 0..48000 {
                let y = engine.next_outputs().auxiliary_v;
                let window = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / 48000.).cos();
                for ((a, b), ratio) in bins.iter_mut().zip([0.90, 1., 1.10]) {
                    let (sin, cos) =
                        (std::f64::consts::TAU * f * ratio * i as f64 / 48000.).sin_cos();
                    *a += y * window * sin;
                    *b += y * window * cos;
                }
            }
            let mag = bins.map(|(a, b)| a.hypot(b));
            assert!(mag[1] > mag[0] && mag[1] > mag[2], "note {n}, {mag:?}");
        }
        engine.note_on(40, 0.5);
        engine.audition(0, 0.6);
        engine.set_sustain(true);
        engine.set_extended(false);
        assert_eq!(engine.held_notes(), 1u128 << 40);
        engine.audition(127, 0.5);
        assert_eq!(engine.held_notes(), 1u128 << 40);
    }

    #[test]
    fn pickup_gap_changes_flux_and_keeps_the_fork_motion_identical() {
        let mut f = Fork::new(KEYS[1], 48000.);
        let mut other = Fork::new(KEYS[1], 48000.);
        other.set_pickup_gap_mm(1.2);
        f.strike(0.85);
        other.strike(0.85);
        let mut power = [0.; 2];
        for _ in 0..4000 {
            let a = f.tick();
            let b = other.tick();
            assert_eq!(a.sensed_m, b.sensed_m);
            assert_eq!(a.contact_n, b.contact_n);
            power[0] += a.pickup_v.powi(2);
            power[1] += b.pickup_v.powi(2);
        }
        assert!(power[1] < power[0] * 0.6);
        other.set_pickup_gap_mm(0.);
        for _ in 0..100 {
            f.tick();
            other.tick();
        }
        assert!((f.tick().pickup_v - other.tick().pickup_v).abs() < 1e-10);
    }
}
