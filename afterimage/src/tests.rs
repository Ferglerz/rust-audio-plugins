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
