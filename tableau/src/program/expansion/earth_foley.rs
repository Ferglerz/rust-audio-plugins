//! Earth, Concrete & Foley bank (50 presets):
//! Organic, earthy, textural, full-range instruments and foley resonators inspired by
//! close-mic acoustic proximity and mineral/architectural resonances (concrete, stone,
//! gravel, clay, terracotta, timber, bark, reeds, paper, felt, breath).
use super::helpers::*;
use crate::{
    assets::{Clip, Custom, Drawing, NoiseColor, Source::*},
    effects::{ChorusMode, CHORUS, COMP, DELAY, FLANGER, PHASER, REVERB, SHAPER, STEREOIZER},
    patch::*,
    performance::{GlideCurve, GlideMode, Mode},
    program::{Program, ShippedPreset},
    spectrum::Transform,
    studio::{
        Analysis, BodyPlace, CORE_BANK, CORE_COMB_MINUS, CORE_COMB_PLUS, CORE_CUT_WARP,
        CORE_DIODE, CORE_FORMANT, CORE_IR3109, CORE_K35, CORE_PIPE, CORE_RES_WARP, CORE_SEM,
        CORE_STRING, CORE_SVF_12,
    },
    waves::LEN,
};
use std::{
    f32::consts::TAU,
    sync::{Arc, OnceLock},
};

const fn earth(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Earth, Concrete & Foley",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 50] = [
    // 0..10 Concrete, Masonry & Brutalist Architecture
    earth("Poured Concrete Slab",    &["Texture", "Percussion", "Real"], ["Slab", "Dry Matte", "Heavy Impact", "Rebar Ring", "Close Tap"]),
    earth("Brutalist Hallway Drone", &["Pad", "Texture", "Deep"],        ["Hallway", "Sub Vault", "Bowed Wall", "Stairwell", "Damp"]),
    earth("Hollow Cinderblock",      &["Percussion", "Pluck", "Real"],   ["Block", "Muffled", "Knuckle", "Dry Stack", "Rim"]),
    earth("Subway Tunnel Rumble",    &["Bass", "Texture"],               ["Tunnel", "Deep Rail", "Grind", "Cavern", "Distant"]),
    earth("Rebar Tension Bow",       &["Lead", "Expressive", "Texture"], ["Rebar", "Rust", "Strain", "Bridge", "Snap"]),
    earth("Wet Cement Slap",         &["Percussion", "Bass", "Real"],    ["Cement", "Heavy", "Splash", "Trowel", "Dry"]),
    earth("Stairwell Concrete Clap", &["Percussion", "FX", "Real"],      ["Stairwell", "Close", "Slapback", "Garage", "Tight"]),
    earth("Culvert Pipe Organ",      &["Keys", "Texture", "Hybrid"],     ["Culvert", "Sub", "Draft", "Drainage", "Short"]),
    earth("Plaster Wall Crackle",    &["Texture", "FX", "Hybrid"],       ["Plaster", "Hairline", "Flake", "Dust", "Knock"]),
    earth("Monolith Bass Pillar",    &["Bass", "Expressive"],            ["Monolith", "Bedrock", "Fracture", "Vault", "Thud"]),
    // 10..20 Stone, Slate, Gravel & Mineral Foley
    earth("Basalt Lithophone",       &["Bell", "Pluck", "Real"],         ["Basalt", "Felt", "Chisel", "Cavern", "Damp"]),
    earth("Crushed Gravel Steps",    &["Percussion", "Texture", "Real"], ["Gravel", "Soft Soil", "Crunch", "Scree", "Step"]),
    earth("Wet Slate Raindrop",      &["Pluck", "Bell", "Real"],         ["Slate", "Mist", "Splash", "Pool", "Drop"]),
    earth("Granite Drag Pad",        &["Pad", "Texture", "Deep"],        ["Granite", "Heavy", "Friction", "Faultline", "Still"]),
    earth("Pebble Rattler",          &["Percussion", "Seq", "Real"],     ["Pebbles", "River", "Dry Shake", "Cascade", "Tap"]),
    earth("Obsidian Edge Bow",       &["Lead", "Expressive", "Texture"], ["Obsidian", "Dark", "Razor", "Glassy", "Flick"]),
    earth("Sandstone Friction",      &["Texture", "Keys", "Hybrid"],     ["Sandstone", "Soft", "Abrasion", "Desert", "Brush"]),
    earth("Limestone Cave Drip",     &["Bell", "FX", "Real"],            ["Cave", "Close", "Echo", "Stalactite", "Plink"]),
    earth("Shale Fracture Keys",     &["Keys", "Texture", "Hybrid"],     ["Shale", "Warm", "Split", "Slate Hall", "Crisp"]),
    earth("Bedrock Seismic Sub",     &["Bass", "Pad"],                   ["Bedrock", "Quiet", "Tremor", "Deep Shift", "Pulse"]),
    // 20..30 Earth, Clay, Terracotta & Porous Vessels
    earth("Terracotta Udu Pot",      &["Percussion", "Bass", "Real"],    ["Udu", "Palm", "Side Hole", "Dry Rim", "Tap"]),
    earth("Kiln Clay Marimba",       &["Keys", "Pluck", "Real"],         ["Kiln", "Wool", "Fired", "Room", "Muted"]),
    earth("Damp Loam Pad",           &["Pad", "Texture", "Deep"],        ["Loam", "Root", "Humus", "Rain", "Moss"]),
    earth("Porous Clay Flute",       &["Lead", "Expressive", "Real"],    ["Ocarina", "Breath", "Overblow", "Dusty", "Short"]),
    earth("Cracked Mud Bass",        &["Bass", "Texture"],               ["Mud", "Deep", "Dry Crust", "Squelch", "Thump"]),
    earth("Earthenware Shards",      &["Percussion", "Bell", "Real"],    ["Shards", "Soft", "Shatter", "Sweep", "Click"]),
    earth("Adobe Room Resonance",    &["Pad", "Keys", "Texture"],        ["Adobe", "Sunbaked", "Dusty", "Courtyard", "Dry"]),
    earth("Subsoil Root Drone",      &["Bass", "Pad", "Deep"],           ["Subsoil", "Deep", "Mycelium", "Creak", "Earth"]),
    earth("Pottery Wheel Hum",       &["Texture", "Seq", "Hybrid"],      ["Wheel", "Wet", "Spin", "Slip", "Stop"]),
    earth("Dusty Terracotta Keys",   &["Keys", "Real"],                  ["Terracotta", "Felt", "Crisp", "Airy", "Short"]),
    // 30..40 Wood, Bark, Reeds, Paper & Botanical Foley
    earth("Hollow Cedar Log",        &["Percussion", "Bass", "Real"],    ["Cedar", "Felt", "Knuckle", "Forest", "Rim"]),
    earth("Creaking Timber Bow",     &["Lead", "Texture", "Expressive"], ["Timber", "Groan", "Hull", "Strain", "Snap"]),
    earth("Dry Twigs & Bark",        &["Percussion", "Texture", "Real"], ["Twigs", "Moss", "Snap", "Brush", "Crack"]),
    earth("Parchment Brush Pad",     &["Pad", "Texture", "Hybrid"],      ["Parchment", "Soft", "Rustle", "Scroll", "Dry"]),
    earth("Bamboo Grove Wind",       &["Pad", "Texture", "Real"],        ["Bamboo", "Still", "Gust", "Clatter", "Hollow"]),
    earth("Resin Gut Pluck",         &["Pluck", "Expressive", "Real"],   ["Gut", "Thumb", "Rosin", "Body", "Mute"]),
    earth("Driftwood Marimba",       &["Keys", "Pluck", "Real"],         ["Driftwood", "Soft", "Sunbleached", "Tide", "Dry"]),
    earth("Dry Reed Clarinet",       &["Lead", "Expressive", "Real"],    ["Reed", "Warm", "Buzz", "Breath", "Staccato"]),
    earth("Autumn Leaf Scatter",     &["Texture", "FX", "Hybrid"],       ["Leaves", "Calm", "Gust", "Crunch", "Dry"]),
    earth("Cello Rosin Proximity",   &["Pad", "Expressive", "Real"],     ["Rosin", "Sul Tasto", "Sul Pont", "Harmonic", "Pizz"]),
    // 40..50 Close-Mic Foley Hybrids & Full-Range Tactile Concepts
    earth("Contact Mic Table",       &["Percussion", "Bass", "Real"],    ["Table", "Palm", "Scrape", "Resonate", "Knock"]),
    earth("Felt & Wool Piano",       &["Keys", "Real", "Expressive"],    ["Felt", "Intimate", "Hammers", "Warm Room", "Muted"]),
    earth("Breath & Throat Drone",   &["Pad", "Expressive", "Texture"],  ["Throat", "Whisper", "Overtone", "Chest", "Hush"]),
    earth("Heavy Canvas Snap",       &["Percussion", "FX", "Real"],      ["Canvas", "Soft", "Whip", "Sail", "Tap"]),
    earth("Subterranean Boiler",     &["Bass", "Texture", "FX"],         ["Boiler", "Idle", "Steam", "Iron Pipe", "Clank"]),
    earth("Sand & Sub Bass",         &["Bass", "Hybrid"],                ["Sand", "Deep", "Sift", "Dune", "Pluck"]),
    earth("Rain On Tin & Stone",     &["Texture", "Pad", "Deep"],        ["Rain", "Drizzle", "Downpour", "Stone Porch", "Mist"]),
    earth("Woven Rope Tension",      &["Pluck", "Texture", "Expressive"],["Rope", "Slack", "Taut", "Creak", "Snap"]),
    earth("Charcoal & Chalk Lead",   &["Lead", "Texture", "Hybrid"],     ["Charcoal", "Soft", "Scratch", "Dust", "Stab"]),
    earth("Earth Choir Full",        &["Pad", "Texture", "Deep"],        ["Earth", "Cavern", "Mineral", "Cathedral", "Still"]),
];

// Calibrated via expansion audit test.
#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    1.09, 0.271, 2.73, 0.979, 1.23, 1.18, 0.785, 0.712, 3.0, 0.619,
    0.936, 4.7, 1.2, 1.0, 1.74, 0.524, 1.59, 3.01, 1.0, 0.757,
    1.42, 0.737, 0.757, 1.39, 1.2, 1.02, 0.982, 0.701, 0.884, 0.747,
    0.806, 0.972, 1.39, 3.72, 1.71, 0.501, 0.723, 1.03, 0.924, 0.964,
    0.587, 0.922, 1.24, 1.36, 0.476, 0.47, 4.45, 0.574, 0.974, 0.606,
];

// ---------------- Bespoke Synthesized Close-Mic Foley Clips ----------------

fn lcg(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*state >> 8) as f32 / 16777216.) * 2. - 1.
}

fn make_clip(name: &str, frames: usize, mut gen: impl FnMut(usize, f32) -> [f32; 2]) -> Arc<Clip> {
    let rate = 48000u32;
    let mut raw = Vec::with_capacity(frames);
    let mut peak = 0.001_f32;
    for i in 0..frames {
        let s = gen(i, i as f32 / rate as f32);
        peak = peak.max(s[0].abs()).max(s[1].abs());
        raw.push(s);
    }
    let scale = 28000. / peak;
    let pcm: Vec<[i16; 2]> = raw
        .into_iter()
        .map(|[l, r]| [(l * scale).clamp(-32767., 32767.) as i16, (r * scale).clamp(-32767., 32767.) as i16])
        .collect();
    Arc::new(Clip {
        analysis: Analysis::new(&pcm, rate),
        name: name.into(),
        rate,
        pcm,
    })
}

/// Close-mic concrete slab impact: dense flexural plate modes + aggregate sand burst.
fn concrete_slab_clip() -> Arc<Clip> {
    static C: OnceLock<Arc<Clip>> = OnceLock::new();
    C.get_or_init(|| {
        let mut s_l = 0x51a8_1921u32;
        let mut s_r = 0x9b2c_4173u32;
        let mut lp_l = 0.0_f32;
        let mut lp_r = 0.0_f32;
        // Dense stiff masonry plate ratios tuned around C4 (261.6 Hz) + deep sub slab
        let modes = [0.5, 1.0, 1.47, 2.13, 2.89, 3.74, 4.91, 6.38, 8.12];
        make_clip("Concrete slab.wav", 16384, |_, t| {
            let env_sub = (t * 800.).min(1.) * (-t * 11.).exp();
            let env_mid = (t * 2200.).min(1.) * (-t * 22.).exp();
            let env_grit = (-t * 48.).exp();
            let mut body_l = 0.;
            let mut body_r = 0.;
            for (k, &r) in modes.iter().enumerate() {
                let f = 261.6256 * r;
                let damp = (-t * (10. + k as f32 * 5.2)).exp();
                let amp = 1. / (1. + k as f32 * 0.55);
                let ph = TAU * f * t;
                body_l += amp * damp * ph.sin();
                body_r += amp * damp * (ph + 0.14 * k as f32).sin();
            }
            let n_l = lcg(&mut s_l);
            let n_r = lcg(&mut s_r);
            lp_l += 0.24 * (n_l - lp_l);
            lp_r += 0.24 * (n_r - lp_r);
            let grit_l = (n_l - lp_l) * env_grit * 0.65;
            let grit_r = (n_r - lp_r) * env_grit * 0.65;
            let thump = (TAU * 92. * t * (1. + 0.8 * (-t * 40.).exp())).sin() * env_sub * 0.72;
            [thump + body_l * env_mid * 0.42 + grit_l, thump + body_r * env_mid * 0.42 + grit_r]
        })
    })
    .clone()
}

