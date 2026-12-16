use super::*;
use crate::{dsp::Engine, live::Processor, params::EngineKind, Dereverb};
use nih_plug::prelude::{BufferConfig, EnumParam, Plugin, ProcessMode};
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

const RATE: f64 = 48_000.;
const LATENCY: usize = 2880;
const BLOCK: usize = 128;
const WARMUP: usize = 48;
const CALLS: usize = 384;

#[test]
fn vocal_dryness_subtracts_early_energy_at_the_original_frame_gain() {
    let mut output = [0.; 2 * COMPONENTS];
    output[2..4].copy_from_slice(&[1., -2.]);
    output[COMPONENTS + 2..COMPONENTS + 4].copy_from_slice(&[-3., 4.]);
    let estimates = Estimates(&output);
    let original = Complex32::new(8., 8.);
    let natural = estimates.wet(1, original, 2., 0.);
    let dry = estimates.wet(1, original, 2., 1.);
    assert_eq!(natural, Complex32::new(6., 12.));
    assert_eq!(dry, Complex32::new(12., 4.));
    for i in 0..=100 {
        let d = i as f32 / 100.;
        let expected = natural + (dry - natural) * d;
        assert!((estimates.wet(1, original, 2., d) - expected).norm() < 2e-6);
    }
    assert_eq!(estimates.wet(0, original, 2., 1.), original);
}

fn check_parity(path: &Path) -> f32 {
    let mut model = VocalModel::new(path).unwrap();
    let mut channel = model.tensors().unwrap();
    // Exported PyTorch input followed by both residuals for each consecutive frame.
    let bytes = fs::read(path.with_extension("parity.f32")).unwrap();
    assert_eq!(bytes.len() % (3 * COMPONENTS * 4), 0);
    assert!(bytes.len() >= 5 * 3 * COMPONENTS * 4);
    let values: Vec<_> = bytes
        .chunks_exact(4)
        .map(|x| f32::from_le_bytes(x.try_into().unwrap()))
        .collect();
    let mut worst = 0_f32;
    for _ in 0..2 {
        for (i, row) in values.chunks_exact(3 * COMPONENTS).enumerate() {
            let (input, expected) = row.split_at(COMPONENTS);
            channel
                .spectrum
                .extract_tensor_mut()
                .1
                .copy_from_slice(input);
            assert!(model.run(&mut channel), "Inference failed at frame {i}");
            for (j, (&x, &y)) in channel.estimates().0.iter().zip(expected).enumerate() {
                let error = (x - y).abs();
                assert!(
                    y.is_finite() && error <= 1e-4 * (1. + y.abs()),
                    "Frame {i} value {j}: {x} vs {y}"
                );
                worst = worst.max(error);
            }
        }
        // Nonfinite input must flush the whole history before replay.
        channel.spectrum.extract_tensor_mut().1[0] = f32::NAN;
        assert!(!model.run(&mut channel));
        assert!(channel.state.extract_tensor().1.iter().all(|&x| x == 0.));
    }
    worst
}

fn check_alignment(path: &Path) {
    for rate in [8_000., 44_100., RATE, 96_000., 384_000.] {
        let mut engine = Engine::vocal(rate, 2, path, 0.).unwrap();
        if rate == RATE {
            assert_eq!(engine.latency(), 1440);
        }
        let latency = Engine::maximum_latency(rate);
        engine.pad_to_latency(latency);
        let mut peak = (0, 0_f32);
        pleasant_test::assert_no_allocations_or_frees(|| {
            engine.reset();
            engine.set_dryness(0.5);
            for i in 0..latency + 2048 {
                let sample = if i == 256 { 0.8 } else { 0. };
                let (aligned, y) = engine.tick(0, sample, 0.);
                if y.abs() > peak.1 {
                    peak = (i, y.abs());
                }
                if rate == RATE {
                    assert!((y - aligned).abs() < 3e-6);
                }
                assert_eq!(engine.tick(1, 0., 1.).1, 0.);
            }
        });
        assert_eq!(peak.0, latency + 256, "impulse alignment at {rate} Hz");
        assert!(peak.1 > 0.05);
    }
}

