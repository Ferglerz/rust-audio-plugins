//! Read-only inventory of the factory sounds for the Orbit design review.
use super::planet;
use crate::biosphere;
use crate::{
    patch::SLOTS,
    program::{self, Program, SHIPPED},
};
use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

pub(super) fn audit(dir: &Path) {
    let mut out = BufWriter::new(File::create(dir.join("planet-catalog.csv")).unwrap());
    writeln!(out, "galaxy,preset,scene,slot,volatility,texture,moisture,warmth,brightness,relief,seed,automatic_palette,biosphere,tags\r").unwrap();
    let mut palettes = vec![0usize; planet::PALETTES.len()];
    let mut seeds = BTreeSet::new();
    let mut galaxies = BTreeSet::new();
    let mut single_palette = 0;
    let mut peak = (0., "", String::new());
    for (i, preset) in SHIPPED.iter().enumerate() {
        let program = Program::shipped(i);
        galaxies.insert(preset.bank);
        let tags = program::tags_from_mask(program::shipped_tags(preset.name)).join(" | ");
        let mut used = BTreeSet::new();
        for (slot, scene) in program.bank.slots.iter().enumerate() {
            let Some(scene) = scene else { continue };
            let traits = biosphere::for_scene(scene, slot, &program.design, &program.library);
            let [v, t, m, w, b, r] = [
                traits.volatility,
                traits.texture,
                traits.moisture,
                traits.warmth,
                traits.brightness,
                traits.relief,
            ];
            assert!(
                [v, t, m, w, b, r].iter().all(|x| (0.0..=1.0).contains(x)),
                "{} / {} has invalid planet traits: {traits:?}",
                preset.name,
                scene.name
            );
            let palette = scene.biosphere.expect("factory biosphere") as usize;
            palettes[palette] += 1;
            used.insert(palette);
            seeds.insert(traits.seed);
            if v > peak.0 {
                peak = (v, preset.name, scene.name.clone());
            }
            writeln!(
                out,
                "{},{},{},{},{v:.4},{t:.4},{m:.4},{w:.4},{b:.4},{r:.4},0x{:016x},{},{},{}\r",
                quoted(preset.bank),
                quoted(preset.name),
                quoted(&scene.name),
                slot + 1,
                traits.seed,
                quoted(planet::PALETTES[biosphere::automatic(traits) as usize].name),
                quoted(planet::PALETTES[palette].name),
                quoted(&tags)
            )
            .unwrap();
        }
        single_palette += usize::from(used.len() == 1);
    }
    out.flush().unwrap();
    eprintln!("{} galaxies, {} presets, {}/{} occupied slots, {} distinct seeds, {} single-palette presets",
        galaxies.len(), SHIPPED.len(), palettes.iter().sum::<usize>(),
        SHIPPED.len() * SLOTS.len(), seeds.len(), single_palette);
    let counts = planet::PALETTES
        .iter()
        .zip(palettes)
        .map(|(p, n)| format!("{} {n}", p.name))
        .collect::<Vec<_>>()
        .join(", ");
    eprintln!(
        "{counts}. Peak volatility {:.3} in {} / {}",
        peak.0, peak.1, peak.2
    );
}
