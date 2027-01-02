//! Deep pads. The voicing sets share performance gestures and a
//! pair of formula clocks. No tempo, transport or external input needed.
use super::{Program, ShippedPreset};
use crate::{
    assets::Source,
    effects::{CHORUS, DELAY, REVERB, STEREOIZER},
    formula::Formula,
    modulation::Point,
    patch::*,
};

mod cosmic;
mod earth;
mod frost;
mod shore;

const COSMIC_START: usize = earth::PRESETS.len() + frost::PRESETS.len() + shore::PRESETS.len();
pub(super) const COUNT: usize = COSMIC_START + cosmic::PRESETS.len();

const fn deep(name: &'static str, scenes: [&'static str; SLOTS.len()]) -> ShippedPreset {
    super::preset(name, &["Pad", "Texture", "Deep"], scenes)
}

pub(super) const fn entry(i: usize) -> ShippedPreset {
    match i {
        0..15 => earth::PRESETS[i],
        15..30 => frost::PRESETS[i - 15],
        30..COSMIC_START => shore::PRESETS[i - 30],
        _ => cosmic::PRESETS[i - COSMIC_START],
    }
}

// Time in seconds for the slowest full sweep, in bank order.
#[rustfmt::skip]
const PERIOD: [u8; COUNT] = [
    60,42,36,54,32, 48,60,27,44,56, 34,60,40,52,46,
    50,38,60,28,48, 56,33,45,60,40, 30,54,42,60,36,
    60,46,35,52,29, 49,60,38,56,32, 44,60,42,53,36, 58,31,47,40,60,
    60,45,32,55,48, 39,28,60,51,43,
];

// Linear voice trims from a held G3, measured in one-second windows after
// the initial attack. Set these before deriving scene and swell levels.
#[rustfmt::skip]
const TRIM: [f32; COUNT] = [
    1.39, 0.47, 1.57, 1.06, 1.25, 1.45, 1.05, 0.711, 1.50, 0.92,
    0.80, 1.50, 0.61, 1.91, 0.71, 0.69, 1.78, 0.32, 1.20, 1.77,
    0.67, 1.43, 1.95, 0.47, 1.59, 1.81, 0.38, 1.95, 0.33, 1.74,
    1.89, 1.95, 1.95, 1.95, 0.68, 1.34, 1.95, 1.16, 1.95, 1.95,
    0.66, 1.95, 1.95, 1.95, 1.95, 1.95, 1.18, 1.95, 0.58, 1.39,
    1.18, 0.51, 1.77, 1.64, 2.18, 1.32, 0.44, 1.43, 2.03, 1.38,
];

fn rate_for(period: f32) -> f32 {
    (1. / (period * rate(0.))).log2() / (rate(1.) / rate(0.)).log2()
}

fn time(seconds: f32) -> f32 {
    (seconds / crate::patch::seconds(0.)).log2() / 12.
}

pub(super) fn build(p: &mut Program, i: usize) {
    match i {
        0..15 => earth::voice(p, i),
        15..30 => frost::voice(p, i - 15),
        30..COSMIC_START => shore::voice(p, i - 30),
        _ => cosmic::voice(p, i - COSMIC_START),
    }
    p.trim_layers(TRIM[i]);
    let period = PERIOD[i] as f32;
    contours(p, i, period);
    space(p, i);
    // Tasteful Pad Halo diffusion on cosmic/frost/shore pads and subtle organic prob_excite on water pads.
    let halo = match i {
        // Frost: Milk glass, A bell underwater, Lenticular, Glass harmonica, Sea of mirrors
        15 | 16 | 20 | 23 | 24 => Some([0.54, 0.64, 0.70, 0.62, 0.86, 0.32]),
        // Shore: Still Estuary, Night Crossing, Drift Ice, Cove at Dusk
        31 | 33 | 37 | 44 => Some([0.50, 0.60, 0.66, 0.46, 0.84, 0.30]),
        // Cosmic: Redshift, Binary Suns, Eclipse Choir, Ion Tail, Rings of Saturn
        c if c >= COSMIC_START && matches!(c - COSMIC_START, 0 | 1 | 3 | 5 | 8) => {
            Some([0.55, 0.65, 0.68, 0.56, 0.85, 0.34])
        }
        _ => None,
    };
    if let Some(params) = halo {
        let b = effect(crate::effects::PAD_HALO);
        p.live.knobs[b..b + 6].copy_from_slice(&params);
        p.live.knobs[b + crate::effects::POWER] = 1.;
    }
    if matches!(i, 5 | 8) {
        // Earth: The Old Reservoir & Drowned Orchard — subtle water-drop resonator + gentle prob_excite.
        let k = &mut p.live.knobs;
        k[BODY] = 0.14;
        k[225] = 1. / 6.; // Glass / water drop overtones
        k[226] = 0.45;
        k[228] = 0.42;
        k[229] = 0.35;
        k[BODY_FREQ_DAMP] = 0.40;
        p.design.prob_excite = crate::prob_excite::Config {
            enabled: true,
            target: crate::prob_excite::Target::Resonator,
            rate_hz: if i == 5 { 1.8 } else { 2.2 },
            probability: 0.48,
            regularity: 0.15,
            pressure_drive: 0.70,
            velocity_weight: 0.55,
            chord_scale: 0.50,
            slide_quantize: 0.25,
        };
    }
    scenes(p, i, period);
}

