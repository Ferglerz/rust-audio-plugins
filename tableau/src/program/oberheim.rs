//! Oberheim Classics. Original Tableau voicings informed by the OB-X8 guide
//! and the FMR OB-Xa Patch Book for OB-Xd. See README for sources.
//! A and B are the two oscillators. Feed supplies breath and bow noise.
use super::{
    classics::{envelope, finish},
    Program, ShippedPreset,
};
use crate::{assets::Source::*, input::AuxSendSource, patch::*, performance::Mode};

const fn ob(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; 5],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Oberheim Classics",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 20] = [
    ob("Xa Brass Ensemble", &["Brass", "Keys"], ["Brass", "Mute", "Blare", "Wide", "Stab"]),
    ob("Concert Horns", &["Brass", "Expressive"], ["Horn", "Cup", "Bell", "Spread", "Tongue"]),
    ob("Pulse Section", &["Brass", "Keys"], ["Comp", "Soft", "Rip", "Pan", "Chop"]),
    ob("Trumpet Line", &["Brass", "Lead"], ["Trumpet", "Veil", "Forte", "Team", "Hit"]),
    ob("Cello Division", &["Pad", "Texture"], ["Celli", "Veil", "Bow", "Desks", "Pizz"]),
    ob("High Violins", &["Pad", "Texture"], ["Violin", "Silk", "Rosin", "Hall", "Spicc"]),
    ob("Four Pole Strings", &["Pad"], ["String", "Felt", "Edge", "Double", "Marcato"]),
    ob("Tape Choir", &["Pad", "Texture"], ["Vowel", "Hum", "Ah", "Choir", "Chant"]),
    ob("Slap Octave", &["Bass"], ["Slap", "Palm", "Pop", "Pair", "Fret"]),
    ob("Round Filter Bass", &["Bass"], ["Round", "Sub", "Growl", "Stack", "Pluck"]),
    ob("Rock Unison", &["Lead"], ["Rock", "Smoke", "Drive", "Crowd", "Punch"]),
    ob("Cross Sync", &["Lead", "Expressive"], ["Sync", "Reed", "Tear", "Double", "Zap"]),
    ob("Silk PWM", &["Lead"], ["Lead", "Hush", "Cut", "Twin", "Peck"]),
    ob("Breath Flute", &["Lead", "Expressive"], ["Flute", "Wood", "Air", "Duet", "Pipe"]),
    ob("Narrow Clav", &["Keys", "Pluck"], ["Clav", "Wool", "Wire", "Twin", "Damp"]),
    ob("Resonant Piano", &["Keys"], ["Piano", "Felt", "Tine", "Pair", "Key"]),
    ob("Click Organ", &["Keys"], ["Organ", "Flute", "Reed", "Spin", "Click"]),
    ob("Crown Celeste", &["Bell", "Keys"], ["Crown", "Felt", "Glass", "Halo", "Tap"]),
    ob("Sync Harp", &["Pluck"], ["Harp", "Gut", "Steel", "Chorus", "Pick"]),
    ob("Held Fifths", &["Seq", "FX"], ["Fifth", "Shade", "Peak", "Orbit", "Ping"]),
];

// Per-patch gains measured before variations, using the loudest 50 ms of each note.
const TRIM: [f32; PRESETS.len()] = [
    0.594, 0.804, 0.450, 0.691, 1.107, 0.842, 0.979, 0.918, 0.464, 1.716, 0.372, 0.804, 0.408,
    0.668, 0.448, 0.811, 0.527, 0.671, 1.054, 0.783,
];
const ENV: usize = Program::TIMBRE_ENV;

