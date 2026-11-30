use composure::dsp::{
    envelope::{EnvelopeEngine, EnvelopeParams},
    graph::CompressionGraph,
    graph_snapshot::GraphSnapshot,
    harmonics::HarmonicParams,
    rms::RmsDetector,
    ChainParams, ProcessingChain,
};
use composure::params::{ComposureParams, HarmonicQuality};
use nih_plug::prelude::{Plugin, PluginState};
use std::{f64::consts::TAU, sync::Arc};

const RATES: [f64; 3] = [44100.0, 48000.0, 96000.0];

fn chain_at_knot(sr: f64, delta: f64, p: ChainParams, hold_ms: f64) -> (ProcessingChain, f64) {
    let mut graph = CompressionGraph::new();
    let key = 10.0_f64.powf(graph.get_point_x(4) / 20.0);
    graph.adjust_interior_output_y(4, delta);
    graph.finalize_after_edit_no_sort();
    let mut chain = ProcessingChain::new(sr);
    chain.sync_graph(Arc::new(GraphSnapshot::from_graph(graph)));
    chain.set_chain_params(p);
    chain.set_envelope_params(EnvelopeParams {
        attack: 10000.0,
        release_ms: 250.0,
        hold_ms,
        ..Default::default()
    });
    (chain, key)
}

#[test]
fn release_is_continuous_at_fifty_percent() {
    for sr in RATES {
        let recovery = |amount| {
            let mut e = EnvelopeEngine::new();
            e.sync_coefficients(
                &EnvelopeParams {
                    input_dependence: amount,
                    ..Default::default()
                },
                sr,
            );
            e.global_smoothed_gain_db = -6.0;
            e.global_smoothed_gain_db_before_strength = -6.0;
            let samples = (1..sr as usize)
                .find(|_| e.process_envelope_following(0.0, -12.0, 1.0, 0.0) >= -1.0)
                .unwrap();
            samples as f64 * 1000.0 / sr
        };
        let (a, b) = (recovery(50.0), recovery(51.0));
        assert!((recovery(25.0) - 50.0).abs() < 0.1);
        assert!((recovery(75.0) - 179.18).abs() < 0.1);
        assert!(a > 50.0 && b > a && b - a < 5.0, "{sr}: {a}, {b}");
        println!("release {sr}: {a:.2} -> {b:.2} ms");
    }
}

#[test]
fn rms_crossfades_from_the_live_detector_even_on_reversal() {
    for sr in RATES {
        for adaptive in [false, true] {
            let mut rms = RmsDetector::new(sr);
            let sample = |r: &mut RmsDetector| {
                r.smooth_coefficients();
                r.detect_level(0.5, 0.5, adaptive).0
            };
            for _ in 0..sr as usize {
                sample(&mut rms);
            }
            let mut previous = sample(&mut rms);
            for (window, ms) in [(100.0, 4.0), (0.0, 2.0), (100.0, 12.0), (0.0, 12.0)] {
                rms.update_rms_targets(window);
                for _ in 0..(sr * ms / 1000.0) as usize {
                    let level = sample(&mut rms);
                    assert!((level - 0.5).abs() < 0.001 && (level - previous).abs() < 0.001);
                    previous = level;
                }
            }
        }
        // On a one-sided key the RMS and peak endpoints actually differ.
        let mut rms = RmsDetector::new(sr);
        rms.detect_level(1.0, 0.0, false);
        rms.update_rms_targets(100.0);
        let n = (sr * 0.010).round() as usize;
        for i in 1..=n {
            let got = rms.detect_level(1.0, 0.0, false).0;
            let expected = 1.0 + (0.5_f64.sqrt() - 1.0) * i as f64 / n as f64;
            assert!((got - expected).abs() < 1e-10);
        }
    }
}

