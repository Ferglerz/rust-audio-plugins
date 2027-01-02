//! Drawbar Organs, String Machines & Electromechanical Keys bank (30 presets).
use super::helpers::*;
use crate::{
    assets::{NoiseColor, Source::*},
    effects::{ChorusMode, CHORUS, COMP, PHASER, REVERB},
    patch::*,
    performance::Mode,
    program::{Program, ShippedPreset},
    studio::{CORE_BELL, CORE_FORMANT, CORE_IR3109, CORE_SVF_12},
};

const fn mech(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Drawbar, String & Tape",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    // 0..10 Tonewheel & Combo Organs
    mech("B3 Gospel Full",      &["Keys"],                ["Gospel", "Flute", "Overdrive", "Fast Leslie", "Perc"]),
    mech("Jazz 888 Perc",       &["Keys", "Expressive"],  ["Jazz", "Soft", "3rd Perc", "Leslie", "Stab"]),
    mech("Rock Overdrive B3",   &["Keys", "Lead"],        ["Rock", "Warm", "Growl", "Fast Spin", "Bark"]),
    mech("Soft Flute Drawbars", &["Keys", "Pad"],         ["Flute", "Sub", "Bright", "Tremolo", "Hall"]),
    mech("Vox Transistor",      &["Keys"],                ["Vox", "Mellow", "Reed", "Vibrato", "Chop"]),
    mech("Farfisa Combo",       &["Keys", "Lead"],        ["Farfisa", "Warm", "Nasal", "Trem", "Click"]),
    mech("Cathedral Grand",     &["Keys", "Pad"],         ["Grand", "Choir", "Full", "Nave", "Reed"]),
    mech("Theatre Tibia",       &["Keys"],                ["Tibia", "Soft", "Kinura", "Tremulant", "Chime"]),
    mech("Organ Bass Pedals",   &["Bass", "Keys"],        ["Pedals", "Sub", "Growl", "Rotary", "Tap"]),
    mech("Rotary Swell B3",     &["Keys", "Expressive"],  ["Swell", "Still", "Push", "Fast Spin", "Chapel"]),
    // 10..20 String Machines & Tape Choirs
    mech("Solina Ensemble",     &["Pad", "Keys"],         ["Solina", "Dry", "Phased", "Octave", "Short"]),
    mech("VP-330 Choir",        &["Pad", "Texture"],      ["VP-330", "Hum", "Open", "Ensemble", "Slow"]),
    mech("Vox Humana Pad",      &["Pad", "Texture"],      ["Humana", "Dark", "Chorus", "Shimmer", "Stab"]),
    mech("Tape Flutes",         &["Keys", "Pad"],         ["Flutes", "Soft", "Breath", "Warble", "Hall"]),
    mech("Tape Celli",          &["Pad", "Texture"],      ["Celli", "Mute", "Rosin", "Flutter", "Pizz"]),
    mech("Tape Brass Choir",    &["Brass", "Pad"],        ["Brass", "Veil", "Open", "Tape", "Stab"]),
    mech("Phased String Machine",&["Pad", "Texture"],     ["Phased", "Dry", "Deep Sweep", "Wide", "Chop"]),
    mech("Crackle Tape Strings",&["Pad", "Texture"],      ["Crackle", "Clean", "Dust", "Flutter", "Dusk"]),
    mech("Omni String Swell",   &["Pad", "Deep"],         ["Omni", "Warm", "Bright", "Vast", "Ebb"]),
    mech("Velvet Ensemble",     &["Pad", "Expressive"],   ["Velvet", "Close", "Open", "Sway", "Pizz"]),
    // 20..30 Electromechanical & Tape Keys
    mech("Suitcase Tine 73",    &["Keys", "Expressive"],  ["Suitcase", "Warm", "Bark", "Tremolo", "Bell"]),
    mech("Dyno Bright Tine",    &["Keys", "Bell"],        ["Dyno", "Soft", "Crystal", "Chorus", "Pluck"]),
    mech("Reed 200A Trem",      &["Keys", "Expressive"],  ["200A", "Mellow", "Bite", "Vibrato", "Stab"]),
    mech("Clavinet Bridge D6",  &["Keys", "Pluck"],       ["Bridge", "Warm", "Quack", "Auto Wah", "Mute"]),
    mech("Electric Grand 80",   &["Keys"],                ["CP-80", "Felt", "Bright", "Chorus", "Short"]),
    mech("Pianet Sticky Reed",  &["Keys", "Pluck"],       ["Pianet", "Soft", "Edge", "Tremolo", "Tap"]),
    mech("Celesta Music Box",   &["Bell", "Keys"],        ["Celesta", "Wool", "Glass", "Halo", "Tick"]),
    mech("Toy Piano Tines",     &["Bell", "Pluck"],       ["Toy", "Soft", "Clang", "Room", "Damp"]),
    mech("Motor Vibraphone",    &["Bell", "Keys"],        ["Vibes", "Still", "Hard", "Fast Motor", "Damp"]),
    mech("Tape Felt Upright",   &["Keys", "Texture"],     ["Felt", "Close", "Bright", "Warble", "Room"]),
];

