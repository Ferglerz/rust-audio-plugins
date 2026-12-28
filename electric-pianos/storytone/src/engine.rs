//! A soundboardless spinet string course projects its motion over the coil head.
use crate::amp::{Amplifier, Controls, Output};
use pleasant_dsp::struck_string::{CourseSpec, LiveCourse, Readout};

pub const LOW: u8 = 21;
pub const HIGH: u8 = 108;
/// One admissible plate ordering with all three documented plate sizes and
/// equal 44-key runs on T1's two 9-ohm inputs. Order requires inspection.
pub const PLATES: [u8; 8] = [8, 10, 10, 16, 8, 10, 10, 16];
pub fn plate(note: u8) -> Option<usize> {
    if !(LOW..=HIGH).contains(&note) {
        return None;
    }
    let mut n = note - LOW;
    PLATES.iter().position(|&width| {
        if n < width {
            true
        } else {
            n -= width;
            false
        }
    })
}

/// Estimated register scale of a short upright. The reference drawing depicts
/// a single string at the sensor and does not list a string scale or unisons.
pub fn scale(note: u8) -> Option<CourseSpec> {
    let _ = plate(note)?;
    let f = pleasant_dsp::instrument::midi_hz(note);
    let n = f64::from(note);
    let t = (n - 21.) / 87.;
    // Below the wound/plain transition, mass loading keeps bass lengths inside the case.
    let length = if note <= 49 {
        1.09 * ((0.69_f64 / 1.09).powf((n - 21.) / 28.))
    } else {
        0.69 * (0.048_f64 / 0.69).powf((n - 49.) / 59.)
    };
    let bass = ((49. - n) / 28.).max(0.);
    let stiffness = 0.00011 + 0.0013 * bass * bass + 0.0014 * t.powi(5);
    let loss = 2.0 + 6.0 * t * t;
    // The owner-recording fit uses one smooth register transition for the
    // effective hammer mass and felt stiffness, without per-note corrections.
    let treble = ((n - 51.) / 27.).clamp(0., 1.);
    Some(CourseSpec {
        frequency_hz: f,
        strings: 1,
        stiffness,
        length,
        tension: 560.,
        hammer_kg: 0.010 * (0.0025_f64 / 0.010).powf(t) * 0.45_f64.powf(treble),
        contact_k: 8e6 * (9.0_f64).powf(t) * 2.0_f64.powf(treble),
        contact_linear: 600.,
        strike_fraction: 0.128 - 0.027 * t,
        unison_cents: 0.,
        read_imbalance: 0.,
        losses_db_s: [
            loss,
            loss * 1.16,
            loss * 1.45,
            loss * 1.8,
            loss * 2.2,
            loss * 2.6,
        ],
        hammer_width_m: 0.009 - 0.005 * t,
        has_damper: note <= 88,
        damper_loss: 46. + 24. * t,
        readout: Readout::Displacement {
            fraction: (0.060 / length).min(0.40),
            aperture_m: 0.030,
        },
    })
}

struct Voice {
    course: LiveCourse,
    rate: f64,
    soft: bool,
    flux: f64,
    last_x: f64,
}
impl Voice {
    fn tick(&mut self, rate: f64, field_width: f64) -> f64 {
        let x = self.course.host_sample();
        // Difference flux linkage around rest; positive coefficient corresponds
        // to magnetizing the string along the already established pole field.
        // A fixed, assumed 3 mm effective field width bounds large excursions.
        let linked = 0.000002 * (x / field_width).atan();
        self.last_x = x;
        let voltage = -(linked - self.flux) * rate;
        self.flux = linked;
        voltage
    }
    fn clear(&mut self) {
        self.course.clear();
        self.flux = 0.;
        self.last_x = 0.;
    }
}

use pleasant_dsp::struck_keys::{StrikeKeys, StruckAction};
impl StruckAction for Voice {
    fn apply_wear(&mut self, wear: pleasant_dsp::wear::Wear) {
        self.course.set_wear(wear);
    }
    fn strike_key(&mut self, v: f32) {
        let speed =
            (0.16 + 3.4 * f64::from(v.clamp(0., 1.)).powf(1.5)) * if self.soft { 0.62 } else { 1. };
        self.course.strike_speed(speed);
    }
    fn sustain(&mut self, down: bool) {
        self.course.sustain(down);
    }
    fn release(&mut self) {
        self.course.release();
    }
    fn clear(&mut self) {
        self.clear();
    }
    fn quiet(&self) -> bool {
        self.course.quiet(1e-13)
    }
    fn reposition(&mut self, gap: f64) {
        self.flux = 0.000002 * (self.last_x / (0.003 + gap)).atan();
    }
    fn step_output(&mut self, gap: f64) -> f64 {
        self.tick(self.rate, 0.003 + gap)
    }
}

