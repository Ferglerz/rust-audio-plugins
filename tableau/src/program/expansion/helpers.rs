//! Shared synthesis primitives, cached custom wavetables, and modulator
//! authoring helpers for the expansion preset banks.
use super::super::{Program, ShippedPreset};
use crate::{
    assets::{Clip, Custom, Drawing, Source},
    effects::POWER,
    formula::Formula,
    modulation::{Lfo, Point},
    patch::*,
    spectrum::Transform,
    studio::{self, core_value},
    waves::LEN,
};
use std::{
    f32::consts::{PI, TAU},
    sync::{Arc, OnceLock},
};

pub const ENV5: usize = 17;
pub const ENV6: usize = 18;
pub const ENV7: usize = 19;
pub const ENV8: usize = 20;
pub const LFO3: usize = 15;
pub const LFO4: usize = 16;

// Macro 1/2 MATH op indices (studio::OPS).
pub const OP_MUL: usize = 2;
pub const OP_SLEW: usize = 5;
pub const OP_STEPS: usize = 6;
pub const OP_HOLD: usize = 7;
pub const OP_COMPARE: usize = 8;
pub const OP_LAG: usize = 9;
pub const OP_CURVE: usize = 10;

pub fn ms(value: f32) -> f32 {
    (value.max(2.) / (seconds(0.) * 1000.)).log2() / 12.
}

pub fn hz(freq: f32) -> f32 {
    ((freq.max(0.05) / rate(0.)).log2() / 9.).clamp(0., 1.)
}

pub fn period_rate(period_sec: f32) -> f32 {
    hz(1. / period_sec.max(0.05))
}

pub fn audio_rate_for(freq_hz: f32) -> f32 {
    if freq_hz <= 20. {
        0.01
    } else {
        ((freq_hz / 20.).log2() / 8.).clamp(0.01, 1.)
    }
}

pub fn env_adsr([a_ms, d_ms, sustain, r_ms]: [f32; 4]) -> [f32; 4] {
    [
        ms(a_ms).clamp(0., 1.),
        ms(d_ms).clamp(0., 1.),
        sustain.clamp(0., 1.),
        ms(r_ms).clamp(0., 1.),
    ]
}

pub fn set_all_adsr(k: &mut [f32; N], a: [f32; 4], b: [f32; 4], c: [f32; 4], f: [f32; 4]) {
    for (start, shape) in ADSR.into_iter().zip([a, b, c, f]) {
        k[start..start + 4].copy_from_slice(&env_adsr(shape));
    }
}

pub fn set_voices(k: &mut [f32; N], osc: usize, count: usize, detune_cents: f32, spread: f32) {
    let u = stack(osc);
    k[u] = voice_value(count);
    k[u + 1] = (detune_cents / 50.).clamp(0., 1.);
    k[u + 2] = spread.clamp(0., 1.);
}

pub fn set_osc(
    p: &mut Program,
    osc: usize,
    source: Source,
    semitones: f32,
    pan: f32,
    level: f32,
    pos: f32,
) {
    let k = &mut p.live.knobs;
    p.library.set_source(k, osc, source);
    let base = POSITIONS[osc];
    k[base] = pos.clamp(0., 1.);
    k[base + 1] = pitch_value(semitones);
    k[base + 3] = pan.clamp(0., 1.);
    k[base + 4] = level.clamp(0., 1.);
}

pub fn set_core(k: &mut [f32; N], filter_idx: usize, core_idx: usize) {
    k[FILTER_TONES[filter_idx]] = core_value(core_idx);
    let [x, y] = core_axes(filter_idx);
    k[x] = 0.;
    k[y] = 0.;
}

pub fn set_core_pad(
    k: &mut [f32; N],
    filter_idx: usize,
    corners: [usize; 4],
    x: f32,
    y: f32,
) {
    for (key, core_idx) in core_corners(filter_idx).into_iter().zip(corners) {
        k[key] = core_value(core_idx);
    }
    let [ax, ay] = core_axes(filter_idx);
    k[ax] = x.clamp(0., 1.);
    k[ay] = y.clamp(0., 1.);
}

pub fn set_fx(k: &mut [f32; N], unit: usize, params: [f32; 6]) {
    let base = effect(unit);
    for (j, v) in params.into_iter().enumerate() {
        k[base + j] = v.clamp(0., 1.);
    }
    k[base + POWER] = 1.;
}