#[test]
fn detector_routing_and_audition_share_one_stereo_convention() {
    for sr in RATES {
        for key in [(0.25, 0.25), (0.5, 0.0), (0.25, -0.25)] {
            for (external, feedback) in [(false, false), (true, false), (false, true), (true, true)]
            {
                let mut c = ProcessingChain::new(sr);
                c.set_chain_params(ChainParams {
                    mid_side_mode: true,
                    sc_adjust_preview: true,
                    use_sidechain: external,
                    detection_feedback: feedback,
                    ..Default::default()
                });
                c.set_filter_preview_drag(true);
                let mut y = (0.0, 0.0);
                for _ in 0..sr as usize {
                    y = c.process_sample(key.0, key.1, Some(key));
                }
                assert!((y.0 - key.0).abs() < 1e-8 && (y.1 - key.1).abs() < 1e-8);
                let peak = ((key.0 + key.1) * 0.5)
                    .abs()
                    .max(((key.0 - key.1) * 0.5).abs());
                assert!((c.meter_detector_db() - 20.0 * peak.log10()).abs() < 1e-8);
            }
        }
    }
}

#[test]
fn preservation_catches_delayed_cuts_with_main_or_external_keys() {
    for sr in RATES {
        for external in [false, true] {
            for preserve in [false, true] {
                let (mut c, key) = chain_at_knot(
                    sr,
                    12.0,
                    ChainParams {
                        lookahead_ms: 50.0,
                        transient_preservation: preserve,
                        use_sidechain: external,
                        detection_feedback: external,
                        ..Default::default()
                    },
                    0.0,
                );
                let length = (sr * 0.005).round() as usize;
                let delay = c.latency_samples() as usize;
                let mut peak = 0.0_f64;
                for i in 0..delay + length {
                    let x = if i < length { key } else { 0.0 };
                    let audio = if external { x * 0.1 } else { x };
                    peak = peak.max(c.process_sample(audio, audio, Some((x, x))).0.abs());
                }
                let gain = 20.0 * (peak / (if external { key * 0.1 } else { key })).log10();
                assert!(
                    (gain - if preserve { -12.0 } else { 0.0 }).abs() < 0.05,
                    "{sr}: {gain}"
                );
            }
        }
    }
}

#[test]
fn manual_hold_follows_protection_and_boost_or_feedback_keeps_its_timing() {
    for sr in RATES {
        let mut p = ChainParams {
            lookahead_ms: 50.0,
            transient_preservation: true,
            ..Default::default()
        };
        let (mut c, key) = chain_at_knot(sr, 12.0, p, 15.0);
        let delay = c.latency_samples() as usize;
        c.process_sample(key, key, None);
        for _ in 0..delay + (sr * 0.015) as usize {
            c.process_sample(0.0, 0.0, None);
        }
        assert!(c.meter_gr_db() < -11.95);
        for _ in 0..(sr * 0.01) as usize {
            c.process_sample(0.0, 0.0, None);
        }
        assert!(c.meter_gr_db() > -10.0);
        for (delta, feedback) in [(-6.0, false), (12.0, true)] {
            p.detection_feedback = feedback;
            let (mut protected, key) = chain_at_knot(sr, delta, p, 0.0);
            let (mut legacy, _) = chain_at_knot(
                sr,
                delta,
                ChainParams {
                    transient_preservation: false,
                    ..p
                },
                0.0,
            );
            for i in 0..delay * 3 {
                let x = if i < 240 { key } else { 0.0 };
                assert_eq!(
                    protected.process_sample(x, x, None),
                    legacy.process_sample(x, x, None)
                );
                assert_eq!(protected.meter_gr_db(), legacy.meter_gr_db());
            }
        }
    }
}

