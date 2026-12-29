//! TB-303 & MS-20 bank (30 presets): 15 Diode-ladder Acid models + 15 Dual-K35 Patchbay Screamers.
use super::helpers::*;
use crate::{
    assets::{NoiseColor, Source::*},
    effects::{COMP, DELAY, FLANGER, PHASER, REVERB, SHAPER},
    input::AuxSendSource,
    patch::*,
    performance::{GlideCurve, GlideMode, Mode, Priority},
    program::{Program, ShippedPreset},
    studio::{CORE_DIODE, CORE_K35},
};

const fn gear(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "TB-303 & MS-20",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    // 0..15 TB-303 Acid Diode
    gear("Acid 303 Saw",       &["Bass", "Seq"],           ["Saw", "Mellow", "Accent", "Squelch", "Overdrive"]),
    gear("Acid 303 Square",    &["Bass", "Seq"],           ["Square", "Hollow", "Bite", "Rubber", "Snap"]),
    gear("Rubber Squelch",     &["Bass", "Expressive"],    ["Rubber", "Soft", "Resonance", "Slide", "Pop"]),
    gear("Distorted Rave 303", &["Bass", "Lead"],          ["Rave", "Dry", "Fuzz", "Scream", "Stab"]),
    gear("Sub Acid Line",      &["Bass"],                  ["Sub", "Deep", "Pump", "Bubble", "Tight"]),
    gear("Slide Chirp 303",    &["Bass", "Lead"],          ["Chirp", "Warm", "Accent", "Glide", "Pluck"]),
    gear("Liquid Bubble Acid", &["Bass", "Seq"],           ["Liquid", "Calm", "Peak", "Step", "Drop"]),
    gear("Overdrive Acid 303", &["Bass", "Lead"],          ["Drive", "Clean", "Clip", "Fold", "Punch"]),
    gear("Vocal Diode Acid",   &["Bass", "Expressive"],    ["Vocal", "Dark", "Formant", "Bend", "Jab"]),
    gear("Pump Acid Bass",     &["Bass", "Seq"],           ["Pump", "Round", "Squash", "Swell", "Chop"]),
    gear("Hollow Square 303",  &["Bass", "Pluck"],         ["Hollow", "Sub", "Edge", "Echo", "Mute"]),
    gear("Double Accent 303",  &["Bass", "Seq"],           ["Double", "Single", "Spike", "Bounce", "Short"]),
    gear("Scream Acid 303",    &["Lead", "FX"],            ["Scream", "Tame", "Audio FM", "Sirens", "Zap"]),
    gear("Gliding Acid Lead",  &["Lead", "Expressive"],    ["Lead", "Silk", "Bite", "Sweep", "Dart"]),
    gear("Dub Acid Chord",     &["Keys", "Seq"],           ["Chord", "Dry", "Echo", "Wash", "Stab"]),
    // 15..30 MS-20 Dual-K35 Patchbay
    gear("MS-20 Dual K35 Bass",&["Bass"],                  ["K35", "Warm", "HPF Bump", "Drive", "Tight"]),
    gear("MS-20 Screamer Lead",&["Lead", "Expressive"],    ["Scream", "Mellow", "Shriek", "Glide", "Cut"]),
    gear("Patchbay Ring Bass", &["Bass", "FX"],            ["Ring", "Sub", "Alloy", "Sweep", "Snap"]),
    gear("K35 Highpass Bump",  &["Bass", "Expressive"],    ["Bump", "Deep", "Resonate", "Growl", "Punch"]),
    gear("ESP Overdrive Mono", &["Lead", "Bass"],          ["ESP", "Clean", "Saturate", "Fold", "Stab"]),
    gear("MS-20 S&H Computer", &["FX", "Seq"],             ["Clock", "Slow", "Chaos", "Stepped", "Blip"]),
    gear("Industrial K35 Grit",&["Bass", "Texture"],       ["Grit", "Dark", "Crush", "Scream", "Hit"]),
    gear("Patchbay Wind Howl", &["FX", "Texture"],         ["Howl", "Mist", "Storm", "Whistle", "Fade"]),
    gear("Ring Mod Metallic",  &["Bell", "FX"],            ["Metal", "Soft", "Clang", "Detune", "Ping"]),
    gear("MS-20 Acid Pluck",   &["Pluck", "Bass"],         ["Pluck", "Muted", "Sharp", "Echo", "Damp"]),
    gear("K35 Feedback Whistle",&["Lead", "FX"],           ["Whistle", "Pure", "Edge", "Trill", "Pipe"]),
    gear("Crackle Patch Lead", &["Lead", "Texture"],       ["Crackle", "Warm", "Spark", "Sweep", "Short"]),
    gear("Dual K35 Sub Punch", &["Bass", "Percussion"],    ["Punch", "Soft", "Thump", "Boom", "Tick"]),
    gear("Patchbay Siren FX",  &["FX"],                    ["Siren", "Calm", "Alarm", "Audio FM", "Dive"]),
    gear("MS-20 Funk Saw",     &["Bass", "Lead"],          ["Funk", "Round", "Quack", "Slide", "Snap"]),
];