pub fn set_via(p: &mut Program, src: usize, dest: usize, via_src: usize) {
    *p.design.modifiers.get_mut(src, dest) = (via_src + 1) as u8;
}

pub fn set_map(p: &mut Program, src: usize, dest: usize, scene: bool, mode: u8) {
    *p.design.map_mut(src, dest, scene) = mode;
}

pub fn set_custom_response(
    p: &mut Program,
    src: usize,
    dest: usize,
    scene: bool,
    curve: [f32; 17],
) {
    if let Some(slot) = p.design.custom(src, dest, scene) {
        for (dst, v) in p.design.responses.0[slot].iter_mut().zip(curve) {
            *dst = (v.clamp(0., 1.) * 255.).round() as u8;
        }
    }
}

pub fn set_timing(
    p: &mut Program,
    src: usize,
    dest: usize,
    rise_idx: u8,
    fall_idx: u8,
    steps_idx: u8,
) {
    p.design.timing.set(crate::timing::Setting {
        key: crate::timing::id(src, dest),
        time: rise_idx,
        fall: fall_idx,
        steps: steps_idx,
    });
}

/// Configure Macro 1 (`slot = 0`) or Macro 2 (`slot = 1`) math processor.
#[allow(clippy::too_many_arguments)]
pub fn set_math(
    k: &mut [f32; N],
    slot: usize,
    op: usize,
    src_x: usize,
    src_y: usize,
    scale: f32,
    slew: f32,
    steps: f32,
    stereo: f32,
) {
    let base = MATH + slot * 7;
    k[base] = op as f32 / (studio::OPS.len() - 1) as f32;
    k[base + 1] = src_x as f32 / (SOURCES.len() - 1) as f32;
    k[base + 2] = src_y as f32 / (SOURCES.len() - 1) as f32;
    k[base + 3] = scale.clamp(0., 1.);
    k[base + 4] = slew.clamp(0., 1.);
    k[base + 5] = steps.clamp(0., 1.);
    k[base + 6] = stereo.clamp(0., 1.);
}

/// Configure Macro 3 (`gen_slot = 0`) or Macro 4 (`gen_slot = 1`) formula generator.
pub fn set_formula(
    p: &mut Program,
    gen_slot: usize,
    speed: f32,
    sync: bool,
    expr: &str,
    drawn: Option<[f32; 17]>,
) {
    p.macros[2 + gen_slot] = speed.clamp(0., 1.);
    let g = &mut p.design.generators[gen_slot];
    g.mode = 5;
    g.sync = sync;
    g.formula = Formula::compile(expr).expect("valid factory formula");
    if let Some(pts) = drawn {
        for (dst, v) in g.points.iter_mut().zip(pts) {
            *dst = (v.clamp(0., 1.) * 255.).round() as u8;
        }
    }
}

/// Configure Macro 3 (`gen_slot = 0`) or Macro 4 (`gen_slot = 1`) drawn curve/step generator.
pub fn set_generator_curve(
    p: &mut Program,
    gen_slot: usize,
    mode: u8,
    speed: f32,
    sync: bool,
    pts: [f32; 17],
) {
    p.macros[2 + gen_slot] = speed.clamp(0., 1.);
    let g = &mut p.design.generators[gen_slot];
    g.mode = mode;
    g.sync = sync;
    for (dst, v) in g.points.iter_mut().zip(pts) {
        *dst = (v.clamp(0., 1.) * 255.).round() as u8;
    }
}

/// Configure Env 5..=8 (`env_source` in `ENV5..=ENV8`).
/// `points` are `(x, level_0_to_1, bend)` with strictly increasing `x` from `0.0` to `1.0`.
/// `mode`: 0 = Sustain (hold at `hold_idx`), 1 = Loop (`loop_from`..`hold_idx`), 2 = Once.
#[allow(clippy::too_many_arguments)]
pub fn set_curve_env(
    p: &mut Program,
    env_source: usize,
    points: &[(f32, f32, f32)],
    duration_sec: f32,
    division: usize,
    mode: usize,
    hold_idx: u8,
    loop_from: u8,
    keytrack: bool,
) {
    let curve_idx = env_source - 15; // ENV5(17) -> 2, ENV6(18) -> 3, ENV7(19) -> 4, ENV8(20) -> 5
    let slot = curve_idx - 2;
    let lfo = &mut p.design.curves.shapes[curve_idx];
    lfo.custom = true;
    lfo.count = points.len().clamp(2, crate::modulation::MAX_POINTS);
    lfo.division = division;
    lfo.mode = mode;
    lfo.keytrack = keytrack;
    lfo.stereo = 0;
    for (pt, &(x, level, bend)) in lfo.points.iter_mut().zip(points.iter()) {
        *pt = Point {
            x: x.clamp(0., 1.),
            y: (2. * level.clamp(0., 1.) - 1.).clamp(-1., 1.),
            bend: bend.clamp(-1., 1.),
        };
    }
    p.design.curves.rates[curve_idx] = period_rate(duration_sec);
    p.design.curves.hold[slot] = hold_idx;
    p.design.curves.loop_from[slot] = loop_from;
}

