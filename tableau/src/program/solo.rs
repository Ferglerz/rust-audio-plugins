//! Mono and legato voices. The sub stays centered while the upper partials
//! carry the stereo movement, sync, or cross modulation.
use super::{preset, Program, ShippedPreset};
use crate::{
    assets::Source::*,
    effects::{CHORUS, DELAY, FLANGER, PHASER, POWER, REVERB},
    patch::*,
    performance::Mode,
};

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 24] = [
    preset("Basement Dub", &["Bass"], ["Dub", "Pillow", "Rumble", "Roll", "Drop"]),
    preset("Palm Mute", &["Bass", "Expressive"], ["Palm", "Thumb", "Slap", "Wah", "Pick"]),
    preset("Dockyard Twins", &["Bass", "Texture"], ["Twins", "Hull", "Rust", "Swell", "Rivet"]),
    preset("Lime Zest", &["Bass", "Seq"], ["Lime", "Pith", "Peel", "Juice", "Bite"]),
    preset("Chain Drive", &["Bass", "Hybrid"], ["Chain", "Oil", "Grind", "Rev", "Clank"]),
    preset("Parlour Pedals", &["Bass", "Keys"], ["Pedal", "Stopped", "Reed", "Rotary", "Tap"]),
    preset("Hard Reset", &["Bass", "Expressive"], ["Reset", "Soft", "Rip", "Sweep", "Zap"]),
    preset("Valve Stack", &["Bass", "Brass"], ["Valve", "Mute", "Roar", "Flutter", "Stab"]),
    preset("Locomotive", &["Bass", "Seq"], ["Rail", "Steam", "Furnace", "Surge", "Brake"]),
    preset("Throat Mic", &["Bass", "Expressive"], ["Throat", "Hum", "Shout", "Vowels", "Cough"]),
    preset("Torn Cone", &["Bass"], ["Cone", "Paper", "Tear", "Rattle", "Pop"]),
    preset("Wax Cylinder", &["Bass", "Texture"], ["Wax", "Dust", "Groove", "Wow", "Tick"]),
    preset("Lemon Twist", &["Lead", "Expressive"], ["Twist", "Silk", "Sour", "Swirl", "Fizz"]),
    preset("Pocket Rocket", &["Lead"], ["Rocket", "Coast", "Burn", "Spiral", "Jet"]),
    preset("Marsh Pipe", &["Lead", "Expressive"], ["Pipe", "Breath", "Reed", "Trill", "Pip"]),
    preset("Beacon Hill", &["Lead", "Brass"], ["Call", "Muffle", "Flare", "Sweep", "Blast"]),
    preset("Diamond Wire", &["Lead", "Bell"], ["Wire", "Hush", "Edge", "Swing", "Ping"]),
    preset("Arcade Hero", &["Lead"], ["Hero", "Ghost", "Boss", "Blink", "Coin"]),
    preset("Cinder Bow", &["Lead", "Texture"], ["Bow", "Smoke", "Rosin", "Tremor", "Spit"]),
    preset("Tin Roof", &["Lead", "Hybrid"], ["Tin", "Rain", "Alloy", "Flutter", "Ding"]),
    preset("Island Relay", &["Lead", "Seq"], ["Relay", "Mist", "Signal", "Tide", "Blip"]),
    preset("Choir of One", &["Lead", "Expressive"], ["Solo", "Murmur", "Belt", "Yodel", "Word"]),
    preset("Hot Ribbon", &["Lead", "Expressive"], ["Ribbon", "Velour", "Singe", "Curl", "Snip"]),
    preset("Aurora Fifth", &["Lead", "Texture"], ["Fifth", "Dusk", "Dawn", "Wave", "Star"]),
];

// Strongest 50 ms at C3, C4 and C5, velocity 0.85, before scene variations.
#[rustfmt::skip]
const TRIM: [f32; PRESETS.len()] = [
    0.683, 0.886, 0.810, 0.605, 0.784, 0.858, 0.809, 1.059,
    0.436, 2.120, 1.135, 0.625, 1.076, 1.572, 0.918, 0.908,
    0.969, 1.046, 0.966, 1.862, 1.134, 2.300, 1.671, 0.934,
];

