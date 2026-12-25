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

pub const TAGS: [&str; 12] = [
    "Bass",
    "Lead",
    "Pad",
    "Keys",
    "Pluck",
    "FX",
    "Brass",
    "Bell",
    "Seq",
    "Texture",
    "Hybrid",
    "Expressive",
];

pub fn tag_mask(tags: &[&str]) -> u16 {
    let mut mask = 0u16;
    for tag in tags {
        if let Some(i) = TAGS.iter().position(|t| t.eq_ignore_ascii_case(tag)) {
            mask |= 1 << i;
        }
    }
    mask
}

pub fn tags_from_mask(mask: u16) -> Vec<String> {
    TAGS.iter()
        .enumerate()
        .filter(|(i, _)| (mask & (1 << i)) != 0)
        .map(|(_, t)| (*t).to_owned())
        .collect()
}

pub struct ShippedPreset {
    pub name: &'static str,
    pub tags: &'static [&'static str],
}

pub fn shipped_tags(name: &str) -> u16 {
    SHIPPED
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(name))
        .map_or(0, |p| tag_mask(p.tags))
}

pub const SHIPPED: [ShippedPreset; 109] = [
    ShippedPreset { name: "Initial sound", tags: &["Keys"] },
    ShippedPreset { name: "Glass current", tags: &["Pad", "Texture"] },
    ShippedPreset { name: "Velvet bass", tags: &["Bass", "Expressive"] },
    ShippedPreset { name: "Copper keys", tags: &["Keys"] },
    ShippedPreset { name: "Tidal air", tags: &["Pad", "Texture"] },
    ShippedPreset { name: "Pressure bloom", tags: &["Pad", "Expressive"] },
    ShippedPreset { name: "Orbit lead", tags: &["Lead", "Expressive"] },
    ShippedPreset { name: "Low orbit", tags: &["Bass"] },
    ShippedPreset { name: "Felt sub", tags: &["Bass"] },
    ShippedPreset { name: "Rubber cable", tags: &["Bass"] },
    ShippedPreset { name: "Deep brass", tags: &["Bass", "Brass"] },
    ShippedPreset { name: "Reed bass", tags: &["Bass"] },
    ShippedPreset { name: "After dark", tags: &["Bass", "Texture"] },
    ShippedPreset { name: "Neon thread", tags: &["Lead"] },
    ShippedPreset { name: "Silver reed", tags: &["Lead"] },
    ShippedPreset { name: "Arc runner", tags: &["Lead"] },
    ShippedPreset { name: "Violet bend", tags: &["Lead", "Expressive"] },
    ShippedPreset { name: "Narrow fifth", tags: &["Lead"] },
    ShippedPreset { name: "Glass siren", tags: &["Lead", "FX"] },
    ShippedPreset { name: "Frost canopy", tags: &["Pad", "Texture"] },
    ShippedPreset { name: "Quiet weather", tags: &["Pad"] },
    ShippedPreset { name: "Solar veil", tags: &["Pad"] },
    ShippedPreset { name: "Choral haze", tags: &["Pad", "Texture"] },
    ShippedPreset { name: "North window", tags: &["Pad"] },
    ShippedPreset { name: "Night ferry", tags: &["Pad", "Texture"] },
    ShippedPreset { name: "Willow keys", tags: &["Keys"] },
    ShippedPreset { name: "Muted copper", tags: &["Keys"] },
    ShippedPreset { name: "Salt piano", tags: &["Keys"] },
    ShippedPreset { name: "Prism tine", tags: &["Keys", "Bell"] },
    ShippedPreset { name: "Soft mallets", tags: &["Keys", "Bell"] },
    ShippedPreset { name: "Velour chords", tags: &["Keys", "Pad"] },
    ShippedPreset { name: "Pine needles", tags: &["Pluck"] },
    ShippedPreset { name: "Crystal rain", tags: &["Pluck", "Bell"] },
    ShippedPreset { name: "Bright nylon", tags: &["Pluck"] },
    ShippedPreset { name: "Sand harp", tags: &["Pluck"] },
    ShippedPreset { name: "Tuned drops", tags: &["Pluck", "Bell"] },
    ShippedPreset { name: "Clockwork", tags: &["Pluck", "Seq"] },
    ShippedPreset { name: "Shifting gears", tags: &["FX", "Seq"] },
    ShippedPreset { name: "Radio stars", tags: &["FX", "Texture"] },
    ShippedPreset { name: "Distant bells", tags: &["Bell", "FX"] },
    ShippedPreset { name: "Wire choir", tags: &["FX", "Texture"] },
    ShippedPreset { name: "Pulse train", tags: &["FX", "Seq"] },
    ShippedPreset { name: "Ice tunnel", tags: &["FX", "Texture"] },
    ShippedPreset { name: "Copper sampler", tags: &["Hybrid", "Pluck"] },
    ShippedPreset { name: "Granular halo", tags: &["Hybrid", "Pad", "Texture"] },
    ShippedPreset { name: "Sine lattice", tags: &["Hybrid", "Keys"] },
    ShippedPreset { name: "Spectral copper", tags: &["Hybrid", "Texture"] },
    ShippedPreset { name: "Three engines", tags: &["Hybrid", "Pad", "Texture"] },
    // 48..53 Analog & Acid Basses
    ShippedPreset { name: "Acid diode", tags: &["Bass", "Seq"] },
    ShippedPreset { name: "Sub tectonic", tags: &["Bass"] },
    ShippedPreset { name: "Hollow reese", tags: &["Bass", "Texture"] },
    ShippedPreset { name: "FM growl", tags: &["Bass", "Expressive"] },
    ShippedPreset { name: "Rubber acid", tags: &["Bass", "Seq"] },
    // 53..58 Expressive & Vintage Leads
    ShippedPreset { name: "Mono saw lead", tags: &["Lead", "Expressive"] },
    ShippedPreset { name: "Sync scream", tags: &["Lead"] },
    ShippedPreset { name: "Harmonic flute", tags: &["Lead", "Hybrid"] },
    ShippedPreset { name: "Glass theremin", tags: &["Lead", "Expressive"] },
    ShippedPreset { name: "Comb solo", tags: &["Lead", "FX"] },
    // 58..63 Cinematic & Evolving Pads
    ShippedPreset { name: "Velvet choir", tags: &["Pad", "Texture"] },
    ShippedPreset { name: "Drift horizon", tags: &["Pad", "Expressive"] },
    ShippedPreset { name: "Hollow cathedral", tags: &["Pad", "Hybrid"] },
    ShippedPreset { name: "Amber swell", tags: &["Pad", "Brass"] },
    ShippedPreset { name: "Glacier mist", tags: &["Pad", "Texture", "Hybrid"] },
    // 63..68 Keys, Organs & E-Pianos
    ShippedPreset { name: "Drawbar organ", tags: &["Keys"] },
    ShippedPreset { name: "Warm tine", tags: &["Keys", "Bell"] },
    ShippedPreset { name: "Felt upright", tags: &["Keys"] },
    ShippedPreset { name: "Clavinet snap", tags: &["Keys", "Pluck"] },
    ShippedPreset { name: "Wurli bark", tags: &["Keys", "Expressive"] },
    // 68..73 Plucks, Strings & Acoustic Resonators
    ShippedPreset { name: "Koto string", tags: &["Pluck"] },
    ShippedPreset { name: "Marimba wood", tags: &["Pluck", "Bell"] },
    ShippedPreset { name: "Glass harp", tags: &["Pluck", "Bell", "Hybrid"] },
    ShippedPreset { name: "Bowed cello", tags: &["Texture", "Expressive"] },
    ShippedPreset { name: "Ceramic kalimba", tags: &["Pluck", "Bell"] },
    // 73..78 Brass & Horns
    ShippedPreset { name: "Analog brass", tags: &["Brass"] },
    ShippedPreset { name: "Horn section", tags: &["Brass", "Pad"] },
    ShippedPreset { name: "Muted trumpet", tags: &["Brass", "Lead", "Expressive"] },
    ShippedPreset { name: "Synth fanfare", tags: &["Brass", "Keys"] },
    ShippedPreset { name: "Dark trombones", tags: &["Brass", "Bass"] },
    // 78..83 Bells, Chimes & Metallic
    ShippedPreset { name: "FM tubular", tags: &["Bell"] },
    ShippedPreset { name: "Steel chimes", tags: &["Bell", "Pluck"] },
    ShippedPreset { name: "Crystal glock", tags: &["Bell", "Keys"] },
    ShippedPreset { name: "Bronze gong", tags: &["Bell", "FX", "Texture"] },
    ShippedPreset { name: "Orbit bells", tags: &["Bell", "Expressive"] },
    // 83..88 Rhythmic Sequences & Arps
    ShippedPreset { name: "Step ladder", tags: &["Seq", "Bass"] },
    ShippedPreset { name: "Pulsing fifths", tags: &["Seq", "Keys"] },
    ShippedPreset { name: "Formula pulse", tags: &["Seq", "FX"] },
    ShippedPreset { name: "Trance gate", tags: &["Seq", "Pad"] },
    ShippedPreset { name: "Polyrhythm tap", tags: &["Seq", "Pluck"] },
    // 88..93 Hybrid Engines
    ShippedPreset { name: "Cloud shimmer", tags: &["Hybrid", "Pad", "Texture"] },
    ShippedPreset { name: "Spectral choir", tags: &["Hybrid", "Pad"] },
    ShippedPreset { name: "Additive organ", tags: &["Hybrid", "Keys"] },
    ShippedPreset { name: "Frozen grain", tags: &["Hybrid", "Texture", "FX"] },
    ShippedPreset { name: "Morphing strike", tags: &["Hybrid", "Pluck", "Expressive"] },
    // 93..98 Atmospheric FX & Drones
    ShippedPreset { name: "Solar drone", tags: &["Texture", "FX", "Pad"] },
    ShippedPreset { name: "Bit crush storm", tags: &["FX"] },
    ShippedPreset { name: "Feedback cave", tags: &["FX", "Texture"] },
    ShippedPreset { name: "Laser sweep", tags: &["FX", "Lead"] },
    ShippedPreset { name: "Tape warp", tags: &["FX", "Texture", "Expressive"] },
    // 98..104 EaganMatrix-Inspired Expressive & Physical Models
    ShippedPreset { name: "Touch cello", tags: &["Expressive", "Hybrid", "Pad"] },
    ShippedPreset { name: "Strike and bow", tags: &["Expressive", "Hybrid", "Pluck"] },
    ShippedPreset { name: "Bamboo breath", tags: &["Expressive", "Lead", "Hybrid"] },
    ShippedPreset { name: "Pluck to glass", tags: &["Expressive", "Pluck", "Bell"] },
    ShippedPreset { name: "DSF brass swell", tags: &["Expressive", "Brass", "Pad"] },
    ShippedPreset { name: "Continuum choir", tags: &["Expressive", "Pad", "Texture"] },
    // 104..109 Audio Input Presets
    ShippedPreset { name: "Sidechain Pad", tags: &["Pad", "FX"] },
    ShippedPreset { name: "Stereo Vocoder", tags: &["FX", "Lead"] },
    ShippedPreset { name: "Live Granular Halo", tags: &["Texture", "FX", "Hybrid"] },
    ShippedPreset { name: "Modal Drum Resonator", tags: &["FX", "Pluck", "Hybrid"] },
    ShippedPreset { name: "Dual-Input Orbit", tags: &["FX", "Pad", "Hybrid"] },
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Program {
    format: u8,
    pub setup: Setup,
    pub live: Box<Patch>,
    pub bank: Box<Bank>,
    pub design: Box<Design>,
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
            format: 3,
            setup: c.setup.read().clone(),
            live: Box::new(live),
            bank: Box::new(c.bank.read().clone()),
            design: Box::new(*c.design.read()),
            library: c.library.read().clone(),
            routes,
            cue: c.cue.unmodulated_plain_value() as usize,
            fade: c.fade.unmodulated_plain_value(),
            morph: std::array::from_fn(|i| c.morph[i].amount.unmodulated_plain_value()),
            macros: std::array::from_fn(|i| c.macros[i].amount.unmodulated_plain_value()),
        }
    }
    pub fn shipped(index: usize) -> Self {
        let mut p = Self {
            format: 3,
            setup: Setup {
                name: SHIPPED[index].name.into(),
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
        if index >= 104 {
            p.audio_input_shipped(index - 104);
            p.bank.base = *p.live;
            return p;
        }
        if index >= 98 {
            p.expressive_shipped(index - 98);
            p.bank.base = *p.live;
            return p;
        }
        if index >= 48 {
            p.extended_shipped(index - 48);
            p.bank.base = *p.live;
            return p;
        }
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
        p.bank.base = *p.live;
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
    fn expressive_shipped(&mut self, slot: usize) {
        use crate::assets::Kind;
        use crate::performance::{AmpMode, Zone};
        use crate::studio::BodyPlace;
        self.setup.zone = Zone::Lower;
        self.setup.amp_mode = AmpMode::Blend;
        self.setup.touch_persist = 8;
        let k = &mut self.live.knobs;
        let core_val = |idx: usize| idx as f32 / (crate::studio::CORES.len() - 1) as f32;
        match slot {
            0 => {
                // Touch cello: stick-slip Body string + Bow Swell gesture
                self.design.gestures[0].apply_recipe(0); // Bow Swell
                self.routes[connection(GESTURE_1, 1)] = Route {
                    depth: 1.,
                    per_note: true,
                    ..Default::default()
                };
                k[POSITIONS[0] + 4] = 0.55;
                k[BODY] = 0.82;
                k[225] = 0.5; // String material
                k[226] = 0.25; // light strike
                k[227] = 0.58; // stick-slip bow
                k[228] = 0.62; // decay
                k[229] = 0.35; // damping
                k[235] = 0.38; // pickup
                k[CUTOFF] = 0.62;
                k[effect(4) + 5] = 0.28;
                k[effect(4) + 6] = 1.;
                self.live.depth[PRESSURE][227] = 0.42;
                self.live.depth[SLIDE][235] = 0.45;
                self.live.depth[KEY_SOURCE][CUTOFF] = -0.22;
            }
            1 => {
                // Strike and bow: dZ impact strike + Z continuous bow
                self.design.gestures[0].apply_recipe(1); // Strike vs Bow
                k[POSITIONS[0] + 4] = 0.35;
                k[BODY] = 0.78;
                k[225] = 0.17; // Wood <-> Glass
                k[226] = 0.85; // Strike
                k[227] = 0.22; // Bow
                k[228] = 0.55;
                k[229] = 0.28;
                k[237] = 0.22; // Mallet hardness
                self.live.depth[STRIKE_SOURCE][226] = 0.4;
                self.live.depth[STRIKE_SOURCE][CUTOFF] = 0.35;
                self.live.depth[PRESSURE][227] = 0.75;
                self.live.depth[SLIDE][225] = 0.5;
                k[effect(4) + 5] = 0.25;
                k[effect(4) + 6] = 1.;
            }
            2 => {
                // Bamboo breath: Pipe + Formant 4-corner pad
                self.design.body_place = BodyPlace::PreFilters;
                self.library.engines[0] = Kind::Noise;
                k[POSITIONS[0] + 4] = 0.52;
                k[POSITIONS[1] + 4] = 0.38;
                k[FILTER_TONES[0] + 1] = 0.88; // Blend
                k[core_corners(0)[0]] = core_val(14); // Pipe
                k[core_corners(0)[1]] = core_val(15); // Formant
                k[core_corners(0)[2]] = core_val(13); // String
                k[core_corners(0)[3]] = core_val(1);  // Ladder
                k[core_axes(0)[0]] = 0.2;
                k[core_axes(0)[1]] = 0.15;
                k[CUTOFF] = 0.55;
                k[RES] = 0.74;
                k[MODE] = 0.42;
                self.live.depth[PRESSURE][core_axes(0)[0]] = 0.65;
                self.live.depth[SLIDE][MODE] = 0.55;
                self.live.depth[KEY_SOURCE][CUTOFF] = 0.3;
                k[effect(3) + 5] = 0.24;
                k[effect(3) + 6] = 1.;
            }
            3 => {
                // Pluck to glass: String waveguide morphing into Body Glass
                self.design.gestures[0].apply_recipe(3); // Pressure × Slide
                k[POSITIONS[0] + 4] = 0.65;
                k[FILTER_TONES[0] + 1] = 0.75;
                k[core_corners(0)[0]] = core_val(13); // String
                k[core_corners(0)[1]] = core_val(15); // Formant
                k[core_corners(0)[2]] = core_val(5);  // Comb +
                k[core_corners(0)[3]] = core_val(3);  // K35
                k[CUTOFF] = 0.64;
                k[RES] = 0.78;
                k[MODE] = 0.32;
                k[BODY] = 0.46;
                k[225] = 0.2; // Glass
                k[226] = 0.72;
                self.live.depth[SLIDE][BODY] = 0.45;
                self.live.depth[SLIDE][225] = 0.4;
                self.live.depth[GESTURE_1][MODE] = 0.45;
                k[effect(4) + 5] = 0.32;
                k[effect(4) + 6] = 1.;
            }
            4 => {
                // DSF brass swell: harmonic DSF oscillator + Touch Persistence
                self.library.engines[0] = Kind::Dsf;
                self.library.engines[1] = Kind::Dsf;
                k[POSITIONS[0]] = 0.32;
                k[POSITIONS[0] + 4] = 0.68;
                k[POSITIONS[1]] = 0.26;
                k[POSITIONS[1] + 2] = 0.54;
                k[POSITIONS[1] + 4] = 0.45;
                k[stack(0) + 3] = 0.0; // harmonic ratio 1.0
                k[stack(1) + 3] = 0.33; // 2x harmonic ratio
                k[CUTOFF] = 0.44;
                k[RES] = 0.35;
                k[ATTACK] = 0.28;
                k[RELEASE] = 0.58;
                self.design.timing.set(crate::timing::Setting {
                    key: crate::timing::id(PRESSURE, CUTOFF),
                    time: 4,  // 12ms rise
                    fall: 9,  // 400ms persistence
                    steps: 0,
                });
                self.live.depth[PRESSURE][POSITIONS[0]] = 0.52;
                self.live.depth[PRESSURE][CUTOFF] = 0.42;
                self.live.depth[SLIDE][stack(1) + 4] = 0.6;
                k[effect(0) + 5] = 0.25;
                k[effect(0) + 6] = 1.;
            }
            _ => {
                // Continuum choir: 3x DSF + Formant core pad + Key tilt
                self.library.engines = [Kind::Dsf, Kind::Dsf, Kind::Dsf];
                k[POSITIONS[0]] = 0.58;
                k[POSITIONS[0] + 4] = 0.52;
                k[POSITIONS[1]] = 0.48;
                k[POSITIONS[1] + 2] = 0.47;
                k[POSITIONS[1] + 4] = 0.46;
                k[POSITIONS[2]] = 0.42;
                k[POSITIONS[2] + 1] = 0.5 + 12. / 48.;
                k[POSITIONS[2] + 4] = 0.34;
                k[FILTER_TONES[0] + 1] = 0.92;
                k[core_corners(0)[0]] = core_val(15); // Formant
                k[core_corners(0)[1]] = core_val(8);  // Vowel
                k[core_corners(0)[2]] = core_val(14); // Pipe
                k[core_corners(0)[3]] = core_val(9);  // Bank
                k[CUTOFF] = 0.58;
                k[RES] = 0.62;
                k[MODE] = 0.25;
                k[ATTACK] = 0.55;
                k[RELEASE] = 0.72;
                self.design.gestures[0].apply_recipe(2); // Keyboard Tilt
                self.live.depth[GESTURE_1][MODE] = 0.65;
                self.live.depth[SLIDE][MODE] = 0.45;
                self.live.depth[PRESSURE][RES] = 0.25;
                k[effect(4) + 5] = 0.42;
                k[effect(4) + 6] = 1.;
            }
        }
    }
    fn extended_shipped(&mut self, n: usize) {
        use crate::assets::{Clip, Kind::*};
        use crate::effects::{CHORUS, COMP, DELAY, EQ, FLANGER, PHASER, POWER, REVERB};
        let family = n / 5;
        let idx = n % 5;
        let f = idx as f32;
        let k = &mut self.live.knobs;

        // Shared mild EQ + compressor polish for most new patches
        k[effect(EQ) + POWER] = 1.;
        k[effect(EQ) + 5] = 0.5;
        k[effect(EQ)] = 0.48 + 0.02 * f;
        k[effect(EQ) + 4] = 0.52 + 0.015 * f;
        k[effect(COMP) + POWER] = if idx % 2 == 0 { 1. } else { 0. };
        k[effect(COMP)] = 0.55;
        k[effect(COMP) + 1] = 0.35;
        k[effect(COMP) + 5] = 0.35;

        match family {
            // 0: Analog & Acid Basses (48..53)
            0 => {
                self.setup.mode = Mode::Legato;
                self.library.engines = match idx {
                    0 => [Saw, Pulse, Sine],
                    1 => [Sine, Triangle, Saw],
                    2 => [Saw, Saw, Pulse],
                    3 => [Fm, Sine, Saw],
                    _ => [Pulse, Saw, Triangle],
                };
                k[GLIDE] = 0.14 + 0.04 * f;
                k[1] = 0.25;
                k[6] = [0.25, 0.5, 0.25, 0.5, 0.25][idx];
                k[43] = 0.25;
                k[POS_A] = 0.22 + 0.14 * f;
                k[POS_B] = 0.35 + 0.11 * f;
                k[4] = 0.85;
                k[9] = [0.28, 0.48, 0.62, 0.42, 0.5][idx];
                k[46] = if idx == 2 { 0.35 } else { 0.2 };
                k[ATTACK] = 0.012 + 0.004 * f;
                k[DECAY] = 0.32 + 0.05 * f;
                k[SUSTAIN] = [0.22, 0.78, 0.68, 0.45, 0.18][idx];
                k[RELEASE] = 0.16 + 0.03 * f;
                k[ENV2..ENV2 + 4].copy_from_slice(&[0.01, 0.28 + 0.05 * f, 0.05, 0.14]);
                k[CUTOFF] = 0.26 + 0.035 * f;
                k[RES] = [0.68, 0.22, 0.41, 0.34, 0.74][idx];
                k[MODEL] = 0.33;
                k[TONE] = [2. / 12., 1. / 12., 3. / 12., 4. / 12., 2. / 12.][idx];
                k[155] = 0.8;
                k[DRIVE_A] = 0.28 + 0.08 * f;
                k[CURVE_Y] = 0.12 + 0.08 * f;
                k[LOWER[0][0]] = if idx == 1 { 0.65 } else { 0.42 };
                k[LOWER[0][1]] = 0.05;
                k[LOWER[0][2]] = 0.5;
                self.live.depth[5][CUTOFF] = 0.48;
                self.live.depth[PRESSURE][CUTOFF] = 0.25;
                self.live.depth[3][DRIVE_A] = 0.22;
                if idx == 0 || idx == 4 {
                    self.design.lfos[0].division = if idx == 0 { 6 } else { 5 };
                    self.live.depth[0][CUTOFF] = 0.32;
                    k[effect(DELAY) + POWER] = 1.;
                    k[effect(DELAY)] = 0.34;
                    k[effect(DELAY) + 5] = 0.18;
                }
                if idx == 2 {
                    k[stack(0)] = 0.67;
                    k[stack(0) + 1] = 0.38;
                    k[stack(0) + 2] = 0.72;
                    k[stack(1)] = 0.67;
                    k[stack(1) + 1] = 0.41;
                    k[stack(1) + 2] = 0.75;
                    k[244] = 0.22;
                    k[245] = 0.35;
                }
                if idx == 3 {
                    k[cross(0)] = 0.38;
                    k[AUDIO] = 0.28;
                    self.live.depth[0][POS_A] = 0.42;
                }
            }
            // 1: Expressive & Vintage Leads (53..58)
            1 => {
                self.setup.mode = if idx % 2 == 0 { Mode::Legato } else { Mode::Mono };
                self.library.engines = match idx {
                    0 => [Saw, Pulse, Table],
                    1 => [Saw, Saw, Triangle],
                    2 => [Additive, Sine, Noise],
                    3 => [Sine, Table, Triangle],
                    _ => [Pulse, Saw, Table],
                };
                k[GLIDE] = 0.16 + 0.05 * f;
                k[1] = 0.5;
                k[6] = [0.5, 0.75, 0.5, 0.75, 0.5][idx];
                k[POS_A] = 0.38 + 0.1 * f;
                k[POS_B] = 0.52 + 0.08 * f;
                k[4] = 0.78;
                k[9] = [0.46, 0.32, 0.25, 0.28, 0.42][idx];
                k[46] = if idx == 2 { 0.12 } else { 0.0 };
                k[ATTACK] = 0.025 + 0.02 * f;
                k[DECAY] = 0.45 + 0.04 * f;
                k[SUSTAIN] = 0.78;
                k[RELEASE] = 0.32 + 0.05 * f;
                k[CUTOFF] = 0.54 + 0.04 * f;
                k[RES] = 0.32 + 0.06 * f;
                k[RATE_1] = 0.48 + 0.04 * f;
                k[stack(0)] = 0.67;
                k[stack(0) + 1] = 0.18 + 0.04 * f;
                k[stack(0) + 2] = 0.55;
                k[VARIATION[0][0]] = 0.18;
                k[VARIATION[0][6]] = 0.35;
                self.live.depth[0][2] = 0.14;
                self.live.depth[SLIDE][CUTOFF] = 0.42;
                self.live.depth[PRESSURE][RES] = 0.24;
                self.live.depth[3][CUTOFF] = 0.18;
                if idx == 1 {
                    k[cross(0) + 2] = 0.85;
                    k[6] = 0.81;
                    self.live.depth[5][6] = 0.35;
                }
                if idx == 2 {
                    k[additive(0)] = 0.45;
                    k[additive(0) + 2] = 0.72;
                    k[additive(0) + 3] = 0.58;
                    k[AUX] = 0.14;
                }
                if idx == 4 {
                    k[TONE] = 5. / 12.;
                    k[155] = 0.75;
                    k[158] = 0.62;
                    k[160] = 0.28;
                    k[170] = 0.32;
                }
                for u in [CHORUS, DELAY, REVERB] {
                    k[effect(u) + POWER] = 1.;
                }
                k[effect(CHORUS) + 5] = 0.24;
                k[effect(DELAY)] = 0.42 + 0.03 * f;
                k[effect(DELAY) + 5] = 0.28;
                k[effect(REVERB) + 5] = 0.26 + 0.04 * f;
            }
            // 2: Cinematic & Evolving Pads (58..63)
            2 => {
                self.library.engines = match idx {
                    0 => [Table, Organ, Table],
                    1 => [Saw, Triangle, Table],
                    2 => [Granular, Table, Organ],
                    3 => [Saw, Pulse, Sine],
                    _ => [Resynthesis, Table, Granular],
                };
                if idx == 2 || idx == 4 {
                    let wav = std::sync::Arc::new(Clip::strike());
                    for (j, eng) in self.library.engines.into_iter().enumerate() {
                        if eng.file() {
                            self.library.clips[j] = Some(wav.clone());
                        }
                    }
                    k[grain(0)] = 1.;
                    k[grain(0) + 4] = 0.22;
                    k[grain(0) + 9] = 0.9;
                    if idx == 4 {
                        k[scan(0) + 2] = 0.56;
                        k[scan(0) + 3] = 0.45;
                        k[grain(2)] = 1.;
                        k[grain(2) + 9] = 0.85;
                    }
                }
                k[POS_A] = 0.24 + 0.13 * f;
                k[POS_B] = 0.68 - 0.09 * f;
                k[POS_C] = 0.45 + 0.08 * f;
                k[1] = 0.5;
                k[6] = [0.5, 0.75, 0.5, 0.5, 0.75][idx];
                k[43] = 0.25;
                k[4] = 0.62;
                k[9] = 0.48;
                k[46] = 0.34;
                k[ATTACK] = 0.48 + 0.04 * f;
                k[DECAY] = 0.72 + 0.03 * f;
                k[SUSTAIN] = 0.86;
                k[RELEASE] = 0.78 + 0.03 * f;
                k[CUTOFF] = 0.39 + 0.05 * f;
                k[RES] = 0.22 + 0.04 * f;
                k[TONE] = 8. / 12.;
                k[155] = if idx == 0 { 0.68 } else { 0.25 };
                k[stack(0)] = 0.67;
                k[stack(0) + 1] = 0.28 + 0.04 * f;
                k[stack(0) + 2] = 0.85;
                k[244] = 0.3 + 0.06 * f;
                k[245] = 0.45;
                self.design.lfos[0].division = 2 + idx % 3;
                self.design.lfos[0].stereo = 2;
                self.live.depth[0][CUTOFF] = 0.22;
                self.live.depth[1][POS_B] = 0.38;
                self.live.depth[PRESSURE][46] = 0.28;
                self.live.depth[SLIDE][TONE + 1] = 0.32;
                k[effect(CHORUS) + POWER] = 1.;
                k[effect(CHORUS) + 5] = 0.45;
                k[effect(PHASER) + POWER] = if idx == 3 { 1. } else { 0. };
                k[effect(PHASER) + 5] = 0.28;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB)] = 0.82;
                k[effect(REVERB) + 1] = 0.72 + 0.04 * f;
                k[effect(REVERB) + 5] = 0.46 + 0.04 * f;
            }
            // 3: Keys, Organs & E-Pianos (63..68)
            3 => {
                self.library.engines = match idx {
                    0 => [Organ, Organ, Sine],
                    1 => [Sine, Fm, Table],
                    2 => [Triangle, Table, Sine],
                    3 => [Pulse, Saw, Table],
                    _ => [Fm, Pulse, Triangle],
                };
                k[1] = 0.5;
                k[6] = [0.75, 0.5, 0.5, 0.5, 0.75][idx];
                k[43] = [0.25, 0.75, 0.25, 0.75, 0.5][idx];
                k[POS_A] = 0.18 + 0.15 * f;
                k[POS_B] = 0.42 + 0.1 * f;
                k[4] = 0.74;
                k[9] = 0.38 + 0.04 * f;
                k[46] = 0.26;
                k[ATTACK] = [0.01, 0.018, 0.032, 0.008, 0.015][idx];
                k[DECAY] = [0.55, 0.62, 0.58, 0.34, 0.52][idx];
                k[SUSTAIN] = [0.92, 0.24, 0.18, 0.12, 0.38][idx];
                k[RELEASE] = [0.24, 0.46, 0.52, 0.2, 0.36][idx];
                k[CUTOFF] = [0.68, 0.56, 0.34, 0.72, 0.52][idx];
                k[RES] = 0.2 + 0.06 * f;
                k[DRIVE_A] = if idx == 4 { 0.42 } else { 0.14 };
                k[3] = 0.46;
                k[8] = 0.54;
                self.live.depth[3][CUTOFF] = 0.32;
                self.live.depth[3][DRIVE_A] = if idx == 4 { 0.36 } else { 0.12 };
                if idx == 0 {
                    k[effect(CHORUS) + POWER] = 1.;
                    k[effect(CHORUS)] = 0.62;
                    k[effect(CHORUS) + 5] = 0.42;
                }
                if idx == 1 || idx == 4 {
                    k[UPPER[0][0]] = 0.28;
                    k[UPPER[0][1]] = 0.0;
                    k[UPPER[0][2]] = 0.5;
                }
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.22 + 0.03 * f;
                k[effect(DELAY) + POWER] = if idx == 1 { 1. } else { 0. };
                k[effect(DELAY) + 5] = 0.16;
            }
            // 4: Plucks, Strings & Acoustic Resonators (68..73)
            4 => {
                self.library.engines = match idx {
                    0 => [Triangle, Saw, Noise],
                    1 => [Sine, Triangle, Table],
                    2 => [Additive, Sine, Table],
                    3 => [Saw, Triangle, Noise],
                    _ => [Table, Sine, Triangle],
                };
                k[1] = 0.5;
                k[6] = 0.5;
                k[POS_A] = 0.31 + 0.14 * f;
                k[4] = 0.72;
                k[9] = 0.28;
                k[46] = if idx == 3 { 0.16 } else { 0.08 };
                let bowed = idx == 3;
                k[ATTACK] = if bowed { 0.38 } else { 0.008 + 0.006 * f };
                k[DECAY] = if bowed { 0.7 } else { 0.38 + 0.06 * f };
                k[SUSTAIN] = if bowed { 0.85 } else { 0.04 };
                k[RELEASE] = if bowed { 0.55 } else { 0.34 + 0.07 * f };
                k[CUTOFF] = if bowed { 0.46 } else { 0.58 + 0.04 * f };
                k[RES] = 0.26;
                // Body resonator
                k[BODY] = 0.52 + 0.08 * f;
                k[225] = [3., 0., 1., 3., 5.][idx] / 6.; // String, Wood, Glass, String, Ceramic
                k[226] = if bowed { 0.12 } else { 0.65 }; // Strike
                k[227] = if bowed { 0.78 } else { 0.0 }; // Bow
                k[229] = 0.35 + 0.08 * f;
                k[236] = 0.45 + 0.08 * f;
                self.live.depth[3][CUTOFF] = 0.28;
                self.live.depth[PRESSURE][227] = if bowed { 0.35 } else { 0.0 };
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.28 + 0.05 * f;
                k[effect(DELAY) + POWER] = if idx % 2 == 0 { 1. } else { 0. };
                k[effect(DELAY)] = 0.38;
                k[effect(DELAY) + 5] = 0.2;
            }
            // 5: Brass & Horns (73..78)
            5 => {
                self.library.engines = match idx {
                    0 => [Saw, Saw, Pulse],
                    1 => [Saw, Pulse, Saw],
                    2 => [Saw, Triangle, Noise],
                    3 => [Saw, Saw, Organ],
                    _ => [Saw, Pulse, Triangle],
                };
                k[1] = if idx == 4 { 0.25 } else { 0.5 };
                k[6] = k[1];
                k[43] = 0.5;
                k[2] = 0.47;
                k[7] = 0.53;
                k[4] = 0.72;
                k[9] = 0.54;
                k[46] = 0.36;
                k[ATTACK] = 0.09 + 0.03 * f;
                k[DECAY] = 0.48 + 0.04 * f;
                k[SUSTAIN] = 0.76;
                k[RELEASE] = 0.28 + 0.05 * f;
                k[ENV2..ENV2 + 4].copy_from_slice(&[0.08 + 0.025 * f, 0.42, 0.38, 0.26]);
                k[CUTOFF] = 0.28 + 0.04 * f;
                k[RES] = 0.28 + 0.04 * f;
                k[MODEL] = 0.33;
                k[TONE] = 3. / 12.;
                k[155] = 0.6;
                k[stack(0)] = 0.67;
                k[stack(0) + 1] = 0.22 + 0.04 * f;
                k[stack(0) + 2] = 0.74;
                k[244] = 0.35;
                k[245] = 0.4;
                self.live.depth[5][CUTOFF] = 0.42 + 0.04 * f;
                self.live.depth[3][CUTOFF] = 0.2;
                self.live.depth[PRESSURE][CUTOFF] = 0.24;
                k[effect(CHORUS) + POWER] = if idx == 1 || idx == 3 { 1. } else { 0. };
                k[effect(CHORUS) + 5] = 0.3;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.26 + 0.04 * f;
            }
            // 6: Bells, Chimes & Metallic (78..83)
            6 => {
                self.library.engines = match idx {
                    0 => [Fm, Sine, Table],
                    1 => [Fm, Additive, Triangle],
                    2 => [Additive, Fm, Sine],
                    3 => [Fm, Noise, Table],
                    _ => [Table, Fm, Additive],
                };
                k[1] = 0.5;
                k[6] = [0.75, 0.65, 0.75, 0.42, 0.5][idx];
                k[43] = 0.75;
                k[POS_A] = 0.62 + 0.07 * f;
                k[POS_B] = 0.48 + 0.08 * f;
                k[4] = 0.68;
                k[9] = 0.46;
                k[46] = 0.25;
                k[ATTACK] = 0.006 + 0.004 * f;
                k[DECAY] = 0.68 + 0.06 * f;
                k[SUSTAIN] = 0.08;
                k[RELEASE] = 0.74 + 0.04 * f;
                k[CUTOFF] = 0.72 + 0.04 * f;
                k[RES] = 0.34;
                k[cross(0)] = 0.32 + 0.08 * f;
                k[cross(0) + 1] = 0.26 + 0.06 * f;
                k[NETWORK + 1] = 0.18 + 0.04 * f;
                k[MATRIX_MIX] = 0.45 + 0.08 * f;
                k[BODY] = 0.38;
                k[225] = 2. / 6.; // Metal
                k[226] = 0.55;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB)] = 0.78;
                k[effect(REVERB) + 1] = 0.68;
                k[effect(REVERB) + 5] = 0.38 + 0.04 * f;
                if idx == 4 {
                    k[ORBIT + 6] = 0.75;
                    k[ORBIT + 3] = 0.4;
                    k[ORBIT + 4] = 0.5;
                    self.design.pad.count = 4;
                    let mut s1 = *self.live;
                    s1.knobs[CUTOFF] = 0.42;
                    s1.knobs[cross(0)] = 0.62;
                    self.bank.save(0, &s1);
                    let mut s2 = *self.live;
                    s2.knobs[POS_A] = 0.85;
                    s2.knobs[effect(REVERB) + 5] = 0.62;
                    self.bank.save(1, &s2);
                }
            }
            // 7: Rhythmic Sequences & Arps (83..88)
            7 => {
                self.library.engines = match idx {
                    0 => [Saw, Pulse, Sine],
                    1 => [Pulse, Triangle, Table],
                    2 => [Table, Saw, Pulse],
                    3 => [Saw, Saw, Table],
                    _ => [Triangle, Table, Fm],
                };
                k[1] = if idx == 0 { 0.25 } else { 0.5 };
                k[6] = k[1] + [0., 7. / 48., 12. / 48., 0., 12. / 48.][idx];
                k[POS_A] = 0.35 + 0.12 * f;
                k[4] = 0.74;
                k[9] = 0.44;
                k[ATTACK] = 0.015;
                k[DECAY] = 0.42;
                k[SUSTAIN] = 0.75;
                k[RELEASE] = 0.28;
                k[CUTOFF] = 0.32 + 0.05 * f;
                k[RES] = 0.44 + 0.06 * f;
                self.design.lfos[0].division = 4 + idx;
                self.design.lfos[0].stereo = 1 + idx % 2;
                self.live.depth[0][CUTOFF] = 0.46;
                self.live.depth[0][POS_A] = 0.28;
                if idx == 2 {
                    let expr = "tri(4*t+d)*(.3+.7*d)";
                    if let Ok(form) = crate::formula::Formula::compile(expr) {
                        self.design.generators[0].mode = 5;
                        self.design.generators[0].sync = true;
                        self.design.generators[0].formula = form;
                        self.macros[2] = 0.5;
                        self.live.depth[11][CUTOFF] = 0.52;
                    }
                }
                if idx == 3 {
                    self.design.lfos[1].division = 7;
                    self.live.depth[1][4] = 0.48;
                }
                k[effect(DELAY) + POWER] = 1.;
                k[effect(DELAY)] = 0.36 + 0.04 * f;
                k[effect(DELAY) + 2] = 0.8;
                k[effect(DELAY) + 5] = 0.32;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.24;
            }
            // 8: Hybrid Engines (88..93)
            8 => {
                self.library.engines = match idx {
                    0 => [Granular, Table, Sine],
                    1 => [Resynthesis, Organ, Table],
                    2 => [Additive, Organ, Sine],
                    3 => [Granular, Noise, Resynthesis],
                    _ => [Sample, Additive, Granular],
                };
                let wav = std::sync::Arc::new(Clip::strike());
                for (j, eng) in self.library.engines.into_iter().enumerate() {
                    if eng.file() {
                        self.library.clips[j] = Some(wav.clone());
                    }
                    k[POSITIONS[j] + 4] = if j == 0 { 0.72 } else { 0.32 + 0.06 * f };
                    if eng == Granular {
                        k[grain(j)] = 1.;
                        k[grain(j) + 4] = 0.16 + 0.08 * f;
                        k[grain(j) + 9] = 0.92;
                        k[grain(j) + 8] = if idx == 3 { 0.92 } else { 0.25 };
                        self.live.depth[0][grain(j) + 1] = 0.14;
                    }
                    if eng == Additive {
                        k[additive(j)] = 0.62;
                        k[additive(j) + 1] = 0.5 + 0.06 * f;
                        k[additive(j) + 3] = 0.42;
                        self.live.depth[1][additive(j) + 2] = 0.28;
                    }
                    if eng == Resynthesis {
                        k[scan(j) + 2] = 0.54 + 0.03 * f;
                        k[scan(j) + 3] = 0.45;
                        k[scan(j) + 4] = 0.62;
                    }
                }
                k[ATTACK] = if idx == 4 { 0.01 } else { 0.24 + 0.05 * f };
                k[DECAY] = 0.65;
                k[SUSTAIN] = if idx == 4 { 0.35 } else { 0.8 };
                k[RELEASE] = 0.62;
                k[CUTOFF] = 0.58 + 0.05 * f;
                k[effect(CHORUS) + POWER] = 1.;
                k[effect(CHORUS) + 5] = 0.3;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.38 + 0.04 * f;
            }
            // 9: Atmospheric FX & Drones (93..98)
            _ => {
                self.library.engines = match idx {
                    0 => [Table, Organ, Noise],
                    1 => [Noise, Fm, Pulse],
                    2 => [Table, Noise, Triangle],
                    3 => [Sine, Saw, Noise],
                    _ => [Table, Triangle, Saw],
                };
                k[POS_A] = 0.42 + 0.12 * f;
                k[POS_B] = 0.72 - 0.08 * f;
                k[4] = 0.66;
                k[9] = 0.38;
                k[46] = 0.22;
                k[ATTACK] = if idx == 3 { 0.01 } else { 0.34 + 0.04 * f };
                k[DECAY] = 0.74;
                k[SUSTAIN] = 0.82;
                k[RELEASE] = 0.78;
                k[CUTOFF] = 0.46 + 0.05 * f;
                k[RES] = 0.52 + 0.07 * f;
                k[TONE] = [5., 11., 6., 12., 7.][idx] / 12.;
                k[155] = 0.72;
                k[158] = 0.58;
                k[170] = 0.42;
                k[171] = if idx == 1 { 0.68 } else { 0.28 };
                k[172] = if idx == 1 { 7. / 8. } else { 0.25 }; // Bits for bit crush storm
                k[DRIVE_A] = 0.24 + 0.12 * f;
                k[AUDIO] = if idx == 3 { 0.42 } else { 0.18 };
                self.design.lfos[0].division = 1 + idx;
                self.live.depth[0][CUTOFF] = 0.38;
                self.live.depth[1][1] = if idx == 3 { -0.45 } else { 0.0 };
                self.live.depth[1][2] = if idx == 4 { 0.32 } else { 0.0 };
                for u in [FLANGER, DELAY, REVERB] {
                    k[effect(u) + POWER] = 1.;
                }
                k[effect(FLANGER) + 5] = 0.38 + 0.05 * f;
                k[effect(DELAY)] = 0.52 + 0.06 * f;
                k[effect(DELAY) + 1] = 0.58;
                k[effect(DELAY) + 5] = 0.38;
                k[effect(REVERB)] = 0.86;
                k[effect(REVERB) + 1] = 0.78;
                k[effect(REVERB) + 5] = 0.52;
            }
        }
    }
    fn audio_input_shipped(&mut self, idx: usize) {
        use crate::assets::Kind::*;
        use crate::effects::{REVERB, SC_COMP, SPECTRAL, VOCODER, DELAY, POWER};
        use crate::input::{BodyExciteSource, ScSource, SpectralMode, ThruMode, VocoderRouting};
        let k = &mut self.live.knobs;
        match idx {
            0 => {
                // Sidechain Pad: warm wavetable pad ducked by Aux before Reverb
                self.library.engines = [Table, Table, Saw];
                k[POS_A] = 0.35;
                k[POS_B] = 0.62;
                k[4] = 0.72;
                k[9] = 0.48;
                k[46] = 0.25;
                k[ATTACK] = 0.36;
                k[SUSTAIN] = 0.85;
                k[RELEASE] = 0.72;
                k[CUTOFF] = 0.56;
                k[effect(SC_COMP) + POWER] = 1.;
                k[effect(SC_COMP)] = 0.48;
                k[effect(SC_COMP) + 1] = 0.65;
                k[effect(SC_COMP) + 2] = 0.12;
                k[effect(SC_COMP) + 3] = 0.45;
                k[effect(SC_COMP) + 5] = 1.;
                self.design.input.sc_source = ScSource::Aux;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.38;
                // Place SC Comp before Reverb
                self.design.order = crate::effects::Order::from([
                    0, 1, 2, 3, SC_COMP, REVERB, 5, 6, VOCODER, SPECTRAL,
                ]);
            }
            1 => {
                // Stereo Vocoder: saw/organ chord carrier modulated by Aux
                self.library.engines = [Saw, Organ, Pulse];
                k[4] = 0.72;
                k[9] = 0.5;
                k[46] = 0.32;
                k[stack(0)] = 0.66;
                k[stack(0) + 1] = 0.35;
                k[ATTACK] = 0.08;
                k[SUSTAIN] = 0.9;
                k[RELEASE] = 0.35;
                k[CUTOFF] = 0.95;
                k[effect(VOCODER) + POWER] = 1.;
                k[effect(VOCODER) + 3] = 0.3;
                k[effect(VOCODER) + 5] = 0.65;
                self.design.input.vocoder_routing = VocoderRouting::SynthByAux;
                self.design.input.vocoder_stereo = true;
            }
            2 => {
                // Live Granular Halo: Osc A = Live Cloud Main, shimmer Delay + Reverb
                self.library.engines = [LiveCloud, Table, Table];
                self.library.input_bus[0] = 0;
                k[4] = 0.85;
                k[9] = 0.25;
                k[grain(0)] = 1.;
                k[grain(0) + 1] = 0.18;
                k[grain(0) + 2] = 0.45;
                k[grain(0) + 3] = 0.7;
                k[grain(0) + 6] = 0.85;
                k[grain(0) + 7] = 0.3;
                k[effect(DELAY) + POWER] = 1.;
                k[effect(DELAY) + 5] = 0.35;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB)] = 0.82;
                k[effect(REVERB) + 1] = 0.74;
                k[effect(REVERB) + 5] = 0.5;
                self.design.input.thru = ThruMode::VoiceThru;
            }
            3 => {
                // Modal Drum Resonator: Body excited by Aux In
                self.library.engines = [Table, Table, Table];
                k[4] = 0.1;
                k[9] = 0.;
                k[BODY] = 1.;
                k[BODY_EXT_EXCITE] = 0.9;
                k[225] = 2. / 6.; // Metal
                k[226] = 0.1;
                k[228] = 0.62;
                k[229] = 0.32;
                k[236] = 0.55;
                self.design.input.body_excite = BodyExciteSource::Aux;
                self.design.input.thru = ThruMode::VoiceThru;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.3;
            }
            _ => {
                // Dual-Input Orbit: Main mod -> Orbit X, Aux mod -> Orbit Y, Spectral Carve
                self.library.engines = [Table, Saw, Table];
                k[202] = 1.; // Pad mix
                k[198] = 0.45;
                self.routes[crate::morph::connection(MAIN_MOD, 0)] = Route {
                    depth: 0.9,
                    ..Default::default()
                };
                self.routes[crate::morph::connection(AUX_MOD, 1)] = Route {
                    depth: 0.9,
                    ..Default::default()
                };
                k[effect(SPECTRAL) + POWER] = 1.;
                k[effect(SPECTRAL)] = 0.7;
                k[effect(SPECTRAL) + 5] = 1.;
                self.design.input.spectral_mode = SpectralMode::Carve;
                self.design.input.spectral_source = 0;
            }
        }
    }
    pub fn valid(&self) -> bool {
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
            && matches!(self.format, 2 | 3)
            && self.cue < FIRST + SLOTS.len()
            && self.routes.len() == CONNECTIONS
            && self.routes.iter().all(|r| r.depth.abs() <= 1.)
            && self
                .design
                .gestures
                .iter()
                .all(|g| g.valid())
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
        let mut setup = self.setup.clone();
        setup.name = name.into();
        #[derive(Serialize)]
        struct Borrowed<'a> {
            format: u8,
            setup: &'a Setup,
            live: &'a Patch,
            bank: &'a Bank,
            design: &'a Design,
            library: &'a Library,
            routes: &'a [Route],
            cue: usize,
            fade: f32,
            morph: &'a [f32; 6],
            macros: &'a [f32; 4],
        }
        let wire = Borrowed {
            format: self.format,
            setup: &setup,
            live: &self.live,
            bank: &self.bank,
            design: &self.design,
            library: &self.library,
            routes: &self.routes,
            cue: self.cue,
            fade: self.fade,
            morph: &self.morph,
            macros: &self.macros,
        };
        let data = serde_json::to_vec(&wire).map_err(|_| "Invalid preset")?;
        if data.len() > 128 * 1024 * 1024 {
            return Err("Preset too large");
        }
        let tmp = folder.join(".tableau-save.tmp");
        let mut file = fs::File::create(&tmp).map_err(|_| "Cannot save preset")?;
        file.write_all(&data)
            .and_then(|_| file.sync_all())
            .map_err(|_| "Cannot write preset")?;
        drop(file);
        fs::rename(&tmp, &path).map_err(|_| "Cannot save preset")?;
        Ok(path)
    }
    pub fn load(path: &Path) -> Result<Self, &'static str> {
        let file = fs::File::open(path).map_err(|_| "Cannot open preset")?;
        if file.metadata().map_err(|_| "Cannot read preset")?.len() > 128 * 1024 * 1024 {
            return Err("Preset too large");
        }
        let mut p: Self =
            serde_json::from_reader(std::io::BufReader::new(file)).map_err(|_| "Invalid preset")?;
        if matches!(p.routes.len(), 126 | 150) {
            p.routes.resize(CONNECTIONS, Route::default());
        }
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
        for (index, preset) in SHIPPED.iter().enumerate() {
            let name = preset.name;
            let patch = Program::shipped(index);
            assert!(patch.valid(), "{name}");
            assert!(!preset.tags.is_empty(), "{name} missing tags");
            for tag in preset.tags {
                assert!(TAGS.contains(tag), "{name} invalid tag {tag}");
            }
            assert!(!SHIPPED[..index].iter().any(|p| p.name == name), "{name}");
            assert!(!voices.contains(&patch.live.knobs), "{name}");
            voices.push(patch.live.knobs);
            engine.reset();
            engine.settings.design = *patch.design;
            engine.configure(
                &patch.bank,
                *patch.live,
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