#[test]
fn quality_latency_is_aligned_for_program_and_audition() {
    for sr in RATES {
        for quality in [HarmonicQuality::LowLatency, HarmonicQuality::HighQuality] {
            let extra = if quality == HarmonicQuality::HighQuality {
                64
            } else {
                0
            };
            for listen in [true, false] {
                let mut c = ProcessingChain::new(sr);
                let mut p = ChainParams {
                    harmonic_quality: quality,
                    lookahead_ms: 10.0,
                    use_sidechain: true,
                    sc_adjust_preview: listen,
                    ..Default::default()
                };
                c.set_chain_params(p);
                c.set_filter_preview_drag(listen);
                for _ in 0..sr as usize {
                    c.process_sample(0.0, 0.0, Some((0.0, 0.0)));
                }
                let delay = (sr * 0.010).floor() as usize + extra;
                assert_eq!(c.latency_samples() as usize, delay);
                for i in 0..delay + 3 {
                    let v = f64::from(i == 0);
                    let y = c.process_sample(v, -v, Some((-v, v))).0;
                    let expected = if i == delay {
                        if listen {
                            -1.0
                        } else {
                            1.0
                        }
                    } else {
                        0.0
                    };
                    assert!((y - expected).abs() < 1e-8);
                }
                p.harmonics_on = false;
                c.set_chain_params(p);
                assert_eq!(c.latency_samples() as usize, delay);
            }
        }
    }
}

#[test]
fn quality_switch_crossfades_a_warm_dry_delay_and_reverses() {
    let mut c = ProcessingChain::new(48000.0);
    let mut p = ChainParams::default();
    let mut previous = 0.0;
    for i in 0..2500 {
        if [600, 800, 880].contains(&i) {
            p.harmonic_quality = if i == 800 {
                HarmonicQuality::LowLatency
            } else {
                HarmonicQuality::HighQuality
            };
            c.set_chain_params(p);
        }
        let wave = |n: usize| (TAU * 300.0 * n as f64 / 48000.0).sin();
        let x = wave(i);
        let y = c.process_sample(x, x, None).0;
        assert!((y - previous).abs() < 0.05, "{i}: {y} after {previous}");
        if i > 1400 {
            assert_eq!(y, wave(i - 64));
        }
        previous = y;
    }
}

fn harmonic_probe(sr: f64, quality: HarmonicQuality, model: u8) -> (ProcessingChain, f64) {
    let p = ChainParams {
        use_sidechain: true,
        harmonic_quality: quality,
        harmonic_params: HarmonicParams {
            harmonic_type: model,
            drive: 100.0,
            mix: 1.0,
            even_boost: 100.0,
            odd_boost: 100.0,
            harmonic_amount: 1.0,
        },
        ..Default::default()
    };
    chain_at_knot(sr, 12.0, p, 0.0)
}

#[test]
fn harmonic_alias_is_suppressed_with_both_quality_settings() {
    let sr = 44100.0;
    for quality in [HarmonicQuality::LowLatency, HarmonicQuality::HighQuality] {
        let (mut c, key) = harmonic_probe(sr, quality, 0);
        let spectrum = |c: &mut ProcessingChain, source: f64, bin: f64| {
            let (mut re, mut im) = (0.0_f64, 0.0_f64);
            let n = 4410;
            for i in 0..n * 3 {
                let t = i as f64 / sr;
                let x = 0.8 * 10.0_f64.powf(12.0 / 20.0) * (TAU * source * t).sin();
                let y = c.process_sample(x, x, Some((key, key))).0;
                if i >= 2 * n {
                    let (sin, cos) = (TAU * bin * t).sin_cos();
                    re += y * cos;
                    im += y * sin;
                }
            }
            20.0 * (2.0 * re.hypot(im) / n as f64).log10()
        };
        let alias = spectrum(&mut c, 18000.0, 8100.0);
        let second = spectrum(&mut c, 1000.0, 2000.0);
        assert!(
            alias
                < if quality == HarmonicQuality::HighQuality {
                    -100.0
                } else {
                    -60.0
                },
            "{quality:?}: {alias}"
        );
        assert!((second + 32.86).abs() < 0.2, "{quality:?}: {second}");
        println!("{quality:?}: alias {alias:.2} dBFS, 1 kHz second harmonic {second:.2} dBFS");
    }
}

