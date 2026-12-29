//! Pitched percussion. A carries the note, B a second mode or a paired
//! instrument, and C both the audible strike and a source of sidebands.
use super::*;

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 20] = [
    preset("Concert Marimba", &["Percussion", "Keys"], ["Yarn", "Fleece", "Birch", "Roll", "Dead"]),
    preset("Boxwood Xylophone", &["Percussion", "Keys"], ["Boxwood", "Rubber", "Resin", "Chatter", "Nail"]),
    preset("Gourd Balafon", &["Percussion", "Expressive"], ["Gourd", "Skin", "Buzz", "Chorus", "Plug"]),
    preset("Bamboo Calung", &["Percussion"], ["Cane", "Air", "Node", "Answer", "Split"]),
    preset("Stone Chimes", &["Percussion", "Bell"], ["Stone", "Moss", "Flint", "Grotto", "Swing"]),
    preset("Motor Vibes", &["Percussion", "Keys", "Expressive"], ["Motor", "Still", "Fast", "Bowed", "Damp"]),
    preset("Frost Glockenspiel", &["Percussion", "Bell"], ["Steel", "Cotton", "Brass", "Ice", "Stop"]),
    preset("Suede Celesta", &["Percussion", "Keys"], ["Suede", "Hush", "Hammer", "Pedal", "Latch"]),
    preset("Paired Saron", &["Percussion", "Expressive"], ["Pair", "Single", "Beat", "Bridge", "Thumb"]),
    preset("Moon Crotales", &["Percussion", "Bell"], ["Disc", "Rubber", "Edge", "Bowed", "Twin"]),
    preset("Handbell Choir", &["Percussion", "Bell"], ["Bell", "Swing", "Shake", "Tower", "Table"]),
    preset("Minster Bells", &["Percussion", "Bell"], ["Toll", "Hum", "Crown", "Peal", "Nave"]),
    preset("Harbour Buoy", &["Percussion", "Bell", "Texture"], ["Buoy", "Fog", "Iron", "Drift", "Quay"]),
    preset("Choir Tubes", &["Percussion", "Bell"], ["Tube", "Leather", "Rawhide", "Unison", "Choke"]),
    preset("Carnival Agogo", &["Percussion", "Bell"], ["Low", "High", "Lips", "Double", "Grip"]),
    preset("Kettle Gong", &["Percussion", "Bell"], ["Boss", "Pad", "Rim", "Court", "Stop"]),
    preset("Water Gong", &["Percussion", "Expressive"], ["Dip", "Lift", "Glide", "Surge", "Splash"]),
    preset("Cloud Bowl", &["Percussion", "Bell", "Texture"], ["Bowl", "Felt", "Stick", "Rub", "Twins"]),
    preset("Concert Tam Tam", &["Percussion", "Texture"], ["Crash", "Roll", "Mallet", "Roar", "Choke"]),
    preset("Steel Tongues", &["Percussion", "Expressive"], ["Tongue", "Thumb", "Nail", "Octave", "Palm"]),
];

const CA: usize = NETWORK + 2;
const BA: usize = NETWORK + 1;
const CB: usize = NETWORK + 5;