// Calibrated via expansion audit test.
#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    2.53, 2.02, 2.45, 0.508, 2.35, 2.16, 2.78, 0.517, 2.71, 2.68,
    3.26, 2.41, 1.39, 1.86, 3.73, 1.42, 1.23, 1.76, 1.14, 0.773,
    3.01, 0.673, 4.13, 1.23, 2.15, 1.9, 2.41, 1.69, 2.33, 1.46,
];

pub(super) fn build(p: &mut Program, i: usize) {
    if i < 15 {
        build_303(p, i);
    } else {
        build_ms20(p, i - 15);
    }
}

fn build_303(p: &mut Program, i: usize) {
    let poly = i == 14;
    p.setup.mode = if poly { Mode::Poly } else { Mode::Legato };
    p.setup.priority = Priority::Low;
    p.setup.glide_mode = GlideMode::Time;
    p.setup.glide_curve = GlideCurve::EaseOut;

    let (src, semi, pw, cut, res, env_d, dec_ms, drive, glide) = match i {
        0 => (Saw, -12., 0.5, 0.24, 0.72, 0.52, 240., 0.22, 0.14),
        1 => (Pulse, -12., 0.42, 0.22, 0.76, 0.54, 210., 0.25, 0.13),
        2 => (Saw, -12., 0.5, 0.19, 0.86, 0.60, 185., 0.18, 0.19),
        3 => (Saw, -12., 0.5, 0.28, 0.82, 0.56, 260., 0.62, 0.15),
        4 => (Pulse, -12., 0.50, 0.18, 0.58, 0.44, 310., 0.24, 0.11),
        5 => (Saw, 0., 0.5, 0.26, 0.84, 0.55, 175., 0.28, 0.22),
        6 => (Pulse, -12., 0.31, 0.20, 0.88, 0.58, 160., 0.16, 0.16),
        7 => (Saw, -12., 0.5, 0.25, 0.78, 0.51, 220., 0.70, 0.14),
        8 => (Pulse, -12., 0.23, 0.27, 0.79, 0.48, 250., 0.30, 0.17),
        9 => (Saw, -12., 0.5, 0.23, 0.74, 0.50, 230., 0.32, 0.13),
        10 => (Pulse, -12., 0.18, 0.24, 0.71, 0.49, 190., 0.18, 0.12),
        11 => (Saw, -12., 0.5, 0.21, 0.81, 0.53, 215., 0.26, 0.15),
        12 => (Saw, 0., 0.5, 0.30, 0.87, 0.49, 280., 0.48, 0.20),
        13 => (Pulse, 0., 0.36, 0.29, 0.79, 0.46, 300., 0.32, 0.25),
        _ => (Saw, 0., 0.5, 0.26, 0.73, 0.48, 270., 0.24, 0.08),
    };

    set_osc(p, 0, src, semi, 0.5, 0.62, pw);
    if i == 4 {
        // Sub-octave reinforcement via Unison sub.
        p.live.knobs[LOWER[0][0]] = 0.52;
        p.live.knobs[LOWER[0][1]] = 0.0;
        p.live.knobs[LOWER[0][2]] = 0.5;
    } else if i == 14 {
        // Dub acid minor triad across A/B/C!
        set_osc(p, 1, Pulse, 3.04, 0.36, 0.38, 0.38);
        set_osc(p, 2, Saw, 7.02, 0.64, 0.34, 0.5);
    } else if i == 8 {
        // Subtle formant vowel partner on F2.
        set_osc(p, 1, Saw, -12.04, 0.5, 0.22, 0.5);
    }

    let sustain = if i == 10 { 0.0 } else if i == 14 { 0.18 } else { 0.45 };
    set_all_adsr(&mut p.live.knobs,
        [2., dec_ms, sustain, 72.],
        [2., dec_ms * 0.85, sustain * 0.8, 65.],
        [2., dec_ms * 0.7, sustain * 0.6, 55.],
        [2., 60., 0., 30.],
    );

    // Acid Diode 24dB filter core.
    set_core(&mut p.live.knobs, 0, CORE_DIODE);
    p.live.knobs[CUTOFF] = cut;
    p.live.knobs[RES] = res;
    p.live.knobs[TRACK] = 0.48;
    p.live.knobs[GLIDE] = glide;
    p.live.knobs[DRIVE_A] = drive;
    p.live.knobs[DRIVE_A + 1] = if i == 7 { 0.78 } else { 0.22 };
    p.live.knobs[TONE + 2] = (drive * 0.55).min(0.65);
    p.live.knobs[TONE + 3] = 0.9; // Overload input saturation
    p.design.filter_post_drive[0] = matches!(i, 3 | 7 | 12);

    // Acid filter accent contour on Env 5.
    set_curve_env(
        p,
        ENV5,
        &[(0., 0., 0.), (0.02, 1., -0.78), (0.35, 0.18, -0.65), (0.8, 0.02, 0.), (1., 0., 0.)],
        (dec_ms * 1.4) / 1000.,
        0,
        2,
        3,
        1,
        false,
    );
    p.live.depth[ENV5][CUTOFF] = env_d;
    p.live.depth[VELOCITY][CUTOFF] = 0.14;
    p.live.depth[VELOCITY][RES] = 0.11;
    p.live.depth[VELOCITY][DRIVE_A] = 0.18;
    p.live.depth[PRESSURE][CUTOFF] = 0.19;
    p.live.depth[PRESSURE][DRIVE_A] = 0.22;
    p.live.depth[SLIDE][RES] = -0.26;
    p.live.depth[SLIDE][CUTOFF] = 0.17;
    p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
    p.live.depth[MOD_WHEEL][RES] = 0.12;
    p.live.depth[9][CUTOFF] = 0.24;
    p.live.depth[10][RES] = 0.22;
    p.live.depth[11][DRIVE_A] = 0.34;
    p.live.depth[12][GLIDE] = 0.26;

    // Underutilized modulators tailored to each acid model!
    match i {
        0 | 1 | 5 | 13 => {
            // Glide velocity boosts acid squelch during slides!
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.34;
            p.live.depth[GLIDE_VELOCITY][RES] = 0.18;
            p.live.depth[GLIDE_VELOCITY][DRIVE_A] = 0.24;
        }
        2 | 8 => {
            // Bipolar pitch wheel sweeps filter & formant/bridge!
            p.live.depth[PITCH_WHEEL][CUTOFF] = 0.32;
            p.live.depth[PITCH_WHEEL][RES] = 0.20;
            p.live.depth[PITCH_WHEEL][FILTER_MODE_Y[0]] = 0.45;
            if i == 8 {
                p.live.knobs[SERIES] = 0.55;
                set_core(&mut p.live.knobs, 1, crate::studio::CORE_FORMANT);
                p.live.knobs[CUT2] = 0.46;
                p.live.knobs[RES2] = 0.55;
                p.live.depth[PITCH_WHEEL][MODE2] = 0.52;
                p.live.depth[GLIDE_VELOCITY][CUT2] = 0.30;
            }
        }
        3 | 7 => {
            // Waveshaper + compressor Gain Reduction pumping!
            set_fx(&mut p.live.knobs, SHAPER, [0.45, 0.54, 0.22, 0.08, 0.52, 0.55]);
            set_fx(&mut p.live.knobs, COMP, [0.34, 0.65, 0.18, 0.42, 0.25, 0.85]);
            p.live.depth[GAIN_REDUCTION][CUTOFF] = 0.22;
            p.live.depth[GAIN_REDUCTION][DRIVE_A] = -0.24;
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.28;
        }
        4 | 9 | 14 => {
            // Compressor gain reduction pumps filter & dub echo!
            let makeup = if i == 14 { 0.78 } else if i == 9 { 0.66 } else { 0.34 };
            set_fx(&mut p.live.knobs, COMP, [0.32, 0.68, 0.15, 0.46, makeup, 0.9]);
            p.live.depth[GAIN_REDUCTION][CUTOFF] = -0.22;
            p.live.depth[GAIN_REDUCTION][RES] = 0.18;
            if i == 14 {
                set_fx(&mut p.live.knobs, DELAY, [0.46, 0.52, 0.85, 0.35, 0.58, 0.34]);
                set_fx(&mut p.live.knobs, REVERB, [0.68, 0.62, 0.52, 0.88, 0.14, 0.26]);
                p.live.depth[GAIN_REDUCTION][effect(DELAY) + 5] = -0.25;
                p.live.depth[CHORD_SIZE][RES] = -0.18;
                p.live.depth[CHORD_SPAN][CUTOFF] = 0.18;
            }
        }
        6 | 11 => {
            // Env 6 double-bounce accent + Timing step quantizer!
            set_curve_env(
                p,
                ENV6,
                &[
                    (0., 0., 0.),
                    (0.08, 1., -0.8),
                    (0.28, 0.12, 0.3),
                    (0.45, 0.82, -0.8),
                    (0.75, 0.08, 0.),
                    (1., 0., 0.),
                ],
                0.38,
                if i == 6 { 3 } else { 0 },
                if i == 6 { 1 } else { 2 },
                4,
                1,
                false,
            );
            p.live.depth[ENV6][CUTOFF] = 0.28;
            p.live.depth[ENV6][RES] = 0.14;
            if i == 6 {
                set_timing(p, ENV6, CUTOFF, 2, 5, 4); // 5-step quantized bubble!
            }
        }
        10 => {
            set_fx(&mut p.live.knobs, DELAY, [0.38, 0.34, 0.72, 0.4, 0.65, 0.22]);
            p.live.depth[GLIDE_VELOCITY][POS_A] = 0.35;
        }
        12 => {
            // Audio-rate LFO 1 FMing Diode filter cutoff!
            p.live.knobs[AUDIO] = audio_rate_for(92.);
            p.live.depth[0][CUTOFF] = 0.18;
            p.live.depth[0][DRIVE_A] = 0.26;
            set_via(p, 0, CUTOFF, ENV5);
            p.live.depth[PITCH_WHEEL][AUDIO] = 0.25;
        }
        _ => {}
    }

    if !matches!(i, 4 | 10 | 14) {
        set_fx(&mut p.live.knobs, DELAY, [0.41, 0.28, 0.65, 0.38, 0.64, 0.14]);
    }

    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        let sd = &mut s.depth;
        match slot {
            1 => {
                sk[CUTOFF] = (sk[CUTOFF] - 0.07).max(0.08);
                sk[RES] *= 0.58;
                sk[DRIVE_A] *= 0.35;
                sd[ENV5][CUTOFF] *= 0.55;
            }
            2 => {
                sk[CUTOFF] += 0.10;
                sk[RES] = (sk[RES] + 0.12).min(0.95);
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.28).min(0.95);
                sd[ENV5][CUTOFF] += 0.14;
            }
            3 => {
                sk[GLIDE] = (sk[GLIDE] + 0.16).min(0.65);
                sk[MODE] = 0.18;
                sk[FILTER_MODE_Y[0]] = 0.32;
                sd[0][CUTOFF] = (sd[0][CUTOFF] + 0.16).min(0.5);
                sk[RATE_1] = hz(3.2);
            }
            _ => {
                sk[DECAY] = (sk[DECAY] - 0.04).max(0.32);
                sk[SUSTAIN] = 0.0;
                sk[RELEASE] = ms(60.);
                sk[CUTOFF] = (sk[CUTOFF] + 0.14).min(0.88);
                sk[DRIVE_A + 1] = 0.56;
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.24).min(0.92);
            }
        }
    });
}

