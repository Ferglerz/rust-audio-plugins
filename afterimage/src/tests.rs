use super::*;
use crate::{
    memory::nearby,
    phrase::{Bounce, Random},
};
use std::f32::consts::TAU;
const RATE: f32 = 48000.;
fn setup(rate: f32) -> Engine {
    Engine::new(rate, Arc::new(History::new(ROWS)))
}
fn tone(hz: f32, t: f32) -> f32 {
    0.22 * (TAU * hz * t).sin()
}

/// Three unevenly spaced notes from a plucked, slightly inharmonic source.
/// The second pass lets the display show history against fresh input.
pub(crate) fn phrase_input(t: f32) -> [f32; 2] {
    let mut sample = [0.; 2];
    for start in [0.05, 2.85] {
        for (offset, hz, length) in [(0., 196., 0.36), (0.44, 293.66, 0.62), (1.26, 369.99, 0.82)] {
            let age = t - start - offset;
            if !(0.0..length).contains(&age) {
                continue;
            }
            let env = (age * 95.).min(1.) * ((length - age) * 12.).min(1.) * (-1.7 * age).exp();
            let phase = TAU * hz * age + 0.16 * (TAU * 4. * age).sin();
            for (i, out) in sample.iter_mut().enumerate() {
                let mut sum = 0.;
                for h in 1..=6 {
                    let harmonic = h as f32;
                    sum +=
                        (phase * harmonic + 0.17 * i as f32 * harmonic).sin() / harmonic.powf(1.25);
                }
                *out += sum * env * 0.23;
            }
        }
    }
    sample
}

#[test]
fn held_antiphase_tone_is_one_event_and_a_reswell_is_another() {
    for rate in [44100., 96000.] {
        let mut engine = setup(rate);
        for i in 0..rate as usize {
            let x = tone(347., i as f32 / rate);
            engine.tick([x, -x], Settings::default());
        }
        assert_eq!(engine.phrase.len(), 1);
        assert!(engine
            .memory
            .tracks
            .iter()
            .any(|t| (t.hz - 347.).abs() < 2. && t.live > 0.15));
        for i in 0..(rate as usize / 2) {
            let t = i as f32 / rate;
            let amp = if t < 0.25 { 0.13 } else { 1. };
            let x = amp * tone(347., 1. + t);
            engine.tick([x, -x], Settings::default());
        }
        assert_eq!(engine.phrase.len(), 2);
    }
}
#[test]
fn brief_dip_and_overlapping_note_preserve_the_lead_gate() {
    let mut engine = setup(RATE);
    for i in 0..76800 {
        let t = i as f32 / RATE;
        let mut x = 0.;
        if t < 0.90 {
            let level = if (0.22..0.245).contains(&t) { 0.12 } else { 1. };
            x += level * tone(440., t);
        }
        if (0.40..0.65).contains(&t) {
            x += tone(730., t);
        }
        engine.tick([x; 2], Settings::default());
    }
    assert_eq!(engine.phrase.len(), 2);
    for (i, hz, seconds) in [(0, 440., 0.90), (1, 730., 0.25)] {
        let event = engine.phrase.event(i);
        let note = event.notes().iter().find(|n| nearby(n.hz, hz)).unwrap();
        let gate = note.gate as f32 / RATE;
        assert!(
            (gate - seconds).abs() < 0.05,
            "expected {seconds}s, got {gate}s"
        );
    }
}

#[test]
fn changed_chord_retains_shared_pitch_and_retires_departed_pitch() {
    let mut e = setup(RATE);
    for (chord, start) in [([220., 330.], 0.), ([330., 440.], 1.)] {
        for i in 0..RATE as usize {
            let t = start + i as f32 / RATE;
            let x = tone(chord[0], t) + tone(chord[1], t);
            e.tick([x, x], Settings::default());
        }
    }
    let weight = |hz| {
        e.memory
            .tracks
            .iter()
            .find(|t| nearby(t.hz, hz))
            .unwrap()
            .weight
    };
    assert!(weight(330.) > weight(220.) * 8.);
    assert!(weight(440.) > weight(220.) * 8.);
    assert_eq!(e.phrase.len(), 2);
}
#[test]
fn reversing_peak_strength_moves_cloud_weight_and_melody_focus() {
    let mut engine = setup(RATE);
    for (first, second) in [(1., 0.25), (0.25, 1.)] {
        for i in 0..9600 {
            let t = i as f32 / RATE;
            let x = first * tone(600., t) + second * tone(1500., t);
            engine.tick([x; 2], Settings::default());
        }
        let (strong, weak) = if first > second {
            (600., 1500.)
        } else {
            (1500., 600.)
        };
        let weight = |hz| {
            engine
                .memory
                .tracks
                .iter()
                .find(|t| nearby(t.hz, hz))
                .unwrap()
                .weight
        };
        assert!(weight(strong) > 3. * weight(weak));
        assert!(engine.memory.reply_focus(strong) > 0.95);
        assert!(engine.memory.reply_focus(weak) < 0.32);
    }
}

