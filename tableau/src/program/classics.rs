//! Keep the order of the library and the corresponding builders together.
use super::{oberheim, Program, ShippedPreset};
use crate::patch::*;

mod cs80;
mod dx7;
mod juno;
mod jupiter;
mod model_d;
mod prophet;

struct Collection {
    presets: &'static [ShippedPreset],
    build: fn(&mut Program, usize),
}

const BANKS: &[Collection] = &[
    Collection {
        presets: &oberheim::PRESETS,
        build: oberheim::build,
    },
    Collection {
        presets: &model_d::PRESETS,
        build: model_d::build,
    },
    Collection {
        presets: &juno::PRESETS,
        build: juno::build,
    },
    Collection {
        presets: &dx7::PRESETS,
        build: dx7::build,
    },
    Collection {
        presets: &prophet::PRESETS,
        build: prophet::build,
    },
    Collection {
        presets: &jupiter::PRESETS,
        build: jupiter::build,
    },
    Collection {
        presets: &cs80::PRESETS,
        build: cs80::build,
    },
];

pub(super) const COUNT: usize = {
    let mut n = 0;
    let mut i = 0;
    while i < BANKS.len() {
        n += BANKS[i].presets.len();
        i += 1;
    }
    n
};

const fn locate(mut i: usize) -> (&'static Collection, usize) {
    let mut bank = 0;
    while i >= BANKS[bank].presets.len() {
        i -= BANKS[bank].presets.len();
        bank += 1;
    }
    (&BANKS[bank], i)
}

pub(super) const fn entry(i: usize) -> ShippedPreset {
    let (bank, index) = locate(i);
    bank.presets[index]
}

pub(super) fn build(p: &mut Program, i: usize) {
    let (bank, index) = locate(i);
    (bank.build)(p, index);
}

// Envelope times in milliseconds, sustain as a fraction of peak.
pub(super) fn envelope([a, d, s, r]: [f32; 4]) -> [f32; 4] {
    let ms = |v: f32| (v / (1000. * seconds(0.))).log2() / 12.;
    [ms(a), ms(d), s, ms(r)]
}

// Calibrate once, then derive all variations from the same live sound.
pub(super) fn finish(
    p: &mut Program,
    preset: ShippedPreset,
    gain: f32,
    vary: impl Fn(usize, &mut Patch),
) {
    super::envelopes::layers(&mut p.live.knobs, preset);
    finish_layers(p, preset, gain, |slot, scene| {
        vary(slot, scene);
        super::envelopes::layers(&mut scene.knobs, preset);
    });
}