#[derive(Default, Clone, Copy)]
pub struct Taps {
    pub pickups_v: [f64; 2],
    pub plate_emf_v: [f64; 8],
    pub amplifier: Output,
}

pub struct Engine {
    keys: StrikeKeys<Voice>,
    plates: [usize; 128],
    voicing: [f64; 128],
    soft: bool,
    amp: Amplifier,
    tail: bool,
    quiet_samples: u32,
    tail_hold: u32,
    phase: u8,
}
impl Engine {
    pub fn new(rate: f64) -> Self {
        assert!(rate.is_finite() && rate >= 8000.);
        let steps = (176400. / rate).ceil().max(1.) as usize;
        let keys = StrikeKeys::new(rate, LOW, HIGH, |n| {
            let nearest = n.clamp(LOW, HIGH);
            let mut spec = scale(nearest).unwrap();
            if n != nearest {
                spec.frequency_hz = pleasant_dsp::instrument::midi_hz(n);
            }
            Voice {
                course: LiveCourse::at_rates(spec, rate * steps as f64, steps),
                rate,
                soft: false,
                flux: 0.,
                last_x: 0.,
            }
        });
        Self {
            keys,
            plates: std::array::from_fn(|i| plate((i as u8).clamp(LOW, HIGH)).unwrap()),
            voicing: [1.; 128],
            amp: Amplifier::new(rate, Controls::default()),
            soft: false,
            tail: false,
            quiet_samples: 0,
            tail_hold: (rate * 0.08).ceil() as u32,
            phase: 0,
        }
    }
    pub fn set_age(&mut self, age: pleasant_dsp::wear::Age) {
        self.keys.set_age(age);
    }

    pub fn reset(&mut self) {
        self.set_soft(false);
        self.set_sustain(false);
        self.keys.reset();
        self.tail = false;
        self.phase = 0;
        self.quiet_samples = 0;
        self.amp.reset();
    }
    pub fn set_controls(&mut self, controls: Controls) {
        self.amp.set_controls(controls);
    }
    /// Signed relative coil/longitudinal-string voicing, unity by default.
    pub fn set_voicing(&mut self, n: u8, factor: f64) {
        if (LOW..=HIGH).contains(&n) && factor.is_finite() {
            self.voicing[usize::from(n)] = factor.clamp(-2., 2.);
        }
    }
    pub fn set_soft(&mut self, down: bool) {
        if self.soft != down {
            self.soft = down;
            self.keys.actions_mut().for_each(|voice| voice.soft = down);
        }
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
    pub fn next_outputs(&mut self) -> Taps {
        if !self.sounding() {
            return Taps::default();
        }
        self.phase = self.phase.wrapping_add(1);
        let mut plate_emf_v = [0.; 8];
        self.keys.begin_frame();
        self.keys.step_sources(|n, emf| {
            let i = usize::from(n);
            plate_emf_v[self.plates[i]] += emf * self.voicing[i];
        });
        self.keys.finish_frame();
        let pickups_v = [plate_emf_v[..4].iter().sum(), plate_emf_v[4..].iter().sum()];
        let amplifier = self.amp.tick(pickups_v);
        // A bias-bypass capacitor can retain an inaudible charge for seconds.
        // Preserve the complete electrical tail through 80 ms under -150 dBV.
        self.quiet_samples = if !self.keys.active() && amplifier.auxiliary_v.abs() < 3e-8 {
            self.quiet_samples + 1
        } else {
            0
        };
        self.tail = self.quiet_samples < self.tail_hold
            && (self.keys.active() || self.phase != 0 || !self.amp.at_rest());
        if !self.tail {
            self.amp.reset();
        }
        Taps {
            pickups_v,
            plate_emf_v,
            amplifier,
        }
    }
    pub fn render(&mut self, samples: &mut [f32]) {
        for s in samples {
            *s = self.next_outputs().amplifier.auxiliary_v as f32;
        }
    }
}
