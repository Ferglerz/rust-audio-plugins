//! DSP indices stay local to the renderer. DESTINATIONS defines the grouped host, preset and editor order.
use serde::{Deserialize, Serialize};
use std::array;

pub const FX: usize = 90;
pub const UNITS: usize = 15;
pub const STRIDE: usize = 7;
pub const GLIDE: usize = FX + 7 * STRIDE;
pub const INPUT_BASE: usize = GLIDE + 1;
pub const SYNC_DEPTH: usize = INPUT_BASE + 6;
pub const AUDIO: usize = SYNC_DEPTH + 6;
pub const TONE: usize = 154;
pub const PATHS: usize = 168;
pub const MATH: usize = 182;
pub const ORBIT: usize = 196;
pub const GRAIN: usize = 210;
pub const BODY: usize = 224;
pub const BODY_FREQ_DAMP: usize = 230;
pub const BODY_FEEDBACK: usize = 234;
pub const DRIFT: usize = 238;
pub const ADD: usize = 252;
// Only addresses in DESTINATIONS are exposed or stored.
pub const fn retired(i: usize) -> bool {
    CHANNEL[i] == usize::MAX
}
pub const SHAPE: usize = 280;
pub const NETWORK: usize = 294;
pub const MATRIX_FM: usize = NETWORK + 9;
pub const MATRIX_RING: usize = MATRIX_FM + 9;
pub const MATRIX_MIX: usize = MATRIX_RING + 9;
pub const CURVE_Y: usize = MATRIX_MIX + 1;
pub const CORE_PAD: usize = CURVE_Y + 7;
pub const CUT3: usize = CORE_PAD + 10;
pub const RES3: usize = CUT3 + 1;
pub const MODE3: usize = CUT3 + 2;
pub const TRACK3: usize = CUT3 + 3;
pub const WET3: usize = CUT3 + 5;
pub const TONE3: usize = CUT3 + 9;
pub const PAD3: usize = TONE3 + 7;
pub const SEND3: usize = PAD3 + 5;
pub const BLEND_X: usize = PATHS + 6;
pub const CHAIN_ORDER: usize = SEND3 + 4;
pub const BLEND_Y: usize = CHAIN_ORDER + 1;
const EXT: usize = BLEND_Y + 1;
pub const ORIGINAL_N: usize = EXT + 2 * 25;
pub const IN_MAIN_GAIN: usize = INPUT_BASE;
pub const IN_MAIN_WIDTH: usize = INPUT_BASE + 1;
pub const IN_AUX_GAIN: usize = INPUT_BASE + 2;
pub const IN_AUX_WIDTH: usize = INPUT_BASE + 3;
pub const IN_THRU_LEVEL: usize = PATHS + 13;
pub const IN_GATE_THRESH: usize = INPUT_BASE + 4;
pub const BODY_EXT_EXCITE: usize = INPUT_BASE + 5;
pub const AUDIO_EXT_MAIN: usize = ORIGINAL_N + 33;
pub const AUDIO_EXT_AUX: usize = AUDIO_EXT_MAIN + 1;
pub const FX_EXT: usize = AUDIO_EXT_AUX + 1;
pub const FX_END: usize = FX_EXT + (UNITS - 7) * STRIDE;
pub const WAVE_X: [usize; 3] = [FX_END, FX_END + 3, FX_END + 6];
pub const WAVE_Y: [usize; 3] = [FX_END + 1, FX_END + 4, FX_END + 7];
pub const OSC_TRACK: [usize; 3] = [FX_END + 2, FX_END + 5, FX_END + 8];
pub const OSC_SYMMETRY: [usize; 3] = [FX_END + 9, FX_END + 10, FX_END + 11];
// Each matrix keeps the nine A/B/C cells together. The fourth column
// (Noise to A/B/C) and fourth row (A/B/C/Noise to Noise) follow together.
pub const NOISE_PM: usize = FX_END + 12;
pub const NOISE_FM: usize = NOISE_PM + 7;
pub const NOISE_RING: usize = NOISE_FM + 7;
pub const NOISE_END: usize = NOISE_RING + 7;
pub const FILTER_MODE_Y: [usize; FILTERS] = [NOISE_END, NOISE_END + 1, NOISE_END + 2];
pub const FILTER_SPREAD: [usize; FILTERS] = [242, NOISE_END + 3, NOISE_END + 4];
pub const BODY_REL_DAMP: usize = NOISE_END + 5;
pub const BODY_B_MATERIAL: usize = NOISE_END + 6;
pub const BODY_B_TUNE: usize = NOISE_END + 7;
pub const BODY_COUPLING: usize = NOISE_END + 8;
pub const BODY_COUPLING_PRESS: usize = NOISE_END + 9;
pub const EQ_BASE: usize = BODY_COUPLING_PRESS + 1;
pub const BUS_EQ_PRE: usize = EQ_BASE;
pub const BUS_EQ_POST: usize = EQ_BASE + STRIDE;
pub const DELAY_PRE_EQ: usize = EQ_BASE + 2 * STRIDE;
pub const REVERB_PRE_EQ: usize = EQ_BASE + 3 * STRIDE;
pub const EQ_END: usize = EQ_BASE + 4 * STRIDE;
pub const AMP_LINK: usize = EQ_END;
pub const LINK_ADSR: usize = AMP_LINK + 1;
pub const N: usize = LINK_ADSR + 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EqBus {
    PreFx,
    PostFx,
    DelayPre,
    ReverbPre,
}

pub const fn eq_base(slot: EqBus) -> usize {
    match slot {
        EqBus::PreFx => BUS_EQ_PRE,
        EqBus::PostFx => BUS_EQ_POST,
        EqBus::DelayPre => DELAY_PRE_EQ,
        EqBus::ReverbPre => REVERB_PRE_EQ,
    }
}

pub fn eq_parameter(key: usize) -> Option<(EqBus, usize)> {
    if !(EQ_BASE..EQ_END).contains(&key) {
        return None;
    }
    let offset = key - EQ_BASE;
    let slot = match offset / STRIDE {
        0 => EqBus::PreFx,
        1 => EqBus::PostFx,
        2 => EqBus::DelayPre,
        _ => EqBus::ReverbPre,
    };
    Some((slot, offset % STRIDE))
}

pub const fn matrix_key(group: usize, to: usize, from: usize) -> usize {
    if to == 3 {
        NOISE_PM + 7 * group + 3 + from
    } else if from == 3 {
        NOISE_PM + 7 * group + to
    } else {
        NETWORK + 9 * group + 3 * to + from
    }
}

pub fn matrix_address(key: usize) -> Option<(usize, usize, usize)> {
    match key {
        NETWORK..MATRIX_MIX => {
            let n = key - NETWORK;
            Some((n / 9, n % 9 / 3, n % 3))
        }
        NOISE_PM..NOISE_END => {
            let n = key - NOISE_PM;
            let edge = n % 7;
            Some(if edge < 3 {
                (n / 7, edge, 3)
            } else {
                (n / 7, 3, edge - 3)
            })
        }
        _ => None,
    }
}

pub fn matrix_controls() -> impl Iterator<Item = usize> {
    (NETWORK..=MATRIX_MIX).chain(NOISE_PM..NOISE_END)
}
pub const LOWER: [[usize; 3]; 3] = [[222, 223, 416], [420, 421, 422], [426, 427, 428]];
pub const UPPER: [[usize; 3]; 3] = [[417, 418, 419], [423, 424, 425], [429, 430, 431]];
// Motion, scatter, pitch, free phase, pan, level, rate.
pub const VARIATION: [[usize; 7]; 3] = [
    [238, 239, 240, 243, 246, 247, 248],
    [432, 433, 434, 435, 436, 437, 438],
    [439, 440, 441, 442, 443, 444, 445],
];
pub fn interval(n: f32) -> f32 {
    (24. * n).round()
}
pub fn variation_key(i: usize) -> usize {
    if (432..446).contains(&i) {
        VARIATION[0][(i - 432) % 7]
    } else {
        i
    }
}

pub const AUX: usize = 221;
pub const PLAYBACK: usize = 249;
pub const fn trim(j: usize) -> usize {
    TRIM + j * 2
}
pub const fn grain(j: usize) -> usize {
    if j == 0 {
        GRAIN
    } else {
        EXT + (j - 1) * 25
    }
}
pub const fn additive(j: usize) -> usize {
    if j == 0 {
        ADD
    } else {
        grain(j) + 11
    }
}
pub const fn scan(j: usize) -> usize {
    additive(j) + 7
}
pub fn engine_control(i: usize) -> Option<(usize, usize)> {
    for j in 0..3 {
        for (base, len, offset) in [
            (trim(j), 2, 0),
            (PLAYBACK + j, 1, 2),
            (grain(j), 11, 3),
            (additive(j), 14, 14),
        ] {
            if (base..base + len).contains(&i) {
                return Some((j, i - base + offset));
            }
        }
    }
    None
}
pub const ENGINE_LABELS: [&str; 28] = [
    "Start",
    "End",
    "Playback",
    "Cloud",
    "Position",
    "Size",
    "Density",
    "Scatter",
    "Detune",
    "Width",
    "Reverse",
    "Window",
    "Freeze",
    "Grain pitch",
    "Partials",
    "Stretch",
    "Odd bias",
    "Roll off",
    "Phase",
    "Fade",
    "Inharmonic",
    "Tilt",
    "Scan pos",
    "Scan rate",
    "Blur",
    "Harmonics",
    "Transient",
    "Formants",
];

