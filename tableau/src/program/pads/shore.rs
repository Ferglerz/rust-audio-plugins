//! Custom harmonic tables. Each row is one spectral itinerary, with an
//! independent supporting interval and a softer, much later top voice.
use super::*;
use crate::assets::{Custom, Drawing};
use std::f32::consts::TAU;

#[rustfmt::skip]
pub(super) const PRESETS: [super::ShippedPreset; 20] = [
    super::deep("Alluvial", ["River", "Silt", "Foam", "Delta", "Flow"]),
    super::deep("Still Estuary", ["Mouth", "Reed", "Mist", "Tide", "Ebb"]),
    super::deep("Low Islands", ["Isle", "Rock", "Spray", "Horizon", "Bay"]),
    super::deep("Night Crossing", ["Night", "Boat", "Fog", "Moon", "Wake"]),
    super::deep("Salt Pan", ["Salt", "Sand", "Mist", "Glare", "Crust"]),
    super::deep("A Line of Buoys", ["Buoys", "Rope", "Foam", "Bell", "Tide"]),
    super::deep("Far Lanterns", ["Light", "Wick", "Haze", "Beacon", "Glow"]),
    super::deep("Drift Ice", ["Ice", "Floe", "Mist", "Sea", "Thaw"]),
    super::deep("Silt", ["Silt", "Clay", "Plume", "Flow", "Mud"]),
    super::deep("Outer Harbour", ["Harbour", "Dock", "Fog", "Beacon", "Wake"]),
    super::deep("Pressure Front", ["Front", "Wind", "Cloud", "Storm", "Rain"]),
    super::deep("Soundings", ["Depth", "Hull", "Foam", "Echo", "Seabed"]),
    super::deep("Water Table", ["Water", "Stone", "Mist", "Spring", "Well"]),
    super::deep("Cove at Dusk", ["Cove", "Sand", "Foam", "Sunset", "Dusk"]),
    super::deep("Last Light", ["Light", "Ray", "Veil", "Sun", "Night"]),
    super::deep("Further Inland", ["Land", "Hill", "Mist", "Ridge", "Valley"]),
    super::deep("The Causeway", ["Road", "Stone", "Spray", "Span", "Tide"]),
    super::deep("Under the Pier", ["Pier", "Wood", "Foam", "Swell", "Shade"]),
    super::deep("Grey Water", ["Grey", "Sand", "Fog", "Wave", "Rain"]),
    super::deep("Weather Station", ["Weather", "Roof", "Cloud", "Wind", "Storm"]),
];

// Partials brought into focus from left to right, level of fundamental,
// support engine, B and C intervals in semitones, F1 cutoff, width in cents.
#[rustfmt::skip]
const VOICES: [([u8;5],f32,Source,i8,i8,f32,f32);20] = {
    use Source::*;
    [
        ([2,3,5,8,4],0.86,Triangle,-12,12,0.46,4.),
        ([3,5,7,9,3],0.96,Sine,0,19,0.42,7.),
        ([1,2,4,8,2],0.74,Table,-12,7,0.37,3.),
        ([2,4,6,3,5],0.90,Saw,0,12,0.34,11.),
        ([4,7,10,6,3],0.79,Triangle,7,24,0.52,5.),
        ([5,3,2,7,9],0.72,Sine,-12,19,0.56,2.),
        ([1,3,9,6,12],0.89,Table,0,24,0.48,6.),
        ([8,6,4,3,2],0.76,Sine,7,12,0.59,9.),
        ([3,2,1,2,5],0.95,Saw,-12,0,0.32,8.),
        ([3,6,9,4,2],0.88,Triangle,0,7,0.45,13.),
        ([5,7,3,9,11],0.96,Saw,0,19,0.39,6.),
        ([2,3,2,4,1],0.77,Table,-12,0,0.35,2.),
        ([2,5,10,5,3],0.94,Triangle,12,19,0.51,10.),
        ([2,4,3,6,9],0.73,Sine,0,7,0.44,3.),
        ([6,3,5,2,4],0.87,Table,7,12,0.48,5.),
        ([3,4,7,4,1],0.81,Saw,-12,12,0.38,7.),
        ([2,6,8,10,3],0.91,Sine,12,0,0.55,8.),
        ([3,2,5,3,1],0.72,Triangle,-12,7,0.36,12.),
        ([9,5,3,7,5],0.93,Table,0,19,0.41,4.),
        ([1,4,8,3,6],0.85,Sine,-12,24,0.54,6.),
    ]
};

