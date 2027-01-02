//! Cinema & Score bank (30 presets): iconic film, sci-fi, noir, and trailer archetypes.
use super::helpers::*;
use crate::{
    assets::{NoiseColor, Source::*},
    effects::{ChorusMode, CHORUS, COMP, DELAY, FLANGER, REVERB, STEREOIZER},
    patch::*,
    performance::{GlideMode, Mode},
    program::{Program, ShippedPreset},
    studio::{
        CORE_BANK, CORE_CASCADE_24, CORE_COMB_MINUS, CORE_COMB_PLUS, CORE_DIODE, CORE_FORMANT,
        CORE_HARMONIC, CORE_IR3109, CORE_OTA, CORE_PIPE, CORE_SEM, CORE_SVF_12, CORE_TRANSISTOR,
    },
};

const fn cine(
    name: &'static str,
    tags: &'static [&'static str],
    scenes: [&'static str; SLOTS.len()],
) -> ShippedPreset {
    ShippedPreset {
        bank: "Cinema & Score",
        name,
        tags,
        scenes,
    }
}

#[rustfmt::skip]
pub(super) const PRESETS: [ShippedPreset; 30] = [
    cine("Rainy Neon Brass",     &["Brass", "Lead", "Expressive"], ["Rain", "Veil", "Blare", "Cathedral", "Call"]),
    cine("Offworld Swell Pad",   &["Pad", "Brass"],                ["Offworld", "Dusk", "Horizon", "Chorus", "Ebb"]),
    cine("Hawkins Pulse Bass",   &["Bass", "Seq"],                 ["Pulse", "Warm", "Drive", "Syncopate", "Stab"]),
    cine("Tectonic Braaam",      &["Brass", "Bass", "FX"],         ["Braaam", "Sub", "Overload", "Abyss", "Hit"]),
    cine("Cathedral Docking",    &["Keys", "Pad"],                 ["Docking", "Soft", "Full Organ", "Spin", "Chord"]),
    cine("Desert Duduk Pipe",    &["Lead", "Expressive"],          ["Duduk", "Breath", "Wail", "Dune", "Pipe"]),
    cine("Arrakis Sub Horn",     &["Brass", "Bass"],               ["Arrakis", "Deep", "Roar", "Sand", "Blast"]),
    cine("Grid Ostinato Bass",   &["Bass", "Seq"],                 ["Grid", "Round", "Edge", "Echo", "Tight"]),
    cine("Neon Highway Bass",    &["Bass"],                        ["Highway", "Dry", "Chorus", "Drive", "Pluck"]),
    cine("Pacific Mist Keys",    &["Keys", "Pad"],                 ["Mist", "Close", "Dream", "Drift", "Bell"]),
    cine("Alien Monolith",       &["Pad", "Texture", "FX"],        ["Monolith", "Hum", "Vowel", "Shift", "Pulse"]),
    cine("Border Sub Dread",     &["Bass", "Texture"],             ["Dread", "Low", "Throb", "Growl", "Drop"]),
    cine("Shimmer Refraction",   &["FX", "Bell", "Texture"],       ["Refract", "Pure", "Metal", "Prism", "Ping"]),
    cine("Warm Felt Letter",     &["Keys"],                        ["Letter", "Intimate", "Bright", "Music Box", "Room"]),
    cine("Solaris Ocean",        &["Pad", "Deep", "Texture"],      ["Ocean", "Still", "Glass", "Orbit", "Depth"]),
    cine("Five Tone Beacon",     &["Brass", "Bell"],               ["Beacon", "Soft", "Call", "Echo", "Chime"]),
    cine("Cybernetic Anvil",     &["Percussion", "FX"],            ["Anvil", "Dull", "Steel", "Factory", "Clang"]),
    cine("Classical Ladder Lead",&["Lead"],                        ["Classical", "Flute", "Harpsi", "Glide", "Stacc"]),
    cine("Turing Glass Pulse",   &["Pluck", "Seq"],                ["Turing", "Soft", "Crystal", "Echo", "Tick"]),
    cine("Neo Tokyo Bamboo",     &["Percussion", "Hybrid"],        ["Bamboo", "Wood", "Taiko", "Chime", "Snap"]),
    cine("Geiger Tension String",&["Texture", "FX"],               ["Geiger", "Calm", "Crackle", "Surge", "Snap"]),
    cine("Nostromo Airlock",     &["FX", "Texture"],               ["Airlock", "Hull", "Steam", "Vent", "Lock"]),
    cine("Zero G Choir",         &["Pad", "Cosmic", "Deep"],       ["Zero G", "Hum", "Cluster", "Orbit", "Void"]),
    cine("Noir Rain Sax",        &["Lead", "Expressive"],          ["Noir", "Whisper", "Growl", "Vibrato", "Breath"]),
    cine("Cyberpunk Sub Arp",    &["Seq", "Bass"],                 ["Cyber", "Dark", "Step", "Glitch", "Cut"]),
    cine("Trailer Sub Drop",     &["Bass", "FX"],                  ["Drop", "Sub", "Boom", "Rumble", "Impact"]),
    cine("Frozen Horizon Pad",   &["Pad", "Texture"],              ["Frozen", "Mist", "Crystal", "Halo", "Still"]),
    cine("Clockwork Tension",    &["Seq", "Percussion"],           ["Clock", "Soft", "Accent", "Race", "Tick"]),
    cine("Spectral Violin",      &["Lead", "Texture", "Expressive"],["Violin", "Harmonic", "Rosin", "Tremolo", "Pizz"]),
    cine("Starlight Finale",     &["Pad", "Brass"],                ["Finale", "Warm", "Triumph", "Choir", "Swell"]),
];

#[rustfmt::skip]
pub(super) const GAIN: [f32; PRESETS.len()] = [
    1.01, 2.71, 1.31, 2.13, 1.09, 0.496, 0.955, 1.19, 1.76, 1.06,
    2.63, 2.38, 3.33, 0.734, 1.15, 1.17, 0.923, 1.42, 1.45, 1.22,
    0.628, 2.02, 0.788, 1.12, 2.67, 0.644, 1.89, 0.699, 0.455, 1.81,
];

