//! Micro & Transients bank (30 presets): short time-domain sound design (1 ms – 250 ms).
//! Micro-envelopes, audio-rate attack bursts, waveguide pings, crackle impulses,
//! AmpOp::Multiply carving, multi-bounce physics, and sub-30 ms micro-grains.
use super::helpers::*;
use crate::{
    assets::{NoiseColor, Source::*},
    effects::{DELAY, FLANGER, REVERB},
    modulation::{AmpOp, AmpTarget},
    patch::*,
    program::{Program, ShippedPreset},
    studio::{
        CORE_BANK, CORE_COMB_MINUS, CORE_COMB_PLUS, CORE_DIODE, CORE_FORMANT, CORE_K35, CORE_PIPE,
        CORE_STRING, CORE_SVF_12,
    },
};

const fn micro(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Micro & Transients",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    micro("Audio-Rate Snap",     &["Pluck", "FX"],          ["Snap", "Pure", "Burst", "Echo", "Click"]),
    micro("Crackle Needle",      &["Pluck", "Percussion"],  ["Needle", "Soft", "Spark", "Wire", "Tick"]),
    micro("Double Flam Pluck",   &["Pluck", "Percussion"],  ["Flam", "Single", "Wide", "Bounce", "Damp"]),
    micro("Ping Pong Recoil",    &["Percussion", "FX"],     ["Recoil", "Slow", "Fast", "Glass", "Stop"]),
    micro("Micro Grain Shatter", &["FX", "Hybrid"],         ["Shatter", "Fine", "Reverse", "Cloud", "Shard"]),
    micro("Hydro Droplet",       &["FX", "Pluck"],          ["Drop", "Deep", "High", "Ripple", "Blip"]),
    micro("Ceramic Clicks",      &["Percussion"],           ["Ceramic", "Clay", "Porcelain", "Room", "Tap"]),
    micro("Taut Wire Whip",      &["Pluck", "FX"],          ["Whip", "Slack", "Steel", "Twang", "Snap"]),
    micro("Ice Fracture",        &["FX", "Percussion"],     ["Ice", "Crack", "Splinter", "Cave", "Shard"]),
    micro("Ferrofluid Pop",      &["FX", "Bass"],           ["Pop", "Sub", "Magnet", "Audio FM", "Snap"]),
    micro("Zipper Teeth",        &["FX", "Seq"],            ["Zipper", "Fine", "Coarse", "Fast", "Snag"]),
    micro("Sonar Micro Ping",    &["Bell", "FX"],           ["Sonar", "Soft", "Steel", "Depth", "Ping"]),
    micro("Rubber Snap Bass",    &["Bass", "Pluck"],        ["Rubber", "Soft", "Fold", "Elastic", "Mute"]),
    micro("Woodpecker Tap",      &["Percussion"],           ["Tap", "Single", "Roll", "Hollow", "Knock"]),
    micro("Pneumatic Valve",     &["FX", "Percussion"],     ["Valve", "Soft", "Hiss", "Clank", "Shut"]),
    micro("Glitch Micro Bell",   &["Bell", "FX"],           ["Glitch", "Calm", "Scatter", "Echo", "Blip"]),
    micro("Karplus Glass Pin",   &["Pluck", "Bell"],        ["Pin", "Damp", "Ring", "Steel", "Tick"]),
    micro("Spring Recoil",       &["FX", "Pluck"],          ["Spring", "Tight", "Boing", "Metal", "Snap"]),
    micro("Electrostatic Spark", &["FX", "Percussion"],     ["Spark", "Hiss", "Arc", "Static", "Zap"]),
    micro("Bamboo Clack",        &["Percussion"],           ["Clack", "Soft", "Dry", "Hollow", "Double"]),
    micro("Ratchet Micro Arp",   &["Seq", "Percussion"],    ["Ratchet", "Slow", "Tight", "Echo", "Blip"]),
    micro("Folded Click Perc",   &["Percussion", "FX"],     ["Click", "Sine", "Fold", "Ring", "Pop"]),
    micro("Resonant Bubble",     &["FX", "Seq"],            ["Bubble", "Low", "High", "Foam", "Pop"]),
    micro("Switchboard Relay",   &["Percussion", "FX"],     ["Relay", "Soft", "Double", "Metal", "Snap"]),
    micro("Laser Dart",          &["FX", "Lead"],           ["Dart", "Short", "Sync", "Beam", "Zap"]),
    micro("Micro Formant Spit",  &["Percussion", "FX"],     ["Spit", "Low", "Vowel", "Chatter", "Pop"]),
    micro("Shiver Chime",        &["Bell", "Pluck"],        ["Shiver", "Pure", "Ring", "Shimmer", "Tap"]),
    micro("Sub Kick Click",      &["Percussion", "Bass"],   ["Kick", "Felt", "Chirp", "Boom", "Click"]),
    micro("Velcro Tear",         &["FX", "Texture"],        ["Tear", "Fine", "Rip", "Step", "Snap"]),
    micro("Clock Escapement",    &["Percussion", "Seq"],    ["Tick", "Wood", "Brass", "Fast", "Tock"]),
];