fn table(i: usize) -> Custom {
    let (partials, root, ..) = VOICES[i];
    let cycles = partials
        .into_iter()
        .enumerate()
        .map(|(j, h)| {
            let harmonic = h as f32;
            (0..crate::waves::LEN)
                .map(|n| {
                    let t = TAU * n as f32 / crate::waves::LEN as f32;
                    let focus = harmonic * t + 0.27 * j as f32;
                    let neighbour = (harmonic + 1.) * t;
                    (root * t.sin()
                        + 0.48 * focus.sin()
                        + 0.18 * neighbour.sin()
                        + 0.09 * (2. * focus).sin())
                        / 1.65
                })
                .collect()
        })
        .collect();
    Custom::try_from(Drawing {
        name: PRESETS[i].name.into(),
        cycles,
        transform: Default::default(),
    })
    .unwrap()
}

pub(super) fn voice(p: &mut Program, i: usize) {
    let (_, _, bed, b, c, cut, spread) = VOICES[i];
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    p.library.set_sources(k, [
        Source::Table,
        bed,
        [
            Source::Dsf,
            Source::Table,
            Source::Triangle,
            Source::Pulse,
            Source::Sine,
        ][i % 5],
    ]);
    p.library.tables[0] = Some(table(i).into());
    k[POS_A] = 0.25;
    k[POS_A + 1] = 0.5;
    k[POS_A + 3] = 0.43;
    k[POS_A + 4] = 0.41;
    k[POS_B] = 0.25;
    k[POS_B + 1] = pitch_value(b as f32 - 0.03);
    k[POS_B + 3] = 0.61;
    k[POS_B + 4] = 0.23;
    k[POS_C] = 0.17;
    k[POS_C + 1] = pitch_value(c as f32 + 0.05);
    k[POS_C + 3] = 0.48;
    k[POS_C + 4] = 0.12;
    k[stack(0)] = if spread < 4. { 0. } else { 1. / 3. };
    k[stack(0) + 1] = spread / 50.;
    k[stack(0) + 2] = 0.72;
    k[TRACK] = 0.53;
    k[CUTOFF] = cut;
    k[RES] = 0.18;
    k[SEND + 2] = 0.;
    k[SEND + 6] = 1.;
    k[CUT2] = 0.55;
    k[TRACK + 1] = 0.76;
    k[MODE2] = 0.36;
    d[12][POS_A] = 0.54;
    d[0][POS_A] = 0.18;
    d[1][POS_A + 3] = 0.12;
    d[15][CUT2] = 0.12;
    d[16][POS_C + 3] = -0.34;
    d[17][POS_B + 4] = -0.09;
    match i % 5 {
        0 => {
            d[15][POS_C] = 0.14;
            k[stack(2) + 3] = 0.15;
        }
        1 => {
            d[17][POS_C] = 0.49;
            k[stack(2) + 4] = 0.13;
        }
        2 => {
            k[MATRIX_RING + 7] = 0.21;
            d[0][MATRIX_RING + 7] = 0.19;
        }
        3 => {
            d[1][POS_C] = 0.12;
            k[POS_C] = 0.32;
            k[POS_C + 4] = 0.072;
        }
        _ => {
            k[NETWORK + 6] = 0.08;
            d[17][NETWORK + 6] = 0.15;
        }
    }
    if matches!(i, 3 | 7 | 8 | 10 | 15 | 17 | 18) {
        k[AUX] = 0.024;
        k[SEND + 3] = 0.;
        k[SEND + 7] = 1.;
        d[15][AUX] = 0.022;
    }
}
