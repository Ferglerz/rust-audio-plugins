//! Deterministic visual profile of a stored sound. No audio-thread work.
use crate::{
    effects as fx,
    modulation::{Design, MUTE},
    patch::*,
};

// The saved identifiers are independent of menu position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Biosphere {
    Dune,
    Glacier,
    Lagoon,
    Canopy,
    Caldera,
    Aurora,
}

impl Biosphere {
    pub const ALL: [Self; 6] = [
        Self::Dune,
        Self::Glacier,
        Self::Lagoon,
        Self::Canopy,
        Self::Caldera,
        Self::Aurora,
    ];
}

pub(crate) fn for_scene(
    scene: &Scene,
    slot: usize,
    shared: &Design,
    library: &crate::assets::Library,
) -> Traits {
    if let Some(timbre) = library.snapshot(FIRST + slot) {
        let mut design = *shared;
        timbre.apply(&mut design);
        with_design(&scene.sound, &design)
    } else {
        with_design(&scene.sound, shared)
    }
}

// Pick a family by acoustic tendencies, never by file name, scene order or tag.
// Fast motion can occur in a bright, dry sound without implying a lava field.
pub(crate) fn automatic(t: Traits) -> Biosphere {
    use Biosphere::*;
    let Traits {
        volatility: v,
        texture,
        moisture: m,
        warmth: w,
        brightness: b,
        ..
    } = t;
    if v > 0.63 && w > 0.46 && (b < 0.70 || v > 0.83) {
        Caldera
    } else if b > 0.61 && (m > 0.55 || w < 0.60) {
        Glacier
    } else if m > 0.54 {
        Lagoon
    } else if (w > 0.50 && (m < 0.27 || b > 0.67)) || (m < 0.14 && v < 0.50) {
        Dune
    } else if texture > 0.805 || v > 0.405 {
        Aurora
    } else if w < 0.37 && b > 0.49 {
        Glacier
    } else {
        Canopy
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Traits {
    pub seed: u64,
    pub volatility: f32,
    pub texture: f32,
    pub moisture: f32,
    pub warmth: f32,
    pub brightness: f32,
    pub relief: f32,
}

// A repeatable position on a clock, independent of the current session tempo,
// note and transport. Only destinations supported by Fast use the audio clock.
fn clock(s: usize, key: usize, k: &[f32; N], design: &Design) -> f32 {
    match s {
        0 | 1 if k[AUDIO + s] > 0.0001 && crate::audio_rate::supports(key) => {
            audio_hz(k[AUDIO + s])
        }
        0 | 1 => design.lfos[s].hz(k[RATE_1 + 2 * s], 120., 60),
        7 | 8 => rate(k[RANDOM + s - 7]),
        15..=20 => design.curves.shapes[s - 15].hz(design.curves.rates[s - 15], 120., 60),
        _ => 0.,
    }
}

// Soft saturation keeps another source visible when several are already moving.
fn density(x: f32) -> f32 {
    1. - (-x).exp()
}

fn activity(hz: f32) -> f32 {
    // Four cycles per second is the midpoint of the motion response.
    hz / (4. + hz)
}

pub(crate) fn with_design(patch: &Patch, design: &Design) -> Traits {
    let k = &patch.knobs;
    let wet = |unit| k[effect(unit) + fx::POWER] * k[effect(unit) + 5];
    // Quantized, ordered sound data only. Scene name, slot, palette, live
    // performance controls and the camera never enter the terrain seed.
    let mut seed = 0xcbf2_9ce4_8422_2325_u64;
    let mut add = |x: f32| {
        for byte in ((x * 4095.).round() as i16).to_le_bytes() {
            seed = (seed ^ byte as u64).wrapping_mul(0x100_0000_01b3);
        }
    };
    let mut motion = 0.;
    let mut modulation = 0.;
    for key in DESTINATIONS {
        if ORBIT_CONTROLS.contains(&key) {
            continue;
        }
        add(k[key]);
        let weight = match fx::parameter(key) {
            Some((unit, fx::POWER)) => k[effect(unit) + 5],
            Some((unit, 5)) => k[effect(unit) + fx::POWER],
            Some((unit, _)) => wet(unit),
            None => 1.,
        };
        for (s, row) in patch.depth.iter().enumerate() {
            add(row[key]);
            if row[key] == 0. || design.modifiers.get(s, key) & MUTE != 0 {
                continue;
            }
            let depth = row[key].abs() * weight;
            modulation += depth;
            motion += depth * activity(clock(s, key, k, design));
        }
    }
    for unit in [fx::CHORUS, fx::PHASER, fx::FLANGER] {
        let i = effect(unit);
        motion += wet(unit) * k[i + 1] * activity(fx::scale(unit, 0, k[i]));
    }

    let noise = if design.bypass.noise { 0. } else { k[AUX] };
    let body = if design.bypass.resonance { 0. } else { k[BODY] };
    let mut grains = 0.;
    let mut drive = k[MIX];
    let mut tone = noise * 0.78;
    let mut levels = noise;
    for (j, pos) in POSITIONS.into_iter().enumerate() {
        let level = k[pos + 4];
        let g = grain(j);
        grains += level * k[g] * (0.45 + 0.35 * k[g + 3] + 0.2 * k[g + 4]);
        drive += level * k[DRIVES[j]];
        tone += level * (k[pos] + 0.45 * (k[pos + 1] - 0.5) + 0.18 * k[stack(j) + 3]);
        levels += level;
        let drift = VARIATION[j];
        motion += level * k[drift[0]] * activity(0.05 + 1.8 * k[drift[6]]);
    }
    let mut cutoff_sum = 0.;
    let mut resonance = 0.;
    let mut sends = 0.;
    for (j, key) in FILTER_KEYS.into_iter().enumerate() {
        let send = FILTER_SENDS[j];
        let level = POSITIONS
            .iter()
            .enumerate()
            .map(|(i, &p)| k[p + 4] * k[send + i])
            .sum::<f32>()
            + noise * k[send + 3];
        let weight = level * k[FILTER_MIX[j]];
        cutoff_sum += weight * (k[key] + 0.30 * k[key + 2]);
        resonance += weight * k[key + 1];
        sends += weight;
    }
    let source = tone / levels.max(0.001);
    let filter = if sends > 0. {
        cutoff_sum / sends
    } else {
        source
    };
    let pre_eq = eq_base(EqBus::PreFx);
    let post_eq = eq_base(EqBus::PostFx);
    let eq_tilt = k[pre_eq + fx::POWER] * k[pre_eq + 5] * (k[pre_eq + 4] - 0.5)
        + k[post_eq + fx::POWER] * k[post_eq + 5] * (k[post_eq + 4] - 0.5);
    let brightness = (0.46 * source + 0.54 * filter + 0.15 * drive + eq_tilt).clamp(0., 1.);
    let texture = density(
        1.6 * grains
            + noise
            + 0.42 * modulation
            + 0.42 * drive
            + wet(fx::SPECTRAL)
            + wet(fx::VOCODER)
            + wet(fx::SHAPER)
            + 0.6 * body,
    );
    let moisture = (0.3 * k[ATTACK]
        + 0.2 * k[SUSTAIN]
        + 0.3 * k[RELEASE]
        + 0.8 * wet(fx::REVERB)
        + 0.5 * wet(fx::DELAY)
        + 0.6 * wet(fx::PAD_HALO))
    .min(1.);
    let warmth = (0.7 - 0.52 * brightness - 0.23 * k[ATTACK]
        + 0.6 * drive
        + 0.5 * wet(fx::VINTAGE)
        + 0.3 * wet(fx::SHAPER))
    .clamp(0., 1.);
    let relief = (0.55 * (1. - k[ATTACK]) * (1. - k[SUSTAIN])
        + 0.75 * resonance / sends.max(0.001)
        + 0.25 * body
        + 0.38 * texture)
        .min(1.);
    Traits {
        seed,
        volatility: density(4. * motion),
        texture,
        moisture,
        warmth,
        brightness,
        relief,
    }
}

/// Real acoustic profile measured offline at 24 kHz (1.0 s render per scene).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AcousticMetrics {
    pub brightness: f32,
    pub energy: f32,
    pub volatility: f32,
    pub texture: f32,
    pub moisture: f32,
    pub warmth: f32,
}

/// Aggregated offline 24 kHz measurement for a saved preset and its occupied scenes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredProgram {
    pub brightness: f32,
    pub scenes: [Option<AcousticMetrics>; SLOTS.len()],
}

