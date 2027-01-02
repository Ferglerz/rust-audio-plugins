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

mod brass;
mod classics;
mod ensemble;
mod envelopes;
mod expansion;
mod oberheim;
mod pads;
mod percussion;
mod plucks;
pub(crate) mod real;
mod solo;
mod struck;

pub const TAGS: [&str; 16] = [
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
    "Deep",
    "Percussion",
    "Cosmic",
    "Real",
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

#[derive(Clone, Copy)]
pub struct ShippedPreset {
    pub bank: &'static str,
    pub name: &'static str,
    pub tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
}

pub fn shipped_tags(name: &str) -> u16 {
    let mut mask = SHIPPED
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(name))
        .map_or(0, |p| tag_mask(p.tags));
    if real::is_real(name) {
        mask |= tag_mask(&["Real"]);
    }
    mask
}

const fn preset(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset { bank: "Tableau", name, tags, scenes }
}

#[rustfmt::skip]
const ORIGINAL: [ShippedPreset; 109] = [
    preset("Initial sound", &["Keys"], ["Keys", "Air", "Tine", "Ripple", "Strike"]),
    preset("Glass current", &["Pad", "Texture"], ["Glass", "Halo", "Prism", "Current", "Shard"]),
    preset("Velvet bass", &["Bass", "Expressive"], ["Velvet", "Plush", "Pile", "Fold", "Thud"]),
    preset("Copper keys", &["Keys"], ["Copper", "Shine", "Alloy", "Patina", "Tap"]),
    preset("Tidal air", &["Pad", "Texture"], ["Tide", "Spray", "Crest", "Swell", "Ebb"]),
    preset("Pressure bloom", &["Pad", "Expressive"], ["Bud", "Bloom", "Petal", "Sway", "Seed"]),
    preset("Orbit lead", &["Lead", "Expressive"], ["Orbit", "Halo", "Comet", "Spin", "Pulse"]),
    preset("Low orbit", &["Bass"], ["Earth", "Lift", "Moon", "Drift", "Stone"]),
    preset("Felt sub", &["Bass"], ["Felt", "Soft", "Grain", "Roll", "Knock"]),
    preset("Rubber cable", &["Bass"], ["Cable", "Stretch", "Twist", "Wobble", "Snap"]),
    preset("Deep brass", &["Bass", "Brass"], ["Horn", "Air", "Roar", "Flutter", "Mute"]),
    preset("Reed bass", &["Bass"], ["Reed", "Breath", "Growl", "Bend", "Bark"]),
    preset("After dark", &["Bass", "Texture"], ["Dusk", "Haze", "Neon", "Shadow", "Night"]),
    preset("Neon thread", &["Lead"], ["Thread", "Glow", "Flare", "Weave", "Spark"]),
    preset("Silver reed", &["Lead"], ["Silver", "Mist", "Gleam", "Ripple", "Clink"]),
    preset("Arc runner", &["Lead"], ["Arc", "Rise", "Surge", "Run", "Flash"]),
    preset("Violet bend", &["Lead", "Expressive"], ["Violet", "Bloom", "Glow", "Bend", "Thorn"]),
    preset("Narrow fifth", &["Lead"], ["Fifth", "Choir", "Octave", "Swing", "Pluck"]),
    preset("Glass siren", &["Lead", "FX"], ["Siren", "Halo", "Alarm", "Sweep", "Shard"]),
    preset("Frost canopy", &["Pad", "Texture"], ["Canopy", "Snow", "Ice", "Drift", "Thaw"]),
    preset("Quiet weather", &["Pad"], ["Calm", "Mist", "Cloud", "Breeze", "Rain"]),
    preset("Solar veil", &["Pad"], ["Sun", "Halo", "Flare", "Wind", "Eclipse"]),
    preset("Choral haze", &["Pad", "Texture"], ["Choir", "Haze", "Hymn", "Hum", "Breath"]),
    preset("North window", &["Pad"], ["North", "Sky", "Glass", "Wind", "Frost"]),
    preset("Night ferry", &["Pad", "Texture"], ["Ferry", "Fog", "Horn", "Wake", "Dock"]),
    preset("Willow keys", &["Keys"], ["Willow", "Leaf", "Bark", "Sway", "Twig"]),
    preset("Muted copper", &["Keys"], ["Copper", "Felt", "Ring", "Rust", "Tap"]),
    preset("Salt piano", &["Keys"], ["Salt", "Foam", "Crystal", "Tide", "Grain"]),
    preset("Prism tine", &["Keys", "Bell"], ["Prism", "Light", "Tine", "Colour", "Glint"]),
    preset("Soft mallets", &["Keys", "Bell"], ["Mallet", "Felt", "Brass", "Roll", "Tap"]),
    preset("Velour chords", &["Keys", "Pad"], ["Velour", "Plush", "Chord", "Sway", "Touch"]),
    preset("Pine needles", &["Pluck"], ["Pine", "Mist", "Bough", "Sway", "Needle"]),
    preset("Crystal rain", &["Pluck", "Bell"], ["Rain", "Cloud", "Crystal", "Ripple", "Drop"]),
    preset("Bright nylon", &["Pluck"], ["Nylon", "Air", "String", "Slide", "Pick"]),
    preset("Sand harp", &["Pluck"], ["Sand", "Haze", "Harp", "Wave", "Grain"]),
    preset("Tuned drops", &["Pluck", "Bell"], ["Drop", "Mist", "Bell", "Ripple", "Drip"]),
    preset("Clockwork", &["Pluck", "Seq"], ["Clock", "Spring", "Gear", "Swing", "Tick"]),
    preset("Shifting gears", &["FX", "Seq"], ["Gear", "Idle", "Drive", "Shift", "Click"]),
    preset("Radio stars", &["FX", "Texture"], ["Radio", "Sky", "Star", "Orbit", "Static"]),
    preset("Distant bells", &["Bell", "FX"], ["Bells", "Air", "Tower", "Echo", "Chime"]),
    preset("Wire choir", &["FX", "Texture"], ["Wire", "Choir", "Metal", "Hum", "Pluck"]),
    preset("Pulse train", &["FX", "Seq"], ["Pulse", "Steam", "Horn", "Roll", "Rail"]),
    preset("Ice tunnel", &["FX", "Texture"], ["Ice", "Mist", "Tunnel", "Echo", "Crack"]),
    preset("Copper sampler", &["Hybrid", "Pluck"], ["Copper", "Air", "Alloy", "Warp", "Strike"]),
    preset("Granular halo", &["Hybrid", "Pad", "Texture"], ["Grain", "Halo", "Glow", "Orbit", "Dust"]),
    preset("Sine lattice", &["Hybrid", "Keys"], ["Sine", "Air", "Chord", "Phase", "Point"]),
    preset("Spectral copper", &["Hybrid", "Texture"], ["Copper", "Haze", "Shine", "Sweep", "Speck"]),
    preset("Three engines", &["Hybrid", "Pad", "Texture"], ["Trio", "Lift", "Power", "Cycle", "Spark"]),
    // 48..53 Analog & Acid Basses
    preset("Acid diode", &["Bass", "Seq"], ["Acid", "Fizz", "Diode", "Sweep", "Bite"]),
    preset("Sub tectonic", &["Bass"], ["Earth", "Uplift", "Fault", "Quake", "Rock"]),
    preset("Hollow reese", &["Bass", "Texture"], ["Hollow", "Air", "Roar", "Beat", "Edge"]),
    preset("FM growl", &["Bass", "Expressive"], ["FM", "Air", "Growl", "Bend", "Grit"]),
    preset("Rubber acid", &["Bass", "Seq"], ["Rubber", "Foam", "Acid", "Stretch", "Snap"]),
    // 53..58 Expressive & Vintage Leads
    preset("Mono saw lead", &["Lead", "Expressive"], ["Saw", "Air", "Teeth", "Slide", "Cut"]),
    preset("Sync scream", &["Lead"], ["Sync", "Rise", "Scream", "Sweep", "Gasp"]),
    preset("Harmonic flute", &["Lead", "Hybrid"], ["Flute", "Breath", "Pipe", "Trill", "Tongue"]),
    preset("Glass theremin", &["Lead", "Expressive"], ["Glass", "Halo", "Voice", "Glide", "Ping"]),
    preset("Comb solo", &["Lead", "FX"], ["Comb", "Air", "Teeth", "Ripple", "Pluck"]),
    // 58..63 Cinematic & Evolving Pads
    preset("Velvet choir", &["Pad", "Texture"], ["Choir", "Breath", "Vowel", "Vibrato", "Hum"]),
    preset("Drift horizon", &["Pad", "Expressive"], ["Line", "Sky", "Sun", "Drift", "Dusk"]),
    preset("Hollow cathedral", &["Pad", "Hybrid"], ["Nave", "Air", "Organ", "Echo", "Bell"]),
    preset("Amber swell", &["Pad", "Brass"], ["Amber", "Honey", "Gold", "Swell", "Resin"]),
    preset("Glacier mist", &["Pad", "Texture", "Hybrid"], ["Glacier", "Mist", "Ice", "Drift", "Melt"]),
    // 63..68 Keys, Organs & E-Pianos
    preset("Drawbar organ", &["Keys"], ["Organ", "Flute", "Reed", "Rotary", "Click"]),
    preset("Warm tine", &["Keys", "Bell"], ["Tine", "Warm", "Bell", "Tremolo", "Tap"]),
    preset("Felt upright", &["Keys"], ["Felt", "Soft", "String", "Pedal", "Hammer"]),
    preset("Clavinet snap", &["Keys", "Pluck"], ["Clav", "Air", "Wire", "Wah", "Snap"]),
    preset("Wurli bark", &["Keys", "Expressive"], ["Reed", "Felt", "Bark", "Tremolo", "Bite"]),
    // 68..73 Plucks, Strings & Acoustic Resonators
    preset("Koto string", &["Pluck"], ["Koto", "Air", "String", "Bend", "Pick"]),
    preset("Marimba wood", &["Pluck", "Bell"], ["Wood", "Air", "Bar", "Roll", "Mallet"]),
    preset("Glass harp", &["Pluck", "Bell", "Hybrid"], ["Harp", "Halo", "Glass", "Ripple", "Pluck"]),
    preset("Bowed cello", &["Texture", "Expressive"], ["Cello", "Air", "Bow", "Vibrato", "Pizz"]),
    preset("Ceramic kalimba", &["Pluck", "Bell"], ["Clay", "Glaze", "Tine", "Waver", "Thumb"]),
    // 73..78 Brass & Horns
    preset("Analog brass", &["Brass"], ["Brass", "Breath", "Horn", "Swell", "Mute"]),
    preset("Horn section", &["Brass", "Pad"], ["Horns", "Air", "Unison", "Swell", "Call"]),
    preset("Muted trumpet", &["Brass", "Lead", "Expressive"], ["Trumpet", "Air", "Brass", "Wah", "Mute"]),
    preset("Synth fanfare", &["Brass", "Keys"], ["Fanfare", "Rise", "Blaze", "March", "Call"]),
    preset("Dark trombones", &["Brass", "Bass"], ["Slide", "Breath", "Roar", "Bend", "Mute"]),
    // 78..83 Bells, Chimes & Metallic
    preset("FM tubular", &["Bell"], ["Tube", "Air", "Chime", "Beat", "Strike"]),
    preset("Steel chimes", &["Bell", "Pluck"], ["Steel", "Wind", "Alloy", "Sway", "Ping"]),
    preset("Crystal glock", &["Bell", "Keys"], ["Glass", "Halo", "Crystal", "Ring", "Tap"]),
    preset("Bronze gong", &["Bell", "FX", "Texture"], ["Bronze", "Bloom", "Gong", "Swell", "Strike"]),
    preset("Orbit bells", &["Bell", "Expressive"], ["Bell", "Halo", "Chime", "Orbit", "Tick"]),
    // 83..88 Rhythmic Sequences & Arps
    preset("Step ladder", &["Seq", "Bass"], ["Step", "Rise", "Rung", "Swing", "Tap"]),
    preset("Pulsing fifths", &["Seq", "Keys"], ["Fifth", "Chord", "Pulse", "Roll", "Gate"]),
    preset("Formula pulse", &["Seq", "FX"], ["Pulse", "Rise", "Peak", "Cycle", "Step"]),
    preset("Trance gate", &["Seq", "Pad"], ["Gate", "Air", "Rush", "Pulse", "Chop"]),
    preset("Polyrhythm tap", &["Seq", "Pluck"], ["Time", "Float", "Accent", "Swing", "Tap"]),
    // 88..93 Hybrid Engines
    preset("Cloud shimmer", &["Hybrid", "Pad", "Texture"], ["Cloud", "Mist", "Shimmer", "Drift", "Drop"]),
    preset("Spectral choir", &["Hybrid", "Pad"], ["Choir", "Haze", "Vowel", "Sweep", "Breath"]),
    preset("Additive organ", &["Hybrid", "Keys"], ["Organ", "Flute", "Reed", "Rotary", "Click"]),
    preset("Frozen grain", &["Hybrid", "Texture", "FX"], ["Frost", "Mist", "Ice", "Drift", "Grain"]),
    preset("Morphing strike", &["Hybrid", "Pluck", "Expressive"], ["Strike", "Air", "Metal", "Sweep", "Hit"]),
    // 93..98 Atmospheric FX & Drones
    preset("Solar drone", &["Texture", "FX", "Pad"], ["Sun", "Halo", "Flare", "Orbit", "Eclipse"]),
    preset("Bit crush storm", &["FX"], ["Storm", "Cloud", "Crush", "Thunder", "Bolt"]),
    preset("Feedback cave", &["FX", "Texture"], ["Cave", "Air", "Howl", "Echo", "Stone"]),
    preset("Laser sweep", &["FX", "Lead"], ["Beam", "Haze", "Flare", "Sweep", "Zap"]),
    preset("Tape warp", &["FX", "Texture", "Expressive"], ["Tape", "Hiss", "Drive", "Warp", "Stop"]),
    // 98..104 EaganMatrix-Inspired Expressive & Physical Models
    preset("Touch cello", &["Expressive", "Hybrid", "Pad"], ["Cello", "Air", "Bow", "Vibrato", "Touch"]),
    preset("Strike and bow", &["Expressive", "Hybrid", "Pluck"], ["Bow", "Breath", "String", "Sway", "Strike"]),
    preset("Bamboo breath", &["Expressive", "Lead", "Hybrid"], ["Bamboo", "Breath", "Pipe", "Trill", "Tap"]),
    preset("Pluck to glass", &["Expressive", "Pluck", "Bell"], ["String", "Air", "Glass", "Ring", "Pluck"]),
    preset("DSF brass swell", &["Expressive", "Brass", "Pad"], ["Horn", "Air", "Brass", "Swell", "Mute"]),
    preset("Continuum choir", &["Expressive", "Pad", "Texture"], ["Choir", "Breath", "Voice", "Slide", "Hum"]),
    // 104..109 Audio Input Presets
    preset("Sidechain Pad", &["Pad", "FX"], ["Pad", "Air", "Lift", "Pump", "Duck"]),
    preset("Stereo Vocoder", &["FX", "Lead"], ["Voice", "Air", "Choir", "Pan", "Speak"]),
    preset("Live Granular Halo", &["Texture", "FX", "Hybrid"], ["Grain", "Halo", "Glow", "Orbit", "Dust"]),
    preset("Modal Drum Resonator", &["FX", "Pluck", "Hybrid"], ["Drum", "Air", "Shell", "Roll", "Strike"]),
    preset("Dual-Input Orbit", &["FX", "Pad", "Hybrid"], ["Duo", "Ring", "Cross", "Orbit", "Pulse"]),
];