pub(super) fn build(p: &mut Program, i: usize) {
    // Wave pair, semitone offsets, B detune (cents), B mix, cutoff, resonance,
    // envelope depth, amp and filter ADSRs (ms except sustain).
    #[rustfmt::skip]
    let (a, b, low, high, cents, mix, cut, q, sweep, amp, filter) = match i {
        0 => (Saw, Saw, 0, 0, 8, 0.38, 0.29, 0.18, 0.49, [6., 520., 0.91, 370.], [38., 630., 0.34, 320.]),
        1 => (Saw, Saw, 0, 0, -5, 0.29, 0.32, 0.15, 0.25, [85., 850., 0.76, 320.], [152., 550., 0.24, 395.]),
        2 => (Pulse, Pulse, 0, 0, 4, 0.32, 0.25, 0.22, 0.38, [4., 650., 0.73, 172.], [29., 305., 0.28, 130.]),
        3 => (Saw, Pulse, 0, 0, -7, 0.23, 0.42, 0.31, 0.37, [16., 400., 0.77, 154.], [12., 310., 0.43, 145.]),
        4 => (Saw, Pulse, -12, -12, 6, 0.22, 0.32, 0.19, 0.29, [365., 980., 0.89, 1320.], [160., 1220., 0.49, 985.]),
        5 => (Saw, Pulse, 12, 12, -8, 0.21, 0.51, 0.23, 0.23, [256., 740., 0.84, 1230.], [106., 760., 0.74, 1460.]),
        6 => (Saw, Saw, 0, 0, 11, 0.35, 0.54, 0.13, 0.29, [210., 910., 0.88, 825.], [22., 890., 0.36, 630.]),
        7 => (Pulse, Pulse, 0, 0, -9, 0.19, 0.47, 0.69, 0.08, [198., 1210., 0.7, 1070.], [92., 1500., 0.61, 740.]),
        8 => (Pulse, Pulse, -12, -12, 3, 0.28, 0.32, 0.24, 0.46, [2., 520., 0.51, 91.], [2., 275., 0., 83.]),
        9 => (Saw, Pulse, -12, -12, -4, 0.25, 0.24, 0.53, 0.39, [3., 720., 0.38, 113.], [3., 415., 0.09, 105.]),
        10 => (Pulse, Pulse, 0, 0, 9, 0.24, 0.57, 0.33, 0.32, [4., 750., 0.8, 247.], [4., 665., 0.07, 207.]),
        11 => (Saw, Saw, 0, 12, 0, 0.36, 0.49, 0.32, 0.28, [3., 520., 0.74, 168.], [13., 720., 0.08, 154.]),
        12 => (Pulse, Pulse, 0, 0, -6, 0.29, 0.43, 0.4, 0.31, [26., 804., 0.64, 186.], [44., 1020., 0.21, 180.]),
        13 => (Triangle, Triangle, 0, 0, 5, 0.27, 0.46, 0.16, 0.18, [55., 460., 0.88, 206.], [5., 316., 0.09, 220.]),
        14 => (Pulse, Pulse, 0, 0, -3, 0.24, 0.27, 0.29, 0.47, [2., 1110., 0.06, 77.], [3., 455., 0.17, 88.]),
        15 => (Saw, Triangle, 0, 12, 1, 0.08, 0.36, 0.79, 0.14, [4., 3450., 0., 261.], [3., 370., 0., 220.]),
        16 => (Pulse, Pulse, 0, 12, 3, 0.18, 0.47, 0.61, 0.36, [5., 190., 0.83, 97.], [2., 83., 0., 70.]),
        17 => (Saw, Pulse, 0, 19, 7, 0.38, 0.57, 0.14, 0.26, [3., 2770., 0., 927.], [3., 414., 0., 290.]),
        18 => (Triangle, Pulse, 0, 4, 0, 0.22, 0.39, 0.19, 0.28, [2., 1830., 0.015, 595.], [4., 390., 0.09, 310.]),
        19 => (Saw, Saw, 0, 7, 2, 0.31, 0.52, 0.71, 0.17, [14., 600., 0.81, 495.], [3., 344., 0.16, 410.]),
        _ => unreachable!(),
    };
    p.library.set_sources(&mut p.live.knobs, [a, b, Sine]);
    Program::timbre_envelope(&mut p.design.curves, envelope(filter));
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    k[ATTACK..=RELEASE].copy_from_slice(&envelope(amp));
    k[CUTOFF] = cut;
    k[RES] = q;
    k[TRACK] = if matches!(i, 15..=17) { 1. } else { 0.56 };
    let four_pole = matches!(i, 0 | 2 | 6 | 9 | 14 | 17 | 18);
    k[TONE] = if matches!(i, 0 | 1 | 4 | 6) {
        Program::core(if four_pole {
            crate::studio::CORE_CEM3320
        } else {
            crate::studio::CORE_SEM
        })
    } else if four_pole {
        Program::core(crate::studio::CORE_CASCADE_24)
    } else {
        Program::core(crate::studio::CORE_SVF_12)
    };
    k[RATE_1] = 0.34;
    k[RATE_2] = 0.74;
    k[RATE_2 + 1] = 0.;
    k[241] = 0.11;
    k[242] = 0.17;
    // Pan successive voice cards as pairs. Keep bass notes centred.
    for (j, key) in [low, high].into_iter().enumerate() {
        let pos = POSITIONS[j];
        k[pos] = 0.5;
        k[pos + 1] = pitch_value(key as f32 + if j == 0 { 0. } else { cents as f32 / 100. });
        k[pos + 3] = 0.5;
        k[pos + 4] = if j == 0 { 0.34 } else { mix };
        let v = VARIATION[j];
        k[v[0]] = 0.038;
        k[v[2]] = 0.065;
        k[v[3]] = 0.87;
        k[v[4]] = match i {
            8..=13 => 0.,
            4..=7 => 0.59,
            _ => 0.28,
        };
        for card in 0..crate::engine::POLYPHONY {
            p.design.offsets.set_row(
                crate::unison::SpreadRow::Osc { osc: j, row: 1, stack: false },
                card,
                [-0.58, 0.58, -0.2, 0.2, 0.94, -0.94, 0.4, -0.4][card % 8],
            );
        }
        d[1][pos + 1] = (if matches!(i, 10..=13) { 0.046 } else { 0.012 }) / 48.;
        d[10][v[4]] = 0.39;
        d[11][v[0]] = 0.17;
    }
    // Keep both voice cards free to detune or sync. Mix pulse into the
    // saw on each card independently, with a small pressure-driven change.
    if matches!(i, 0 | 4 | 5 | 6 | 7 | 10) {
        k[WAVE_X[0]] = if a == Saw { 0.14 } else { 0.85 };
        k[WAVE_X[1]] = if b == Saw { 0.08 } else { 0.89 };
        d[PRESSURE][WAVE_X[1]] = if b == Saw { 0.13 } else { -0.15 };
    }
    d[ENV][CUTOFF] = sweep;
    d[3][CUTOFF] = 0.08;
    d[PRESSURE][CUTOFF] = 0.19;
    d[PRESSURE][DRIVE_A] = 0.21;
    d[SLIDE][RES] = if q > 0.58 { -0.32 } else { 0.24 };
    d[SLIDE][POS_B + 4] = 0.12;
    d[4][CUTOFF] = 0.17;
    d[9][CUTOFF] = 0.24;
    for a in ADSR {
        d[12][a + 3] = 0.16;
    }
    if (8..=13).contains(&i) {
        p.setup.mode = if i == 8 { Mode::Mono } else { Mode::Legato };
        k[GLIDE] = [0., 0.086, 0.21, 0.14, 0.26, 0.1][i - 8];
    }
    match i {
        0 => {
            k[MIX] = 0.21;
            k[TONE + 2] = 0.13;
            k[TONE + 3] = 1.; // Slew
            d[ENV][POS_B + 1] = -0.18 / 48.;
        }
        1 => {
            k[OSC_SYMMETRY[0]] = 0.47;
            d[ENV][OSC_SYMMETRY[0]] = 0.09;
            k[SYNC_DEPTH + 1] = 0.75;
            d[ENV][POS_B + 1] = 0.08;
        }
        2 => {
            k[POS_A] = 0.49;
            k[POS_B] = 0.54;
            k[SYNC_DEPTH + 1] = 0.68;
            d[ENV][POS_B] = 0.27;
        }
        3 => {
            k[POS_B] = 0.29;
            d[ENV][POS_A + 1] = -0.39 / 48.;
            d[SLIDE][POS_B] = 0.32;
        }
        4 => {
            k[POS_B] = 0.46;
            d[0][POS_B] = 0.14;
            d[0][CUTOFF] = 0.04;
        }
        5 => {
            k[POS_B] = 0.33;
            p.design.input.aux_send = AuxSendSource::Pink;
            k[AUX] = 0.018;
            k[RATE_1] = 0.26;
            d[0][POS_B] = 0.23;
        }
        6 => {
            k[POS_A + 1] = (k[POS_A + 1] - 0.04 / 48.).clamp(0., 1.);
            d[0][POS_B + 1] = 0.048 / 48.;
            d[0][POS_A + 1] = -0.028 / 48.;
        }
        7 => {
            k[POS_A] = 0.39;
            k[POS_B] = 0.31;
            k[MODE] = 0.19;
            d[0][CUTOFF] = 0.056;
            d[0][POS_A] = 0.21;
            d[SLIDE][MODE] = 0.23;
        }
        8 => {
            k[POS_A] = 0.36;
            k[POS_B] = 0.42;
            k[SYNC_DEPTH + 1] = 1.;
            d[ENV][POS_B + 1] = 0.25;
            d[3][MIX] = 0.2;
        }
        9 => {
            k[POS_B] = 0.44;
            k[DRIVE_A] = 0.29;
            d[ENV][POS_B] = 0.23;
        }
        10 => {
            k[POS_A] = 0.23;
            k[POS_B] = 0.19;
            k[SYNC_DEPTH + 1] = 1.;
            d[ENV][POS_B + 1] = 0.36;
            for j in 0..2 {
                k[stack(j)..stack(j) + 3].copy_from_slice(&[voice_value(4), 0.21, 0.42]);
            }
        }
        11 => {
            k[SYNC_DEPTH + 1] = 1.;
            d[ENV][POS_B + 1] = 0.23;
            d[SLIDE][POS_B + 1] = -0.24;
        }
        12 => {
            k[RATE_1] = 0.46;
            d[0][POS_A] = 0.24;
            d[0][POS_B] = -0.17;
            d[SLIDE][POS_A] = 0.27;
        }
        13 => {
            p.design.input.aux_send = AuxSendSource::Pink;
            k[AUX] = 0.038;
            d[ENV][AUX] = 0.115;
            d[PRESSURE][AUX] = 0.068;
        }
        14 => {
            k[POS_A] = 0.17;
            k[POS_B] = 0.21;
            d[ENV][POS_A] = 0.16;
            d[SLIDE][POS_B] = -0.12;
        }
        15 => {
            d[ENV][POS_B + 4] = 0.21;
            d[ENV][POS_B + 1] = 0.17 / 48.;
        }
        16 => {
            k[POS_A] = 0.43;
            k[POS_B] = 0.38;
            d[ENV][POS_B + 4] = 0.24;
            d[0][POS_B + 3] = 0.26;
            k[RATE_1] = 0.68;
        }
        17 => {
            k[POS_B] = 0.47;
            k[SYNC_DEPTH + 1] = 0.45;
            d[ENV][POS_B] = 0.21;
        }
        18 => {
            k[SYNC_DEPTH + 1] = 1.;
            d[ENV][POS_B + 1] = 0.15;
            d[SLIDE][POS_B] = 0.31;
        }
        19 => {
            k[RANDOM] = 0.77;
            d[7][CUTOFF] = 0.23;
            d[7][POS_B + 3] = 0.29;
            d[4][RANDOM] = 0.19;
        }
        _ => unreachable!(),
    }
    if k[SYNC_DEPTH + 1] > 0. {
        k[176] = 0.25; // Oscillator A resets B.
    }
    finish(p, PRESETS[i], TRIM[i], |slot, scene| {
        let k = &mut scene.knobs;
        match slot {
            1 => {
                k[CUTOFF] -= 0.09;
                k[RES] *= 0.62;
                k[POS_B + 4] *= 0.61;
                scene.depth[ENV][CUTOFF] *= 0.68;
            }
            2 => {
                k[CUTOFF] += 0.124;
                k[MIX] += 0.18;
                scene.depth[ENV][CUTOFF] += 0.13;
            }
            3 => {
                k[POS_A + 3] = 0.31;
                k[POS_B + 3] = 0.69;
                k[POS_B + 1] = (k[POS_B + 1] + 0.065 / 48.).clamp(0., 1.);
                scene.depth[0][POS_B + 3] = 0.22;
                k[RELEASE] = (k[RELEASE] + 0.095).min(1.);
            }
            _ => {
                k[ATTACK] = 0.02;
                k[DECAY] = 0.53;
                k[SUSTAIN] = 0.;
                k[RELEASE] = 0.37;
                scene.depth[ENV][CUTOFF] += 0.105;
            }
        }
        // The clav changes pulse width. The harp changes how far, and how
        // quickly, the second oscillator sweeps against the sync master.
        match (i, slot) {
            (14, 1) => k[POS_A] = 0.47,
            (14, 2) => scene.depth[ENV][POS_B] = 0.42,
            (14, 3) => {
                k[POS_B + 1] = (k[POS_B + 1] + 0.14 / 48.).clamp(0., 1.);
                k[POS_B] = 0.39;
                k[DECAY] = 0.83;
            }
            (14, 4) => k[DECAY] = 0.48,
            (18, 1) => k[SYNC_DEPTH + 1] = 0.24,
            (18, 2) => scene.depth[ENV][POS_B + 1] = 0.37,
            (18, 3) => {
                k[SYNC_DEPTH + 1] = 0.35;
                k[POS_B + 1] = 0.5;
                scene.depth[0][POS_B + 1] = 0.13 / 48.;
            }
            (18, 4) => scene.depth[ENV][POS_B] = -0.32,
            _ => {}
        }
    });
}