pub const FILTERS: usize = 3;
pub const FILTER_TONES: [usize; FILTERS] = [TONE, TONE + 7, TONE3];
pub const FILTER_TRACKS: [usize; FILTERS] = [TRACK, TRACK + 1, TRACK3];
pub const FILTER_MIX: [usize; FILTERS] = [WET, WET + 1, WET3];
pub const FILTER_SENDS: [usize; FILTERS] = [SEND, SEND + 4, SEND3];
const FILTER_PADS: [usize; FILTERS] = [CORE_PAD, CORE_PAD + 5, PAD3];
pub const fn curve_y(drive: usize) -> usize {
    CURVE_Y
        + match drive {
            DRIVE_A => 0,
            DRIVE_B => 1,
            DRIVE_C => 2,
            MIX => 3,
            _ => panic!("Unknown shaper"),
        }
}
pub const fn core_corners(j: usize) -> [usize; 4] {
    let i = FILTER_PADS[j];
    [FILTER_TONES[j], i, i + 1, i + 2]
}
pub const fn core_axes(j: usize) -> [usize; 2] {
    [FILTER_PADS[j] + 3, FILTER_PADS[j] + 4]
}
pub fn core_axis_filter(key: usize) -> Option<usize> {
    (0..FILTERS).find(|&j| core_axes(j).contains(&key))
}
pub fn core_weights(x: f32, y: f32) -> [f32; 4] {
    [(1. - x) * (1. - y), x * (1. - y), (1. - x) * y, x * y]
}
pub fn audio_hz(n: f32) -> f32 {
    if n <= 0.0001 {
        0.
    } else {
        20. * (8. * n).exp2()
    }
}
pub fn voice_count(osc: usize, k: &[f32; N]) -> usize {
    1 + (k[stack(osc)].clamp(0., 1.) * 15.).round() as usize
}
pub const MOD_WHEEL: usize = 4;
pub const PRESSURE: usize = 13;
pub const SLIDE: usize = 14;
pub const KEY_SOURCE: usize = 21;
pub const STRIKE_SOURCE: usize = 22;
pub const VELOCITY: usize = 3;
pub const EXPRESSION_SOURCES: [usize; 3] = [PRESSURE, SLIDE, VELOCITY];
pub const MAIN_MOD: usize = 23;
pub const AUX_MOD: usize = 24;
pub fn glide_time(n: f32) -> f32 {
    2. * n * n
}
pub const fn effect(unit: usize) -> usize {
    if unit < 7 {
        FX + STRIDE * unit
    } else {
        FX_EXT + STRIDE * (unit - 7)
    }
}
pub const ENV4_SOURCE: usize = 25;
pub const PITCH_WHEEL: usize = 26;
pub const GLIDE_VELOCITY: usize = 27;
pub const CHORD_SIZE: usize = 28;
pub const CHORD_SPAN: usize = 29;
pub const GAIN_REDUCTION: usize = 30;
pub const ORBIT_SPEED: usize = 31;
pub const ORBIT_ACCEL: usize = 32;
pub const ORBIT_DIR_X: usize = 33;
pub const ORBIT_DIR_Y: usize = 34;
pub const ORBIT_CURVATURE: usize = 35;
pub const ORBIT_PROXIMITY: usize = 36;
pub const ORBIT_MOTION_SOURCES: [usize; 6] = [
    ORBIT_SPEED,
    ORBIT_ACCEL,
    ORBIT_DIR_X,
    ORBIT_DIR_Y,
    ORBIT_CURVATURE,
    ORBIT_PROXIMITY,
];
pub const AMP_SOURCES: [usize; 4] = [2, 5, 6, ENV4_SOURCE];
pub const ADSR: [usize; 4] = [ATTACK, ENV2, ENV2 + 4, 276];
pub const CONTOURS: [usize; 5] = [ADSR[0], ADSR[1], ADSR[2], ADSR[3], LINK_ADSR];

/// Edit the shared contour only at the linked endpoint. Modulation never
/// changes the edit target under a gesture.
pub fn editing_linked(k: &[f32; N]) -> bool {
    k[AMP_LINK] >= 1. - f32::EPSILON
}

#[cfg(test)]
pub fn link_adsr<T: Copy>(k: &mut [T; N]) {
    for start in ADSR.into_iter().skip(1) {
        k.copy_within(ATTACK..=RELEASE, start);
    }
}
pub const SOURCES: [&str; 37] = [
    "LFO 1",
    "LFO 2",
    "Env 1",
    "Velocity",
    "Mod wheel",
    "Env 2",
    "Env 3",
    "Sample hold",
    "Smooth",
    "Macro 1",
    "Macro 2",
    "Macro 3",
    "Macro 4",
    "Pressure",
    "Slide",
    "LFO 3",
    "LFO 4",
    "Env 5",
    "Env 6",
    "Env 7",
    "Env 8",
    "Key",
    "Strike",
    "Main mod",
    "Aux mod",
    "Env 4",
    "Pitch wheel",
    "Glide velocity",
    "Chord size",
    "Chord span",
    "Gain reduction",
    "Orbit speed",
    "Orbit accel",
    "Orbit dir X",
    "Orbit dir Y",
    "Orbit curve",
    "Orbit prox",
];
pub const ENV2: usize = 32;
pub const RANDOM: usize = 40;
pub const OSC_NAMES: [&str; 3] = ["A", "B", "C"];
pub const SLOTS: [&str; 5] = ["1", "2", "3", "4", "5"];
pub const LIVE: usize = 0;
pub const CUES: usize = FIRST + SLOTS.len();
pub const ORBIT_CONTROLS: [usize; 6] = [196, 197, 199, 200, 201, 209];
pub const FIRST: usize = 1;

pub const POS_A: usize = 0;
pub const POS_B: usize = 5;
pub const CUTOFF: usize = 10;
pub const RES: usize = 11;
pub const MODE: usize = 12;
pub const ATTACK: usize = 13;
pub const DECAY: usize = 14;
pub const SUSTAIN: usize = 15;
pub const RELEASE: usize = 16;
pub const RATE_1: usize = 17;
pub const RATE_2: usize = 19;
pub const DRIVE_A: usize = 21;
pub const DRIVE_B: usize = 23;
pub const MIX: usize = 25;
pub const OUT: usize = 31;
pub const POS_C: usize = 42;
pub const DRIVE_C: usize = 47;
pub const STACK: usize = 49;
pub const TRIM: usize = 64;
pub const CUT2: usize = 70;
pub const RES2: usize = 71;
pub const MODE2: usize = 72;
pub const TRACK: usize = 73;
pub const WET: usize = 77;
pub const SERIES: usize = 81;
pub const SEND: usize = 82;
pub const FILTER_KEYS: [usize; FILTERS] = [CUTOFF, CUT2, CUT3];
pub const POSITIONS: [usize; 3] = [POS_A, POS_B, POS_C];
pub const DRIVES: [usize; 3] = [DRIVE_A, DRIVE_B, DRIVE_C];
pub const fn stack(osc: usize) -> usize {
    STACK + osc * 5
}
pub fn voice_value(count: usize) -> f32 {
    (count.clamp(1, 16) - 1) as f32 / 15.
}