/// Configure LFO 1..=4 (`lfo_slot` 0=LFO1, 1=LFO2, 2=LFO3, 3=LFO4) with custom bipolar points.
#[allow(clippy::too_many_arguments)]
pub fn set_custom_lfo(
    p: &mut Program,
    lfo_slot: usize,
    points: &[(f32, f32, f32)],
    freq_hz: f32,
    division: usize,
    mode: usize,
    stereo: usize,
    keytrack: bool,
) {
    let lfo: &mut Lfo = p.design.curve_mut(lfo_slot);
    lfo.custom = true;
    lfo.count = points.len().clamp(2, crate::modulation::MAX_POINTS);
    lfo.division = division;
    lfo.mode = mode;
    lfo.stereo = stereo.min(4);
    lfo.keytrack = keytrack;
    for (pt, &(x, y, bend)) in lfo.points.iter_mut().zip(points.iter()) {
        *pt = Point {
            x: x.clamp(0., 1.),
            y: y.clamp(-1., 1.),
            bend: bend.clamp(-1., 1.),
        };
    }
    if lfo_slot < 2 {
        p.live.knobs[RATE_1 + 2 * lfo_slot] = hz(freq_hz);
    } else {
        p.design.curves.rates[lfo_slot - 2] = hz(freq_hz);
    }
}

pub fn set_orbit_path(
    p: &mut Program,
    playback: f32,
    speed: f32,
    jitter: f32,
    note_offset: f32,
    path: &[[f32; 2]],
) {
    p.live.knobs[199] = playback.clamp(0., 1.);
    p.live.knobs[200] = speed.clamp(0., 1.);
    p.live.knobs[201] = note_offset.clamp(0., 1.);
    p.live.knobs[209] = jitter.clamp(0., 1.);
    let pad = &mut p.design.pad;
    let count = path.len().min(crate::studio::ORBIT_POINTS);
    pad.count = count as u8;
    for (dst, &[x, y]) in pad.path.iter_mut().zip(path.iter().take(count)) {
        *dst = [x.clamp(0., 1.), y.clamp(0., 1.)];
    }
    pad.closed = count >= 3;
    pad.rebuild_bends();
}

pub fn clamp_patch(patch: &mut Patch) {
    for v in &mut patch.knobs {
        *v = v.clamp(0., 1.);
    }
    for row in &mut patch.depth {
        for d in row {
            *d = d.clamp(-1., 1.);
        }
    }
    patch.knobs[OUT] = 0.75;
}

/// Enforce the oscillator keyboard-tracking contract across Live and all 5 scenes:
/// mod-only oscillators track 0% (fixed frequency); all other oscillators track 100%.
pub fn enforce_tracking(p: &mut Program) {
    let mut mod_only = [false; 3];
    for (osc, pos) in POSITIONS.into_iter().enumerate() {
        let active = |key: usize| {
            std::iter::once(p.live.as_ref())
                .chain(p.bank.slots.iter().flatten().map(|s| &s.sound))
                .any(|s| s.knobs[key] != 0. || s.depth.iter().any(|r| r[key] != 0.))
        };
        let audible = active(pos + 4) && FILTER_SENDS.iter().any(|send| active(send + osc));
        let modulates = (0..3).any(|target| {
            target != osc
                && ([NETWORK, MATRIX_FM, MATRIX_RING]
                    .iter()
                    .any(|base| active(base + 3 * target + osc))
                    || (active(SYNC_DEPTH + target)
                        && std::iter::once(p.live.as_ref())
                            .chain(p.bank.slots.iter().flatten().map(|s| &s.sound))
                            .any(|s| studio::modulator(target, s.knobs[175 + target]) == osc)))
        });
        mod_only[osc] = modulates && !audible;
    }
    let apply = |patch: &mut Patch| {
        for osc in 0..3 {
            patch.knobs[OSC_TRACK[osc]] = if mod_only[osc] { 0. } else { 1. };
        }
    };
    apply(&mut p.live);
    for slot in p.bank.slots.iter_mut().flatten() {
        apply(&mut slot.sound);
    }
}

