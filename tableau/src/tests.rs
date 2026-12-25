use super::{engine::*, params::Controls, patch::*, waves};
use nih_plug::prelude::Params;
use std::collections::HashSet;

#[test]
fn captures_only_moves_and_inherits_later_base_edits() {
    let mut b = Bank::default();
    let mut p = b.base;
    p.knobs[RES] = 0.82;
    p.depth[0][POS_A] = 0.;
    p.depth[4][OUT] = -0.2;
    b.save(2, &p);
    assert_eq!(b.slots[2].as_ref().unwrap().edits.count(), 3);
    b.base.knobs[CUTOFF] = 0.1;
    b.base.knobs[RES] = 0.4;
    b.base.depth[0][POS_A] = 0.9;
    b.base.depth[1][POS_B] = 0.7;
    let heard = b.resolve(&p, FIRST + 2, [0.; 6]);
    assert_eq!(heard.knobs[CUTOFF], 0.1);
    assert_eq!(heard.knobs[RES], 0.82);
    assert_eq!(heard.depth[0][POS_A], 0.);
    assert_eq!(heard.depth[1][POS_B], 0.7);
    assert_eq!(heard.depth[4][OUT], -0.2);
}

#[test]
fn armed_copy_keeps_other_moves_and_leaves_source_unchanged() {
    let mut b = Bank::default();
    let mut take = b.base;
    take.knobs[OUT] = 0.3;
    let original = b.overlay(1, &b.base);
    take = b.overlay(1, &take);
    take.knobs[RELEASE] = 0.99;
    b.save(3, &take);
    let saved = b.overlay(3, &b.base);
    assert_eq!(saved.knobs[OUT], 0.3);
    assert_eq!(saved.knobs[RELEASE], 0.99);
    assert_eq!(saved.knobs[MIX], original.knobs[MIX]);
    assert_eq!(saved.depth, original.depth);
    assert_eq!(original, b.overlay(1, &b.base));
}

#[test]
fn morph_endpoints_and_overlapping_weights_include_routing() {
    let b = Bank::default();
    let live = Patch::default();
    let a = b.overlay(0, &b.base);
    let c = b.overlay(2, &b.base);
    let mix = |x, y| b.resolve(&live, FIRST, [x, 0., y, 0., 1., 0.]);
    assert_eq!(mix(0., 0.), a);
    assert_eq!(mix(0., 1.), c);
    assert_eq!(mix(1., 1.), a.lerp(&c, 0.5));
    let half = mix(0., 0.5);
    assert_eq!(half, a.lerp(&c, 0.5));
    assert!((half.depth[1][CUTOFF] - 0.1).abs() < 1e-6);
    assert_eq!(b.resolve(&live, BASE, [0.; 6]), b.base);
}

#[test]
fn host_ids_are_unique_and_scenes_round_trip_including_names() {
    assert_eq!(NAMES.into_iter().collect::<HashSet<_>>().len(), N);
    let controls = Controls::default();
    let ids: HashSet<_> = controls.param_map().into_iter().map(|p| p.0).collect();
    assert_eq!(
        ids.len(),
        7 + 4 * crate::morph::CONNECTIONS + STORED_SLOTS + N * (1 + SOURCES.len())
    );
    let mut edit = controls.working();
    edit.knobs[RELEASE] = 0.17;
    edit.knobs[CUT3] = 0.37;
    edit.knobs[CHAIN_ORDER] = 1.;
    edit.depth[0][BLEND_X] = 0.15;
    edit.depth[1][BLEND_Y] = -0.3;
    edit.depth[20][core_axes(2)[1]] = -0.53;
    edit.depth[0][DRIVE_B] = -0.4;
    controls.bank.write().save(3, &edit);
    controls.bank.write().slots[3].as_mut().unwrap().name = "Glint".into();
    controls.bank.write().base.knobs[CUTOFF] = 0.91;
    let load = Controls::default();
    load.deserialize_fields(&controls.serialize_fields());
    let bank = load.bank.read();
    assert_eq!(bank.slots[3].as_ref().unwrap().name, "Glint");
    edit.knobs[CUTOFF] = 0.91;
    assert_eq!(bank.overlay(3, &bank.base), edit);
}

#[test]
fn fade_interrupts_from_the_current_position() {
    let mut e = Engine::new(48000.);
    let mut a = Patch::default();
    let mut b = a;
    a.knobs[CUTOFF] = 0.;
    b.knobs[CUTOFF] = 1.;
    e.target(a, BASE, 0.);
    e.target(b, FIRST, 0.25);
    for _ in 0..6000 {
        e.tick();
    }
    assert!((e.frame().knobs[CUTOFF] - 0.5).abs() < 0.001);
    e.target(a, BASE, 0.25);
    e.tick();
    assert!((e.frame().knobs[CUTOFF] - 0.5).abs() < 0.001);
    for _ in 1..12000 {
        e.tick();
    }
    assert_eq!(e.frame().knobs[CUTOFF], 0.);
    assert!(!e.active());
}

#[test]
fn all_five_shapers_are_independent_and_bypass_exactly() {
    for x in [-1.25, -0.5, 0., 0.3, 0.9, 1.2] {
        assert_eq!(waves::shape(x, 0., 0.81, 0.), x);
    }
    let render = |p| {
        let mut e = Engine::new(48000.);
        e.target(p, LIVE, 0.);
        e.note_on(0, 60, 0.9, None);
        (0..4000).map(|_| e.tick()[0]).collect::<Vec<_>>()
    };
    let mut p = Patch::default();
    for k in [DRIVE_A, DRIVE_B, MIX, FILTER, AMP] {
        p.knobs[k] = 0.;
    }
    let dry = render(p);
    for k in [DRIVE_A, DRIVE_B, MIX, FILTER, AMP] {
        let mut wet = p;
        wet.knobs[k] = 0.67;
        let delta: f32 = render(wet)
            .iter()
            .zip(&dry)
            .map(|(x, y)| (x - y).abs())
            .sum();
        assert!(delta > 1., "inactive drive {k}");
    }
}

#[test]
fn pitch_stereo_note_ids_and_sustain_are_audible() {
    let mut e = Engine::new(48000.);
    let mut p = Patch::default();
    p.depth.fill([0.; N]);
    p.knobs[..5].copy_from_slice(&[0., 0.5, 0.5, 0., 1.]);
    for i in [9, DRIVE_A, MIX, ATTACK, RELEASE] {
        p.knobs[i] = 0.;
    }
    p.knobs[SUSTAIN] = 1.;
    e.target(p, LIVE, 0.);
    e.note_on(1, 69, 0.85, Some(12));
    e.note_off(1, 69, Some(10), false);
    assert_ne!(e.held(), 0);
    e.cc(1, 64, 1.);
    e.note_off(1, 69, Some(12), false);
    assert_eq!(e.held(), 0);
    for _ in 0..1000 {
        e.tick();
    }
    let mut prev = 0.;
    let mut cycles = 0;
    let mut peak = 0_f32;
    for _ in 0..24000 {
        let [l, r] = e.tick();
        if prev <= 0. && l > 0. {
            cycles += 1;
        }
        peak = peak.max(l.abs());
        assert_eq!(r, 0.);
        prev = l;
    }
    assert!((219..=221).contains(&cycles));
    assert!(peak > 0.05);
    e.cc(1, 64, 0.);
    for _ in 0..300 {
        e.tick();
    }
    assert!(!e.active());
    assert_eq!(e.tick(), [0., 0.]);
}

#[test]
fn extreme_polyphony_and_feedback_routes_stay_bounded() {
    let mut p = Patch::default();
    p.knobs.fill(1.);
    p.depth.fill([1.; N]);
    p.depth[1].fill(-1.);
    for rate in [22050., 48000., 96000.] {
        let mut e = Engine::new(rate);
        e.target(p, LIVE, 0.);
        for i in 0..28 {
            e.note_on(3, 46 + 3 * i, 1., None);
        }
        assert_eq!(e.frame().voices, POLYPHONY);
        for i in 0..8000 {
            if i == 2000 {
                e.bend(3, 0.);
                e.cc(3, 1, 0.58);
            }
            if i == 4000 {
                e.target(Patch::default(), BASE, 0.1);
            }
            assert!(e.tick().iter().all(|x| x.is_finite() && x.abs() <= 1.));
        }
        e.cc(3, 120, 0.);
        for _ in 0..2 * LATENCY + 1 {
            e.tick();
        }
        assert_eq!(e.tick(), [0.; 2]);
    }
}

use crate::morph::*;

#[test]
fn scene_sources_sum_before_clamping_and_normalize_across_slots() {
    let bank = Bank::default();
    let mut mix = Mixer::default();
    let mut routes = [Route::default(); CONNECTIONS];
    routes[connection(0, 2)].depth = scene_drop(0.);
    routes[connection(4, 5)].depth = 1.;
    mix.update(&bank, [0.; 6], routes);
    let weight = |lfo| {
        let mut values = Sources::default();
        values[0] = lfo;
        values[4] = 1.;
        mix.weights(values, None)
    };
    assert_eq!(weight(-1.), [0.; 6]);
    assert_eq!(weight(0.)[2], 0.5);
    assert_eq!(
        mix.blend(&bank.base, weight(1.)),
        bank.overlay(2, &bank.base)
    );
    routes[connection(0, 0)].depth = 1.;
    routes[connection(2, 2)] = Route {
        per_note: true,
        depth: -0.5,
        ..Route::default()
    };
    mix.update(&bank, [0., 0., 0.25, 0., 0., 0.], routes);
    let weights = mix.weights([1.; SOURCES.len()], Some([1.; SOURCES.len()]));
    assert_eq!(weights[2], 0.75);
    let weights = mix.weights([1.; SOURCES.len()], Some([0.; SOURCES.len()]));
    assert_eq!(
        mix.blend(&bank.base, weights),
        bank.overlay(0, &bank.base)
            .lerp(&bank.overlay(2, &bank.base), 0.5)
    );
    routes[connection(0, 0)].bipolar = true;
    routes[connection(0, 2)].bypass = true;
    routes[connection(2, 2)].bipolar = true;
    mix.update(&bank, [0.5, 0., 0.25, 0., 0., 0.], routes);
    assert_eq!(
        mix.weights([-0.25; SOURCES.len()], Some([0.; SOURCES.len()])),
        [0.25, 0., 0.75, 0., 0., 0.]
    );
    assert_eq!(scene_drop(0.8), -0.8);
}

#[test]
fn global_chord_gate_and_per_note_sources_follow_sustain() {
    let mut engine = Engine::new(48000.);
    let mut bank = Bank::default();
    bank.base.knobs[SUSTAIN] = 1.;
    bank.base.knobs[ATTACK] = 0.28;
    let mut routes = [Route::default(); CONNECTIONS];
    for (s, i, per_note) in [(0, 0, false), (2, 1, false), (2, 2, true), (3, 3, true)] {
        routes[connection(s, i)] = Route {
            depth: 1.,
            per_note,
            ..Route::default()
        };
    }
    engine.configure(&bank, bank.base, BASE, 0., [0.; 6], routes);
    engine.note_on(0, 52, 0.7, None);
    for _ in 0..2048 {
        engine.tick();
    }
    let before = engine.frame();
    engine.note_on(0, 64, 0.4, None);
    engine.tick();
    let f = engine.frame();
    assert_eq!(f.dots[0][0], f.dots[1][0]);
    assert!((f.weights[0] - before.weights[0]).abs() < 0.01);
    assert_eq!(f.dots[0][1], f.dots[1][1]);
    assert!(f.weights[1] > 0.1 && f.dots[0][2] > f.dots[1][2]);
    assert_eq!((f.dots[0][3], f.dots[1][3]), (0.7, 0.4));
    engine.cc(0, 64, 1.);
    for key in [52, 64] {
        engine.note_off(0, key, None, false);
    }
    for _ in 0..8192 {
        engine.tick();
    }
    let sustained = engine.frame().shared[2];
    assert!(sustained > 0.4);
    engine.cc(0, 64, 0.);
    for _ in 0..256 {
        engine.tick();
    }
    assert!(engine.frame().shared[2] < sustained);
}

