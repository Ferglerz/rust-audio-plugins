//! Blocks, rattles, found sounds and electronic hits. Each stroke starts
//! its own cycle, so even the scrapes and ratchets work without transport.
use super::*;
use crate::modulation::Point;

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 21] = [
    preset("Maple Block", &["Percussion"], ["Block", "Mallet", "Corner", "Flam", "Pinch"]),
    preset("Split Bamboo", &["Percussion"], ["Slit", "Low", "High", "Grove", "Rods"]),
    preset("Walnut Castanets", &["Percussion", "Expressive"], ["Clack", "Left", "Right", "Double", "Roll"]),
    preset("Boot Heel", &["Percussion"], ["Heel", "Sole", "Toe", "Porch", "Shuffle"]),
    preset("Circuit Clave", &["Percussion"], ["Clave", "Muted", "High", "Alloy", "Roll"]),
    preset("Gourd Maracas", &["Percussion"], ["Shake", "Push", "Pull", "Turn", "Stop"]),
    preset("Steel Cabasa", &["Percussion", "Expressive"], ["Beads", "Rub", "Twist", "Spin", "Grab"]),
    preset("Brass Tambourine", &["Percussion"], ["Head", "Palm", "Rim", "Jingles", "Roll"]),
    preset("Notched Guiro", &["Percussion", "Expressive"], ["Scrape", "Short", "Long", "Reverse", "Knock"]),
    preset("Rainstick", &["Percussion", "Texture"], ["Tilt", "Shake", "Pebbles", "Shower", "Tip"]),
    preset("Typewriter", &["Percussion", "FX"], ["Key", "Space", "Shift", "Return", "Jam"]),
    preset("Coin Drop", &["Percussion", "FX"], ["Coin", "Copper", "Silver", "Bounce", "Spin"]),
    preset("Pipe Wrench", &["Percussion"], ["Pipe", "Handle", "Jaw", "Tank", "Rattle"]),
    preset("Leaking Tap", &["Percussion", "FX"], ["Drip", "Sink", "Spray", "Well", "Stream"]),
    preset("Spring Latch", &["Percussion", "FX"], ["Snap", "Open", "Slam", "Loose", "Lock"]),
    preset("Laser Zap", &["Percussion", "FX"], ["Zap", "Rise", "Stun", "Trail", "Bolt"]),
    preset("Pixel Pop", &["Percussion", "Seq"], ["Pop", "Coin", "Jump", "Combo", "Bit"]),
    preset("Static Burst", &["Percussion", "Texture"], ["Burst", "Sweep", "Arc", "Packet", "Hiss"]),
    preset("Ring Mod Knock", &["Percussion", "Expressive"], ["Knock", "Wood", "Alloy", "Beating", "Crush"]),
    preset("Radar Blip", &["Percussion", "FX"], ["Ping", "Sonar", "Beacon", "Search", "Dot"]),
    preset("Pencil Tap", &["Percussion"], ["Desk", "Paper", "Eraser", "Point", "Barrel"]),
];