fn contours(p: &mut Program, i: usize, period: f32) {
    // Stagger the arrivals and let a different layer survive each key-up.
    let (attack, release) = [
        ([1.8, 3.7, 6.8, 5.3], [6.5, 4.8, 7.9, 3.]),
        ([0.8, 4.3, 2.6, 1.9], [4.2, 7.6, 5.8, 2.]),
        ([2.9, 5.2, 7.7, 3.], [7.8, 6., 4., 3.9]),
        ([1.2, 2.8, 5.6, 3.7], [3.9, 5.3, 7.4, 4.]),
        ([2.2, 6.4, 3.3, 6.], [6.3, 3.3, 5.2, 6.4]),
    ][(i + i / 5) % 5];
    let k = &mut p.live.knobs;
    for (j, a) in ADSR.into_iter().enumerate() {
        let sustain = [0.86, 0.76, 0.68, 0.52][j];
        k[a..a + 4].copy_from_slice(&[
            time(attack[j]),
            time(2. + j as f32),
            sustain,
            time(release[j]),
        ]);
    }
    // Macro 3 is a phase reference. The difference between two clock
    // frequencies gives Macro 4 a continuous raised cosine of period T,
    // including when either of the underlying ramps wraps around.
    p.macros[2] = rate_for(20.);
    p.macros[3] = rate_for(1. / (1. / 20. + 1. / period));
    for (generator, expr) in p
        .design
        .generators
        .iter_mut()
        .zip(["t", "0.5-0.5*cos(t-m3)"])
    {
        generator.mode = 5;
        generator.formula = Formula::compile(expr).unwrap();
    }
    let skew = (i % 7) as f32;
    let spans = [
        18.8 - skew * 0.74,
        9.7 + skew * 0.68,
        14.6 + skew * 0.81,
        6.2 + skew * 0.63,
    ];
    for (j, span) in spans.into_iter().enumerate() {
        let l = p.design.curve_mut(j);
        l.custom = true;
        l.mode = 1;
        let peak = 0.17 + 0.021 * ((i + j * 3) % 8) as f32;
        let sign = if j % 2 == 0 { 1. } else { -1. };
        for (pt, (x, y, bend)) in l.points.iter_mut().zip([
            (0., 0., -0.6),
            (peak, sign, 0.8),
            (0.48, 0.17 * sign, -0.45),
            (0.56 + peak, -sign, 0.7),
            (1., 0., 0.),
        ]) {
            *pt = Point { x, y, bend };
        }
        if j < 2 {
            k[RATE_1 + 2 * j] = rate_for(span);
        } else {
            p.design.curves.rates[j - 2] = rate_for(span);
        }
    }
    let bloom = &mut p.design.curves.shapes[2];
    for (pt, (x, y)) in
        bloom
            .points
            .iter_mut()
            .zip([(0., -1.), (0.24, -0.66), (0.5, 1.), (0.74, 0.24), (1., -1.)])
    {
        pt.x = x;
        pt.y = y;
    }
    p.design.curves.rates[2] = rate_for(19. - skew);
    let depth = &mut p.live.depth;
    depth[17][CUTOFF] += 0.055;
    depth[12][CUTOFF] = [0.16, 0.12, 0.19, 0.1, 0.14][i % 5];
    depth[12][POS_B + 3] = if i % 2 == 0 { -0.28 } else { 0.22 };
    depth[12][POS_C + 4] = k[POS_C + 4] * 0.72;
    depth[PRESSURE][CUTOFF] = 0.14;
    depth[SLIDE][POS_A + 3] = 0.22;
    depth[SLIDE][POS_B + 3] = -0.23;
    depth[4][CUTOFF] = 0.12;
    if k[FILTER_SENDS[1]..FILTER_SENDS[1] + 4]
        .iter()
        .any(|&gain| gain > 0.)
    {
        depth[9][CUT2] = 0.16;
    }
    depth[9][CUTOFF] = 0.13;
    depth[10][effect(REVERB) + 5] = 0.25;
}