pub const GROUPS: [(usize, &str); 56] = [
    (0, "Osc A"),
    (14, "A · Sampler"),
    (28, "A · Additive / scan"),
    (42, "Osc B"),
    (56, "B · Sampler"),
    (70, "B · Additive / scan"),
    (84, "Osc C"),
    (98, "C · Sampler"),
    (112, "C · Additive / scan"),
    (126, "Feed · Mix"),
    (132, "Filter 1"),
    (143, "F1 · Cores"),
    (154, "Filter 2"),
    (165, "F2 · Cores"),
    (176, "Filter 3"),
    (187, "F3 · Cores"),
    (198, "Filter routing"),
    (210, "Amp · Output"),
    (217, "LFOs · Envelopes"),
    (235, "Macros"),
    (249, "Scene Orbit"),
    (255, "Resonance"),
    (274, "A · Drift"),
    (281, "Waveshaper points"),
    (290, "Cross modulation"),
    (318, "Chorus"),
    (325, "Phaser"),
    (332, "Flanger"),
    (339, "Delay"),
    (346, "Reverb"),
    (353, "Compressor"),
    (360, "A · Intervals"),
    (364, "B · Intervals"),
    (370, "C · Intervals"),
    (376, "B · Drift"),
    (383, "C · Drift"),
    (390, "Audio input"),
    (399, "Sidechain comp"),
    (406, "Vocoder"),
    (413, "Spectral"),
    (420, "Waveshaper"),
    (427, "Stereoizer"),
    (434, "Pad Halo"),
    (441, "Vintage"),
    (448, "Sympathy"),
    (455, "Sustainer"),
    (462, "A · Wave / tracking"),
    (465, "B · Wave / tracking"),
    (468, "C · Wave / tracking"),
    (471, "Osc symmetry"),
    (474, "Noise modulation"),
    (495, "Pre-FX EQ"),
    (502, "Post-FX EQ"),
    (509, "Delay Pre EQ"),
    (516, "Reverb Pre EQ"),
    (523, "Amp envelope link"),
];
pub const DESTINATIONS: [usize; 528] = [
    // Osc A
    0, 1, 3, 4, 49, 50, 51, 52, 53, 21, 22, 322, 175, 146,
    // A · Sampler
    64, 65, 249, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220,
    // A · Additive / scan
    252, 253, 254, 255, 256, 257, 258, 259, 260, 261, 262, 263, 264, 265,
    // Osc B
    5, 6, 8, 9, 54, 55, 56, 57, 58, 23, 24, 323, 176, 147,
    // B · Sampler
    66, 67, 250, 366, 367, 368, 369, 370, 371, 372, 373, 374, 375, 376,
    // B · Additive / scan
    377, 378, 379, 380, 381, 382, 383, 384, 385, 386, 387, 388, 389, 390,
    // Osc C
    42, 43, 45, 46, 59, 60, 61, 62, 63, 47, 48, 324, 177, 148,
    // C · Sampler
    68, 69, 251, 391, 392, 393, 394, 395, 396, 397, 398, 399, 400, 401,
    // C · Additive / scan
    402, 403, 404, 405, 406, 407, 408, 409, 410, 411, 412, 413, 414, 415,
    // Feed · Mix
    221, 222, 223, 25, 26, 325,
    // Filter 1
    10, 11, 12, FILTER_MODE_Y[0], 73, 77, FILTER_SPREAD[0], 82, 83, 84, 85,
    // F1 · Cores
    154, 156, 157, 158, 159, 160, 329, 330, 331, 332, 333,
    // Filter 2
    70, 71, 72, FILTER_MODE_Y[1], 74, 78, FILTER_SPREAD[1], 86, 87, 88, 89,
    // F2 · Cores
    161, 163, 164, 165, 166, 167, 334, 335, 336, 337, 338,
    // Filter 3
    339, 340, 341, FILTER_MODE_Y[2], 342, 344, FILTER_SPREAD[2], 360, 361, 362, 363,
    // F3 · Cores
    348, 350, 351, 352, 353, 354, 355, 356, 357, 358, 359,
    // Filter routing
    364, 81, 168, 169, 170, 171, 172, 173, 174, 365, 152, 153,
    // Amp · Output
    13, 14, 15, 16, 31, 139, 241,
    // LFOs · Envelopes
    17, 18, 19, 20, 32, 33, 34, 35, 36, 37, 38, 39, 276, 277, 278, 279, 40, 41,
    // Macros
    182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195,
    // Scene Orbit
    196, 197, 199, 200, 201, 209,
    // Resonance
    224, 225, 226, 227, 228, 229, BODY_FREQ_DAMP, 231, 232, 233, BODY_FEEDBACK, 235, 236, 237,
    BODY_REL_DAMP, BODY_B_MATERIAL, BODY_B_TUNE, BODY_COUPLING, BODY_COUPLING_PRESS,
    // A · Drift
    238, 239, 240, 243, 246, 247, 248,
    // Transfer curve
    280, 281, 282, 283, 284, 285, 286, 287, 288,
    // Cross modulation
    294, 295, 296, 297, 298, 299, 300, 301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312,
    313, 314, 315, 316, 317, 318, 319, 320, 321,
    // Chorus
    90, 91, 92, 93, 94, 95, 96,
    // Phaser
    97, 98, 99, 100, 101, 102, 103,
    // Flanger
    104, 105, 106, 107, 108, 109, 110,
    // Delay
    111, 112, 113, 114, 115, 116, 117,
    // Reverb
    118, 119, 120, 121, 122, 123, 124,
    // Compressor
    125, 126, 127, 128, 129, 130, 131,
    // Oscillator intervals and drift
    416, 417, 418, 419, 420, 421, 422, 423, 424, 425, 426, 427, 428, 429, 430, 431, 432, 433, 434,
    435, 436, 437, 438, 439, 440, 441, 442, 443, 444, 445,
    // Audio input
    140, 141, 142, 143, IN_THRU_LEVEL, 144, 145, 449, 450,
    // Sidechain comp
    132, 133, 134, 135, 136, 137, 138,
    // Vocoder
    451, 452, 453, 454, 455, 456, 457,
    // Spectral
    458, 459, 460, 461, 462, 463, 464,
    // Waveshaper
    465, 466, 467, 468, 469, 470, 471,
    // Stereoizer
    472, 473, 474, 475, 476, 477, 478,
    // Pad Halo
    479, 480, 481, 482, 483, 484, 485,
    // Vintage
    486, 487, 488, 489, 490, 491, 492,
    // Sympathy
    493, 494, 495, 496, 497, 498, 499,
    // Sustainer
    500, 501, 502, 503, 504, 505, 506,
    WAVE_X[0], WAVE_Y[0], OSC_TRACK[0], WAVE_X[1], WAVE_Y[1], OSC_TRACK[1], WAVE_X[2], WAVE_Y[2],
    OSC_TRACK[2], // Oscillator wave blends and keyboard tracking
    OSC_SYMMETRY[0], OSC_SYMMETRY[1], OSC_SYMMETRY[2], // Oscillator symmetry
    NOISE_PM, NOISE_PM + 1, NOISE_PM + 2, NOISE_PM + 3, NOISE_PM + 4, NOISE_PM + 5, NOISE_PM + 6, // Noise PM
    NOISE_FM, NOISE_FM + 1, NOISE_FM + 2, NOISE_FM + 3, NOISE_FM + 4, NOISE_FM + 5, NOISE_FM + 6, // Noise FM
    NOISE_RING, NOISE_RING + 1, NOISE_RING + 2, NOISE_RING + 3, NOISE_RING + 4, NOISE_RING + 5,
    NOISE_RING + 6, // Noise Ring
    // Pre-FX EQ
    BUS_EQ_PRE, BUS_EQ_PRE + 1, BUS_EQ_PRE + 2, BUS_EQ_PRE + 3, BUS_EQ_PRE + 4, BUS_EQ_PRE + 5,
    BUS_EQ_PRE + 6,
    // Post-FX EQ
    BUS_EQ_POST, BUS_EQ_POST + 1, BUS_EQ_POST + 2, BUS_EQ_POST + 3, BUS_EQ_POST + 4,
    BUS_EQ_POST + 5, BUS_EQ_POST + 6,
    // Delay Pre EQ
    DELAY_PRE_EQ, DELAY_PRE_EQ + 1, DELAY_PRE_EQ + 2, DELAY_PRE_EQ + 3, DELAY_PRE_EQ + 4,
    DELAY_PRE_EQ + 5, DELAY_PRE_EQ + 6,
    // Reverb Pre EQ
    REVERB_PRE_EQ, REVERB_PRE_EQ + 1, REVERB_PRE_EQ + 2, REVERB_PRE_EQ + 3, REVERB_PRE_EQ + 4,
    REVERB_PRE_EQ + 5, REVERB_PRE_EQ + 6,
    AMP_LINK, LINK_ADSR, LINK_ADSR + 1, LINK_ADSR + 2, LINK_ADSR + 3,
];
pub const CHANNEL: [usize; N] = {
    let mut slots = [usize::MAX; N];
    let mut i = 0;
    while i < DESTINATIONS.len() {
        slots[DESTINATIONS[i]] = i;
        i += 1;
    }
    slots
};
pub const NAMES: [&str; N] = [
    "A position",
    "A pitch",
    "",
    "A pan",
    "A level",
    "B position",
    "B pitch",
    "",
    "B pan",
    "B level",
    "Cutoff",
    "Resonance",
    "Filter type",
    "Env 1 attack",
    "Env 1 decay",
    "Env 1 sustain",
    "Env 1 release",
    "LFO 1 rate",
    "LFO 1 shape",
    "LFO 2 rate",
    "LFO 2 shape",
    "A drive",
    "A curve",
    "B drive",
    "B curve",
    "Pre-filter Drive",
    "Mix curve",
    "Filter drive",
    "Filter curve",
    "Amp drive",
    "Amp curve",
    "Output",
    "Env 2 attack",
    "Env 2 decay",
    "Env 2 sustain",
    "Env 2 release",
    "Env 3 attack",
    "Env 3 decay",
    "Env 3 sustain",
    "Env 3 release",
    "Hold rate",
    "Smooth rate",
    "C position",
    "C pitch",
    "",
    "C pan",
    "C level",
    "C drive",
    "C curve",
    "A unison",
    "A detune",
    "A spread",
    "A spectral",
    "A phase warp",
    "B unison",
    "B detune",
    "B spread",
    "B spectral",
    "B phase warp",
    "C unison",
    "C detune",
    "C spread",
    "C spectral",
    "C phase warp",
    "A start",
    "A end",
    "B start",
    "B end",
    "C start",
    "C end",
    "F2 cutoff",
    "F2 resonance",
    "F2 type",
    "F1 tracking",
    "F2 tracking",
    "F1 model",
    "F2 model",
    "F1 mix",
    "F2 mix",
    "F2 drive",
    "F2 curve",
    "Chain link 1",
    "A to F1",
    "B to F1",
    "C to F1",
    "Feed to F1",
    "A to F2",
    "B to F2",
    "C to F2",
    "Feed to F2",
    "Chorus rate",
    "Chorus depth",
    "Chorus delay",
    "Chorus width",
    "Chorus feedback",
    "Chorus mix",
    "Chorus power",
    "Phaser rate",
    "Phaser depth",
    "Phaser center",
    "Phaser width",
    "Phaser feedback",
    "Phaser mix",
    "Phaser power",
    "Flanger rate",
    "Flanger depth",
    "Flanger delay",
    "Flanger width",
    "Flanger feedback",
    "Flanger mix",
    "Flanger power",
    "Delay time",
    "Delay feedback",
    "Delay ping-pong",
    "Delay low cut",
    "Delay high cut",
    "Delay mix",
    "Delay power",
    "Reverb size",
    "Reverb decay",
    "Reverb damping",
    "Reverb width",
    "Reverb pre-delay",
    "Reverb mix",
    "Reverb power",
    "Comp threshold",
    "Comp ratio",
    "Comp attack",
    "Comp release",
    "Comp makeup",
    "Comp mix",
    "Comp power",
    "SC threshold",
    "SC ratio",
    "SC attack",
    "SC release",
    "SC HPF",
    "SC mix",
    "SC power",
    "Glide",
    "Main input gain",
    "Main input width",
    "Aux input gain",
    "Aux input width",
    "Gate threshold",
    "Resonance ext excite",
    "A sync",
    "B sync",
    "C sync",
    "A extra voices",
    "B extra voices",
    "C extra voices",
    "LFO 1 audio rate",
    "LFO 2 audio rate",
    "F1 core",
    "",
    "F1 drive",
    "F1 shape",
    "F1 return",
    "F1 damp",
    "F1 delay",
    "F2 core",
    "",
    "F2 drive",
    "F2 shape",
    "F2 return",
    "F2 damp",
    "F2 delay",
    "Chain link 2",
    "Stereo",
    "Crossfeed",
    "Loop drive",
    "Loop curve",
    "Loop HP",
    "Filter blend X",
    "A sync source",
    "B sync source",
    "C sync source",
    "A fold",
    "B fold",
    "C fold",
    "Main to Effects",
    "M1 op",
    "M1 X",
    "M1 Y",
    "M1 scale",
    "M1 slew",
    "M1 steps",
    "M1 stereo",
    "M2 op",
    "M2 X",
    "M2 Y",
    "M2 scale",
    "M2 slew",
    "M2 steps",
    "M2 stereo",
    "Pad X",
    "Pad Y",
    "",
    "Playback",
    "Speed",
    "Note offset",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "Jitter",
    "A Cloud",
    "A grain position",
    "A grain size",
    "A density",
    "A scatter",
    "A grain detune",
    "A grain width",
    "A reverse",
    "A window",
    "A freeze",
    "A grain pitch",
    "Feed level",
    "A sub",
    "A sub wave",
    "Mix",
    "Material",
    "Strike",
    "Bow",
    "Decay",
    "Damping",
    "Freq damp",
    "Tune",
    "Brightness",
    "Stiffness",
    "Feedback",
    "Pickup",
    "Modes",
    "Mallet",
    "A drift",
    "A note scatter",
    "A card tune",
    "Amp timing",
    "F1 cutoff spread",
    "A free phase",
    "",
    "",
    "A pan spread",
    "A level spread",
    "A drift rate",
    "A playback",
    "B playback",
    "C playback",
    "A partials",
    "A stretch",
    "A odd bias",
    "A roll off",
    "A phase",
    "A fade",
    "A inharmonic",
    "A scan tilt",
    "A scan position",
    "A scan rate",
    "A blur",
    "A harmonics",
    "A transient",
    "A formants",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "Env 4 attack",
    "Env 4 decay",
    "Env 4 sustain",
    "Env 4 release",
    "Knot 1",
    "Knot 2",
    "Knot 3",
    "Knot 4",
    "Knot 5",
    "Knot 6",
    "Knot 7",
    "Knot 8",
    "Knot 9",
    "Pre gain",
    "Bias",
    "Asymmetry",
    "Crush",
    "Shape mix",
    "PM A to A",
    "PM B to A",
    "PM C to A",
    "PM A to B",
    "PM B to B",
    "PM C to B",
    "PM A to C",
    "PM B to C",
    "PM C to C",
    "FM A to A",
    "FM B to A",
    "FM C to A",
    "FM A to B",
    "FM B to B",
    "FM C to B",
    "FM A to C",
    "FM B to C",
    "FM C to C",
    "Ring A to A",
    "Ring B to A",
    "Ring C to A",
    "Ring A to B",
    "Ring B to B",
    "Ring C to B",
    "Ring A to C",
    "Ring B to C",
    "Ring C to C",
    "Matrix mix",
    "A curve Y",
    "B curve Y",
    "C curve Y",
    "Mix curve Y",
    "F1 curve Y",
    "F2 curve Y",
    "Amp curve Y",
    "F1 top right",
    "F1 lower left",
    "F1 lower right",
    "F1 core X",
    "F1 core Y",
    "F2 top right",
    "F2 lower left",
    "F2 lower right",
    "F2 core X",
    "F2 core Y",
    "F3 cutoff",
    "F3 resonance",
    "F3 type",
    "F3 tracking",
    "F3 model",
    "F3 mix",
    "F3 drive",
    "F3 curve X",
    "F3 curve Y",
    "F3 core",
    "",
    "F3 drive",
    "F3 shape",
    "F3 return",
    "F3 damp",
    "F3 delay",
    "F3 top right",
    "F3 lower left",
    "F3 lower right",
    "F3 core X",
    "F3 core Y",
    "Osc A to F3",
    "Osc B to F3",
    "Osc C to F3",
    "Feed to F3",
    "Filter order",
    "Filter blend Y",
    "B Cloud",
    "B grain position",
    "B grain size",
    "B density",
    "B scatter",
    "B grain detune",
    "B grain width",
    "B reverse",
    "B window",
    "B freeze",
    "B grain pitch",
    "B partials",
    "B stretch",
    "B odd bias",
    "B roll off",
    "B phase",
    "B fade",
    "B inharmonic",
    "B scan tilt",
    "B scan position",
    "B scan rate",
    "B blur",
    "B harmonics",
    "B transient",
    "B formants",
    "C Cloud",
    "C grain position",
    "C grain size",
    "C density",
    "C scatter",
    "C grain detune",
    "C grain width",
    "C reverse",
    "C window",
    "C freeze",
    "C grain pitch",
    "C partials",
    "C stretch",
    "C odd bias",
    "C roll off",
    "C phase",
    "C fade",
    "C inharmonic",
    "C scan tilt",
    "C scan position",
    "C scan rate",
    "C blur",
    "C harmonics",
    "C transient",
    "C formants",
    "A sub shift",
    "A upper",
    "A upper wave",
    "A upper shift",
    "B sub",
    "B sub wave",
    "B sub shift",
    "B upper",
    "B upper wave",
    "B upper shift",
    "C sub",
    "C sub wave",
    "C sub shift",
    "C upper",
    "C upper wave",
    "C upper shift",
    "B drift",
    "B note scatter",
    "B card tune",
    "B free phase",
    "B pan spread",
    "B level spread",
    "B drift rate",
    "C drift",
    "C note scatter",
    "C card tune",
    "C free phase",
    "C pan spread",
    "C level spread",
    "C drift rate",
    "A drift balance",
    "B drift balance",
    "C drift balance",
    "Ext Main FM",
    "Ext Aux FM",
    "Vocoder formant",
    "Vocoder attack",
    "Vocoder release",
    "Vocoder sibilance",
    "Vocoder freeze",
    "Vocoder mix",
    "Vocoder power",
    "Spectral amount",
    "Spectral tilt",
    "Spectral attack",
    "Spectral release",
    "Spectral smooth",
    "Spectral mix",
    "Spectral power",
    "Waveshaper gain",
    "Waveshaper bias",
    "Waveshaper asymmetry",
    "Waveshaper crush",
    "Waveshaper output",
    "Waveshaper mix",
    "Waveshaper power",
    "Stereoizer delay",
    "Stereoizer high pass",
    "Stereoizer spread",
    "Stereoizer width",
    "Stereoizer tone",
    "Stereoizer mix",
    "Stereoizer power",
    "Pad Halo bandwidth",
    "Pad Halo spread",
    "Pad Halo diffusion",
    "Pad Halo tilt",
    "Pad Halo stereo",
    "Pad Halo mix",
    "Pad Halo power",
    "Vintage drift",
    "Vintage tolerance",
    "Vintage warmth",
    "Vintage flutter",
    "Vintage age",
    "Vintage mix",
    "Vintage power",
    "Sympathy couple",
    "Sympathy harmonic",
    "Sympathy damp",
    "Sympathy feedback",
    "Sympathy width",
    "Sympathy mix",
    "Sympathy power",
    "Sustainer drive",
    "Sustainer harmonic",
    "Sustainer bloom",
    "Sustainer threshold",
    "Sustainer tone",
    "Sustainer mix",
    "Sustainer power",
    "A wave X",
    "A wave Y",
    "A key tracking",
    "B wave X",
    "B wave Y",
    "B key tracking",
    "C wave X",
    "C wave Y",
    "C key tracking",
    "A symmetry",
    "B symmetry",
    "C symmetry",
    "PM Noise to A",
    "PM Noise to B",
    "PM Noise to C",
    "PM A to Noise",
    "PM B to Noise",
    "PM C to Noise",
    "PM Noise to Noise",
    "FM Noise to A",
    "FM Noise to B",
    "FM Noise to C",
    "FM A to Noise",
    "FM B to Noise",
    "FM C to Noise",
    "FM Noise to Noise",
    "Ring Noise to A",
    "Ring Noise to B",
    "Ring Noise to C",
    "Ring A to Noise",
    "Ring B to Noise",
    "Ring C to Noise",
    "Ring Noise to Noise",
    "F1 response Y",
    "F2 response Y",
    "F3 response Y",
    "F2 cutoff spread",
    "F3 cutoff spread",
    "Rel damp",
    "B material",
    "B tune",
    "Coupling",
    "Pressure coupling",
    "Pre-FX EQ bass",
    "Pre-FX EQ frequency",
    "Pre-FX EQ gain",
    "Pre-FX EQ Q",
    "Pre-FX EQ treble",
    "Pre-FX EQ mix",
    "Pre-FX EQ power",
    "Post-FX EQ bass",
    "Post-FX EQ frequency",
    "Post-FX EQ gain",
    "Post-FX EQ Q",
    "Post-FX EQ treble",
    "Post-FX EQ mix",
    "Post-FX EQ power",
    "Delay Pre EQ bass",
    "Delay Pre EQ frequency",
    "Delay Pre EQ gain",
    "Delay Pre EQ Q",
    "Delay Pre EQ treble",
    "Delay Pre EQ mix",
    "Delay Pre EQ power",
    "Reverb Pre EQ bass",
    "Reverb Pre EQ frequency",
    "Reverb Pre EQ gain",
    "Reverb Pre EQ Q",
    "Reverb Pre EQ treble",
    "Reverb Pre EQ mix",
    "Reverb Pre EQ power",
    "Amp envelope link",
    "Linked attack",
    "Linked decay",
    "Linked sustain",
    "Linked release",
];

