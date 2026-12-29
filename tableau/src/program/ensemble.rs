//! Polyphonic instruments and rhythmic / textural voices.
use super::{preset, Program, ShippedPreset};
use crate::{
    assets::Source::{self, *},
    effects::{CHORUS, DELAY, FLANGER, PHASER, POWER, REVERB, STEREOIZER},
    modulation::{Lfo, Point},
    patch::*,
};

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 26] = [
    preset("Felt Circuit", &["Keys", "Expressive"], ["Felt", "Pillow", "Tines", "Waver", "Room"]),
    preset("Reed Basket", &["Keys"], ["Reeds", "Cloth", "Buzz", "Fan", "Hall"]),
    preset("Parlour Pipes", &["Keys"], ["Pipes", "Flute", "Stops", "Leslie", "Choir"]),
    preset("Rubber Hammers", &["Keys", "Hybrid"], ["Rubber", "Foam", "Hard", "Shake", "Stage"]),
    preset("Violet Combo", &["Keys"], ["Combo", "Mute", "Treble", "Trem", "Club"]),
    preset("Sugar Piano", &["Keys", "Bell"], ["Sugar", "Soft", "Glass", "Swirl", "Air"]),
    preset("School Harmonium", &["Keys", "Expressive"], ["Pump", "Close", "Open", "Sway", "Chapel"]),
    preset("Busker Mute", &["Brass", "Expressive"], ["Mute", "Cup", "Bite", "Vibrato", "Street"]),
    preset("Town Criers", &["Brass"], ["Call", "Hush", "Shout", "Shake", "Square"]),
    preset("French Velvet", &["Brass", "Pad"], ["Horn", "Veil", "Forte", "Waves", "Loft"]),
    preset("Valve Punch", &["Brass", "Keys"], ["Punch", "Low", "Rip", "Wobble", "Arena"]),
    preset("Tea Service", &["Bell"], ["China", "Clay", "Rim", "Turn", "Table"]),
    preset("Cast Iron Steps", &["Bell", "Hybrid"], ["Iron", "Rust", "Steel", "Swing", "Tower"]),
    preset("Two Glasses", &["Bell", "Expressive"], ["Toast", "Wine", "Ring", "Tilt", "Echo"]),
    preset("Porcelain Wire", &["Bell", "Keys"], ["Wire", "Wool", "Glaze", "Wheel", "Distance"]),
    preset("Hocket Box", &["Seq", "Keys"], ["Hocket", "Bass", "Reed", "Leap", "Bounce"]),
    preset("Skip Stitch", &["Seq"], ["Stitch", "Thick", "Thin", "Skip", "Seam"]),
    preset("Three Against Four", &["Seq", "Bell"], ["Clocks", "Four", "Three", "Race", "Repeat"]),
    preset("Turnstile", &["Seq", "Texture"], ["Wheel", "Slow", "Air", "Spin", "Return"]),
    preset("Dust Loom", &["Texture", "Hybrid"], ["Dust", "Felt", "Thread", "Weave", "Mist"]),
    preset("Salt Cathedral", &["Texture", "Pad"], ["Salt", "Stone", "Light", "Tide", "Nave"]),
    preset("Distant Freight", &["Texture", "Hybrid"], ["Rail", "Earth", "Steel", "Roll", "Tunnel"]),
    preset("Linen Strings", &["Pad", "Expressive"], ["Linen", "Wool", "Silk", "Flutter", "Hall"]),
    preset("Tin Elevator", &["FX"], ["Lift", "Cellar", "Roof", "Cable", "Shaft"]),
    preset("Weather Balloon", &["FX", "Texture"], ["Rise", "Shade", "Sun", "Gust", "Cloud"]),
    preset("Relay Fault", &["FX", "Seq"], ["Relay", "Low", "Spark", "Short", "Echo"]),
];

