//! Two free-running oscillators and separate filter and amp contours.
//! Poly Mod follows the Sequential Prophet-5 User's Guide, pp. 34–35.
//! B resets A on sync patches. On the metallic voices B modulates A at
//! audio rate, with Env 5 controlling the depth of the initial transient.
use super::{envelope, finish, Program, ShippedPreset};
use crate::{
    assets::Source::*,
    input::AuxSendSource,
    patch::*,
    performance::{GlideMode, Mode, Priority, Retrigger},
};

const fn prophet(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; 5],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Prophet-5",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 20] = [
    prophet("Five Voice Brass", &["Brass", "Keys"], ["Brass", "Mute", "Blare", "Chorus", "Stab"]),
    prophet("Half Valve", &["Brass", "Expressive"], ["Valve", "Cup", "Rip", "Pair", "Jab"]),
    prophet("Sawtooth Choir", &["Pad", "Keys"], ["Choir", "Hush", "Open", "Desks", "Slow"]),
    prophet("Spun Silk", &["Pad", "Texture"], ["Silk", "Shade", "Sheen", "Ripple", "Rise"]),
    prophet("Sunroom Comp", &["Keys"], ["Comp", "Felt", "Bite", "Swing", "Chop"]),
    prophet("Varnish Clav", &["Keys", "Pluck"], ["Clav", "Palm", "Snap", "Wah", "Tick"]),
    prophet("Hollow Reed", &["Keys", "Expressive"], ["Reed", "Wood", "Edge", "Breath", "Short"]),
    prophet("Clocked Fifth", &["Keys", "Seq"], ["Fifth", "Soft", "Cut", "Sweep", "Gate"]),
    prophet("Ten Saw Bass", &["Bass"], ["Stack", "Round", "Force", "Loose", "Stab"]),
    prophet("Rubber Pick", &["Bass", "Pluck"], ["Pick", "Thud", "Quack", "Squelch", "Damp"]),
    prophet("Subway Pulse", &["Bass", "Seq"], ["Pulse", "Sub", "Snap", "Width", "Step"]),
    prophet("Sync Flare", &["Lead", "Expressive"], ["Flare", "Low", "Rip", "Fifth", "Slide"]),
    prophet("Bent Alloy", &["Lead", "Brass"], ["Alloy", "Warm", "Split", "Octave", "Glide"]),
    prophet("Singing Wire", &["Lead"], ["Wire", "Veil", "Bite", "Pair", "Bend"]),
    prophet("Poly Mod Bell", &["Bell", "Keys"], ["Bell", "Felt", "Steel", "Chime", "Tap"]),
    prophet("Hammered Brass", &["Bell", "Pluck"], ["Hammer", "Mute", "Ring", "Gong", "Damp"]),
    prophet("Chrome Harp", &["Pluck", "Expressive"], ["Harp", "Palm", "Twist", "Fifth", "Pick"]),
    prophet("Sync Marimba", &["Pluck", "Seq"], ["Bars", "Wood", "Glass", "Octave", "Tick"]),
    prophet("Distant Fifth", &["Pad", "Texture"], ["Vista", "Mist", "Light", "Wave", "Slow"]),
    prophet("Fixed Beacon", &["Texture", "FX"], ["Beacon", "Far", "Alarm", "Radio", "Rise"]),
];

const TRIM: [f32; PRESETS.len()] = [
    0.789, 0.887, 1.211, 0.750, 1.409, 0.766, 0.828, 0.771, 1.108, 1.465, 0.657, 0.921, 0.640,
    1.008, 0.650, 1.152, 1.443, 0.681, 1.372, 1.546,
];
const ENV: usize = Program::TIMBRE_ENV;
const FM: usize = MATRIX_FM + 1;