fn check_waveform(path: &Path) -> (f32, f64) {
    // These time-domain targets exercise the complete normalization, lookahead,
    // transform, residual mix and synthesis conventions against Python.
    let bytes = fs::read(path.with_extension("wave.f32")).unwrap();
    assert_eq!(bytes.len() % 12, 0);
    let samples: Vec<[f32; 3]> = bytes
        .chunks_exact(12)
        .map(|row| {
            std::array::from_fn(|i| f32::from_le_bytes(row[i * 4..i * 4 + 4].try_into().unwrap()))
        })
        .collect();
    assert!(samples.len() > LATENCY && samples.iter().flatten().all(|x| x.is_finite()));
    let mut engine = Engine::vocal(RATE, 1, path, 0.).unwrap();
    engine.pad_to_latency(LATENCY as u32);
    let mut render = |gain: f32, dryness: f32| {
        engine.reset();
        engine.set_dryness(dryness);
        samples
            .iter()
            .map(|s| s[0])
            .chain(std::iter::repeat_n(0., LATENCY))
            .map(|x| engine.tick(0, gain * x, 1.).1 / gain)
            .skip(LATENCY)
            .collect::<Vec<_>>()
    };
    let energy: f64 = samples.iter().map(|s| (s[0] as f64).powi(2)).sum();
    assert!(energy > 0.);
    let mut peak = 0_f32;
    let mut rms = 0_f64;
    for (gain, dryness) in [(1., 0.), (1., 1.), (1., 0.5), (0.001, 0.5)] {
        let output = render(gain, dryness);
        if dryness == 0.5 && gain == 1. {
            assert_eq!(output, render(gain, dryness));
        }
        let mut error = 0_f64;
        for (&actual, &[_, natural, dry]) in output.iter().zip(&samples) {
            let target = natural + dryness * (dry - natural);
            let delta = (target - actual).abs();
            assert!(
                delta <= 1e-4 * (1. + target.abs()),
                "Vocal waveform mismatch: {actual} vs {target}"
            );
            peak = peak.max(delta);
            error += (delta as f64).powi(2);
        }
        rms = rms.max((error / energy).sqrt());
    }
    assert!(rms < 0.001, "Vocal waveform error/input RMS: {rms}");
    (peak, rms)
}

fn signal(i: usize) -> [f32; 2] {
    let t = i as f32 / RATE as f32;
    let phase = std::f32::consts::TAU * 157. * t + (31. * t).sin();
    let gain = 0.15 * (1. + (13. * t).sin());
    [
        gain * (phase.sin() + 0.5 * (phase * 3.).sin()),
        gain * (phase * 1.2).sin(),
    ]
}

fn callback(processor: &mut Processor, source: &[[f32; 2]], start: usize, out: &mut [[f32; 2]]) {
    for (j, frame) in out.iter_mut().enumerate() {
        let i = start + j;
        processor.set_dryness((i % 3840).abs_diff(1920) as f32 / 1920.);
        let dry = i.checked_sub(LATENCY).map_or([0.; 2], |n| source[n]);
        for ch in 0..2 {
            frame[ch] = processor.process_sample(ch, source[i][ch], dry[ch], 1.);
        }
    }
}

