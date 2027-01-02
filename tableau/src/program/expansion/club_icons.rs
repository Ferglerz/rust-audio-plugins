//! Club & Record Icons bank (30 presets): Detroit, UKG, DnB, Synthwave, Dub Techno,
//! Pop, Hip-Hop, Lo-Fi, Hyperpop, Berlin School & Rave landmarks.
use super::helpers::*;
use crate::{
    assets::{NoiseColor, Source::*},
    effects::{ChorusMode, CHORUS, COMP, DELAY, PHASER, REVERB, SHAPER, STEREOIZER},
    patch::*,
    performance::{GlideMode, Mode},
    program::{Program, ShippedPreset},
    studio::{
        CORE_CASCADE_24, CORE_CEM3320, CORE_COMB_PLUS, CORE_DIODE, CORE_FORMANT, CORE_IR3109,
        CORE_K35, CORE_OTA, CORE_SVF_12, CORE_TRANSISTOR,
    },
};

const fn club(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Club & Record Icons",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    club("Detroit Minor Stab",  &["Keys", "Seq"],          ["Stab", "Dry", "Bright", "Dub Wash", "Short"]),
    club("House Organ Bass",    &["Bass", "Keys"],         ["Organ", "Sub", "Click", "Wide", "Pluck"]),
    club("Arena OB Brass",      &["Brass", "Keys"],        ["Arena", "Soft", "Anthem", "Wide", "Stab"]),
    club("Thriller Slap Bass",  &["Bass", "Pluck"],        ["Slap", "Round", "Pop", "Metallic", "Mute"]),
    club("Talkbox Funk Lead",   &["Lead", "Expressive"],   ["Talkbox", "Close", "Wah", "Glide", "Jab"]),
    club("Warm Tape Memory",    &["Keys", "Texture"],      ["Tape", "Clean", "Dust", "Warble", "Dream"]),
    club("Neuro Reece Bass",    &["Bass", "Texture"],      ["Reece", "Sub", "Notch", "Roar", "Punch"]),
    club("Metallic FM Growl",   &["Bass", "FX"],           ["Growl", "Clean", "Talk", "Scream", "Drop"]),
    club("Future Supersaw",     &["Pad", "Keys"],          ["Supersaw", "Soft", "Pump", "Wide", "Stab"]),
    club("Trance Anthem Lead",  &["Lead"],                 ["Anthem", "Warm", "Euphoria", "Echo", "Pluck"]),
    club("Robot Formant Pulse", &["Seq", "Lead"],          ["Robot", "Soft", "Talk", "Step", "Chop"]),
    club("G-Funk Whistle",      &["Lead", "Expressive"],   ["Whistle", "Pure", "Edge", "Glide", "Pipe"]),
    club("Phonk Cowbell 808",   &["Bass", "Percussion"],   ["Phonk", "Sub", "Distort", "Bell", "Tick"]),
    club("Dub Techno Chord",    &["Keys", "Texture"],      ["Dub", "Close", "Comb", "Infinite", "Damp"]),
    club("Outrun Octave Bass",  &["Bass", "Seq"],          ["Outrun", "Dry", "Drive", "Chorus", "Tight"]),
    club("Berlin School Pulse", &["Seq", "Keys"],          ["Berlin", "Warm", "Step", "Echo", "Gate"]),
    club("Italo Disco Bass",    &["Bass", "Seq"],          ["Italo", "Round", "Bite", "Octave", "Snap"]),
    club("Jungle 808 Sub",      &["Bass"],                 ["808", "Pure", "Overdrive", "Boom", "Kick"]),
    club("UK Bassline Wobble",  &["Bass", "Seq"],          ["Wobble", "Sub", "Growl", "Double", "Stab"]),
    club("Hyperpop Chime Pluck",&["Pluck", "Bell"],        ["Hyper", "Soft", "Crystal", "Wide", "Drop"]),
    club("Lo-Fi Dusty Rhodes",  &["Keys", "Texture"],      ["Lo-Fi", "Clean", "Crackle", "Warble", "Room"]),
    club("Vaporwave Mall Keys", &["Keys", "Pad"],          ["Mall", "Dry", "Chorus", "Drift", "Slow"]),
    club("Chiptune Duty Arp",   &["Seq", "Lead"],          ["Chip", "50%", "12%", "Fast Arp", "Blip"]),
    club("Psytrance FM Zap",    &["FX", "Seq"],            ["Zap", "Soft", "Acid", "Echo", "Laser"]),
    club("Minimal Wood Blip",   &["Pluck", "Percussion"],  ["Blip", "Dry", "Comb", "Echo", "Click"]),
    club("Shoegaze Wash Pad",   &["Pad", "Texture"],       ["Wash", "Clean", "Fuzz", "Reverse", "Float"]),
    club("Deep House Chord",    &["Keys", "Pad"],          ["House", "Mute", "Warm", "Echo", "Stab"]),
    club("French House Filter", &["Keys", "Seq"],          ["French", "Dry", "Phase", "Pump", "Chop"]),
    club("Ambient IDM Mallet",  &["Pluck", "Bell"],        ["Mallet", "Felt", "Glass", "Drift", "Tap"]),
    club("Rave Hoover Bass",    &["Bass", "Lead"],         ["Hoover", "Calm", "Swoop", "Wide", "Stab"]),
];

#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    1.91, 0.759, 1.06, 2.45, 2.41, 0.595, 0.674, 2.99, 2.73, 1.2,
    0.868, 0.567, 0.322, 2.76, 0.977, 2.25, 0.714, 0.594, 1.25, 1.42,
    1.15, 1.74, 0.423, 4.11, 0.839, 0.845, 1.99, 3.17, 1.32, 0.626,
];

