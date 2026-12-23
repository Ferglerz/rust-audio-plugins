//! Editor snapshots and portable, self-contained user presets. PCM and
//! compiled wavetables are immutable and shared between undo steps.
use crate::{
    assets::Library,
    modulation::Design,
    morph::{connection, Route, CONNECTIONS},
    params::Controls,
    patch::*,
    performance::{Mode, Setup},
};
use nih_plug::prelude::Param;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub const FACTORY: [&str; 48] = [
    "Initial sound",
    "Glass current",
    "Velvet bass",
    "Copper keys",
    "Tidal air",
    "Pressure bloom",
    "Orbit lead",
    "Low orbit",
    "Felt sub",
    "Rubber cable",
    "Deep brass",
    "Reed bass",
    "After dark",
    "Neon thread",
    "Silver reed",
    "Arc runner",
    "Violet bend",
    "Narrow fifth",
    "Glass siren",
    "Frost canopy",
    "Quiet weather",
    "Solar veil",
    "Choral haze",
    "North window",
    "Night ferry",
    "Willow keys",
    "Muted copper",
    "Salt piano",
    "Prism tine",
    "Soft mallets",
    "Velour chords",
    "Pine needles",
    "Crystal rain",
    "Bright nylon",
    "Sand harp",
    "Tuned drops",
    "Clockwork",
    "Shifting gears",
    "Radio stars",
    "Distant bells",
    "Wire choir",
    "Pulse train",
    "Ice tunnel",
    "Copper sampler",
    "Granular halo",
    "Sine lattice",
    "Spectral copper",
    "Three engines",
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Program {
    format: u8,
    pub setup: Setup,
    pub live: Patch,
    pub bank: Box<Bank>,
    pub design: Design,
    pub library: Library,
    pub routes: Vec<Route>,
    pub cue: usize,
    pub fade: f32,
    pub morph: [f32; 6],
    pub macros: [f32; 4],
}
impl Program {
    pub fn capture(c: &Controls) -> Self {
        let mut live = c.working();
        for (i, d) in DESTINATIONS.into_iter().zip(c.live.iter()) {
            live.knobs[i] = d.knob.unmodulated_plain_value();
            for (s, r) in d.routes.iter().enumerate() {
                live.depth[s][i] = r.amount.unmodulated_plain_value();
            }
        }
        let routes = c
            .connections
            .iter()
            .map(|r| Route {
                depth: r.depth.unmodulated_plain_value(),
                per_note: r.per_note.unmodulated_plain_value(),
                bipolar: r.bipolar.unmodulated_plain_value(),
                bypass: r.bypass.unmodulated_plain_value(),
            })
            .collect();
        Self {
            format: 2,
            setup: c.setup.read().clone(),
            live,
            bank: Box::new(c.bank.read().clone()),
            design: *c.design.read(),
            library: c.library.read().clone(),
            routes,
            cue: c.cue.unmodulated_plain_value() as usize,
            fade: c.fade.unmodulated_plain_value(),
            morph: std::array::from_fn(|i| c.morph[i].amount.unmodulated_plain_value()),
            macros: std::array::from_fn(|i| c.macros[i].amount.unmodulated_plain_value()),
        }
    }
    pub fn factory(index: usize) -> Self {
        let mut p = Self {
            format: 2,
            setup: Setup {
                name: FACTORY[index].into(),
                ..Default::default()
            },
            bank: Default::default(),
            live: Default::default(),
            library: Default::default(),
            design: Default::default(),
            routes: vec![Route::default(); CONNECTIONS],
            cue: LIVE,
            fade: 0.16,
            morph: [0.; 6],
            macros: [0.; 4],
        };
        if index >= 43 {
            use crate::assets::{Clip, Kind::*};
            p.library.engines = match index {
                43 => [Sample, Table, Table],
                44 => [Granular, Table, Table],
                45 => [Additive, Table, Table],
                46 => [Resynthesis, Table, Table],
                _ => [Granular, Additive, Resynthesis],
            };
            let wav = std::sync::Arc::new(Clip::strike());
            for (j, engine) in p.library.engines.into_iter().enumerate() {
                if engine.file() {
                    p.library.clips[j] = Some(wav.clone())
                }
                let k = &mut p.live.knobs;
                k[POSITIONS[j] + 4] = if j == 0 {
                    0.72
                } else if index == 47 {
                    0.4
                } else {
                    0.
                };
                if engine == Granular {
                    k[grain(j)] = 1.;
                    k[grain(j) + 9] = 0.95;
                    k[grain(j) + 4] = 0.14;
                    p.live.depth[0][grain(j) + 1] = 0.08;
                }
                if engine == Additive {
                    k[additive(j) + 1] = 0.54;
                    p.live.depth[1][additive(j) + 3] = 0.3;
                }
                if engine == Resynthesis {
                    k[scan(j) + 2] = 0.57;
                    k[scan(j) + 3] = 0.4;
                }
            }
        } else if index >= 7 {
            p.voicing(index - 7);
        }
        let k = &mut p.live.knobs;
        let set = match index {
            1 => {
                p.routes[connection(0, 2)].depth = 0.52;
                &[
                    (POS_A, 0.62),
                    (6, 0.75),
                    (46, 0.24),
                    (49, 0.67),
                    (50, 0.09),
                    (96, 1.),
                    (117, 1.),
                    (124, 1.),
                    (RELEASE, 0.69),
                ][..]
            }
            2 => {
                p.setup.mode = Mode::Legato;
                p.live.depth[PRESSURE][CUTOFF] = 0.36;
                &[
                    (1, 0.25),
                    (6, 0.),
                    (POS_A, 0.64),
                    (9, 0.38),
                    (CUTOFF, 0.36),
                    (RES, 0.48),
                    (ATTACK, 0.02),
                    (RELEASE, 0.35),
                    (GLIDE, 0.2),
                    (MIX, 0.35),
                    (138, 1.),
                ]
            }
            3 => {
                p.live.depth[3][DRIVE_A] = 0.32;
                &[
                    (POS_B, 0.79),
                    (ATTACK, 0.05),
                    (SUSTAIN, 0.12),
                    (DECAY, 0.65),
                    (46, 0.31),
                    (43, 0.75),
                    (CUTOFF, 0.47),
                    (124, 1.),
                    (96, 1.),
                ]
            }
            4 => {
                p.design.lfos[0].division = 7;
                p.routes[connection(0, 2)].depth = 0.9;
                &[
                    (ATTACK, 0.63),
                    (RELEASE, 0.76),
                    (49, 0.67),
                    (54, 0.67),
                    (CUTOFF, 0.54),
                    (96, 1.),
                    (103, 1.),
                    (124, 1.),
                    (123, 0.46),
                ]
            }
            5 => {
                p.routes[connection(PRESSURE, 1)] = Route {
                    depth: 1.,
                    per_note: true,
                    ..Default::default()
                };
                p.live.depth[SLIDE][POS_A] = 0.65;
                p.live.depth[SLIDE][CUTOFF] = 0.35;
                &[
                    (CUTOFF, 0.41),
                    (POS_A, 0.19),
                    (ATTACK, 0.2),
                    (124, 1.),
                    (117, 1.),
                ]
            }
            6 => {
                p.setup.mode = Mode::Legato;
                p.routes[connection(SLIDE, 2)] = Route {
                    depth: 0.92,
                    per_note: true,
                    ..Default::default()
                };
                &[
                    (GLIDE, 0.24),
                    (POS_A, 0.69),
                    (49, 0.67),
                    (9, 0.3),
                    (ATTACK, 0.12),
                    (110, 1.),
                    (117, 1.),
                    (124, 1.),
                    (RES, 0.54),
                ]
            }
            _ => &[],
        };
        for &(i, n) in set {
            k[i] = n;
        }
        p.bank.base = p.live;
        p
    }
    // Six families with individual oscillator voicings, articulation and motion.
    // Keep the original seven indices stable for automation and examples.
    fn voicing(&mut self, index: usize) {
        use crate::effects::{CHORUS, DELAY, EQ, PHASER, POWER, REVERB};
        let family = index / 6;
        let color = index % 6;
        let (a, b, interval, resonance, lfo, movement) = [
            (0.55, 0.12, -12., 0.35, 0.27, 0.09),
            (0.05, 0.32, 0., 0.10, 0.18, 0.04),
            (0.72, 0.56, 12., 0.56, 0.42, 0.18),
            (0.47, 0.69, 0., 0.19, 0.32, 0.06),
            (0.28, 0.81, 7., 0.39, 0.36, 0.12),
            (0.88, 0.44, -12., 0.25, 0.15, 0.15),
            (0.42, 0.67, 0., 0.27, 0.48, 0.08),
            (0.25, 0.21, 12., 0.52, 0.4, 0.07),
            (0.70, 0.90, -12., 0.29, 0.56, 0.13),
            (0.85, 0.47, 0., 0.33, 0.42, 0.19),
            (0.51, 0.28, 7., 0.43, 0.31, 0.07),
            (0.17, 0.76, 12., 0.59, 0.29, 0.16),
            (0.65, 0.87, 12., 0.17, 0.19, 0.24),
            (0.27, 0.16, 0., 0.26, 0.11, 0.13),
            (0.41, 0.48, 7., 0.34, 0.22, 0.28),
            (0.73, 0.33, 0., 0.45, 0.30, 0.12),
            (0.12, 0.59, 12., 0.31, 0.13, 0.21),
            (0.56, 0.78, -12., 0.23, 0.17, 0.19),
            (0.22, 0.41, 12., 0.10, 0.36, 0.04),
            (0.61, 0.79, 19., 0.32, 0.42, 0.08),
            (0.39, 0.54, 12., 0.25, 0.17, 0.07),
            (0.09, 0.86, 24., 0.14, 0.22, 0.13),
            (0.18, 0.10, 12., 0.43, 0.25, 0.04),
            (0.50, 0.38, 0., 0.21, 0.36, 0.09),
            (0.31, 0.68, 7., 0.49, 0.40, 0.06),
            (0.06, 0.87, 24., 0.15, 0.53, 0.10),
            (0.60, 0.23, 12., 0.34, 0.24, 0.05),
            (0.78, 0.63, 7., 0.24, 0.19, 0.15),
            (0.16, 0.11, 19., 0.62, 0.48, 0.10),
            (0.84, 0.52, 12., 0.36, 0.61, 0.17),
            (0.69, 0.74, -5., 0.44, 0.61, 0.27),
            (0.28, 0.92, 19., 0.38, 0.70, 0.29),
            (0.08, 0.65, 24., 0.21, 0.27, 0.11),
            (0.49, 0.18, 7., 0.54, 0.13, 0.35),
            (0.81, 0.47, 0., 0.34, 0.47, 0.17),
            (0.16, 0.73, 12., 0.53, 0.18, 0.32),
        ][index];
        let k = &mut self.live.knobs;
        k[POS_A] = a;
        k[POS_B] = b;
        k[1] = if family == 0 { 0.25 } else { 0.5 };
        k[6] = k[1] + interval / 48.;
        k[9] = [0.38, 0.42, 0.58, 0.27, 0.3, 0.44][family];
        k[RES] = resonance;
        k[RATE_1] = lfo;
        self.live.depth[0][POS_A] = movement;
        self.live.depth[4][CUTOFF] = 0.25;
        self.live.depth[PRESSURE][DRIVE_A] = 0.2;
        self.live.depth[9][POS_B] = 0.32;
        self.live.depth[10][RES] = 0.18;
        self.live.depth[11][effect(DELAY) + 5] = 0.3;
        self.live.depth[12][effect(REVERB) + 5] = 0.33;
        self.live.depth[3][CUTOFF] = 0.13;
        let [cut, attack, decay, sustain, release] = [
            [0.32, 0.03, 0.42, 0.65, 0.24],
            [0.57, 0.1, 0.49, 0.76, 0.43],
            [0.43, 0.56, 0.72, 0.83, 0.72],
            [0.49, 0.08, 0.67, 0.24, 0.47],
            [0.44, 0.025, 0.41, 0.02, 0.39],
            [0.55, 0.24, 0.62, 0.41, 0.66],
        ][family];
        k[CUTOFF] = cut + 0.02 * color as f32;
        k[ATTACK..=RELEASE].copy_from_slice(&[attack, decay, sustain, release]);
        k[DECAY] += 0.017 * color as f32;
        k[ENV2..ENV2 + 4].copy_from_slice(&[0.04, decay, 0., release]);
        self.live.depth[5][CUTOFF] = [0.24, 0.13, 0.11, 0.22, 0.38, 0.17][family];
        if family < 2 {
            self.setup.mode = Mode::Legato;
            k[GLIDE] = 0.09 + 0.02 * color as f32;
        }
        k[DRIVE_A + 1] = 0.13 + 0.11 * color as f32;
        k[CURVE_Y] = 0.15 + 0.12 * family as f32;
        if family == 0 {
            k[3] = 0.5;
            k[8] = 0.5;
            k[MIX] = 0.13 + 0.06 * color as f32;
        }
        if family == 2 || family == 1 {
            k[49] = if family == 2 { 0.67 } else { 0.33 };
            k[50] = 0.07 + 0.013 * color as f32;
            k[effect(CHORUS) + POWER] = 1.;
            self.live.depth[1][POS_B] = -0.21;
        }
        if family == 3 || family == 4 {
            k[cross(0)] = 0.025 * (color + 1) as f32;
            self.live.depth[5][cross(0)] = 0.10;
        }
        if family == 5 {
            k[effect(PHASER) + POWER] = 1.;
            let [x, y] = core_axes(0);
            k[TONE + 1] = 0.45;
            k[x] = 0.18 + 0.1 * color as f32;
            k[y] = 0.35;
            self.live.depth[0][x] = 0.15;
            self.live.depth[5][y] = 0.35;
            self.live.depth[SLIDE][CURVE_Y] = 0.32;
            k[cross(0) + 1] = 0.12 + 0.09 * color as f32;
            self.live.depth[7][POS_B] = 0.24;
            self.live.depth[15][MODE] = 0.44;
            self.routes[connection(0, 2)].depth = 0.45;
            self.design.lfos[0].division = 2 + color;
            self.design.lfos[0].stereo = 2;
        }
        for u in [EQ, DELAY, REVERB] {
            k[effect(u) + POWER] = 1.;
        }
        k[effect(EQ)] = if family == 0 { 0.59 } else { 0.45 };
        k[effect(EQ) + 2] = 0.42 + color as f32 * 0.03;
        k[effect(EQ) + 4] = 0.54;
        k[effect(DELAY)] = 0.39 + color as f32 * 0.06;
        k[effect(DELAY) + 5] = [0., 0.20, 0.13, 0.05, 0.22, 0.29][family];
        k[effect(REVERB) + 5] = [0.04, 0.18, 0.37, 0.19, 0.25, 0.34][family];
    }
    fn valid(&self) -> bool {
        fn valid_patch(p: &Patch) -> bool {
            p.knobs.iter().all(|x| (0.0..=1.).contains(x))
                && p.depth.iter().flatten().all(|x| x.abs() <= 1.)
        }
        self.design.pad.count <= 32
            && self
                .design
                .pad
                .path
                .iter()
                .chain(&self.design.pad.nodes)
                .flatten()
                .all(|v| (0. ..=1.).contains(v))
            && self.format == 2
            && self.cue < FIRST + SLOTS.len()
            && self.routes.len() == CONNECTIONS
            && self.routes.iter().all(|r| r.depth.abs() <= 1.)
            && self
                .morph
                .iter()
                .chain(&self.macros)
                .chain([&self.fade])
                .all(|x| (0.0..=1.).contains(x))
            && valid_patch(&self.live)
            && valid_patch(&self.bank.base)
            && self
                .bank
                .slots
                .iter()
                .flatten()
                .all(|s| valid_patch(&s.edits.apply(&self.bank.base)))
            && self.setup.scale.as_ref().is_none_or(|s| s.valid())
            && self.library.valid()
            && self
                .design
                .curves
                .rates
                .iter()
                .all(|r| (0.0..=1.).contains(r))
            && self
                .design
                .lfos
                .iter()
                .chain(&self.design.curves.shapes)
                .all(|l| {
                    (2..=crate::modulation::MAX_POINTS).contains(&l.count)
                        && l.mode < crate::modulation::MODES.len()
                        && l.division < crate::modulation::DIVISIONS.len()
                        && l.stereo <= 4
                        && l.nodes().windows(2).all(|w| w[0].x < w[1].x)
                        && l.nodes().iter().all(|n| {
                            (0.0..=1.).contains(&n.x) && n.y.abs() <= 1. && n.bend.abs() <= 1.
                        })
                })
    }
    pub fn save(&self, folder: &Path, name: &str) -> Result<PathBuf, &'static str> {
        let name = name.trim();
        if name.is_empty()
            || name.starts_with('.')
            || name.chars().count() > 36
            || name
                .chars()
                .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
        {
            return Err("Invalid preset name");
        }
        fs::create_dir_all(folder).map_err(|_| "Preset folder unavailable")?;
        let path = folder.join(format!("{name}.tableau"));
        let mut p = self.clone();
        p.setup.name = name.into();
        let data = serde_json::to_vec(&p).map_err(|_| "Invalid preset")?;
        if data.len() > 128 * 1024 * 1024 {
            return Err("Preset too large");
        }
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::AlreadyExists {
                    "Name already used"
                } else {
                    "Cannot save preset"
                }
            })?;
        file.write_all(&data)
            .and_then(|_| file.sync_all())
            .map_err(|_| "Cannot write preset")?;
        Ok(path)
    }
    pub fn load(path: &Path) -> Result<Self, &'static str> {
        let file = fs::File::open(path).map_err(|_| "Cannot open preset")?;
        if file.metadata().map_err(|_| "Cannot read preset")?.len() > 128 * 1024 * 1024 {
            return Err("Preset too large");
        }
        let mut p: Self =
            serde_json::from_reader(std::io::BufReader::new(file)).map_err(|_| "Invalid preset")?;
        if (FIRST + SLOTS.len()..FIRST + STORED_SLOTS).contains(&p.cue) {
            p.cue = LIVE;
        }
        if !p.valid() {
            return Err("Invalid preset");
        }
        Ok(p)
    }
}