fn scale_level(patch: &mut Patch, key: usize, gain: f32) {
    if patch.knobs[key] <= 0. && patch.depth.iter().all(|r| r[key] == 0.) {
        return;
    }
    let eff = if patch.knobs[key] > 0. && patch.knobs[key] * gain > 1. {
        patch.knobs[key].recip()
    } else {
        gain
    };
    patch.knobs[key] = (patch.knobs[key] * eff).clamp(0., 1.);
    for row in &mut patch.depth {
        row[key] = (row[key] * eff).clamp(-1., 1.);
    }
}

/// Calibrate Live and build all 5 named scenes cleanly, enforcing valid ranges,
/// tracking contract, and consistent -6 dB Output.
/// Tasteful curated feature enhancements for expansion presets before scene cloning.
fn apply_curated_features(p: &mut Program, name: &str) {
    use crate::effects::{PAD_HALO, SUSTAINER, SYMPATHY, VINTAGE};
    use crate::prob_excite::{Config as PeConfig, Target as PeTarget};
    use crate::studio::BodyTopology;

    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;

    // A. Vintage warmth / analog drift / tape flutter on electromechanical & vintage digital classics.
    match name {
        "Tape Flutes" | "Tape Celli" | "Tape Brass Choir" => {
            set_fx(k, VINTAGE, [0.32, 0.36, 0.38, 0.34, 0.32, 0.30]);
        }
        "Crackle Tape Strings" => {
            set_fx(k, VINTAGE, [0.36, 0.38, 0.38, 0.42, 0.36, 0.34]);
        }
        "Suitcase Tine 73" | "Tape Felt Upright" => {
            set_fx(k, VINTAGE, [0.24, 0.34, 0.36, 0.20, 0.28, 0.26]);
        }
        "PPG Analog Hybrid" | "PPG Velvet Strings" | "Fairlight Air Choir" => {
            set_fx(k, VINTAGE, [0.22, 0.28, 0.30, 0.14, 0.28, 0.24]);
        }
        "Warm Tape Memory" => {
            set_fx(k, VINTAGE, [0.40, 0.38, 0.38, 0.38, 0.42, 0.34]);
        }
        _ => {}
    }

    // B. Pad Halo stereo phase diffusion & shimmer on deep cosmic / cinema pads.
    match name {
        "Nebula Filaments" | "Polar Aurora" | "Infinite Horizon" => {
            set_fx(k, PAD_HALO, [0.56, 0.66, 0.68, 0.58, 0.86, 0.32]);
        }
        "Offworld Swell Pad" | "Pacific Mist Keys" | "Alien Monolith" => {
            set_fx(k, PAD_HALO, [0.52, 0.62, 0.66, 0.54, 0.84, 0.28]);
        }
        _ => {}
    }

    // C. Sympathy + Coupled Dual Resonators on acoustic/electro-mech/alchemy resonator presets.
    match name {
        "Suitcase Tine 73" | "Dyno Bright Tine" | "Electric Grand 80" | "Tape Felt Upright" => {
            if k[BODY] > 0. {
                p.design.body_topology = BodyTopology::Parallel;
                k[BODY_B_MATERIAL] = if name.contains("Tine") { 2. / 6. } else { 0. };
                k[BODY_B_TUNE] = 0.5;
                k[BODY_COUPLING] = 0.35;
                set_fx(k, SYMPATHY, [0.52, 0.48, 0.38, 0.36, 0.74, 0.22]);
            }
        }
        "Parallel Metal Choir" => {
            p.design.body_topology = BodyTopology::Parallel;
            k[BODY_B_MATERIAL] = 1. / 6.; // Glass overtone partner
            k[BODY_B_TUNE] = 0.5 + 7. / 48.; // +7 st
            k[BODY_COUPLING] = 0.46;
            k[BODY_COUPLING_PRESS] = 0.28;
            set_fx(k, SYMPATHY, [0.60, 0.58, 0.32, 0.44, 0.84, 0.30]);
        }
        "Feedback Guitar" | "Cyber Sitar" => {
            p.design.body_topology = BodyTopology::Serial;
            k[BODY_B_MATERIAL] = 0.; // Wood resonant body
            k[BODY_B_TUNE] = 0.25; // -12 st
            k[BODY_COUPLING] = 0.48;
            k[BODY_COUPLING_PRESS] = 0.28;
            set_fx(k, SYMPATHY, [0.56, 0.54, 0.36, 0.42, 0.78, 0.28]);
        }
        _ => {}
    }

    // D. Sustainer singing harmonic bloom on expressive leads / feedback instruments.
    match name {
        "Feedback Guitar" => set_fx(k, SUSTAINER, [0.62, 0.65, 0.72, 0.30, 0.62, 0.36]),
        "Singing Saw" => set_fx(k, SUSTAINER, [0.52, 0.56, 0.64, 0.32, 0.60, 0.30]),
        "Bowed Formant Pipe" | "Sub Harmonic Whale" => {
            set_fx(k, SUSTAINER, [0.46, 0.50, 0.60, 0.34, 0.58, 0.28]);
        }
        "Rainy Neon Brass" | "Desert Duduk Pipe" => {
            set_fx(k, SUSTAINER, [0.44, 0.48, 0.56, 0.34, 0.58, 0.26]);
        }
        _ => {}
    }

    // E. Orbit movement modulation sources on Orbit-driven pads and Mod Lab showcases.
    match name {
        "Dual-Axis Wheel Pad" => {
            d[ORBIT_SPEED][CUTOFF] = 0.22;
            d[ORBIT_ACCEL][DRIVE_A] = 0.18;
            d[ORBIT_CURVATURE][POS_A] = 0.24;
            d[ORBIT_PROXIMITY][RES] = 0.20;
        }
        "Sixty Second Prism" | "Nebula Filaments" | "Alien Monolith" | "Orbiting Moons"
        | "Pulsar Beacon" => {
            d[ORBIT_PROXIMITY][CUTOFF] = 0.16;
            d[ORBIT_DIR_X][FILTER_SPREAD[0]] = 0.22;
            d[ORBIT_SPEED][POS_A] = 0.14;
        }
        _ => {}
    }

    // F. Probabilistic re-excitation on rain, droplet, crackle, and swarm textures.
    let pe = match name {
        "Plaster Wall Crackle" | "Dry Twigs & Bark" => Some(PeConfig {
            enabled: true,
            target: PeTarget::Resonator,
            rate_hz: 3.8,
            probability: 0.62,
            regularity: 0.14,
            pressure_drive: 0.78,
            velocity_weight: 0.65,
            chord_scale: 0.50,
            slide_quantize: 0.25,
        }),
        "Wet Slate Raindrop" | "Limestone Cave Drip" => Some(PeConfig {
            enabled: true,
            target: PeTarget::Resonator,
            rate_hz: 2.8,
            probability: 0.60,
            regularity: 0.18,
            pressure_drive: 0.75,
            velocity_weight: 0.65,
            chord_scale: 0.55,
            slide_quantize: 0.35,
        }),
        "Pebble Rattler" | "Autumn Leaf Scatter" => Some(PeConfig {
            enabled: true,
            target: PeTarget::All,
            rate_hz: 4.6,
            probability: 0.68,
            regularity: 0.16,
            pressure_drive: 0.80,
            velocity_weight: 0.65,
            chord_scale: 0.55,
            slide_quantize: 0.30,
        }),
        "Hydro Droplet" | "Woodpecker Tap" | "Glitch Micro Bell" | "Resonant Bubble" => {
            Some(PeConfig {
                enabled: true,
                target: if matches!(name, "Glitch Micro Bell" | "Resonant Bubble") {
                    PeTarget::Grains
                } else {
                    PeTarget::Resonator
                },
                rate_hz: 4.4,
                probability: 0.65,
                regularity: 0.24,
                pressure_drive: 0.72,
                velocity_weight: 0.60,
                chord_scale: 0.50,
                slide_quantize: 0.65,
            })
        }
        "Metallic Rain" | "Neural Swarm" => Some(PeConfig {
            enabled: true,
            target: if name == "Metallic Rain" {
                PeTarget::All
            } else {
                PeTarget::Grains
            },
            rate_hz: 4.2,
            probability: 0.66,
            regularity: 0.20,
            pressure_drive: 0.75,
            velocity_weight: 0.65,
            chord_scale: 0.55,
            slide_quantize: 0.60,
        }),
        _ => None,
    };
    if let Some(cfg) = pe {
        p.design.prob_excite = cfg;
    }
}

