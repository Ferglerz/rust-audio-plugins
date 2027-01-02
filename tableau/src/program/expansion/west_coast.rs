//! SH-101, ARP 2600/Odyssey & Buchla 200 West Coast bank (30 presets).
use super::helpers::*;
use crate::{
    assets::{NoiseColor, Source::*},
    effects::{ChorusMode, CHORUS, DELAY, PHASER, REVERB},
    patch::*,
    performance::{GlideMode, Mode, Priority},
    program::{Program, ShippedPreset},
    studio::{CORE_CASCADE_24, CORE_IR3109, CORE_SEM, CORE_SVF_12},
};

const fn wc(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "SH-101, Arp & Buchla",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    // 0..10 SH-101
    wc("101 Liquid Bass",     &["Bass"],                 ["Liquid", "Sub", "Acid", "Glide", "Pluck"]),
    wc("101 Sub Octave",      &["Bass"],                 ["Octave", "Round", "Drive", "Wide", "Punch"]),
    wc("101 PWM Funk",        &["Bass", "Expressive"],   ["Funk", "Warm", "Quack", "Sweep", "Snap"]),
    wc("101 Acid Arp",        &["Seq", "Bass"],          ["Arp", "Soft", "Reso", "Pulse", "Short"]),
    wc("101 Rubber Pluck",    &["Pluck", "Bass"],        ["Rubber", "Muted", "Bright", "Bounce", "Damp"]),
    wc("101 Whistle Lead",    &["Lead", "Expressive"],   ["Whistle", "Pure", "Edge", "Vibrato", "Pipe"]),
    wc("101 Sync Zap",        &["FX", "Lead"],           ["Zap", "Soft", "Laser", "Sweep", "Blip"]),
    wc("101 Noise Perc",      &["Percussion", "FX"],     ["Perc", "Brush", "Crack", "Echo", "Click"]),
    wc("101 Warm Chords",     &["Keys", "Pad"],          ["Warm", "Dry", "Chorus", "Swell", "Stab"]),
    wc("101 Glide Sub",       &["Bass", "Expressive"],   ["Sub", "Deep", "Growl", "Slide", "Tight"]),
    // 10..20 ARP 2600 & Odyssey
    wc("Odyssey Sync Tear",   &["Lead", "Expressive"],   ["Tear", "Calm", "Rip", "Fifth", "Snap"]),
    wc("2600 Ring Droid",     &["FX", "Seq"],            ["Droid", "Idle", "Talk", "Chatter", "Beep"]),
    wc("ARP Funk Bass",       &["Bass"],                 ["Funk", "Round", "Slap", "Sync", "Mute"]),
    wc("2600 S&H Matrix",     &["Seq", "FX"],            ["Matrix", "Slow", "Jump", "Lag", "Ping"]),
    wc("Odyssey Duophonic",   &["Lead", "Keys"],         ["Duo", "Soft", "Bite", "Fifths", "Chop"]),
    wc("2600 Spring Clave",   &["Percussion", "Bell"],   ["Clave", "Wood", "Metal", "Spring", "Tick"]),
    wc("ARP Crisp Brass",     &["Brass", "Keys"],        ["Brass", "Cup", "Blare", "Wide", "Stab"]),
    wc("2600 Lag Sweep",      &["Pad", "Texture"],       ["Lag", "Haze", "Rise", "Drift", "Still"]),
    wc("Odyssey Pitch Zap",   &["FX", "Bass"],           ["Zap", "Sub", "Dive", "Scream", "Pop"]),
    wc("2600 Noise Surf",     &["FX", "Texture"],        ["Surf", "Mist", "Wave", "Storm", "Ebb"]),
    // 20..30 Buchla 200 West Coast
    wc("Buchla Bongo LPG",    &["Percussion", "Pluck"],  ["Bongo", "Skin", "Fold", "Vactrol", "Tap"]),
    wc("West Coast Folder",   &["Lead", "Expressive"],   ["Fold", "Sine", "Overtone", "FM", "Pluck"]),
    wc("Vactrol Pluck",       &["Pluck", "Expressive"],  ["Vactrol", "Soft", "Bell", "Ring", "Damp"]),
    wc("Complex Osc FM",      &["Bass", "Lead"],         ["Complex", "Pure", "Index", "Metal", "Snap"]),
    wc("Source of Chaos",     &["Seq", "Texture"],       ["Chaos", "Calm", "Step", "Smooth", "Burst"]),
    wc("Krell Self-Patch",    &["Texture", "FX"],        ["Krell", "Slow", "Bloom", "Drift", "Ping"]),
    wc("Folded Marimba",      &["Pluck", "Bell"],        ["Marimba", "Wood", "Fold", "Echo", "Mute"]),
    wc("Buchla Low Pass Gate",&["Keys", "Pluck"],        ["LPG", "Warm", "Strike", "Swell", "Short"]),
    wc("Timbre Fold Pad",     &["Pad", "Texture"],       ["Pad", "Veil", "Harmonic", "Prism", "Slow"]),
    wc("Uncertainty Drone",   &["Pad", "Deep", "Texture"],["Drone", "Still", "Wander", "Fold", "Void"]),
];

