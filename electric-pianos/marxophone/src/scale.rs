//! Assumed Marxophone compass. Lengths, tension, stiffness, and chord pitches are
//! not from a measured specimen. See the crate README.

use pleasant_dsp::instrument::midi_hz;
use pleasant_dsp::struck_string::{CourseSpec, Readout};

pub const MELODY_LOW: u8 = 60;
pub const MELODY_HIGH: u8 = 84;
pub const MELODY_COUNT: usize = (MELODY_HIGH - MELODY_LOW + 1) as usize;

/// C, G, F, and A minor. Each group is three open strings, plucked together.
pub const CHORD_NOTES: [[u8; 3]; 4] = [[48, 52, 55], [55, 59, 62], [53, 57, 60], [57, 60, 64]];
pub const CHORD_LABELS: [&str; 4] = ["C", "G", "F", "Am"];

pub fn melody(note: u8) -> CourseSpec {
    let t = f64::from(note.saturating_sub(MELODY_LOW)) / f64::from(MELODY_HIGH - MELODY_LOW);
    let length = 0.46 * (0.19_f64 / 0.46).powf(t);
    let loss = 1.8 + 2.4 * t;
    CourseSpec {
        frequency_hz: midi_hz(note),
        strings: 2,
        stiffness: 0.00045 + 0.0011 * t * t,
        length,
        tension: 95. + 35. * t,
        hammer_kg: 0.0018,
        contact_k: 4.0e8,
        contact_linear: 1.2e5,
        strike_fraction: 0.15 - 0.04 * t,
        unison_cents: 3.2,
        read_imbalance: 0.03,
        losses_db_s: [
            loss,
            loss * 1.25,
            loss * 1.6,
            loss * 2.05,
            loss * 2.6,
            loss * 3.3,
        ],
        hammer_width_m: 0.0035,
        has_damper: true,
        damper_loss: 36. + 10. * t,
        readout: Readout::BearingForce,
    }
}

pub fn chord_string(note: u8) -> CourseSpec {
    let t = (f64::from(note) - 48.) / 16.;
    let length = 0.62 * (0.40_f64 / 0.62).powf(t.clamp(0., 1.));
    let loss = 1.2 + t;
    CourseSpec {
        frequency_hz: midi_hz(note),
        strings: 1,
        stiffness: 0.0003,
        length,
        tension: 80.,
        hammer_kg: 0.0012,
        contact_k: 8.0e6,
        contact_linear: 400.,
        strike_fraction: 0.18,
        unison_cents: 0.,
        read_imbalance: 0.,
        losses_db_s: [
            loss,
            loss * 1.3,
            loss * 1.7,
            loss * 2.2,
            loss * 2.8,
            loss * 3.4,
        ],
        hammer_width_m: 0.008,
        has_damper: false,
        damper_loss: 4.,
        readout: Readout::BearingForce,
    }
}

pub fn melody_index(note: u8) -> Option<usize> {
    if (MELODY_LOW..=MELODY_HIGH).contains(&note) {
        Some(usize::from(note - MELODY_LOW))
    } else {
        None
    }
}

pub fn contact_steps(host_rate: f64) -> usize {
    if host_rate <= 48_000. {
        4
    } else if host_rate <= 96_000. {
        2
    } else {
        1
    }
}
