//! Tuned hits and plucked strings. Each partial dies away independently.
//! Env 3 doubles as the pitch or colour transient, and Env 4 gates noise.
use super::{preset, Program, ShippedPreset};
use crate::{
    assets::Source,
    effects::{CHORUS, DELAY, POWER, REVERB},
    patch::*,
};

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 20] = [
    preset("Basement Kick", &["Percussion"], ["Kick", "Felt", "Boot", "Vault", "Tap"]),
    preset("Wire Snare", &["Percussion"], ["Wire", "Brush", "Rim", "Stairs", "Choke"]),
    preset("Tin Hat", &["Percussion"], ["Hat", "Silk", "Edge", "Open", "Pedal"]),
    preset("Railway Clave", &["Percussion"], ["Clave", "Pine", "Teak", "Tunnel", "Tick"]),
    preset("Clay Udu", &["Percussion", "Expressive"], ["Clay", "Palm", "Knuckle", "Cave", "Seal"]),
    preset("Pewter Cowbell", &["Percussion", "Bell"], ["Bell", "Cloth", "Lip", "Field", "Grip"]),
    preset("Circuit Tom", &["Percussion"], ["Tom", "Skin", "Stick", "Hangar", "Gate"]),
    preset("Seed Shaker", &["Percussion"], ["Seed", "Sand", "Bead", "Rain", "Flick"]),
    preset("Steel Petals", &["Percussion", "Bell"], ["Pan", "Rubber", "Steel", "Pool", "Stop"]),
    preset("Bottle Caps", &["Percussion", "FX"], ["Cap", "Cork", "Glass", "Drain", "Pop"]),
    preset("Thumbed Cedar", &["Pluck"], ["Cedar", "Thumb", "Nail", "Porch", "Palm"]),
    preset("Twin Courses", &["Pluck"], ["Lute", "Silk", "Quill", "Court", "Mute"]),
    preset("Porcelain Pick", &["Pluck", "Bell"], ["Glaze", "Slip", "Chip", "Kiln", "Fleck"]),
    preset("Elastic Pizz", &["Pluck", "Bass"], ["Pizz", "Gut", "Slap", "Cellar", "Damp"]),
    preset("Pocket Zither", &["Pluck", "Expressive"], ["Zither", "Felt", "Pin", "Box", "Stop"]),
    preset("Pixel Banjo", &["Pluck", "Seq"], ["Banjo", "Foam", "Bit", "Bounce", "Blip"]),
    preset("Reef Harp", &["Pluck", "Texture"], ["Reef", "Tide", "Pearl", "Lagoon", "Drop"]),
    preset("Fifth String", &["Pluck"], ["String", "Linen", "Wire", "Room", "Pinch"]),
    preset("Marble Run", &["Pluck", "Seq"], ["Marble", "Chalk", "Flint", "Spiral", "Bead"]),
    preset("Velvet Plectrum", &["Pluck", "Keys"], ["Velvet", "Suede", "Horn", "Theatre", "Mute"]),
];

// Strongest 50 ms at C3, C4 and C5, velocity 0.85, before scene variations.
#[rustfmt::skip]
const TRIM: [f32; PRESETS.len()] = [
    0.875, 1.344, 1.700, 1.005, 0.696, 1.950, 0.754, 2.040,
    0.595, 1.041, 0.687, 0.831, 0.618, 0.906, 0.643, 0.905,
    0.938, 0.820, 1.088, 0.971,
];

pub(super) fn ms(value: f32) -> f32 {
    (value / (seconds(0.) * 1000.)).log2() / 12.
}

// Engine, interval in semitones, level and decay in milliseconds.
// Fractional intervals approximate the non-harmonic modes of shells and bars.
pub(super) type Layer = (Source, f32, f32, f32);