#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    1.02, 0.51, 0.789, 1.22, 1.32, 0.611, 1.7, 2.69, 2.25, 0.622,
    0.8, 0.596, 1.79, 0.641, 0.626, 3.19, 0.684, 1.08, 1.14, 2.07,
    1.72, 1.22, 1.44, 1.16, 1.09, 1.08, 1.46, 1.92, 3.58, 1.06,
];

pub(super) fn build(p: &mut Program, i: usize) {
    if i < 10 {
        build_101(p, i);
    } else if i < 20 {
        build_arp(p, i - 10);
    } else {
        build_buchla(p, i - 20);
    }
}

fn build_101(p: &mut Program, i: usize) {
    p.setup.mode = match i {
        8 => Mode::Poly,
        0 | 2 | 5 | 9 => Mode::Legato,
        _ => Mode::Mono,
    };
    p.setup.priority = Priority::Low;
    p.setup.glide_mode = GlideMode::Rate;

    // SH-101 single DCO: Saw+Pulse via WAVE_X + square Sub via LOWER[0]
    let (wave_x, semi, sub_amt, sub_shift, pw, cut, res, env_d, adsr, glide) = match i {
        0 => (0.25, -12., 0.55, 0.5, 0.44, 0.25, 0.56, 0.44, [2., 420., 0.35, 95.], 0.14),
        1 => (0.75, -12., 0.85, 1.0, 0.50, 0.22, 0.28, 0.36, [2., 580., 0.68, 110.], 0.08),
        2 => (0.85, -12., 0.45, 0.5, 0.32, 0.27, 0.62, 0.48, [3., 340., 0.22, 78.], 0.16),
        3 => (0.40, -12., 0.60, 0.5, 0.28, 0.23, 0.69, 0.50, [2., 260., 0.12, 68.], 0.00),
        4 => (0.55, -12., 0.40, 0.5, 0.38, 0.21, 0.64, 0.52, [2., 390., 0.00, 90.], 0.00),
        5 => (0.95, 12., 0.00, 0.5, 0.50, 0.46, 0.84, 0.18, [18., 620., 0.84, 210.], 0.22),
        6 => (0.00, 0., 0.25, 0.5, 0.50, 0.34, 0.78, 0.54, [2., 210., 0.08, 95.], 0.00),
        7 => (0.60, 0., 0.00, 0.5, 0.50, 0.52, 0.68, 0.42, [2., 140., 0.00, 55.], 0.00),
        8 => (0.48, 0., 0.32, 0.5, 0.41, 0.38, 0.26, 0.32, [22., 760., 0.64, 380.], 0.00),
        _ => (0.15, -12., 0.78, 0.5, 0.50, 0.20, 0.42, 0.34, [4., 650., 0.76, 140.], 0.26),
    };

    set_osc(p, 0, Saw, semi, 0.5, 0.58, pw);
    p.live.knobs[WAVE_X[0]] = wave_x;
    p.live.knobs[LOWER[0][0]] = sub_amt;
    p.live.knobs[LOWER[0][1]] = 1.0; // square sub
    p.live.knobs[LOWER[0][2]] = sub_shift; // 0.5 = -1 oct, 1.0 = -2 oct

    if i == 7 {
        set_osc(p, 1, Noise, 0., 0.5, 0.46, 0.5);
        p.library.noise_color[1] = NoiseColor::White;
    } else if i == 6 {
        set_osc(p, 1, Saw, -12., 0.5, 0.0, 0.5); // silent sync master -> fixed track enforced
        p.live.knobs[SYNC_DEPTH] = 0.88;
    }

    set_core(&mut p.live.knobs, 0, CORE_IR3109);
    p.live.knobs[CUTOFF] = cut;
    p.live.knobs[RES] = res;
    p.live.knobs[TRACK] = if i == 5 { 1.0 } else { 0.54 };
    p.live.knobs[GLIDE] = glide;
    set_all_adsr(&mut p.live.knobs, adsr, adsr, [2., 90., 0., 45.], [2., 80., 0., 40.]);

    set_curve_env(
        p,
        ENV5,
        &[(0., 0., 0.), (0.02, 1., -0.75), (0.45, 0.15, -0.3), (0.85, 0.05, 0.), (1., 0., 0.)],
        (adsr[1] * 1.1) / 1000.,
        0,
        if i == 4 || i == 7 { 2 } else { 0 },
        3,
        1,
        false,
    );
    p.live.depth[ENV5][CUTOFF] = env_d;
    if i == 6 || i == 7 {
        p.live.depth[ENV5][POS_A + 1] = 0.38;
    }

    // SH-101 bender (Pitch Wheel) routed to cutoff & PWM + Glide Velocity!
    p.live.depth[PITCH_WHEEL][CUTOFF] = 0.28;
    p.live.depth[PITCH_WHEEL][POS_A] = 0.24;
    if glide > 0. {
        p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.28;
        p.live.depth[GLIDE_VELOCITY][RES] = 0.14;
    }
    if i == 3 {
        p.design.lfos[0].division = 3; // 1/8
        p.live.depth[0][CUTOFF] = 0.24;
        p.live.depth[0][POS_A] = 0.22;
    } else {
        p.live.knobs[RATE_1] = hz(5.4);
        p.live.depth[0][POS_A + 1] = 0.14 / 48.;
        set_via(p, 0, POS_A + 1, MOD_WHEEL);
    }
    p.live.depth[MOD_WHEEL][CUTOFF] = 0.18;
    p.live.depth[VELOCITY][CUTOFF] = 0.11;
    p.live.depth[PRESSURE][CUTOFF] = 0.18;
    p.live.depth[SLIDE][POS_A] = -0.25;
    p.live.depth[SLIDE][RES] = 0.20;
    p.live.depth[9][CUTOFF] = 0.24;
    p.live.depth[10][LOWER[0][0]] = 0.36;
    p.live.depth[11][RES] = 0.22;
    p.live.depth[12][RELEASE] = 0.20;

    if i == 8 {
        p.design.chorus_mode = ChorusMode::AnalogI;
        set_fx(&mut p.live.knobs, CHORUS, [0.5, 0.5, 0.75, 0.9, 0., 0.42]);
        set_fx(&mut p.live.knobs, REVERB, [0.58, 0.54, 0.5, 0.88, 0.12, 0.22]);
    } else if matches!(i, 5 | 6 | 7) {
        set_fx(&mut p.live.knobs, DELAY, [0.43, 0.36, 0.78, 0.35, 0.65, 0.22]);
    }

    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        let sd = &mut s.depth;
        match slot {
            1 => {
                sk[CUTOFF] -= 0.08;
                sk[RES] *= 0.55;
                sk[LOWER[0][0]] = (sk[LOWER[0][0]] + 0.24).min(1.);
            }
            2 => {
                sk[CUTOFF] += 0.12;
                sk[RES] = (sk[RES] + 0.16).min(0.95);
                sk[DRIVE_A] = 0.34;
                sd[ENV5][CUTOFF] += 0.14;
            }
            3 => {
                sk[GLIDE] = (sk[GLIDE] + 0.16).min(0.55);
                sd[1][POS_A] = 0.28;
                sk[RATE_2] = hz(2.6);
                set_fx(sk, CHORUS, [0.5, 0.55, 0.75, 0.92, 0., 0.38]);
            }
            _ => {
                sk[DECAY] = ms(230.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(55.);
                sd[ENV5][CUTOFF] += 0.16;
            }
        }
    });
}

