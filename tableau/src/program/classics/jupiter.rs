//! Jupiter-8. The two VCOs feed a static high-pass and a swept low-pass.
//! B cross-modulates A. For sync, A resets B. See Roland's JUPITER-8
//! software synthesizer manual, p. 4. The voicings and scene edits are original.
use super::{envelope, finish, Program, ShippedPreset};
use crate::{
    assets::Source::*,
    input::AuxSendSource,
    patch::*,
    performance::{GlideMode, Mode, Priority, Retrigger},
};

const fn jupiter(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; 5],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Jupiter-8",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 20] = [
    jupiter("Opening Fanfare", &["Brass", "Keys"], ["Fanfare", "Muted", "Flare", "Octaves", "Stabs"]),
    jupiter("Rising Horns", &["Brass", "Expressive"], ["Horns", "Veil", "Blare", "Octaves", "Staccato"]),
    jupiter("Square Section", &["Brass", "Keys"], ["Section", "Mute", "Edge", "Octaves", "Chops"]),
    jupiter("Parade Strings", &["Pad", "Keys"], ["Strings", "Cellos", "Silk", "Hall", "Pizz"]),
    jupiter("Paper Lanterns", &["Pad", "Texture"], ["Glow", "Embers", "Flicker", "Drift", "Pluck"]),
    jupiter("Heliotrope", &["Pad", "Expressive"], ["Violet", "Shade", "Iris", "Haze", "Drops"]),
    jupiter("Fifth Avenue", &["Pad", "Keys"], ["Fifths", "Lower", "Glass", "Wide", "Chime"]),
    jupiter("Amber Clavi", &["Keys", "Pluck"], ["Clavi", "Damp", "Wires", "Swell", "Snap"]),
    jupiter("Reed Cabinet", &["Keys", "Expressive"], ["Reeds", "Felt", "Nasal", "Bellows", "Click"]),
    jupiter("Struck Prism", &["Bell", "Keys"], ["Prism", "Soft", "Steel", "Bloom", "Ping"]),
    jupiter("Octave Relay", &["Bass", "Seq"], ["Relay", "Sub", "Bite", "Glide", "Ticks"]),
    jupiter("Low Current", &["Bass", "Expressive"], ["Current", "Deep", "Growl", "Slide", "Short"]),
    jupiter("Rubber Steps", &["Bass", "Seq"], ["Steps", "Hollow", "Acid", "Glide", "Tight"]),
    jupiter("Sync Ribbon", &["Lead", "Expressive"], ["Ribbon", "Warm", "Rip", "Wide", "Pick"]),
    jupiter("Golden Solo", &["Lead", "Brass"], ["Solo", "Smoke", "Grit", "Wide", "Stab"]),
    jupiter("Square Glider", &["Lead", "Expressive"], ["Glider", "Pure", "Edge", "Wide", "Gate"]),
    jupiter("Twin Jets", &["Lead", "FX"], ["Jets", "Low", "Burn", "Wide", "Pulse"]),
    jupiter("Alloy Mallet", &["Bell", "Pluck"], ["Alloy", "Wood", "Chrome", "Tail", "Tick"]),
    jupiter("Reverse Sundial", &["Texture", "FX"], ["Sundial", "Dusk", "Halo", "Trail", "Flick"]),
    jupiter("Carrier Drift", &["FX", "Expressive"], ["Drift", "Calm", "Rasp", "Trail", "Chip"]),
];

const TRIM: [f32; PRESETS.len()] = [
    1.101, 0.912, 0.639, 0.835, 0.904, 0.966, 0.926, 1.474, 1.182, 1.350, 1.656, 1.030, 1.545,
    1.038, 1.492, 0.895, 1.083, 1.476, 0.839, 1.111,
];
const ENV: usize = Program::TIMBRE_ENV;
const CROSS: usize = MATRIX_FM + 1;
const VCF: usize = FILTER_TONES[1];