pub fn finish_expansion(
    p: &mut Program,
    preset: ShippedPreset,
    gain: f32,
    vary: impl Fn(usize, &mut Patch),
) {
    apply_curated_features(p, preset.name);
    clamp_patch(&mut p.live);
    let mut g = gain;
    let max_lvl = [POS_A + 4, POS_B + 4, POS_C + 4, AUX]
        .into_iter()
        .map(|k| p.live.knobs[k])
        .fold(0.0_f32, f32::max);
    if max_lvl * g > 0.98 && p.live.knobs[MIX] < 0.35 {
        // Exact 3x clean linear headroom below clip threshold via pre-filter Mix.
        p.live.knobs[MIX] = 0.5;
        p.live.knobs[MIX + 1] = 0.5;
        p.live.knobs[curve_y(MIX)] = 0.;
        g /= 3.0;
    }
    for pos in POSITIONS {
        scale_level(&mut p.live, pos + 4, g);
    }
    scale_level(&mut p.live, AUX, g);
    clamp_patch(&mut p.live);
    for (slot, name) in preset.scenes.into_iter().enumerate() {
        let mut scene = *p.live;
        if slot != 0 {
            vary(slot, &mut scene);
            clamp_patch(&mut scene);
        }
        p.bank.save(slot, &scene);
        p.bank.slots[slot].as_mut().unwrap().name = name.into();
    }
    enforce_tracking(p);
    // Re-sync slot 0 with live after tracking normalization.
    if let Some(s0) = p.bank.slots[0].as_mut() {
        s0.sound = *p.live;
    }
}

