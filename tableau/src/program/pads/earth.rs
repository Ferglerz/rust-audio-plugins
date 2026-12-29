// Low registers, bowed layers and drifting tape.
use super::*;

#[rustfmt::skip]
pub(super) const PRESETS: [super::ShippedPreset; 15] = [
    super::deep("Ground Loop", ["Ground", "Soil", "Root", "Canopy", "Loam"]),
    super::deep("Half Light", ["Light", "Dawn", "Haze", "Sun", "Dusk"]),
    super::deep("Borrowed Air", ["Air", "Breath", "Veil", "Sky", "Exhale"]),
    super::deep("Slow Ferries", ["Ferry", "Dock", "Fog", "Wake", "Shore"]),
    super::deep("Cello Room", ["Cello", "Bow", "Wood", "Hall", "Echo"]),
    super::deep("The Old Reservoir", ["Water", "Dam", "Mist", "Depth", "Ripple"]),
    super::deep("Paper Reeds", ["Reeds", "Paper", "Breath", "Wind", "Fold"]),
    super::deep("Imprint", ["Print", "Press", "Ink", "Trace", "Fade"]),
    super::deep("Drowned Orchard", ["Orchard", "Root", "Moss", "Branch", "Flood"]),
    super::deep("Long Division", ["Line", "Part", "Split", "Ratio", "Rest"]),
    super::deep("Capstan", ["Tape", "Reel", "Hiss", "Spin", "Drift"]),
    super::deep("Small Hours", ["Hours", "Clock", "Dream", "Dawn", "Night"]),
    super::deep("Amber Fields", ["Field", "Grass", "Pollen", "Hills", "Dusk"]),
    super::deep("Winter Receiver", ["Radio", "Wire", "Snow", "Signal", "Static"]),
    super::deep("Below the Tree Line", ["Forest", "Trunk", "Fern", "Ridge", "Shade"]),
];

fn ensemble(k: &mut [f32; N], osc: usize, voices: u8, cents: f32, spread: f32) {
    let u = stack(osc);
    k[u] = (voices - 1) as f32 / 3.;
    k[u + 1] = cents / 50.;
    k[u + 2] = spread;
}

// Isolate one register so its moving band does not thin the foundation.
fn band(k: &mut [f32; N], osc: usize, cutoff: f32, resonance: f32) {
    k[SEND + osc] = 0.;
    k[FILTER_SENDS[1] + osc] = 1.;
    k[CUT2] = cutoff;
    k[RES2] = resonance;
    k[MODE2] = 0.5;
    k[TRACK + 1] = 0.75;
}