fn build_arp(p: &mut Program, i: usize) {
    p.setup.mode = match i {
        6 | 7 => Mode::Poly,
        0 | 4 | 9 => Mode::Legato,
        _ => Mode::Mono,
    };

    #[rustfmt::skip]
    let (a, b, sa, sb, la, lb, cut, res, core, sync, ring, adsr) = match i {
        0 => (Saw, Saw,         5.,  0., 0.46, 0.30, 0.48, 0.36, CORE_CASCADE_24, 1.0, 0.0, [4., 620., 0.78, 175.]),
        1 => (Sine, Pulse,      0., 14., 0.42, 0.32, 0.58, 0.44, CORE_SEM,        0.0, 0.82,[3., 480., 0.65, 140.]),
        2 => (Saw, Pulse,     -12.,-12., 0.46, 0.34, 0.24, 0.48, CORE_CASCADE_24, 0.0, 0.0, [2., 440., 0.28, 82.]),
        3 => (Pulse, Saw,       0.,  7., 0.40, 0.32, 0.42, 0.64, CORE_SEM,        0.0, 0.22,[6., 520., 0.76, 220.]),
        4 => (Saw, Pulse,       0.,  7., 0.42, 0.38, 0.46, 0.32, CORE_CASCADE_24, 0.0, 0.0, [5., 680., 0.74, 210.]),
        5 => (Sine, Triangle,  12., 21.3,0.44, 0.30, 0.66, 0.52, CORE_SEM,        0.0, 0.55,[2., 160., 0.00, 62.]),
        6 => (Saw, Saw,         0.,  0.07,0.44,0.38, 0.30, 0.24, CORE_CASCADE_24, 0.0, 0.0, [28., 740., 0.76, 260.]),
        7 => (Triangle, Pulse,  0., 12., 0.42, 0.30, 0.36, 0.54, CORE_SEM,        0.0, 0.0, [240.,1400.,0.82, 950.]),
        8 => (Saw, Triangle,    0.,-12., 0.44, 0.32, 0.38, 0.68, CORE_CASCADE_24, 0.65,0.28,[2., 280., 0.14, 95.]),
        _ => (Noise, Sine,      0.,-12., 0.52, 0.22, 0.34, 0.62, CORE_SEM,        0.0, 0.0, [340.,2100.,0.84,1350.]),
    };

    set_osc(p, 0, a, sa, 0.46, la, 0.36);
    set_osc(p, 1, b, sb, 0.54, lb, 0.42);
    if i == 9 {
        p.library.noise_color[0] = NoiseColor::Brown;
    }
    set_core(&mut p.live.knobs, 0, core);
    p.live.knobs[CUTOFF] = cut;
    p.live.knobs[RES] = res;
    p.live.knobs[TRACK] = 0.58;
    p.live.knobs[SYNC_DEPTH] = sync;
    p.live.knobs[MATRIX_RING + 1] = ring;
    set_all_adsr(&mut p.live.knobs, adsr, adsr, [2., 140., 0., 60.], [2., 120., 0., 50.]);

    set_curve_env(
        p,
        ENV5,
        &[(0., 0., 0.), (0.04, 1., -0.7), (0.4, 0.22, -0.35), (0.85, 0.1, 0.), (1., 0., 0.)],
        0.52,
        0,
        if i == 5 { 2 } else { 0 },
        3,
        1,
        false,
    );
    p.live.depth[ENV5][CUTOFF] = 0.34;
    if sync > 0. {
        p.live.depth[ENV5][POS_A + 1] = 0.32;
        p.live.depth[SLIDE][POS_A + 1] = 0.28;
        p.live.depth[GLIDE_VELOCITY][POS_A + 1] = 0.24;
        p.live.knobs[GLIDE] = 0.17;
    }

    // 2600 Voltage Processor / S&H / Lag modules!
    match i {
        1 | 3 => {
            p.live.knobs[RANDOM] = hz(if i == 1 { 9.2 } else { 5.8 });
            p.live.depth[7][POS_B + 1] = 0.32;
            p.live.depth[7][CUTOFF] = 0.28;
            // S&H through Macro 1 Lag processor for dual stepped + slewed voltage!
            set_math(&mut p.live.knobs, 0, OP_LAG, 7, 0, 0.5, 0.35, 0., 0.15);
            p.live.depth[9][CUTOFF] = 0.24;
            p.live.depth[9][MATRIX_RING + 1] = 0.24;
        }
        7 | 9 => {
            p.live.knobs[RANDOM + 1] = hz(0.55);
            p.live.depth[8][CUTOFF] = 0.26;
            p.live.depth[8][RES] = 0.18;
            set_math(&mut p.live.knobs, 0, OP_SLEW, 7, 0, 0.4, 0.62, 0., 0.2);
            p.live.depth[9][POS_B] = 0.32;
            set_fx(&mut p.live.knobs, PHASER, [0.18, 0.52, 0.44, 0.65, 0.45, 0.32]);
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.52, 0.9, 0.16, 0.34]);
        }
        5 => {
            set_fx(&mut p.live.knobs, DELAY, [0.18, 0.62, 0.7, 0.42, 0.52, 0.34]); // metallic spring bounce!
            set_fx(&mut p.live.knobs, REVERB, [0.38, 0.48, 0.32, 0.7, 0.08, 0.26]);
        }
        8 => {
            p.live.depth[ENV5][POS_A + 1] = 0.46;
            p.live.depth[PITCH_WHEEL][MATRIX_RING + 1] = 0.36;
        }
        _ => {
            p.live.knobs[RATE_1] = hz(5.8);
            p.live.depth[0][POS_A + 1] = 0.16 / 48.;
            set_via(p, 0, POS_A + 1, MOD_WHEEL);
            set_fx(&mut p.live.knobs, DELAY, [0.44, 0.30, 0.75, 0.35, 0.65, 0.18]);
        }
    }

    p.live.depth[MOD_WHEEL][CUTOFF] = 0.20;
    p.live.depth[VELOCITY][CUTOFF] = 0.12;
    p.live.depth[PRESSURE][CUTOFF] = 0.18;
    p.live.depth[SLIDE][RES] = 0.22;
    p.live.depth[10][RES] = 0.22;
    p.live.depth[11][MATRIX_RING + 1] = 0.26;
    p.live.depth[12][RELEASE] = 0.22;

    finish_expansion(p, PRESETS[10 + i], GAIN[10 + i], |slot, s| {
        let sk = &mut s.knobs;
        let sd = &mut s.depth;
        match slot {
            1 => {
                sk[CUTOFF] -= 0.10;
                sk[MATRIX_RING + 1] *= 0.35;
                sk[RES] *= 0.6;
            }
            2 => {
                sk[CUTOFF] += 0.12;
                sk[DRIVE_A] = 0.32;
                sk[MATRIX_RING + 1] = (sk[MATRIX_RING + 1] + 0.25).min(0.95);
            }
            3 => {
                sk[POS_B + 1] = (sk[POS_B + 1] + 7. / 48.).min(1.);
                sd[0][CUTOFF] = 0.18;
                sk[RATE_1] = hz(3.8);
            }
            _ => {
                sk[DECAY] = ms(210.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(65.);
                sd[ENV5][CUTOFF] += 0.18;
            }
        }
    });
}