#[test]
fn scene_preview_does_not_interrupt_a_cue_fade_or_change_the_saved_route() {
    let c = Controls::default();
    let mut e = Engine::new(48000.);
    let bank = c.bank.read();
    let set = |e: &mut Engine, cue, preview| {
        e.configure(
            &bank,
            bank.base,
            cue,
            0.25,
            [0., 0.2, 0., 0., 0., 0.],
            c.routes(preview),
        );
    };
    set(&mut e, BASE, None);
    e.note_on(0, 60, 0.9, None);
    set(&mut e, FIRST, None);
    for _ in 0..6000 {
        e.tick();
    }
    let previous = e.frame();
    set(&mut e, FIRST, Some(Preview::Scene(0, 2, None)));
    e.tick();
    assert!(e.frame().modulating);
    assert_ne!(e.frame().knobs, previous.knobs);
    set(&mut e, FIRST, None);
    for _ in 0..8 {
        e.tick();
    }
    assert!(!e.frame().modulating);
    assert!((e.frame().knobs[POS_A] - previous.knobs[POS_A]).abs() < 0.002);
    assert_eq!(c.routes(None), [Route::default(); CONNECTIONS]);
}

#[test]
fn full_scene_matrix_and_self_modulation_are_bounded_and_allocation_free() {
    let mut e = Engine::new(48000.);
    let mut bank = Bank::default();
    let mut extreme = bank.base;
    extreme.knobs.fill(1.);
    extreme.depth.fill([1.; N]);
    bank.save(2, &extreme);
    bank.save(3, &extreme);
    let routes = std::array::from_fn(|i| Route {
        depth: if i % 2 == 0 { 1. } else { -0.7 },
        bipolar: i % 3 == 0,
        per_note: i % 4 != 0,
        bypass: false,
    });
    pleasant_test::assert_no_allocations_or_frees(|| {
        for key in 40..56 {
            e.note_on(0, key, 0.7, None);
        }
        for block in 0..32 {
            e.configure(
                &bank,
                bank.base,
                FIRST + block % SLOTS.len(),
                0.4,
                [0.5; 6],
                routes,
            );
            for _ in 0..128 {
                assert!(e.tick().iter().all(|v| v.is_finite() && v.abs() <= 1.));
            }
            assert!(e.frame().values.iter().all(|v| (0.0..=1.0).contains(v)));
        }
    });
}

#[test]
fn velocity_can_reach_the_entire_patch_at_a_mid_block_note_on() {
    let mut engine = Engine::new(48000.);
    let bank = Bank::default();
    let mut routes = [Route::default(); CONNECTIONS];
    routes[connection(3, 2)].depth = 1.;
    engine.configure(&bank, bank.base, BASE, 0., [0.; 6], routes);
    engine.tick();
    engine.note_on(0, 57, 1., None);
    let target = bank.overlay(2, &bank.base);
    let f = engine.frame();
    assert_eq!(f.weights[2], 1.);
    assert_eq!(f.knobs, target.knobs);
    assert_eq!(f.depth, target.depth);
    assert_eq!(f.values, target.modulate(f.sources));
    engine.note_on(0, 60, 0.35, None);
    for _ in 0..8 {
        engine.tick();
    }
    let f = engine.frame();
    assert_eq!(f.dots[0][2], 0.35);
    assert_eq!(f.dots[0], f.dots[1]);
}

#[test]
fn audible_control_preview_reverts_with_no_live_edit() {
    let c = Controls::default();
    let mut e = Engine::new(48000.);
    c.update_engine(&mut e, None);
    e.note_on(0, 57, 0.8, None);
    let target = c.working().knobs[MIX];
    let mut play = |preview| {
        c.update_engine(&mut e, preview);
        for _ in 0..1024 {
            e.tick();
        }
        e.frame().values[MIX]
    };
    assert!((play(Some(Preview::Sound(3, MIX, None))) - target - 0.8 * SOUND_DROP).abs() < 1e-5);
    assert!((play(None) - target).abs() < 1e-5);
    assert_eq!(c.working().depth[3][MIX], 0.);
}

#[test]
fn modulation_curves_timing_and_depth_maps() {
    use crate::modulation::*;
    let mut l = Lfo::default();
    let i = l.insert(0.125, -0.75).unwrap();
    assert_eq!(l.sample(0.125, 0.), -0.75);
    l.points[i].bend = 1.;
    assert!(l.sample(0.1875, 0.) < 0.);
    l.move_point(i, 0.99, 3.);
    assert!(l.points[i].x < l.points[i + 1].x);
    assert_eq!(l.points[i].y, 1.);
    l.remove(i);
    assert_eq!(l.nodes().len(), 5);
    l.division = 4;
    assert_eq!(l.hz(0., 120., 60), 2.);
    l.keytrack = true;
    assert_eq!(l.hz(0.8, 90., 72), 3.);
    l.mode = 2;
    let mut phase = 0.9;
    l.advance(&mut phase, 0.3);
    assert_eq!(phase, 1.);
    let mut d = Design::default();
    d.cycle(9, MIX, false);
    let mut patch = Patch::default();
    patch.depth[9][MIX] = 1.;
    let mut src = Sources::default();
    src[9] = 0.5;
    assert_eq!(
        d.modulate(&patch, (&src).into())[MIX],
        patch.knobs[MIX] + 0.25
    );
    for mode in 0..MAPS.len() as u8 {
        assert_eq!(remap(mode, -1.), -1.);
        assert_eq!(remap(mode, 0.), 0.);
        assert_eq!(remap(mode, 1.), 1.);
    }
}

#[test]
fn all_new_sources_reach_every_scene_and_sound_route() {
    let mut b = Bank::default();
    let mut p = b.base;
    p.knobs[ENV2] = 0.6;
    p.depth[11][ENV2] = 0.3;
    b.save(2, &p);
    b.save(3, &p);
    assert_eq!(b.overlay(2, &b.base), p);
    let mut engine = Engine::new(48000.);
    for s in 5..SOURCES.len() {
        if matches!(s, STRIKE_SOURCE | MAIN_MOD | AUX_MOD) {
            continue;
        }
        for i in 0..SLOTS.len() {
            let mut routes = [Route::default(); CONNECTIONS];
            routes[connection(s, i)] = Route {
                depth: 1.,
                per_note: i % 2 == 1,
                ..Default::default()
            };
            engine.reset();
            engine.settings.macros = [0.65; 4];
            engine.configure(&b, b.base, BASE, 0., [0.; 6], routes);
            engine.note_on(0, 57, 0.8, None);
            engine.pressure(0, 0.6);
            engine.cc(0, 74, 0.5);
            for _ in 0..1600 {
                engine.tick();
            }
            let frame = engine.frame();
            let n = if i % 2 == 1 {
                frame.sources[s]
            } else {
                frame.shared[s]
            };
            let n = if is_lfo(s) { (1. + n) * 0.5 } else { n };
            assert!(n > 0. && n <= 1.);
            assert_eq!(frame.weights[i], n);
            assert_eq!(pair(connection(s, i)), (s, i));
            let mut sound = b.base;
            sound.depth[s][OUT] = -0.5;
            assert!(sound.modulate(frame.sources)[OUT] < b.base.knobs[OUT]);
        }
    }
}

#[test]
fn extra_envelopes_have_distinct_timing_gates_and_pedal_release() {
    let mut e = Engine::new(48000.);
    let mut b = Bank::default();
    b.base.knobs[32] = 0.01;
    b.base.knobs[35] = 0.05;
    b.base.knobs[36] = 0.8;
    e.configure(
        &b,
        b.base,
        BASE,
        0.,
        [0.; 6],
        [Route::default(); CONNECTIONS],
    );
    e.note_on(0, 50, 1., None);
    for _ in 0..512 {
        e.tick();
    }
    let f = e.frame();
    assert!(f.sources[5] > 0.7 && f.sources[6] < 0.1);
    e.note_on(0, 62, 1., None);
    e.tick();
    let f = e.frame();
    assert!(f.shared[5] > 0.7 && f.sources[5] == 0.);
    e.cc(0, 64, 1.);
    for note in [50, 62] {
        e.note_off(0, note, None, false);
    }
    for _ in 0..400 {
        e.tick();
    }
    assert!(e.frame().sources[5] > 0.6);
    e.cc(0, 64, 0.);
    for _ in 0..400 {
        e.tick();
    }
    assert_eq!(e.frame().sources[5], 0.);
    assert_eq!(e.frame().shared[5], 0.);
}

#[test]
fn stereo_phase_changes_right_lane_and_keeps_left_exact() {
    let render = |offset| {
        let mut e = Engine::new(48000.);
        let b = Bank::default();
        let mut routes = [Route::default(); CONNECTIONS];
        routes[connection(0, 2)].depth = 1.;
        e.settings.design.lfos[0].stereo = offset;
        e.configure(&b, b.base, BASE, 0., [0.; 6], routes);
        e.note_on(0, 60, 1., None);
        let mut data = [[0.; 2]; 2048];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for pair in &mut data {
                *pair = e.tick();
            }
        });
        data
    };
    let a = render(0);
    let b = render(2);
    assert!(a.iter().zip(b).all(|(x, y)| x[0] == y[0]));
    assert!(a.iter().zip(b).any(|(x, y)| (x[1] - y[1]).abs() > 0.001));
}

#[test]
fn oscillator_c_unison_and_warps_are_independent() {
    let mut p = Patch::default();
    p.knobs[4] = 0.;
    p.knobs[9] = 0.;
    p.depth.fill([0.; N]);
    let render = |p: Patch| {
        let mut e = Engine::new(48000.);
        e.target(p, LIVE, 0.);
        e.note_on(0, 57, 1., None);
        (0..4096).map(|_| e.tick()).collect::<Vec<_>>()
    };
    assert!(render(p).iter().all(|s| s == &[0.; 2]));
    p.knobs[POS_C + 4] = 0.75;
    let c = render(p);
    assert!(c.iter().any(|s| s[0].abs() > 0.01));
    for key in [DRIVE_C, stack(2), stack(2) + 3, stack(2) + 4] {
        let mut edited = p;
        edited.knobs[key] = 0.75;
        let data = render(edited);
        assert!(
            data.iter()
                .zip(&c)
                .any(|(x, y)| (x[0] - y[0]).abs() > 0.005),
            "unchanged {key}"
        );
        if key == stack(2) {
            assert!(data.iter().any(|s| (s[0] - s[1]).abs() > 0.01));
        }
    }
    let mut b = Bank::default();
    p.depth[6][stack(2) + 3] = 0.43;
    p.knobs[grain(2)] = 0.3;
    b.save(3, &p);
    assert_eq!(b.overlay(3, &b.base), p);
}