pub(crate) fn apply_acoustic(mut traits: Traits, m: AcousticMetrics) -> Traits {
    let blend = |a: f32, b: f32, w: f32| (a + w * (b - a)).clamp(0., 1.);
    traits.brightness = blend(traits.brightness, m.brightness, 0.72);
    traits.volatility = blend(traits.volatility, m.volatility, 0.65);
    traits.texture = blend(traits.texture, m.texture, 0.65);
    traits.moisture = blend(traits.moisture, m.moisture, 0.70);
    traits.warmth = blend(traits.warmth, m.warmth, 0.65);
    traits
}

pub(crate) const MEASURE_SAMPLE_RATE: f32 = 24_000.0;
const MEASURE_SAMPLES: usize = 24_000; // 1.0 s at 24 kHz
const MEASURE_NOTE_OFF_SAMPLE: usize = 16_320; // 0.68 s hold, 0.32 s release/tail

/// Offline 24 kHz, 1.0 s acoustic measurement of one scene (or `live` if `slot` is `None`)
/// using an isolated `Engine` instance. Never touches live playback.
pub fn measure_scene_24khz(
    program: &crate::program::Program,
    slot: Option<usize>,
) -> AcousticMetrics {
    use crate::engine::{Engine, CONTROL};
    use rustfft::{num_complex::Complex, FftPlanner};
    use std::f32::consts::TAU;

    let mut engine = Engine::new(MEASURE_SAMPLE_RATE);
    engine.set_performance(program.setup.performance());
    let mut design = *program.design;
    if let Some(s) = slot {
        if let Some(timbre) = program.library.snapshot(FIRST + s) {
            timbre.apply(&mut design);
        }
    }
    engine.settings.design = design;
    engine.settings.engines = program.library.engines;
    engine.settings.macros = program.macros;

    if let Some(s) = slot.filter(|&i| program.bank.slots[i].is_some()) {
        engine.isolate(&program.bank, s);
    } else {
        let mut routes = [crate::morph::Route::default(); crate::morph::CONNECTIONS];
        for (dst, src) in routes.iter_mut().zip(&program.routes) {
            *dst = *src;
        }
        engine.configure(
            &program.bank,
            *program.live,
            LIVE,
            0.,
            [0.; SLOTS.len()],
            routes,
        );
    }
    engine.select_structure(&program.library);

    // Play C3 + G3 + C4 chord on MIDI channel 1 for rich harmonic + polyphonic coverage.
    // Also drive pressure for Touch/Blend amp presets so expressive patches sound audibly.
    const CHORD: [u8; 3] = [48, 55, 60];
    let touch_mode = program.setup.amp_mode != crate::performance::AmpMode::Envelope;
    if touch_mode {
        engine.pressure(1, 0.78);
    }
    for &note in &CHORD {
        engine.note_on(1, note, 0.85, None);
    }

    let mut rendered = vec![[0.0f32; 2]; MEASURE_SAMPLES];
    let zeros = [[0.0f32; 2]; CONTROL];
    let mut pos = 0usize;
    let mut released = false;
    while pos < MEASURE_SAMPLES {
        if !released && pos >= MEASURE_NOTE_OFF_SAMPLE {
            released = true;
            if touch_mode {
                engine.pressure(1, 0.0);
            }
            for &note in &CHORD {
                engine.note_off(1, note, None, false);
            }
        }
        let n = (MEASURE_SAMPLES - pos)
            .min(engine.remaining())
            .min(if !released {
                (MEASURE_NOTE_OFF_SAMPLE - pos).max(1)
            } else {
                CONTROL
            });
        engine.render_chunk_with_inputs(
            &program.library,
            &zeros[..n],
            &zeros[..n],
            &mut rendered[pos..pos + n],
        );
        pos += n;
    }

    // Sanitize samples and compute RMS, sustain/tail ratio, and stereo width.
    let mut total_sq = 0.0f64;
    let mut sustain_sq = 0.0f64;
    let mut sustain_n = 0usize;
    let mut tail_sq = 0.0f64;
    let mut tail_n = 0usize;
    let mut mid_sq = 0.0f64;
    let mut side_sq = 0.0f64;
    let mut peak = 0.0f32;

    for (i, pair) in rendered.iter_mut().enumerate() {
        let l = if pair[0].is_finite() { pair[0] } else { 0. };
        let r = if pair[1].is_finite() { pair[1] } else { 0. };
        *pair = [l, r];
        peak = peak.max(l.abs()).max(r.abs());
        let e = 0.5 * (l as f64 * l as f64 + r as f64 * r as f64);
        total_sq += e;
        let m = 0.5 * (l + r) as f64;
        let s = 0.5 * (l - r) as f64;
        mid_sq += m * m;
        side_sq += s * s;
        if (2_400..15_360).contains(&i) {
            sustain_sq += e;
            sustain_n += 1;
        } else if i >= 17_760 {
            tail_sq += e;
            tail_n += 1;
        }
    }

    let rms = (total_sq / MEASURE_SAMPLES as f64).sqrt() as f32;
    if rms < 1e-6 {
        return AcousticMetrics {
            brightness: 0.0,
            energy: 0.0,
            volatility: 0.0,
            texture: 0.0,
            moisture: 0.0,
            warmth: 0.5,
        };
    }

    let energy = ((20.0 * rms.max(1e-6).log10() + 60.0) / 54.0).clamp(0., 1.);
    let sustain_rms = (sustain_sq / sustain_n.max(1) as f64).sqrt() as f32;
    let tail_rms = (tail_sq / tail_n.max(1) as f64).sqrt() as f32;
    let stereo_ratio = (side_sq.sqrt() / (mid_sq.sqrt() + side_sq.sqrt() + 1e-9)) as f32;
    let tail_ratio = (tail_rms / sustain_rms.max(rms * 0.25).max(1e-5)).clamp(0., 1.5);
    let moisture = (0.78 * (tail_ratio / 1.15).min(1.) + 0.22 * (stereo_ratio * 2.2).min(1.))
        .clamp(0., 1.);

    // Frame-level FFT spectral centroid, warmth, flatness, and temporal flux.
    const FFT_N: usize = 1024;
    const HOP: usize = 512;
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(FFT_N);
    let window: [f32; FFT_N] =
        std::array::from_fn(|i| 0.5 - 0.5 * (TAU * i as f32 / (FFT_N - 1) as f32).cos());
    let mut buf = vec![Complex::new(0.0f32, 0.0f32); FFT_N];
    let bin_hz = MEASURE_SAMPLE_RATE / FFT_N as f32;

    let mut weighted_log_hz = 0.0f64;
    let mut spec_weight = 0.0f64;
    let mut low_mid_e = 0.0f64;
    let mut total_spec_e = 0.0f64;
    let mut flatness_sum = 0.0f64;
    let mut flatness_frames = 0usize;
    let mut prev_rms = 0.0f32;
    let mut env_flux = 0.0f32;
    let mut env_frames = 0usize;
    let mut prev_mag = vec![0.0f32; FFT_N / 2];
    let mut spec_flux = 0.0f64;

    let mut start = 0usize;
    while start + FFT_N <= MEASURE_SAMPLES {
        let mut frame_sq = 0.0f32;
        for i in 0..FFT_N {
            let mono = 0.5 * (rendered[start + i][0] + rendered[start + i][1]);
            frame_sq += mono * mono;
            buf[i] = Complex::new(mono * window[i], 0.0);
        }
        let frame_rms = (frame_sq / FFT_N as f32).sqrt();
        if env_frames > 0 {
            env_flux += (frame_rms - prev_rms).abs();
        }
        prev_rms = frame_rms;
        env_frames += 1;

        fft.process(&mut buf);

        let mut frame_e = 0.0f64;
        let mut log_mag_sum = 0.0f64;
        let mut mag_sum = 0.0f64;
        let mut flat_bins = 0usize;
        let mut frame_flux = 0.0f64;

        for k in 1..(FFT_N / 2) {
            let hz = k as f32 * bin_hz;
            let mag = buf[k].norm();
            let p = (mag as f64) * (mag as f64);
            frame_e += p;
            if (60.0..=480.0).contains(&hz) {
                low_mid_e += p;
            }
            if (40.0..=11_000.0).contains(&hz) {
                weighted_log_hz += (hz as f64).ln() * p;
                spec_weight += p;
            }
            if (120.0..=9_000.0).contains(&hz) {
                log_mag_sum += (mag as f64 + 1e-9).ln();
                mag_sum += mag as f64;
                flat_bins += 1;
            }
            if env_frames > 1 {
                frame_flux += (mag - prev_mag[k]).abs() as f64;
            }
            prev_mag[k] = mag;
        }
        total_spec_e += frame_e;
        if frame_rms > rms * 0.08 && flat_bins > 0 && mag_sum > 1e-7 {
            let geom = (log_mag_sum / flat_bins as f64).exp();
            let arith = mag_sum / flat_bins as f64;
            flatness_sum += (geom / arith).clamp(0., 1.);
            flatness_frames += 1;
            spec_flux += frame_flux / (mag_sum + 1e-6);
        }
        start += HOP;
    }

    let centroid_hz = if spec_weight > 1e-12 {
        (weighted_log_hz / spec_weight).exp() as f32
    } else {
        440.0
    };
    let brightness =
        (((centroid_hz.clamp(120., 7000.) / 120.0).ln()) / (7000.0f32 / 120.0).ln()).clamp(0., 1.);
    let warmth = if total_spec_e > 1e-12 {
        let ratio = (low_mid_e / total_spec_e) as f32;
        (ratio * 1.45).clamp(0., 1.)
    } else {
        0.5
    };
    let flatness = if flatness_frames > 0 {
        (flatness_sum / flatness_frames as f64) as f32
    } else {
        0.0
    };
    let texture = (1.0 - (-3.5 * flatness - 1.4 * stereo_ratio).exp()).clamp(0., 1.);
    let norm_env_flux = if env_frames > 1 {
        (env_flux / (env_frames - 1) as f32) / rms.max(1e-5)
    } else {
        0.0
    };
    let norm_spec_flux = if flatness_frames > 0 {
        (spec_flux / flatness_frames as f64) as f32
    } else {
        0.0
    };
    let crest = ((peak / rms.max(1e-5)) - 1.414).max(0.) / 8.0;
    let volatility = (1.0 - (-(2.6 * norm_env_flux + 1.1 * norm_spec_flux + 0.5 * crest)).exp())
        .clamp(0., 1.);

    let clean = |v: f32| if v.is_finite() { v.clamp(0., 1.) } else { 0. };
    AcousticMetrics {
        brightness: clean(brightness),
        energy: clean(energy),
        volatility: clean(volatility),
        texture: clean(texture),
        moisture: clean(moisture),
        warmth: clean(warmth),
    }
}

