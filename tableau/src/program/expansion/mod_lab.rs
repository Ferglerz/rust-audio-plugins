//! Modulator Lab bank (30 presets): EVERY preset showcases Tableau's most underutilized
//! modulators — Glide Velocity, Pitch Wheel, Chord Size, Chord Span, Gain Reduction,
//! Env 6/7/8, MATH ops, Formula generators, Timing quantization/persistence, Audio-Rate LFOs,
//! Custom Response curves, Strike (dZ), and Gesture formulas.
use super::helpers::*;
use crate::{
    assets::{NoiseColor, Source::*},
    effects::{CHORUS, COMP, DELAY, PHASER, REVERB, STEREOIZER},
    morph::{connection, Route},
    patch::*,
    performance::{AmpMode, GlideCurve, GlideMode, Mode},
    program::{Program, ShippedPreset},
    studio::{
        CORE_COMB_PLUS, CORE_DIODE, CORE_FORMANT, CORE_HARMONIC, CORE_OTA, CORE_PIPE, CORE_SEM,
        CORE_STRING, CORE_SVF_12, ExpressionMode,
    },
};

const fn lab(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Modulator Lab",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    // 0..6 Glide Velocity
    lab("Legato Flare Lead",    &["Lead", "Expressive"],         ["Flare", "Warm", "Sync", "Wide", "Snap"]),
    lab("Staircase Glide Arp",  &["Seq", "Lead"],                ["Steps", "Soft", "Comb", "Echo", "Ping"]),
    lab("Fretless Slide Bass",  &["Bass", "Expressive"],         ["Fretless", "Sub", "Mwah", "Growl", "Pluck"]),
    lab("Doppler Ribbon",       &["Lead", "FX"],                 ["Doppler", "Still", "Pipe", "Swirl", "Dart"]),
    lab("Glissando Bow",        &["Lead", "Expressive"],         ["Gliss", "Silk", "Rosin", "Hall", "Pizz"]),
    lab("Portamento Morph",     &["Lead", "Expressive"],         ["Rest", "Soft", "Rise", "Dive", "Snap"]),
    // 6..11 Pitch Wheel
    lab("Bend to Metal",        &["Lead", "Expressive"],         ["Base", "Sub", "Ring", "Alloy", "Pluck"]),
    lab("Wheel Formant Morph",  &["Lead", "Expressive"],         ["Neutral", "Dark", "Vowel", "Symmetry", "Stab"]),
    lab("Divebomb Engine",      &["Bass", "FX"],                 ["Idle", "Warm", "Fold", "Crackle", "Drop"]),
    lab("Harmonic Lever",       &["Keys", "Expressive"],         ["Lever", "Pure", "Stretch", "Shimmer", "Tap"]),
    lab("Dual-Axis Wheel Pad",  &["Pad", "Expressive"],          ["Center", "North", "East", "South", "West"]),
    // 11..16 Chord Size & Chord Span
    lab("Smart Ensemble Keys",  &["Keys", "Expressive"],         ["Smart", "Intimate", "Wide", "Chorus", "Short"]),
    lab("Spanning Choir",       &["Pad", "Expressive"],          ["Cluster", "Hum", "Soprano", "Halo", "Breath"]),
    lab("Density Reactor",      &["Keys", "FX"],                 ["Pure", "Warm", "Overload", "FM Core", "Hit"]),
    lab("Harmonic Horizon",     &["Pad", "Hybrid"],              ["Close", "Spread", "Prism", "Cloud", "Still"]),
    lab("Cluster to Cathedral", &["Pad", "Expressive"],          ["Chamber", "Tight", "Open", "Cathedral", "Ebb"]),
    // 16..21 Gain Reduction
    lab("Compressor Breather",  &["Pad", "FX"],                  ["Breathe", "Dry", "Pump", "Cavern", "Chop"]),
    lab("GR Feedback Wobble",   &["Bass", "Seq"],                ["Wobble", "Round", "Bounce", "Phase", "Tight"]),
    lab("Ducking Shimmer Keys", &["Keys", "Expressive"],         ["Shimmer", "Dry", "Bloom", "Tail", "Pluck"]),
    lab("Pumping FM Bass",      &["Bass"],                       ["Pump", "Sub", "Squash", "Diode", "Snap"]),
    lab("Squash Scene Morph",   &["Keys", "Expressive"],         ["Acoustic", "Soft", "Metallic", "Halo", "Short"]),
    // 21..26 Env 6, 7, 8 Choreography
    lab("Triple Contour Poly",  &["Pad", "Keys"],                ["Triple", "Warm", "Bright", "Pulse", "Short"]),
    lab("Afterglow Release",    &["Keys", "Pad", "Expressive"],  ["Afterglow", "Close", "Crystal", "Blossom", "Tap"]),
    lab("Polyrhythm Envelopes", &["Seq", "Texture"],             ["Poly", "3x5", "5x7", "Wide", "Gate"]),
    lab("Four-Stage Morph",     &["Pad", "Texture"],             ["Stage 1", "Stage 2", "Stage 3", "Stage 4", "Stage 5"]),
    lab("Keytrack Env Swarm",   &["Seq", "Bell"],                ["Swarm", "Slow", "Crystal", "Echo", "Ping"]),
    // 26..30 MATH, Timing, Custom Responses, Strike, Audio-Rate
    lab("Math Multiplier Lead", &["Lead", "Seq"],                ["Math", "Calm", "Compare", "Sync", "Gate"]),
    lab("Stepped Quantizer Pad",&["Pad", "Seq"],                 ["Quantize", "Smooth", "5-Step", "7-Step", "Drop"]),
    lab("Custom Curve Bow",     &["Expressive", "Hybrid"],       ["Bell", "Wood", "Glass", "Strike", "Bow"]),
    lab("Audio-Rate Filter FM", &["Lead", "FX"],                 ["Audio FM", "Clean", "Bridge", "Scream", "Zap"]),
];

