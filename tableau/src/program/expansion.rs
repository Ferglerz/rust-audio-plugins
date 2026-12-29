//! 300-preset expansion across 10 curated factory banks:
//! - Iconic Gear: TB-303 & MS-20, SH-101/Arp/Buchla, PPG/Fairlight/CZ, Drawbar/String/Tape
//! - Famous Sounds: Cinema & Score, Club & Record Icons
//! - Time-Domain Concepts: Micro & Transients, Tectonic & Longform
//! - Modulator & Experimental Showcases: Modulator Lab, Alchemy & Strange
use super::{Program, ShippedPreset};

mod acid_ms;
mod alchemy;
mod cinema;
mod club_icons;
mod digital_vintage;
mod earth_foley;
mod electromech;
mod helpers;
mod longform;
mod micro_time;
mod mod_lab;
mod west_coast;

struct BankDef {
    presets: &'static [ShippedPreset],
    build: fn(&mut Program, usize),
}

const BANKS: &[BankDef] = &[
    BankDef { presets: &acid_ms::PRESETS, build: acid_ms::build },
    BankDef { presets: &west_coast::PRESETS, build: west_coast::build },
    BankDef { presets: &digital_vintage::PRESETS, build: digital_vintage::build },
    BankDef { presets: &electromech::PRESETS, build: electromech::build },
    BankDef { presets: &cinema::PRESETS, build: cinema::build },
    BankDef { presets: &club_icons::PRESETS, build: club_icons::build },
    BankDef { presets: &micro_time::PRESETS, build: micro_time::build },
    BankDef { presets: &longform::PRESETS, build: longform::build },
    BankDef { presets: &mod_lab::PRESETS, build: mod_lab::build },
    BankDef { presets: &alchemy::PRESETS, build: alchemy::build },
    BankDef { presets: &earth_foley::PRESETS, build: earth_foley::build },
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

const fn locate(mut i: usize) -> (&'static BankDef, usize) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        engine::Engine,
        patch::*,
        program::EXPANSION_START,
    };

    #[test]
    fn expansion_has_300_presets_and_heavy_underutilized_modulator_coverage() {
        assert_eq!(COUNT, 350);
        let underutilized = [
            helpers::ENV6,
            helpers::ENV7,
            helpers::ENV8,
            PITCH_WHEEL,
            GLIDE_VELOCITY,
            CHORD_SIZE,
            CHORD_SPAN,
            GAIN_REDUCTION,
            STRIKE_SOURCE,
            KEY_SOURCE,
            7, // Sample hold
            8, // Smooth
        ];
        let mut with_underutilized = 0usize;
        for i in 0..COUNT {
            let p = Program::shipped(EXPANSION_START + i);
            assert!(p.valid(), "{}", p.setup.name);
            let uses_source = underutilized.iter().any(|&s| {
                p.live.depth[s].iter().any(|&d| d != 0.)
                    || (0..SLOTS.len()).any(|slot| {
                        p.routes[crate::morph::connection(s, slot)].active()
                    })
            });
            let uses_advanced = p.live.knobs[AUDIO] > 0.
                || p.live.knobs[AUDIO + 1] > 0.
                || p.live.knobs[MATH] > 0.
                || p.live.knobs[MATH + 7] > 0.
                || p.design.timing.0[0].key != 0
                || p.design.generators.iter().any(|g| g.mode != 0);
            if uses_source || uses_advanced {
                with_underutilized += 1;
            }
        }
        assert!(
            with_underutilized >= 30,
            "Only {with_underutilized} expansion presets use underutilized modulators"
        );
    }

    #[test]
    #[ignore = "measure exact calibration gains and audit dynamics of all 300 expansion presets"]
    fn calibrate_and_audit_expansion() {
        let mut engine = Engine::new(48000.);
        let mut bank_idx = 0;
        let mut local = 0;
        let mut out_of_range = Vec::new();
        for i in 0..COUNT {
            let preset = entry(i);
            let p = Program::shipped(EXPANSION_START + i);
            let name = preset.name;
            let mut energy = 0.0_f32;
            let mut peak = 0.0_f32;
            let mut reference = Vec::new();
            for note in [48, 60, 72] {
                engine.reset();
                engine.set_performance(p.setup.performance());
                engine.settings.design = *p.design;
                engine.settings.macros = p.macros;
                engine.configure(
                    &p.bank,
                    *p.live,
                    p.cue,
                    0.,
                    p.morph,
                    std::array::from_fn(|j| p.routes[j]),
                );
                engine.select_structure(&p.library);
                engine.note_on(1, note, 0.85, None);
                let mut best = 0.0_f32;
                let mut win = 0.0_f32;
                let frames = if preset.tags.contains(&"Deep") { 120000 } else { 19200 };
                engine.render(&p.library, 0..frames, |frame, pair| {
                    for x in pair {
                        assert!(x.is_finite(), "{name}");
                        peak = peak.max(x.abs());
                        win += x * x;
                        reference.push(x);
                    }
                    if frame % 2400 == 2399 {
                        best = best.max(win);
                        win = 0.;
                    }
                });
                energy += best;
            }
            let rms = 10. * (energy / (3. * 2400. * 2.)).max(1e-12).log10();
            // Target -30.5 dBFS cleanly inside [-37, -24] with plenty of headroom!
            let mult = 10f32.powf((-30.5 - rms) / 20.).clamp(0.15, 6.0);
            println!("CAL {bank_idx} {local} {rms:6.2} {peak:.4} {mult:.3} {name}");
            let (lo, hi) = if preset.tags.contains(&"Deep") { (-39.0, -23.0) } else { (-37.0, -24.0) };
            if peak >= 0.95 || !(lo..=hi).contains(&rms) {
                out_of_range.push(format!("{name}: rms={rms:.2}, peak={peak:.3}, mult={mult:.3}"));
            }
            local += 1;
            if local == BANKS[bank_idx].presets.len() {
                bank_idx += 1;
                local = 0;
            }
        }
        assert!(out_of_range.is_empty(), "Out of range ({}): {:?}", out_of_range.len(), &out_of_range[..out_of_range.len().min(20)]);
    }

    #[test]
    #[ignore = "audit all 1500 expansion scenes for distinctness, headroom and level"]
    fn audit_expansion_scenes() {
        let mut engine = Engine::new(48000.);
        let mut failures = Vec::new();
        for i in 0..COUNT {
            let preset = entry(i);
            let mut p = Program::shipped(EXPANSION_START + i);
            // Audition each individual scene directly (Orbit continuously morphs across all 5 scenes).
            p.live.knobs[199] = 0.;
            for slot in p.bank.slots.iter_mut().flatten() {
                slot.sound.knobs[199] = 0.;
            }
            let name = preset.name;
            let deep = preset.tags.contains(&"Deep");
            let frames = if deep { 120000 } else { 48000 };
            let mut previous: Vec<Vec<f32>> = Vec::new();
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
                let mut audio = Vec::with_capacity(frames * 2);
                let mut peak = 0f32;
                engine.render(&p.library, 0..frames, |_, pair| {
                    for sample in pair {
                        assert!(sample.is_finite(), "{name} / {scene}");
                        peak = peak.max(sample.abs());
                        audio.push(sample);
                    }
                });
                let best = audio
                    .chunks_exact(4800)
                    .map(|w| w.iter().map(|x| x * x).sum::<f32>())
                    .fold(0., f32::max);
                let db = 10. * (best / 4800.).max(1e-12).log10();
                let norm = audio.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-12);
                for sample in &mut audio {
                    *sample /= norm;
                }
                let nearest = previous
                    .iter()
                    .map(|other| {
                        audio
                            .iter()
                            .zip(other)
                            .map(|(x, y)| (x - y).powi(2))
                            .sum::<f32>()
                    })
                    .fold(2., f32::min);
                let lo = if deep { -44. } else { -40. };
                if peak >= 0.95 || !(lo..-20.).contains(&db) || nearest <= 0.01 {
                    failures.push(format!(
                        "{i} {name} / {scene}: peak {peak:.3}, {db:.2} dBFS, nearest {nearest:.4}"
                    ));
                }
                previous.push(audio);
            }
        }
        assert!(
            failures.is_empty(),
            "Scene failures ({}): {:?}",
            failures.len(),
            &failures
        );
    }

    #[test]
    #[ignore = "calibrate and audit the 50 Earth, Concrete & Foley presets"]
    fn calibrate_and_audit_earth_foley() {
        let mut engine = Engine::new(48000.);
        let start = COUNT - earth_foley::PRESETS.len();
        let mut out_of_range = Vec::new();
        for local in 0..earth_foley::PRESETS.len() {
            let preset = entry(start + local);
            let p = Program::shipped(EXPANSION_START + start + local);
            let name = preset.name;
            let mut energy = 0.0_f32;
            let mut peak = 0.0_f32;
            for note in [48, 60, 72] {
                engine.reset();
                engine.set_performance(p.setup.performance());
                engine.settings.design = *p.design;
                engine.settings.macros = p.macros;
                engine.configure(
                    &p.bank,
                    *p.live,
                    p.cue,
                    0.,
                    p.morph,
                    std::array::from_fn(|j| p.routes[j]),
                );
                engine.select_structure(&p.library);
                engine.note_on(1, note, 0.85, None);
                let mut best = 0.0_f32;
                let mut win = 0.0_f32;
                let frames = if preset.tags.contains(&"Deep") { 120000 } else { 19200 };
                engine.render(&p.library, 0..frames, |frame, pair| {
                    for x in pair {
                        assert!(x.is_finite(), "{name}");
                        peak = peak.max(x.abs());
                        win += x * x;
                    }
                    if frame % 2400 == 2399 {
                        best = best.max(win);
                        win = 0.;
                    }
                });
                energy += best;
            }
            let rms = 10. * (energy / (3. * 2400. * 2.)).max(1e-12).log10();
            let mult = 10f32.powf((-30.5 - rms) / 20.).clamp(0.15, 6.0);
            println!("ECAL {local} {rms:6.2} {peak:.4} {mult:.3} {name}");
            let (lo, hi) = if preset.tags.contains(&"Deep") { (-39.0, -23.0) } else { (-37.0, -24.0) };
            if peak >= 0.95 || !(lo..=hi).contains(&rms) {
                out_of_range.push(format!("{local} {name}: rms={rms:.2}, peak={peak:.3}, mult={mult:.3}"));
            }
        }
        assert!(out_of_range.is_empty(), "Out of range ({}): {:?}", out_of_range.len(), &out_of_range);
    }

    #[test]
    #[ignore = "audit all 250 Earth, Concrete & Foley scenes and MPE dynamics"]
    fn audit_earth_foley_scenes_and_mpe() {
        let mut engine = Engine::new(48000.);
        let start = COUNT - earth_foley::PRESETS.len();
        let mut scene_failures = Vec::new();
        let mut mpe_failures = Vec::new();
        for local in 0..earth_foley::PRESETS.len() {
            let preset = entry(start + local);
            let mut p = Program::shipped(EXPANSION_START + start + local);
            let name = preset.name;
            let deep = preset.tags.contains(&"Deep");
            // 1. MPE Pressure & Slide check (non-Deep)
            if !deep {
                let mut reference = Vec::new();
                for (pressure, slide) in [(0., 0.), (0.85, 0.), (0., 0.85), (0.85, 0.85)] {
                    let mut energy = 0.;
                    let mut peak = 0f32;
                    let mut audio = Vec::new();
                    for note in [48, 60, 72] {
                        engine.reset();
                        engine.set_performance(p.setup.performance());
                        engine.settings.design = *p.design;
                        engine.settings.macros = p.macros;
                        engine.configure(&p.bank, *p.live, p.cue, 0., p.morph, std::array::from_fn(|j| p.routes[j]));
                        engine.select_structure(&p.library);
                        engine.note_on(1, note, 0.85, None);
                        engine.pressure(1, pressure);
                        engine.cc(1, 74, slide);
                        let mut best = 0f32;
                        let mut window = 0.;
                        engine.render(&p.library, 0..19200, |frame, pair| {
                            for x in pair {
                                assert!(x.is_finite(), "{name}");
                                peak = peak.max(x.abs());
                                window += x * x;
                                audio.push(x);
                            }
                            if frame % 2400 == 2399 {
                                best = best.max(window);
                                window = 0.;
                            }
                        });
                        energy += best;
                    }
                    let rms = 10. * (energy / (3. * 2400. * 2.)).max(1e-12).log10();
                    if peak >= 0.95 {
                        mpe_failures.push(format!("{local} {name} peaked {peak:.3}"));
                    }
                    if pressure == 0. && slide == 0. {
                        if !(-37.0..=-24.0).contains(&rms) {
                            mpe_failures.push(format!("{local} {name} rms {rms:.2}"));
                        }
                        reference = audio;
                    } else {
                        let diff: f32 = audio.iter().zip(&reference).map(|(x, y)| (x - y).powi(2)).sum();
                        let power: f32 = reference.iter().map(|x| x * x).sum();
                        if diff <= 0.001 * power || rms <= -43. {
                            mpe_failures.push(format!("{local} {name} pressure {pressure}, slide {slide} (rms {rms:.2})"));
                        }
                    }
                }
            }
            // 2. All 5 scenes check
            p.live.knobs[199] = 0.;
            for slot in p.bank.slots.iter_mut().flatten() {
                slot.sound.knobs[199] = 0.;
            }
            let frames = if deep { 120000 } else { 48000 };
            let mut previous: Vec<Vec<f32>> = Vec::new();
            for (slot, scene) in preset.scenes.into_iter().enumerate() {
                engine.reset();
                engine.set_performance(p.setup.performance());
                engine.settings.design = *p.design;
                engine.settings.macros = p.macros;
                engine.configure(&p.bank, *p.live, FIRST + slot, 0., p.morph, std::array::from_fn(|j| p.routes[j]));
                engine.select_structure(&p.library);
                engine.note_on(1, 60, 0.9, None);
                let mut audio = Vec::with_capacity(frames * 2);
                let mut peak = 0f32;
                engine.render(&p.library, 0..frames, |_, pair| {
                    for sample in pair {
                        assert!(sample.is_finite(), "{name} / {scene}");
                        peak = peak.max(sample.abs());
                        audio.push(sample);
                    }
                });
                let best = audio.chunks_exact(4800).map(|w| w.iter().map(|x| x * x).sum::<f32>()).fold(0., f32::max);
                let db = 10. * (best / 4800.).max(1e-12).log10();
                let norm = audio.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-12);
                for sample in &mut audio {
                    *sample /= norm;
                }
                let nearest = previous
                    .iter()
                    .map(|other| audio.iter().zip(other).map(|(x, y)| (x - y).powi(2)).sum::<f32>())
                    .fold(2., f32::min);
                let lo = if deep { -44. } else { -40. };
                if peak >= 0.95 || !(lo..-20.).contains(&db) || nearest <= 0.01 {
                    scene_failures.push(format!("{local} {name} / {scene}: peak {peak:.3}, {db:.2} dBFS, nearest {nearest:.4}"));
                }
                previous.push(audio);
            }
        }
        assert!(mpe_failures.is_empty(), "MPE failures ({}): {:?}", mpe_failures.len(), &mpe_failures);
        assert!(scene_failures.is_empty(), "Scene failures ({}): {:?}", scene_failures.len(), &scene_failures);
    }
}