/// Measure every occupied scene of a preset at 24 kHz (1.0 s per occupied scene).
pub fn measure_program_24khz(program: &crate::program::Program) -> MeasuredProgram {
    let mut scenes = [None; SLOTS.len()];
    let mut b_sum = 0.0f32;
    let mut count = 0usize;
    for (slot, dest) in scenes.iter_mut().enumerate() {
        if program.bank.slots[slot].is_some() {
            let m = measure_scene_24khz(program, Some(slot));
            b_sum += m.brightness;
            count += 1;
            *dest = Some(m);
        }
    }
    let brightness = if count > 0 {
        (b_sum / count as f32).clamp(0., 1.)
    } else {
        measure_scene_24khz(program, None).brightness
    };
    MeasuredProgram { brightness, scenes }
}

#[test]
fn planet_sound_counts_only_routed_clocks_and_sums_opposite_depths() {
    let mut patch = Patch::default();
    let mut design = Design::default();
    patch.depth.fill([0.; N]);
    patch.knobs[RATE_1] = 1.;
    assert_eq!(with_design(&patch, &design).volatility, 0.);
    patch.depth[0][CUTOFF] = 0.25;
    let first = with_design(&patch, &design).volatility;
    patch.depth[1][CUTOFF] = -0.25;
    patch.knobs[AUDIO + 1] = 0.5;
    let both = with_design(&patch, &design).volatility;
    assert!(first > 0. && both > first && both <= 1.);
    *design.modifiers.get_mut(1, CUTOFF) = MUTE;
    assert_eq!(with_design(&patch, &design).volatility, first);
}