pub(super) fn voice(p: &mut Program, i: usize) {
    use Source::*;
    if i == 20 {
        // Desk flex, pencil shaft and a brief burst of contact noise.
        // Keep the modes steady and let the contact open the filter.
        strike(
            p,
            [
                (Sine, -3.7, 0.18, 48.),
                (Triangle, 20.6, 0.26, 23.),
                (Noise, 0., 0.58, 6.),
            ],
            0.66,
            18.,
        );
        let s = &mut p.live;
        onset(s, [4., 2., 2.]);
        s.knobs[RES] = 0.28;
        s.depth[AMP_SOURCES[2]][CUTOFF] = 0.13;
        s.depth[3][CUTOFF] = 0.08;
        s.depth[3][POS_C + 4] = 0.19;
        s.depth[PRESSURE][POS_B + 4] = -0.12;
        s.depth[SLIDE][CUTOFF] = 0.11;
        return;
    }
    // Body, sympathetic tone and point of contact. The rubbing instruments
    // instead use two bands of grit above a quieter resonant shell.
    #[rustfmt::skip]
    let (layers, cut, release) = match i {
        0 => ([(Sine, 15., 0.51, 186.), (Triangle, 23.4, 0.24, 92.), (Noise, 8., 0.35, 24.)], 0.56, 62.),
        1 => ([(Triangle, 3., 0.38, 290.), (Sine, 15.7, 0.31, 211.), (Dsf, 22.2, 0.23, 44.)], 0.49, 85.),
        2 => ([(Dsf, 17., 0.31, 104.), (Sine, 22.6, 0.28, 72.), (Noise, 10.1, 0.43, 38.)], 0.75, 52.),
        3 => ([(Sine, -17., 0.46, 235.), (Triangle, -1.8, 0.29, 152.), (Noise, -8., 0.53, 51.)], 0.38, 94.),
        4 => ([(Triangle, 7., 0.33, 142.), (Dsf, 18.8, 0.27, 64.), (Noise, 0., 0.36, 17.)], 0.63, 40.),
        5 => ([(Noise, -3.7, 0.55, 198.), (Noise, 14.2, 0.38, 130.), (Triangle, 16.5, 0.12, 51.)], 0.76, 85.),
        6 => ([(Noise, 5.1, 0.49, 516.), (Dsf, 21.6, 0.19, 251.), (Noise, -13., 0.37, 360.)], 0.81, 76.),
        7 => ([(Triangle, -2., 0.26, 258.), (Dsf, 20.1, 0.24, 567.), (Noise, 8.7, 0.51, 379.)], 0.50, 173.),
        8 => ([(Noise, -7.3, 0.49, 856.), (Dsf, 12., 0.24, 611.), (Triangle, 1., 0.23, 132.)], 0.63, 75.),
        9 => ([(Noise, -11.8, 0.53, 1860.), (Noise, 9.3, 0.38, 2190.), (Dsf, 19.6, 0.14, 805.)], 0.70, 380.),
        10 => ([(Pulse, 4., 0.31, 84.), (Dsf, 16.2, 0.21, 138.), (Noise, 3., 0.52, 61.)], 0.56, 47.),
        11 => ([(Sine, 22., 0.29, 588.), (Dsf, 14.9, 0.25, 830.), (Noise, 6., 0.36, 60.)], 0.79, 242.),
        12 => ([(Triangle, -5., 0.39, 712.), (Dsf, 5.7, 0.28, 440.), (Sine, 20.8, 0.29, 226.)], 0.54, 210.),
        13 => ([(Sine, 13., 0.45, 302.), (Sine, 22.3, 0.23, 169.), (Noise, 0., 0.29, 108.)], 0.52, 93.),
        14 => ([(Dsf, 2., 0.37, 447.), (Pulse, 11.5, 0.17, 277.), (Noise, -2., 0.32, 72.)], 0.57, 128.),
        15 => ([(Sine, -8., 0.41, 398.), (Dsf, 4., 0.22, 209.), (Noise, 10., 0.23, 42.)], 0.69, 91.),
        16 => ([(Pulse, 5., 0.33, 213.), (Triangle, 17., 0.21, 144.), (Dsf, 12., 0.24, 69.)], 0.55, 61.),
        17 => ([(Noise, 12., 0.44, 381.), (Noise, -6.4, 0.51, 209.), (Saw, 17.9, 0.13, 117.)], 0.54, 94.),
        18 => ([(Sine, 2., 0.48, 432.), (Triangle, 15.8, 0.18, 327.), (Dsf, 22., 0.21, 74.)], 0.68, 127.),
        19 => ([(Sine, 19., 0.37, 380.), (Sine, 19.32, 0.22, 304.), (Dsf, 7., 0.19, 68.)], 0.57, 94.),
        _ => unreachable!(),
    };
    strike(p, layers, cut, release);
    let s = &mut p.live;
    let k = &mut s.knobs;
    let d = &mut s.depth;
    d[3][POS_C + 4] = 0.10;
    d[3][CUTOFF] = 0.07;
    d[PRESSURE][ADSR[1] + 1] = 0.11;
    d[PRESSURE][POS_B + 4] = 0.10;
    d[SLIDE][RES] = 0.23;
    d[SLIDE][CUTOFF] = 0.14;

    // A downward-only LFO can open the layers on every tooth without
    // changing their peak balance. Leave a short ramp before the next tooth.
    let lfo = &mut p.design.lfos[0];
    lfo.custom = true;
    lfo.count = 4;
    for (point, (x, y, bend)) in lfo.points.iter_mut().zip([
        (0., 0., 0.),
        (0.10, 0., -0.8),
        (0.66, -1., 0.),
        (1., 0., 0.45),
    ]) {
        *point = Point { x, y, bend };
    }
    let snap = AMP_SOURCES[2];
    match i {
        0..=4 => {
            d[snap][POS_A + 1] = [0.04, -0.023, 0.10, 0.18, 0.06][i];
            d[snap][CUTOFF] = 0.17;
            d[SLIDE][POS_B + 1] = 0.046;
            match i {
                0 => k[RES] = 0.43,
                1 => {
                    k[POS_C] = 0.18;
                    d[snap][POS_C] = 0.53;
                }
                2 => {
                    k[POS_A] = 0.26;
                    d[PRESSURE][POS_A] = 0.39;
                }
                3 => {
                    k[DRIVE_A] = 0.29;
                    k[MIX] = 0.18;
                }
                _ => {
                    k[POS_B] = 0.36;
                    k[ADSR[1]] = ms(6.);
                }
            }
        }
        5..=9 => {
            k[POS_A + 3] = 0.39;
            k[POS_B + 3] = 0.66;
            k[MODE] = [0.71, 0.88, 0.17, 0.42, 0.64][i - 5];
            k[RES] = [0.36, 0.25, 0.16, 0.53, 0.47][i - 5];
            match i {
                6 | 7 => k[POS_B] = 0.82,
                8 => k[POS_B] = 0.64,
                9 => k[POS_C] = 0.78,
                _ => {}
            }
            d[SLIDE][RATE_1] = -0.14;
            d[SLIDE][MODE] = 0.24;
            if i == 7 {
                // Keep the membrane low while the jingles go through a high pass.
                k[SEND + 1..=SEND + 2].fill(0.);
                k[FILTER_SENDS[1] + 1..=FILTER_SENDS[1] + 2].fill(1.);
                k[CUT2] = 0.69;
                k[MODE2] = 1.;
                d[SLIDE][CUT2] = 0.17;
                d[snap][POS_A + 1] = 0.06;
            }
            let (attacks, hz, amount) = [
                ([9., 23., 2.], 17., 0.47),
                ([4., 12., 18.], 23., 0.74),
                ([2., 12., 6.], 14., 0.39),
                ([7., 4., 2.], 21., 1.),
                ([74., 167., 17.], 11., 0.37),
            ][i - 5];
            if i == 9 {
                d[1][POS_A + 3] = 0.38;
                d[1][POS_B + 3] = -0.38;
                k[RATE_2] = 0.49;
            }
            onset(s, attacks);
            chatter(s, hz, amount);
        }
        10 => {
            k[POS_A] = 0.21;
            k[POS_B] = 0.61;
            k[ADSR[1]] = ms(19.);
        }
        11 => {
            k[POS_B] = 0.48;
            d[snap][POS_B] = 0.41;
            k[MODE] = 0.34;
        }
        12 => {
            k[POS_B] = 0.72;
            d[snap][NETWORK + 1] = 0.57;
        }
        13 => {
            d[snap][POS_A + 1] = -0.41;
            d[snap][POS_B + 1] = -0.25;
            k[RES] = 0.59;
        }
        14 => {
            k[POS_A] = 0.21;
            k[POS_B] = 0.16;
            d[1][POS_A + 1] = 0.027;
            k[RATE_2] = 0.91;
            d[snap][POS_A] = 0.67;
            d[SLIDE][RATE_2] = -0.33;
        }
        15 => {
            k[POS_B] = 0.11;
            d[ENV4_SOURCE][POS_B] = 0.44;
            d[SLIDE][ADSR[3] + 1] = 0.15;
            sweep(s, 0.66, 205.);
        }
        16 => {
            k[POS_A] = 0.41;
            k[POS_C] = 0.65;
            d[SLIDE][POS_A] = -0.32;
            d[snap][POS_A] = 0.31;
            d[snap][POS_A + 1] = -0.21;
        }
        17 => {
            k[MODE] = 0.51;
            k[RES] = 0.56;
            d[AMP_SOURCES[1]][CUTOFF] = 0.28;
        }
        18 => {
            k[MATRIX_RING + 1] = 0.63;
            k[POS_C] = 0.32;
            d[SLIDE][POS_B + 1] = -0.19;
            d[snap][NETWORK + 2] = 0.54;
        }
        19 => {
            k[POS_C] = 0.26;
            k[RES] = 0.52;
            d[snap][POS_A + 1] = 0.074;
        }
        _ => unreachable!(),
    }
}