/// Close-mic crushed gravel & coarse stone scrape: micro-grain stereo impulse cloud.
fn gravel_scrape_clip() -> Arc<Clip> {
    static C: OnceLock<Arc<Clip>> = OnceLock::new();
    C.get_or_init(|| {
        let mut rng = 0x73c1_9e4du32;
        let mut lp_l = 0.0_f32;
        let mut lp_r = 0.0_f32;
        let mut bp_l = 0.0_f32;
        let mut bp_r = 0.0_f32;
        make_clip("Gravel scrape.wav", 16384, |_, t| {
            let env = (t * 60.).min(1.) * (1. - (t / 0.341).powf(2.2)).max(0.);
            let n_l = lcg(&mut rng);
            let n_r = lcg(&mut rng);
            // Sparse sharp stone-on-stone grain micro-pops
            let pop_l = if lcg(&mut rng) > 0.962 { lcg(&mut rng) * 2.4 } else { 0. };
            let pop_r = if lcg(&mut rng) > 0.962 { lcg(&mut rng) * 2.4 } else { 0. };
            lp_l += 0.06 * (n_l + pop_l - lp_l);
            lp_r += 0.06 * (n_r + pop_r - lp_r);
            bp_l += 0.32 * (n_l + pop_l - lp_l - bp_l);
            bp_r += 0.32 * (n_r + pop_r - lp_r - bp_r);
            let base = 0.34 * (TAU * 261.6256 * t).sin() + 0.18 * (TAU * 130.81 * t).sin();
            [(base * 0.45 + bp_l * 0.85 + lp_l * 0.5) * env, (base * 0.45 + bp_r * 0.85 + lp_r * 0.5) * env]
        })
    })
    .clone()
}

/// Close-mic wet slate knock & droplet resonance: crystalline top + dark mineral body.
fn wet_slate_clip() -> Arc<Clip> {
    static C: OnceLock<Arc<Clip>> = OnceLock::new();
    C.get_or_init(|| {
        let mut rng = 0x24f8_60a5u32;
        let ratios = [1.0, 1.58, 2.43, 3.61, 5.18, 7.04];
        make_clip("Wet slate.wav", 16384, |_, t| {
            let drop_ph = TAU * (523.25 * (1. + 0.65 * (1. - (-t * 28.).exp()))) * t;
            let drop = drop_ph.sin() * (-t * 24.).exp() * 0.55;
            let mut l = drop;
            let mut r = drop;
            for (k, &rat) in ratios.iter().enumerate() {
                let damp = (-t * (7. + k as f32 * 4.5)).exp();
                let a = TAU * 261.6256 * rat * t;
                let w = 0.55 / (1. + k as f32 * 0.45);
                l += w * damp * a.sin();
                r += w * damp * (a + 0.22 * k as f32).sin();
            }
            let splash = lcg(&mut rng) * (-t * 65.).exp() * 0.35;
            [l + splash, r - splash * 0.8]
        })
    })
    .clone()
}

/// Close-mic hollow cedar log knock & fibrous bark crackle.
fn dry_wood_bark_clip() -> Arc<Clip> {
    static C: OnceLock<Arc<Clip>> = OnceLock::new();
    C.get_or_init(|| {
        let mut rng = 0x89d3_221bu32;
        let mut lp = 0.0_f32;
        let wood = [1.0, 2.36, 3.88, 5.62, 8.15];
        make_clip("Dry wood bark.wav", 16384, |_, t| {
            let mut l = 0.;
            let mut r = 0.;
            for (k, &rat) in wood.iter().enumerate() {
                let damp = (-t * (12. + k as f32 * 8.5)).exp();
                let a = TAU * 261.6256 * rat * t;
                let w = 0.7 / (1. + k as f32 * 0.6);
                l += w * damp * a.sin();
                r += w * damp * (a + 0.11 * k as f32).sin();
            }
            let n = lcg(&mut rng);
            let snap = if lcg(&mut rng) > 0.975 && t < 0.14 { n * 1.6 } else { 0. };
            lp += 0.18 * (n * (-t * 36.).exp() + snap - lp);
            let hollow = (TAU * 130.81 * t).sin() * (-t * 15.).exp() * 0.55;
            [hollow + l * 0.5 + lp * 0.65, hollow + r * 0.5 + (lp - snap * 0.3) * 0.65]
        })
    })
    .clone()
}

/// Close-mic terracotta kiln vessel thump & porous clay scrape.
fn clay_kiln_clip() -> Arc<Clip> {
    static C: OnceLock<Arc<Clip>> = OnceLock::new();
    C.get_or_init(|| {
        let mut rng = 0x3b71_c4e9u32;
        let mut lp = 0.0_f32;
        let clay = [1.0, 1.82, 2.94, 4.35, 6.21];
        make_clip("Clay kiln.wav", 16384, |_, t| {
            // Subtle Helmholtz pitch scoop like palm hitting an udu/terracotta vessel
            let scoop = 1. + 0.12 * (-t * 32.).exp();
            let cavity = (TAU * 261.6256 * 0.5 * scoop * t).sin() * (-t * 9.5).exp() * 0.75;
            let mut rim_l = 0.;
            let mut rim_r = 0.;
            for (k, &rat) in clay.iter().enumerate() {
                let damp = (-t * (11. + k as f32 * 6.0)).exp();
                let a = TAU * 261.6256 * rat * t;
                let w = 0.55 / (1. + k as f32 * 0.55);
                rim_l += w * damp * a.sin();
                rim_r += w * damp * (a + 0.18 * k as f32).sin();
            }
            let dust = lcg(&mut rng) * (-t * 30.).exp();
            lp += 0.22 * (dust - lp);
            [cavity + rim_l * 0.45 + lp * 0.38, cavity + rim_r * 0.45 - lp * 0.32]
        })
    })
    .clone()
}

// ---------------- Bespoke Earthy / Concrete Custom Wavetables ----------------

fn build_earth_table(
    name: &str,
    frames: usize,
    transform: Transform,
    sample_fn: impl Fn(usize, f32) -> f32,
) -> Arc<Custom> {
    let cycles: Vec<Vec<f32>> = (0..frames)
        .map(|f| {
            let mut row: Vec<f32> = (0..LEN)
                .map(|n| sample_fn(f, n as f32 / LEN as f32))
                .collect();
            let peak = row.iter().fold(0.001_f32, |a, &x| a.max(x.abs()));
            for x in &mut row {
                *x /= peak;
            }
            row
        })
        .collect();
    Arc::new(
        Custom::try_from(Drawing {
            name: name.into(),
            cycles,
            transform,
        })
        .expect("valid earth wavetable"),
    )
}

/// Flexural concrete slab / brutalist masonry mode table.
fn concrete_modes() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        let modes = [1., 2., 3., 4., 6., 8., 11., 15., 20., 26.];
        build_earth_table("Concrete Slab", 12, Transform::Shift, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            let mut y = 0.65 * t.sin() + 0.32 * (2. * t).sin();
            for (k, &m) in modes.iter().enumerate() {
                let w = (1. - 0.55 * (1. - u) * (k as f32 / 9.)).max(0.05);
                let bright = (k as f32 / 9.).powf(1.3 - 0.95 * u);
                y += w * bright * (m * t + 0.42 * k as f32 * u).sin() / m.powf(0.72 - 0.24 * u);
            }
            y
        })
    })
    .clone()
}

/// Organic fibrous wood / dark soil / dry reed grain wavetable.
fn loam_grain() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_earth_table("Loam & Wood", 12, Transform::Smear, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            let mut y = 0.72 * t.sin() + 0.24 * (2. * t + 0.3 * u).sin();
            for h in 3..=21 {
                let hf = h as f32;
                let odd_weight = if h % 2 == 1 { 1.0 } else { 0.32 + 0.45 * u };
                let warmth = (-0.16 * (hf - (3. + 7. * u)).powi(2)).exp();
                y += odd_weight * (0.35 + 0.85 * warmth) * (hf * t + 0.15 * hf).sin()
                    / hf.powf(1.15 - 0.45 * u);
            }
            (y * (1. + 0.9 * u)).tanh()
        })
    })
    .clone()
}

/// Basalt / granite / quartz mineral lithophone wavetable.
fn stone_resonator() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        let partials = [1., 2., 3., 5., 7., 10., 14., 19., 25.];
        build_earth_table("Mineral Stone", 12, Transform::Stretch, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            partials
                .iter()
                .enumerate()
                .map(|(k, &r)| {
                    let focus = (-0.38 * (k as f32 - (1. + 6.5 * u)).powi(2)).exp();
                    let base = if k == 0 { 0.75 } else { 0.18 + 0.85 * focus };
                    base * (r * t + 0.55 * k as f32 * u).sin() / r.powf(0.82 - 0.32 * u)
                })
                .sum()
        })
    })
    .clone()
}

/// Close-mic proximity chest / clay cavity / airy breath wavetable.
fn organic_breath() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_earth_table("Organic Breath", 12, Transform::Stretch, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            let mut y = 0.68 * t.sin() + 0.36 * (2. * t).sin() + 0.22 * (3. * t).sin();
            for h in 4..=18 {
                let hf = h as f32;
                let formant = (-0.22 * (hf - (5. + 8. * u)).powi(2)).exp();
                y += (0.12 + 0.75 * formant * (0.25 + 0.75 * u)) * (hf * t + 0.3 * hf).sin()
                    / hf.powf(0.75);
            }
            y
        })
    })
    .clone()
}

/// Helper to configure the 32-mode physical Body resonator cleanly.
#[allow(clippy::too_many_arguments)]
fn set_body(
    p: &mut Program,
    place: BodyPlace,
    mix: f32,
    material: f32,
    strike: f32,
    bow: f32,
    decay: f32,
    damp: f32,
    tune_semi: f32,
    bright: f32,
    stiff: f32,
    pickup: f32,
    modes: f32,
    mallet: f32,
) {
    p.design.body_place = place;
    let k = &mut p.live.knobs;
    k[BODY] = mix.clamp(0., 1.);
    k[225] = material.clamp(0., 1.);
    k[226] = strike.clamp(0., 1.);
    k[227] = bow.clamp(0., 1.);
    k[228] = decay.clamp(0., 1.);
    k[229] = damp.clamp(0., 1.);
    k[231] = (0.5 + tune_semi / 48.).clamp(0., 1.);
    k[232] = bright.clamp(0., 1.);
    k[233] = stiff.clamp(0., 1.);
    k[235] = pickup.clamp(0., 1.);
    k[236] = modes.clamp(0., 1.);
    k[237] = mallet.clamp(0., 1.);
}

fn set_earth_orbit(p: &mut Program, i: usize, period_sec: f32) {
    let mut path = [[0.5, 0.5]; 24];
    for (j, pt) in path.iter_mut().enumerate() {
        let th = TAU * j as f32 / 24.;
        let r = 0.34;
        *pt = if i % 2 == 0 {
            [0.5 + r * th.sin(), 0.5 + r * 0.8 * (2. * th).sin()]
        } else {
            [0.5 + r * th.cos(), 0.5 + r * th.sin()]
        };
    }
    set_orbit_path(p, 1.0, (40. / period_sec.max(4.)).log2() / 8., 0.08, 0.14, &path);
}

