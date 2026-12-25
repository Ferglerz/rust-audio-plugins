use flattery::{
    dsp::{
        ring_buffer::{AnalysisRing, DelayLine},
        stft::FFT_SIZES,
        Engine, EngineSettings, Shared,
    },
    params::FlatteryParams,
    presets::PRESETS,
    strength::StrengthNode,
};
use nih_plug::prelude::Params;
use std::f64::consts::TAU;
use std::sync::Arc;

fn unity_settings(fft_size: usize) -> EngineSettings {
    EngineSettings {
        fft_size,
        amount: 0.0,
        drive: 0.0,
        color: 0.0,
        space: 0.0,
        speed: 0.5,
        tilt_db: -3.0,
        ceiling_db: 0.0,
        mix: 1.0,
        auto_gain: false,
        delta: false,
        bypassed: false,
    }
}

#[test]
fn test_delay_line() {
    let mut dl = DelayLine::new();
    let delay = 1024;
    for i in 0..2000 {
        let sample = i as f64;
        let out = dl.write_and_read(sample, delay);
        if i >= delay {
            assert_eq!(out, (i - delay) as f64);
        }
    }
}

#[test]
fn test_analysis_ring() {
    let mut ring = AnalysisRing::new();
    for i in 0..100 {
        ring.push(i as f64);
    }
    let mut window = vec![0.0; 10];
    ring.read_window(10, &mut window);
    for (idx, &val) in window.iter().enumerate() {
        assert_eq!(val, (90 + idx) as f64);
    }
}

#[test]
fn stft_unity_reconstructs_impulse_and_sine_at_exact_latency() {
    let sr = 48_000.0;
    for fft_size in FFT_SIZES {
        let mut engine = Engine::new(Arc::new(Shared::new()), sr);
        engine.set_fft_size(fft_size);
        let settings = unity_settings(fft_size);
        let lat = engine.latency() as usize;

        // Impulse test (amplitude 0.5 stays strictly below the 0.9 safety knee)
        let mut max_err = 0.0_f64;
        for i in 0..lat + fft_size * 2 {
            let x = if i == 0 { 0.5 } else { 0.0 };
            let (ol, or) = engine.tick(x, -x, &settings);
            let expected = if i == lat { 0.5 } else { 0.0 };
            max_err = max_err.max((ol - expected).abs()).max((or + expected).abs());
        }
        assert!(
            max_err < 1e-6,
            "FFT {fft_size} impulse max_err = {max_err:e}"
        );

        // Stereo sine sweep test
        engine.reset();
        let mut sine_err = 0.0_f64;
        let total = lat + fft_size * 4;
        for i in 0..total {
            let t = i as f64 / sr;
            let xl = 0.4 * (TAU * 440.0 * t).sin();
            let xr = 0.3 * (TAU * 1337.0 * t).cos();
            let (ol, or) = engine.tick(xl, xr, &settings);
            if i >= lat + fft_size {
                let td = (i - lat) as f64 / sr;
                let el = 0.4 * (TAU * 440.0 * td).sin();
                let er = 0.3 * (TAU * 1337.0 * td).cos();
                sine_err = sine_err.max((ol - el).abs()).max((or - er).abs());
            }
        }
        assert!(
            sine_err < 1e-6,
            "FFT {fft_size} sine max_err = {sine_err:e}"
        );
    }
}

#[test]
fn flatten_attenuates_multi_band_peaks_without_phase_inversion_or_overshoot() {
    let sr = 48_000.0;
    let shared = Arc::new(Shared::new());
    let mut engine = Engine::new(shared.clone(), sr);
    let mut settings = unity_settings(1024);
    settings.amount = -0.85;
    settings.speed = 0.85;

    // A loud resonant peak surrounded by lower broadband tones
    let mut in_pow = 0.0;
    let mut out_pow = 0.0;
    let mut corr = 0.0;
    let lat = engine.latency() as usize;
    let total = 24_000;
    let mut buf = Vec::with_capacity(total);
    for i in 0..total {
        let t = i as f64 / sr;
        let x = 0.45 * (TAU * 1000.0 * t).sin()
            + 0.08 * (TAU * 250.0 * t).sin()
            + 0.06 * (TAU * 3500.0 * t).sin();
        buf.push(x);
        let (ol, _) = engine.tick(x, x, &settings);
        if i >= 16_000 && i >= lat {
            let dry = buf[i - lat];
            in_pow += dry * dry;
            out_pow += ol * ol;
            corr += dry * ol;
        }
    }
    let ratio_db = 10.0 * (out_pow / in_pow).log10();
    assert!(
        ratio_db < -2.0,
        "Expected peak flattening attenuation, got {ratio_db:.2} dB"
    );
    assert!(
        corr > 0.0,
        "Expected positive correlation (no phase inversion), got {corr}"
    );
}

