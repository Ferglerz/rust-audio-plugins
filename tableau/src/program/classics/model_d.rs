//! Monophonic mixer into a ladder. The filter contour runs separately from
//! the loudness contour, with wheel-controlled vibrato on the pitched voices.
use super::{envelope, finish, Program, ShippedPreset};
use crate::{
    assets::Source::*, input::AuxSendSource, patch::*,
    performance::{GlideMode, Mode, Priority, Retrigger},
};

const fn mini(
    name: &'static str,
    tags: &'static [&'static str],
    voice: &'static str,
) -> ShippedPreset {
    ShippedPreset {
        bank: "Minimoog Model D",
        name,
        tags,
        scenes: [voice, "Mellow", "Overload", "Glide", "Snap"],
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 20] = [
    mini("Walnut Bass", &["Bass"], "Walnut"),
    mini("Three Saw Bass", &["Bass"], "Three saw"),
    mini("Rubber Ladder", &["Bass", "Expressive"], "Rubber"),
    mini("Foot Pedals", &["Bass"], "Pedals"),
    mini("Fretless D", &["Bass", "Expressive"], "Fretless"),
    mini("Square Pocket", &["Bass", "Seq"], "Pocket"),
    mini("Picked Octaves", &["Bass", "Pluck"], "Pick"),
    mini("Low Fifth Drive", &["Bass", "Lead"], "Fifth"),
    mini("Velvet Portamento", &["Lead", "Expressive"], "Velvet"),
    mini("Festival Solo", &["Lead"], "Festival"),
    mini("Ladder Whistle", &["Lead"], "Whistle"),
    mini("Bent Horn", &["Brass", "Lead"], "Horn"),
    mini("Double Reed", &["Lead", "Expressive"], "Reed"),
    mini("Fuzz Ribbon", &["Lead"], "Ribbon"),
    mini("Octave Flare", &["Lead", "Brass"], "Flare"),
    mini("Bamboo Solo", &["Lead", "Expressive"], "Bamboo"),
    mini("Wire Plectrum", &["Pluck", "Keys"], "Wire"),
    mini("Ratchet Fifth", &["Seq", "Pluck"], "Turn"),
    mini("Shortwave Sweep", &["Texture", "FX"], "Radio"),
    mini("Voltage Steps", &["FX", "Seq"], "Steps"),
];

const TRIM: [f32; PRESETS.len()] = [
    2.445, 0.261, 1.820, 1.232, 2.503, 1.155, 2.014, 0.555, 2.032, 0.913, 2.850, 1.459, 1.223,
    0.325, 1.318, 2.084, 1.714, 2.850, 2.850, 2.304,
];
const ENV: usize = Program::TIMBRE_ENV;

pub(super) fn build(p: &mut Program, i: usize) {
    // Mixer inputs, semitone offsets, B/C levels, cutoff, emphasis, contour
    // amount, glide, loudness and filter contours.
    #[rustfmt::skip]
    let (waves, keys, b, c, cut, q, sweep, glide, amp, filter) = match i {
        0 => ([Saw, Pulse, Triangle], [-12,-12,-24], 0.24,0.14, 0.26,0.18,0.38,0.08, [3.,580.,0.69,105.], [3.,480.,0.08,105.]),
        1 => ([Saw, Saw, Saw], [-12,-12,-12], 0.30,0.27, 0.35,0.12,0.31,0., [2.,700.,0.88,84.], [4.,840.,0.26,90.]),
        2 => ([Pulse, Saw, Triangle], [-12,0,-12], 0.17,0.24, 0.23,0.58,0.54,0.13, [3.,495.,0.51,92.], [7.,351.,0.14,92.]),
        3 => ([Triangle, Pulse, Saw], [-24,-12,-12], 0.18,0.11, 0.22,0.09,0.17,0.05, [38.,920.,0.92,475.], [98.,740.,0.38,430.]),
        4 => ([Triangle, Saw, Pulse], [-12,-12,0], 0.15,0.08, 0.29,0.33,0.23,0.22, [16.,1300.,0.36,155.], [31.,660.,0.22,145.]),
        5 => ([Pulse, Pulse, Saw], [-12,-12,0], 0.11,0.09, 0.31,0.23,0.29,0., [2.,368.,0.22,52.], [2.,208.,0.,65.]),
        6 => ([Saw, Pulse, Noise], [-12,0,0], 0.29,0.06, 0.24,0.36,0.56,0., [2.,785.,0.12,98.], [2.,165.,0.11,92.]),
        7 => ([Saw, Saw, Pulse], [-12,-5,-24], 0.22,0.15, 0.39,0.18,0.25,0.15, [5.,900.,0.73,205.], [10.,540.,0.42,208.]),
        8 => ([Triangle, Pulse, Saw], [0,0,-12], 0.14,0.08, 0.42,0.26,0.17,0.32, [30.,795.,0.86,306.], [95.,580.,0.32,265.]),
        9 => ([Saw, Saw, Saw], [0,0,0], 0.32,0.27, 0.54,0.23,0.24,0.16, [4.,550.,0.94,161.], [10.,600.,0.17,163.]),
        10 => ([Triangle, Triangle, Noise], [12,0,0], 0.12,0.035, 0.46,0.68,0.07,0.23, [19.,550.,0.75,171.], [28.,413.,0.36,150.]),
        11 => ([Saw, Pulse, Saw], [0,0,-12], 0.23,0.13, 0.34,0.28,0.39,0.09, [10.,640.,0.71,145.], [72.,570.,0.41,160.]),
        12 => ([Pulse, Pulse, Noise], [0,0,0], 0.24,0.025, 0.51,0.46,0.15,0.12, [20.,690.,0.78,144.], [46.,620.,0.44,128.]),
        13 => ([Saw, Pulse, Saw], [0,-12,7], 0.29,0.14, 0.61,0.16,0.18,0.18, [4.,551.,0.86,253.], [4.,428.,0.29,207.]),
        14 => ([Pulse, Saw, Saw], [0,12,0], 0.22,0.25, 0.41,0.2,0.36,0.14, [8.,547.,0.81,208.], [39.,475.,0.55,212.]),
        15 => ([Triangle, Pulse, Noise], [0,12,0], 0.085,0.048, 0.44,0.25,0.27,0.1, [41.,740.,0.89,160.], [12.,238.,0.17,130.]),
        16 => ([Pulse, Saw, Triangle], [0,12,19], 0.16,0.09, 0.35,0.32,0.45,0., [2.,1040.,0.,430.], [2.,395.,0.11,405.]),
        17 => ([Saw, Pulse, Triangle], [0,7,-12], 0.15,0.12, 0.26,0.64,0.51,0., [2.,398.,0.,88.], [3.,323.,0.,87.]),
        18 => ([Noise, Pulse, Triangle], [0,12,-12], 0.04,0.09, 0.18,0.71,0.59,0.29, [117.,850.,0.8,880.], [1110.,1490.,0.12,890.]),
        19 => ([Saw, Pulse, Noise], [0,0,0], 0.18,0.09, 0.42,0.63,0.15,0., [3.,510.,0.86,105.], [4.,287.,0.27,130.]),
        _ => unreachable!(),
    };
    // Send noise through Feed so C remains available for pitched sounds.
    p.library.set_sources(
        &mut p.live.knobs,
        waves.map(|w| if w == Noise { Sine } else { w }),
    );
    p.setup.mode = if matches!(i, 4 | 7..=15 | 18) {
        Mode::Legato
    } else {
        Mode::Mono
    };
    match i {
        3 => p.setup.priority = Priority::Low, // Foot Pedals
        8 => p.setup.glide_mode = GlideMode::Rate, // Velvet Portamento
        14 => p.setup.priority = Priority::High, // Octave Flare
        15 => p.setup.retrigger[3] = Retrigger::Always, // fresh air on each legato note
        _ => {}
    }
    Program::timbre_envelope(&mut p.design.curves, envelope(filter));
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    k[ATTACK..=RELEASE].copy_from_slice(&envelope(amp));
    k[MODEL] = 1. / 3.;
    k[TONE] = Program::core(if matches!(i, 0 | 2 | 8) { 17 } else { 1 });
    k[TONE + 1] = 1.;
    k[CUTOFF] = cut;
    k[RES] = q;
    k[TRACK] = if i == 10 {
        1.
    } else if i < 8 {
        0.33
    } else {
        0.67
    };
    k[MIX] = match i {
        1 | 7 | 13 => 0.51,
        18 => 0.47,
        4 | 8 | 10 | 15 => 0.06,
        _ => 0.21,
    };
    if matches!(i, 1 | 7 | 13) {
        k[TONE + 2] = if i == 13 { 0.32 } else { 0.17 };
        k[TONE + 3] = 0.9; // Overload
    }
    k[GLIDE] = glide;
    k[RATE_2] = 0.748;
    k[RATE_2 + 1] = 0.;
    let detune = match i {
        1 | 9 | 13 => 0.095,
        3 | 5 | 10 | 16 => 0.01,
        _ => 0.04,
    };
    for (j, pos) in POSITIONS.into_iter().enumerate() {
        k[pos] = if matches!(i, 6 | 12 | 16) { 0.13 } else { 0.5 };
        k[pos + 1] = pitch_value(keys[j] as f32 + [0., detune, -detune * 0.77][j]);
        k[pos + 3] = 0.5;
        k[pos + 4] = [0.32, b, c][j];
        if waves[j] == Noise {
            p.design.input.aux_send = match i {
                6 | 19 => AuxSendSource::White,
                18 => AuxSendSource::Brown,
                _ => AuxSendSource::Pink,
            };
            k[AUX] = k[pos + 4];
            k[pos + 4] = 0.;
        } else {
            d[1][pos + 1] = 0.23 / 48.;
            *p.design.modifiers.get_mut(1, pos + 1) = 5;
        }
    }
    d[ENV][CUTOFF] = sweep;
    d[3][CUTOFF] = 0.065;
    d[PRESSURE][CUTOFF] = 0.16;
    d[PRESSURE][MIX] = 0.18;
    d[SLIDE][RES] = if q > 0.47 { -0.28 } else { 0.24 };
    d[SLIDE][POS_B + 4] = 0.095;
    d[9][CUTOFF] = 0.23;
    d[10][MIX] = 0.39;
    d[11][RES] = 0.25;
    d[12][GLIDE] = 0.27;
    match i {
        4 | 11 => d[ENV][POS_B + 1] = -0.027,
        6 | 15 => {
            k[AUX] = 0.008;
            d[ENV][AUX] = c;
        }
        12 => k[POS_B] = 0.3,
        18 => {
            k[RATE_1] = 0.31;
            d[0][CUTOFF] = 0.14;
        }
        19 => {
            k[RANDOM] = 0.79;
            d[7][CUTOFF] = 0.29;
            d[4][RANDOM] = 0.18;
        }
        _ => {}
    }
    finish(p, PRESETS[i], TRIM[i], |slot, scene| {
        let k = &mut scene.knobs;
        match slot {
            1 => {
                k[CUTOFF] -= 0.08;
                k[RES] *= 0.62;
                k[POS_C + 4] *= 0.35;
                k[AUX] *= 0.35;
            }
            2 => {
                k[MIX] += 0.37;
                k[CUTOFF] += 0.12;
                k[FILTER] = 0.23;
                k[TONE + 2] = 0.38;
                k[TONE + 3] = 0.9;
            }
            3 => {
                k[GLIDE] += 0.2;
                k[ATTACK] += 0.08;
                k[RELEASE] += 0.09;
            }
            _ => {
                k[ATTACK..=RELEASE].copy_from_slice(&envelope([2., 455., 0., 105.]));
                scene.depth[ENV][CUTOFF] += 0.11;
            }
        }
        // Make Glide audible on an isolated pick as well as legato.
        match (i, slot) {
            (6, 1) => k[POS_B + 4] *= 0.28,
            (6, 2) => k[POS_B] = 0.19,
            (6, 3) => scene.depth[ENV][POS_A + 1] = -3. / 48.,
            (6, 4) => scene.depth[ENV][AUX] = 0.11,
            (16, 1) => k[POS_A] = 0.48,
            (16, 2) => scene.depth[ENV][POS_A] = 0.33,
            (16, 3) => {
                for pos in POSITIONS {
                    scene.depth[ENV][pos + 1] = -2. / 48.;
                }
            }
            (16, 4) => k[DECAY] = 0.56,
            (17, 1) => k[POS_B + 1] = 0.5,
            (17, 2) => k[RES] = 0.76,
            (17, 3) => {
                scene.depth[ENV][POS_B + 1] = 5. / 48.;
                k[RATE_2] = 0.82;
                scene.depth[1][CUTOFF] = 0.16;
                k[DECAY] = 0.77;
            }
            (17, 4) => k[DECAY] = 0.51,
            _ => {}
        }
    });
}
