//! Alchemy & Strange bank (30 presets): uncharted experimental synthesis — Noise
//! modulation matrix, 3-filter Crossfeed feedback networks, PreFilters/Parallel Body
//! placements, 16-voice Filter Spread, Cut/Res Warp cores, and hybrid physical mutations.
use super::helpers::*;
use crate::{
    assets::{NoiseColor, Source::*},
    effects::{ChorusMode, CHORUS, COMP, DELAY, FLANGER, PHASER, REVERB, SHAPER, STEREOIZER},
    patch::*,
    performance::Mode,
    program::{Program, ShippedPreset},
    studio::{
        BodyPlace, CORE_BANK, CORE_COMB_MINUS, CORE_COMB_PLUS, CORE_CUT_WARP, CORE_DIODE,
        CORE_FORMANT, CORE_HARMONIC, CORE_PIPE, CORE_RES_WARP, CORE_STRING, CORE_SVF_12,
    },
};

const fn alch(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Alchemy & Strange",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    alch("Noise Delay Matrix",   &["FX", "Texture"],             ["Matrix", "Clean", "PM Web", "Self FM", "Spark"]),
    alch("Filter Feedback Web",  &["FX", "Texture"],             ["Web", "Calm", "Crossfeed", "Howl", "Ping"]),
    alch("Bowed Formant Pipe",   &["Lead", "Expressive", "Hybrid"],["Pipe", "Silk", "Vowel", "Rosin", "Pizz"]),
    alch("Parallel Metal Choir", &["Pad", "Hybrid", "Bell"],     ["Choir", "Hum", "Metal", "Cathedral", "Strike"]),
    alch("Crackle Harp",         &["Pluck", "Texture"],          ["Harp", "Soft", "Spark", "Glass", "Tick"]),
    alch("Sixteen Filter Voices",&["Pad", "Keys"],               ["Voices", "Narrow", "Spread", "Prism", "Chop"]),
    alch("Notch Bridge Bass",    &["Bass", "FX"],                ["Bridge", "Sub", "Notch", "Audio FM", "Snap"]),
    alch("Insect Swarm",         &["FX", "Texture"],             ["Swarm", "Still", "Flutter", "Ring", "Scatter"]),
    alch("Glass Organ Morph",    &["Keys", "Bell"],              ["Organ", "Flute", "Glass", "Span", "Tap"]),
    alch("Boiling Kettle Synth", &["FX", "Lead"],                ["Kettle", "Simmer", "Steam", "Whistle", "Pop"]),
    alch("Metallic Rain",        &["Texture", "Hybrid"],         ["Rain", "Mist", "Tin", "Cloud", "Drop"]),
    alch("Quantum Bell",         &["Bell", "Seq"],               ["Quantum", "Pure", "Step", "Stretch", "Ping"]),
    alch("Sub Harmonic Whale",   &["Lead", "Expressive", "FX"],  ["Whale", "Deep", "Song", "Echo", "Call"]),
    alch("Ferrofluid Bass",      &["Bass", "FX"],                ["Fluid", "Round", "Fold", "Pump", "Snap"]),
    alch("Folded Mirror Lead",   &["Lead", "Expressive"],        ["Mirror", "Sine", "Fold", "Symmetry", "Dart"]),
    alch("Feedback Guitar",      &["Lead", "Expressive", "Hybrid"],["Guitar", "Clean", "Sustain", "Harmonic", "Mute"]),
    alch("Broken Radio Choir",   &["Texture", "FX"],             ["Radio", "Tune", "Static", "Choir", "Cut"]),
    alch("Clockwork Resonator",  &["Seq", "Percussion"],         ["Clock", "Wood", "Metal", "Polyrhythm", "Tick"]),
    alch("Neural Swarm",         &["Seq", "Texture"],            ["Neural", "Slow", "Hold", "Curve", "Burst"]),
    alch("Plasma Arc",           &["FX", "Lead"],                ["Plasma", "Low", "Arc", "Sync", "Zap"]),
    alch("Magnetic Tape Bloom",  &["Pad", "Hybrid", "Texture"],  ["Tape", "Forward", "Reverse", "Afterglow", "Stop"]),
    alch("Resonant Canyon",      &["Pad", "Texture"],            ["Canyon", "Comb", "Pipe", "Formant", "Echo"]),
    alch("Prism Swarm",          &["Pad", "Keys"],               ["Prism", "Warm", "Unison", "Tilt", "Short"]),
    alch("Singing Saw",          &["Lead", "Expressive"],        ["Saw", "Pure", "Tremor", "Glide", "Ring"]),
    alch("Harmonic Microscope",  &["Texture", "Hybrid"],         ["Micro", "Base", "Warp", "Harmonic", "Pin"]),
    alch("Liquid Mercury",       &["Pad", "FX", "Texture"],      ["Mercury", "Calm", "Cut Warp", "Res Warp", "Drop"]),
    alch("Cyber Sitar",          &["Pluck", "Expressive"],       ["Sitar", "Drone", "Buzz", "Meend", "Mute"]),
    alch("Brass Nebula",         &["Brass", "Pad", "Hybrid"],    ["Nebula", "Warm", "Metal", "Bloom", "Call"]),
    alch("Volcanic Sub",         &["Bass", "Texture"],           ["Volcano", "Deep", "Rumble", "Erupt", "Ash"]),
    alch("Fractal Chime",        &["Bell", "Seq", "FX"],         ["Fractal", "Pure", "Formula", "Orbit", "Ping"]),
];

