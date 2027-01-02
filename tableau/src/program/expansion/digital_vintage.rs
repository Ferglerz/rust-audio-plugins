//! PPG Wave, Fairlight / D-50 Hybrids & Casio CZ Phase Distortion bank (30 presets).
use super::helpers::*;
use crate::{
    assets::Source::*,
    effects::{ChorusMode, CHORUS, DELAY, PHASER, REVERB},
    modulation::{AmpOp, AmpTarget},
    patch::*,
    performance::Mode,
    program::{Program, ShippedPreset},
    studio::{CORE_CEM3320, CORE_SSM2040, CORE_SVF_12},
};

const fn dig(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "PPG, Fairlight & CZ",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    // 0..12 PPG Wave 2.2/2.3
    dig("PPG Wave Glass",      &["Keys", "Bell"],          ["Glass", "Warm", "Stepped", "Chorus", "Pluck"]),
    dig("PPG Digital Choir",   &["Pad", "Texture"],        ["Choir", "Hum", "Vowel", "Halo", "Short"]),
    dig("PPG Stepped Brass",   &["Brass", "Keys"],         ["Brass", "Mute", "Bright", "Wide", "Stab"]),
    dig("PPG Metallic Bass",   &["Bass"],                  ["Metal", "Round", "Bite", "Sync", "Snap"]),
    dig("PPG Ice Cathedral",   &["Pad", "Deep", "Texture"],["Ice", "Mist", "Crystal", "Nave", "Still"]),
    dig("PPG Wave Lead",       &["Lead", "Expressive"],    ["Lead", "Silk", "Scan", "Glide", "Dart"]),
    dig("PPG Crystal Bell",    &["Bell", "Pluck"],         ["Bell", "Soft", "Clang", "Shimmer", "Tap"]),
    dig("PPG Formant Sweep",   &["Pad", "Expressive"],     ["Formant", "Dark", "Open", "LFO", "Stab"]),
    dig("PPG Analog Hybrid",   &["Keys", "Pad"],           ["Hybrid", "Felt", "Saw", "Ensemble", "Chop"]),
    dig("PPG Synced Table",    &["Lead", "Seq"],           ["Sync", "Soft", "Tear", "Step", "Zap"]),
    dig("PPG Velvet Strings",  &["Pad", "Keys"],           ["Strings", "Dim", "Bright", "Chorus", "Pizz"]),
    dig("PPG Wave Arp",        &["Seq", "Pluck"],          ["Arp", "Mellow", "Step", "Echo", "Tick"]),
    // 12..21 Fairlight / D-50 / M1 Hybrids
    dig("Fairlight Breath",    &["Lead", "Expressive"],    ["Breath", "Soft", "Chiff", "Halo", "Pipe"]),
    dig("D-50 Fantasy Bell",   &["Keys", "Bell", "Pad"],   ["Fantasy", "Warm", "Sparkle", "Lush", "Tine"]),
    dig("Bottle Chiff Pad",    &["Pad", "Hybrid"],         ["Bottle", "Air", "Glass", "Wide", "Pluck"]),
    dig("Digital Pizz Pad",    &["Hybrid", "Pad"],         ["Pizz", "Warm", "Pluck", "Swell", "Short"]),
    dig("Fairlight Air Choir", &["Pad", "Texture"],        ["Choir", "Veil", "Breath", "Cathedral", "Hum"]),
    dig("Soundtrack Stack",    &["Pad", "Keys"],           ["Stack", "Dim", "Fifth", "Swell", "Stab"]),
    dig("M1 Glass Piano",      &["Keys", "Bell"],          ["Piano", "Felt", "Bright", "Chorus", "Pluck"]),
    dig("Crystal Panpipe",     &["Lead", "Hybrid"],        ["Panpipe", "Wood", "Air", "Echo", "Tap"]),
    dig("Hybrid Brass Chiff",  &["Brass", "Hybrid"],       ["Brass", "Mute", "Chiff", "Section", "Hit"]),
    // 21..30 Casio CZ Phase Distortion
    dig("CZ Phase Bass",       &["Bass"],                  ["Phase", "Sub", "Reso", "Slap", "Tight"]),
    dig("CZ Resonant Horn",    &["Brass", "Expressive"],   ["Horn", "Soft", "Blare", "Sweep", "Stab"]),
    dig("CZ Glass Clav",       &["Keys", "Pluck"],         ["Clav", "Warm", "Wire", "Wah", "Mute"]),
    dig("CZ Metallic Chime",   &["Bell"],                  ["Chime", "Soft", "Steel", "Ring", "Tap"]),
    dig("CZ Bowed Strings",    &["Pad", "Keys"],           ["Strings", "Veil", "Bright", "Chorus", "Pizz"]),
    dig("CZ Digital Organ",    &["Keys"],                  ["Organ", "Flute", "Reed", "Rotary", "Click"]),
    dig("CZ Plastic Lead",     &["Lead", "Expressive"],    ["Lead", "Round", "Bite", "Glide", "Dart"]),
    dig("CZ Slap Synth",       &["Bass", "Pluck"],         ["Slap", "Thumb", "Pop", "Metallic", "Damp"]),
    dig("CZ Shimmer Pad",      &["Pad", "Texture"],        ["Shimmer", "Calm", "Prism", "Orbit", "Slow"]),
];