pub(super) fn build(p: &mut Program, i: usize) {

    match i {
        0 => {
            // Detroit Minor Stab (0, +3, +7 minor triad!)
            set_osc(p, 0, Saw, 0., 0.42, 0.44, 0.5);
            set_osc(p, 1, Saw, 3.04, 0.58, 0.36, 0.5);
            set_osc(p, 2, Pulse, 7.03, 0.50, 0.34, 0.34);
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.42;
            p.live.knobs[DRIVE_A] = 0.18;
            set_all_adsr(&mut p.live.knobs, [2., 340., 0.04, 140.], [2., 320., 0.04, 130.], [2., 280., 0.02, 110.], [2., 80., 0., 40.]);
            set_curve_env(p, ENV5, &[(0., 0., 0.), (0.02, 1., -0.78), (0.38, 0.06, 0.), (1., 0., 0.)], 0.32, 0, 2, 2, 1, false);
            p.live.depth[ENV5][CUTOFF] = 0.46;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, DELAY, [0.47, 0.56, 0.86, 0.38, 0.54, 0.34]);
            set_fx(&mut p.live.knobs, REVERB, [0.74, 0.68, 0.52, 0.90, 0.14, 0.26]);
        }
        1 => {
            // House Organ Bass (UKG / M1 hollow organ bass)
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Additive, -12., 0.5, 0.54, 0.5);
            p.live.knobs[additive(0)..additive(0) + 7].copy_from_slice(&[0.24, 0.50, 0.78, 0.38, 0., 0.42, 0.]);
            set_osc(p, 1, Sine, -12., 0.5, 0.36, 0.5);
            set_osc(p, 2, Sine, 7.0, 0.5, 0.24, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.18;
            set_all_adsr(&mut p.live.knobs, [2., 310., 0.16, 75.], [2., 340., 0.22, 80.], [2., 130., 0., 45.], [2., 50., 0., 30.]);
            p.live.depth[VELOCITY][CUTOFF] = 0.18;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, CHORUS, [0.34, 0.28, 0.42, 0.72, 0.08, 0.16]);
        }
        2 => {
            // Arena OB Brass
            set_osc(p, 0, Saw, 0., 0.34, 0.46, 0.5);
            set_osc(p, 1, Saw, 0.09, 0.66, 0.42, 0.5);
            set_voices(&mut p.live.knobs, 0, 3, 10., 0.74);
            set_core(&mut p.live.knobs, 0, CORE_CEM3320);
            p.live.knobs[CUTOFF] = 0.36;
            p.live.knobs[RES] = 0.20;
            p.live.knobs[FILTER_SPREAD[0]] = 0.26;
            set_all_adsr(&mut p.live.knobs, [8., 680., 0.84, 340.], [10., 700., 0.82, 340.], [4., 120., 0., 50.], [4., 80., 0., 40.]);
            set_curve_env(p, ENV5, &[(0., 0., 0.), (0.06, 1., -0.55), (0.55, 0.38, 0.), (1., 0., 0.)], 0.65, 0, 0, 2, 1, false);
            p.live.depth[ENV5][CUTOFF] = 0.42;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, CHORUS, [0.22, 0.36, 0.45, 0.88, 0.08, 0.26]);
            set_fx(&mut p.live.knobs, REVERB, [0.64, 0.58, 0.50, 0.90, 0.14, 0.24]);
        }
        3 => {
            // Thriller Slap Bass
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Saw, -12., 0.5, 0.52, 0.5);
            set_osc(p, 1, Sine, 0., 0.5, 0.0, 0.5); // fixed FM mod
            set_osc(p, 2, Pulse, -12., 0.5, 0.24, 0.22);
            p.live.knobs[MATRIX_FM + 1] = 0.12;
            set_core(&mut p.live.knobs, 0, CORE_TRANSISTOR);
            p.live.knobs[CUTOFF] = 0.24;
            p.live.knobs[RES] = 0.32;
            p.live.knobs[DRIVE_A] = 0.28;
            set_all_adsr(&mut p.live.knobs, [2., 460., 0.00, 90.], [2., 180., 0., 55.], [2., 280., 0.00, 70.], [2., 60., 0., 30.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.02, 1., -0.85), (0.3, 0.06, 0.), (1., 0., 0.)], 0.22, 0, 2, 2, 1, false);
            p.live.depth[ENV6][CUTOFF] = 0.48;
            p.live.depth[ENV6][MATRIX_FM + 1] = 0.46;
            p.live.depth[VELOCITY][MATRIX_FM + 1] = 0.26;
        }
        4 => {
            // Talkbox Funk Lead
            p.setup.mode = Mode::Legato;
            p.setup.glide_mode = GlideMode::Rate;
            set_osc(p, 0, Saw, 0., 0.5, 0.50, 0.5);
            set_osc(p, 1, Dsf, 0.04, 0.5, 0.32, 0.58);
            p.live.knobs[GLIDE] = 0.18;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.64;
            p.live.knobs[MODE] = 0.26;
            p.live.knobs[DRIVE_A] = 0.28;
            set_all_adsr(&mut p.live.knobs, [6., 540., 0.82, 160.], [6., 520., 0.78, 160.], [4., 120., 0., 50.], [4., 80., 0., 40.]);
            p.live.depth[GLIDE_VELOCITY][MODE] = 0.52;
            p.live.depth[PITCH_WHEEL][MODE] = 0.44;
            p.live.depth[MOD_WHEEL][MODE] = 0.48;
            p.live.depth[PRESSURE][RES] = 0.24;
            set_fx(&mut p.live.knobs, COMP, [0.38, 0.58, 0.16, 0.38, 0.22, 0.85]);
        }
        5 => {
            // Warm Tape Memory (Boards of Canada)
            p.library.tables[0] = Some(epiano_tine());
            set_osc(p, 0, Table, 0., 0.44, 0.46, 0.34);
            set_osc(p, 1, Triangle, 0.07, 0.56, 0.34, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.10, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.22;
            p.live.knobs[RANDOM + 1] = hz(0.75);
            p.live.depth[8][POS_A + 1] = 0.24 / 48.;
            p.live.depth[8][POS_B + 1] = -0.19 / 48.;
            p.live.depth[8][CUTOFF] = 0.09;
            p.live.knobs[VARIATION[0][0]] = 0.22;
            set_all_adsr(&mut p.live.knobs, [36., 1800., 0.62, 820.], [48., 1900., 0.58, 900.], [20., 1200., 0.42, 460.], [10., 120., 0., 60.]);
            p.live.depth[MOD_WHEEL][POS_C + 4] = 0.24;
            p.live.depth[MOD_WHEEL][CUTOFF] = -0.18;
            set_fx(&mut p.live.knobs, SHAPER, [0.22, 0.52, 0.12, 0.18, 0.52, 0.38]); // subtle bit-dust
            set_fx(&mut p.live.knobs, CHORUS, [0.22, 0.44, 0.52, 0.88, 0.12, 0.32]);
            set_fx(&mut p.live.knobs, REVERB, [0.74, 0.72, 0.62, 0.90, 0.14, 0.32]);
        }
        6 => {
            // Neuro Reece Bass (split-band: F1 clean sub LP + F2 moving LP+HP notch!)
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, -12., 0.46, 0.48, 0.5);
            set_osc(p, 1, Saw, -12.16, 0.54, 0.44, 0.5);
            set_osc(p, 2, Sine, -24., 0.5, 0.34, 0.5);
            set_voices(&mut p.live.knobs, 0, 3, 18., 0.62);
            p.live.knobs[GLIDE] = 0.18;
            // Send sub (C) to F1 clean LP; send detuned saws (A,B) to F2 notch bridge -> F1!
            p.live.knobs[SEND] = 0.;
            p.live.knobs[SEND + 1] = 0.;
            p.live.knobs[SEND + 2] = 1.;
            p.live.knobs[FILTER_SENDS[1]] = 1.;
            p.live.knobs[FILTER_SENDS[1] + 1] = 1.;
            set_core(&mut p.live.knobs, 0, CORE_CASCADE_24);
            set_core(&mut p.live.knobs, 1, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.18;
            p.live.knobs[CUT2] = 0.44;
            p.live.knobs[RES2] = 0.72;
            p.live.knobs[MODE2] = 0.50;
            p.live.knobs[FILTER_MODE_Y[1]] = 0.92; // Deep Neuro Notch bridge!
            p.live.knobs[TONE + 7 + 2] = 0.44;
            p.live.knobs[TONE + 7 + 3] = 0.9; // Overload on mid band
            set_all_adsr(&mut p.live.knobs, [8., 900., 0.88, 220.], [8., 900., 0.88, 220.], [6., 900., 0.92, 220.], [4., 100., 0., 50.]);
            p.live.knobs[RATE_1] = hz(0.55);
            p.live.depth[0][CUT2] = 0.28;
            p.live.depth[GLIDE_VELOCITY][CUT2] = 0.32;
            p.live.depth[PRESSURE][CUT2] = 0.26;
            p.live.depth[SLIDE][RES2] = 0.22;
            p.live.depth[MOD_WHEEL][CUT2] = 0.34;
            set_fx(&mut p.live.knobs, PHASER, [0.24, 0.62, 0.46, 0.72, 0.58, 0.34]);
        }
        7 => {
            // Metallic FM Growl (audio-rate + formant)
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Table, -12., 0.5, 0.52, 0.38);
            set_osc(p, 1, Saw, 7., 0.5, 0.0, 0.5); // FM modulator
            set_osc(p, 2, Sine, -24., 0.5, 0.36, 0.5);
            p.live.knobs[MATRIX_FM + 1] = 0.42;
            p.live.knobs[AUDIO] = audio_rate_for(128.);
            p.live.depth[0][MATRIX_FM + 1] = 0.24;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.68;
            p.live.knobs[MODE] = 0.18;
            p.live.knobs[DRIVE_A] = 0.48;
            p.live.knobs[DRIVE_A + 1] = 0.72;
            set_all_adsr(&mut p.live.knobs, [4., 680., 0.82, 140.], [4., 420., 0.5, 110.], [4., 720., 0.88, 160.], [4., 80., 0., 40.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.08, 1., -0.6), (0.45, 0.25, 0.4), (0.8, 0.75, -0.5), (1., 0., 0.)], 0.75, 4, 1, 3, 1, false);
            p.live.depth[ENV6][MODE] = 0.62;
            p.live.depth[ENV6][MATRIX_FM + 1] = 0.34;
            p.live.depth[MOD_WHEEL][MODE] = 0.46;
            set_fx(&mut p.live.knobs, COMP, [0.28, 0.72, 0.12, 0.38, 0.32, 0.92]);
        }
        8 => {
            // Future Supersaw (12-voice unison + Chord Size + Gain Reduction pump!)
            set_osc(p, 0, Saw, 0., 0.44, 0.48, 0.5);
            set_osc(p, 1, Saw, 12.03, 0.56, 0.30, 0.5);
            set_osc(p, 2, Triangle, -12., 0.5, 0.26, 0.5);
            set_voices(&mut p.live.knobs, 0, 12, 22., 0.94);
            set_voices(&mut p.live.knobs, 1, 4, 16., 0.86);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.18;
            set_all_adsr(&mut p.live.knobs, [12., 920., 0.86, 460.], [18., 960., 0.82, 520.], [8., 900., 0.88, 420.], [4., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, COMP, [0.30, 0.68, 0.14, 0.48, 0.28, 0.92]);
            p.live.depth[CHORD_SIZE][CUTOFF] = 0.24;
            p.live.depth[CHORD_SPAN][stack(0) + 1] = 0.22;
            p.live.depth[GAIN_REDUCTION][CUTOFF] = -0.22;
            p.live.depth[GAIN_REDUCTION][effect(REVERB) + 5] = -0.24;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, STEREOIZER, [0.38, 0.44, 0.52, 0.56, 0.78, 0.38]);
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.70, 0.48, 0.94, 0.14, 0.30]);
        }
        9 => {
            // Trance Anthem Lead
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, 0., 0.45, 0.50, 0.5);
            set_osc(p, 1, Saw, 12.04, 0.55, 0.30, 0.5);
            set_voices(&mut p.live.knobs, 0, 8, 24., 0.90);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.64;
            p.live.knobs[RES] = 0.24;
            p.live.knobs[GLIDE] = 0.14;
            set_all_adsr(&mut p.live.knobs, [3., 620., 0.76, 280.], [3., 600., 0.72, 280.], [2., 120., 0., 60.], [2., 80., 0., 40.]);
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.26;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, STEREOIZER, [0.42, 0.46, 0.48, 0.54, 0.80, 0.34]);
            set_fx(&mut p.live.knobs, DELAY, [0.46, 0.44, 0.86, 0.42, 0.70, 0.28]);
            set_fx(&mut p.live.knobs, REVERB, [0.78, 0.74, 0.44, 0.94, 0.16, 0.34]);
        }
        10 => {
            // Robot Formant Pulse (Kraftwerk / Electro)
            set_osc(p, 0, Pulse, 0., 0.48, 0.50, 0.28);
            set_osc(p, 1, Saw, -12., 0.52, 0.32, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.66;
            p.live.knobs[MODE] = 0.32;
            set_all_adsr(&mut p.live.knobs, [3., 480., 0.82, 120.], [3., 480., 0.80, 120.], [2., 100., 0., 40.], [2., 80., 0., 40.]);
            p.design.lfos[0].division = 3; // 1/8
            p.live.knobs[RATE_1 + 1] = 1.0; // pulse gate
            p.live.depth[0][MODE] = 0.42;
            p.live.depth[0][POS_A + 4] = 0.28;
            p.live.depth[PRESSURE][MODE] = 0.38;
            p.live.depth[MOD_WHEEL][MODE] = 0.42;
            set_fx(&mut p.live.knobs, DELAY, [0.41, 0.38, 0.80, 0.40, 0.68, 0.22]);
        }
        11 => {
            // G-Funk Whistle
            p.setup.mode = Mode::Legato;
            p.setup.glide_mode = GlideMode::Rate;
            set_osc(p, 0, Sine, 12., 0.5, 0.54, 0.5);
            set_osc(p, 1, Triangle, 12.02, 0.5, 0.28, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.62;
            p.live.knobs[RES] = 0.18;
            p.live.knobs[GLIDE] = 0.24;
            set_all_adsr(&mut p.live.knobs, [16., 640., 0.88, 220.], [20., 640., 0.84, 220.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            p.live.knobs[RATE_1] = hz(5.8);
            p.live.depth[0][POS_A + 1] = 0.16 / 48.;
            set_via(p, 0, POS_A + 1, MOD_WHEEL);
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.24;
            p.live.depth[GLIDE_VELOCITY][POS_B + 4] = 0.22;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.16;
            set_fx(&mut p.live.knobs, DELAY, [0.46, 0.28, 0.72, 0.36, 0.64, 0.16]);
            set_fx(&mut p.live.knobs, REVERB, [0.58, 0.52, 0.54, 0.88, 0.12, 0.20]);
        }
        12 => {
            // Phonk Cowbell 808
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Pulse, 0., 0.48, 0.42, 0.50);
            set_osc(p, 1, Pulse, 6.72, 0.52, 0.38, 0.50); // classic 808 cowbell tritone-fifth ratio!
            set_osc(p, 2, Sine, -24., 0.5, 0.46, 0.5);
            p.live.knobs[SEND + 2] = 0.;
            p.live.knobs[FILTER_SENDS[1] + 2] = 1.;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.56;
            p.live.knobs[MODE] = 0.5;
            p.live.knobs[RES] = 0.44;
            p.live.knobs[CUT2] = 0.28;
            p.live.knobs[MIX] = 0.44;
            set_all_adsr(&mut p.live.knobs, [2., 340., 0., 95.], [2., 320., 0., 90.], [2., 580., 0., 160.], [2., 60., 0., 30.]);
            p.live.depth[VELOCITY][MIX] = 0.26;
            p.live.depth[MOD_WHEEL][MIX] = 0.34;
        }
        13 => {
            // Dub Techno Chord (Basic Channel)
            set_osc(p, 0, Saw, 0., 0.40, 0.40, 0.5);
            set_osc(p, 1, Pulse, 3.04, 0.60, 0.34, 0.32);
            set_osc(p, 2, Triangle, 7.02, 0.5, 0.32, 0.5);
            set_core_pad(&mut p.live.knobs, 0, [CORE_IR3109, CORE_COMB_PLUS, CORE_OTA, CORE_SVF_12], 0.28, 0.12);
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.52;
            set_all_adsr(&mut p.live.knobs, [3., 280., 0.02, 180.], [3., 260., 0.02, 160.], [3., 240., 0.02, 150.], [2., 70., 0., 40.]);
            set_curve_env(p, ENV5, &[(0., 0., 0.), (0.03, 1., -0.78), (0.35, 0.05, 0.), (1., 0., 0.)], 0.26, 0, 2, 2, 1, false);
            p.live.depth[ENV5][CUTOFF] = 0.42;
            set_fx(&mut p.live.knobs, DELAY, [0.54, 0.72, 0.88, 0.42, 0.48, 0.46]);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.84, 0.56, 0.94, 0.16, 0.38]);
            set_fx(&mut p.live.knobs, COMP, [0.36, 0.62, 0.16, 0.46, 0.24, 0.85]);
            p.live.depth[GAIN_REDUCTION][effect(DELAY) + 1] = -0.22;
            p.live.depth[MOD_WHEEL][effect(DELAY) + 1] = 0.20;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
        }
        14 => {
            // Outrun Octave Bass
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Saw, -12., 0.48, 0.52, 0.5);
            set_osc(p, 1, Saw, 0.05, 0.52, 0.34, 0.5);
            p.live.knobs[LOWER[0][0]] = 0.36;
            p.live.knobs[LOWER[0][1]] = 1.0;
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.26;
            p.live.knobs[RES] = 0.32;
            set_all_adsr(&mut p.live.knobs, [2., 380., 0.28, 90.], [2., 340., 0.22, 85.], [2., 100., 0., 40.], [2., 60., 0., 30.]);
            set_curve_env(p, ENV5, &[(0., 0., 0.), (0.02, 1., -0.75), (0.38, 0.12, 0.), (1., 0., 0.)], 0.32, 0, 2, 2, 1, false);
            p.live.depth[ENV5][CUTOFF] = 0.44;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            p.design.chorus_mode = ChorusMode::AnalogI;
            set_fx(&mut p.live.knobs, CHORUS, [0.5, 0.48, 0.75, 0.85, 0., 0.30]);
        }
        15 => {
            // Berlin School Pulse (Tangerine Dream formula step sequence)
            set_osc(p, 0, Saw, -12., 0.44, 0.46, 0.5);
            set_osc(p, 1, Pulse, 0.03, 0.56, 0.34, 0.36);
            set_core(&mut p.live.knobs, 0, CORE_TRANSISTOR);
            p.live.knobs[CUTOFF] = 0.26;
            p.live.knobs[RES] = 0.48;
            set_all_adsr(&mut p.live.knobs, [4., 520., 0.78, 220.], [4., 500., 0.74, 220.], [4., 100., 0., 50.], [4., 80., 0., 40.]);
            set_generator_curve(
                p,
                0,
                4, // Steps mode!
                0.55,
                true,
                [1.0, 0.2, 0.7, 0.1, 0.9, 0.35, 0.6, 0.15, 0.85, 0.25, 0.55, 0.1, 0.95, 0.4, 0.75, 0.2, 1.0],
            );
            p.live.depth[11][CUTOFF] = 0.42;
            p.live.depth[11][POS_B] = 0.32;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, DELAY, [0.46, 0.46, 0.82, 0.38, 0.62, 0.30]);
            set_fx(&mut p.live.knobs, REVERB, [0.72, 0.68, 0.50, 0.90, 0.14, 0.26]);
        }
        16 => {
            // Italo Disco Bass
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Saw, -12., 0.5, 0.50, 0.5);
            set_osc(p, 1, Pulse, 0., 0.5, 0.34, 0.44);
            set_core(&mut p.live.knobs, 0, CORE_CASCADE_24);
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.38;
            set_all_adsr(&mut p.live.knobs, [2., 340., 0.22, 85.], [2., 320., 0.18, 85.], [2., 90., 0., 40.], [2., 60., 0., 30.]);
            p.design.lfos[0].division = 3; // 1/8 octave hop
            p.live.knobs[RATE_1 + 1] = 1.0;
            p.live.depth[0][POS_B + 1] = 0.25; // jumps octave every 8th!
            p.live.depth[0][CUTOFF] = 0.16;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
        }
        17 => {
            // Jungle 808 Sub
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Sine, -24., 0.5, 0.64, 0.5);
            set_osc(p, 1, Triangle, -12., 0.5, 0.22, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_TRANSISTOR);
            p.live.knobs[CUTOFF] = 0.32;
            p.live.knobs[RES] = 0.16;
            p.live.knobs[DRIVE_A] = 0.38;
            p.live.knobs[TONE + 2] = 0.28;
            p.live.knobs[TONE + 3] = 0.9;
            set_all_adsr(&mut p.live.knobs, [2., 1450., 0.48, 280.], [2., 480., 0.12, 140.], [2., 80., 0., 40.], [2., 50., 0., 30.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.02, 1., -0.9), (0.28, 0., 0.), (1., 0., 0.)], 0.12, 0, 2, 2, 1, false);
            p.live.depth[ENV6][POS_A + 1] = 0.38;
            p.live.depth[MOD_WHEEL][DRIVE_A] = 0.34;
        }
        18 => {
            // UK Bassline Wobble
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, -12., 0.48, 0.50, 0.5);
            set_osc(p, 1, Pulse, -12.04, 0.52, 0.34, 0.32);
            set_osc(p, 2, Sine, -24., 0.5, 0.32, 0.5);
            p.live.knobs[MATRIX_FM + 1] = 0.24;
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.26;
            p.live.knobs[RES] = 0.58;
            p.live.knobs[DRIVE_A] = 0.34;
            p.live.knobs[GLIDE] = 0.14;
            set_all_adsr(&mut p.live.knobs, [4., 620., 0.84, 140.], [4., 620., 0.82, 140.], [4., 680., 0.88, 160.], [2., 80., 0., 40.]);
            p.live.knobs[RATE_1] = hz(3.8);
            p.live.depth[0][CUTOFF] = 0.34;
            p.live.depth[0][MATRIX_FM + 1] = 0.20;
            p.live.depth[MOD_WHEEL][RATE_1] = 0.28; // speed up wobble with mod wheel!
        }
        19 => {
            // Hyperpop Chime Pluck
            p.library.tables[0] = Some(ppg_glass());
            set_osc(p, 0, Table, 12., 0.44, 0.48, 0.62);
            set_osc(p, 1, Additive, 12.04, 0.56, 0.36, 0.5);
            p.live.knobs[additive(1)..additive(1) + 7].copy_from_slice(&[0.64, 0.54, 0.12, 0.28, 0.1, 0.36, 0.12]);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.72;
            p.live.knobs[RES] = 0.24;
            set_all_adsr(&mut p.live.knobs, [2., 540., 0., 220.], [2., 480., 0., 200.], [2., 80., 0., 40.], [2., 60., 0., 30.]);
            p.live.depth[VELOCITY][POS_A] = 0.28;
            set_fx(&mut p.live.knobs, CHORUS, [0.42, 0.44, 0.42, 0.92, 0.12, 0.34]);
            set_fx(&mut p.live.knobs, DELAY, [0.39, 0.38, 0.86, 0.42, 0.74, 0.24]);
        }
        20 => {
            // Lo-Fi Dusty Rhodes
            p.library.tables[0] = Some(epiano_tine());
            set_osc(p, 0, Table, 0., 0.46, 0.52, 0.22);
            set_osc(p, 1, Sine, 0.04, 0.54, 0.22, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.08, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.40;
            p.live.knobs[RES] = 0.14;
            p.live.knobs[RANDOM + 1] = hz(0.9);
            p.live.depth[8][POS_A + 1] = 0.16 / 48.;
            set_all_adsr(&mut p.live.knobs, [6., 2400., 0.14, 480.], [8., 2200., 0.12, 460.], [12., 1800., 0.65, 380.], [4., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, COMP, [0.38, 0.56, 0.20, 0.46, 0.22, 0.82]);
            p.live.depth[MOD_WHEEL][POS_C + 4] = 0.24;
            set_fx(&mut p.live.knobs, REVERB, [0.58, 0.54, 0.62, 0.86, 0.12, 0.24]);
        }
        21 => {
            // Vaporwave Mall Keys
            p.library.tables[0] = Some(ppg_glass());
            set_osc(p, 0, Table, 0., 0.42, 0.46, 0.28);
            set_osc(p, 1, Dsf, 12.06, 0.58, 0.28, 0.32);
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.18;
            p.live.knobs[RANDOM + 1] = hz(0.55);
            p.live.depth[8][POS_A + 1] = 0.22 / 48.;
            p.live.depth[8][POS_B + 1] = 0.22 / 48.;
            set_all_adsr(&mut p.live.knobs, [18., 2200., 0.46, 1150.], [28., 2400., 0.42, 1250.], [6., 120., 0., 60.], [6., 80., 0., 40.]);
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            p.design.chorus_mode = ChorusMode::AnalogII;
            set_fx(&mut p.live.knobs, CHORUS, [0.55, 0.62, 0.72, 0.96, 0.12, 0.58]);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.84, 0.58, 0.94, 0.18, 0.42]);
        }
        22 => {
            // Chiptune Duty Arp (NES 4-step quantized PWM!)
            set_osc(p, 0, Pulse, 0., 0.5, 0.50, 0.125);
            set_osc(p, 1, Triangle, -12., 0.5, 0.32, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.84;
            p.live.knobs[RES] = 0.10;
            set_all_adsr(&mut p.live.knobs, [2., 480., 0.72, 65.], [2., 480., 0.76, 65.], [2., 60., 0., 30.], [2., 50., 0., 25.]);
            p.design.lfos[0].division = 2; // 1/16
            p.live.depth[0][POS_A] = 0.375;
            set_timing(p, 0, POS_A, 0, 0, 3); // 4 discrete NES duty steps!
            p.live.depth[SLIDE][POS_A] = 0.36;
            p.live.depth[SLIDE][CUTOFF] = -0.26;
            p.live.depth[MOD_WHEEL][POS_A] = 0.36;
        }
        23 => {
            // Psytrance FM Zap
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Saw, -12., 0.5, 0.50, 0.5);
            set_osc(p, 1, Sine, 19., 0.5, 0.0, 0.5);
            p.live.knobs[MATRIX_FM + 1] = 0.36;
            set_core(&mut p.live.knobs, 0, CORE_K35);
            p.live.knobs[CUTOFF] = 0.34;
            p.live.knobs[RES] = 0.74;
            set_all_adsr(&mut p.live.knobs, [2., 260., 0.06, 85.], [2., 180., 0., 55.], [2., 80., 0., 40.], [2., 60., 0., 30.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.02, 1., -0.88), (0.35, 0.04, 0.), (1., 0., 0.)], 0.18, 0, 2, 2, 1, false);
            p.live.depth[ENV6][POS_A + 1] = 0.44;
            p.live.depth[ENV6][MATRIX_FM + 1] = 0.42;
            p.live.depth[ENV6][CUTOFF] = 0.38;
            p.live.depth[MOD_WHEEL][MATRIX_FM + 1] = 0.34;
            set_fx(&mut p.live.knobs, DELAY, [0.36, 0.46, 0.86, 0.44, 0.74, 0.28]);
        }
        24 => {
            // Minimal Wood Blip
            set_osc(p, 0, Sine, 0., 0.5, 0.52, 0.5);
            set_osc(p, 1, Triangle, 19., 0.5, 0.22, 0.5);
            p.live.knobs[BODY] = 0.32;
            p.live.knobs[225] = 0. / 6.;
            p.live.knobs[226] = 0.72;
            p.live.knobs[228] = 0.24;
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            p.live.knobs[CUTOFF] = 0.56;
            p.live.knobs[RES] = 0.62;
            set_all_adsr(&mut p.live.knobs, [2., 165., 0., 68.], [2., 110., 0., 50.], [2., 60., 0., 30.], [2., 50., 0., 25.]);
            set_fx(&mut p.live.knobs, DELAY, [0.43, 0.42, 0.86, 0.44, 0.66, 0.26]);
        }
        25 => {
            // Shoegaze Wash Pad
            set_osc(p, 0, Saw, 0., 0.38, 0.44, 0.5);
            set_osc(p, 1, Sample, 0., 0.62, 0.38, 0.5);
            p.library.clips[1] = Some(strike_clip());
            p.live.knobs[grain(1)] = 1.0;
            p.live.knobs[grain(1) + 2] = 0.42;
            p.live.knobs[grain(1) + 3] = 0.68;
            p.live.knobs[grain(1) + 7] = 0.85; // Reverse grains!
            p.live.knobs[grain(1) + 9] = 0.88;
            set_voices(&mut p.live.knobs, 0, 5, 16., 0.86);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.22;
            p.live.knobs[DRIVE_A] = 0.36;
            set_all_adsr(&mut p.live.knobs, [380., 2000., 0.86, 1850.], [520., 2200., 0.82, 2100.], [40., 400., 0., 200.], [20., 160., 0., 80.]);
            p.live.depth[MOD_WHEEL][DRIVE_A] = 0.34;
            set_fx(&mut p.live.knobs, SHAPER, [0.34, 0.52, 0.18, 0., 0.48, 0.36]);
            set_fx(&mut p.live.knobs, REVERB, [0.92, 0.90, 0.48, 0.96, 0.20, 0.48]);
        }
        26 => {
            // Deep House Chord
            p.library.tables[0] = Some(drawbar_b3());
            set_osc(p, 0, Table, 0., 0.42, 0.44, 0.18);
            set_osc(p, 1, Saw, 3.03, 0.58, 0.34, 0.5);
            set_osc(p, 2, Triangle, 7.02, 0.5, 0.28, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            p.live.knobs[CUTOFF] = 0.32;
            p.live.knobs[RES] = 0.26;
            set_all_adsr(&mut p.live.knobs, [6., 520., 0.32, 240.], [8., 500., 0.28, 220.], [8., 460., 0.24, 210.], [4., 90., 0., 40.]);
            set_curve_env(p, ENV5, &[(0., 0., 0.), (0.04, 1., -0.7), (0.45, 0.14, 0.), (1., 0., 0.)], 0.44, 0, 0, 2, 1, false);
            p.live.depth[ENV5][CUTOFF] = 0.34;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            p.design.chorus_mode = ChorusMode::AnalogI;
            set_fx(&mut p.live.knobs, CHORUS, [0.48, 0.52, 0.75, 0.90, 0., 0.36]);
            set_fx(&mut p.live.knobs, DELAY, [0.48, 0.42, 0.84, 0.38, 0.58, 0.24]);
            set_fx(&mut p.live.knobs, REVERB, [0.68, 0.64, 0.54, 0.90, 0.14, 0.26]);
        }
        27 => {
            // French House Filter (Phaser + IR3109 + GR Pump!)
            set_osc(p, 0, Saw, 0., 0.42, 0.46, 0.5);
            set_osc(p, 1, Pulse, 7.03, 0.58, 0.34, 0.38);
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.34;
            p.live.knobs[RES] = 0.54;
            set_all_adsr(&mut p.live.knobs, [4., 540., 0.72, 180.], [4., 520., 0.68, 180.], [4., 100., 0., 40.], [4., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, PHASER, [0.34, 0.74, 0.48, 0.76, 0.56, 0.52]);
            set_fx(&mut p.live.knobs, COMP, [0.28, 0.72, 0.12, 0.48, 0.76, 0.92]);
            p.live.depth[GAIN_REDUCTION][CUTOFF] = -0.24;
            p.live.depth[GAIN_REDUCTION][effect(PHASER) + 2] = 0.26;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.34;
        }
        28 => {
            // Ambient IDM Mallet
            set_osc(p, 0, Sine, 0., 0.46, 0.50, 0.5);
            set_osc(p, 1, Dsf, 12.04, 0.54, 0.28, 0.24);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.20;
            p.live.knobs[RANDOM + 1] = hz(0.8);
            p.live.depth[8][POS_A + 1] = 0.12 / 48.;
            set_all_adsr(&mut p.live.knobs, [2., 760., 0., 340.], [2., 480., 0., 220.], [2., 80., 0., 40.], [2., 60., 0., 30.]);
            set_fx(&mut p.live.knobs, DELAY, [0.50, 0.48, 0.88, 0.40, 0.62, 0.30]);
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.54, 0.92, 0.16, 0.32]);
        }
        _ => {
            // Rave Hoover Bass (Alpha-Juno PWM pitch swoop!)
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Pulse, -12., 0.44, 0.50, 0.34);
            set_osc(p, 1, Saw, -12.08, 0.56, 0.38, 0.5);
            set_voices(&mut p.live.knobs, 0, 5, 22., 0.82);
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.28;
            p.live.knobs[GLIDE] = 0.16;
            set_all_adsr(&mut p.live.knobs, [6., 780., 0.86, 220.], [6., 780., 0.84, 220.], [4., 120., 0., 50.], [4., 80., 0., 40.]);
            // Classic Hoover pitch dip -> upward swoop via ENV6!
            set_curve_env(p, ENV6, &[(0., 0.65, 0.), (0.14, 0.05, 0.45), (0.58, 0.88, -0.3), (0.85, 0.72, 0.), (1., 0., 0.)], 0.82, 0, 0, 3, 1, false);
            p.live.depth[ENV6][POS_A + 1] = 0.18;
            p.live.depth[ENV6][POS_B + 1] = 0.18;
            p.live.knobs[RATE_1] = hz(4.6);
            p.live.depth[0][POS_A] = 0.34;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            p.design.chorus_mode = ChorusMode::AnalogDual;
            set_fx(&mut p.live.knobs, CHORUS, [0.55, 0.65, 0.75, 0.94, 0., 0.52]); // Analog Dual thick hoover chorus!
        }
    }

    // Shared expressive routes across Club bank
    p.live.depth[VELOCITY][CUTOFF] = (p.live.depth[VELOCITY][CUTOFF] + 0.12).min(0.45);
    p.live.depth[PRESSURE][CUTOFF] = (p.live.depth[PRESSURE][CUTOFF] + 0.18).min(0.45);
    p.live.depth[SLIDE][RES] = (p.live.depth[SLIDE][RES] + 0.20).min(0.45);
    p.live.depth[SLIDE][DRIVE_A] = (p.live.depth[SLIDE][DRIVE_A] + 0.26).min(0.55);
    if i == 1 {
        p.live.depth[SLIDE][CUTOFF] = 0.18;
        p.live.depth[SLIDE][POS_C + 4] = 0.44;
    }
    p.live.depth[9][CUTOFF] = 0.24;
    p.live.depth[10][RES] = 0.22;
    if p.design.generators[0].mode == 0 {
        p.live.depth[11][DRIVE_A] = 0.28;
    }
    p.live.depth[12][RELEASE] = 0.20;

    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        match slot {
            1 => {
                sk[CUTOFF] = (sk[CUTOFF] - 0.15).max(0.08);
                sk[POS_C + 4] *= 0.25;
                sk[DRIVE_A] *= 0.35;
                if sk[MIX] > 0.51 {
                    sk[MIX] *= 0.4;
                }
            }
            2 => {
                if i == 7 {
                    sk[MODE] = (sk[MODE] + 0.36).min(0.95);
                    sk[CUTOFF] = (sk[CUTOFF] + 0.04).min(0.95);
                } else {
                    sk[CUTOFF] = (sk[CUTOFF] + 0.14).min(0.95);
                }
                if i == 1 {
                    sk[POS_C + 1] = (sk[POS_C + 1] + 12. / 48.).min(1.);
                    sk[POS_C + 4] = 0.78;
                } else {
                    sk[POS_C + 4] = (sk[POS_C + 4] * 1.45).min(0.95);
                }
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.34).min(0.92);
                sk[RES] = (sk[RES] + 0.14).min(0.92);
            }
            3 => {
                sk[effect(DELAY) + 5] = (sk[effect(DELAY) + 5] + 0.18).min(0.55);
                sk[effect(DELAY) + 6] = 1.;
                sk[POS_B + 1] = (sk[POS_B + 1] + 0.08 / 48.).min(1.);
            }
            _ => {
                if i == 5 {
                    // Dream: lush slow-blooming chorus + reverb pad!
                    sk[ATTACK] = ms(180.);
                    sk[SUSTAIN] = 0.85;
                    sk[RELEASE] = ms(1400.);
                    sk[effect(CHORUS) + 5] = 0.58;
                    sk[effect(REVERB) + 5] = 0.52;
                    sk[CUTOFF] = (sk[CUTOFF] + 0.08).min(0.92);
                } else {
                    for a in ADSR {
                        sk[a] = ms(2.);
                        sk[a + 1] = ms(if matches!(i, 7 | 29) { 380. } else { 240. });
                        sk[a + 2] = if i == 29 { 0.24 } else if i == 7 { 0.12 } else { 0. };
                        sk[a + 3] = ms(75.);
                    }
                    if i == 29 {
                        sk[POS_A + 4] = (sk[POS_A + 4] * 1.35).min(1.);
                        sk[POS_B + 4] = (sk[POS_B + 4] * 1.35).min(1.);
                    }
                    sk[CUTOFF] = (sk[CUTOFF] + 0.18).min(0.92);
                    sk[DRIVE_A] = (sk[DRIVE_A] + 0.22).min(0.92);
                }
            }
        }
    });
}