pub(super) fn build(p: &mut Program, i: usize) {
    // A/B waveforms, semitones, fine tuning of B in cents, B level,
    // cutoff, resonance, contour amount, amplitude and filter ADSRs in ms.
    #[rustfmt::skip]
    let (a, b, sa, sb, cents, level, cut, res, env, amp, filter) = match i {
        0 => (Saw,Saw,0,0,7,0.32,0.28,0.18,0.48,[8.,630.,0.81,380.],[42.,590.,0.34,315.]),
        1 => (Saw,Pulse,4,0,-3,0.21,0.32,0.27,0.34,[16.,820.,0.73,275.],[39.,423.,0.26,202.]),
        2 => (Saw,Saw,0,0,-12,0.32,0.39,0.19,0.22,[272.,1580.,0.82,1560.],[390.,1840.,0.47,1490.]),
        3 => (Pulse,Pulse,0,12,6,0.14,0.37,0.23,0.24,[176.,915.,0.87,1510.],[370.,1400.,0.58,1300.]),
        4 => (Saw,Triangle,0,0,9,0.25,0.29,0.32,0.39,[4.,901.,0.37,143.],[3.,345.,0.11,93.]),
        5 => (Pulse,Saw,0,12,-7,0.19,0.25,0.38,0.45,[2.,831.,0.07,84.],[3.,214.,0.,48.]),
        6 => (Pulse,Triangle,0,12,3,0.22,0.40,0.29,0.13,[22.,540.,0.75,204.],[8.,309.,0.19,123.]),
        7 => (Saw,Pulse,0,7,4,0.24,0.27,0.50,0.39,[3.,489.,0.43,195.],[12.,356.,0.18,114.]),
        8 => (Saw,Saw,-12,-12,-6,0.28,0.22,0.18,0.47,[3.,723.,0.74,113.],[3.,570.,0.20,108.]),
        9 => (Saw,Triangle,-12,-24,5,0.26,0.21,0.68,0.51,[2.,677.,0.21,82.],[4.,289.,0.05,65.]),
        10 => (Pulse,Pulse,-12,-24,0,0.18,0.24,0.28,0.32,[3.,423.,0.46,84.],[2.,190.,0.13,70.]),
        11 => (Saw,Saw,3,0,0,0.13,0.48,0.24,0.28,[3.,824.,0.87,187.],[9.,790.,0.15,122.]),
        12 => (Pulse,Triangle,10,0,0,0.23,0.39,0.32,0.31,[12.,917.,0.75,235.],[90.,486.,0.21,165.]),
        13 => (Saw,Triangle,0,0,11,0.29,0.44,0.24,0.17,[47.,1210.,0.78,287.],[15.,323.,0.24,219.]),
        14 => (Pulse,Triangle,0,7,0,0.,0.41,0.19,0.37,[2.,3270.,0.,1290.],[2.,750.,0.,490.]),
        15 => (Saw,Triangle,0,19,8,0.13,0.39,0.37,0.33,[3.,1960.,0.,671.],[2.,380.,0.04,256.]),
        16 => (Saw,Triangle,0,12,0,0.10,0.32,0.22,0.43,[3.,1580.,0.,571.],[4.,264.,0.04,228.]),
        17 => (Pulse,Triangle,7,0,0,0.20,0.31,0.42,0.36,[2.,690.,0.,139.],[2.,110.,0.,96.]),
        18 => (Saw,Triangle,0,7,-9,0.28,0.32,0.35,0.27,[223.,1390.,0.83,1970.],[730.,2130.,0.52,1590.]),
        19 => (Saw,Triangle,0,-19,0,0.,0.46,0.53,0.21,[138.,1970.,0.64,1200.],[573.,1820.,0.31,990.]),
        _ => unreachable!(),
    };
    p.library.set_sources(&mut p.live.knobs, [a, b, Sine]);
    Program::timbre_envelope(&mut p.design.curves, envelope(filter));
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    k[ATTACK..=RELEASE].copy_from_slice(&envelope(amp));
    let pad = matches!(i, 2 | 3 | 18 | 19);
    let sync = matches!(i, 1 | 11 | 12 | 17);
    let metal = matches!(i, 14..=16 | 19);
    for (j, offset) in [sa, sb].into_iter().enumerate() {
        let pos = POSITIONS[j];
        k[pos] = 0.5;
        k[pos + 1] = pitch_value(offset as f32 + if j == 0 { 0. } else { cents as f32 / 100. });
        k[pos + 3] = 0.5;
        k[pos + 4] = if j == 0 { 0.34 } else { level };
        if j == 1 && level == 0. {
            k[OSC_TRACK[j]] = 0.;
            continue;
        }
        let v = VARIATION[j];
        k[v[0]] = if pad { 0.085 } else { 0.032 };
        k[v[2]] = if sync { 0.012 } else { 0.046 };
        k[v[3]] = if sync { 0. } else { 0.79 };
        d[11][v[0]] = 0.19;
        d[0][pos + 1] = 0.23 / 48.;
        *p.design.modifiers.get_mut(0, pos + 1) = 5; // Wheel gates vibrato.
    }
    k[RATE_1] = 0.745;
    k[RATE_2] = if pad { 0.26 } else { 0.43 };
    k[RATE_2 + 1] = 0.;
    k[MODEL] = 1. / 3.;
    // Early and later filter colours. Use the first corner with full Blend.
    k[TONE] = Program::core(if matches!(i, 0 | 2 | 3 | 6 | 8 | 9 | 13 | 16 | 18 | 19) {
        20 // SSM2040
    } else {
        19 // CEM3320
    });
    k[TONE + 1] = 1.;
    k[CUTOFF] = cut;
    k[RES] = res;
    k[TRACK] = if matches!(i, 14..=17) { 1. } else { 0.5 };
    d[ENV][CUTOFF] = env;
    d[3][CUTOFF] = 0.075;
    d[PRESSURE][CUTOFF] = 0.16;
    d[PRESSURE][DRIVE_A] = 0.16;
    d[SLIDE][RES] = if res > 0.46 { -0.29 } else { 0.27 };
    d[9][CUTOFF] = 0.23;
    for start in ADSR {
        d[12][start + 3] = 0.18;
    }
    if sync {
        k[SYNC_DEPTH] = 1.;
        d[ENV][POS_A + 1] = match i {
            1 => 0.13,
            11 => 0.37,
            12 => 0.19,
            _ => 0.29,
        };
        d[SLIDE][POS_A + 1] = 0.13;
        d[10][POS_A + 1] = 0.22;
    } else if metal {
        k[MATRIX_MIX] = 1.;
        k[FM] = if i == 19 { 0.24 } else { 0.085 };
        d[ENV][FM] = match i {
            14 => 0.50,
            15 => 0.42,
            16 => 0.28,
            _ => 0.16,
        };
        d[SLIDE][FM] = 0.13;
        d[10][FM] = 0.21;
    } else {
        // Macro 2 brings in the other waveform on A.
        d[10][WAVE_X[0]] = if a == Pulse { -0.29 } else { 0.22 };
        d[SLIDE][OSC_SYMMETRY[0]] = 0.14;
    }
    match i {
        0 => {
            k[WAVE_X[0]] = 0.12;
            d[ENV][POS_B + 1] = -0.22 / 48.;
            k[TONE + 2] = 0.12;
            k[TONE + 3] = 1.;
        }
        1 => {
            k[POS_B] = 0.26;
            d[ENV][POS_B] = 0.24;
        }
        2 => {
            k[WAVE_X[1]] = 0.18;
            d[1][POS_B] = 0.25;
            d[1][OSC_SYMMETRY[0]] = 0.075;
        }
        3 => {
            k[POS_A] = 0.34;
            k[POS_B] = 0.53;
            d[1][POS_A] = 0.25;
            d[1][POS_B] = -0.16;
        }
        4 => {
            k[WAVE_X[0]] = 0.15;
            k[POS_A] = 0.16;
            d[ENV][POS_A] = 0.27;
        }
        5 => {
            k[POS_A] = 0.11;
            d[ENV][POS_A] = 0.28;
            k[OSC_SYMMETRY[1]] = 0.41;
        }
        6 => {
            k[POS_A] = 0.23;
            d[1][POS_A] = 0.11;
            p.design.input.aux_send = AuxSendSource::Pink;
            k[AUX] = 0.019;
        }
        7 => {
            k[POS_B] = 0.19;
            d[ENV][POS_B] = 0.32;
            d[1][CUTOFF] = 0.055;
        }
        8 => {
            p.setup.mode = Mode::Legato;
            p.setup.priority = Priority::Low;
            k[GLIDE] = 0.15;
            for j in 0..2 {
                k[stack(j)..stack(j) + 3].copy_from_slice(&[1., 0.13, 0.16]);
                k[EXTRA_VOICES + j] = 1. / 12.;
            }
            k[TONE + 2] = 0.21;
            k[TONE + 3] = 0.90;
        }
        9 => {
            p.setup.mode = Mode::Mono;
            p.setup.retrigger[1] = Retrigger::Hold;
            k[GLIDE] = 0.095;
            d[ENV][OSC_SYMMETRY[0]] = -0.21;
        }
        10 => {
            k[POS_A] = 0.19;
            d[1][POS_A] = 0.14;
            d[ENV][POS_A] = 0.20;
        }
        11 => {
            p.setup.mode = Mode::Legato;
            p.setup.glide_mode = GlideMode::Rate;
            p.setup.retrigger[0] = Retrigger::Always;
            k[GLIDE] = 0.205;
            k[MIX] = 0.18;
        }
        12 => {
            p.setup.mode = Mode::Mono;
            p.setup.priority = Priority::High;
            k[POS_A] = 0.24;
            d[ENV][POS_A] = 0.31;
            k[GLIDE] = 0.13;
        }
        13 => {
            p.setup.mode = Mode::Legato;
            k[GLIDE] = 0.24;
            d[ENV][OSC_SYMMETRY[1]] = 0.17;
        }
        14 => k[POS_A] = 0.38,
        15 => d[ENV][OSC_SYMMETRY[1]] = -0.17,
        16 => d[ENV][POS_B + 1] = 0.32 / 48.,
        17 => {
            k[POS_A] = 0.29;
            d[ENV][POS_A] = 0.19;
        }
        18 => {
            k[WAVE_X[0]] = 0.14;
            d[1][POS_A] = 0.28;
            d[1][CUTOFF] = 0.08;
        }
        19 => {
            d[1][FM] = 0.12;
            d[7][POS_B + 1] = 0.11;
            k[RANDOM] = 0.55;
        }
        _ => unreachable!(),
    }
    finish(p, PRESETS[i], TRIM[i], |slot, scene| {
        let k = &mut scene.knobs;
        let d = &mut scene.depth;
        match slot {
            1 => {
                k[CUTOFF] -= 0.075;
                k[RES] *= 0.61;
                d[ENV][CUTOFF] *= 0.66;
                d[ENV][FM] *= 0.38;
                d[ENV][POS_A + 1] *= 0.43;
                if i == 10 {
                    k[POS_A + 4] *= 0.44;
                }
            }
            2 => {
                k[CUTOFF] += 0.115;
                k[RES] += 0.09;
                k[MIX] += 0.17;
                d[ENV][CUTOFF] += 0.11;
                if metal {
                    d[ENV][FM] += 0.16;
                } else if sync {
                    d[ENV][POS_A + 1] += 0.11;
                } else {
                    d[ENV][OSC_SYMMETRY[0]] += 0.17;
                }
            }
            3 => match i {
                0..=2 | 8 | 13 => {
                    k[POS_B + 1] = (k[POS_B + 1] + 0.12 / 48.).clamp(0., 1.);
                    k[POS_A + 3] = 0.34;
                    k[POS_B + 3] = 0.66;
                    d[1][POS_A + 1] = 0.16 / 48.;
                }
                3 | 10 | 18 => {
                    k[RATE_2] = 0.52;
                    d[1][POS_A] = 0.32;
                    d[1][WAVE_X[0]] = 0.13;
                }
                4..=7 | 9 => {
                    k[RATE_2] = 0.63;
                    d[1][CUTOFF] = 0.18;
                    k[RES] += 0.12;
                    if i == 6 {
                        k[AUX] *= 2.4;
                    }
                }
                11 | 16 => k[POS_A + 1] = 0.5 + 7. / 48.,
                12 | 17 => k[POS_A + 1] = 0.75,
                14 | 15 | 19 => {
                    k[POS_B + 1] += if i == 19 { 0.25 } else { -0.25 };
                    d[1][FM] = 0.16;
                    k[RATE_2] = 0.43;
                }
                _ => unreachable!(),
            },
            _ if pad => {
                k[ATTACK] = 0.74;
                k[RELEASE] = 0.89;
                d[1][OSC_SYMMETRY[0]] = 0.13;
            }
            _ if matches!(i, 11..=13) => {
                k[GLIDE] += 0.24;
                k[RELEASE] += 0.11;
            }
            _ => {
                k[ATTACK..=RELEASE].copy_from_slice(&envelope([2., 332., 0., 79.]));
                d[ENV][CUTOFF] += 0.11;
            }
        }
        // Tailor Poly-Mod, sync and pulse width to each plucked voice.
        match (i, slot) {
            (5, 1) => k[POS_A] = 0.46,
            (5, 2) => d[ENV][POS_A] = 0.37,
            (5, 3) => {
                k[RATE_2] = 0.69;
                d[1][CUTOFF] = 0.31;
                k[DECAY] = 0.81;
            }
            (5, 4) => k[DECAY] = 0.49,
            (9, 1) => k[DECAY] = 0.6,
            (9, 2) => d[ENV][POS_A + 1] = 0.047,
            (9, 3) => {
                d[1][RES] = 0.16;
                k[RATE_2] = 0.74;
            }
            (9, 4) => k[POS_B + 4] *= 0.23,
            (15, 1) => k[FM] = 0.02,
            (15, 2) => k[POS_B + 1] = 0.84,
            (15, 3) => {
                k[DECAY] = 0.96;
                d[ENV][POS_B + 1] = 0.059;
            }
            (15, 4) => d[ENV][FM] = 0.09,
            (16, 1) => k[SYNC_DEPTH] = 0.27,
            (16, 2) => d[ENV][POS_A + 1] = 0.44,
            (16, 3) => {
                k[SYNC_DEPTH] = 0.38;
                k[POS_B + 3] = 0.72;
            }
            (16, 4) => k[POS_B + 4] *= 0.48,
            (17, 1) => k[POS_A] = 0.45,
            (17, 2) => k[POS_A] = 0.12,
            (17, 3) => {
                k[DECAY] = 0.82;
                d[ENV][POS_A + 1] = 0.05;
            }
            (17, 4) => k[DECAY] = 0.46,
            _ => {}
        }
    });
}