#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    1.6, 1.61, 1.23, 4.54, 1.4, 1.26, 3.48, 1.4, 1.62, 1.33,
    1.41, 2.05, 1.25, 1.77, 1.31, 2.26, 1.34, 1.29, 1.0, 1.4,
    1.4, 0.754, 1.02, 1.28, 1.69, 0.886, 1.14, 0.989, 1.59, 1.69,
];

pub(super) fn build(p: &mut Program, i: usize) {
    if i < 12 {
        build_ppg(p, i);
    } else if i < 21 {
        build_fairlight(p, i - 12);
    } else {
        build_cz(p, i - 21);
    }
}

fn build_ppg(p: &mut Program, i: usize) {
    p.setup.mode = match i {
        3 | 5 | 9 => Mode::Legato,
        _ => Mode::Poly,
    };

    let vocal = matches!(i, 1 | 7);
    let metal = matches!(i, 3 | 6);
    let table_a = if vocal {
        ppg_vocal()
    } else if metal {
        metallic_cluster()
    } else {
        ppg_glass()
    };
    p.library.tables[0] = Some(table_a);
    p.library.tables[1] = Some(if vocal { ppg_glass() } else { ppg_vocal() });

    let (semi_a, semi_b, pos_a, pos_b, cut, res, core, adsr) = match i {
        0 => (0., 12.04, 0.18, 0.42, 0.56, 0.24, CORE_SSM2040, [4., 1800., 0.22, 520.]),
        1 => (0., 0.06,  0.22, 0.55, 0.48, 0.28, CORE_SSM2040, [260., 1600., 0.84, 1300.]),
        2 => (0., 0.05,  0.35, 0.28, 0.34, 0.26, CORE_CEM3320, [22., 680., 0.78, 280.]),
        3 => (-12., -12.04, 0.26, 0.44, 0.40, 0.42, CORE_SSM2040, [2., 480., 0.42, 110.]),
        4 => (-12., 12.05, 0.14, 0.62, 0.44, 0.22, CORE_SSM2040, [1100., 2800., 0.88, 3400.]),
        5 => (0., 0.07,  0.30, 0.52, 0.52, 0.34, CORE_CEM3320, [12., 640., 0.78, 260.]),
        6 => (0., 19.03, 0.38, 0.72, 0.64, 0.22, CORE_SSM2040, [2., 2200., 0.00, 950.]),
        7 => (0., -12.03, 0.12, 0.36, 0.46, 0.46, CORE_CEM3320, [180., 1400., 0.82, 920.]),
        8 => (0., 0.04,  0.28, 0.50, 0.44, 0.22, CORE_SSM2040, [14., 1200., 0.52, 420.]),
        9 => (0., 7.00,  0.34, 0.20, 0.48, 0.38, CORE_CEM3320, [4., 560., 0.68, 160.]),
        10 => (0., 0.08, 0.24, 0.58, 0.45, 0.20, CORE_SSM2040, [240., 1500., 0.84, 1150.]),
        _ => (0., 12.02, 0.16, 0.48, 0.38, 0.44, CORE_CEM3320, [2., 420., 0.00, 140.]),
    };

    set_osc(p, 0, Table, semi_a, 0.42, 0.52, pos_a);
    set_osc(p, 1, if i == 8 { Saw } else { Table }, semi_b, 0.58, 0.36, pos_b);
    set_core(&mut p.live.knobs, 0, core);
    p.live.knobs[CUTOFF] = cut;
    p.live.knobs[RES] = res;
    p.live.knobs[TRACK] = 0.60;
    set_all_adsr(&mut p.live.knobs, adsr, [adsr[0] * 1.2, adsr[1] * 0.9, adsr[2], adsr[3]], [2., 180., 0., 70.], [2., 120., 0., 50.]);

    // Authentic PPG stepped wavetable scanning via Env 5 + Timing step quantizer!
    set_curve_env(
        p,
        ENV5,
        &[(0., 0., 0.), (0.08, 1., -0.55), (0.55, 0.28, -0.3), (0.85, 0.14, 0.), (1., 0., 0.)],
        if i == 4 { 14.0 } else { 1.2 },
        0,
        if i == 6 || i == 11 { 2 } else { 0 },
        3,
        1,
        false,
    );
    p.live.depth[ENV5][POS_A] = 0.56;
    p.live.depth[ENV5][CUTOFF] = 0.24;
    // Discrete 8-bit PPG wavetable stepping (8 or 12 steps)!
    set_timing(p, ENV5, POS_A, 1, 0, if i == 11 { 5 } else { 7 });
    if matches!(i, 1 | 4 | 7 | 10) {
        p.live.knobs[RATE_1] = hz(if i == 4 { 0.14 } else { 0.42 });
        p.live.depth[0][POS_A] = 0.28;
        p.live.depth[0][POS_B] = -0.26;
        set_timing(p, 0, POS_A, 2, 0, 6); // 8-step quantized LFO wavetable sweep!
    }
    if i == 9 {
        p.live.knobs[SYNC_DEPTH] = 0.85;
        p.live.depth[ENV5][POS_A + 1] = 0.26;
    }
    if i == 4 {
        // Ice Cathedral: Chord Span opens the upper crystal table & reverb!
        p.live.depth[CHORD_SPAN][POS_B] = 0.42;
        p.live.depth[CHORD_SPAN][CUTOFF] = 0.18;
        p.live.depth[CHORD_SIZE][RES] = -0.16;
    }
    if i == 5 {
        p.live.knobs[GLIDE] = 0.16;
        p.live.depth[GLIDE_VELOCITY][POS_A] = 0.36;
    }

    p.live.depth[VELOCITY][CUTOFF] = 0.12;
    p.live.depth[VELOCITY][POS_A] = 0.16;
    p.live.depth[PRESSURE][CUTOFF] = 0.19;
    p.live.depth[PRESSURE][POS_A] = 0.22;
    p.live.depth[SLIDE][POS_B] = 0.36;
    p.live.depth[SLIDE][RES] = 0.18;
    p.live.depth[MOD_WHEEL][POS_A] = 0.32;
    p.live.depth[MOD_WHEEL][CUTOFF] = 0.18;
    p.live.depth[9][POS_A] = 0.34;
    p.live.depth[10][CUTOFF] = 0.24;
    p.live.depth[11][RES] = 0.22;
    p.live.depth[12][RELEASE] = 0.20;

    set_fx(&mut p.live.knobs, CHORUS, [0.22, 0.38, 0.46, 0.84, 0.12, if i == 3 { 0.12 } else { 0.34 }]);
    set_fx(&mut p.live.knobs, DELAY, [0.46, 0.38, 0.82, 0.38, 0.66, if i == 11 { 0.30 } else { 0.16 }]);
    set_fx(&mut p.live.knobs, REVERB, [if i == 4 { 0.90 } else { 0.64 }, if i == 4 { 0.88 } else { 0.62 }, 0.48, 0.92, 0.15, if i == 4 { 0.42 } else { 0.24 }]);

    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        let sd = &mut s.depth;
        match slot {
            1 => {
                sk[CUTOFF] -= 0.10;
                sk[POS_A] *= 0.4;
                sk[POS_B + 4] *= 0.5;
            }
            2 => {
                sk[POS_A] = (sk[POS_A] + 0.42).min(0.95);
                sk[CUTOFF] += 0.12;
                sk[stack(0) + 3] = 0.38; // spectral stretch
            }
            3 => {
                sk[POS_B + 1] = (sk[POS_B + 1] + 7. / 48.).min(1.);
                sd[0][POS_A] = 0.36;
                sk[effect(CHORUS) + 5] = 0.52;
            }
            _ => {
                sk[ATTACK] = ms(3.);
                sk[DECAY] = ms(320.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(95.);
            }
        }
    });
}