// Strongest 50 ms at C3, C4 and C5, velocity 0.85, before scene variations.
#[rustfmt::skip]
const TRIM: [f32; PRESETS.len()] = [
    0.568, 1.565, 0.864, 0.967, 0.635, 0.835, 0.954, 1.960,
    1.282, 1.053, 1.156, 1.032, 1.022, 0.792, 0.768, 0.847,
    0.905, 0.712, 0.934, 1.839, 1.360, 1.306, 0.865, 1.590,
    1.950, 1.351,
];

// Set tuning in semitones and cents, position, and relative level.
fn layers(p: &mut Program, rows: [(Source, i8, i8, f32, f32); 3]) {
    for (j, (kind, key, cents, pos, gain)) in rows.into_iter().enumerate() {
        p.library.set_source(&mut p.live.knobs, j, kind);
        let a = POSITIONS[j];
        p.live.knobs[a] = pos;
        p.live.knobs[a + 1] = pitch_value(key as f32 + cents as f32 / 100.);
        p.live.knobs[a + 3] = [0.5, 0.32, 0.68][j];
        p.live.knobs[a + 4] = gain;
    }
}

fn contour([a, d, s, r]: [f32; 4]) -> [f32; 4] {
    let ms = |t: f32| (t / 2.).log2() / 12.;
    [ms(a), ms(d), s, ms(r)]
}

fn insert(k: &mut [f32; N], unit: usize, rate: f32, depth: f32, wet: f32) {
    let a = effect(unit);
    k[a] = rate;
    k[a + 1] = depth;
    k[a + 5] = wet;
    k[a + POWER] = 1.;
}

// A retriggered bar with curved falls and short ramps into each accent.
// The last point meets the first so the gate never clicks across a wrap.
fn rhythm(lfo: &mut Lfo, division: usize, accents: &[f32]) {
    lfo.division = division;
    lfo.custom = true;
    lfo.count = 2 * accents.len() + 1;
    let n = accents.len() as f32;
    for (i, &y) in accents.iter().enumerate() {
        lfo.points[2 * i] = Point {
            x: i as f32 / n,
            y,
            bend: -0.95,
        };
        lfo.points[2 * i + 1] = Point {
            x: (i as f32 + 0.94) / n,
            y: -1.,
            bend: 0.,
        };
    }
    lfo.points[lfo.count - 1] = Point {
        x: 1.,
        y: accents[0],
        bend: 0.,
    };
}

pub(super) fn build(p: &mut Program, i: usize) {
    voice(p, i);
    // The organ already uses the wheel for rotary speed.
    if i != 2 {
        p.live.depth[MOD_WHEEL][CUTOFF] = 0.16;
    }
    p.trim_layers(TRIM[i]);
    scenes(p, i);
}