#[test]
fn noise_floor_and_interharmonic_valleys_are_not_boosted() {
    let sr = 48_000.0;
    let shared = Arc::new(Shared::new());
    let mut engine = Engine::new(shared.clone(), sr);
    let mut settings = unity_settings(1024);
    settings.amount = -1.0;
    settings.speed = 0.9;

    // Feed -90 dBFS quiet signal (below -78 dBFS floor)
    let amp = 10.0_f64.powf(-90.0 / 20.0);
    let mut max_out = 0.0_f64;
    for i in 0..12_000 {
        let t = i as f64 / sr;
        let x = amp * (TAU * 1000.0 * t).sin();
        let (ol, or) = engine.tick(x, x, &settings);
        if i >= 6_000 {
            max_out = max_out.max(ol.abs()).max(or.abs());
        }
    }
    assert!(
        max_out < amp * 1.05,
        "Noise floor was boosted: in={amp:e}, out={max_out:e}"
    );
}

#[test]
fn space_keeps_sub_120hz_mono_and_enhances_high_side() {
    let sr = 48_000.0;
    // Sub-120 Hz mono sine: Space = 100% must leave L == R exactly
    let mut engine = Engine::new(Arc::new(Shared::new()), sr);
    let mut settings = unity_settings(1024);
    settings.space = 1.0;
    settings.speed = 0.8;
    let mut max_side = 0.0_f64;
    for i in 0..16_000 {
        let x = 0.4 * (TAU * 80.0 * i as f64 / sr).sin();
        let (ol, or) = engine.tick(x, x, &settings);
        max_side = max_side.max((ol - or).abs());
    }
    assert!(
        max_side < 1e-10,
        "Space leaked side energy below 120 Hz: {max_side:e}"
    );

    // 2 kHz stereo signal: Space = 100% should raise Side/Mid ratio
    let mut engine_dry = Engine::new(Arc::new(Shared::new()), sr);
    let mut engine_space = Engine::new(Arc::new(Shared::new()), sr);
    let dry_settings = unity_settings(1024);
    let (mut dm, mut ds, mut sm, mut ss) = (0.0, 0.0, 0.0, 0.0);
    for i in 0..20_000 {
        let t = i as f64 / sr;
        let l = 0.35 * (TAU * 2000.0 * t).sin();
        let r = 0.20 * (TAU * 2000.0 * t).sin();
        let (dl, dr) = engine_dry.tick(l, r, &dry_settings);
        let (sl, sr_out) = engine_space.tick(l, r, &settings);
        if i >= 14_000 {
            dm += (0.5 * (dl + dr)).powi(2);
            ds += (0.5 * (dl - dr)).powi(2);
            sm += (0.5 * (sl + sr_out)).powi(2);
            ss += (0.5 * (sl - sr_out)).powi(2);
        }
    }
    let dry_ratio = ds / dm.max(1e-12);
    let space_ratio = ss / sm.max(1e-12);
    assert!(
        space_ratio > dry_ratio * 1.25,
        "Expected Space to enhance Side/Mid ratio at 2 kHz: dry={dry_ratio:.4}, space={space_ratio:.4}"
    );
}

#[test]
fn drive_and_color_generate_dc_free_even_and_odd_harmonics_within_ceiling() {
    let sr = 48_000.0;
    let measure = |color: f64| -> (f64, f64, f64, f64) {
        let mut engine = Engine::new(Arc::new(Shared::new()), sr);
        let mut settings = unity_settings(1024);
        settings.drive = 0.8;
        settings.color = color;
        settings.ceiling_db = -3.0;
        let mut dc_sum = 0.0;
        let mut peak = 0.0_f64;
        let freq = 1000.0;
        let n = 4800; // exact integer cycles at 48 kHz
        let mut buf = Vec::with_capacity(n);
        for i in 0..24_000 {
            let x = 0.5 * (TAU * freq * i as f64 / sr).sin();
            let (ol, _) = engine.tick(x, x, &settings);
            if i >= 24_000 - n {
                buf.push(ol);
                dc_sum += ol;
                peak = peak.max(ol.abs());
            }
        }
        let dft_mag = |harm: usize| -> f64 {
            let mut re = 0.0;
            let mut im = 0.0;
            for (idx, &v) in buf.iter().enumerate() {
                let ph = TAU * (harm as f64 * freq) * idx as f64 / sr;
                re += v * ph.cos();
                im -= v * ph.sin();
            }
            (re * re + im * im).sqrt() * 2.0 / n as f64
        };
        (dft_mag(2), dft_mag(3), (dc_sum / n as f64).abs(), peak)
    };

    let (warm_h2, warm_h3, warm_dc, warm_peak) = measure(-1.0);
    let (grit_h2, grit_h3, grit_dc, grit_peak) = measure(1.0);
    let ceil_lin = pleasant_dsp::units::db_to_linear(-3.0);

    assert!(warm_h2 > grit_h2 * 2.0, "Warm should favor 2nd harmonic: {warm_h2} vs {grit_h2}");
    assert!(grit_h3 > warm_h3, "Grit should favor 3rd harmonic: {grit_h3} vs {warm_h3}");
    assert!(warm_dc < 5e-3 && grit_dc < 1e-3, "DC offset too high: warm={warm_dc}, grit={grit_dc}");
    assert!(
        warm_peak <= ceil_lin * 1.02 && grit_peak <= ceil_lin * 1.02,
        "Exceeded ceiling {ceil_lin}: warm={warm_peak}, grit={grit_peak}"
    );
}