#[test]
fn pcm_import_loop_pitch_and_table_persistence() {
    use crate::assets::*;
    let path = std::env::temp_dir().join(format!("tableau-{}-sample.wav", std::process::id()));
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: 48000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::create(&path, spec).unwrap();
    for i in 0..512 {
        let y = ((i as f32 * std::f32::consts::TAU / 256.).sin() * 22000.) as i16;
        wav.write_sample(y).unwrap();
        wav.write_sample(-y).unwrap();
    }
    wav.finalize().unwrap();
    let mut clip = Clip::read(&path).unwrap();
    let mut lib = Library::default();
    lib.clips[0] = Some(Clip::read(&path).unwrap().into());
    std::fs::remove_file(path).unwrap();
    lib.engines[0] = Kind::Sample;
    let mut player = crate::generators::Generator::default();
    let mut k = Patch::default().knobs;
    let step = |player: &mut crate::generators::Generator, k: &[f32; N], hz| {
        player.tick::<2>(0, &lib, k, hz, 48000., [1., 0., 0., 0., 0., 0., 0., 0.])
    };
    for _ in 0..32 {
        step(&mut player, &k, 523.2512);
    }
    let [l, r] = step(&mut player, &k, 523.2512);
    assert!(l > 0.4 && r < -0.4);
    for _ in 0..240 {
        step(&mut player, &k, 523.2512);
    }
    assert_eq!(step(&mut player, &k, 523.2512), [0.; 2]);
    k[PLAYBACK] = 1.;
    let mut looped = crate::generators::Generator::default();
    for _ in 0..576 {
        step(&mut looped, &k, 261.6256);
    }
    assert!(step(&mut looped, &k, 261.6256)[0] > 0.4);
    for frame in &mut clip.pcm {
        frame[1] = frame[0];
    }
    let drawing = Drawing::from_clip(&clip, 256);
    let mut library = lib;
    library.clips[0] = Some(clip.into());
    library.tables[2] = Some(std::sync::Arc::new(drawing.try_into().unwrap()));
    let restored: Library =
        serde_json::from_str(&serde_json::to_string(&library).unwrap()).unwrap();
    assert_eq!(
        library.clips[0].as_ref().unwrap().pcm,
        restored.clips[0].as_ref().unwrap().pcm
    );
    assert!(restored.preview(2, 0.4, 0.25, 0., 0.) > 0.98);
    let mut p = Patch::default();
    p.knobs[4] = 0.;
    p.knobs[9] = 0.;
    p.knobs[4] = 0.8;
    p.knobs[PLAYBACK] = 1.;
    p.knobs[SEND] = 0.;
    p.knobs[SEND + 4] = 1.;
    p.knobs[MODEL + 1] = 0.33;
    p.knobs[DRIVE2] = 0.25;
    let mut e = Engine::new(48000.);
    e.target(p, LIVE, 0.);
    e.note_on(0, 60, 0.9, None);
    let mut peak = 0f32;
    pleasant_test::assert_no_allocations_or_frees(|| {
        for _ in 0..6000 {
            peak = peak.max(e.tick_with(&restored)[0].abs());
        }
    });
    assert!(peak > 0.01);
}

#[test]
fn oscillator_schema_rejects_earlier_patches() {
    let mut v = serde_json::to_value(Bank::default()).unwrap();
    v["base"]["knobs"].as_array_mut().unwrap().truncate(366);
    assert!(serde_json::from_value::<Bank>(v).is_err());
    for (n, key) in DESTINATIONS.into_iter().enumerate() {
        assert_eq!(CHANNEL[key], n)
    }
}
#[test]
fn compact_mixing_matches_full_matrix_through_fades_and_overlaps() {
    let mut b = Bank::default();
    let mut m = Mixer::default();
    let mut routes = [Route::default(); CONNECTIONS];
    routes[connection(5, 3)] = Route {
        per_note: true,
        depth: 1.,
        ..Default::default()
    };
    let mut design = crate::modulation::Design::default();
    design.cycle(0, POS_A, false);
    let mut start = b.base;
    start.depth[1][69] = 0.84;
    let mut end = b.overlay(1, &b.base);
    end.depth[10][CUTOFF] = -0.75;
    for dense in [false, true] {
        if dense {
            b.base.depth.fill([0.1; N]);
        }
        m.update(&b, [0.; 6], routes);
        let mut routing = SoundRoutes::default();
        routing.collect(&m, &start, &end);
        for step in 0..=32 {
            let t = step as f32 / 32.;
            let cue = start.lerp(&end, t);
            let sources = std::array::from_fn(|s| if s < 2 { 2. * t - 1. } else { t });
            for weights in [[t, 0., 0., 0., 0., 0.], [t, 1. - t, 0.6, 0.8, 0., 0.]] {
                let mixed = m.blend(&cue, weights);
                assert_eq!(
                    routing.apply_shared(&mixed, (&sources).into(), &design),
                    design.modulate(&mixed, (&sources).into())
                );
                assert_eq!(
                    routing.target(&m, &cue, weights, (&sources).into(), &design),
                    design.modulate(&m.blend(&cue, weights), (&sources).into())
                );
            }
        }
    }
}

#[test]
fn oscillator_sends_and_filter_scene_moves_are_independent() {
    let mut bank = Bank::default();
    let mut p = bank.base;
    for (filter, &send) in FILTER_SENDS.iter().enumerate() {
        for osc in 0..3 {
            assert_eq!(p.knobs[send + osc], if filter == osc { 1. } else { 0. });
        }
    }
    p.depth.fill([0.; N]);
    p.knobs[SEND..FX].fill(0.);
    p.knobs[SEND3..CHAIN_ORDER].fill(0.);
    for key in POSITIONS {
        p.knobs[key + 4] = 0.6;
    }
    p.knobs[CUT2] = 0.36;
    p.knobs[TRACK + 1] = 1.;
    p.knobs[MODEL + 1] = 1. / 3.;
    let render = |p| {
        let mut e = Engine::new(48000.);
        e.target(p, LIVE, 0.);
        e.note_on(0, 62, 1., None);
        (0..2048).map(|_| e.tick()).collect::<Vec<_>>()
    };
    assert!(render(p).iter().all(|&x| x == [0.; 2]));
    for i in 0..3 {
        let mut solo = p;
        solo.knobs[SEND + i] = 1.;
        let f1 = render(solo);
        solo.knobs[SEND + i] = 0.;
        solo.knobs[SEND + 4 + i] = 1.;
        let f2 = render(solo);
        solo.knobs[SEND + 4 + i] = 0.;
        solo.knobs[SEND3 + i] = 1.;
        solo.knobs[CUT3] = 0.22;
        let f3 = render(solo);
        assert_ne!(f1, f2);
        assert_ne!(f3, f1);
        assert_ne!(f3, f2);
        for data in [f1, f2, f3] {
            assert!(data.iter().any(|x| x[0].abs() > 0.001));
        }
    }
    p.knobs[SEND] = 1.;
    p.knobs[SERIES] = 0.8;
    p.depth[12][SEND + 7] = 0.42;
    p.depth[0][CUT2] = 0.25;
    bank.save(3, &p);
    let saved: Bank = serde_json::from_str(&serde_json::to_string(&bank).unwrap()).unwrap();
    assert_eq!(saved.overlay(3, &saved.base), p);
}

#[test]
fn enabling_and_disabling_unrouted_stereo_lfo_preserves_filter_history() {
    let render = |offset| {
        let mut e = Engine::new(48000.);
        let mut b = Bank::default();
        b.base.depth.fill([0.; N]);
        b.base.knobs[SERIES] = 0.5;
        b.base.knobs[SEND + 4] = 0.3;
        b.base.knobs[MODEL + 1] = 1. / 3.;
        let mut data = [[0.; 2]; 3072];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for (i, part) in data.chunks_mut(1024).enumerate() {
                e.settings.design.lfos[0].stereo = if i == 1 { offset } else { 0 };
                e.configure(
                    &b,
                    b.base,
                    BASE,
                    0.,
                    [0.; 6],
                    [Route::default(); CONNECTIONS],
                );
                if i == 0 {
                    e.note_on(0, 60, 1., None);
                }
                for x in part {
                    *x = e.tick();
                }
            }
        });
        data
    };
    let a = render(0);
    let b = render(2);
    assert!(a == b);
}

#[test]
fn effects_follow_scene_weights_and_keep_playing_after_note_off() {
    let mut b = Bank::default();
    let d = effect(crate::effects::DELAY);
    b.base.knobs[RELEASE] = 0.;
    b.base.knobs[ATTACK] = 0.;
    let mut wet = b.base;
    wet.knobs[d] = 0.47;
    wet.knobs[d + 1] = 0.1;
    wet.knobs[d + 5] = 1.;
    wet.knobs[d + 6] = 1.;
    wet.depth[9][d + 1] = 0.5;
    b.save(3, &wet);
    let mut e = Engine::new(48000.);
    e.settings.macros[0] = 0.4;
    let mut routes = [Route::default(); CONNECTIONS];
    routes[connection(3, 3)] = Route {
        per_note: true,
        depth: 1.,
        ..Default::default()
    };
    e.configure(&b, b.base, BASE, 0., [0.; 6], routes);
    e.note_on(0, 52, 0.5, None);
    for _ in 0..100 {
        e.tick();
    }
    assert!((e.frame().values[d + 6] - 0.5).abs() < 1e-5);
    e.note_on(0, 60, 1., None);
    for _ in 0..900 {
        e.tick();
    }
    let f = e.frame();
    assert_eq!(f.values[d + 6], 1.);
    assert!((f.values[d + 1] - 0.3).abs() < 1e-5);
    // Cue the same delay so that it stays on when the per-note route releases.
    e.configure(&b, b.base, FIRST + 3, 0., [0.; 6], routes);
    e.note_off(0, 52, None, false);
    e.note_off(0, 60, None, false);
    let mut peak = 0f32;
    pleasant_test::assert_no_allocations_or_frees(|| {
        for i in 0..9500 {
            let y = e.tick();
            if i == 1200 {
                assert_eq!(e.frame().voices, 0);
                assert!(e.active());
            }
            if i > 3000 {
                peak = peak.max(y[0].abs());
            }
        }
    });
    assert!(peak > 0.001);
    e.reset();
    assert!(!e.active());
    assert_eq!(e.tick(), [0.; 2]);
}

#[test]
fn independent_mpe_expression_pitch_and_master_pedal() {
    use crate::performance::*;
    let mut e = Engine::new(48000.);
    let b = Bank::default();
    e.set_performance(
        Setup {
            zone: Zone::Lower,
            ..Default::default()
        }
        .performance(),
    );
    let mut routes = [Route::default(); CONNECTIONS];
    for (s, i) in [(PRESSURE, 0), (SLIDE, 1)] {
        routes[connection(s, i)] = Route {
            depth: 1.,
            per_note: true,
            ..Default::default()
        };
    }
    e.configure(&b, b.base, BASE, 0., [0.; 6], routes);
    e.note_on(1, 58, 0.9, Some(10));
    e.note_on(2, 60, 0.7, Some(11));
    e.pressure(1, 0.66);
    e.cc(2, 74, 0.35);
    e.bend(0, 1.);
    e.bend(2, 0.75);
    for _ in 0..64 {
        e.tick();
    }
    let f = e.frame();
    assert_eq!(f.note, 86.);
    assert_eq!(&f.dots[0][..2], &[0.66, 0.]);
    assert_eq!(&f.dots[1][..2], &[0., 0.35]);
    e.expression(2, 60, Some(11), Expression::Pressure(0.4));
    e.expression(2, 60, Some(11), Expression::Slide(0.8));
    e.expression(2, 60, Some(11), Expression::Pitch(-0.5));
    e.expression(2, 60, Some(10), Expression::Pressure(0.9));
    for _ in 0..16 {
        e.tick();
    }
    assert_eq!(e.frame().note, 85.5);
    assert_eq!(&e.frame().dots[1][..2], &[0.4, 0.8]);
    e.cc(0, 64, 1.);
    e.note_off(1, 58, None, false);
    e.note_off(2, 60, None, false);
    for _ in 0..48000 {
        e.tick();
    }
    assert_eq!(e.frame().voices, 2);
    // The first note has morphed toward Aurora's longer release.
    let patch = b.resolve(&b.base, BASE, e.frame().dots[0]);
    let release = (seconds(patch.knobs[RELEASE]) * 48000.) as usize;
    e.cc(0, 64, 0.);
    for _ in 0..release / 2 {
        e.tick();
    }
    assert_eq!(e.frame().voices, 1);
    for _ in 0..release / 2 + 512 {
        e.tick();
    }
    assert!(!e.active());
}