pub fn bipolar(i: usize) -> bool {
    if let Some((_, col)) = eq_parameter(i) {
        return matches!(col, 0 | 2 | 4);
    }
    matches!(i, 1 | 3 | 6 | 8 | 43 | 45 | 108)
}

pub fn pitch_value(semitones: f32) -> f32 {
    (0.5 + semitones / 48.).clamp(0., 1.)
}

pub fn pitch(n: f32) -> f32 {
    (n - 0.5) * 48.
}
pub fn cutoff(n: f32) -> f32 {
    24. * (9.55 * n).exp2()
}
pub fn seconds(n: f32) -> f32 {
    0.002 * (12. * n).exp2()
}
pub fn rate(n: f32) -> f32 {
    0.05 * (9. * n).exp2()
}
pub fn db(n: f32) -> f32 {
    48. * n - 42.
}
pub fn fade_ms(n: f32) -> f32 {
    4000. * n * n
}

pub fn fade_label(n: f32) -> String {
    let ms = fade_ms(n);
    if ms < 0.5 {
        "Lightspeed".into()
    } else {
        time_label(ms)
    }
}

pub fn time_label(ms: f32) -> String {
    if ms < 999.5 {
        format!("{ms:.0} ms")
    } else {
        format!("{:.2} s", ms * 0.001)
    }
}
pub fn readout(i: usize, n: f32) -> String {
    if let Some((_, index)) = engine_control(i) {
        return match index {
            2 => if n >= 0.5 { "Loop" } else { "Once" }.into(),
            5 => format!("{:.0} ms", 12. + 480. * n * n),
            6 => format!("{:.1}×", 1. + 10. * n),
            13 => format!("{:+.1} st", 48. * (n - 0.5)),
            14 => format!("{}", 1 + crate::studio::pick(n, 32)),
            21 => format!("{:+.0}%", 200. * n - 100.),
            23 => format!("{:+.2}×", 4. * (n - 0.5)),
            25 => format!("{}", 1 + crate::studio::pick(n, crate::studio::BINS)),
            _ => format!("{:.1}%", 100. * n),
        };
    }

    if let Some((_, col)) = eq_parameter(i) {
        return crate::effects::eq_readout(col, n);
    }

    match variation_key(i) {
        BODY_B_MATERIAL | BODY_B_TUNE => crate::studio::label(i, n),
        i if FILTER_MODE_Y.contains(&i) => format!("{:.0}%", n * 100.),
        i if FILTER_SPREAD.contains(&i) => format!("{:.0}%", n * 100.),
        FX_EXT..FX_END => crate::effects::readout(i, n),
        LINK_ADSR.. if i != LINK_ADSR + 2 => time_label(seconds(n) * 1000.),
        FX_END.. => format!("{:.0}%", n * 100.),
        IN_MAIN_GAIN | IN_AUX_GAIN if n <= 0.001 => "Mute".into(),
        IN_MAIN_GAIN | IN_AUX_GAIN => format!("{:+.1} dB", (n - 0.5) * 48.),
        IN_MAIN_WIDTH | IN_AUX_WIDTH => format!("{:.0}%", n * 200.),
        IN_GATE_THRESH => format!("{:+.1} dB", 60. * (n - 1.)),
        IN_THRU_LEVEL | BODY_EXT_EXCITE | AUDIO_EXT_MAIN | AUDIO_EXT_AUX => {
            format!("{:.0}%", 100. * n)
        }
        416 | 422 | 428 => format!("−{:.0} st", interval(n)),
        419 | 425 | 431 => format!("+{:.0} st", interval(n)),
        238 | 239 => format!(
            "±{:.1} ct",
            n * if variation_key(i) == 238 { 40. } else { 35. }
        ),
        248 => crate::studio::label(248, n),
        1 | 6 | 43 => format!("{:+.2} st", pitch(n)),
        3 | 8 | 45 if (n - 0.5).abs() < 0.005 => "C".into(),
        3 | 8 | 45 => format!(
            "{} {:.0}",
            if n < 0.5 { "L" } else { "R" },
            (200. * n - 100.).abs()
        ),
        CUTOFF | CUT2 | CUT3 if cutoff(n) >= 1000. => format!("{:.2} k", cutoff(n) / 1000.),
        CUTOFF | CUT2 | CUT3 => format!("{:.0} Hz", cutoff(n)),
        RES3 | TRACK3 | WET3 | SEND3..CHAIN_ORDER => format!("{:.0}%", 100. * n),
        MODE | MODE2 | MODE3 => {
            ["LP", "LP / BP", "BP", "BP / HP", "HP"][(n * 4.).round() as usize].into()
        }
        ATTACK | DECAY | RELEASE | 32 | 33 | 35 | 36 | 37 | 39 | 276 | 277 | 279 => time_label(seconds(n) * 1000.),
        278 => format!("{:.0}%", n * 100.),
        RATE_1 | RATE_2 | 40 | 41 => format!("{:.2} Hz", rate(n)),
        18 | 20 => ["Sine", "Tri", "Saw", "Pulse"][(n * 3.).round() as usize].into(),
        22 | 24 | 26 | 48 => format!("{:.1}% X", 100. * n),
        49 | 54 | 59 => format!("{}x", 1 + (n.clamp(0., 1.) * 15.).round() as usize),
        50 | 55 | 60 => format!("{:.1} ct", n * 50.),
        SERIES | PATHS => format!("{:.0}%", 100. * n),
        GLIDE if n == 0. => "Off".into(),
        GLIDE => time_label(glide_time(n) * 1000.),
        TONE.. => crate::studio::label(i, n),
        AUDIO.. if audio_hz(n) == 0. => "Off".into(),
        AUDIO.. => format!("{:.1} Hz", audio_hz(n)),
        SYNC_DEPTH.. => format!("{:.1}%", 100. * n),
        FX.. => crate::effects::readout(i, n),
        OUT if n <= 0. => "Mute".into(),
        OUT => format!("{:+.1} dB", db(n)),
        _ => format!("{:.0}%", 100. * n),
    }
}

