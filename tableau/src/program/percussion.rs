//! Three independently damped layers per instrument. Scene edits happen in
//! the same units as the voice design, before applying the measured trim.
use super::{
    preset,
    struck::{self, ms, strike},
    Program, ShippedPreset,
};
use crate::{assets::Source, effects::REVERB, morph::connection, patch::*};

mod kit;
mod mallets;
mod objects;
mod skins;

struct Family {
    presets: &'static [ShippedPreset],
    voice: fn(&mut Program, usize),
    vary: fn(usize, usize, &mut Patch),
}

const FAMILIES: &[Family] = &[
    Family {
        presets: &skins::PRESETS,
        voice: skins::voice,
        vary: skins::vary,
    },
    Family {
        presets: &kit::PRESETS,
        voice: kit::voice,
        vary: kit::vary,
    },
    Family {
        presets: &mallets::PRESETS,
        voice: mallets::voice,
        vary: mallets::vary,
    },
    Family {
        presets: &objects::PRESETS,
        voice: objects::voice,
        vary: objects::vary,
    },
];

pub(super) const COUNT: usize =
    skins::PRESETS.len() + kit::PRESETS.len() + mallets::PRESETS.len() + objects::PRESETS.len();

pub(super) const fn entry(i: usize) -> ShippedPreset {
    let (family, local) = locate(i);
    family.presets[local]
}

const fn locate(mut index: usize) -> (&'static Family, usize) {
    let mut family = 0;
    while index >= FAMILIES[family].presets.len() {
        index -= FAMILIES[family].presets.len();
        family += 1;
    }
    (&FAMILIES[family], index)
}

// Strongest 50 ms across C3, C4 and C5 at velocity 0.85, in family order.
#[rustfmt::skip]
const GAIN: [f32; COUNT] = [
    0.826, 0.685, 0.790, 0.998, 0.732, 0.814, 0.787, 0.740, 0.775, 0.811,
    0.942, 0.714, 0.651, 0.701, 0.640, 0.823, 0.648, 0.793, 0.610, 0.610,
    1.206, 1.296, 2.208, 1.376, 0.815, 1.372, 1.392, 1.012, 4.587, 3.412,
    5.105, 5.029, 3.416, 2.323, 1.803, 3.741, 1.380, 1.123, 1.484, 1.225,
    0.686, 1.046, 0.670, 0.848, 0.719, 0.583, 0.802, 0.759, 0.893, 0.781,
    0.709, 0.682, 0.661, 0.748, 1.051, 0.764, 0.746, 0.608, 0.750, 0.674,
    0.932, 1.117, 1.538, 1.193, 1.716, 4.050, 3.577, 1.303, 3.577, 2.858,
    1.726, 2.639, 0.929, 0.828, 1.009, 0.944, 0.998, 3.062, 1.294, 0.863,
    3.550,
];

pub(super) fn build(p: &mut Program, index: usize) {
    let (family, i) = locate(index);
    (family.voice)(p, i);
    // Coupled dual resonators on mallets with active Body & probabilistic droplets on foley percussion.
    let name = entry(index).name;
    if p.live.knobs[BODY] > 0. {
        match name {
            "Concert Marimba" | "Boxwood Xylophone" | "Gourd Balafon" => {
                p.design.body_topology = crate::studio::BodyTopology::Serial;
                p.live.knobs[BODY_B_MATERIAL] = 0.; // Wood resonance chamber
                p.live.knobs[BODY_B_TUNE] = 0.25; // -12 st
                p.live.knobs[BODY_COUPLING] = 0.42;
            }
            "Bamboo Calung" | "Stone Chimes" => {
                p.design.body_topology = crate::studio::BodyTopology::Parallel;
                p.live.knobs[BODY_B_MATERIAL] = 1. / 6.; // Glass shimmer overtones
                p.live.knobs[BODY_B_TUNE] = 0.75; // +12 st
                p.live.knobs[BODY_COUPLING] = 0.40;
            }
            _ => {}
        }
    }
    if matches!(name, "Rainstick" | "Leaking Tap") {
        let k = &mut p.live.knobs;
        k[BODY] = 0.18;
        k[225] = if name == "Rainstick" { 0. } else { 1. / 6. }; // Wood vs Glass droplet
        k[226] = 0.50;
        k[228] = 0.32;
        k[229] = 0.42;
        p.design.prob_excite = crate::prob_excite::Config {
            enabled: true,
            target: crate::prob_excite::Target::Resonator,
            rate_hz: if name == "Rainstick" { 4.5 } else { 2.2 },
            probability: 0.65,
            regularity: 0.15,
            pressure_drive: 0.72,
            velocity_weight: 0.60,
            chord_scale: 0.45,
            slide_quantize: 0.20,
        };
    }
    // A quick cue change keeps the next attack intact. The mod wheel
    // blends the current stroke into scene 4 without changing cues.
    p.fade = 0.04;
    p.routes[connection(4, 3)].depth = 1.;
    let mut gain = GAIN[index];
    // Narrow noise bands need more gain than the oscillator faders allow.
    // At half drive the clip curve gives 3x below the clipping point.
    if gain > 1.75 {
        for j in [0, 1] {
            p.live.knobs[FILTER_TONES[j] + 2] = 0.5;
            p.design.filter_post_drive[j] = true;
        }
        gain /= 3.;
    }
    for (slot, name) in entry(index).scenes.into_iter().enumerate() {
        let mut sound = *p.live;
        if slot != 0 {
            (family.vary)(i, slot, &mut sound);
        }
        macros(&mut sound);
        mix(&mut sound, [gain; 3]);
        scale(&mut sound, AUX, gain);
        p.bank.save(slot, &sound);
        p.bank.slots[slot].as_mut().unwrap().name = name.into();
    }
    *p.live = *p.bank.scene(0).unwrap();
}