fn paced_run(processor: &mut Processor, source: &[[f32; 2]], reference: &[[f32; 2]]) -> String {
    processor.reset();
    let mut out = [[0.; 2]; BLOCK];
    let mut wall = Vec::with_capacity(CALLS);
    let mut fallbacks = 0;
    let mut worst = 0_f32;
    let budget = Duration::from_secs_f64(BLOCK as f64 / RATE);
    let mut next = Instant::now();
    for (i, expected) in reference.chunks_exact(BLOCK).enumerate() {
        let start = Instant::now();
        callback(processor, source, i * BLOCK, &mut out);
        let elapsed = start.elapsed();
        if i >= WARMUP {
            wall.push(elapsed);
            // Worker status detects a missing packet even on silent or clean audio.
            fallbacks += usize::from(processor.recovering());
            for (&actual, &target) in out.iter().flatten().zip(expected.iter().flatten()) {
                assert!(actual.is_finite() && target.is_finite());
                worst = worst.max((actual - target).abs());
            }
        }
        // Keep the host paced even if it falls behind, so the worker gets its budget.
        next = (next + budget).max(Instant::now());
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    assert_eq!(wall.len(), CALLS);
    wall.sort_unstable();
    let p99 = wall[(99 * CALLS).div_ceil(100) - 1].as_secs_f64() * 1000.;
    let misses = wall.iter().filter(|&&d| d > budget).count();
    if fallbacks == 0 {
        assert!(
            worst < 1e-5,
            "Worker and synchronous output diverged by {worst}"
        );
    }
    format!(
        r#"{{"calls":{CALLS},"misses":{misses},"fallbacks":{fallbacks},"p99_ms":{p99},"max_abs_error":{worst}}}"#
    )
}

/// Only external pilot exports are accepted. Do not include random weights in the plugin.
#[test]
#[ignore = "Needs VOCAL_MODEL with .parity.f32 and .wave.f32 sidecars, run in release mode"]
fn vocal_pilot() {
    let path = PathBuf::from(std::env::var_os("VOCAL_MODEL").expect("VOCAL_MODEL path"));
    let parity = check_parity(&path);
    check_alignment(&path);
    let (wave_max_abs, wave_rel_rms) = check_waveform(&path);
    let latency = Engine::maximum_latency(RATE);
    assert_eq!(latency, LATENCY as u32);
    let make = |worker| {
        let engine = Engine::vocal(RATE, 2, &path, 0.).unwrap();
        Processor::new(engine, 2, latency, worker)
    };
    let source: Vec<_> = (0..(WARMUP + CALLS) * BLOCK).map(signal).collect();
    let mut reference = vec![[0.; 2]; source.len()];
    let mut synchronous = make(false);
    let start = Instant::now();
    callback(&mut synchronous, &source, 0, &mut reference);
    let rtf = start.elapsed().as_secs_f64() * RATE / source.len() as f64;
    assert!(!synchronous.recovering());
    let mut worker = make(true);
    let first = paced_run(&mut worker, &source, &reference);
    let second = paced_run(&mut worker, &source, &reference);
    let release_build = !cfg!(debug_assertions);
    let report = format!(
        r#"{{"release_build":{release_build},"sample_rate":{RATE},"channels":2,"frames":{BLOCK},"latency":{latency},"parity_max_abs":{parity},"wave_max_abs":{wave_max_abs},"wave_rel_rms":{wave_rel_rms},"sync_rtf":{rtf},"runs":[{first},{second}]}}"#
    );
    eprintln!("{report}");
    fs::write(path.with_extension("timing.json"), report).unwrap();
}

/// Use the offline plugin's actual per-frame processing, including the
/// latency-aligned transient guard and the selected model's input scaling.
#[test]
#[ignore = "Requires mono 48 kHz *.input.f32 in VOCAL_RENDER, optionally VOCAL_MODEL"]
fn render_comparison() {
    let dir = PathBuf::from(std::env::var_os("VOCAL_RENDER").expect("VOCAL_RENDER path"));
    let mut plugin = Dereverb::default();
    let mut context = crate::tests::Init {
        latency: Cell::new(0),
    };
    assert!(plugin.initialize(
        &crate::layout(1),
        &BufferConfig {
            sample_rate: RATE as f32,
            min_buffer_size: None,
            max_buffer_size: 512,
            process_mode: ProcessMode::Offline,
        },
        &mut context,
    ));
    assert_eq!(context.latency.get(), LATENCY as u32);
    let mut candidate = std::env::var_os("VOCAL_MODEL").map(|path| {
        let engine = Engine::vocal(RATE, 1, Path::new(&path), 0.).unwrap();
        Processor::new(engine, 1, plugin.latency, false)
    });
    let mut count = 0;
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let Some(stem) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".input.f32"))
        else {
            continue;
        };
        let bytes = fs::read(&path).unwrap();
        assert!(!bytes.is_empty() && bytes.len() % 4 == 0);
        let input: Vec<_> = bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        assert!(input.iter().all(|x| x.is_finite()));
        let render = |plugin: &mut Dereverb, slot: usize, mode: &str, dryness| {
            let (kind, quality) = EngineKind::MODES[slot];
            let params = Arc::get_mut(&mut plugin.params).unwrap();
            params.engine = EnumParam::new("Engine", kind).non_automatable();
            params.quality = EnumParam::new("Quality", quality).non_automatable();
            for guard in [0, 100] {
                plugin.reset();
                plugin.params.transient_guard.smoothed.reset(guard as f32);
                let processor = plugin.engines[slot]
                    .as_mut()
                    .expect("engine failed to load");
                processor.set_weighting(plugin.params.weighting());
                processor.set_dryness(dryness);
                let mut output = Vec::with_capacity(bytes.len());
                for (i, sample) in input
                    .iter()
                    .copied()
                    .chain(std::iter::repeat_n(0., LATENCY))
                    .enumerate()
                {
                    let mut frame = [sample];
                    plugin.process_frame(frame.iter_mut(), 1.);
                    assert!(
                        frame[0].is_finite()
                            && !plugin.engines[slot].as_ref().unwrap().recovering(),
                        "{stem}: invalid {mode} inference at sample {i}"
                    );
                    if i >= LATENCY {
                        output.extend_from_slice(&frame[0].to_le_bytes());
                    }
                }
                fs::write(dir.join(format!("{stem}.{mode}.{guard}.f32")), output).unwrap();
            }
        };
        for (slot, mode) in ["live", "hq", "wpe10", "wpe20", "dtln"]
            .into_iter()
            .enumerate()
        {
            render(&mut plugin, slot, mode, 0.);
        }
        if candidate.is_some() {
            // Keep external weights outside the production engine list.
            std::mem::swap(&mut candidate, &mut plugin.engines[0]);
            for (mode, dryness) in [("natural", 0.), ("mid", 0.5), ("dry", 1.)] {
                render(&mut plugin, 0, mode, dryness);
            }
            std::mem::swap(&mut candidate, &mut plugin.engines[0]);
        }
        count += 1;
    }
    assert!(count > 0, "No *.input.f32 files found in {}", dir.display());
}