#[derive(Serialize, Deserialize)]
struct Wire {
    knobs: Vec<f32>,
    depth: Vec<Vec<f32>>,
}

impl Serialize for Patch {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("Patch", 2)?;
        fn ordered<T>(r: &[T; N]) -> Vec<&T> {
            DESTINATIONS.iter().map(|&i| &r[i]).collect()
        }
        state.serialize_field("knobs", &ordered(&self.knobs))?;
        state.serialize_field("depth", &self.depth.iter().map(ordered).collect::<Vec<_>>())?;
        state.end()
    }
}
impl<'de> Deserialize<'de> for Patch {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let wire = Wire::deserialize(d)?;
        let mut p = Self::default();
        if wire.knobs.len() != DESTINATIONS.len()
            || wire.depth.len() != SOURCES.len()
            || wire.depth.iter().any(|r| r.len() != DESTINATIONS.len())
        {
            return Err(serde::de::Error::custom("Invalid Tableau patch dimensions"));
        }
        for (slot, i) in DESTINATIONS.into_iter().enumerate() {
            p.knobs[i] = wire.knobs[slot];
            for (row, src) in p.depth.iter_mut().zip(&wire.depth) {
                row[i] = src[slot];
            }
        }
        Ok(p)
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Patch {
    pub knobs: [f32; N],
    pub depth: [[f32; N]; SOURCES.len()],
}

impl Default for Patch {
    fn default() -> Self {
        let mut p = Self {
            knobs: [
                0.39,     // A position
                0.5,      // A pitch
                0.,
                0.33,     // A pan
                0.76,     // A level
                0.49,     // B position
                0.5,      // B pitch
                0.,
                0.67,     // B pan
                0.58,     // B level
                0.68,     // Cutoff
                0.21,     // Resonance
                0.,       // Filter type
                0.27,     // Attack
                0.61,     // Decay
                0.64,     // Sustain
                0.65,     // Release
                0.29,     // LFO 1 rate
                0.,       // LFO 1 shape
                0.52,     // LFO 2 rate
                0.33,     // LFO 2 shape
                0.08,     // A drive
                0.,       // A curve
                0.,       // B drive
                0.86,     // B curve
                0.12,     // Mix drive
                0.14,     // Mix curve
                0.,       // Filter drive
                0.53,     // Filter curve
                0.,       // Amp drive
                0.25,     // Amp curve
                0.75,     // Output (-6 dB)
                0.27,     // Env 2 attack
                0.61,     // Env 2 decay
                0.64,     // Env 2 sustain
                0.65,     // Env 2 release
                0.27,     // Env 3 attack
                0.61,     // Env 3 decay
                0.64,     // Env 3 sustain
                0.65,     // Env 3 release
                0.68,     // Hold rate
                0.43,     // Smooth rate
                0.42,     // C position
                0.5,      // C pitch
                0.,
                0.5,      // C pan
                0.,       // C level
                0.,       // C drive
                0.,       // C curve
                0.,       // A unison
                0.20,     // A detune
                0.67,     // A spread
                0.,       // A spectral
                0.,       // A phase warp
                0.,       // B unison
                0.20,     // B detune
                0.67,     // B spread
                0.,       // B spectral
                0.,       // B phase warp
                0.,       // C unison
                0.20,     // C detune
                0.67,     // C spread
                0.,       // C spectral
                0.,       // C phase warp
                0.,       // A start
                1.,       // A end
                0.,       // B start
                1.,       // B end
                0.,       // C start
                1.,       // C end
                0.55,     // F2 cutoff
                0.25,     // F2 resonance
                0.,       // F2 type
                0.,       // F1 tracking
                0.,       // F2 tracking
                0.,       // F1 model
                0.,       // F2 model
                1.,       // F1 mix
                1.,       // F2 mix
                0.,       // F2 drive
                0.,       // F2 curve
                0.,       // Chain link 1
                1.,       // A to F1
                0.,       // B to F1
                0.,       // C to F1
                1.,       // Aux to F1
                0.,       // A to F2
                1.,       // B to F2
                0.,       // C to F2
                0.,       // Aux to F2
                0.37,     // Chorus rate
                0.48,     // Chorus depth
                0.45,     // Chorus delay
                0.65,     // Chorus width
                0.12,     // Chorus feedback
                0.36,     // Chorus mix
                0.,       // Chorus power
                0.32,     // Phaser rate
                0.57,     // Phaser depth
                0.48,     // Phaser center
                0.6,      // Phaser width
                0.42,     // Phaser feedback
                0.5,      // Phaser mix
                0.,       // Phaser power
                0.3,      // Flanger rate
                0.75,     // Flanger depth
                0.35,     // Flanger delay
                0.5,      // Flanger width
                0.81,     // Flanger feedback
                0.46,     // Flanger mix
                0.,       // Flanger power
                0.68,     // Delay time
                0.42,     // Delay feedback
                0.8,      // Delay ping-pong
                0.35,     // Delay low cut
                0.74,     // Delay high cut
                0.28,     // Delay mix
                0.,       // Delay power
                0.57,     // Reverb size
                0.56,     // Reverb decay
                0.55,     // Reverb damping
                0.9,      // Reverb width
                0.14,     // Reverb pre-delay
                0.23,     // Reverb mix
                0.,       // Reverb power
                0.6,      // Comp threshold
                0.45,     // Comp ratio
                0.6,      // Comp attack
                0.46,     // Comp release
                0.16,     // Comp makeup
                1.,       // Comp mix
                0.,       // Comp power
                0.6,      // SC threshold
                0.55,     // SC ratio
                0.25,     // SC attack
                0.45,     // SC release
                0.15,     // SC HPF
                1.,       // SC mix
                0.,       // SC power
                0.,       // Glide
                0.5,  // Main input gain (0 dB)
                0.5,  // Main input width (100%)
                0.5,  // Aux input gain (0 dB)
                0.5,  // Aux input width (100%)
                0.5,  // Gate threshold (-30 dB)
                0.0,  // Body ext excite
                0.,       // A sync
                0.,       // B sync
                0.,       // C sync
                0.,       // A extra voices
                0.,       // B extra voices
                0.,       // C extra voices
                0.,       // LFO 1 audio rate
                0.,       // LFO 2 audio rate
                0.0,      // F1 core
                0.0,      // F1 blend
                0.0,      // F1 input
                0.0,      // F1 shape
                0.0,      // F1 return
                0.0,      // F1 damp
                0.0,      // F1 delay
                0.0,      // F2 core
                0.0,      // F2 blend
                0.0,      // F2 input
                0.0,      // F2 shape
                0.0,      // F2 return
                0.0,      // F2 damp
                0.0,      // F2 delay
                0.0,      // Chain link 2
                0.0,      // Stereo
                0.0,      // Crossfeed
                0.0,      // Loop drive
                0.0,      // Loop curve
                0.0,      // Loop HP
                0.5,      // Filter blend X
                0.0,      // A source
                0.0,      // B source
                0.0,      // C source
                0.0,      // A fold
                0.0,      // B fold
                0.0,      // C fold
                0.0,      // Main to Effects
                0.0,      // M1 op
                0.0,      // M1 X
                0.0,      // M1 Y
                0.0,      // M1 scale
                0.0,      // M1 slew
                0.0,      // M1 steps
                0.0,      // M1 stereo
                0.0,      // M2 op
                0.0,      // M2 X
                0.0,      // M2 Y
                0.0,      // M2 scale
                0.0,      // M2 slew
                0.0,      // M2 steps
                0.0,      // M2 stereo
                0.5,      // Pad X
                0.5,      // Pad Y
                0.0,
                0.0,      // Playback
                0.5,      // Speed
                0.0,      // Note offset
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,      // Jitter
                0.,       // A Cloud
                0.1,      // A grain position
                0.32,     // A grain size
                0.35,     // A density
                0.,       // A scatter
                0.,       // A grain detune
                0.45,     // A grain width
                0.,       // A reverse
                0.,       // A window
                0.,       // A freeze
                0.5,      // A grain pitch
                0.0,      // Noise
                0.0,      // Sub
                0.0,      // Sub wave
                0.0,      // Body mix
                0.0,      // Material
                0.0,      // Strike
                0.0,      // Bow
                0.5,      // Body decay
                0.35,     // Damping
                0.5,      // Freq damp
                0.5,      // Body tune
                0.5,      // Brightness
                0.0,      // Dispersion
                0.0,      // Feedback
                0.0,      // Pickup
                0.5,      // Modes
                0.0,      // Body attack
                0.0,      // Drift
                0.0,      // Slop
                0.0,      // Card tune
                0.0,      // Env spread
                0.0,      // Filter var
                0.0,      // Free run
                0.0,      // A warmth
                0.0,      // B warmth
                0.0,      // Pan var
                0.0,      // Level var
                0.35,     // Drift rate
                0.,       // A playback
                0.,       // B playback
                0.,       // C playback
                1.,       // A partials
                0.5,      // A stretch
                0.,       // A odd bias
                0.5,      // A roll off
                0.,       // A phase
                0.,       // A fade
                0.,       // A inharmonic
                0.5,      // A scan tilt
                0.,       // A scan position
                0.75,     // A scan rate
                0.,       // A blur
                1.,       // A harmonics
                0.,       // A transient
                0.5,      // A formants
                0.0,
                0.0,      // Split key
                0.0,      // Key fade
                0.0,      // Split vel
                0.0,      // Vel fade
                0.5,      // Octave
                0.0,
                0.0,      // B send
                0.0,      // A send
                0.35,     // Echo time
                0.27,     // Env 4 attack
                0.61,     // Env 4 decay
                0.64,     // Env 4 sustain
                0.65,     // Env 4 release
                0.0,      // Knot 1
                0.125,    // Knot 2
                0.25,     // Knot 3
                0.375,    // Knot 4
                0.5,      // Knot 5
                0.625,    // Knot 6
                0.75,     // Knot 7
                0.875,    // Knot 8
                1.0,      // Knot 9
                0.0,      // Pre gain
                0.5,      // Bias
                0.0,      // Asymmetry
                0.0,      // Crush
                0.0,      // Shape mix
                0.,       // PM A to A
                0.,       // PM B to A
                0.,       // PM C to A
                0.,       // PM A to B
                0.,       // PM B to B
                0.,       // PM C to B
                0.,       // PM A to C
                0.,       // PM B to C
                0.,       // PM C to C
                0.,       // FM A to A
                0.,       // FM B to A
                0.,       // FM C to A
                0.,       // FM A to B
                0.,       // FM B to B
                0.,       // FM C to B
                0.,       // FM A to C
                0.,       // FM B to C
                0.,       // FM C to C
                0.,       // Ring A to A
                0.,       // Ring B to A
                0.,       // Ring C to A
                0.,       // Ring A to B
                0.,       // Ring B to B
                0.,       // Ring C to B
                0.,       // Ring A to C
                0.,       // Ring B to C
                0.,       // Ring C to C
                1.,       // Matrix mix
                0.,       // A curve Y
                0.,       // B curve Y
                0.,       // C curve Y
                0.,       // Mix curve Y
                0.,       // F1 curve Y
                0.,       // F2 curve Y
                0.,       // Amp curve Y
                crate::studio::core_value(crate::studio::CORE_TRANSISTOR), // F1 top right
                crate::studio::core_value(crate::studio::CORE_FORMANT), // F1 lower left
                crate::studio::core_value(crate::studio::CORE_COMB_MINUS), // F1 lower right
                0.,       // F1 core X
                0.,       // F1 core Y
                crate::studio::core_value(crate::studio::CORE_TRANSISTOR), // F2 top right
                crate::studio::core_value(crate::studio::CORE_FORMANT), // F2 lower left
                crate::studio::core_value(crate::studio::CORE_COMB_MINUS), // F2 lower right
                0.,       // F2 core X
                0.,       // F2 core Y
                0.55,     // F3 cutoff
                0.25,     // F3 resonance
                0.,       // F3 type
                0.,       // F3 tracking
                0.,       // F3 model (retired)
                1.,       // F3 mix
                0.,       // F3 drive (retired)
                0.,       // F3 curve X (retired)
                0.,       // F3 curve Y (retired)
                0.,       // F3 core
                0.,       // F3 blend (retired)
                0.,       // F3 drive
                0.,       // F3 shape
                0.,       // F3 return
                0.,       // F3 damp
                0.,       // F3 delay
                crate::studio::core_value(crate::studio::CORE_TRANSISTOR), // F3 top right
                crate::studio::core_value(crate::studio::CORE_FORMANT), // F3 lower left
                crate::studio::core_value(crate::studio::CORE_COMB_MINUS), // F3 lower right
                0.,       // F3 core X
                0.,       // F3 core Y
                0.,       // Osc A to F3
                0.,       // Osc B to F3
                1.,       // Osc C to F3
                0.,       // Aux to F3
                0.,       // Filter order
                1. / 3.,  // Filter blend Y
                0.,       // B Cloud
                0.1,      // B grain position
                0.32,     // B grain size
                0.35,     // B density
                0.,       // B scatter
                0.,       // B grain detune
                0.45,     // B grain width
                0.,       // B reverse
                0.,       // B window
                0.,       // B freeze
                0.5,      // B grain pitch
                1.,       // B partials
                0.5,      // B stretch
                0.,       // B odd bias
                0.5,      // B roll off
                0.,       // B phase
                0.,       // B fade
                0.,       // B inharmonic
                0.5,      // B scan tilt
                0.,       // B scan position
                0.75,     // B scan rate
                0.,       // B blur
                1.,       // B harmonics
                0.,       // B transient
                0.5,      // B formants
                0.,       // C Cloud
                0.1,      // C grain position
                0.32,     // C grain size
                0.35,     // C density
                0.,       // C scatter
                0.,       // C grain detune
                0.45,     // C grain width
                0.,       // C reverse
                0.,       // C window
                0.,       // C freeze
                0.5,      // C grain pitch
                1.,       // C partials
                0.5,      // C stretch
                0.,       // C odd bias
                0.5,      // C roll off
                0.,       // C phase
                0.,       // C fade
                0.,       // C inharmonic
                0.5,      // C scan tilt
                0.,       // C scan position
                0.75,     // C scan rate
                0.,       // C blur
                1.,       // C harmonics
                0.,       // C transient
                0.5,      // C formants
                0.5,      // A sub shift
                0.,       // A upper
                0.,       // A upper wave
                0.5,      // A upper shift
                0.,       // B sub
                0.,       // B sub wave
                0.5,      // B sub shift
                0.,       // B upper
                0.,       // B upper wave
                0.5,      // B upper shift
                0.,       // C sub
                0.,       // C sub wave
                0.5,      // C sub shift
                0.,       // C upper
                0.,       // C upper wave
                0.5,      // C upper shift
                0.,       // B drift
                0.,       // B scatter
                0.,       // B card tune
                0.,       // B free phase
                0.,       // B pan spread
                0.,       // B level spread
                0.35,     // B drift rate
                0.,       // C drift
                0.,       // C scatter
                0.,       // C card tune
                0.,       // C free phase
                0.,       // C pan spread
                0.,       // C level spread
                0.35,     // C drift rate
                0.5,
                0.5,
                0.5, // Poly / unison
                0.0,  // Ext Main FM
                0.0,  // Ext Aux FM
                0.5,  // Vocoder formant
                0.25, // Vocoder attack
                0.4,  // Vocoder release
                0.25, // Vocoder sibilance
                0.0,  // Vocoder freeze
                1.0,  // Vocoder mix
                0.0,  // Vocoder power
                0.5,  // Spectral amount
                0.5,  // Spectral tilt
                0.25, // Spectral attack
                0.45, // Spectral release
                0.25, // Spectral smooth
                1.0,  // Spectral mix
                0.0,  // Spectral power
                0.2,  // Waveshaper gain
                0.5,  // Bias
                0.,   // Asymmetry
                0.,   // Crush
                0.5,  // Output (unity)
                1.,   // Mix
                0.,   // Power
                0.42, 0.35, 0.5, 0.5, 0.75, 0.5, 0., // Stereoizer
                0.45, 0.55, 0.65, 0.5, 0.8, 0.45, 0., // Pad Halo
                0.45, 0.45, 0.4, 0.25, 0.35, 0.5, 0., // Vintage
                0.55, 0.5, 0.35, 0.45, 0.8, 0.42, 0., // Sympathy
                0.5, 0.45, 0.55, 0.35, 0.65, 0.45, 0., // Sustainer
                0., 0., 1., // A wave X/Y and keyboard tracking
                0., 0., 1., // B
                0., 0., 1., // C
                0.5, 0.5, 0.5, // A, B and C symmetry
                0., 0., 0., 0., 0., 0., 0., // Noise PM
                0., 0., 0., 0., 0., 0., 0., // Noise FM
                0., 0., 0., 0., 0., 0., 0., // Noise Ring
                0., 0., 0., // Filter response Y (F1, F2, F3)
                0., 0., // Filter cutoff spread (F2, F3)
                0., // Body release damp
                0., // Body B material (Wood)
                0.5, // Body B tune (0 st)
                0., // Body coupling
                0., // Body pressure-to-coupling
                0.5, 0.5, 0.5, 0.35, 0.5, 1., 0., // Pre-FX EQ
                0.5, 0.5, 0.5, 0.35, 0.5, 1., 0., // Post-FX EQ
                0.5, 0.5, 0.5, 0.35, 0.5, 1., 0., // Delay Pre EQ
                0.5, 0.5, 0.5, 0.35, 0.5, 1., 0., // Reverb Pre EQ
                0., 0.27, 0.61, 0.64, 0.65, // Link and shared ADSR
            ],
            depth: [[0.; N]; SOURCES.len()],
        };
        p.depth[0][POS_A] = 0.16;
        p.depth[0][POS_B] = -0.11;
        p.depth[2][CUTOFF] = 0.17;
        p.depth[4][CUTOFF] = 0.14;
        p
    }
}

impl Patch {
    pub fn use_orbit(&mut self, live: &Patch) {
        for key in ORBIT_CONTROLS {
            self.knobs[key] = live.knobs[key];
            for (row, source) in self.depth.iter_mut().zip(&live.depth) {
                row[key] = source[key];
            }
        }
    }