// The same four gestures work through a morph, even between very different
// articulations. Spread leaves the first layer (often the fundamental) alone.
fn macros(sound: &mut Patch) {
    let d = &mut sound.depth;
    for a in ADSR {
        d[9][a] = 0.19;
        d[10][a + 1] = 0.12;
        d[10][a + 3] = 0.12;
    }
    d[11][MIX] = 0.29;
    let spread = if sound.knobs[POS_B + 3] > sound.knobs[POS_C + 3] {
        0.34
    } else {
        -0.34
    };
    d[12][POS_B + 3] = spread;
    d[12][POS_C + 3] = -spread;
}

fn scale(sound: &mut Patch, key: usize, gain: f32) {
    // A fully open layer must still close completely between strikes.
    let gain = if sound.knobs[key] * gain > 1. {
        sound.knobs[key].recip()
    } else {
        gain
    };
    sound.knobs[key] *= gain;
    for row in &mut sound.depth {
        row[key] *= gain;
    }
}

// A one-shot LFO dips between successive hand or stick contacts. Times are
// fractions of the gesture so scenes can stretch a roll without losing its feel.
fn contacts(p: &mut Program, times: &[f32]) {
    use crate::modulation::Point;
    let shape = &mut p.design.lfos[0];
    shape.custom = true;
    shape.mode = 2;
    shape.count = times.len() * 2 + 1;
    for (j, &x) in times.iter().enumerate() {
        let end = times.get(j + 1).copied().unwrap_or(1.);
        shape.points[2 * j] = Point {
            x,
            y: 0.,
            bend: -0.9,
        };
        shape.points[2 * j + 1] = Point {
            x: end - 0.035,
            y: -1.,
            bend: 0.,
        };
    }
    shape.points[shape.count - 1] = Point {
        x: 1.,
        y: -1.,
        bend: 0.,
    };
}

fn contact_rate(duration_ms: f32) -> f32 {
    (1000. / duration_ms / rate(0.)).log2() / 9.
}

fn mix(sound: &mut Patch, gains: [f32; 3]) {
    for (pos, gain) in POSITIONS.into_iter().zip(gains) {
        scale(sound, pos + 4, gain);
    }
}

fn decays(sound: &mut Patch, times: [f32; 3]) {
    for (a, time) in ADSR.into_iter().zip(times) {
        sound.knobs[a + 1] = ms(time);
        sound.knobs[a + 3] = sound.knobs[a + 3].min(ms(time));
    }
}

fn room(sound: &mut Patch, size: f32, wet: f32) {
    let r = effect(REVERB);
    sound.knobs[r..r + STRIDE].copy_from_slice(&[
        size,
        0.2 + size * 0.56,
        0.57,
        0.92,
        0.13 * size,
        wet,
        1.,
    ]);
}

fn echo(sound: &mut Patch, time: f32, feedback: f32, wet: f32) {
    struck::echo(&mut sound.knobs, time, feedback, wet);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::PERCUSSION_START;

    #[test]
    fn percussion_articulations() {
        assert_eq!(COUNT, 81);
        for i in 0..COUNT {
            let preset = entry(i);
            let p = Program::shipped(PERCUSSION_START + i);
            let name = preset.name;
            assert_eq!(p.setup.name, name);
            assert!(preset.tags.contains(&"Percussion"), "{name}");
            assert!(p.design.split_envelopes && p.valid(), "{name}");
            assert_eq!(p.routes[connection(4, 3)].depth, 1., "{name}");
            for slot in 0..SLOTS.len() {
                let s = p.bank.scene(slot).unwrap();
                for start in ADSR {
                    assert_eq!(s.knobs[start + 2], 0., "{name} sustains in {slot}");
                }
                for source in [3, PRESSURE, SLIDE, 9, 10, 11, 12] {
                    assert!(
                        s.depth[source].iter().any(|&v| v != 0.),
                        "{name} missing {} in {slot}",
                        SOURCES[source]
                    );
                }
            }
        }
    }
}