#[test]
fn bounce_stays_inside_circle_and_visits_both_stereo_sides() {
    let (mut b, mut rng) = (Bounce::default(), Random::default());
    let (mut left, mut right, mut changed) = (0.0_f32, 0.0_f32, false);
    for _ in 0..8000 {
        b.advance(0.01, 1., &mut rng);
        assert!(b.x.abs() <= 1. && (0.0..=1.).contains(&b.bias));
        left = left.min(b.x);
        right = right.max(b.x);
        changed |= b.bias != 0.5;
    }
    assert!(left < -0.8 && right > 0.8 && changed);
}
#[test]
fn dry_mix_is_bit_exact_and_reset_repeats_the_wet_render() {
    let mut e = setup(RATE);
    let mut wet = Vec::new();
    let settings = Settings {
        mix: 1.,
        motion: 1.,
        melody: 1.,
        ..Settings::default()
    };
    for i in 0..(RATE as usize * 2) {
        let x = phrase_input(i as f32 / RATE);
        assert_eq!(
            e.tick(
                x,
                Settings {
                    mix: 0.,
                    ..settings
                }
            )
            .map(f32::to_bits),
            x.map(f32::to_bits)
        );
    }
    let mut fresh = setup(RATE);
    for i in 0..(RATE as usize * 2) {
        wet.push(fresh.tick(phrase_input(i as f32 / RATE), settings));
    }
    e.reset();
    for (i, reference) in wet.into_iter().enumerate() {
        assert_eq!(e.tick(phrase_input(i as f32 / RATE), settings), reference);
    }
}
#[test]
fn broadband_impulse_excites_a_finite_stereo_tail_and_silence_stays_quiet() {
    let mut e = setup(RATE);
    let settings = Settings {
        decay: 2.,
        mix: 1.,
        ..Settings::default()
    };
    for _ in 0..4800 {
        assert_eq!(e.tick([0.; 2], settings), [0.; 2]);
    }
    let mut early = 0.;
    let mut late = 0.;
    let mut stereo = 0.;
    for i in 0..e.tail_samples(2.) {
        let input = if i == 0 { [0.9, 0.] } else { [0.; 2] };
        let y = e.tick(input, settings);
        assert!(y.iter().all(|s| s.is_finite() && s.abs() < 1.));
        if i < (0.031 * RATE) as u32 {
            assert_eq!(y, [0.; 2], "immediate wet impulse at sample {i}");
        }
        if i > 5000 && i < 24000 {
            early += y[1] * y[1];
            stereo += (y[0] - y[1]).abs();
        }
        if i > 6 * 48000 {
            late += y[0] * y[0] + y[1] * y[1];
        }
    }
    assert_eq!(e.phrase.len(), 0);
    assert!(early > 0.00001 && stereo > 0.05);
    assert!(late < early * 1e-10, "late {late} early {early}");
}