#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    1.84, 0.436, 0.967, 1.47, 0.526, 0.988, 1.28, 0.925, 1.72, 1.27,
    1.1, 1.1, 1.72, 0.72, 2.48, 0.858, 3.25, 3.34, 2.35, 3.68,
    3.19, 0.732, 0.889, 0.474, 0.773, 0.705, 0.757, 0.426, 0.421, 1.59,
];

pub(super) fn build(p: &mut Program, i: usize) {

    match i {
        // ---- 0..6 GLIDE VELOCITY ----
        0 => {
            p.setup.mode = Mode::Legato;
            p.setup.glide_mode = GlideMode::Rate;
            set_osc(p, 0, Saw, 0., 0.46, 0.50, 0.5);
            set_osc(p, 1, Triangle, -12., 0.54, 0.28, 0.5);
            p.live.knobs[SYNC_DEPTH] = 0.25;
            p.live.knobs[GLIDE] = 0.24;
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.42;
            set_all_adsr(&mut p.live.knobs, [6., 720., 0.84, 240.], [6., 720., 0.80, 240.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.42;
            p.live.depth[GLIDE_VELOCITY][SYNC_DEPTH] = 0.65;
            p.live.depth[GLIDE_VELOCITY][DRIVE_A] = 0.44;
            p.live.depth[GLIDE_VELOCITY][POS_A + 1] = 0.16;
            set_map(p, GLIDE_VELOCITY, CUTOFF, false, 2); // Ease out response
            set_map(p, GLIDE_VELOCITY, DRIVE_A, false, 1); // Ease in response
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, DELAY, [0.46, 0.36, 0.80, 0.38, 0.64, 0.22]);
        }
        1 => {
            p.setup.mode = Mode::Legato;
            p.setup.glide_curve = GlideCurve::Steps; // 4-step staircased glide!
            set_osc(p, 0, Pulse, 0., 0.5, 0.48, 0.32);
            set_osc(p, 1, Sine, 12., 0.5, 0.28, 0.5);
            p.live.knobs[GLIDE] = 0.32;
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            p.live.knobs[CUTOFF] = 0.50;
            p.live.knobs[RES] = 0.64;
            set_all_adsr(&mut p.live.knobs, [4., 680., 0.80, 220.], [4., 640., 0.76, 220.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.36;
            p.live.depth[GLIDE_VELOCITY][MATRIX_FM + 1] = 0.48;
            p.live.depth[GLIDE_VELOCITY][RES] = 0.24;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, DELAY, [0.41, 0.44, 0.84, 0.38, 0.68, 0.26]);
        }
        2 => {
            p.setup.mode = Mode::Legato;
            p.setup.glide_mode = GlideMode::Rate;
            set_osc(p, 0, Dsf, -12., 0.5, 0.54, 0.26);
            set_osc(p, 1, Triangle, -12.02, 0.5, 0.32, 0.5);
            p.live.knobs[GLIDE] = 0.22;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.36;
            p.live.knobs[RES] = 0.46;
            p.live.knobs[MODE] = 0.22;
            set_all_adsr(&mut p.live.knobs, [8., 840., 0.76, 210.], [8., 820., 0.74, 210.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[GLIDE_VELOCITY][POS_A] = 0.48;
            p.live.depth[GLIDE_VELOCITY][MODE] = 0.46;
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.28;
            p.live.depth[MOD_WHEEL][MODE] = 0.34;
        }
        3 => {
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Table, 0., 0.5, 0.50, 0.38);
            set_osc(p, 1, Sine, 7., 0.5, 0.28, 0.5);
            p.live.knobs[GLIDE] = 0.28;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.58;
            set_all_adsr(&mut p.live.knobs, [12., 820., 0.82, 340.], [16., 860., 0.78, 360.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[GLIDE_VELOCITY][POS_A + 3] = 0.46; // Doppler pan!
            p.live.depth[GLIDE_VELOCITY][POS_B + 3] = -0.46;
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.34;
            p.live.depth[GLIDE_VELOCITY][effect(DELAY) + 1] = 0.28;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, DELAY, [0.48, 0.44, 0.84, 0.36, 0.64, 0.28]);
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.48, 0.92, 0.14, 0.30]);
        }
        4 => {
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, 0., 0.5, 0.44, 0.5);
            set_osc(p, 1, Triangle, 0.03, 0.5, 0.28, 0.5);
            p.live.knobs[BODY] = 0.38;
            p.live.knobs[225] = 3. / 6.; // String
            p.live.knobs[227] = 0.54;
            p.live.knobs[228] = 0.62;
            p.live.knobs[GLIDE] = 0.26;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.52;
            set_all_adsr(&mut p.live.knobs, [95., 1100., 0.84, 480.], [110., 1200., 0.80, 520.], [10., 120., 0., 60.], [10., 90., 0., 45.]);
            p.live.depth[GLIDE_VELOCITY][227] = 0.44;
            p.live.depth[GLIDE_VELOCITY][235] = 0.48;
            p.live.depth[MOD_WHEEL][227] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.78, 0.74, 0.48, 0.92, 0.16, 0.32]);
        }
        5 => {
            // Portamento Morph: GLIDE_VELOCITY directly morphs Scene 3 (up) & Scene 4 (down)!
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Dsf, 0., 0.46, 0.50, 0.32);
            set_osc(p, 1, Saw, 0.04, 0.54, 0.32, 0.5);
            p.live.knobs[GLIDE] = 0.25;
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.34;
            set_all_adsr(&mut p.live.knobs, [8., 780., 0.84, 280.], [10., 780., 0.80, 280.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.routes[connection(GLIDE_VELOCITY, 2)] = Route { depth: 0.95, bipolar: false, per_note: true, bypass: false };
            p.routes[connection(GLIDE_VELOCITY, 3)] = Route { depth: -0.95, bipolar: false, per_note: true, bypass: false };
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.28;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, REVERB, [0.68, 0.64, 0.50, 0.90, 0.14, 0.26]);
        }

        // ---- 6..11 PITCH WHEEL ----
        6 => {
            p.setup.mode = Mode::Legato;
            p.library.tables[0] = Some(metallic_cluster());
            set_osc(p, 0, Table, 0., 0.46, 0.50, 0.24);
            set_osc(p, 1, Sine, 7.12, 0.54, 0.30, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.28;
            set_all_adsr(&mut p.live.knobs, [8., 840., 0.80, 260.], [10., 820., 0.76, 260.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[PITCH_WHEEL][MATRIX_RING + 1] = 0.68;
            p.live.depth[PITCH_WHEEL][MATRIX_FM + 1] = 0.46;
            p.live.depth[PITCH_WHEEL][POS_A] = 0.52;
            p.live.depth[PITCH_WHEEL][CUTOFF] = 0.28;
            set_map(p, PITCH_WHEEL, MATRIX_RING + 1, false, 3); // S-curve bend!
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, DELAY, [0.48, 0.38, 0.80, 0.38, 0.64, 0.22]);
        }
        7 => {
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, 0., 0.48, 0.50, 0.5);
            set_osc(p, 1, Pulse, 0.04, 0.52, 0.32, 0.38);
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.62;
            p.live.knobs[MODE] = 0.46;
            set_all_adsr(&mut p.live.knobs, [12., 820., 0.82, 280.], [12., 820., 0.78, 280.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[PITCH_WHEEL][MODE] = 0.50;
            p.live.depth[PITCH_WHEEL][OSC_SYMMETRY[0]] = 0.42;
            p.live.depth[PITCH_WHEEL][POS_B] = 0.36;
            p.live.depth[MOD_WHEEL][MODE] = 0.30;
            set_fx(&mut p.live.knobs, REVERB, [0.68, 0.64, 0.50, 0.90, 0.14, 0.24]);
        }
        8 => {
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Saw, -12., 0.5, 0.52, 0.5);
            set_osc(p, 1, Noise, 0., 0.5, 0.14, 0.5);
            p.library.noise_color[1] = NoiseColor::Crackle;
            p.live.knobs[DRIVE_A] = 0.24;
            p.live.knobs[DRIVE_A + 1] = 1.0;
            p.live.knobs[curve_y(DRIVE_A)] = 1.0;
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.46;
            set_all_adsr(&mut p.live.knobs, [4., 780., 0.84, 180.], [4., 740., 0.78, 180.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            // Bending DOWN unleashes fold, crackle & notch bridge!
            p.live.depth[PITCH_WHEEL][DRIVE_A] = -0.68;
            p.live.depth[PITCH_WHEEL][POS_B + 4] = -0.34;
            p.live.depth[PITCH_WHEEL][FILTER_MODE_Y[0]] = -0.72;
            p.live.depth[PITCH_WHEEL][CUTOFF] = 0.30;
            p.live.depth[MOD_WHEEL][DRIVE_A] = 0.36;
        }
        9 => {
            set_osc(p, 0, Additive, 0., 0.46, 0.54, 0.5);
            p.live.knobs[additive(0)..additive(0) + 7].copy_from_slice(&[0.64, 0.50, 0.16, 0.40, 0.12, 0.22, 0.06]);
            set_osc(p, 1, Sine, -12., 0.54, 0.28, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.64;
            set_all_adsr(&mut p.live.knobs, [6., 1800., 0.34, 520.], [8., 1600., 0.38, 520.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[PITCH_WHEEL][additive(0) + 1] = 0.34;
            p.live.depth[PITCH_WHEEL][additive(0) + 6] = 0.48;
            p.routes[connection(PITCH_WHEEL, 3)] = Route { depth: 0.85, bipolar: true, per_note: true, bypass: false };
            p.live.depth[MOD_WHEEL][additive(0) + 2] = 0.46;
            set_fx(&mut p.live.knobs, REVERB, [0.74, 0.70, 0.48, 0.92, 0.14, 0.30]);
        }
        10 => {
            // Dual-Axis Wheel Pad: Pitch Wheel -> Orbit X, Mod Wheel -> Orbit Y!
            p.library.tables[0] = Some(tectonic_prism());
            set_osc(p, 0, Table, 0., 0.42, 0.46, 0.32);
            set_osc(p, 1, Dsf, 7.03, 0.58, 0.34, 0.38);
            set_osc(p, 2, Sine, -12., 0.5, 0.26, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.24;
            set_all_adsr(&mut p.live.knobs, [240., 1600., 0.86, 1200.], [320., 1800., 0.82, 1350.], [180., 1400., 0.84, 1100.], [20., 160., 0., 80.]);
            p.live.depth[PITCH_WHEEL][196] = 0.46; // Orbit X!
            p.live.depth[MOD_WHEEL][197] = 0.46;   // Orbit Y!
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.16;
            set_fx(&mut p.live.knobs, CHORUS, [0.20, 0.36, 0.48, 0.88, 0.10, 0.32]);
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.82, 0.48, 0.94, 0.18, 0.38]);
        }

        // ---- 11..16 CHORD SIZE & CHORD SPAN ----
        11 => {
            p.library.tables[0] = Some(epiano_tine());
            set_osc(p, 0, Table, 0., 0.46, 0.48, 0.32);
            set_osc(p, 1, Saw, 0.04, 0.54, 0.32, 0.5);
            set_voices(&mut p.live.knobs, 0, 4, 18., 0.52);
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.38;
            set_all_adsr(&mut p.live.knobs, [6., 1800., 0.36, 480.], [10., 1600., 0.32, 460.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            // Big chords automatically tighten detune & resonance and widen stereo!
            p.live.depth[CHORD_SIZE][stack(0) + 1] = -0.28;
            p.live.depth[CHORD_SIZE][RES] = -0.26;
            p.live.depth[CHORD_SIZE][stack(0) + 2] = 0.42;
            p.live.depth[CHORD_SPAN][CUTOFF] = 0.22;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, CHORUS, [0.24, 0.34, 0.46, 0.86, 0.08, 0.26]);
            set_fx(&mut p.live.knobs, REVERB, [0.68, 0.64, 0.52, 0.90, 0.14, 0.26]);
        }
        12 => {
            p.library.tables[0] = Some(ppg_vocal());
            set_osc(p, 0, Table, 0., 0.42, 0.46, 0.16);
            set_osc(p, 1, Table, 12.04, 0.58, 0.24, 0.22);
            p.library.tables[1] = Some(ppg_vocal());
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.40;
            p.live.knobs[RES] = 0.48;
            p.live.knobs[MODE] = 0.14;
            set_all_adsr(&mut p.live.knobs, [240., 1600., 0.86, 1200.], [340., 1800., 0.82, 1400.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            // Wide voicings open soprano formant, upper octave & cathedral reverb!
            p.live.depth[CHORD_SPAN][MODE] = 0.62;
            p.live.depth[CHORD_SPAN][POS_B + 4] = 0.34;
            p.live.depth[CHORD_SPAN][effect(REVERB) + 5] = 0.30;
            p.live.depth[CHORD_SIZE][CUTOFF] = 0.18;
            p.live.depth[MOD_WHEEL][MODE] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.86, 0.84, 0.48, 0.94, 0.18, 0.26]);
        }
        13 => {
            set_osc(p, 0, Sine, 0., 0.46, 0.52, 0.5);
            set_osc(p, 1, Sine, 12.0, 0.54, 0.26, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.62;
            set_all_adsr(&mut p.live.knobs, [6., 1400., 0.52, 380.], [8., 1200., 0.48, 360.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            // Single notes are pure sine; big chords erupt into FM & Wavefold crunch!
            p.live.depth[CHORD_SIZE][MATRIX_FM + 1] = 0.62;
            p.live.depth[CHORD_SIZE][DRIVE_A] = 0.58;
            p.live.depth[CHORD_SPAN][MATRIX_RING + 1] = 0.42;
            set_map(p, CHORD_SIZE, MATRIX_FM + 1, false, 1); // Ease in: gentle for 1-2 notes, surges at 4+!
            set_map(p, CHORD_SPAN, MATRIX_RING + 1, false, 4); // Stepped harmonic reactor!
            p.live.depth[MOD_WHEEL][MATRIX_FM + 1] = 0.34;
            set_fx(&mut p.live.knobs, REVERB, [0.64, 0.60, 0.50, 0.88, 0.12, 0.22]);
        }
        14 => {
            set_osc(p, 0, Additive, 0., 0.44, 0.48, 0.5);
            p.live.knobs[additive(0)..additive(0) + 7].copy_from_slice(&[0.36, 0.50, 0.22, 0.52, 0.1, 0., 0.]);
            set_osc(p, 1, Dsf, -12.02, 0.56, 0.34, 0.24);
            set_core(&mut p.live.knobs, 0, CORE_HARMONIC);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.36;
            set_all_adsr(&mut p.live.knobs, [180., 1600., 0.84, 1100.], [260., 1800., 0.80, 1250.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            p.routes[connection(CHORD_SPAN, 1)] = Route { depth: 0.90, bipolar: false, per_note: false, bypass: false };
            p.live.depth[CHORD_SPAN][additive(0)] = 0.54;
            p.live.depth[CHORD_SPAN][FILTER_SPREAD[0]] = 0.62;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, STEREOIZER, [0.44, 0.40, 0.48, 0.54, 0.76, 0.38]);
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.46, 0.94, 0.16, 0.36]);
        }
        15 => {
            // Cluster to Cathedral: Macro 4 Formula separates wide open voicings from dense clusters!
            p.library.tables[0] = Some(string_machine());
            set_osc(p, 0, Table, 0., 0.42, 0.46, 0.26);
            set_osc(p, 1, Saw, -12.04, 0.58, 0.34, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SEM);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.26;
            set_all_adsr(&mut p.live.knobs, [220., 1800., 0.86, 1300.], [310., 2000., 0.82, 1450.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            set_formula(p, 1, 0.5, false, "clamp(span*1.2-size*.4,0,1)", None);
            p.live.depth[12][CUTOFF] = 0.32;
            p.live.depth[12][effect(REVERB) + 5] = 0.36;
            p.live.depth[12][POS_A] = 0.48;
            p.live.depth[CHORD_SIZE][DRIVE_A] = 0.28;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, STEREOIZER, [0.48, 0.42, 0.52, 0.56, 0.74, 0.40]);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.86, 0.46, 0.94, 0.18, 0.24]);
        }

        // ---- 16..21 GAIN REDUCTION ----
        16 => {
            set_osc(p, 0, Saw, 0., 0.40, 0.46, 0.5);
            set_osc(p, 1, Pulse, -12.04, 0.60, 0.36, 0.36);
            set_voices(&mut p.live.knobs, 0, 4, 14., 0.82);
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.28;
            set_all_adsr(&mut p.live.knobs, [120., 1400., 0.86, 860.], [160., 1600., 0.84, 960.], [20., 140., 0., 60.], [20., 100., 0., 50.]);
            set_fx(&mut p.live.knobs, COMP, [0.22, 0.78, 0.12, 0.52, 0.72, 0.94]);
            set_fx(&mut p.live.knobs, REVERB, [0.86, 0.82, 0.48, 0.94, 0.16, 0.44]);
            p.live.depth[GAIN_REDUCTION][CUTOFF] = -0.30;
            p.live.depth[GAIN_REDUCTION][effect(REVERB) + 5] = -0.32;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
        }
        17 => {
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Saw, -12., 0.5, 0.54, 0.5);
            set_osc(p, 1, Pulse, -12.06, 0.5, 0.36, 0.28);
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.34;
            p.live.knobs[RES] = 0.52;
            set_all_adsr(&mut p.live.knobs, [3., 520., 0.72, 120.], [3., 520., 0.68, 120.], [3., 100., 0., 40.], [3., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, PHASER, [0.28, 0.62, 0.44, 0.72, 0.54, 0.42]);
            set_fx(&mut p.live.knobs, COMP, [0.20, 0.82, 0.10, 0.32, 0.32, 0.92]);
            // Self-modulating compressor threshold + phaser bounce!
            p.live.depth[GAIN_REDUCTION][effect(COMP)] = 0.42;
            p.live.depth[GAIN_REDUCTION][effect(PHASER) + 2] = 0.38;
            p.live.depth[GAIN_REDUCTION][DRIVE_A] = 0.34;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
        }
        18 => {
            p.library.tables[0] = Some(epiano_tine());
            set_osc(p, 0, Table, 0., 0.46, 0.52, 0.36);
            set_osc(p, 1, Dsf, 12.02, 0.54, 0.26, 0.34);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.58;
            set_all_adsr(&mut p.live.knobs, [3., 1600., 0.22, 460.], [4., 1200., 0.14, 380.], [3., 100., 0., 40.], [3., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, DELAY, [0.48, 0.48, 0.84, 0.38, 0.66, 0.38]);
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.46, 0.94, 0.16, 0.42]);
            set_fx(&mut p.live.knobs, COMP, [0.26, 0.70, 0.10, 0.56, 0.28, 0.88]);
            // Note attacks duck delay & reverb; releases bloom into crystal shimmer!
            p.live.depth[GAIN_REDUCTION][effect(DELAY) + 5] = -0.34;
            p.live.depth[GAIN_REDUCTION][effect(REVERB) + 5] = -0.36;
            p.live.depth[MOD_WHEEL][POS_A] = 0.34;
        }
        19 => {
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Sine, -12., 0.5, 0.56, 0.5);
            set_osc(p, 1, Saw, 0., 0.5, 0.26, 0.5);
            p.live.knobs[MATRIX_FM + 1] = 0.22;
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.36;
            p.live.knobs[RES] = 0.44;
            set_all_adsr(&mut p.live.knobs, [2., 480., 0.64, 110.], [2., 440., 0.58, 110.], [2., 100., 0., 40.], [2., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, COMP, [0.22, 0.80, 0.08, 0.36, 0.80, 0.92]);
            p.live.depth[GAIN_REDUCTION][MATRIX_FM + 1] = 0.44;
            p.live.depth[GAIN_REDUCTION][RES] = 0.32;
            p.live.depth[MOD_WHEEL][MATRIX_FM + 1] = 0.32;
        }
        20 => {
            // Squash Scene Morph: Compressor GR morphs Scene 3!
            p.library.tables[0] = Some(epiano_tine());
            set_osc(p, 0, Table, 0., 0.46, 0.52, 0.22);
            set_osc(p, 1, Triangle, 12.02, 0.54, 0.28, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.52;
            set_all_adsr(&mut p.live.knobs, [4., 1800., 0.32, 480.], [6., 1600., 0.28, 460.], [4., 100., 0., 40.], [4., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, COMP, [0.24, 0.74, 0.12, 0.48, 0.28, 0.90]);
            p.routes[connection(GAIN_REDUCTION, 2)] = Route { depth: 0.36, bipolar: false, per_note: false, bypass: false };
            p.live.depth[GAIN_REDUCTION][CUTOFF] = 0.22;
            p.live.depth[PRESSURE][POS_A] = 0.44;
            p.live.depth[PRESSURE][DRIVE_A] = 0.36;
            p.live.depth[SLIDE][CUTOFF] = -0.30;
            p.live.depth[SLIDE][POS_A] = 0.40;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, REVERB, [0.74, 0.70, 0.48, 0.92, 0.14, 0.28]);
        }

        // ---- 21..26 ENV 6, 7, 8 CHOREOGRAPHY ----
        21 => {
            p.library.tables[0] = Some(ppg_glass());
            set_osc(p, 0, Table, 0., 0.42, 0.48, 0.24);
            set_osc(p, 1, Saw, -12.04, 0.58, 0.34, 0.5);
            p.live.knobs[SEND + 1] = 0.;
            p.live.knobs[FILTER_SENDS[1] + 1] = 1.;
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            set_core(&mut p.live.knobs, 1, CORE_SEM);
            p.live.knobs[CUTOFF] = 0.38;
            p.live.knobs[CUT2] = 0.32;
            set_all_adsr(&mut p.live.knobs, [24., 1400., 0.80, 720.], [36., 1600., 0.78, 820.], [10., 120., 0., 60.], [10., 90., 0., 45.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.2, 1., -0.6), (0.65, 0.15, 0.4), (0.85, 0.8, -0.5), (1., 0., 0.)], 1.6, 0, 1, 3, 1, false);
            set_curve_env(p, ENV7, &[(0., 0., 0.), (0.55, 1., -0.3), (0.85, 0.72, 0.), (1., 0., 0.)], 3.8, 0, 0, 2, 1, false);
            set_curve_env(p, ENV8, &[(0., 0., 0.), (0.4, 0.15, 0.), (0.72, 0.95, -0.4), (1., 0., 0.)], 2.4, 0, 0, 1, 1, false);
            p.live.depth[ENV6][CUTOFF] = 0.34;
            p.live.depth[ENV7][CUT2] = 0.36;
            p.live.depth[ENV8][effect(REVERB) + 5] = 0.34;
            p.live.depth[MOD_WHEEL][POS_A] = 0.34;
            set_fx(&mut p.live.knobs, REVERB, [0.78, 0.74, 0.46, 0.92, 0.16, 0.24]);
        }
        22 => {
            // Afterglow Release: Two-stage post-Hold bloom AFTER key-up via ENV6 & ENV8!
            p.library.tables[0] = Some(ppg_glass());
            set_osc(p, 0, Table, 0., 0.44, 0.48, 0.14);
            set_osc(p, 1, Additive, 12.02, 0.56, 0.26, 0.5);
            p.live.knobs[additive(1)..additive(1) + 7].copy_from_slice(&[0.64, 0.52, 0.14, 0.42, 0.1, 0., 0.04]);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.36;
            p.live.knobs[RES] = 0.22;
            set_all_adsr(&mut p.live.knobs, [8., 1600., 0.62, 2400.], [12., 1800., 0.34, 2800.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            // Hold at point 1 (low level 0.12); releasing climbs to point 2 (peak 1.0) then fades!
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.20, 0.12, 0.), (0.52, 1.0, -0.4), (1.0, 0.0, 0.)], 2.8, 0, 0, 1, 1, false);
            set_curve_env(p, ENV8, &[(0., 0., 0.), (0.22, 0.08, 0.), (0.58, 0.95, -0.3), (1.0, 0.0, 0.)], 3.2, 0, 0, 1, 1, false);
            p.live.depth[ENV6][CUTOFF] = 0.44;
            p.live.depth[ENV6][POS_A] = 0.62;
            p.live.depth[ENV8][POS_B + 4] = 0.44;
            p.live.depth[ENV8][effect(REVERB) + 5] = 0.36;
            p.live.depth[MOD_WHEEL][POS_A] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.86, 0.44, 0.94, 0.18, 0.26]);
        }
        23 => {
            // Polyrhythm Envelopes: ENV6 (1/8), ENV7 (1/4), ENV8 (1/2) looping asynchronously!
            set_osc(p, 0, Saw, -12., 0.30, 0.42, 0.5);
            set_osc(p, 1, Pulse, 0., 0.50, 0.36, 0.34);
            set_osc(p, 2, Dsf, 7., 0.70, 0.32, 0.42);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.38;
            p.live.knobs[RES] = 0.42;
            set_all_adsr(&mut p.live.knobs, [4., 900., 0.84, 340.], [4., 900., 0.84, 340.], [4., 900., 0.84, 340.], [4., 80., 0., 40.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.12, 1., -0.8), (0.65, 0.1, 0.), (0.85, 0.6, -0.7), (1., 0., 0.)], 0.5, 3, 1, 3, 1, false);
            set_curve_env(p, ENV7, &[(0., 0., 0.), (0.18, 1., -0.7), (0.5, 0.2, 0.4), (0.85, 0.9, -0.7), (1., 0., 0.)], 1.0, 4, 1, 3, 1, false);
            set_curve_env(p, ENV8, &[(0., 0., 0.), (0.25, 0.8, -0.5), (0.6, 1., -0.6), (0.88, 0.15, 0.), (1., 0., 0.)], 2.0, 5, 1, 3, 1, false);
            p.live.depth[ENV6][POS_A + 4] = 0.36;
            p.live.depth[ENV7][POS_B + 4] = 0.36;
            p.live.depth[ENV8][POS_C + 4] = 0.34;
            p.live.depth[ENV6][CUTOFF] = 0.22;
            p.live.depth[ENV7][POS_C] = 0.38;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, DELAY, [0.44, 0.42, 0.84, 0.38, 0.64, 0.26]);
        }
        24 => {
            // Four-Stage Morph: ENV5 -> Scene 2, ENV6 -> Scene 3, ENV7 -> Scene 4, ENV8 -> Scene 5!
            p.library.tables[0] = Some(tectonic_prism());
            set_osc(p, 0, Table, 0., 0.44, 0.48, 0.16);
            set_osc(p, 1, Dsf, -12.02, 0.56, 0.34, 0.26);
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.24;
            set_all_adsr(&mut p.live.knobs, [80., 1800., 0.86, 1200.], [120., 2000., 0.82, 1350.], [40., 400., 0., 200.], [20., 160., 0., 80.]);
            set_curve_env(p, ENV5, &[(0., 0., 0.), (0.20, 1., -0.4), (0.45, 0., 0.), (1., 0., 0.)], 6.0, 0, 2, 2, 1, false);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.25, 0., 0.), (0.48, 1., -0.4), (0.72, 0., 0.), (1., 0., 0.)], 6.0, 0, 2, 3, 1, false);
            set_curve_env(p, ENV7, &[(0., 0., 0.), (0.50, 0., 0.), (0.72, 1., -0.4), (0.94, 0., 0.), (1., 0., 0.)], 6.0, 0, 2, 3, 1, false);
            set_curve_env(p, ENV8, &[(0., 0., 0.), (0.72, 0., 0.), (0.90, 1., 0.), (1., 0., 0.)], 6.0, 0, 0, 2, 1, false);
            for (src, slot) in [(ENV5, 1), (ENV6, 2), (ENV7, 3), (ENV8, 4)] {
                p.routes[connection(src, slot)] = Route { depth: 0.95, bipolar: false, per_note: true, bypass: false };
            }
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.48, 0.94, 0.16, 0.36]);
        }
        25 => {
            // Keytrack Env Swarm: ENV6/7/8 all keytrack=true -> poly-tempo chord arpeggios!
            set_osc(p, 0, Additive, 0., 0.44, 0.50, 0.5);
            p.live.knobs[additive(0)..additive(0) + 7].copy_from_slice(&[0.54, 0.52, 0.16, 0.38, 0.1, 0.2, 0.08]);
            set_osc(p, 1, Sine, 12.02, 0.56, 0.28, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.38;
            set_all_adsr(&mut p.live.knobs, [6., 1800., 0.78, 640.], [10., 1800., 0.74, 720.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.12, 1., -0.85), (0.85, 0.04, 0.), (1., 0., 0.)], 0.45, 0, 1, 2, 0, true);
            set_curve_env(p, ENV7, &[(0., 0., 0.), (0.20, 1., -0.75), (0.85, 0.05, 0.), (1., 0., 0.)], 0.68, 0, 1, 2, 0, true);
            set_curve_env(p, ENV8, &[(0., 0., 0.), (0.35, 1., -0.6), (0.85, 0.1, 0.), (1., 0., 0.)], 1.05, 0, 1, 2, 0, true);
            p.live.depth[ENV6][CUTOFF] = 0.34;
            p.live.depth[ENV7][POS_B + 4] = 0.34;
            p.live.depth[ENV8][additive(0) + 2] = 0.48;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, DELAY, [0.46, 0.44, 0.86, 0.40, 0.70, 0.26]);
            set_fx(&mut p.live.knobs, REVERB, [0.78, 0.74, 0.46, 0.92, 0.14, 0.30]);
        }

        // ---- 26..30 MATH, TIMING, CUSTOM RESPONSES, STRIKE, AUDIO-RATE ----
        26 => {
            // Math Multiplier Lead: Macro 1 = LFO 1 * Velocity; Macro 2 = Compare(LFO 2 > Env 1)!
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, 0., 0.46, 0.50, 0.5);
            set_osc(p, 1, Pulse, 7., 0.54, 0.30, 0.34);
            p.live.knobs[SYNC_DEPTH] = 0.45;
            set_core(&mut p.live.knobs, 0, CORE_SEM);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.42;
            p.live.knobs[RATE_1] = hz(5.6);
            p.live.knobs[RATE_2] = hz(3.2);
            set_all_adsr(&mut p.live.knobs, [6., 680., 0.80, 220.], [8., 680., 0.76, 220.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            set_math(&mut p.live.knobs, 0, OP_MUL, 0, VELOCITY, 0.5, 0.08, 0., 0.22);
            set_math(&mut p.live.knobs, 1, OP_COMPARE, 1, 2, 0.4, 0.05, 0., 0.);
            p.live.depth[9][CUTOFF] = 0.34;
            p.live.depth[9][SYNC_DEPTH] = 0.46;
            p.live.depth[10][POS_B + 4] = 0.32;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, DELAY, [0.44, 0.38, 0.82, 0.38, 0.66, 0.22]);
        }
        27 => {
            // Stepped Quantizer Pad: 5-step & 7-step Timing + 400 ms asymmetric fall persistence!
            p.library.tables[0] = Some(ppg_glass());
            set_osc(p, 0, Table, 0., 0.42, 0.48, 0.20);
            set_osc(p, 1, Dsf, -12.03, 0.58, 0.34, 0.28);
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.52;
            p.live.knobs[RATE_1] = hz(0.45);
            p.live.knobs[RATE_2] = hz(0.28);
            set_all_adsr(&mut p.live.knobs, [180., 1600., 0.84, 1100.], [260., 1800., 0.80, 1250.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            p.live.depth[0][POS_A] = 0.56;
            p.live.depth[1][CUTOFF] = 0.34;
            set_timing(p, 0, POS_A, 3, 9, 4);   // 6ms rise, 400ms fall, 5 discrete steps!
            set_timing(p, 1, CUTOFF, 4, 10, 5); // 12ms rise, 800ms fall, 7 discrete steps!
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.46, 0.94, 0.16, 0.36]);
        }
        28 => {
            // Custom Curve Bow: AmpMode::Blend + Strike (dZ) + 17-point bell Response curve + Gesture Formula!
            p.setup.amp_mode = AmpMode::Blend;
            p.setup.touch_persist = 8;
            set_osc(p, 0, Dsf, 0., 0.48, 0.46, 0.36);
            set_osc(p, 1, Triangle, 0.02, 0.52, 0.24, 0.5);
            p.live.knobs[BODY] = 0.20;
            p.live.knobs[225] = 0.32; // Wood <-> Glass <-> Metal morph
            p.live.knobs[226] = 0.65; // Strike
            p.live.knobs[227] = 0.46; // Bow
            p.live.knobs[228] = 0.62;
            set_core(&mut p.live.knobs, 0, CORE_STRING);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.54;
            set_all_adsr(&mut p.live.knobs, [18., 1400., 0.72, 680.], [24., 1600., 0.68, 720.], [6., 120., 0., 60.], [6., 90., 0., 45.]);
            // Custom Gesture formula on Pressure!
            p.design.gestures[0].mode = ExpressionMode::Formula;
            p.design.gestures[0].formula = crate::formula::Formula::compile("ease(z)*mix(1,key,.35)+dz*.4").unwrap();
            // Custom 17-point bell-shaped Response curve on Pressure -> Body Material!
            set_custom_response(
                p,
                PRESSURE,
                225,
                false,
                [0.0, 0.08, 0.22, 0.44, 0.68, 0.86, 0.96, 1.0, 0.98, 0.90, 0.76, 0.58, 0.40, 0.24, 0.14, 0.06, 0.0],
            );
            p.live.depth[PRESSURE][225] = 0.64;
            p.live.depth[PRESSURE][227] = 0.42;
            p.live.depth[STRIKE_SOURCE][226] = 0.55;
            p.live.depth[STRIKE_SOURCE][CUTOFF] = 0.34;
            p.live.depth[KEY_SOURCE][CUTOFF] = -0.22;
            p.live.depth[MOD_WHEEL][227] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.48, 0.92, 0.14, 0.30]);
        }
        _ => {
            // Audio-Rate Filter FM: Dual audio-rate LFOs driving Cutoff, Res, Mode Y & Drive!
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, 0., 0.46, 0.50, 0.5);
            set_osc(p, 1, Triangle, -12., 0.54, 0.34, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.56;
            p.live.knobs[MODE] = 0.28;
            p.live.knobs[AUDIO] = audio_rate_for(148.);
            p.live.knobs[AUDIO + 1] = audio_rate_for(221.);
            set_all_adsr(&mut p.live.knobs, [6., 780., 0.82, 240.], [8., 780., 0.78, 240.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[0][CUTOFF] = 0.24;
            p.live.depth[0][DRIVE_A] = 0.34;
            p.live.depth[1][FILTER_MODE_Y[0]] = 0.65;
            p.live.depth[1][RES] = 0.22;
            p.live.depth[MOD_WHEEL][AUDIO] = 0.34;
            p.live.depth[PITCH_WHEEL][AUDIO + 1] = 0.36;
            set_fx(&mut p.live.knobs, DELAY, [0.44, 0.38, 0.82, 0.40, 0.66, 0.22]);
        }
    }

    // Ensure Pressure, Slide, Velocity & Macros are responsive everywhere!
    p.live.depth[VELOCITY][CUTOFF] = (p.live.depth[VELOCITY][CUTOFF] + 0.10).min(0.45);
    p.live.depth[PRESSURE][CUTOFF] = (p.live.depth[PRESSURE][CUTOFF] + 0.18).min(0.48);
    p.live.depth[SLIDE][RES] = (p.live.depth[SLIDE][RES] + 0.20).min(0.48);
    if p.live.knobs[MATH] == 0. {
        p.live.depth[9][CUTOFF] = 0.24;
    }
    if p.live.knobs[MATH + 7] == 0. {
        p.live.depth[10][RES] = 0.22;
    }
    if p.design.generators[0].mode == 0 {
        p.live.depth[11][DRIVE_A] = 0.26;
    }
    if p.design.generators[1].mode == 0 {
        p.live.depth[12][RELEASE] = 0.22;
    }

    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        match slot {
            1 => {
                if i == 20 {
                    sk[CUTOFF] = 0.24;
                    sk[POS_A] = 0.02;
                    sk[POS_B + 4] = 0.;
                } else {
                    sk[CUTOFF] = (sk[CUTOFF] - 0.10).max(0.10);
                    sk[DRIVE_A] *= 0.35;
                    sk[RES] *= 0.62;
                }
            }
            2 => {
                if i == 2 {
                    sk[MODE] = 0.56;
                    sk[POS_A] = 0.62;
                    sk[DRIVE_A] = (sk[DRIVE_A] + 0.36).min(0.92);
                } else {
                    sk[CUTOFF] = (sk[CUTOFF] + 0.14).min(0.95);
                    sk[DRIVE_A] = (sk[DRIVE_A] + 0.28).min(0.92);
                    sk[MATRIX_RING + 1] = (sk[MATRIX_RING + 1] + 0.26).min(0.90);
                }
            }
            3 => {
                sk[POS_B + 1] = (sk[POS_B + 1] + 7. / 48.).min(1.);
                sk[effect(REVERB) + 5] = (sk[effect(REVERB) + 5] + 0.18).min(0.65);
                sk[effect(REVERB) + 6] = 1.;
            }
            _ => {
                sk[ATTACK] = ms(3.);
                sk[DECAY] = ms(260.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(90.);
            }
        }
    });
}