pub fn directory() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(|h| PathBuf::from(h).join("Music/Tableau/Presets"))
}
pub fn list(folder: &Path) -> Result<Vec<PathBuf>, &'static str> {
    let files = match fs::read_dir(folder) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(_) => return Err("Preset folder unavailable"),
    };
    let mut paths: Vec<_> = files
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e == "tableau") && p.is_file())
        .collect();
    paths.sort_by_cached_key(|p| {
        p.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    });
    Ok(paths)
}

#[derive(Default)]
pub struct History {
    pub undo: Vec<Program>,
    pub redo: Vec<Program>,
    pub staged: Option<Box<Program>>,
}
impl History {
    pub fn commit(&mut self) {
        if let Some(before) = self.staged.take() {
            if self.undo.len() == 32 {
                self.undo.remove(0);
            }
            self.undo.push(*before);
            self.redo.clear();
        }
    }
    pub fn step(&mut self, redo: bool, now: Program) -> Option<Program> {
        let (src, dest) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let program = src.pop()?;
        dest.push(now);
        Some(program)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_and_eq_factory_sounds_are_distinct_valid_and_audible() {
        let mut engine = crate::engine::Engine::new(48000.);
        let mut voices = Vec::new();
        for (index, name) in FACTORY.iter().enumerate() {
            let patch = Program::factory(index);
            assert!(patch.valid(), "{name}");

            assert!(!FACTORY[..index].contains(name));
            assert!(!voices.contains(&patch.live.knobs), "{name}");
            voices.push(patch.live.knobs);
            engine.reset();
            engine.settings.design = patch.design;
            engine.configure(
                &patch.bank,
                patch.live,
                patch.cue,
                0.,
                patch.morph,
                std::array::from_fn(|i| patch.routes[i]),
            );
            engine.select_structure(&patch.library);
            engine.note_on(0, 60, 0.85, None);
            let mut peak = 0f32;
            for _ in 0..4096 {
                for sample in engine.tick_with(&patch.library) {
                    assert!(sample.is_finite(), "{name}");
                    peak = peak.max(sample.abs());
                }
            }
            assert!(peak > 1e-5, "{name}");
        }
    }
}