#[test]
fn planet_sound_ignores_orbit_and_distinguishes_saved_timbres() {
    let mut patch = Patch::default();
    let design = Design::default();
    let first = with_design(&patch, &design);
    patch.knobs[ORBIT] = 0.83;
    patch.depth[0][ORBIT] = 0.42;
    assert_eq!(with_design(&patch, &design), first);
    patch.knobs[effect(fx::REVERB) + fx::POWER] = 1.;
    let second = with_design(&patch, &design);
    assert_ne!(first.seed, second.seed);
    assert!(second.moisture > first.moisture);
}

#[test]
fn orbit_biospheres_are_explicit_in_factory_and_preset_state() {
    use crate::program::{Program, SHIPPED};
    use Biosphere::*;
    for (idx, preset) in SHIPPED.iter().enumerate() {
        let p = Program::shipped(idx);
        for scene in p.bank.slots.iter().flatten() {
            let family = scene.biosphere.expect("unassigned factory scene");
            match (preset.name, scene.name.as_str()) {
                ("Frost canopy", "Thaw") => assert_eq!(family, Lagoon),
                ("Frost canopy", _) => assert_eq!(family, Glacier),
                ("Sand harp", _) => assert_eq!(family, Dune),
                ("Bit crush storm", _) => assert_eq!(family, Caldera),
                _ => (),
            }
        }
    }
    let mut p = Program::shipped(0);
    let mut chosen = p.bank.slots[0].take().unwrap();
    chosen.biosphere = Some(Aurora);
    p.bank.slots[0] = Some(chosen);
    p.bank.save(0, &p.live);
    let mut value = serde_json::to_value(&p).unwrap();
    assert_eq!(value["bank"]["slots"][0]["biosphere"], "aurora");
    assert!(value.get("fade").is_none() && value.get("jump_speed").is_none());
    let restored: Program = serde_json::from_value(value.clone()).unwrap();
    assert!(restored.bank == p.bank);
    value["fade"] = serde_json::json!(0.45);
    assert!(serde_json::from_value::<Program>(value.clone()).is_err());
    value.as_object_mut().unwrap().remove("fade");
    value["bank"]["slots"][0]["biosphere"] = serde_json::json!("unknown");
    assert!(serde_json::from_value::<Program>(value).is_err());
}