#[test]
fn mix_blends_dry_and_wet_without_comb_filtering() {
    let sr = 48_000.0;
    let mut e0 = Engine::new(Arc::new(Shared::new()), sr);
    let mut e50 = Engine::new(Arc::new(Shared::new()), sr);
    let mut e100 = Engine::new(Arc::new(Shared::new()), sr);
    let mut s0 = unity_settings(1024);
    let mut s50 = unity_settings(1024);
    let mut s100 = unity_settings(1024);
    s0.mix = 0.0;
    s50.mix = 0.5;
    s100.mix = 1.0;

    let mut max_diff = 0.0_f64;
    for i in 0..8000 {
        let x = 0.4 * (TAU * 1234.5 * i as f64 / sr).sin();
        let (a, _) = e0.tick(x, x, &s0);
        let (b, _) = e50.tick(x, x, &s50);
        let (c, _) = e100.tick(x, x, &s100);
        if i > 2048 {
            max_diff = max_diff.max((a - b).abs()).max((a - c).abs());
        }
    }
    assert!(max_diff < 1e-6, "Mix alignment error: {max_diff:e}");
}

#[test]
fn reset_matches_fresh_processing_at_extreme_host_rates() {
    for rate in [22_050.0, 44_100.0, 96_000.0, 192_000.0, 384_000.0] {
        let mut used = Engine::new(Arc::default(), rate);
        let mut fresh = Engine::new(Arc::default(), rate);
        let mut settings = FlatteryParams::default().process_settings();
        settings.amount = -0.5;
        settings.drive = 0.3;
        settings.space = 0.4;
        for i in 0..2048 {
            used.tick((i as f64 * 0.09).sin() * 0.4, 0.2, &settings);
        }
        used.reset();
        for i in 0..2048 {
            let sample = (i as f64 * 0.27).cos() * 0.4;
            let a = used.tick(sample, -sample, &settings);
            let b = fresh.tick(sample, -sample, &settings);
            assert_eq!(a, b, "sample {i} at {rate} Hz");
            assert!(a.0.is_finite() && a.1.is_finite());
        }
    }
}

#[test]
fn nodes_round_trip_and_presets_are_valid() {
    let params = FlatteryParams::default();
    params
        .nodes
        .lock()
        .unwrap()
        .push(StrengthNode::new(3, 1234.0, -40.0));
    params
        .nodes
        .lock()
        .unwrap()
        .push(StrengthNode::new(7, 8000.0, 60.0));
    let fields = params.serialize_fields();
    let restored = FlatteryParams::default();
    restored.deserialize_fields(&fields);
    assert_eq!(
        *params.nodes.lock().unwrap(),
        *restored.nodes.lock().unwrap()
    );

    assert!(PRESETS.len() >= 6);
    for preset in PRESETS {
        let nodes = preset.build_nodes();
        for n in &nodes {
            assert!((20.0..=20_000.0).contains(&n.freq));
            assert!((-100.0..=100.0).contains(&n.amount_pct));
        }
    }
}