// ---------------- Cached Assets (Clips & Custom Wavetables) ----------------

pub fn strike_clip() -> Arc<Clip> {
    static CLIP: OnceLock<Arc<Clip>> = OnceLock::new();
    CLIP.get_or_init(|| Arc::new(Clip::strike())).clone()
}

fn build_table(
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
        .expect("valid synthesized custom wavetable"),
    )
}

/// PPG Wave 2.2/2.3 glassy digital wavetable: pure sine through odd bells,
/// stepped metallic partials, and crisp digital edge.
pub fn ppg_glass() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_table("PPG Glass", 12, Transform::Stretch, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            let mut y = (1. - 0.35 * u) * t.sin();
            for h in 2..=18 {
                let hf = h as f32;
                let center = 2. + u * 14.;
                let env = (-0.18 * (hf - center).powi(2)).exp();
                let odd = if h % 2 == 1 { 1. } else { 0.45 * u };
                y += env * odd * (hf * t + 0.3 * hf * u).sin() / hf.powf(0.65);
            }
            // Subtle 8-bit PPG staircase grit on upper frames.
            if u > 0.55 {
                let q = 32. - 20. * (u - 0.55);
                y = (y * q).round() / q;
            }
            y
        })
    })
    .clone()
}

/// PPG / Fairlight vocal formant wavetable morphing OO -> OH -> AH -> EH -> EE.
pub fn ppg_vocal() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        let formants: [(f32, f32, f32); 5] = [
            (2.2, 6.0, 17.0),  // oo
            (3.4, 7.2, 18.0),  // oh
            (5.2, 9.5, 19.0),  // ah
            (4.0, 14.0, 21.0), // eh
            (2.1, 17.5, 24.0), // ee
        ];
        build_table("PPG Vocal", 12, Transform::Smear, |f, ph| {
            let pos = (f as f32 / 11.) * 4.;
            let i0 = (pos as usize).min(3);
            let frac = pos - i0 as f32;
            let lerp = |a: f32, b: f32| a + (b - a) * frac;
            let f1 = lerp(formants[i0].0, formants[i0 + 1].0);
            let f2 = lerp(formants[i0].1, formants[i0 + 1].1);
            let f3 = lerp(formants[i0].2, formants[i0 + 1].2);
            let t = TAU * ph;
            let mut y = 0.45 * t.sin();
            for h in 1..=28 {
                let hf = h as f32;
                let g = (-0.5 * ((hf - f1) / 1.4).powi(2)).exp()
                    + 0.72 * (-0.5 * ((hf - f2) / 2.2).powi(2)).exp()
                    + 0.35 * (-0.5 * ((hf - f3) / 3.0).powi(2)).exp();
                y += g * (hf * t).sin() / hf.powf(0.4);
            }
            y
        })
    })
    .clone()
}