pub(super) fn voice(p: &mut Program, i: usize) {
    use Source::*;
    // Fractional semitones allow stretched partials and beating pairs.
    // The final column is the peak C→A phase modulation from Env 4.
    #[rustfmt::skip]
    let (layers, cutoff, release, impact) = match i {
        0 => ([(Sine, -12., 0.46, 1820.), (Sine, 12., 0.18, 372.), (Dsf, 23.6, 0.11, 58.)], 0.51, 415., 0.22),
        1 => ([(Triangle, 5., 0.42, 484.), (Sine, 24., 0.23, 126.), (Noise, 0., 0.17, 29.)], 0.69, 132., 0.19),
        2 => ([(Sine, 0., 0.39, 1050.), (Dsf, 0.16, 0.21, 635.), (Triangle, 20.25, 0.16, 114.)], 0.59, 289., 0.30),
        3 => ([(Table, 0., 0.49, 718.), (Sine, 12.19, 0.22, 285.), (Noise, 0., 0.14, 89.)], 0.56, 212., 0.14),
        4 => ([(Sine, 0., 0.37, 2440.), (Sine, 17.2, 0.24, 682.), (Dsf, 23.3, 0.14, 159.)], 0.67, 803., 0.36),
        5 => ([(Sine, 0., 0.44, 4530.), (Sine, 23.94, 0.13, 1150.), (Triangle, 12., 0.11, 128.)], 0.61, 296., 0.19),
        6 => ([(Sine, 19., 0.38, 3230.), (Dsf, 23.8, 0.12, 445.), (Sine, 12.43, 0.15, 205.)], 0.78, 930., 0.32),
        7 => ([(Sine, 12., 0.39, 2180.), (Table, 0., 0.18, 410.), (Dsf, 23.65, 0.15, 153.)], 0.58, 164., 0.21),
        8 => ([(Triangle, 0., 0.32, 2030.), (Sine, 0.24, 0.26, 1770.), (Sine, 16.94, 0.18, 526.)], 0.68, 410., 0.35),
        9 => ([(Sine, 12., 0.36, 5740.), (Sine, 21.95, 0.18, 2070.), (Dsf, 18.4, 0.09, 764.)], 0.76, 2170., 0.38),
        10 => ([(Sine, 0., 0.38, 3660.), (Sine, 19.02, 0.22, 1460.), (Sine, 23.12, 0.15, 318.)], 0.72, 1030., 0.31),
        11 => ([(Sine, -12., 0.33, 7600.), (Sine, 0., 0.27, 5650.), (Dsf, 3.12, 0.18, 2460.)], 0.62, 3220., 0.42),
        12 => ([(Dsf, -5., 0.38, 4780.), (Sine, 8.91, 0.22, 2170.), (Triangle, 17.57, 0.15, 387.)], 0.54, 1820., 0.44),
        13 => ([(Sine, 0., 0.34, 5080.), (Dsf, 7.4, 0.21, 1720.), (Sine, 14.93, 0.19, 826.)], 0.69, 1420., 0.35),
        14 => ([(Triangle, 7., 0.37, 728.), (Dsf, 13.54, 0.23, 460.), (Pulse, 18.4, 0.11, 93.)], 0.66, 170., 0.26),
        15 => ([(Sine, -5., 0.40, 2280.), (Triangle, 5.07, 0.18, 1180.), (Dsf, 16.21, 0.12, 284.)], 0.60, 782., 0.41),
        16 => ([(Sine, -12., 0.38, 4840.), (Dsf, -1.57, 0.20, 2200.), (Sine, 11.22, 0.17, 593.)], 0.65, 1660., 0.29),
        17 => ([(Sine, 0., 0.33, 6970.), (Sine, -0.09, 0.21, 5970.), (Sine, 17.81, 0.17, 2360.)], 0.66, 2480., 0.18),
        18 => ([(Dsf, -19., 0.32, 7110.), (Dsf, -10.17, 0.22, 4690.), (Noise, 0., 0.20, 1420.)], 0.56, 2360., 0.28),
        19 => ([(Sine, -12., 0.39, 3130.), (Sine, 0.08, 0.21, 2340.), (Triangle, 7.35, 0.16, 326.)], 0.55, 814., 0.25),
        _ => unreachable!(),
    };
    strike(p, layers, cutoff, release);
    let s = p.live.as_mut();
    let k = &mut s.knobs;
    let d = &mut s.depth;
    k[TRACK] = 0.59;
    k[POS_B + 3] = 0.39;
    k[POS_C + 3] = 0.61;
    d[3][CUTOFF] = 0.09;
    d[3][POS_C + 4] = 0.07;
    d[ENV4_SOURCE][CA] = impact;
    *p.design.modifiers.get_mut(ENV4_SOURCE, CA) = 4; // velocity
    d[PRESSURE][POS_B + 4] = 0.11;
    d[PRESSURE][CUTOFF] = 0.13;
    d[SLIDE][POS_B + 1] = 0.24 / 48.;
    d[SLIDE][POS_B + 3] = -0.25;
    d[SLIDE][POS_C + 3] = 0.25;
    match i {
        0..=4 => {
            // Feed a short modal resonator tuned to the bar.
            k[BODY] = [0.10, 0.13, 0.08, 0.15, 0.12][i];
            k[BODY + 1] = [0., 0.17, 0.43, 0.50, 0.83][i];
            k[BODY + 2] = 0.44;
            k[BODY + 4] = [0.25, 0.13, 0.21, 0.17, 0.35][i];
            k[BODY_FREQ_DAMP] = [0.74, 0.30, 0.28, 0.56, 0.62][i];
            k[BODY + 7] = k[POS_A + 1];
            k[BODY_REL_DAMP] = [0.42, 0.22, 0.18, 0.38, 0.32][i];
            d[SLIDE][BODY + 11] = 0.68;
            d[PRESSURE][BODY + 8] = 0.32;
            if i == 2 {
                k[POS_B] = 0.41;
                d[AMP_SOURCES[1]][POS_B] = 0.36;
                d[PRESSURE][DRIVE_B] = 0.25;
            }
        }
        5 => pulse(s, 3.3, 0.29),
        6..=9 => {
            d[AMP_SOURCES[2]][BA] = [0.28, 0.13, 0.21, 0.34][i - 6];
            d[SLIDE][BA] = 0.14;
            if i == 8 {
                k[POS_A + 3] = 0.28;
                k[POS_B + 3] = 0.72;
            }
        }
        10..=14 => {
            // The sidebands from C into B outlive the initial impact.
            d[AMP_SOURCES[2]][CB] = [0.32, 0.41, 0.25, 0.29, 0.37][i - 10];
            d[SLIDE][CB] = 0.21;
            d[PRESSURE][BA] = 0.18;
            if i == 12 {
                k[POS_A] = 0.11;
                d[AMP_SOURCES[2]][POS_A] = 0.35;
            }
        }
        _ => {
            // On large discs the high modes arrive after the central blow.
            k[ENV2] = ms([13., 62., 35., 155., 8.][i - 15]);
            d[AMP_SOURCES[1]][BA] = [0.32, 0.25, 0.09, 0.47, 0.18][i - 15];
            d[SLIDE][BA] = 0.16;
            d[AMP_SOURCES[2]][POS_A + 1] = -0.24 / 48.;
            if i == 16 {
                dip(s, 3.);
            } else if i == 18 {
                k[POS_A] = 0.18;
                k[POS_B] = 0.37;
                d[AMP_SOURCES[1]][POS_B] = 0.45;
                d[AMP_SOURCES[1]][CUTOFF] = 0.21;
            }
        }
    }
}