#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    0.726, 0.366, 0.56, 1.49, 1.65, 0.454, 2.51, 1.97, 0.545, 0.836,
    2.55, 1.97, 1.04, 0.945, 0.651, 0.304, 3.21, 0.462, 0.674, 1.88,
    3.01, 0.489, 1.24, 0.444, 2.57, 0.946, 0.545, 0.796, 0.783, 3.53,
];

pub(super) fn build(p: &mut Program, i: usize) {

    match i {
        0 => {
            // Noise Delay Matrix: bidirectional Noise PM/FM with Osc A!
            set_osc(p, 0, Sine, 0., 0.44, 0.48, 0.5);
            set_osc(p, 1, Triangle, 7., 0.56, 0.30, 0.5);
            p.live.knobs[AUX] = 0.24;
            p.live.knobs[NOISE_PM] = 0.38;     // Noise -> A PM
            p.live.knobs[NOISE_PM + 3] = 0.54; // A -> Noise PM
            p.live.knobs[NOISE_FM + 6] = 0.42; // Noise self-FM!
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.36;
            set_all_adsr(&mut p.live.knobs, [24., 1200., 0.78, 520.], [32., 1300., 0.74, 580.], [10., 120., 0., 60.], [16., 1100., 0.68, 480.]);
            p.live.depth[MOD_WHEEL][NOISE_PM + 3] = 0.42;
            set_fx(&mut p.live.knobs, DELAY, [0.46, 0.44, 0.84, 0.38, 0.64, 0.26]);
        }
        1 => {
            // Filter Feedback Web: 3-filter Crossfeed + Loop Drive + Delay returns!
            set_osc(p, 0, Saw, -12., 0.44, 0.44, 0.5);
            set_osc(p, 1, Dsf, 0., 0.56, 0.32, 0.36);
            p.live.knobs[SEND] = 1.;
            p.live.knobs[FILTER_SENDS[1] + 1] = 1.;
            p.live.knobs[SEND3] = 0.5;
            p.live.knobs[SEND3 + 1] = 0.5;
            p.live.knobs[SERIES] = 0.5;
            p.live.knobs[PATHS] = 0.5;
            p.live.knobs[PATHS + 2] = 0.46; // Crossfeed
            p.live.knobs[PATHS + 3] = 0.34; // Loop drive
            p.live.knobs[PATHS + 5] = 0.36; // Loop HP
            for (j, (core, cut, ret, del)) in [
                (CORE_COMB_PLUS, 0.46, 0.44, 0.22),
                (CORE_PIPE, 0.54, 0.38, 0.36),
                (CORE_FORMANT, 0.48, 0.36, 0.48),
            ]
            .into_iter()
            .enumerate()
            {
                set_core(&mut p.live.knobs, j, core);
                p.live.knobs[FILTER_KEYS[j]] = cut;
                p.live.knobs[FILTER_KEYS[j] + 1] = 0.52;
                p.live.knobs[FILTER_TONES[j] + 4] = ret;
                p.live.knobs[FILTER_TONES[j] + 6] = del;
            }
            set_all_adsr(&mut p.live.knobs, [65., 1600., 0.82, 820.], [85., 1800., 0.78, 920.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            p.live.depth[MOD_WHEEL][PATHS + 2] = 0.38;
            set_fx(&mut p.live.knobs, REVERB, [0.80, 0.76, 0.48, 0.92, 0.16, 0.30]);
        }
        2 => {
            // Bowed Formant Pipe: BodyPlace::PreFilters!
            p.setup.mode = Mode::Legato;
            p.design.body_place = BodyPlace::PreFilters;
            set_osc(p, 0, Saw, 0., 0.5, 0.44, 0.5);
            p.live.knobs[BODY] = 0.52;
            p.live.knobs[225] = 3. / 6.; // String
            p.live.knobs[227] = 0.68;
            p.live.knobs[228] = 0.60;
            p.live.knobs[GLIDE] = 0.20;
            set_core_pad(&mut p.live.knobs, 0, [CORE_FORMANT, CORE_PIPE, CORE_STRING, CORE_SVF_12], 0.35, 0.18);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.56;
            p.live.knobs[MODE] = 0.34;
            set_all_adsr(&mut p.live.knobs, [95., 1200., 0.84, 520.], [120., 1400., 0.80, 560.], [10., 120., 0., 60.], [10., 90., 0., 45.]);
            p.live.depth[GLIDE_VELOCITY][MODE] = 0.38;
            p.live.depth[MOD_WHEEL][core_axes(0)[0]] = 0.55;
            set_fx(&mut p.live.knobs, REVERB, [0.80, 0.76, 0.46, 0.92, 0.16, 0.32]);
        }
        3 => {
            // Parallel Metal Choir: BodyPlace::Parallel!
            p.design.body_place = BodyPlace::Parallel;
            p.library.tables[0] = Some(ppg_vocal());
            set_osc(p, 0, Table, 0., 0.42, 0.46, 0.42);
            set_osc(p, 1, Dsf, 12.02, 0.58, 0.26, 0.34);
            p.live.knobs[BODY] = 0.34;
            p.live.knobs[225] = 2. / 6.; // Metal
            p.live.knobs[226] = 0.74;
            p.live.knobs[228] = 0.72;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.50;
            p.live.knobs[RES] = 0.44;
            set_all_adsr(&mut p.live.knobs, [240., 1800., 0.86, 1300.], [320., 2000., 0.82, 1450.], [10., 120., 0., 60.], [10., 90., 0., 45.]);
            p.live.depth[MOD_WHEEL][BODY] = 0.34;
            set_fx(&mut p.live.knobs, REVERB, [0.86, 0.84, 0.44, 0.94, 0.18, 0.38]);
        }
        4 => {
            // Crackle Harp
            set_osc(p, 0, Noise, 0., 0.42, 0.54, 0.5);
            p.library.noise_color[0] = NoiseColor::Crackle;
            set_osc(p, 1, Triangle, 0., 0.58, 0.32, 0.5);
            set_core_pad(&mut p.live.knobs, 0, [CORE_STRING, CORE_COMB_PLUS, CORE_PIPE, CORE_SVF_12], 0.36, 0.12);
            p.live.knobs[CUTOFF] = 0.60;
            p.live.knobs[RES] = 0.84;
            p.live.knobs[TRACK] = 1.0;
            set_all_adsr(&mut p.live.knobs, [2., 48., 0., 30.], [2., 820., 0., 340.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
            set_fx(&mut p.live.knobs, DELAY, [0.48, 0.42, 0.86, 0.40, 0.68, 0.24]);
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.46, 0.92, 0.14, 0.30]);
        }
        5 => {
            // Sixteen Filter Voices: FILTER_SPREAD across F1, F2, F3!
            set_osc(p, 0, Saw, 0., 0.40, 0.44, 0.5);
            set_osc(p, 1, Pulse, 7.02, 0.60, 0.32, 0.34);
            set_osc(p, 2, Triangle, -12., 0.5, 0.28, 0.5);
            p.live.knobs[SEND] = 1.;
            p.live.knobs[FILTER_SENDS[1] + 1] = 1.;
            p.live.knobs[SEND3 + 2] = 1.;
            for j in 0..3 {
                set_core(&mut p.live.knobs, j, CORE_SVF_12);
                p.live.knobs[FILTER_KEYS[j]] = 0.44 + 0.08 * j as f32;
                p.live.knobs[FILTER_KEYS[j] + 1] = 0.48;
                p.live.knobs[FILTER_SPREAD[j]] = 0.62; // Per-voice filter cutoff spread!
            }
            set_all_adsr(&mut p.live.knobs, [120., 1600., 0.84, 980.], [160., 1800., 0.80, 1100.], [90., 1400., 0.82, 880.], [10., 120., 0., 60.]);
            p.live.depth[MOD_WHEEL][FILTER_SPREAD[0]] = 0.38;
            set_fx(&mut p.live.knobs, CHORUS, [0.22, 0.36, 0.48, 0.90, 0.10, 0.28]);
            set_fx(&mut p.live.knobs, REVERB, [0.80, 0.76, 0.48, 0.94, 0.16, 0.34]);
        }
        6 => {
            // Notch Bridge Bass: dual FILTER_MODE_Y bridge + audio-rate LFO!
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, -12., 0.48, 0.52, 0.5);
            set_osc(p, 1, Pulse, -12.06, 0.52, 0.36, 0.32);
            p.live.knobs[SERIES] = 0.65;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            set_core(&mut p.live.knobs, 1, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.38;
            p.live.knobs[RES] = 0.64;
            p.live.knobs[MODE] = 0.48;
            p.live.knobs[FILTER_MODE_Y[0]] = 0.94;
            p.live.knobs[CUT2] = 0.56;
            p.live.knobs[RES2] = 0.58;
            p.live.knobs[MODE2] = 0.52;
            p.live.knobs[FILTER_MODE_Y[1]] = 0.88;
            p.live.knobs[AUDIO] = audio_rate_for(64.);
            p.live.depth[0][CUTOFF] = 0.18;
            p.live.depth[MOD_WHEEL][FILTER_MODE_Y[0]] = -0.65;
            set_all_adsr(&mut p.live.knobs, [4., 680., 0.82, 160.], [4., 680., 0.80, 160.], [4., 100., 0., 40.], [4., 80., 0., 40.]);
        }
        7 => {
            // Insect Swarm
            set_osc(p, 0, Noise, 0., 0.42, 0.46, 0.5);
            p.library.noise_color[0] = NoiseColor::Crackle;
            set_osc(p, 1, Pulse, 12.14, 0.58, 0.34, 0.14);
            p.live.knobs[MATRIX_RING + 1] = 0.64;
            p.live.knobs[RANDOM] = hz(16.);
            p.live.depth[7][CUTOFF] = 0.32;
            p.live.depth[7][POS_B + 1] = 0.18;
            set_core(&mut p.live.knobs, 0, CORE_BANK);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.72;
            set_all_adsr(&mut p.live.knobs, [85., 1400., 0.82, 680.], [110., 1600., 0.78, 720.], [10., 120., 0., 60.], [10., 90., 0., 45.]);
            p.live.depth[MOD_WHEEL][RANDOM] = 0.32;
            set_fx(&mut p.live.knobs, FLANGER, [0.46, 0.64, 0.32, 0.76, 0.68, 0.36]);
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.44, 0.92, 0.14, 0.30]);
        }
        8 => {
            // Glass Organ Morph
            p.library.tables[0] = Some(drawbar_b3());
            set_osc(p, 0, Table, 0., 0.46, 0.48, 0.36);
            set_osc(p, 1, Additive, 12., 0.54, 0.30, 0.5);
            p.live.knobs[additive(1)..additive(1) + 7].copy_from_slice(&[0.58, 0.54, 0.18, 0.34, 0.12, 0.14, 0.16]);
            p.live.knobs[BODY] = 0.28;
            p.live.knobs[225] = 1. / 6.; // Glass
            p.live.knobs[226] = 0.44;
            p.live.knobs[228] = 0.58;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.64;
            set_all_adsr(&mut p.live.knobs, [12., 1600., 0.78, 520.], [18., 1800., 0.72, 620.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[CHORD_SPAN][BODY] = 0.32;
            p.live.depth[MOD_WHEEL][POS_A] = 0.46;
            set_fx(&mut p.live.knobs, REVERB, [0.78, 0.74, 0.44, 0.92, 0.14, 0.30]);
        }
        9 => {
            // Boiling Kettle Synth
            set_osc(p, 0, Noise, 0., 0.5, 0.48, 0.5);
            p.library.noise_color[0] = NoiseColor::Pink;
            set_osc(p, 1, Sine, 12., 0.5, 0.34, 0.5);
            p.live.knobs[AUX] = 0.26;
            p.live.knobs[NOISE_RING + 1] = 0.48;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.84;
            set_curve_env(p, ENV7, &[(0., 0., 0.), (0.75, 1., 0.4), (0.95, 1., 0.), (1., 0., 0.)], 4.2, 0, 0, 2, 1, false);
            p.live.depth[ENV7][CUTOFF] = 0.36;
            p.live.depth[ENV7][POS_B + 4] = 0.34;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.32;
            set_all_adsr(&mut p.live.knobs, [160., 1800., 0.84, 720.], [420., 2000., 0.82, 860.], [20., 160., 0., 80.], [120., 1400., 0.72, 620.]);
        }
        10 => {
            // Metallic Rain
            p.library.tables[1] = Some(metallic_cluster());
            set_osc(p, 0, Sample, 0., 0.44, 0.48, 0.5);
            p.library.clips[0] = Some(strike_clip());
            p.live.knobs[grain(0)] = 1.0;
            p.live.knobs[grain(0) + 2] = 0.12;
            p.live.knobs[grain(0) + 3] = 0.72;
            p.live.knobs[grain(0) + 4] = 0.52;
            p.live.knobs[grain(0) + 6] = 0.90;
            p.live.knobs[grain(0) + 9] = 0.88;
            set_osc(p, 1, Table, 12., 0.56, 0.30, 0.52);
            set_osc(p, 2, Noise, 0., 0.5, 0.18, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            set_core(&mut p.live.knobs, 0, CORE_COMB_MINUS);
            p.live.knobs[CUTOFF] = 0.64;
            p.live.knobs[RES] = 0.58;
            set_all_adsr(&mut p.live.knobs, [120., 1800., 0.82, 1100.], [180., 2000., 0.78, 1250.], [40., 1400., 0.66, 620.], [10., 120., 0., 60.]);
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, REVERB, [0.86, 0.82, 0.44, 0.94, 0.16, 0.38]);
        }
        11 => {
            // Quantum Bell: Additive stretched + 12-step quantized ENV6!
            set_osc(p, 0, Additive, 0., 0.46, 0.52, 0.5);
            p.live.knobs[additive(0)..additive(0) + 7].copy_from_slice(&[0.62, 0.64, 0.24, 0.32, 0.18, 0.26, 0.36]);
            set_osc(p, 1, Sine, 19.1, 0.54, 0.24, 0.5);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.35, 1., -0.5), (0.85, 0.12, 0.), (1., 0., 0.)], 2.2, 0, 1, 2, 1, false);
            p.live.depth[ENV6][additive(0) + 1] = 0.26;
            set_timing(p, ENV6, additive(0) + 1, 1, 4, 7); // 12 discrete quantum steps!
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.70;
            set_all_adsr(&mut p.live.knobs, [3., 2400., 0.16, 1100.], [4., 1800., 0.08, 860.], [3., 100., 0., 40.], [3., 80., 0., 40.]);
            p.live.depth[MOD_WHEEL][additive(0) + 6] = 0.38;
            set_fx(&mut p.live.knobs, DELAY, [0.52, 0.48, 0.88, 0.40, 0.68, 0.28]);
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.44, 0.94, 0.16, 0.34]);
        }
        12 => {
            // Sub Harmonic Whale
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Sine, -12., 0.48, 0.52, 0.5);
            set_osc(p, 1, Dsf, -12.04, 0.52, 0.32, 0.28);
            p.live.knobs[BODY] = 0.32;
            p.live.knobs[225] = 4. / 6.; // Membrane
            p.live.knobs[227] = 0.56;
            p.live.knobs[GLIDE] = 0.34;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.36;
            p.live.knobs[RES] = 0.64;
            p.live.knobs[MODE] = 0.24;
            set_all_adsr(&mut p.live.knobs, [180., 1800., 0.86, 1200.], [240., 2000., 0.82, 1350.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            p.live.depth[GLIDE_VELOCITY][MODE] = 0.54;
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.32;
            p.live.depth[MOD_WHEEL][MODE] = 0.44;
            set_fx(&mut p.live.knobs, DELAY, [0.68, 0.52, 0.86, 0.36, 0.52, 0.30]);
            set_fx(&mut p.live.knobs, REVERB, [0.92, 0.90, 0.52, 0.96, 0.20, 0.46]);
        }
        13 => {
            // Ferrofluid Bass: custom 9-knot transfer curve Waveshaper + GR pulse!
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Sine, -12., 0.5, 0.54, 0.5);
            set_osc(p, 1, Triangle, -12.04, 0.5, 0.30, 0.5);
            p.live.knobs[DRIVE_A] = 0.56;
            p.live.knobs[DRIVE_A + 1] = 1.0;
            p.live.knobs[curve_y(DRIVE_A)] = 1.0;
            // Custom undulating 9-knot shaper transfer curve!
            p.live.knobs[SHAPE..SHAPE + 9].copy_from_slice(&[0.05, 0.82, 0.18, 0.68, 0.5, 0.32, 0.82, 0.18, 0.95]);
            set_fx(&mut p.live.knobs, SHAPER, [0.42, 0.52, 0.18, 0.06, 0.52, 0.58]);
            set_fx(&mut p.live.knobs, COMP, [0.24, 0.74, 0.12, 0.42, 0.28, 0.90]);
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.34;
            p.live.knobs[RES] = 0.48;
            set_all_adsr(&mut p.live.knobs, [4., 680., 0.78, 160.], [4., 680., 0.74, 160.], [4., 100., 0., 40.], [4., 80., 0., 40.]);
            p.live.depth[GAIN_REDUCTION][DRIVE_A] = 0.32;
            p.live.depth[MOD_WHEEL][DRIVE_A] = 0.38;
        }
        14 => {
            // Folded Mirror Lead
            p.setup.mode = Mode::Legato;
            p.library.tables[0] = Some(buchla_fold());
            set_osc(p, 0, Table, 0., 0.48, 0.52, 0.34);
            set_osc(p, 1, Sine, 12., 0.52, 0.26, 0.5);
            p.live.knobs[OSC_SYMMETRY[0]] = 0.28;
            p.live.knobs[RATE_1] = hz(2.4);
            p.live.depth[0][OSC_SYMMETRY[0]] = 0.36;
            p.live.depth[PITCH_WHEEL][POS_A] = 0.54;
            p.live.depth[MOD_WHEEL][POS_A] = 0.42;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.62;
            set_all_adsr(&mut p.live.knobs, [6., 780., 0.82, 240.], [8., 780., 0.78, 240.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, DELAY, [0.44, 0.36, 0.82, 0.38, 0.66, 0.22]);
        }
        15 => {
            // Feedback Guitar: BodyPlace::PreFilters String + Overload + slow ENV7 harmonic bloom!
            p.setup.mode = Mode::Legato;
            p.design.body_place = BodyPlace::PreFilters;
            set_osc(p, 0, Saw, 0., 0.5, 0.46, 0.5);
            set_osc(p, 1, Sine, 19.01, 0.5, 0.14, 0.5); // feedback harmonic!
            p.live.knobs[BODY] = 0.15;
            p.live.knobs[225] = 3. / 6.;
            p.live.knobs[226] = 0.72;
            p.live.knobs[227] = 0.32;
            p.live.knobs[228] = 0.72;
            p.live.knobs[DRIVE_A] = 0.44;
            p.live.knobs[TONE + 2] = 0.28;
            p.live.knobs[TONE + 3] = 0.9; // Overload
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.34;
            set_curve_env(p, ENV7, &[(0., 0., 0.), (0.45, 0.08, 0.5), (0.90, 1.0, 0.), (1., 0., 0.)], 3.4, 0, 0, 2, 1, false);
            p.live.depth[ENV7][POS_B + 4] = 0.44;
            p.live.depth[ENV7][227] = 0.34;
            p.live.depth[MOD_WHEEL][POS_B + 4] = 0.36;
            set_all_adsr(&mut p.live.knobs, [3., 1600., 0.78, 420.], [280., 2000., 0.84, 620.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, REVERB, [0.72, 0.68, 0.50, 0.90, 0.14, 0.28]);
        }
        16 => {
            // Broken Radio Choir
            p.library.tables[0] = Some(ppg_vocal());
            set_osc(p, 0, Table, 0., 0.44, 0.46, 0.42);
            set_osc(p, 1, Noise, 0., 0.56, 0.22, 0.5);
            p.library.noise_color[1] = NoiseColor::Crackle;
            p.live.knobs[AUX] = 0.16;
            p.live.knobs[NOISE_RING] = 0.42;
            p.live.knobs[RANDOM] = hz(4.2);
            p.live.depth[7][CUTOFF] = 0.24;
            p.live.depth[7][POS_A] = 0.32;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.50;
            p.live.knobs[RES] = 0.58;
            set_all_adsr(&mut p.live.knobs, [160., 1800., 0.84, 980.], [120., 1600., 0.72, 720.], [20., 160., 0., 80.], [80., 1400., 0.66, 620.]);
            p.live.depth[PRESSURE][MODE] = 0.44;
            p.live.depth[PRESSURE][NOISE_RING] = 0.30;
            p.live.depth[MOD_WHEEL][NOISE_RING] = 0.38;
            set_fx(&mut p.live.knobs, REVERB, [0.80, 0.76, 0.54, 0.90, 0.16, 0.34]);
        }
        17 => {
            // Clockwork Resonator
            set_osc(p, 0, Triangle, 0., 0.40, 0.48, 0.5);
            set_osc(p, 1, Pulse, 12., 0.60, 0.32, 0.22);
            p.live.knobs[BODY] = 0.42;
            p.live.knobs[225] = 2. / 6.;
            p.live.knobs[226] = 0.72;
            p.live.knobs[228] = 0.28;
            set_custom_lfo(p, 0, &[(0., 1., -0.9), (0.33, -1., 0.), (0.66, 0.8, -0.9), (1., -1., 0.)], 3.0, 4, 0, 1, false);
            set_custom_lfo(p, 1, &[(0., 0.9, -0.9), (0.5, -1., 0.), (1., 0.9, 0.)], 2.0, 5, 0, 2, false);
            p.live.depth[0][POS_A + 4] = 0.42;
            p.live.depth[1][POS_B + 4] = 0.42;
            p.live.depth[0][CUTOFF] = 0.24;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.36;
            set_all_adsr(&mut p.live.knobs, [2., 900., 0.76, 220.], [2., 900., 0.76, 220.], [2., 80., 0., 40.], [2., 60., 0., 30.]);
            p.live.depth[MOD_WHEEL][225] = 0.48;
            set_fx(&mut p.live.knobs, DELAY, [0.42, 0.42, 0.84, 0.40, 0.66, 0.24]);
        }
        18 => {
            // Neural Swarm: MATH Macro 1 OP_HOLD triggered by LFO 2 + Macro 2 OP_CURVE!
            set_osc(p, 0, Dsf, 0., 0.44, 0.48, 0.36);
            set_osc(p, 1, Table, 7., 0.56, 0.34, 0.32);
            p.live.knobs[FILTER_SPREAD[0]] = 0.54;
            p.live.knobs[RATE_1] = hz(3.7);
            p.live.knobs[RATE_2] = hz(2.3);
            set_math(&mut p.live.knobs, 0, OP_HOLD, 0, 1, 0.5, 0.12, 0., 0.28);
            set_math(&mut p.live.knobs, 1, OP_CURVE, 1, 0, 0.4, 0.18, 0., 0.18);
            p.live.knobs[SHAPE..SHAPE + 9].copy_from_slice(&[0.1, 0.9, 0.25, 0.75, 0.5, 0.85, 0.15, 0.95, 0.3]);
            p.live.depth[9][CUTOFF] = 0.32;
            p.live.depth[10][POS_A] = 0.46;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.52;
            set_all_adsr(&mut p.live.knobs, [24., 1400., 0.82, 540.], [36., 1600., 0.78, 620.], [10., 120., 0., 60.], [10., 90., 0., 45.]);
            set_fx(&mut p.live.knobs, DELAY, [0.48, 0.44, 0.86, 0.38, 0.66, 0.26]);
        }
        19 => {
            // Plasma Arc: dual audio-rate LFOs -> NOISE_FM & SYNC_DEPTH!
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, 0., 0.48, 0.50, 0.5);
            set_osc(p, 1, Pulse, 7., 0.52, 0.28, 0.24);
            p.live.knobs[AUX] = 0.22;
            p.live.knobs[SYNC_DEPTH] = 0.54;
            p.live.knobs[NOISE_FM] = 0.34;
            p.live.knobs[AUDIO] = audio_rate_for(280.);
            p.live.knobs[AUDIO + 1] = audio_rate_for(415.);
            p.live.depth[0][NOISE_FM] = 0.48;
            p.live.depth[1][SYNC_DEPTH] = 0.42;
            p.live.depth[MOD_WHEEL][AUDIO] = 0.38;
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.44;
            set_all_adsr(&mut p.live.knobs, [6., 780., 0.80, 220.], [8., 780., 0.76, 220.], [4., 100., 0., 50.], [6., 680., 0.64, 180.]);
        }
        20 => {
            // Magnetic Tape Bloom: Resynthesis reverse scan + ENV8 release bloom!
            set_osc(p, 0, Resynthesis, 0., 0.44, 0.52, 0.5);
            p.library.clips[0] = Some(strike_clip());
            p.live.knobs[scan(0) + 1] = 0.85;
            p.live.knobs[scan(0) + 2] = 0.44; // reverse scan!
            p.live.knobs[scan(0) + 3] = 0.62;
            set_osc(p, 1, Triangle, -12.03, 0.56, 0.34, 0.5);
            p.live.knobs[RANDOM + 1] = hz(0.72);
            p.live.depth[8][POS_B + 1] = 0.16 / 48.;
            set_curve_env(p, ENV8, &[(0., 0., 0.), (0.25, 0.15, 0.), (0.62, 1.0, -0.4), (1., 0., 0.)], 3.0, 0, 0, 1, 1, false);
            p.live.depth[ENV8][CUTOFF] = 0.34;
            p.live.depth[MOD_WHEEL][scan(0) + 2] = 0.24;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.48;
            set_all_adsr(&mut p.live.knobs, [180., 1800., 0.84, 1950.], [240., 2000., 0.80, 2200.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            p.design.chorus_mode = ChorusMode::AnalogII;
            set_fx(&mut p.live.knobs, CHORUS, [0.48, 0.56, 0.72, 0.94, 0.12, 0.48]);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.84, 0.48, 0.94, 0.18, 0.38]);
        }
        21 => {
            // Resonant Canyon: 3-filter parallel BLEND_X / BLEND_Y triangle!
            set_osc(p, 0, Saw, -12., 0.44, 0.46, 0.5);
            set_osc(p, 1, Dsf, 0.04, 0.56, 0.34, 0.44);
            for j in 0..3 {
                p.live.knobs[FILTER_SENDS[j]] = 1.;
                p.live.knobs[FILTER_SENDS[j] + 1] = 1.;
            }
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            set_core(&mut p.live.knobs, 1, CORE_PIPE);
            set_core(&mut p.live.knobs, 2, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[CUT2] = 0.54;
            p.live.knobs[CUT3] = 0.50;
            p.live.knobs[RES] = 0.62;
            p.live.knobs[RES2] = 0.58;
            p.live.knobs[RES3] = 0.60;
            p.live.knobs[RATE_1] = hz(0.26);
            p.live.knobs[RATE_2] = hz(0.19);
            p.live.depth[0][BLEND_X] = 0.44;
            p.live.depth[1][BLEND_Y] = 0.44;
            p.live.depth[MOD_WHEEL][BLEND_Y] = 0.48;
            set_all_adsr(&mut p.live.knobs, [220., 1800., 0.86, 1300.], [280., 2000., 0.82, 1450.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.84, 0.46, 0.94, 0.18, 0.38]);
        }
        22 => {
            // Prism Swarm: 10-voice unison + FILTER_SPREAD + KEY_SOURCE spectral tilt!
            p.library.tables[0] = Some(tectonic_prism());
            set_osc(p, 0, Table, 0., 0.46, 0.48, 0.34);
            set_osc(p, 1, Triangle, -12., 0.54, 0.30, 0.5);
            set_voices(&mut p.live.knobs, 0, 10, 18., 0.92);
            p.live.knobs[FILTER_SPREAD[0]] = 0.48;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.24;
            p.live.depth[KEY_SOURCE][POS_A] = 0.52;
            p.live.depth[KEY_SOURCE][CUTOFF] = -0.18;
            p.live.depth[MOD_WHEEL][POS_A] = 0.38;
            set_all_adsr(&mut p.live.knobs, [160., 1600., 0.84, 1100.], [220., 1800., 0.80, 1250.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.48, 0.94, 0.16, 0.34]);
        }
        23 => {
            // Singing Saw
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Triangle, 0., 0.5, 0.50, 0.5);
            set_osc(p, 1, Sine, 12., 0.5, 0.22, 0.5);
            p.live.knobs[BODY] = 0.38;
            p.live.knobs[225] = 2. / 6.; // Metal
            p.live.knobs[227] = 0.72;
            p.live.knobs[228] = 0.68;
            p.live.knobs[BODY_FREQ_DAMP] = 0.28;
            p.live.knobs[BODY_FEEDBACK] = 0.22;
            p.live.knobs[GLIDE] = 0.28;
            p.live.knobs[RATE_1] = hz(5.9);
            p.live.depth[0][POS_A + 1] = 0.22 / 48.;
            p.live.depth[GLIDE_VELOCITY][227] = 0.32;
            p.live.depth[MOD_WHEEL][227] = 0.28;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.58;
            set_all_adsr(&mut p.live.knobs, [120., 1200., 0.86, 620.], [160., 1400., 0.80, 680.], [10., 120., 0., 60.], [10., 90., 0., 45.]);
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.46, 0.92, 0.16, 0.36]);
        }
        24 => {
            // Harmonic Microscope: Additive 32 partials + CORE_HARMONIC & CORE_CUT_WARP!
            set_osc(p, 0, Additive, 0., 0.46, 0.54, 0.5);
            p.live.knobs[additive(0)..additive(0) + 7].copy_from_slice(&[1.0, 0.50, 0.12, 0.34, 0.15, 0., 0.04]);
            set_core_pad(&mut p.live.knobs, 0, [CORE_HARMONIC, CORE_CUT_WARP, CORE_RES_WARP, CORE_BANK], 0.34, 0.22);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.62;
            p.live.knobs[RATE_1] = hz(0.32);
            p.live.depth[0][core_axes(0)[0]] = 0.48;
            p.live.depth[MOD_WHEEL][core_axes(0)[1]] = 0.58;
            set_all_adsr(&mut p.live.knobs, [140., 1600., 0.84, 980.], [180., 1800., 0.80, 1100.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            set_fx(&mut p.live.knobs, REVERB, [0.82, 0.78, 0.44, 0.94, 0.16, 0.34]);
        }
        25 => {
            // Liquid Mercury: CORE_CUT_WARP + CORE_RES_WARP 4-corner pad swept by LFO 3 & LFO 4!
            p.library.tables[0] = Some(buchla_fold());
            set_osc(p, 0, Table, 0., 0.42, 0.48, 0.36);
            set_osc(p, 1, Dsf, -12.04, 0.58, 0.34, 0.42);
            set_core_pad(&mut p.live.knobs, 0, [CORE_CUT_WARP, CORE_RES_WARP, CORE_COMB_PLUS, CORE_FORMANT], 0.42, 0.36);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.58;
            set_custom_lfo(p, 2, &[(0., 0., 0.5), (0.3, 1., -0.5), (0.7, -1., 0.5), (1., 0., 0.)], 0.24, 0, 1, 2, false);
            set_custom_lfo(p, 3, &[(0., -1., 0.4), (0.5, 1., -0.4), (1., -1., 0.)], 0.17, 0, 1, 3, false);
            p.live.depth[LFO3][core_axes(0)[0]] = 0.52;
            p.live.depth[LFO4][core_axes(0)[1]] = 0.52;
            p.live.depth[MOD_WHEEL][RES] = 0.26;
            set_all_adsr(&mut p.live.knobs, [220., 1800., 0.86, 1250.], [280., 2000., 0.82, 1400.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            set_fx(&mut p.live.knobs, PHASER, [0.16, 0.58, 0.48, 0.74, 0.48, 0.30]);
            set_fx(&mut p.live.knobs, REVERB, [0.86, 0.82, 0.46, 0.94, 0.18, 0.36]);
        }
        26 => {
            // Cyber Sitar: CORE_STRING + MATRIX_FM buzz + Body String + Pitch Wheel meend!
            set_osc(p, 0, Saw, 0., 0.46, 0.48, 0.5);
            set_osc(p, 1, Sine, 7.02, 0.54, 0.24, 0.5);
            p.live.knobs[MATRIX_FM + 1] = 0.28;
            p.live.knobs[BODY] = 0.34;
            p.live.knobs[225] = 3. / 6.;
            p.live.knobs[226] = 0.72;
            p.live.knobs[228] = 0.64;
            p.live.knobs[BODY_FREQ_DAMP] = 0.58;
            p.live.knobs[233] = 0.32; // jawari buzz dispersion!
            p.live.knobs[BODY_FEEDBACK] = 0.34; // jawari contact buzz!
            p.live.knobs[BODY_REL_DAMP] = 0.36;
            set_core(&mut p.live.knobs, 0, CORE_STRING);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.72;
            p.live.knobs[TRACK] = 0.95;
            p.live.depth[PITCH_WHEEL][MATRIX_FM + 1] = 0.44;
            p.live.depth[PITCH_WHEEL][235] = 0.48;
            set_all_adsr(&mut p.live.knobs, [2., 1650., 0., 640.], [2., 1450., 0., 580.], [2., 80., 0., 40.], [2., 60., 0., 30.]);
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.46, 0.92, 0.14, 0.28]);
        }
        27 => {
            // Brass Nebula: DSF + tectonic_prism + BodyPlace::Parallel + Chord Size!
            p.design.body_place = BodyPlace::Parallel;
            p.library.tables[1] = Some(tectonic_prism());
            set_osc(p, 0, Dsf, -12., 0.42, 0.48, 0.40);
            set_osc(p, 1, Table, 0.04, 0.58, 0.36, 0.28);
            p.live.knobs[BODY] = 0.26;
            p.live.knobs[225] = 2. / 6.;
            p.live.knobs[227] = 0.48;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.26;
            p.live.depth[CHORD_SIZE][POS_A] = 0.34;
            p.live.depth[CHORD_SPAN][POS_B] = 0.46;
            p.live.depth[MOD_WHEEL][POS_A] = 0.32;
            set_all_adsr(&mut p.live.knobs, [180., 1600., 0.86, 1150.], [260., 1800., 0.82, 1300.], [20., 160., 0., 80.], [20., 120., 0., 60.]);
            set_fx(&mut p.live.knobs, STEREOIZER, [0.48, 0.42, 0.54, 0.58, 0.76, 0.42]);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.84, 0.46, 0.94, 0.18, 0.38]);
        }
        28 => {
            // Volcanic Sub: Brown noise FMing sub-sine + Diode + Overload!
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Sine, -24., 0.5, 0.58, 0.5);
            set_osc(p, 1, Noise, -12., 0.5, 0.24, 0.5);
            p.library.noise_color[1] = NoiseColor::Brown;
            p.live.knobs[AUX] = 0.28;
            p.live.knobs[NOISE_FM] = 0.38; // Noise -> Osc A FM!
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.46;
            p.live.knobs[TONE + 2] = 0.38;
            p.live.knobs[TONE + 3] = 0.9;
            p.live.depth[MOD_WHEEL][NOISE_FM] = 0.42;
            set_all_adsr(&mut p.live.knobs, [12., 1200., 0.86, 420.], [20., 1400., 0.82, 480.], [6., 100., 0., 50.], [12., 1200., 0.78, 420.]);
        }
        _ => {
            // Fractal Chime: Formula wrap(t*3+sin(t*5)*0.5) + metallic_cluster + CORE_HARMONIC + Orbit!
            p.library.tables[0] = Some(metallic_cluster());
            set_osc(p, 0, Table, 0., 0.44, 0.48, 0.32);
            set_osc(p, 1, Additive, 12.04, 0.56, 0.32, 0.5);
            p.live.knobs[additive(1)..additive(1) + 7].copy_from_slice(&[0.56, 0.58, 0.18, 0.34, 0.12, 0.18, 0.22]);
            set_core(&mut p.live.knobs, 0, CORE_HARMONIC);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.48;
            set_formula(p, 0, 0.42, true, "wrap(t*3+sin(t*5)*0.5)", None);
            p.live.depth[11][POS_A] = 0.56;
            p.live.depth[11][CUTOFF] = 0.28;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_all_adsr(&mut p.live.knobs, [4., 1800., 0.32, 860.], [6., 1600., 0.24, 780.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, DELAY, [0.46, 0.48, 0.88, 0.40, 0.68, 0.28]);
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.44, 0.94, 0.16, 0.36]);
        }
    }

    // Shared expression
    p.live.depth[VELOCITY][CUTOFF] = (p.live.depth[VELOCITY][CUTOFF] + 0.10).min(0.45);
    p.live.depth[PRESSURE][CUTOFF] = (p.live.depth[PRESSURE][CUTOFF] + 0.18).min(0.45);
    p.live.depth[SLIDE][RES] = (p.live.depth[SLIDE][RES] + 0.20).min(0.45);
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
                sk[CUTOFF] = (sk[CUTOFF] - 0.10).max(0.10);
                sk[DRIVE_A] *= 0.35;
                sk[NOISE_FM] *= 0.35;
            }
            2 => {
                sk[CUTOFF] = (sk[CUTOFF] + 0.14).min(0.95);
                if i == 1 {
                    sk[DRIVE_A] = (sk[DRIVE_A] + 0.10).min(0.82);
                    sk[RES] = (sk[RES] + 0.04).min(0.84);
                } else {
                    sk[DRIVE_A] = (sk[DRIVE_A] + 0.28).min(0.92);
                    sk[RES] = (sk[RES] + 0.14).min(0.92);
                }
            }
            3 => {
                sk[effect(REVERB) + 5] = (sk[effect(REVERB) + 5] + 0.18).min(0.65);
                sk[effect(REVERB) + 6] = 1.;
                sk[POS_B + 1] = (sk[POS_B + 1] + 7. / 48.).min(1.);
            }
            _ => {
                for a in ADSR {
                    sk[a] = ms(3.);
                    sk[a + 1] = ms(260.);
                    sk[a + 2] = 0.;
                    sk[a + 3] = ms(90.);
                }
                if i == 20 {
                    sk[scan(0) + 2] = 0.72;
                }
            }
        }
    });
}