fn build_ms20(p: &mut Program, i: usize) {
    let poly = matches!(i, 8);
    p.setup.mode = if poly {
        Mode::Poly
    } else if matches!(i, 1 | 3 | 6 | 10 | 11 | 13 | 14) {
        Mode::Legato
    } else {
        Mode::Mono
    };

    // Dual VCOs into series K35 High-Pass (F1) -> K35 Low-Pass (F2)!
    #[rustfmt::skip]
    let (a, b, sa, sb, la, lb, hp_cut, hp_q, lp_cut, lp_q, ring, glide) = match i {
        0  => (Saw, Pulse,    -12., -12.06, 0.45, 0.34, 0.16, 0.62, 0.36, 0.44, 0.0,  0.05),
        1  => (Saw, Saw,        0.,   0.09, 0.44, 0.38, 0.22, 0.72, 0.48, 0.74, 0.0,  0.19),
        2  => (Saw, Triangle, -12.,  -5.00, 0.42, 0.30, 0.18, 0.56, 0.42, 0.52, 0.58, 0.08),
        3  => (Pulse, Saw,    -12., -24.00, 0.46, 0.36, 0.24, 0.84, 0.38, 0.36, 0.0,  0.14),
        4  => (Saw, Pulse,    -12.,   0.04, 0.48, 0.32, 0.19, 0.66, 0.44, 0.58, 0.0,  0.12),
        5  => (Pulse, Triangle, 0.,   7.00, 0.38, 0.34, 0.28, 0.68, 0.52, 0.76, 0.24, 0.00),
        6  => (Saw, Pulse,    -12.,  -5.95, 0.44, 0.36, 0.21, 0.74, 0.41, 0.66, 0.42, 0.13),
        7  => (Noise, Sine,     0., -12.00, 0.52, 0.26, 0.32, 0.82, 0.58, 0.82, 0.0,  0.22),
        8  => (Triangle, Pulse, 0.,  14.40, 0.40, 0.34, 0.36, 0.60, 0.64, 0.62, 0.78, 0.00),
        9  => (Saw, Pulse,      0.,  12.00, 0.44, 0.28, 0.20, 0.52, 0.34, 0.72, 0.0,  0.00),
        10 => (Triangle, Sine,  0.,  12.02, 0.42, 0.26, 0.26, 0.82, 0.54, 0.86, 0.0,  0.24),
        11 => (Saw, Noise,      0.,   0.00, 0.44, 0.34, 0.23, 0.64, 0.49, 0.68, 0.18, 0.16),
        12 => (Sine, Triangle,-12., -12.00, 0.56, 0.30, 0.14, 0.76, 0.32, 0.50, 0.0,  0.00),
        13 => (Pulse, Saw,      0.,   6.50, 0.38, 0.34, 0.29, 0.78, 0.56, 0.84, 0.62, 0.28),
        _  => (Saw, Pulse,    -12.,   0.05, 0.46, 0.30, 0.19, 0.62, 0.34, 0.68, 0.0,  0.15),
    };

    set_osc(p, 0, a, sa, 0.5, la, 0.32);
    set_osc(p, 1, b, sb, 0.5, lb, 0.42);
    if i == 7 {
        p.library.noise_color[0] = NoiseColor::Pink;
    } else if i == 11 {
        p.library.noise_color[1] = NoiseColor::Crackle;
    } else {
        p.design.input.aux_send = AuxSendSource::Pink;
        p.live.knobs[AUX] = if matches!(i, 4 | 6) { 0.09 } else { 0.025 };
    }

    // Series Dual K35: F1 = High-Pass resonant bump, F2 = Low-Pass scream!
    p.live.knobs[SERIES] = 1.0;
    set_core(&mut p.live.knobs, 0, CORE_K35);
    set_core(&mut p.live.knobs, 1, CORE_K35);
    p.live.knobs[CUTOFF] = hp_cut;
    p.live.knobs[RES] = hp_q;
    p.live.knobs[MODE] = 1.0; // HPF
    p.live.knobs[TRACK] = 0.42;
    p.live.knobs[CUT2] = lp_cut;
    p.live.knobs[RES2] = lp_q;
    p.live.knobs[MODE2] = 0.0; // LPF
    p.live.knobs[TRACK + 1] = 0.64;

    // ESP input drive
    p.live.knobs[MIX] = if matches!(i, 4 | 6) { 0.54 } else { 0.26 };
    p.live.knobs[TONE + 2] = if matches!(i, 4 | 6 | 13) { 0.38 } else { 0.16 };
    p.live.knobs[TONE + 3] = 0.9; // Overload
    p.live.knobs[MATRIX_RING + 1] = ring;
    p.live.knobs[GLIDE] = glide;

    let adsr = match i {
        7 => [280., 1800., 0.78, 1200.],
        8 => [3., 1900., 0., 720.],
        9 => [2., 480., 0., 130.],
        12 => [2., 340., 0., 90.],
        13 => [45., 1400., 0.82, 680.],
        _ => [4., 540., 0.68, 150.],
    };
    set_all_adsr(&mut p.live.knobs, adsr, adsr, [3., 240., 0., 80.], [3., 220., 0.3, 95.]);

    // Env 5 -> F2 K35 LPF sweep; Env 6 -> F1 K35 HPF bump / pitch kick!
    set_curve_env(
        p,
        ENV5,
        &[(0., 0., 0.), (0.04, 1., -0.7), (0.45, 0.22, -0.4), (0.85, 0.12, 0.), (1., 0., 0.)],
        0.55,
        0,
        0,
        3,
        1,
        false,
    );
    set_curve_env(
        p,
        ENV6,
        &[(0., 0., 0.), (0.02, 1., -0.85), (0.25, 0.08, 0.), (1., 0., 0.)],
        0.18,
        0,
        2,
        2,
        1,
        false,
    );
    p.live.depth[ENV5][CUT2] = if i == 7 { 0.24 } else { 0.38 };
    p.live.depth[ENV6][CUTOFF] = if i == 12 { 0.32 } else { 0.16 };
    if i == 12 {
        p.live.depth[ENV6][POS_A + 1] = 0.42; // sub punch pitch drop
    }

    // Performance & Mod wheel
    p.live.depth[VELOCITY][CUT2] = 0.14;
    p.live.depth[PRESSURE][CUT2] = 0.22;
    p.live.depth[PRESSURE][RES2] = 0.16;
    p.live.depth[SLIDE][CUTOFF] = 0.24;
    p.live.depth[SLIDE][RES] = 0.18;
    p.live.depth[MOD_WHEEL][CUT2] = 0.26;
    p.live.depth[MOD_WHEEL][RES] = 0.14;
    p.live.depth[9][CUT2] = 0.24;
    p.live.depth[10][CUTOFF] = 0.26;
    p.live.depth[11][RES2] = 0.24;
    p.live.depth[12][MIX] = 0.32;

    // Underutilized modulators in the MS-20 patchbay!
    match i {
        1 | 10 | 14 => {
            p.live.depth[GLIDE_VELOCITY][CUT2] = 0.36;
            p.live.depth[GLIDE_VELOCITY][RES2] = 0.22;
            p.live.depth[PITCH_WHEEL][CUTOFF] = 0.28;
        }
        2 | 8 => {
            p.live.depth[PITCH_WHEEL][MATRIX_RING + 1] = 0.38;
            p.live.depth[PITCH_WHEEL][POS_B + 1] = 0.22;
            p.live.knobs[RANDOM] = hz(4.5);
            p.live.depth[7][CUT2] = 0.14;
        }
        5 => {
            // Classic MS-20 S&H computer bleeps!
            p.live.knobs[RANDOM] = hz(7.5);
            p.live.depth[7][CUT2] = 0.34;
            p.live.depth[7][CUTOFF] = 0.24;
            p.live.depth[7][POS_B + 1] = 0.25;
            set_math(&mut p.live.knobs, 0, OP_COMPARE, 7, 0, 0.4, 0.08, 0., 0.);
            p.live.depth[9][RES2] = 0.26;
            set_fx(&mut p.live.knobs, DELAY, [0.39, 0.48, 0.82, 0.35, 0.72, 0.28]);
        }
        6 | 13 => {
            // Audio-rate LFO 1 FMing the K35 filters!
            p.live.knobs[AUDIO] = audio_rate_for(if i == 13 { 140. } else { 68. });
            p.live.depth[0][CUT2] = 0.24;
            p.live.depth[0][CUTOFF] = 0.16;
            if i == 13 {
                set_fx(&mut p.live.knobs, PHASER, [0.35, 0.65, 0.48, 0.7, 0.55, 0.36]);
                set_fx(&mut p.live.knobs, DELAY, [0.54, 0.52, 0.85, 0.3, 0.68, 0.32]);
            }
        }
        7 => {
            p.live.knobs[RANDOM + 1] = hz(0.45);
            p.live.depth[8][CUTOFF] = 0.24;
            p.live.depth[8][CUT2] = -0.26;
            set_fx(&mut p.live.knobs, REVERB, [0.82, 0.76, 0.45, 0.92, 0.16, 0.38]);
        }
        11 => {
            set_fx(&mut p.live.knobs, FLANGER, [0.28, 0.58, 0.32, 0.65, 0.68, 0.26]);
            p.live.depth[GLIDE_VELOCITY][POS_B + 4] = 0.25;
        }
        _ => {
            p.live.depth[PITCH_WHEEL][CUT2] = 0.24;
            set_fx(&mut p.live.knobs, REVERB, [0.46, 0.42, 0.55, 0.85, 0.1, 0.14]);
        }
    }

    finish_expansion(p, PRESETS[i + 15], GAIN[i + 15], |slot, s| {
        let sk = &mut s.knobs;
        let sd = &mut s.depth;
        match slot {
            1 => {
                sk[CUT2] = (sk[CUT2] - 0.12).max(0.1);
                sk[RES] *= 0.55;
                sk[RES2] *= 0.55;
                sk[MIX] *= 0.4;
            }
            2 => {
                sk[CUTOFF] = (sk[CUTOFF] + 0.12).min(0.85);
                sk[RES] = (sk[RES] + 0.14).min(0.95);
                sk[RES2] = (sk[RES2] + 0.14).min(0.95);
                sk[MIX] = (sk[MIX] + 0.32).min(0.95);
            }
            3 => {
                sk[GLIDE] = (sk[GLIDE] + 0.18).min(0.6);
                sk[MATRIX_FM + 1] = (sk[MATRIX_FM + 1] + 0.24).min(0.85);
                sd[0][CUT2] = (sd[0][CUT2] + 0.18).min(0.6);
                sk[RATE_1] = hz(4.2);
            }
            _ => {
                sk[ATTACK] = ms(2.);
                sk[DECAY] = ms(260.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(70.);
                sd[ENV5][CUT2] = (sd[ENV5][CUT2] + 0.18).min(0.8);
            }
        }
    });
}