#[rustfmt::skip]
fn voice(p: &mut Program, i: usize) {
    // The first voice anchors the pitch, the second colours it, and the
    // last has its own attack and decay for key noise, air or a high partial.
    // Each row ends in filter cutoff, resonance, body ADSR and accent ADSR (ms).
    let (osc, cut, res, body, accent) = match i {
        0 => ([(Sine, 0, 0, 0., 0.52), (Dsf, 0, 3, 0.09, 0.26), (Sine, 19, 2, 0., 0.13)], 0.54, 0.14, [4., 3500., 0.12, 380.], [2., 320., 0., 90.]),
        1 => ([(Triangle, 0, 0, 0., 0.41), (Pulse, 0, -5, 0.31, 0.17), (Noise, 12, 0, 0., 0.053)], 0.46, 0.28, [8., 2200., 0.17, 220.], [2., 75., 0., 54.]),
        2 => ([(Table, 0, 0, 0., 0.49), (Sine, 19, 2, 0., 0.19), (Table, 12, 6, 0., 0.21)], 0.64, 0.12, [17., 360., 0.91, 120.], [5., 380., 0.29, 94.]),
        3 => ([(Additive, 0, 0, 0., 0.48), (Sine, -12, 0, 0., 0.33), (Triangle, 12, -8, 0., 0.23)], 0.48, 0.34, [5., 2100., 0.06, 180.], [3., 235., 0., 76.]),
        4 => ([(Pulse, 0, 0, 0.47, 0.28), (Table, 0, 4, 0., 0.36), (Pulse, 12, -2, 0.12, 0.14)], 0.52, 0.19, [6., 145., 0.84, 68.], [2., 180., 0.48, 52.]),
        5 => ([(Dsf, 0, 0, 0.04, 0.38), (Sine, 12, -5, 0., 0.17), (Dsf, 24, 8, 0.45, 0.09)], 0.68, 0.18, [3., 4200., 0.08, 490.], [3., 720., 0., 210.]),
        6 => ([(Saw, 0, -4, 0., 0.29), (Pulse, 0, 4, 0.22, 0.17), (Table, -12, 1, 0.19, 0.23)], 0.42, 0.26, [94., 610., 0.75, 295.], [135., 420., 0.82, 420.]),
        7 => ([(Dsf, 0, 0, 0.62, 0.35), (Pulse, 12, -6, 0.18, 0.16), (Noise, 0, 0, 0., 0.085)], 0.52, 0.54, [27., 550., 0.55, 195.], [9., 155., 0.05, 90.]),
        8 => ([(Saw, 0, -5, 0., 0.33), (Saw, 0, 7, 0., 0.28), (Dsf, 12, 0, 0.41, 0.2)], 0.47, 0.24, [46., 740., 0.67, 270.], [23., 440., 0.28, 160.]),
        9 => ([(Triangle, 0, 0, 0., 0.46), (Saw, 0, -4, 0., 0.25), (Table, -12, 4, 0., 0.21)], 0.39, 0.19, [185., 1200., 0.68, 650.], [280., 1050., 0.8, 760.]),
        10 => ([(Pulse, -12, -3, 0.43, 0.25), (Saw, 0, 5, 0., 0.3), (Saw, 12, -9, 0., 0.22)], 0.43, 0.38, [13., 435., 0.32, 125.], [6., 285., 0.05, 78.]),
        11 => ([(Sine, 0, 0, 0., 0.31), (Sine, 15, -27, 0., 0.23), (Dsf, 23, 14, 0.18, 0.12)], 0.75, 0.12, [2., 2700., 0., 940.], [2., 340., 0., 150.]),
        12 => ([(Additive, -12, 0, 0., 0.54), (Sine, 0, -2, 0., 0.26), (Sine, 18, 31, 0., 0.15)], 0.65, 0.21, [4., 6200., 0., 2200.], [2., 1450., 0., 610.]),
        13 => ([(Sine, 0, -6, 0., 0.31), (Sine, 0, 6, 0., 0.28), (Sine, 21, -15, 0., 0.18)], 0.79, 0.1, [12., 4900., 0., 1600.], [28., 1600., 0., 530.]),
        14 => ([(Dsf, 0, 0, 0.11, 0.4), (Triangle, 12, 1, 0., 0.18), (Sine, 24, -23, 0., 0.12)], 0.63, 0.24, [3., 3100., 0.02, 830.], [3., 910., 0., 270.]),
        15 => ([(Pulse, -12, 0, 0.39, 0.25), (Table, 0, 0, 0., 0.31), (Table, 12, 0, 0.29, 0.19)], 0.48, 0.31, [8., 610., 0.91, 145.], [14., 240., 0.67, 90.]),
        16 => ([(Saw, 0, 0, 0., 0.32), (Pulse, 7, 2, 0.27, 0.18), (Triangle, 12, 0, 0., 0.24)], 0.41, 0.49, [6., 520., 0.79, 96.], [6., 350., 0.54, 75.]),
        17 => ([(Sine, 0, 0, 0., 0.34), (Dsf, 12, 2, 0.17, 0.19), (Sine, 19, 2, 0., 0.15)], 0.62, 0.18, [4., 980., 0.82, 440.], [8., 580., 0.66, 310.]),
        18 => ([(Table, 0, 0, 0.21, 0.42), (Dsf, -12, 0, 0.31, 0.21), (Noise, 0, 0, 0., 0.12)], 0.46, 0.4, [42., 580., 0.72, 295.], [5., 380., 0.39, 340.]),
        19 => ([(Additive, 0, 0, 0., 0.48), (Table, 12, -3, 0.38, 0.21), (Noise, 0, 0, 0., 0.064)], 0.53, 0.32, [145., 1900., 0.52, 1200.], [350., 2800., 0.52, 1850.]),
        20 => ([(Table, -12, 0, 0., 0.4), (Dsf, 0, -6, 0.25, 0.32), (Sine, 19, 5, 0., 0.15)], 0.46, 0.26, [230., 2400., 0.72, 2300.], [1300., 3200., 0.83, 3400.]),
        21 => ([(Triangle, -24, 0, 0., 0.5), (Additive, -12, 0, 0., 0.43), (Noise, -12, 0, 0., 0.19)], 0.4, 0.43, [170., 1300., 0.63, 1750.], [44., 1200., 0.35, 640.]),
        22 => ([(Saw, 0, -3, 0., 0.3), (Table, 0, 4, 0.27, 0.37), (Triangle, 12, -4, 0., 0.21)], 0.48, 0.21, [210., 1800., 0.76, 990.], [530., 2100., 0.64, 1670.]),
        23 => ([(Dsf, -12, 0, 0.41, 0.28), (Sine, 7, -31, 0., 0.21), (Noise, 0, 0, 0., 0.15)], 0.56, 0.46, [12., 1900., 0.21, 340.], [9., 310., 0.03, 210.]),
        24 => ([(Table, 0, 0, 0.29, 0.35), (Sine, 12, 4, 0., 0.23), (Noise, 0, 0, 0., 0.2)], 0.45, 0.38, [125., 2400., 0.38, 1900.], [370., 1480., 0.28, 1450.]),
        25 => ([(Pulse, 0, 0, 0.2, 0.22), (Dsf, 17, 17, 0.75, 0.17), (Noise, 0, 0, 0., 0.24)], 0.55, 0.51, [3., 425., 0.51, 150.], [2., 110., 0.23, 95.]),
        _ => unreachable!(),
    };
    layers(p, osc);
    let k = &mut p.live.knobs;
    for (a, env) in ADSR.into_iter().zip([body, body, accent, body]) {
        k[a..a+4].copy_from_slice(&contour(env));
    }
    k[CUTOFF] = cut;
    k[RES] = res;
    k[TRACK] = 0.56;
    motion(p, i);
}

