//! Three-operator interpretations of DX timbres. Ratios and routing ideas
//! were informed by the SynprezFM cartridges bundled with Dexed.
use super::{envelope, finish_layers, Program, ShippedPreset};
use crate::{assets::Source::Sine, patch::*};

const fn dx(
    name: &'static str,
    tags: &'static [&'static str],
    voice: &'static str,
) -> ShippedPreset {
    ShippedPreset {
        bank: "DX7",
        name,
        tags,
        scenes: [voice, "Soft", "Hard", "Shimmer", "Damped"],
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 20] = [
    dx("Studio Tines", &["Keys", "Expressive"], "Tines"),
    dx("Dyno Chime", &["Keys", "Bell"], "Dyno"),
    dx("Mellow Suitcase", &["Keys"], "Case"),
    dx("Digital Clav", &["Keys", "Pluck"], "Clav"),
    dx("Drawbar Stack", &["Keys"], "Bars"),
    dx("Pipe Gallery", &["Keys", "Pad"], "Pipes"),
    dx("Wire Harp", &["Pluck"], "Harp"),
    dx("Nylon Ratios", &["Pluck", "Keys"], "Nylon"),
    dx("Rosewood Mallet", &["Pluck", "Bell"], "Wood"),
    dx("Silver Vibes", &["Bell", "Keys"], "Vibes"),
    dx("Temple Bronze", &["Bell", "Texture"], "Bronze"),
    dx("Crystal Carillon", &["Bell"], "Crystal"),
    dx("Slap Circuit", &["Bass", "Expressive"], "Slap"),
    dx("Round Operator", &["Bass"], "Round"),
    dx("Wire Thumb", &["Bass", "Pluck"], "Thumb"),
    dx("Section FM", &["Brass", "Keys"], "Section"),
    dx("Breath Controller", &["Lead", "Expressive"], "Breath"),
    dx("Glass Partials", &["Pad", "Texture"], "Glass"),
    dx("Formant Voices", &["Pad", "Expressive"], "Voices"),
    dx("Alloy Swell", &["Texture", "FX"], "Alloy"),
];
const TRIM: [f32; PRESETS.len()] = [
    0.969, 0.844, 0.984, 0.965, 0.666, 0.728, 0.752, 1.014, 0.979, 0.775, 0.882, 0.903, 0.937,
    1.007, 0.843, 0.574, 0.899, 0.890, 0.617, 1.358,
];

const BA: usize = NETWORK + 1;
const CA: usize = NETWORK + 2;
const CB: usize = NETWORK + 5;
const FEEDBACK: usize = NETWORK + 8;

// B and C can both modulate A, C can feed B in a stack, or one modulator
// can drive two audible carriers. Tap levels are independent of output levels.
enum Routing {
    Parallel,
    Stack,
    Shared,
}

pub(super) fn build(p: &mut Program, i: usize) {
    use Routing::*;
    // Frequency ratios, B/C output levels, peak modulation on each edge,
    // C feedback, carrier ADSR, B/C decay times and sustained modulation.
    #[rustfmt::skip]
    let (routing, ratios, levels, peaks, feedback, body, decay, hold): (_, [f32; 3], _, _, _, _, _, _) = match i {
        0 => (Parallel,[1.,1.,4.], [0.,0.], [0.39,0.29],0.12, [3.,4120.,0.1,492.], [2150.,324.], [0.26,0.]),
        1 => (Shared,[1.,2.01,3.5], [0.14,0.], [0.32,0.42],0.17, [2.,3200.,0.08,660.], [1360.,610.], [0.08,0.02]),
        2 => (Stack,[1.,1.,2.], [0.,0.], [0.35,0.25],0.04, [8.,3850.,0.15,405.], [2400.,570.], [0.31,0.]),
        3 => (Parallel,[1.,2.02,3.], [0.,0.], [0.52,0.34],0.21, [2.,1110.,0.04,94.], [715.,178.], [0.24,0.]),
        4 => (Shared,[0.5,1.5,1.], [0.19,0.18], [0.25,0.18],0.04, [4.,600.,0.95,83.], [438.,186.], [0.73,0.64]),
        5 => (Shared,[1.,1.99,3.], [0.21,0.075], [0.15,0.21],0.06, [97.,1160.,0.87,745.], [1700.,630.], [0.69,0.38]),
        6 => (Stack,[1.,2.,3.], [0.045,0.], [0.34,0.4],0.12, [2.,2610.,0.,1150.], [1150.,293.], [0.,0.]),
        7 => (Parallel,[1.,1.,3.], [0.,0.], [0.42,0.24],0.16, [3.,1780.,0.04,290.], [971.,141.], [0.12,0.]),
        8 => (Parallel,[1.,3.,4.], [0.,0.06], [0.28,0.38],0.07, [2.,912.,0.,423.], [320.,97.], [0.,0.]),
        9 => (Shared,[1.,4.,3.01], [0.10,0.], [0.23,0.28],0.05, [3.,3800.,0.,1830.], [1240.,531.], [0.,0.]),
        10 => (Parallel,[1.,1.414,2.71], [0.068,0.], [0.47,0.37],0.19, [4.,5500.,0.,3120.], [3250.,1110.], [0.,0.]),
        11 => (Stack,[2.,3.5,1.01], [0.,0.045], [0.4,0.44],0.08, [2.,2870.,0.,1920.], [1420.,815.], [0.,0.]),
        12 => (Stack,[0.5,0.5,3.5], [0.,0.], [0.62,0.52],0.23, [2.,1090.,0.27,97.], [671.,132.], [0.34,0.]),
        13 => (Parallel,[0.5,0.5,1.], [0.,0.], [0.42,0.23],0.12, [6.,1470.,0.47,138.], [1140.,390.], [0.46,0.14]),
        14 => (Shared,[0.5,1.,2.5], [0.18,0.], [0.29,0.59],0.28, [2.,1250.,0.11,110.], [722.,225.], [0.11,0.]),
        15 => (Shared,[1.,1.01,1.], [0.29,0.], [0.53,0.56],0.23, [12.,780.,0.77,281.], [890.,591.], [0.71,0.62]),
        16 => (Stack,[1.,2.,1.], [0.,0.], [0.39,0.29],0.26, [24.,760.,0.85,204.], [1210.,385.], [0.68,0.44]),
        17 => (Shared,[1.,2.006,3.99], [0.11,0.], [0.26,0.32],0.08, [395.,2300.,0.67,2150.], [2670.,1910.], [0.54,0.27]),
        18 => (Shared,[1.,0.99,3.5], [0.24,0.], [0.36,0.31],0.13, [214.,1710.,0.78,1350.], [1250.,1740.], [0.73,0.58]),
        19 => (Stack,[1.,1.618,2.37], [0.12,0.], [0.49,0.51],0.22, [604.,3250.,0.36,2870.], [2780.,1340.], [0.32,0.15]),
        _ => unreachable!(),
    };
    p.library.set_sources(&mut p.live.knobs, [Sine; 3]);
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    k[WET] = 0.;
    k[MATRIX_MIX] = 1.;
    k[FEEDBACK] = feedback;
    k[RATE_1] = 0.742;
    for (j, pos) in POSITIONS.into_iter().enumerate() {
        k[pos] = 0.5;
        k[pos + 1] = 0.5 + ratios[j].log2() / 4.;
        k[pos + 3] = 0.5;
        k[pos + 4] = [0.34, levels[0], levels[1]][j];
        // A silent operator supplies only a modulation signal. Set its
        // frequency from the A4 ratio while the audible operators track.
        if k[pos + 4] == 0. {
            k[OSC_TRACK[j]] = 0.;
        } else {
            d[0][pos + 1] = 0.19 / 48.;
            *p.design.modifiers.get_mut(0, pos + 1) = 5;
        }
    }
    let [a, _, _, r] = body;
    let onset = match i {
        15 => 87.,
        16 => 51.,
        17..=19 => 1.75 * a,
        _ => a,
    };
    let b = [onset, decay[0], hold[0], r * 0.72];
    let c = [a, decay[1], hold[1], r * 0.41];
    for (start, env) in ADSR.into_iter().zip([body, b, c, body]) {
        k[start..start + 4].copy_from_slice(&envelope(env));
        d[12][start + 3] = 0.18;
    }
    let edges = match routing {
        Parallel => [BA, CA],
        Stack => [BA, CB],
        Shared => [CA, CB],
    };
    for (j, edge) in edges.into_iter().enumerate() {
        // Velocity scales the transient, leaving a low index after the attack.
        let env = AMP_SOURCES[j + 1];
        k[edge] = peaks[j] * 0.18;
        d[env][edge] = peaks[j] * 0.82;
        *p.design.modifiers.get_mut(env, edge) = 4;
    }
    d[PRESSURE][edges[0]] = 0.19;
    d[SLIDE][edges[1]] = 0.23;
    d[SLIDE][FEEDBACK] = 0.11;
    d[9][edges[0]] = 0.23;
    d[10][edges[1]] = 0.27;
    d[11][FEEDBACK] = 0.19;
    if i == 9 {
        k[RATE_2] = 0.69;
        k[RATE_2 + 1] = 0.;
        d[1][POS_A + 4] = 0.07;
    }
    finish_layers(p, PRESETS[i], TRIM[i], |slot, scene| {
        let k = &mut scene.knobs;
        match slot {
            1 => {
                k[MATRIX_MIX] = 0.47;
                k[ATTACK] += 0.09;
            }
            2 => {
                k[edges[0]] += 0.13;
                k[edges[1]] += 0.11;
                k[FEEDBACK] += 0.08;
            }
            3 => {
                k[POS_B + 1] = (k[POS_B + 1] + 0.09 / 48.).clamp(0., 1.);
                k[POS_C + 1] = (k[POS_C + 1] - 0.06 / 48.).clamp(0., 1.);
                k[RELEASE] = (k[RELEASE] + 0.16).min(1.);
                scene.depth[1][edges[0]] = 0.085;
            }
            _ => {
                for start in ADSR {
                    k[start..start + 4].copy_from_slice(&envelope([2., 564., 0., 105.]));
                }
            }
        }
        // Shape the attack with the B/C operators, keeping the carrier
        // routing intact. Shimmer sustains a different partial per voice.
        let b = ADSR[1];
        let c = ADSR[2];
        match (i, slot) {
            (3, 1) => k[b + 1] = 0.51,
            (3, 2) => k[POS_C + 1] = 1.,
            (3, 3) => k[b + 2] = 0.53,
            (3, 4) => k[DECAY] = 0.51,
            (6, 1) => {
                k[POS_B + 1] = 0.5;
                k[ATTACK] = 0.27;
                k[DECAY] = 0.8;
            }
            (6, 2) => k[c + 1] = 0.79,
            (6, 3) => {
                k[b + 1] = 0.92;
                k[c + 1] = 0.83;
                scene.depth[1][POS_B + 1] = 0.14 / 48.;
            }
            (6, 4) => k[FEEDBACK] = 0.,
            (7, 1) => k[ATTACK] = 0.25,
            (7, 2) => k[POS_B + 1] = 0.75,
            (7, 3) => k[c + 2] = 0.34,
            (7, 4) => k[b + 1] = 0.41,
            (8, 1) => {
                k[POS_C + 4] *= 0.19;
                k[ATTACK] = 0.24;
                k[DECAY] = 0.65;
            }
            (8, 2) => k[FEEDBACK] = 0.32,
            (8, 3) => {
                k[POS_C + 1] = 0.76;
                k[c + 1] = 0.81;
            }
            (8, 4) => k[DECAY] = 0.57,
            (14, 1) => k[POS_B + 4] *= 0.34,
            (14, 2) => scene.depth[AMP_SOURCES[2]][POS_A + 1] = 0.07,
            (14, 3) => {
                k[c + 2] = 0.37;
                k[POS_B + 3] = 0.72;
            }
            (14, 4) => k[b + 1] = 0.5,
            _ => {}
        }
    });
}
