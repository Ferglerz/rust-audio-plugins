//! Two touch-sensitive layers, each with its own amplitude and brightness.
//! The A layer passes through an OTA high-pass and low-pass in series.
//! B has an independent low-pass. C adds a sine or sweeps the ring modulator.
use super::{envelope, finish_layers, Program, ShippedPreset};
use crate::{
    assets::Source::{Pulse, Saw, Sine},
    input::AuxSendSource,
    patch::*,
    performance::{GlideMode, Mode, Priority, Retrigger},
};

const fn cs(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; 5],
) -> ShippedPreset {
    ShippedPreset {
        bank: "CS-80",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 20] = [
    cs("Brass Horizon", &["Brass", "Expressive"], ["Horizon", "Veil", "Flare", "Wide", "Calls"]),
    cs("Cup and Bell", &["Brass", "Lead"], ["Cup", "Mute", "Open", "Duo", "Tongue"]),
    cs("Harbour Horns", &["Brass", "Pad"], ["Harbour", "Fog", "Blare", "Reach", "Signal"]),
    cs("Copper Parade", &["Brass", "Keys"], ["Parade", "Soft", "March", "Front", "Hits"]),
    cs("Pressure Viola", &["Pad", "Expressive"], ["Viola", "Felt", "Bite", "Desks", "Pizz"]),
    cs("Silver Bows", &["Pad", "Texture"], ["Bows", "Silk", "Rosin", "Tutti", "Spurs"]),
    cs("Contrabass Desk", &["Bass", "Expressive"], ["Bass", "Dark", "Growl", "Divisi", "Pluck"]),
    cs("String Lanterns", &["Pad", "Keys"], ["Light", "Dim", "Gleam", "Glow", "Dots"]),
    cs("Alto Breath", &["Lead", "Expressive"], ["Alto", "Hush", "Reed", "Pair", "Puffs"]),
    cs("Glass Clarion", &["Lead", "Keys"], ["Glass", "Shade", "Clear", "Choir", "Taps"]),
    cs("Flute Balcony", &["Keys", "Pad"], ["Flutes", "Mist", "Air", "Loft", "Chiff"]),
    cs("Cathedral Reeds", &["Keys", "Expressive"], ["Reeds", "Choir", "Full", "Nave", "Steps"]),
    cs("Wool Piano", &["Keys", "Pluck"], ["Piano", "Wool", "Bright", "Duet", "Pedal"]),
    cs("Quill and Wire", &["Keys", "Pluck"], ["Quill", "Gut", "Steel", "Pairs", "Bowed"]),
    cs("Ribbon Cantor", &["Lead", "Expressive"], ["Cantor", "Hum", "Cry", "Double", "Darts"]),
    cs("Midnight Estuary", &["Pad", "Texture"], ["Night", "Dusk", "Dawn", "Stars", "Drops"]),
    cs("Chapel Alloy", &["Bell", "Keys"], ["Chapel", "Wood", "Alloy", "Halo", "Float"]),
    cs("Bowed Mercury", &["Texture", "Expressive"], ["Mercury", "Pure", "Grit", "Orbit", "Strike"]),
    cs("Falling Plates", &["Bell", "FX"], ["Plates", "Damp", "Crash", "Spin", "Rise"]),
    cs("Radio Aurora", &["FX", "Pad"], ["Aurora", "Still", "Storm", "Sweep", "Pings"]),
];

const TRIM: [f32; PRESETS.len()] = [
    1.150, 1.010, 1.405, 1.621, 1.437, 1.524, 0.831, 1.014, 1.200, 0.807, 1.100, 2.429, 1.081,
    1.316, 0.886, 1.044, 2.684, 1.381, 2.673, 1.328,
];

const CONTOUR: usize = Program::TIMBRE_ENV;
const RING_A: usize = MATRIX_RING + 2;
const RING_B: usize = MATRIX_RING + 5;

pub(super) fn build(p: &mut Program, i: usize) {
    // Each layer has its own register, pulse blend, pulse width, tuning
    // offset in cents and amp ADSR. Times are in milliseconds.
    #[rustfmt::skip]
    let (a, b, amp_a, amp_b) = match i {
        0 => ([0.,0.06,0.41,-3.], [0.,0.78,0.32,5.], [85.,610.,0.78,470.], [208.,1120.,0.61,680.]),
        1 => ([0.,0.86,0.16,0.], [0.,0.04,0.52,4.], [12.,325.,0.72,156.], [31.,425.,0.42,110.]),
        2 => ([-12.,0.04,0.48,-5.], [0.,0.09,0.34,4.], [280.,1560.,0.86,1220.], [520.,1650.,0.63,1810.]),
        3 => ([0.,0.,0.5,-2.], [12.,0.67,0.23,3.], [7.,311.,0.62,120.], [15.,210.,0.21,89.]),
        4 => ([0.,0.07,0.28,-4.], [0.,0.15,0.58,6.], [127.,1460.,0.85,547.], [56.,675.,0.43,814.]),
        5 => ([0.,0.03,0.48,-7.], [12.,0.08,0.38,5.], [352.,1340.,0.88,1700.], [640.,2290.,0.76,2510.]),
        6 => ([-12.,0.89,0.44,0.], [-12.,0.,0.5,5.], [59.,780.,0.64,229.], [129.,850.,0.32,342.]),
        7 => ([0.,0.77,0.34,-5.], [7.,0.07,0.39,4.], [193.,923.,0.67,1240.], [469.,1940.,0.39,1520.]),
        8 => ([0.,0.96,0.21,1.], [0.,0.13,0.49,-4.], [35.,480.,0.8,145.], [16.,155.,0.18,112.]),
        9 => ([0.,0.97,0.49,0.], [12.,0.87,0.47,2.], [14.,622.,0.69,280.], [3.,412.,0.24,215.]),
        10 => ([0.,0.91,0.52,-3.], [12.,0.81,0.29,4.], [48.,1020.,0.82,440.], [103.,885.,0.49,695.]),
        11 => ([-12.,0.11,0.36,-2.], [7.,0.99,0.51,1.], [11.,590.,0.97,369.], [25.,560.,0.77,635.]),
        12 => ([0.,0.91,0.45,-1.], [12.,0.12,0.34,3.], [5.,2150.,0.08,273.], [2.,336.,0.,130.]),
        13 => ([0.,0.76,0.12,-4.], [0.,0.02,0.5,5.], [2.,799.,0.,305.], [4.,1240.,0.04,365.]),
        14 => ([0.,0.04,0.46,0.], [0.,0.85,0.43,-6.], [73.,905.,0.82,302.], [158.,810.,0.51,496.]),
        15 => ([0.,0.8,0.37,-7.], [-12.,0.09,0.39,5.], [378.,2210.,0.71,2060.], [630.,3340.,0.92,3180.]),
        16 => ([0.,0.91,0.46,0.], [12.,0.05,0.37,5.], [3.,2980.,0.03,1630.], [2.,556.,0.,410.]),
        17 => ([0.,0.02,0.38,-5.], [0.,0.91,0.28,6.], [241.,1320.,0.71,1140.], [449.,2105.,0.59,1750.]),
        18 => ([-12.,0.06,0.31,2.], [7.,0.85,0.15,7.], [2.,3070.,0.,1920.], [8.,1410.,0.,825.]),
        19 => ([0.,0.83,0.22,-4.], [12.,0.09,0.5,6.], [378.,2010.,0.65,1550.], [203.,1780.,0.41,2380.]),
        _ => unreachable!(),
    };

    // High-pass, two low-pass cutoffs, resonance, contour depth, B level,
    // followed by the brightness contour shared by the two low-pass paths.
    #[rustfmt::skip]
    let ([hp, lp_a, lp_b, q, sweep, level_b], env) = match i {
        0 => ([0.23,0.32,0.35,0.22,0.31,0.2], [140.,710.,0.26,560.]),
        1 => ([0.34,0.39,0.31,0.49,0.21,0.13], [41.,348.,0.12,140.]),
        2 => ([0.09,0.27,0.36,0.23,0.28,0.24], [450.,1620.,0.48,900.]),
        3 => ([0.27,0.43,0.54,0.34,0.29,0.14], [32.,412.,0.22,96.]),
        4 => ([0.24,0.44,0.36,0.35,0.17,0.22], [58.,730.,0.33,530.]),
        5 => ([0.31,0.5,0.58,0.17,0.14,0.13], [650.,1730.,0.55,1450.]),
        6 => ([0.1,0.25,0.33,0.27,0.18,0.19], [23.,522.,0.12,260.]),
        7 => ([0.24,0.36,0.44,0.36,0.22,0.15], [311.,1120.,0.42,960.]),
        8 => ([0.29,0.46,0.39,0.41,0.18,0.19], [31.,171.,0.21,135.]),
        9 => ([0.21,0.51,0.55,0.29,0.23,0.12], [5.,475.,0.15,235.]),
        10 => ([0.25,0.33,0.46,0.14,0.11,0.1], [22.,421.,0.39,330.]),
        11 => ([0.14,0.37,0.46,0.24,0.08,0.11], [5.,352.,0.52,290.]),
        12 => ([0.22,0.35,0.53,0.24,0.25,0.11], [2.,610.,0.03,232.]),
        13 => ([0.32,0.48,0.45,0.36,0.28,0.19], [2.,338.,0.,244.]),
        14 => ([0.29,0.38,0.33,0.53,0.29,0.22], [118.,843.,0.19,443.]),
        15 => ([0.21,0.44,0.26,0.28,-0.17,0.23], [765.,2200.,0.12,1440.]),
        16 => ([0.23,0.48,0.59,0.25,0.21,0.12], [5.,727.,0.04,700.]),
        17 => ([0.36,0.47,0.42,0.49,0.27,0.24], [525.,1190.,0.27,1060.]),
        18 => ([0.18,0.51,0.53,0.54,0.33,0.17], [3.,1150.,0.05,870.]),
        19 => ([0.32,0.53,0.41,0.61,-0.19,0.22], [976.,1630.,0.22,1670.]),
        _ => unreachable!(),
    };
    p.library.set_sources(&mut p.live.knobs, [Saw, Pulse, Sine]);
    Program::timbre_envelope(&mut p.design.curves, envelope(env));
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    for (key, shape) in ADSR
        .into_iter()
        .zip([amp_a, amp_b, amp_a, [3., 245., 0.12, 175.]])
    {
        k[key..key + 4].copy_from_slice(&envelope(shape));
        d[12][key + 3] = 0.19;
    }
    k[SEND + 1] = 0.;
    k[SEND + 2] = 0.;
    k[SEND3 + 1] = 1.;
    k[SERIES] = 1.;
    k[MODE] = 1.;
    for (j, (cut, resonance)) in [(hp, q * 0.6), (lp_a, q), (lp_b, q * 0.71)]
        .into_iter()
        .enumerate()
    {
        let tone = FILTER_TONES[j];
        k[tone] = Program::core(21); // OTA
        k[tone + 1] = 1.;
        k[FILTER_KEYS[j]] = cut;
        k[FILTER_KEYS[j] + 1] = resonance;
        k[FILTER_TRACKS[j]] = [0.64, 0.55, 0.7][j];
    }
    k[RATE_1] = if matches!(i, 4..=7 | 15) { 0.29 } else { 0.46 };
    k[RATE_2] = 0.74;
    k[RATE_2 + 1] = 0.;
    for (j, [register, pulse, width, cents]) in [a, b].into_iter().enumerate() {
        let pos = POSITIONS[j];
        k[pos] = width;
        k[pos + 1] = pitch_value(register + cents / 100.);
        k[pos + 3] = if j == 0 { 0.43 } else { 0.57 };
        k[pos + 4] = if j == 0 { 0.285 } else { level_b };
        k[WAVE_X[j]] = pulse;
        k[OSC_SYMMETRY[j]] = 0.5 + cents * 0.006;
        if pulse > 0. {
            d[0][pos] = if j == 0 { 0.085 } else { -0.13 };
        }
        d[1][pos + 1] = 0.19 / 48.;
        *p.design.modifiers.get_mut(1, pos + 1) = 5; // Vibrato via wheel
        d[CONTOUR][FILTER_KEYS[j + 1]] = if j == 0 { sweep } else { sweep * 0.63 };
        d[3][FILTER_KEYS[j + 1]] = 0.075;
        d[9][FILTER_KEYS[j + 1]] = 0.2;
    }
    d[PRESSURE][CUT2] = 0.21;
    d[PRESSURE][CUT3] = 0.15;
    d[PRESSURE][POS_A + 4] = 0.078;
    d[PRESSURE][OSC_SYMMETRY[0]] = 0.1;
    d[SLIDE][CUTOFF] = 0.17;
    d[SLIDE][POS_B + 4] = 0.11;
    d[SLIDE][RES2] = 0.18;
    d[10][POS_A + 4] = -0.18;
    d[10][POS_B + 4] = 0.17;

    if i >= 16 {
        // One silent sine modulates both layers. Sweep the sidebands with
        // Env 5, keeping their offset independent of the key being held.
        let (pitch, travel, ring_a, ring_b) = [
            (0.37, 0.11, 0.58, 0.28),
            (0.04, 0.49, 0.32, 0.56),
            (0.21, 0.72, 0.82, 0.63),
            (0.74, -0.64, 0.56, 0.81),
        ][i - 16];
        k[OSC_TRACK[2]] = 0.;
        k[POS_C + 1] = pitch;
        k[RING_A] = ring_a;
        k[RING_B] = ring_b;
        d[CONTOUR][POS_C + 1] = travel;
        d[11][POS_C + 1] = 0.24;
        d[PRESSURE][RING_B] = 0.17;
        d[SLIDE][RING_A] = 0.16;
    } else {
        // A sine below the high-pass gives the lower register its weight.
        k[SEND3 + 2] = 1.;
        k[POS_C + 1] = k[POS_A + 1];
        k[POS_C + 4] = match i {
            6 | 10 | 11 | 12 => 0.105,
            1 | 3 | 5 | 13 => 0.024,
            _ => 0.056,
        };
        d[1][POS_C + 1] = 0.19 / 48.;
        *p.design.modifiers.get_mut(1, POS_C + 1) = 5;
        let pwm = if a[1] > b[1] { POS_A } else { POS_B };
        d[11][pwm] = if k[pwm] < 0.4 { 0.28 } else { -0.32 };
    }

    match i {
        0 | 1 | 3 => d[CONTOUR][POS_B + 1] = -0.29 / 48.,
        2 => d[AMP_SOURCES[1]][CUT3] = 0.14,
        4..=7 => {
            d[8][POS_B + 1] = 0.055 / 48.;
            d[0][POS_B + 3] = 0.18;
            if i == 6 {
                p.setup.mode = Mode::Mono;
                p.setup.priority = Priority::Low;
                p.setup.retrigger[1] = Retrigger::Hold;
            }
        }
        8 | 10 => {
            k[AUX] = if i == 8 { 0.023 } else { 0.051 };
            p.design.input.aux_send = AuxSendSource::Pink;
            d[PRESSURE][AUX] = 0.05;
            k[WAVE_Y[0]] = if i == 8 { 0.71 } else { 0.22 };
            if i == 8 {
                p.setup.mode = Mode::Legato;
                p.setup.retrigger[3] = Retrigger::Always;
                k[GLIDE] = 0.095;
            }
        }
        9 | 11 => k[WAVE_Y[1]] = 0.38,
        12 | 13 => {
            d[3][POS_B + 4] = 0.13;
            d[AMP_SOURCES[1]][OSC_SYMMETRY[1]] = 0.08;
            k[WAVE_Y[0]] = if i == 12 { 0.28 } else { 0.86 };
        }
        14 => {
            p.setup.mode = Mode::Legato;
            p.setup.priority = Priority::High;
            p.setup.glide_mode = GlideMode::Rate;
            p.setup.retrigger[1] = Retrigger::Always;
            k[GLIDE] = 0.29;
            d[SLIDE][POS_B + 1] = 0.25;
        }
        15 => {
            d[0][CUT3] = 0.09;
            d[8][POS_A + 3] = 0.18;
        }
        16 | 18 => k[WAVE_Y[0]] = if i == 16 { 0.19 } else { 0.48 },
        17 | 19 => d[0][POS_C + 1] = 0.018,
        _ => unreachable!(),
    }

    finish_layers(p, PRESETS[i], TRIM[i], |slot, scene| {
        let k = &mut scene.knobs;
        match slot {
            1 => {
                k[CUT2] -= 0.066;
                k[POS_B + 4] *= 0.38;
                k[RING_A] *= 0.17;
                k[RING_B] *= 0.17;
                scene.depth[CONTOUR][CUT2] *= 0.61;
            }
            2 => {
                k[CUT2] += 0.145;
                k[CUT3] += 0.12;
                k[RES2] += 0.1;
                k[OSC_SYMMETRY[1]] += 0.13;
                if i >= 16 {
                    k[RING_A] += 0.14;
                    k[RING_B] += 0.16;
                }
            }
            3 => {
                k[POS_A + 3] = 0.21;
                k[POS_B + 3] = 0.79;
                k[POS_B + 1] = (k[POS_B + 1] + 0.049 / 48.).clamp(0., 1.);
                scene.depth[0][POS_A + 3] = 0.16;
                scene.depth[0][POS_B + 3] = -0.16;
                if i >= 16 {
                    scene.depth[0][POS_C + 1] = 0.14;
                }
                for key in ADSR {
                    k[key + 3] = (k[key + 3] + 0.14).min(1.);
                }
            }
            _ => {
                let shape = match i {
                    12 | 13 | 16 => [284., 1660., 0.73, 1220.],
                    18 => {
                        k[POS_C + 1] = 0.78;
                        scene.depth[CONTOUR][POS_C + 1] = -0.71;
                        [24., 1910., 0.03, 1760.]
                    }
                    _ => [4., 385., 0., 167.],
                };
                for key in ADSR {
                    k[key..key + 4].copy_from_slice(&envelope(shape));
                }
                k[CUT2] += 0.085;
            }
        }
        // Offset the two attacks for Duet and Pairs. The piano pedal
        // leaves a fast onset, while Bowed fades in the second rank.
        match (i, slot) {
            (12, 1) => k[ATTACK] = 0.21,
            (12, 2) => scene.depth[CONTOUR][CUT3] = 0.46,
            (12, 3) => {
                k[ENV2] = 0.38;
                k[ENV2 + 1] = 0.86;
                k[POS_B + 1] = 0.75;
            }
            (12, 4) => {
                k[ATTACK..=RELEASE].copy_from_slice(&envelope([4., 4110., 0.06, 2210.]));
                k[ENV2..ENV2 + 4].copy_from_slice(&envelope([8., 2360., 0., 1280.]));
            }
            (13, 1) => k[WAVE_Y[0]] = 0.6,
            (13, 2) => k[POS_B + 1] = 0.75,
            (13, 3) => {
                k[ENV2] = 0.29;
                k[POS_B + 1] = k[POS_A + 1];
                k[POS_B + 1] = (k[POS_B + 1] + 0.11 / 48.).clamp(0., 1.);
            }
            (13, 4) => {
                k[ATTACK] = 0.09;
                k[SUSTAIN] = 0.;
                k[ENV2] = 0.64;
                scene.depth[AMP_SOURCES[1]][CUT3] = 0.27;
            }
            _ => {}
        }
    });
}