#[test]
fn offline_24khz_scene_measurement_produces_finite_distinct_metrics() {
    use crate::assets::Source;
    use crate::effects::{POWER, REVERB};
    use crate::program::Program;

    let mut dark = Program::shipped(0);
    dark.bank = Box::new(Bank::empty());
    dark.library.set_source(&mut dark.live.knobs, 0, Source::Sine);
    dark.live.knobs[POS_A + 4] = 0.9;
    dark.live.knobs[POS_B + 4] = 0.0;
    dark.live.knobs[POS_C + 4] = 0.0;
    dark.live.knobs[CUTOFF] = 0.28;
    dark.live.knobs[RES] = 0.0;
    dark.live.knobs[ATTACK] = 0.01;
    dark.live.knobs[DECAY] = 0.35;
    dark.live.knobs[SUSTAIN] = 0.0;
    dark.live.knobs[RELEASE] = 0.05;
    dark.live.knobs[effect(REVERB) + POWER] = 0.0;
    dark.bank.save(0, &dark.live);

    let mut bright_wet = Program::shipped(0);
    bright_wet.bank = Box::new(Bank::empty());
    bright_wet.library.set_source(&mut bright_wet.live.knobs, 0, Source::Saw);
    bright_wet.live.knobs[POS_A + 4] = 0.9;
    bright_wet.live.knobs[POS_B + 4] = 0.0;
    bright_wet.live.knobs[POS_C + 4] = 0.0;
    bright_wet.live.knobs[CUTOFF] = 0.96;
    bright_wet.live.knobs[RES] = 0.2;
    bright_wet.live.knobs[ATTACK] = 0.05;
    bright_wet.live.knobs[SUSTAIN] = 0.85;
    bright_wet.live.knobs[RELEASE] = 0.82;
    bright_wet.live.knobs[effect(REVERB) + POWER] = 1.0;
    bright_wet.live.knobs[effect(REVERB) + 1] = 0.72;
    bright_wet.live.knobs[effect(REVERB) + 5] = 0.75;
    bright_wet.bank.save(0, &bright_wet.live);

    let m_dark = measure_program_24khz(&dark);
    let m_bright = measure_program_24khz(&bright_wet);
    let s_dark = m_dark.scenes[0].expect("scene 0 measured");
    let s_bright = m_bright.scenes[0].expect("scene 0 measured");

    for m in [s_dark, s_bright] {
        for v in [
            m.brightness,
            m.energy,
            m.volatility,
            m.texture,
            m.moisture,
            m.warmth,
        ] {
            assert!(v.is_finite() && (0.0..=1.0).contains(&v), "out of range: {v}");
        }
        assert!(m.energy > 0.05, "expected audible energy, got {}", m.energy);
    }
    assert!(
        s_bright.brightness > s_dark.brightness + 0.15,
        "expected bright saw > dark sine: bright={} dark={}",
        s_bright.brightness,
        s_dark.brightness
    );
    assert!(
        s_bright.moisture > s_dark.moisture + 0.15,
        "expected wet long release > dry short pluck: wet={} dry={}",
        s_bright.moisture,
        s_dark.moisture
    );
    assert!(m_dark.scenes[1].is_none());
}