#[test]
fn independent_mpe_channel_reuse_keeps_the_right_expression_through_release() {
    use crate::performance::*;
    for zone in [Zone::Lower, Zone::Upper] {
        let master = zone.master().unwrap() as u8;
        for (takeover, pitch, pressure, slide) in [
            (Takeover::Follow, 38., 0.2, 0.9),
            (Takeover::OnReuse, 62., 0.5, 0.4),
            (Takeover::OnRelease, 86., 0.7, 0.25),
        ] {
            let mut e = Engine::new(48000.);
            e.set_performance(
                Setup {
                    zone,
                    takeover,
                    ..Default::default()
                }
                .performance(),
            );
            let mut p = Patch::default();
            p.knobs[RELEASE] = 0.6;
            e.settings.design.lfos[0].stereo = 2;
            p.depth[0][CUTOFF] = 0.2;
            e.target(p, LIVE, 0.);
            let advance = |e: &mut Engine| {
                for _ in 0..64 {
                    e.tick();
                }
                e.frame()
            };
            e.note_on(2, 60, 0.9, Some(10));
            e.pressure(2, 0.7);
            e.cc(2, 74, 0.25);
            e.bend(2, 0.75);
            e.cc(master, 64, 1.);
            assert_eq!(advance(&mut e).note, 84.);
            e.note_off(2, 60, Some(10), false);
            e.pressure(2, 0.5);
            e.cc(2, 74, 0.4);
            e.bend(2, 0.5);
            let held = u8::from(takeover == Takeover::OnRelease);
            assert_eq!(advance(&mut e).channel_voices[2], [1 - held, held]);

            e.note_on(2, 62, 0.8, Some(11));
            e.pressure(2, 0.2);
            e.cc(2, 74, 0.9);
            e.bend(2, 0.25);
            e.bend(master, 1.);
            let f = advance(&mut e);
            let held = u8::from(takeover != Takeover::Follow);
            assert_eq!(f.channel_voices[2], [2 - held, held]);
            assert_eq!(
                (f.note, f.sources[PRESSURE], f.sources[SLIDE]),
                (40., 0.2, 0.9)
            );

            // Remove the new note so the monitor shows the sustained one.
            e.note_off(2, 62, Some(11), true);
            for pedal in [1., 0.] {
                e.cc(master, 64, pedal);
                let tail = advance(&mut e);
                assert_eq!(tail.channel_voices[2], [1 - held, held]);
                assert_eq!(
                    (tail.note, tail.sources[PRESSURE], tail.sources[SLIDE]),
                    (pitch, pressure, slide),
                    "{zone:?} {takeover:?} pedal {pedal}"
                );
            }
            e.cc(2, 121, 0.);
            let f = advance(&mut e);
            assert_eq!(f.channel_voices[2], [1, 0]);
            assert_eq!(
                (f.note, f.sources[PRESSURE], f.sources[SLIDE]),
                (62., 0., 0.)
            );
        }
    }
}

#[test]
fn independent_mpe_takeover_requires_current_settings() {
    use crate::performance::*;
    let mut old = serde_json::to_value(Setup::default()).unwrap();
    old.as_object_mut().unwrap().remove("takeover");
    assert!(serde_json::from_value::<Setup>(old).is_err());
    let mut e = Engine::new(48000.);
    e.set_performance(
        Setup {
            takeover: Takeover::OnRelease,
            ..Default::default()
        }
        .performance(),
    );
    e.target(Patch::default(), LIVE, 0.);
    e.note_on(2, 62, 0.8, None);
    e.cc(2, 64, 1.);
    e.note_off(2, 62, None, false);
    e.note_on(2, 66, 0.8, None);
    assert_eq!(e.frame().channel_voices[2], [2, 0]);
}

#[test]
fn legato_glide_return_and_mono_retrigger() {
    use crate::performance::*;
    let mut e = Engine::new(48000.);
    let mut p = Patch::default();
    p.knobs[GLIDE] = 0.25;
    p.knobs[ATTACK] = 0.32;
    for mode in [Mode::Legato, Mode::Mono] {
        e.reset();
        e.set_performance(
            Setup {
                mode,
                ..Default::default()
            }
            .performance(),
        );
        e.target(p, LIVE, 0.);
        pleasant_test::assert_no_allocations_or_frees(|| {
            e.note_on(0, 60, 0.9, None);
            for _ in 0..4096 {
                e.tick();
            }
            e.note_on(0, 72, 0.8, None);
            for _ in 0..32 {
                e.tick();
            }
            assert_eq!(e.frame().voices, 1);
            assert_eq!(e.frame().sources[2] > 0.5, mode == Mode::Legato);
            for _ in 32..3000 {
                e.tick();
            }
            assert!((e.frame().note - 66.).abs() < 0.03);
            for _ in 0..3200 {
                e.tick();
            }
            assert_eq!(e.frame().note, 72.);
            e.note_off(0, 72, None, false);
            for _ in 0..6500 {
                e.tick();
            }
            assert_eq!(e.frame().note, 60.);
            assert_eq!(e.held(), 1 << 60);
        });
    }
}

#[test]
fn scala_ratios_cents_and_negative_intervals() {
    use crate::performance::*;
    let scale =
        Scale::parse("\u{feff}! example.scl\nTwo notes\n2\n700.0  fifth\n2/1 ! octave").unwrap();
    assert_eq!(scale.name, "Two notes");
    let p = Setup {
        scale: Some(scale),
        ..Default::default()
    }
    .performance();
    assert_eq!(p.offsets[69], 0.);
    assert_eq!(p.offsets[70], 6.);
    assert_eq!(p.offsets[68], -4.);
    assert_eq!(p.offsets[71], 10.);
    for invalid in [
        "",
        "X\n0",
        "X\n2\n3/2",
        "X\n1\n2/0",
        "X\n1\n0.0",
        "X\n2\n2/1\n3/2",
    ] {
        assert!(Scale::parse(invalid).is_err());
    }
    let mut e = Engine::new(48000.);
    e.set_performance(p);
    e.target(Patch::default(), LIVE, 0.);
    e.note_on(0, 70, 1., None);
    e.tick();
    assert_eq!(e.frame().note, 76.);
}