    pub fn scene_changes(&self, other: &Self) -> usize {
        let knobs = self
            .knobs
            .iter()
            .zip(&other.knobs)
            .enumerate()
            .filter(|(k, (a, b))| !ORBIT_CONTROLS.contains(k) && (*a - *b).abs() > 1e-5)
            .count();
        let depths: usize = self
            .depth
            .iter()
            .zip(&other.depth)
            .map(|(row, base)| {
                row.iter()
                    .zip(base)
                    .enumerate()
                    .filter(|(k, (a, b))| !ORBIT_CONTROLS.contains(k) && (*a - *b).abs() > 1e-5)
                    .count()
            })
            .sum();
        knobs + depths
    }

    #[cfg(test)]
    pub fn changes<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = ()> + 'a {
        self.knobs
            .iter()
            .chain(self.depth.iter().flatten())
            .zip(other.knobs.iter().chain(other.depth.iter().flatten()))
            .filter(|(a, b)| (*a - *b).abs() > 1e-5)
            .map(|_| ())
    }

    pub fn lerp_in_place(&mut self, end: &Self, t: f32) {
        for (v, x) in self.knobs.iter_mut().zip(&end.knobs) {
            *v += t * (*x - *v);
        }
        for (row, dest) in self.depth.iter_mut().zip(&end.depth) {
            for (v, x) in row.iter_mut().zip(dest) {
                *v += t * (*x - *v);
            }
        }
    }