pub(super) fn build(p: &mut Program, i: usize) {

    match i {
        0 => {
            // Blade Runner weeping CS-80 brass lead
            p.setup.mode = Mode::Legato;
            p.setup.glide_mode = GlideMode::Rate;
            set_osc(p, 0, Saw, 0., 0.42, 0.48, 0.5);
            set_osc(p, 1, Pulse, 0.06, 0.58, 0.34, 0.34);
            set_osc(p, 2, Sine, -12., 0.5, 0.16, 0.5);
            p.live.knobs[SERIES] = 1.;
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            set_core(&mut p.live.knobs, 1, CORE_OTA);
            p.live.knobs[MODE] = 1.;
            p.live.knobs[CUTOFF] = 0.22;
            p.live.knobs[RES] = 0.24;
            p.live.knobs[CUT2] = 0.34;
            p.live.knobs[RES2] = 0.28;
            p.live.knobs[GLIDE] = 0.26;
            set_all_adsr(&mut p.live.knobs, [130., 1100., 0.84, 720.], [210., 1300., 0.78, 860.], [90., 900., 0.76, 620.], [10., 120., 0., 60.]);
            set_curve_env(p, ENV5, &[(0., 0., 0.), (0.16, 1., -0.45), (0.65, 0.34, -0.3), (0.85, 0.25, 0.), (1., 0., 0.)], 1.4, 0, 0, 3, 1, false);
            p.live.depth[ENV5][CUT2] = 0.34;
            p.live.depth[GLIDE_VELOCITY][CUT2] = 0.28;
            p.live.depth[PRESSURE][CUT2] = 0.26;
            p.live.depth[PRESSURE][POS_A + 4] = 0.12;
            p.live.depth[SLIDE][POS_B] = 0.32;
            p.live.knobs[RATE_1] = hz(5.1);
            p.live.depth[0][POS_A + 1] = 0.19 / 48.;
            p.live.depth[0][POS_B + 1] = 0.19 / 48.;
            set_via(p, 0, POS_A + 1, MOD_WHEEL);
            set_via(p, 0, POS_B + 1, MOD_WHEEL);
            p.live.depth[MOD_WHEEL][CUT2] = 0.18;
            set_fx(&mut p.live.knobs, REVERB, [0.92, 0.90, 0.44, 0.96, 0.22, 0.48]);
            set_fx(&mut p.live.knobs, DELAY, [0.62, 0.38, 0.82, 0.35, 0.56, 0.18]);
        }
        1 => {
            // Vangelis slow brass swell pad
            set_osc(p, 0, Saw, -12., 0.36, 0.44, 0.5);
            set_osc(p, 1, Saw, 0.07, 0.64, 0.40, 0.5);
            set_osc(p, 2, Pulse, 12.04, 0.5, 0.18, 0.32);
            set_voices(&mut p.live.knobs, 0, 4, 11., 0.82);
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            p.live.knobs[CUTOFF] = 0.30;
            p.live.knobs[RES] = 0.24;
            set_all_adsr(&mut p.live.knobs, [420., 1800., 0.88, 1650.], [580., 2100., 0.82, 1850.], [820., 2200., 0.68, 2100.], [20., 180., 0., 80.]);
            set_curve_env(p, ENV5, &[(0., 0., 0.), (0.35, 1., -0.35), (0.8, 0.42, 0.), (1., 0., 0.)], 3.2, 0, 0, 2, 1, false);
            p.live.depth[ENV5][CUTOFF] = 0.32;
            p.live.depth[CHORD_SPAN][CUTOFF] = 0.18;
            p.live.depth[CHORD_SPAN][effect(REVERB) + 5] = 0.20;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][POS_C] = 0.36;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            p.design.chorus_mode = ChorusMode::AnalogII;
            set_fx(&mut p.live.knobs, CHORUS, [0.48, 0.54, 0.75, 0.95, 0., 0.42]);
            set_fx(&mut p.live.knobs, REVERB, [0.90, 0.88, 0.48, 0.95, 0.18, 0.44]);
        }
        2 => {
            // Hawkins Pulse Bass (16th-note synced analog arp pulse)
            set_osc(p, 0, Saw, -12., 0.48, 0.50, 0.5);
            set_osc(p, 1, Pulse, -12.05, 0.52, 0.36, 0.32);
            p.live.knobs[LOWER[0][0]] = 0.45;
            p.live.knobs[LOWER[0][1]] = 1.0;
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.24;
            p.live.knobs[RES] = 0.44;
            set_all_adsr(&mut p.live.knobs, [2., 420., 0.82, 120.], [2., 420., 0.78, 120.], [2., 180., 0., 60.], [2., 80., 0., 40.]);
            set_custom_lfo(
                p,
                0,
                &[(0., 1., -0.85), (0.23, -1., 0.), (0.25, 0.7, -0.85), (0.48, -1., 0.), (0.5, 0.95, -0.85), (0.73, -1., 0.), (0.75, 0.6, -0.85), (0.98, -1., 0.), (1., 1., 0.)],
                4.0,
                5, // 1/2 bar = 4 x 1/8 or 1/16 pulses
                0,
                0,
                false,
            );
            p.live.depth[0][CUTOFF] = 0.28;
            p.live.depth[0][POS_A + 4] = 0.24;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][RES] = 0.26;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            p.design.chorus_mode = ChorusMode::AnalogI;
            set_fx(&mut p.live.knobs, CHORUS, [0.5, 0.5, 0.75, 0.86, 0., 0.26]);
            set_fx(&mut p.live.knobs, DELAY, [0.43, 0.36, 0.78, 0.38, 0.62, 0.22]);
        }
        3 => {
            // Tectonic Braaam (Inception massive brass-sub horn)
            set_osc(p, 0, Saw, -24., 0.44, 0.52, 0.5);
            set_osc(p, 1, Saw, -12.06, 0.56, 0.44, 0.5);
            set_osc(p, 2, Dsf, 0.04, 0.5, 0.30, 0.62);
            set_voices(&mut p.live.knobs, 0, 6, 16., 0.86);
            set_voices(&mut p.live.knobs, 1, 4, 14., 0.80);
            set_core(&mut p.live.knobs, 0, CORE_TRANSISTOR);
            p.live.knobs[CUTOFF] = 0.34;
            p.live.knobs[RES] = 0.28;
            p.live.knobs[MIX] = 0.52;
            p.live.knobs[TONE + 2] = 0.42;
            p.live.knobs[TONE + 3] = 0.9; // Overload
            set_all_adsr(&mut p.live.knobs, [85., 1800., 0.88, 1250.], [110., 1900., 0.84, 1300.], [140., 1400., 0.72, 950.], [20., 300., 0., 120.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.08, 1., -0.5), (0.65, 0.35, 0.), (1., 0., 0.)], 1.8, 0, 0, 2, 1, false);
            p.live.depth[ENV6][CUTOFF] = 0.32;
            p.live.depth[ENV6][POS_A + 1] = -0.025; // ominous sub drop
            set_fx(&mut p.live.knobs, COMP, [0.28, 0.72, 0.14, 0.48, 0.32, 0.9]);
            p.live.depth[GAIN_REDUCTION][MIX] = 0.26;
            p.live.depth[GAIN_REDUCTION][CUTOFF] = 0.16;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][POS_C] = 0.34;
            p.live.depth[MOD_WHEEL][MIX] = 0.34;
            set_fx(&mut p.live.knobs, REVERB, [0.92, 0.86, 0.54, 0.95, 0.18, 0.40]);
        }
        4 => {
            // Cathedral Docking (Interstellar pipe organ)
            p.library.tables[0] = Some(drawbar_b3());
            set_osc(p, 0, Table, -12., 0.46, 0.48, 0.62);
            set_osc(p, 1, Additive, 0., 0.54, 0.42, 0.5);
            p.live.knobs[additive(1)..additive(1) + 7].copy_from_slice(&[0.85, 0.50, 0.08, 0.34, 0.1, 0., 0.]);
            set_osc(p, 2, Saw, 12.02, 0.5, 0.20, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.56;
            p.live.knobs[RES] = 0.14;
            set_all_adsr(&mut p.live.knobs, [52., 1200., 0.94, 860.], [75., 1400., 0.92, 960.], [110., 1200., 0.85, 780.], [10., 120., 0., 80.]);
            p.live.depth[CHORD_SIZE][CUTOFF] = 0.26;
            p.live.depth[CHORD_SIZE][POS_C + 4] = 0.24;
            p.live.depth[CHORD_SPAN][effect(REVERB) + 5] = 0.22;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][POS_A] = 0.38;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, REVERB, [0.94, 0.92, 0.46, 0.96, 0.20, 0.46]);
        }
        5 => {
            // Desert Duduk Pipe (Dune expressive reed-pipe)
            p.setup.mode = Mode::Legato;
            p.setup.glide_mode = GlideMode::Rate;
            p.library.tables[0] = Some(fairlight_breath());
            set_osc(p, 0, Table, 0., 0.5, 0.48, 0.34);
            set_osc(p, 1, Dsf, 0.02, 0.5, 0.24, 0.26);
            set_osc(p, 2, Noise, 0., 0.5, 0.14, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            p.live.knobs[GLIDE] = 0.24;
            set_core_pad(&mut p.live.knobs, 0, [CORE_PIPE, CORE_FORMANT, CORE_SVF_12, CORE_SEM], 0.28, 0.12);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.58;
            p.live.knobs[MODE] = 0.38;
            p.live.knobs[BODY] = 0.24;
            p.live.knobs[225] = 0. / 6.; // Wood bore
            p.live.knobs[227] = 0.52; // Bow
            set_all_adsr(&mut p.live.knobs, [95., 900., 0.86, 420.], [130., 1000., 0.80, 460.], [45., 600., 0.42, 220.], [10., 120., 0., 60.]);
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.24;
            p.live.depth[GLIDE_VELOCITY][227] = 0.28;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[PRESSURE][227] = 0.32;
            p.live.depth[SLIDE][core_axes(0)[0]] = 0.55;
            p.live.knobs[RATE_1] = hz(5.0);
            p.live.depth[0][POS_A + 1] = 0.18 / 48.;
            set_via(p, 0, POS_A + 1, MOD_WHEEL);
            p.live.depth[MOD_WHEEL][MODE] = 0.22;
            set_fx(&mut p.live.knobs, DELAY, [0.58, 0.42, 0.82, 0.35, 0.58, 0.24]);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.86, 0.48, 0.94, 0.18, 0.40]);
        }
        6 => {
            // Arrakis Sub Horn
            set_osc(p, 0, Dsf, -24., 0.46, 0.54, 0.44);
            set_osc(p, 1, Saw, -12.05, 0.54, 0.38, 0.5);
            set_osc(p, 2, Noise, -12., 0.5, 0.14, 0.5);
            p.library.noise_color[2] = NoiseColor::Brown;
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.38;
            p.live.knobs[MIX] = 0.44;
            p.live.knobs[TONE + 2] = 0.36;
            p.live.knobs[TONE + 3] = 0.9;
            set_all_adsr(&mut p.live.knobs, [160., 2200., 0.88, 1400.], [210., 2400., 0.82, 1600.], [120., 1800., 0.65, 1100.], [15., 180., 0., 80.]);
            p.live.depth[PRESSURE][POS_A] = 0.38;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][MIX] = 0.34;
            p.live.depth[MOD_WHEEL][POS_A] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.90, 0.88, 0.56, 0.94, 0.20, 0.38]);
        }
        7 => {
            // Grid Ostinato Bass (Tron Legacy)
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Saw, -12., 0.48, 0.52, 0.5);
            set_osc(p, 1, Pulse, -12.03, 0.52, 0.34, 0.26);
            set_osc(p, 2, Sine, -24., 0.5, 0.24, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_CASCADE_24);
            p.live.knobs[CUTOFF] = 0.26;
            p.live.knobs[RES] = 0.34;
            p.live.knobs[DRIVE_A] = 0.26;
            set_all_adsr(&mut p.live.knobs, [2., 340., 0.32, 85.], [2., 320., 0.28, 85.], [2., 380., 0.48, 95.], [2., 60., 0., 30.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.02, 1., -0.8), (0.35, 0.08, 0.), (1., 0., 0.)], 0.28, 0, 2, 2, 1, false);
            p.live.depth[ENV6][CUTOFF] = 0.44;
            p.live.depth[VELOCITY][CUTOFF] = 0.16;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][POS_B] = 0.34;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, DELAY, [0.39, 0.32, 0.78, 0.40, 0.66, 0.20]);
        }
        8 => {
            // Neon Highway Bass (Drive/Synthwave)
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, -12., 0.46, 0.52, 0.5);
            set_osc(p, 1, Pulse, -12.07, 0.54, 0.36, 0.36);
            p.live.knobs[LOWER[0][0]] = 0.42;
            p.live.knobs[LOWER[0][1]] = 1.0;
            set_core(&mut p.live.knobs, 0, CORE_IR3109);
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.26;
            p.live.knobs[GLIDE] = 0.12;
            set_all_adsr(&mut p.live.knobs, [3., 480., 0.58, 120.], [3., 460., 0.54, 120.], [3., 120., 0., 50.], [3., 80., 0., 40.]);
            set_curve_env(p, ENV5, &[(0., 0., 0.), (0.03, 1., -0.7), (0.45, 0.16, 0.), (1., 0., 0.)], 0.42, 0, 0, 2, 1, false);
            p.live.depth[ENV5][CUTOFF] = 0.36;
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.24;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][RES] = 0.24;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            p.design.chorus_mode = ChorusMode::AnalogII;
            set_fx(&mut p.live.knobs, CHORUS, [0.5, 0.54, 0.75, 0.90, 0., 0.38]);
            set_fx(&mut p.live.knobs, REVERB, [0.56, 0.52, 0.55, 0.86, 0.12, 0.18]);
        }
        9 => {
            // Pacific Mist Keys (Twin Peaks)
            p.library.tables[0] = Some(epiano_tine());
            set_osc(p, 0, Table, 0., 0.45, 0.52, 0.18);
            set_osc(p, 1, Triangle, -12.02, 0.55, 0.28, 0.5);
            set_osc(p, 2, Sine, 12.03, 0.5, 0.14, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.38;
            p.live.knobs[RES] = 0.18;
            p.live.knobs[RANDOM + 1] = hz(0.55);
            p.live.depth[8][POS_A + 1] = 0.12 / 48.;
            p.live.depth[8][POS_B + 1] = -0.09 / 48.;
            set_all_adsr(&mut p.live.knobs, [12., 2800., 0.24, 1100.], [45., 2600., 0.42, 1250.], [6., 1800., 0.12, 920.], [4., 100., 0., 60.]);
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][POS_A] = 0.34;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.22;
            set_fx(&mut p.live.knobs, CHORUS, [0.18, 0.36, 0.48, 0.88, 0.10, 0.36]);
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.86, 0.58, 0.94, 0.18, 0.44]);
        }
        10 => {
            // Alien Monolith (Arrival vocal resonant horn)
            p.library.tables[0] = Some(ppg_vocal());
            set_osc(p, 0, Table, -12., 0.44, 0.48, 0.24);
            set_osc(p, 1, Dsf, -12.05, 0.56, 0.36, 0.42);
            set_osc(p, 2, Noise, -12., 0.5, 0.12, 0.5);
            p.library.noise_color[2] = NoiseColor::Brown;
            set_core_pad(&mut p.live.knobs, 0, [CORE_FORMANT, CORE_BANK, CORE_HARMONIC, CORE_PIPE], 0.32, 0.28);
            p.live.knobs[CUTOFF] = 0.42;
            p.live.knobs[RES] = 0.64;
            p.live.knobs[MODE] = 0.28;
            set_all_adsr(&mut p.live.knobs, [340., 2200., 0.88, 1800.], [480., 2400., 0.84, 2100.], [260., 1800., 0.62, 1400.], [20., 200., 0., 100.]);
            set_curve_env(p, ENV7, &[(0., 0., 0.), (0.28, 0.9, -0.4), (0.65, 0.18, 0.5), (0.88, 0.72, -0.3), (1., 0., 0.)], 7.5, 0, 1, 3, 1, false);
            set_curve_env(p, ENV8, &[(0., 0., 0.), (0.4, 1., -0.5), (0.8, 0.22, 0.), (1., 0., 0.)], 11.2, 0, 1, 2, 1, false);
            p.live.depth[ENV7][core_axes(0)[0]] = 0.56;
            p.live.depth[ENV8][core_axes(0)[1]] = 0.58;
            p.live.depth[ENV7][MODE] = 0.42;
            p.live.depth[PRESSURE][RES] = 0.22;
            p.live.depth[SLIDE][POS_A] = 0.46;
            p.live.depth[MOD_WHEEL][MODE] = 0.38;
            set_fx(&mut p.live.knobs, REVERB, [0.92, 0.90, 0.46, 0.96, 0.20, 0.46]);
        }
        11 => {
            // Border Sub Dread (Sicario pulsing sub)
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, -24., 0.5, 0.54, 0.5);
            set_osc(p, 1, Triangle, -12.04, 0.5, 0.32, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.22;
            p.live.knobs[RES] = 0.42;
            p.live.knobs[MIX] = 0.36;
            set_all_adsr(&mut p.live.knobs, [24., 1200., 0.86, 480.], [35., 1400., 0.82, 540.], [10., 200., 0., 80.], [10., 120., 0., 60.]);
            set_custom_lfo(p, 2, &[(0., -1., 0.4), (0.18, 1., -0.7), (0.65, -0.8, 0.), (1., -1., 0.)], 1.65, 4, 0, 0, false);
            p.live.depth[LFO3][CUTOFF] = 0.22;
            p.live.depth[LFO3][POS_A + 4] = 0.18;
            set_fx(&mut p.live.knobs, COMP, [0.30, 0.68, 0.16, 0.42, 0.64, 0.88]);
            p.live.depth[GAIN_REDUCTION][MIX] = 0.28;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][RES] = 0.26;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, REVERB, [0.80, 0.78, 0.62, 0.90, 0.14, 0.30]);
        }
        12 => {
            // Shimmer Refraction (Annihilation metallic horn/bell)
            p.library.tables[0] = Some(metallic_cluster());
            set_osc(p, 0, Table, 0., 0.44, 0.46, 0.32);
            set_osc(p, 1, Sine, 11.42, 0.56, 0.28, 0.5);
            p.live.knobs[MATRIX_RING + 1] = 0.52;
            set_core(&mut p.live.knobs, 0, CORE_HARMONIC);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.66;
            set_all_adsr(&mut p.live.knobs, [48., 2400., 0.68, 1650.], [85., 2600., 0.62, 1850.], [10., 400., 0., 200.], [10., 140., 0., 80.]);
            p.live.depth[PITCH_WHEEL][MATRIX_RING + 1] = 0.42;
            p.live.depth[PITCH_WHEEL][POS_B + 1] = 0.28;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][POS_A] = 0.48;
            p.live.depth[MOD_WHEEL][MATRIX_RING + 1] = 0.36;
            set_fx(&mut p.live.knobs, DELAY, [0.56, 0.52, 0.88, 0.42, 0.68, 0.30]);
            set_fx(&mut p.live.knobs, REVERB, [0.90, 0.88, 0.40, 0.96, 0.18, 0.44]);
        }
        13 => {
            // Warm Felt Letter (Her)
            p.library.tables[0] = Some(epiano_tine());
            set_osc(p, 0, Table, 0., 0.48, 0.54, 0.12);
            set_osc(p, 1, Triangle, 0.02, 0.52, 0.24, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.36;
            p.live.knobs[RES] = 0.12;
            p.live.knobs[BODY] = 0.16;
            p.live.knobs[225] = 0. / 6.;
            p.live.knobs[226] = 0.38;
            set_all_adsr(&mut p.live.knobs, [9., 2400., 0.08, 620.], [14., 2100., 0.06, 540.], [4., 180., 0., 80.], [4., 90., 0., 40.]);
            p.live.depth[VELOCITY][CUTOFF] = 0.22;
            p.live.depth[PRESSURE][CUTOFF] = 0.18;
            p.live.depth[SLIDE][POS_A] = 0.32;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.22;
            set_fx(&mut p.live.knobs, REVERB, [0.54, 0.56, 0.62, 0.86, 0.10, 0.26]);
        }
        14 => {
            // Solaris Ocean (Deep Pad 54s glass-metallic swell)
            p.library.tables[0] = Some(tectonic_prism());
            set_osc(p, 0, Table, -12., 0.42, 0.46, 0.20);
            set_osc(p, 1, Resynthesis, 0., 0.58, 0.34, 0.5);
            p.library.clips[1] = Some(strike_clip());
            p.live.knobs[scan(1) + 2] = 0.53;
            p.live.knobs[scan(1) + 3] = 0.65;
            set_osc(p, 2, Sine, 19.02, 0.5, 0.16, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.26;
            set_all_adsr(&mut p.live.knobs, [950., 2800., 0.86, 3200.], [1400., 3100., 0.82, 3600.], [1900., 3400., 0.74, 4100.], [40., 400., 0., 200.]);
            set_formula(p, 0, period_rate(20.), false, "t", None);
            set_formula(p, 1, period_rate(14.6), false, "0.5-0.5*cos(t-m3)", None);
            p.live.depth[12][POS_A] = 0.62;
            p.live.depth[12][CUTOFF] = 0.22;
            p.live.depth[PRESSURE][CUTOFF] = 0.20;
            p.live.depth[SLIDE][POS_A] = 0.38;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, CHORUS, [0.14, 0.34, 0.52, 0.88, 0.12, 0.32]);
            set_fx(&mut p.live.knobs, REVERB, [0.94, 0.92, 0.48, 0.96, 0.22, 0.46]);
        }
        15 => {
            // Five Tone Beacon (Close Encounters)
            set_osc(p, 0, Dsf, 0., 0.45, 0.48, 0.38);
            set_osc(p, 1, Saw, 0.05, 0.55, 0.32, 0.5);
            set_osc(p, 2, Sine, 12.01, 0.5, 0.18, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_SEM);
            p.live.knobs[CUTOFF] = 0.44;
            p.live.knobs[RES] = 0.24;
            set_all_adsr(&mut p.live.knobs, [32., 1200., 0.78, 520.], [42., 1300., 0.72, 560.], [12., 950., 0.35, 620.], [6., 100., 0., 50.]);
            p.live.depth[PRESSURE][POS_A] = 0.32;
            p.live.depth[SLIDE][CUTOFF] = 0.28;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.24;
            set_fx(&mut p.live.knobs, DELAY, [0.58, 0.42, 0.84, 0.34, 0.58, 0.26]);
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.48, 0.92, 0.16, 0.36]);
        }
        16 => {
            // Cybernetic Anvil (Terminator industrial metallic hit)
            p.library.tables[0] = Some(metallic_cluster());
            set_osc(p, 0, Table, -12., 0.46, 0.48, 0.58);
            set_osc(p, 1, Pulse, 7.38, 0.54, 0.34, 0.22);
            set_osc(p, 2, Noise, 0., 0.5, 0.26, 0.5);
            p.live.knobs[MATRIX_RING + 1] = 0.68;
            p.live.knobs[BODY] = 0.42;
            p.live.knobs[225] = 2. / 6.; // Metal
            p.live.knobs[226] = 0.88;
            p.live.knobs[228] = 0.64;
            p.live.knobs[229] = 0.26;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.62;
            p.live.knobs[RES] = 0.34;
            p.live.knobs[DRIVE_A] = 0.38;
            set_all_adsr(&mut p.live.knobs, [2., 980., 0., 460.], [2., 640., 0., 340.], [2., 120., 0., 60.], [2., 80., 0., 40.]);
            p.live.depth[VELOCITY][DRIVE_A] = 0.32;
            p.live.depth[PRESSURE][232] = 0.34;
            p.live.depth[SLIDE][MATRIX_RING + 1] = 0.32;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.78, 0.44, 0.92, 0.16, 0.34]);
        }
        17 => {
            // Classical Ladder Lead (Clockwork Orange)
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, 0., 0.5, 0.48, 0.5);
            set_osc(p, 1, Pulse, 0.04, 0.5, 0.34, 0.18);
            set_core(&mut p.live.knobs, 0, CORE_TRANSISTOR);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.36;
            p.live.knobs[GLIDE] = 0.14;
            set_all_adsr(&mut p.live.knobs, [6., 680., 0.76, 180.], [6., 640., 0.72, 180.], [4., 120., 0., 50.], [4., 90., 0., 40.]);
            p.live.depth[GLIDE_VELOCITY][CUTOFF] = 0.28;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][POS_B] = 0.34;
            p.live.knobs[RATE_1] = hz(5.5);
            p.live.depth[0][POS_A + 1] = 0.16 / 48.;
            set_via(p, 0, POS_A + 1, MOD_WHEEL);
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.16;
            set_fx(&mut p.live.knobs, REVERB, [0.56, 0.52, 0.52, 0.86, 0.12, 0.20]);
        }
        18 => {
            // Turing Glass Pulse (Ex Machina minimal pluck)
            set_osc(p, 0, Additive, 0., 0.46, 0.50, 0.5);
            p.live.knobs[additive(0)..additive(0) + 7].copy_from_slice(&[0.52, 0.52, 0.15, 0.38, 0.1, 0.32, 0.08]);
            set_osc(p, 1, Sine, 12.02, 0.54, 0.24, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            p.live.knobs[CUTOFF] = 0.58;
            p.live.knobs[RES] = 0.48;
            set_all_adsr(&mut p.live.knobs, [2., 620., 0., 280.], [2., 480., 0., 220.], [2., 90., 0., 40.], [2., 60., 0., 30.]);
            p.live.depth[VELOCITY][CUTOFF] = 0.18;
            p.live.depth[PRESSURE][RES] = 0.24;
            p.live.depth[SLIDE][additive(0) + 6] = 0.28;
            set_fx(&mut p.live.knobs, DELAY, [0.46, 0.48, 0.88, 0.40, 0.72, 0.28]);
            set_fx(&mut p.live.knobs, REVERB, [0.72, 0.68, 0.46, 0.92, 0.14, 0.26]);
        }
        19 => {
            // Neo Tokyo Bamboo (Akira bamboo-taiko-chime)
            set_osc(p, 0, Sine, -12., 0.48, 0.50, 0.5);
            set_osc(p, 1, Dsf, 12.08, 0.52, 0.28, 0.42);
            set_osc(p, 2, Noise, 0., 0.5, 0.22, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            p.live.knobs[BODY] = 0.38;
            p.live.knobs[225] = 0.15; // Wood -> Glass morph
            p.live.knobs[226] = 0.82;
            p.live.knobs[228] = 0.52;
            p.live.knobs[229] = 0.32;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.46;
            set_all_adsr(&mut p.live.knobs, [2., 620., 0., 240.], [2., 420., 0., 180.], [2., 65., 0., 35.], [2., 50., 0., 30.]);
            p.live.depth[AMP_SOURCES[2]][POS_A + 1] = 0.24;
            p.live.depth[PRESSURE][225] = 0.42;
            p.live.depth[SLIDE][235] = 0.52;
            p.live.depth[MOD_WHEEL][225] = 0.48;
            set_fx(&mut p.live.knobs, REVERB, [0.78, 0.72, 0.46, 0.92, 0.15, 0.32]);
        }
        20 => {
            // Geiger Tension String (Oppenheimer)
            set_osc(p, 0, Saw, 0., 0.42, 0.42, 0.5);
            set_osc(p, 1, Saw, 0.08, 0.58, 0.38, 0.5);
            set_osc(p, 2, Noise, 0., 0.5, 0.28, 0.5);
            p.library.noise_color[2] = NoiseColor::Crackle;
            p.live.knobs[BODY] = 0.28;
            p.live.knobs[225] = 3. / 6.; // String
            p.live.knobs[227] = 0.62;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.46;
            p.live.knobs[RES] = 0.36;
            set_all_adsr(&mut p.live.knobs, [180., 1800., 0.86, 980.], [240., 2000., 0.84, 1100.], [12., 1200., 0.72, 420.], [10., 180., 0., 80.]);
            set_curve_env(p, ENV7, &[(0., 0., 0.), (0.75, 1., 0.45), (0.95, 1., 0.), (1., 0., 0.)], 8.5, 0, 0, 2, 1, false);
            p.live.depth[ENV7][CUTOFF] = 0.32;
            p.live.depth[ENV7][POS_C + 4] = 0.28;
            p.live.depth[ENV7][227] = 0.26;
            p.live.depth[PRESSURE][POS_C + 4] = 0.26;
            p.live.depth[SLIDE][CUTOFF] = 0.28;
            p.live.depth[MOD_WHEEL][POS_C + 4] = 0.32;
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.82, 0.48, 0.92, 0.16, 0.36]);
        }
        21 => {
            // Nostromo Airlock
            set_osc(p, 0, Noise, -12., 0.46, 0.46, 0.5);
            p.library.noise_color[0] = NoiseColor::Brown;
            set_osc(p, 1, Triangle, -24., 0.54, 0.36, 0.5);
            p.live.knobs[NOISE_PM + 3] = 0.42; // A->Noise PM
            set_core(&mut p.live.knobs, 0, CORE_COMB_MINUS);
            p.live.knobs[CUTOFF] = 0.38;
            p.live.knobs[RES] = 0.76;
            p.live.knobs[TONE + 4] = 0.46;
            p.live.knobs[TONE + 6] = 0.28;
            set_all_adsr(&mut p.live.knobs, [220., 2200., 0.86, 1600.], [280., 2400., 0.84, 1750.], [40., 400., 0., 200.], [40., 300., 0., 160.]);
            p.live.knobs[RANDOM + 1] = hz(0.28);
            p.live.depth[8][CUTOFF] = 0.22;
            p.live.depth[PRESSURE][RES] = 0.22;
            p.live.depth[SLIDE][TONE + 6] = 0.40;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, FLANGER, [0.14, 0.62, 0.42, 0.75, 0.72, 0.36]);
            set_fx(&mut p.live.knobs, REVERB, [0.92, 0.88, 0.44, 0.95, 0.20, 0.44]);
        }
        22 => {
            // Zero G Choir (Cosmic + Deep + Pad)
            p.library.tables[0] = Some(ppg_vocal());
            p.library.tables[1] = Some(tectonic_prism());
            set_osc(p, 0, Table, 0., 0.40, 0.44, 0.32);
            set_osc(p, 1, Table, 0.14, 0.60, 0.38, 0.24);
            set_osc(p, 2, Sine, 12.11, 0.5, 0.20, 0.5);
            p.live.knobs[FILTER_SPREAD[0]] = 0.52;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.48;
            p.live.knobs[MODE] = 0.22;
            set_all_adsr(&mut p.live.knobs, [820., 2800., 0.88, 3200.], [1250., 3100., 0.84, 3600.], [1650., 3400., 0.78, 4000.], [40., 400., 0., 200.]);
            set_formula(p, 0, period_rate(20.), false, "t", None);
            set_formula(p, 1, period_rate(15.2), false, "0.5-0.5*cos(t-m3)", None);
            p.live.depth[12][MODE] = 0.48;
            p.live.depth[12][POS_B] = 0.52;
            p.live.depth[CHORD_SPAN][FILTER_SPREAD[0]] = 0.38;
            p.live.depth[CHORD_SIZE][POS_A] = 0.32;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][MODE] = 0.44;
            p.live.depth[MOD_WHEEL][POS_A] = 0.36;
            set_fx(&mut p.live.knobs, REVERB, [0.94, 0.92, 0.42, 0.96, 0.22, 0.48]);
        }
        23 => {
            // Noir Rain Sax
            p.setup.mode = Mode::Legato;
            p.setup.glide_mode = GlideMode::Rate;
            set_osc(p, 0, Dsf, 0., 0.5, 0.52, 0.36);
            set_osc(p, 1, Pulse, 0.03, 0.5, 0.24, 0.22);
            set_osc(p, 2, Noise, 0., 0.5, 0.08, 0.5);
            p.library.noise_color[2] = NoiseColor::Pink;
            p.live.knobs[GLIDE] = 0.19;
            set_core(&mut p.live.knobs, 0, CORE_FORMANT);
            p.live.knobs[CUTOFF] = 0.48;
            p.live.knobs[RES] = 0.42;
            p.live.knobs[MODE] = 0.36;
            p.live.knobs[DRIVE_A] = 0.24;
            set_all_adsr(&mut p.live.knobs, [42., 780., 0.84, 290.], [58., 840., 0.78, 320.], [18., 320., 0.24, 140.], [10., 120., 0., 60.]);
            p.live.depth[GLIDE_VELOCITY][POS_A] = 0.34;
            p.live.depth[GLIDE_VELOCITY][POS_C + 4] = 0.16;
            p.live.depth[PRESSURE][POS_A] = 0.32;
            p.live.depth[PRESSURE][DRIVE_A] = 0.26;
            p.live.depth[SLIDE][MODE] = 0.42;
            p.live.knobs[RATE_1] = hz(5.2);
            p.live.depth[0][POS_A + 1] = 0.18 / 48.;
            set_via(p, 0, POS_A + 1, MOD_WHEEL);
            p.live.depth[MOD_WHEEL][POS_A] = 0.18;
            set_fx(&mut p.live.knobs, REVERB, [0.76, 0.72, 0.52, 0.90, 0.14, 0.32]);
        }
        24 => {
            // Cyberpunk Sub Arp
            set_osc(p, 0, Saw, -12., 0.46, 0.50, 0.5);
            set_osc(p, 1, Pulse, 0., 0.54, 0.32, 0.24);
            set_core(&mut p.live.knobs, 0, CORE_DIODE);
            p.live.knobs[CUTOFF] = 0.28;
            p.live.knobs[RES] = 0.56;
            p.live.knobs[DRIVE_A] = 0.32;
            set_all_adsr(&mut p.live.knobs, [2., 480., 0.76, 140.], [2., 440., 0.72, 140.], [2., 100., 0., 50.], [2., 80., 0., 40.]);
            p.design.lfos[0].division = 2; // 1/16
            set_math(&mut p.live.knobs, 0, OP_STEPS, 0, 7, 0.45, 0., 0.22, 0.18);
            p.live.depth[9][CUTOFF] = 0.32;
            p.live.depth[9][POS_B] = 0.34;
            p.live.depth[PRESSURE][RES] = 0.26;
            p.live.depth[SLIDE][DRIVE_A] = 0.34;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, DELAY, [0.38, 0.42, 0.84, 0.38, 0.66, 0.26]);
        }
        25 => {
            // Trailer Sub Drop
            p.setup.mode = Mode::Mono;
            set_osc(p, 0, Sine, -24., 0.5, 0.58, 0.5);
            set_osc(p, 1, Saw, -12., 0.5, 0.34, 0.5);
            set_osc(p, 2, Noise, -12., 0.5, 0.28, 0.5);
            p.library.noise_color[2] = NoiseColor::Brown;
            set_core(&mut p.live.knobs, 0, CORE_TRANSISTOR);
            p.live.knobs[CUTOFF] = 0.32;
            p.live.knobs[RES] = 0.26;
            p.live.knobs[MIX] = 0.46;
            p.live.knobs[TONE + 2] = 0.38;
            p.live.knobs[TONE + 3] = 0.9;
            set_all_adsr(&mut p.live.knobs, [4., 2600., 0.18, 920.], [4., 1800., 0.12, 680.], [6., 2200., 0.16, 820.], [4., 160., 0., 60.]);
            set_curve_env(p, ENV6, &[(0., 0., 0.), (0.02, 1., -0.62), (0.65, 0.08, -0.4), (1., 0., 0.)], 2.2, 0, 2, 2, 1, false);
            p.live.depth[ENV6][POS_A + 1] = 0.50; // 2-octave drop!
            p.live.depth[ENV6][POS_B + 1] = 0.42;
            p.live.depth[ENV6][CUTOFF] = 0.36;
            p.live.depth[PRESSURE][MIX] = 0.32;
            p.live.depth[SLIDE][CUTOFF] = 0.26;
            p.live.depth[MOD_WHEEL][MIX] = 0.34;
            set_fx(&mut p.live.knobs, REVERB, [0.88, 0.82, 0.60, 0.92, 0.16, 0.32]);
        }
        26 => {
            // Frozen Horizon Pad
            p.library.tables[0] = Some(ppg_glass());
            set_osc(p, 0, Table, 0., 0.42, 0.44, 0.32);
            set_osc(p, 1, Sample, 12., 0.58, 0.38, 0.5);
            p.library.clips[1] = Some(strike_clip());
            p.live.knobs[grain(1)] = 1.0;
            p.live.knobs[grain(1) + 2] = 0.46;
            p.live.knobs[grain(1) + 3] = 0.65;
            p.live.knobs[grain(1) + 6] = 0.88;
            p.live.knobs[grain(1) + 9] = 0.94;
            set_core(&mut p.live.knobs, 0, CORE_SVF_12);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.22;
            set_all_adsr(&mut p.live.knobs, [520., 2200., 0.86, 2100.], [740., 2400., 0.82, 2400.], [40., 400., 0., 200.], [40., 200., 0., 100.]);
            p.live.knobs[RATE_1] = hz(0.18);
            p.live.depth[0][grain(1) + 1] = 0.22;
            p.live.depth[0][POS_A] = 0.28;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][grain(1) + 5] = 0.24;
            p.live.depth[MOD_WHEEL][POS_A] = 0.34;
            set_fx(&mut p.live.knobs, STEREOIZER, [0.50, 0.38, 0.54, 0.58, 0.76, 0.42]);
            set_fx(&mut p.live.knobs, REVERB, [0.92, 0.90, 0.42, 0.96, 0.20, 0.44]);
        }
        27 => {
            // Clockwork Tension
            p.library.tables[0] = Some(micro_chirp());
            set_osc(p, 0, Table, 0., 0.46, 0.46, 0.34);
            set_osc(p, 1, Sine, -12., 0.54, 0.36, 0.5);
            set_core(&mut p.live.knobs, 0, CORE_COMB_PLUS);
            p.live.knobs[CUTOFF] = 0.52;
            p.live.knobs[RES] = 0.56;
            set_all_adsr(&mut p.live.knobs, [2., 680., 0.72, 180.], [2., 680., 0.78, 220.], [2., 120., 0., 60.], [2., 80., 0., 40.]);
            set_custom_lfo(
                p,
                0,
                &[(0., 1., -0.92), (0.22, -1., 0.), (0.25, 0.55, -0.92), (0.47, -1., 0.), (0.5, 0.85, -0.92), (0.72, -1., 0.), (0.75, 0.45, -0.92), (0.97, -1., 0.), (1., 1., 0.)],
                4.0,
                4, // 1/4 bar = 16th ticks
                0,
                1,
                false,
            );
            p.live.depth[0][POS_A + 4] = 0.42;
            p.live.depth[0][CUTOFF] = 0.24;
            p.live.depth[PRESSURE][RES] = 0.26;
            p.live.depth[SLIDE][POS_A] = 0.44;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.26;
            set_fx(&mut p.live.knobs, DELAY, [0.43, 0.44, 0.84, 0.40, 0.66, 0.26]);
        }
        28 => {
            // Spectral Violin (modern drama/horror bow)
            p.setup.mode = Mode::Legato;
            set_osc(p, 0, Saw, 0., 0.48, 0.44, 0.5);
            set_osc(p, 1, Dsf, 12.03, 0.52, 0.24, 0.38);
            p.live.knobs[BODY] = 0.20;
            p.live.knobs[225] = 3. / 6.; // String
            p.live.knobs[227] = 0.66;
            p.live.knobs[228] = 0.64;
            p.live.knobs[229] = 0.28;
            p.live.knobs[BODY_FREQ_DAMP] = 0.62;
            p.live.knobs[BODY_FEEDBACK] = 0.20;
            p.live.knobs[BODY_REL_DAMP] = 0.44;
            p.live.knobs[GLIDE] = 0.22;
            set_core(&mut p.live.knobs, 0, CORE_PIPE);
            p.live.knobs[CUTOFF] = 0.54;
            p.live.knobs[RES] = 0.44;
            p.live.knobs[RANDOM + 1] = hz(0.95);
            p.live.depth[8][POS_A + 1] = 0.16 / 48.;
            set_all_adsr(&mut p.live.knobs, [220., 1400., 0.84, 720.], [340., 1600., 0.78, 860.], [20., 220., 0., 80.], [20., 140., 0., 60.]);
            p.live.depth[PRESSURE][227] = 0.28;
            p.live.depth[PRESSURE][CUTOFF] = 0.22;
            p.live.depth[SLIDE][235] = 0.54;
            p.live.depth[MOD_WHEEL][227] = 0.28;
            set_fx(&mut p.live.knobs, REVERB, [0.84, 0.80, 0.48, 0.92, 0.16, 0.36]);
        }
        _ => {
            // Starlight Finale (grand orchestral synth pad)
            set_osc(p, 0, Saw, 0., 0.36, 0.44, 0.5);
            set_osc(p, 1, Saw, -12.05, 0.64, 0.38, 0.5);
            set_osc(p, 2, Additive, 12.04, 0.5, 0.26, 0.5);
            p.live.knobs[additive(2)..additive(2) + 7].copy_from_slice(&[0.68, 0.50, 0.12, 0.36, 0.1, 0., 0.]);
            set_voices(&mut p.live.knobs, 0, 6, 13., 0.84);
            set_core(&mut p.live.knobs, 0, CORE_OTA);
            p.live.knobs[CUTOFF] = 0.36;
            p.live.knobs[RES] = 0.18;
            set_all_adsr(&mut p.live.knobs, [340., 1800., 0.88, 1550.], [440., 2000., 0.86, 1700.], [620., 2200., 0.76, 1950.], [20., 180., 0., 80.]);
            p.live.depth[CHORD_SIZE][CUTOFF] = 0.24;
            p.live.depth[CHORD_SPAN][POS_C + 4] = 0.24;
            p.live.depth[PRESSURE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][CUTOFF] = 0.24;
            p.live.depth[SLIDE][additive(2) + 3] = -0.32;
            p.live.depth[MOD_WHEEL][CUTOFF] = 0.28;
            set_fx(&mut p.live.knobs, CHORUS, [0.20, 0.38, 0.48, 0.90, 0.10, 0.34]);
            set_fx(&mut p.live.knobs, STEREOIZER, [0.46, 0.40, 0.50, 0.56, 0.78, 0.38]);
            set_fx(&mut p.live.knobs, REVERB, [0.90, 0.88, 0.46, 0.95, 0.18, 0.42]);
        }
    }

    // Standard macros for Cinema bank (unless already driven by Formula/Math).
    if p.live.knobs[MATH] == 0. {
        p.live.depth[9][CUTOFF] = 0.24;
    }
    p.live.depth[10][RES] = 0.20;
    if p.design.generators[0].mode == 0 {
        p.live.depth[11][effect(REVERB) + 5] = 0.28;
    }
    if p.design.generators[1].mode == 0 {
        p.live.depth[12][RELEASE] = 0.22;
    }
    p.live.depth[VELOCITY][CUTOFF] = (p.live.depth[VELOCITY][CUTOFF] + 0.10).min(0.4);

    finish_expansion(p, PRESETS[i], GAIN[i], |slot, s| {
        let sk = &mut s.knobs;
        match slot {
            1 => {
                sk[CUTOFF] = (sk[CUTOFF] - 0.10).max(0.08);
                sk[CUT2] = (sk[CUT2] - 0.10).max(0.08);
                sk[MIX] *= 0.4;
            }
            2 => {
                sk[CUTOFF] = (sk[CUTOFF] + 0.14).min(0.95);
                sk[CUT2] = (sk[CUT2] + 0.14).min(0.95);
                sk[RES] = (sk[RES] + 0.14).min(0.94);
                sk[DRIVE_A] = (sk[DRIVE_A] + 0.26).min(0.92);
            }
            3 => {
                sk[effect(REVERB) + 5] = (sk[effect(REVERB) + 5] + 0.16).min(0.65);
                sk[effect(REVERB) + 6] = 1.;
                sk[POS_B + 1] = (sk[POS_B + 1] + 0.08 / 48.).min(1.);
            }
            _ => {
                sk[ATTACK] = ms(4.);
                sk[DECAY] = ms(320.);
                sk[SUSTAIN] = 0.;
                sk[RELEASE] = ms(110.);
            }
        }
    });
}