// The DX7 operators and both CS-80 ranks have their own authored contours.
fn finish_layers(
    p: &mut Program,
    preset: ShippedPreset,
    gain: f32,
    vary: impl Fn(usize, &mut Patch),
) {
    let vintage = match preset.name {
        "Xa Brass Ensemble" | "Concert Horns" | "Cello Division" | "Four Pole Strings" => {
            Some([0.30, 0.38, 0.35, 0.12, 0.22, 0.28])
        }
        "Tape Choir" => Some([0.32, 0.38, 0.36, 0.38, 0.28, 0.30]),
        "Five Voice Brass" | "Sawtooth Choir" | "Spun Silk" | "Ten Saw Bass" => {
            Some([0.28, 0.35, 0.32, 0.10, 0.20, 0.26])
        }
        "Brass Horizon" | "Pressure Viola" | "Silver Bows" | "Midnight Estuary" => {
            Some([0.34, 0.40, 0.34, 0.14, 0.22, 0.28])
        }
        "Six Voice Strings" | "Pulse Blanket" | "June Brass" => {
            Some([0.24, 0.30, 0.36, 0.12, 0.22, 0.26])
        }
        "Slow Polaroid" => Some([0.28, 0.32, 0.38, 0.26, 0.30, 0.34]),
        "Opening Fanfare" | "Parade Strings" | "Paper Lanterns" | "Heliotrope" => {
            Some([0.26, 0.32, 0.30, 0.10, 0.20, 0.25])
        }
        "Walnut Bass" | "Three Saw Bass" | "Velvet Portamento" => {
            Some([0.24, 0.30, 0.40, 0.08, 0.22, 0.26])
        }
        _ => None,
    };
    if let Some(params) = vintage {
        let b = effect(crate::effects::VINTAGE);
        p.live.knobs[b..b + 6].copy_from_slice(&params);
        p.live.knobs[b + crate::effects::POWER] = 1.;
    }
    p.trim_layers(gain);
    p.live.knobs[AUX] = (p.live.knobs[AUX] * gain).min(1.);
    for row in &mut p.live.depth {
        row[AUX] *= gain;
    }
    for (slot, name) in preset.scenes.into_iter().enumerate() {
        let mut scene = *p.live;
        if slot != 0 {
            vary(slot, &mut scene);
        }
        p.bank.save(slot, &scene);
        p.bank.slots[slot].as_mut().unwrap().name = name.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::OB_START;

    #[test]
    fn classic_banks_are_synthesized_and_grouped() {
        let mut offset = OB_START;
        let mut names = std::collections::HashSet::new();
        for bank in BANKS {
            let name = bank.presets[0].bank;
            assert!(names.insert(name), "duplicate bank {name}");
            assert_eq!(bank.presets.len(), 20, "{name}");
            for preset in bank.presets {
                assert_eq!(preset.bank, name);
                let p = Program::shipped(offset);
                assert_eq!(p.setup.name, preset.name);
                assert!(
                    p.library.clips.iter().all(Option::is_none),
                    "{}",
                    preset.name
                );
                assert!(
                    p.library.engines.iter().all(|k| k.cyclic()),
                    "{}",
                    preset.name
                );
                offset += 1;
            }
        }
    }

    #[test]
    #[ignore = "audition and compare all five scenes of each classic synth preset"]
    fn classic_bank_scenes_render() {
        let mut engine = crate::engine::Engine::new(48000.);
        for i in 0..COUNT {
            let preset = entry(i);
            let p = Program::shipped(OB_START + i);
            let mut renders = Vec::new();
            for (slot, scene) in preset.scenes.into_iter().enumerate() {
                engine.reset();
                engine.set_performance(p.setup.performance());
                engine.settings.design = *p.design;
                engine.settings.macros = p.macros;
                engine.configure(
                    &p.bank,
                    *p.live,
                    FIRST + slot,
                    0.,
                    p.morph,
                    std::array::from_fn(|j| p.routes[j]),
                );
                engine.select_structure(&p.library);
                engine.note_on(1, 60, 0.9, None);
                let mut peak = 0f32;
                let mut audio = Vec::with_capacity(60000);
                let mut capture = |_: usize, pair: [f32; 2]| {
                    for x in pair {
                        assert!(x.is_finite(), "{} / {scene}", preset.name);
                        peak = peak.max(x.abs());
                    }
                    audio.push(pair);
                };
                engine.render(&p.library, 0..48000, &mut capture);
                // Check macro-only differences as well as release and legato glide.
                // For example, Metro Sub starts dry until Macro 3 brings in J Chorus.
                engine.settings.macros = [0.45; 4];
                let next = if p.setup.priority == crate::performance::Priority::Low {
                    53
                } else {
                    67
                };
                engine.note_on(2, next, 0.75, None);
                engine.render(&p.library, 48000..54000, &mut capture);
                engine.note_off(1, 60, None, false);
                engine.note_off(2, next, None, false);
                engine.render(&p.library, 54000..60000, &mut capture);
                assert!(
                    (0.001..0.95).contains(&peak),
                    "{} / {scene} peaked at {peak}",
                    preset.name
                );
                assert!(
                    !renders.contains(&audio),
                    "{} / {scene} repeats an earlier scene",
                    preset.name
                );
                renders.push(audio);
            }
        }
    }
}