    #[cfg(test)]
    pub fn lerp(&self, end: &Self, t: f32) -> Self {
        let mut mix = *self;
        mix.lerp_in_place(end, t);
        mix
    }

    #[cfg(test)]
    pub fn modulate(&self, sources: [f32; SOURCES.len()]) -> [f32; N] {
        crate::modulation::Design::default().modulate(self, (&sources).into())
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub name: String,
    /// An unassigned scene follows its sound until a biosphere is chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biosphere: Option<crate::biosphere::Biosphere>,
    pub sound: Patch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bank {
    pub slots: [Option<Box<Scene>>; SLOTS.len()],
}

impl Bank {
    pub fn empty() -> Self {
        Self {
            slots: array::from_fn(|_| None),
        }
    }

    pub fn save(&mut self, slot: usize, patch: &Patch) {
        if let Some(scene) = &mut self.slots[slot] {
            scene.sound = *patch;
        } else {
            self.slots[slot] = Some(Box::new(Scene {
                name: format!("Scene {}", SLOTS[slot]),
                biosphere: None,
                sound: *patch,
            }));
        }
    }

    pub fn scene(&self, slot: usize) -> Option<&Patch> {
        self.slots.get(slot)?.as_deref().map(|s| &s.sound)
    }

    pub fn resolve_into(
        &self,
        live: &Patch,
        cue: usize,
        mut weights: crate::morph::Weights,
        out: &mut Patch,
    ) {
        *out = *cue
            .checked_sub(FIRST)
            .and_then(|i| self.scene(i))
            .unwrap_or(live);
        for (w, slot) in weights.iter_mut().zip(&self.slots) {
            *w = if slot.is_some() { w.clamp(0., 1.) } else { 0. };
        }
        blend_steps(weights, |i, ratio| {
            let scene = self.scene(i).unwrap();
            if let Some(t) = ratio {
                out.lerp_in_place(scene, t);
            } else {
                *out = *scene;
            }
        });
        // The same performance controls drive every scene, including at an endpoint.
        out.use_orbit(live);
    }

    pub fn resolve(&self, live: &Patch, cue: usize, weights: crate::morph::Weights) -> Patch {
        let mut mix = *live;
        self.resolve_into(live, cue, weights, &mut mix);
        mix
    }
}

#[cfg(test)]
impl Patch {
    pub fn blend(&self, weights: [f32; SLOTS.len()], destination: impl Fn(usize) -> Self) -> Self {
        let mut mix = *self;
        blend_steps(weights, |i, ratio| {
            let target = destination(i);
            mix = if let Some(t) = ratio {
                mix.lerp(&target, t)
            } else {
                target
            };
        });
        for v in &mut mix.knobs {
            *v = v.clamp(0., 1.);
        }
        for row in &mut mix.depth {
            for v in row {
                *v = v.clamp(-1., 1.);
            }
        }
        mix
    }
}

impl Default for Bank {
    fn default() -> Self {
        Self::factory(
            &Patch::default(),
            ["Keys", "Air", "Tine", "Ripple", "Strike"],
        )
    }
}

impl Bank {
    pub fn factory(live: &Patch, names: [&str; SLOTS.len()]) -> Self {
        let mut bank = Self::empty();
        bank.save(0, live);
        bank.slots[0].as_mut().unwrap().name = names[0].into();
        let mut scene = |i: usize, changes: &[(usize, f32)], routes: &[(usize, usize, f32)]| {
            let mut sound = *live;
            for &(key, n) in changes {
                if (ATTACK..=RELEASE).contains(&key) {
                    // Keep each source's timing offset when a scene changes
                    // the overall contour. A silent sustain stays silent.
                    for start in ADSR.into_iter().skip(1) {
                        let stage = start + key - ATTACK;
                        let old = live.knobs[stage];
                        sound.knobs[stage] = if key == SUSTAIN && live.knobs[key] > 0. {
                            (n * old / live.knobs[key]).min(1.)
                        } else {
                            (old + (n - live.knobs[key])).clamp(0., 1.)
                        };
                    }
                }
                sound.knobs[key] = n;
            }
            for &(s, key, n) in routes {
                sound.depth[s][key] = n;
            }
            bank.slots[i] = Some(Box::new(Scene {
                name: names[i].into(),
                biosphere: None,
                sound,
            }));
        };
        scene(
            1,
            &[
                (POS_A, 0.25),
                (POS_B, 0.7),
                (6, 0.75),
                (3, 0.18),
                (8, 0.82),
                (ATTACK, 0.67),
                (RELEASE, 0.84),
                (CUTOFF, 0.61),
                (RATE_1, 0.2),
            ],
            &[(0, POS_B, 0.23), (1, 3, 0.13), (1, 8, -0.13)],
        );
        scene(
            2,
            &[
                (POS_A, 0.77),
                (POS_B, 0.81),
                (6, 0.25),
                (CUTOFF, 0.43),
                (RES, 0.48),
                (ATTACK, 0.38),
                (DECAY, 0.5),
                (SUSTAIN, 0.36),
                (RELEASE, 0.47),
                (MIX, 0.42),
                (FILTER_TONES[0] + 2, 0.24),
            ],
            &[(2, CUTOFF, 0.48), (3, MIX, 0.26)],
        );
        scene(
            3,
            &[
                (POS_A, 0.61),
                (POS_B, 0.26),
                (CUTOFF, 0.6),
                (RES, 0.53),
                (RATE_2, 0.59),
                (20, 0.81),
                (DRIVE_B, 0.37),
            ],
            &[(1, CUTOFF, 0.2), (0, DRIVE_B, 0.29), (1, OUT, 0.12)],
        );
        scene(
            4,
            &[
                (POS_A, 0.17),
                (POS_B, 0.19),
                (6, 0.25),
                (CUTOFF, 0.46),
                (ATTACK, 0.07),
                (DECAY, 0.56),
                (SUSTAIN, 0.17),
                (RELEASE, 0.48),
                (DRIVE_A, 0.34),
                (DRIVE_A + 1, 0.94),
                (FILTER_TONES[0] + 2, 0.42),
            ],
            &[(2, CUTOFF, 0.37), (2, DRIVE_A, 0.22), (0, POS_A, 0.04)],
        );
        bank
    }
}

/// Apply the same normalization and endpoint semantics to full patches and
/// compact per-voice mixes. None replaces the entire current value.
pub fn blend_steps(weights: [f32; SLOTS.len()], mut visit: impl FnMut(usize, Option<f32>)) {
    let mut sum = (1. - weights.iter().sum::<f32>()).max(0.);
    for (i, &w) in weights.iter().enumerate() {
        if w > 0. {
            sum += w;
            visit(i, (w != sum).then_some(w / sum));
        }
    }
}

pub fn is_lfo(s: usize) -> bool {
    matches!(s, 0 | 1 | 15 | 16)
}

pub fn bipolar_source(s: usize) -> bool {
    is_lfo(s) || matches!(s, PITCH_WHEEL | GLIDE_VELOCITY | ORBIT_DIR_X | ORBIT_DIR_Y)
}