fn soft(s: &mut Patch, attack: f32, edge: f32) {
    mix(s, [1.05, edge, edge * 0.5]);
    s.knobs[ATTACK] = ms(attack);
    s.knobs[ENV2] = s.knobs[ENV2].max(ms(attack));
    s.knobs[MATRIX_MIX] = edge;
    s.knobs[CUTOFF] -= 0.10;
}

fn hard(s: &mut Patch, ring: f32, hit: f32) {
    mix(s, [0.78, ring, hit]);
    s.knobs[CUTOFF] += 0.10;
    s.depth[ENV4_SOURCE][CA] += 0.19;
    s.depth[AMP_SOURCES[2]][MATRIX_RING + 5] = 0.42;
}

fn stop(s: &mut Patch, body: f32, ring: f32) {
    decays(s, [body, ring, ring.min(80.)]);
    for a in ADSR {
        s.knobs[a + 3] = ms(ring.min(65.));
    }
    s.knobs[BODY] *= 0.24;
    s.knobs[BODY_REL_DAMP] = 0.82;
}

fn pulse(s: &mut Patch, hz: f32, amount: f32) {
    s.knobs[RATE_1] = (hz / rate(0.)).log2() / 9.;
    for pos in POSITIONS {
        s.depth[0][pos + 4] = amount * s.knobs[pos + 4];
    }
    s.depth[0][CUTOFF] = 0.16 * amount;
    s.depth[0][CA] = 0.25 * amount;
}

fn swing(s: &mut Patch, hz: f32) {
    pulse(s, hz, 0.39);
    for pos in POSITIONS {
        s.depth[0][pos + 3] = 0.36;
        s.depth[0][pos + 1] = 0.14 / 48.;
    }
}

fn bow(s: &mut Patch, attack: f32, colour: f32) {
    mix(s, [0.93, 1.05, 0.18]);
    s.knobs[ATTACK] = ms(attack);
    s.knobs[ENV2] = ms(attack * 1.6);
    s.knobs[RELEASE] = ms(1140.);
    s.knobs[BA] = colour;
    s.depth[ENV4_SOURCE][CA] = 0.;
    s.depth[1][BA] = 0.07;
    decays(s, [7140., 4660., 134.]);
}

// Env 2 rises with the wash, then lets all three modes settle together.
fn dip(s: &mut Patch, semitones: f32) {
    for pos in POSITIONS {
        s.depth[AMP_SOURCES[1]][pos + 1] = semitones / 48.;
    }
}

