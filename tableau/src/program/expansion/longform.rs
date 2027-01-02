//! Tectonic & Longform bank (30 presets): long time-domain sound design (15 s – 120 s+).
//! Prime-ratio beat-frequency formulas, asynchronous looping Env 6/7/8, 4-corner core pad
//! journeys, continuous Body material morphs, Orbit tours, and chord-aware ecosystems.
use super::helpers::*;
use crate::{
    assets::{NoiseColor, Source::*},
    effects::{ChorusMode, CHORUS, DELAY, PHASER, REVERB, STEREOIZER},
    patch::*,
    program::{Program, ShippedPreset},
    studio::{
        CORE_BANK, CORE_CASCADE_24, CORE_COMB_MINUS, CORE_COMB_PLUS, CORE_FORMANT, CORE_HARMONIC,
        CORE_NOTCH, CORE_OTA, CORE_PIPE, CORE_SEM, CORE_STRING, CORE_SVF_12,
    },
};

const fn long(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Tectonic & Longform",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    long("Continental Drift",    &["Pad", "Deep", "Texture"],           ["Drift", "Crust", "Mantle", "Ridge", "Basin"]),
    long("Tape Loop Airports",   &["Pad", "Deep", "Texture"],           ["Airport", "Gate", "Terminal", "Runway", "Haze"]),
    long("Sixty Second Prism",   &["Pad", "Deep", "Hybrid"],            ["Prism", "Red", "Amber", "Cyan", "Violet"]),
    long("Glacial Morph",        &["Pad", "Deep", "Texture"],           ["Glacier", "Wood", "Glass", "Metal", "Ice"]),
    long("Harmonic Ecosystem",   &["Pad", "Deep", "Expressive"],        ["Biome", "Seed", "Canopy", "Bloom", "Dusk"]),
    long("Frozen Cloud Drift",   &["Pad", "Deep", "Hybrid"],            ["Cloud", "Frost", "Vapor", "Halo", "Still"]),
    long("Abyssal Tide",         &["Pad", "Deep"],                      ["Abyss", "Trench", "Swell", "Current", "Floor"]),
    long("Nebula Filaments",     &["Pad", "Deep", "Cosmic"],            ["Nebula", "Gas", "Filament", "Core", "Void"]),
    long("Slow Cathedral",       &["Pad", "Deep", "Keys"],              ["Nave", "Choir", "Pipes", "Vault", "Stone"]),
    long("Phase Shifting Choir", &["Pad", "Deep", "Texture"],           ["Choir", "Hum", "Ah", "Oh", "Breath"]),
    long("Subterranean Hum",     &["Pad", "Deep", "Texture"],           ["Hum", "Fault", "Cavern", "Echo", "Depth"]),
    long("Magnetic Dawn",        &["Pad", "Deep", "Expressive"],        ["Dawn", "Sine", "Fold", "Solar", "Night"]),
    long("Pulsar Beacon",        &["Pad", "Deep", "Cosmic"],            ["Pulsar", "Orbit", "Beam", "Spin", "Fade"]),
    long("Glass Forest",         &["Pad", "Deep", "Bell"],              ["Forest", "Bark", "Glass", "Chime", "Mist"]),
    long("Resynthesis Memory",   &["Pad", "Deep", "Hybrid"],            ["Memory", "Frame", "Blur", "Ghost", "Fade"]),
    long("Tidal Waveguide",      &["Pad", "Deep", "Texture"],           ["Tide", "Pipe", "String", "Comb", "Shore"]),
    long("Bowed Horizon",        &["Pad", "Deep", "Expressive"],        ["Bow", "Silk", "Rosin", "Swell", "Still"]),
    long("Orbiting Moons",       &["Pad", "Deep", "Cosmic"],            ["Moons", "Inner", "Outer", "Transit", "Eclipse"]),
    long("Solstice Organ",       &["Pad", "Deep", "Keys"],              ["Solstice", "Low", "Bright", "Full", "Rest"]),
    long("Evolving Metal",       &["Pad", "Deep", "Texture"],           ["Metal", "Warm", "Alloy", "Ring", "Cool"]),
    long("Dust and Sunlight",    &["Pad", "Deep", "Texture"],           ["Dust", "Shade", "Ray", "Gold", "Dusk"]),
    long("Event Horizon",        &["Pad", "Deep", "Cosmic"],            ["Horizon", "Fall", "Gravity", "Lens", "Singularity"]),
    long("Pendulum Harmonics",   &["Pad", "Deep", "Hybrid"],            ["Pendulum", "Left", "Center", "Right", "Swing"]),
    long("Cathedral of Rust",    &["Pad", "Deep", "FX"],                ["Rust", "Iron", "Comb", "Phase", "Decay"]),
    long("Polar Aurora",         &["Pad", "Deep", "Cosmic"],            ["Aurora", "Green", "Violet", "Curtain", "Night"]),
    long("Sunken Bell Choir",    &["Pad", "Deep", "Bell"],              ["Sunken", "Deep", "Toll", "Harmonic", "Still"]),
    long("Slow Motion Tape",     &["Pad", "Deep", "Texture"],           ["Tape", "Wow", "Flutter", "Haze", "Stop"]),
    long("Desert Mirage",        &["Pad", "Deep", "Texture"],           ["Mirage", "Heat", "Vowel", "Shimmer", "Dune"]),
    long("Quantum Foam",         &["Pad", "Deep", "Hybrid"],            ["Foam", "Grain", "Step", "Cloud", "Vacuum"]),
    long("Infinite Horizon",     &["Pad", "Deep", "Cosmic"],            ["Infinite", "Birth", "Ascent", "Zenith", "Return"]),
];