const ENV: usize = Program::TIMBRE_ENV;

fn band(k: &mut [f32; N], osc: usize, cutoff: f32, resonance: f32) {
    k[SEND + osc] = 0.;
    k[FILTER_SENDS[1] + osc] = 1.;
    k[CUT2] = cutoff;
    k[RES2] = resonance;
    k[MODE2] = 0.5;
    k[TRACK + 1] = 0.75;
}

fn stack_pair(k: &mut [f32; N], osc: usize, detune: f32, width: f32) {
    let u = stack(osc);
    k[u] = 1. / 3.;
    k[u + 1] = detune / 50.;
    k[u + 2] = width;
}

fn fx(k: &mut [f32; N], unit: usize, rate: f32, mix: f32) {
    let base = effect(unit);
    k[base + POWER] = 1.;
    k[base] = rate;
    k[base + 5] = mix;
}

pub(super) fn build(p: &mut Program, i: usize) {
    voice(p, i);
    if matches!(i, 14 | 18 | 21) {
        // Marsh Pipe, Cinder Bow, Choir of One: subtle singing harmonic sustain bloom.
        let b = effect(crate::effects::SUSTAINER);
        let mix = if i == 18 { 0.30 } else { 0.26 };
        p.live.knobs[b..b + 6].copy_from_slice(&[0.45, 0.48, 0.58, 0.32, 0.60, mix]);
        p.live.knobs[b + POWER] = 1.;
    }
    super::envelopes::layers(&mut p.live.knobs, PRESETS[i]);
    p.trim_layers(TRIM[i]);
    scenes(p, i);
}