fn onset(s: &mut Patch, times: [f32; 3]) {
    for (a, t) in ADSR.into_iter().zip(times) {
        s.knobs[a] = ms(t);
    }
}

fn chatter(s: &mut Patch, hz: f32, amount: f32) {
    s.knobs[RATE_1] = (hz / rate(0.)).log2() / 9.;
    for pos in POSITIONS {
        s.depth[0][pos + 4] = amount * s.knobs[pos + 4];
    }
}

fn tune(s: &mut Patch, semis: [f32; 3]) {
    for (pos, step) in POSITIONS.into_iter().zip(semis) {
        s.knobs[pos + 1] = 0.5 + step / 48.;
    }
}

fn sweep(s: &mut Patch, depth: f32, time: f32) {
    s.depth[ENV4_SOURCE][POS_A + 1] = depth;
    s.depth[ENV4_SOURCE][POS_B + 1] = 0.68 * depth;
    s.knobs[ADSR[3] + 1] = ms(time);
}

// A pair of sticks landing separately, with very little feedback.
fn flam(s: &mut Patch, time: f32) {
    echo(s, time, 0., 0.37);
}

// A rubbed instrument changes both the tooth spacing and the time spent in
// contact. Keep those independent of release so notes can cut the stroke off.
fn rub(s: &mut Patch, hz: f32, depth: f32, time: f32) {
    chatter(s, hz, depth);
    decays(s, [time, 0.86 * time, 0.57 * time]);
}