#[test]
fn wet_spectrum_and_display_traffic_are_independent_of_mix_and_audio() {
    use crate::analysis::{WetBands, WetSpectrum};
    let mut same = WetSpectrum::new(RATE);
    let mut opposite = WetSpectrum::new(RATE);
    for i in 0..4096 {
        let x = tone(1000., i as f32 / RATE);
        same.push([x, x]);
        opposite.push([x, -x]);
    }
    let bright = same.frame();
    let wide = opposite.frame();
    assert!(bright.0.iter().max().unwrap() > &200);
    assert!(bright.0.iter().zip(wide.0).all(|(a, b)| a.abs_diff(b) <= 1));
    opposite.reset();
    assert_eq!(opposite.frame(), WetBands::default());
    let open = Arc::new(History::new(ROWS));
    let closed = Arc::new(History::new(ROWS));
    let mut a = Engine::new(RATE, open.clone());
    let mut b = Engine::new(RATE, closed.clone());
    let dry_history = Arc::new(History::new(ROWS));
    let mut dry = Engine::new(RATE, dry_history.clone());
    let mut rows = Vec::new();
    for i in 0..72000 {
        let x = if i == 0 { [0.8, -0.8] } else { [0.; 2] };
        assert_eq!(
            a.tick(x, Settings::default()),
            b.tick(x, Settings::default())
        );
        assert_eq!(
            dry.tick(
                x,
                Settings {
                    mix: 0.,
                    ..Default::default()
                }
            ),
            x
        );
        if let Some(frame) = open.pop() {
            rows.push(frame.wet);
        }
    }
    assert_eq!(
        rows,
        std::iter::from_fn(|| closed.pop().map(|f| f.wet)).collect::<Vec<_>>()
    );
    assert_eq!(
        rows,
        std::iter::from_fn(|| dry_history.pop().map(|f| f.wet)).collect::<Vec<_>>()
    );
    assert!(rows[10].0.iter().filter(|&&l| l > 20).count() > 20);
}

#[test]
fn closed_editor_keeps_audio_identical_and_reopens_with_fresh_mono_history() {
    for rate in [22050., 192000., 384000.] {
        let history = Arc::new(History::new(ROWS));
        let mut hidden = Engine::new(rate, history.clone());
        let mut visible = setup(rate);
        hidden.mono_output = true;
        visible.mono_output = true;
        hidden.set_metering(false);
        let row = (rate / 30.).round() as usize;
        let settings = Settings {
            mix: 1.,
            ..Settings::default()
        };
        for i in 0..row * 3 {
            let input = if i == 0 {
                [f32::NAN, f32::INFINITY]
            } else {
                [tone(440., i as f32 / rate); 2]
            };
            let expected = visible.tick(input, settings);
            assert!(expected.iter().all(|v| v.is_finite()));
            assert_eq!(hidden.tick(input, settings), expected);
        }
        assert!(history.is_empty());
        hidden.set_metering(true);
        for _ in 0..row {
            hidden.tick([0.; 2], settings);
        }
        assert_eq!(history.len(), 1);
    }
}

#[test]
fn persisted_editor_scale_survives_an_instance_round_trip() {
    let source = AfterimageParams {
        editor: nih_plug_vizia::ViziaState::new_with_default_scale_factor(|| (800, 600), 1.75),
        ..Default::default()
    };
    let restored = AfterimageParams::default();
    restored.deserialize_fields(&source.serialize_fields());
    assert_eq!(restored.editor.user_scale_factor(), 1.75);
    assert_eq!(restored.serialize_fields(), source.serialize_fields());
}

fn vocal_lead_note(hz: f32, age: f32, length: f32) -> f32 {
    if !(0.0..length).contains(&age) {
        return 0.;
    }
    let env = (age / 0.025).min(1.) * ((length - age) / 0.03).min(1.);
    // 5.5 Hz vibrato (~35 cents peak-to-peak) with rich harmonic overtones.
    let phase = TAU * hz * age + 0.35 * (TAU * 5.5 * age).sin();
    let mut sum = 0.;
    for (h, weight) in [
        (1., 1.00),
        (2., 0.58),
        (3., 0.36),
        (4., 0.22),
        (5., 0.12),
        (6., 0.07),
    ] {
        sum += weight * (phase * h).sin();
    }
    0.18 * env * sum
}

fn kick_and_percussion(t: f32, rng: &mut Random) -> f32 {
    let mut out = 0.;
    // Punchy low-end kick every 0.35 s sweeping 105 Hz -> 48 Hz.
    let kick_age = t % 0.35;
    if kick_age < 0.14 {
        let env = (kick_age / 0.003).min(1.) * (-24. * kick_age).exp();
        let phase = TAU * (48. * kick_age + (105. - 48.) * (1. - (-32. * kick_age).exp()) / 32.);
        out += 0.62 * env * phase.sin();
    }
    // Broadband snare/hi-hat bursts every 0.22 s.
    let hit_age = t % 0.22;
    if hit_age < 0.055 {
        let env = (hit_age / 0.0015).min(1.) * (-45. * hit_age).exp();
        let noise = rng.unit() * 2. - 1.;
        out += 0.38 * env * noise;
    }
    out
}