fn voice(p: &mut Program, i: usize) {
    // Semitone offsets, relative levels, filter (cutoff, resonance, Env 5),
    // amplitude ADSR, Env 5 decay and glide. Zero glide retriggers on overlaps.
    #[rustfmt::skip]
    let (engines, tuning, levels, filter, amp, decay, glide) = match i {
        0 => ([Sine, Triangle, Table], [-12, 0, -12], [0.54, 0.12, 0.17], [0.32, 0.12, 0.12], [0.09, 0.68, 0.74, 0.45], 0.41, 0.26),
        1 => ([Triangle, Dsf, Saw], [-12, 0, 12], [0.46, 0.25, 0.09], [0.39, 0.24, 0.31], [0.01, 0.69, 0.16, 0.27], 0.43, 0.),
        2 => ([Sine, Saw, Saw], [-12, 0, 0], [0.36, 0.28, 0.28], [0.48, 0.32, 0.09], [0.17, 0.6, 0.8, 0.32], 0.6, 0.19),
        3 => ([Pulse, Saw, Sine], [-12, 0, -12], [0.38, 0.2, 0.16], [0.32, 0.73, 0.41], [0.01, 0.53, 0.33, 0.19], 0.51, 0.12),
        4 => ([Sine, Sine, Triangle], [-12, 7, -12], [0.47, 0.04, 0.14], [0.59, 0.24, 0.18], [0.02, 0.57, 0.54, 0.25], 0.48, 0.),
        5 => ([Table, Sine, Table], [-12, 7, 0], [0.55, 0.14, 0.14], [0.55, 0.17, 0.08], [0.13, 0.5, 0.86, 0.35], 0.39, 0.),
        6 => ([Saw, Triangle, Sine], [0, -12, -12], [0.23, 0.28, 0.33], [0.51, 0.49, 0.16], [0.04, 0.61, 0.49, 0.22], 0.57, 0.15),
        7 => ([Dsf, Saw, Pulse], [-12, -12, 0], [0.42, 0.24, 0.12], [0.43, 0.22, 0.15], [0.26, 0.64, 0.7, 0.38], 0.65, 0.1),
        8 => ([Table, Pulse, Sine], [0, 0, -12], [0.42, 0.18, 0.31], [0.4, 0.52, 0.11], [0.06, 0.49, 0.84, 0.24], 0.38, 0.),
        9 => ([Saw, Dsf, Sine], [0, 0, -12], [0.27, 0.34, 0.24], [0.48, 0.4, 0.1], [0.08, 0.58, 0.63, 0.35], 0.52, 0.2),
        10 => ([Triangle, Dsf, Sine], [-12, -12, 0], [0.41, 0.19, 0.13], [0.52, 0.32, 0.21], [0.03, 0.59, 0.42, 0.28], 0.47, 0.),
        11 => ([Table, Table, Noise], [-12, -12, 0], [0.44, 0.3, 0.027], [0.44, 0.26, 0.08], [0.21, 0.72, 0.52, 0.46], 0.65, 0.14),
        12 => ([Pulse, Triangle, Saw], [0, 0, -12], [0.29, 0.28, 0.12], [0.59, 0.47, 0.13], [0.11, 0.53, 0.74, 0.39], 0.53, 0.29),
        13 => ([Saw, Pulse, Triangle], [7, 0, 0], [0.29, 0.17, 0.21], [0.62, 0.29, 0.24], [0.01, 0.53, 0.62, 0.27], 0.48, 0.13),
        14 => ([Dsf, Sine, Noise], [0, 12, 7], [0.46, 0.09, 0.07], [0.58, 0.21, 0.09], [0.35, 0.6, 0.81, 0.42], 0.48, 0.12),
        15 => ([Saw, Dsf, Saw], [0, 0, 12], [0.29, 0.32, 0.11], [0.53, 0.19, 0.21], [0.31, 0.7, 0.77, 0.42], 0.63, 0.),
        16 => ([Dsf, Sine, Sine], [0, 19, 12], [0.42, 0.09, 0.13], [0.73, 0.11, 0.09], [0.02, 0.75, 0.4, 0.54], 0.59, 0.),
        17 => ([Pulse, Pulse, Triangle], [0, 12, -12], [0.25, 0.1, 0.22], [0.71, 0.12, 0.13], [0., 0.41, 0.64, 0.13], 0.32, 0.),
        18 => ([Table, Saw, Noise], [0, 0, 12], [0.47, 0.17, 0.06], [0.51, 0.38, 0.12], [0.39, 0.72, 0.75, 0.46], 0.71, 0.17),
        19 => ([Triangle, Sine, Table], [0, 19, 0], [0.36, 0.12, 0.22], [0.69, 0.27, 0.14], [0.04, 0.67, 0.52, 0.4], 0.61, 0.),
        20 => ([Table, Pulse, Triangle], [0, 7, 0], [0.4, 0.16, 0.23], [0.52, 0.51, 0.17], [0.09, 0.48, 0.7, 0.27], 0.44, 0.08),
        21 => ([Saw, Table, Dsf], [0, 0, 12], [0.28, 0.31, 0.12], [0.54, 0.41, 0.03], [0.28, 0.68, 0.85, 0.43], 0.62, 0.25),
        22 => ([Sine, Triangle, Saw], [0, 12, 0], [0.43, 0.12, 0.19], [0.57, 0.34, 0.25], [0.14, 0.48, 0.74, 0.32], 0.5, 0.34),
        23 => ([Table, Dsf, Sine], [0, 7, 12], [0.45, 0.26, 0.15], [0.63, 0.18, 0.09], [0.24, 0.69, 0.76, 0.57], 0.64, 0.18),
        _ => unreachable!(),
    };
    p.library.set_sources(&mut p.live.knobs, engines);
    p.setup.mode = if glide == 0. {
        Mode::Mono
    } else {
        Mode::Legato
    };
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    for (j, pos) in POSITIONS.into_iter().enumerate() {
        k[pos + 1] = 0.5 + tuning[j] as f32 / 48.;

        k[pos + 3] = 0.5;
        k[pos + 4] = levels[j];
    }
    k[GLIDE] = glide;
    k[ATTACK..=RELEASE].copy_from_slice(&amp);
    k[CUTOFF] = filter[0];
    k[RES] = filter[1];
    k[TRACK] = 0.66;
    Program::timbre_envelope(&mut p.design.curves, [amp[0], decay, 0., amp[3]]);
    d[ENV][CUTOFF] = filter[2];
    d[3][CUTOFF] = 0.085;
    d[PRESSURE][CUTOFF] = 0.16;
    d[4][RES] = 0.21;
    d[9][CUTOFF] = 0.18;
    d[10][DRIVE_A] = 0.24;
    d[11][RES] = 0.19;
    for a in ADSR {
        d[12][a + 3] = 0.16;
    }
    // Arcade Hero keeps its pulse oscillators phase-locked and dry.
    if i >= 12 && i != 17 {
        fx(k, REVERB, 0.52, 0.13);
        k[RATE_2] = 0.74;
        for pos in POSITIONS {
            d[1][pos + 1] = 0.035 / 48.;
        }
    }
    match i {
        0 => {
            // A brief pitch drop against a steady organ fundamental.
            d[ENV][POS_A + 1] = 0.025;
            k[DRIVE_A] = 0.18;
            d[PRESSURE][DRIVE_A] = 0.27;
            d[SLIDE][POS_C + 4] = 0.31;
            d[SLIDE][POS_A + 4] = -0.19;
        }
        1 => {
            k[POS_B] = 0.07;
            d[ENV][POS_B] = 0.48;
            d[SLIDE][POS_B] = 0.28;
            d[PRESSURE][RES] = 0.32;
            d[3][DRIVE_A] = 0.28;
        }
        2 => {
            k[POS_B + 1] = (k[POS_B + 1] - 0.11 / 48.).clamp(0., 1.);
            k[POS_C + 1] = (k[POS_C + 1] + 0.11 / 48.).clamp(0., 1.);
            k[POS_B + 3] = 0.34;
            k[POS_C + 3] = 0.66;
            d[SLIDE][POS_B + 1] = -0.19 / 48.;
            d[SLIDE][POS_C + 1] = 0.19 / 48.;
            d[0][CUTOFF] = 0.1;
            fx(k, PHASER, 0.24, 0.17);
        }
        3 => {
            k[TONE] = Program::core(crate::studio::CORE_CASCADE_24);
            k[POS_A] = 0.46;
            d[SLIDE][POS_A] = -0.29;
            d[SLIDE][RES] = -0.31;
            p.design.lfos[0].division = 3;
            d[0][CUTOFF] = 0.075;
            k[TONE + 2] = 0.13;
            p.design.filter_post_drive[0] = true;
        }
        4 => {
            k[MATRIX_FM + 1] = 0.29;
            d[ENV][MATRIX_FM + 1] = 0.42;
            d[SLIDE][MATRIX_FM + 1] = 0.29;
            d[PRESSURE][MATRIX_RING + 1] = 0.4;
        }
        5 => {
            k[POS_C + 1] = (k[POS_C + 1] + 0.04 / 48.).clamp(0., 1.);
            k[RATE_1] = 0.71;
            d[0][POS_C + 3] = 0.32;
            d[PRESSURE][DRIVE_A] = 0.32;
            d[SLIDE][POS_B + 4] = 0.23;
            d[SLIDE][POS_C + 4] = -0.13;
            fx(k, CHORUS, 0.63, 0.12);
        }
        6 => {
            k[SYNC_DEPTH] = 1.;
            d[ENV][POS_A + 1] = 0.33;
            d[SLIDE][POS_A + 1] = 0.26;
            d[PRESSURE][RES] = 0.17;
        }
        7 => {
            k[POS_A] = 0.36;
            k[POS_B + 1] = (k[POS_B + 1] - 0.04 / 48.).clamp(0., 1.);
            k[POS_C] = 0.58;
            d[ENV][POS_A] = 0.27;
            d[SLIDE][POS_A] = 0.39;
            d[SLIDE][POS_C] = -0.33;
            d[PRESSURE][DRIVE_B] = 0.32;
            stack_pair(k, 2, 6., 0.52);
        }
        8 => {
            k[POS_A] = 0.44;
            p.design.lfos[0].division = 3;
            p.design.lfos[1].division = 4;
            d[0][CUTOFF] = 0.18;
            d[1][POS_A] = 0.35;
            d[SLIDE][stack(0) + 4] = 0.75;
            d[SLIDE][POS_B] = -0.32;
        }
        9 => {
            // Keep a little sub under the vowel sweep, even at full slide.
            k[FILTER_SENDS[1] + 2] = 0.44;
            k[core_corners(0)[1]] = Program::core(crate::studio::CORE_FORMANT);
            k[core_axes(0)[0]] = 0.42;
            k[POS_B] = 0.67;
            d[ENV][MODE] = 0.4;
            d[SLIDE][MODE] = 0.83;
            d[PRESSURE][POS_B] = 0.31;
        }
        10 => {
            k[DRIVE_A] = 0.51;
            k[DRIVE_A + 1] = 0.81;
            k[POS_B] = 0.23;
            d[SLIDE][DRIVE_A] = 0.34;
            d[PRESSURE][POS_B] = 0.57;
            d[ENV][MATRIX_RING + 2] = 0.43;
        }
        11 => {
            k[POS_A] = 0.29;
            k[RATE_1] = 0.41;
            d[0][POS_A + 1] = 0.09 / 48.;
            d[1][POS_B + 1] = -0.045 / 48.;
            d[SLIDE][POS_A] = 0.61;
            d[PRESSURE][DRIVE_B] = 0.34;
            band(k, 2, 0.6, 0.33);
            d[8][CUT2] = 0.15;
        }
        12 => {
            k[POS_A] = 0.53;
            k[RATE_1] = 0.38;
            d[0][POS_A] = 0.12;
            d[SLIDE][POS_A] = -0.38;
            d[PRESSURE][RES] = 0.19;
            fx(k, DELAY, 0.44, 0.19);
        }
        13 => {
            k[SYNC_DEPTH] = 1.;
            k[POS_B] = 0.31;
            d[SLIDE][POS_A + 1] = 0.29;
            d[ENV][POS_A + 1] = 0.21;
            d[PRESSURE][POS_B] = 0.41;
            fx(k, FLANGER, 0.4, 0.14);
        }
        14 => {
            k[POS_A] = 0.21;
            k[stack(0) + 3] = 1. / 3.;
            d[SLIDE][POS_A] = 0.41;
            d[PRESSURE][POS_C + 4] = 0.1;
            band(k, 2, 0.68, 0.57);
            d[ENV][CUT2] = 0.16;
            fx(k, REVERB, 0.69, 0.23);
        }
        15 => {
            stack_pair(k, 0, 6., 0.61);
            k[POS_B] = 0.38;
            d[ENV][POS_B] = 0.29;
            d[ENV][POS_C + 1] = -0.39 / 48.;
            d[SLIDE][POS_B] = 0.43;
            d[PRESSURE][DRIVE_A] = 0.25;
        }
        16 => {
            k[POS_A] = 0.08;
            d[ENV][POS_A] = 0.34;
            k[NETWORK + 1] = 0.15;
            d[SLIDE][NETWORK + 1] = 0.44;
            d[PRESSURE][POS_A] = 0.29;
            fx(k, DELAY, 0.62, 0.24);
        }
        17 => {
            k[POS_A] = 0.5;
            k[POS_B] = 0.2;
            d[SLIDE][POS_A] = -0.33;
            d[PRESSURE][POS_B + 4] = 0.23;
        }
        18 => {
            k[POS_A] = 0.53;
            d[8][POS_A] = 0.09;
            d[SLIDE][POS_A] = 0.39;
            d[PRESSURE][stack(0) + 3] = 0.6;
            band(k, 2, 0.61, 0.32);
            stack_pair(k, 1, 4., 0.49);
            fx(k, REVERB, 0.71, 0.18);
        }
        19 => {
            k[MATRIX_RING + 1] = 0.39;
            k[POS_B + 1] = (k[POS_B + 1] + 0.09 / 48.).clamp(0., 1.);
            d[SLIDE][MATRIX_RING + 1] = 0.54;
            d[PRESSURE][MATRIX_FM + 1] = 0.64;
            d[ENV][MATRIX_FM + 1] = 0.37;
            fx(k, PHASER, 0.34, 0.19);
        }
        20 => {
            k[POS_A] = 0.23;
            p.design.lfos[0].division = 2;
            d[0][POS_A] = 0.22;
            d[0][CUTOFF] = 0.16;
            d[SLIDE][POS_B] = 0.39;
            d[SLIDE][RES] = -0.3;
            fx(k, DELAY, 0.59, 0.22);
        }
        21 => {
            // A parallel organ fundamental keeps the formants pitched.
            k[FILTER_SENDS[1] + 1] = 0.44;
            k[core_corners(0)[1]] = Program::core(crate::studio::CORE_FORMANT);
            k[core_axes(0)[0]] = 0.47;
            k[MODE] = 0.12;
            k[POS_C] = 0.5;
            d[0][MODE] = 0.11;
            d[SLIDE][MODE] = 0.76;
            d[PRESSURE][POS_C] = 0.42;
        }
        22 => {
            k[DRIVE_A] = 0.33;
            k[DRIVE_A + 1] = 0.83;
            d[SLIDE][DRIVE_A] = 0.51;
            d[PRESSURE][NETWORK + 1] = 0.37;
            d[ENV][NETWORK + 1] = 0.26;
            fx(k, DELAY, 0.51, 0.14);
        }
        23 => {
            stack_pair(k, 0, 8., 0.77);
            k[POS_A] = 0.47;
            k[POS_B] = 0.26;
            d[0][POS_A] = 0.31;
            d[SLIDE][POS_B] = 0.52;
            d[PRESSURE][stack(0) + 4] = 0.46;
            fx(k, DELAY, 0.72, 0.19);
            fx(k, REVERB, 0.81, 0.28);
        }
        _ => unreachable!(),
    }
}