pub(super) fn vary(i: usize, slot: usize, s: &mut Patch) {
    match (i, slot) {
        // Wood, bamboo and stone
        (0, 1) => soft(s, 9., 0.36),
        (0, 2) => hard(s, 1.47, 1.94),
        (0, 3) => {
            decays(s, [3580., 2610., 1760.]);
            pulse(s, 15., 0.84);
        }
        (0, 4) => stop(s, 231., 79.),
        (1, 1) => soft(s, 5., 0.52),
        (1, 2) => hard(s, 1.34, 1.81),
        (1, 3) => {
            stop(s, 269., 133.);
            echo(s, 0.26, 0.45, 0.38);
        }
        (1, 4) => {
            mix(s, [0.44, 1.66, 1.28]);
            stop(s, 115., 68.);
        }
        (2, 1) => {
            s.knobs[POS_B] = 0.11;
            soft(s, 7., 0.63);
        }
        (2, 2) => {
            s.knobs[POS_B] = 0.71;
            s.knobs[DRIVE_B] = 0.29;
            mix(s, [0.65, 1.58, 1.]);
        }
        (2, 3) => {
            s.knobs[POS_B + 1] = (s.knobs[POS_B + 1] + 0.36 / 48.).clamp(0., 1.);
            decays(s, [2290., 1840., 178.]);
            swing(s, 2.4);
        }
        (2, 4) => {
            mix(s, [1., 0.16, 1.23]);
            stop(s, 256., 161.);
        }
        (3, 1) => {
            mix(s, [0.74, 0.55, 2.]);
            s.knobs[ADSR[2]] = ms(17.);
            s.knobs[ADSR[2] + 1] = ms(420.);
        }
        (3, 2) => {
            mix(s, [0.48, 1.73, 1.21]);
            s.knobs[BODY + 11] = 0.68;
        }
        (3, 3) => {
            s.knobs[ENV2] = ms(113.);
            mix(s, [1., 1.47, 0.86]);
            echo(s, 0.44, 0.22, 0.29);
        }
        (3, 4) => {
            s.knobs[POS_B + 1] += 0.05;
            hard(s, 1.17, 1.44);
        }
        (4, 1) => soft(s, 14., 0.37),
        (4, 2) => hard(s, 1.28, 1.42),
        (4, 3) => {
            decays(s, [4580., 1440., 215.]);
            room(s, 0.72, 0.39);
        }
        (4, 4) => swing(s, 2.2),
        // Metal bars and discs
        (5, 1) => pulse(s, 3.3, 0.),
        (5, 2) => pulse(s, 7.1, 0.51),
        (5, 3) => {
            pulse(s, 3.3, 0.);
            bow(s, 214., 0.17);
        }
        (5, 4) => stop(s, 414., 161.),
        (6, 1) => soft(s, 11., 0.44),
        (6, 2) => {
            hard(s, 1.63, 1.56);
            s.knobs[POS_B] = 0.68;
        }
        (6, 3) => {
            s.knobs[POS_B + 1] = s.knobs[POS_A + 1];
            s.knobs[POS_B + 1] = (s.knobs[POS_B + 1] + 0.11 / 48.).clamp(0., 1.);
            decays(s, [5600., 4200., 520.]);
        }
        (6, 4) => stop(s, 302., 142.),
        (7, 1) => soft(s, 8., 0.32),
        (7, 2) => hard(s, 1.59, 1.55),
        (7, 3) => {
            s.knobs[RELEASE] = ms(1260.);
            decays(s, [5100., 2810., 348.]);
            room(s, 0.44, 0.18);
        }
        (7, 4) => {
            mix(s, [0.58, 1.67, 1.24]);
            stop(s, 328., 157.);
        }
        (8, 1) => {
            mix(s, [1.22, 0., 0.88]);
            s.knobs[POS_A + 3] = 0.5;
            s.depth[AMP_SOURCES[2]][BA] = 0.;
        }
        (8, 2) => {
            s.knobs[POS_B + 1] = (s.knobs[POS_B + 1] + 0.41 / 48.).clamp(0., 1.);
            decays(s, [3400., 3120., 840.]);
        }
        (8, 3) => {
            s.knobs[POS_B + 1] += 7. / 48.;
            hard(s, 1.03, 1.31);
        }
        (8, 4) => stop(s, 518., 304.),
        (9, 1) => soft(s, 6., 0.38),
        (9, 2) => hard(s, 1.37, 1.94),
        (9, 3) => bow(s, 306., 0.13),
        (9, 4) => {
            s.knobs[POS_B + 1] = s.knobs[POS_A + 1];
            s.knobs[POS_B + 1] = (s.knobs[POS_B + 1] + 0.16 / 48.).clamp(0., 1.);
            mix(s, [0.81, 1.37, 0.94]);
        }
        // Bells and tubes
        (10, 1) => swing(s, 1.7),
        (10, 2) => {
            decays(s, [4930., 3180., 1790.]);
            pulse(s, 10.7, 0.78);
        }
        (10, 3) => {
            mix(s, [0.75, 1.29, 1.27]);
            room(s, 0.83, 0.33);
        }
        (10, 4) => stop(s, 271., 169.),
        (11, 1) => soft(s, 17., 0.24),
        (11, 2) => hard(s, 1.28, 1.62),
        (11, 3) => {
            s.knobs[POS_B + 1] += 7. / 48.;
            s.knobs[ENV2] = ms(316.);
            echo(s, 0.78, 0.28, 0.27);
        }
        (11, 4) => {
            s.knobs[ATTACK] = ms(22.);
            room(s, 0.95, 0.42);
        }
        (12, 1) => {
            soft(s, 39., 0.29);
            s.depth[AMP_SOURCES[2]][POS_A] = 0.04;
        }
        (12, 2) => {
            s.knobs[POS_A] = 0.32;
            hard(s, 1.09, 1.45);
        }
        (12, 3) => {
            swing(s, 0.67);
            s.depth[0][POS_A] = 0.18;
        }
        (12, 4) => {
            stop(s, 1170., 543.);
            echo(s, 0.55, 0.24, 0.23);
        }
        (13, 1) => soft(s, 7., 0.46),
        (13, 2) => {
            hard(s, 1.31, 1.66);
            s.knobs[POS_B] = 0.57;
        }
        (13, 3) => {
            s.knobs[POS_B + 1] = 0.5;
            s.knobs[POS_B + 1] = (s.knobs[POS_B + 1] - 0.12 / 48.).clamp(0., 1.);
            s.knobs[ENV2 + 1] = ms(4410.);
        }
        (13, 4) => stop(s, 462., 257.),
        (14, 1) => {
            for pos in POSITIONS {
                s.knobs[pos + 1] += 5. / 48.;
            }
            stop(s, 570., 288.);
        }
        (14, 2) => {
            s.knobs[POS_C] = 0.13;
            hard(s, 1.38, 2.18);
        }
        (14, 3) => {
            s.knobs[ENV2] = ms(81.);
            mix(s, [0.92, 1.51, 0.87]);
            echo(s, 0.25, 0.04, 0.29);
        }
        (14, 4) => stop(s, 147., 93.),
        // Gongs, bowl and tongue drum
        (15, 1) => soft(s, 15., 0.34),
        (15, 2) => {
            hard(s, 1.68, 1.86);
            s.knobs[ENV2] = 0.;
        }
        (15, 3) => {
            s.knobs[BA] = 0.11;
            room(s, 0.61, 0.29);
        }
        (15, 4) => stop(s, 391., 218.),
        (16, 1) => dip(s, -3.),
        (16, 2) => {
            s.knobs[ENV2] = ms(288.);
            s.knobs[ENV2 + 1] = ms(4390.);
            dip(s, 7.);
        }
        (16, 3) => {
            dip(s, 0.);
            swing(s, 1.6);
            s.depth[0][POS_A + 1] = 0.036;
        }
        (16, 4) => {
            dip(s, 12.);
            s.knobs[ENV2 + 1] = ms(475.);
            hard(s, 1.41, 1.56);
        }
        (17, 1) => soft(s, 15., 0.38),
        (17, 2) => {
            hard(s, 1.02, 1.52);
            s.knobs[ENV2] = ms(6.);
        }
        (17, 3) => bow(s, 382., 0.27),
        (17, 4) => {
            s.knobs[POS_B + 1] = (s.knobs[POS_B + 1] - 0.24 / 48.).clamp(0., 1.);
            s.knobs[POS_B + 3] = 0.19;
            s.knobs[POS_A + 3] = 0.77;
        }
        (18, 1) => {
            pulse(s, 12.8, 0.46);
            s.knobs[ATTACK] = ms(159.);
            s.knobs[ADSR[2]] = ms(73.);
        }
        (18, 2) => {
            soft(s, 12., 0.42);
            s.depth[AMP_SOURCES[1]][BA] = 0.18;
        }
        (18, 3) => {
            hard(s, 1.38, 1.51);
            s.knobs[POS_A] = 0.41;
            s.knobs[ENV2] = ms(69.);
        }
        (18, 4) => {
            s.knobs[ENV2] = ms(22.);
            stop(s, 835., 524.);
        }
        (19, 1) => soft(s, 10., 0.42),
        (19, 2) => hard(s, 1.37, 1.68),
        (19, 3) => {
            mix(s, [0.57, 1.62, 0.82]);
            s.knobs[ENV2 + 1] = ms(4420.);
        }
        (19, 4) => stop(s, 312., 171.),
        _ => unreachable!(),
    }
}