/// Authentic Casio CZ Phase Distortion resonant-saw trajectory.
pub fn cz_saw_res() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_table("CZ Saw PD", 12, Transform::Skew, |f, ph| {
            let d = 0.04 + 0.44 * (1. - f as f32 / 11.);
            let warped = if ph < d {
                0.5 * ph / d
            } else {
                0.5 + 0.5 * (ph - d) / (1. - d)
            };
            let base = -(TAU * warped).cos();
            let res_ratio = 1. + 9. * (f as f32 / 11.).powf(1.3);
            let window = 1. - ph;
            let res = (TAU * res_ratio * ph).cos() * window * (f as f32 / 11.) * 0.65;
            0.75 * base + res
        })
    })
    .clone()
}

/// Authentic Casio CZ Phase Distortion double-sine / resonant-pulse trajectory.
pub fn cz_pulse_res() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_table("CZ Pulse PD", 12, Transform::Odd, |f, ph| {
            let u = f as f32 / 11.;
            let knee = 0.49 - 0.43 * u;
            let half = (ph * 2.).fract();
            let sign = if ph < 0.5 { 1. } else { -1. };
            let wp = if half < knee {
                0.5 * half / knee
            } else {
                0.5 + 0.5 * (half - knee) / (1. - knee)
            };
            let pd = sign * (PI * wp).sin();
            let carrier = (TAU * (1. + 7. * u) * ph).sin() * (1. - (2. * ph - 1.).abs());
            (1. - 0.45 * u) * pd + 0.55 * u * carrier
        })
    })
    .clone()
}

/// Hammond B3 tonewheel drawbar morph table (9 harmonic drawbars across 12 stops).
pub fn drawbar_b3() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        // Drawbar harmonic multipliers: 16', 5-1/3', 8', 4', 2-2/3', 2', 1-3/5', 1-1/3', 1'
        // Expressed relative to 16' fundamental: 1, 3, 2, 4, 6, 8, 10, 12, 16
        let mults = [1., 3., 2., 4., 6., 8., 10., 12., 16.];
        let stops: [[f32; 9]; 12] = [
            [8., 0., 8., 0., 0., 0., 0., 0., 0.], // mellow flute
            [8., 8., 8., 0., 0., 0., 0., 0., 0.], // classic jazz 888
            [8., 8., 8., 4., 0., 0., 0., 0., 0.], // warm gospel
            [8., 8., 8., 8., 0., 0., 0., 0., 0.], // soul 8888
            [8., 6., 8., 6., 4., 4., 0., 0., 0.], // funk comp
            [8., 8., 8., 8., 6., 6., 0., 0., 4.], // rock crunch
            [8., 8., 8., 8., 8., 8., 8., 8., 8.], // full gospel
            [0., 0., 8., 8., 0., 8., 0., 0., 8.], // bright pipe
            [8., 0., 0., 0., 0., 0., 0., 8., 8.], // hollow sparkle
            [6., 4., 8., 5., 7., 4., 5., 4., 6.], // theatre
            [8., 8., 6., 0., 0., 6., 0., 0., 8.], // prog lead
            [8., 0., 8., 0., 8., 0., 0., 0., 8.], // percussive chime
        ];
        build_table("Tonewheel B3", 12, Transform::Stretch, |f, ph| {
            let t = TAU * ph;
            mults
                .iter()
                .zip(stops[f])
                .map(|(&m, w)| (w / 8.) * (m * t).sin())
                .sum()
        })
    })
    .clone()
}

/// Vox Continental / Farfisa transistor combo organ harmonic table.
pub fn drawbar_combo() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_table("Combo Organ", 12, Transform::Comb, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            let mut y = 0.;
            for h in 1..=20 {
                let hf = h as f32;
                let reed = if h % 2 == 1 { 1. } else { 0.35 + 0.65 * u };
                let nasal = 1. + 1.4 * (-0.25 * (hf - (4. + 8. * u)).powi(2)).exp();
                y += reed * nasal * (hf * t).sin() / hf.powf(0.85 - 0.3 * u);
            }
            y
        })
    })
    .clone()
}

