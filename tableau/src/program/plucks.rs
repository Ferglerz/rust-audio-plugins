//! Plucked voices. A carries the note, B is the course or another mode,
//! and C supplies the pick, fret noise or a short high partial.
use super::{
    preset,
    struck::{echo, ms, strike, Layer},
    Program, ShippedPreset,
};
use crate::{
    assets::Source::*,
    effects::{CHORUS, DELAY, POWER, REVERB},
    modulation::{AmpOp, AmpTarget},
    patch::*,
};
use gesture::Gesture::{self, *};
use Tone::*;

mod catalog;
mod gesture;
mod originals;

pub(super) const COUNT: usize = catalog::PLUCKS.len();

enum Tone {
    Soundboard(f32),  // pickup position
    Courses(f32),     // stagger in milliseconds
    Pickup(f32),      // preamp drive
    Partial(f32),     // transient phase modulation
    Reed(f32),        // additive stretch
    Ladder(f32),      // filter envelope depth
    Sync(f32),        // sync depth
    Sidebands(f32),   // ring modulation
    Drift(f32),       // detune
    Clock(usize),     // tempo division
    Reflections(f32), // delay in milliseconds
}

struct Pluck {
    preset: ShippedPreset,
    layers: [Layer; 3],
    cutoff: f32,
    tone: Tone,
    variations: [Gesture; 4],
}

