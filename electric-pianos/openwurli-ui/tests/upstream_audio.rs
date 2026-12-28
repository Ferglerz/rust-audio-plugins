#[cfg(feature = "heavy-reference")]
use openwurli_dsp::CircuitMode;
use openwurli_dsp::WurliEngine;
#[cfg(not(feature = "heavy-reference"))]
#[derive(Clone, Copy, Debug)]
enum CircuitMode {
    Fast,
}

fn reference_engine(rate: f64, mode: CircuitMode) -> WurliEngine {
    #[cfg(feature = "heavy-reference")]
    {
        WurliEngine::new_with_circuit_mode(rate, mode)
    }
    #[cfg(not(feature = "heavy-reference"))]
    {
        let CircuitMode::Fast = mode;
        WurliEngine::new(rate)
    }
}

fn circuit_test(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn neutral_controls_match_upstream_v0100() {
    circuit_test(|| {
        let cases: &[(CircuitMode, u32, &[u8])] = &[
            (
                CircuitMode::Fast,
                44100,
                include_bytes!("fixtures/upstream-0.10.0/fast-44100.f32le"),
            ),
            (
                CircuitMode::Fast,
                48000,
                include_bytes!("fixtures/upstream-0.10.0/fast-48000.f32le"),
            ),
            (
                CircuitMode::Fast,
                96000,
                include_bytes!("fixtures/upstream-0.10.0/fast-96000.f32le"),
            ),
            #[cfg(feature = "heavy-reference")]
            (
                CircuitMode::Heavy,
                44100,
                include_bytes!("fixtures/upstream-0.10.0/heavy-44100.f32le"),
            ),
            #[cfg(feature = "heavy-reference")]
            (
                CircuitMode::Heavy,
                48000,
                include_bytes!("fixtures/upstream-0.10.0/heavy-48000.f32le"),
            ),
            #[cfg(feature = "heavy-reference")]
            (
                CircuitMode::Heavy,
                96000,
                include_bytes!("fixtures/upstream-0.10.0/heavy-96000.f32le"),
            ),
        ];
        for &(mode, rate, bytes) in cases {
            let mut engine = reference_engine(rate as f64, mode);
            engine.set_mlp_enabled(true);
            engine.set_speaker_character(0.65);
            engine.set_tremolo_depth(0.7);
            engine.warm_up();
            for note in [36, 60, 64, 79, 96] {
                engine.note_on(note, 0.8);
            }
            let mut actual = Vec::new();
            for block in 0..16 {
                if block == 4 {
                    engine.set_sustain(true);
                    engine.note_off(60);
                }
                if block == 8 {
                    engine.set_sustain(false);
                    engine.note_on(72, 0.5);
                }
                if block == 12 {
                    engine.note_off(36);
                    engine.note_off(96);
                }
                let mut out = [0.0; 256];
                engine.render(&mut out);
                actual.extend(out);
            }
            assert_eq!(actual.len() * 4, bytes.len());
            for (index, (actual, expected)) in actual.iter().zip(bytes.chunks_exact(4)).enumerate()
            {
                let expected = f32::from_le_bytes(expected.try_into().unwrap());
                // Allow cross-platform last-bit differences, not a changed sound model.
                assert!(
                    (actual - expected).abs() <= 1e-7 + expected.abs() * 1e-5,
                    "{mode:?} {rate} Hz sample {index}: {actual} != upstream {expected}"
                );
            }
            assert_eq!(engine.nan_guard_fires(), 0);
        }
    });
}

#[cfg(feature = "heavy-reference")]
#[test]
fn live_circuit_switch_preserves_held_notes_at_large_host_block_sizes() {
    circuit_test(|| {
        let mut engine = WurliEngine::new(44100.0);
        engine.ensure_buffer_capacity(16384);
        engine.set_sample_rate(96000.0);
        engine.note_on(60, 0.8);
        for mode in [CircuitMode::Heavy, CircuitMode::Fast] {
            engine.set_circuit_mode(mode);
            let mut audio = vec![0.0; 16384];
            engine.render(&mut audio);
            assert!(audio.iter().all(|s| s.is_finite()));
            assert!(audio.iter().any(|s| s.abs() > 1e-6));
            assert_eq!(engine.held_voice_count(), 1);
            assert_eq!(engine.circuit_mode(), mode);
            assert_eq!(engine.nan_guard_fires(), 0);
        }
        engine.note_off(60);
        assert_eq!(engine.held_voice_count(), 0);
    });
}

#[test]
fn character_controls_reach_the_v0100_audio_path() {
    circuit_test(|| {
        for mode in [
            CircuitMode::Fast,
            #[cfg(feature = "heavy-reference")]
            CircuitMode::Heavy,
        ] {
            let render = |control| {
                let mut engine = reference_engine(44100.0, mode);
                engine.set_mlp_enabled(true);
                match control {
                    1 => engine.set_hammer_hardness(2.0),
                    2 => engine.set_pickup_drive(0.5),
                    3 => engine.set_tremolo_response(2.0),
                    _ => {}
                }
                engine.note_on(60, 0.8);
                let mut audio = vec![0.0; 8192];
                for block in audio.chunks_mut(256) {
                    engine.render(block);
                }
                assert!(audio.iter().all(|s| s.is_finite()));
                audio
            };
            let neutral = render(0);
            for control in 1..=3 {
                let changed = render(control);
                let difference: f32 = neutral
                    .iter()
                    .zip(changed)
                    .map(|(a, b)| (a - b).abs())
                    .sum();
                assert!(
                    difference > 0.001,
                    "{mode:?} control {control} had no audible effect"
                );
            }
        }
    });
}

#[test]
fn native_boundaries_and_zero_velocity_do_not_steal_extended_keys() {
    circuit_test(|| {
        let mut engine = WurliEngine::new(48000.);
        engine.note_on(32, 0.7);
        engine.note_on(97, 0.7);
        assert_eq!(engine.held_voice_count(), 0);
        engine.note_on_extended(32, 0.6);
        engine.note_on(33, 0.8);
        engine.note_off(32);
        assert_eq!(engine.pressed(), (1 << 32) | (1 << 33));
        engine.note_on(33, 0.);
        assert_eq!(engine.pressed(), 1 << 32);
        engine.note_on_extended(32, 0.);
        assert_eq!(engine.pressed(), 0);
    });
}

#[cfg(not(feature = "heavy-reference"))]
#[test]
fn upstream_diagnostics_leave_the_main_output_unchanged() {
    circuit_test(|| {
        let mut dry = WurliEngine::new(48000.);
        let mut tapped = WurliEngine::new(48000.);
        tapped.set_stage_levels(true);
        tapped.set_key_tap(true);
        for engine in [&mut dry, &mut tapped] {
            engine.reset();
            engine.set_tremolo_depth(0.85);
            engine.note_on(60, 0.75);
        }
        let mut a = [0.; 2049];
        let mut b = a;
        let mut key = a;
        dry.render(&mut a);
        tapped.render_with_key(&mut b, &mut key);
        assert!(a == b);
        assert!(key.iter().any(|x| x.abs() > 1e-5));
        let levels = tapped.stage_levels();
        for stage in [levels.preamp, levels.amp] {
            assert_eq!(stage.len(), a.len());
            assert!(stage.iter().any(|&x| x > 1e-5));
            assert!(stage.iter().all(|x| x.is_finite()));
        }
    });
}

#[test]
#[ignore = "builds the complete 64-key hammer cache"]
fn shared_cache_and_live_contact_sound_identical_with_wear_and_restrikes() {
    use std::{
        sync::Arc,
        time::{Duration, Instant},
    };
    circuit_test(|| {
        let mut live = WurliEngine::new(48000.);
        let mut cached = WurliEngine::new(48000.);
        let mut peer = WurliEngine::new(48000.);
        let job = cached.use_shared_strike_cache();
        let _peer_job = peer.use_shared_strike_cache();
        let slot = cached.strike_cache_slot();
        assert!(Arc::ptr_eq(&slot, &peer.strike_cache_slot()));
        drop(job);
        let started = Instant::now();
        while slot.get().is_none() {
            assert!(started.elapsed() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(10));
        }
        for engine in [&mut live, &mut cached] {
            engine.set_age(pleasant_dsp::wear::Age::new(0.8, 1, 1));
            engine.set_sustain(true);
            engine.set_mlp_enabled(true);
            for (note, velocity) in [(33, 110), (62, 80), (83, 75), (96, 127)] {
                engine.note_on(note, velocity as f32 / 127.);
            }
        }
        assert!(!live.newest_strike_is_cached());
        assert!(cached.newest_strike_is_cached());
        for block in 0..130 {
            for engine in [&mut live, &mut cached] {
                match block {
                    1 | 45 => {
                        engine.note_off(62);
                        engine.note_on(62, 66. / 127.);
                    }
                    65 => {
                        // A different felt and off-grid velocity both require live contact.
                        engine.note_on(40, 0.813);
                        assert!(!engine.newest_strike_is_cached());
                        engine.set_hammer_hardness(1.6);
                        engine.note_on(90, 120. / 127.);
                        assert!(!engine.newest_strike_is_cached());
                    }
                    98 => engine.set_sustain(false),
                    _ => {}
                }
            }
            if block == 45 {
                assert!(cached.newest_strike_is_cached(), "repeat after handover");
            }
            let mut a = [0.; 37];
            let mut b = a;
            live.render(&mut a);
            cached.render(&mut b);
            assert_eq!(a, b, "block {block}");
        }
        assert_eq!(cached.nan_guard_fires(), 0);
    });
}