#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    1.21, 0.809, 0.655, 0.871, 1.01, 1.07, 1.08, 1.27, 0.982, 1.11,
    2.02, 2.32, 2.68, 2.13, 2.47, 2.85, 2.17, 2.96, 1.72, 2.23,
    1.01, 0.948, 0.699, 1.82, 0.91, 0.619, 0.722, 0.728, 0.611, 1.06,
];

pub(super) fn build(p: &mut Program, i: usize) {
    if i < 10 {
        build_organ(p, i);
    } else if i < 20 {
        build_strings(p, i - 10);
    } else {
        build_keys(p, i - 20);
    }
}

fn build_organ(p: &mut Program, i: usize) {
    p.setup.mode = if i == 8 { Mode::Mono } else { Mode::Poly };

    let combo = matches!(i, 4 | 5);
    p.library.tables[0] = Some(if combo { drawbar_combo() } else { drawbar_b3() });
    let (pos_a, perc_semi, perc_lvl, drive, cut, leslie_rate, wet_rev) = match i {
        0 => (0.55, 19., 0.16, 0.24, 0.68, 0.85, 0.24),
        1 => (0.09, 19., 0.34, 0.14, 0.62, 0.72, 0.18),
        2 => (0.48, 12., 0.20, 0.56, 0.64, 1.15, 0.20),
        3 => (0.02, 12., 0.08, 0.06, 0.56, 0.62, 0.28),
        4 => (0.36, 12., 0.12, 0.22, 0.72, 5.40, 0.16),
        5 => (0.72, 19., 0.14, 0.28, 0.76, 6.20, 0.18),
        6 => (0.64, 12., 0.00, 0.08, 0.74, 0.35, 0.44),
        7 => (0.82, 19., 0.10, 0.08, 0.66, 5.80, 0.32),
        8 => (0.09, 12., 0.12, 0.26, 0.44, 0.55, 0.16),
        _ => (0.38, 19., 0.22, 0.30, 0.60, 0.80, 0.30),
    };

    let base_semi = if i == 8 { -12. } else { 0. };
    set_osc(p, 0, Table, base_semi, 0.5, 0.56, pos_a);
    // B: sub/pipe reinforcement; C: authentic B3 2nd/3rd harmonic percussion click!
    set_osc(p, 1, if i == 6 { Additive } else { Sine }, base_semi - if i == 6 { 12. } else { 0. }, 0.48, if i == 6 { 0.34 } else { 0.18 }, 0.5);
    if i == 6 {
        p.live.knobs[additive(1)..additive(1) + 7].copy_from_slice(&[0.75, 0.5, 0.12, 0.32, 0., 0., 0.]);
    }
    set_osc(p, 2, Sine, base_semi + perc_semi, 0.52, perc_lvl, 0.5);

    // Classic fast organ gate + short B3 percussion decay on Env 3!
    let atk = if i == 6 { 38. } else if i == 9 { 85. } else { 4. };
    let rel = if i == 6 { 540. } else { 68. };
    set_all_adsr(&mut p.live.knobs, [atk, 320., 0.94, rel], [atk * 1.2, 340., 0.92, rel], [2., 165., 0., 55.], [2., 24., 0., 20.]);
    // Key click on Feed (brief filtered noise burst)
    if !combo && i != 6 {
        p.live.knobs[AUX] = 0.032;
    }

    set_core(&mut p.live.knobs, 0, CORE_SVF_12);
    p.live.knobs[CUTOFF] = cut;
    p.live.knobs[RES] = 0.16;
    p.live.knobs[DRIVE_A] = drive;
    p.live.knobs[MIX] = drive * 0.55;

    // Rotary cabinet simulation: LFO 1 modulates pan + slight pitch + EQ/cutoff;
    // MOD_WHEEL ramps rotary from Chorale (slow) to Tremolo (fast 6.5 Hz)!
    p.live.knobs[RATE_1] = hz(leslie_rate);
    p.live.depth[0][POS_A + 3] = 0.28;
    p.live.depth[0][POS_B + 3] = -0.26;
    p.live.depth[0][POS_A + 1] = 0.065 / 48.;
    p.live.depth[0][CUTOFF] = 0.065;
    p.live.depth[MOD_WHEEL][RATE_1] = if combo { 0.12 } else { 0.34 };
    p.live.depth[MOD_WHEEL][POS_A] = 0.16;
    // Chord size opens cabinet warmth & cathedral grandeur!
    p.live.depth[CHORD_SIZE][CUTOFF] = 0.14;
    p.live.depth[CHORD_SIZE][DRIVE_A] = 0.18;

    p.live.depth[VELOCITY][POS_C + 4] = 0.16;
    p.live.depth[PRESSURE][DRIVE_A] = 0.28;
    p.live.depth[PRESSURE][CUTOFF] = 0.16;
    p.live.depth[SLIDE][POS_A] = 0.42;
    p.live.depth[9][POS_A] = 0.44;
    p.live.depth[10][DRIVE_A] = 0.36;
    p.live.depth[11][RATE_1] = 0.34;
    p.live.depth[12][effect(REVERB) + 5] = 0.30;

    set_fx(&mut p.live.knobs, CHORUS, [0.36, 0.34, 0.42, 0.85, 0.08, 0.24]);
    p.live.knobs[BUS_EQ_POST..BUS_EQ_POST + 7]
        .copy_from_slice(&[0.54, 0.44, 0.58, 0.38, 0.48, 0.8, 1.]);
    set_fx(&mut p.live.knobs, REVERB, [if i == 6 { 0.90 } else { 0.54 }, if i == 6 { 0.86 } else { 0.52 }, 0.52, 0.90, 0.12, wet_rev]);

    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        match slot {
            1 => {
                sk[POS_A] = 0.04;
                sk[DRIVE_A] *= 0.25;
                sk[CUTOFF] -= 0.10;
            }
            2 => {
                sk[POS_A] = (sk[POS_A] + 0.32).min(0.95);
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.36).min(0.92);
                sk[MIX] = (sk[MIX] + 0.24).min(0.85);
            }
            3 => {
                sk[RATE_1] = hz(6.4);
                s.depth[0][POS_A + 3] = 0.42;
                s.depth[0][POS_A + 1] = 0.11 / 48.;
            }
            _ => {
                sk[POS_C + 4] = (sk[POS_C + 4] + 0.28).min(0.72);
                sk[DECAY] = ms(340.);
                sk[SUSTAIN] = 0.25;
                sk[RELEASE] = ms(70.);
            }
        }
    });
}