#[test]
fn portable_preset_and_saved_sources_round_trip() {
    use crate::{assets::*, performance::*, program::*};
    let folder = std::env::temp_dir().join(format!(
        "tableau-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut p = Box::new(Program::shipped(5));
    p.live.depth[SLIDE][GLIDE] = 0.42;
    p.bank.save(3, &p.live);
    p.design.cycle(PRESSURE, GLIDE, false);
    p.setup.scale = Some(Scale::parse("Scale\n2\n3/2\n2/1").unwrap());
    p.library.clips[0] = Some(
        Clip {
            analysis: Default::default(),
            name: "Tone".into(),
            rate: 44100,
            pcm: vec![[2, 3], [4, 5]],
        }
        .into(),
    );
    p.library.tables[1] = Some(Custom::try_from(Drawing::factory(1)).unwrap().into());
    let path = p.save(&folder, "My patch").unwrap();
    let mut updated = Box::new((*p).clone());
    updated.live.knobs[CUTOFF] = 0.77;
    assert_eq!(updated.save(&folder, "My patch").unwrap(), path);
    assert!((Program::load(&path).unwrap().live.knobs[CUTOFF] - 0.77).abs() < 1e-6);
    assert_eq!(p.save(&folder, "My patch").unwrap(), path);
    assert!(p.save(&folder, "../patch").is_err());
    assert_eq!(list(&folder).unwrap(), vec![path.clone()]);
    let loaded = Program::load(&path).unwrap();
    p.setup.name = "My patch".into();
    assert!(serde_json::to_vec(&loaded).unwrap() == serde_json::to_vec(&p).unwrap());
    std::fs::write(&path, "{}").unwrap();
    assert!(Program::load(&path).is_err());
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(folder).unwrap();
}

#[test]
fn multi_segment_hold_loop_and_early_release() {
    use crate::modulation::*;
    let mut settings = Settings::default();
    settings.design.curves.shapes[2].division = 5;
    settings.design.curves.shapes[3].division = 5;
    settings.design.curves.shapes[3].mode = 1;
    let k = Patch::default().knobs;
    let mut gen = Extra::start(0);
    let read = |gen: &Extra| {
        let mut out = [0.; SOURCES.len()];
        gen.write(&mut out, [0.; 4]);
        out[17]
    };
    for _ in 0..100 {
        gen.advance(0.01, &k, &settings, 60);
    }
    assert_eq!(gen.phases[2], 0.68);
    assert!((0.12..0.68).contains(&gen.phases[3]));
    assert!((read(&gen) - 0.675).abs() < 1e-5);
    let mut early = Extra::start(1);
    early.advance(0.06, &k, &settings, 60);
    let start = read(&early);
    early.release();
    early.advance(0.0001, &k, &settings, 60);
    assert!((read(&early) - start).abs() < 0.001);
    early.advance(0.4, &k, &settings, 60);
    assert_eq!(read(&early), 0.);
}

#[test]
fn via_scales_signed_depth_in_dense_and_sparse_paths() {
    use crate::{modulation::*, morph::*};
    let mut p = Patch::default();
    p.depth[15][RES] = -0.2;
    let mut design = Design::default();
    let mut src = Sources::default();
    src[15] = 1.;
    src[9] = 0.5;
    *design.modifiers.get_mut(15, RES) = 10;
    let mixer = Mixer::default();
    let mut routes = SoundRoutes::default();
    routes.collect(&mixer, &p, &p);
    for muted in [false, true] {
        if muted {
            *design.modifiers.get_mut(15, RES) |= MUTE;
        }
        let values = design.modulate(&p, (&src).into());
        assert_eq!(values[RES], p.knobs[RES] - if muted { 0. } else { 0.1 });
        assert_eq!(routes.apply_shared(&p, (&src).into(), &design), values);
        assert_eq!(
            routes.target(&mixer, &p, [0.; 6], (&src).into(), &design),
            values
        );
    }
}

#[test]
fn fast_clock_tracks_oversampled_time_and_restores_base() {
    let mut settings = crate::modulation::Settings::default();
    let mut fast = crate::audio_rate::Fast::default();
    let mut p = Patch::default();
    p.knobs[AUDIO] = 0.5;
    p.knobs[RATE_1 + 1] = 0.;
    p.knobs[CROSS] = 0.5;
    p.depth[0][CROSS] = 0.4;
    *settings.design.modifiers.get_mut(0, CROSS) = 10;
    let mut sources = [0.; SOURCES.len()];
    sources[9] = 0.5;
    let mut k = p.knobs;
    fast.prepare(&p, (&sources).into(), &settings, &mut k, 96000.);
    for i in 0..600 {
        fast.apply(&mut k, &settings, false, 0., 0.);
        let expected = 0.5 + 0.2 * (i as f32 * std::f32::consts::TAU * 320. / 96000.).sin();
        assert!(
            (k[CROSS] - expected).abs() < 1e-5,
            "{} vs {}",
            k[CROSS],
            expected
        );
        fast.restore(&mut k);
        assert_eq!(k, p.knobs);
    }
}
#[test]
fn full_unison_feedback_is_bounded_without_allocations() {
    let mut e = Engine::new(48000.);
    let mut p = Patch::default();
    p.knobs[CROSS..TONE].fill(1.);
    for i in 0..3 {
        p.knobs[stack(i)] = 1.;
        assert_eq!(voice_count(i, &p.knobs), 16);
        p.depth[i % 2][cross(i)] = 1.;
    }
    e.target(p, LIVE, 0.);
    pleasant_test::assert_no_allocations_or_frees(|| {
        for note in [12, 60, 120] {
            e.note_on(0, note, 1., None);
        }
        let mut peak = 0f32;
        for _ in 0..2048 {
            for x in e.tick() {
                assert!(x.abs() <= 1.);
                peak = peak.max(x.abs());
            }
        }
        assert!(peak > 0.001);
    });
}

#[test]
fn studio_filter_families_and_feedback_remain_finite() {
    use crate::filters::*;
    let mut mem = Memory::default();
    let mut p = Patch::default();
    let k = &mut p.knobs;
    let mut energies = Vec::new();
    for model in 1..13 {
        let mut rack = Rack::default();
        mem.reset();
        k[TONE] = model as f32 / 12.;
        k[155] = 1.;
        k[RES] = 0.93;
        k[158] = 0.83;
        k[PATHS + 2] = 0.12;
        k[CUTOFF] = 0.61;
        rack.prepare(k, k, 60., 96000.);
        let mut energy = 0.;
        pleasant_test::assert_no_allocations_or_frees(|| {
            for n in 0..4800 {
                let y = rack.extended(
                    k,
                    [[if n == 0 { 0.4 } else { 0. }; 2], [0.; 2], [0.; 2]],
                    0,
                    &mut mem,
                    false,
                );
                assert!(y.is_finite() && y.abs() < 20.);
                energy += y * y;
            }
        });
        assert!(energy > 0.000001, "{model}");
        energies.push(energy.to_bits());
    }
    energies.sort();
    energies.dedup();
    assert!(energies.len() >= 11);
}
#[test]
fn studio_math_and_orbit_control_scene_depth() {
    let mut d = crate::modulation::Design::default();
    let mut p = Patch::default();
    let k = &mut p.knobs;
    k[MATH] = 2. / 12.;
    k[183] = 3. / (SOURCES.len() - 1) as f32;
    k[184] = 4. / (SOURCES.len() - 1) as f32;
    let mut s = Sources::default();
    s[3] = 0.8;
    s[4] = 0.5;
    crate::studio::Processor::default().process(k, &mut s, 0.001, false);
    assert_eq!(s[9], 0.4);
    let mut mixer = Mixer::default();
    let mut routes = [Route::default(); CONNECTIONS];
    routes[connection(9, 0)].depth = 1.;
    let id = d.custom(9, 0, true).unwrap();
    d.responses.0[id].fill(51);
    mixer.maps = d.scene;
    mixer.responses = d.responses;
    mixer.update(&Bank::default(), [0.; 6], routes);
    let mut w = mixer.weights(s, None);
    assert!((w[0] - 0.2).abs() < 1e-5);
    k[202] = 1.;
    k[196] = d.pad.nodes[2][0];
    k[197] = d.pad.nodes[2][1];
    d.pad.apply(&mut w, mixer.enabled, k, 0., 60);
    assert_eq!(w[2], 1.);
    d.pad.disabled[2] = true;
    w.fill(0.);
    d.pad.apply(&mut w, mixer.enabled, k, 0., 60);
    assert_eq!(w[2], 0.);
}
#[test]
fn studio_hybrid_recall_and_no_audio_allocations() {
    use crate::{assets::Library, program::Program};
    let mut p = Program::shipped(0);
    p.library.engines[0] = crate::assets::Kind::Granular;
    p.library.clips[0] = Some(crate::assets::Clip::strike().into());
    let lib: Library = serde_json::from_slice(&serde_json::to_vec(&p.library).unwrap()).unwrap();
    let mut synth = Engine::new(48000.);
    p.live.knobs[TONE..].fill(0.4);
    p.live.knobs[grain(0)] = 0.6;
    p.live.knobs[AUDIO] = 0.4;
    p.live.depth[0][CUTOFF] = 0.35;
    synth.target(*p.live, LIVE, 0.);
    let mut peak = 0f32;
    pleasant_test::assert_no_allocations_or_frees(|| {
        synth.select_structure(&lib);
        synth.note_on(0, 66, 0.9, None);
        for i in 0..6000 {
            if i == 512 {
                synth.select_structure(&lib);
            }
            for y in synth.tick_with(&lib) {
                assert!(y.abs() <= 1.);
                peak = peak.max(y.abs());
            }
        }
    });
    assert!(peak > 0.001);
}
#[test]
fn studio_extended_wavetable_reaches_last_frame() {
    use crate::assets::*;
    let mut d = Drawing::factory(0);
    for _ in 1..12 {
        d.cycles.extend_from_within(0..5);
    }
    d.cycles[59].fill(0.);
    let mut lib = Library::default();
    lib.tables[0] = Some(Custom::try_from(d).unwrap().into());
    assert!(lib.preview(0, 0., 0.25, 0., 0.) > 0.99);
    assert_eq!(lib.preview(0, 1., 0.25, 0., 0.), 0.);
}

#[test]
fn timbre_capture_morphs_tables_and_restores_curves() {
    use crate::{assets::*, program::Program};
    let mut p = Program::shipped(0);
    p.library.capture = true;
    p.library.store(0, &p.design);
    let mut shape = Drawing::factory(0);
    for row in &mut shape.cycles {
        for x in row {
            *x = -*x;
        }
    }
    p.library.tables[0] = Some(Custom::try_from(shape).unwrap().into());
    p.design.lfos[0].mode = 2;
    p.library.store(1, &p.design);
    p.live.knobs[9] = 0.;
    p.live.knobs[MIX] = 0.;
    p.bank.base = *p.live;
    p.bank.save(0, &p.live);
    let mut e = Engine::new(48000.);
    for weight in [0., 0.5, 1.] {
        e.reset();
        e.configure(
            &p.bank,
            *p.live,
            BASE,
            0.,
            [weight, 0., 0., 0., 0., 0.],
            [Route::default(); CONNECTIONS],
        );
        e.select_structure(&p.library);
        assert_eq!(
            e.settings.design.lfos[0].mode,
            if weight > 0.5 { 2 } else { 0 }
        );
        e.note_on(0, 60, 1., None);
        let mut peak = 0f32;
        for _ in 0..4096 {
            peak = peak.max(e.tick_with(&p.library)[0].abs());
        }
        if weight == 0.5 {
            assert!(peak < 0.0001, "{peak}");
        } else {
            assert!(peak > 0.005);
        }
    }
}
#[test]
fn generator_clock() {
    let mut settings = crate::modulation::Settings::default();
    settings.design.generators[0].mode = 2;
    let mut processor = crate::studio::Processor::default();
    let mut src = Sources::default();
    for level in [0., 1., 0., 0.] {
        src[11] = 0.;
        processor.generate(&settings, &mut src, 10., true);
        assert!((src[11] - level).abs() < 0.001);
    }
}
#[test]
fn fast_filter_routing_is_opt_in() {
    let mut p = Patch::default();
    p.knobs[AUDIO] = 0.5;
    p.depth[0][CUTOFF] = 0.3;
    let mut fast = crate::audio_rate::Fast::default();
    let mut settings = crate::modulation::Settings::default();
    let mut k = p.knobs;
    for enable in [false, true, false] {
        settings.design.filter_fm = enable;
        fast.prepare(&p, (&Sources::default()).into(), &settings, &mut k, 96000.);
        assert_eq!(fast.filter, enable);
    }
}

#[test]
fn expression_sources_and_scene_depths() {
    use crate::formula::Formula;
    let mut settings = crate::modulation::Settings::default();
    let mut src = Sources::default();
    src[3] = 0.8;
    src[9] = 0.25;
    let g = &mut settings.design.generators[0];
    g.mode = 5;
    g.formula = Formula::compile("max(tri(t),x)*v+min(.5,1/0)").unwrap();
    let copy: Formula = serde_json::from_str(&serde_json::to_string(&g.formula).unwrap()).unwrap();
    assert!(copy == g.formula);
    for bad in [
        "max(1)",
        "1+",
        "2.4.3",
        "sin()",
        "t))",
        "unknown",
        "min(1,2,3)",
        "a=b",
        "**2",
        &"-".repeat(65),
    ] {
        assert!(Formula::compile(bad).is_err());
    }
    let mut processor = crate::studio::Processor::default();
    let mut mixer = Mixer::default();
    let mut routes = [Route::default(); CONNECTIONS];
    routes[connection(11, 0)].depth = 1.;
    let mut bank = Bank::default();
    bank.save(0, &Patch::default());
    mixer.update(&bank, [0.; 6], routes);
    pleasant_test::assert_no_allocations_or_frees(|| {
        processor.generate(&settings, &mut src, 0.01, true);
        assert_eq!(src[11], 0.2);
        assert_eq!(mixer.weights(src, Some(src))[0], 0.2);
    });
}

#[test]
fn voice_chunks_preserve_stereo_and_event_timing() {
    let lib = crate::assets::Library::default();
    let render = |stride: usize| {
        let mut synth = Engine::new(48000.);
        let mut patch = Patch::default();
        patch.depth[0][CUTOFF] = 0.32;
        synth.settings.design.lfos[0].stereo = 2;
        synth.target(patch, LIVE, 0.);
        synth.select_structure(&lib);
        let mut out = vec![[0.; 2]; 3200];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for (a, b) in [(0, 47), (47, 131), (131, 927), (927, 3200)] {
                {
                    let s = &mut synth;
                    if a == 0 || a == 47 {
                        s.note_on(0, 60 + a as u8 / 4, 0.8, None);
                    } else {
                        s.note_off(0, if a == 131 { 60 } else { 71 }, None, false);
                    }
                }
                for i in (a..b).step_by(stride) {
                    synth.render(&lib, i..(i + stride).min(b), |j, p| out[j] = p);
                }
            }
        });
        out
    };
    let single = render(1);
    assert!(single.iter().any(|p| p[0] != 0.));
    assert!(single == render(127));
}

#[test]
fn steps_and_smoothing_are_independent_per_route_and_per_note() {
    use crate::timing::*;
    let mut timing = Timing::default();
    let mut shared = State::default();
    let mut local = State::default();
    let mut src = Sources::default();
    for (key, time, steps) in [
        (id(19, CUTOFF), 0, 2),
        (id(19, N), 7, 0),
        (id(19, N + 1), 0, 1),
    ] {
        assert!(timing.set(Setting { key, time, steps, fall: 0 }));
    }
    shared.advance(&timing, &src, 0.1);
    src[19] = 0.65;
    shared.advance(&timing, &src, 0.1);
    local.advance(&timing, &src, 0.1);
    let a = shared.feed(&src);
    assert_eq!(a.at(19, CUTOFF), 0.5);
    assert_eq!(a.at(19, RES), 0.65);
    assert_eq!(a.at(19, N), 0.325);
    assert_eq!(a.at(19, N + 1), 1.);
    assert_eq!(local.feed(&src).at(19, N), 0.65);
    let mut mixer = Mixer::default();
    let mut routes = [Route::default(); CONNECTIONS];
    for i in 0..2 {
        routes[connection(19, i)].depth = 1.;
    }
    mixer.update(&Bank::default(), [0.; 6], routes);
    assert_eq!(&mixer.mix_feeds(a, None)[..2], &[0.325, 1.]);
}

