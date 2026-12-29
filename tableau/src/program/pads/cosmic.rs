//! A steady pitch reference under a pair of moving, sometimes inharmonic voices.
use super::*;
use crate::assets::{Custom, Drawing};
use std::f32::consts::TAU;

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 10] = [
    cosmic("Redshift", ["Shift", "Core", "Halo", "Flare", "Beyond"]),
    cosmic("Binary Suns", ["Twins", "West", "East", "Zenith", "Eclipse"]),
    cosmic("Kuiper Dust", ["Dust", "Rock", "Ice", "Spark", "Shadow"]),
    cosmic("Eclipse Choir", ["Choir", "Hum", "Vowel", "Corona", "Umbra"]),
    cosmic("Lagrange Point", ["Poise", "Mass", "Drift", "Light", "Still"]),
    cosmic("Ion Tail", ["Comet", "Head", "Gas", "Plume", "Trail"]),
    cosmic("Vela Pulsar", ["Vela", "Star", "Spin", "Beam", "Echo"]),
    cosmic("Dark Matter", ["Mass", "Well", "Lens", "Arc", "Void"]),
    cosmic("Rings of Saturn", ["Rings", "Planet", "Band", "Glint", "Gap"]),
    cosmic("Last Transmission", ["Signal", "Carrier", "Tuning", "Beacon", "Fade"]),
];

const fn cosmic(name: &'static str, scenes: [&'static str; SLOTS.len()]) -> ShippedPreset {
    super::super::preset(name, &["Pad", "Deep", "Cosmic"], scenes)
}

// The upper register descends through four octaves as the long swell rises.
// A quiet fundamental keeps the pitch anchored between frames.
fn redshift() -> Custom {
    let cycles = [16., 8., 4., 2., 1.]
        .into_iter()
        .map(|octave| {
            (0..crate::waves::LEN)
                .map(|n| {
                    let t = TAU * n as f32 / crate::waves::LEN as f32;
                    0.22 * t.sin() + 0.53 * (octave * t).sin() + 0.23 * (octave * 3. * t).sin()
                })
                .collect()
        })
        .collect();
    Custom::try_from(Drawing {
        name: PRESETS[0].name.into(),
        cycles,
        transform: Default::default(),
    })
    .unwrap()
}

// Independent band for the high voice, so the bass can stay dark.
fn band(k: &mut [f32; N], osc: usize, cutoff: f32, resonance: f32) {
    k[SEND + osc] = 0.;
    k[FILTER_SENDS[1] + osc] = 1.;
    k[CUT2] = cutoff;
    k[MODE2] = 0.45;
    k[RES2] = resonance;
    k[TRACK + 1] = 0.72;
}