/// Electromechanical tine-to-reed bark wavetable (Rhodes / Wurli / CP-80).
pub fn epiano_tine() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_table("Tine & Reed", 12, Transform::Stretch, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            let fundamental = t.sin();
            let warm = 0.35 * u * (2. * t).sin() + 0.25 * u * (3. * t).sin();
            let tine = u.powf(1.4)
                * (0.28 * (7. * t).sin() + 0.19 * (11. * t).sin() + 0.12 * (14. * t).sin());
            let bark = (fundamental * (1. + 3.5 * u * u)).tanh();
            (1. - 0.55 * u) * fundamental + 0.55 * u * bark + warm + tine
        })
    })
    .clone()
}

/// Divide-down string machine (Solina / VP-330 / Polymoog) nasal harmonic sweep.
pub fn string_machine() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_table("Divide-Down Strings", 12, Transform::Smear, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            let mut y = 0.;
            for h in 1..=24 {
                let hf = h as f32;
                let pw = ((0.18 + 0.28 * u) * PI * hf).sin();
                let saw = 1. / hf;
                let formant = 0.5 + 1.2 * (-0.12 * (hf - (3. + 7. * u)).powi(2)).exp();
                y += (saw + 0.55 * pw / hf.powf(0.75)) * formant * (hf * t).sin();
            }
            y
        })
    })
    .clone()
}

/// Fairlight-style breathy woodwind / choir chiff table.
pub fn fairlight_breath() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_table("Breath Chiff", 12, Transform::Stretch, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            let mut y = t.sin() + 0.38 * (1. - 0.5 * u) * (3. * t).sin();
            for h in 2..=16 {
                let hf = h as f32;
                let air = (-0.2 * (hf - (5. + 7. * u)).powi(2)).exp() * u;
                y += 0.45 * air * (hf * t + 0.4 * hf).sin() / hf.powf(0.5);
            }
            y
        })
    })
    .clone()
}

/// West Coast multi-stage Buchla wavefolder table.
pub fn buchla_fold() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_table("West Coast Fold", 12, Transform::Odd, |f, ph| {
            let u = f as f32 / 11.;
            let gain = 1. + 6.5 * u;
            let x = (TAU * ph).sin() * gain + 0.18 * u * (TAU * 2. * ph).cos();
            // Smooth Buchla-style sine-folder cascade.
            (PI * 0.5 * x).sin() * (1. - 0.25 * u) + 0.35 * u * (PI * x).sin()
        })
    })
    .clone()
}

/// High-crest-factor impulse / chirp wavetable for micro-domain transients.
pub fn micro_chirp() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        build_table("Micro Chirp", 12, Transform::Shift, |f, ph| {
            let u = f as f32 / 11.;
            let k = 1. + 18. * u;
            let env = (-ph * (2.5 + 10. * u)).exp();
            let chirp = (TAU * (ph + k * ph * ph * 0.5)).sin();
            let click = if ph < 0.04 { (1. - ph / 0.04) * u } else { 0. };
            chirp * env + 0.45 * click
        })
    })
    .clone()
}

/// 16-frame long-form harmonic prism table for tectonic evolving pads.
pub fn tectonic_prism() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        let primes = [1., 2., 3., 5., 7., 11., 13., 17., 19., 23.];
        build_table("Tectonic Prism", 16, Transform::Stretch, |f, ph| {
            let u = f as f32 / 15.;
            let t = TAU * ph;
            let mut y = 0.5 * t.sin() + 0.28 * (2. * t).sin();
            for (idx, &p) in primes.iter().enumerate() {
                let target = u * (primes.len() - 1) as f32;
                let w = (-0.55 * (idx as f32 - target).powi(2)).exp();
                y += w * (p * t + 0.25 * p * u).sin() / p.powf(0.45);
            }
            y
        })
    })
    .clone()
}

/// Metallic / bell cluster wavetable with stretched spectral transform.
pub fn metallic_cluster() -> Arc<Custom> {
    static T: OnceLock<Arc<Custom>> = OnceLock::new();
    T.get_or_init(|| {
        let ratios = [1., 2., 3., 5., 6., 8., 11., 14., 17., 21., 26.];
        build_table("Metallic Cluster", 12, Transform::Shift, |f, ph| {
            let u = f as f32 / 11.;
            let t = TAU * ph;
            ratios
                .iter()
                .enumerate()
                .map(|(k, &r)| {
                    let bright = (k as f32 / 10.).powf(1.5 - 1.2 * u);
                    bright * (r * t + 0.7 * k as f32 * u).sin() / r.powf(0.65 - 0.25 * u)
                })
                .sum()
        })
    })
    .clone()
}