fn motion(p: &mut Program, i: usize) {
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    let accent = AMP_SOURCES[2];
    d[3][CUTOFF] = 0.1;
    d[3][POS_C + 4] = 0.055;
    d[PRESSURE][CUTOFF] = 0.17;
    d[PRESSURE][POS_B + 4] = 0.09;
    d[SLIDE][POS_B + 3] = -0.28;
    d[SLIDE][POS_C + 3] = 0.28;
    d[SLIDE][POS_C + 4] = 0.11;
    d[9][RES] = 0.26;
    d[10][effect(REVERB) + 5] = 0.33;
    insert(k, REVERB, 0.47, 0.5, 0.12);
    match i {
        0 => {
            d[accent][POS_B] = 0.32;
            d[PRESSURE][POS_B] = 0.21;
            k[RATE_1] = 0.69;
            d[0][POS_A + 3] = 0.18;
            insert(k, CHORUS, 0.26, 0.23, 0.15);
        }
        1 => {
            k[DRIVE_A] = 0.24;
            d[accent][CUTOFF] = 0.25;
            d[SLIDE][POS_B] = 0.35;
            insert(k, PHASER, 0.22, 0.68, 0.29);
        }
        2 => {
            k[RATE_1] = 0.76;
            d[0][POS_B + 3] = 0.31;
            d[0][POS_C + 3] = -0.31;
            d[0][POS_C + 1] = 0.08 / 48.;
            d[MOD_WHEEL][RATE_1] = -0.29;
        }
        3 => {
            k[additive(0)..additive(0) + 7]
                .copy_from_slice(&[0.4, 0.52, 0.27, 0.29, 0.1, 0.52, 0.1]);
            d[accent][POS_B + 1] = 0.38 / 48.;
            d[SLIDE][additive(0) + 6] = 0.41;
        }
        4 => {
            k[RATE_1] = 0.72;
            d[0][POS_A] = 0.12;
            d[0][POS_B + 4] = 0.061;
            k[DRIVE_B] = 0.32;
            insert(k, FLANGER, 0.25, 0.46, 0.13);
        }
        5 => {
            d[accent][POS_A] = 0.24;
            d[SLIDE][POS_C] = 0.34;
            insert(k, DELAY, 0.36, 0.25, 0.13);
        }
        6 => {
            k[RATE_1] = 0.31;
            d[0][CUTOFF] = 0.07;
            d[0][POS_B] = 0.12;
            d[1][POS_C + 1] = 0.03 / 48.;
            d[PRESSURE][POS_C] = 0.41;
        }
        7..=10 => {
            let j = i - 7;
            k[RATE_1] = 0.74;
            d[0][POS_A + 1] = [0.06, 0.03, 0.04, 0.01][j] / 48.;
            d[accent][CUTOFF] = [0.13, 0.23, 0.09, 0.31][j];
            d[accent][POS_B + 1] = [-0.21, -0.31, -0.14, 0.27][j] / 48.;
            d[SLIDE][RES] = 0.23;
            if i == 7 {
                k[MODE] = 0.30;
                d[SLIDE][MODE] = -0.29;
                d[PRESSURE][POS_A] = 0.26;
            } else {
                k[stack(1)] = 1. / 3.;
                k[stack(1) + 1] = [0., 0.18, 0.12, 0.07][j];
                insert(k, CHORUS, 0.31, 0.36, 0.18);
            }
        }
        11..=14 => {
            let j = i - 11;
            k[NETWORK + 2] = [0.021, 0., 0.012, 0.033][j];
            d[accent][NETWORK + 2] = [0.078, 0., 0.041, 0.12][j];
            d[SLIDE][NETWORK + 2] = 0.084;
            if i == 12 {
                k[additive(0)..additive(0) + 7]
                    .copy_from_slice(&[0.57, 0.59, 0.08, 0.19, 0.3, 0.15, 0.33]);
                d[PRESSURE][additive(0) + 3] = 0.48;
            }
            if i == 13 {
                k[POS_A + 3] = 0.79;
                k[POS_B + 3] = 0.21;
                d[0][POS_C + 1] = 0.08 / 48.;
            }
            insert(k, REVERB, [0.33, 0.83, 0.7, 0.52][j], 0.69, 0.23);
        }
        15..=18 | 25 => {
            let (a, b): (&[f32], &[f32]) = match i {
                15 => (&[1., -1., 0.55, -1.], &[-1., 0.72, -1., 1.]),
                16 => (&[1., 0.2, -1., 0.83, -1., 0.46], &[0.4, -1., 1.]),
                17 => (&[1., 0.28, 0.74, 0.28], &[0.44, 1., 0.44]),
                18 => (&[1., -0.14, 0.58], &[1., 0.41, -1., 0.76, -1.]),
                _ => (&[1., -1., 0.2, 0.7, -1., 0.42, 0.12], &[0.52, -1., 1., -1.]),
            };
            rhythm(&mut p.design.lfos[0], if i == 25 { 4 } else { 5 }, a);
            rhythm(&mut p.design.lfos[1], 5, b);
            d[0][POS_A + 4] = k[POS_A + 4] * 0.9;
            d[1][POS_B + 4] = k[POS_B + 4] * 0.95;
            d[1][POS_C + 4] = k[POS_C + 4] * 0.8;
            d[0][CUTOFF] = 0.17;
            if i == 25 {
                d[7][POS_B + 1] = 0.21;
                d[7][POS_A] = 0.29;
                k[RANDOM] = 0.88;
            }
            insert(k, DELAY, 0.47, 0.31, 0.19);
        }
        19..=22 => {
            k[RATE_1] = 0.16;
            k[RATE_2] = 0.28;
            d[0][POS_C + 3] = 0.29;
            d[1][CUTOFF] = 0.09;
            insert(k, REVERB, 0.78, 0.82, 0.31);
            match i {
                19 => {
                    d[1][additive(0) + 2] = 0.65;
                    d[0][POS_B] = 0.32;
                    k[additive(0) + 4] = 0.12;
                    d[SLIDE][additive(0) + 4] = 0.3;
                    let s = effect(STEREOIZER);
                    k[s..s + STRIDE].copy_from_slice(&[0.44, 0.38, 0.52, 0.55, 0.72, 0.42, 1.]);
                }
                20 => {
                    k[stack(1) + 3] = 1. / 3.;
                    d[0][POS_B] = 0.21;
                    d[1][POS_C + 4] = 0.14;
                    insert(k, CHORUS, 0.11, 0.55, 0.31);
                }
                21 => {
                    k[additive(1) + 6] = 0.19;
                    d[0][additive(1) + 1] = 0.075;
                    d[1][POS_C + 4] = 0.18;
                    insert(k, FLANGER, 0.14, 0.69, 0.28);
                }
                _ => {
                    k[stack(0)] = 2. / 3.;
                    k[stack(0) + 1] = 0.14;
                    d[PRESSURE][POS_B] = 0.35;
                    d[SLIDE][stack(0) + 1] = 0.25;
                    d[0][POS_B + 1] = 0.04 / 48.;
                    let s = effect(STEREOIZER);
                    k[s..s + STRIDE].copy_from_slice(&[0.48, 0.42, 0.46, 0.54, 0.76, 0.40, 1.]);
                }
            }
        }
        23 => {
            // The cabin drops while the cable rises.
            d[2][POS_A + 1] = 0.67;
            d[2][POS_B + 1] = -0.41;
            d[accent][MATRIX_RING + 1] = 0.85;
            insert(k, FLANGER, 0.56, 0.72, 0.4);
        }
        24 => {
            d[2][POS_A + 1] = -0.46;
            d[2][POS_B + 1] = -0.26;
            d[8][POS_A] = 0.25;
            d[accent][MODE] = 0.58;
            insert(k, DELAY, 0.65, 0.56, 0.33);
        }
        _ => unreachable!(),
    }
}