fn build_fairlight(p: &mut Program, i: usize) {
    p.setup.mode = if matches!(i, 0 | 7) { Mode::Legato } else { Mode::Poly };

    p.library.tables[0] = Some(if matches!(i, 0 | 2 | 4 | 7) { fairlight_breath() } else { ppg_glass() });
    p.library.tables[1] = Some(ppg_vocal());
    let clip = strike_clip();

    // A/B = sustained lush digital/analog body; C = crisp short transient (breath/chiff/bell/pizz)!
    match i {
        0 => {
            // Fairlight Breath lead: breathy wavetable + short Resynthesis chiff attack!
            set_osc(p, 0, Table, 0., 0.46, 0.50, 0.38);
            set_osc(p, 1, Sine, 12.03, 0.54, 0.24, 0.5);
            set_osc(p, 2, Resynthesis, 0., 0.5, 0.34, 0.5);
            p.library.clips[2] = Some(clip);
            p.live.knobs[scan(2) + 2] = 0.62;
            p.live.knobs[scan(2) + 5] = 0.72;
            set_all_adsr(&mut p.live.knobs, [42., 900., 0.82, 340.], [65., 1100., 0.72, 410.], [3., 115., 0., 48.], [3., 90., 0., 40.]);
        }
        1 => {
            // D-50 Fantasy Bell: crystalline Additive bell attack + warm Saw/Table pad!
            set_osc(p, 0, Saw, 0., 0.38, 0.40, 0.5);
            set_osc(p, 1, Table, 0.06, 0.62, 0.36, 0.24);
            set_osc(p, 2, Additive, 12.02, 0.5, 0.46, 0.5);
            p.live.knobs[additive(2)..additive(2) + 7].copy_from_slice(&[0.52, 0.55, 0.2, 0.32, 0.15, 0.35, 0.18]);
            set_all_adsr(&mut p.live.knobs, [160., 1800., 0.78, 920.], [210., 1900., 0.74, 1050.], [2., 840., 0., 480.], [2., 80., 0., 40.]);
        }
        2 => {
            // Bottle Chiff Pad: hollow pipe + short breath chiff!
            set_osc(p, 0, Table, 0., 0.42, 0.46, 0.18);
            set_osc(p, 1, Dsf, 12., 0.58, 0.26, 0.28);
            set_osc(p, 2, Noise, 0., 0.5, 0.34, 0.5);
            p.library.noise_color[2] = crate::assets::NoiseColor::Pink;
            p.live.knobs[SEND + 2] = 0.;
            p.live.knobs[FILTER_SENDS[1] + 2] = 1.;
            p.live.knobs[CUT2] = 0.62;
            p.live.knobs[MODE2] = 0.5;
            p.live.knobs[RES2] = 0.68;
            p.live.knobs[TRACK + 1] = 0.85;
            set_all_adsr(&mut p.live.knobs, [95., 1600., 0.80, 980.], [150., 1800., 0.72, 1100.], [2., 95., 0., 42.], [2., 80., 0., 40.]);
        }
        3 => {
            // Digital Pizz Pad: Sample pizz transient + warm evolving string bed!
            set_osc(p, 0, Saw, 0., 0.36, 0.38, 0.5);
            set_osc(p, 1, Table, 0.05, 0.64, 0.38, 0.42);
            set_osc(p, 2, Sample, 0., 0.5, 0.52, 0.5);
            p.library.clips[2] = Some(clip);
            // AmpOp::Multiply on Env 4 carves the sample strike cleanly!
            p.design.amp_routing.targets[3] = AmpTarget::OscC;
            p.design.amp_routing.ops[3] = AmpOp::Multiply;
            set_all_adsr(&mut p.live.knobs, [240., 1600., 0.82, 1100.], [320., 1800., 0.78, 1250.], [2., 420., 0., 140.], [2., 180., 0., 60.]);
        }
        4 => {
            // Fairlight Air Choir: iconic breathy vocal sample-feel choir!
            set_osc(p, 0, Table, 0., 0.42, 0.46, 0.52);
            set_osc(p, 1, Table, 0.07, 0.58, 0.42, 0.38);
            set_osc(p, 2, Dsf, 12.02, 0.5, 0.22, 0.42);
            set_all_adsr(&mut p.live.knobs, [180., 1800., 0.86, 1200.], [240., 2000., 0.82, 1400.], [45., 700., 0.32, 480.], [4., 180., 0., 80.]);
            p.live.knobs[AUX] = 0.045;
            p.design.input.aux_send = crate::input::AuxSendSource::Pink;
        }
        5 => {
            // Soundtrack Stack: lush fifth-tuned classic D-50 pad!
            set_osc(p, 0, Saw, 0., 0.36, 0.42, 0.5);
            set_osc(p, 1, Table, 7.03, 0.64, 0.36, 0.34);
            set_osc(p, 2, Dsf, 12.04, 0.5, 0.24, 0.36);
            set_voices(&mut p.live.knobs, 0, 3, 12., 0.72);
            set_all_adsr(&mut p.live.knobs, [220., 1800., 0.84, 1300.], [340., 2000., 0.80, 1450.], [90., 1200., 0.52, 900.], [4., 100., 0., 50.]);
        }
        6 => {
            // M1 Glass Piano: bright FM-like percussive attack + clean piano sustain!
            set_osc(p, 0, Table, 0., 0.45, 0.48, 0.36);
            set_osc(p, 1, Dsf, 0.03, 0.55, 0.34, 0.48);
            set_osc(p, 2, Additive, 12., 0.5, 0.32, 0.5);
            p.live.knobs[additive(2)..additive(2) + 7].copy_from_slice(&[0.62, 0.50, 0.08, 0.36, 0., 0.48, 0.06]);
            set_all_adsr(&mut p.live.knobs, [2., 2400., 0.14, 420.], [2., 1400., 0.06, 320.], [2., 220., 0., 95.], [2., 80., 0., 40.]);
        }
        7 => {
            // Crystal Panpipe: granular shimmer + breath chiff!
            set_osc(p, 0, Table, 0., 0.48, 0.50, 0.32);
            set_osc(p, 1, Sample, 12., 0.56, 0.28, 0.5);
            p.library.clips[1] = Some(clip);
            p.live.knobs[grain(1)] = 1.0;
            p.live.knobs[grain(1) + 2] = 0.28;
            p.live.knobs[grain(1) + 3] = 0.48;
            p.live.knobs[grain(1) + 9] = 0.88;
            set_osc(p, 2, Noise, 0., 0.5, 0.22, 0.5);
            p.library.noise_color[2] = crate::assets::NoiseColor::Pink;
            set_all_adsr(&mut p.live.knobs, [28., 900., 0.78, 380.], [80., 1200., 0.65, 520.], [2., 65., 0., 35.], [2., 60., 0., 35.]);
        }
        _ => {
            // Hybrid Brass Chiff: crisp digital chiff on warm analog brass!
            set_osc(p, 0, Saw, 0., 0.40, 0.44, 0.5);
            set_osc(p, 1, Saw, 0.07, 0.60, 0.38, 0.5);
            set_osc(p, 2, Table, 12., 0.5, 0.34, 0.56);
            set_all_adsr(&mut p.live.knobs, [36., 820., 0.80, 320.], [44., 880., 0.76, 340.], [2., 125., 0., 55.], [2., 90., 0., 40.]);
        }
    }

    set_core(&mut p.live.knobs, 0, CORE_SVF_12);
    p.live.knobs[CUTOFF] = if matches!(i, 1 | 6) { 0.62 } else { 0.48 };
    p.live.knobs[RES] = 0.22;
    p.live.knobs[TRACK] = 0.64;

    p.live.depth[AMP_SOURCES[2]][CUTOFF] = 0.20;
    p.live.depth[VELOCITY][POS_C + 4] = 0.24;
    p.live.depth[VELOCITY][CUTOFF] = 0.14;
    p.live.depth[PRESSURE][CUTOFF] = 0.20;
    p.live.depth[PRESSURE][POS_A] = 0.24;
    p.live.depth[SLIDE][POS_B] = 0.32;
    p.live.depth[SLIDE][RES] = 0.18;
    p.live.depth[MOD_WHEEL][CUTOFF] = 0.22;
    p.live.depth[MOD_WHEEL][POS_A] = 0.22;
    p.live.depth[CHORD_SPAN][effect(REVERB) + 5] = 0.18;
    p.live.depth[9][CUTOFF] = 0.24;
    p.live.depth[10][POS_C + 4] = 0.28;
    p.live.depth[11][POS_A] = 0.26;
    p.live.depth[12][RELEASE] = 0.22;

    p.design.chorus_mode = ChorusMode::AnalogI;
    set_fx(&mut p.live.knobs, CHORUS, [0.45, 0.52, 0.75, 0.92, 0., 0.38]);
    set_fx(&mut p.live.knobs, DELAY, [0.50, 0.42, 0.85, 0.38, 0.68, 0.22]);
    set_fx(&mut p.live.knobs, REVERB, [0.76, 0.74, 0.48, 0.94, 0.16, 0.34]);

    finish_expansion(p, PRESETS[12 + i], GAIN[12 + i], |slot, s| {
        let sk = &mut s.knobs;
        match slot {
            1 => {
                sk[CUTOFF] -= 0.10;
                sk[POS_C + 4] *= 0.25;
            }
            2 => {
                sk[CUTOFF] += 0.12;
                sk[POS_C + 4] = (sk[POS_C + 4] * 1.45).min(0.95);
            }
            3 => {
                sk[effect(REVERB) + 5] = (sk[effect(REVERB) + 5] + 0.16).min(0.65);
                sk[effect(CHORUS) + 5] = 0.5;
                sk[POS_B + 1] = (sk[POS_B + 1] + 0.08 / 48.).min(1.);
            }
            _ => {
                for a in ADSR {
                    sk[a] = ms(3.);
                    sk[a + 1] = ms(340.);
                    sk[a + 2] = 0.;
                    sk[a + 3] = ms(110.);
                }
            }
        }
    });
}

