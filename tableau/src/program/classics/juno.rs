//! One DCO register with separately switched saw and pulse, a square sub,
//! shared contour and the unified Analog Chorus engine.
use super::{envelope, finish, Program, ShippedPreset};
use crate::{
    assets::Source::*,
    effects::{ChorusMode, CHORUS},
    patch::*,
};

const fn juno(
    name: &'static str,
    tags: &'static [&'static str],
    voice: &'static str,
) -> ShippedPreset {
    ShippedPreset {
        bank: "JUNO-60",
        name,
        tags,
        scenes: [voice, "Dry", "Chorus II", "Bloom", "Chop"],
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 20] = [
    juno("Six Voice Strings", &["Pad", "Keys"], "Strings"),
    juno("Pulse Blanket", &["Pad", "Texture"], "Blanket"),
    juno("Sea Glass Choir", &["Pad", "Expressive"], "Choir"),
    juno("Slow Polaroid", &["Pad", "Texture"], "Exposure"),
    juno("June Brass", &["Brass", "Keys"], "Brass"),
    juno("Neon Comp", &["Keys", "Brass"], "Neon"),
    juno("Saw Chords", &["Keys"], "Saw"),
    juno("Square Pavilion", &["Keys"], "Pavilion"),
    juno("Sub Octave Organ", &["Keys"], "Organ"),
    juno("Chorus Piano", &["Keys", "Pluck"], "Piano"),
    juno("Pulse Bell", &["Bell", "Keys"], "Bell"),
    juno("Clockwork Harp", &["Pluck", "Seq"], "Harp"),
    juno("Plastic Pick", &["Pluck", "Keys"], "Pick"),
    juno("Bouncing Filter", &["Seq", "Pluck"], "Bounce"),
    juno("Metro Sub", &["Bass"], "Metro"),
    juno("PWM Bass", &["Bass", "Seq"], "PWM"),
    juno("Resin Bass", &["Bass", "Expressive"], "Resin"),
    juno("Bright Arcade", &["Lead", "Keys"], "Arcade"),
    juno("Satin Square", &["Lead", "Expressive"], "Satin"),
    juno("Inverted Tide", &["FX", "Texture"], "Tide"),
];

const TRIM: [f32; PRESETS.len()] = [
    2.850, 1.007, 1.945, 2.850, 1.710, 2.246, 1.588, 0.924, 0.882, 3.040, 0.906, 1.774, 1.212,
    2.375, 0.735, 0.752, 0.940, 2.205, 0.800, 2.850,
];
const CH: usize = effect(CHORUS);

pub(super) fn build(p: &mut Program, i: usize) {
    // Saw, pulse and sub levels, width, LFO and envelope PWM, cutoff,
    // resonance, signed VCF contour, chorus mix and shared ADSR.
    #[rustfmt::skip]
    let ([saw,pulse,sub], width, lfo, pwm, cut, q, contour, wet, adsr) = match i {
        0 => ([0.31,0.22,0.05], 0.43,0.21,0., 0.48,0.11,0.24,0.47, [248.,940.,0.82,960.]),
        1 => ([0.,0.34,0.14], 0.52,0.37,0., 0.39,0.18,0.23,0.51, [368.,1250.,0.73,1840.]),
        2 => ([0.13,0.31,0.], 0.18,0.12,0.17, 0.41,0.54,0.14,0.42, [189.,1500.,0.65,1550.]),
        3 => ([0.33,0.,0.12], 0.5,0.,0., 0.23,0.26,0.48,0.54, [735.,1980.,0.71,2410.]),
        4 => ([0.35,0.23,0.12], 0.21,0.,0.28, 0.29,0.19,0.45,0.31, [55.,608.,0.59,226.]),
        5 => ([0.3,0.19,0.07], 0.61,0.09,0., 0.26,0.34,0.51,0.37, [5.,631.,0.38,138.]),
        6 => ([0.38,0.,0.], 0.5,0.,0., 0.37,0.16,0.36,0.44, [7.,800.,0.58,338.]),
        7 => ([0.,0.34,0.], 0.5,0.,0., 0.48,0.29,0.24,0.33, [13.,710.,0.63,418.]),
        8 => ([0.1,0.25,0.26], 0.47,0.05,0., 0.43,0.42,0.22,0.26, [4.,185.,0.06,67.]),
        9 => ([0.3,0.18,0.09], 0.4,0.,-0.28, 0.36,0.3,0.43,0.45, [3.,2470.,0.11,527.]),
        10 => ([0.,0.38,0.], 0.07,0.,0.34, 0.59,0.63,0.23,0.36, [2.,2020.,0.,1090.]),
        11 => ([0.31,0.,0.06], 0.5,0.,0., 0.31,0.38,0.48,0.21, [2.,1120.,0.,595.]),
        12 => ([0.,0.34,0.08], 0.43,0.,-0.36, 0.39,0.22,0.35,0.17, [2.,588.,0.05,163.]),
        13 => ([0.28,0.14,0.1], 0.26,0.14,0., 0.2,0.71,0.54,0.12, [4.,373.,0.,80.]),
        14 => ([0.14,0.,0.32], 0.5,0.,0., 0.21,0.16,0.27,0., [3.,640.,0.66,87.]),
        15 => ([0.,0.3,0.25], 0.47,0.31,0., 0.27,0.23,0.34,0.14, [2.,496.,0.43,122.]),
        16 => ([0.35,0.,0.19], 0.5,0.,0., 0.19,0.59,0.46,0.09, [7.,716.,0.22,106.]),
        17 => ([0.27,0.26,0.], 0.17,0.09,0., 0.54,0.25,0.28,0.27, [4.,650.,0.75,145.]),
        18 => ([0.,0.36,0.055], 0.51,0.12,0., 0.4,0.31,0.18,0.38, [34.,785.,0.83,275.]),
        19 => ([0.28,0.2,0.], 0.31,0.22,0., 0.77,0.64,-0.49,0.46, [467.,2780.,0.14,1710.]),
        _ => unreachable!(),
    };
    p.library.set_sources(&mut p.live.knobs, [Saw, Pulse, Sine]);
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    let octave = match i {
        8 | 10 => 0.25,
        15 | 16 => -0.25,
        _ => 0.,
    };
    // A single phase drives both waveforms. The bottom edge interpolates
    // Saw to Pulse, leaving Position available for pulse width modulation.
    let level = saw + pulse;
    k[WAVE_X[0]] = pulse / level;
    k[POS_A] = width;
    k[POS_A + 1] = 0.5 + octave;
    k[POS_A + 3] = 0.5;
    k[POS_A + 4] = level;
    d[0][POS_A + 1] = 0.19 / 48.;
    *p.design.modifiers.get_mut(0, POS_A + 1) = 5;
    // Metro Sub needs a sub louder than the parent. Give its square an
    // independent level. The other 19 use the companion in Unison.
    if sub > level {
        k[POS_B] = 0.5;
        k[POS_B + 1] = 0.25 + octave;
        k[POS_B + 3] = 0.5;
        k[POS_B + 4] = sub;
        d[0][POS_B + 1] = 0.19 / 48.;
        *p.design.modifiers.get_mut(0, POS_B + 1) = 5;
        d[10][POS_B + 4] = 0.18;
    } else {
        let [gain, wave, shift] = LOWER[0];
        k[gain] = sub / level;
        k[wave] = 1.;
        k[shift] = 0.5;
        d[10][gain] = (1. - k[gain]).min(0.47);
    }
    if i == 4 {
        k[TONE + 2] = 0.17;
        k[TONE + 3] = 1.; // Slew
    }
    // Gate VCA on the organ, comp and inverted sweep keeps the oscillator
    // audible after the filter envelope has died away.
    let env = if matches!(i, 5 | 8 | 19) {
        Program::timbre_envelope(&mut p.design.curves, envelope(adsr));
        k[ATTACK..=RELEASE].copy_from_slice(&envelope([4., 120., 1., 63.]));
        Program::TIMBRE_ENV
    } else {
        k[ATTACK..=RELEASE].copy_from_slice(&envelope(adsr));
        2
    };
    k[CUTOFF] = cut;
    k[RES] = q;
    k[TRACK] = if i == 10 { 1. } else { 0.52 };
    k[TONE] = Program::core(if matches!(i, 0 | 4 | 13) {
        crate::studio::CORE_IR3109
    } else {
        crate::studio::CORE_CASCADE_24
    });
    if matches!(i, 0 | 2 | 6 | 9..=12 | 17 | 19) {
        k[SERIES] = 1.;
        k[MODE2] = 1.;
        k[CUT2] = if matches!(i, 2 | 10 | 19) { 0.34 } else { 0.22 };
        k[RES2] = 0.;
    }
    k[RATE_1] = 0.73;
    k[RATE_2] = match i {
        1 | 19 => 0.22,
        15 | 17 => 0.59,
        _ => 0.36,
    };
    k[RATE_2 + 1] = 0.;
    d[1][POS_A] = lfo;
    d[env][POS_A] = pwm;
    d[env][CUTOFF] = contour;
    d[3][CUTOFF] = 0.07;
    d[PRESSURE][CUTOFF] = 0.17;
    d[SLIDE][RES] = if q >= 0.5 { -0.29 } else { 0.27 };
    d[SLIDE][POS_A] = if width > 0.45 { -0.22 } else { 0.25 };
    d[9][CUTOFF] = 0.18;
    if pulse == 0. {
        d[SLIDE][WAVE_X[0]] = 0.19;
    }
    d[11][CH + 5] = 0.31;
    for a in ADSR {
        d[12][a + 3] = 0.19;
    }
    p.design.chorus_mode = ChorusMode::AnalogI;
    k[CH..CH + 7].copy_from_slice(&[0.5, 0.5, 0.75, 1., 0., wet, 1.]);
    finish(p, PRESETS[i], TRIM[i], |slot, scene| {
        let k = &mut scene.knobs;
        match slot {
            1 => {
                k[CH + 5] = 0.;
                k[CH + 6] = 0.;
            }
            2 => {
                k[CH + 5] = 0.53;
            }
            3 => {
                k[ATTACK] = (k[ATTACK] + 0.38).min(0.87);
                k[RELEASE] = (k[RELEASE] + 0.18).min(1.);
                k[CUTOFF] += 0.08;
            }
            _ => {
                k[ATTACK..=RELEASE].copy_from_slice(&envelope([2., 356., 0., 105.]));
                k[RES] += 0.11;
            }
        }
        // Dry, Chorus II, Bloom and Chop each use the single DCO's own
        // wave balance, sub and shared contour.
        match (i, slot) {
            (9, 1) => k[LOWER[0][0]] = 0.,
            (9, 2) => k[WAVE_X[0]] = 0.68,
            (9, 3) => scene.depth[env][POS_A] = 0.39,
            (9, 4) => k[CUT2] = 0.31,
            (11, 1) => k[CUTOFF] = 0.22,
            (11, 2) => k[WAVE_X[0]] = 0.19,
            (11, 3) => {
                k[DECAY] = 0.9;
                scene.depth[env][WAVE_X[0]] = 0.86;
            }
            (11, 4) => k[DECAY] = 0.48,
            (12, 1) => k[POS_A] = 0.19,
            (12, 2) => scene.depth[1][POS_A] = 0.28,
            (12, 3) => k[LOWER[0][0]] = 0.51,
            (12, 4) => scene.depth[env][POS_A] = 0.47,
            (13, 1) => k[RES] = 0.43,
            (13, 2) => k[POS_A] = 0.15,
            (13, 3) => {
                k[DECAY] = 0.8;
                k[RATE_2] = 0.78;
                scene.depth[1][CUTOFF] = 0.23;
            }
            (13, 4) => scene.depth[env][CUTOFF] = 0.32,
            _ => {}
        }
    });
    // Per-scene Analog Chorus mode overrides for Chorus II and Bloom scenes.
    p.library.store(2, &p.design);
    if let Some(t) = p.library.snapshots[2].as_mut() {
        std::sync::Arc::make_mut(t).chorus_mode = ChorusMode::AnalogII;
    }
    if matches!(i, 2 | 8 | 9 | 10 | 19) {
        p.library.store(3, &p.design);
        if let Some(t) = p.library.snapshots[3].as_mut() {
            std::sync::Arc::make_mut(t).chorus_mode = ChorusMode::AnalogDual;
        }
    }
}