pub(super) fn build(p: &mut Program, i: usize) {
    // Wave pair, pitches (semitones), detune (cents), B level, HP, LP,
    // resonance, signed filter contour and separate amp and filter envelopes.
    #[rustfmt::skip]
    let (a, b, key_a, key_b, cents, level, hp, lp, q, amount, amp, filter) = match i {
        0  => (Saw, Saw,       0,  0,  9, 0.30, 0.16, 0.32, 0.25,  0.47, [  8., 460.,0.78, 209.], [ 34., 531.,0.22, 221.]),
        1  => (Saw, Pulse,     0,  0, -6, 0.20, 0.14, 0.22, 0.31,  0.54, [ 63., 560.,0.84, 335.], [205., 825.,0.48, 292.]),
        2  => (Pulse, Pulse,   0,  0,  4, 0.29, 0.24, 0.37, 0.16,  0.34, [  3., 314.,0.51, 111.], [  8., 204.,0.11, 147.]),
        3  => (Saw, Saw,       0,  0,-12, 0.33, 0.21, 0.51, 0.11,  0.25, [193.,1400.,0.88,1050.], [129.,1520.,0.67, 972.]),
        4  => (Pulse, Pulse,   0, 12,  5, 0.13, 0.28, 0.36, 0.42,  0.31, [291.,1320.,0.73,1710.], [410.,2080.,0.26,1130.]),
        5  => (Triangle, Saw,  0,  0, -8, 0.24, 0.15, 0.29, 0.51,  0.41, [238.,1950.,0.82,1390.], [871.,1730.,0.27,1080.]),
        6  => (Saw, Pulse,     0,  7,  3, 0.20, 0.19, 0.47, 0.19,  0.19, [102., 780.,0.70, 977.], [  7., 841.,0.07, 803.]),
        7  => (Pulse, Saw,     0, 12, -3, 0.17, 0.29, 0.31, 0.49,  0.51, [  2., 640.,0.10,  71.], [  2., 199.,0.04,  90.]),
        8  => (Triangle, Pulse,0,  0,  6, 0.19, 0.25, 0.45, 0.38,  0.18, [ 16., 470.,0.71, 122.], [  5., 271.,0.24,  74.]),
        9  => (Triangle, Sine, 0, 19,  2, 0.08, 0.23, 0.59, 0.12,  0.33, [  3.,2210.,0.04, 432.], [  2., 559.,0.03, 224.]),
        10 => (Saw, Pulse,   -12,-24,  2, 0.19, 0.02, 0.26, 0.24,  0.41, [  2., 370.,0.31,  78.], [  4., 149.,0.12,  57.]),
        11 => (Pulse, Saw,   -12,-12, -5, 0.25, 0.03, 0.24, 0.33,  0.29, [ 11.,1050.,0.80, 148.], [ 18., 779.,0.14, 137.]),
        12 => (Saw, Saw,     -12,  0,  0, 0.20, 0.06, 0.22, 0.66,  0.54, [  2., 506.,0.09,  66.], [  3., 291.,0.02,  73.]),
        13 => (Saw, Saw,       0,  7,  0, 0.35, 0.18, 0.52, 0.28,  0.25, [  3., 710.,0.69, 205.], [ 38., 607.,0.15, 222.]),
        14 => (Saw, Saw,       0,  0, 10, 0.28, 0.17, 0.42, 0.26,  0.38, [ 21., 605.,0.85, 261.], [ 94., 489.,0.30, 240.]),
        15 => (Pulse, Sine,    0,-12, -2, 0.18, 0.14, 0.47, 0.36,  0.20, [ 34., 870.,0.93, 304.], [ 29., 921.,0.31, 272.]),
        16 => (Saw, Pulse,     0, 12,  0, 0.33, 0.25, 0.60, 0.32,  0.23, [  6., 533.,0.65, 263.], [  4., 724.,0.07, 167.]),
        17 => (Triangle, Sine, 0, 16, 15, 0.05, 0.26, 0.68, 0.10,  0.17, [  2.,1300.,0.00, 389.], [  2., 374.,0.02, 231.]),
        18 => (Saw, Pulse,     0, 12, -8, 0.26, 0.21, 0.76, 0.56, -0.42, [121.,1880.,0.61,1120.], [  5.,1721.,0.04, 912.]),
        19 => (Pulse, Sine,    0,-24,  0, 0.00, 0.20, 0.44, 0.44,  0.35, [ 44.,1280.,0.72, 617.], [274., 951.,0.15, 527.]),
        _ => unreachable!(),
    };
    p.library.set_sources(&mut p.live.knobs, [a, b, Sine]);
    Program::timbre_envelope(&mut p.design.curves, envelope(filter));
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    k[ATTACK..=RELEASE].copy_from_slice(&envelope(amp));
    // A single serial path. Alternate the low-pass slope by choosing
    // the two-pole response or the four-stage IR3109 corner in Filter 2.
    k[SERIES] = 1.;
    k[MODE] = 1.;
    k[CUTOFF] = hp;
    k[RES] = 0.;
    k[CUT2] = lp;
    k[RES2] = q;
    k[TRACK + 1] = if matches!(i, 7 | 9 | 17) { 1. } else { 0.54 };
    k[VCF] = Program::core(if matches!(i, 3 | 6 | 8 | 9 | 17) {
        crate::studio::CORE_SVF_12
    } else {
        crate::studio::CORE_IR3109
    });
    d[ENV][CUT2] = amount;
    d[3][CUT2] = 0.065;
    d[PRESSURE][CUT2] = 0.16;
    d[SLIDE][RES2] = if q > 0.48 { -0.31 } else { 0.27 };

    k[RATE_1] = 0.74;
    k[RATE_2] = match i {
        3..=6 | 18 => 0.29,
        7 | 12 | 16 => 0.61,
        _ => 0.42,
    };
    let bass = (10..=12).contains(&i);
    for (j, (wave, key)) in [(a, key_a), (b, key_b)].into_iter().enumerate() {
        let pos = POSITIONS[j];
        k[pos + 1] = pitch_value(key as f32 + if j == 0 { 0. } else { cents as f32 / 100. });
        k[pos + 3] = if bass { 0.5 } else { [0.46, 0.54][j] };
        k[pos + 4] = if j == 0 { 0.32 } else { level };
        if i == 19 && j == 1 {
            // A fixed 110 Hz cross-modulator. The other B voices are audible.
            k[OSC_TRACK[j]] = 0.;
            continue;
        }
        let v = VARIATION[j];
        k[v[0]] = 0.026;
        k[v[2]] = 0.046;
        k[v[3]] = if bass { 0. } else { 0.68 };
        d[0][pos + 1] = 0.18 / 48.;
        *p.design.modifiers.get_mut(0, pos + 1) = 5; // wheel to vibrato
        if wave == Pulse {
            k[pos] = [0.37, 0.27][j];
            d[1][pos] = [0.16, -0.13][j];
        }
    }
    // Macros: brightness, high-pass cutoff, cross modulation, release.
    d[9][CUT2] = 0.18;
    d[10][CUTOFF] = if bass { 0.16 } else { 0.26 };
    d[11][CROSS] = 0.34;
    for start in ADSR {
        d[12][start + 3] = 0.21;
    }

    if (10..=16).contains(&i) {
        p.setup.mode = if matches!(i, 10 | 12) {
            Mode::Mono
        } else {
            Mode::Legato
        };
        k[GLIDE] = [0., 0.16, 0.05, 0.13, 0.18, 0.27, 0.11][i - 10];
    }
    if matches!(i, 12 | 13 | 16) {
        k[176] = 0.25; // B takes its sync resets from A.
        k[SYNC_DEPTH + 1] = 1.;
        d[ENV][POS_B + 1] = match i {
            12 => 0.21,
            13 => 0.34,
            _ => 0.17,
        };
        d[SLIDE][POS_B + 1] = -0.17;
    }
    match i {
        0 => {
            k[WAVE_X[1]] = 0.12;
            d[ENV][POS_B + 1] = -0.31 / 48.;
        }
        1 => {
            d[ENV][POS_B] = 0.37;
            k[VCF + 2] = 0.19;
            k[VCF + 3] = 1.; // Slew
        }
        2 => {
            k[POS_A] = 0.18;
            k[POS_B] = 0.51;
            d[ENV][POS_A] = 0.31;
        }
        3 => {
            for j in 0..2 {
                k[VARIATION[j][4]] = 0.51;
            }
            d[1][POS_B + 1] = 0.08 / 48.;
        }
        4 => {
            d[1][POS_A] = 0.33;
            d[1][POS_B] = -0.21;
            d[ENV][POS_B + 4] = 0.11;
        }
        5 => {
            k[OSC_SYMMETRY[0]] = 0.31;
            d[1][OSC_SYMMETRY[0]] = 0.19;
            d[SLIDE][OSC_SYMMETRY[0]] = 0.29;
        }
        6 => {
            k[POS_B] = 0.44;
            d[1][POS_B + 3] = 0.21;
        }
        7 => {
            k[POS_A] = 0.14;
            d[ENV][POS_A] = 0.28;
            d[ENV][CROSS] = 0.27;
        }
        8 => {
            p.design.input.aux_send = AuxSendSource::Pink;
            k[AUX] = 0.015;
            k[OSC_SYMMETRY[0]] = 0.67;
            d[1][POS_B] = 0.08;
        }
        9 | 17 => {
            k[CROSS] = if i == 9 { 0.13 } else { 0.32 };
            d[ENV][CROSS] = 0.42;
            d[SLIDE][CROSS] = 0.25;
            d[PRESSURE][OSC_SYMMETRY[0]] = -0.19;
        }
        10 => {
            p.setup.priority = Priority::Low;
            k[VCF + 2] = 0.14;
            k[VCF + 3] = 0.9; // Overload
        }
        11 => {
            k[POS_A] = 0.49;
            d[1][POS_A] = 0.08;
            d[PRESSURE][CROSS] = 0.24;
        }
        12 => k[OSC_SYMMETRY[1]] = 0.62,
        13 => p.setup.retrigger[1] = Retrigger::Always,
        14 => {
            p.setup.priority = Priority::High;
            for j in 0..2 {
                k[stack(j)..stack(j) + 3].copy_from_slice(&[1., 0.13, 0.48]);
            }
        }
        15 => {
            p.setup.glide_mode = GlideMode::Rate;
            k[POS_A] = 0.47;
            d[PRESSURE][POS_A] = -0.29;
        }
        16 => {
            k[CROSS] = 0.19;
            d[ENV][POS_B] = -0.19;
        }
        18 => {
            d[1][CUTOFF] = 0.12;
            d[1][POS_B + 1] = -0.17 / 48.;
            d[ENV][OSC_SYMMETRY[0]] = 0.31;
        }
        19 => {
            k[CROSS] = 0.43;
            d[ENV][CROSS] = 0.24;
            d[SLIDE][CROSS] = 0.26;
            d[1][POS_A] = 0.31;
        }
        _ => unreachable!(),
    }

    finish(p, PRESETS[i], TRIM[i], |slot, scene| {
        let k = &mut scene.knobs;
        let d = &mut scene.depth;
        match slot {
            1 => {
                k[CUT2] -= 0.08;
                k[RES2] *= 0.51;
                k[CROSS] *= 0.23;
                d[ENV][CROSS] *= 0.28;
                if (3..=6).contains(&i) {
                    k[POS_A + 1] -= 0.25;
                    k[POS_B + 1] -= 0.25;
                } else if bass {
                    k[POS_A + 4] *= 0.65;
                } else {
                    k[POS_B + 4] *= 0.48;
                }
            }
            2 => {
                k[CUT2] += 0.12;
                k[RES2] += 0.14;
                if matches!(i, 4 | 5) {
                    k[RATE_2] += 0.24;
                    d[1][CUT2] = 0.11;
                } else if matches!(i, 12 | 13 | 16) {
                    d[ENV][POS_B + 1] += 0.12;
                } else {
                    k[CROSS] += if matches!(i, 7 | 9 | 17 | 19) {
                        0.22
                    } else {
                        0.13
                    };
                }
            }
            3 => match i {
                0..=2 => k[POS_B + 1] += 0.25,
                3..=6 | 13..=16 => {
                    k[POS_A + 3] = 0.22;
                    k[POS_B + 3] = 0.78;
                    k[RELEASE] += 0.11;
                    d[1][POS_B + 3] = 0.15;
                }
                7..=9 => {
                    k[ATTACK] = 0.56;
                    k[RELEASE] = 0.71;
                    d[ENV][CUT2] *= 0.6;
                }
                10..=12 => k[GLIDE] += 0.25,
                _ => {
                    k[RELEASE] = 0.88;
                    k[SUSTAIN] = 0.46;
                    d[1][CUT2] = 0.16;
                }
            },
            _ => {
                k[ATTACK..=RELEASE].copy_from_slice(&envelope([2., 315., 0., 74.]));
                d[2][CUT2] = 0.24;
                k[CUTOFF] += 0.04;
            }
        }
        // Pulse-width plucks and cross-modulated mallets have different
        // transients even when played through the same pair of filters.
        match (i, slot) {
            (7, 1) => k[DECAY] = 0.59,
            (7, 2) => d[ENV][POS_A] = 0.4,
            (7, 3) => {
                k[DECAY] = 0.85;
                d[1][POS_A] = 0.21;
            }
            (7, 4) => k[POS_A] = 0.13,
            (17, 1) => k[POS_B + 1] = 0.75,
            (17, 2) => d[ENV][CROSS] = 0.48,
            (17, 3) => {
                k[DECAY] = 0.93;
                k[SUSTAIN] = 0.08;
                d[1][POS_B + 1] = 0.17 / 48.;
            }
            (17, 4) => k[DECAY] = 0.51,
            _ => {}
        }
    });
}