fn build_strings(p: &mut Program, i: usize) {
    p.setup.mode = Mode::Poly;

    let choir = matches!(i, 1 | 2 | 5);
    let tape = matches!(i, 3 | 4 | 5 | 7);
    p.library.tables[0] = Some(if choir { ppg_vocal() } else if i == 3 { fairlight_breath() } else { string_machine() });
    p.library.tables[1] = Some(if choir { string_machine() } else { ppg_vocal() });

    let (sa, sb, sc, cut, res, atk, rel) = match i {
        0 => (0., 12.04, -12.0, 0.52, 0.18, 220., 1100.),
        1 => (0.,  0.06,  12.0, 0.48, 0.36, 260., 1350.),
        2 => (0.,  0.08, -12.0, 0.46, 0.32, 310., 1450.),
        3 => (0., 12.03,   0.0, 0.54, 0.16, 120., 680.),
        4 => (-12., -12.05, 0.0, 0.42, 0.24, 240., 980.),
        5 => (0.,  0.07, -12.0, 0.44, 0.22, 195., 890.),
        6 => (0., 12.05,   0.0, 0.56, 0.26, 260., 1200.),
        7 => (0.,  0.06,   0.0, 0.46, 0.20, 290., 1300.),
        8 => (-12., 0.05, 12.06, 0.44, 0.22, 850., 2800.),
        _ => (0.,  0.06,  12.04, 0.49, 0.24, 340., 1600.),
    };

    set_osc(p, 0, Table, sa, 0.38, 0.46, 0.34);
    set_osc(p, 1, if i == 0 || i == 6 { Saw } else { Table }, sb, 0.62, 0.36, 0.46);
    if i == 7 {
        set_osc(p, 2, Noise, 0., 0.5, 0.08, 0.5);
        p.library.noise_color[2] = NoiseColor::Crackle;
    } else {
        set_osc(p, 2, if i == 2 { Pulse } else { Triangle }, sc, 0.5, 0.24, 0.42);
    }

    set_voices(&mut p.live.knobs, 0, 3, 9., 0.78);
    p.live.knobs[FILTER_SPREAD[0]] = 0.24; // Per-voice string desk spread!
    set_core(&mut p.live.knobs, 0, if choir { CORE_FORMANT } else { CORE_IR3109 });
    p.live.knobs[CUTOFF] = cut;
    p.live.knobs[RES] = res;
    p.live.knobs[TRACK] = 0.56;
    if choir {
        p.live.knobs[MODE] = 0.34;
        p.live.depth[SLIDE][MODE] = 0.44;
    }
    set_all_adsr(&mut p.live.knobs, [atk, 1600., 0.86, rel], [atk * 1.3, 1800., 0.82, rel * 1.1], [atk * 0.9, 1200., 0.72, rel * 0.85], [30., 400., 0.4, 240.]);

    // Tape wow & flutter via Smooth random (source 8) + Voice Drift!
    if tape {
        p.live.knobs[RANDOM + 1] = hz(1.15);
        p.live.depth[8][POS_A + 1] = 0.14 / 48.;
        p.live.depth[8][POS_B + 1] = -0.11 / 48.;
        p.live.depth[8][CUTOFF] = 0.06;
        p.live.knobs[VARIATION[0][0]] = 0.16;
        p.live.knobs[VARIATION[1][0]] = 0.14;
    }
    if i == 8 {
        // Omni String Swell (Deep Pad): dual-formula 48s swell!
        set_formula(p, 0, period_rate(20.), false, "t", None);
        set_formula(p, 1, period_rate(14.1), false, "0.5-0.5*cos(t-m3)", None);
        p.live.depth[12][CUTOFF] = 0.22;
        p.live.depth[12][POS_A] = 0.40;
    }

    // Chord Span widens string ensemble & opens upper shimmer!
    p.live.depth[CHORD_SPAN][CUTOFF] = 0.14;
    p.live.depth[CHORD_SPAN][stack(0) + 2] = 0.22;
    p.live.depth[VELOCITY][CUTOFF] = 0.09;
    p.live.depth[PRESSURE][CUTOFF] = 0.18;
    p.live.depth[PRESSURE][POS_A] = 0.22;
    p.live.depth[SLIDE][POS_A] = 0.32;
    p.live.depth[MOD_WHEEL][CUTOFF] = 0.22;
    p.live.depth[9][CUTOFF] = 0.22;
    p.live.depth[10][POS_A] = 0.28;
    p.live.depth[11][effect(PHASER) + 5] = 0.36;
    if i != 8 {
        p.live.depth[12][RELEASE] = 0.22;
    }

    // Authentic triple-BBD ensemble: Analog II Chorus + Phaser + Reverb!
    p.design.chorus_mode = ChorusMode::AnalogII;
    set_fx(&mut p.live.knobs, CHORUS, [0.55, 0.62, 0.72, 0.96, if tape { 0.18 } else { 0. }, 0.56]);
    set_fx(&mut p.live.knobs, PHASER, [0.16, 0.58, 0.44, 0.72, 0.48, if i == 6 { 0.56 } else { 0.22 }]);
    set_fx(&mut p.live.knobs, REVERB, [0.78, 0.76, 0.52, 0.94, 0.16, 0.34]);

    finish_expansion(p, PRESETS[10 + i], GAIN[10 + i], |slot, s| {
        let sk = &mut s.knobs;
        match slot {
            1 => {
                sk[effect(CHORUS) + 5] = 0.22;
                sk[effect(PHASER) + 5] = 0.0;
                sk[CUTOFF] = (sk[CUTOFF] - 0.12).max(0.12);
                sk[POS_A + 4] *= 0.80;
            }
            2 => {
                sk[effect(PHASER) + 5] = 0.64;
                sk[CUTOFF] += 0.10;
            }
            3 => {
                sk[POS_B + 1] = (sk[POS_B + 1] + 0.25).min(1.);
                sk[effect(REVERB) + 5] = 0.50;
            }
            _ => {
                sk[ATTACK] = ms(8.);
                sk[DECAY] = ms(440.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(180.);
            }
        }
    });
}

fn build_keys(p: &mut Program, i: usize) {
    p.setup.mode = Mode::Poly;

    p.library.tables[0] = Some(epiano_tine());
    let (src_a, src_b, pos_a, sb, cut, res, bridge, drive, body_mat, decay_ms, sustain) = match i {
        0 => (Table, Sine,     0.22, 12.0, 0.54, 0.14, 0.0, 0.16, -1., 3400., 0.10),
        1 => (Table, Dsf,      0.46, 12.02,0.68, 0.18, 0.0, 0.22, -1., 3200., 0.08),
        2 => (Table, Pulse,    0.58,  0.04,0.52, 0.22, 0.0, 0.34, -1., 2400., 0.12),
        3 => (Pulse, Saw,      0.16,  0.02,0.56, 0.44, 0.85,0.28, -1., 880.,  0.00), // Clavinet Bridge LP+HP notch!
        4 => (Table, Triangle, 0.38, 12.0, 0.60, 0.16, 0.0, 0.20, 3.,  2900., 0.08),
        5 => (Table, Sine,     0.32, 19.0, 0.52, 0.20, 0.0, 0.18, -1., 1400., 0.00),
        6 => (Sine,  Additive, 0.50, 12.0, 0.74, 0.14, 0.0, 0.06, 2.,  2200., 0.00),
        7 => (Table, Additive, 0.66, 19.18,0.72, 0.24, 0.0, 0.14, 2.,  1150., 0.00),
        8 => (Sine,  Sine,     0.50, 19.02,0.68, 0.12, 0.0, 0.06, 2.,  3800., 0.00),
        _ => (Table, Triangle, 0.12, -12.0,0.38, 0.14, 0.0, 0.10, 0.,  2600., 0.06),
    };

    set_osc(p, 0, src_a, 0., 0.47, 0.56, pos_a);
    set_osc(p, 1, src_b, sb, 0.53, 0.26, 0.34);
    // C: subtle hammer/tine strike transient!
    set_osc(p, 2, Sine, 24., 0.5, if i == 9 { 0.06 } else { 0.14 }, 0.5);

    if matches!(i, 6 | 7) {
        p.live.knobs[additive(1)..additive(1) + 7].copy_from_slice(&[0.44, 0.54, 0.22, 0.34, 0., 0.42, 0.24]);
    }
    if body_mat >= 0. {
        p.live.knobs[BODY] = 0.22;
        p.live.knobs[225] = body_mat / 6.;
        p.live.knobs[226] = 0.52;
        p.live.knobs[228] = 0.54;
        p.live.knobs[229] = 0.36;
    }

    set_core(&mut p.live.knobs, 0, if i == 3 { CORE_SVF_12 } else { CORE_BELL });
    if i != 3 {
        set_core(&mut p.live.knobs, 0, CORE_SVF_12);
    }
    p.live.knobs[CUTOFF] = cut;
    p.live.knobs[RES] = res;
    p.live.knobs[MODE] = if i == 3 { 0.44 } else { 0.0 };
    p.live.knobs[FILTER_MODE_Y[0]] = bridge; // Clavinet pickup notch bridge!
    p.live.knobs[TRACK] = 0.68;
    p.live.knobs[DRIVE_A] = drive;

    set_all_adsr(&mut p.live.knobs,
        [if i == 9 { 10. } else { 2. }, decay_ms, sustain, (decay_ms * 0.18).clamp(95., 780.)],
        [3., decay_ms * 0.65, sustain * 0.5, 220.],
        [2., 120., 0., 45.],
        [2., 50., 0., 30.],
    );

    // Velocity drives electromechanical bark & tine brightness!
    p.live.depth[VELOCITY][POS_A] = 0.36;
    p.live.depth[VELOCITY][DRIVE_A] = 0.32;
    p.live.depth[VELOCITY][CUTOFF] = 0.22;
    p.live.depth[AMP_SOURCES[2]][POS_A] = 0.26;
    p.live.depth[AMP_SOURCES[2]][CUTOFF] = 0.16;

    // Tremolo / motor vibrato on Rhodes (0), Wurli (2), Pianet (5), Vibraphone (8)!
    if matches!(i, 0 | 2 | 5 | 8) {
        p.live.knobs[RATE_1] = hz(if i == 8 { 4.8 } else { 4.2 });
        p.live.depth[0][POS_A + 3] = if i == 0 { 0.34 } else { 0.0 }; // Suitcase stereo autopan
        p.live.depth[0][POS_A + 4] = if i != 0 { 0.16 } else { 0.06 }; // Wurli/Vibes amp tremolo
        p.live.depth[MOD_WHEEL][RATE_1] = 0.22;
    }
    if i == 3 {
        // Clavinet velocity + Env 5 wah!
        set_curve_env(p, ENV5, &[(0., 0., 0.), (0.04, 1., -0.7), (0.4, 0.1, 0.), (1., 0., 0.)], 0.32, 0, 2, 2, 1, false);
        p.live.depth[ENV5][CUTOFF] = 0.28;
        p.live.depth[MOD_WHEEL][CUTOFF] = 0.34;
    } else {
        p.live.depth[MOD_WHEEL][CUTOFF] = 0.20;
    }
    if matches!(i, 0 | 2 | 9) {
        // Suitcase / Felt compressor GR adds gentle vintage warmth & reverb ducking!
        set_fx(&mut p.live.knobs, COMP, [0.42, 0.52, 0.22, 0.45, 0.20, 0.78]);
        p.live.depth[GAIN_REDUCTION][effect(REVERB) + 5] = -0.18;
        p.live.depth[GAIN_REDUCTION][DRIVE_A] = 0.16;
    }
    if i == 9 {
        p.live.knobs[RANDOM + 1] = hz(0.85);
        p.live.depth[8][POS_A + 1] = 0.09 / 48.;
        p.live.knobs[AUX] = 0.015;
    }

    p.live.depth[PRESSURE][CUTOFF] = 0.18;
    p.live.depth[PRESSURE][DRIVE_A] = 0.20;
    p.live.depth[SLIDE][POS_A] = 0.30;
    p.live.depth[SLIDE][CUTOFF] = if cut > 0.62 { -0.26 } else { 0.22 };
    p.live.depth[SLIDE][DRIVE_A] = 0.24;
    p.live.depth[SLIDE][FILTER_MODE_Y[0]] = if i == 3 { -0.45 } else { 0.0 };
    p.live.depth[SLIDE][RES] = 0.20;
    p.live.depth[9][CUTOFF] = 0.22;
    p.live.depth[10][DRIVE_A] = 0.30;
    p.live.depth[11][POS_A] = 0.28;
    p.live.depth[12][effect(REVERB) + 5] = 0.28;

    if matches!(i, 1 | 4) {
        set_fx(&mut p.live.knobs, CHORUS, [0.28, 0.42, 0.46, 0.88, 0.10, 0.34]);
    }
    set_fx(&mut p.live.knobs, REVERB, [0.58, 0.54, 0.54, 0.88, 0.12, 0.22]);

    finish_expansion(p, PRESETS[20 + i], GAIN[20 + i], |slot, s| {
        let sk = &mut s.knobs;
        let sd = &mut s.depth;
        match slot {
            1 => {
                sk[CUTOFF] -= 0.12;
                sk[POS_A] *= 0.35;
                sk[DRIVE_A] *= 0.25;
            }
            2 => {
                sk[POS_A] = (sk[POS_A] + 0.36).min(0.95);
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.34).min(0.92);
                sk[CUTOFF] += 0.12;
            }
            3 => {
                sk[RATE_1] = hz(6.2);
                sd[0][POS_A + 3] = 0.42;
                sd[0][CUTOFF] = 0.16;
                sk[effect(CHORUS) + 5] = 0.44;
                sk[effect(CHORUS) + 6] = 1.;
            }
            _ => {
                sk[DECAY] = ms(420.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(95.);
                sk[POS_C + 4] = (sk[POS_C + 4] + 0.22).min(0.65);
            }
        }
    });
}