#[rustfmt::skip]
fn layers(i: usize) -> ([Layer; 3], f32, f32) {
    use Source::*;
    // A (body), B (ring), C (attack), filter cutoff, release in ms.
    match i {
        0 => ([(Sine, -24., 0.53, 540.), (Triangle, -12., 0.16, 120.), (Noise, 0., 0.28, 24.)], 0.39, 140.),
        1 => ([(Triangle, -5., 0.32, 215.), (Sine, 3.7, 0.24, 130.), (Noise, 0., 0.51, 258.)], 0.59, 90.),
        2 => ([(Noise, 0., 0.56, 118.), (Pulse, 14.4, 0.19, 93.), (Pulse, 20.8, 0.16, 51.)], 0.77, 31.),
        3 => ([(Sine, 12., 0.47, 138.), (Sine, 22.7, 0.23, 68.), (Dsf, 19., 0.26, 31.)], 0.70, 48.),
        4 => ([(Sine, -16., 0.51, 520.), (Dsf, 0.7, 0.22, 175.), (Noise, 0., 0.21, 85.)], 0.42, 143.),
        5 => ([(Pulse, 4., 0.31, 510.), (Pulse, 9.6, 0.27, 375.), (Dsf, 23., 0.17, 61.)], 0.62, 159.),
        6 => ([(Triangle, -12., 0.46, 690.), (Sine, -3.8, 0.26, 365.), (Dsf, 5., 0.23, 164.)], 0.44, 240.),
        7 => ([(Noise, 0., 0.47, 218.), (Noise, 7.3, 0.33, 150.), (Noise, 16.4, 0.36, 86.)], 0.78, 62.),
        8 => ([(Sine, 0., 0.42, 1780.), (Sine, 12.1, 0.23, 825.), (Triangle, 19.28, 0.21, 255.)], 0.61, 482.),
        9 => ([(Dsf, 7., 0.40, 302.), (Sine, 15.6, 0.32, 179.), (Noise, 0., 0.33, 40.)], 0.69, 95.),
        10 => ([(Dsf, 0., 0.49, 1870.), (Triangle, 12., 0.17, 720.), (Noise, 0., 0.18, 49.)], 0.44, 222.),
        11 => ([(Saw, 0., 0.32, 1240.), (Saw, 0.08, 0.30, 1430.), (Pulse, 11.95, 0.16, 340.)], 0.48, 195.),
        12 => ([(Dsf, 0., 0.45, 2220.), (Sine, 19.15, 0.21, 1350.), (Dsf, 23.9, 0.18, 164.)], 0.68, 750.),
        13 => ([(Triangle, -12., 0.55, 890.), (Pulse, 0., 0.17, 230.), (Table, 12., 0.25, 74.)], 0.34, 91.),
        14 => ([(Dsf, 0., 0.43, 1580.), (Sine, 12.04, 0.16, 965.), (Saw, 19., 0.14, 85.)], 0.56, 320.),
        15 => ([(Pulse, 0., 0.29, 439.), (Triangle, 12., 0.35, 313.), (Pulse, 19., 0.14, 68.)], 0.61, 85.),
        16 => ([(Table, 0., 0.41, 3240.), (Table, 12., 0.23, 1930.), (Dsf, 24., 0.13, 327.)], 0.51, 1120.),
        17 => ([(Triangle, 0., 0.38, 1290.), (Dsf, 7.02, 0.29, 1940.), (Saw, 12., 0.14, 186.)], 0.47, 339.),
        18 => ([(Sine, 0., 0.42, 487.), (Dsf, 12., 0.21, 250.), (Sine, 24., 0.29, 92.)], 0.58, 127.),
        19 => ([(Table, 0., 0.49, 2390.), (Table, -0.04, 0.27, 1020.), (Triangle, 19., 0.18, 138.)], 0.41, 420.),
        _ => unreachable!(),
    }
}

pub(super) fn echo(k: &mut [f32; N], time: f32, feedback: f32, wet: f32) {
    let d = effect(DELAY);
    k[d..d + STRIDE].copy_from_slice(&[time, feedback, 0.88, 0.47, 0.58, wet, 1.]);
}

pub(super) fn build(p: &mut Program, i: usize) {
    voice(p, i);
    if p.live.knobs[BODY] > 0. {
        match PRESETS[i].name {
            "Clay Udu" => {
                p.design.body_topology = crate::studio::BodyTopology::Serial;
                p.live.knobs[BODY_B_MATERIAL] = 0.; // Hollow Wood chamber
                p.live.knobs[BODY_B_TUNE] = 0.5 - 7. / 48.; // -7 st
                p.live.knobs[BODY_COUPLING] = 0.42;
            }
            "Steel Petals" => {
                p.design.body_topology = crate::studio::BodyTopology::Parallel;
                p.live.knobs[BODY_B_MATERIAL] = 1. / 6.; // Glass overtone ring
                p.live.knobs[BODY_B_TUNE] = 0.75; // +12 st
                p.live.knobs[BODY_COUPLING] = 0.40;
            }
            _ => {}
        }
    }
    p.trim_layers(TRIM[i]);
    if i < 10 {
        p.live.depth[MOD_WHEEL][CUTOFF] = 0.12;
        scenes(p, i);
    } else {
        super::plucks::original(p, super::STRUCK_START + i);
    }
}

