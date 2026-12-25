//! DSP indices stay local to the renderer. DESTINATIONS defines the grouped host, preset and editor order.
use serde::{Deserialize, Serialize};
use std::array;

pub const FX: usize = 90;
pub const UNITS: usize = 10;
pub const STRIDE: usize = 7;
pub const GLIDE: usize = FX + 7 * STRIDE;
pub const CROSS: usize = GLIDE + 1;
pub const AUDIO: usize = CROSS + 12;
pub const TONE: usize = 154;
pub const PATHS: usize = 168;
pub const MATH: usize = 182;
pub const ORBIT: usize = 196;
pub const GRAIN: usize = 210;
pub const BODY: usize = 224;
pub const DRIFT: usize = 238;
pub const ADD: usize = 252;
// Keep the retired host indices in DESTINATIONS for existing automation.
pub const fn retired(i: usize) -> bool {
    matches!(i, 207 | 208 | 266..=279)
}
pub const SHAPE: usize = 280;
pub const NETWORK: usize = 294;
pub const MATRIX_MIX: usize = NETWORK + 27;
pub const CURVE_Y: usize = MATRIX_MIX + 1;
pub const CORE_PAD: usize = CURVE_Y + 7;
pub const CUT3: usize = CORE_PAD + 10;
pub const RES3: usize = CUT3 + 1;
pub const MODE3: usize = CUT3 + 2;
pub const TRACK3: usize = CUT3 + 3;
pub const MODEL3: usize = CUT3 + 4;
pub const WET3: usize = CUT3 + 5;
pub const DRIVE3: usize = CUT3 + 6;
pub const CURVE3: usize = CUT3 + 7;
pub const CURVE3_Y: usize = CUT3 + 8;
pub const TONE3: usize = CUT3 + 9;
pub const PAD3: usize = TONE3 + 7;
pub const SEND3: usize = PAD3 + 5;
pub const BLEND_X: usize = PATHS + 6;
pub const CHAIN_ORDER: usize = SEND3 + 4;
pub const BLEND_Y: usize = CHAIN_ORDER + 1;
const EXT: usize = BLEND_Y + 1;
// Append destinations so older host automation keeps its channel numbers.
pub const ORIGINAL_N: usize = EXT + 2 * 25;
pub const INPUT_BASE: usize = ORIGINAL_N + 33;
pub const IN_MAIN_GAIN: usize = INPUT_BASE;
pub const IN_MAIN_WIDTH: usize = INPUT_BASE + 1;
pub const IN_AUX_GAIN: usize = INPUT_BASE + 2;
pub const IN_AUX_WIDTH: usize = INPUT_BASE + 3;
pub const IN_THRU_LEVEL: usize = INPUT_BASE + 4;
pub const IN_GATE_THRESH: usize = INPUT_BASE + 5;
pub const BODY_EXT_EXCITE: usize = INPUT_BASE + 6;
pub const AUDIO_EXT_MAIN: usize = INPUT_BASE + 7;
pub const AUDIO_EXT_AUX: usize = INPUT_BASE + 8;
pub const FX_EXT: usize = INPUT_BASE + 9;
pub const N: usize = FX_EXT + 3 * STRIDE;
pub const DRIFT_MIX: usize = 446;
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
    if (432..DRIFT_MIX).contains(&i) {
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
pub const FILTER_MODELS: [usize; FILTERS] = [MODEL, MODEL + 1, MODEL3];
pub const FILTER_TRACKS: [usize; FILTERS] = [TRACK, TRACK + 1, TRACK3];
pub const FILTER_MIX: [usize; FILTERS] = [WET, WET + 1, WET3];
pub const FILTER_SENDS: [usize; FILTERS] = [SEND, SEND + 4, SEND3];
const FILTER_PADS: [usize; FILTERS] = [CORE_PAD, CORE_PAD + 5, PAD3];
pub const fn curve_y(drive: usize) -> usize {
    if drive == DRIVE3 {
        return CURVE3_Y;
    }
    CURVE_Y
        + match drive {
            DRIVE_A => 0,
            DRIVE_B => 1,
            DRIVE_C => 2,
            MIX => 3,
            FILTER => 4,
            DRIVE2 => 5,
            AMP => 6,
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
pub const fn cross(osc: usize) -> usize {
    CROSS + 4 * osc
}
pub fn audio_hz(n: f32) -> f32 {
    if n <= 0.0001 {
        0.
    } else {
        20. * (8. * n).exp2()
    }
}
pub fn voice_count(osc: usize, k: &[f32; N]) -> usize {
    lanes(k[stack(osc)]) + (k[cross(osc) + 3] * 12.).round() as usize
}
pub const PRESSURE: usize = 13;
pub const SLIDE: usize = 14;
pub const KEY_SOURCE: usize = 21;
pub const STRIKE_SOURCE: usize = 22;
pub const GESTURE_1: usize = 23;
pub const GESTURE_2: usize = 24;
pub const MAIN_MOD: usize = 25;
pub const AUX_MOD: usize = 26;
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
pub const SOURCES: [&str; 27] = [
    "LFO 1",
    "LFO 2",
    "Amp env",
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
    "Env 4",
    "Env 5",
    "Env 6",
    "Env 7",
    "Key",
    "Strike",
    "Gesture 1",
    "Gesture 2",
    "Main mod",
    "Aux mod",
];
pub const ENV2: usize = 32;
pub const RANDOM: usize = 40;
pub const OSC_NAMES: [&str; 3] = ["A", "B", "C"];
pub const SLOTS: [&str; 4] = ["1", "2", "3", "4"];
// Serialized routing and host parameter arrays retain their original stride.
pub const STORED_SLOTS: usize = 6;
pub const LIVE: usize = 0;
pub const BASE: usize = 1;
pub const FIRST: usize = 2;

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
pub const FILTER: usize = 27;
pub const AMP: usize = 29;
pub const OUT: usize = 31;
pub const POS_C: usize = 42;
pub const DRIVE_C: usize = 47;
pub const STACK: usize = 49;
pub const TRIM: usize = 64;
pub const CUT2: usize = 70;
pub const RES2: usize = 71;
pub const MODE2: usize = 72;
pub const TRACK: usize = 73;
pub const MODEL: usize = 75;
pub const WET: usize = 77;
pub const DRIVE2: usize = 79;
pub const SERIES: usize = 81;
pub const SEND: usize = 82;
pub const FILTER_KEYS: [usize; FILTERS] = [CUTOFF, CUT2, CUT3];
pub const FILTER_DRIVES: [usize; FILTERS] = [FILTER, DRIVE2, DRIVE3];
pub const MODEL_NAMES: [&str; 4] = ["SVF 12", "Cascade 24", "Notch", "Bell"];
pub const POSITIONS: [usize; 3] = [POS_A, POS_B, POS_C];
pub const DRIVES: [usize; 3] = [DRIVE_A, DRIVE_B, DRIVE_C];
pub const fn stack(osc: usize) -> usize {
    STACK + osc * 5
}
pub fn lanes(value: f32) -> usize {
    1 + (value.clamp(0., 1.) * 3.).round() as usize
}

pub const GROUPS: [(usize, &str); 42] = [
    (0, "Osc A"),
    (19, "A · Sample / grains"),
    (33, "A · Additive / scan"),
    (47, "Osc B"),
    (66, "B · Sample / grains"),
    (80, "B · Additive / scan"),
    (94, "Osc C"),
    (113, "C · Sample / grains"),
    (127, "C · Additive / scan"),
    (141, "Aux · Mix"),
    (147, "Filter 1"),
    (160, "F1 · Cores"),
    (172, "Filter 2"),
    (185, "F2 · Cores"),
    (197, "Filter 3"),
    (210, "F3 · Cores"),
    (222, "Filter routing"),
    (234, "Amp · Output"),
    (244, "LFOs · Envelopes"),
    (258, "Macros"),
    (272, "Scene Orbit"),
    (284, "Body"),
    (298, "A drift · Shared"),
    (309, "Transfer curve"),
    (323, "Cross modulation"),
    (351, "Chorus"),
    (358, "Phaser"),
    (365, "Flanger"),
    (372, "Delay"),
    (379, "Reverb"),
    (386, "EQ"),
    (393, "Compressor"),
    (400, "A · Intervals"),
    (404, "B · Intervals"),
    (410, "C · Intervals"),
    (416, "B · Drift"),
    (423, "C · Drift"),
    (430, "Drift balance"),
    (433, "Audio input"),
    (442, "Sidechain comp"),
    (449, "Vocoder"),
    (456, "Spectral"),
];
pub const DESTINATIONS: [usize; N] = [
    // Osc A
    0, 1, 2, 3, 4, 49, 50, 51, 52, 53, 21, 22, 322, 178, 175, 140, 141, 142, 143,
    // A · Sample / grains
    64, 65, 249, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220,
    // A · Additive / scan
    252, 253, 254, 255, 256, 257, 258, 259, 260, 261, 262, 263, 264, 265, // Osc B
    5, 6, 7, 8, 9, 54, 55, 56, 57, 58, 23, 24, 323, 179, 176, 144, 145, 146, 147,
    // B · Sample / grains
    66, 67, 250, 366, 367, 368, 369, 370, 371, 372, 373, 374, 375, 376,
    // B · Additive / scan
    377, 378, 379, 380, 381, 382, 383, 384, 385, 386, 387, 388, 389, 390, // Osc C
    42, 43, 44, 45, 46, 59, 60, 61, 62, 63, 47, 48, 324, 180, 177, 148, 149, 150, 151,
    // C · Sample / grains
    68, 69, 251, 391, 392, 393, 394, 395, 396, 397, 398, 399, 400, 401,
    // C · Additive / scan
    402, 403, 404, 405, 406, 407, 408, 409, 410, 411, 412, 413, 414, 415, // Aux · Mix
    221, 222, 223, 25, 26, 325, // Filter 1
    10, 11, 12, 73, 75, 77, 27, 28, 326, 82, 83, 84, 85, // F1 · Cores
    154, 155, 156, 157, 158, 159, 160, 329, 330, 331, 332, 333, // Filter 2
    70, 71, 72, 74, 76, 78, 79, 80, 327, 86, 87, 88, 89, // F2 · Cores
    161, 162, 163, 164, 165, 166, 167, 334, 335, 336, 337, 338, // Filter 3
    339, 340, 341, 342, 343, 344, 345, 346, 347, 360, 361, 362, 363, // F3 · Cores
    348, 349, 350, 351, 352, 353, 354, 355, 356, 357, 358, 359, // Filter routing
    364, 81, 168, 169, 170, 171, 172, 173, 174, 365, 152, 153, // Amp · Output
    13, 14, 15, 16, 29, 30, 328, 31, 139, 181, // LFOs · Envelopes
    17, 18, 19, 20, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, // Macros
    182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, // Scene Orbit
    196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, // Body
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, // Drift
    238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, // Retired
    266, 267, 268, 269, 270, 271, 272, 273, 274, 275, 276, 277, 278, 279,
    // Transfer curve
    280, 281, 282, 283, 284, 285, 286, 287, 288, 289, 290, 291, 292, 293,
    // Cross modulation
    294, 295, 296, 297, 298, 299, 300, 301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312,
    313, 314, 315, 316, 317, 318, 319, 320, 321, // Chorus
    90, 91, 92, 93, 94, 95, 96, // Phaser
    97, 98, 99, 100, 101, 102, 103, // Flanger
    104, 105, 106, 107, 108, 109, 110, // Delay
    111, 112, 113, 114, 115, 116, 117, // Reverb
    118, 119, 120, 121, 122, 123, 124, // EQ
    125, 126, 127, 128, 129, 130, 131, // Compressor
    132, 133, 134, 135, 136, 137, 138, // Oscillator intervals and drift
    416, 417, 418, 419, 420, 421, 422, 423, 424, 425, 426, 427, 428, 429, 430, 431, 432, 433, 434,
    435, 436, 437, 438, 439, 440, 441, 442, 443, 444, 445, 446, 447, 448,
    // Audio input
    449, 450, 451, 452, 453, 454, 455, 456, 457,
    // Sidechain comp
    458, 459, 460, 461, 462, 463, 464,
    // Vocoder
    465, 466, 467, 468, 469, 470, 471,
    // Spectral
    472, 473, 474, 475, 476, 477, 478,
];
pub const CHANNEL: [usize; N] = {
    let mut slots = [0; N];
    let mut i = 0;
    while i < N {
        slots[DESTINATIONS[i]] = i;
        i += 1;
    }
    slots
};
pub const NAMES: [&str; N] = [
    "A position",
    "A pitch",
    "A fine",
    "A pan",
    "A level",
    "B position",
    "B pitch",
    "B fine",
    "B pan",
    "B level",
    "Cutoff",
    "Resonance",
    "Filter type",
    "Attack",
    "Decay",
    "Sustain",
    "Release",
    "LFO 1 rate",
    "LFO 1 shape",
    "LFO 2 rate",
    "LFO 2 shape",
    "A drive",
    "A curve",
    "B drive",
    "B curve",
    "Mix drive",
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
    "C fine",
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
    "Aux to F1",
    "A to F2",
    "B to F2",
    "C to F2",
    "Aux to F2",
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
    "EQ bass",
    "EQ frequency",
    "EQ gain",
    "EQ Q",
    "EQ treble",
    "EQ mix",
    "EQ power",
    "Comp threshold",
    "Comp ratio",
    "Comp attack",
    "Comp release",
    "Comp makeup",
    "Comp mix",
    "Comp power",
    "Glide",
    "A FM from B",
    "A ring from B",
    "A sync to B",
    "A extra voices",
    "B FM from C",
    "B ring from C",
    "B sync to C",
    "B extra voices",
    "C FM from A",
    "C ring from A",
    "C sync to A",
    "C extra voices",
    "LFO 1 audio rate",
    "LFO 2 audio rate",
    "F1 core",
    "F1 blend",
    "F1 input",
    "F1 shape",
    "F1 return",
    "F1 damp",
    "F1 delay",
    "F2 core",
    "F2 blend",
    "F2 input",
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
    "A source",
    "B source",
    "C source",
    "A fold",
    "B fold",
    "C fold",
    "Post fold",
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
    "Influence",
    "Playback",
    "Speed",
    "Note offset",
    "Pad mix",
    "Radius 1",
    "Radius 2",
    "Radius 3",
    "Radius 4",
    "Reserved 207",
    "Reserved 208",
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
    "Noise",
    "A sub",
    "A sub wave",
    "Body mix",
    "Material",
    "Strike",
    "Bow",
    "Body decay",
    "Damping",
    "Tension",
    "Body tune",
    "Brightness",
    "Dispersion",
    "Metal",
    "Pickup",
    "Modes",
    "Body attack",
    "A drift",
    "A note scatter",
    "A card tune",
    "Env spread",
    "Filter var",
    "A free phase",
    "Age",
    "Warmth",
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
    "Reserved 266",
    "Reserved 267",
    "Reserved 268",
    "Reserved 269",
    "Reserved 270",
    "Reserved 271",
    "Reserved 272",
    "Reserved 273",
    "Reserved 274",
    "Reserved 275",
    "Reserved 276",
    "Reserved 277",
    "Reserved 278",
    "Reserved 279",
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
    "F3 blend",
    "F3 input",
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
    "Aux to F3",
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
    "Main input gain",
    "Main input width",
    "Aux input gain",
    "Aux input width",
    "Thru level",
    "Gate threshold",
    "Body ext excite",
    "Ext Main FM",
    "Ext Aux FM",
    "SC threshold",
    "SC ratio",
    "SC attack",
    "SC release",
    "SC HPF",
    "SC mix",
    "SC power",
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
];

pub fn bipolar(i: usize) -> bool {
    matches!(i, 1..=3 | 6..=8 | 43..=45 |108|125|127|129)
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

    match variation_key(i) {
        FX_EXT.. => crate::effects::readout(i, n),
        IN_MAIN_GAIN | IN_AUX_GAIN if n <= 0.001 => "Mute".into(),
        IN_MAIN_GAIN | IN_AUX_GAIN => format!("{:+.1} dB", (n - 0.5) * 48.),
        IN_MAIN_WIDTH | IN_AUX_WIDTH => format!("{:.0}%", n * 200.),
        IN_GATE_THRESH => format!("{:+.1} dB", 60. * (n - 1.)),
        IN_THRU_LEVEL | BODY_EXT_EXCITE | AUDIO_EXT_MAIN | AUDIO_EXT_AUX => {
            format!("{:.0}%", 100. * n)
        }
        DRIFT_MIX.. => format!("{:.0} / {:.0}", 100. * (1. - n), 100. * n),
        416 | 422 | 428 => format!("−{:.0} st", interval(n)),
        419 | 425 | 431 => format!("+{:.0} st", interval(n)),
        238 | 239 => format!(
            "±{:.1} ct",
            n * if variation_key(i) == 238 { 40. } else { 35. }
        ),
        248 => crate::studio::label(248, n),
        1 | 6 | 43 => format!("{:+.1} st", pitch(n)),
        2 | 7 | 44 => format!("{:+.0} ct", 100. * (n - 0.5)),
        3 | 8 | 45 if (n - 0.5).abs() < 0.005 => "C".into(),
        3 | 8 | 45 => format!(
            "{} {:.0}",
            if n < 0.5 { "L" } else { "R" },
            (200. * n - 100.).abs()
        ),
        CUTOFF | CUT2 | CUT3 if cutoff(n) >= 1000. => format!("{:.2} k", cutoff(n) / 1000.),
        CUTOFF | CUT2 | CUT3 => format!("{:.0} Hz", cutoff(n)),
        MODE | MODE2 | MODE3 => {
            ["LP", "LP / BP", "BP", "BP / HP", "HP"][(n * 4.).round() as usize].into()
        }
        ATTACK | DECAY | RELEASE | 32 | 33 | 35 | 36 | 37 | 39 => time_label(seconds(n) * 1000.),
        RATE_1 | RATE_2 | 40 | 41 => format!("{:.2} Hz", rate(n)),
        18 | 20 => ["Sine", "Tri", "Saw", "Pulse"][(n * 3.).round() as usize].into(),
        22 | 24 | 26 | 28 | 30 | 48 | 80 | CURVE3 => format!("{:.1}% X", 100. * n),
        49 | 54 | 59 => format!("{}x", lanes(n)),
        50 | 55 | 60 => format!("{:.1} ct", n * 50.),

        MODEL | 76 | MODEL3 => {
            let x = 3. * n;
            let left = (x as usize).min(2);
            let percent = ((x - left as f32) * 100.).round() as u32;
            match percent {
                0 => MODEL_NAMES[left].into(),
                100 => MODEL_NAMES[left + 1].into(),
                _ => format!(
                    "{} → {} {percent}%",
                    MODEL_NAMES[left],
                    MODEL_NAMES[left + 1]
                ),
            }
        }
        SERIES | PATHS => format!("{:.0}%", 100. * n),
        GLIDE if n == 0. => "Off".into(),
        GLIDE => time_label(glide_time(n) * 1000.),
        TONE.. => crate::studio::label(i, n),
        AUDIO.. if audio_hz(n) == 0. => "Off".into(),
        AUDIO.. => format!("{:.1} Hz", audio_hz(n)),
        CROSS.. if (i - CROSS) % 4 == 3 => format!("+{}", (n * 12.).round() as usize),
        CROSS.. => format!("{:.1}%", 100. * n),
        FX.. => crate::effects::readout(i, n),
        OUT if n <= 0. => "Mute".into(),
        OUT => format!("{:+.1} dB", db(n)),
        _ => format!("{:.0}%", 100. * n),
    }
}

#[derive(Serialize, Deserialize)]
struct Wire<T> {
    knobs: Vec<T>,
    depth: Vec<Vec<T>>,
}

impl<T: Serialize> Serialize for Patch<T> {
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
impl<'de, T: Deserialize<'de> + Copy> Deserialize<'de> for Patch<T>
where
    Patch<T>: Default,
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let wire = Wire::<T>::deserialize(d)?;
        let mut p = Self::default();
        if wire.knobs.len() != N
            || !matches!(wire.depth.len(), 21 | 25 | 27)
            || wire.depth.iter().any(|r| r.len() != N)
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
impl Default for Patch<Option<f32>> {
    fn default() -> Self {
        Self {
            knobs: [None; N],
            depth: [[None; N]; SOURCES.len()],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Patch<T = f32> {
    pub knobs: [T; N],
    pub depth: [[T; N]; SOURCES.len()],
}

impl<T: Copy> Patch<T> {
    pub fn zip<U: Copy, R>(&self, other: &Patch<U>, f: impl Fn(T, U) -> R) -> Patch<R> {
        Patch {
            knobs: array::from_fn(|i| f(self.knobs[i], other.knobs[i])),
            depth: array::from_fn(|s| array::from_fn(|i| f(self.depth[s][i], other.depth[s][i]))),
        }
    }
    pub fn cells(&self) -> impl Iterator<Item = &T> {
        self.knobs.iter().chain(self.depth.iter().flatten())
    }
}

impl Default for Patch {
    fn default() -> Self {
        let mut p = Self {
            knobs: [
                0.39,     // A position
                0.5,      // A pitch
                0.46,     // A fine
                0.33,     // A pan
                0.76,     // A level
                0.49,     // B position
                0.5,      // B pitch
                0.56,     // B fine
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
                0.69,     // Output
                0.44,     // Env 2 attack
                0.62,     // Env 2 decay
                0.17,     // Env 2 sustain
                0.57,     // Env 2 release
                0.68,     // Env 3 attack
                0.53,     // Env 3 decay
                0.8,      // Env 3 sustain
                0.65,     // Env 3 release
                0.68,     // Hold rate
                0.43,     // Smooth rate
                0.42,     // C position
                0.5,      // C pitch
                0.5,      // C fine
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
                0.5,      // EQ bass
                0.5,      // EQ frequency
                0.5,      // EQ gain
                0.35,     // EQ Q
                0.5,      // EQ treble
                1.,       // EQ mix
                0.,       // EQ power
                0.6,      // Comp threshold
                0.45,     // Comp ratio
                0.6,      // Comp attack
                0.46,     // Comp release
                0.16,     // Comp makeup
                1.,       // Comp mix
                0.,       // Comp power
                0.,       // Glide
                0.,       // A FM from B
                0.,       // A ring from B
                0.,       // A sync to B
                0.,       // A extra voices
                0.,       // B FM from C
                0.,       // B ring from C
                0.,       // B sync to C
                0.,       // B extra voices
                0.,       // C FM from A
                0.,       // C ring from A
                0.,       // C sync to A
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
                0.0,      // Post fold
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
                0.5,      // Influence
                0.0,      // Playback
                0.5,      // Speed
                0.0,      // Note offset
                0.0,      // Pad mix
                0.0,      // Radius 1
                0.0,      // Radius 2
                0.0,      // Radius 3
                0.0,      // Radius 4
                0.0,      // Reserved
                0.0,      // Reserved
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
                0.0,      // Tension
                0.5,      // Body tune
                0.5,      // Brightness
                0.0,      // Dispersion
                0.0,      // Metal
                0.0,      // Pickup
                0.5,      // Modes
                0.0,      // Body attack
                0.0,      // Drift
                0.0,      // Slop
                0.0,      // Card tune
                0.0,      // Env spread
                0.0,      // Filter var
                0.0,      // Free run
                0.0,      // Age
                0.0,      // Warmth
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
                0.0,      // Reserved
                0.0,      // Split key
                0.0,      // Key fade
                0.0,      // Split vel
                0.0,      // Vel fade
                0.5,      // Octave
                0.5,      // Reserved
                0.0,      // B send
                0.0,      // A send
                0.35,     // Echo time
                0.4,      // Echo regen
                0.35,     // Echo damp
                0.7,      // Echo width
                0.0,      // Return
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
                1. / 12., // F1 top right
                8. / 12., // F1 lower left
                5. / 12., // F1 lower right
                0.,       // F1 core X
                0.,       // F1 core Y
                1. / 12., // F2 top right
                8. / 12., // F2 lower left
                5. / 12., // F2 lower right
                0.,       // F2 core X
                0.,       // F2 core Y
                0.55,     // F3 cutoff
                0.25,     // F3 resonance
                0.,       // F3 type
                0.,       // F3 tracking
                0.,       // F3 model
                1.,       // F3 mix
                0.,       // F3 drive
                0.,       // F3 curve X
                0.,       // F3 curve Y
                0.,       // F3 core
                0.,       // F3 blend
                0.,       // F3 input
                0.,       // F3 shape
                0.,       // F3 return
                0.,       // F3 damp
                0.,       // F3 delay
                1. / 12., // F3 top right
                8. / 12., // F3 lower left
                5. / 12., // F3 lower right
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
                0.5,  // Main input gain (0 dB)
                0.5,  // Main input width (100%)
                0.5,  // Aux input gain (0 dB)
                0.5,  // Aux input width (100%)
                0.0,  // Thru level
                0.5,  // Gate threshold (-30 dB)
                0.0,  // Body ext excite
                0.0,  // Ext Main FM
                0.0,  // Ext Aux FM
                0.6,  // SC threshold
                0.55, // SC ratio
                0.25, // SC attack
                0.45, // SC release
                0.15, // SC HPF
                1.0,  // SC mix
                0.0,  // SC power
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
    /// Capture control positions, never instantaneous note or LFO modulation.
    pub fn changes(&self, base: &Self) -> Patch<Option<f32>> {
        self.zip(base, |a, b| ((a - b).abs() > 1e-5).then_some(a))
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

impl Patch<Option<f32>> {
    pub fn apply(&self, onto: &Patch) -> Patch {
        self.zip(onto, |new, old| new.unwrap_or(old))
    }
    pub fn apply_into(&self, onto: &Patch, out: &mut Patch) {
        out.knobs.copy_from_slice(&onto.knobs);
        for (dst, src) in out.knobs.iter_mut().zip(&self.knobs) {
            if let Some(v) = *src {
                *dst = v;
            }
        }
        for (dst_row, onto_row) in out.depth.iter_mut().zip(&onto.depth) {
            dst_row.copy_from_slice(onto_row);
        }
        for (dst_row, src_row) in out.depth.iter_mut().zip(&self.depth) {
            for (dst, src) in dst_row.iter_mut().zip(src_row) {
                if let Some(v) = *src {
                    *dst = v;
                }
            }
        }
    }
    pub fn count(&self) -> usize {
        self.cells().filter(|x| x.is_some()).count()
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    pub edits: Patch<Option<f32>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Bank {
    pub base: Patch,
    #[serde(deserialize_with = "read_slots")]
    pub slots: [Option<Box<Scene>>; SLOTS.len()],
}
fn read_slots<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<[Option<Box<Scene>>; SLOTS.len()], D::Error> {
    let mut slots = Vec::<Option<Box<Scene>>>::deserialize(d)?;
    if slots.len() == STORED_SLOTS {
        slots.truncate(SLOTS.len());
        for (i, slot) in slots.iter_mut().enumerate() {
            if let Some(scene) = slot {
                if scene.name == format!("Scene {}", (b'A' + i as u8) as char) {
                    scene.name = format!("Scene {}", i + 1);
                }
            }
        }
    }
    slots
        .try_into()
        .map_err(|_| serde::de::Error::custom("Invalid scene count"))
}

impl Bank {
    pub fn save(&mut self, slot: usize, patch: &Patch) {
        let name = self.slots[slot]
            .take()
            .map(|scene| scene.name)
            .unwrap_or_else(|| format!("Scene {}", SLOTS[slot]));
        self.slots[slot] = Some(Box::new(Scene {
            name,
            edits: patch.changes(&self.base),
        }));
    }

    /// Recalling during a take is equivalent to moving just the stored controls.
    pub fn overlay(&self, slot: usize, onto: &Patch) -> Patch {
        self.slots
            .get(slot)
            .and_then(Option::as_ref)
            .map_or(*onto, |s| s.edits.apply(onto))
    }

    pub fn overlay_into(&self, slot: usize, onto: &Patch, out: &mut Patch) {
        if let Some(s) = self.slots.get(slot).and_then(Option::as_ref) {
            s.edits.apply_into(onto, out);
        } else {
            out.knobs.copy_from_slice(&onto.knobs);
            for (dst_row, src_row) in out.depth.iter_mut().zip(&onto.depth) {
                dst_row.copy_from_slice(src_row);
            }
        }
    }

    pub fn resolve_into(
        &self,
        live: &Patch,
        cue: usize,
        weights: [f32; STORED_SLOTS],
        out: &mut Patch,
        scratch: &mut Patch,
    ) {
        match cue {
            LIVE => {
                out.knobs.copy_from_slice(&live.knobs);
                for (dst_row, src_row) in out.depth.iter_mut().zip(&live.depth) {
                    dst_row.copy_from_slice(src_row);
                }
            }
            BASE => {
                out.knobs.copy_from_slice(&self.base.knobs);
                for (dst_row, src_row) in out.depth.iter_mut().zip(&self.base.depth) {
                    dst_row.copy_from_slice(src_row);
                }
            }
            _ => self.overlay_into(cue - FIRST, &self.base, out),
        }
        let weights: [_; STORED_SLOTS] = array::from_fn(|i| {
            if i < SLOTS.len() && self.slots[i].is_some() {
                weights[i].clamp(0., 1.)
            } else {
                0.
            }
        });
        blend_steps(weights, |i, ratio| {
            self.overlay_into(i, &self.base, scratch);
            if let Some(t) = ratio {
                out.lerp_in_place(scratch, t);
            } else {
                out.knobs.copy_from_slice(&scratch.knobs);
                for (dst_row, src_row) in out.depth.iter_mut().zip(&scratch.depth) {
                    dst_row.copy_from_slice(src_row);
                }
            }
        });
        for v in &mut out.knobs {
            *v = v.clamp(0., 1.);
        }
        for row in &mut out.depth {
            for v in row {
                *v = v.clamp(-1., 1.);
            }
        }
    }

    pub fn resolve(&self, live: &Patch, cue: usize, weights: [f32; STORED_SLOTS]) -> Patch {
        let mix = match cue {
            LIVE => *live,
            BASE => self.base,
            _ => self.overlay(cue - FIRST, &self.base),
        };
        // A single macro can reach its endpoint from any cue. When the total
        // exceeds unity, divide the available weight proportionally.
        let weights: [_; STORED_SLOTS] = array::from_fn(|i| {
            if i < SLOTS.len() && self.slots[i].is_some() {
                weights[i].clamp(0., 1.)
            } else {
                0.
            }
        });
        mix.blend(weights, |i| self.overlay(i, &self.base))
    }
}

impl Patch {
    pub fn blend(&self, weights: [f32; STORED_SLOTS], destination: impl Fn(usize) -> Self) -> Self {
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
        let mut bank = Self {
            base: Patch::default(),
            slots: array::from_fn(|_| None),
        };
        let mut scene =
            |i: usize, name: &str, changes: &[(usize, f32)], routes: &[(usize, usize, f32)]| {
                let mut sound = bank.base;
                for &(key, n) in changes {
                    sound.knobs[key] = n;
                }
                for &(s, key, n) in routes {
                    sound.depth[s][key] = n;
                }
                bank.slots[i] = Some(Box::new(Scene {
                    name: name.into(),
                    edits: sound.changes(&bank.base),
                }));
            };
        scene(
            0,
            "Aurora",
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
            1,
            "Brass",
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
                (FILTER, 0.24),
            ],
            &[(2, CUTOFF, 0.48), (3, MIX, 0.26)],
        );
        scene(
            2,
            "Tide",
            &[
                (POS_A, 0.61),
                (POS_B, 0.26),
                (CUTOFF, 0.6),
                (RES, 0.53),
                (RATE_2, 0.59),
                (20, 0.81),
                (DRIVE_B, 0.37),
                (AMP, 0.18),
            ],
            &[(1, CUTOFF, 0.2), (0, DRIVE_B, 0.29), (1, OUT, 0.12)],
        );
        scene(
            3,
            "Ember",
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
                (FILTER, 0.42),
            ],
            &[(2, CUTOFF, 0.37), (2, DRIVE_A, 0.22), (0, POS_A, 0.04)],
        );
        bank
    }
}

/// Apply the same normalization and endpoint semantics to full patches and
/// compact per-voice mixes. None replaces the entire current value.
pub fn blend_steps(weights: [f32; STORED_SLOTS], mut visit: impl FnMut(usize, Option<f32>)) {
    let weights = &weights[..SLOTS.len()];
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