fn scenes(p: &mut Program, i: usize) {
    for (slot, name) in PRESETS[i].scenes.into_iter().enumerate() {
        let mut s = *p.live;
        let k = &mut s.knobs;
        match slot {
            0 => {}
            1 => {
                k[CUTOFF] = (k[CUTOFF] - 0.14).max(0.);
                k[POS_C + 4] *= 0.22;
                k[POS_B + 4] *= 0.47;
                k[ATTACK] = (k[ATTACK] + 0.08).min(1.);
            }
            2 => {
                k[CUTOFF] = (k[CUTOFF] + 0.12).min(1.);
                k[POS_A + 4] *= 0.64;
                k[POS_B + 4] = (k[POS_B + 4] * 1.24).min(1.);
                k[POS_C + 4] = (k[POS_C + 4] * 1.56).min(1.);
                k[ADSR[2] + 1] = (k[ADSR[2] + 1] + 0.13).min(1.);
            }
            3 => {
                if p.design.lfos[0].division != 0 {
                    // Trade the two rhythms and jump the lower part an octave.
                    s.depth.swap(0, 1);
                    k[POS_A + 1] += 0.25;
                } else {
                    k[RATE_1] = if i < 15 { 0.76 } else { 0.45 };
                    s.depth[0][POS_A + 1] = (if (7..11).contains(&i) { 0.16 } else { 0.045 }) / 48.;
                    s.depth[0][POS_A + 3] = 0.32;
                    s.depth[0][POS_B + 3] = -0.29;
                    s.depth[0][CUTOFF] = 0.13;
                }
            }
            _ => {
                insert(k, REVERB, 0.79, 0.77, 0.35);
                insert(k, DELAY, if i < 11 { 0.41 } else { 0.58 }, 0.46, 0.28);
                for a in ADSR {
                    k[a + 3] = (k[a + 3] + 0.11).min(1.);
                }
            }
        }
        p.bank.save(slot, &s);
        p.bank.slots[slot].as_mut().unwrap().name = name.into();
    }
}