fn space(p: &mut Program, i: usize) {
    let (size, decay, damp, wet, echo, feedback, width) = [
        (0.91, 0.90, 0.62, 0.37, 0.78, 0.54, 0.13),
        (0.79, 0.82, 0.48, 0.28, 0.67, 0.38, 0.23),
        (0.94, 0.96, 0.72, 0.41, 0.89, 0.60, 0.09),
        (0.72, 0.85, 0.59, 0.33, 0.73, 0.48, 0.19),
        (0.87, 0.92, 0.54, 0.39, 0.82, 0.43, 0.16),
    ][(i * 3 + i / 5) % 5];
    let k = &mut p.live.knobs;
    for (unit, row) in [
        (CHORUS, [0.14, 0.24, 0.52, 0.82, 0.08, width, 1.]),
        (DELAY, [echo, feedback, 0.8, 0.52, 0.36, 0.17, 1.]),
        (REVERB, [size, decay, damp, 0.94, 0.21, wet, 1.]),
    ] {
        k[effect(unit)..effect(unit) + 7].copy_from_slice(&row);
    }
    if i >= COSMIC_START || i % 4 == 0 {
        let s = effect(STEREOIZER);
        k[s..s + STRIDE].copy_from_slice(&[0.46, 0.40, 0.48, 0.56, 0.74, 0.42, 1.]);
    }
    p.live.depth[15][effect(CHORUS) + 5] = 0.07;
    p.live.depth[12][effect(DELAY) + 5] = 0.1;
}

