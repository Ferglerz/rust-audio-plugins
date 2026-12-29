//! Thin, moving upper voices over a sustained tonal foundation.
use super::*;
use crate::{assets::Clip, studio::Analysis};
use std::{f32::consts::TAU, sync::Arc};

#[rustfmt::skip]
pub(super) const PRESETS: [super::ShippedPreset; 15] = [
    super::deep("Milk glass", ["Glass", "Milk", "Haze", "Prism", "Glow"]),
    super::deep("A bell underwater", ["Bell", "Bronze", "Foam", "Swell", "Deep"]),
    super::deep("Old negatives", ["Film", "Frame", "Grain", "Light", "Fade"]),
    super::deep("Window condensation", ["Window", "Dew", "Mist", "Sky", "Drop"]),
    super::deep("The ice shelf", ["Shelf", "Ice", "Snow", "Ridge", "Thaw"]),
    super::deep("Lenticular", ["Lens", "Glass", "Veil", "Focus", "Glint"]),
    super::deep("Cirrus radio", ["Cloud", "Wire", "Hiss", "Sky", "Signal"]),
    super::deep("The last tram", ["Tram", "Rail", "Steam", "Lights", "Depot"]),
    super::deep("Glass harmonica", ["Glass", "Rim", "Breath", "Ring", "Hum"]),
    super::deep("Sea of mirrors", ["Sea", "Glass", "Mist", "Horizon", "Wake"]),
    super::deep("Snow blindness", ["Snow", "Ice", "Veil", "Glare", "Shade"]),
    super::deep("Unsent letters", ["Letter", "Ink", "Paper", "Air", "Seal"]),
    super::deep("Dust in the beam", ["Light", "Dust", "Haze", "Beam", "Shade"]),
    super::deep("Silver nitrate", ["Silver", "Film", "Grain", "Flash", "Fade"]),
    super::deep("Lights across water", ["Water", "Lamp", "Fog", "Shore", "Glow"]),
];

// The root is exactly 32 FFT bins and the loop holds 256 whole cycles of C4.
// Bring different harmonics forward through the loop, so scanning and holding
// grains can pick out distinct colours without a percussive attack or a seam.
fn spectrum(name: &str, harmonics: [u8; 4]) -> Arc<Clip> {
    const RATE: u32 = 16744;
    const LEN: usize = 16384;
    let pcm: Vec<_> = (0..LEN)
        .map(|i| {
            let t = TAU * i as f32 / LEN as f32;
            let mut x = 0.41 * (256. * t).sin();
            for (j, h) in harmonics.iter().enumerate() {
                let breath = 0.55 + 0.45 * (t - j as f32 * TAU / 4.).cos();
                let phase = ((256 * i * *h as usize) % LEN) as f32 / LEN as f32;
                x += [0.23, 0.16, 0.11, 0.08][j] * breath * (TAU * phase).sin();
            }
            [(x * 32767.) as i16; 2]
        })
        .collect();
    Arc::new(Clip {
        name: format!("{name}.wav"),
        rate: RATE,
        analysis: Analysis::new(&pcm, RATE),
        pcm,
    })
}

// Pitch is expressed as semitones plus a small deviation in cents.
fn layers(p: &mut Program, tuning: [(Source, i8, i8, f32); 3], cutoff: f32, resonance: f32) {
    let k = &mut p.live.knobs;
    for (j, (kind, semis, cents, level)) in tuning.into_iter().enumerate() {
        p.library.set_source(k, j, kind);
        let pos = POSITIONS[j];
        k[pos + 1] = pitch_value(semis as f32 + cents as f32 * 0.01);
        k[pos + 4] = level;
    }
    k[CUTOFF] = cutoff;
    k[RES] = resonance;
}

// Move one upper layer to its own parallel filter.
fn veil(k: &mut [f32; N], osc: usize, cutoff: f32, mode: f32, resonance: f32) {
    k[FILTER_SENDS[0] + osc] = 0.;
    k[FILTER_SENDS[1] + osc] = 1.;
    k[CUT2] = cutoff;
    k[MODE2] = mode;
    k[RES2] = resonance;
    k[TRACK + 1] = 0.42;
}