pub(super) fn build(p: &mut Program, i: usize) {
    p.setup.mode = Mode::Poly;
    p.setup.glide_mode = GlideMode::Rate;
    p.setup.glide_curve = GlideCurve::EaseOut;

    match i {
        // ============== CHAPTER 1: CONCRETE, MASONRY & BRUTALIST ARCHITECTURE (0..10) ==============
        0 => {
            // Poured Concrete Slab: close-mic slab impact + flexural 28-mode Body + aggregate grit
            set_osc(p, 0, Sample, 0., 0.48, 0.54, 0.5);
            p.library.clips[0] = Some(concrete_slab_clip());
            p.live.knobs[grain(0)] = 0.18;
            p.live.knobs[grain(0) + 2] = 0.24;
            set_osc(p, 1, Table, -12., 0.52, 0.42, 0.36);
            p.library.tables[1] = Some(concrete_modes());
            set_osc(p, 2, Noise, 0., 0.5, 0.18, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            set_body(p, BodyPlace::Parallel, 0.28, 4.45 / 6., 0.82, 0., 0.34, 0.62, -12., 0.56, 0.58, 0.34, 0.88, 0.28);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.62;
            p.live.knobs[RES] = 0.28;
            set_all_adsr(&mut p.live.knobs, [2., 620., 0.02, 260.], [2., 480., 0.06, 220.], [2., 160., 0., 90.], [2., 80., 0., 40.]);
            p.live.depth[VELOCITY][232] = 0.34;
            p.live.depth[PRESSURE][233] = 0.32;
            p.live.depth[SLIDE][235] = 0.62;
            p.live.depth[MOD_WHEEL][POS_B] = 0.48;
            set_fx(&mut p.live.knobs, REVERB, [0.44, 0.42, 0.62, 0.88, 0.08, 0.24]);
        }
        1 => {
            // Brutalist Hallway Drone (Deep + Pad): architectural concrete chamber + bowed wall
            p.library.tables[0] = Some(concrete_modes());
            set_osc(p, 0, Table, -12., 0.40, 0.48, 0.24);
            set_osc(p, 1, Noise, 0., 0.60, 0.28, 0.5);
            p.library.noise_color[1] = NoiseColor::Brown;
            set_osc(p, 2, Sample, -12., 0.5, 0.34, 0.5);
            p.library.clips[2] = Some(concrete_slab_clip());
            p.live.knobs[grain(2)] = 1.0;
            p.live.knobs[grain(2) + 2] = 0.52;
            p.live.knobs[grain(2) + 3] = 0.68;
            p.live.knobs[grain(2) + 6] = 0.86;
            p.live.knobs[grain(2) + 9] = 0.90;
            set_body(p, BodyPlace::PreFilters, 0.14, 4.65 / 6., 0.30, 0.34, 0.68, 0.52, -12., 0.44, 0.54, 0.42, 0.92, 0.55);
            for j in 0..3 {
                p.live.knobs[FILTER_SENDS[j]] = 1.;
                p.live.knobs[FILTER_SENDS[j] + 1] = 1.;
                p.live.knobs[FILTER_SENDS[j] + 2] = 1.;
            }
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            set_core(&mut p.live.knobs, 1, CORE_COMB_PLUS);
            set_core(&mut p.live.knobs, 2, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[CUT2] = 0.52;
            p.live.knobs[CUT3] = 0.38;
            p.live.knobs[RES] = 0.54;
            p.live.knobs[RES2] = 0.48;
            set_all_adsr(&mut p.live.knobs, [520., 2800., 0.88, 3400.], [1650., 3400., 0.80, 4200.], [2800., 3800., 0.74, 4800.], [40., 300., 0., 160.]);
            set_formula(p, 0, period_rate(19.0), false, "t", None);
            set_formula(p, 1, period_rate(14.3), false, "0.5-0.5*cos(t-m3)", None);
            p.live.depth[12][BLEND_X] = 0.46;
            p.live.depth[12][POS_A] = 0.44;
            p.live.depth[PRESSURE][227] = 0.34;
            p.live.depth[SLIDE][BLEND_Y] = 0.56;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_earth_orbit(p, i, 28.);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.84, 0.54, 0.94, 0.18, 0.44]);
        }
        2 => {
            // Hollow Cinderblock (Pluck + Percussion): dry porous block knock + cavity resonance
            set_osc(p, 0, Sample, 0., 0.48, 0.52, 0.5);
            p.library.clips[0] = Some(concrete_slab_clip());
            set_osc(p, 1, Triangle, -12., 0.52, 0.38, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.20, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            set_body(p, BodyPlace::PostFilters, 0.26, 4.85 / 6., 0.88, 0., 0.24, 0.66, 0., 0.54, 0.46, 0.26, 0.32, 0.16);
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.52;
            p.live.knobs[TRACK] = 0.88;
            set_all_adsr(&mut p.live.knobs, [2., 340., 0., 130.], [2., 260., 0., 95.], [2., 52., 0., 30.], [2., 50., 0., 28.]);
            p.live.depth[VELOCITY][CUTOFF] = 0.24;
            p.live.depth[PRESSURE][RES] = 0.26;
            p.live.depth[SLIDE][235] = 0.58;
            set_fx(&mut p.live.knobs, REVERB, [0.42, 0.38, 0.66, 0.86, 0.08, 0.20]);
        }
        3 => {
            // Subway Tunnel Rumble: architectural sub-bass + rail gravel scrape on glides
            p.setup.mode = Mode::Legato;
            p.library.tables[1] = Some(concrete_modes());
            set_osc(p, 0, Triangle, -24., 0.5, 0.56, 0.5);
            set_osc(p, 1, Table, -12.03, 0.46, 0.40, 0.32);
            set_osc(p, 2, Sample, 0., 0.54, 0.28, 0.5);
            p.library.clips[2] = Some(gravel_scrape_clip());
            p.live.knobs[grain(2)] = 1.0;
            p.live.knobs[grain(2) + 2] = 0.28;
            p.live.knobs[grain(2) + 3] = 0.66;
            p.live.knobs[grain(2) + 6] = 0.82;
            p.live.knobs[GLIDE] = 0.24;
            p.live.knobs[SERIES] = 0.72;
            set_core(&mut p.live.knobs, 0, CORE_K35);
            set_core(&mut p.live.knobs, 1, CORE_COMB_MINUS);
            p.live.knobs[CUTOFF] = 0.34;
            p.live.knobs[RES] = 0.38;
            p.live.knobs[CUT2] = 0.48;
            p.live.knobs[RES2] = 0.54;
            p.live.knobs[DRIVE_A] = 0.26;
            set_all_adsr(&mut p.live.knobs, [18., 1200., 0.86, 480.], [28., 1400., 0.82, 540.], [12., 900., 0.72, 380.], [10., 120., 0., 60.]);
            p.live.depth[GLIDE_VELOCITY][POS_C + 4] = 0.42;
            p.live.depth[GLIDE_VELOCITY][CUT2] = 0.34;
            p.live.depth[PRESSURE][CUTOFF] = 0.26;
            p.live.depth[SLIDE][POS_B] = 0.48;
            p.live.depth[MOD_WHEEL][CUT2] = 0.34;
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.58, 0.92, 0.14, 0.30]);
        }
        4 => {
            // Rebar Tension Bow: bowed metal-in-concrete + sub structural pillar
            p.setup.mode = Mode::Legato;
            p.library.tables[0] = Some(concrete_modes());
            set_osc(p, 0, Table, 0., 0.48, 0.44, 0.54);
            set_osc(p, 1, Sine, -12., 0.52, 0.38, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.12, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            p.live.knobs[GLIDE] = 0.20;
            set_body(p, BodyPlace::PreFilters, 0.24, 2.55 / 6., 0.24, 0.64, 0.62, 0.34, 0., 0.62, 0.52, 0.38, 0.78, 0.32);
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.56;
            p.live.knobs[RES] = 0.44;
            set_all_adsr(&mut p.live.knobs, [85., 1400., 0.84, 520.], [110., 1600., 0.86, 620.], [24., 820., 0.48, 280.], [10., 120., 0., 60.]);
            p.live.depth[GLIDE_VELOCITY][227] = 0.32;
            p.live.depth[PRESSURE][227] = 0.34;
            p.live.depth[SLIDE][235] = 0.64;
            p.live.depth[MOD_WHEEL][POS_A] = 0.42;
            set_fx(&mut p.live.knobs, REVERB, [0.78, 0.74, 0.50, 0.92, 0.16, 0.34]);
        }
        5 => {
            // Wet Cement Slap: dense sub mortar impact + wet splash top
            set_osc(p, 0, Sine, -19., 0.5, 0.58, 0.5);
            set_osc(p, 1, Sample, 0., 0.48, 0.46, 0.5);
            p.library.clips[1] = Some(wet_slate_clip());
            set_osc(p, 2, Noise, 0., 0.52, 0.22, 0.5);
            p.library.noise_color[2] = NoiseColor::Brown;
            set_body(p, BodyPlace::Parallel, 0.24, 4.15 / 6., 0.92, 0., 0.26, 0.68, -12., 0.44, 0.38, 0.28, 0.64, 0.54);
            set_curve_env(p, ENV6, &[(0., 1., -0.88), (0.35, 0.06, 0.), (1., 0., 0.)], 0.11, 0, 2, 1, 1, false);
            p.live.depth[ENV6][POS_A + 1] = 0.34;
            p.live.depth[ENV6][CUTOFF] = 0.30;
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.34;
            set_all_adsr(&mut p.live.knobs, [2., 420., 0., 140.], [2., 240., 0., 95.], [2., 90., 0., 45.], [2., 60., 0., 30.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.28;
            p.live.depth[SLIDE][DRIVE_A] = 0.38;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.30;
            set_fx(&mut p.live.knobs, COMP, [0.38, 0.62, 0.14, 0.38, 0.48, 0.85]);
        }
        6 => {
            // Stairwell Concrete Clap: raw close-mic masonry palm hit + tight reflection comb
            set_osc(p, 0, Sample, 0., 0.46, 0.54, 0.5);
            p.library.clips[0] = Some(concrete_slab_clip());
            set_osc(p, 1, Noise, 0., 0.54, 0.34, 0.5);
            p.library.noise_color[1] = NoiseColor::White;
            set_osc(p, 2, Sine, -12., 0.5, 0.36, 0.5);
            set_body(p, BodyPlace::Parallel, 0.22, 4.75 / 6., 0.86, 0., 0.22, 0.52, 0., 0.68, 0.54, 0.48, 0.72, 0.12);
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.56;
            set_all_adsr(&mut p.live.knobs, [2., 340., 0., 140.], [2., 120., 0., 65.], [2., 240., 0., 95.], [2., 50., 0., 30.]);
            p.live.depth[PRESSURE][RES] = 0.28;
            p.live.depth[SLIDE][CUTOFF] = -0.26;
            p.live.depth[MOD_WHEEL][effect(REVERB) + 5] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.58, 0.52, 0.42, 0.92, 0.06, 0.34]);
        }
        7 => {
            // Culvert Pipe Organ: full-range concrete storm-drain columns shifted by Chord Span
            p.library.tables[0] = Some(organic_breath());
            p.library.tables[1] = Some(concrete_modes());
            set_osc(p, 0, Table, 0., 0.42, 0.48, 0.36);
            set_osc(p, 1, Table, -12.03, 0.58, 0.44, 0.26);
            set_osc(p, 2, Noise, 0., 0.5, 0.14, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            set_core(&mut p.live.knobs, 1, CORE_FORMANT);
            p.live.knobs[FILTER_SENDS[1]] = 0.85;
            p.live.knobs[FILTER_SENDS[1] + 2] = 1.0;
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.52;
            p.live.knobs[CUT2] = 0.52;
            p.live.knobs[RES2] = 0.46;
            p.live.knobs[MODE2] = 0.34;
            set_all_adsr(&mut p.live.knobs, [68., 1600., 0.88, 920.], [92., 1800., 0.86, 1050.], [45., 1200., 0.58, 480.], [12., 140., 0., 60.]);
            p.live.depth[CHORD_SPAN][CUTOFF] = 0.26;
            p.live.depth[CHORD_SPAN][MODE2] = 0.44;
            p.live.depth[PRESSURE][MODE2] = 0.36;
            p.live.depth[SLIDE][POS_A] = 0.44;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.50, 0.94, 0.16, 0.38]);
        }
        8 => {
            // Plaster Wall Crackle: close-mic settling mortar + deep foundation sine
            set_osc(p, 0, Sample, 0., 0.44, 0.48, 0.5);
            p.library.clips[0] = Some(gravel_scrape_clip());
            p.live.knobs[grain(0)] = 1.0;
            p.live.knobs[grain(0) + 2] = 0.14;
            p.live.knobs[grain(0) + 3] = 0.72;
            p.live.knobs[grain(0) + 6] = 0.90;
            set_osc(p, 1, Sine, -24., 0.5, 0.44, 0.5);
            set_osc(p, 2, Noise, 0., 0.56, 0.26, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            set_body(p, BodyPlace::Parallel, 0.22, 5.0 / 6., 0.68, 0., 0.32, 0.64, 0., 0.64, 0.56, 0.36, 0.66, 0.08);
            set_core(&mut p.live.knobs, 0, CORE_BANK);
            p.live.knobs[CUTOFF] = 0.56;
            p.live.knobs[RES] = 0.46;
            set_all_adsr(&mut p.live.knobs, [24., 1200., 0.76, 620.], [42., 1600., 0.84, 820.], [12., 980., 0.68, 420.], [10., 120., 0., 60.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.28;
            p.live.depth[SLIDE][grain(0) + 2] = 0.36;
            p.live.depth[MOD_WHEEL][POS_C + 4] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.56, 0.52, 0.54, 0.90, 0.10, 0.28]);
        }
        9 => {
            // Monolith Bass Pillar: seismic concrete bass with GR pumping aggregate grit
            p.setup.mode = Mode::Legato;
            p.library.tables[0] = Some(concrete_modes());
            set_osc(p, 0, Table, -12., 0.48, 0.52, 0.34);
            set_osc(p, 1, Sine, -24., 0.5, 0.46, 0.5);
            set_osc(p, 2, Noise, 0., 0.52, 0.16, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            p.live.knobs[GLIDE] = 0.16;
            set_body(p, BodyPlace::Parallel, 0.22, 4.5 / 6., 0.72, 0., 0.38, 0.58, -12., 0.52, 0.54, 0.32, 0.82, 0.36);
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.34;
            p.live.knobs[RES] = 0.36;
            p.live.knobs[DRIVE_A] = 0.28;
            set_all_adsr(&mut p.live.knobs, [4., 920., 0.82, 260.], [4., 980., 0.88, 280.], [2., 320., 0.38, 120.], [4., 80., 0., 40.]);
            set_fx(&mut p.live.knobs, COMP, [0.34, 0.66, 0.14, 0.42, 0.62, 0.88]);
            p.live.depth[GAIN_REDUCTION][POS_C + 4] = 0.32;
            p.live.depth[GAIN_REDUCTION][CUTOFF] = 0.20;
            p.live.depth[PRESSURE][POS_A] = 0.42;
            p.live.depth[SLIDE][DRIVE_A] = 0.36;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.32;
        }

        // ============== CHAPTER 2: STONE, SLATE, GRAVEL & MINERAL FOLEY (10..20) ==============
        10 => {
            // Basalt Lithophone (Pluck + Bell): resonant volcanic stone bars + warm sub ground
            p.library.tables[0] = Some(stone_resonator());
            set_osc(p, 0, Table, 0., 0.46, 0.50, 0.44);
            set_osc(p, 1, Sample, 0., 0.54, 0.44, 0.5);
            p.library.clips[1] = Some(wet_slate_clip());
            set_osc(p, 2, Sine, -12., 0.5, 0.28, 0.5);
            set_body(p, BodyPlace::Parallel, 0.24, 5.55 / 6., 0.86, 0., 0.52, 0.36, 0., 0.62, 0.44, 0.34, 0.58, 0.16);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.68;
            p.live.knobs[RES] = 0.22;
            set_all_adsr(&mut p.live.knobs, [2., 1650., 0., 620.], [2., 720., 0., 320.], [2., 920., 0., 380.], [2., 60., 0., 30.]);
            p.live.depth[VELOCITY][POS_A] = 0.34;
            p.live.depth[PRESSURE][232] = 0.34;
            p.live.depth[SLIDE][235] = 0.62;
            set_fx(&mut p.live.knobs, REVERB, [0.72, 0.68, 0.48, 0.92, 0.14, 0.30]);
        }
        11 => {
            // Crushed Gravel Steps: close-mic stereo gravel cloud + heel earth thump
            set_osc(p, 0, Sample, 0., 0.46, 0.56, 0.5);
            p.library.clips[0] = Some(gravel_scrape_clip());
            p.live.knobs[grain(0)] = 0.88;
            p.live.knobs[grain(0) + 2] = 0.16;
            p.live.knobs[grain(0) + 3] = 0.82;
            p.live.knobs[grain(0) + 4] = 0.56;
            p.live.knobs[grain(0) + 6] = 0.92;
            set_osc(p, 1, Sine, -19., 0.5, 0.48, 0.5);
            set_osc(p, 2, Noise, 0., 0.54, 0.24, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            set_curve_env(p, ENV6, &[(0., 1., -0.9), (0.35, 0.05, 0.), (1., 0., 0.)], 0.065, 0, 2, 1, 1, false);
            p.live.depth[ENV6][POS_B + 1] = 0.32;
            set_core(&mut p.live.knobs, 0, CORE_BANK);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.48;
            set_all_adsr(&mut p.live.knobs, [4., 360., 0., 140.], [2., 180., 0., 75.], [2., 220., 0., 85.], [2., 50., 0., 28.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.30;
            p.live.depth[SLIDE][grain(0) + 2] = 0.42;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.46, 0.42, 0.62, 0.88, 0.08, 0.22]);
        }
        12 => {
            // Wet Slate Raindrop (Pluck + Bell): aqueous stone tap + resonant pool sub
            set_osc(p, 0, Sample, 0., 0.46, 0.52, 0.5);
            p.library.clips[0] = Some(wet_slate_clip());
            set_osc(p, 1, Table, 12., 0.54, 0.32, 0.58);
            p.library.tables[1] = Some(stone_resonator());
            set_osc(p, 2, Sine, -12., 0.5, 0.34, 0.5);
            set_body(p, BodyPlace::Parallel, 0.22, 1.45 / 6., 0.78, 0., 0.48, 0.24, 0., 0.64, 0.32, 0.42, 0.48, 0.12);
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            p.live.knobs[CUTOFF] = 0.64;
            p.live.knobs[RES] = 0.46;
            p.live.knobs[TRACK] = 0.92;
            set_all_adsr(&mut p.live.knobs, [2., 920., 0., 380.], [2., 680., 0., 280.], [2., 760., 0., 320.], [2., 50., 0., 28.]);
            p.live.depth[PRESSURE][RES] = 0.28;
            p.live.depth[SLIDE][POS_B] = 0.48;
            set_fx(&mut p.live.knobs, DELAY, [0.48, 0.42, 0.84, 0.38, 0.62, 0.26]);
            set_fx(&mut p.live.knobs, REVERB, [0.78, 0.74, 0.44, 0.94, 0.14, 0.34]);
        }
        13 => {
            // Granite Drag Pad (Deep + Pad): heavy stone friction resynthesis + bowed slab
            set_osc(p, 0, Resynthesis, -12., 0.44, 0.50, 0.5);
            p.library.clips[0] = Some(gravel_scrape_clip());
            p.live.knobs[scan(0) + 1] = 0.22;
            p.live.knobs[scan(0) + 2] = 0.56;
            p.live.knobs[scan(0) + 3] = 0.64;
            set_osc(p, 1, Table, -12.04, 0.56, 0.42, 0.32);
            p.library.tables[1] = Some(concrete_modes());
            set_osc(p, 2, Sine, -24., 0.5, 0.34, 0.5);
            set_body(p, BodyPlace::PreFilters, 0.22, 4.75 / 6., 0.22, 0.52, 0.68, 0.48, -12., 0.48, 0.62, 0.36, 0.86, 0.48);
            set_core(&mut p.live.knobs, 0, CORE_K35);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.36;
            set_all_adsr(&mut p.live.knobs, [480., 2800., 0.88, 3200.], [1450., 3400., 0.84, 3800.], [2100., 3800., 0.80, 4400.], [40., 300., 0., 160.]);
            set_formula(p, 0, period_rate(21.0), false, "t", None);
            set_formula(p, 1, period_rate(15.3), false, "0.5-0.5*cos(t-m3)", None);
            p.live.depth[12][POS_B] = 0.48;
            p.live.depth[12][235] = 0.54;
            p.live.depth[PRESSURE][227] = 0.34;
            p.live.depth[SLIDE][CUTOFF] = 0.28;
            p.live.depth[MOD_WHEEL][scan(0) + 2] = 0.36;
            set_earth_orbit(p, i, 32.);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.84, 0.52, 0.94, 0.18, 0.42]);
        }
        14 => {
            // Pebble Rattler: multi-bounce stone rattle + hollow riverbed low thump
            set_osc(p, 0, Sample, 0., 0.46, 0.52, 0.5);
            p.library.clips[0] = Some(gravel_scrape_clip());
            p.live.knobs[grain(0)] = 0.72;
            p.live.knobs[grain(0) + 2] = 0.12;
            p.live.knobs[grain(0) + 3] = 0.84;
            p.live.knobs[grain(0) + 6] = 0.90;
            set_osc(p, 1, Triangle, -12., 0.54, 0.36, 0.5);
            set_body(p, BodyPlace::Parallel, 0.24, 5.0 / 6., 0.84, 0., 0.22, 0.48, 0., 0.66, 0.54, 0.38, 0.52, 0.08);
            set_curve_env(
                p,
                ENV6,
                &[
                    (0.0, 1.0, -0.88), (0.18, 0.08, 0.),
                    (0.24, 0.86, -0.88), (0.42, 0.06, 0.),
                    (0.48, 0.74, -0.88), (0.64, 0.04, 0.),
                    (0.70, 0.56, -0.88), (0.84, 0.02, 0.),
                    (1.0, 0., 0.),
                ],
                0.56,
                0,
                2,
                7,
                1,
                false,
            );
            p.live.depth[ENV6][POS_A + 4] = 0.42;
            p.live.depth[ENV6][CUTOFF] = 0.36;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.42;
            set_all_adsr(&mut p.live.knobs, [2., 640., 0., 180.], [2., 480., 0., 140.], [2., 60., 0., 30.], [2., 50., 0., 28.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.28;
            p.live.depth[SLIDE][RES] = 0.30;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.30;
            set_fx(&mut p.live.knobs, DELAY, [0.36, 0.40, 0.86, 0.42, 0.68, 0.24]);
        }
        15 => {
            // Obsidian Edge Bow: razor volcanic glass bow + deep basalt sub
            p.setup.mode = Mode::Legato;
            p.library.tables[0] = Some(stone_resonator());
            set_osc(p, 0, Table, 0., 0.48, 0.46, 0.56);
            set_osc(p, 1, Sine, -12., 0.52, 0.38, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.10, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            p.live.knobs[GLIDE] = 0.20;
            set_body(p, BodyPlace::PreFilters, 0.24, 1.65 / 6., 0.20, 0.66, 0.64, 0.26, 0., 0.68, 0.44, 0.46, 0.72, 0.18);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.60;
            p.live.knobs[RES] = 0.32;
            set_all_adsr(&mut p.live.knobs, [75., 1400., 0.84, 580.], [95., 1600., 0.86, 680.], [30., 760., 0.44, 260.], [10., 120., 0., 60.]);
            p.live.depth[GLIDE_VELOCITY][POS_A] = 0.38;
            p.live.depth[PRESSURE][227] = 0.34;
            p.live.depth[SLIDE][235] = 0.68;
            p.live.depth[MOD_WHEEL][POS_A] = 0.42;
            set_fx(&mut p.live.knobs, REVERB, [0.80, 0.76, 0.44, 0.94, 0.16, 0.34]);
        }
        16 => {
            // Sandstone Friction: dry abrasion via NOISE_PM + warm sandstone chamber
            p.library.tables[0] = Some(loam_grain());
            set_osc(p, 0, Table, 0., 0.44, 0.48, 0.42);
            set_osc(p, 1, Noise, 0., 0.56, 0.28, 0.5);
            p.library.noise_color[1] = NoiseColor::Pink;
            set_osc(p, 2, Triangle, -12., 0.5, 0.34, 0.5);
            p.live.knobs[AUX] = 0.22;
            p.live.knobs[NOISE_PM] = 0.44;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.50;
            p.live.knobs[RES] = 0.48;
            p.live.knobs[MODE] = 0.36;
            set_all_adsr(&mut p.live.knobs, [42., 1400., 0.78, 560.], [30., 1200., 0.68, 420.], [52., 1600., 0.82, 640.], [18., 800., 0.62, 320.]);
            p.live.depth[PRESSURE][MODE] = 0.42;
            p.live.depth[PRESSURE][NOISE_PM] = 0.34;
            p.live.depth[SLIDE][POS_A] = 0.48;
            p.live.depth[MOD_WHEEL][MODE] = 0.38;
            set_fx(&mut p.live.knobs, REVERB, [0.72, 0.68, 0.56, 0.92, 0.14, 0.30]);
        }
        17 => {
            // Limestone Cave Drip: close water droplet blooming into deep subterranean cavern
            set_osc(p, 0, Sample, 0., 0.48, 0.48, 0.5);
            p.library.clips[0] = Some(wet_slate_clip());
            set_osc(p, 1, Sine, 12., 0.52, 0.38, 0.5);
            set_osc(p, 2, Noise, -12., 0.5, 0.18, 0.5);
            p.library.noise_color[2] = NoiseColor::Brown;
            set_curve_env(p, ENV6, &[(0., 0., 0.72), (0.62, 1., 0.35), (1., 0.82, 0.)], 0.09, 0, 2, 1, 1, false);
            p.live.depth[ENV6][POS_B + 1] = 0.32;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.56;
            p.live.knobs[RES] = 0.62;
            set_all_adsr(&mut p.live.knobs, [2., 760., 0., 360.], [2., 340., 0., 180.], [120., 1600., 0.45, 920.], [2., 60., 0., 30.]);
            p.live.depth[PRESSURE][RES] = 0.26;
            p.live.depth[SLIDE][CUTOFF] = -0.24;
            p.live.depth[MOD_WHEEL][effect(REVERB) + 5] = 0.30;
            set_fx(&mut p.live.knobs, DELAY, [0.58, 0.52, 0.88, 0.42, 0.56, 0.30]);
            set_fx(&mut p.live.knobs, REVERB, [0.92, 0.88, 0.54, 0.95, 0.20, 0.46]);
        }
        18 => {
            // Shale Fracture Keys: playable full-range stone-plate keyboard
            p.library.tables[0] = Some(stone_resonator());
            set_osc(p, 0, Table, 0., 0.45, 0.50, 0.38);
            set_osc(p, 1, Sample, 0., 0.55, 0.36, 0.5);
            p.library.clips[1] = Some(concrete_slab_clip());
            set_osc(p, 2, Triangle, -12., 0.5, 0.32, 0.5);
            set_body(p, BodyPlace::Parallel, 0.22, 5.1 / 6., 0.72, 0., 0.44, 0.44, 0., 0.58, 0.48, 0.34, 0.62, 0.22);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.62;
            p.live.knobs[RES] = 0.22;
            set_all_adsr(&mut p.live.knobs, [2., 1850., 0.16, 480.], [2., 320., 0., 140.], [4., 1600., 0.22, 460.], [2., 60., 0., 30.]);
            p.live.depth[VELOCITY][POS_A] = 0.36;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][POS_A] = 0.44;
            p.live.depth[MOD_WHEEL][POS_A] = 0.38;
            set_fx(&mut p.live.knobs, REVERB, [0.68, 0.64, 0.50, 0.92, 0.14, 0.28]);
        }
        19 => {
            // Bedrock Seismic Sub: massive earth sub + close falling pebble debris on pressure
            p.library.tables[1] = Some(concrete_modes());
            set_osc(p, 0, Triangle, -24., 0.5, 0.58, 0.5);
            set_osc(p, 1, Table, -12.02, 0.46, 0.42, 0.22);
            set_osc(p, 2, Sample, 0., 0.54, 0.26, 0.5);
            p.library.clips[2] = Some(gravel_scrape_clip());
            p.live.knobs[grain(2)] = 1.0;
            p.live.knobs[grain(2) + 2] = 0.18;
            p.live.knobs[grain(2) + 3] = 0.62;
            p.live.knobs[grain(2) + 6] = 0.88;
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.32;
            p.live.knobs[RES] = 0.28;
            p.live.knobs[DRIVE_A] = 0.24;
            set_all_adsr(&mut p.live.knobs, [28., 1600., 0.90, 780.], [45., 1800., 0.86, 860.], [65., 1400., 0.72, 620.], [10., 120., 0., 60.]);
            p.live.depth[PRESSURE][POS_C + 4] = 0.44;
            p.live.depth[PRESSURE][CUTOFF] = 0.26;
            p.live.depth[SLIDE][POS_B] = 0.48;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.80, 0.78, 0.62, 0.92, 0.16, 0.28]);
        }

        // ============== CHAPTER 3: EARTH, CLAY, TERRACOTTA & POROUS VESSELS (20..30) ==============
        20 => {
            // Terracotta Udu Pot: deep Helmholtz bass bloom + porous ceramic finger slap
            set_osc(p, 0, Sine, -12., 0.5, 0.58, 0.5);
            set_osc(p, 1, Sample, 0., 0.48, 0.48, 0.5);
            p.library.clips[1] = Some(clay_kiln_clip());
            set_osc(p, 2, Noise, 0., 0.52, 0.16, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            set_body(p, BodyPlace::Parallel, 0.24, 5.0 / 6., 0.86, 0., 0.34, 0.56, 0., 0.52, 0.34, 0.28, 0.44, 0.46);
            // Authentic udu air-cavity pitch rise then warm settle!
            set_curve_env(p, ENV6, &[(0., 0.15, 0.6), (0.22, 1.0, -0.5), (0.75, 0.22, 0.), (1., 0., 0.)], 0.26, 0, 2, 2, 1, false);
            p.live.depth[ENV6][POS_A + 1] = 0.16;
            p.live.depth[ENV6][CUTOFF] = 0.24;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.48;
            p.live.knobs[TRACK] = 0.85;
            set_all_adsr(&mut p.live.knobs, [4., 540., 0., 180.], [2., 280., 0., 95.], [2., 48., 0., 28.], [2., 50., 0., 28.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.26;
            p.live.depth[SLIDE][235] = 0.62;
            p.live.depth[MOD_WHEEL][RES] = 0.28;
            set_fx(&mut p.live.knobs, REVERB, [0.48, 0.44, 0.62, 0.88, 0.08, 0.22]);
        }
        21 => {
            // Kiln Clay Marimba (Pluck + Keys): warm fired-clay bars + dusty close-mic transient
            p.library.tables[0] = Some(loam_grain());
            set_osc(p, 0, Table, 0., 0.46, 0.50, 0.26);
            set_osc(p, 1, Sample, 0., 0.54, 0.42, 0.5);
            p.library.clips[1] = Some(clay_kiln_clip());
            set_osc(p, 2, Sine, -12., 0.5, 0.28, 0.5);
            set_body(p, BodyPlace::Parallel, 0.24, 4.85 / 6., 0.82, 0., 0.42, 0.48, 0., 0.54, 0.36, 0.32, 0.48, 0.34);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.60;
            p.live.knobs[RES] = 0.20;
            set_all_adsr(&mut p.live.knobs, [2., 1250., 0., 420.], [2., 420., 0., 180.], [2., 880., 0., 340.], [2., 50., 0., 28.]);
            p.live.depth[VELOCITY][POS_A] = 0.32;
            p.live.depth[PRESSURE][CUTOFF] = 0.26;
            p.live.depth[SLIDE][POS_A] = 0.44;
            set_fx(&mut p.live.knobs, REVERB, [0.58, 0.54, 0.56, 0.90, 0.10, 0.24]);
        }
        22 => {
            // Damp Loam Pad (Deep + Pad): dark living soil + subtle rain-in-soil granular mist
            p.library.tables[0] = Some(loam_grain());
            p.library.tables[1] = Some(organic_breath());
            set_osc(p, 0, Table, -12., 0.38, 0.48, 0.22);
            set_osc(p, 1, Table, 0.05, 0.62, 0.40, 0.34);
            set_osc(p, 2, Sample, 0., 0.5, 0.28, 0.5);
            p.library.clips[2] = Some(gravel_scrape_clip());
            p.live.knobs[grain(2)] = 1.0;
            p.live.knobs[grain(2) + 2] = 0.46;
            p.live.knobs[grain(2) + 3] = 0.64;
            p.live.knobs[grain(2) + 6] = 0.88;
            p.live.knobs[grain(2) + 9] = 0.86;
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            set_core(&mut p.live.knobs, 1, CORE_FORMANT);
            p.live.knobs[FILTER_SENDS[1] + 1] = 0.9;
            p.live.knobs[FILTER_SENDS[1] + 2] = 1.0;
            p.live.knobs[CUTOFF] = 0.38;
            p.live.knobs[RES] = 0.24;
            p.live.knobs[CUT2] = 0.46;
            p.live.knobs[RES2] = 0.42;
            p.live.knobs[MODE2] = 0.28;
            set_all_adsr(&mut p.live.knobs, [540., 2800., 0.88, 3400.], [1750., 3400., 0.84, 4200.], [2600., 3800., 0.72, 4800.], [40., 300., 0., 160.]);
            set_formula(p, 0, period_rate(22.0), false, "t", None);
            set_formula(p, 1, period_rate(16.1), false, "0.5-0.5*cos(t-m3)", None);
            p.live.depth[12][POS_A] = 0.44;
            p.live.depth[12][MODE2] = 0.46;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][POS_B] = 0.44;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_earth_orbit(p, i, 34.);
            set_fx(&mut p.live.knobs, REVERB, [0.90, 0.88, 0.56, 0.95, 0.18, 0.42]);
        }
        23 => {
            // Porous Clay Flute: close-mic terracotta ocarina + warm breath chiff
            p.setup.mode = Mode::Legato;
            p.library.tables[0] = Some(organic_breath());
            set_osc(p, 0, Table, 0., 0.5, 0.52, 0.28);
            set_osc(p, 1, Sine, -12., 0.5, 0.26, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.18, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            p.live.knobs[GLIDE] = 0.22;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.56;
            p.live.knobs[TRACK] = 0.92;
            set_all_adsr(&mut p.live.knobs, [52., 960., 0.86, 360.], [72., 1100., 0.82, 420.], [14., 220., 0.28, 120.], [10., 120., 0., 60.]);
            p.live.depth[GLIDE_VELOCITY][POS_C + 4] = 0.34;
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.26;
            p.live.depth[PRESSURE][POS_A] = 0.38;
            p.live.depth[SLIDE][CUTOFF] = 0.24;
            p.live.knobs[RATE_1] = hz(5.1);
            p.live.depth[0][POS_A + 1] = 0.16 / 48.;
            set_via(p, 0, POS_A + 1, MOD_WHEEL);
            p.live.depth[MOD_WHEEL][POS_A] = 0.24;
            set_fx(&mut p.live.knobs, REVERB, [0.72, 0.68, 0.52, 0.92, 0.14, 0.32]);
        }
        24 => {
            // Cracked Mud Bass: organic squelchy earth bass + subtle dry-crust crackle ring
            p.setup.mode = Mode::Legato;
            p.library.tables[0] = Some(loam_grain());
            set_osc(p, 0, Table, -12., 0.48, 0.54, 0.46);
            set_osc(p, 1, Sample, -12., 0.52, 0.36, 0.5);
            p.library.clips[1] = Some(clay_kiln_clip());
            set_osc(p, 2, Noise, 0., 0.5, 0.12, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            p.live.knobs[AUX] = 0.18;
            p.live.knobs[NOISE_RING] = 0.24;
            p.live.knobs[GLIDE] = 0.16;
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.32;
            p.live.knobs[RES] = 0.52;
            p.live.knobs[DRIVE_A] = 0.28;
            set_all_adsr(&mut p.live.knobs, [4., 680., 0.78, 190.], [2., 280., 0., 110.], [6., 420., 0.44, 140.], [4., 320., 0.42, 120.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.28;
            p.live.depth[SLIDE][NOISE_RING] = 0.42;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.32;
        }
        25 => {
            // Earthenware Shards: close-mic clinking terracotta shards + table bass thump
            set_osc(p, 0, Sample, 0., 0.46, 0.52, 0.5);
            p.library.clips[0] = Some(clay_kiln_clip());
            set_osc(p, 1, Table, 12., 0.54, 0.36, 0.68);
            p.library.tables[1] = Some(stone_resonator());
            set_osc(p, 2, Sine, -12., 0.5, 0.32, 0.5);
            set_body(p, BodyPlace::Parallel, 0.24, 5.0 / 6., 0.90, 0., 0.28, 0.38, 7., 0.72, 0.64, 0.42, 0.66, 0.06);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.70;
            p.live.knobs[RES] = 0.32;
            set_all_adsr(&mut p.live.knobs, [2., 480., 0., 180.], [2., 340., 0., 140.], [2., 260., 0., 110.], [2., 50., 0., 28.]);
            p.live.depth[PRESSURE][232] = 0.32;
            p.live.depth[SLIDE][CUTOFF] = -0.26;
            p.live.depth[MOD_WHEEL][POS_B] = 0.44;
            set_fx(&mut p.live.knobs, DELAY, [0.38, 0.36, 0.84, 0.42, 0.68, 0.22]);
        }
        26 => {
            // Adobe Room Resonance: sun-baked earthen walls warming expressive chords
            p.library.tables[0] = Some(loam_grain());
            p.library.tables[1] = Some(organic_breath());
            set_osc(p, 0, Table, 0., 0.40, 0.46, 0.32);
            set_osc(p, 1, Table, -12.03, 0.60, 0.40, 0.26);
            set_osc(p, 2, Noise, 0., 0.5, 0.10, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            set_body(p, BodyPlace::PreFilters, 0.20, 0.55 / 6., 0.34, 0.24, 0.48, 0.56, 0., 0.46, 0.32, 0.36, 0.58, 0.48);
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.42;
            p.live.knobs[MODE] = 0.32;
            set_all_adsr(&mut p.live.knobs, [160., 1800., 0.86, 1150.], [220., 2000., 0.84, 1280.], [40., 1400., 0.56, 620.], [20., 160., 0., 80.]);
            p.live.depth[CHORD_SPAN][MODE] = 0.38;
            p.live.depth[PRESSURE][MODE] = 0.38;
            p.live.depth[SLIDE][POS_A] = 0.44;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, REVERB, [0.78, 0.74, 0.56, 0.92, 0.14, 0.34]);
        }
        27 => {
            // Subsoil Root Drone (Deep + Pad): subterranean wood-root ecosystem + 48s beat clock
            p.library.tables[1] = Some(loam_grain());
            set_osc(p, 0, Sine, -24., 0.5, 0.50, 0.5);
            set_osc(p, 1, Table, -12.04, 0.44, 0.42, 0.26);
            set_osc(p, 2, Sample, 0., 0.56, 0.30, 0.5);
            p.library.clips[2] = Some(dry_wood_bark_clip());
            p.live.knobs[grain(2)] = 1.0;
            p.live.knobs[grain(2) + 2] = 0.44;
            p.live.knobs[grain(2) + 3] = 0.62;
            p.live.knobs[grain(2) + 6] = 0.88;
            p.live.knobs[grain(2) + 9] = 0.88;
            set_core(&mut p.live.knobs, 0, CORE_COMB_MINUS);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.46;
            set_all_adsr(&mut p.live.knobs, [480., 2800., 0.90, 3200.], [1550., 3400., 0.84, 3800.], [2400., 3800., 0.72, 4400.], [40., 300., 0., 160.]);
            set_formula(p, 0, period_rate(20.0), false, "t", None);
            set_formula(p, 1, period_rate(14.7), false, "0.5-0.5*cos(t-m3)", None);
            p.live.depth[12][POS_B] = 0.52;
            p.live.depth[12][CUTOFF] = 0.26;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][RES] = 0.30;
            p.live.depth[MOD_WHEEL][POS_B] = 0.38;
            set_earth_orbit(p, i, 36.);
            set_fx(&mut p.live.knobs, REVERB, [0.90, 0.88, 0.56, 0.95, 0.18, 0.40]);
        }
        28 => {
            // Pottery Wheel Hum: cyclic wet-clay hand friction + Res Warp glaze
            set_osc(p, 0, Sample, 0., 0.44, 0.50, 0.5);
            p.library.clips[0] = Some(clay_kiln_clip());
            p.live.knobs[grain(0)] = 1.0;
            p.live.knobs[grain(0) + 2] = 0.34;
            p.live.knobs[grain(0) + 3] = 0.72;
            p.live.knobs[grain(0) + 6] = 0.78;
            set_osc(p, 1, Triangle, -12., 0.56, 0.42, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.14, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            set_core(&mut p.live.knobs, 0, CORE_RES_WARP);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.54;
            p.design.lfos[0].division = 4; // 1/4 wheel cycle
            p.live.depth[0][CUTOFF] = 0.24;
            p.live.depth[0][POS_C + 4] = 0.22;
            set_all_adsr(&mut p.live.knobs, [36., 1400., 0.84, 520.], [48., 1600., 0.86, 620.], [24., 1200., 0.68, 420.], [10., 120., 0., 60.]);
            p.live.depth[PRESSURE][RES] = 0.28;
            p.live.depth[SLIDE][CUTOFF] = 0.26;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.30;
            set_fx(&mut p.live.knobs, PHASER, [0.22, 0.54, 0.44, 0.68, 0.48, 0.28]);
        }
        29 => {
            // Dusty Terracotta Keys: intimate dusty earthen acoustic keyboard
            p.library.tables[0] = Some(loam_grain());
            set_osc(p, 0, Table, 0., 0.46, 0.52, 0.28);
            set_osc(p, 1, Sample, 0., 0.54, 0.34, 0.5);
            p.library.clips[1] = Some(clay_kiln_clip());
            set_osc(p, 2, Sine, -12., 0.5, 0.26, 0.5);
            set_body(p, BodyPlace::Parallel, 0.20, 4.9 / 6., 0.64, 0., 0.44, 0.50, 0., 0.52, 0.34, 0.36, 0.52, 0.38);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.56;
            p.live.knobs[RES] = 0.18;
            set_all_adsr(&mut p.live.knobs, [3., 2100., 0.14, 480.], [2., 260., 0., 110.], [4., 1800., 0.18, 460.], [2., 60., 0., 30.]);
            p.live.depth[VELOCITY][POS_A] = 0.36;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][POS_A] = 0.42;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, REVERB, [0.56, 0.52, 0.58, 0.90, 0.10, 0.24]);
        }

        // ============== CHAPTER 4: WOOD, BARK, REEDS, PAPER & BOTANICAL FOLEY (30..40) ==============
        30 => {
            // Hollow Cedar Log: close-mic forest log drum with deep -12 st woody body
            set_osc(p, 0, Sample, 0., 0.48, 0.54, 0.5);
            p.library.clips[0] = Some(dry_wood_bark_clip());
            set_osc(p, 1, Sine, -12., 0.52, 0.46, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.16, 0.5);
            p.library.noise_color[2] = NoiseColor::Brown;
            set_body(p, BodyPlace::Parallel, 0.26, 0.0 / 6., 0.88, 0., 0.36, 0.54, -12., 0.54, 0.32, 0.30, 0.52, 0.42);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.28;
            set_all_adsr(&mut p.live.knobs, [2., 480., 0., 160.], [2., 420., 0., 140.], [2., 85., 0., 40.], [2., 50., 0., 28.]);
            p.live.depth[PRESSURE][232] = 0.32;
            p.live.depth[SLIDE][235] = 0.62;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.30;
            set_fx(&mut p.live.knobs, REVERB, [0.52, 0.48, 0.60, 0.88, 0.08, 0.22]);
        }
        31 => {
            // Creaking Timber Bow: groaning ship hull / oak beam with stick-slip wood friction
            p.setup.mode = Mode::Legato;
            p.library.tables[0] = Some(loam_grain());
            set_osc(p, 0, Table, -12., 0.48, 0.46, 0.38);
            set_osc(p, 1, Sample, 0., 0.52, 0.38, 0.5);
            p.library.clips[1] = Some(dry_wood_bark_clip());
            p.live.knobs[grain(1)] = 1.0;
            p.live.knobs[grain(1) + 2] = 0.24;
            p.live.knobs[grain(1) + 3] = 0.66;
            p.live.knobs[GLIDE] = 0.28;
            set_body(p, BodyPlace::PreFilters, 0.24, 0.0 / 6., 0.24, 0.72, 0.56, 0.44, -12., 0.56, 0.58, 0.38, 0.68, 0.36);
            set_core(&mut p.live.knobs, 0, CORE_K35);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.42;
            set_all_adsr(&mut p.live.knobs, [95., 1400., 0.84, 560.], [65., 1200., 0.76, 460.], [10., 120., 0., 60.], [10., 100., 0., 50.]);
            p.live.depth[GLIDE_VELOCITY][227] = 0.34;
            p.live.depth[PRESSURE][227] = 0.36;
            p.live.depth[SLIDE][235] = 0.64;
            p.live.depth[MOD_WHEEL][POS_A] = 0.42;
            set_fx(&mut p.live.knobs, REVERB, [0.74, 0.70, 0.54, 0.92, 0.14, 0.30]);
        }
        32 => {
            // Dry Twigs & Bark: close forest-floor snap cloud + earthy soil thump
            set_osc(p, 0, Sample, 0., 0.46, 0.54, 0.5);
            p.library.clips[0] = Some(dry_wood_bark_clip());
            p.live.knobs[grain(0)] = 0.82;
            p.live.knobs[grain(0) + 2] = 0.12;
            p.live.knobs[grain(0) + 3] = 0.80;
            p.live.knobs[grain(0) + 6] = 0.92;
            set_osc(p, 1, Noise, 0., 0.54, 0.28, 0.5);
            p.library.noise_color[1] = NoiseColor::Crackle;
            set_osc(p, 2, Sine, -19., 0.5, 0.44, 0.5);
            set_body(p, BodyPlace::Parallel, 0.24, 0.0 / 6., 0.88, 0., 0.18, 0.56, 0., 0.66, 0.46, 0.34, 0.48, 0.05);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.62;
            p.live.knobs[RES] = 0.32;
            set_all_adsr(&mut p.live.knobs, [2., 340., 0., 130.], [2., 220., 0., 90.], [2., 240., 0., 95.], [2., 50., 0., 28.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.28;
            p.live.depth[SLIDE][grain(0) + 2] = 0.42;
            p.live.depth[MOD_WHEEL][POS_B + 4] = 0.34;
            set_fx(&mut p.live.knobs, REVERB, [0.46, 0.42, 0.60, 0.88, 0.08, 0.22]);
        }
        33 => {
            // Parchment Brush Pad: intimate close-mic paper rustle + warm woody body
            p.library.tables[0] = Some(organic_breath());
            set_osc(p, 0, Table, 0., 0.42, 0.46, 0.38);
            set_osc(p, 1, Resynthesis, -12., 0.58, 0.42, 0.5);
            p.library.clips[1] = Some(dry_wood_bark_clip());
            p.live.knobs[scan(1) + 1] = 0.32;
            p.live.knobs[scan(1) + 2] = 0.55;
            p.live.knobs[scan(1) + 3] = 0.68;
            set_osc(p, 2, Noise, 0., 0.5, 0.20, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.42;
            p.live.knobs[MODE] = 0.44;
            set_all_adsr(&mut p.live.knobs, [180., 1800., 0.84, 1150.], [240., 2000., 0.82, 1300.], [95., 1400., 0.64, 680.], [20., 160., 0., 80.]);
            p.live.depth[PRESSURE][MODE] = 0.42;
            p.live.depth[SLIDE][POS_C + 4] = 0.34;
            p.live.depth[SLIDE][CUTOFF] = 0.24;
            p.live.depth[MOD_WHEEL][MODE] = 0.38;
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.54, 0.92, 0.14, 0.32]);
        }
        34 => {
            // Bamboo Grove Wind: swaying hollow stalks + Sample-Hold soft bamboo clacks
            p.library.tables[0] = Some(organic_breath());
            set_osc(p, 0, Table, 0., 0.42, 0.46, 0.32);
            set_osc(p, 1, Triangle, -12.04, 0.58, 0.38, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.18, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            set_body(p, BodyPlace::Parallel, 0.22, 0.08 / 6., 0.58, 0.22, 0.42, 0.42, 0., 0.56, 0.36, 0.34, 0.42, 0.24);
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.58;
            p.live.knobs[RANDOM] = hz(3.2);
            p.live.depth[7][CUTOFF] = 0.16;
            p.live.depth[7][235] = 0.42;
            set_all_adsr(&mut p.live.knobs, [220., 1800., 0.84, 1250.], [280., 2000., 0.82, 1380.], [120., 1400., 0.62, 720.], [20., 160., 0., 80.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][POS_A] = 0.46;
            p.live.depth[MOD_WHEEL][RES] = 0.26;
            set_fx(&mut p.live.knobs, DELAY, [0.54, 0.44, 0.84, 0.40, 0.60, 0.26]);
            set_fx(&mut p.live.knobs, REVERB, [0.80, 0.76, 0.50, 0.94, 0.16, 0.34]);
        }
        35 => {
            // Resin Gut Pluck (Pluck + Expressive): raw close-mic gut string + woody bridge thump
            set_osc(p, 0, Sample, 0., 0.46, 0.50, 0.5);
            p.library.clips[0] = Some(dry_wood_bark_clip());
            set_osc(p, 1, Table, 0., 0.54, 0.46, 0.34);
            p.library.tables[1] = Some(loam_grain());
            set_osc(p, 2, Sine, -12., 0.5, 0.28, 0.5);
            set_body(p, BodyPlace::Parallel, 0.24, 0.12 / 6., 0.78, 0., 0.46, 0.44, 0., 0.56, 0.26, 0.36, 0.56, 0.22);
            set_core(&mut p.live.knobs, 0, CORE_STRING);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.56;
            p.live.knobs[TRACK] = 0.96;
            set_all_adsr(&mut p.live.knobs, [2., 620., 0., 240.], [2., 1280., 0., 440.], [2., 760., 0., 310.], [2., 50., 0., 28.]);
            p.live.depth[VELOCITY][POS_B] = 0.38;
            p.live.depth[PRESSURE][235] = 0.48;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][POS_B] = 0.46;
            set_fx(&mut p.live.knobs, REVERB, [0.54, 0.50, 0.56, 0.90, 0.10, 0.22]);
        }
        36 => {
            // Driftwood Marimba (Pluck + Keys): sun-bleached hollow wood bars + warm sub tube
            p.library.tables[0] = Some(loam_grain());
            set_osc(p, 0, Table, 0., 0.46, 0.50, 0.20);
            set_osc(p, 1, Sample, 0., 0.54, 0.40, 0.5);
            p.library.clips[1] = Some(dry_wood_bark_clip());
            set_osc(p, 2, Sine, -12., 0.5, 0.30, 0.5);
            set_body(p, BodyPlace::Parallel, 0.24, 0.04 / 6., 0.80, 0., 0.44, 0.48, 0., 0.52, 0.28, 0.32, 0.48, 0.36);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.18;
            set_all_adsr(&mut p.live.knobs, [2., 1180., 0., 400.], [2., 340., 0., 140.], [2., 820., 0., 320.], [2., 50., 0., 28.]);
            p.live.depth[VELOCITY][POS_A] = 0.34;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][POS_A] = 0.46;
            set_fx(&mut p.live.knobs, REVERB, [0.60, 0.56, 0.56, 0.90, 0.12, 0.24]);
        }
        37 => {
            // Dry Reed Clarinet: fibrous cane reed + close key-click breath
            p.setup.mode = Mode::Legato;
            p.library.tables[0] = Some(loam_grain());
            p.library.tables[1] = Some(organic_breath());
            set_osc(p, 0, Table, 0., 0.5, 0.52, 0.36);
            set_osc(p, 1, Table, -12.02, 0.5, 0.28, 0.26);
            set_osc(p, 2, Noise, 0., 0.5, 0.12, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            p.live.knobs[GLIDE] = 0.18;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.50;
            p.live.knobs[RES] = 0.46;
            p.live.knobs[DRIVE_A] = 0.22;
            set_all_adsr(&mut p.live.knobs, [34., 920., 0.86, 280.], [48., 980., 0.82, 320.], [12., 180., 0.22, 95.], [10., 120., 0., 60.]);
            p.live.depth[GLIDE_VELOCITY][POS_A] = 0.34;
            p.live.depth[PRESSURE][DRIVE_A] = 0.34;
            p.live.depth[PRESSURE][POS_A] = 0.32;
            p.live.depth[SLIDE][CUTOFF] = 0.26;
            p.live.knobs[RATE_1] = hz(5.2);
            p.live.depth[0][POS_A + 1] = 0.14 / 48.;
            set_via(p, 0, POS_A + 1, MOD_WHEEL);
            p.live.depth[MOD_WHEEL][POS_A] = 0.26;
            set_fx(&mut p.live.knobs, REVERB, [0.64, 0.60, 0.54, 0.90, 0.12, 0.26]);
        }
        38 => {
            // Autumn Leaf Scatter: close crisp foliage clouds + Cut Warp wind + forest moss floor
            set_osc(p, 0, Sample, 0., 0.42, 0.48, 0.5);
            p.library.clips[0] = Some(gravel_scrape_clip());
            p.live.knobs[grain(0)] = 1.0;
            p.live.knobs[grain(0) + 2] = 0.14;
            p.live.knobs[grain(0) + 3] = 0.78;
            p.live.knobs[grain(0) + 6] = 0.94;
            set_osc(p, 1, Sample, 0., 0.58, 0.42, 0.5);
            p.library.clips[1] = Some(dry_wood_bark_clip());
            p.live.knobs[grain(1)] = 1.0;
            p.live.knobs[grain(1) + 2] = 0.18;
            p.live.knobs[grain(1) + 3] = 0.74;
            p.live.knobs[grain(1) + 6] = 0.90;
            set_osc(p, 2, Triangle, -12., 0.5, 0.40, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_CUT_WARP);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.38;
            p.live.knobs[RATE_1] = hz(0.42);
            p.live.depth[0][CUTOFF] = 0.20;
            set_all_adsr(&mut p.live.knobs, [85., 1400., 0.78, 720.], [110., 1600., 0.74, 840.], [140., 1800., 0.84, 960.], [20., 160., 0., 80.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.28;
            p.live.depth[SLIDE][grain(0) + 2] = 0.38;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.52, 0.92, 0.14, 0.32]);
        }
        39 => {
            // Cello Rosin Proximity: hyper-close bridge bow rosin + deep chest resonance
            p.library.tables[0] = Some(organic_breath());
            set_osc(p, 0, Table, -12., 0.44, 0.48, 0.38);
            set_osc(p, 1, Saw, -12.04, 0.56, 0.32, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.12, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            set_body(p, BodyPlace::PreFilters, 0.24, 2.85 / 6., 0.22, 0.66, 0.66, 0.34, 0., 0.58, 0.24, 0.32, 0.76, 0.38);
            set_core(&mut p.live.knobs, 0, CORE_SEM);
            p.live.knobs[CUTOFF] = 0.50;
            p.live.knobs[RES] = 0.26;
            set_all_adsr(&mut p.live.knobs, [140., 1600., 0.86, 860.], [190., 1800., 0.82, 980.], [45., 1200., 0.54, 420.], [15., 140., 0., 70.]);
            p.live.depth[PRESSURE][227] = 0.34;
            p.live.depth[SLIDE][235] = 0.68; // Sul tasto -> sul ponticello proximity!
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, REVERB, [0.72, 0.68, 0.54, 0.92, 0.14, 0.30]);
        }

        // ============== CHAPTER 5: CLOSE-MIC FOLEY HYBRIDS & TACTILE CONCEPTS (40..50) ==============
        40 => {
            // Contact Mic Table: piezo taped to massive oak studio table (huge sub chest + tap)
            set_osc(p, 0, Sample, 0., 0.48, 0.54, 0.5);
            p.library.clips[0] = Some(concrete_slab_clip());
            set_osc(p, 1, Sample, -12., 0.52, 0.48, 0.5);
            p.library.clips[1] = Some(dry_wood_bark_clip());
            set_osc(p, 2, Sine, -24., 0.5, 0.44, 0.5);
            set_body(p, BodyPlace::PreFilters, 0.26, 3.85 / 6., 0.90, 0., 0.36, 0.58, -12., 0.54, 0.42, 0.30, 0.72, 0.44);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.56;
            p.live.knobs[RES] = 0.30;
            set_all_adsr(&mut p.live.knobs, [2., 420., 0., 150.], [2., 360., 0., 130.], [2., 320., 0., 120.], [2., 50., 0., 28.]);
            p.live.depth[PRESSURE][232] = 0.34;
            p.live.depth[SLIDE][235] = 0.62;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.30;
            set_fx(&mut p.live.knobs, REVERB, [0.46, 0.42, 0.62, 0.88, 0.08, 0.20]);
        }
        41 => {
            // Felt & Wool Piano: ultra-close binaural felt hammers + mechanical wood knock
            p.library.tables[0] = Some(loam_grain());
            set_osc(p, 0, Table, 0., 0.46, 0.54, 0.14);
            set_osc(p, 1, Sample, 0., 0.54, 0.28, 0.5);
            p.library.clips[1] = Some(dry_wood_bark_clip());
            set_osc(p, 2, Sine, -12., 0.5, 0.28, 0.5);
            set_body(p, BodyPlace::Parallel, 0.18, 0.15 / 6., 0.54, 0., 0.56, 0.58, 0., 0.42, 0.22, 0.38, 0.54, 0.72);
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.14;
            p.live.knobs[RANDOM + 1] = hz(0.65);
            p.live.depth[8][POS_A + 1] = 0.08 / 48.;
            set_all_adsr(&mut p.live.knobs, [6., 2800., 0.08, 620.], [2., 120., 0., 55.], [8., 2400., 0.12, 560.], [2., 50., 0., 28.]);
            p.live.depth[VELOCITY][CUTOFF] = 0.26;
            p.live.depth[VELOCITY][POS_A] = 0.34;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][POS_A] = 0.42;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, REVERB, [0.68, 0.64, 0.62, 0.90, 0.12, 0.28]);
        }
        42 => {
            // Breath & Throat Drone: close-mic chest harmonics + overtone reed + whispered air
            p.library.tables[0] = Some(organic_breath());
            set_osc(p, 0, Table, -12., 0.44, 0.50, 0.32);
            set_osc(p, 1, Dsf, 0.03, 0.56, 0.36, 0.42);
            set_osc(p, 2, Noise, 0., 0.5, 0.18, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            set_core(&mut p.live.knobs, 1, CORE_PIPE);
            p.live.knobs[FILTER_SENDS[1] + 1] = 0.85;
            p.live.knobs[FILTER_SENDS[1] + 2] = 1.0;
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.54;
            p.live.knobs[MODE] = 0.28;
            p.live.knobs[CUT2] = 0.54;
            p.live.knobs[RES2] = 0.48;
            set_all_adsr(&mut p.live.knobs, [220., 1800., 0.88, 1250.], [280., 2000., 0.84, 1400.], [120., 1600., 0.66, 780.], [20., 160., 0., 80.]);
            p.live.depth[CHORD_SPAN][MODE] = 0.44;
            p.live.depth[PRESSURE][MODE] = 0.42;
            p.live.depth[SLIDE][POS_B] = 0.48;
            p.live.depth[MOD_WHEEL][MODE] = 0.38;
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.52, 0.94, 0.16, 0.36]);
        }
        43 => {
            // Heavy Canvas Snap: wet sailcloth / leather drumhead whip + sub air rush
            set_osc(p, 0, Sample, 0., 0.46, 0.50, 0.5);
            p.library.clips[0] = Some(concrete_slab_clip());
            set_osc(p, 1, Noise, 0., 0.54, 0.36, 0.5);
            p.library.noise_color[1] = NoiseColor::Brown;
            set_osc(p, 2, Sine, -19., 0.5, 0.48, 0.5);
            set_body(p, BodyPlace::Parallel, 0.24, 4.0 / 6., 0.90, 0., 0.26, 0.64, -12., 0.48, 0.26, 0.26, 0.58, 0.48);
            set_curve_env(p, ENV6, &[(0., 1., -0.88), (0.32, 0.04, 0.), (1., 0., 0.)], 0.085, 0, 2, 1, 1, false);
            p.live.depth[ENV6][POS_C + 1] = 0.36;
            p.live.depth[ENV6][CUTOFF] = 0.34;
            set_core(&mut p.live.knobs, 0, CORE_K35);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.40;
            set_all_adsr(&mut p.live.knobs, [2., 360., 0., 130.], [2., 180., 0., 75.], [2., 280., 0., 110.], [2., 50., 0., 28.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.28;
            p.live.depth[SLIDE][DRIVE_A] = 0.38;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.32;
        }
        44 => {
            // Subterranean Boiler: iron-pipe steam & concrete basement resonance
            p.library.tables[0] = Some(concrete_modes());
            set_osc(p, 0, Table, -24., 0.46, 0.54, 0.34);
            set_osc(p, 1, Sample, 0., 0.54, 0.40, 0.5);
            p.library.clips[1] = Some(wet_slate_clip());
            p.live.knobs[grain(1)] = 0.85;
            p.live.knobs[grain(1) + 2] = 0.36;
            p.live.knobs[grain(1) + 3] = 0.68;
            set_osc(p, 2, Noise, 0., 0.5, 0.20, 0.5);
            p.library.noise_color[2] = NoiseColor::White;
            set_body(p, BodyPlace::PreFilters, 0.22, 2.75 / 6., 0.58, 0.34, 0.56, 0.46, -12., 0.58, 0.54, 0.42, 0.78, 0.32);
            set_core(&mut p.live.knobs, 0, CORE_COMB_MINUS);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.58;
            p.live.knobs[DRIVE_A] = 0.28;
            set_all_adsr(&mut p.live.knobs, [42., 1600., 0.86, 680.], [65., 1800., 0.80, 740.], [120., 1400., 0.62, 520.], [12., 120., 0., 60.]);
            p.live.depth[PRESSURE][POS_C + 4] = 0.36;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][RES] = 0.28;
            p.live.depth[MOD_WHEEL][POS_A] = 0.44;
            set_fx(&mut p.live.knobs, FLANGER, [0.16, 0.58, 0.42, 0.74, 0.68, 0.28]);
            set_fx(&mut p.live.knobs, REVERB, [0.80, 0.76, 0.52, 0.92, 0.16, 0.34]);
        }
        45 => {
            // Sand & Sub Bass: pure seismic -24 st sub fused with high-passed sifting stereo sand!
            set_osc(p, 0, Sine, -24., 0.5, 0.60, 0.5);
            set_osc(p, 1, Triangle, -12., 0.5, 0.28, 0.5);
            set_osc(p, 2, Sample, 12., 0.5, 0.38, 0.5);
            p.library.clips[2] = Some(gravel_scrape_clip());
            p.live.knobs[grain(2)] = 1.0;
            p.live.knobs[grain(2) + 2] = 0.10;
            p.live.knobs[grain(2) + 3] = 0.86;
            p.live.knobs[grain(2) + 6] = 0.96;
            // Split routing: Sub (A+B) -> F1 clean LP, Sand (C) -> F2 crisp HP!
            p.live.knobs[SEND + 2] = 0.;
            p.live.knobs[FILTER_SENDS[1] + 2] = 1.;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            set_core(&mut p.live.knobs, 1, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.36;
            p.live.knobs[RES] = 0.16;
            p.live.knobs[CUT2] = 0.68;
            p.live.knobs[MODE2] = 1.0; // High-pass sand sparkle!
            p.live.knobs[RES2] = 0.28;
            set_all_adsr(&mut p.live.knobs, [6., 1200., 0.88, 380.], [12., 1200., 0.84, 380.], [4., 620., 0.64, 240.], [4., 80., 0., 40.]);
            p.live.depth[PRESSURE][POS_C + 4] = 0.44;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][CUT2] = -0.32;
            p.live.depth[MOD_WHEEL][POS_C + 4] = 0.42;
        }
        46 => {
            // Rain On Tin & Stone (Deep + Pad): droplet cloud + crackle patter + distant thunder sub
            set_osc(p, 0, Sample, 0., 0.44, 0.48, 0.5);
            p.library.clips[0] = Some(wet_slate_clip());
            p.live.knobs[grain(0)] = 1.0;
            p.live.knobs[grain(0) + 2] = 0.16;
            p.live.knobs[grain(0) + 3] = 0.82;
            p.live.knobs[grain(0) + 6] = 0.94;
            p.live.knobs[grain(0) + 9] = 0.72;
            set_osc(p, 1, Noise, -12., 0.56, 0.34, 0.5);
            p.library.noise_color[1] = NoiseColor::Brown;
            set_osc(p, 2, Sine, -24., 0.5, 0.38, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_BANK);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.48;
            set_all_adsr(&mut p.live.knobs, [420., 2800., 0.86, 3200.], [1200., 3400., 0.80, 3800.], [1800., 3800., 0.82, 4400.], [40., 300., 0., 160.]);
            set_formula(p, 0, period_rate(18.0), false, "t", None);
            set_formula(p, 1, period_rate(13.1), false, "0.5-0.5*cos(t-m3)", None);
            p.live.depth[12][CUTOFF] = 0.26;
            p.live.depth[12][grain(0) + 2] = 0.34;
            p.live.depth[PRESSURE][CUTOFF] = 0.26;
            p.live.depth[SLIDE][RES] = 0.30;
            p.live.depth[MOD_WHEEL][POS_A + 4] = 0.34;
            set_earth_orbit(p, i, 30.);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.86, 0.48, 0.94, 0.18, 0.44]);
        }
        47 => {
            // Woven Rope Tension (Pluck + Expressive): taut hemp fiber pluck + Pitch Wheel stretch
            set_osc(p, 0, Sample, 0., 0.48, 0.50, 0.5);
            p.library.clips[0] = Some(dry_wood_bark_clip());
            set_osc(p, 1, Table, -12., 0.52, 0.46, 0.44);
            p.library.tables[1] = Some(loam_grain());
            set_osc(p, 2, Noise, 0., 0.5, 0.14, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            set_body(p, BodyPlace::Parallel, 0.24, 3.0 / 6., 0.76, 0.34, 0.42, 0.62, 0., 0.54, 0.46, 0.34, 0.62, 0.28);
            set_core(&mut p.live.knobs, 0, CORE_STRING);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.58;
            p.live.knobs[TRACK] = 0.94;
            set_all_adsr(&mut p.live.knobs, [2., 680., 0., 260.], [2., 920., 0., 340.], [2., 180., 0., 80.], [2., 50., 0., 28.]);
            p.live.depth[PITCH_WHEEL][233] = 0.48; // Stretch rope stiffness!
            p.live.depth[PITCH_WHEEL][CUTOFF] = 0.28;
            p.live.depth[PRESSURE][227] = 0.38;
            p.live.depth[SLIDE][235] = 0.64;
            set_fx(&mut p.live.knobs, REVERB, [0.58, 0.54, 0.56, 0.90, 0.10, 0.24]);
        }
        48 => {
            // Charcoal & Chalk Lead: dry chalk scraping paper + warm woody core
            p.setup.mode = Mode::Legato;
            p.library.tables[1] = Some(loam_grain());
            set_osc(p, 0, Resynthesis, 0., 0.46, 0.48, 0.5);
            p.library.clips[0] = Some(gravel_scrape_clip());
            p.live.knobs[scan(0) + 1] = 0.44;
            p.live.knobs[scan(0) + 2] = 0.62;
            p.live.knobs[scan(0) + 3] = 0.58;
            set_osc(p, 1, Table, -12., 0.54, 0.42, 0.36);
            p.live.knobs[AUX] = 0.20;
            p.live.knobs[NOISE_FM] = 0.34;
            p.live.knobs[GLIDE] = 0.18;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.32;
            set_all_adsr(&mut p.live.knobs, [18., 960., 0.80, 320.], [24., 1100., 0.82, 360.], [10., 120., 0., 60.], [12., 840., 0.62, 240.]);
            p.live.depth[GLIDE_VELOCITY][NOISE_FM] = 0.46;
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.26;
            p.live.depth[PRESSURE][CUTOFF] = 0.28;
            p.live.depth[SLIDE][POS_B] = 0.48;
            p.live.depth[MOD_WHEEL][NOISE_FM] = 0.38;
            set_fx(&mut p.live.knobs, DELAY, [0.44, 0.38, 0.82, 0.38, 0.62, 0.22]);
        }
        _ => {
            // Earth Choir Full (Deep + Pad): full-range mineral/concrete/breath architectural finale
            p.library.tables[0] = Some(concrete_modes());
            p.library.tables[1] = Some(organic_breath());
            p.library.tables[2] = Some(stone_resonator());
            set_osc(p, 0, Table, -12., 0.38, 0.48, 0.28);
            set_osc(p, 1, Table, 0.04, 0.62, 0.42, 0.38);
            set_osc(p, 2, Table, 12.03, 0.50, 0.26, 0.46);
            set_body(p, BodyPlace::Parallel, 0.20, 4.2 / 6., 0.26, 0.32, 0.64, 0.46, 0., 0.52, 0.42, 0.38, 0.76, 0.42);
            for j in 0..3 {
                p.live.knobs[FILTER_SENDS[j]] = 1.;
                p.live.knobs[FILTER_SENDS[j] + 1] = 1.;
                p.live.knobs[FILTER_SENDS[j] + 2] = 1.;
            }
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            set_core(&mut p.live.knobs, 1, CORE_FORMANT);
            set_core(&mut p.live.knobs, 2, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[CUT2] = 0.50;
            p.live.knobs[CUT3] = 0.56;
            p.live.knobs[RES] = 0.46;
            p.live.knobs[RES2] = 0.48;
            p.live.knobs[MODE2] = 0.34;
            set_all_adsr(&mut p.live.knobs, [480., 2800., 0.88, 3400.], [1450., 3400., 0.86, 4000.], [2400., 3800., 0.78, 4600.], [40., 300., 0., 160.]);
            set_formula(p, 0, period_rate(21.0), false, "t", None);
            set_formula(p, 1, period_rate(15.7), false, "0.5-0.5*cos(t-m3)", None);
            p.live.depth[12][BLEND_X] = 0.46;
            p.live.depth[12][POS_A] = 0.44;
            p.live.depth[CHORD_SPAN][BLEND_Y] = 0.44;
            p.live.depth[PRESSURE][MODE2] = 0.38;
            p.live.depth[SLIDE][POS_C] = 0.48;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_earth_orbit(p, i, 36.);
            p.design.chorus_mode = ChorusMode::AnalogII;
            set_fx(&mut p.live.knobs, CHORUS, [0.42, 0.54, 0.75, 0.94, 0.10, 0.38]);
            set_fx(&mut p.live.knobs, REVERB, [0.92, 0.90, 0.48, 0.95, 0.20, 0.46]);
        }
    }

    // Shared expressive guarantees across all 50 Earth, Concrete & Foley presets
    p.live.depth[VELOCITY][CUTOFF] = (p.live.depth[VELOCITY][CUTOFF] + 0.12).min(0.48);
    p.live.depth[PRESSURE][CUTOFF] = (p.live.depth[PRESSURE][CUTOFF] + 0.16).min(0.48);
    p.live.depth[SLIDE][RES] = (p.live.depth[SLIDE][RES] + 0.18).min(0.48);
    p.live.depth[SLIDE][DRIVE_A] = (p.live.depth[SLIDE][DRIVE_A] + 0.20).min(0.55);
    if p.live.knobs[MATH] == 0. {
        p.live.depth[9][CUTOFF] = 0.24;
    }
    if p.live.knobs[MATH + 7] == 0. {
        p.live.depth[10][RES] = 0.22;
    }
    if p.design.generators[0].mode == 0 {
        p.live.depth[11][DRIVE_A] = 0.26;
    }
    if p.design.generators[1].mode == 0 {
        p.live.depth[12][effect(REVERB) + 5] = 0.28;
    }
    if p.live.knobs[effect(CHORUS) + 6] == 0.
        && p.live.knobs[effect(SHAPER) + 6] == 0.
        && matches!(i, 4 | 15 | 26 | 33 | 39)
    {
        set_fx(&mut p.live.knobs, CHORUS, [0.18, 0.32, 0.44, 0.86, 0.10, 0.24]);
    }
    if matches!(i, 3 | 9 | 24 | 44) {
        set_fx(&mut p.live.knobs, SHAPER, [0.24, 0.54, 0.16, 0.04, 0.50, 0.28]);
    }
    if p.live.knobs[BODY] > 0. {
        if matches!(i, 0 | 2 | 5 | 20 | 21 | 29 | 30 | 31 | 32 | 34 | 35 | 36 | 40 | 41 | 43 | 47) {
            p.live.knobs[BODY_FREQ_DAMP] = 0.72;
        } else if matches!(i, 4 | 10 | 12 | 14 | 15 | 18 | 25 | 44) {
            p.live.knobs[BODY_FREQ_DAMP] = 0.28;
        }
        p.live.knobs[BODY_FEEDBACK] = match i {
            4 | 31 => 0.28,  // Rebar & creaking timber bow contact grit
            14 | 40 => 0.24, // Pebble rattler & contact mic table buzz
            15 | 39 => 0.18, // Obsidian edge & cello rosin bite
            44 => 0.30,      // Subterranean boiler iron-pipe resonance
            47 => 0.22,      // Woven rope fiber tension buzz
            _ => 0.,
        };
        p.live.knobs[BODY_REL_DAMP] = match i {
            41 => 0.68,          // Felt & wool piano damper felt
            21 | 29 | 36 => 0.52, // Kiln/terracotta/driftwood keys & marimba
            20 | 30 | 35 => 0.46, // Udu, cedar log & gut pluck hand mute
            _ => 0.,
        };
    }
    if matches!(i, 1 | 26 | 33 | 46 | 49) {
        set_fx(&mut p.live.knobs, STEREOIZER, [0.46, 0.40, 0.52, 0.56, 0.74, 0.42]);
    }

    let is_deep = PRESETS[i].tags.contains(&"Deep");
    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        match slot {
            1 => {
                // Close / Dry / Matte / Soft variation
                let drop = if i == 43 { 0.18 } else { 0.11 };
                sk[CUTOFF] = (sk[CUTOFF] - drop).max(0.12);
                sk[CUT2] = (sk[CUT2] - 0.11).max(0.14);
                if i == 43 {
                    sk[POS_B + 4] *= 0.25;
                }
                sk[DRIVE_A] *= 0.35;
                sk[232] = (sk[232] - 0.22).max(0.08);
                sk[229] = (sk[229] + 0.18).min(0.95);
                sk[effect(REVERB) + 5] *= 0.45;
            }
            2 => {
                // Heavy / Raw / Resonant / Friction variation
                sk[CUTOFF] = (sk[CUTOFF] + 0.13).min(0.94);
                sk[CUT2] = (sk[CUT2] + 0.13).min(0.94);
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.28).min(0.90);
                sk[RES] = (sk[RES] + 0.14).min(0.90);
                sk[233] = (sk[233] + 0.18).min(0.95);
                sk[232] = (sk[232] + 0.20).min(0.95);
            }
            3 => {
                // Chamber / Cavern / Pickup-shift / Harmonic variation
                sk[235] = (sk[235] + 0.36) % 1.0;
                if i == 42 {
                    // Chest: drop overtone reed an octave down for deep vocal chest!
                    sk[POS_B + 1] = (sk[POS_B + 1] - 12. / 48.).max(0.);
                    sk[MODE] = 0.14;
                } else {
                    sk[POS_B + 1] = (sk[POS_B + 1] + 7. / 48.).min(1.);
                }
                sk[effect(REVERB) + 5] = (sk[effect(REVERB) + 5] + 0.16).min(0.62);
                sk[effect(REVERB) + 6] = 1.;
            }
            _ => {
                if is_deep {
                    // Still / Damp / Moss variation for deep ambient pads
                    sk[CUTOFF] = (sk[CUTOFF] - 0.14).max(0.12);
                    sk[RES] = (sk[RES] + 0.18).min(0.88);
                    sk[POS_A] = (sk[POS_A] + 0.38).min(0.96);
                    sk[effect(DELAY) + 5] = (sk[effect(DELAY) + 5] + 0.18).min(0.50);
                    sk[effect(DELAY) + 6] = 1.;
                } else {
                    // Tight / Tap / Mute / Close-mic transient variation
                    for a in ADSR {
                        sk[a] = ms(2.);
                        sk[a + 1] = ms(if i == 26 { 360. } else { 250. });
                        sk[a + 2] = if i == 26 { 0.18 } else { 0. };
                        sk[a + 3] = ms(75.);
                    }
                    sk[CUTOFF] = (sk[CUTOFF] + 0.12).min(0.92);
                    sk[228] = (sk[228] * 0.55).max(0.10);
                    sk[237] = (sk[237] * 0.45).max(0.04);
                    sk[BODY_REL_DAMP] = 0.72;
                }
            }
        }
    });
}