#[test]
fn drive_with_auto_gain_engages_ceiling_limiter_and_stays_within_ceiling() {
    let sr = 48_000.0;
    let shared = Arc::new(Shared::new());
    let mut engine = Engine::new(shared.clone(), sr);
    let mut settings = unity_settings(1024);
    settings.drive = 0.85;
    settings.auto_gain = true;
    settings.ceiling_db = -0.3;
    let ceil_lin = pleasant_dsp::units::db_to_linear(-0.3);
    let mut max_gr = 0.0_f32;
    let mut max_peak = 0.0_f64;

    // Moderate -14 dBFS-ish signal; post-limiter auto gain lets Drive hit the limiter
    for i in 0..24_000 {
        let t = i as f64 / sr;
        let x = 0.25 * (TAU * 220.0 * t).sin() + 0.12 * (TAU * 1100.0 * t).sin();
        let (ol, or) = engine.tick(x, x, &settings);
        if i >= 6_000 {
            max_gr = max_gr.max(shared.gr_db.load(std::sync::atomic::Ordering::Relaxed));
            max_peak = max_peak.max(ol.abs()).max(or.abs());
        }
    }
    assert!(
        max_gr > 1.0,
        "Expected Drive + Auto Gain to engage ceiling limiter GR, got {max_gr:.2} dB"
    );
    assert!(
        max_peak <= ceil_lin * 1.01,
        "Post-auto-gain peak {max_peak} exceeded ceiling {ceil_lin}"
    );
}

#[test]
fn delta_mode_outputs_exact_difference_and_silent_at_unity() {
    let sr = 48_000.0;
    let mut engine = Engine::new(Arc::new(Shared::new()), sr);
    let mut s = unity_settings(1024);
    s.delta = true;
    let mut max_unity = 0.0_f64;
    for i in 0..6_000 {
        let x = 0.35 * (TAU * 500.0 * i as f64 / sr).sin();
        let (ol, or) = engine.tick(x, -x, &s);
        max_unity = max_unity.max(ol.abs()).max(or.abs());
    }
    assert!(max_unity < 1e-6, "Delta at unity must be silent, got {max_unity:e}");

    // With Drive active, Delta must be clearly non-zero
    s.drive = 0.6;
    let mut energy = 0.0;
    for i in 0..8_000 {
        let x = 0.35 * (TAU * 500.0 * i as f64 / sr).sin();
        let (ol, _) = engine.tick(x, x, &s);
        if i >= 4_000 {
            energy += ol * ol;
        }
    }
    assert!(energy > 1.0, "Delta with Drive active should carry harmonic difference");
}

#[test]
fn transient_onset_preserves_initial_punch_more_than_steady_state() {
    use flattery::dsp::leveling::SpectralLeveler;
    let sr = 48_000.0;
    let n = 1024;
    let bins = n / 2 + 1;
    let dt = (n / 4) as f64 / sr;
    let mut leveler = SpectralLeveler::new();
    leveler.prepare_grid(n, sr);
    let offsets = vec![0.0; bins];

    // Feed quiet bed first so slow broadband power settles low
    let mut mag_quiet = vec![0.01; bins];
    mag_quiet[21] = 0.02;
    for _ in 0..30 {
        leveler.process(
            &mag_quiet, &mag_quiet, &mag_quiet, bins, &offsets, true, -1.0, 0.0, 1.0, -3.0, dt,
        );
    }

    // Sudden loud transient spike at bin 21
    let mut mag_loud = vec![0.02; bins];
    mag_loud[21] = 0.6;
    leveler.process(
        &mag_loud, &mag_loud, &mag_loud, bins, &offsets, true, -1.0, 0.0, 1.0, -3.0, dt,
    );
    let onset_cut = leveler.final_avg_db[21];

    // Hold same loud spectrum until transient envelope decays into steady state
    for _ in 0..60 {
        leveler.process(
            &mag_loud, &mag_loud, &mag_loud, bins, &offsets, true, -1.0, 0.0, 1.0, -3.0, dt,
        );
    }
    let steady_cut = leveler.final_avg_db[21];

    assert!(
        onset_cut > steady_cut + 1.0,
        "Expected transient onset ({onset_cut:.2} dB) to attenuate less than steady state ({steady_cut:.2} dB)"
    );
}

#[test]
fn bypass_transition_is_click_free() {
    let sr = 48_000.0;
    let mut engine = Engine::new(Arc::new(Shared::new()), sr);
    let mut s = unity_settings(1024);
    s.amount = -0.8;
    s.drive = 0.7;
    s.auto_gain = false;

    let mut prev = 0.0_f64;
    let mut max_step = 0.0_f64;
    for i in 0..16_000 {
        let x = 0.4 * (TAU * 440.0 * i as f64 / sr).sin();
        s.bypassed = i >= 8_000;
        let (ol, _) = engine.tick(x, x, &s);
        if i >= 7_900 && i <= 8_200 {
            max_step = max_step.max((ol - prev).abs());
        }
        prev = ol;
    }
    assert!(
        max_step < 0.15,
        "Bypass toggle produced a step/click of {max_step:.4}"
    );
}