#[expect(clippy::approx_constant, reason = "3.14 is a preset gain, independent of pi")]
#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    0.75, 0.876, 0.714, 0.408, 4.85, 1.28, 3.25, 0.683, 2.64, 1.81,
    1.64, 4.34, 0.824, 1.39, 6.0, 1.01, 1.26, 1.15, 5.53, 2.82,
    3.14, 1.34, 2.61, 2.35, 1.42, 3.02, 1.71, 0.846, 2.75, 0.781,
];

pub(super) fn build(p: &mut Program, i: usize) {
    let chirp = micro_chirp();

    match i {
        0 => {
            // Audio-Rate Snap: 18 ms Env 6 burst opens audio-rate FM into pure sine!
            set_osc(p, 0, Sine, 0., 0.5, 0.56, 0.5);
            set_osc(p, 1, Triangle, 19., 0.5, 0.16, 0.5);
            p.live.knobs[AUDIO] = audio_rate_for(310.);
            set_curve_env(p, ENV6, &[(0., 1., -0.9), (0.35, 0.08, -0.5), (1., 0., 0.)], 0.045, 0, 2, 1, 1, false);
            p.live.depth[0][DRIVE_A] = 0.72;
            p.live.depth[0][MATRIX_FM + 1] = 0.65;
            set_via(p, 0, DRIVE_A, ENV6);
            set_via(p, 0, MATRIX_FM + 1, ENV6);
            set_all_adsr(&mut p.live.knobs, [2., 320., 0., 120.], [2., 85., 0., 40.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
        }
        1 => {
            // Crackle Needle: Crackle noise exciting String waveguide!
            set_osc(p, 0, Noise, 0., 0.48, 0.56, 0.5);
            p.library.noise_color[0] = NoiseColor::Crackle;
            set_osc(p, 1, Sine, 0., 0.52, 0.24, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_STRING);
            p.live.knobs[CUTOFF] = 0.62;
            p.live.knobs[RES] = 0.84;
            p.live.knobs[TRACK] = 1.0;
            set_all_adsr(&mut p.live.knobs, [2., 38., 0., 24.], [2., 260., 0., 110.], [2., 30., 0., 20.], [2., 24., 0., 18.]);
        }
        2 => {
            // Double Flam Pluck: AmpOp::Multiply + staggered Env 1 & Env 4 micro-double-strike!
            p.library.tables[0] = Some(chirp);
            set_osc(p, 0, Table, 0., 0.44, 0.52, 0.42);
            set_osc(p, 1, Dsf, 12., 0.56, 0.34, 0.48);
            p.design.amp_routing.targets[3] = AmpTarget::OscB;
            p.design.amp_routing.ops[3] = AmpOp::Add;
            set_all_adsr(&mut p.live.knobs, [2., 240., 0., 95.], [22., 210., 0., 85.], [2., 50., 0., 30.], [42., 140., 0., 60.]);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.62;
            p.live.knobs[RES] = 0.28;
        }
        3 => {
            // Ping Pong Recoil: accelerating 6-bounce Env 6 curve!
            set_osc(p, 0, Sine, 12., 0.5, 0.54, 0.5);
            set_osc(p, 1, Triangle, 24., 0.5, 0.26, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.38;
            p.live.knobs[RES] = 0.52;
            set_curve_env(
                p,
                ENV6,
                &[
                    (0.00, 1.0, -0.9), (0.20, 0.0, 0.),
                    (0.24, 0.85, -0.9), (0.42, 0.0, 0.),
                    (0.45, 0.72, -0.9), (0.58, 0.0, 0.),
                    (0.61, 0.58, -0.9), (0.71, 0.0, 0.),
                    (0.74, 0.44, -0.9), (0.82, 0.0, 0.),
                    (0.85, 0.30, -0.9), (1.00, 0.0, 0.),
                ],
                0.58,
                0,
                2,
                10,
                1,
                false,
            );
            p.live.depth[ENV6][CUTOFF] = 0.48;
            p.live.depth[ENV6][POS_A + 4] = 0.42;
            p.live.depth[ENV6][POS_A + 1] = 0.08;
            set_all_adsr(&mut p.live.knobs, [2., 620., 0., 180.], [2., 580., 0., 160.], [2., 60., 0., 30.], [2., 40., 0., 25.]);
        }
        4 => {
            // Micro Grain Shatter: 14 ms scattered reverse micro-grains!
            set_osc(p, 0, Sample, 0., 0.5, 0.62, 0.5);
            p.library.clips[0] = Some(strike_clip());
            p.live.knobs[grain(0)] = 1.0;
            p.live.knobs[grain(0) + 1] = 0.08;
            p.live.knobs[grain(0) + 2] = 0.07; // ~14 ms micro-grains!
            p.live.knobs[grain(0) + 3] = 0.78;
            p.live.knobs[grain(0) + 4] = 0.48;
            p.live.knobs[grain(0) + 5] = 0.24;
            p.live.knobs[grain(0) + 6] = 0.88;
            p.live.knobs[grain(0) + 7] = 0.62;
            p.live.knobs[grain(0) + 9] = 0.85;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.74;
            p.live.knobs[RES] = 0.26;
            set_all_adsr(&mut p.live.knobs, [2., 220., 0., 90.], [2., 180., 0., 70.], [2., 60., 0., 30.], [2., 40., 0., 25.]);
        }
        5 => {
            // Hydro Droplet: upward pitch chirp + resonant ping!
            set_osc(p, 0, Sine, 12., 0.5, 0.58, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.76;
            p.live.knobs[TRACK] = 0.9;
            set_curve_env(p, ENV6, &[(0., 0., 0.75), (0.65, 1., 0.4), (1., 0.85, 0.)], 0.085, 0, 2, 1, 1, false);
            p.live.depth[ENV6][POS_A + 1] = 0.34;
            p.live.depth[ENV6][CUTOFF] = 0.36;
            set_all_adsr(&mut p.live.knobs, [2., 95., 0., 45.], [2., 60., 0., 30.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
            set_fx(&mut p.live.knobs, REVERB, [0.68, 0.62, 0.44, 0.90, 0.12, 0.30]);
        }
        6 => {
            // Ceramic Clicks
            p.library.tables[0] = Some(chirp);
            set_osc(p, 0, Table, 12., 0.5, 0.48, 0.68);
            p.live.knobs[BODY] = 0.46;
            p.live.knobs[225] = 5. / 6.; // Ceramic
            p.live.knobs[226] = 0.92;
            p.live.knobs[228] = 0.18;
            p.live.knobs[229] = 0.48;
            p.live.knobs[237] = 0.06; // hard mallet
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.72;
            set_all_adsr(&mut p.live.knobs, [2., 42., 0., 30.], [2., 35., 0., 25.], [2., 30., 0., 20.], [2., 25., 0., 20.]);
        }
        7 => {
            // Taut Wire Whip
            set_osc(p, 0, Saw, 0., 0.48, 0.48, 0.5);
            set_osc(p, 1, Noise, 0., 0.52, 0.32, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_STRING);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.82;
            p.live.knobs[TRACK] = 1.0;
            set_curve_env(p, ENV7, &[(0., 1., -0.88), (0.3, 0.08, 0.), (1., 0., 0.)], 0.055, 0, 2, 1, 1, false);
            p.live.depth[ENV7][POS_A + 1] = 0.22;
            p.live.depth[ENV7][CUTOFF] = 0.26;
            set_all_adsr(&mut p.live.knobs, [2., 240., 0., 95.], [2., 22., 0., 18.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
        }
        8 => {
            // Ice Fracture
            p.library.tables[0] = Some(metallic_cluster());
            set_osc(p, 0, Table, 12., 0.44, 0.46, 0.72);
            set_osc(p, 1, Noise, 0., 0.56, 0.36, 0.5);
            p.library.noise_color[1] = NoiseColor::Crackle;
            set_core(&mut p.live.knobs, 0, CORE_COMB_MINUS);
            p.live.knobs[CUTOFF] = 0.70;
            p.live.knobs[RES] = 0.72;
            set_all_adsr(&mut p.live.knobs, [2., 115., 0., 55.], [2., 75., 0., 40.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.70, 0.36, 0.92, 0.14, 0.32]);
        }
        9 => {
            // Ferrofluid Pop: Audio-rate LFO 2 modulating FILTER_MODE_Y bridge!
            set_osc(p, 0, Sine, -12., 0.5, 0.56, 0.5);
            set_osc(p, 1, Triangle, 0., 0.5, 0.28, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.34;
            p.live.knobs[RES] = 0.78;
            p.live.knobs[MODE] = 0.38;
            p.live.knobs[AUDIO + 1] = audio_rate_for(185.);
            set_curve_env(p, ENV6, &[(0., 1., -0.82), (0.4, 0.05, 0.), (1., 0., 0.)], 0.095, 0, 2, 1, 1, false);
            p.live.depth[1][FILTER_MODE_Y[0]] = 0.85;
            p.live.depth[1][CUTOFF] = 0.24;
            set_via(p, 1, CUTOFF, ENV6);
            p.live.depth[ENV6][CUTOFF] = 0.34;
            set_all_adsr(&mut p.live.knobs, [2., 195., 0., 75.], [2., 120., 0., 55.], [2., 50., 0., 30.], [2., 40., 0., 25.]);
        }
        10 => {
            // Zipper Teeth: rapid 10-tooth micro-saw envelope!
            set_osc(p, 0, Pulse, 0., 0.5, 0.50, 0.22);
            set_core(&mut p.live.knobs, 0, CORE_K35);
            p.live.knobs[CUTOFF] = 0.36;
            p.live.knobs[RES] = 0.68;
            set_curve_env(
                p,
                ENV6,
                &[
                    (0.0, 0.1, 0.), (0.09, 0.95, -0.8), (0.18, 0.15, 0.), (0.27, 0.92, -0.8),
                    (0.36, 0.18, 0.), (0.45, 0.90, -0.8), (0.54, 0.15, 0.), (0.63, 0.88, -0.8),
                    (0.72, 0.12, 0.), (0.82, 0.85, -0.8), (0.92, 0.1, 0.), (1.0, 0., 0.),
                ],
                0.24,
                0,
                2,
                10,
                1,
                false,
            );
            p.live.depth[ENV6][CUTOFF] = 0.48;
            p.live.depth[ENV6][POS_A] = 0.52;
            set_timing(p, ENV6, CUTOFF, 0, 0, 8); // 16-step micro teeth!
            set_all_adsr(&mut p.live.knobs, [2., 260., 0., 70.], [2., 120., 0., 50.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
        }
        11 => {
            // Sonar Micro Ping
            p.library.tables[0] = Some(chirp);
            set_osc(p, 0, Sine, 12., 0.5, 0.52, 0.5);
            set_osc(p, 1, Table, 24., 0.5, 0.28, 0.22);
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.62;
            p.live.knobs[RES] = 0.82;
            p.live.knobs[TRACK] = 1.0;
            set_all_adsr(&mut p.live.knobs, [2., 240., 0., 180.], [2., 24., 0., 18.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
            set_fx(&mut p.live.knobs, DELAY, [0.56, 0.50, 0.86, 0.44, 0.64, 0.30]);
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.42, 0.94, 0.16, 0.36]);
        }
        12 => {
            // Rubber Snap Bass
            set_osc(p, 0, Sine, -12., 0.5, 0.56, 0.5);
            set_osc(p, 1, Triangle, -12., 0.5, 0.26, 0.5);
            p.live.knobs[DRIVE_A] = 0.22;
            p.live.knobs[DRIVE_A + 1] = 1.0;
            p.live.knobs[curve_y(DRIVE_A)] = 1.0;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.38;
            set_curve_env(p, ENV6, &[(0., 1., -0.88), (0.28, 0.04, 0.), (1., 0., 0.)], 0.065, 0, 2, 1, 1, false);
            p.live.depth[ENV6][DRIVE_A] = 0.68;
            p.live.depth[ENV6][POS_A + 1] = 0.16;
            p.live.depth[ENV6][CUTOFF] = 0.32;
            set_all_adsr(&mut p.live.knobs, [2., 290., 0., 95.], [2., 180., 0., 70.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
        }
        13 => {
            // Woodpecker Tap: 4 rapid taps in 150 ms into Wood resonator!
            set_osc(p, 0, Triangle, 7., 0.5, 0.48, 0.5);
            p.live.knobs[BODY] = 0.46;
            p.live.knobs[225] = 0. / 6.;
            p.live.knobs[226] = 0.84;
            p.live.knobs[228] = 0.18;
            p.live.knobs[229] = 0.44;
            set_curve_env(
                p,
                ENV7,
                &[
                    (0.0, 1., -0.9), (0.22, 0., 0.),
                    (0.25, 0.9, -0.9), (0.47, 0., 0.),
                    (0.50, 0.85, -0.9), (0.72, 0., 0.),
                    (0.75, 0.78, -0.9), (1.0, 0., 0.),
                ],
                0.18,
                0,
                2,
                6,
                1,
                false,
            );
            p.live.depth[ENV7][POS_A + 4] = 0.44;
            p.live.depth[ENV7][CUTOFF] = 0.38;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.42;
            set_all_adsr(&mut p.live.knobs, [2., 210., 0., 65.], [2., 60., 0., 30.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
        }
        14 => {
            // Pneumatic Valve: 45 ms K35 hiss-thump
            set_osc(p, 0, Noise, 0., 0.5, 0.56, 0.5);
            p.library.noise_color[0] = NoiseColor::White;
            set_osc(p, 1, Sine, -19., 0.5, 0.36, 0.5);
            p.live.knobs[SERIES] = 1.0;
            set_core(&mut p.live.knobs, 0, CORE_K35);
            set_core(&mut p.live.knobs, 1, CORE_K35);
            p.live.knobs[MODE] = 1.0;
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.64;
            p.live.knobs[CUT2] = 0.62;
            p.live.knobs[RES2] = 0.52;
            set_all_adsr(&mut p.live.knobs, [2., 72., 0., 35.], [2., 48., 0., 25.], [2., 30., 0., 20.], [2., 25., 0., 18.]);
        }
        15 => {
            // Glitch Micro Bell: 32 Hz S&H gated by 90 ms Env 6!
            set_osc(p, 0, Sine, 12., 0.46, 0.50, 0.5);
            set_osc(p, 1, Pulse, 24., 0.54, 0.28, 0.34);
            p.live.knobs[RANDOM] = hz(32.);
            set_curve_env(p, ENV6, &[(0., 1., -0.82), (0.4, 0.1, 0.), (1., 0., 0.)], 0.11, 0, 2, 1, 1, false);
            p.live.depth[7][POS_A + 1] = 0.24;
            p.live.depth[7][CUTOFF] = 0.32;
            set_via(p, 7, POS_A + 1, ENV6);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.64;
            p.live.knobs[RES] = 0.44;
            set_all_adsr(&mut p.live.knobs, [2., 280., 0., 120.], [2., 140., 0., 65.], [2., 50., 0., 30.], [2., 40., 0., 25.]);
            set_fx(&mut p.live.knobs, DELAY, [0.32, 0.46, 0.88, 0.42, 0.72, 0.28]);
        }
        16 => {
            // Karplus Glass Pin: 8 ms noise impulse -> high-Q Comb +!
            set_osc(p, 0, Noise, 0., 0.5, 0.62, 0.5);
            set_osc(p, 1, Sine, 12., 0.5, 0.24, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            p.live.knobs[CUTOFF] = 0.64;
            p.live.knobs[RES] = 0.88;
            p.live.knobs[TRACK] = 1.0;
            set_all_adsr(&mut p.live.knobs, [2., 16., 0., 14.], [2., 340., 0., 140.], [2., 20., 0., 15.], [2., 20., 0., 15.]);
        }
        17 => {
            // Spring Recoil: damped oscillatory Env 8 on pitch & ring mod!
            set_osc(p, 0, Triangle, 0., 0.48, 0.52, 0.5);
            set_osc(p, 1, Sine, 14., 0.52, 0.26, 0.5);
            p.live.knobs[MATRIX_RING + 1] = 0.36;
            set_curve_env(
                p,
                ENV8,
                &[
                    (0.0, 1.0, 0.), (0.14, 0.12, 0.), (0.28, 0.82, 0.), (0.42, 0.22, 0.),
                    (0.56, 0.66, 0.), (0.70, 0.32, 0.), (0.84, 0.52, 0.), (1.0, 0., 0.),
                ],
                0.28,
                0,
                2,
                6,
                1,
                false,
            );
            p.live.depth[ENV8][POS_A + 1] = 0.22;
            p.live.depth[ENV8][MATRIX_RING + 1] = 0.42;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.36;
            set_all_adsr(&mut p.live.knobs, [2., 310., 0., 110.], [2., 260., 0., 95.], [2., 50., 0., 30.], [2., 40., 0., 25.]);
        }
        18 => {
            // Electrostatic Spark: Crackle + Noise self-FM!
            set_osc(p, 0, Noise, 0., 0.5, 0.52, 0.5);
            p.library.noise_color[0] = NoiseColor::Crackle;
            set_osc(p, 1, Pulse, 12., 0.5, 0.26, 0.12);
            p.live.knobs[AUX] = 0.32;
            p.live.knobs[NOISE_FM + 6] = 0.68; // Noise self-FM!
            p.live.knobs[NOISE_FM] = 0.42; // Noise->A FM
            set_core(&mut p.live.knobs, 0, CORE_K35);
            p.live.knobs[CUTOFF] = 0.68;
            p.live.knobs[RES] = 0.66;
            set_all_adsr(&mut p.live.knobs, [2., 58., 0., 32.], [2., 42., 0., 25.], [2., 30., 0., 20.], [2., 48., 0., 24.]);
        }
        19 => {
            // Bamboo Clack
            set_osc(p, 0, Sine, 12., 0.48, 0.48, 0.5);
            set_osc(p, 1, Sine, 23.4, 0.52, 0.32, 0.5);
            p.live.knobs[BODY] = 0.42;
            p.live.knobs[225] = 0.08;
            p.live.knobs[226] = 0.86;
            p.live.knobs[228] = 0.14;
            p.live.knobs[229] = 0.52;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.64;
            p.live.knobs[RES] = 0.52;
            set_all_adsr(&mut p.live.knobs, [2., 62., 0., 32.], [2., 34., 0., 22.], [2., 25., 0., 18.], [2., 25., 0., 18.]);
        }
        20 => {
            // Ratchet Micro Arp: 1/32 custom burst
            p.library.tables[0] = Some(chirp);
            set_osc(p, 0, Table, 0., 0.48, 0.50, 0.44);
            set_osc(p, 1, Pulse, 12., 0.52, 0.28, 0.24);
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.58;
            set_custom_lfo(p, 0, &[(0., 1., -0.92), (0.85, -1., 0.), (1., 1., 0.)], 18., 1, 0, 1, false);
            p.live.depth[0][POS_A + 4] = 0.46;
            p.live.depth[0][CUTOFF] = 0.32;
            set_all_adsr(&mut p.live.knobs, [2., 240., 0., 75.], [2., 220., 0., 70.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
            set_fx(&mut p.live.knobs, DELAY, [0.36, 0.40, 0.84, 0.42, 0.72, 0.24]);
        }
        21 => {
            // Folded Click Perc
            set_osc(p, 0, Sine, 0., 0.5, 0.56, 0.5);
            p.live.knobs[DRIVE_A] = 0.12;
            p.live.knobs[DRIVE_A + 1] = 1.0;
            p.live.knobs[curve_y(DRIVE_A)] = 1.0;
            set_curve_env(p, ENV6, &[(0., 1., -0.92), (0.25, 0.04, 0.), (1., 0., 0.)], 0.038, 0, 2, 1, 1, false);
            p.live.depth[ENV6][DRIVE_A] = 0.86;
            p.live.depth[ENV6][POS_A + 1] = 0.22;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.72;
            set_all_adsr(&mut p.live.knobs, [2., 95., 0., 45.], [2., 40., 0., 25.], [2., 30., 0., 20.], [2., 25., 0., 18.]);
        }
        22 => {
            // Resonant Bubble: 7-step quantized rising bubble!
            set_osc(p, 0, Triangle, 0., 0.5, 0.50, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.84;
            set_curve_env(p, ENV6, &[(0., 0., 0.5), (0.75, 1., 0.), (1., 0., 0.)], 0.16, 0, 2, 1, 1, false);
            p.live.depth[ENV6][CUTOFF] = 0.48;
            set_timing(p, ENV6, CUTOFF, 1, 0, 5); // 7 discrete bubble steps!
            set_all_adsr(&mut p.live.knobs, [2., 180., 0., 60.], [2., 80., 0., 35.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
        }
        23 => {
            // Switchboard Relay: double-click mechanical contact!
            set_osc(p, 0, Noise, 0., 0.46, 0.52, 0.5);
            p.library.noise_color[0] = NoiseColor::Crackle;
            set_osc(p, 1, Triangle, 19., 0.54, 0.34, 0.5);
            p.live.knobs[BODY] = 0.38;
            p.live.knobs[225] = 2. / 6.;
            p.live.knobs[226] = 0.86;
            p.live.knobs[228] = 0.12;
            set_curve_env(p, ENV7, &[(0., 1., -0.9), (0.35, 0., 0.), (0.48, 0.85, -0.9), (0.85, 0., 0.), (1., 0., 0.)], 0.085, 0, 2, 3, 1, false);
            p.live.depth[ENV7][POS_A + 4] = 0.45;
            p.live.depth[ENV7][CUTOFF] = 0.36;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.58;
            set_all_adsr(&mut p.live.knobs, [2., 95., 0., 40.], [2., 75., 0., 35.], [2., 30., 0., 20.], [2., 25., 0., 18.]);
        }
        24 => {
            // Laser Dart: 55 ms 4-octave pitch drop + sync!
            set_osc(p, 0, Saw, 0., 0.5, 0.54, 0.5);
            set_osc(p, 1, Triangle, -12., 0.5, 0.0, 0.5);
            p.live.knobs[SYNC_DEPTH] = 0.92;
            set_curve_env(p, ENV6, &[(0., 1., -0.88), (0.4, 0.04, 0.), (1., 0., 0.)], 0.075, 0, 2, 1, 1, false);
            p.live.depth[ENV6][POS_A + 1] = 0.85;
            p.live.depth[ENV6][CUTOFF] = 0.42;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.48;
            set_all_adsr(&mut p.live.knobs, [2., 125., 0., 50.], [2., 80., 0., 35.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
        }
        25 => {
            // Micro Formant Spit: 45 ms vowel flick!
            set_osc(p, 0, Dsf, 0., 0.48, 0.52, 0.62);
            set_osc(p, 1, Noise, 0., 0.52, 0.24, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.72;
            p.live.knobs[MODE] = 0.12;
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.35, 1., -0.6), (1., 0., 0.)], 0.065, 0, 2, 1, 1, false);
            p.live.depth[ENV6][MODE] = 0.78;
            p.live.depth[ENV6][CUTOFF] = 0.24;
            p.live.depth[PRESSURE][MODE] = 0.44;
            set_all_adsr(&mut p.live.knobs, [2., 95., 0., 40.], [2., 48., 0., 24.], [2., 30., 0., 20.], [2., 25., 0., 18.]);
        }
        26 => {
            // Shiver Chime: 60 ms audio-rate ring burst -> serene Additive bell!
            set_osc(p, 0, Additive, 0., 0.46, 0.52, 0.5);
            p.live.knobs[additive(0)..additive(0) + 7].copy_from_slice(&[0.58, 0.53, 0.14, 0.34, 0.1, 0.28, 0.14]);
            set_osc(p, 1, Sine, 19.12, 0.54, 0.24, 0.5);
            p.live.knobs[AUDIO] = audio_rate_for(240.);
            set_curve_env(p, ENV6, &[(0., 1., -0.82), (0.4, 0.04, 0.), (1., 0., 0.)], 0.075, 0, 2, 1, 1, false);
            p.live.depth[0][MATRIX_RING + 1] = 0.85;
            set_via(p, 0, MATRIX_RING + 1, ENV6);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.74;
            set_all_adsr(&mut p.live.knobs, [2., 580., 0., 280.], [2., 320., 0., 140.], [2., 50., 0., 30.], [2., 40., 0., 25.]);
            set_fx(&mut p.live.knobs, REVERB, [0.70, 0.66, 0.44, 0.92, 0.14, 0.26]);
        }
        27 => {
            // Sub Kick Click: 6 ms chirp click + 90 ms sub dive!
            p.library.tables[1] = Some(chirp);
            set_osc(p, 0, Sine, -24., 0.5, 0.62, 0.5);
            set_osc(p, 1, Table, 12., 0.5, 0.34, 0.82);
            set_curve_env(p, ENV6, &[(0., 1., -0.92), (0.35, 0.04, 0.), (1., 0., 0.)], 0.09, 0, 2, 1, 1, false);
            p.live.depth[ENV6][POS_A + 1] = 0.48;
            p.live.knobs[DRIVE_A] = 0.24;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.64;
            set_all_adsr(&mut p.live.knobs, [2., 340., 0., 95.], [2., 12., 0., 10.], [2., 30., 0., 20.], [2., 25., 0., 18.]);
        }
        28 => {
            // Velcro Tear: Crackle + 32-step quantized Bank filter!
            set_osc(p, 0, Noise, 0., 0.46, 0.56, 0.5);
            p.library.noise_color[0] = NoiseColor::Crackle;
            set_osc(p, 1, Saw, -12., 0.54, 0.24, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_BANK);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.68;
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.85, 1., 0.2), (1., 0., 0.)], 0.22, 0, 2, 1, 1, false);
            p.live.depth[ENV6][CUTOFF] = 0.46;
            set_timing(p, ENV6, CUTOFF, 0, 0, 9); // 32-step micro-granularity!
            set_all_adsr(&mut p.live.knobs, [2., 240., 0., 70.], [2., 180., 0., 55.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
            set_fx(&mut p.live.knobs, FLANGER, [0.42, 0.64, 0.34, 0.72, 0.62, 0.30]);
        }
        _ => {
            // Clock Escapement: alternating tick/tock micro-impulses!
            set_osc(p, 0, Triangle, 12., 0.34, 0.48, 0.5);
            set_osc(p, 1, Sine, 23., 0.66, 0.38, 0.5);
            p.live.knobs[BODY] = 0.36;
            p.live.knobs[225] = 2. / 6.;
            p.live.knobs[226] = 0.76;
            p.live.knobs[228] = 0.14;
            set_curve_env(p, ENV6, &[(0., 1., -0.92), (0.18, 0., 0.), (0.5, 0., 0.), (1., 0., 0.)], 0.36, 4, 1, 2, 0, false);
            set_curve_env(p, ENV7, &[(0., 0., 0.), (0.48, 0., 0.), (0.5, 1., -0.92), (0.68, 0., 0.), (1., 0., 0.)], 0.36, 4, 1, 3, 0, false);
            p.live.depth[ENV6][POS_A + 4] = 0.46;
            p.live.depth[ENV7][POS_B + 4] = 0.46;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.66;
            set_all_adsr(&mut p.live.knobs, [2., 480., 0.42, 85.], [2., 480., 0.42, 85.], [2., 40., 0., 25.], [2., 30., 0., 20.]);
        }
    }

    // Shared expressive routes + mod wheel guarantee
    p.live.depth[VELOCITY][CUTOFF] = (p.live.depth[VELOCITY][CUTOFF] + 0.14).min(0.5);
    p.live.depth[PRESSURE][CUTOFF] = (p.live.depth[PRESSURE][CUTOFF] + 0.22).min(0.5);
    p.live.depth[SLIDE][RES] = (p.live.depth[SLIDE][RES] + 0.24).min(0.5);
    p.live.depth[SLIDE][CUTOFF] = if p.live.knobs[CUTOFF] > 0.55 { -0.26 } else { 0.22 };
    p.live.depth[SLIDE][DRIVE_A] = (p.live.depth[SLIDE][DRIVE_A] + 0.28).min(0.65);
    if !PRESETS[i].tags.contains(&"Pluck") {
        p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
        p.live.depth[MOD_WHEEL][RES] = 0.16;
    }
    p.live.depth[9][CUTOFF] = 0.24;
    p.live.depth[10][RES] = 0.24;
    p.live.depth[11][DECAY] = 0.24;
    p.live.depth[12][effect(REVERB) + 5] = 0.28;

    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        match slot {
            1 => {
                let drop = if matches!(i, 14 | 16 | 22) { 0.08 } else { 0.18 };
                sk[CUTOFF] = (sk[CUTOFF] - drop).max(0.14);
                sk[CUT2] = (sk[CUT2] - if i == 14 { 0.05 } else { 0.12 }).max(0.16);
                if !matches!(i, 14 | 16) {
                    sk[POS_B + 4] *= 0.45;
                }
                sk[DRIVE_A] *= 0.3;
                sk[RES] *= if i == 16 { 0.88 } else { 0.65 };
            }
            2 => {
                sk[CUTOFF] = (sk[CUTOFF] + 0.14).min(0.96);
                sk[CUT2] = (sk[CUT2] + 0.14).min(0.96);
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.36).min(0.95);
                sk[RES] = (sk[RES] + 0.14).min(0.95);
            }
            3 => {
                sk[effect(DELAY) + 5] = (sk[effect(DELAY) + 5] + 0.24).min(0.55);
                sk[effect(DELAY) + 6] = 1.;
                for a in ADSR {
                    sk[a + 1] = (sk[a + 1] + 0.16).min(0.92);
                }
            }
            _ => {
                for a in ADSR {
                    sk[a + 1] = (sk[a + 1] - 0.08).max(0.18);
                    sk[a + 3] = (sk[a + 3] - 0.08).max(0.14);
                }
                sk[POS_A + 1] = (sk[POS_A + 1] + 7. / 48.).min(1.);
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.24).min(0.92);
            }
        }
    });
}