fn build_cz(p: &mut Program, i: usize) {
    p.setup.mode = match i {
        0 | 6 | 7 => Mode::Legato,
        _ => Mode::Poly,
    };

    let saw_pd = cz_saw_res();
    let pulse_pd = cz_pulse_res();
    p.library.tables[0] = Some(if i % 2 == 0 { saw_pd.clone() } else { pulse_pd.clone() });
    p.library.tables[1] = Some(if i % 2 == 0 { pulse_pd } else { saw_pd });

    let (sa, sb, pos_a, pos_b, warp, ring, adsr) = match i {
        0 => (-12., -12.05, 0.12, 0.22, 0.35, 0.0, [2., 460., 0.42, 95.]),
        1 => (0.,    0.06,  0.18, 0.26, 0.28, 0.0, [34., 780., 0.78, 280.]),
        2 => (0.,   12.02,  0.24, 0.32, 0.44, 0.0, [2., 620., 0.00, 110.]),
        3 => (0.,   19.12,  0.34, 0.48, 0.52, 0.62,[2., 2600., 0.00, 1100.]),
        4 => (0.,    0.09,  0.20, 0.30, 0.26, 0.0, [210., 1600., 0.84, 1150.]),
        5 => (0.,   12.00,  0.42, 0.36, 0.20, 0.0, [4., 420., 0.90, 95.]),
        6 => (0.,    0.07,  0.28, 0.40, 0.46, 0.14,[6., 640., 0.76, 210.]),
        7 => (-12.,  0.00,  0.14, 0.38, 0.50, 0.28,[2., 390., 0.00, 88.]),
        _ => (0.,   12.06,  0.16, 0.28, 0.32, 0.16,[340., 2200., 0.82, 1750.]),
    };

    set_osc(p, 0, Table, sa, 0.44, 0.52, pos_a);
    set_osc(p, 1, Table, sb, 0.56, 0.38, pos_b);
    p.live.knobs[stack(0) + 4] = warp; // Phase warp amplifies authentic CZ PD sweep!
    p.live.knobs[stack(1) + 4] = warp * 0.8;
    p.live.knobs[MATRIX_RING + 1] = ring;
    p.live.knobs[WET] = 0.28; // CZ synthesis is mostly filterless phase-distortion!
    p.live.knobs[CUTOFF] = 0.72;
    p.live.knobs[RES] = 0.18;
    set_all_adsr(&mut p.live.knobs, adsr, [adsr[0] * 1.15, adsr[1] * 0.9, adsr[2], adsr[3]], [2., 100., 0., 45.], [2., 90., 0., 40.]);

    // Authentic Casio CZ 8-stage DCW & DCO envelopes using ENV6, ENV7 & ENV8!
    // ENV6 = multi-stage DCW (Phase Distortion amount -> POS_A & Phase Warp)!
    set_curve_env(
        p,
        ENV6,
        &[
            (0.0, 0.0, 0.),
            (0.04, 1.0, -0.65),
            (0.18, 0.42, 0.35),
            (0.36, 0.72, -0.55),
            (0.68, 0.22, -0.3),
            (0.84, 0.18, 0.),
            (1.0, 0.0, 0.),
        ],
        if i == 8 { 6.5 } else if i == 3 { 2.6 } else { 0.85 },
        0,
        if matches!(i, 2 | 3 | 7) { 2 } else { 0 },
        5,
        1,
        false,
    );
    // ENV7 = Line 2 independent DCW contour -> POS_B!
    set_curve_env(
        p,
        ENV7,
        &[
            (0.0, 0.0, 0.),
            (0.10, 0.92, -0.5),
            (0.45, 0.34, -0.4),
            (0.80, 0.20, 0.),
            (1.0, 0.0, 0.),
        ],
        if i == 8 { 9.0 } else { 1.1 },
        0,
        if i == 8 { 1 } else { 0 },
        3,
        1,
        false,
    );
    // ENV8 = CZ Pitch Envelope (brief initial scoop or octave chirp)!
    set_curve_env(
        p,
        ENV8,
        &[(0.0, 0.0, 0.), (0.04, 1.0, -0.85), (0.20, 0.0, 0.), (1.0, 0.0, 0.)],
        0.24,
        0,
        2,
        2,
        1,
        false,
    );

    p.live.depth[ENV6][POS_A] = 0.68;
    p.live.depth[ENV6][stack(0) + 4] = 0.42;
    p.live.depth[ENV7][POS_B] = 0.58;
    p.live.depth[ENV8][POS_B + 1] = if matches!(i, 1 | 6 | 7) { 0.045 } else { 0.015 };
    set_via(p, ENV6, POS_A, VELOCITY);

    p.live.depth[VELOCITY][POS_A] = 0.22;
    p.live.depth[PRESSURE][POS_A] = 0.26;
    p.live.depth[PRESSURE][stack(0) + 4] = 0.22;
    p.live.depth[SLIDE][POS_B] = 0.34;
    p.live.depth[SLIDE][MATRIX_RING + 1] = 0.24;
    p.live.depth[MOD_WHEEL][POS_A] = 0.28;
    p.live.depth[MOD_WHEEL][POS_B] = 0.24;
    p.live.depth[9][POS_A] = 0.32;
    p.live.depth[10][POS_B] = 0.32;
    p.live.depth[11][stack(0) + 4] = 0.36;
    p.live.depth[12][RELEASE] = 0.22;

    if i == 6 {
        p.live.knobs[GLIDE] = 0.16;
        p.live.depth[GLIDE_VELOCITY][POS_A] = 0.32;
    }
    if i == 8 {
        set_fx(&mut p.live.knobs, PHASER, [0.18, 0.56, 0.48, 0.72, 0.42, 0.30]);
    }
    set_fx(&mut p.live.knobs, CHORUS, [0.24, 0.36, 0.45, 0.82, 0.10, if i == 0 { 0.14 } else { 0.32 }]);
    set_fx(&mut p.live.knobs, REVERB, [0.62, 0.60, 0.46, 0.90, 0.12, if i == 8 { 0.38 } else { 0.20 }]);

    finish_expansion(p, PRESETS[21 + i], GAIN[21 + i], |slot, s| {
        let sk = &mut s.knobs;
        let sd = &mut s.depth;
        match slot {
            1 => {
                sk[POS_A] *= 0.3;
                sk[POS_B] *= 0.3;
                sd[ENV6][POS_A] *= 0.45;
            }
            2 => {
                sk[POS_A] = (sk[POS_A] + 0.38).min(0.95);
                sk[stack(0) + 4] = (sk[stack(0) + 4] + 0.35).min(0.95);
                sk[MATRIX_RING + 1] = (sk[MATRIX_RING + 1] + 0.22).min(0.85);
            }
            3 => {
                sk[POS_B + 1] = (sk[POS_B + 1] + 0.08 / 48.).min(1.);
                sd[0][POS_A] = 0.26;
                sk[RATE_1] = hz(3.4);
                sk[effect(CHORUS) + 5] = 0.48;
            }
            _ => {
                sk[ATTACK] = ms(2.);
                sk[DECAY] = ms(260.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(85.);
            }
        }
    });
}