#[test]
fn harmonic_vocal_melody_latches_fundamentals_without_overtone_micro_pitches() {
    let mut engine = setup(RATE);
    let settings = Settings {
        melody: 0.75,
        motion: 0.3,
        mix: 1.,
        ..Settings::default()
    };
    let melody_notes = [(0.05, 220., 0.42), (0.62, 293.66, 0.42), (1.18, 369.99, 0.46)];
    let mut max_confirmed_tracks = 0usize;
    for i in 0..(RATE * 2.4) as usize {
        let t = i as f32 / RATE;
        let x: f32 = melody_notes
            .iter()
            .map(|&(start, hz, len)| vocal_lead_note(hz, t - start, len))
            .sum();
        engine.tick([x; 2], settings);
        let active = engine
            .memory
            .tracks
            .iter()
            .filter(|track| track.weight > 0.001)
            .count();
        max_confirmed_tracks = max_confirmed_tracks.max(active);
    }
    assert_eq!(engine.phrase.len(), 3, "expected 3 melodic phrase events");
    for (idx, &(_, expected_hz, _)) in melody_notes.iter().enumerate() {
        let notes = engine.phrase.event(idx).notes();
        assert_eq!(
            notes.len(),
            1,
            "event {idx} latched stray overtone micro-pitches: {:?}",
            notes.iter().map(|n| n.hz).collect::<Vec<_>>()
        );
        assert!(
            (notes[0].hz - expected_hz).abs() < expected_hz * 0.04,
            "event {idx} latched {} Hz instead of {expected_hz} Hz",
            notes[0].hz
        );
    }
    assert!(
        max_confirmed_tracks <= 5,
        "too many simultaneous tracks ({max_confirmed_tracks}) for a monophonic vocal line"
    );
}

#[test]
fn low_end_kick_and_percussive_noise_do_not_muddy_or_steal_lead_pitch() {
    // 1. Drums & sub-bass alone should not latch stray melodic pitches.
    let mut drums_only = setup(RATE);
    let mut rng = Random::default();
    let settings = Settings {
        melody: 0.8,
        mix: 1.,
        ..Settings::default()
    };
    let mut drum_tracks = 0usize;
    for i in 0..(RATE * 1.6) as usize {
        let t = i as f32 / RATE;
        let x = kick_and_percussion(t, &mut rng);
        drums_only.tick([x; 2], settings);
        drum_tracks = drum_tracks.max(
            drums_only
                .memory
                .tracks
                .iter()
                .filter(|track| track.weight > 0.0005)
                .count(),
        );
    }
    assert_eq!(
        drum_tracks, 0,
        "kick/percussion alone should not create confirmed pitch tracks"
    );
    assert_eq!(
        drums_only.phrase.len(),
        0,
        "kick/percussion alone should not trigger melody phrase events"
    );

    // 2. A lead tone over heavy kick + snare/hi-hat still latches cleanly without sub/high stray tracks.
    let mut mixed = setup(RATE);
    let mut rng = Random::default();
    for i in 0..(RATE * 1.6) as usize {
        let t = i as f32 / RATE;
        let drums = kick_and_percussion(t, &mut rng);
        let lead = vocal_lead_note(440., t - 0.15, 0.65);
        mixed.tick([drums + lead; 2], settings);
    }
    assert!(
        mixed
            .memory
            .tracks
            .iter()
            .filter(|track| track.weight > 0.0005)
            .all(|track| (125.0..=5500.0).contains(&track.hz)),
        "found out-of-range low-end or sibilance track: {:?}",
        mixed
            .memory
            .tracks
            .iter()
            .filter(|t| t.weight > 0.0005)
            .map(|t| t.hz)
            .collect::<Vec<_>>()
    );
    assert!(
        mixed.phrase.len() >= 1
            && (0..mixed.phrase.len()).any(|i| mixed
                .phrase
                .event(i)
                .notes()
                .iter()
                .any(|n| (n.hz - 440.).abs() < 15.)),
        "lead 440 Hz failed to latch over kick and percussion"
    );
}