pub const PAD_START: usize = ORIGINAL.len();
const SOLO_START: usize = PAD_START + pads::COUNT;
const ENSEMBLE_START: usize = SOLO_START + solo::PRESETS.len();
const STRUCK_START: usize = ENSEMBLE_START + ensemble::PRESETS.len();
const OB_START: usize = STRUCK_START + struck::PRESETS.len();
const PERCUSSION_START: usize = OB_START + classics::COUNT;
const PLUCK_START: usize = PERCUSSION_START + percussion::COUNT;
const BRASS_START: usize = PLUCK_START + plucks::COUNT;
pub(super) const EXPANSION_START: usize = BRASS_START + brass::COUNT;
const COUNT: usize = EXPANSION_START + expansion::COUNT;

pub static SHIPPED: [ShippedPreset; COUNT] = {
    let mut bank = [ORIGINAL[0]; COUNT];
    let mut i = 0;
    while i < bank.len() {
        bank[i] = match i {
            0..PAD_START => ORIGINAL[i],
            PAD_START..SOLO_START => pads::entry(i - PAD_START),
            SOLO_START..ENSEMBLE_START => solo::PRESETS[i - SOLO_START],
            ENSEMBLE_START..STRUCK_START => ensemble::PRESETS[i - ENSEMBLE_START],
            STRUCK_START..OB_START => struck::PRESETS[i - STRUCK_START],
            OB_START..PERCUSSION_START => classics::entry(i - OB_START),
            PERCUSSION_START..PLUCK_START => percussion::entry(i - PERCUSSION_START),
            PLUCK_START..BRASS_START => plucks::entry(i - PLUCK_START),
            BRASS_START..EXPANSION_START => brass::entry(i - BRASS_START),
            _ => expansion::entry(i - EXPANSION_START),
        };
        i += 1;
    }
    bank
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub setup: Setup,
    pub live: Box<Patch>,
    pub bank: Box<Bank>,
    pub design: Box<Design>,
    pub library: Library,
    pub routes: Vec<Route>,
    pub cue: usize,
    pub morph: crate::morph::Weights,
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
            setup: c.setup.read().clone(),
            live: Box::new(live),
            bank: Box::new(c.bank.read().clone()),
            design: Box::new(*c.design.read()),
            library: c.library.read().clone(),
            routes,
            cue: c.cue.unmodulated_plain_value() as usize,
            morph: std::array::from_fn(|i| c.morph[i].amount.unmodulated_plain_value()),
            macros: std::array::from_fn(|i| c.macros[i].amount.unmodulated_plain_value()),
        }
    }
    pub fn shipped(index: usize) -> Self {
        let mut p = Self::build_shipped(index);
        envelopes::initialize_link(&mut p);
        fit_scenes(
            &mut p.bank,
            &p.design,
            &p.library,
            Some(SHIPPED[index].name),
        );
        p
    }

    fn build_shipped(index: usize) -> Self {
        let mut p = Self {
            setup: Setup {
                name: SHIPPED[index].name.into(),
                ..Default::default()
            },
            bank: Box::new(Bank::empty()),
            live: Default::default(),
            library: Default::default(),
            design: envelopes::design(),
            routes: (0..CONNECTIONS)
                .map(|i| Route::initial(crate::morph::pair(i).0))
                .collect(),
            cue: LIVE,
            morph: [0.; SLOTS.len()],
            macros: [0.; 4],
        };
        for (g, recipe) in p.design.gestures.iter_mut().zip([
            0, crate::studio::SLIDE_SWEEP, crate::studio::VELOCITY_CURVE,
        ]) {
            g.apply_recipe(recipe);
            g.mode = crate::studio::ExpressionMode::Direct;
        }
        p.setup.zone = crate::performance::Zone::Lower;
        if SHIPPED[index].tags.contains(&"Pluck") {
            p.routes[connection(4, 3)].depth = 1.;
        }
        if index >= PAD_START {
            p.instrument(index);
            return p;
        }
        if index >= 104 {
            p.audio_input_shipped(index - 104);
        } else if index >= 98 {
            p.expressive_shipped(index - 98);
        } else if index >= 48 {
            p.extended_shipped(index - 48);
        } else if index >= 43 {
            use crate::assets::{Clip, Kind::*};
            p.library.engines = match index {
                43 => [Sample, Table, Table],
                44 => [Sample, Table, Table],
                45 => [Additive, Table, Table],
                46 => [Resynthesis, Table, Table],
                _ => [Sample, Additive, Resynthesis],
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
                if engine == Sample && matches!(index, 44 | 47) {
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
                p.routes[connection(0, 3)].depth = 0.52;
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
                    (effect(crate::effects::COMP) + crate::effects::POWER, 1.),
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
                p.routes[connection(0, 3)].depth = 0.9;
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
                p.routes[connection(PRESSURE, 2)] = Route {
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
                p.routes[connection(SLIDE, 3)] = Route {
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
        p.balance_oscillators(index);
        p.voice_expression(index);
        // Author these on the live sound before building its five variations.
        // The dynamics routes use the compressors already active in the bank.
        use crate::effects::{DELAY, PAD_HALO, POWER, REVERB};
        let enable_halo = |k: &mut [f32; N], tilt: f32, mix: f32| {
            let b = effect(PAD_HALO);
            k[b..b + 6].copy_from_slice(&[0.55, 0.65, 0.68, tilt, 0.85, mix]);
            k[b + POWER] = 1.;
        };
        match index {
            1 => { // Glass current
                p.live.depth[CHORD_SIZE][effect(DELAY) + 5] = -0.18;
                p.live.depth[CHORD_SPAN][POS_A] = 0.23;
                enable_halo(&mut p.live.knobs, 0.58, 0.30);
            }
            3 => p.live.depth[CHORD_SIZE][RES] = -0.18, // Copper keys
            4 => p.live.depth[CHORD_SPAN][effect(REVERB) + 5] = 0.24, // Tidal air
            6 => { // Orbit lead
                p.live.depth[ORBIT_SPEED][CUTOFF] = 0.22;
                p.live.depth[ORBIT_CURVATURE][RES] = 0.18;
            }
            19 => enable_halo(&mut p.live.knobs, 0.64, 0.32), // Frost canopy
            21 => enable_halo(&mut p.live.knobs, 0.54, 0.30), // Solar veil
            58 => { // Velvet choir
                p.live.depth[CHORD_SIZE][stack(0) + 1] = -0.2;
                p.live.depth[CHORD_SPAN][3] = -0.23;
                p.live.depth[CHORD_SPAN][8] = 0.23;
                p.live.depth[GAIN_REDUCTION][effect(REVERB) + 5] = -0.28;
            }
            65 => p.live.depth[GAIN_REDUCTION][effect(REVERB) + 5] = -0.2, // Felt upright
            67 => p.live.depth[GAIN_REDUCTION][DRIVE_A] = -0.22, // Wurli bark
            82 => { // Orbit bells
                p.live.depth[ORBIT_PROXIMITY][POS_A] = 0.24;
                p.live.depth[ORBIT_SPEED][effect(REVERB) + 5] = 0.14;
            }
            _ => {}
        }
        if index != 0 {
            envelopes::layers(&mut p.live.knobs, SHIPPED[index]);
        }
        if SHIPPED[index].tags.contains(&"Pluck") {
            plucks::original(&mut p, index);
        } else {
            *p.bank = Bank::factory(&p.live, SHIPPED[index].scenes);
        }
        // Orbit bells has two custom variations on its recorded path.
        if index == 82 {
            for (slot, changes) in [
                (1, [(CUTOFF, 0.42), (MATRIX_FM + 1, 0.62)]),
                (
                    2,
                    [(POS_A, 0.85), (effect(crate::effects::REVERB) + 5, 0.62)],
                ),
            ] {
                let mut scene = *p.live;
                for (key, value) in changes {
                    scene.knobs[key] = value;
                }
                p.bank.save(slot, &scene);
            }
        }
        p.active_positions();
        p
    }

    fn instrument(&mut self, index: usize) {
        let k = &mut self.live.knobs;
        self.live.depth.fill([0.; N]);
        for (pos, drive) in POSITIONS.into_iter().zip(DRIVES) {
            k[pos + 4] = 0.;
            k[drive] = 0.;
        }
        k[MIX] = 0.;
        for (j, send) in FILTER_SENDS.into_iter().enumerate() {
            k[send..send + 4].fill(if j == 0 { 1. } else { 0. });
        }
        match index {
            PAD_START..SOLO_START => return pads::build(self, index - PAD_START),
            SOLO_START..ENSEMBLE_START => solo::build(self, index - SOLO_START),
            ENSEMBLE_START..STRUCK_START => ensemble::build(self, index - ENSEMBLE_START),
            STRUCK_START..OB_START => struck::build(self, index - STRUCK_START),
            OB_START..PERCUSSION_START => classics::build(self, index - OB_START),
            PERCUSSION_START..PLUCK_START => percussion::build(self, index - PERCUSSION_START),
            PLUCK_START..BRASS_START => plucks::build(self, index - PLUCK_START),
            BRASS_START..EXPANSION_START => brass::build(self, index - BRASS_START),
            _ => expansion::build(self, index - EXPANSION_START),
        }
        self.active_positions();
    }

    fn trim_layers(&mut self, gain: f32) {
        Self::trim_patch(&mut self.live, gain);
    }

    // Keep level modulation proportional to the calibrated starting levels.
    fn trim_patch(patch: &mut Patch, gain: f32) {
        for level in POSITIONS.map(|i| i + 4) {
            patch.knobs[level] = (patch.knobs[level] * gain).min(1.);
            for row in &mut patch.depth {
                row[level] *= gain;
            }
        }
    }

    fn balance_oscillators(&mut self, index: usize) {
        // Linear A/B/C trims in SHIPPED order. Calibrated on the strongest
        // 50 ms of C3, C4 and C5 at velocity 0.85 to include short plucks.
        #[rustfmt::skip]
        const GAIN: [f32; PAD_START] = [
            0.425, 1.316, 0.208, 1.176, 1.316, 0.876, 1.316, 0.440, 0.368, 0.528,
            0.253, 0.296, 0.331, 1.289, 1.316, 1.316, 1.316, 0.954, 1.202, 1.316,
            1.316, 1.277, 1.316, 1.316, 1.144, 0.955, 0.797, 0.706, 0.728, 0.697,
            0.445, 1.316, 1.316, 1.316, 1.316, 1.316, 1.316, 1.316, 1.316, 1.316,
            1.316, 1.316, 1.316, 1.209, 1.389, 1.389, 1.232, 1.389, 1.177, 0.591,
            0.221, 0.450, 1.040, 1.060, 0.716, 1.282, 1.263, 0.561, 0.903, 0.800,
            0.749, 0.695, 1.666, 1.041, 0.845, 0.951, 1.351, 0.575, 1.389, 1.267,
            0.885, 0.380, 0.700, 0.295, 0.463, 0.302, 0.762, 0.264, 1.195, 0.684,
            0.650, 0.600, 0.550, 1.041, 0.815, 1.168, 0.947, 1.052, 1.389, 1.389,
            0.903, 1.389, 1.389, 1.309, 1.515, 1.515, 0.795, 1.515, 0.320, 0.320,
            1.923, 0.400, 0.548, 1.027, 0.832, 1.136, 1.150, 0.450, 0.779,
        ];
        self.trim_layers(GAIN[index]);
        let p = &mut self.live;
        // Quiet voices at full level can use the oscillator shaper's
        // pre-gain. Stay on the clip edge to keep small signals linear.
        let drive = match index {
            37..=42 | 91 | 97 => 0.52,
            19 | 31..=36 | 44 | 48 | 66 | 68 | 94 | 96 => 0.38,
            _ => return,
        };
        for (pos, drive_key) in POSITIONS.into_iter().zip(DRIVES) {
            if p.knobs[pos + 4] > 0. {
                p.knobs[drive_key] = drive;
                p.knobs[drive_key + 1] = 0.5;
                p.knobs[curve_y(drive_key)] = 0.;
            }
        }
    }

    // Keep default LFO and scene routes only on engines with a Position parameter.
    fn active_positions(&mut self) {
        use crate::assets::Kind;
        for (j, (pos, engine)) in POSITIONS.into_iter().zip(self.library.engines).enumerate() {
            // Keep PWM available through scene blends, even when the live
            // sound starts in a different corner of the wave pad.
            let has_pulse = || {
                [WAVE_X[j], WAVE_Y[j]].into_iter().all(|key| {
                    std::iter::once(&*self.live)
                        .chain(self.bank.slots.iter().flatten().map(|s| &s.sound))
                        .any(|p| p.knobs[key] > 0. || p.depth.iter().any(|row| row[key] != 0.))
                })
            };
            if matches!(engine, Kind::Table | Kind::Dsf)
                || (engine == Kind::Basic && has_pulse())
            {
                continue;
            }
            for row in &mut self.live.depth {
                row[pos] = 0.;
            }
            for scene in self.bank.slots.iter_mut().flatten() {
                scene.sound.knobs[pos] = self.live.knobs[pos];
                for row in &mut scene.sound.depth {
                    row[pos] = 0.;
                }
            }
        }
    }

    // Env 5 carries a pluck or swell independently of the linked source amplitudes.
    const TIMBRE_ENV: usize = 17;

    fn timbre_envelope(curves: &mut crate::modulation::Curves, adsr: [f32; 4]) {
        use crate::modulation::Point;
        let [a, d, sustain, r] = adsr;
        let duration = (seconds(a) + seconds(d) + seconds(r)).max(1. / rate(1.));
        let peak = (seconds(a) / duration).max(0.01);
        let hold = (peak + seconds(d) / duration).min(0.99);
        // Use a knee one time constant into the decay to follow the exponential ADSR.
        let knee = peak + 0.2 * (hold - peak);
        let shape = &mut curves.shapes[2];
        shape.count = 5;
        for (point, (x, level, bend)) in shape.points.iter_mut().zip([
            (0., 0., 0.),
            (peak, 1., -0.5),
            (knee, sustain + (1. - sustain) * (-1_f32).exp(), -1.),
            (hold, sustain, 0.),
            (1., 0., 0.),
        ]) {
            *point = Point { x, y: 2. * level - 1., bend };
        }
        curves.rates[2] = ((1. / (duration * rate(0.))).log2() / (rate(1.) / rate(0.)).log2())
            .clamp(0., 1.);
    }

    fn core(index: usize) -> f32 {
        crate::studio::core_value(index)
    }

    // Keep performance on the voice side of the rack. Preserve authored
    // gestures and scene routes, including Pressure bloom and Orbit lead.
    fn voice_expression(&mut self, index: usize) {
        let p = &mut self.live;
        let [pressure, slide] = p.depth.get_disjoint_mut([PRESSURE, SLIDE]).unwrap();
        match index {
            5 | 98..=100 | 102..=103 => return,
            101 => {
                pressure[232] = 0.35; // Glass brightness, even with slide at zero
                return;
            }
            68..=72 | 78..=82 | 107 => {
                pressure[232] = 0.32;
                pressure[229] = -0.18;
                pressure[235] = 0.28;
                pressure[226] = 0.22;
                if index == 107 {
                    pressure[BODY] = 0.09;
                }
                slide[235] = 0.48; // Move the pickup along the resonator
                slide[233] = 0.24;
                return;
            }
            _ => {}
        }

        // Open dark filters. On already bright sounds lean into saturation.
        if pressure[CUTOFF] == 0. {
            pressure[CUTOFF] = (0.86 - p.knobs[CUTOFF]).clamp(0., 0.24);
        }
        if pressure[CUTOFF] < 0.14
            || matches!(index, 37..=47 | 53..=57 | 63..=67 | 73..=77 | 87..=90 | 97 | 106)
        {
            pressure[MIX] = 0.32;
        }
        match index {
            6 => {} // Slide already sweeps scene 4
            2 | 7..=12 | 48..=52 | 83..=87 => {
                slide[RES] = if p.knobs[RES] > 0.55 { -0.32 } else { 0.28 };
                slide[POS_A] = 0.26;
                if index == 87 {
                    slide[MODE] = 0.22;
                }
            }
            1 | 4 | 19..=24 | 58..=62 | 93..=97 | 104 | 108 => {
                // Counter-motion keeps the two layers distinct.
                slide[POS_A] = if p.knobs[POS_A] > 0.5 { -0.42 } else { 0.42 };
                slide[POS_B] = if p.knobs[POS_B] > 0.5 { -0.35 } else { 0.35 };
                slide[3] = 0.28;
                slide[8] = -0.28;
            }
            43 | 92 => slide[CUTOFF] = -0.38,
            106 => {
                slide[grain(0) + 1] = -0.15;
                slide[grain(0) + 2] = -0.3;
                slide[POS_B] = 0.36;
                pressure[grain(0) + 3] = 0.28;
            }
            44 | 88 | 91 => {
                slide[grain(0) + 5] = 0.21;
                slide[grain(0) + 2] = 0.32;
            }
            45 | 90 => slide[additive(0) + 3] = 0.48,
            46 | 89 => slide[scan(0)] = -0.35,
            47 => slide[additive(1) + 1] = 0.4,
            13..=18 | 53..=57 | 73..=77 | 105 => {
                slide[MODE] = 0.31;
                slide[DRIVE_B] = 0.32;
            }
            _ => {
                slide[POS_A] = if p.knobs[POS_A] > 0.5 { -0.4 } else { 0.4 };
                slide[4] = -0.24;
                slide[9] = 0.23;
            }
        }
    }

    // Six families with individual oscillator voicings, articulation and motion.
    // Keep the original seven indices stable for automation and examples.
    fn voicing(&mut self, index: usize) {
        use crate::effects::{CHORUS, DELAY, PHASER, POWER, REVERB};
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
        Self::timbre_envelope(&mut self.design.curves, [0.04, decay, 0., release]);
        self.live.depth[Self::TIMBRE_ENV][CUTOFF] = [0.24, 0.13, 0.11, 0.22, 0.38, 0.17][family];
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
            k[MATRIX_FM + 1] = 0.025 * (color + 1) as f32;
            self.live.depth[Self::TIMBRE_ENV][MATRIX_FM + 1] = 0.10;
        }
        if family == 5 {
            k[effect(PHASER) + POWER] = 1.;
            let [x, y] = core_axes(0);
            k[x] = 0.18 + 0.1 * color as f32;
            k[y] = 0.35;
            self.live.depth[0][x] = 0.15;
            self.live.depth[Self::TIMBRE_ENV][y] = 0.35;
            self.live.depth[SLIDE][CURVE_Y] = 0.32;
            k[MATRIX_RING + 1] = 0.12 + 0.09 * color as f32;
            self.live.depth[7][POS_B] = 0.24;
            self.live.depth[15][MODE] = 0.44;
            self.routes[connection(0, 3)].depth = 0.45;
            self.design.lfos[0].division = 2 + color;
            self.design.lfos[0].stereo = 2;
        }
        for u in [DELAY, REVERB] {
            k[effect(u) + POWER] = 1.;
        }
        k[BUS_EQ_POST + POWER] = 1.;
        k[BUS_EQ_POST] = if family == 0 { 0.59 } else { 0.45 };
        k[BUS_EQ_POST + 2] = 0.42 + color as f32 * 0.03;
        k[BUS_EQ_POST + 4] = 0.54;
        k[effect(DELAY)] = 0.39 + color as f32 * 0.06;
        k[effect(DELAY) + 5] = [0., 0.20, 0.13, 0.05, 0.22, 0.29][family];
        k[effect(REVERB) + 5] = [0.04, 0.18, 0.37, 0.19, 0.25, 0.34][family];
    }
    fn expressive_shipped(&mut self, slot: usize) {
        use crate::assets::Kind;
        use crate::performance::AmpMode;
        use crate::studio::BodyPlace;
        self.setup.amp_mode = AmpMode::Blend;
        self.setup.touch_persist = 8;
        let k = &mut self.live.knobs;
        match slot {
            0 => {
                // Touch cello: stick-slip Body string -> Wood coupled body + Bow Swell + Sympathy
                self.design.gestures[0].apply_recipe(0); // Bow Swell
                self.design.body_topology = crate::studio::BodyTopology::Serial;
                self.routes[connection(PRESSURE, 2)] = Route {
                    depth: 1.,
                    per_note: true,
                    ..Default::default()
                };
                k[POSITIONS[0] + 4] = 0.55;
                k[BODY] = 0.29;
                k[225] = 0.5; // String material
                k[226] = 0.25; // light strike
                k[227] = 0.58; // stick-slip bow
                k[228] = 0.62; // decay
                k[229] = 0.35; // damping
                k[BODY_FREQ_DAMP] = 0.62;
                k[BODY_FEEDBACK] = 0.16;
                k[235] = 0.38; // pickup
                k[BODY_REL_DAMP] = 0.52;
                k[BODY_B_MATERIAL] = 0.; // Wood resonance box
                k[BODY_B_TUNE] = 0.25; // -12 st
                k[BODY_COUPLING] = 0.48;
                k[BODY_COUPLING_PRESS] = 0.28;
                k[CUTOFF] = 0.62;
                k[effect(4) + 5] = 0.28;
                k[effect(4) + 6] = 1.;
                let sb = effect(crate::effects::SYMPATHY);
                k[sb..sb + 6].copy_from_slice(&[0.55, 0.50, 0.38, 0.42, 0.78, 0.26]);
                k[sb + crate::effects::POWER] = 1.;
                self.live.depth[PRESSURE][227] = 0.42;
                self.live.depth[SLIDE][235] = 0.45;
                self.live.depth[KEY_SOURCE][CUTOFF] = -0.22;
            }
            1 => {
                // Strike and bow: dZ impact strike + Z continuous bow + Parallel coupled Metal + Sympathy
                self.design.body_topology = crate::studio::BodyTopology::Parallel;
                k[POSITIONS[0] + 4] = 0.35;
                k[BODY] = 0.29;
                k[225] = 0.17; // Wood <-> Glass
                k[226] = 0.85; // Strike
                k[227] = 0.22; // Bow
                k[228] = 0.55;
                k[229] = 0.28;
                k[BODY_FREQ_DAMP] = 0.48;
                k[BODY_FEEDBACK] = 0.14;
                k[237] = 0.22; // Mallet hardness
                k[BODY_REL_DAMP] = 0.28;
                k[BODY_B_MATERIAL] = 2. / 6.; // Metal
                k[BODY_B_TUNE] = 0.5 + 7. / 48.; // +7 st
                k[BODY_COUPLING] = 0.42;
                k[BODY_COUPLING_PRESS] = 0.32;
                self.live.depth[STRIKE_SOURCE][226] = 0.4;
                self.live.depth[STRIKE_SOURCE][CUTOFF] = 0.35;
                self.live.depth[PRESSURE][227] = 0.75;
                self.live.depth[SLIDE][225] = 0.5;
                k[effect(4) + 5] = 0.25;
                k[effect(4) + 6] = 1.;
                let sb = effect(crate::effects::SYMPATHY);
                k[sb..sb + 6].copy_from_slice(&[0.50, 0.52, 0.35, 0.40, 0.76, 0.24]);
                k[sb + crate::effects::POWER] = 1.;
            }
            2 => {
                // Bamboo breath: Pipe + Formant 4-corner pad
                self.design.body_place = BodyPlace::PreFilters;
                self.library.engines[0] = Kind::Noise;
                k[POSITIONS[0] + 4] = 0.52;
                k[POSITIONS[1] + 4] = 0.38;
                k[core_corners(0)[0]] = Self::core(crate::studio::CORE_PIPE);
                k[core_corners(0)[1]] = Self::core(crate::studio::CORE_FORMANT);
                k[core_corners(0)[2]] = Self::core(crate::studio::CORE_STRING);
                k[core_corners(0)[3]] = Self::core(crate::studio::CORE_TRANSISTOR);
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
                // Pluck to glass: String waveguide morphing into Parallel Glass + String Body
                self.design.gestures[0].apply_recipe(3); // Pressure × Slide
                self.design.body_topology = crate::studio::BodyTopology::Parallel;
                k[POSITIONS[0] + 4] = 0.65;
                k[core_corners(0)[0]] = Self::core(crate::studio::CORE_STRING);
                k[core_corners(0)[1]] = Self::core(crate::studio::CORE_FORMANT);
                k[core_corners(0)[2]] = Self::core(crate::studio::CORE_COMB_PLUS);
                k[core_corners(0)[3]] = Self::core(crate::studio::CORE_K35);
                k[CUTOFF] = 0.64;
                k[RES] = 0.78;
                k[MODE] = 0.32;
                k[BODY] = 0.22;
                k[225] = 0.2; // Glass
                k[226] = 0.72;
                k[BODY_FREQ_DAMP] = 0.24;
                k[BODY_REL_DAMP] = 0.34;
                k[BODY_B_MATERIAL] = 3. / 6.; // String
                k[BODY_B_TUNE] = 0.5; // 0 st
                k[BODY_COUPLING] = 0.38;
                k[BODY_COUPLING_PRESS] = 0.22;
                self.live.depth[SLIDE][BODY] = 0.12;
                self.live.depth[SLIDE][225] = 0.4;
                self.live.depth[PRESSURE][MODE] = 0.45;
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
                k[POSITIONS[1] + 1] = (k[POSITIONS[1] + 1] + 0.04 / 48.).clamp(0., 1.);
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
                k[POSITIONS[1] + 1] = (k[POSITIONS[1] + 1] - 0.03 / 48.).clamp(0., 1.);
                k[POSITIONS[1] + 4] = 0.46;
                k[POSITIONS[2]] = 0.42;
                k[POSITIONS[2] + 1] = 0.5 + 12. / 48.;
                k[POSITIONS[2] + 4] = 0.34;
                k[core_corners(0)[0]] = Self::core(crate::studio::CORE_FORMANT);
                k[core_corners(0)[1]] = Self::core(crate::studio::CORE_HARMONIC);
                k[core_corners(0)[2]] = Self::core(crate::studio::CORE_PIPE);
                k[core_corners(0)[3]] = Self::core(crate::studio::CORE_BANK);
                k[CUTOFF] = 0.58;
                k[RES] = 0.62;
                k[MODE] = 0.25;
                k[ATTACK] = 0.55;
                k[RELEASE] = 0.72;
                self.design.gestures[0].apply_recipe(2); // Keyboard Tilt
                self.live.depth[PRESSURE][MODE] = 0.65;
                self.live.depth[SLIDE][MODE] = 0.45;
                self.live.depth[PRESSURE][RES] = 0.25;
                k[effect(4) + 5] = 0.42;
                k[effect(4) + 6] = 1.;
            }
        }
    }
    fn ensemble_variation(k: &mut [f32; N], drift: f32, spread: f32, _warmth: f32) {
        for keys in VARIATION {
            k[keys[0]] = drift;
            k[keys[2]] = spread;
        }
        k[241] = spread;
        k[FILTER_SPREAD[0]] = spread;
    }

    fn extended_shipped(&mut self, n: usize) {
        use crate::assets::{Clip, Kind, Source::*};
        use crate::effects::{CHORUS, COMP, DELAY, FLANGER, PHASER, POWER, REVERB};
        let family = n / 5;
        let idx = n % 5;
        let f = idx as f32;
        let k = &mut self.live.knobs;

        // Shared mild Post-FX EQ + compressor polish for most new patches
        k[BUS_EQ_POST + POWER] = 1.;
        k[BUS_EQ_POST + 5] = 0.5;
        k[BUS_EQ_POST] = 0.48 + 0.02 * f;
        k[BUS_EQ_POST + 4] = 0.52 + 0.015 * f;
        k[effect(COMP) + POWER] = if idx % 2 == 0 { 1. } else { 0. };
        k[effect(COMP)] = 0.55;
        k[effect(COMP) + 1] = 0.35;
        k[effect(COMP) + 5] = 0.35;

        match family {
            // 0: Analog & Acid Basses (48..53)
            0 => {
                self.setup.mode = Mode::Legato;
                self.library.set_sources(k, match idx {
                    0 => [Saw, Pulse, Sine],
                    1 => [Sine, Triangle, Saw],
                    2 => [Saw, Saw, Pulse],
                    3 => [Dsf, Sine, Saw],
                    _ => [Pulse, Saw, Triangle],
                });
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
                Self::timbre_envelope(&mut self.design.curves, [0.01, 0.28 + 0.05 * f, 0.05, 0.14]);
                k[CUTOFF] = 0.26 + 0.035 * f;
                k[RES] = [0.68, 0.22, 0.41, 0.34, 0.74][idx];
                k[TONE] = Self::core([
                    crate::studio::CORE_DIODE,
                    crate::studio::CORE_TRANSISTOR,
                    crate::studio::CORE_K35,
                    crate::studio::CORE_SEM,
                    crate::studio::CORE_DIODE,
                ][idx]);
                k[DRIVE_A] = 0.28 + 0.08 * f;
                k[CURVE_Y] = 0.12 + 0.08 * f;
                k[LOWER[0][0]] = if idx == 1 { 0.65 } else { 0.42 };
                k[LOWER[0][1]] = 0.05;
                k[LOWER[0][2]] = 0.5;
                self.live.depth[Self::TIMBRE_ENV][CUTOFF] = 0.48;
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
                    Self::ensemble_variation(k, 0.0385, 0.055, 0.35);
                }
                if idx == 3 {
                    k[MATRIX_FM + 1] = 0.38;
                    k[AUDIO] = 0.28;
                    self.live.depth[0][MATRIX_FM + 1] = 0.06;
                    self.live.depth[0][POS_A] = 0.42;
                }
            }
            // 1: Expressive & Vintage Leads (53..58)
            1 => {
                self.setup.mode = if idx % 2 == 0 { Mode::Legato } else { Mode::Mono };
                self.library.set_sources(k, match idx {
                    0 => [Saw, Pulse, Table],
                    1 => [Saw, Saw, Triangle],
                    2 => [Additive, Sine, Noise],
                    3 => [Sine, Table, Triangle],
                    _ => [Pulse, Saw, Table],
                });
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
                self.live.depth[0][POS_A + 1] = 0.14 / 48.;
                self.live.depth[SLIDE][CUTOFF] = 0.42;
                self.live.depth[PRESSURE][RES] = 0.24;
                self.live.depth[3][CUTOFF] = 0.18;
                if idx == 1 {
                    k[SYNC_DEPTH] = 0.85;
                    k[6] = 0.81;
                    Self::timbre_envelope(&mut self.design.curves, [0.44, 0.62, 0.17, 0.57]);
                    self.live.depth[Self::TIMBRE_ENV][6] = 0.35;
                }
                if idx == 2 {
                    k[additive(0)] = 0.45;
                    k[additive(0) + 2] = 0.72;
                    k[additive(0) + 3] = 0.58;
                    k[AUX] = 0.14;
                }
                if idx == 4 {
                    k[TONE] = Self::core(crate::studio::CORE_COMB_PLUS);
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
                self.library.set_sources(k, match idx {
                    0 => [Table, Table, Table],
                    1 => [Saw, Triangle, Table],
                    2 => [Sample, Table, Table],
                    3 => [Saw, Pulse, Sine],
                    _ => [Resynthesis, Table, Sample],
                });
                if idx == 2 || idx == 4 {
                    let wav = std::sync::Arc::new(Clip::strike());
                    for (j, eng) in self.library.engines.into_iter().enumerate() {
                        if eng.file() {
                            self.library.clips[j] = Some(wav.clone());
                        }
                    }
                    if idx == 2 {
                        k[grain(0)] = 1.;
                        k[grain(0) + 4] = 0.22;
                        k[grain(0) + 9] = 0.9;
                    } else {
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
                k[core_corners(0)[1]] = Self::core(crate::studio::CORE_FORMANT);
                k[core_axes(0)[0]] = if idx == 0 { 0.68 } else { 0.25 };
                k[stack(0)] = voice_value(3);
                k[stack(0) + 1] = 0.28 + 0.04 * f;
                k[stack(0) + 2] = 0.85;
                Self::ensemble_variation(k, 0.0525 + 0.0105 * f, 0.075 + 0.015 * f, 0.45);
                self.design.lfos[0].division = 2 + idx % 3;
                self.design.lfos[0].stereo = 2;
                self.live.depth[0][CUTOFF] = 0.22;
                self.live.depth[1][POS_B] = 0.38;
                self.live.depth[PRESSURE][46] = 0.28;
                self.live.depth[SLIDE][core_axes(0)[0]] = 0.32;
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
                self.library.set_sources(k, match idx {
                    0 => [Table, Table, Sine],
                    1 => [Sine, Dsf, Table],
                    2 => [Triangle, Table, Sine],
                    3 => [Pulse, Saw, Table],
                    _ => [Dsf, Pulse, Triangle],
                });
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
                self.library.set_sources(k, match idx {
                    0 => [Triangle, Saw, Noise],
                    1 => [Sine, Triangle, Table],
                    2 => [Additive, Sine, Table],
                    3 => [Saw, Triangle, Noise],
                    _ => [Table, Sine, Triangle],
                });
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
                k[BODY] = if bowed { 0.24 } else { 0.52 + 0.055 * f };
                k[225] = [3., 0., 1., 3., 5.][idx] / 6.; // String, Wood, Glass, String, Ceramic
                k[226] = if bowed { 0.12 } else { 0.65 }; // Strike
                k[227] = if bowed { 0.78 } else { 0.0 }; // Bow
                k[229] = 0.35 + 0.08 * f;
                k[236] = 0.45 + 0.08 * f;
                match idx {
                    0 | 3 => {
                        // Koto string & Bowed cello: Serial String -> Wood chamber + Sympathy
                        self.design.body_topology = crate::studio::BodyTopology::Serial;
                        k[BODY_B_MATERIAL] = 0.; // Wood
                        k[BODY_B_TUNE] = 0.25; // -12 st
                        k[BODY_COUPLING] = 0.46;
                        k[BODY_COUPLING_PRESS] = 0.24;
                        let sb = effect(crate::effects::SYMPATHY);
                        k[sb..sb + 6].copy_from_slice(&[0.52, 0.50, 0.38, 0.40, 0.74, 0.24]);
                        k[sb + POWER] = 1.;
                    }
                    1 | 2 => {
                        // Marimba wood & Glass harp: Parallel coupled resonator + gentle Sympathy
                        self.design.body_topology = crate::studio::BodyTopology::Parallel;
                        k[BODY_B_MATERIAL] = if idx == 1 { 5. / 6. } else { 2. / 6. };
                        k[BODY_B_TUNE] = if idx == 1 { 0.25 } else { 0.5 + 7. / 48. };
                        k[BODY_COUPLING] = 0.40;
                        let sb = effect(crate::effects::SYMPATHY);
                        k[sb..sb + 6].copy_from_slice(&[0.48, 0.54, 0.34, 0.36, 0.76, 0.22]);
                        k[sb + POWER] = 1.;
                    }
                    _ => {}
                }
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
                self.library.set_sources(k, match idx {
                    0 => [Saw, Saw, Pulse],
                    1 => [Saw, Pulse, Saw],
                    2 => [Saw, Triangle, Noise],
                    3 => [Saw, Saw, Table],
                    _ => [Saw, Pulse, Triangle],
                });
                k[1] = if idx == 4 { 0.25 } else { 0.5 };
                k[6] = k[1];
                k[43] = 0.5;
                k[POS_A + 1] = (k[POS_A + 1] - 0.03 / 48.).clamp(0., 1.);
                k[POS_B + 1] = (k[POS_B + 1] + 0.03 / 48.).clamp(0., 1.);
                k[4] = 0.72;
                k[9] = 0.54;
                k[46] = 0.36;
                k[ATTACK] = 0.09 + 0.03 * f;
                k[DECAY] = 0.48 + 0.04 * f;
                k[SUSTAIN] = 0.76;
                k[RELEASE] = 0.28 + 0.05 * f;
                Self::timbre_envelope(&mut self.design.curves, [0.08 + 0.025 * f, 0.42, 0.38, 0.26]);
                k[CUTOFF] = 0.28 + 0.04 * f;
                k[RES] = 0.28 + 0.04 * f;
                k[TONE] = Self::core(crate::studio::CORE_CASCADE_24);
                k[core_corners(0)[1]] = Self::core(crate::studio::CORE_K35);
                k[core_axes(0)[0]] = 0.6;
                k[stack(0)] = voice_value(3);
                k[stack(0) + 1] = 0.22 + 0.04 * f;
                k[stack(0) + 2] = 0.74;
                Self::ensemble_variation(k, 0.06125, 0.0875, 0.4);
                self.live.depth[Self::TIMBRE_ENV][CUTOFF] = 0.42 + 0.04 * f;
                self.live.depth[3][CUTOFF] = 0.2;
                self.live.depth[PRESSURE][CUTOFF] = 0.24;
                k[effect(CHORUS) + POWER] = if idx == 1 || idx == 3 { 1. } else { 0. };
                k[effect(CHORUS) + 5] = 0.3;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.26 + 0.04 * f;
            }
            // 6: Bells, Chimes & Metallic (78..83)
            6 => {
                self.library.set_sources(k, match idx {
                    0 => [Dsf, Sine, Table],
                    1 => [Dsf, Additive, Triangle],
                    2 => [Additive, Dsf, Sine],
                    3 => [Dsf, Noise, Table],
                    _ => [Table, Dsf, Additive],
                });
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
                // Additive can modulate the FM oscillator but cannot receive phase or FM.
                let edge = if idx == 2 { 3 } else { 1 };
                k[MATRIX_FM + edge] = 0.32 + 0.08 * f;
                k[MATRIX_RING + 1] = 0.26 + 0.06 * f;
                k[NETWORK + edge] = 0.18 + 0.04 * f;
                k[MATRIX_MIX] = 0.45 + 0.08 * f;
                k[BODY] = 0.38 - 0.042 * f;
                k[225] = 2. / 6.; // Metal
                k[226] = 0.55;
                k[BODY_FREQ_DAMP] = 0.26;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB)] = 0.78;
                k[effect(REVERB) + 1] = 0.68;
                k[effect(REVERB) + 5] = 0.38 + 0.04 * f;
                if idx == 4 {
                    k[ORBIT + 3] = 0.4;
                    k[ORBIT + 4] = 0.5;
                    let pad = &mut self.design.pad;
                    pad.count = 3;
                    pad.path[..3].copy_from_slice(&[pad.nodes[1], [0.5, 0.42], pad.nodes[2]]);
                    pad.closed = true;
                    pad.rebuild_bends();
                }
            }
            // 7: Rhythmic Sequences & Arps (83..88)
            7 => {
                self.library.set_sources(k, match idx {
                    0 => [Saw, Pulse, Sine],
                    1 => [Pulse, Triangle, Table],
                    2 => [Table, Saw, Pulse],
                    3 => [Saw, Saw, Table],
                    _ => [Triangle, Table, Dsf],
                });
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
                self.library.set_sources(k, match idx {
                    0 => [Sample, Table, Sine],
                    1 => [Resynthesis, Table, Table],
                    2 => [Additive, Table, Sine],
                    3 => [Sample, Noise, Resynthesis],
                    _ => [Sample, Additive, Sample],
                });
                let wav = std::sync::Arc::new(Clip::strike());
                for (j, eng) in self.library.engines.into_iter().enumerate() {
                    if eng.file() {
                        self.library.clips[j] = Some(wav.clone());
                    }
                    k[POSITIONS[j] + 4] = if j == 0 { 0.72 } else { 0.32 + 0.06 * f };
                    let cloud = eng == Kind::Sample
                        && ((idx == 0 && j == 0) || (idx == 3 && j == 0) || (idx == 4 && j == 2));
                    if cloud {
                        k[grain(j)] = 1.;
                        k[grain(j) + 4] = 0.16 + 0.08 * f;
                        k[grain(j) + 9] = 0.92;
                        k[grain(j) + 8] = if idx == 3 { 0.92 } else { 0.25 };
                        self.live.depth[0][grain(j) + 1] = 0.14;
                    }
                    if eng == Kind::Additive {
                        k[additive(j)] = 0.62;
                        k[additive(j) + 1] = 0.5 + 0.06 * f;
                        k[additive(j) + 3] = 0.42;
                        self.live.depth[1][additive(j) + 2] = 0.28;
                    }
                    if eng == Kind::Resynthesis {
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
                self.library.set_sources(k, match idx {
                    0 => [Table, Table, Noise],
                    1 => [Noise, Dsf, Pulse],
                    2 => [Table, Noise, Triangle],
                    3 => [Sine, Saw, Noise],
                    _ => [Table, Triangle, Saw],
                });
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
                k[TONE] = Self::core([
                    crate::studio::CORE_COMB_PLUS,
                    crate::studio::CORE_CUT_WARP,
                    crate::studio::CORE_COMB_MINUS,
                    crate::studio::CORE_RES_WARP,
                    crate::studio::CORE_COMB_PLUS,
                ][idx]);
                k[158] = 0.58;
                k[170] = 0.42;
                k[171] = if idx == 1 { 0.68 } else { 0.28 };
                k[172] = if idx == 1 { 7. / 8. } else { 0.25 }; // Bits for bit crush storm
                k[DRIVE_A] = 0.24 + 0.12 * f;
                self.design.lfos[0].division = 1 + idx;
                self.live.depth[0][CUTOFF] = 0.38;
                self.live.depth[1][1] = if idx == 3 { -0.45 } else { 0.0 };
                self.live.depth[1][POS_A + 1] = (if idx == 4 { 0.32 } else { 0.0 }) / 48.;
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
                if idx == 0 {
                    let s = effect(crate::effects::STEREOIZER);
                    k[s..s + STRIDE].copy_from_slice(&[0.52, 0.38, 0.58, 0.58, 0.72, 0.46, 1.]);
                }
            }
        }
    }
    fn audio_input_shipped(&mut self, idx: usize) {
        use crate::assets::Source::*;
        use crate::effects::{REVERB, SC_COMP, SPECTRAL, VOCODER, DELAY, POWER};
        use crate::input::{BodyExciteSource, ScSource, SpectralMode, ThruMode, VocoderRouting};
        let k = &mut self.live.knobs;
        match idx {
            0 => {
                // Sidechain Pad: warm wavetable pad ducked by Aux before Reverb
                self.library.set_sources(k, [Table, Table, Saw]);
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
                let mut order = crate::effects::Order::default();
                let sc_slot = order.slot(SC_COMP);
                let rev_slot = order.slot(REVERB);
                order.move_to(sc_slot, rev_slot);
                self.design.order = order;
            }
            1 => {
                // Stereo Vocoder: saw/organ chord carrier modulated by Aux
                self.library.set_sources(k, [Saw, Table, Pulse]);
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
                // Live Granular Halo: Osc A = Live Cloud Main, shimmer Delay + Reverb + Pad Halo
                self.library.set_sources(k, [LiveCloud, Table, Table]);
                self.library.input_bus[0] = 0;
                k[4] = 0.85;
                k[9] = 0.84;
                k[grain(0)] = 1.;
                k[grain(0) + 1] = 0.18;
                k[grain(0) + 2] = 0.45;
                k[grain(0) + 3] = 0.7;
                k[grain(0) + 4] = 0.26;
                k[grain(0) + 6] = 0.85;
                k[grain(0) + 7] = 0.3;
                self.live.depth[PRESSURE][grain(0) + 9] = 0.65;
                k[effect(DELAY) + POWER] = 1.;
                k[effect(DELAY) + 5] = 0.35;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB)] = 0.82;
                k[effect(REVERB) + 1] = 0.74;
                k[effect(REVERB) + 5] = 0.5;
                let hb = effect(crate::effects::PAD_HALO);
                k[hb..hb + 6].copy_from_slice(&[0.55, 0.65, 0.68, 0.56, 0.85, 0.30]);
                k[hb + POWER] = 1.;
                self.design.input.thru = ThruMode::VoiceThru;
            }
            3 => {
                // Modal Drum Resonator: Parallel Metal + Membrane Body excited by Aux In
                self.library.set_sources(k, [Table, Table, Table]);
                self.design.body_topology = crate::studio::BodyTopology::Parallel;
                k[4] = 0.1;
                k[9] = 0.;
                // The modal oscillators can ring at full scale from Aux alone.
                k[BODY] = 0.18;
                k[BODY_EXT_EXCITE] = 0.9;
                k[225] = 2. / 6.; // Metal
                k[226] = 0.1;
                k[228] = 0.62;
                k[229] = 0.32;
                k[BODY_FREQ_DAMP] = 0.32;
                k[BODY_FEEDBACK] = 0.18;
                k[236] = 0.55;
                k[BODY_B_MATERIAL] = 4. / 6.; // Membrane
                k[BODY_B_TUNE] = 0.5 - 5. / 48.; // -5 st
                k[BODY_COUPLING] = 0.45;
                self.design.input.body_excite = BodyExciteSource::Aux;
                self.design.input.thru = ThruMode::VoiceThru;
                k[effect(REVERB) + POWER] = 1.;
                k[effect(REVERB) + 5] = 0.3;
            }
            _ => {
                // Dual-Input Orbit: Main mod -> Orbit X, Aux mod -> Orbit Y, Spectral Bloom
                self.library.set_sources(k, [Table, Saw, Table]);
                self.routes[crate::morph::connection(MAIN_MOD, 1)] = Route {
                    depth: 0.9,
                    ..Default::default()
                };
                self.routes[crate::morph::connection(AUX_MOD, 2)] = Route {
                    depth: 0.9,
                    ..Default::default()
                };
                k[effect(SPECTRAL) + POWER] = 1.;
                k[effect(SPECTRAL)] = 0.68;
                k[effect(SPECTRAL) + 2] = 0.25;
                k[effect(SPECTRAL) + 3] = 0.78;
                k[effect(SPECTRAL) + 4] = 0.25;
                k[effect(SPECTRAL) + 5] = 0.80;
                self.design.input.spectral_mode = SpectralMode::Bloom;
                self.design.input.spectral_source = 0;
            }
        }
    }
    pub fn valid(&self) -> bool {
        fn valid_patch(p: &Patch) -> bool {
            p.knobs.iter().all(|x| (0.0..=1.).contains(x))
                && p.depth.iter().flatten().all(|x| x.abs() <= 1.)
        }
        let pe = self.design.prob_excite;
        (0.25..=32.0).contains(&pe.rate_hz)
            && [
                pe.probability,
                pe.regularity,
                pe.pressure_drive,
                pe.velocity_weight,
                pe.chord_scale,
                pe.slide_quantize,
            ]
            .into_iter()
            .all(|x| (0.0..=1.0).contains(&x))
            && self.design.pad.count as usize <= crate::studio::ORBIT_POINTS
            && self.design.pad.recorded_secs.is_finite()
            && self.design.pad.recorded_secs >= 0.
            && self
                .design
                .pad
                .times
                .iter()
                .all(|t| t.is_finite() && (0. ..=1.).contains(t))
            && self
                .design
                .pad
                .path
                .iter()
                .chain(&self.design.pad.nodes)
                .chain(&self.design.pad.bends)
                .flatten()
                .all(|v| v.is_finite() && (-2. ..=3.).contains(v))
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
                .all(|x| (0.0..=1.).contains(x))
            && valid_patch(&self.live)
            && self
                .bank
                .slots
                .iter()
                .flatten()
                .all(|s| valid_patch(&s.sound))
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
        if !valid_name(name) {
            return Err("Invalid preset name");
        }
        fs::create_dir_all(folder).map_err(|_| "Preset folder unavailable")?;
        let path = folder.join(format!("{name}.tableau"));
        // Save a concrete biosphere for each occupied scene. Use the same
        // schema for disk and in-memory serialization.
        let mut saved = self.clone();
        saved.setup.name = name.into();
        fit_scenes(&mut saved.bank, &saved.design, &saved.library, None);
        let data = serde_json::to_vec(&saved).map_err(|_| "Invalid preset")?;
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
        let p: Self =
            serde_json::from_reader(std::io::BufReader::new(file)).map_err(|_| "Invalid preset")?;
        if !p.valid() {
            return Err("Invalid preset");
        }
        Ok(p)
    }
}

// Factory art direction lives with the sound builder. A user preset with
// the same title never inherits a factory choice. Explicit choices always win.
fn fit_scenes(bank: &mut Bank, design: &Design, library: &Library, factory: Option<&str>) {
    use crate::biosphere::{self, Biosphere::*};
    for (slot, entry) in bank.slots.iter_mut().enumerate() {
        let Some(scene) = entry else { continue };
        if scene.biosphere.is_some() {
            continue;
        }
        let family = match factory {
            Some("Frost canopy" | "Glacier mist")
                if matches!(scene.name.as_str(), "Thaw" | "Melt") =>
            {
                Lagoon
            }
            Some(
                "Frost canopy" | "Glacier mist" | "Frozen grain" | "Ice tunnel" | "Glacial Morph"
                | "Frozen Cloud Drift" | "PPG Ice Cathedral" | "Ice Fracture",
            ) => Glacier,
            Some(
                "Sand harp" | "Desert Duduk Pipe" | "Arrakis Sub Horn" | "Dust and Sunlight"
                | "Sandstone Friction" | "Terracotta Udu Pot" | "Kiln Clay Marimba",
            ) => Dune,
            Some(
                "Tidal air"
                | "Tidal Waveguide"
                | "Abyssal Tide"
                | "Solaris Ocean"
                | "Pacific Mist Keys"
                | "Wet Slate Raindrop"
                | "Hydro Droplet"
                | "Limestone Cave Drip",
            ) => Lagoon,
            Some(
                "Willow keys" | "Pine needles" | "Harmonic Ecosystem" | "Damp Loam Pad"
                | "Glass Forest" | "Bamboo breath" | "Insect Swarm",
            ) => Canopy,
            Some(
                "Bit crush storm"
                | "Sub tectonic"
                | "Tectonic Braaam"
                | "Bedrock Seismic Sub"
                | "Plasma Arc"
                | "Density Reactor"
                | "Basalt Lithophone",
            ) => Caldera,
            Some(
                "Nebula Filaments" | "Radio Aurora" | "Neon thread" | "Radio stars" | "Violet bend"
                | "Granular halo" | "Solar veil" | "Orbiting Moons",
            ) => Aurora,
            _ => biosphere::automatic(biosphere::for_scene(scene, slot, design, library)),
        };
        scene.biosphere = Some(family);
    }
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name.chars().count() <= 36
        && !name
            .chars()
            .any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
}

pub fn directory() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(|h| PathBuf::from(h).join("Music/Tableau/Presets"))
}
/// Fast deterministic spectral brightness estimate in `0.0..=1.0` derived from
/// a program's active oscillators, filters, modulation, resonator, and effects.
pub fn estimate_brightness(p: &Program) -> f32 {
    use crate::assets::{Kind, NoiseColor};

    let k = &p.live.knobs;
    let mut osc_levels = [0.0f32; 4];
    let mut osc_bright = [0.0f32; 4];

    for j in 0..3 {
        if p.library.bypass[j] {
            continue;
        }
        let lvl = k[POSITIONS[j] + 4].clamp(0., 1.);
        if lvl <= 0.005 {
            continue;
        }
        osc_levels[j] = lvl;
        let kind = p.library.engines[j];
        let base = match kind {
            Kind::Basic => {
                let wx = k[WAVE_X[j]].clamp(0., 1.);
                let wy = k[WAVE_Y[j]].clamp(0., 1.);
                // Top: Sine (0.14) .. Triangle (0.38); Bottom: Saw (0.86) .. Pulse (0.82)
                let top = 0.14 * (1. - wx) + 0.38 * wx;
                let bot = 0.86 * (1. - wx) + 0.82 * wx;
                top * (1. - wy) + bot * wy
            }
            Kind::Table => {
                let pos = k[POSITIONS[j]].clamp(0., 1.);
                let spec = k[stack(j) + 3].clamp(0., 1.);
                (0.32 + 0.42 * pos + 0.22 * spec).clamp(0., 1.)
            }
            Kind::Dsf => {
                let bright = k[stack(j) + 3].clamp(0., 1.);
                let tilt = k[stack(j) + 4].clamp(0., 1.);
                (0.18 + 0.62 * bright + 0.20 * tilt).clamp(0., 1.)
            }
            Kind::Additive => {
                let a = additive(j);
                let partials = k[a].clamp(0., 1.);
                let stretch = k[a + 1].clamp(0., 1.);
                let rolloff = k[a + 3].clamp(0., 1.);
                (0.20 + 0.45 * partials + 0.15 * stretch + 0.25 * (1. - rolloff)).clamp(0., 1.)
            }
            Kind::Noise => {
                let color = match p.library.noise_color[j] {
                    NoiseColor::Brown => 0.20,
                    NoiseColor::Pink => 0.48,
                    NoiseColor::White => 0.86,
                    NoiseColor::Crackle => 0.78,
                };
                let tilt = k[stack(j) + 3].clamp(0., 1.);
                (color * 0.65 + tilt * 0.35).clamp(0., 1.)
            }
            Kind::Sample | Kind::LiveCloud => {
                let cloud = k[grain(j)].clamp(0., 1.);
                let grain_pitch = k[grain(j) + 10].clamp(0., 1.);
                (0.42 + 0.18 * cloud + 0.22 * (grain_pitch - 0.5)).clamp(0., 1.)
            }
            Kind::Resynthesis => {
                let tilt = k[scan(j)].clamp(0., 1.);
                let harmonics = k[scan(j) + 4].clamp(0., 1.);
                (0.32 + 0.40 * tilt + 0.24 * harmonics).clamp(0., 1.)
            }
            Kind::LiveIn => 0.50,
        };
        let pitch_shift = (k[POSITIONS[j] + 1].clamp(0., 1.) - 0.5) * 0.42;
        let drive_boost = k[DRIVES[j]].clamp(0., 1.) * 0.20;
        let sync_boost = k[SYNC_DEPTH + j].clamp(0., 1.) * 0.18;
        let upper_boost = k[UPPER[j][0]].clamp(0., 1.) * 0.18;
        let sub_darken = k[LOWER[j][0]].clamp(0., 1.) * 0.16;
        osc_bright[j] = (base + pitch_shift + drive_boost + sync_boost + upper_boost - sub_darken)
            .clamp(0., 1.);
    }

    if !p.design.bypass.noise && k[AUX] > 0.005 {
        osc_levels[3] = k[AUX].clamp(0., 1.) * 0.65;
        osc_bright[3] = 0.76;
    }

    let total_osc_w: f32 = osc_levels.iter().sum();
    let mut source_score = if total_osc_w > 1e-4 {
        osc_levels
            .iter()
            .zip(&osc_bright)
            .map(|(w, b)| w * b)
            .sum::<f32>()
            / total_osc_w
    } else {
        0.45
    };

    // Osc modulation matrix (FM, Phase, Ring) injects upper sidebands.
    if !p.design.bypass.osc_mod {
        let mix = k[MATRIX_MIX].clamp(0., 1.);
        if mix > 0.01 {
            let energy: f32 = (NETWORK..MATRIX_MIX)
                .map(|i| k[i].clamp(0., 1.))
                .sum::<f32>();
            source_score = (source_score + (energy * mix * 0.08).min(0.28)).clamp(0., 1.);
        }
    }

    // Filter transmission across the three shared filters.
    let mut filt_num = 0.0f32;
    let mut filt_den = 0.0f32;
    for j in 0..FILTERS {
        let send_base = FILTER_SENDS[j];
        let mut send_w = 0.0f32;
        for src in 0..4 {
            send_w += k[send_base + src].clamp(0., 1.) * osc_levels[src];
        }
        if send_w <= 0.005 {
            continue;
        }
        let cutoff = k[FILTER_KEYS[j]].clamp(0., 1.);
        let res = k[FILTER_KEYS[j] + 1].clamp(0., 1.);
        let mode = k[FILTER_KEYS[j] + 2].clamp(0., 1.); // 0=LP, 0.5=BP, 1=HP
        let wet = k[FILTER_MIX[j]].clamp(0., 1.);
        let fdrive = k[FILTER_TONES[j] + 2].clamp(0., 1.);
        let mode_tilt = mode * 0.34;
        let filtered_pass = (cutoff * 0.84 + mode_tilt + res * 0.12 + fdrive * 0.14).clamp(0., 1.);
        // Dry bypass preserves source harmonics cleanly.
        let effective = filtered_pass * wet + (0.65 + 0.35 * source_score) * (1. - wet);
        filt_num += effective * send_w;
        filt_den += send_w;
    }
    let filter_score = if filt_den > 1e-4 {
        (filt_num / filt_den).clamp(0., 1.)
    } else {
        0.5
    };

    // Resonator & FX brightness tilt.
    let mut fx_score = 0.50f32;
    if !p.design.bypass.resonance && k[BODY] > 0.02 {
        let body_mix = k[BODY].clamp(0., 1.);
        let mat_bright = match crate::studio::pick(k[BODY + 1], 7) {
            0 => 0.36, // Wood
            1 => 0.88, // Glass
            2 => 0.84, // Metal
            3 => 0.56, // String
            4 => 0.32, // Membrane
            5 => 0.72, // Ceramic
            _ => 0.60,
        };
        let damp = k[BODY + 4].clamp(0., 1.);
        let freq_damp = k[BODY_FREQ_DAMP].clamp(0., 1.);
        let res_b = (mat_bright * (1. - 0.35 * damp) * (1. - 0.25 * freq_damp)).clamp(0., 1.);
        fx_score = fx_score * (1. - body_mix * 0.55) + res_b * (body_mix * 0.55);
    }
    for eq in [BUS_EQ_PRE, BUS_EQ_POST] {
        if k[eq + crate::effects::POWER] > 0.05 && k[eq + 5] > 0.05 {
            let eq_w = (k[eq + crate::effects::POWER] * k[eq + 5]).clamp(0., 1.);
            let bass = k[eq].clamp(0., 1.) - 0.5;
            let treble = k[eq + 4].clamp(0., 1.) - 0.5;
            fx_score = (fx_score + (treble - bass * 0.65) * eq_w * 0.45).clamp(0., 1.);
        }
    }
    let shaper = effect(crate::effects::SHAPER);
    if k[shaper] > 0.05 && k[shaper + 5] > 0.05 {
        fx_score = (fx_score + k[shaper] * k[shaper + 5] * 0.16).clamp(0., 1.);
    }

    (filter_score * 0.48 + source_score * 0.36 + fx_score * 0.16).clamp(0., 1.)
}

/// Cached spectral brightness (`0.0..=1.0`) for each shipped preset, computed once on first use.
pub fn shipped_brightness(index: usize) -> f32 {
    static CACHE: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    let table = CACHE.get_or_init(|| {
        (0..SHIPPED.len())
            .map(|i| estimate_brightness(&Program::build_shipped(i)))
            .collect()
    });
    table.get(index).copied().unwrap_or(0.5)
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

pub enum Edit {
    Sound(Box<Program>),
    JumpSpeed(f32),
    Voicing(Option<Mode>),
}

impl Edit {
    pub fn sound(controls: &Controls) -> Self {
        Self::Sound(Box::new(Program::capture(controls)))
    }
}

#[derive(Default)]
pub struct History {
    pub undo: Vec<Edit>,
    pub redo: Vec<Edit>,
    pub staged: Option<Edit>,
}
impl History {
    pub fn record(&mut self, before: Edit) {
        if self.undo.len() == 32 {
            self.undo.remove(0);
        }
        self.undo.push(before);
        self.redo.clear();
    }
    pub fn commit(&mut self) {
        if let Some(before) = self.staged.take() {
            self.record(before);
        }
    }
    pub fn step(&mut self, redo: bool, controls: &Controls) -> Option<Edit> {
        let (src, dest) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let edit = src.pop()?;
        dest.push(match &edit {
            Edit::Sound(_) => Edit::sound(controls),
            Edit::JumpSpeed(_) => Edit::JumpSpeed(controls.fade.unmodulated_normalized_value()),
            Edit::Voicing(_) => Edit::Voicing(*controls.mode_override.read()),
        });
        Some(edit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factory_presets_round_trip_with_wheel_control() {
        for (index, preset) in SHIPPED.iter().enumerate() {
            let original = Program::shipped(index);
            let bytes = serde_json::to_vec(&original).unwrap();
            let p: Program = serde_json::from_slice(&bytes)
                .unwrap_or_else(|error| panic!("{}: {error}", preset.name));
            assert!(p.valid(), "{}", preset.name);
            assert_eq!(p.live, original.live, "{}", preset.name);
            assert_eq!(p.routes, original.routes, "{}", preset.name);

            let scene = (0..SLOTS.len()).any(|slot| {
                p.bank.scene(slot).is_some() && p.routes[connection(MOD_WHEEL, slot)].active()
            });
            let modulation = p.live.depth.iter().enumerate().any(|(source, row)| {
                DESTINATIONS.iter().any(|&dest| {
                    let via = p.design.modifiers.get(source, dest);
                    row[dest] != 0.
                        && via & crate::modulation::MUTE == 0
                        && (source == MOD_WHEEL || via as usize == MOD_WHEEL + 1)
                })
            });
            assert!(scene || modulation, "{} has no mod wheel route", preset.name);
        }
    }

    #[test]
    fn factory_tracking_follows_the_oscillator_role() {
        let mut fixed = 0;
        let mut errors = vec![];
        for (index, preset) in SHIPPED.iter().enumerate() {
            let p = Program::shipped(index);
            let sounds = || std::iter::once(p.live.as_ref())
                .chain(p.bank.slots.iter().flatten().map(|slot| &slot.sound));
            for (osc, pos) in POSITIONS.into_iter().enumerate() {
                let active = |key: usize| sounds().any(|s| s.knobs[key] != 0.
                    || s.depth.iter().any(|row| row[key] != 0.));
                let audible = active(pos + 4) && FILTER_SENDS.iter().any(|send| active(send + osc));
                let modulates = (0..3).any(|target| {
                    target != osc && ([NETWORK, MATRIX_FM, MATRIX_RING].iter()
                        .any(|base| active(base + 3 * target + osc))
                        || (active(SYNC_DEPTH + target) && sounds().any(|s|
                            crate::studio::modulator(target, s.knobs[175 + target]) == osc)))
                });
                let mod_only = modulates && !audible;
                fixed += usize::from(mod_only);
                let expected = if mod_only { 0. } else { 1. };
                if sounds().any(|s| s.knobs[OSC_TRACK[osc]] != expected) {
                    errors.push((preset.name, OSC_NAMES[osc], expected));
                }
            }
        }
        assert!(fixed > 0);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn factory_startup_matches_initial_sound() {
        let initial = Program::shipped(0);
        let controls = Controls::default();
        assert_eq!(controls.working(), *initial.live);
        assert_eq!(*controls.bank.read().scene(0).unwrap(), *initial.live);
        assert_eq!(controls.setup.read().zone, initial.setup.zone);
        assert!(*controls.design.read() == *initial.design);
    }

    #[test]
    #[ignore = "level check for the twelve oscillator warmth presets"]
    fn warmth_preset_levels() {
        let mut engine = crate::engine::Engine::new(48000.);
        // Strongest 50 ms per note, averaged in power, measured before the routing change.
        let reference = [-27.30, -26.34, -26.13, -26.90, -23.85, -23.26,
                         -26.44, -26.65, -28.80, -26.88, -28.44, -28.75];
        for (index, target) in [50, 58, 59, 60, 61, 62, 73, 74, 75, 76, 77, PAD_START + 7]
            .into_iter().zip(reference)
        {
            let p = Program::shipped(index);
            let mut peak = 0f32;
            let mut power = 0.;
            for note in [48, 60, 72] {
                engine.reset();
                engine.set_performance(p.setup.performance());
                engine.settings.design = *p.design;
                engine.settings.macros = p.macros;
                engine.configure(&p.bank, *p.live, p.cue, 0., p.morph, std::array::from_fn(|i| p.routes[i]));
                engine.select_structure(&p.library);
                engine.note_on(1, note, 0.85, None);
                let mut window = 0.;
                let mut best = 0f32;
                let frames = if index >= PAD_START { 480000 } else { 96000 };
                engine.render(&p.library, 0..frames, |i, pair| {
                    for v in pair {
                        assert!(v.is_finite());
                        peak = peak.max(v.abs());
                        window += v * v;
                    }
                    if i % 2400 == 2399 {
                        best = best.max(window);
                        window = 0.;
                    }
                });
                power += best;
            }
            let dbfs = 10. * (power / 14400.).log10();
            println!("LEVEL {index} {dbfs:.2} {peak:.4} {}", p.setup.name);
            assert!((dbfs - target).abs() < 0.5, "{} {dbfs} vs {target}", p.setup.name);
            assert!(peak > 0.001 && peak < 0.99);
        }
    }

    #[test]
    #[ignore = "multi-note dynamics of the original bank. Long attacks use deep_pad_audio."]
    fn factory_dynamics() {
        audit_dynamics(0..PAD_START);
    }

    #[test]
    #[ignore = "multi-note dynamics of solo, ensemble, percussion and plucks"]
    fn instrument_dynamics() {
        audit_dynamics(SOLO_START..OB_START);
    }

    #[test]
    #[ignore = "multi-note dynamics of Oberheim Classics"]
    fn oberheim_dynamics() {
        audit_dynamics(OB_START..OB_START + oberheim::PRESETS.len());
    }

    #[test]
    #[ignore = "multi-note dynamics of Model D, JUNO-60, DX7, Prophet-5, Jupiter-8 and CS-80"]
    fn classics_dynamics() {
        audit_dynamics(OB_START + oberheim::PRESETS.len()..PERCUSSION_START);
    }

    #[test]
    #[ignore = "multi-note dynamics and expression of the additional percussion"]
    fn percussion_dynamics() {
        audit_dynamics(PERCUSSION_START..PLUCK_START);
    }

    #[test]
    #[ignore = "measure plucks across registers, pressure and slide"]
    fn pluck_dynamics() {
        audit_dynamics((0..COUNT).filter(|&i| SHIPPED[i].tags.contains(&"Pluck")));
    }

    #[test]
    #[ignore = "compare one second of stereo audio for every percussion articulation"]
    fn percussion_scenes_render() {
        audit_scenes(PERCUSSION_START..PLUCK_START);
    }

    #[test]
    #[ignore = "compare one second of stereo audio for every pluck articulation"]
    fn pluck_scenes_render() {
        audit_scenes((0..COUNT).filter(|&i| SHIPPED[i].tags.contains(&"Pluck")));
    }

    #[test]
    #[ignore = "measure brass across registers, pressure and slide"]
    fn brass_dynamics() {
        audit_dynamics(BRASS_START..EXPANSION_START);
    }

    #[test]
    #[ignore = "compare one second of stereo audio for every brass articulation"]
    fn brass_scenes_render() {
        audit_scenes(BRASS_START..EXPANSION_START);
    }

    #[test]
    #[ignore = "measure non-Deep expansion presets across registers, pressure and slide"]
    fn expansion_dynamics() {
        audit_dynamics((EXPANSION_START..COUNT).filter(|&i| !SHIPPED[i].tags.contains(&"Deep")));
    }

    fn audit_scenes(indices: impl IntoIterator<Item = usize>) {
        let mut engine = crate::engine::Engine::new(48000.);
        let mut failures = Vec::new();
        for i in indices {
            let p = Program::shipped(i);
            let name = &p.setup.name;
            let mut previous: Vec<Vec<f32>> = Vec::new();
            for (slot, scene) in SHIPPED[i].scenes.into_iter().enumerate() {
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
                let mut audio = Vec::with_capacity(96000);
                let mut peak = 0f32;
                let input = |frame: usize, _: usize| {
                    // Modal Drum Resonator uses Aux as its exciter.
                    let aux = if p.design.input.body_excite == crate::input::BodyExciteSource::Aux {
                        0.15 * (frame as f32 * 0.057).sin()
                    } else {
                        0.
                    };
                    ([0.; 2], [aux; 2])
                };
                engine.render_with_inputs(&p.library, 0..48000, input, |_, pair| {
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
                let db = 10. * (best / 4800.).log10();
                // Compare unit-energy renders to catch changes to inactive
                // parameters as well as copies that differ only in level.
                let norm = audio.iter().map(|x| x * x).sum::<f32>().sqrt();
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
                println!("SCENE {i} {slot} {db:.2} {peak:.4} {nearest:.6} {name} / {scene}");
                if peak >= 0.95 || !(-40. ..-20.).contains(&db) || nearest <= 0.01 {
                    failures.push(format!(
                        "{name} / {scene} peak {peak:.3}, {db:.2} dBFS, nearest {nearest:.4}"
                    ));
                }
                previous.push(audio);
            }
            // Play the fifth articulation while moving into the fourth.
            for wheel in [0.5, 1.] {
                engine.cc(0, 1, wheel);
                engine.note_on(1, 60, 0.9, None);
                engine.render(&p.library, 0..2400, |_, pair| {
                    assert!(pair.into_iter().all(|x| x.abs() < 0.95), "{name}");
                });
                let actual = engine.frame().weights[3];
                if (actual - wheel).abs() > 0.001 {
                    failures.push(format!("{name} scene 4 weight {actual} at wheel {wheel}"));
                }
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }

    fn audit_dynamics(range: impl IntoIterator<Item = usize>) {
        let mut engine = crate::engine::Engine::new(48000.);
        let mut failures = Vec::new();
        for index in range {
            let preset = SHIPPED[index];
            let patch = Program::shipped(index);
            let name = preset.name;

            let mut reference = Vec::new();
            for (pressure, slide) in [(0., 0.), (0.85, 0.), (0., 0.85), (0.85, 0.85)] {
                let mut energy = 0.;
                let mut peak = 0f32;
                let mut audio = Vec::new();
                for note in [48, 60, 72] {
                    engine.reset();
                    engine.set_performance(patch.setup.performance());
                    engine.settings.design = *patch.design;
                    engine.settings.macros = patch.macros;
                    engine.configure(
                        &patch.bank,
                        *patch.live,
                        patch.cue,
                        0.,
                        patch.morph,
                        std::array::from_fn(|i| patch.routes[i]),
                    );
                    engine.select_structure(&patch.library);
                    let input = |i: usize, _: usize| {
                        let x = if (104..PAD_START).contains(&index) {
                            0.15 * (i as f32 * 0.057).sin()
                        } else {
                            0.
                        };
                        ([x; 2], [x; 2])
                    };
                    // Fill the live grain history before moving its read position.
                    if index == 106 {
                        engine.render_with_inputs(&patch.library, 0..48000, input, |_, _| {});
                    }
                    engine.note_on(1, note, 0.85, None);
                    engine.pressure(1, pressure);
                    engine.cc(1, 74, slide);
                    let mut best = 0f32;
                    let mut window = 0.;
                    engine.render_with_inputs(&patch.library, 0..19200, input, |i, pair| {
                        for x in pair {
                            assert!(x.is_finite(), "{name}");
                            peak = peak.max(x.abs());
                            window += x * x;
                            audio.push(x);
                        }
                        if i % 2400 == 2399 {
                            best = best.max(window);
                            window = 0.;
                        }
                    });
                    energy += best;
                }
                let rms = 10. * (energy / (3. * 2400. * 2.)).log10();
                println!("AUDIT {index} {pressure} {slide} {rms:.2} {peak:.4} {name}");
                assert!(peak < 0.95, "{name} peaked at {peak}");
                if pressure == 0. && slide == 0. {
                    if !(-37.0..=-24.0).contains(&rms) {
                        failures.push(format!("{name} at {rms} dBFS"));
                    }
                    reference = audio;
                } else {
                    let difference: f32 = audio
                        .iter()
                        .zip(&reference)
                        .map(|(x, y)| (x - y).powi(2))
                        .sum();
                    let power: f32 = reference.iter().map(|x| x * x).sum();
                    if difference <= 0.001 * power || rms <= -43. {
                        failures.push(format!("{name} pressure {pressure}, slide {slide}"));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }

    #[test]
    #[ignore = "read-only validation of a folder of current Tableau presets"]
    fn audition_preset_folder() {
        let folder = PathBuf::from(std::env::var_os("TABLEAU_PRESET_DIR").unwrap());
        let files = list(&folder).unwrap();
        assert!(!files.is_empty());
        let mut engine = crate::engine::Engine::new(48000.);
        for path in files {
            let preset = Program::load(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(preset.setup.name, path.file_stem().unwrap().to_str().unwrap());
            let bytes = serde_json::to_vec(&preset).unwrap();
            let restored: Program = serde_json::from_slice(&bytes).unwrap();
            assert!(restored.valid());
            assert_eq!(restored.live, preset.live);
            engine.reset();
            engine.set_performance(preset.setup.performance());
            engine.settings.design = *preset.design;
            engine.settings.macros = preset.macros;
            engine.configure(
                &preset.bank, *preset.live, preset.cue, 0., preset.morph,
                std::array::from_fn(|i| preset.routes[i]),
            );
            engine.select_structure(&preset.library);
            engine.note_on(1, 60, 0.85, None);
            let mut peak = 0f32;
            engine.render(&preset.library, 0..96000, |_, pair| {
                for x in pair {
                    assert!(x.is_finite(), "{}", path.display());
                    peak = peak.max(x.abs());
                }
            });
            println!("{}: {peak:.4}", preset.setup.name);
            assert!(peak > 1e-5 && peak < 1., "{}", path.display());
        }
    }

    #[test]
    fn bank_and_eq_factory_sounds_are_distinct_valid_and_audible() {
        let mut engine = crate::engine::Engine::new(48000.);
        let mut voices = Vec::new();
        for (index, preset) in SHIPPED.iter().enumerate() {
            let name = preset.name;
            let patch = Program::shipped(index);
            assert!(patch.valid(), "{name}");
            if patch.design.prob_excite.enabled
                && patch.design.prob_excite.target == crate::prob_excite::Target::Resonator
            {
                assert!(
                    patch.live.knobs[BODY] > 0.,
                    "{name}: prob_excite targets Resonator but BODY == 0"
                );
            }
            if patch.design.body_topology != crate::studio::BodyTopology::Single {
                assert!(
                    patch.live.knobs[BODY] > 0.,
                    "{name}: coupled body topology set but BODY == 0"
                );
            }

            if matches!(index, 7..=42 | 48..=52 | 54 | 73..=77) {
                assert!(
                    patch.live.depth[Program::TIMBRE_ENV]
                        .iter()
                        .any(|&d| d != 0.),
                    "{name}"
                );
            }
            assert_eq!(patch.setup.zone, crate::performance::Zone::Lower, "{name}");
            assert_eq!(db(patch.live.knobs[OUT]), -6., "{name}");
            assert_eq!(*patch.bank.scene(0).unwrap(), *patch.live, "{name}");
            for (i, slot) in patch.bank.slots.iter().enumerate() {
                let scene = slot.as_ref().unwrap();
                let label = &scene.name;
                if index >= PAD_START {
                    assert!(
                        patch.bank.slots[..i].iter().flatten().all(|other| other.sound != scene.sound),
                        "{name} repeats scene {label}"
                    );
                }
                assert_eq!(label, preset.scenes[i], "{name}");
                assert!(
                    !label.is_empty() && !preset.scenes[..i].contains(&label.as_str()),
                    "{name}"
                );
            }
            assert!(!preset.tags.is_empty(), "{name} missing tags");
            for tag in preset.tags {
                assert!(TAGS.contains(tag), "{name} invalid tag {tag}");
            }
            assert!(!SHIPPED[..index].iter().any(|p| p.name.eq_ignore_ascii_case(name)), "{name}");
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
            assert!(peak <= 1.05, "{name} clipped: peak={peak}");
        }
    }

    #[test]
    fn program_valid_rejects_out_of_range_prob_excite() {
        let mut p = Program::shipped(0);
        assert!(p.valid());
        p.design.prob_excite.rate_hz = 0.0;
        assert!(!p.valid());
        p.design.prob_excite.rate_hz = f32::NAN;
        assert!(!p.valid());
        p.design.prob_excite = Default::default();
        p.design.prob_excite.probability = 1.5;
        assert!(!p.valid());
    }
}