pub(super) fn voice(p: &mut Program, i: usize) {
    use Source::*;
    // Engine, semitones, cents and level for each layer, then F1 cutoff and resonance.
    #[rustfmt::skip]
    let (layers, cutoff, resonance) = match i {
        0 => ([(Triangle, -12, 0, 0.35), (Table, -12, 3, 0.33), (Sine, 19, -2, 0.09)], 0.57, 0.20),
        1 => ([(Dsf, 0, -3, 0.25), (Dsf, 0, 3, 0.25), (Table, 7, 2, 0.15)], 0.48, 0.22),
        2 => ([(Table, 0, 0, 0.39), (Additive, 12, -2, 0.26), (Dsf, 24, 4, 0.07)], 0.51, 0.16),
        3 => ([(Saw, -12, 0, 0.34), (Table, 0, 5, 0.23), (Dsf, 12, -4, 0.12)], 0.47, 0.36),
        4 => ([(Sine, 0, 0, 0.24), (Triangle, 7, 2, 0.22), (Sine, 12, -1, 0.14)], 0.52, 0.12),
        5 => ([(Table, 0, 0, 0.37), (Pulse, -12, 3, 0.13), (Additive, 19, 2, 0.19)], 0.41, 0.25),
        6 => ([(Dsf, 0, 0, 0.29), (Sine, 12, -4, 0.14), (Sine, 12, 4, 0.14)], 0.49, 0.24),
        7 => ([(Dsf, -12, 0, 0.34), (Saw, -12, 4, 0.25), (Table, 0, -3, 0.22)], 0.29, 0.32),
        8 => ([(Additive, 0, 0, 0.49), (Table, 7, 2, 0.19), (Dsf, 19, -4, 0.10)], 0.55, 0.17),
        9 => ([(Triangle, 0, 0, 0.34), (Dsf, -12, -3, 0.21), (Pulse, 12, 1, 0.09)], 0.43, 0.29),
        _ => unreachable!(),
    };
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    for (j, (kind, semis, cents, level)) in layers.into_iter().enumerate() {
        p.library.set_source(k, j, kind);
        let pos = POSITIONS[j];
        k[pos + 1] = pitch_value(semis as f32 + cents as f32 / 100.);
        k[pos + 3] = [0.48, 0.58, 0.42][j];
        k[pos + 4] = level;
    }
    k[CUTOFF] = cutoff;
    k[RES] = resonance;
    k[TRACK] = 0.61;
    match i {
        0 => {
            p.library.tables[1] = Some(redshift().into());
            k[POS_B] = 0.;
            d[12][POS_B] = 1.;
            d[0][POS_B + 1] = 0.039 / 48.;
            d[1][POS_C + 3] = 0.37;
            d[15][POS_B + 4] = 0.078;
            d[SLIDE][stack(1) + 4] = 0.21;
        }
        1 => {
            // Odd and triple-spaced partials trade places across the stereo field.
            k[POS_A] = 0.48;
            k[POS_B] = 0.48;
            k[stack(0) + 3] = 1. / 3.;
            k[stack(1) + 3] = 2. / 3.;
            d[0][POS_A] = 0.36;
            d[0][POS_B] = -0.36;
            d[1][POS_A + 3] = 0.36;
            d[1][POS_B + 3] = -0.36;
            d[15][POS_C + 1] = 0.033 / 48.;
            d[PRESSURE][stack(0) + 4] = 0.47;
        }
        2 => {
            let a = additive(1);
            k[a..a + 7].copy_from_slice(&[0.45, 0.50, 0.40, 0.37, 0.25, 0., 0.08]);
            band(k, 1, 0.72, 0.42);
            k[POS_C] = 0.17;
            d[0][a + 6] = 0.06;
            d[1][a + 2] = 0.38;
            d[15][CUT2] = -0.19;
            d[16][POS_C] = 0.15;
            d[SLIDE][a + 3] = -0.3;
        }
        3 => {
            // Slowly move between formants and an open pipe.
            for (key, core) in core_corners(0).into_iter().zip([
                crate::studio::CORE_FORMANT,
                crate::studio::CORE_HARMONIC,
                crate::studio::CORE_PIPE,
                crate::studio::CORE_BANK,
            ]) {
                k[key] = Program::core(core);
            }
            let [x, y] = core_axes(0);
            k[x] = 0.5;
            k[y] = 0.5;
            k[POS_B] = 0.37;
            k[POS_C] = 0.55;
            d[0][x] = 0.41;
            d[1][y] = -0.44;
            d[15][POS_B] = 0.27;
            d[16][POS_C] = -0.25;
            d[PRESSURE][x] = 0.33;
        }
        4 => {
            // The fifth phase-modulates the octave in a slow arc.
            k[NETWORK + 7] = 0.06;
            d[12][NETWORK + 7] = 0.34;
            d[1][POS_C + 3] = 0.37;
            d[15][POS_B + 1] = 0.017 / 48.;
            d[16][POS_B + 4] = -0.08;
            d[SLIDE][NETWORK + 7] = 0.18;
        }
        5 => {
            let a = additive(2);
            k[a..a + 7].copy_from_slice(&[0.3, 0.5, 0.24, 0.51, 0.5, 0., 0.025]);
            k[stack(0)..stack(0) + 3].copy_from_slice(&[2. / 3., 0.17, 0.9]);
            k[POS_A] = 0.46;
            k[POS_B] = 0.5;
            band(k, 2, 0.64, 0.3);
            d[0][POS_A] = 0.35;
            d[1][POS_B] = 0.22;
            d[15][a + 4] = 0.41;
            d[16][CUT2] = 0.13;
            d[PRESSURE][stack(0) + 3] = 0.23;
        }
        6 => {
            // Vary the beat rate between two octave tones around a fixed FM root.
            k[POS_A] = 0.14;
            d[0][POS_B + 1] = 0.035 / 48.;
            d[0][POS_C + 1] = -0.035 / 48.;
            d[1][POS_A] = 0.12;
            d[15][POS_C + 3] = 0.32;
            d[16][POS_B + 4] = 0.06;
            d[SLIDE][POS_A] = 0.25;
        }
        7 => {
            k[TONE] = Program::core(crate::studio::CORE_CASCADE_24);
            k[POS_A] = 0.56;
            k[POS_C] = 0.46;
            k[stack(1)..stack(1) + 3].copy_from_slice(&[1. / 3., 0.12, 0.78]);
            band(k, 2, 0.41, 0.51);
            d[0][POS_A] = 0.27;
            d[1][POS_C] = -0.38;
            d[15][CUT2] = 0.18;
            d[16][POS_C + 3] = -0.35;
            d[PRESSURE][RES2] = 0.19;
        }
        8 => {
            let a = additive(0);
            k[a..a + 7].copy_from_slice(&[0.32, 0.5, 0.61, 0.56, 0.2, 0., 0.006]);
            k[POS_C] = 0.36;
            k[stack(2) + 3] = 1.;
            k[MATRIX_RING + 7] = 0.17;
            d[12][MATRIX_RING + 7] = 0.56;
            d[0][a + 2] = 0.35;
            d[1][POS_C] = 0.25;
            d[15][POS_C + 3] = 0.36;
            d[SLIDE][a + 6] = 0.09;
        }
        9 => {
            // Filter the beacon and radio hiss together.
            band(k, 2, 0.59, 0.46);
            k[AUX] = 0.021;
            k[SEND + 3] = 0.;
            k[FILTER_SENDS[1] + 3] = 1.;
            k[POS_B] = 0.27;
            k[POS_C] = 0.35;
            d[0][POS_B] = 0.19;
            d[1][POS_C] = 0.2;
            d[15][CUT2] = 0.19;
            d[16][AUX] = 0.018;
            d[PRESSURE][POS_C + 1] = 0.1 / 48.;
        }
        _ => unreachable!(),
    }
}