pub(super) fn strike(p: &mut Program, voices: [Layer; 3], cutoff: f32, release: f32) {
    let k = &mut p.live.knobs;
    for (j, (engine, semis, level, decay)) in voices.into_iter().enumerate() {
        p.library.set_source(k, j, engine);
        let pos = POSITIONS[j];
        k[pos + 1] = 0.5 + semis / 48.;
        k[pos + 3] = 0.5;
        k[pos + 4] = level;
        let a = ADSR[j];
        k[a..a + 4].copy_from_slice(&[0., ms(decay), 0., ms(release.min(decay))]);
    }
    let feed = ADSR[3];
    k[feed..feed + 4].copy_from_slice(&[0., ms(50.), 0., ms(25.)]);
    k[CUTOFF] = cutoff;
    k[TRACK] = 0.28;
}

fn voice(p: &mut Program, i: usize) {
    let (voices, cutoff, release) = layers(i);
    strike(p, voices, cutoff, release);
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    if i >= 10 {
        k[TRACK] = 0.69;
    }
    let snap = AMP_SOURCES[2];
    d[snap][CUTOFF] = 0.16;
    d[3][CUTOFF] = 0.09;
    d[3][POS_C + 4] = 0.10;
    d[PRESSURE][CUTOFF] = 0.14;
    d[PRESSURE][DECAY] = 0.08;
    d[SLIDE][RES] = 0.25;

    match i {
        0 => {
            // Fast pitch dive into a nearly pure sub, with a second slower drop.
            d[snap][POS_A + 1] = 0.47;
            d[AMP_SOURCES[1]][POS_A + 1] = 0.19;
            d[snap][POS_B + 1] = 0.32;
            k[DRIVE_A] = 0.21;
            d[PRESSURE][DRIVE_A] = 0.19;
            d[SLIDE][ADSR[2] + 1] = 0.19;
        }
        1 => {
            // Separate the high wire rattle from the tuned shell.
            k[SEND + 2] = 0.;
            k[FILTER_SENDS[1] + 2] = 1.;
            k[CUT2] = 0.61;
            k[MODE2] = 0.93;
            k[AUX] = 0.31;
            d[snap][POS_A + 1] = 0.08;
            d[SLIDE][CUT2] = 0.21;
            d[PRESSURE][ADSR[2] + 1] = 0.12;
        }
        2 => {
            k[MODE] = 1.;
            k[POS_B] = 0.27;
            k[POS_C] = 0.67;
            k[AUX] = 0.81;
            d[snap][CUTOFF] = -0.09;
            d[3][CUTOFF] = -0.055;
            d[SLIDE][POS_B] = 0.48;
            d[SLIDE][DECAY] = 0.21;
        }
        3 => {
            k[POS_C] = 0.28;
            k[BODY] = 0.21;
            k[226] = 0.61;
            k[228] = 0.14;
            k[BODY_FREQ_DAMP] = 0.72;
            k[231] = 0.75;
            k[BODY_REL_DAMP] = 0.45;
            d[PRESSURE][232] = 0.26;
            d[SLIDE][235] = 0.69;
        }
        4 => {
            k[POS_B] = 0.11;
            k[RES] = 0.52;
            d[snap][POS_A + 1] = -0.13;
            d[SLIDE][POS_A + 1] = 0.12;
            d[PRESSURE][POS_B] = 0.37;
        }
        5 => {
            k[POS_A] = 0.47;
            k[POS_B] = 0.52;
            k[MODE] = 0.37;
            k[RES] = 0.41;
            d[SLIDE][POS_B] = 0.28;
            d[PRESSURE][MODE] = -0.30;
        }
        6 => {
            k[POS_C] = 0.19;
            d[snap][POS_A + 1] = 0.19;
            d[snap][POS_B + 1] = 0.16;
            d[SLIDE][ADSR[2] + 1] = 0.21;
            d[PRESSURE][POS_C] = 0.45;
        }
        7 => {
            k[MODE] = 0.55;
            k[RES] = 0.49;
            k[POS_A + 3] = 0.26;
            k[POS_B + 3] = 0.78;
            k[ATTACK] = ms(13.);
            k[ADSR[1]] = ms(28.);
            k[AUX] = 0.73;
            d[snap][CUTOFF] = -0.12;
            d[SLIDE][MODE] = 0.43;
        }
        8 => {
            k[BODY] = 0.17;
            k[225] = 2. / 6.;
            k[226] = 0.48;
            k[BODY_FREQ_DAMP] = 0.26;
            k[BODY_FEEDBACK] = 0.14;
            k[235] = 0.16;
            d[snap][POS_A + 1] = -0.17 / 48.;
            d[SLIDE][235] = 0.46;
            d[PRESSURE][232] = 0.29;
        }
        9 => {
            k[POS_A] = 0.11;
            d[snap][POS_A] = 0.58;
            d[SLIDE][POS_A] = 0.33;
            d[snap][POS_B + 1] = 0.15;
            echo(k, 0.36, 0.28, 0.19);
        }
        10 => {
            k[POS_A] = 0.19;
            d[snap][POS_A] = 0.55;
            d[SLIDE][POS_A] = 0.47;
            d[PRESSURE][stack(0) + 3] = 1. / 3.;
        }
        11 => {
            k[POS_A + 3] = 0.24;
            k[POS_B + 3] = 0.76;
            super::envelopes::course(&mut p.design, k, 12.);
            k[POS_C] = 0.24;
            k[TONE] = Program::core(crate::studio::CORE_CASCADE_24);
            d[SLIDE][POS_C] = 0.54;
            d[PRESSURE][POS_B + 1] = 0.11 / 48.;
        }
        12 => {
            k[POS_A] = 0.05;
            k[POS_C] = 0.62;
            d[snap][POS_A] = 0.27;
            d[SLIDE][POS_A] = 0.24;
            d[0][POS_B + 3] = 0.37;
            echo(k, 0.72, 0.36, 0.14);
        }
        13 => {
            k[POS_B] = 0.31;
            k[POS_C] = 0.69;
            k[DRIVE_A] = 0.23;
            d[snap][POS_A + 1] = 0.048;
            d[SLIDE][POS_B] = 0.41;
            d[PRESSURE][DRIVE_A] = 0.18;
        }
        14 => {
            k[POS_A] = 0.46;
            k[stack(0) + 3] = 1. / 3.;
            k[BODY] = 0.19;
            k[225] = 0.5;
            k[226] = 0.58;
            k[BODY_FREQ_DAMP] = 0.58;
            k[235] = 0.19;
            k[BODY_REL_DAMP] = 0.48;
            d[SLIDE][235] = 0.58;
            d[PRESSURE][POS_A] = 0.26;
            d[snap][stack(0) + 4] = 0.21;
        }
        15 => {
            k[POS_A] = 0.15;
            k[POS_C] = 0.75;
            d[snap][POS_A] = 0.34;
            d[SLIDE][POS_A] = 0.52;
            echo(k, 0.47, 0.23, 0.15);
        }
        16 => {
            k[POS_A] = 0.17;
            k[stack(0)] = 1. / 3.;
            k[stack(0) + 1] = 0.084;
            k[POS_C] = 0.51;
            d[0][POS_A] = 0.13;
            d[SLIDE][POS_A] = 0.47;
            d[PRESSURE][stack(0) + 3] = 0.32;
            echo(k, 0.68, 0.48, 0.22);
        }
        17 => {
            k[POS_A + 3] = 0.37;
            k[POS_B + 3] = 0.69;
            k[POS_B] = 0.31;
            k[ADSR[1]] = ms(18.);
            d[SLIDE][POS_B] = 0.49;
            d[PRESSURE][POS_B + 4] = 0.15;
        }
        18 => {
            k[POS_B] = 0.067;
            d[snap][POS_A + 1] = 0.063;
            d[SLIDE][POS_B] = 0.48;
            d[PRESSURE][POS_C + 4] = 0.17;
            echo(k, 0.57, 0.53, 0.29);
        }
        19 => {
            k[POS_B] = 0.41;
            k[effect(CHORUS) + POWER] = 1.;
            k[effect(CHORUS) + 5] = 0.19;
            d[snap][POS_B] = 0.35;
            d[SLIDE][POS_B] = -0.33;
            d[PRESSURE][POS_B + 4] = 0.17;
        }
        _ => unreachable!(),
    }
}