#[test]
fn high_quality_keeps_folded_tones_below_minus_100_dbfs() {
    const TONE: usize = 18_000;
    // The coherent periods include every possible folded line from this tone.
    for (rate, period) in [(44_100, 49), (48_000, 8), (96_000, 16)] {
        let sr = rate as f64;
        for model in [0, 1] {
            let (mut chain, key) = harmonic_probe(sr, HarmonicQuality::HighQuality, model);
            let cycle: Vec<_> = (0..period)
                .map(|i| 0.8 * 10.0_f64.powf(12.0 / 20.0) * (TAU * (TONE * i) as f64 / sr).sin())
                .collect();
            let mut frame = |x| chain.process_sample(x, x, Some((key, key))).0;
            for _ in 0..rate / period {
                for &x in &cycle {
                    frame(x);
                }
            }
            let output: Vec<_> = cycle.iter().copied().map(frame).collect();
            let mut worst = (0.0, f64::NEG_INFINITY);
            for k in 1..=period / 2 {
                let freq = k * rate / period;
                if freq % TONE == 0 {
                    continue; // Fundamental and intended harmonics below Nyquist.
                }
                let mut re = 0.0;
                let mut im = 0.0;
                for (i, &sample) in output.iter().enumerate() {
                    let (sin, cos) = (TAU * (k * i) as f64 / period as f64).sin_cos();
                    re += sample * cos;
                    im += sample * sin;
                }
                let scale = if 2 * k == period { 1.0 } else { 2.0 };
                let db = 20.0 * (re.hypot(im) * scale / period as f64).log10();
                if db > worst.1 {
                    worst = (freq as f64, db);
                }
            }
            println!(
                "{rate} Hz model {model}: loudest fold {:.2} dBFS at {} Hz",
                worst.1, worst.0
            );
            assert!(worst.1 < -100.0, "{rate} Hz model {model}: {worst:?}");
        }
    }
}

#[test]
fn preset_migration_supplies_old_defaults_and_preserves_new_selections() {
    let params = ComposureParams::default();
    assert!(!params.transient_preservation.value());
    assert_eq!(params.harmonic_quality.value(), HarmonicQuality::LowLatency);
    for (values, preserve, quality) in [
        (serde_json::json!({}), false, "low_latency"),
        (
            serde_json::json!({"transient_preservation":{"bool":true},"harmonic_quality":{"string":"high_quality"}}),
            true,
            "high_quality",
        ),
    ] {
        let mut state: PluginState =
            serde_json::from_value(serde_json::json!({"params":values,"fields":{}})).unwrap();
        composure::Composure::filter_state(&mut state);
        let saved = serde_json::to_value(state).unwrap();
        assert_eq!(saved["params"]["transient_preservation"]["bool"], preserve);
        assert_eq!(saved["params"]["harmonic_quality"]["string"], quality);
    }
}

#[test]
fn live_delay_growth_recovers_an_earlier_peak_and_reset_discards_it() {
    for sr in RATES {
        let mut p = ChainParams {
            transient_preservation: true,
            ..Default::default()
        };
        let (mut c, key) = chain_at_knot(sr, 12.0, p, 0.0);
        let delay = (sr * 0.05) as usize;
        for i in 0..=delay {
            if i == delay / 4 {
                // The original zero-delay peak has already passed. The new tap
                // will replay it and must recover its control history as well.
                p.lookahead_ms = 50.0;
                c.set_chain_params(p);
            }
            let x = if i == 0 { key } else { 0.0 };
            let y = c.process_sample(x, x, None).0;
            if i == delay {
                assert!((20.0 * (y / key).log10() + 12.0).abs() < 0.05);
            }
        }
        c.reset();
        c.process_sample(0.0, 0.0, None);
        assert_eq!(c.meter_target_gr_db(), 0.0);
    }
}