// Play each instrument softly, pushed, cycling through its own slide gesture,
// or as a short accent. Keep the tuning, glide and effects of the live sound.
fn scenes(p: &mut Program, i: usize) {
    for (slot, name) in PRESETS[i].scenes.into_iter().enumerate() {
        let mut sound = *p.live;
        let k = &mut sound.knobs;
        let d = &mut sound.depth;
        match slot {
            0 => {}
            1 => {
                k[CUTOFF] -= 0.08;
                k[RES] *= 0.65;
                k[ATTACK] += 0.13;
                k[RELEASE] += 0.07;
                k[POS_C + 4] *= 0.65;
                d[ENV][CUTOFF] *= 0.55;
            }
            2 => {
                for (v, push) in k.iter_mut().zip(d[PRESSURE]) {
                    *v = (*v + push * 0.64).clamp(0., 1.);
                }
                k[DRIVE_A] = (k[DRIVE_A] + 0.17).min(1.);
                k[DRIVE_A + 1] = k[DRIVE_A + 1].max(0.33);
            }
            3 => {
                for ((v, sweep), slide) in k.iter_mut().zip(&mut d[0]).zip(p.live.depth[SLIDE]) {
                    if slide != 0. {
                        *v = (*v + slide * 0.45).clamp(0., 1.);
                        *sweep = slide * 0.45;
                    }
                }
            }
            4 => {
                k[ATTACK] = 0.015;
                k[DECAY] = if i < 12 { 0.5 } else { 0.55 };
                k[SUSTAIN] = 0.08;
                k[RELEASE] = 0.24;
                d[ENV][CUTOFF] += 0.14;
            }
            _ => unreachable!(),
        }
        super::envelopes::layers(k, PRESETS[i]);
        p.bank.save(slot, &sound);
        p.bank.slots[slot].as_mut().unwrap().name = name.into();
    }
}