pub(super) fn voice(p: &mut Program, i: usize) {
    use Source::*;
    match i {
        0 => {
            layers(
                p,
                [
                    (Triangle, 0, 0, 0.38),
                    (Additive, 0, 3, 0.34),
                    (Dsf, 12, -5, 0.10),
                ],
                0.54,
                0.18,
            );
            let k = &mut p.live.knobs;
            let a = additive(1);
            k[a..a + 7].copy_from_slice(&[0.28, 0.50, 0.58, 0.56, 0.10, 0., 0.018]);
            k[POS_C] = 0.34;
            k[stack(2) + 3] = 1. / 3.;
            p.live.depth[0][a + 2] = 0.39;
            p.live.depth[16][a + 3] = -0.32;
            p.live.depth[1][POS_C] = 0.27;
        }
        1 => {
            layers(
                p,
                [
                    (Table, -12, 0, 0.29),
                    (Dsf, 0, -4, 0.19),
                    (Additive, 12, 2, 0.29),
                ],
                0.47,
                0.31,
            );
            let k = &mut p.live.knobs;
            k[POS_B] = 0.16;
            let a = additive(2);
            k[a..a + 7].copy_from_slice(&[0.18, 0.52, 0.25, 0.69, 0., 0., 0.15]);
            veil(k, 2, 0.53, 0.33, 0.39);
            p.live.depth[0][POS_B] = 0.14;
            p.live.depth[1][a + 6] = 0.11;
            p.live.depth[15][CUT2] = -0.16;
            p.live.depth[17][a + 3] = -0.30;
        }
        2 => {
            layers(
                p,
                [
                    (Table, 0, 0, 0.36),
                    (Resynthesis, 0, -6, 0.28),
                    (Triangle, -12, 0, 0.15),
                ],
                0.57,
                0.22,
            );
            p.library.clips[1] = Some(spectrum("Emulsion", [2, 3, 6, 11]));
            let k = &mut p.live.knobs;
            k[POS_A] = 0.38;
            k[stack(0) + 4] = 0.13;
            let s = scan(1);
            k[s..s + 7].copy_from_slice(&[0.44, 0.50, 0.50, 0.87, 0.39, 0., 0.50]);
            p.live.depth[0][s + 1] = 0.47;
            p.live.depth[1][s] = 0.28;
            p.live.depth[16][POS_A] = -0.26;
            p.live.depth[15][stack(0) + 4] = 0.12;
        }
        3 => {
            layers(
                p,
                [
                    (Sine, 0, 0, 0.30),
                    (Table, 0, 4, 0.29),
                    (Sample, 12, 0, 0.23),
                ],
                0.49,
                0.16,
            );
            p.library.clips[2] = Some(spectrum("Droplets", [3, 4, 7, 12]));
            let k = &mut p.live.knobs;
            k[POS_B] = 0.41;
            let g = grain(2);
            k[g..g + 11].copy_from_slice(&[
                1., 0.51, 0.73, 0.42, 0.13, 0.008, 0.80, 0.42, 0.93, 1., 0.50,
            ]);
            veil(k, 2, 0.65, 0.32, 0.17);
            p.live.depth[0][g + 1] = -0.41;
            p.live.depth[15][g + 2] = 0.19;
            p.live.depth[16][g + 6] = -0.20;
            p.live.depth[1][POS_B] = 0.28;
        }
        4 => {
            layers(
                p,
                [
                    (Dsf, -12, 0, 0.33),
                    (Triangle, 0, 5, 0.22),
                    (Dsf, 7, 0, 0.11),
                ],
                0.44,
                0.29,
            );
            let k = &mut p.live.knobs;
            k[POS_A] = 0.53;
            k[stack(0) + 4] = 0.50;
            k[POS_C] = 0.12;
            k[stack(1)..stack(1) + 3].copy_from_slice(&[0.33, 0.08, 0.64]);
            p.live.depth[0][POS_A] = 0.29;
            p.live.depth[1][stack(0) + 4] = 0.41;
            p.live.depth[16][POS_C] = -0.10;
            p.live.depth[15][stack(1) + 1] = 0.05;
        }
        5 => {
            layers(
                p,
                [
                    (Additive, 0, 0, 0.55),
                    (Table, 0, -4, 0.23),
                    (Sine, 19, 2, 0.063),
                ],
                0.64,
                0.14,
            );
            let k = &mut p.live.knobs;
            let a = additive(0);
            k[a..a + 7].copy_from_slice(&[0.38, 0.5, 0.54, 0.52, 0.46, 0., 0.004]);
            k[stack(1)..stack(1) + 3].copy_from_slice(&[0.33, 0.04, 0.72]);
            p.live.depth[0][a + 4] = 0.42;
            p.live.depth[16][a + 2] = 0.43;
            p.live.depth[15][a + 3] = -0.36;
            p.live.depth[1][POS_C + 1] = 0.041 / 48.;
        }
        6 => {
            layers(
                p,
                [(Table, 0, 0, 0.40), (Dsf, 12, 3, 0.12), (Table, 0, -6, 0.21)],
                0.60,
                0.20,
            );
            let k = &mut p.live.knobs;
            k[POS_A] = 0.30;
            k[POS_B] = 0.17;
            k[POS_C] = 0.48;
            veil(k, 2, 0.68, 0.46, 0.21);
            p.live.depth[0][POS_C] = 0.45;
            p.live.depth[1][POS_B] = 0.15;
            p.live.depth[15][CUT2] = -0.21;
            p.live.depth[16][POS_A] = -0.23;
        }
        7 => {
            layers(
                p,
                [
                    (Table, 0, -2, 0.35),
                    (Sample, -12, 1, 0.34),
                    (Dsf, 0, 5, 0.13),
                ],
                0.48,
                0.26,
            );
            p.library.clips[1] = Some(spectrum("Traction", [2, 4, 5, 9]));
            let k = &mut p.live.knobs;
            k[PLAYBACK + 1] = 1.;
            let g = grain(1);
            k[g..g + 11].copy_from_slice(&[
                0.31, 0.23, 0.86, 0.30, 0.44, 0.012, 0.60, 0.64, 0.92, 0.97, 0.75,
            ]);
            k[POS_C] = 0.42;
            k[stack(2) + 3] = 2. / 3.;
            p.live.depth[0][g] = 0.26;
            p.live.depth[15][g + 7] = 0.29;
            p.live.depth[1][POS_C] = 0.31;
            p.live.depth[16][POS_C + 1] = -0.041 / 48.;
        }
        8 => {
            layers(
                p,
                [(Dsf, 0, -1, 0.30), (Sine, 0, 2, 0.25), (Table, 12, -2, 0.13)],
                0.56,
                0.22,
            );
            let k = &mut p.live.knobs;
            k[POS_A] = 0.14;
            k[stack(0)..stack(0) + 3].copy_from_slice(&[0.33, 0.05, 0.55]);
            k[NETWORK + 2] = 0.07;
            p.live.depth[0][POS_A] = 0.13;
            p.live.depth[15][NETWORK + 2] = 0.06;
            p.live.depth[1][stack(0) + 1] = 0.032;
            p.live.depth[16][POS_C + 1] = 0.023 / 48.;
        }
        9 => {
            layers(
                p,
                [
                    (Dsf, 0, 0, 0.31),
                    (Dsf, 0, -4, 0.18),
                    (Triangle, -12, 2, 0.16),
                ],
                0.51,
                0.22,
            );
            let k = &mut p.live.knobs;
            k[POS_A] = 0.36;
            k[POS_B] = 0.41;
            k[stack(0) + 3] = 1. / 3.;
            k[stack(1) + 3] = 1.;
            k[stack(1) + 4] = 0.5;
            p.live.depth[0][POS_A] = 0.29;
            p.live.depth[0][POS_B] = -0.34;
            p.live.depth[16][stack(1) + 4] = 0.45;
            p.live.depth[1][POS_B + 1] = 0.031 / 48.;
        }
        10 => {
            layers(
                p,
                [
                    (Triangle, 0, -1, 0.37),
                    (Sample, 0, 1, 0.29),
                    (Additive, 12, 4, 0.21),
                ],
                0.62,
                0.11,
            );
            p.library.clips[1] = Some(spectrum("Whiteout", [2, 5, 8, 13]));
            let k = &mut p.live.knobs;
            let g = grain(1);
            k[g..g + 11]
                .copy_from_slice(&[1., 0.19, 0.84, 0.35, 0.27, 0.016, 0.72, 1., 1., 0.975, 0.5]);
            let a = additive(2);
            k[a..a + 7].copy_from_slice(&[0.15, 0.50, 0.70, 0.72, 0.44, 0., 0.013]);
            p.live.depth[0][g + 4] = 0.22;
            p.live.depth[1][g + 5] = 0.014;
            p.live.depth[15][a + 2] = -0.29;
            p.live.depth[16][a + 4] = 0.33;
        }
        11 => {
            layers(
                p,
                [
                    (Table, 0, -3, 0.37),
                    (Triangle, 0, 4, 0.19),
                    (Dsf, -12, 0, 0.15),
                ],
                0.45,
                0.25,
            );
            let k = &mut p.live.knobs;
            k[POS_A] = 0.53;
            k[stack(0)..stack(0) + 5].copy_from_slice(&[0.67, 0.09, 0.56, 0.12, 0.21]);
            k[POS_C] = 0.25;
            p.live.depth[1][POS_A] = -0.31;
            p.live.depth[15][stack(0) + 3] = 0.11;
            p.live.depth[16][stack(0) + 4] = -0.18;
            p.live.depth[0][POS_C] = 0.22;
        }
        12 => {
            layers(
                p,
                [
                    (Sine, 0, 0, 0.29),
                    (Additive, -12, -1, 0.34),
                    (Table, 0, 5, 0.22),
                ],
                0.55,
                0.18,
            );
            let k = &mut p.live.knobs;
            let a = additive(1);
            k[a..a + 7].copy_from_slice(&[0.43, 0.50, 0.38, 0.56, 0.27, 0., 0.035]);
            k[POS_C] = 0.53;
            veil(k, 2, 0.62, 0.42, 0.33);
            p.live.depth[0][a + 6] = 0.021;
            p.live.depth[1][a + 3] = -0.33;
            p.live.depth[15][POS_C] = 0.37;
            p.live.depth[16][CUT2] = -0.18;
        }
        13 => {
            layers(
                p,
                [
                    (Table, 0, 0, 0.35),
                    (Resynthesis, 12, 0, 0.19),
                    (Table, 0, -4, 0.20),
                ],
                0.58,
                0.15,
            );
            p.library.clips[1] = Some(spectrum("Silver bath", [2, 3, 5, 8]));
            let k = &mut p.live.knobs;
            k[POS_A] = 0.22;
            let s = scan(1);
            k[s..s + 7].copy_from_slice(&[0.51, 0.20, 0.505, 0.95, 0.44, 0., 0.50]);
            veil(k, 1, 0.66, 0.14, 0.18);
            p.live.depth[15][s] = 0.31;
            p.live.depth[16][s + 6] = 0.0009;
            p.live.depth[0][POS_A] = 0.21;
            p.live.depth[1][CUT2] = -0.17;
        }
        14 => {
            layers(
                p,
                [(Table, 0, 0, 0.32), (Dsf, 7, -3, 0.13), (Dsf, 12, 3, 0.11)],
                0.59,
                0.18,
            );
            let k = &mut p.live.knobs;
            k[POS_B] = 0.13;
            k[POS_C] = 0.30;
            k[stack(2) + 3] = 1. / 3.;
            k[stack(0)..stack(0) + 3].copy_from_slice(&[0.33, 0.036, 0.52]);
            p.live.depth[0][POS_B] = 0.115;
            p.live.depth[15][POS_C] = -0.26;
            p.live.depth[16][stack(0) + 2] = 0.25;
            p.live.depth[1][POS_B + 1] = 0.037 / 48.;
        }
        _ => unreachable!(),
    }
}