#[test]
fn release_follows_drawn_stages_on_six_and_seven() {
    use crate::modulation::*;
    let mut settings = Settings::default();
    let curves = &mut settings.design.curves;
    curves.hold[2] = 1;
    curves.hold[3] = 2;
    curves.shapes[4].division = 5;
    curves.shapes[5].division = 5;
    let mut x = Extra::start(44);
    let k = Patch::default().knobs;
    let mut src = Sources::default();
    x.advance(0.6, &k, &settings, 60);
    x.write(&mut src, [0.; 4]);
    assert_eq!(src[19], 1.);
    assert!((src[20] - 0.325).abs() < 1e-5);
    x.release();
    x.advance(0.26, &k, &settings, 60);
    x.write(&mut src, [0.; 4]);
    assert!((src[19] - 0.325).abs() < 1e-5 && src[20] > 0.5);
    x.advance(1., &k, &settings, 60);
    x.write(&mut src, [0.; 4]);
    assert_eq!(&src[19..21], &[0., 0.]);
}

#[test]
fn matrix_mutes_and_feedback_stay_bounded() {
    let mut e = Engine::new(48000.);
    let mut p = Patch::default();
    let mut render = |patch| {
        e.reset();
        e.target(patch, LIVE, 0.);
        e.note_on(0, 48, 1., None);
        let mut out = [[0.; 2]; 512];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for v in &mut out {
                *v = e.tick();
                assert!(v.iter().all(|n| n.abs() <= 1.));
            }
        });
        out
    };
    let dry = render(p);
    p.knobs[NETWORK..MATRIX_MIX].fill(0.85);
    assert!(dry != render(p));
    p.knobs[MATRIX_MIX] = 0.;
    assert!(dry == render(p));
}

#[test]
fn solo_ignores_all_morph_inputs_but_keeps_the_notes_sound_routes() {
    use crate::morph::{connection, Preview};
    use nih_plug::prelude::{BoolParam, FloatParam, FloatRange};
    let mut c = Controls::default();
    let mut e = Engine::new(48000.);
    let unit = FloatRange::Linear { min: 0., max: 1. };
    c.morph[0].amount = FloatParam::new("A", 0.4, unit);
    c.design.write().midi[5] = 22;
    e.cc(0, 21, 0.7);
    let r = &mut c.connections[connection(2, 2)];
    r.depth = FloatParam::new("Env", 1., FloatRange::Linear { min: -1., max: 1. });
    r.per_note = BoolParam::new("voice", true);
    let mut solo = c.working();
    solo.knobs[202] = 1.;
    solo.knobs[196..198].copy_from_slice(&c.design.read().pad.nodes[0]);
    solo.knobs[POS_A] = 0.26;
    solo.depth[3][POS_A] = 0.3;
    solo.depth[0][POS_A] = 0.;
    c.bank.write().save(3, &solo);
    let advance = |e: &mut Engine| {
        for _ in 0..8192 {
            e.tick();
        }
    };
    c.update_engine(&mut e, None);
    e.note_on(0, 65, 0.8, None);
    advance(&mut e);
    let before = e.frame();
    assert_eq!(before.weights[..2], [0.4, 0.7]);
    assert!(before.weights[2] > 0.);
    c.set_solo(Some(3));
    pleasant_test::assert_no_allocations_or_frees(|| {
        c.update_engine(&mut e, Some(Preview::Scene(0, 1, None)));
        advance(&mut e);
    });
    let f = e.frame();
    assert!(!f.modulating);
    assert_eq!(f.weights, [0.; 6]);
    assert_eq!(f.knobs, solo.knobs);
    assert!((f.values[POS_A] - 0.5).abs() < 0.001);
    c.set_solo(None);
    c.update_engine(&mut e, None);
    advance(&mut e);
    let after = e.frame();
    assert_eq!(after.weights[..2], [0.4, 0.7]);
    assert!(after.weights[2] > 0.);
}

#[test]
fn stereo_blocks_match_single_samples_through_modulation_and_release() {
    use crate::assets::{Clip, Custom, Drawing, Library};
    let mut lib = Library::default();
    lib.engines[1] = crate::assets::Kind::Sample;
    lib.clips[1] = Some(
        Clip {
            name: "Loop".into(),
            rate: 44100,
            analysis: Default::default(),
            pcm: vec![[5000, -4500], [-7300, 1000], [1500, 2100], [3400, 6200]],
        }
        .into(),
    );
    let mut drawing = Drawing::factory(2);
    drawing.cycles.extend(Drawing::factory(0).cycles);
    lib.tables[2] = Some(Custom::try_from(drawing).unwrap().into());

    let render = |block: bool, split: bool, pads: bool| {
        let mut synth = Engine::new(48000.);
        synth.settings.design.lfos[0].stereo = 2;
        let mut patch = Patch::default();
        let k = &mut patch.knobs;
        k[RELEASE] = 0.;
        k[DRIVE_A + 1] = 0.86;
        k[POS_C + 4] = 0.37;
        k[stack(2)] = 1.;
        k[cross(2) + 3] = 1.; // all 16 unison lanes
        k[stack(2) + 3] = 0.65;
        k[stack(2) + 4] = 0.72;
        k[9] = 0.32;
        k[PLAYBACK + 1] = 1.;
        k[grain(1)] = 0.64;
        synth.select_structure(&lib);
        if pads {
            for j in 0..2 {
                k[TONE + 7 * j + 1] = 0.6;
                k[TONE + 7 * j + 4] = 0.34;
                let [x, y] = core_axes(j);
                k[x] = 0.45;
                k[y] = 0.5;
                patch.depth[0][x] = 0.3;
            }
            k[CURVE_Y] = 0.48;
            k[PATHS + 1] = 0.14;
            if split {
                k[PATHS] = 0.25;
                k[PATHS + 2] = 0.4;
            }
        }
        if split {
            k[SEND + 2] = 0.35;
            k[SEND + 6] = 0.72;
            k[SERIES] = 0.23;
            k[MODEL + 1] = 0.45;
        }
        patch.depth[0][POS_C] = 0.45;
        let bank = Bank::default();
        let mut audio = vec![[0.; 2]; 3072];
        let mut start = 0;
        for end in [47, 667, 931, 1591, 2045, audio.len()] {
            if end == 667 {
                synth.note_on(0, 79, 0.65, None);
            }
            // Move between independent and sample-coupled paths mid-note.
            if end == 931 {
                patch.knobs[CROSS] = 0.43;
                patch.knobs[AUDIO] = 0.34;
                patch.depth[0][DRIVE_A] = 0.2;
            }
            if end == 1591 {
                patch.knobs[CROSS] = 0.;
                patch.knobs[AUDIO] = 0.;
            }
            synth.configure(
                &bank,
                patch,
                LIVE,
                0.,
                [0.; 6],
                [Route::default(); CONNECTIONS],
            );
            if start == 0 {
                synth.note_on(0, 48, 0.7, None);
            }
            if end == audio.len() {
                for note in [48, 79] {
                    synth.note_off(0, note, None, false);
                }
            }
            pleasant_test::assert_no_allocations_or_frees(|| {
                while start < end {
                    let n = if block {
                        synth.remaining().min(end - start)
                    } else {
                        1
                    };
                    synth.render_chunk(&lib, &mut audio[start..start + n]);
                    start += n;
                }
            });
        }
        assert_eq!(synth.frame().voices, 0);
        audio
    };
    for (split, pads) in [(false, false), (true, false), (false, true), (true, true)] {
        let expected = render(false, split, pads);
        assert!(expected.iter().any(|[l, r]| l != r));
        for (i, (a, b)) in expected.iter().zip(render(true, split, pads)).enumerate() {
            assert_eq!(
                a.map(f32::to_bits),
                b.map(f32::to_bits),
                "frame {i}, split {split}, pads {pads}"
            );
        }
    }
}

#[test]
fn pad_blends_match_all_vertices_and_preserve_the_original_edges() {
    for i in 0..=16 {
        for j in 0..=16 {
            let (x, y) = (i as f32 / 16., j as f32 / 16.);
            let weights = waves::shape_weights(x, y);
            assert!(weights.iter().all(|&v| v >= 0.));
            assert_eq!(weights.iter().sum::<f32>(), 1.);
            for input in [-1.2, -0.2, 0., 0.15, 0.86] {
                let modes = [0., 0.5, 1.].map(|n| waves::shape(input, 0.6, n, 0.));
                let expected = weights.iter().zip(modes).map(|(w, v)| w * v).sum::<f32>();
                assert!((waves::shape(input, 0.6, x, y) - expected).abs() < 2e-6);
                assert_eq!(waves::shape(input, 0., x, y), input);
            }
        }
    }
    assert_eq!(waves::shape_weights(0.5, 1.), [0.5, 0., 0.5]);
}

#[test]
fn pad_blends_mix_four_independent_cores_without_allocations() {
    use crate::filters::{Memory, Rack};
    let mut k = Patch::default().knobs;
    k[MIX] = 0.;
    k[TONE + 1] = 1.;
    for (key, n) in core_corners(0).into_iter().zip([1, 3, 8, 10]) {
        k[key] = n as f32 / (crate::studio::CORES.len() - 1) as f32;
    }
    let [x, y] = core_axes(0);
    let render = |a: f32, b: f32| {
        let mut k = k;
        k[x] = a;
        k[y] = b;
        let mut rack = Rack::default();
        let mut mem = Memory::default();
        rack.prepare(&k, &k, 60., 96000.);
        let mut out = [0.; 1024];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for (i, z) in out.iter_mut().enumerate() {
                let sample = (i as f32 * 0.07).sin() * 0.24;
                *z = rack.extended(&k, [[sample; 2], [0.; 2], [0.; 2]], 0, &mut mem, false);
            }
        });
        out
    };
    let corners = [
        render(0., 0.),
        render(1., 0.),
        render(0., 1.),
        render(1., 1.),
    ];
    let weights = core_weights(0.35, 0.65);
    for (i, z) in render(0.35, 0.65).into_iter().enumerate() {
        let expected = corners
            .iter()
            .zip(weights)
            .map(|(c, w)| c[i] * w)
            .sum::<f32>();
        assert!((z - expected).abs() < 1e-5);
    }
}

#[test]
fn pad_blends_extend_timing_ids_and_preserve_scene_modulation() {
    let mut ids = HashSet::new();
    for s in 0..SOURCES.len() {
        for k in 0..N + 6 {
            let key = crate::timing::id(s, k);
            assert!(ids.insert(key));
            assert_eq!(
                key as usize,
                1 + s * (N + STORED_SLOTS)
                    + if k < N {
                        CHANNEL[k]
                    } else {
                        N + (k - N)
                    }
            );
        }
    }
    let mut bank = Bank::default();
    let mut patch = bank.base;
    patch.knobs[CURVE_Y] = 0.8;
    patch.knobs[N - 1] = 0.55;
    patch.depth[20][N - 1] = 0.23;
    bank.save(3, &patch);
    let loaded: Bank = serde_json::from_slice(&serde_json::to_vec(&bank).unwrap()).unwrap();
    let dest = loaded.overlay(3, &loaded.base);
    assert_eq!(dest, patch);
    let mut design = crate::modulation::Design::default();
    *design.map_mut(20, N - 1, false) = 1;
    assert_eq!(design.map(20, N - 1), 1);
    *design.modifiers.get_mut(20, N - 1) = 5;
    assert_eq!(design.modifiers.get(20, N - 1), 5);
}