pub(super) fn vary(i: usize, slot: usize, s: &mut Patch) {
    match (i, slot) {
        (20, 1) => {
            mix(s, [0.78, 0.48, 1.1]);
            decays(s, [32., 14., 11.]);
            s.knobs[CUTOFF] = 0.55;
        }
        (20, 2) => {
            mix(s, [1.36, 0.28, 0.26]);
            onset(s, [5., 4., 3.]);
            s.knobs[CUTOFF] = 0.41;
        }
        (20, 3) => {
            mix(s, [0.56, 0.88, 1.32]);
            decays(s, [34., 17., 4.]);
            s.knobs[CUTOFF] = 0.76;
        }
        (20, 4) => {
            tune(s, [-3.7, 15.2, 0.]);
            mix(s, [1.08, 1.25, 0.64]);
            decays(s, [53., 37., 9.]);
        }

        (0, 1) => {
            mix(s, [1.1, 0.44, 0.21]);
            onset(s, [6., 8., 4.]);
            s.knobs[CUTOFF] = 0.43;
        }
        (0, 2) => {
            mix(s, [0.54, 1.53, 1.17]);
            decays(s, [82., 145., 38.]);
        }
        (0, 3) => {
            flam(s, 0.21);
            s.knobs[POS_B + 3] = 0.31;
        }
        (0, 4) => {
            decays(s, [48., 29., 13.]);
            s.knobs[RES] = 0.23;
        }

        (1, 1) => {
            tune(s, [-4., 8.5, 15.]);
            s.knobs[DECAY] = ms(410.);
        }
        (1, 2) => {
            tune(s, [10., 19.8, 24.]);
            s.knobs[CUTOFF] = 0.63;
        }
        (1, 3) => {
            decays(s, [615., 390., 81.]);
            room(s, 0.64, 0.26);
        }
        (1, 4) => {
            mix(s, [0.52, 1.07, 2.14]);
            s.knobs[POS_C] = 0.43;
            flam(s, 0.07);
        }

        (2, 1) => {
            tune(s, [12., 16.8, 4.]);
            s.knobs[POS_A + 3] = 0.22;
        }
        (2, 2) => {
            tune(s, [21., 24., 17.]);
            s.knobs[POS_A + 3] = 0.78;
        }
        (2, 3) => {
            flam(s, 0.35);
            s.knobs[POS_A] = 0.47;
        }
        (2, 4) => {
            rub(s, 18., 1., 960.);
            s.depth[1][POS_A + 3] = 0.39;
            s.knobs[RATE_2] = 0.83;
        }

        (3, 1) => {
            mix(s, [1., 0.46, 0.3]);
            onset(s, [12., 7., 4.]);
        }
        (3, 2) => {
            tune(s, [-6., 8., 2.]);
            mix(s, [0.49, 0.93, 1.42]);
            s.knobs[CUTOFF] = 0.61;
        }
        (3, 3) => {
            decays(s, [464., 297., 78.]);
            room(s, 0.29, 0.24);
        }
        (3, 4) => {
            mix(s, [0.69, 0.92, 1.81]);
            s.knobs[CUTOFF] = 0.57;
            onset(s, [3., 7., 55.]);
            flam(s, 0.49);
        }

        (4, 1) => {
            tune(s, [0., 12., 0.]);
            mix(s, [1., 0.55, 0.33]);
            s.knobs[CUTOFF] = 0.42;
        }
        (4, 2) => {
            tune(s, [14., 23., 0.]);
            decays(s, [81., 42., 25.]);
        }
        (4, 3) => {
            mix(s, [0.49, 1.34, 0.9]);
            s.knobs[POS_B] = 0.81;
            s.knobs[ADSR[1] + 1] = ms(296.);
        }
        (4, 4) => {
            rub(s, 13., 1., 1070.);
            s.depth[0][CUTOFF] = 0.21;
        }

        (5, 1) => {
            onset(s, [3., 7., 2.]);
            rub(s, 21., 0.25, 113.);
            s.knobs[MODE] = 0.53;
        }
        (5, 2) => {
            onset(s, [56., 83., 25.]);
            rub(s, 14., 0.31, 320.);
        }
        (5, 3) => {
            rub(s, 8., 1., 936.);
            s.depth[0][POS_A + 3] = -0.46;
            s.depth[0][POS_B + 3] = 0.5;
        }
        (5, 4) => {
            mix(s, [0.57, 0.83, 1.76]);
            decays(s, [64., 54., 79.]);
        }

        (6, 1) => {
            rub(s, 24., 0.24, 732.);
            onset(s, [32., 41., 23.]);
            s.knobs[MODE] = 0.55;
        }
        (6, 2) => {
            rub(s, 15., 0.94, 574.);
            s.depth[AMP_SOURCES[1]][CUTOFF] = -0.31;
        }
        (6, 3) => {
            rub(s, 21., 0.82, 1890.);
            s.depth[1][POS_B + 3] = 0.41;
            s.knobs[RATE_2] = 0.73;
        }
        (6, 4) => {
            decays(s, [101., 71., 48.]);
            s.knobs[POS_B] = 0.31;
        }

        (7, 1) => {
            mix(s, [1.1, 0.33, 0.25]);
            s.knobs[DECAY] = ms(143.);
        }
        (7, 2) => {
            mix(s, [0.33, 1.26, 1.12]);
            s.knobs[CUT2] = 0.57;
            onset(s, [2., 2., 3.]);
        }
        (7, 3) => {
            mix(s, [0., 1., 1.1]);
            decays(s, [95., 1160., 893.]);
        }
        (7, 4) => {
            mix(s, [0.53, 1., 1.]);
            rub(s, 17., 0.82, 2380.);
            onset(s, [6., 43., 19.]);
        }

        (8, 1) => {
            rub(s, 24., 0.90, 316.);
            s.knobs[POS_B] = 0.34;
        }
        (8, 2) => {
            rub(s, 14., 1., 1754.);
            s.depth[AMP_SOURCES[0]][RATE_1] = 0.09;
        }
        (8, 3) => {
            onset(s, [165., 131., 176.]);
            rub(s, 18., 0.87, 340.);
        }
        (8, 4) => {
            mix(s, [0.32, 0.47, 1.33]);
            decays(s, [71., 95., 255.]);
            chatter(s, 11., 0.);
        }

        (9, 1) => {
            onset(s, [10., 21., 6.]);
            rub(s, 21., 0.63, 475.);
        }
        (9, 2) => {
            mix(s, [0.71, 0.61, 1.85]);
            rub(s, 14., 0.95, 1150.);
            s.knobs[POS_C] = 0.31;
        }
        (9, 3) => {
            rub(s, 22., 0.12, 4360.);
            room(s, 0.58, 0.24);
            s.knobs[MODE] = 0.92;
        }
        (9, 4) => {
            onset(s, [275., 320., 211.]);
            rub(s, 8., 0.66, 548.);
        }

        (10, 1) => {
            tune(s, [-10., 3.2, -4.]);
            flam(s, 0.19);
        }
        (10, 2) => {
            s.knobs[POS_A] = 0.46;
            s.knobs[ADSR[1]] = ms(42.);
            mix(s, [0.67, 1.21, 0.63]);
        }
        (10, 3) => {
            rub(s, 25., 1., 1080.);
            s.depth[AMP_SOURCES[0]][RATE_1] = -0.13;
        }
        (10, 4) => {
            decays(s, [38., 33., 28.]);
            s.knobs[MIX] = 0.37;
        }

        (11, 1) => {
            tune(s, [12., 6.9, 2.]);
            s.knobs[POS_B] = 0.23;
        }
        (11, 2) => {
            s.knobs[POS_B] = 0.89;
            decays(s, [1180., 1450., 69.]);
            s.knobs[CUTOFF] = 0.88;
        }
        (11, 3) => {
            rub(s, 18., 0.94, 1125.);
            s.depth[AMP_SOURCES[0]][RATE_1] = -0.25;
        }
        (11, 4) => {
            rub(s, 22., 0.53, 2230.);
            s.knobs[RATE_2] = 0.81;
            s.depth[1][POS_B + 1] = 0.019;
        }

        (12, 1) => {
            mix(s, [1., 0.31, 0.42]);
            decays(s, [320., 164., 81.]);
        }
        (12, 2) => {
            mix(s, [0.37, 1.24, 1.13]);
            s.knobs[NETWORK + 1] = 0.43;
        }
        (12, 3) => {
            tune(s, [-15., -4.8, 11.]);
            decays(s, [1785., 877., 331.]);
            room(s, 0.55, 0.23);
        }
        (12, 4) => {
            rub(s, 22., 0.87, 874.);
            s.knobs[POS_B] = 0.45;
        }

        (13, 1) => {
            tune(s, [3., 11., 0.]);
            s.depth[AMP_SOURCES[2]][POS_A + 1] = -0.21;
        }
        (13, 2) => {
            mix(s, [0.41, 0.64, 1.73]);
            s.knobs[CUTOFF] = 0.75;
            s.knobs[ADSR[2] + 1] = ms(338.);
        }
        (13, 3) => {
            tune(s, [-6., 7., 0.]);
            room(s, 0.81, 0.24);
            echo(s, 0.56, 0.38, 0.25);
        }
        (13, 4) => {
            rub(s, 12., 1., 1530.);
            s.depth[0][POS_A + 1] = 0.16;
        }

        (14, 1) => {
            sweep(s, -0.24, 452.);
            s.knobs[RATE_2] = 0.7;
        }
        (14, 2) => {
            tune(s, [-12., -3., -7.]);
            s.knobs[MIX] = 0.32;
        }
        (14, 3) => {
            s.depth[1][POS_A + 1] = 0.12;
            s.knobs[DECAY] = ms(1120.);
        }
        (14, 4) => {
            mix(s, [1.42, 1.51, 1.4]);
            decays(s, [94., 77., 24.]);
            flam(s, 0.32);
        }

        (15, 1) => {
            tune(s, [19., 23., 10.]);
            sweep(s, -0.81, 265.);
        }
        (15, 2) => {
            sweep(s, 0.38, 82.);
            s.knobs[POS_B] = 0.74;
            s.knobs[NETWORK + 1] = 0.37;
        }
        (15, 3) => {
            sweep(s, 0.55, 489.);
            echo(s, 0.55, 0.54, 0.39);
        }
        (15, 4) => {
            decays(s, [94., 65., 31.]);
            sweep(s, 0.72, 48.);
        }

        (16, 1) => {
            tune(s, [12., 24., 19.]);
            s.knobs[POS_A] = 0.19;
        }
        (16, 2) => {
            sweep(s, -0.32, 314.);
            s.knobs[DECAY] = ms(436.);
        }
        (16, 3) => {
            rub(s, 9., 1., 1540.);
            s.depth[0][POS_A + 1] = 0.25;
            echo(s, 0.43, 0.22, 0.23);
        }
        (16, 4) => {
            decays(s, [97., 58., 63.]);
            s.knobs[POS_A] = 0.03;
            s.knobs[MIX] = 0.41;
        }

        (17, 1) => {
            s.knobs[CUTOFF] = 0.83;
            s.depth[AMP_SOURCES[1]][CUTOFF] = -0.55;
        }
        (17, 2) => {
            s.knobs[MATRIX_RING + 2] = 0.86;
            s.knobs[RES] = 0.77;
            s.depth[ENV4_SOURCE][POS_C + 1] = -0.43;
            s.knobs[ADSR[3] + 1] = ms(152.);
        }
        (17, 3) => {
            rub(s, 19., 1., 941.);
            s.depth[0][MODE] = -0.39;
        }
        (17, 4) => {
            s.knobs[MODE] = 0.97;
            mix(s, [1., 1., 0.]);
            onset(s, [73., 88., 2.]);
        }

        (18, 1) => {
            s.knobs[MATRIX_RING + 1] = 0.06;
            decays(s, [218., 83., 38.]);
        }
        (18, 2) => {
            s.knobs[MATRIX_RING + 1] = 1.;
            tune(s, [4., 21.2, 14.]);
            s.knobs[DECAY] = ms(997.);
        }
        (18, 3) => {
            tune(s, [7., 7.24, 19.]);
            mix(s, [0.78, 0.78, 0.92]);
            decays(s, [1582., 1350., 185.]);
            s.knobs[MATRIX_RING + 1] = 0.38;
        }
        (18, 4) => {
            s.knobs[NETWORK + 1] = 0.56;
            s.knobs[MIX] = 0.36;
            s.knobs[POS_C] = 0.82;
        }

        (19, 1) => {
            tune(s, [7., 7.08, -5.]);
            room(s, 0.69, 0.32);
        }
        (19, 2) => {
            tune(s, [15., 22., 3.]);
            echo(s, 0.64, 0.46, 0.34);
        }
        (19, 3) => {
            rub(s, 6., 0.91, 2140.);
            s.knobs[RATE_2] = 0.51;
            s.depth[1][POS_A + 3] = 0.48;
        }
        (19, 4) => {
            decays(s, [84., 58., 23.]);
            mix(s, [1., 0.62, 0.47]);
        }
        _ => unreachable!(),
    }
}