// Draw a closed path through the four variations in slots 2–5.
fn scenes(p: &mut Program, i: usize, period: f32) {
    let k = &mut p.live.knobs;
    k[199] = 1.; // Free
    k[200] = (40. / (period * 0.62)).log2() / 8.;
    let pad = &mut p.design.pad;
    pad.count = 32;
    let order = [
        [0, 1, 3, 2],
        [0, 3, 1, 2],
        [2, 3, 0, 1],
        [1, 3, 2, 0],
        [3, 1, 0, 2],
    ][i % 5];
    for (j, pt) in pad.path.iter_mut().enumerate() {
        let u = j as f32 * 4. / 31.;
        let segment = u as usize % 4;
        let a = pad.nodes[1 + order[segment]];
        let b = pad.nodes[1 + order[(segment + 1) % 4]];
        let t = u.fract();
        let w = t * t * (3. - 2. * t);
        *pt = std::array::from_fn(|axis| a[axis] + w * (b[axis] - a[axis]));
    }
    pad.closed = true;
    pad.rebuild_bends();
    let names = entry(i).scenes;
    p.bank.save(0, &p.live);
    p.bank.slots[0].as_mut().unwrap().name = names[0].into();
    for (slot, (levels, shade, wet)) in [
        ([1.14, 0.54, 0.34], -0.07, -0.10),
        ([0.74, 1.32, 0.8], 0.035, 0.04),
        ([0.64, 0.91, 1.62], 0.08, 0.085),
        ([0.95, 1.09, 0.54], -0.11, 0.16),
    ]
    .into_iter()
    .enumerate()
    {
        let mut scene = *p.live;
        for (a, level) in POSITIONS.into_iter().zip(levels) {
            scene.knobs[a + 4] = (scene.knobs[a + 4] * level).min(1.);
        }
        for key in [CUTOFF, CUT2] {
            scene.knobs[key] = (scene.knobs[key] + shade).clamp(0., 1.);
        }
        scene.knobs[effect(REVERB) + 5] += wet;
        p.bank.save(slot + 1, &scene);
        p.bank.slots[slot + 1].as_mut().unwrap().name = names[slot + 1].into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{engine::Engine, modulation::Settings, program::PAD_START};

    #[test]
    fn deep_pad_extra_lfos_follow_slow_free_running_contours() {
        for i in 0..COUNT {
            let p = Program::shipped(PAD_START + i);
            let curves = &p.design.curves;
            let skew = (i % 7) as f32;
            for (j, period) in [14.6 + skew * 0.81, 6.2 + skew * 0.63].into_iter().enumerate() {
                let lfo = &curves.shapes[j];
                assert_eq!(lfo.mode, 1);
                assert!((lfo.hz(curves.rates[j], 120., 60).recip() - period).abs() < 0.001);
            }
        }
    }

    #[test]
    fn deep_pad_clocks_sweep_once_per_period() {
        for (i, seconds) in PERIOD.into_iter().enumerate() {
            let p = Program::shipped(PAD_START + i);
            assert!(p.live.knobs[crate::patch::AMP_LINK] == 0.);
            assert!(p.bank.slots.iter().all(Option::is_some));
            let mut processor = crate::studio::Processor::default();
            let settings = Settings {
                design: *p.design,
                ..Default::default()
            };
            let mut src = [0.; crate::patch::SOURCES.len()];
            for j in 0..=seconds as usize * 64 {
                src[9..13].copy_from_slice(&p.macros);
                processor.generate(&settings, &mut src, 1. / 64., true);
                let phase = j as f32 / (seconds as f32 * 64.);
                let expected = 0.5 - 0.5 * (phase * std::f32::consts::TAU).cos();
                assert!(
                    (src[12] - expected).abs() < 0.002,
                    "{} at {phase}: {}",
                    p.setup.name,
                    src[12]
                );
            }
        }
    }

    #[test]
    #[ignore = "sustained stereo audio audit of all deep pads"]
    fn deep_pad_audio() {
        let mut engine = Engine::new(24000.);
        let mut failures = Vec::new();
        for (i, seconds) in PERIOD.into_iter().enumerate() {
            let p = Program::shipped(PAD_START + i);
            let name = &p.setup.name;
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
            engine.note_on(1, 55, 0.85, None);
            let mut peak = 0f32;
            let mut lo = 1f32;
            let mut hi = 0f32;
            let mut delta = 0f32;
            let mut max_swell = 0f32;
            let duration = if matches!(i, 0 | 17 | 49 | COSMIC_START) {
                seconds as usize
            } else {
                10
            };
            let mut wav = std::env::var_os("TABLEAU_PAD_PREVIEWS")
                .filter(|_| duration > 10)
                .map(|folder| {
                    let path = std::path::PathBuf::from(folder).join(format!("{name}.wav"));
                    hound::WavWriter::create(
                        path,
                        hound::WavSpec {
                            channels: 2,
                            sample_rate: 24000,
                            bits_per_sample: 16,
                            sample_format: hound::SampleFormat::Int,
                        },
                    )
                    .unwrap()
                });
            let mut record = |pair: [f32; 2]| {
                if let Some(w) = wav.as_mut() {
                    for sample in pair {
                        w.write_sample((sample * 32767.) as i16).unwrap();
                    }
                }
            };
            for sec in 0..duration {
                let mut energy = 0.;
                engine.render(&p.library, 0..24000, |_, [l, r]| {
                    assert!(l.is_finite() && r.is_finite(), "{name}");
                    peak = peak.max(l.abs()).max(r.abs());
                    energy += l * l + r * r;
                    delta += (l - r).abs();
                    record([l, r]);
                });
                max_swell = max_swell.max(engine.frame().sources[12]);
                if sec >= 3 {
                    lo = lo.min(energy / 48000.);
                    hi = hi.max(energy / 48000.);
                }
            }
            let end_swell = engine.frame().sources[12];
            engine.note_off(1, 55, None, false);
            if duration > 10 {
                engine.render(&p.library, 0..14 * 24000, |_, pair| record(pair));
                if let Some(w) = wav {
                    w.finalize().unwrap();
                }
            }
            println!(
                "DEEP {i} {:.2} {:.2} {peak:.4} {max_swell:.3} {name}",
                10. * lo.log10(),
                10. * hi.log10()
            );
            if peak >= 0.95
                || delta < 1.
                || lo < 1e-6
                || hi > 0.01
                || max_swell < 0.15
                || (duration > 10 && (max_swell < 0.99 || end_swell > 0.002))
            {
                failures.push(name.clone());
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
    }
}