// Preserve each transient's timing relative to the body across the five scenes.
fn scenes(p: &mut Program, i: usize) {
    for (slot, name) in PRESETS[i].scenes.into_iter().enumerate() {
        let mut sound = *p.live;
        let k = &mut sound.knobs;
        match slot {
            0 => {}
            1 => {
                k[POS_C + 4] *= 0.38;
                k[AUX] *= 0.42;
                k[CUTOFF] += if i == 2 { 0.07 } else { -0.09 };
                for a in ADSR {
                    k[a] += 0.08;
                }
            }
            2 => {
                k[MIX] = 0.21;
                k[CUTOFF] += if i == 2 { -0.08 } else { 0.10 };
                k[RES] += 0.09;
                k[POS_C + 4] = (1.32 * k[POS_C + 4]).min(1.);
            }
            3 => {
                for a in ADSR {
                    k[a + 1] += 0.10;
                    k[a + 3] += 0.10;
                }
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.17;
            }
            _ => {
                for a in ADSR {
                    k[a + 1] = (k[a + 1] - 0.14).max(0.);
                    k[a + 3] = (k[a + 3] - 0.12).max(0.);
                }
                k[effect(DELAY) + POWER] = 0.;
            }
        }
        p.bank.save(slot, &sound);
        p.bank.slots[slot].as_mut().unwrap().name = name.into();
    }
}