fn build_buchla(p: &mut Program, i: usize) {
    p.setup.mode = match i {
        0 | 1 | 3 => Mode::Legato,
        _ => Mode::Poly,
    };

    // Complex Oscillator + Buchla Wavefolder + Vactrol LPG!
    let (use_table, semi_a, semi_b, fm, fold_amt, cut, res, lpg_ms, sustain) = match i {
        0 => (false, -5., 7.0, 0.34, 0.58, 0.22, 0.34, 240., 0.00),
        1 => (true,   0., 12., 0.26, 0.72, 0.38, 0.24, 520., 0.68),
        2 => (false,  0., 19., 0.42, 0.64, 0.26, 0.28, 480., 0.00),
        3 => (false,-12.,  7., 0.62, 0.54, 0.34, 0.22, 420., 0.54),
        4 => (true,   0., 14.3,0.48, 0.62, 0.36, 0.42, 680., 0.64),
        5 => (true,   0., 19.2,0.44, 0.56, 0.32, 0.38, 920., 0.72),
        6 => (false,  0., 24., 0.38, 0.66, 0.30, 0.32, 340., 0.00),
        7 => (true,   0.,  7., 0.22, 0.48, 0.24, 0.26, 560., 0.00),
        8 => (true,   0., 12., 0.18, 0.52, 0.36, 0.20, 2400.,0.82),
        _ => (true, -12.,  7., 0.24, 0.46, 0.28, 0.24, 3800.,0.88),
    };

    if use_table {
        p.library.tables[0] = Some(buchla_fold());
        set_osc(p, 0, Table, semi_a, 0.48, 0.58, 0.28);
    } else {
        set_osc(p, 0, Sine, semi_a, 0.48, 0.58, 0.5);
    }
    // Oscillator B as West Coast modulation oscillator (silent or subtle parallel harmonic).
    let b_level = if matches!(i, 4 | 5 | 8 | 9) { 0.24 } else { 0.0 };
    set_osc(p, 1, Sine, semi_b, 0.56, b_level, 0.5);

    // Pure wavefolding on Osc A!
    p.live.knobs[DRIVE_A] = fold_amt;
    p.live.knobs[DRIVE_A + 1] = 1.0; // Fold corner
    p.live.knobs[curve_y(DRIVE_A)] = 1.0; // direct Soft-to-Fold bridge
    p.live.knobs[MATRIX_FM + 1] = fm;
    p.live.knobs[NETWORK + 1] = fm * 0.42;

    // 12 dB SVF vactrol LPG response!
    set_core(&mut p.live.knobs, 0, CORE_SVF_12);
    p.live.knobs[CUTOFF] = cut;
    p.live.knobs[RES] = res;
    p.live.knobs[TRACK] = 0.62;

    let atk = if i >= 8 { 750. + (i - 8) as f32 * 950. } else { 2. };
    let rel = if i >= 8 { 3200. } else { (lpg_ms * 0.72_f32).max(110.) };
    set_all_adsr(&mut p.live.knobs,
        [atk, lpg_ms, sustain, rel],
        [atk * 1.4, lpg_ms * 1.2, sustain * 0.8, rel * 1.1],
        [2., 120., 0., 50.],
        [2., 90., 0., 40.],
    );

    // Vactrol strike envelope (Env 6) with ASYMMETRIC TIMING fall persistence!
    // Fast rise (3 ms) + organic vactrol tail (200-800 ms)!
    set_curve_env(
        p,
        ENV6,
        &[(0., 0., 0.), (0.04, 1., -0.82), (0.35, 0.12, -0.5), (1., 0., 0.)],
        (lpg_ms / 1000.).clamp(0.18, 2.5),
        0,
        if sustain == 0. { 2 } else { 0 },
        2,
        1,
        false,
    );
    p.live.depth[ENV6][CUTOFF] = 0.44;
    p.live.depth[ENV6][DRIVE_A] = 0.34;
    p.live.depth[ENV6][MATRIX_FM + 1] = 0.28;
    set_timing(p, ENV6, CUTOFF, 2, 9, 0); // 3ms rise, 400ms vactrol fall persistence!
    set_timing(p, ENV6, DRIVE_A, 2, 8, 0); // 3ms rise, 200ms wavefolder ring!

    if i == 0 {
        // Buchla Bongo pitch drop via Env 7!
        set_curve_env(
            p,
            ENV7,
            &[(0., 0., 0.), (0.03, 1., -0.9), (0.3, 0.05, 0.), (1., 0., 0.)],
            0.12,
            0,
            2,
            2,
            1,
            false,
        );
        p.live.depth[ENV7][POS_A + 1] = 0.28;
        p.live.knobs[BODY] = 0.24;
        p.live.knobs[225] = 4. / 6.; // Membrane
        p.live.knobs[226] = 0.65;
        p.live.knobs[228] = 0.34;
    }

    // Source of Uncertainty (Sample & Hold + Smooth + Formula / Math)!
    if matches!(i, 4 | 5 | 9) {
        p.live.knobs[RANDOM] = hz(if i == 5 { 3.2 } else if i == 4 { 6.0 } else { 0.35 });
        p.live.knobs[RANDOM + 1] = hz(if i == 9 { 0.14 } else { 0.9 });
        p.live.depth[7][POS_A] = 0.38;
        p.live.depth[7][MATRIX_FM + 1] = 0.30;
        p.live.depth[8][CUTOFF] = 0.24;
        p.live.depth[8][DRIVE_A] = 0.26;
        // Krell self-modulating Env 7 loop with keytracking!
        set_curve_env(
            p,
            ENV7,
            &[(0., 0., 0.), (0.15, 1., -0.6), (0.55, 0.2, 0.3), (0.85, 0.7, -0.5), (1., 0., 0.)],
            if i == 9 { 18.0 } else { 2.4 },
            0,
            1,
            3,
            1,
            i == 5,
        );
        p.live.depth[ENV7][CUTOFF] = 0.24;
        p.live.depth[ENV7][POS_A] = 0.32;
        if i == 9 {
            // Long-period formula swell for Uncertainty Drone!
            set_formula(p, 0, period_rate(22.), false, "t", None);
            set_formula(p, 1, period_rate(16.5), false, "0.5-0.5*cos(t-m3)", None);
            p.live.depth[12][CUTOFF] = 0.22;
            p.live.depth[12][DRIVE_A] = 0.32;
            p.live.depth[12][POS_A] = 0.45;
        }
    }

    if i == 1 || i == 3 {
        p.live.knobs[GLIDE] = 0.18;
        p.live.depth[GLIDE_VELOCITY][DRIVE_A] = 0.32;
        p.live.depth[GLIDE_VELOCITY][MATRIX_FM + 1] = 0.24;
    }

    p.live.depth[VELOCITY][DRIVE_A] = 0.26;
    p.live.depth[VELOCITY][CUTOFF] = 0.18;
    p.live.depth[PRESSURE][DRIVE_A] = 0.30;
    p.live.depth[PRESSURE][CUTOFF] = 0.20;
    p.live.depth[SLIDE][MATRIX_FM + 1] = 0.32;
    p.live.depth[SLIDE][POS_A] = 0.34;
    p.live.depth[MOD_WHEEL][DRIVE_A] = 0.30;
    p.live.depth[MOD_WHEEL][CUTOFF] = 0.18;
    p.live.depth[9][DRIVE_A] = 0.34;
    p.live.depth[10][MATRIX_FM + 1] = 0.30;
    p.live.depth[11][CUTOFF] = 0.24;
    if i != 9 {
        p.live.depth[12][RELEASE] = 0.22;
    }

    set_fx(&mut p.live.knobs, DELAY, [0.48, 0.42, 0.84, 0.36, 0.62, if i >= 8 { 0.24 } else { 0.18 }]);
    set_fx(&mut p.live.knobs, REVERB, [if i >= 8 { 0.88 } else { 0.56 }, if i >= 8 { 0.86 } else { 0.54 }, 0.48, 0.92, 0.14, if i >= 8 { 0.40 } else { 0.20 }]);
    if i == 8 {
        set_fx(&mut p.live.knobs, CHORUS, [0.16, 0.32, 0.48, 0.85, 0.12, 0.28]);
    }

    finish_expansion(p, PRESETS[20 + i], GAIN[20 + i], |slot, s| {
        let sk = &mut s.knobs;
        let sd = &mut s.depth;
        match slot {
            1 => {
                sk[DRIVE_A] *= 0.25;
                sk[MATRIX_FM + 1] *= 0.3;
                sk[CUTOFF] -= 0.06;
            }
            2 => {
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.28).min(0.98);
                sk[MATRIX_FM + 1] = (sk[MATRIX_FM + 1] + 0.22).min(0.9);
                sk[CUTOFF] += 0.12;
            }
            3 => {
                sk[POS_B + 1] = (sk[POS_B + 1] + 7. / 48.).min(1.);
                sd[8][DRIVE_A] = 0.26;
                sk[effect(REVERB) + 5] = (sk[effect(REVERB) + 5] + 0.14).min(0.65);
            }
            _ => {
                sk[ATTACK] = ms(2.);
                sk[DECAY] = ms(190.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(75.);
                sd[ENV6][DRIVE_A] += 0.24;
            }
        }
    });
}