pub(super) fn voice(p: &mut Program, i: usize) {
    use Source::*;
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    k[TRACK] = 0.66;
    // Per layer: engine, semitones, cents, pan, level. Last pair: F1 cutoff and resonance.
    let (layers, cutoff, resonance) = match i {
        0 => {
            // Two almost coincident fundamentals with a wandering octave above.
            k[TONE] = Program::core(crate::studio::CORE_CASCADE_24);
            k[DRIVE_A] = 0.22;
            k[POS_B] = 0.43;
            d[0][POS_B] = 0.31;
            d[1][POS_B + 1] = 0.024 / 48.;
            d[15][CUTOFF] = 0.11;
            d[16][POS_C + 3] = 0.36;
            (
                [
                    (Triangle, -12, 0, 0.50, 0.40),
                    (Table, -12, 3, 0.42, 0.23),
                    (Table, 0, -4, 0.63, 0.17),
                ],
                0.41,
                0.28,
            )
        }
        1 => {
            ensemble(k, 0, 3, 4., 0.76);
            k[POS_A] = 0.32;
            k[stack(0) + 3] = 0.27;
            d[0][stack(0) + 3] = 0.22;
            d[1][POS_A] = 0.20;
            d[15][stack(0) + 1] = 0.05;
            d[16][POS_B + 3] = -0.27;
            (
                [
                    (Table, 0, 0, 0.50, 0.36),
                    (Triangle, 12, 4, 0.68, 0.14),
                    (Sine, -12, 0, 0.50, 0.21),
                ],
                0.53,
                0.17,
            )
        }
        2 => {
            // Drawbars fade in and out against a steady pair of pipes.
            ensemble(k, 0, 2, 1.8, 0.48);
            let upper = UPPER[0];
            k[upper[0]] = 0.17;
            k[upper[2]] = 19. / 24.;
            d[0][upper[0]] = 0.14;
            d[1][POS_B + 4] = -0.095;
            d[15][POS_C + 4] = 0.083;
            d[16][POS_C + 1] = -0.028 / 48.;
            (
                [
                    (Table, 0, 0, 0.50, 0.43),
                    (Table, -12, 1, 0.46, 0.25),
                    (Sine, 12, -5, 0.66, 0.13),
                ],
                0.60,
                0.18,
            )
        }
        3 => {
            band(k, 1, 0.51, 0.54);
            ensemble(k, 1, 2, 5.5, 0.72);
            k[POS_C] = 0.15;
            d[0][CUT2] = 0.15;
            d[1][POS_C] = 0.11;
            d[15][POS_C + 3] = 0.31;
            d[16][stack(1) + 2] = -0.26;
            (
                [
                    (Sine, -12, 0, 0.50, 0.35),
                    (Saw, -12, -2, 0.47, 0.25),
                    (Dsf, 0, 2, 0.59, 0.14),
                ],
                0.52,
                0.19,
            )
        }
        4 => {
            ensemble(k, 0, 3, 6.2, 0.67);
            ensemble(k, 1, 2, 3.1, 0.79);
            k[POS_B] = 0.25;
            k[TONE] = Program::core(crate::studio::CORE_CASCADE_24);
            d[0][POS_B] = 0.21;
            d[1][CUTOFF] = 0.09;
            d[15][stack(0) + 1] = 0.074;
            d[16][stack(1) + 1] = -0.045;
            d[17][DRIVE_A] = 0.19;
            (
                [
                    (Saw, -12, -1, 0.45, 0.38),
                    (Table, 0, 3, 0.58, 0.25),
                    (Triangle, -12, 4, 0.52, 0.14),
                ],
                0.48,
                0.36,
            )
        }
        5 => {
            k[POS_A] = 0.33;
            k[stack(0) + 3] = 1. / 3.; // Odd harmonics
            k[stack(0) + 4] = 0.30;
            band(k, 2, 0.62, 0.44);
            d[0][POS_A] = 0.20;
            d[1][stack(0) + 4] = 0.26;
            d[15][CUT2] = -0.15;
            d[16][POS_B + 1] = 0.04 / 48.;
            (
                [
                    (Dsf, 0, 1, 0.44, 0.33),
                    (Triangle, 0, -4, 0.62, 0.23),
                    (Saw, 12, 4, 0.55, 0.16),
                ],
                0.54,
                0.15,
            )
        }
        6 => {
            k[POS_A] = 0.51;
            k[POS_B] = 0.50;
            band(k, 1, 0.58, 0.45);
            k[MODE2] = 0.61;
            d[0][POS_B] = 0.21;
            d[1][POS_A] = 0.27;
            d[15][CUT2] = 0.098;
            d[16][POS_B + 3] = -0.25;
            (
                [
                    (Table, 0, -3, 0.38, 0.39),
                    (Pulse, 0, 4, 0.64, 0.14),
                    (Table, -12, -1, 0.50, 0.19),
                ],
                0.49,
                0.32,
            )
        }
        7 => {
            // Shared wow with different amounts of slow wander on each transfer.
            k[POS_A] = 0.37;
            k[POS_B] = 0.29;
            for (j, pos) in POSITIONS.into_iter().enumerate() {
                k[DRIVES[j]] = 0.14;
                k[VARIATION[j][0]] = [0.04, 0.075, 0.06][j];
                k[VARIATION[j][6]] = [0.11, 0.18, 0.23][j];
                d[0][pos + 1] = 0.032 / 48.;
            }
            d[1][POS_B] = 0.24;
            d[15][POS_A] = -0.21;
            d[16][POS_C + 4] = 0.092;
            (
                [
                    (Table, 0, 1, 0.32, 0.37),
                    (Table, 0, -5, 0.74, 0.24),
                    (Triangle, 12, 5, 0.53, 0.12),
                ],
                0.56,
                0.23,
            )
        }
        8 => {
            k[TONE] = Program::core(crate::studio::CORE_CASCADE_24);
            k[POS_B] = 0.11;
            k[POS_C] = 0.58;
            k[stack(2) + 3] = 0.40;
            d[0][CUTOFF] = 0.09;
            d[1][POS_C] = 0.34;
            d[15][POS_B] = 0.09;
            d[16][stack(2) + 3] = 0.32;
            (
                [
                    (Table, -12, 0, 0.50, 0.45),
                    (Dsf, -12, 4, 0.32, 0.19),
                    (Table, 0, -3, 0.70, 0.22),
                ],
                0.39,
                0.35,
            )
        }
        9 => {
            // Fifth over an octave foundation, splitting gradually into a wider pair.
            ensemble(k, 1, 2, 2.1, 0.37);
            k[POS_B] = 0.33;
            d[0][POS_B] = 0.27;
            d[1][POS_C + 4] = -0.068;
            d[15][POS_C + 3] = 0.32;
            d[16][stack(1) + 1] = 0.035;
            d[17][stack(1) + 2] = 0.54;
            (
                [
                    (Triangle, 0, 1, 0.50, 0.37),
                    (Table, -12, -1, 0.47, 0.24),
                    (Table, 7, 2, 0.63, 0.13),
                ],
                0.54,
                0.22,
            )
        }
        10 => {
            ensemble(k, 0, 2, 2.4, 0.83);
            k[POS_A] = 0.10;
            k[POS_C] = 0.45;
            k[MIX] = 0.24;
            k[MIX + 1] = 0.;
            d[0][POS_A] = 0.078;
            d[1][POS_C] = -0.36;
            d[15][POS_B + 1] = 0.058 / 48.;
            d[16][MIX] = 0.15;
            (
                [
                    (Dsf, 0, -2, 0.50, 0.34),
                    (Saw, 0, 5, 0.51, 0.23),
                    (Table, -12, -4, 0.43, 0.16),
                ],
                0.47,
                0.13,
            )
        }
        11 => {
            k[POS_C] = 0.19;
            k[LOWER[0][0]] = 0.29;
            k[LOWER[0][1]] = 0.21;
            k[LOWER[0][2]] = 0.5;
            d[0][LOWER[0][0]] = 0.24;
            d[1][POS_C] = 0.15;
            d[15][POS_A + 3] = 0.18;
            d[15][POS_B + 3] = -0.25;
            d[16][DRIVE_A] = 0.10;
            k[DRIVE_A] = 0.16;
            (
                [
                    (Table, 0, 0, 0.43, 0.45),
                    (Sine, 0, 3, 0.71, 0.19),
                    (Dsf, 12, -6, 0.45, 0.10),
                ],
                0.50,
                0.17,
            )
        }
        12 => {
            ensemble(k, 0, 4, 5.8, 0.86);
            k[POS_A] = 0.68;
            band(k, 1, 0.65, 0.34);
            d[0][POS_A] = 0.23;
            d[1][CUT2] = 0.13;
            d[15][stack(0) + 2] = 0.12;
            d[16][POS_B + 1] = 0.043 / 48.;
            d[17][stack(0) + 3] = 0.37;
            (
                [
                    (Table, 0, 0, 0.50, 0.40),
                    (Saw, 12, 5, 0.33, 0.18),
                    (Table, 0, -5, 0.69, 0.19),
                ],
                0.57,
                0.24,
            )
        }
        13 => {
            k[POS_A] = 0.20;
            k[POS_C] = 0.50;
            band(k, 2, 0.71, 0.39);
            k[VARIATION[0][0]] = 0.086;
            k[VARIATION[0][6]] = 0.075;
            d[0][POS_C] = 0.26;
            d[1][POS_A] = 0.16;
            d[15][CUT2] = -0.18;
            d[16][POS_C + 3] = 0.34;
            (
                [
                    (Table, 0, -1, 0.42, 0.38),
                    (Table, 12, 2, 0.71, 0.20),
                    (Pulse, -12, 6, 0.50, 0.095),
                ],
                0.46,
                0.25,
            )
        }
        14 => {
            ensemble(k, 2, 3, 3.8, 0.83);
            k[POS_B] = 0.44;
            k[POS_C] = 0.25;
            k[TONE] = Program::core(crate::studio::CORE_CASCADE_24);
            d[0][POS_C] = 0.23;
            d[1][POS_B] = -0.35;
            d[15][RES] = 0.22;
            d[16][POS_B + 3] = 0.29;
            d[17][CUTOFF] = 0.11;
            (
                [
                    (Sine, -12, 0, 0.50, 0.34),
                    (Table, -12, -5, 0.43, 0.25),
                    (Table, 0, 0, 0.50, 0.24),
                ],
                0.38,
                0.36,
            )
        }
        _ => unreachable!(),
    };
    k[CUTOFF] = cutoff;
    k[RES] = resonance;
    for (j, (kind, semis, cents, pan, level)) in layers.into_iter().enumerate() {
        p.library.set_source(k, j, kind);
        let pos = POSITIONS[j];
        k[pos + 1] = pitch_value(semis as f32 + cents as f32 / 100.);
        k[pos + 3] = pan;
        k[pos + 4] = level;
    }
}