#[test]
fn oscillator_engine_held_wav_morph_follows_scene_routes_solo_and_capture() {
    use crate::{
        assets::{Clip, Kind, Library},
        morph::{connection, Route, CONNECTIONS},
    };
    use std::sync::Arc;
    let tone = |ch: usize| {
        Arc::new(Clip {
            name: format!("channel {ch}"),
            rate: 48000,
            analysis: Default::default(),
            pcm: (0..2048)
                .map(|i| {
                    let mut stereo = [0; 2];
                    stereo[ch] = (16000. * (std::f32::consts::TAU * i as f32 / 128.).sin()) as i16;
                    stereo
                })
                .collect(),
        })
    };
    let mut library = Library::default();
    library.engines[0] = Kind::Sample;
    library.capture = true;
    library.clips[0] = Some(tone(0));
    library.store(0, &Default::default());
    library.clips[0] = Some(tone(1));
    library.store(1, &Default::default());
    library.store(2, &Default::default());
    library.clips[0] = library.snapshots[0].as_ref().unwrap().clips[0].clone();
    let data = serde_json::to_value(&library).unwrap();
    assert_eq!(data["pool"].as_array().unwrap().len(), 2);
    let mut lib: Library = serde_json::from_value(data).unwrap();
    assert!(std::ptr::eq(
        lib.clip_at(0, FIRST).unwrap(),
        lib.clip_at(0, FIRST + 1).unwrap()
    ));
    let mut patch = Patch::default();
    patch.depth.fill([0.; N]);
    patch.knobs[PLAYBACK] = 1.;
    patch.knobs[9] = 0.;
    patch.knobs[3] = 0.5;
    patch.knobs[ATTACK] = 0.;
    patch.knobs[SUSTAIN] = 1.;
    let mut bank = Bank::default();
    bank.base = patch;
    bank.save(0, &patch);
    let mut synth = Engine::new(48000.);
    let mut routes = [Route::default(); CONNECTIONS];
    let energy = |e: &mut Engine, l: &Library| {
        let mut energy = [0.; 2];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for i in 0..4096 {
                let pair = e.tick_with(l);
                if i >= 2048 {
                    for ch in 0..2 {
                        energy[ch] += pair[ch] * pair[ch]
                    }
                }
            }
        });
        energy
    };
    synth.configure(&bank, patch, LIVE, 0., [0.; 6], routes);
    synth.select_structure(&lib);
    synth.note_on(0, 60, 0.9, None);
    let left = energy(&mut synth, &lib);
    assert!(left[0] > 0.01 && left[1] < 0.00001, "{left:?}");
    let mut halfway = [0.; 6];
    halfway[0] = 0.5;
    synth.configure(&bank, patch, LIVE, 0., halfway, routes);
    let middle = energy(&mut synth, &lib);
    assert!(
        middle[0] > 0.01 && (middle[0] - middle[1]).abs() < 0.0001,
        "{middle:?}"
    );
    routes[connection(9, 0)].depth = 1.;
    synth.settings.macros[0] = 1.;
    synth.configure(&bank, patch, LIVE, 0., [0.; 6], routes);
    let right = energy(&mut synth, &lib);
    assert!(right[1] > 0.01 && right[0] < 0.00001, "{right:?}");
    synth.isolate(&bank, 0);
    let solo = energy(&mut synth, &lib);
    assert!(solo[1] > 0.01 && solo[0] < 0.00001, "{solo:?}");
    lib.capture = false;
    let shared = energy(&mut synth, &lib);
    assert!(shared[0] > 0.01 && shared[1] < 0.00001, "{shared:?}");
}

#[test]
fn audio_input_engines_thru_gate_body_and_presets_work() {
    use crate::assets::{Kind, Library};
    use crate::input::{BodyExciteSource, ThruMode};
    use crate::program::{Program, SHIPPED};
    use std::f32::consts::TAU;

    let sr = 48000.;
    let sine = |i: usize, hz: f32, amp: f32| {
        let s = (i as f32 * hz * TAU / sr).sin() * amp;
        [s, s]
    };

    // 1. LiveIn oscillator passes live Main stereo audio when a note is held.
    {
        let mut engine = Engine::new(sr);
        let mut lib = Library::default();
        lib.engines = [Kind::LiveIn, Kind::Table, Kind::Table];
        lib.input_bus[0] = 0;
        let mut b = Bank::default();
        b.base.knobs[4] = 1.0;
        b.base.knobs[9] = 0.0;
        b.base.knobs[46] = 0.0;
        b.base.knobs[CUTOFF] = 1.0;
        b.base.knobs[ATTACK] = 0.0;
        b.base.knobs[SUSTAIN] = 1.0;
        b.base.knobs[OUT] = 0.875;
        engine.set_io_caps(true, true);
        engine.select_structure(&lib);
        engine.configure(&b, b.base, BASE, 0., [0.; 6], [Route::default(); CONNECTIONS]);
        engine.note_on(0, 60, 1.0, None);
        let mut peak = 0f32;
        engine.render_with_inputs(
            &lib,
            0..2048,
            |i, _| (sine(i, 440., 0.5), [0.; 2]),
            |i, pair| {
                assert!(pair[0].is_finite() && pair[1].is_finite());
                if i >= 512 {
                    peak = peak.max(pair[0].abs()).max(pair[1].abs());
                }
            },
        );
        assert!(peak > 0.05, "LiveIn peak={peak}");
    }

    // 2. LiveCloud granular oscillator renders live Main ring buffer.
    {
        let mut engine = Engine::new(sr);
        let mut lib = Library::default();
        lib.engines = [Kind::LiveCloud, Kind::Table, Kind::Table];
        lib.input_bus[0] = 0;
        let mut b = Bank::default();
        b.base.knobs[4] = 1.0;
        b.base.knobs[9] = 0.0;
        b.base.knobs[46] = 0.0;
        b.base.knobs[CUTOFF] = 1.0;
        b.base.knobs[ATTACK] = 0.0;
        b.base.knobs[SUSTAIN] = 1.0;
        b.base.knobs[grain(0)] = 1.0;
        b.base.knobs[grain(0) + 1] = 0.15;
        b.base.knobs[grain(0) + 2] = 0.45;
        b.base.knobs[grain(0) + 3] = 0.7;
        b.base.knobs[OUT] = 0.875;
        engine.set_io_caps(true, true);
        engine.select_structure(&lib);
        engine.configure(&b, b.base, BASE, 0., [0.; 6], [Route::default(); CONNECTIONS]);
        engine.note_on(0, 60, 1.0, None);
        let mut peak = 0f32;
        engine.render_with_inputs(
            &lib,
            0..8192,
            |i, _| (sine(i, 330., 0.6), [0.; 2]),
            |i, pair| {
                assert!(pair[0].is_finite() && pair[1].is_finite());
                if i >= 4096 {
                    peak = peak.max(pair[0].abs()).max(pair[1].abs());
                }
            },
        );
        assert!(peak > 0.001, "LiveCloud peak={peak}");
    }

    // 3. RackThru passes Main stereo audio through the effects rack with zero notes held.
    {
        let mut engine = Engine::new(sr);
        let lib = Library::default();
        let mut b = Bank::default();
        b.base.knobs[IN_THRU_LEVEL] = 0.8;
        b.base.knobs[OUT] = 0.875;
        engine.set_io_caps(true, true);
        engine.settings.design.input.thru = ThruMode::RackThru;
        engine.configure(&b, b.base, BASE, 0., [0.; 6], [Route::default(); CONNECTIONS]);
        let mut peak = 0f32;
        engine.render_with_inputs(
            &lib,
            0..1024,
            |i, _| (sine(i, 220., 0.5), [0.; 2]),
            |i, pair| {
                assert!(pair[0].is_finite() && pair[1].is_finite());
                if i >= 256 {
                    peak = peak.max(pair[0].abs()).max(pair[1].abs());
                }
            },
        );
        assert!(peak > 0.05, "RackThru peak={peak}");
    }

    // 4. AudioGate opens the virtual voice on loud Main input and releases when silent.
    {
        let mut engine = Engine::new(sr);
        let lib = Library::default();
        let mut b = Bank::default();
        b.base.knobs[IN_GATE_THRESH] = 0.6;
        b.base.knobs[RELEASE] = 0.05;
        engine.set_io_caps(true, true);
        engine.settings.design.input.thru = ThruMode::AudioGate;
        engine.configure(&b, b.base, BASE, 0., [0.; 6], [Route::default(); CONNECTIONS]);
        engine.render_with_inputs(
            &lib,
            0..2048,
            |i, _| (sine(i, 440., 0.7), [0.; 2]),
            |_, pair| {
                assert!(pair[0].is_finite() && pair[1].is_finite());
            },
        );
        let opened = engine.frame().voices > 0;
        assert!(opened, "AudioGate did not trigger virtual voice");
        engine.render_with_inputs(
            &lib,
            0..32000,
            |_, _| ([0.; 2], [0.; 2]),
            |_, pair| {
                assert!(pair[0].is_finite() && pair[1].is_finite());
            },
        );
        assert!(
            engine.frame().voices == 0,
            "AudioGate did not release virtual voice on silence (voices={})",
            engine.frame().voices
        );
    }

    // 5. Modal Body excited by external Aux impulse rings with zero oscillator level.
    {
        let mut engine = Engine::new(sr);
        let lib = Library::default();
        let mut b = Bank::default();
        b.base.knobs[4] = 0.0;
        b.base.knobs[9] = 0.0;
        b.base.knobs[46] = 0.0;
        b.base.knobs[BODY] = 1.0;
        b.base.knobs[BODY_EXT_EXCITE] = 1.0;
        b.base.knobs[225] = 2. / 6.;
        b.base.knobs[228] = 0.7;
        b.base.knobs[ATTACK] = 0.0;
        b.base.knobs[SUSTAIN] = 1.0;
        b.base.knobs[OUT] = 0.875;
        engine.set_io_caps(true, true);
        engine.settings.design.input.body_excite = BodyExciteSource::Aux;
        engine.configure(&b, b.base, BASE, 0., [0.; 6], [Route::default(); CONNECTIONS]);
        engine.note_on(0, 60, 1.0, None);
        let mut ring_peak = 0f32;
        engine.render_with_inputs(
            &lib,
            0..4096,
            |i, _| {
                let imp = if i < 64 { 0.9 } else { 0.0 };
                ([0.; 2], [imp, imp])
            },
            |i, pair| {
                assert!(pair[0].is_finite() && pair[1].is_finite());
                if i >= 128 {
                    ring_peak = ring_peak.max(pair[0].abs()).max(pair[1].abs());
                }
            },
        );
        assert!(ring_peak > 1e-3, "Modal Body ext exciter peak={ring_peak}");
    }

    // 6. MAIN_MOD / AUX_MOD and formula tokens ("in", "ax") react to external audio.
    {
        let mut engine = Engine::new(sr);
        let lib = Library::default();
        let mut b = Bank::default();
        b.base.depth[MAIN_MOD][CUTOFF] = 0.5;
        b.base.depth[AUX_MOD][OUT] = 0.3;
        engine.set_io_caps(true, true);
        engine.configure(&b, b.base, BASE, 0., [0.; 6], [Route::default(); CONNECTIONS]);
        engine.render_with_inputs(
            &lib,
            0..2048,
            |i, _| (sine(i, 440., 0.8), sine(i, 880., 0.5)),
            |_, pair| {
                assert!(pair[0].is_finite() && pair[1].is_finite());
            },
        );
        let frame = engine.frame();
        assert!(frame.shared[MAIN_MOD] > 0.1, "MAIN_MOD={}", frame.shared[MAIN_MOD]);
        assert!(frame.shared[AUX_MOD] > 0.1, "AUX_MOD={}", frame.shared[AUX_MOD]);
        let f_in = crate::formula::Formula::compile("in").unwrap();
        let f_ax = crate::formula::Formula::compile("ax").unwrap();
        assert!(f_in.evaluate(0., 0., &frame.shared) > 0.1);
        assert!(f_ax.evaluate(0., 0., &frame.shared) > 0.1);
    }

    // 7. All 5 shipped Audio Input presets render finite, audible stereo with live inputs.
    for index in 104..SHIPPED.len() {
        let preset = Program::shipped(index);
        let name = SHIPPED[index].name;
        let mut engine = Engine::new(sr);
        engine.set_io_caps(true, true);
        engine.settings.design = *preset.design;
        engine.configure(
            &preset.bank,
            *preset.live,
            preset.cue,
            0.,
            preset.morph,
            std::array::from_fn(|i| preset.routes[i]),
        );
        engine.select_structure(&preset.library);
        engine.note_on(0, 60, 0.85, None);
        let mut peak = 0f32;
        engine.render_with_inputs(
            &preset.library,
            0..8192,
            |i, _| (sine(i, 220., 0.5), sine(i, 330., 0.6)),
            |_, pair| {
                assert!(pair[0].is_finite() && pair[1].is_finite(), "{name} non-finite");
                peak = peak.max(pair[0].abs()).max(pair[1].abs());
            },
        );
        assert!(peak > 1e-4, "{name} silent with live input (peak={peak})");
    }
}