#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    2.01, 2.33, 2.29, 0.871, 2.69, 2.75, 1.46, 1.5, 1.9, 2.53,
    1.38, 0.968, 1.42, 0.905, 2.14, 1.61, 0.798, 1.73, 2.08, 3.3,
    2.13, 2.32, 2.32, 1.09, 2.1, 3.2, 1.9, 2.23, 6.0, 2.02,
];

pub(super) fn build(p: &mut Program, i: usize) {
    let prism = tectonic_prism();
    let clip = strike_clip();

    // Prime-ratio beat clock pairs -> 40 s to 105 s non-repeating grand sweeps!
    let (p3, p4) = [
        (20.0, 16.3), (18.0, 14.2), (20.0, 15.0), (19.0, 13.4), (20.0, 15.0),
        (17.0, 12.1), (22.0, 16.8), (20.0, 15.4), (16.0, 11.4), (21.0, 15.0),
        (23.0, 17.1), (19.0, 13.7), (18.0, 12.6), (20.0, 14.7), (17.0, 12.8),
        (19.0, 13.3), (20.0, 14.3), (22.0, 15.9), (24.0, 18.5), (18.0, 13.2),
        (20.0, 14.5), (23.0, 16.9), (19.0, 13.8), (18.0, 13.1), (20.0, 15.0),
        (21.0, 14.4), (22.0, 16.1), (17.0, 12.3), (20.0, 15.3), (24.0, 19.2),
    ][i];

    // Staggered long arrivals (keep Osc A fast enough to be clearly audible in 85 ms test!)
    let (atk_a, atk_b, atk_c) = [
        (0.45, 2.8, 5.4),
        (0.55, 3.6, 6.8),
        (0.38, 2.2, 4.9),
        (0.62, 4.1, 7.2),
        (0.48, 3.1, 5.8),
    ][i % 5];
    set_all_adsr(&mut p.live.knobs,
        [atk_a * 1000., 3200., 0.88, 4200.],
        [atk_b * 1000., 3800., 0.80, 5200.],
        [atk_c * 1000., 4400., 0.72, 6200.],
        [1800., 2800., 0.55, 3400.],
    );

    // Dual-formula long-period beat clock on Macro 3 & Macro 4!
    let expr4 = if i == 22 {
        "0.5+0.5*sin(t)*cos(m3*2)"
    } else {
        "0.5-0.5*cos(t-m3)"
    };
    set_formula(p, 0, period_rate(p3), false, "t", None);
    set_formula(p, 1, period_rate(p4), false, expr4, None);

    // Asynchronous looping ENV6, ENV7, ENV8 (prime-length 9s / 15s / 23s tape loops!)
    let skew = (i % 6) as f32;
    set_curve_env(
        p,
        ENV6,
        &[(0., 0., 0.), (0.28, 1., -0.4), (0.62, 0.22, 0.35), (0.86, 0.78, -0.35), (1., 0., 0.)],
        9.0 + skew * 1.3,
        0,
        1,
        3,
        1,
        false,
    );
    set_curve_env(
        p,
        ENV7,
        &[(0., 0., 0.), (0.35, 0.85, -0.3), (0.72, 0.15, 0.45), (0.90, 0.92, -0.4), (1., 0., 0.)],
        15.0 + skew * 1.7,
        0,
        1,
        3,
        1,
        false,
    );
    set_curve_env(
        p,
        ENV8,
        &[(0., 0., 0.), (0.22, 0.35, 0.4), (0.55, 1., -0.5), (0.85, 0.25, 0.), (1., 0., 0.)],
        23.0 + skew * 2.1,
        0,
        1,
        3,
        1,
        false,
    );

    // Free-running slow stereo LFO 1 & LFO 2
    set_custom_lfo(
        p,
        0,
        &[(0., 0., -0.5), (0.24, 1., 0.6), (0.52, -0.1, -0.4), (0.78, -1., 0.6), (1., 0., 0.)],
        1. / (11.5 + skew * 0.9),
        0,
        1,
        2,
        false,
    );
    set_custom_lfo(
        p,
        1,
        &[(0., 0., 0.5), (0.31, -1., -0.5), (0.68, 1., 0.5), (1., 0., 0.)],
        1. / (7.3 + skew * 0.7),
        0,
        1,
        3,
        false,
    );

    // Bespoke architecture for each of the 30 longform ecosystems!
    match i {
        0 | 7 | 21 | 24 | 29 => {
            // Tectonic Prism & Cosmic Grand Architectures
            p.library.tables[0] = Some(prism.clone());
            p.library.tables[1] = Some(ppg_glass());
            let sub = if matches!(i, 0 | 21) { -12. } else { 0. };
            set_osc(p, 0, Table, sub, 0.42, 0.48, 0.18);
            set_osc(p, 1, Table, sub + 12.04, 0.58, 0.34, 0.32);
            set_osc(p, 2, if i == 24 { Additive } else { Dsf }, sub + 19.02, 0.5, 0.22, 0.28);
            if i == 24 {
                p.live.knobs[additive(2)..additive(2) + 7].copy_from_slice(&[0.64, 0.52, 0.2, 0.42, 0.2, 0., 0.04]);
            }
            set_core_pad(&mut p.live.knobs, 0, [CORE_OTA, CORE_FORMANT, CORE_HARMONIC, CORE_PIPE], 0.24, 0.22);
            p.live.knobs[CUTOFF] = if i == 21 { 0.32 } else { 0.44 };
            p.live.knobs[RES] = 0.26;
            p.live.depth[12][POS_A] = 0.72;
            p.live.depth[ENV6][core_axes(0)[0]] = 0.62;
            p.live.depth[ENV7][core_axes(0)[1]] = 0.64;
            p.live.depth[ENV8][POS_B] = 0.54;
        }
        1 | 8 | 18 => {
            // Asynchronous Tape-Loop / Cathedral / Solstice Organ Ecosystems
            p.library.tables[0] = Some(drawbar_b3());
            p.library.tables[1] = Some(string_machine());
            set_osc(p, 0, Table, -12., 0.36, 0.44, 0.22);
            set_osc(p, 1, Table, 0.04, 0.64, 0.36, 0.44);
            set_osc(p, 2, Additive, 7.03, 0.5, 0.28, 0.5);
            p.live.knobs[additive(2)..additive(2) + 7].copy_from_slice(&[0.58, 0.50, 0.15, 0.38, 0.1, 0., 0.02]);
            p.live.knobs[FILTER_SPREAD[0]] = 0.42;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.20;
            // Independent asynchronous fades on A, B, C via ENV6, ENV7, ENV8!
            p.live.depth[ENV6][POS_A] = 0.56;
            p.live.depth[ENV7][POS_B + 4] = 0.22;
            p.live.depth[ENV8][POS_C + 4] = 0.22;
            p.live.depth[CHORD_SPAN][CUTOFF] = 0.20;
        }
        2 | 22 => {
            // Additive Harmonic Prism & Pendulum
            set_osc(p, 0, Additive, 0., 0.42, 0.50, 0.5);
            p.live.knobs[additive(0)..additive(0) + 7].copy_from_slice(&[0.72, 0.50, 0.24, 0.48, 0.15, 0., 0.04]);
            set_osc(p, 1, Dsf, -12.03, 0.58, 0.34, 0.32);
            set_osc(p, 2, Sine, 19.02, 0.5, 0.18, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_HARMONIC);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.32;
            p.live.depth[12][additive(0) + 1] = 0.18;
            p.live.depth[12][additive(0) + 6] = 0.22;
            p.live.depth[ENV6][additive(0) + 2] = 0.52;
            p.live.depth[ENV7][POS_B] = 0.48;
            p.live.depth[12][POS_A + 3] = 0.34;
            p.live.depth[12][POS_B + 3] = -0.34;
        }
        3 | 13 | 16 | 23 => {
            // Continuous Physical Body Morphs (Wood->Glass->Metal->String->Ceramic!)
            p.library.tables[0] = Some(if i == 23 { metallic_cluster() } else { prism.clone() });
            set_osc(p, 0, Table, if i == 13 { 0. } else { -12. }, 0.44, 0.44, 0.28);
            set_osc(p, 1, Triangle, 7.03, 0.56, 0.30, 0.5);
            set_osc(p, 2, Sine, 12.04, 0.5, 0.18, 0.5);
            p.live.knobs[BODY] = 0.36;
            p.live.knobs[225] = if i == 16 { 0.5 } else { 0.08 };
            p.live.knobs[226] = 0.22;
            p.live.knobs[227] = if i == 16 { 0.66 } else { 0.44 };
            p.live.knobs[228] = 0.72;
            p.live.knobs[229] = 0.26;
            set_core(&mut p.live.knobs, 0, if i == 23 { CORE_COMB_MINUS } else if i == 13 { CORE_COMB_PLUS } else { CORE_SVF_12 });
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.42;
            p.live.depth[ENV7][225] = if i == 3 { 0.82 } else { 0.36 }; // sweeps across all physical materials!
            p.live.depth[ENV6][235] = 0.56; // pickup drifts along the body!
            p.live.depth[12][227] = 0.26;
        }
        4 | 9 | 27 => {
            // Harmonic Ecosystem & Formant Choirs
            p.library.tables[0] = Some(ppg_vocal());
            set_osc(p, 0, Table, 0., 0.40, 0.46, 0.22);
            set_osc(p, 1, Saw, -12.04, 0.60, 0.34, 0.5);
            set_osc(p, 2, Dsf, 12.03, 0.5, 0.22, 0.34);
            set_core_pad(&mut p.live.knobs, 0, [CORE_FORMANT, CORE_HARMONIC, CORE_PIPE, CORE_STRING], 0.28, 0.24);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.46;
            p.live.knobs[MODE] = 0.24;
            p.live.depth[CHORD_SIZE][core_axes(0)[0]] = 0.54;
            p.live.depth[CHORD_SPAN][core_axes(0)[1]] = 0.58;
            p.live.depth[12][MODE] = 0.48;
            p.live.depth[ENV6][POS_A] = 0.58;
        }
        5 | 14 | 28 => {
            // Frozen Granular Cloud & Resynthesis Drifts
            set_osc(p, 0, if i == 14 { Resynthesis } else { Sample }, 0., 0.42, 0.52, 0.5);
            p.library.clips[0] = Some(clip.clone());
            if i == 14 {
                p.live.knobs[scan(0) + 2] = 0.52;
                p.live.knobs[scan(0) + 3] = 0.68;
                p.live.depth[12][scan(0) + 1] = 0.68;
            } else {
                p.live.knobs[grain(0)] = 1.0;
                p.live.knobs[grain(0) + 2] = if i == 28 { 0.14 } else { 0.48 };
                p.live.knobs[grain(0) + 3] = 0.72;
                p.live.knobs[grain(0) + 4] = 0.32;
                p.live.knobs[grain(0) + 6] = 0.88;
                p.live.knobs[grain(0) + 9] = 0.94;
                p.live.depth[12][grain(0) + 1] = 0.54;
                p.live.depth[ENV6][grain(0) + 5] = 0.18;
            }
            set_osc(p, 1, Triangle, -12., 0.58, 0.34, 0.5);
            set_osc(p, 2, Sine, 12.03, 0.5, 0.18, 0.5);
            set_core(&mut p.live.knobs, 0, if i == 28 { CORE_BANK } else { CORE_SVF_12 });
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.32;
            if i == 28 {
                p.live.knobs[RANDOM] = hz(0.42);
                set_math(&mut p.live.knobs, 0, OP_SLEW, 7, 0, 0.45, 0.68, 0., 0.25);
                p.live.depth[9][CUTOFF] = 0.28;
            }
        }
        6 | 10 => {
            // Abyssal Tide & Subterranean Feedback Loop
            set_osc(p, 0, Saw, -24., 0.46, 0.46, 0.5);
            set_osc(p, 1, Triangle, -12.05, 0.54, 0.36, 0.5);
            set_osc(p, 2, Noise, -12., 0.5, 0.16, 0.5);
            p.library.noise_color[2] = NoiseColor::Brown;
            set_core(&mut p.live.knobs, 0, CORE_CASCADE_24);
            set_core(&mut p.live.knobs, 1, CORE_OTA);
            p.live.knobs[SERIES] = 0.45;
            p.live.knobs[CUTOFF] = 0.30;
            p.live.knobs[RES] = 0.34;
            p.live.knobs[CUT2] = 0.42;
            p.live.knobs[RES2] = 0.46;
            if i == 10 {
                p.live.knobs[PATHS + 2] = 0.38; // Crossfeed
                p.live.knobs[PATHS + 3] = 0.28; // Loop drive
                p.live.knobs[PATHS + 5] = 0.32; // Loop HP
                p.live.knobs[TONE + 4] = 0.42; // F1 return
                p.live.knobs[TONE + 6] = 0.34; // F1 delay
            }
            p.live.depth[12][CUTOFF] = 0.26;
            p.live.depth[ENV7][CUT2] = 0.32;
        }
        11 => {
            // Magnetic Dawn: Buchla wavefolder 48s opening
            p.library.tables[0] = Some(buchla_fold());
            set_osc(p, 0, Table, -12., 0.44, 0.48, 0.08);
            set_osc(p, 1, Sine, 0.03, 0.56, 0.34, 0.5);
            set_osc(p, 2, Sine, 7.02, 0.5, 0.22, 0.5);
            p.live.knobs[DRIVE_A] = 0.14;
            p.live.knobs[DRIVE_A + 1] = 1.0;
            p.live.knobs[curve_y(DRIVE_A)] = 1.0;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.22;
            p.live.depth[12][POS_A] = 0.78;
            p.live.depth[12][DRIVE_A] = 0.52;
            p.live.depth[ENV6][CUTOFF] = 0.26;
        }
        12 | 17 => {
            // Pulsar Beacon & Orbiting Moons (Cosmic!)
            p.library.tables[0] = Some(prism.clone());
            set_osc(p, 0, Table, 0., 0.44, 0.46, 0.24);
            set_osc(p, 1, Dsf, -12.03, 0.56, 0.34, 0.32);
            set_osc(p, 2, Sine, 19.04, 0.5, 0.20, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SEM);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.30;
            if i == 12 {
                // Distant 1.7s pulsar glint on Osc C!
                set_curve_env(p, ENV7, &[(0., 0., 0.), (0.06, 1., -0.75), (0.35, 0.05, 0.), (1., 0., 0.)], 1.7, 0, 1, 2, 0, false);
                p.live.depth[ENV7][POS_C + 4] = 0.26;
                p.live.depth[ENV7][CUTOFF] = 0.18;
            }
            p.live.depth[12][POS_A] = 0.58;
            p.live.depth[12][POS_B] = 0.44;
        }
        15 => {
            // Tidal Waveguide (Pipe + String + Comb+ + Notch)
            set_osc(p, 0, Dsf, -12., 0.44, 0.48, 0.36);
            set_osc(p, 1, Saw, 0.05, 0.56, 0.32, 0.5);
            set_core_pad(&mut p.live.knobs, 0, [CORE_PIPE, CORE_STRING, CORE_COMB_PLUS, CORE_NOTCH], 0.32, 0.24);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.52;
            p.live.depth[ENV6][core_axes(0)[0]] = 0.64;
            p.live.depth[ENV7][core_axes(0)[1]] = 0.64;
            p.live.depth[12][CUTOFF] = 0.22;
        }
        19 | 25 => {
            // Evolving Metal & Sunken Bell Choir
            p.library.tables[0] = Some(metallic_cluster());
            set_osc(p, 0, Table, -12., 0.42, 0.46, 0.18);
            set_osc(p, 1, Sine, 7.04, 0.58, 0.30, 0.5);
            set_osc(p, 2, Sine, 19.08, 0.5, 0.18, 0.5);
            p.live.knobs[MATRIX_RING + 1] = 0.12;
            set_core_pad(&mut p.live.knobs, 0, [CORE_HARMONIC, CORE_BANK, CORE_SVF_12, CORE_OTA], 0.26, 0.18);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.44;
            p.live.depth[ENV8][MATRIX_RING + 1] = 0.44;
            p.live.depth[12][POS_A] = 0.64;
            p.live.depth[ENV7][POS_C + 4] = 0.20;
        }
        _ => {
            // 20 Dust and Sunlight, 26 Slow Motion Tape
            p.library.tables[0] = Some(string_machine());
            set_osc(p, 0, Table, 0., 0.40, 0.46, 0.32);
            set_osc(p, 1, Triangle, -12.04, 0.60, 0.34, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, if i == 20 { 0.08 } else { 0.04 }, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.22;
            p.live.knobs[RANDOM + 1] = hz(0.45);
            p.live.depth[8][POS_A + 1] = 0.16 / 48.;
            p.live.depth[12][POS_A] = 0.52;
            p.live.depth[12][CUTOFF] = 0.22;
        }
    }

    // Orbit figure-8 / pentagonal tour across scenes 2..5!
    let mut path = [[0.5, 0.5]; 24];
    for (j, pt) in path.iter_mut().enumerate() {
        let th = std::f32::consts::TAU * j as f32 / 24.;
        let r = 0.36;
        *pt = if i % 2 == 0 {
            // Figure-8 Lissajous orbit!
            [0.5 + r * th.sin(), 0.5 + r * 0.85 * (2. * th).sin()]
        } else {
            // Spiraling pentagon tour!
            [0.5 + r * th.cos(), 0.5 + r * th.sin()]
        };
    }
    set_orbit_path(p, 1.0, (40. / (p3 * 1.4)).log2() / 8., 0.08, 0.12, &path);

    // Performance & space
    p.live.depth[PRESSURE][CUTOFF] = 0.20;
    p.live.depth[SLIDE][POS_A + 3] = 0.24;
    p.live.depth[SLIDE][POS_B + 3] = -0.24;
    p.live.depth[SLIDE][CUTOFF] = 0.18;
    p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
    p.live.depth[MOD_WHEEL][effect(REVERB) + 5] = 0.16;
    if p.live.knobs[MATH] == 0. {
        p.live.depth[9][CUTOFF] = 0.22;
    }
    p.live.depth[10][effect(REVERB) + 5] = 0.26;

    if i == 26 {
        p.design.chorus_mode = ChorusMode::AnalogII;
        set_fx(&mut p.live.knobs, CHORUS, [0.42, 0.58, 0.75, 0.94, 0.1, 0.48]);
    } else {
        set_fx(&mut p.live.knobs, CHORUS, [0.14, 0.32, 0.52, 0.90, 0.12, 0.30]);
    }
    if i == 23 {
        set_fx(&mut p.live.knobs, PHASER, [0.09, 0.64, 0.46, 0.78, 0.56, 0.42]);
    }
    if i % 5 == 0 || i == 19 || i == 25 {
        set_fx(&mut p.live.knobs, STEREOIZER, [0.50, 0.38, 0.52, 0.56, 0.74, 0.40]);
    }
    set_fx(&mut p.live.knobs, DELAY, [0.76, 0.52, 0.86, 0.44, 0.52, 0.24]);
    set_fx(&mut p.live.knobs, REVERB, [0.92, 0.92, 0.48, 0.96, 0.22, 0.44]);

    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        match slot {
            1 => {
                sk[POS_A + 4] = (sk[POS_A + 4] * 1.18).min(1.);
                sk[POS_B + 4] *= 0.42;
                sk[POS_C + 4] *= 0.32;
                sk[CUTOFF] = (sk[CUTOFF] - 0.12).max(0.14);
                sk[POS_A] = (sk[POS_A] * 0.45).clamp(0., 1.);
            }
            2 => {
                sk[POS_A + 4] *= 0.65;
                sk[POS_B + 4] = (sk[POS_B + 4] * 1.35).min(1.);
                sk[CUTOFF] = (sk[CUTOFF] + 0.12).min(0.92);
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.26).min(0.85);
            }
            3 => {
                sk[POS_C + 4] = (sk[POS_C + 4] * 1.55).min(0.95);
                sk[POS_A] = (sk[POS_A] + 0.42).min(0.98);
                sk[CUTOFF] = (sk[CUTOFF] + 0.16).min(0.94);
                sk[effect(REVERB) + 5] = (sk[effect(REVERB) + 5] + 0.14).min(0.68);
            }
            _ => {
                sk[CUTOFF] = (sk[CUTOFF] - 0.14).max(0.12);
                sk[RES] = (sk[RES] + 0.22).min(0.88);
                sk[POS_B + 1] = (sk[POS_B + 1] + 7. / 48.).min(1.);
                sk[effect(DELAY) + 5] = (sk[effect(DELAY) + 5] + 0.18).min(0.55);
            }
        }
    });
}