// Store the label beside the gesture so the browser and builder always
// agree on the slot, including the wheel destination.
const fn pluck(
    name: &'static str,
    tags: &'static [&'static str],
    first: &'static str,
    layers: [Layer; 3],
    cutoff: f32,
    tone: Tone,
    variations: [(&'static str, Gesture); 4],
) -> Pluck {
    let [(b, v1), (c, v2), (d, v3), (e, v4)] = variations;
    Pluck {
        preset: preset(name, tags, [first, b, c, d, e]),
        layers,
        cutoff,
        tone,
        variations: [v1, v2, v3, v4],
    }
}

pub(super) const fn entry(i: usize) -> ShippedPreset {
    catalog::PLUCKS[i].preset
}

// Strongest 50 ms of C3, C4 and C5 at velocity 0.85, in catalog order.
#[rustfmt::skip]
const GAIN: [f32; COUNT] = [
    0.749, 0.710, 1.053, 0.655, 0.758, 1.260, 0.805, 0.833, 0.807, 0.853,
    1.127, 0.967, 0.755, 0.689, 1.337, 0.826, 0.929, 0.667, 0.883, 0.657,
    0.785, 0.689, 0.681, 0.809, 1.020, 0.760, 0.723, 0.895, 0.878, 0.891,
    1.449, 0.592, 1.437, 0.761, 0.824, 0.719, 1.023, 1.801, 0.928, 1.250,
    0.780, 0.972, 0.669, 0.696, 1.256, 1.744, 0.756, 0.749, 0.876, 1.603,
    1.776, 0.920, 0.971, 0.617, 1.076, 1.223, 0.646, 0.877, 0.793, 0.677,
    0.685, 0.667, 0.733, 0.964, 0.800, 0.804, 0.963, 1.159, 0.583, 1.569,
    0.605, 0.653, 0.946, 0.989, 0.646, 0.754, 0.913, 1.157, 1.186, 1.206,
];

pub(super) fn build(p: &mut Program, index: usize) {
    let voice = &catalog::PLUCKS[index];
    let release = (voice.layers[0].3 * 0.28).clamp(65., 1900.);
    strike(p, voice.layers, voice.cutoff, release);
    shape(p, voice);
    if matches!(
        voice.preset.name,
        "Nylon Rosette" | "Willow Lever Harp" | "Courtyard Qanun"
    ) {
        // Gentle sympathetic soundboard shimmer while preserving zero ADSR sustain.
        let b = effect(crate::effects::SYMPATHY);
        p.live.knobs[b..b + 6].copy_from_slice(&[0.55, 0.50, 0.40, 0.35, 0.72, 0.24]);
        p.live.knobs[b + POWER] = 1.;
    }
    p.trim_layers(GAIN[index]);
    scenes(p, voice.preset, voice.variations);
}

fn shape(p: &mut Program, voice: &Pluck) {
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    k[TRACK] = 0.63;
    k[POS_B + 3] = 0.41;
    k[POS_C + 3] = 0.59;
    // The pick opens the filter, then its harmonics fall away independently
    // of the sustain of the string. A harder key strike exposes more of C.
    let pick = AMP_SOURCES[2];
    d[pick][CUTOFF] = 0.16;
    d[3][CUTOFF] = 0.095;
    d[3][POS_C + 4] = 0.084;
    d[PRESSURE][CUTOFF] = 0.15;
    d[PRESSURE][POS_B + 4] = 0.082;
    d[SLIDE][POS_B + 3] = -0.27;
    d[SLIDE][POS_B + 1] = 0.19 / 48.;

    for (j, (source, _, _, _)) in voice.layers.into_iter().enumerate() {
        let pos = POSITIONS[j];
        match source {
            Dsf | Table | Pulse => {
                let (at_rest, transient) = match source {
                    Dsf => (0.21, 0.51),
                    Table => (0.28, 0.39),
                    Pulse => (0.43, -0.28),
                    _ => (0.048, 0.34),
                };
                k[pos] = at_rest;
                d[pick][pos] = transient;
                d[SLIDE][pos] = 0.31;
            }
            Additive => {
                let a = additive(j);
                k[a] = 0.58;
                k[a + 3] = 0.52;
                d[pick][a + 3] = -0.24;
                d[SLIDE][a + 2] = 0.51;
            }
            _ => {}
        }
    }

    match voice.tone {
        Soundboard(pickup) => {
            k[BODY] = 0.18;
            k[BODY + 1] = 0.5;
            k[BODY + 2] = 0.34;
            k[BODY_FREQ_DAMP] = 0.68;
            k[BODY + 7] = k[POS_A + 1];
            k[BODY + 11] = pickup;
            k[BODY_REL_DAMP] = 0.35;
            d[SLIDE][BODY + 11] = 0.54 - pickup * 1.3;
            d[PRESSURE][BODY + 8] = 0.32;
            d[pick][POS_A + 1] = 0.009;
        }
        Courses(stagger) => {
            super::envelopes::course(&mut p.design, k, stagger);
            k[POS_A + 3] = 0.35;
            k[POS_B + 3] = 0.65;
            d[SLIDE][POS_B + 3] = 0.26;
            d[SLIDE][ENV2] = 0.17;
            d[0][POS_B + 1] = 0.048 / 48.;
        }
        Pickup(drive) => {
            // Pinch off the pick noise independently of the string's decay.
            p.design.amp_routing.targets[3] = AmpTarget::OscC;
            p.design.amp_routing.ops[3] = AmpOp::Multiply;
            k[ADSR[3] + 1] = ms(235.);
            k[DRIVE_A] = drive;
            k[DRIVE_A + 1] = 0.26;
            d[pick][POS_A + 1] = 0.024;
            d[PRESSURE][DRIVE_A] = 0.23;
            d[SLIDE][MODE] = 0.29;
        }
        Partial(index) => {
            d[pick][NETWORK + 2] = index;
            *p.design.modifiers.get_mut(pick, NETWORK + 2) = 4; // scale by velocity
            d[SLIDE][NETWORK + 1] = 0.34;
            d[PRESSURE][NETWORK + 2] = 0.18;
        }
        Reed(stretch) => {
            k[additive(0) + 1] = stretch;
            k[additive(0) + 6] = 0.12;
            d[PRESSURE][additive(0) + 6] = 0.32;
            d[SLIDE][additive(0) + 3] = -0.24;
        }
        Ladder(sweep) => {
            k[TONE] = Program::core(crate::studio::CORE_CASCADE_24);
            k[RES] = 0.43;
            k[MIX] = 0.19;
            d[AMP_SOURCES[1]][CUTOFF] = sweep;
            d[SLIDE][RES] = 0.29;
        }
        Sync(depth) => {
            // A resets to B. The pick initially pulls the slave sharp.
            k[SYNC_DEPTH] = depth;
            d[pick][POS_A + 1] = 0.28;
            d[SLIDE][POS_A + 1] = 0.21;
            d[PRESSURE][SYNC_DEPTH] = 0.28;
        }
        Sidebands(ring) => {
            k[MATRIX_RING + 1] = ring;
            d[pick][MATRIX_FM + 2] = 0.29;
            d[SLIDE][MATRIX_RING + 1] = 0.34;
            d[PRESSURE][MATRIX_FM + 1] = 0.23;
        }
        Drift(width) => {
            k[stack(0)] = 1. / 3.;
            k[stack(0) + 1] = width;
            k[stack(0) + 2] = 0.81;
            d[0][POS_B + 3] = 0.29;
            d[SLIDE][stack(0) + 1] = 0.23;
        }
        Clock(div) => {
            p.design.lfos[0].division = div;
            k[RATE_1 + 1] = 1.;
            d[0][POS_A + 4] = 0.62 * k[POS_A + 4];
            d[0][POS_B + 4] = -0.74 * k[POS_B + 4];
            d[0][CUTOFF] = 0.11;
            d[SLIDE][ADSR[2] + 1] = 0.21;
        }
        Reflections(time) => {
            gesture::delay(k, time, 0.39, 0.24);
            d[1][POS_A + 3] = 0.18;
            d[SLIDE][POS_C + 4] = 0.14;
        }
    }
}

pub(super) fn original(p: &mut Program, index: usize) {
    scenes(p, super::SHIPPED[index], originals::variations(index));
}

fn scenes(p: &mut Program, preset: ShippedPreset, variations: [Gesture; 4]) {
    // Use the same performance controls on the new and existing Tableau
    // plucks. The classic synth banks retain their own macro assignments.
    let d = &mut p.live.depth;
    d[9..13].fill([0.; N]);
    d[9][CUTOFF] = 0.21;
    d[10][MIX] = 0.32;
    for a in ADSR {
        d[11][a + 1] = 0.12;
        d[11][a + 3] = 0.15;
    }
    d[12][POS_A + 3] = -0.19;
    d[12][POS_B + 3] = 0.27;
    d[12][POS_C + 3] = 0.18;
    for (slot, label) in preset.scenes.into_iter().enumerate() {
        let mut scene = *p.live;
        if slot > 0 {
            variations[slot - 1].apply(&mut scene);
        }
        p.bank.save(slot, &scene);
        p.bank.slots[slot].as_mut().unwrap().name = label.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        morph::connection,
        program::{BRASS_START, PLUCK_START, SHIPPED},
    };

    #[test]
    fn pluck_articulations() {
        assert_eq!(COUNT, 80);
        let mut total = 0;
        for (i, preset) in SHIPPED.iter().enumerate() {
            if !preset.tags.contains(&"Pluck") {
                assert!(!(PLUCK_START..BRASS_START).contains(&i));
                continue;
            }
            total += 1;
            let p = Program::shipped(i);
            let name = preset.name;
            assert_eq!(p.routes[connection(4, 3)].depth, 1., "{name}");
            assert!(p.valid(), "{name}");
            for slot in 0..SLOTS.len() {
                let scene = p.bank.scene(slot).unwrap();
                for prev in 0..slot {
                    assert_ne!(
                        p.bank.scene(prev).unwrap(),
                        scene,
                        "{name} repeats {prev} in {slot}"
                    );
                }
                if (PLUCK_START..BRASS_START).contains(&i) {
                    assert!(p.live.knobs[crate::patch::AMP_LINK] == 0., "{name}");
                    for a in ADSR {
                        assert_eq!(scene.knobs[a + 2], 0., "{name} sustains in {slot}");
                    }
                    for source in [3, PRESSURE, SLIDE, 9, 10, 11, 12] {
                        assert!(
                            scene.depth[source].iter().any(|&v| v != 0.),
                            "{name} missing {} in {slot}",
                            SOURCES[source]
                        );
                    }
                }
            }
        }
        assert_eq!(total, 168);
    }
}