#[test]
fn activity_telemetry_reports_dominant_pitch_clear_and_wet_energy() {
    let history = Arc::new(History::new(ROWS));
    let mut engine = Engine::new(RATE, history.clone());
    let settings = Settings {
        clear: 0.85,
        motion: 0.6,
        melody: 0.6,
        mix: 0.5,
        ..Settings::default()
    };
    for i in 0..(RATE * 1.4) as usize {
        let x = tone(440., i as f32 / RATE);
        engine.tick([x; 2], settings);
    }
    let mut saw_pitch = false;
    let mut saw_clear = false;
    let mut saw_wet = false;
    while let Some(frame) = history.pop() {
        if (frame.activity.dominant_hz - 440.).abs() < 10. && frame.activity.active_tracks >= 1 {
            saw_pitch = true;
        }
        if frame.activity.clear > 0.1 {
            saw_clear = true;
        }
        if frame.activity.wet > 0.01 && frame.activity.tail > 0.5 {
            saw_wet = true;
        }
    }
    assert!(saw_pitch, "activity telemetry missed dominant 440 Hz pitch");
    assert!(saw_clear, "activity telemetry missed active Clear damping");
    assert!(saw_wet, "activity telemetry missed wet/tail activity");
}

#[test]
fn focus_modes_produce_distinct_lead_poly_and_full_tracking() {
    use crate::params::Focus;

    // 1. Multi-note chord with an octave and softer inner voice (C3, G3, C4, E4):
    //    Poly retains the octave and inner chord voices far better than Lead.
    let chord = [
        (130.81_f32, 0.22_f32),
        (196.00, 0.14),
        (261.63, 0.18),
        (329.63, 0.11),
    ];
    let run_chord = |focus: Focus| {
        let mut engine = setup(RATE);
        let settings = Settings {
            focus,
            melody: 0.7,
            mix: 1.,
            ..Settings::default()
        };
        for i in 0..(RATE * 0.9) as usize {
            let t = i as f32 / RATE;
            let x: f32 = chord
                .iter()
                .map(|&(hz, amp)| amp * (TAU * hz * t).sin())
                .sum();
            engine.tick([x; 2], settings);
        }
        let latched = chord
            .iter()
            .filter(|&&(hz, _)| {
                engine
                    .memory
                    .tracks
                    .iter()
                    .any(|t| t.is_confirmed() && t.weight > 0.001 && nearby(t.hz, hz))
            })
            .count();
        let octave_weight = engine
            .memory
            .tracks
            .iter()
            .find(|t| t.is_confirmed() && nearby(t.hz, 261.63))
            .map_or(0., |t| t.weight);
        (latched, octave_weight)
    };
    let (lead_chord_notes, lead_oct_w) = run_chord(Focus::Lead);
    let (poly_chord_notes, poly_oct_w) = run_chord(Focus::Poly);
    assert!(
        poly_chord_notes == 4 && poly_chord_notes > lead_chord_notes,
        "Poly should retain all 4 chord tones including octave (Poly={poly_chord_notes}, Lead={lead_chord_notes})"
    );
    assert!(
        poly_oct_w > lead_oct_w * 4. + 0.002,
        "Poly should keep C4 octave active (Poly={poly_oct_w}, Lead={lead_oct_w})"
    );

    // 2. Full-range ambient signal: low 82.4 Hz E2 + high 7400 Hz shimmer + 220 Hz with strong 2f/3f harmonics.
    //    Lead excludes <125 Hz & >5500 Hz and folds overtones; Full tracks the full spectrum openly.
    let run_wide = |focus: Focus| {
        let mut engine = setup(RATE);
        let settings = Settings {
            focus,
            melody: 0.5,
            mix: 1.,
            ..Settings::default()
        };
        for i in 0..(RATE * 0.8) as usize {
            let t = i as f32 / RATE;
            let x = 0.22 * (TAU * 82.41 * t).sin()
                + 0.20 * (TAU * 220.0 * t).sin()
                + 0.14 * (TAU * 440.0 * t).sin()
                + 0.10 * (TAU * 660.0 * t).sin()
                + 0.16 * (TAU * 7400.0 * t).sin();
            engine.tick([x; 2], settings);
        }
        let has = |hz: f32| {
            engine
                .memory
                .tracks
                .iter()
                .any(|t| t.is_confirmed() && t.weight > 0.001 && (t.hz - hz).abs() < hz * 0.05)
        };
        (has(82.41), has(7400.0), has(440.0))
    };
    let (lead_low, lead_high, lead_overtone) = run_wide(Focus::Lead);
    let (full_low, full_high, full_overtone) = run_wide(Focus::Full);
    assert!(!lead_low && !lead_high && !lead_overtone, "Lead should stay within vocal bounds and fold overtones");
    assert!(full_low && full_high && full_overtone, "Full should openly track bass ({full_low}), high shimmer ({full_high}), and overtones ({full_overtone})");
}