#[test]
fn legacy_scene_bank_drops_retired_slots_and_frees_timing_capacity() {
    let original = Bank::default();
    let mut data = serde_json::to_value(&original).unwrap();
    let slots = data["slots"].as_array_mut().unwrap();
    slots.push(slots[0].clone());
    slots.push(slots[1].clone());
    let bank: Bank = serde_json::from_value(data).unwrap();
    assert!(bank == original);
    let mut mixer = Mixer::default();
    let mut routes = [Route::default(); CONNECTIONS];
    routes[connection(0, 4)].depth = 1.;
    mixer.update(&bank, [0., 0., 0., 0., 1., 1.], routes);
    assert!(!mixer.active);
    assert_eq!(mixer.manual, [0.; 6]);
    use crate::timing::{id, Setting, Timing};
    let mut timing = Timing::default();
    for key in [N + 5, 267, 207, N + 3, CUTOFF] {
        assert!(timing.set(Setting {
            key: id(2, key),
            time: 1,
            steps: 0,
            fall: 0,
        }));
    }
    let restored: Timing = serde_json::from_value(serde_json::to_value(timing).unwrap()).unwrap();
    assert_eq!(restored.get(id(2, N + 3)), Some(0));
    assert_eq!(restored.get(id(2, CUTOFF)), Some(1));
    assert_eq!(restored.0[2].key, 0);
}

#[test]
fn asymmetric_timing_rises_fast_and_persists_slow() {
    use crate::timing::{id, Filter, Setting};
    let opt = Setting {
        key: id(PRESSURE, CUTOFF),
        time: 2,  // 3 ms rise
        fall: 10, // 800 ms persist
        steps: 0,
    };
    assert_eq!(opt.ms(), 3);
    assert_eq!(opt.fall_ms(), 800);
    let sym = Setting { fall: 0, ..opt };
    assert_eq!(sym.fall_ms(), 3);
    let mut f = Filter::default();
    let dt = 0.001;
    // Start at 0, rise toward 1 quickly.
    let _ = f.tick(opt, 0., false, dt);
    for _ in 0..20 {
        f.tick(opt, 1., false, dt);
    }
    let peak = f.tick(opt, 1., false, dt);
    assert!(peak > 0.99, "expected fast rise, got {peak}");
    // Drop target to 0; persistence keeps output high.
    for _ in 0..20 {
        f.tick(opt, 0., false, dt);
    }
    let lingering = f.tick(opt, 0., false, dt);
    assert!(lingering > 0.9, "expected slow persistence, got {lingering}");
}

#[test]
fn touch_and_blend_amp_modes_swell_from_zero_velocity() {
    use crate::performance::AmpMode;
    for mode in [AmpMode::Touch, AmpMode::Blend] {
        let mut engine = Engine::new(48000.);
        let mut perf = crate::performance::Setup::default();
        perf.amp_mode = mode;
        perf.touch_persist = 6; // 50 ms
        engine.set_performance(perf.performance());
        engine.note_on(0, 60, 0.0, None);
        let mut silent_peak = 0f32;
        for _ in 0..512 {
            for s in engine.tick() {
                assert!(s.is_finite());
                silent_peak = silent_peak.max(s.abs());
            }
        }
        assert!(silent_peak < 1e-4, "{mode:?} silent peak {silent_peak}");
        engine.pressure(0, 0.9);
        let mut pressed_peak = 0f32;
        for _ in 0..2048 {
            for s in engine.tick() {
                assert!(s.is_finite());
                pressed_peak = pressed_peak.max(s.abs());
            }
        }
        assert!(pressed_peak > 0.05, "{mode:?} pressed peak {pressed_peak}");
        engine.pressure(0, 0.0);
        engine.note_off(0, 60, None, false);
        for _ in 0..48000 {
            for s in engine.tick() {
                assert!(s.is_finite());
            }
        }
        assert_eq!(engine.frame().voices, 0, "{mode:?} failed to terminate");
    }
}

#[test]
fn formula_tokens_and_all_gesture_recipes_are_finite_unit() {
    use crate::formula::{Context, Formula};
    use crate::studio::{GestureGenerator, GESTURE_RECIPES};
    let mut src = Sources::default();
    src[PRESSURE] = 0.7;
    src[SLIDE] = 0.4;
    src[0] = 0.6;
    src[2] = 0.5;
    src[3] = 0.8;
    let ctx = Context {
        key: 0.65,
        dz: 0.55,
        gate: 1.0,
        env: 0.35,
    };
    for expr in [
        "pow(z,2)*mix(1,key,.5)",
        "ease(s)*gate+dz*(1-env)",
        "clamp(z*2,0.1,0.9)",
        "g1*0.5+g2*0.5",
    ] {
        let f = Formula::compile(expr).unwrap();
        let v = f.evaluate_with(0.25, 0.5, &src, ctx);
        assert!(v.is_finite() && (0. ..=1.).contains(&v), "{expr} -> {v}");
    }
    let mut gen = GestureGenerator::default();
    for i in 0..GESTURE_RECIPES.len() {
        gen.apply_recipe(i);
        assert!(gen.valid());
        let v = gen.evaluate_raw(0.25, &src, ctx);
        assert!(v.is_finite() && (0. ..=1.).contains(&v), "recipe {i} -> {v}");
        let f_expr = gen.spec.to_formula_string();
        assert!(Formula::compile(&f_expr).is_ok(), "recipe {i} formula failed: {f_expr}");
    }
}

#[test]
fn body_stick_slip_bow_and_material_morph_and_placements_work() {
    use crate::studio::{Body, BodyPlace};
    let mut k = Patch::default().knobs;
    k[BODY] = 1.;
    k[226] = 0.0; // bow only
    k[227] = 0.7;
    k[228] = 0.65;
    k[229] = 0.25;
    let mut body = Body::default();
    let mut peak = 0f32;
    for i in 0..8000 {
        // Sweep continuously through all 7 materials during bowing.
        k[225] = (i as f32 / 8000.).clamp(0., 1.);
        let y = body.tick_expressive(&k, 0., 0., 220., 48000., 0., true, false);
        assert!(y.is_finite());
        peak = peak.max(y.abs());
    }
    assert!(peak > 0.01, "stick-slip bow produced too little energy: {peak}");
    // Verify PreFilters and Parallel placements produce finite audio in Engine.
    for place in BodyPlace::ALL {
        let mut engine = Engine::new(48000.);
        engine.settings.design.body_place = place;
        let mut patch = Patch::default();
        patch.knobs[BODY] = 0.8;
        patch.knobs[226] = 0.6;
        patch.knobs[227] = 0.4;
        engine.target(patch, LIVE, 0.);
        engine.note_on(0, 60, 0.8, None);
        let mut p = 0f32;
        for _ in 0..2048 {
            for s in engine.tick() {
                assert!(s.is_finite(), "{place:?}");
                p = p.max(s.abs());
            }
        }
        assert!(p > 1e-4, "{place:?} silent");
    }
}

#[test]
fn waveguide_and_formant_cores_and_dsf_are_finite_and_alloc_free() {
    use crate::assets::{Kind, Library};
    let mut lib = Library::default();
    lib.engines[0] = Kind::Dsf;
    for core_idx in [13usize, 14, 15] {
        let mut engine = Engine::new(48000.);
        let mut patch = Patch::default();
        patch.knobs[FILTER_TONES[0] + 1] = 1.0; // Blend
        patch.knobs[core_corners(0)[0]] = core_idx as f32 / (crate::studio::CORES.len() - 1) as f32;
        patch.knobs[core_axes(0)[0]] = 0.;
        patch.knobs[core_axes(0)[1]] = 0.;
        patch.knobs[RES] = 0.72;
        patch.knobs[MODE] = 0.35;
        patch.knobs[POSITIONS[0]] = 0.6;
        engine.target(patch, LIVE, 0.);
        let mut peak = 0f32;
        pleasant_test::assert_no_allocations_or_frees(|| {
            engine.select_structure(&lib);
            engine.note_on(0, 57, 0.8, None);
            for _ in 0..2048 {
                for s in engine.tick_with(&lib) {
                    assert!(s.is_finite(), "core {core_idx}");
                    peak = peak.max(s.abs());
                }
            }
        });
        assert!(peak > 1e-4, "core {core_idx} silent");
    }
}

#[test]
fn expressive_presets_are_valid_and_audible() {
    use crate::program::Program;
    for index in 98..104 {
        let p = Program::shipped(index);
        assert!(p.valid(), "preset {index} invalid");
        let mut engine = Engine::new(48000.);
        engine.settings.design = *p.design;
        engine.set_performance(p.setup.performance());
        engine.configure(
            &p.bank,
            *p.live,
            p.cue,
            0.,
            p.morph,
            std::array::from_fn(|i| p.routes[i]),
        );
        engine.select_structure(&p.library);
        engine.note_on(0, 60, 0.85, None);
        engine.pressure(0, 0.65);
        engine.cc(0, 74, 0.55);
        let mut peak = 0f32;
        for _ in 0..4096 {
            for s in engine.tick_with(&p.library) {
                assert!(s.is_finite(), "{}", p.setup.name);
                peak = peak.max(s.abs());
            }
        }
        assert!(peak > 1e-4, "{} silent", p.setup.name);
    }
}

#[test]
fn legacy_032_21_source_preset_loads_into_033() {
    use crate::program::Program;
    let p = Program::shipped(0);
    let mut v = serde_json::to_value(&p).unwrap();
    v["format"] = serde_json::json!(2);
    if let Some(arr) = v["routes"].as_array_mut() {
        arr.truncate(21 * STORED_SLOTS);
    }
    for patch_key in ["live"] {
        if let Some(depth) = v[patch_key]["depth"].as_array_mut() {
            depth.truncate(21);
        }
    }
    if let Some(depth) = v["bank"]["base"]["depth"].as_array_mut() {
        depth.truncate(21);
    }
    if let Some(slots) = v["bank"]["slots"].as_array_mut() {
        for slot in slots.iter_mut().filter(|s| !s.is_null()) {
            if let Some(depth) = slot["edits"]["depth"].as_array_mut() {
                depth.truncate(21);
            }
        }
    }
    for key in ["modifiers", "scene_via", "scene"] {
        if let Some(rows) = v["design"][key].as_array_mut() {
            rows.truncate(21);
        }
    }
    let dir = std::env::temp_dir().join(format!(
        "tableau-legacy-test-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("legacy032.tableau");
    std::fs::write(&path, serde_json::to_vec(&v).unwrap()).unwrap();
    let loaded = Program::load(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(loaded.valid());
    assert_eq!(loaded.routes.len(), CONNECTIONS);
}
