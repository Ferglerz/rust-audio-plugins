use super::{engine::*, params::Controls, patch::*, waves};
use nih_plug::prelude::Params;
use std::collections::HashSet;

fn first_mut(bank: &mut Bank) -> &mut Patch {
    &mut bank.slots[0].as_mut().unwrap().sound
}

#[test]
fn five_scenes_keep_independent_sounds_and_routes() {
    let mut b = Bank::default();
    let mut p = Patch::default();
    p.knobs[RES] = 0.82;
    p.depth[0][POS_A] = 0.;
    p.depth[4][OUT] = -0.2;
    b.save(4, &p);
    first_mut(&mut b).knobs[CUTOFF] = 0.1;
    first_mut(&mut b).depth[1][POS_B] = 0.7;
    let live = Patch::default();
    assert_eq!(b.resolve(&live, FIRST + 4, [0.; SLOTS.len()]), p);
    b.slots[0] = None;
    assert_eq!(b.resolve(&live, FIRST, [0.; SLOTS.len()]), live);
    assert_eq!(b.resolve(&live, LIVE, [0., 0., 0., 0., 1.]), p);
}

#[test]
fn orbit_gravity_field_is_unrestricted_smooth_and_scaled_by_gravity() {
    let mut pad = crate::studio::Pad::default();
    assert_eq!(pad.weights_at([0.5; 2]), [0.; SLOTS.len()]);
    for (i, node) in pad.nodes.iter().enumerate() {
        assert!((pad.weights_at(*node)[i] - 1.).abs() < 1e-5);
    }
    // Gravity knobs scale each planet's weight and pull strength without discontinuity at center.
    let g = [0.4, 0.2, 0., 0., 0.];
    let at_center = pad.weights_at_with_gravity([0.5, 0.5], g);
    for (a, e) in at_center.into_iter().zip(g) {
        assert!((a - e).abs() < 1e-5);
    }
    // Midpoint between planet 0 and planet 1 pulls both simultaneously; raising Gravity 0 favors 0.
    let mid = [
        0.5 * (pad.nodes[0][0] + pad.nodes[1][0]),
        0.5 * (pad.nodes[0][1] + pad.nodes[1][1]),
    ];
    let neutral = pad.weights_at(mid);
    assert!(neutral[0] > 0.2 && (neutral[0] - neutral[1]).abs() < 1e-4);
    let weighted = pad.weights_at_with_gravity(mid, g);
    assert!(weighted[0] > weighted[1] && weighted[0] > neutral[0]);
    // Unrestricted 2D space: clustering all 5 planets in one corner still blends all 5 smoothly.
    pad.nodes = [[0.1, 0.1], [0.15, 0.12], [0.12, 0.16], [0.18, 0.14], [0.14, 0.18]];
    let cluster = pad.weights_at([0.14, 0.14]);
    assert!(cluster.iter().all(|&w| w > 0.7));
    // Points outside the default pentagon / [0, 1] box evaluate smoothly without edge clamping.
    let far = pad.weights_at([0.0, 0.0]);
    assert!(far[0] > 0.5 && far[0] < 1.0);
}

#[test]
fn orbit_reaches_the_same_sound_and_depths_as_the_manual_blend() {
    let bank = Bank::default();
    let mut engine = Engine::new(48000.);
    let mut live = Patch::default();
    let pad = engine.settings.design.pad;
    let pos = [0.68, 0.26];
    let expected = pad.weights_at(pos);
    live.knobs[196..198].copy_from_slice(&pos);
    engine.configure(
        &bank,
        live,
        LIVE,
        0.,
        Default::default(),
        [Route::default(); CONNECTIONS],
    );
    engine.note_on(0, 60, 0.8, None);
    for _ in 0..512 {
        engine.tick();
    }
    let frame = engine.frame();
    let manual = bank.resolve(&live, LIVE, expected);
    for (a, b) in frame.weights.into_iter().zip(expected) {
        assert!((a - b).abs() < 1e-5);
    }
    for i in DESTINATIONS {
        assert!((frame.knobs[i] - manual.knobs[i]).abs() < 1e-5);
        for s in 0..SOURCES.len() {
            assert!((frame.depth[s][i] - manual.depth[s][i]).abs() < 1e-5);
        }
    }
}

#[test]
fn morph_endpoints_and_overlapping_weights_include_routing() {
    let b = Bank::default();
    let live = Patch::default();
    let a = *b.scene(0).unwrap();
    let c = *b.scene(3).unwrap();
    let mix = |x, y| b.resolve(&live, FIRST, [x, 0., 0., y, 0.]);
    assert_eq!(mix(0., 0.), a);
    assert_eq!(mix(0., 1.), c);
    assert_eq!(mix(1., 1.), a.lerp(&c, 0.5));
    let half = mix(0., 0.5);
    assert_eq!(half, a.lerp(&c, 0.5));
    assert!((half.depth[1][CUTOFF] - 0.1).abs() < 1e-6);
    assert_eq!(
        b.resolve(&live, FIRST, [0.; SLOTS.len()]),
        *b.scene(0).unwrap()
    );
}

#[test]
fn host_ids_are_unique_and_scenes_round_trip_including_names() {
    assert_eq!(
        DESTINATIONS
            .map(|i| NAMES[i])
            .into_iter()
            .collect::<HashSet<_>>()
            .len(),
        DESTINATIONS.len()
    );
    let controls = Controls::default();
    let ids: HashSet<_> = controls.param_map().into_iter().map(|p| p.0).collect();
    assert!(ids.contains(&format!("t47_d_{}_{}", GLIDE_VELOCITY + 1, CHANNEL[CUTOFF] + 1)));
    assert!(controls.scene_route(GLIDE_VELOCITY, 0, None).bipolar);
    for source in [CHORD_SIZE, CHORD_SPAN, GAIN_REDUCTION] {
        assert!(ids.contains(&format!("t47_d_{}_{}", source + 1, CHANNEL[RES] + 1)));
        assert!(!controls.scene_route(source, 4, None).bipolar);
    }
    assert_eq!(
        ids.len(),
        8 + 4 * crate::morph::CONNECTIONS + SLOTS.len() + DESTINATIONS.len() * (1 + SOURCES.len())
    );
    let mut edit = controls.working();
    for key in NOISE_PM..NOISE_END {
        assert!(ids.contains(&format!("t47_v_{}", CHANNEL[key] + 1)));
        assert!(ids.contains(&format!("t47_d_4_{}", CHANNEL[key] + 1)));
        edit.knobs[key] = (key - NOISE_PM + 1) as f32 / 21.;
        edit.depth[3][key] = -0.42;
    }
    for key in FILTER_MODE_Y.into_iter().chain(FILTER_SPREAD) {
        edit.knobs[key] = 0.35;
        edit.depth[0][key] = -0.22;
    }
    edit.knobs[RELEASE] = 0.17;
    edit.knobs[CUT3] = 0.37;
    edit.knobs[CHAIN_ORDER] = 1.;
    edit.depth[0][BLEND_X] = 0.15;
    edit.depth[1][BLEND_Y] = -0.3;
    edit.depth[20][core_axes(2)[1]] = -0.53;
    edit.depth[GLIDE_VELOCITY][CUTOFF] = 0.35;
    edit.depth[CHORD_SIZE][CUTOFF] = -0.15;
    edit.depth[CHORD_SPAN][POS_B] = 0.28;
    edit.depth[GAIN_REDUCTION][RES] = -0.25;
    edit.depth[0][DRIVE_B] = -0.4;
    controls.bank.write().save(3, &edit);
    controls.bank.write().slots[3].as_mut().unwrap().name = "Glint".into();
    first_mut(&mut controls.bank.write()).knobs[CUTOFF] = 0.91;
    assert!(*controls.keep_patch_tails.read());
    *controls.keep_patch_tails.write() = false;
    let load = Controls::default();
    load.deserialize_fields(&controls.serialize_fields());
    assert!(!*load.keep_patch_tails.read());
    let bank = load.bank.read();
    assert_eq!(bank.slots[3].as_ref().unwrap().name, "Glint");
    assert_eq!(*bank.scene(3).unwrap(), edit);
}

#[test]
fn fade_interrupts_from_the_current_position() {
    let mut e = Engine::new(48000.);
    let mut a = Patch::default();
    let mut b = a;
    a.knobs[CUTOFF] = 0.;
    b.knobs[CUTOFF] = 1.;
    e.target(a, FIRST, 0.);
    e.target(b, FIRST + 1, 0.25);
    for _ in 0..6000 {
        e.tick();
    }
    assert!((e.frame().knobs[CUTOFF] - 0.5).abs() < 0.001);
    e.target(a, FIRST, 0.25);
    e.tick();
    assert!((e.frame().knobs[CUTOFF] - 0.5).abs() < 0.001);
    for _ in 1..12000 {
        e.tick();
    }
    assert_eq!(e.frame().knobs[CUTOFF], 0.);
    assert!(!e.active());
}

#[test]
fn voice_shapers_are_independent_and_bypass_exactly() {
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
    for k in [DRIVE_A, DRIVE_B, MIX, FILTER_TONES[0] + 2] {
        p.knobs[k] = 0.;
    }
    let dry = render(p);
    for k in [DRIVE_A, DRIVE_B, MIX, FILTER_TONES[0] + 2] {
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
    link_adsr(&mut p.knobs);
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
    for row in &mut p.depth {
        for i in DESTINATIONS {
            row[i] = 1.;
        }
    }
    for i in DESTINATIONS {
        p.depth[1][i] = -1.;
    }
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
                e.target(Patch::default(), FIRST, 0.1);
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
    mix.update(&bank, [0.; SLOTS.len()], routes);
    let weight = |lfo| {
        let mut values = [0.; SOURCES.len()];
        values[0] = lfo;
        values[4] = 1.;
        mix.weights(values, None)
    };
    assert_eq!(weight(-1.), [0.; SLOTS.len()]);
    assert_eq!(weight(0.)[2], 0.5);
    assert_eq!(
        mix.blend(bank.scene(0).unwrap(), weight(1.)),
        *bank.scene(2).unwrap()
    );
    routes[connection(0, 0)].depth = 1.;
    routes[connection(2, 2)] = Route {
        per_note: true,
        depth: -0.5,
        ..Route::default()
    };
    mix.update(&bank, [0., 0., 0.25, 0., 0.], routes);
    let weights = mix.weights([1.; SOURCES.len()], Some([1.; SOURCES.len()]));
    assert_eq!(weights[2], 0.75);
    let weights = mix.weights([1.; SOURCES.len()], Some([0.; SOURCES.len()]));
    assert_eq!(
        mix.blend(bank.scene(0).unwrap(), weights),
        bank.scene(0).unwrap().lerp(&*bank.scene(2).unwrap(), 0.5)
    );
    routes[connection(0, 0)].bipolar = true;
    routes[connection(0, 2)].bypass = true;
    routes[connection(2, 2)].bipolar = true;
    mix.update(&bank, [0.5, 0., 0.25, 0., 0.], routes);
    assert_eq!(
        mix.weights([-0.25; SOURCES.len()], Some([0.; SOURCES.len()])),
        [0.25, 0., 0.75, 0., 0.]
    );
    assert_eq!(scene_drop(0.8), -0.8);
}

#[test]
fn global_chord_gate_and_per_note_sources_follow_sustain() {
    let mut engine = Engine::new(48000.);
    let mut bank = Bank::default();
    first_mut(&mut bank).knobs[SUSTAIN] = 1.;
    first_mut(&mut bank).knobs[ATTACK] = 0.28;
    let mut routes = [Route::default(); CONNECTIONS];
    for (s, i, per_note) in [(0, 0, false), (2, 1, false), (2, 2, true), (3, 3, true)] {
        routes[connection(s, i)] = Route {
            depth: 1.,
            per_note,
            ..Route::default()
        };
    }
    engine.configure(&bank, *bank.scene(0).unwrap(), FIRST, 0., [0.; SLOTS.len()], routes);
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
            *bank.scene(0).unwrap(),
            cue,
            0.25,
            [0., 0.2, 0., 0., 0.],
            c.routes(preview),
        );
    };
    set(&mut e, FIRST, None);
    e.note_on(0, 60, 0.9, None);
    set(&mut e, FIRST + 1, None);
    for _ in 0..6000 {
        e.tick();
    }
    let previous = e.frame();
    set(&mut e, FIRST + 1, Some(Preview::Scene(0, 2, None)));
    e.tick();
    assert!(e.frame().modulating);
    assert_ne!(e.frame().knobs, previous.knobs);
    set(&mut e, FIRST + 1, None);
    for _ in 0..8 {
        e.tick();
    }
    assert!(!e.frame().modulating);
    assert!((e.frame().knobs[POS_A] - previous.knobs[POS_A]).abs() < 0.002);
    assert_eq!(c.routes(None), std::array::from_fn(|i| Route::initial(pair(i).0)));
}

#[test]
fn full_scene_matrix_and_self_modulation_are_bounded_and_allocation_free() {
    let mut e = Engine::new(48000.);
    let mut bank = Bank::default();
    let mut extreme = *bank.scene(0).unwrap();
    extreme.knobs.fill(1.);
    for row in &mut extreme.depth {
        for i in DESTINATIONS {
            row[i] = 1.;
        }
    }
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
                *bank.scene(0).unwrap(),
                FIRST + block % SLOTS.len(),
                0.4,
                [0.5; SLOTS.len()],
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
    engine.configure(&bank, *bank.scene(0).unwrap(), FIRST, 0., [0.; SLOTS.len()], routes);
    engine.tick();
    engine.note_on(0, 57, 1., None);
    let target = *bank.scene(2).unwrap();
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
    let mut src = [0.; SOURCES.len()];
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
    let mut p = *b.scene(0).unwrap();
    p.knobs[ENV2] = 0.6;
    p.depth[11][ENV2] = 0.3;
    b.save(2, &p);
    b.save(3, &p);
    assert_eq!(*b.scene(2).unwrap(), p);
    for scene in b.slots.iter_mut().flatten() {
        scene.sound.knobs[GLIDE] = 0.25;
        let comp = effect(crate::effects::COMP);
        scene.sound.knobs[comp..comp + STRIDE].copy_from_slice(&[0.1, 0.8, 0.1, 0.5, 0., 0.5, 1.]);
    }
    let mut engine = Engine::new(48000.);
    for s in 5..SOURCES.len() {
        if matches!(s, STRIKE_SOURCE | MAIN_MOD | AUX_MOD) || ORBIT_MOTION_SOURCES.contains(&s) {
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
            engine.configure(&b, *b.scene(0).unwrap(), FIRST, 0., [0.; SLOTS.len()], routes);
            engine.note_on(0, 57, 0.8, None);
            engine.pressure(0, 0.6);
            engine.cc(0, 74, 0.5);
            if s == PITCH_WHEEL {
                engine.bend(0, 0.75);
            } else if matches!(s, GLIDE_VELOCITY | CHORD_SPAN) {
                engine.note_on(0, 69, 0.8, None);
            }
            for _ in 0..1600 {
                engine.tick();
            }
            let frame = engine.frame();
            let n = if i % 2 == 1 {
                frame.sources[s]
            } else {
                frame.shared[s]
            };
            let n = if bipolar_source(s) { (1. + n) * 0.5 } else { n };
            assert!(n > 0. && n <= 1.);
            assert_eq!(frame.weights[i], n);
            assert_eq!(pair(connection(s, i)), (s, i));
            let mut sound = *b.scene(0).unwrap();
            sound.depth[s][OUT] = -0.5;
            assert!(sound.modulate(frame.sources)[OUT] < b.scene(0).unwrap().knobs[OUT]);
        }
    }
}

#[test]
fn extra_envelopes_have_distinct_timing_gates_and_pedal_release() {
    let mut e = Engine::new(48000.);
    let mut b = Bank::default();
    first_mut(&mut b).knobs[32] = 0.01;
    first_mut(&mut b).knobs[35] = 0.05;
    first_mut(&mut b).knobs[36] = 0.8;
    e.configure(
        &b,
        *b.scene(0).unwrap(),
        FIRST,
        0.,
        [0.; SLOTS.len()],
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
        e.configure(&b, *b.scene(0).unwrap(), FIRST, 0., [0.; SLOTS.len()], routes);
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
fn oscillator_history_tracks_each_source_before_sends_and_clears_on_bypass() {
    for stereo in [0, 2] {
        let mut engine = Engine::new(48000.);
        let mut library = crate::assets::Library::default();
        let mut patch = Patch::default();
        patch.depth.fill([0.; N]);
        for pos in POSITIONS {
            patch.knobs[pos + 4] = 0.6;
        }
        for send in FILTER_SENDS {
            patch.knobs[send..send + 4].fill(0.);
        }
        engine.settings.design.lfos[0].stereo = stereo;
        engine.configure(&Bank::default(), patch, LIVE, 0., [0.; SLOTS.len()], [Route::default(); CONNECTIONS]);
        engine.note_on(0, 60, 1., None);
        for bypass in [None, Some(0), Some(1), Some(2)] {
            library.bypass = std::array::from_fn(|i| bypass == Some(i));
            pleasant_test::assert_no_allocations_or_frees(|| {
                engine.render(&library, 0..2048, |_, _| {});
            });
            let history = engine.frame().osc_history;
            for i in 0..3 {
                let live = (0..OSC_HISTORY).any(|n| history.sample(n, i).abs() > 0.001);
                assert_eq!(live, bypass != Some(i), "oscillator {i}, stereo {stereo}");
            }
        }
    }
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
    assert_eq!(*b.scene(3).unwrap(), p);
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
        player.tick::<2>(0, &lib, k, hz, 48000., [1., 0., 0., 0., 0., 0.])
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
    p.knobs[FILTER_TONES[1]] = crate::studio::core_value(crate::studio::CORE_CASCADE_24);
    p.knobs[FILTER_TONES[1] + 2] = 0.25;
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
    v["slots"][0]["sound"]["knobs"]
        .as_array_mut()
        .unwrap()
        .resize(494, serde_json::json!(0.5));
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
    let mut start = *b.scene(0).unwrap();
    start.depth[1][69] = 0.84;
    let mut end = *b.scene(1).unwrap();
    end.depth[10][CUTOFF] = -0.75;
    for dense in [false, true] {
        if dense {
            for row in &mut first_mut(&mut b).depth {
                for i in DESTINATIONS {
                    row[i] = 0.1;
                }
            }
        }
        m.update(&b, [0.; SLOTS.len()], routes);
        let mut routing = SoundRoutes::default();
        routing.collect(&m, &start, &end);
        let mut buffer = Box::<SceneMix>::default();
        for step in 0..=32 {
            let t = step as f32 / 32.;
            let cue = start.lerp(&end, t);
            buffer.cue_changed();
            let sources = std::array::from_fn(|s| if s < 2 { 2. * t - 1. } else { t });
            for weights in [[t, 0., 0., 0., 0.], [t, 1. - t, 0.6, 0.8, 0.]] {
                let mixed = m.blend(&cue, weights);
                assert_eq!(
                    routing.apply_shared(&mixed, (&sources).into(), &design),
                    design.modulate(&mixed, (&sources).into())
                );
                let sound = buffer.mix(&routing, &m, &cue, weights);
                assert_eq!(sound.knobs, mixed.knobs);
                assert!(sound.depth == mixed.depth);
                assert_eq!(
                    routing.apply_shared(sound, (&sources).into(), &design),
                    design.modulate(&mixed, (&sources).into())
                );
            }
        }
    }
}

#[test]
fn per_note_mix_invalidates_removed_routes_and_keeps_each_voice_independent() {
    let mut mix = Box::<SceneMix>::default();
    let mut routes = SoundRoutes::default();
    let mut mixer = Mixer::default();
    let mut bank = Bank::empty();
    let mut cue = Patch::default();
    cue.depth.fill([0.; N]);
    let mut design = crate::modulation::Design::default();
    design.cycle(0, CUTOFF, false);
    let mut connections = [Route::default(); CONNECTIONS];
    connections[connection(VELOCITY, 0)].depth = 0.75;
    connections[connection(VELOCITY, 0)].per_note = true;
    let weights = [0.37, 0., 0., 0., 0.];
    let keys: Vec<_> = DESTINATIONS
        .into_iter()
        .filter(|i| !ORBIT_CONTROLS.contains(i))
        .collect();
    for count in [95, 96, 1023, 1024, 1500, 1, 0] {
        let mut destination = cue;
        for j in 0..count {
            destination.depth[j / keys.len()][keys[j % keys.len()]] = 0.23;
        }
        bank.save(0, &destination);
        mixer.update(&bank, [0.; SLOTS.len()], connections);
        routes.collect(&mixer, &cue, &cue);
        mix.invalidate();
        let expected = mixer.blend(&cue, weights);
        for v in [0.4, -0.8] {
            let sources = [v; SOURCES.len()];
            let reference = design.modulate(&expected, (&sources).into());
            pleasant_test::assert_no_allocations_or_frees(|| {
                let sound = mix.mix(&routes, &mixer, &cue, weights);
                assert!(sound.depth == expected.depth);
                let actual = routes.apply_shared(sound, (&sources).into(), &design);
                assert_eq!(actual.map(f32::to_bits), reference.map(f32::to_bits));
            });
        }
    }
}

#[test]
fn dense_direct_routes_match_full_modulation_and_reject_conditioning() {
    let mut patch = Patch::default();
    patch.depth.fill([0.; N]);
    for s in 0..16 {
        for &i in &DESTINATIONS[..32] {
            patch.depth[s][i] = (s as f32 - 7.5) * 0.017;
        }
    }
    let mut routes = SoundRoutes::default();
    let mut design = crate::modulation::Design::default();
    let mixer = Mixer::default();
    routes.collect(&mixer, &patch, &patch);
    assert!(routes.direct(&design));
    let sources = std::array::from_fn(|i| (i as f32 * 0.31).sin());
    let expected = design.modulate(&patch, (&sources).into());
    pleasant_test::assert_no_allocations_or_frees(|| {
        let actual = routes.apply_direct(&patch, &sources);
        assert_eq!(actual.map(f32::to_bits), expected.map(f32::to_bits));
    });
    design.timing.0[0].key = crate::timing::id(0, POS_A);
    assert!(!routes.direct(&design));
    design.timing = Default::default();
    *design.modifiers.get_mut(1, POS_A) = crate::modulation::MUTE;
    assert!(!routes.direct(&design));
    *design.modifiers.get_mut(1, POS_A) = 0;
    *design.map_mut(2, POS_A, false) = 1;
    assert!(!routes.direct(&design));
    *design.map_mut(2, POS_A, false) = 0;
    patch.depth[GAIN_REDUCTION][effect(crate::effects::COMP) + 5] = 1.;
    routes.collect(&mixer, &patch, &patch);
    assert!(!routes.direct(&design));
}

#[test]
fn oscillator_sends_and_filter_scene_moves_are_independent() {
    let mut bank = Bank::default();
    let mut p = *bank.scene(0).unwrap();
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
    p.knobs[FILTER_TONES[1]] = crate::studio::core_value(crate::studio::CORE_CASCADE_24);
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
    assert_eq!(*saved.scene(3).unwrap(), p);
}

#[test]
fn enabling_and_disabling_unrouted_stereo_lfo_preserves_filter_history() {
    let render = |offset| {
        let mut e = Engine::new(48000.);
        let mut b = Bank::default();
        first_mut(&mut b).depth.fill([0.; N]);
        first_mut(&mut b).knobs[SERIES] = 0.5;
        first_mut(&mut b).knobs[SEND + 4] = 0.3;
        first_mut(&mut b).knobs[FILTER_TONES[1]] =
            crate::studio::core_value(crate::studio::CORE_CASCADE_24);
        let mut data = [[0.; 2]; 3072];
        pleasant_test::assert_no_allocations_or_frees(|| {
            for (i, part) in data.chunks_mut(1024).enumerate() {
                e.settings.design.lfos[0].stereo = if i == 1 { offset } else { 0 };
                e.configure(
                    &b,
                    *b.scene(0).unwrap(),
                    FIRST,
                    0.,
                    [0.; SLOTS.len()],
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
    first_mut(&mut b).knobs[RELEASE] = 0.;
    first_mut(&mut b).knobs[ATTACK] = 0.;
    link_adsr(&mut first_mut(&mut b).knobs);
    let mut wet = *b.scene(0).unwrap();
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
    e.configure(&b, *b.scene(0).unwrap(), FIRST, 0., [0.; SLOTS.len()], routes);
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
    e.configure(&b, *b.scene(0).unwrap(), FIRST + 3, 0., [0.; SLOTS.len()], routes);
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
    for (s, i) in [(PRESSURE, 1), (SLIDE, 2)] {
        routes[connection(s, i)] = Route {
            depth: 1.,
            per_note: true,
            ..Default::default()
        };
    }
    e.configure(&b, *b.scene(0).unwrap(), FIRST, 0., [0.; SLOTS.len()], routes);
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
    assert_eq!(&f.dots[0][1..3], &[0.66, 0.]);
    assert_eq!(&f.dots[1][1..3], &[0., 0.35]);
    e.expression(2, 60, Some(11), Expression::Pressure(0.4));
    e.expression(2, 60, Some(11), Expression::Slide(0.8));
    e.expression(2, 60, Some(11), Expression::Pitch(-0.5));
    e.expression(2, 60, Some(10), Expression::Pressure(0.9));
    for _ in 0..16 {
        e.tick();
    }
    assert_eq!(e.frame().note, 85.5);
    assert_eq!(&e.frame().dots[1][1..3], &[0.4, 0.8]);
    e.cc(0, 64, 1.);
    e.note_off(1, 58, None, false);
    e.note_off(2, 60, None, false);
    for _ in 0..48000 {
        e.tick();
    }
    assert_eq!(e.frame().voices, 2);
    // The first note has morphed toward the second scene's longer release.
    let patch = b.resolve(b.scene(0).unwrap(), FIRST, e.frame().dots[0]);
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
fn source_retrigger_overrides_linked_envelopes_on_overlap_and_key_return() {
    use crate::performance::{Mode, Retrigger::*, Setup};
    let mut e = Engine::new(48000.);
    let mut p = Patch::default();
    p.knobs[ATTACK] = 0.35;
    p.knobs[SUSTAIN] = 1.;
    link_adsr(&mut p.knobs);
    let levels = |engine: &Engine| {
        let f = engine.frame();
        AMP_SOURCES.map(|i| f.sources[i] > 0.5)
    };
    for mode in [Mode::Mono, Mode::Legato] {
        e.reset();
        let setup = Setup {
            mode,
            retrigger: [Follow, Always, Hold, Always],
            ..Default::default()
        };
        e.set_performance(setup.performance());
        e.target(p, LIVE, 0.);
        let expected = [mode == Mode::Legato, false, true, false];
        pleasant_test::assert_no_allocations_or_frees(|| {
            e.note_on(0, 60, 1., None);
            for _ in 0..4099 {
                e.tick();
            }
            assert_eq!(levels(&e), [true; 4]);
            e.note_on(0, 67, 1., None);
            for _ in 0..32 {
                e.tick();
            }
            assert_eq!(levels(&e), expected);
            for _ in 0..4096 {
                e.tick();
            }
            e.note_off(0, 67, None, false);
            for _ in 0..32 {
                e.tick();
            }
            assert_eq!(levels(&e), expected);
            e.note_off(0, 60, None, false);
            e.note_on(0, 62, 1., None);
            for _ in 0..32 {
                e.tick();
            }
            assert_eq!(levels(&e), [false; 4]);
        });
    }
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
fn mono_priority_holds_skipped_keys_and_resumes_across_channels() {
    use crate::performance::*;
    let mut e = Engine::new(48000.);
    let mut p = Patch::default();
    p.knobs[ATTACK] = 0.32;
    for mode in [Mode::Mono, Mode::Legato] {
        e.reset();
        let mut setup = Setup {
            mode,
            priority: Priority::Low,
            ..Default::default()
        };
        e.set_performance(setup.performance());
        e.target(p, LIVE, 0.);
        let advance = |e: &mut Engine| {
            for _ in 0..16 {
                e.tick();
            }
            e.frame().note
        };
        pleasant_test::assert_no_allocations_or_frees(|| {
            e.note_on(0, 55, 1., Some(1));
            for _ in 0..4096 {
                e.tick();
            }
            e.note_on(1, 67, 0.8, Some(2));
            assert_eq!(advance(&mut e), 55.);
            assert!(e.frame().sources[2] > 0.5);
            assert_eq!(e.held(), (1 << 55) | (1 << 67));
            e.note_on(2, 49, 0.7, Some(3));
            assert_eq!(advance(&mut e), 49.);
            e.note_off(0, 55, Some(1), false);
            assert_eq!(advance(&mut e), 49.);
            e.note_off(2, 49, Some(3), false);
            assert_eq!(advance(&mut e), 67.);
            e.note_on(0, 60, 0.5, Some(4));
            assert_eq!(advance(&mut e), 60.);
            setup.priority = Priority::High;
            e.set_performance(setup.performance());
            assert_eq!(advance(&mut e), 67.);
            e.audition(Some(79), 0.9);
            assert_eq!(advance(&mut e), 79.);
            e.audition(Some(54), 0.9);
            assert_eq!(advance(&mut e), 67.);
            e.audition(None, 0.);
            e.note_on(3, 67, 0.6, Some(5));
            advance(&mut e);
            assert_eq!(e.frame().channel_voices[3], [1, 0]);
            e.note_off(3, 67, Some(5), false);
            advance(&mut e);
            assert_eq!(e.frame().channel_voices[1], [1, 0]);
            e.cc(1, 123, 0.);
            assert_eq!(advance(&mut e), 60.);
            e.note_off(0, 60, Some(4), false);
            assert_eq!(e.held(), 0);
        });
    }
}

#[test]
fn glide_rate_tracks_octave_distance_and_mid_slide_reversals() {
    use crate::performance::*;
    let mut e = Engine::new(48000.);
    let mut p = Patch::default();
    p.knobs[GLIDE] = 0.25; // 125 ms or 125 ms/octave.
    for mode in [Mode::Mono, Mode::Legato, Mode::Poly] {
        for glide_mode in GlideMode::ALL {
            e.reset();
            e.set_performance(
                Setup {
                    mode,
                    glide_mode,
                    ..Default::default()
                }
                .performance(),
            );
            e.target(p, LIVE, 0.);
            e.note_on(0, 48, 0.9, None);
            for _ in 0..32 {
                e.tick();
            }
            assert_eq!(e.frame().note, 48.);
            assert_eq!(e.frame().sources[GLIDE_VELOCITY], 0.);
            e.note_on(0, 72, 0.9, None);
            for _ in 0..3000 {
                e.tick();
            }
            let rate = glide_mode == GlideMode::Rate;
            let halfway = if rate { 54. } else { 60. };
            assert!((e.frame().note - halfway).abs() < 0.03);
            let rising = if rate { 2. / 3. } else { 4. / 5. };
            assert!((e.frame().sources[GLIDE_VELOCITY] - rising).abs() < 1e-5);
            e.note_on(0, 45, 0.9, None);
            for _ in 0..3000 {
                e.tick();
            }
            let back = if rate { 48. } else { 52.5 };
            assert!((e.frame().note - back).abs() < 0.03);
            let falling = if rate { -2. / 3. } else { -5. / 7. };
            assert!((e.frame().sources[GLIDE_VELOCITY] - falling).abs() < 1e-4);
            for _ in 0..3200 {
                e.tick();
            }
            assert_eq!(e.frame().note, 45.);
            assert_eq!(e.frame().sources[GLIDE_VELOCITY], 0.);
            assert_eq!(e.frame().shared[GLIDE_VELOCITY], 0.);
        }
    }
}

#[test]
fn glide_curves_shape_pitch_and_velocity_without_changing_duration() {
    use crate::performance::{GlideCurve, GlideMode, Mode, Setup};
    let mut e = Engine::new(48000.);
    let mut patch = Patch::default();
    patch.knobs[GLIDE] = 0.25;
    for (curve, quarter) in GlideCurve::ALL
        .into_iter()
        .zip([0.25, 0.0625, 0.4375, 0.15625, 0.25])
    {
        for mode in GlideMode::ALL {
            let duration = if mode == GlideMode::Rate { 12000 } else { 6000 };
            e.reset();
            e.set_performance(
                Setup {
                    mode: Mode::Legato,
                    glide_curve: curve,
                    glide_mode: mode,
                    ..Default::default()
                }
                .performance(),
            );
            e.target(patch, LIVE, 0.);
            e.note_on(0, 48, 1., None);
            for _ in 0..32 {
                e.tick();
            }
            e.note_on(0, 72, 1., None);
            let mut steps = 0;
            let mut previous = 48.;
            for sample in 1..=duration + CONTROL * 2 {
                e.tick();
                if sample == duration / 4 {
                    assert!(
                        (e.frame().note - (48. + quarter * 24.)).abs() < 0.1,
                        "{curve:?}"
                    );
                }
                if sample % CONTROL == 0 {
                    let f = e.frame();
                    assert!((previous..=72.).contains(&f.note));
                    if curve == GlideCurve::Steps && f.note != previous {
                        assert_eq!(f.note - previous, 6.);
                        steps += 1;
                    }
                    previous = f.note;
                }
            }
            if curve == GlideCurve::Steps {
                assert_eq!(steps, 4);
            }
            assert_eq!(e.frame().note, 72.);
            assert_eq!(e.frame().sources[GLIDE_VELOCITY], 0.);
            e.note_on(0, 48, 1., None);
            for _ in 0..duration / 4 {
                e.tick();
            }
            let f = e.frame();
            assert!((f.note - (72. - quarter * 24.)).abs() < 0.1);
            if curve == GlideCurve::Steps {
                assert_eq!(f.sources[GLIDE_VELOCITY], 0.);
            } else {
                assert!(f.sources[GLIDE_VELOCITY] < 0.);
            }
            // A reversal starts from the moving pitch, even on a stepped curve.
            e.note_on(0, 84, 1., None);
            e.tick();
            assert!((e.frame().note - f.note).abs() < 0.1);
        }
    }
}

#[test]
fn glide_velocity_drives_sound_and_global_and_per_note_morphs() {
    let mut e = Engine::new(48000.);
    let mut p = Patch::default();
    p.knobs[RES] = 0.5;
    p.depth[GLIDE_VELOCITY][RES] = 0.4;
    let mut routes = [Route::default(); CONNECTIONS];
    for i in 0..2 {
        routes[connection(GLIDE_VELOCITY, i)] = Route {
            depth: 0.4,
            per_note: i == 1,
            ..Route::initial(GLIDE_VELOCITY)
        };
    }
    for (time, note, expected) in [(0., 72, 0.), (0.25, 60, 0.), (0.25, 66, 0.5), (0.25, 54, -0.5)] {
        e.reset();
        p.knobs[GLIDE] = time;
        let mut bank = Bank::empty();
        bank.save(0, &p);
        bank.save(1, &p);
        e.configure(&bank, p, LIVE, 0., [0.5, 0.5, 0., 0., 0.], routes);
        pleasant_test::assert_no_allocations_or_frees(|| {
            e.note_on(0, 60, 1., Some(1));
            for _ in 0..17 {
                e.tick();
            }
            e.note_on(0, note, 0.2, Some(2));
            e.bend(0, 1.);
            e.expression(0, note, Some(2), crate::performance::Expression::Pitch(-9.));
            for _ in 0..512 {
                e.tick();
            }
        });
        let f = e.frame();
        assert_eq!(f.sources[GLIDE_VELOCITY], expected);
        assert_eq!(f.shared[GLIDE_VELOCITY], expected);
        let target = 0.5 + 0.4 * expected;
        assert!((f.values[RES] - target).abs() < 0.001);
        assert_eq!(&f.dots[0][..2], &[target, 0.5]);
        assert_eq!(&f.dots[1][..2], &[target, target]);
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
    p.setup.glide_curve = GlideCurve::EaseOut;
    p.live.depth[SLIDE][GLIDE] = 0.42;
    p.live.depth[GLIDE_VELOCITY][POS_A] = -0.25;
    p.routes[connection(GLIDE_VELOCITY, 4)].depth = 0.6;
    p.bank.save(3, &p.live);
    p.design.cycle(PRESSURE, GLIDE, false);
    p.design.amp_routing.targets.fill(crate::modulation::AmpTarget::OscA);
    p.design.amp_routing.ops[3] = crate::modulation::AmpOp::Multiply;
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
    let data: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(data.get("fade").is_none() && data.get("jump_speed").is_none());
    let mut updated = Box::new((*p).clone());
    updated.bank.slots[3].as_mut().unwrap().biosphere = None;
    updated.live.knobs[CUTOFF] = 0.77;
    assert_eq!(updated.save(&folder, "My patch").unwrap(), path);
    let fitted = Program::load(&path).unwrap();
    assert!((fitted.live.knobs[CUTOFF] - 0.77).abs() < 1e-6);
    assert!(fitted.bank.slots[3].as_ref().unwrap().biosphere.is_some());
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
    let mut src = [0.; SOURCES.len()];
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
            routes.apply_shared(
                SceneMix::default().mix(&routes, &mixer, &p, [0.; SLOTS.len()]),
                (&src).into(),
                &design,
            ),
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
    p.knobs[MATRIX_FM + 1] = 0.5;
    p.depth[0][MATRIX_FM + 1] = 0.4;
    *settings.design.modifiers.get_mut(0, MATRIX_FM + 1) = 10;
    let mut sources = [0.; SOURCES.len()];
    sources[9] = 0.5;
    let mut k = p.knobs;
    let mut cache = crate::modulation::ModCache::default();
    cache.lfos[0].sync(&settings.design.lfos[0]);
    fast.prepare(&p, (&sources).into(), &settings, None, &mut k, 96000.);
    for i in 0..600 {
        fast.apply(&mut k, &settings, &cache, false, 0., 0.);
        let expected = 0.5 + 0.2 * (i as f32 * std::f32::consts::TAU * 320. / 96000.).sin();
        assert!(
            (k[MATRIX_FM + 1] - expected).abs() < 1e-5,
            "{} vs {}",
            k[MATRIX_FM + 1],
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
    p.knobs[SYNC_DEPTH..TONE].fill(1.);
    p.knobs[MATRIX_FM..MATRIX_MIX].fill(1.);
    for i in 0..3 {
        p.knobs[stack(i)] = 1.;
        assert_eq!(voice_count(i, &p.knobs), 16);
        p.depth[i % 2][MATRIX_FM + i * 3 + (i + 1) % 3] = 1.;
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
    for model in 1..crate::studio::CORES.len() {
        let mut rack = Rack::default();
        mem.reset();
        k[TONE] = crate::studio::core_value(model);
        k[155] = 1.;
        k[RES] = 0.93;
        k[158] = 0.83;
        k[PATHS + 2] = 0.12;
        k[CUTOFF] = 0.61;
        rack.prepare(k, k, 60., 96000.);
        let mut energy = 0.;
        pleasant_test::assert_no_allocations_or_frees(|| {
            for n in 0..4800 {
                let y = rack.process_sample(
                    k,
                    [[if n == 0 { 0.4 } else { 0. }; 2], [0.; 2], [0.; 2]],
                    0,
                    &mut mem,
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
    let mut s = [0.; SOURCES.len()];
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
    mixer.update(&Bank::default(), [0.; SLOTS.len()], routes);
    let mut w = mixer.weights(s, None);
    assert!((w[0] - 0.2).abs() < 1e-5);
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
    p.library.engines[0] = crate::assets::Kind::Sample;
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
    p.bank.save(0, &p.live);
    p.bank.save(1, &p.live);
    let mut e = Engine::new(48000.);
    for weight in [0., 0.5, 1.] {
        e.reset();
        e.configure(
            &p.bank,
            *p.live,
            FIRST,
            0.,
            [0., weight, 0., 0., 0.],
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
    let mut src = [0.; SOURCES.len()];
    for level in [0., 1., 0., 0.] {
        src[11] = 0.;
        processor.generate(&settings, &mut src, 10., true);
        assert!((src[11] - level).abs() < 0.001);
    }
}
#[test]
fn audio_rate_preview_matches_saved_route_in_shared_and_per_note_scenes() {
    let render = |per_note, preview, depth| {
        let mut e = Engine::new(48000.);
        let mut p = Patch::default();
        p.knobs[AUDIO] = 0.37;
        if preview {
            e.preview = Some(Preview::Sound(0, CUTOFF, Some(depth)));
        } else {
            p.depth[0][CUTOFF] = depth;
        }
        let mut bank = Bank::default();
        let mut routes = [Route::default(); CONNECTIONS];
        if per_note {
            let mut other = p;
            other.knobs[CUTOFF] = 0.31;
            bank.save(0, &other);
            routes[connection(3, 0)] = Route {
                per_note: true,
                depth: 1.,
                ..Default::default()
            };
        }
        e.configure(&bank, p, LIVE, 0., [0.; SLOTS.len()], routes);
        let mut audio = [[0u32; 2]; 512];
        let library = crate::assets::Library::default();
        pleasant_test::assert_no_allocations_or_frees(|| {
            e.note_on(0, 53, 0.3, None);
            for (i, frame) in audio.iter_mut().enumerate() {
                if i == 67 {
                    e.note_on(0, 65, 0.9, None);
                }
                *frame = e.tick_with(&library).map(f32::to_bits);
            }
        });
        audio
    };
    for per_note in [false, true] {
        let reference = render(per_note, false, 0.42);
        assert!(reference != render(per_note, false, 0.));
        assert!(reference == render(per_note, true, 0.42));
    }
}

#[test]
fn fast_filter_routing_activates_automatically_when_routed() {
    let mut p = Patch::default();
    p.knobs[AUDIO] = 0.5;
    let mut fast = crate::audio_rate::Fast::default();
    let settings = crate::modulation::Settings::default();
    let mut k = p.knobs;
    for depth in [0., 0.3, 0.] {
        p.depth[0][CUTOFF] = depth;
        fast.prepare(&p, (&[0.; SOURCES.len()]).into(), &settings, None, &mut k, 96000.);
        assert_eq!(fast.filter, depth != 0.);
    }
}

#[test]
fn expression_sources_and_scene_depths() {
    use crate::formula::Formula;
    let mut settings = crate::modulation::Settings::default();
    let mut src = [0.; SOURCES.len()];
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
    mixer.update(&bank, [0.; SLOTS.len()], routes);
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
    let mut src = [0.; SOURCES.len()];
    for (key, time, steps) in [
        (id(19, CUTOFF), 0, 2),
        (id(19, N), 7, 0),
        (id(19, N + 1), 0, 1),
    ] {
        assert!(timing.set(Setting {
            key,
            time,
            steps,
            fall: 0
        }));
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
    mixer.update(&Bank::default(), [0.; SLOTS.len()], routes);
    assert_eq!(&mixer.mix_feeds(mixer.manual, a, None)[..2], &[0.325, 1.]);
}

#[test]
fn release_follows_drawn_stages_on_seven_and_eight() {
    use crate::modulation::*;
    let mut settings = Settings::default();
    let curves = &mut settings.design.curves;
    curves.hold[2] = 1;
    curves.hold[3] = 2;
    curves.shapes[4].division = 5;
    curves.shapes[5].division = 5;
    let mut x = Extra::start(44);
    let k = Patch::default().knobs;
    let mut src = [0.; SOURCES.len()];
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
fn amp_routing_all_destination_combinations() {
    use crate::modulation::AmpTarget;
    for mask in 0..16 {
        let mut targets = AmpTarget::Off;
        for source in 0..4 {
            if mask & (1 << source) != 0 {
                targets.toggle(source);
            }
        }
        let saved = serde_json::to_string(&targets).unwrap();
        let restored: AmpTarget = serde_json::from_str(&saved).unwrap();
        for source in 0..4 {
            assert_eq!(restored.includes(source), mask & (1 << source) != 0);
            let mut changed = restored;
            changed.toggle(source);
            assert_ne!(changed.includes(source), restored.includes(source));
            changed.toggle(source);
            assert_eq!(changed, restored);
        }
    }
}

#[test]
fn amp_routing_combines_before_velocity_and_gates_unassigned_sources() {
    use crate::modulation::{AmpOp::*, AmpRouting, AmpTarget::*};
    let mut routing = AmpRouting::default();
    let env = [0.25, 0.5, 0.5, 0.5];
    assert_eq!(routing.levels(env, 0.), env);
    routing.targets = [OscA; 4];
    assert_eq!(routing.levels(env, 1.), [1.; 4]);
    routing.ops = [Add, Add, Multiply, Multiply];
    assert_eq!(routing.levels(env, 0.), [0.1875, 0., 0., 0.]);
    routing.ops = [Multiply; 4];
    assert_eq!(routing.levels(env, 0.), [0.03125, 0., 0., 0.]);
    routing.targets = [OscABCFeed, OscAB, OscB, Off];
    routing.ops = [Add, Multiply, Add, Add];
    assert_eq!(routing.levels(env, 1.), [0.125, 0.375, 0.25, 0.25]);
    routing.targets = [Feed, OscC, OscB, OscA];
    assert_eq!(routing.levels(env, 0.), [0.5, 0.5, 0.5, 0.25]);
}

#[test]
fn amp_routing_changes_audio_in_both_render_paths() {
    use crate::modulation::{AmpOp, AmpTarget};
    let render = |osc: usize, op, block| {
        let lib = crate::assets::Library::default();
        let mut synth = Engine::new(48000.);
        synth.settings.design.lfos[0].stereo = 2;
        synth.settings.design.amp_routing.targets = [AmpTarget::OscA; 4];
        synth.settings.design.amp_routing.ops = [op; 4];
        let mut patch = Patch::default();
        patch.depth.fill([0.; N]);
        for (j, pos) in POSITIONS.into_iter().enumerate() {
            patch.knobs[pos + 4] = if osc == j { 0.65 } else { 0. };
        }
        for a in ADSR {
            patch.knobs[a..a + 4].copy_from_slice(&[0., 0., 0.5, 0.55]);
        }
        patch.knobs[AUX] = 0.;
        synth.configure(
            &Bank::default(),
            patch,
            LIVE,
            0.,
            [0.; SLOTS.len()],
            [crate::morph::Route::default(); crate::morph::CONNECTIONS],
        );
        synth.note_on(0, 60, 0.7, None);
        let mut audio = vec![[0.; 2]; 4096];
        for (part, frames) in audio.chunks_mut(2048).enumerate() {
            if part == 1 {
                synth.note_off(0, 60, None, false);
            }
            pleasant_test::assert_no_allocations_or_frees(|| {
                for group in frames.chunks_mut(if block { CONTROL } else { 1 }) {
                    synth.render_chunk(&lib, group);
                }
            });
        }
        audio
    };
    let peak = |x: &[[f32; 2]]| x.iter().flatten().map(|s| s.abs()).fold(0., f32::max);
    let sum = render(0, AmpOp::Add, true);
    let product = render(0, AmpOp::Multiply, true);
    let free = render(1, AmpOp::Add, true);
    assert!(peak(&sum[1024..2048]) > 4. * peak(&product[1024..2048]));
    assert!(peak(&sum[3072..]) > 0.001);
    assert!(peak(&free[1024..2048]) > 0.001);
    assert!(peak(&free[3072..]) < 0.0001);
    for (osc, op, audio) in [(0, AmpOp::Add, sum), (0, AmpOp::Multiply, product), (1, AmpOp::Add, free)] {
        let reference = render(osc, op, false);
        assert!(audio == reference);
    }
}

#[test]
fn envelope_link_blends_both_running_shapes_with_cc1_and_survives_reload() {
    let mut p = crate::program::Program::shipped(0);
    p.live.depth = [[0.; N]; SOURCES.len()];
    p.live.knobs[AMP_LINK] = 0.;
    p.live.knobs[LINK_ADSR..LINK_ADSR + 4].copy_from_slice(&[0., 0., 0.9, 0.4]);
    for (i, a) in ADSR.into_iter().enumerate() {
        p.live.knobs[a..a + 4].copy_from_slice(&[0., 0., 0.1 * (i + 1) as f32, 0.1]);
    }
    p.live.depth[MOD_WHEEL][AMP_LINK] = 1.;
    let restored: crate::program::Program =
        serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    assert_eq!(p.live, restored.live);
    let mut engine = Engine::new(48000.);
    engine.target(*restored.live, LIVE, 0.);
    engine.note_on(0, 60, 1., None);
    for wheel in [0., 0.5, 1., 0.25, 0.] {
        engine.cc(0, 1, wheel);
        for _ in 0..2048 {
            assert!(engine.tick().into_iter().all(f32::is_finite));
        }
        let frame = engine.frame();
        for (i, s) in AMP_SOURCES.into_iter().enumerate() {
            let expected = 0.1 * (i + 1) as f32 * (1. - wheel) + 0.9 * wheel;
            assert!(
                (frame.sources[s] - expected).abs() < 0.001,
                "wheel {wheel}, row {i}, got {}",
                frame.sources[s],
            );
        }
    }
}

#[test]
fn source_envelopes_have_independent_releases_and_free_modulators_start_empty() {
    let initial = crate::program::Program::shipped(0);
    for src in 17..=20 {
        assert!(initial.live.depth[src].iter().all(|&v| v == 0.));
        assert!(
            (0..SLOTS.len()).all(|i| initial.routes[crate::morph::connection(src, i)].depth == 0.)
        );
    }
    for (j, a) in ADSR.into_iter().enumerate() {
        let mut engine = Engine::new(48000.);
        let mut p = Patch::default();
        for (row, key) in ADSR.into_iter().enumerate() {
            p.knobs[key..key + 4].copy_from_slice(&[0., 0., 1., 0.]);
            if row < 3 {
                p.knobs[POSITIONS[row] + 4] = if row == j { 0.7 } else { 0. };
            }
        }
        p.knobs[AUX] = if j == 3 { 0.7 } else { 0. };
        p.knobs[a + 3] = 0.52;
        p.knobs[AMP_LINK] = 0.;
        engine.target(p, LIVE, 0.);
        engine.note_on(0, 60, 1., None);
        for _ in 0..512 {
            engine.tick();
        }
        engine.note_off(0, 60, None, false);
        for _ in 0..512 {
            engine.tick();
        }
        let f = engine.frame();
        for (row, s) in AMP_SOURCES.into_iter().enumerate() {
            assert_eq!(f.sources[s] > 0.1, row == j, "row {row}, long release {j}");
        }
        let peak = (0..1024).map(|_| engine.tick()[0].abs()).fold(0., f32::max);
        assert!(peak > 0.001, "silent release {j}");
    }
}

#[test]
fn matrix_audio_rate_drives_zero_depth_and_respects_mix() {
    let render = |p| {
        let mut engine = Engine::new(48000.);
        engine.target(p, LIVE, 0.);
        engine.note_on(0, 48, 1., None);
        (0..2048).map(|_| engine.tick()[0]).collect::<Vec<_>>()
    };
    for (lfo, key) in [
        (0, MATRIX_FM + 1),
        (1, MATRIX_RING + 1),
        (0, NOISE_FM),
        (1, NOISE_RING),
    ] {
        let mut p = Patch::default();
        p.knobs[AUDIO + lfo] = 0.5;
        let dry = render(p);
        p.depth[lfo][key] = 0.75;
        assert_ne!(render(p), dry);
        p.knobs[MATRIX_MIX] = 0.;
        assert_eq!(render(p), dry);
    }
}

#[test]
fn noise_matrix_routes_work_in_both_directions_before_level() {
    let render = |p| {
        let mut engine = Engine::new(48000.);
        engine.target(p, LIVE, 0.);
        engine.note_on(0, 52, 1., None);
        (0..768).map(|_| engine.tick()[0]).collect::<Vec<_>>()
    };
    for key in NOISE_PM..NOISE_END {
        let (group, to, from) = matrix_address(key).unwrap();
        assert_eq!(matrix_key(group, to, from), key);
        let mut p = Patch::default();
        for (j, pos) in POSITIONS.into_iter().enumerate() {
            p.knobs[pos + 4] = if j == to { 0.7 } else { 0. };
        }
        p.knobs[AUX] = if to == 3 { 0.7 } else { 0. };
        let dry = render(p);
        assert!(dry.iter().any(|v| v.abs() > 0.0001), "{}", NAMES[key]);
        p.knobs[key] = 0.75;
        let wet = render(p);
        assert!(
            wet.iter().zip(&dry).any(|(a, b)| (a - b).abs() > 0.0001),
            "{}",
            NAMES[key]
        );
        p.knobs[MATRIX_MIX] = 0.;
        assert!(render(p) == dry, "{}", NAMES[key]);
    }
}

#[test]
fn noise_matrix_respects_oscillator_bypass_and_zero_feed_level() {
    let mut library = crate::assets::Library::default();
    library.bypass[0] = true;
    let render = |patch| {
        let mut engine = Engine::new(48000.);
        engine.target(patch, LIVE, 0.);
        engine.note_on(0, 52, 1., None);
        let mut audio = [[0.; 2]; 512];
        engine.render_with_inputs(
            &library,
            0..512,
            |_, _| ([0.; 2], [0.; 2]),
            |i, pair| audio[i] = pair,
        );
        audio
    };
    let mut patch = Patch::default();
    for pos in POSITIONS {
        patch.knobs[pos + 4] = 0.;
    }
    patch.knobs[AUX] = 0.5;
    let dry = render(patch);
    assert!(dry.iter().any(|v| v[0].abs() > 0.001));
    for group in 0..3 {
        patch.knobs[matrix_key(group, 3, 0)] = 1.;
    }
    assert!(render(patch) == dry);
    patch.knobs[AUX] = 0.;
    patch.knobs[NOISE_PM..NOISE_END].fill(0.75);
    assert!(render(patch).iter().all(|v| *v == [0.; 2]));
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
    p.knobs[NOISE_PM..NOISE_END].fill(0.85);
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
    assert_eq!(f.weights, [0.; SLOTS.len()]);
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
fn shared_table_blocks_match_sample_rendering_across_scene_and_rate_changes() {
    use crate::assets::{Library, OscRate};
    let mut lib = Library::default();
    let mut p = Patch::default();
    p.knobs[stack(0)] = 0.85;
    p.knobs[stack(0) + 3] = 0.27;
    p.knobs[OSC_SYMMETRY[1]] = 0.33;
    p.knobs[POS_C + 4] = 0.57;
    p.knobs[RELEASE] = 0.;
    link_adsr(&mut p.knobs);
    let mut scene = p;
    scene.knobs[CUTOFF] = 1.;
    scene.knobs[SEND + 5] = 0.7;
    scene.knobs[SERIES] = 0.32;
    scene.knobs[PATHS + 2] = 0.42;
    for (key, kind) in core_corners(0).into_iter().zip([13, 14, 10, 16]) {
        scene.knobs[key] = crate::studio::core_value(kind);
    }
    let [x, y] = core_axes(0);
    scene.knobs[x] = 0.56;
    scene.knobs[y] = 0.42;
    scene.knobs[TONE + 1] = 0.57;
    scene.knobs[TONE + 4] = 0.33;
    scene.depth[0][x] = 0.4;
    let mut bank = Bank::empty();
    bank.save(0, &scene);
    let mut routes = [Route::default(); CONNECTIONS];
    routes[connection(VELOCITY, 0)] = Route {
        depth: 1.,
        per_note: true,
        ..Default::default()
    };
    let mut block = Engine::new(48000.);
    let mut single = Engine::new(48000.);
    let mut pos = 0;
    for end in [91, 335, 466, 888, 1773, 1827, 2407, 3679] {
        lib.rates[0] = if end == 466 { OscRate::Single } else { OscRate::Double };
        lib.bypass[2] = end == 888;
        for engine in [&mut block, &mut single] {
            let cue = if (888..=1773).contains(&end) { FIRST } else { LIVE };
            engine.configure(&bank, p, cue, 0.13, [0.; SLOTS.len()], routes);
            match end {
                91 => engine.note_on(0, 52, 0.5, None),
                335 => engine.note_on(0, 73, 0.89, None),
                1773 => engine.preview = Some(Preview::Sound(1, RES, Some(0.27))),
                1827 => engine.preview = None,
                3679 => {
                    engine.note_off(0, 52, None, false);
                    engine.note_off(0, 73, None, false);
                }
                _ => (),
            }
        }
        pleasant_test::assert_no_allocations_or_frees(|| {
            block.render(&lib, pos..end, |i, actual| {
                let expected = single.tick_with(&lib);
                assert_eq!(actual.map(f32::to_bits), expected.map(f32::to_bits), "frame {i}");
            });
        });
        let a = block.frame().osc_history;
        let b = single.frame().osc_history;
        for i in 0..OSC_HISTORY {
            for j in 0..3 {
                assert_eq!(a.sample(i, j).to_bits(), b.sample(i, j).to_bits());
            }
        }
        pos = end;
    }
}

#[test]
fn coupled_oscillators_preserve_scalar_feedback_across_event_splits() {
    use crate::assets::Library;
    let library = Library::default();
    let mut patch = Patch::default();
    patch.knobs[SYNC_DEPTH] = 0.47;
    patch.knobs[MATRIX_MIX] = 0.6;
    patch.knobs[matrix_key(0, 0, 1)] = 0.42;
    patch.knobs[matrix_key(1, 1, 0)] = 0.12;
    patch.knobs[TONE + 1] = 0.57;
    patch.knobs[TONE + 4] = 0.28;
    patch.knobs[RELEASE] = 0.;
    link_adsr(&mut patch.knobs);
    for stereo in [0, 2] {
        let mut block = Engine::new(48000.);
        let mut scalar = Engine::new(48000.);
        for engine in [&mut block, &mut scalar] {
            engine.settings.design.lfos[0].stereo = stereo;
            engine.target(patch, LIVE, 0.);
            engine.note_on(0, 58, 0.79, None);
        }
        let mut start = 0;
        for end in [31, 257, 393, 652, 1265, 2801] {
            if start == 652 {
                block.note_off(0, 58, None, false);
                scalar.note_off(0, 58, None, false);
            }
            pleasant_test::assert_no_allocations_or_frees(|| {
                block.render(&library, start..end, |i, actual| {
                    let expected = scalar.tick_with(&library);
                    assert_eq!(
                        actual.map(f32::to_bits),
                        expected.map(f32::to_bits),
                        "frame {i}"
                    );
                });
            });
            start = end;
        }
    }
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
        link_adsr(k);
        k[DRIVE_A + 1] = 0.86;
        k[POS_C + 4] = 0.37;
        k[stack(2)] = 1.; // all 16 unison lanes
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
            k[FILTER_TONES[1]] = crate::studio::core_value(crate::studio::CORE_CASCADE_24);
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
                patch.knobs[MATRIX_FM + 1] = 0.43;
                patch.knobs[AUDIO] = 0.34;
                patch.depth[0][DRIVE_A] = 0.2;
            }
            if end == 1591 {
                patch.knobs[MATRIX_FM + 1] = 0.;
                patch.knobs[AUDIO] = 0.;
            }
            synth.configure(
                &bank,
                patch,
                LIVE,
                0.,
                [0.; SLOTS.len()],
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
                *z = rack.process_sample(&k, [[sample; 2], [0.; 2], [0.; 2]], 0, &mut mem);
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
        for k in DESTINATIONS.into_iter().chain(N..N + SLOTS.len()) {
            let key = crate::timing::id(s, k);
            assert!(ids.insert(key));
            assert_eq!(
                key as usize,
                1 + s * (DESTINATIONS.len() + SLOTS.len()) + if k < N { CHANNEL[k] } else { DESTINATIONS.len() + (k - N) }
            );
        }
    }
    let mut bank = Bank::default();
    let mut patch = *bank.scene(0).unwrap();
    patch.knobs[CURVE_Y] = 0.8;
    patch.knobs[N - 1] = 0.55;
    patch.depth[20][N - 1] = 0.23;
    bank.save(3, &patch);
    let loaded: Bank = serde_json::from_slice(&serde_json::to_vec(&bank).unwrap()).unwrap();
    let dest = *loaded.scene(3).unwrap();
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
    library.clips[0] = Some(tone(0));
    library.store(2, &Default::default());
    library.clips[0] = Some(tone(1));
    library.store(1, &Default::default());
    library.store(0, &Default::default());
    library.clips[0] = library.snapshots[2].as_ref().unwrap().clips[0].clone();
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
    synth.configure(&bank, patch, LIVE, 0., [0.; SLOTS.len()], routes);
    synth.select_structure(&lib);
    synth.note_on(0, 60, 0.9, None);
    let left = energy(&mut synth, &lib);
    assert!(left[0] > 0.01 && left[1] < 0.00001, "{left:?}");
    let mut halfway = [0.; SLOTS.len()];
    halfway[0] = 0.5;
    synth.configure(&bank, patch, LIVE, 0., halfway, routes);
    let middle = energy(&mut synth, &lib);
    assert!(
        middle[0] > 0.01 && (middle[0] - middle[1]).abs() < 0.0001,
        "{middle:?}"
    );
    routes[connection(9, 0)].depth = 1.;
    synth.settings.macros[0] = 1.;
    synth.configure(&bank, patch, LIVE, 0., [0.; SLOTS.len()], routes);
    let right = energy(&mut synth, &lib);
    assert!(right[1] > 0.01 && right[0] < 0.00001, "{right:?}");
    synth.isolate(&bank, 0);
    let solo = energy(&mut synth, &lib);
    assert!(solo[1] > 0.01 && solo[0] < 0.00001, "{solo:?}");
    lib.snapshots.fill(None);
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
        first_mut(&mut b).knobs[4] = 1.0;
        first_mut(&mut b).knobs[9] = 0.0;
        first_mut(&mut b).knobs[46] = 0.0;
        first_mut(&mut b).knobs[CUTOFF] = 1.0;
        first_mut(&mut b).knobs[ATTACK] = 0.0;
        first_mut(&mut b).knobs[SUSTAIN] = 1.0;
        first_mut(&mut b).knobs[OUT] = 0.875;
        engine.set_io_caps(true, true);
        engine.select_structure(&lib);
        engine.configure(
            &b,
            *b.scene(0).unwrap(),
            FIRST,
            0.,
            [0.; SLOTS.len()],
            [Route::default(); CONNECTIONS],
        );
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
        first_mut(&mut b).knobs[4] = 1.0;
        first_mut(&mut b).knobs[9] = 0.0;
        first_mut(&mut b).knobs[46] = 0.0;
        first_mut(&mut b).knobs[CUTOFF] = 1.0;
        first_mut(&mut b).knobs[ATTACK] = 0.0;
        first_mut(&mut b).knobs[SUSTAIN] = 1.0;
        first_mut(&mut b).knobs[grain(0)] = 1.0;
        first_mut(&mut b).knobs[grain(0) + 1] = 0.15;
        first_mut(&mut b).knobs[grain(0) + 2] = 0.45;
        first_mut(&mut b).knobs[grain(0) + 3] = 0.7;
        first_mut(&mut b).knobs[OUT] = 0.875;
        engine.set_io_caps(true, true);
        engine.select_structure(&lib);
        engine.configure(
            &b,
            *b.scene(0).unwrap(),
            FIRST,
            0.,
            [0.; SLOTS.len()],
            [Route::default(); CONNECTIONS],
        );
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

    // 3. Direct send passes Main stereo audio through the effects rack with zero notes held.
    {
        let mut engine = Engine::new(sr);
        let lib = Library::default();
        let mut b = Bank::default();
        first_mut(&mut b).knobs[IN_THRU_LEVEL] = 0.8;
        first_mut(&mut b).knobs[OUT] = 0.875;
        engine.set_io_caps(true, true);
        engine.settings.design.input.thru = ThruMode::Midi;
        engine.configure(
            &b,
            *b.scene(0).unwrap(),
            FIRST,
            0.,
            [0.; SLOTS.len()],
            [Route::default(); CONNECTIONS],
        );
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
        assert!(peak > 0.05, "Direct send peak={peak}");
    }

    // 4. AudioGate opens the virtual voice on loud Main input and releases when silent.
    {
        let mut engine = Engine::new(sr);
        let lib = Library::default();
        let mut b = Bank::default();
        first_mut(&mut b).knobs[IN_GATE_THRESH] = 0.6;
        first_mut(&mut b).knobs[RELEASE] = 0.05;
        link_adsr(&mut first_mut(&mut b).knobs);
        engine.set_io_caps(true, true);
        engine.settings.design.input.thru = ThruMode::AudioGate;
        engine.configure(
            &b,
            *b.scene(0).unwrap(),
            FIRST,
            0.,
            [0.; SLOTS.len()],
            [Route::default(); CONNECTIONS],
        );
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
        first_mut(&mut b).knobs[4] = 0.0;
        first_mut(&mut b).knobs[9] = 0.0;
        first_mut(&mut b).knobs[46] = 0.0;
        first_mut(&mut b).knobs[BODY] = 1.0;
        first_mut(&mut b).knobs[BODY_EXT_EXCITE] = 1.0;
        first_mut(&mut b).knobs[225] = 2. / 6.;
        first_mut(&mut b).knobs[228] = 0.7;
        first_mut(&mut b).knobs[ATTACK] = 0.0;
        first_mut(&mut b).knobs[SUSTAIN] = 1.0;
        first_mut(&mut b).knobs[OUT] = 0.875;
        engine.set_io_caps(true, true);
        engine.settings.design.input.body_excite = BodyExciteSource::Aux;
        engine.configure(
            &b,
            *b.scene(0).unwrap(),
            FIRST,
            0.,
            [0.; SLOTS.len()],
            [Route::default(); CONNECTIONS],
        );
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
        first_mut(&mut b).depth[MAIN_MOD][CUTOFF] = 0.5;
        first_mut(&mut b).depth[AUX_MOD][OUT] = 0.3;
        engine.set_io_caps(true, true);
        engine.configure(
            &b,
            *b.scene(0).unwrap(),
            FIRST,
            0.,
            [0.; SLOTS.len()],
            [Route::default(); CONNECTIONS],
        );
        engine.render_with_inputs(
            &lib,
            0..2048,
            |i, _| (sine(i, 440., 0.8), sine(i, 880., 0.5)),
            |_, pair| {
                assert!(pair[0].is_finite() && pair[1].is_finite());
            },
        );
        let frame = engine.frame();
        assert!(
            frame.shared[MAIN_MOD] > 0.1,
            "MAIN_MOD={}",
            frame.shared[MAIN_MOD]
        );
        assert!(
            frame.shared[AUX_MOD] > 0.1,
            "AUX_MOD={}",
            frame.shared[AUX_MOD]
        );
        let f_in = crate::formula::Formula::compile("in").unwrap();
        let f_ax = crate::formula::Formula::compile("ax").unwrap();
        assert!(f_in.evaluate(0., 0., &frame.shared) > 0.1);
        assert!(f_ax.evaluate(0., 0., &frame.shared) > 0.1);
    }

    // 7. All 5 shipped Audio Input presets render finite, audible stereo with live inputs.
    for index in 104..crate::program::PAD_START {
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
                assert!(
                    pair[0].is_finite() && pair[1].is_finite(),
                    "{name} non-finite"
                );
                peak = peak.max(pair[0].abs()).max(pair[1].abs());
            },
        );
        assert!(peak > 1e-4, "{name} silent with live input (peak={peak})");
    }
}

#[test]
fn scenes_and_routes_reject_incompatible_layouts() {
    let mut bank = Bank::default();
    let mut data = serde_json::to_value(&bank).unwrap();
    data["slots"].as_array_mut().unwrap().pop();
    assert!(serde_json::from_value::<Bank>(data).is_err());
    bank.slots[4] = None;
    let mut mixer = Mixer::default();
    let mut routes = [Route::default(); CONNECTIONS];
    routes[connection(0, 4)].depth = 1.;
    mixer.update(&bank, [0., 0., 0., 0., 1.], routes);
    assert!(!mixer.active);
    assert_eq!(mixer.manual, [0.; SLOTS.len()]);
    let mut timing = crate::timing::Timing::default();
    timing.0[0].key = u16::MAX;
    assert!(
        serde_json::from_value::<crate::timing::Timing>(serde_json::to_value(timing).unwrap())
            .is_err()
    );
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
    assert!(
        lingering > 0.9,
        "expected slow persistence, got {lingering}"
    );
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
    let mut src = [0.; SOURCES.len()];
    src[PRESSURE] = 0.7;
    src[SLIDE] = 0.4;
    src[PITCH_WHEEL] = -0.5;
    let wheel = Formula::compile("0.5+0.5*bend").unwrap();
    assert_eq!(wheel.evaluate(0., 0., &src), 0.25);
    for (name, index) in [("size", CHORD_SIZE), ("span", CHORD_SPAN), ("gr", GAIN_REDUCTION)] {
        src[index] = 0.375;
        assert_eq!(Formula::compile(name).unwrap().evaluate(0., 0., &src), 0.375);
        src[index] = 0.;
    }
    src[GLIDE_VELOCITY] = -0.6;
    let speed = Formula::compile("abs(glide)").unwrap();
    assert_eq!(speed.evaluate(0., 0., &src), 0.6);
    src[0] = 0.6;
    src[2] = 0.5;
    src[3] = 0.8;
    let ctx = Context {
        key: 0.65,
        dz: 0.55,
        gate: 1.0,
        env: 0.35,
    };
    for (j, index) in AMP_SOURCES.into_iter().chain(17..=20).enumerate() {
        src[index] = (j + 1) as f32 / 10.;
        let f = Formula::compile(&format!("e{}", j + 1)).unwrap();
        assert_eq!(f.evaluate_with(0.25, 0.5, &src, ctx), src[index]);
    }
    for expr in [
        "pow(z,2)*mix(1,key,.5)",
        "ease(s)*gate+dz*(1-env)",
        "clamp(z*2,0.1,0.9)",
        "z*0.5+s*0.5",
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
        assert!(
            v.is_finite() && (0. ..=1.).contains(&v),
            "recipe {i} -> {v}"
        );
        let f_expr = gen.spec.to_formula_string();
        assert!(
            Formula::compile(&f_expr).is_ok(),
            "recipe {i} formula failed: {f_expr}"
        );
    }
}

#[test]
fn body_stick_slip_bow_and_material_morph_and_placements_work() {
    use crate::studio::{Body, BodyPlace, BodyTopology};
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
        let y = body.tick_expressive(
            &k,
            0.,
            0.,
            220.,
            48000.,
            0.,
            true,
            false,
            false,
            BodyTopology::Single,
            0.,
        );
        assert!(y.is_finite());
        peak = peak.max(y.abs());
    }
    assert!(
        peak > 0.01,
        "stick-slip bow produced too little energy: {peak}"
    );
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
fn presets_reject_unexpected_fields_and_wrong_dimensions() {
    use crate::program::Program;
    let mut v = serde_json::to_value(Program::shipped(0)).unwrap();
    assert!(v.get("format").is_none());
    let mut old = v.clone();
    old["setup"].as_object_mut().unwrap().remove("glide_curve");
    assert!(serde_json::from_value::<Program>(old).is_err());
    let mut old = v.clone();
    old["design"].as_object_mut().unwrap().remove("amp_routing");
    assert!(serde_json::from_value::<Program>(old).is_err());
    let mut old = v.clone();
    old["live"]["depth"].as_array_mut().unwrap().pop();
    assert!(serde_json::from_value::<Program>(old).is_err());
    let mut old = v.clone();
    old["live"]["depth"]
        .as_array_mut()
        .unwrap()
        .truncate(PITCH_WHEEL);
    assert!(serde_json::from_value::<Program>(old).is_err());
    let mut invalid = v.clone();
    invalid["design"]["amp_routing"]["targets"][0] = serde_json::json!("OscD");
    assert!(serde_json::from_value::<Program>(invalid).is_err());
    v["extra"] = serde_json::json!(true);
    assert!(serde_json::from_value::<Program>(v.clone()).is_err());
    v.as_object_mut().unwrap().remove("extra");
    v["live"]["knobs"].as_array_mut().unwrap().pop();
    assert!(serde_json::from_value::<Program>(v).is_err());
}

#[test]
fn audio_workflow_direct_level_and_analysis_are_independent_of_notes() {
    use crate::assets::Library;
    use crate::input::ThruMode;
    let lib = Library::default();
    for mode in [ThruMode::Midi, ThruMode::AudioGate] {
        for level in [0., 0.5, 1.] {
            let mut engine = Engine::new(48000.);
            let mut bank = Bank::default();
            first_mut(&mut bank).knobs[IN_THRU_LEVEL] = level;
            first_mut(&mut bank).knobs[OUT] = 0.875;
            engine.set_io_caps(true, true);
            engine.select_structure(&lib);
            engine.settings.design.input.thru = mode;
            // Trigger from silent Aux so only the direct Main send reaches the output.
            engine.settings.design.input.gate_source = 1;
            engine.configure(
                &bank,
                *bank.scene(0).unwrap(),
                FIRST,
                0.,
                [0.; SLOTS.len()],
                [Route::default(); CONNECTIONS],
            );
            let mut peak = 0_f32;
            pleasant_test::assert_no_allocations_or_frees(|| {
                engine.render_with_inputs(
                    &lib,
                    0..4096,
                    |i, _| {
                        (
                            [(i as f32 * std::f32::consts::TAU / 48.).sin() * 0.5; 2],
                            [0.; 2],
                        )
                    },
                    |i, pair| {
                        if i >= 2048 {
                            peak = peak.max(pair[0].abs());
                        }
                    },
                );
            });
            assert!(
                (peak - level * 0.5).abs() < 0.001,
                "{mode:?} {level} peak {peak}"
            );
            let mut f = Frame::default();
            engine.write_frame(&mut f);
            assert_eq!(f.voices, 0);
            assert!(f.input_peaks[0][0] > 0.45 && f.shared[MAIN_MOD] > 0.1);
        }
    }
}

#[test]
fn audio_workflow_external_audio_rate_runs_with_both_lfos_off() {
    use crate::assets::Library;
    let render = |bus: usize, polarity: f32, key: usize| {
        let mut engine = Engine::new(48000.);
        let lib = Library::default();
        let mut b = Bank::default();
        first_mut(&mut b).knobs[AUDIO..AUDIO + 2].fill(0.);
        first_mut(&mut b).knobs[AUDIO_EXT_MAIN + bus] = 1.;
        first_mut(&mut b).knobs[key] = if key == DRIVE_A { 0.5 } else { 0. };
        first_mut(&mut b).depth[MAIN_MOD + bus][key] = 0.8;
        engine.set_io_caps(true, true);
        engine.configure(
            &b,
            *b.scene(0).unwrap(),
            FIRST,
            0.,
            [0.; SLOTS.len()],
            [Route::default(); CONNECTIONS],
        );
        engine.note_on(0, 60, 1., None);
        let mut result = vec![0.; 2048];
        engine.render_with_inputs(
            &lib,
            0..2048,
            |i, _| {
                let sample = [(i as f32 * std::f32::consts::TAU / 48.).sin() * polarity; 2];
                if bus == 0 {
                    (sample, [0.; 2])
                } else {
                    ([0.; 2], sample)
                }
            },
            |i, pair| result[i] = pair[0],
        );
        result
    };
    // An envelope follower cannot distinguish these two signals.
    for bus in 0..2 {
        for key in [
            DRIVE_A,
            MATRIX_FM + 1,
            MATRIX_RING + 1,
            NOISE_FM,
            NOISE_RING,
        ] {
            let a = render(bus, 1., key);
            let b = render(bus, -1., key);
            assert!(
                a.iter().zip(b).any(|(a, b)| (a - b).abs() > 0.001),
                "bus {bus}, key {key}"
            );
        }
    }
}

#[test]
fn earlier_host_layout_resets_to_current_defaults() {
    use crate::Tableau;
    use nih_plug::prelude::{Plugin, PluginState};
    let mut state = PluginState {
        version: "0.47.0".into(),
        params: Default::default(),
        fields: Default::default(),
    };
    state.fields.insert("t47_scenes".into(), "obsolete".into());
    Tableau::filter_state(&mut state);
    assert_eq!(state.version, Tableau::VERSION);
    assert!(!state.fields.contains_key("t47_scenes"));
    assert!(state.fields.contains_key("t48_scenes"));
    assert!(state.fields.contains_key("t48_modulators"));
    assert!(state
        .params
        .contains_key(&format!("t47_v_{}", CHANNEL[IN_THRU_LEVEL] + 1)));
}

#[test]
fn audio_workflow_main_drives_delay_with_no_notes_and_aux_does_not_leak() {
    use crate::effects::{DELAY, POWER};
    let lib = crate::assets::Library::default();
    for send in [0., 1.] {
        let mut engine = Engine::new(48000.);
        let mut b = Bank::default();
        let d = effect(DELAY);
        first_mut(&mut b).knobs[d] = 0.;
        first_mut(&mut b).knobs[d + 5] = 1.;
        first_mut(&mut b).knobs[d + POWER] = 1.;
        first_mut(&mut b).knobs[IN_THRU_LEVEL] = send;
        first_mut(&mut b).knobs[OUT] = 0.875;
        engine.set_io_caps(true, true);
        engine.configure(
            &b,
            *b.scene(0).unwrap(),
            FIRST,
            0.,
            [0.; SLOTS.len()],
            [Route::default(); CONNECTIONS],
        );
        let mut peak = 0_f32;
        engine.render_with_inputs(
            &lib,
            0..1024,
            |i, _| ([if i == 0 { 0.5 } else { 0. }; 2], [0.4; 2]),
            |i, pair| {
                if i < 480 {
                    assert_eq!(pair, [0.; 2]);
                }
                peak = peak.max(pair[0].abs());
            },
        );
        if send == 0. {
            assert_eq!(peak, 0.);
        } else {
            assert!(peak > 0.1);
        }
        let f = engine.frame();
        assert_eq!(f.voices, 0);
        assert!(f.input_peaks[0][0] > 0.3 && f.input_peaks[1][0] > 0.3);
    }
}

#[test]
fn section_bypasses_isolate_noise_modulation_and_resonance() {
    use crate::{modulation::SectionBypass, studio::BodyPlace};
    let render = |patch, bypass, placement, chunk| {
        let mut engine = Engine::new(48000.);
        engine.settings.design.bypass = bypass;
        engine.settings.design.body_place = placement;
        engine.target(patch, LIVE, 0.);
        engine.note_on(0, 52, 1., None);
        let mut out = [[0.; 2]; 1024];
        let lib = crate::assets::Library::default();
        for block in out.chunks_mut(chunk) {
            engine.render_chunk(&lib, block);
        }
        out
    };
    let on = SectionBypass::default();
    let place = BodyPlace::PostFilters;
    for chunk in [1, CONTROL] {
        let mut dry = Patch::default();
        dry.knobs[POS_B + 1] = pitch_value(7.);
        dry.knobs[AUX] = 0.;
        dry.knobs[BODY] = 0.;
        let reference = render(dry, on, place, chunk);
        assert!(reference.iter().any(|p| p[0].abs() > 0.001));
        let mut body = dry;
        body.knobs[BODY] = 0.75;
        body.knobs[226] = 0.9;
        for pos in BodyPlace::ALL {
            let off = SectionBypass { resonance: true, ..on };
            assert!(render(body, on, pos, chunk) != reference);
            assert!(render(body, off, pos, chunk) == reference);
        }

        // Keep an A/B connection active to catch a muted feed accidentally
        // multiplying an oscillator by zero through its Ring column.
        let mut connected = dry;
        connected.knobs[MATRIX_FM + 1] = 0.5;
        let modulated = render(connected, on, place, chunk);
        assert!(modulated != reference);
        let mut noise = connected;
        noise.knobs[AUX] = 0.7;
        noise.knobs[NOISE_PM..NOISE_END].fill(0.65);
        let off = SectionBypass { noise: true, ..on };
        assert!(render(noise, on, place, chunk) != modulated);
        assert!(render(noise, off, place, chunk) == modulated);

        let mut feed = dry;
        feed.knobs[AUX] = 0.7;
        let off = SectionBypass { osc_mod: true, ..on };
        noise.knobs[SYNC_DEPTH] = 1.;
        noise.knobs[178] = 0.65;
        assert!(render(noise, off, place, chunk) == render(feed, on, place, chunk));
        noise.knobs[AUDIO] = 0.4;
        feed.knobs[AUDIO] = 0.4;
        for key in [SYNC_DEPTH, MATRIX_RING + 1, NOISE_FM] {
            noise.depth[0][key] = 0.8;
        }
        assert!(render(noise, off, place, chunk) == render(feed, on, place, chunk));
    }
}

#[test]
fn oscillator_bypass_silences_each_source_in_both_render_paths() {
    for (j, pos) in POSITIONS.into_iter().enumerate() {
        for chunk in [1, CONTROL] {
            let mut library = crate::assets::Library::default();
            let mut synth = Engine::new(48000.);
            synth.settings.design.lfos[0].stereo = 2;
            let mut patch = Patch::default();
            patch.depth.fill([0.; N]);
            for key in POSITIONS {
                patch.knobs[key + 4] = if key == pos { 0.7 } else { 0. };
            }
            patch.knobs[pos + 3] = 0.5;
            patch.depth[PITCH_WHEEL][pos + 3] = 0.4;
            patch.knobs[AUX] = 0.;
            synth.target(patch, LIVE, 0.);
            synth.note_on(0, 60, 0.9, None);
            for bypass in [true, false] {
                library.bypass[j] = bypass;
                synth.bend(0, if bypass { 0.75 } else { 0.25 });
                let mut audio = [[0.; 2]; 1024];
                for group in audio.chunks_mut(chunk) {
                    synth.render_chunk(&library, group);
                }
                let peak = audio.iter().flatten().map(|x| x.abs()).fold(0., f32::max);
                assert_eq!(peak > 0.001, !bypass, "{j} {chunk} {peak}");
                let pan = synth.frame().values[pos + 3];
                assert!((pan - if bypass { 0.7 } else { 0.3 }).abs() < 0.001);
            }
        }
    }
}

#[test]
fn performance_wheels_reach_host_and_audition_voices() {
    for audition in [false, true] {
        let mut synth = Engine::new(48000.);
        let mut p = Patch::default();
        let pan = POS_A + 3;
        p.knobs[pan] = 0.5;
        p.depth[PITCH_WHEEL][pan] = 0.25;
        synth.target(p, LIVE, 0.);
        if audition {
            synth.audition(Some(60), 0.8);
        } else {
            synth.note_on(0, 60, 0.8, None);
        }
        for (bend, expected) in [(1., 62.), (0.5, 60.), (0., 58.)] {
            synth.play_wheels([Some(bend), Some(0.75)]);
            for _ in 0..512 {
                synth.tick();
            }
            let frame = synth.frame();
            assert!((frame.note - expected).abs() < 0.001, "{}", frame.note);
            let travel = 2. * bend - 1.;
            assert_eq!(frame.sources[MOD_WHEEL], 0.75);
            assert_eq!(frame.sources[PITCH_WHEEL], travel);
            assert_eq!(frame.shared[PITCH_WHEEL], travel);
            assert_eq!(frame.wheels[0], bend);
            assert!((frame.values[pan] - (0.5 + travel * 0.25)).abs() < 0.001);
        }
    }
}

#[test]
fn pitch_wheel_separates_global_and_member_travel_from_note_tuning() {
    use crate::performance::{Expression, Setup, Zone};
    let mut engine = Engine::new(48000.);
    let setup = Setup {
        zone: Zone::Lower,
        ..Default::default()
    };
    engine.set_performance(setup.performance());
    let bank = Bank::default();
    let mut routes = [Route::default(); CONNECTIONS];
    let controls = Controls::default();
    for i in 0..2 {
        let route = controls.scene_route(PITCH_WHEEL, i, None);
        assert!(route.bipolar);
        routes[connection(PITCH_WHEEL, i)] = Route {
            depth: 0.5,
            per_note: i == 1,
            ..route
        };
    }
    engine.configure(
        &bank,
        Patch::default(),
        LIVE,
        0.,
        [0.5, 0.5, 0., 0., 0.],
        routes,
    );
    engine.note_on(1, 60, 1., Some(11));
    engine.note_on(2, 64, 1., Some(12));
    engine.bend(0, 0.625);
    engine.bend(2, 0.125);
    engine.expression(2, 64, Some(12), Expression::Pitch(3.));
    for _ in 0..128 {
        engine.tick();
    }
    let f = engine.frame();
    assert_eq!(f.shared[PITCH_WHEEL], 0.25);
    assert_eq!(f.sources[PITCH_WHEEL], -0.5);
    assert_eq!(&f.dots[0][..2], &[0.625, 0.625]);
    assert_eq!(&f.dots[1][..2], &[0.625, 0.25]);
}

fn chord_test_patch() -> Patch {
    let mut p = Patch::default();
    p.depth.fill([0.; N]);
    for a in ADSR {
        p.knobs[a..a + 4].copy_from_slice(&[0., 0., 1., 0.25]);
    }
    p
}

#[test]
fn weighted_chords_include_pedal_release_and_unique_pitches_in_all_modes() {
    use crate::performance::{Mode, Priority, Setup, Zone};
    let mut e = Engine::new(48000.);
    let library = crate::assets::Library::default();
    let advance = |e: &mut Engine, frames| {
        e.render(&library, 0..frames, |_, _| {});
        let frame = e.frame();
        [frame.shared[CHORD_SIZE], frame.shared[CHORD_SPAN]]
    };
    for mode in [Mode::Poly, Mode::Mono, Mode::Legato] {
        e.reset();
        e.set_performance(Setup {
            mode, priority: Priority::Low, zone: Zone::Lower, ..Default::default()
        }.performance());
        e.target(chord_test_patch(), LIVE, 0.);
        e.note_on(1, 48, 0.15, Some(1));
        e.note_on(2, 72, 1., Some(2));
        e.note_on(3, 72, 0.5, Some(3));
        e.pressure(1, 0.35);
        e.bend(2, 1.);
        assert_eq!(advance(&mut e, 2048), [0.25, 0.5]);
        e.cc(0, 64, 1.);
        e.note_off(2, 72, Some(2), false);
        e.note_off(3, 72, Some(3), false);
        assert_eq!(advance(&mut e, 2048), [0.25, 0.5]);
        let bracket = e.frame().chord;
        assert_eq!((bracket.low, bracket.high, bracket.count), (48, 72, 2));
        assert!((bracket.opacity - 1.).abs() < 1e-5);
        e.cc(0, 64, 0.);
        let [size, span] = advance(&mut e, 384);
        assert!(e.frame().chord.opacity > 0. && e.frame().chord.opacity < bracket.opacity);
        assert!(size > 0.125 && size < 0.25 && span > 0. && span < 0.5);
        assert_eq!(advance(&mut e, 4096), [0.125, 0.]);
        e.cc(0, 120, 0.);
        assert_eq!(advance(&mut e, 4096), [0., 0.]);
        assert_eq!(e.frame().chord.opacity, 0.);
    }
}

#[test]
fn weighted_chords_use_combined_envelopes_and_skip_bypassed_oscillators() {
    let mut e = Engine::new(48000.);
    let mut library = crate::assets::Library::default();
    let mut p = chord_test_patch();
    for (a, sustain) in ADSR.into_iter().zip([0.25, 0.75, 0.5, 1.]) {
        p.knobs[a + 2] = sustain;
    }
    p.knobs[AUX] = 0.;
    p.knobs[RES] = 0.25;
    p.depth[CHORD_SIZE][RES] = 0.8;
    e.settings.design.lfos[0].stereo = 1;
    e.configure(&Bank::empty(), p, LIVE, 0., [0.; 5], [Route::default(); CONNECTIONS]);
    e.note_on(0, 48, 0.1, None);
    e.note_on(0, 72, 1., None);
    for (bypass, peak) in [
        ([false; 3], 0.75), ([false, true, false], 0.5),
        ([false, true, true], 0.25), ([true; 3], 0.),
    ] {
        library.bypass = bypass;
        e.render(&library, 0..4096, |_, _| {});
        let f = e.frame();
        assert!((f.shared[CHORD_SIZE] - peak * 0.25).abs() < 1e-5);
        assert!((f.sources[CHORD_SPAN] - peak * 0.5).abs() < 1e-5);
        assert!((f.values[RES] - (0.25 + 0.2 * peak)).abs() < 1e-4);
    }
}

#[test]
fn gain_reduction_feedback_is_delayed_bounded_and_clears_with_bypass() {
    use crate::effects::{COMP, POWER};
    let mut e = Engine::new(48000.);
    let mut p = chord_test_patch();
    let comp = effect(COMP);
    p.knobs[comp..comp + STRIDE].copy_from_slice(&[0.1, 0.8, 0.1, 0.2, 0., 0.5, 1.]);
    let library = crate::assets::Library::default();
    let render = |e: &mut Engine, frames| {
        e.render(&library, 0..frames, |_, pair| assert!(pair.into_iter().all(f32::is_finite)));
    };
    for sign in [-1., 1.] {
        e.reset();
        p.depth[GAIN_REDUCTION][comp] = sign;
        p.depth[GAIN_REDUCTION][comp + 1] = -sign;
        p.depth[GAIN_REDUCTION][CUTOFF] = sign;
        p.depth[GAIN_REDUCTION][comp + POWER] = 1.;
        p.knobs[comp + POWER] = 1.;
        let configure = |e: &mut Engine, p| {
            e.configure(&Bank::empty(), p, LIVE, 0., [0.; 5], [Route::default(); CONNECTIONS]);
        };
        configure(&mut e, p);
        e.note_on(0, 48, 1., None);
        e.note_on(0, 64, 0.9, None);
        let mut peak = 0f32;
        for _ in 0..512 {
            let expected = (e.frame().effects.reduction / 24.).min(1.);
            render(&mut e, CONTROL);
            let frame = e.frame();
            let gr = frame.shared[GAIN_REDUCTION];
            assert_eq!(gr, expected);
            assert_eq!(gr, frame.sources[GAIN_REDUCTION]);
            assert!((0.0..=1.).contains(&gr));
            peak = peak.max(gr);
        }
        assert!(peak > 0.);
        p.knobs[comp + POWER] = 0.;
        configure(&mut e, p);
        render(&mut e, 8192);
        assert_eq!(e.frame().shared[GAIN_REDUCTION], 0.);
        assert_eq!(e.frame().effects.reduction, 0.);
        e.reset();
        assert_eq!(e.frame().shared[GAIN_REDUCTION], 0.);
    }
}

#[test]
fn weighted_chords_and_gain_reduction_drive_tableau_factory_scenes() {
    use crate::program::{Program, SHIPPED};
    for (name, expected) in [
        ("Glass current", [true, true, false]),
        ("Copper keys", [true, false, false]),
        ("Tidal air", [false, true, false]),
        ("Velvet choir", [true; 3]),
        ("Felt upright", [false, false, true]),
        ("Wurli bark", [false, false, true]),
    ] {
        let index = SHIPPED.iter().position(|p| p.bank == "Tableau" && p.name == name).unwrap();
        let preset = Program::shipped(index);
        let mut engine = Engine::new(48000.);
        engine.set_performance(preset.setup.performance());
        engine.settings.design = *preset.design;
        engine.settings.macros = preset.macros;
        engine.configure(&preset.bank, *preset.live, preset.cue, 0., preset.morph,
            std::array::from_fn(|i| preset.routes[i]));
        engine.select_structure(&preset.library);
        for note in [48, 55, 64, 72] {
            engine.note_on(0, note, 0.9, None);
        }
        let mut peak = [0f32; 3];
        for _ in 0..48 {
            engine.render(&preset.library, 0..512, |_, pair| {
                assert!(pair.into_iter().all(f32::is_finite), "{name}");
            });
            let f = engine.frame();
            for (i, value) in peak.iter_mut().enumerate() {
                *value = value.max(f.shared[CHORD_SIZE + i]);
            }
        }
        for (i, active) in expected.into_iter().enumerate() {
            let s = CHORD_SIZE + i;
            let routed = |patch: &Patch| patch.depth[s].iter().any(|d| *d != 0.);
            assert_eq!(routed(&preset.live), active, "{name} {}", SOURCES[s]);
            for slot in 0..5 {
                assert_eq!(routed(preset.bank.scene(slot).unwrap()), active, "{name} {slot}");
            }
            if active {
                assert!(peak[i] > 0.001, "{name} {} has no activity", SOURCES[s]);
            }
        }
    }
}

#[test]
fn gain_reduction_cannot_latch_or_disable_its_own_detector() {
    let mut p = chord_test_patch();
    let mut src = [0.; SOURCES.len()];
    src[GAIN_REDUCTION] = 1.;
    for key in [effect(crate::effects::COMP) + 5, effect(crate::effects::COMP) + crate::effects::POWER] {
        p.depth[GAIN_REDUCTION][key] = 1.;
        p.knobs[key] = 0.;
        assert_eq!(p.modulate(src)[key], 0.);
        p.knobs[key] = 0.3;
        p.depth[GAIN_REDUCTION][key] = -1.;
        assert!((p.modulate(src)[key] - 0.015).abs() < 1e-6);
    }
}

#[test]
fn weighted_chords_keep_stolen_keys_and_drop_choked_notes_without_allocating() {
    let mut e = Engine::new(48000.);
    e.target(chord_test_patch(), LIVE, 0.);
    let lib = crate::assets::Library::default();
    pleasant_test::assert_no_allocations_or_frees(|| {
        for note in 48..=64 {
            e.note_on(0, note, 0.8, Some(note as i32));
        }
        e.render(&lib, 0..2048, |_, _| {});
        assert!(e.holds(0, 48, Some(48)));
        assert!((e.frame().shared[CHORD_SPAN] - 16. / 48.).abs() < 1e-5);
        e.note_off(0, 48, Some(48), true);
        e.render(&lib, 0..4096, |_, _| {});
        assert!(!e.holds(0, 48, Some(48)));
        assert!((e.frame().shared[CHORD_SPAN] - 15. / 48.).abs() < 1e-5);
    });
}

#[test]
fn expression_modes_process_one_input_frame_and_direct_bypasses_smoothing() {
    use crate::studio::{ExpressionMode, Processor};
    let mut processor = Processor::default();
    let mut settings = crate::modulation::Settings::default();
    let mut raw = [0.; SOURCES.len()];
    raw[VELOCITY] = 0.8;
    raw[PRESSURE] = 0.25;
    raw[SLIDE] = 0.5;
    let mut frame = raw;
    let ctx = crate::formula::Context::default();
    processor.evaluate_gestures(&settings, &mut frame, ctx, 0.001);
    assert_eq!(frame, raw);
    let [pressure, slide, velocity] = &mut settings.design.gestures;
    pressure.apply_recipe(3);
    pressure.spec.curve = 0.5;
    pressure.spec.rise = 0;
    pressure.spec.persist = 0;
    slide.mode = ExpressionMode::Formula;
    slide.formula = crate::formula::Formula::compile("z*v").unwrap();
    slide.spec.rise = 0;
    slide.spec.persist = 0;
    velocity.apply_recipe(crate::studio::VELOCITY_CURVE);
    processor.evaluate_gestures(&settings, &mut frame, ctx, 0.001);
    assert_eq!(frame[PRESSURE], 0.125);
    assert_eq!(frame[SLIDE], 0.2);
    assert!(frame[VELOCITY] < raw[VELOCITY] && frame[VELOCITY] > 0.);
    for g in &mut settings.design.gestures {
        g.mode = ExpressionMode::Direct;
        g.spec.rise = 12;
        g.spec.persist = 12;
    }
    frame = raw;
    processor.evaluate_gestures(&settings, &mut frame, ctx, 0.001);
    assert_eq!(frame, raw);
}

#[test]
fn modulator_caches_match_reference_and_invalidate_when_dirty() {
    use crate::{
        formula::{Context, Formula},
        modulation::{Extra, Lfo, ModCache, Settings},
        studio::{ExpressionMode, Processor},
    };

    // 1. Formula constant + phase-only LUT caching and dirty rebuild
    let mut settings = Settings::default();
    settings.design.generators[0].mode = 5;
    settings.design.generators[0].formula = Formula::compile("0.25 + 0.5 * 0.5").unwrap();
    assert!(settings.design.generators[0].formula.is_constant());
    assert!((settings.design.generators[0].formula.constant() - 0.5).abs() < 1e-6);

    settings.design.generators[1].mode = 5;
    settings.design.generators[1].formula =
        Formula::compile("0.5 + 0.4 * sin(t * 2) * cos(d)").unwrap();
    assert!(settings.design.generators[1].formula.is_phase_only());

    let mut cache = ModCache::default();
    let routes = SoundRoutes::default();
    let mixer = Mixer::default();
    let base = Patch::default().knobs;
    cache.sync(&settings, &routes, &mixer, &base, None);
    assert!(cache.generators[1].use_lut);
    let zero = [0.; SOURCES.len()];
    for i in 0..=64 {
        let t = i as f32 / 64.;
        let direct = settings.design.generators[1]
            .formula
            .evaluate(t, settings.design.generators[1].sample(t), &zero);
        let cached = cache.generators[1].sample_lut(t);
        assert!((direct - cached).abs() < 2e-3, "t={t}: {direct} vs {cached}");
    }
    // Mutating formula invalidates LUT immediately
    settings.design.generators[1].formula = Formula::compile("1 - t").unwrap();
    cache.sync(&settings, &routes, &mixer, &base, None);
    assert!((cache.generators[1].sample_lut(0.25) - 0.75).abs() < 1e-4);

    // 2. LfoCache custom LUT accuracy and invalidation on point edit
    let mut lfo = Lfo::default();
    let idx = lfo.insert(0.3, 0.8).unwrap();
    settings.design.lfos[0] = lfo;
    cache.sync(&settings, &routes, &mixer, &base, None);
    for i in 0..=100 {
        let t = i as f32 / 100.;
        let direct = lfo.sample(t, 0.);
        let cached = cache.lfos[0].sample(t, 0.);
        assert!((direct - cached).abs() < 2e-3, "t={t}: {direct} vs {cached}");
    }
    let gen_before = cache.lfos[0].gen;
    settings.design.lfos[0].move_point(idx, 0.3, -0.9);
    cache.sync(&settings, &routes, &mixer, &base, None);
    assert_ne!(cache.lfos[0].gen, gen_before);
    assert!((cache.lfos[0].sample(0.3, 0.) - (-0.9)).abs() < 0.03);
    assert!((cache.lfos[0].sample(0.25, 0.) - 1.0).abs() < 1e-5);

    // 3. GestureCache + Processor::evaluate_gestures_cached bit-exact match + invalidation
    let mut p_ref = Processor::default();
    let mut p_cached = Processor::default();
    settings.design.gestures[0].apply_recipe(0);
    settings.design.gestures[1].apply_recipe(crate::studio::SLIDE_SWEEP);
    settings.design.gestures[2].apply_recipe(crate::studio::VELOCITY_CURVE);
    cache.sync(&settings, &routes, &mixer, &base, None);
    let mut src_a = [0.; SOURCES.len()];
    src_a[VELOCITY] = 0.75;
    src_a[PRESSURE] = 0.4;
    src_a[SLIDE] = 0.6;
    let ctx = Context { key: 0.5, dz: 0.2, gate: 1., env: 0.3 };
    for step in 0..80 {
        if step == 40 {
            src_a[PRESSURE] = 0.85;
            settings.design.gestures[0].spec.curve = 0.3;
            cache.sync(&settings, &routes, &mixer, &base, None);
        }
        let mut a = src_a;
        let mut b = src_a;
        p_ref.evaluate_gestures(&settings, &mut a, ctx, 0.0005);
        p_cached.evaluate_gestures_cached(&settings, &cache, &mut b, ctx, 0.0005, u64::MAX);
        for id in EXPRESSION_SOURCES {
            assert!((a[id] - b[id]).abs() < 1e-6, "step {step} src {id}: {} vs {}", a[id], b[id]);
        }
    }

    // 4. Extra::advance_cached settled hold + release + dirty curve rebuild
    let mut e_ref = Extra::start(42);
    let mut e_cached = Extra::start(42);
    settings.design.curves.shapes[2].mode = 0; // Hold
    settings.design.curves.rates[2] = 0.85;
    cache.sync(&settings, &routes, &mixer, &base, None);
    for tick in 0..300 {
        if tick == 150 {
            // Mutate curve while parked at hold -> must immediately reflect new hold level
            settings.design.curves.shapes[2].move_point(3, 0.68, -0.5);
            cache.sync(&settings, &routes, &mixer, &base, None);
        }
        if tick == 200 {
            e_ref.release();
            e_cached.release();
        }
        e_ref.advance(0.002, &base, &settings, 60);
        e_cached.advance_cached(0.002, &base, &settings, &cache, None, u64::MAX, 60);
        let mut out_r = [0.; SOURCES.len()];
        let mut out_c = [0.; SOURCES.len()];
        e_ref.write(&mut out_r, [0.; 4]);
        e_cached.write(&mut out_c, [0.; 4]);
        assert!(
            (out_r[17] - out_c[17]).abs() < 3e-3,
            "tick {tick}: {} vs {}",
            out_r[17],
            out_c[17]
        );
    }

    // 5. Engine static route cache + active_dests fast path invalidates on CC, edit, and preview
    let mut engine = Engine::new(48000.);
    let mut bank = Bank::default();
    let mut patch = Patch::default();
    patch.depth = [[0.; N]; SOURCES.len()];
    patch.knobs[CUTOFF] = 0.3;
    patch.depth[VELOCITY][CUTOFF] = 0.25;
    patch.depth[MOD_WHEEL][CUTOFF] = 0.3;
    patch.depth[0][POS_A] = 0.2;
    bank.save(0, &patch);
    let lib = crate::assets::Library::default();
    engine.configure(&bank, patch, FIRST, 0., [0.; SLOTS.len()], [Route::default(); CONNECTIONS]);
    engine.note_on(0, 60, 0.8, None);
    pleasant_test::assert_no_allocations_or_frees(|| {
        engine.render(&lib, 0..1024, |_, _| {});
        let before = engine.frame().values[CUTOFF];
        assert!((before - 0.5).abs() < 1e-4, "before={before}");
        engine.cc(0, 1, 1.0);
        engine.render(&lib, 0..1024, |_, _| {});
        let after = engine.frame().values[CUTOFF];
        assert!((after - 0.8).abs() < 1e-4, "before={before} after={after}");
    });
    let _ = ExpressionMode::Direct;
}

#[test]
#[ignore]
fn bench_heavy_presets() {
    use crate::program::{Program, SHIPPED};
    use std::time::Instant;

    let mut scored: Vec<(usize, usize, String)> = Vec::new();
    for (idx, preset) in SHIPPED.iter().enumerate() {
        let p = Program::shipped(idx);
        let routes: usize = p
            .live
            .depth
            .iter()
            .map(|r| r.iter().filter(|&&d| d != 0.).count())
            .sum();
        let scene_routes = p.routes.iter().filter(|r| r.active()).count();
        let formulas = p.design.generators.iter().filter(|g| g.mode == 5).count()
            + p.design
                .gestures
                .iter()
                .filter(|g| g.mode == crate::studio::ExpressionMode::Formula)
                .count();
        let stereo = p.design.lfos.iter().any(|l| l.stereo != 0) as usize;
        let audio_rate = (p.live.knobs[AUDIO] > 0.0001 || p.live.knobs[AUDIO + 1] > 0.0001) as usize;
        let poly_ok = p.setup.mode == crate::performance::Mode::Poly;
        let score = routes + scene_routes * 3 + formulas * 12 + stereo * 15 + audio_rate * 20;
        if poly_ok {
            scored.push((score, idx, format!("{} / {}", preset.bank, preset.name)));
        }
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    // Take top 16 heaviest modulation polyphonic presets + 4 diverse Modulator Lab presets
    let mut picks: Vec<(usize, String)> = scored
        .iter()
        .take(16)
        .map(|&(_, idx, ref label)| (idx, label.clone()))
        .collect();
    for (idx, preset) in SHIPPED.iter().enumerate() {
        if preset.bank == "Modulator Lab"
            && [
                "Triple Contour Poly",
                "Polyrhythm Envelopes",
                "Four-Stage Morph",
                "Audio-Rate Filter FM",
                "Stepped Quantizer Pad",
                "Spanning Choir",
            ]
            .contains(&preset.name)
            && !picks.iter().any(|(i, _)| *i == idx)
        {
            picks.push((idx, format!("{} / {}", preset.bank, preset.name)));
        }
    }

    let mut engine = Engine::new(48000.);
    let notes: [u8; 12] = [48, 52, 55, 59, 60, 64, 67, 71, 72, 76, 79, 83];
    let frames = 48000usize; // 1.0s at 48kHz
    let iters = 3usize;

    let mut total_ms = 0.0f64;
    let mut rows = Vec::new();
    for (idx, label) in &picks {
        let p = Program::shipped(*idx);
        let mut best_ms = f64::INFINITY;
        let mut sum_sq = 0.0f64;
        for _ in 0..iters {
            engine.reset();
            let mut perf = p.setup.performance();
            perf.mode = crate::performance::Mode::Poly;
            engine.set_performance(perf);
            engine.settings.design = *p.design;
            engine.settings.macros = p.macros;
            engine.configure(
                &p.bank,
                *p.live,
                p.cue,
                0.,
                p.morph,
                std::array::from_fn(|i| p.routes[i]),
            );
            engine.select_structure(&p.library);
            for (n_i, &note) in notes.iter().enumerate() {
                engine.note_on(0, note, 0.75 + 0.02 * (n_i % 5) as f32, Some(n_i as i32));
            }
            let t0 = Instant::now();
            let mut acc = 0.0f64;
            engine.render(&p.library, 0..frames, |_, pair| {
                acc += (pair[0] as f64) * (pair[0] as f64) + (pair[1] as f64) * (pair[1] as f64);
            });
            let elapsed = t0.elapsed().as_secs_f64() * 1000.0;
            if elapsed < best_ms {
                best_ms = elapsed;
            }
            sum_sq = acc;
        }
        let rms = (sum_sq / (frames as f64 * 2.0)).sqrt();
        total_ms += best_ms;
        rows.push((*idx, label.clone(), best_ms, rms));
    }
    println!("\n=== Heavy Preset Benchmark (12 voices, 1.0s @ 48kHz, best of {iters}) ===");
    for (idx, label, ms, rms) in &rows {
        println!("[{idx:3}] {label:44} : {ms:7.2} ms  (rms={rms:.6})");
    }
    println!(
        "TOTAL ({} presets): {:.2} ms | AVG: {:.2} ms/preset",
        rows.len(),
        total_ms,
        total_ms / rows.len() as f64
    );
}

#[test]
fn orbit_per_voice_advances_independently_without_note_offset() {
    let bank = Bank::default();
    let mut engine = Engine::new(48000.);
    let mut live = Patch::default();
    live.knobs[199] = 0.2; // Loop
    live.knobs[200] = 1.0; // 1/8
    live.knobs[201] = 0.0; // zero Note offset
    let pad = &mut engine.settings.design.pad;
    pad.per_voice = true;
    pad.count = 2;
    pad.path[0] = [0.1, 0.2];
    pad.path[1] = [0.9, 0.8];
    engine.configure(
        &bank,
        live,
        LIVE,
        0.,
        Default::default(),
        [crate::morph::Route::default(); crate::morph::CONNECTIONS],
    );
    engine.note_on(0, 60, 0.8, None);
    for _ in 0..4800 {
        engine.tick();
    }
    engine.note_on(0, 64, 0.8, None);
    for _ in 0..256 {
        engine.tick();
    }
    let frame = engine.frame();
    assert_eq!(frame.voices, 2);
    let dist = (frame.orbit_dots[0][0] - frame.orbit_dots[1][0])
        .hypot(frame.orbit_dots[0][1] - frame.orbit_dots[1][1]);
    assert!(
        dist > 0.15,
        "per-voice orbit should separate staggered notes even with Note offset at 0: dots={:?}",
        &frame.orbit_dots[..2]
    );
}

#[test]
fn orbit_cue_fade_interpolates_non_contiguous_jumps() {
    let bank = Bank::default();
    let mut engine = Engine::new(48000.);
    let mut live = Patch::default();
    live.knobs[196] = 0.15;
    live.knobs[197] = 0.15;
    // fade = 0.35 -> 4000 * 0.35^2 = 490 ms
    let fade = 0.35;
    engine.configure(
        &bank,
        live,
        LIVE,
        fade,
        Default::default(),
        [crate::morph::Route::default(); crate::morph::CONNECTIONS],
    );
    engine.note_on(0, 60, 0.8, None);
    for _ in 0..128 {
        engine.tick();
    }
    let start_xy = engine.frame().orbit_xy;
    assert!((start_xy[0] - 0.15).abs() < 0.01);

    // Jump to far corner (0.85, 0.85) -> distance ~0.99 -> should glide over ~fade_ms, not snap in 8ms.
    live.knobs[196] = 0.85;
    live.knobs[197] = 0.85;
    engine.configure(
        &bank,
        live,
        LIVE,
        fade,
        Default::default(),
        [crate::morph::Route::default(); crate::morph::CONNECTIONS],
    );
    // After 40 ms (1920 samples) we should still be mid-flight between 0.15 and 0.85.
    for _ in 0..1920 {
        engine.tick();
    }
    let mid_xy = engine.frame().orbit_xy;
    assert!(
        mid_xy[0] > 0.18 && mid_xy[0] < 0.72,
        "expected Jump Speed glide in progress after 40ms, got {mid_xy:?}"
    );
    // After full fade duration (~600ms total), should have landed cleanly at target.
    for _ in 0..32000 {
        engine.tick();
    }
    let end_xy = engine.frame().orbit_xy;
    assert!(
        (end_xy[0] - 0.85).abs() < 0.01 && (end_xy[1] - 0.85).abs() < 0.01,
        "expected landing at (0.85, 0.85), got {end_xy:?}"
    );
}

#[test]
fn orbit_bezier_record_simplifies_past_shapes_and_closes_loop() {
    let mut pad = crate::studio::Pad::default();
    // Draw a 140-sample smooth spiral -> exceeds ORBIT_POINTS (96), triggering progressive simplification.
    for i in 0..140 {
        let t = i as f32 / 139.;
        let angle = t * std::f32::consts::TAU * 1.5;
        let r = 0.12 + 0.30 * t;
        pad.record_point([0.5 + r * angle.cos(), 0.5 + r * angle.sin()]);
    }
    assert!(pad.count as usize <= crate::studio::ORBIT_POINTS);
    let before_finish = pad.count;
    pad.finish_draw();
    assert!(pad.count >= 4 && pad.count <= before_finish);
    assert!(pad.bends[..pad.count as usize]
        .iter()
        .any(|b| b[0].hypot(b[1]) > 1e-4));

    // Closing the loop adds a smooth connecting segment back to path[0].
    let open_segs = pad.segment_count();
    pad.set_closed(true);
    assert_eq!(pad.segment_count(), open_segs + 1);
    let last_end = pad.eval_segment(pad.segment_count() - 1, 1.0);
    assert!((last_end[0] - pad.path[0][0]).hypot(last_end[1] - pad.path[0][1]) < 1e-5);
}

#[test]
fn orbit_timed_recording_preserves_pauses_and_speed_changes() {
    let mut pad = crate::studio::Pad::default();
    // Hold at [0.2, 0.2] for 0.6s, then quickly sweep to [0.8, 0.8] over 0.2s, then hold 0.2s.
    let mut samples = vec![(0.0, [0.2, 0.2]), (0.584, [0.2, 0.2])];
    for i in 1..=10 {
        let f = i as f32 / 10.;
        samples.push((0.6 + 0.2 * f, [0.2 + 0.6 * f, 0.2 + 0.6 * f]));
    }
    samples.push((1.0, [0.8, 0.8]));
    pad.record_timed_stroke(&samples);

    assert!(pad.has_recorded_timing());
    assert!((pad.recorded_secs - 1.0).abs() < 0.02);

    let mut live = Patch::default();
    live.knobs[199] = 1.0; // Free
    live.knobs[200] = crate::studio::free_orbit_speed_for_secs(pad.recorded_secs);
    let hz = crate::studio::pad_speed(live.knobs[200], live.knobs[199], 120.);
    assert!((hz - 1.0).abs() < 0.01, "expected 1.0 Hz for 1.0s stroke, got {hz}");

    // At t = 0.30 (middle of first hold), position must still be right at [0.2, 0.2]!
    let p_hold = pad.pos(&live.knobs, 0.30);
    assert!(
        (p_hold[0] - 0.2).abs() < 0.02 && (p_hold[1] - 0.2).abs() < 0.02,
        "expected stationary hold at t=0.30, got {p_hold:?}"
    );
    // At t = 0.70 (mid-sweep), position should be near [0.5, 0.5].
    let p_mid = pad.pos(&live.knobs, 0.70);
    assert!(
        (p_mid[0] - 0.5).abs() < 0.06 && (p_mid[1] - 0.5).abs() < 0.06,
        "expected mid-sweep near (0.5, 0.5) at t=0.70, got {p_mid:?}"
    );
    // At t = 0.90 (end hold), position must stay at [0.8, 0.8].
    let p_end = pad.pos(&live.knobs, 0.90);
    assert!(
        (p_end[0] - 0.8).abs() < 0.02 && (p_end[1] - 0.8).abs() < 0.02,
        "expected end hold at t=0.90, got {p_end:?}"
    );
}

#[test]
fn orbit_manual_override_keeps_playback_running_and_cue_fade_returns_via_closest_point() {
    let bank = Bank::default();
    let mut engine = Engine::new(48000.);
    let mut live = Patch::default();
    live.knobs[199] = 0.2; // Loop
    live.knobs[200] = 0.75; // 1/2
    let pad = &mut engine.settings.design.pad;
    pad.count = 4;
    pad.path[0] = [0.2, 0.2];
    pad.path[1] = [0.8, 0.2];
    pad.path[2] = [0.8, 0.8];
    pad.path[3] = [0.2, 0.8];
    pad.set_closed(true);

    let fade = 0.35; // 490 ms
    engine.configure(
        &bank,
        live,
        LIVE,
        fade,
        Default::default(),
        [crate::morph::Route::default(); crate::morph::CONNECTIONS],
    );
    engine.note_on(0, 60, 0.8, None);
    for _ in 0..2400 {
        engine.tick();
    }
    let phase_before = engine.frame().orbit;

    // Move manually near [0.1, 0.8] (closest to bottom-left corner of orbit) while playback runs.
    engine.set_orbit_manual(Some([0.1, 0.8]));
    for _ in 0..16000 {
        engine.tick();
    }
    let held_frame = engine.frame();
    assert!(
        (held_frame.orbit - phase_before).abs() > 0.05,
        "orbit phase must keep advancing during manual movement"
    );
    assert!(
        (held_frame.orbit_xy[0] - 0.1).abs() < 0.03 && (held_frame.orbit_xy[1] - 0.8).abs() < 0.03,
        "manual override should reach manual target, got {:?}",
        held_frame.orbit_xy
    );

    // Release manual override -> Jump Speed returns via closest point on orbit and merges into live head.
    engine.set_orbit_manual(None);
    for _ in 0..4800 {
        engine.tick();
    }
    let returning_frame = engine.frame();
    assert!(returning_frame.moving, "Jump Speed return should report moving");
    // After 100ms of a 490ms return, cursor has lifted smoothly off [0.1, 0.8] along the orbit pull.
    let moved_from_release =
        (returning_frame.orbit_xy[0] - 0.1).hypot(returning_frame.orbit_xy[1] - 0.8);
    assert!(
        moved_from_release > 0.03,
        "expected return pull toward orbit, got {:?}",
        returning_frame.orbit_xy
    );

    // After full fade duration (~600ms), cursor must lock seamlessly onto live moving orbit head.
    for _ in 0..30000 {
        engine.tick();
    }
    let landed = engine.frame();
    let expected = engine.settings.design.pad.xy(&live.knobs, landed.orbit, 60);
    assert!(
        (landed.orbit_xy[0] - expected[0]).hypot(landed.orbit_xy[1] - expected[1]) < 0.03,
        "expected landing on live orbit {expected:?}, got {:?}",
        landed.orbit_xy
    );
}

#[test]
fn real_presets_all_exist_and_carry_real_tag() {
    let real_bit = crate::program::tag_mask(&["Real"]);
    assert_ne!(real_bit, 0);
    let mut seen = HashSet::new();
    for &name in crate::program::real::REAL_PRESETS {
        assert!(seen.insert(name.to_lowercase()), "duplicate Real preset: {name}");
        assert!(
            crate::program::SHIPPED
                .iter()
                .any(|p| p.name.eq_ignore_ascii_case(name)),
            "REAL_PRESETS entry not found in SHIPPED: {name}"
        );
        assert_ne!(
            crate::program::shipped_tags(name) & real_bit,
            0,
            "{name} missing Real tag bit"
        );
    }
}

#[test]
fn live_cloud_true_snapshot_freeze_keeps_audio_and_advances_grains() {
    let sr = 48_000.0;
    let mut ring = crate::input::RingBuffer::new(sr);
    // Fill live ring with a 440 Hz tone.
    for i in 0..48_000 {
        let s = (i as f32 * 440.0 * std::f32::consts::TAU / sr).sin() * 0.5;
        ring.push([s, s]);
    }
    ring.set_snapshot_freeze(true);
    assert!(ring.is_snapshot_frozen());
    let before = ring.read_snapshot(500.0);

    // Push complete silence well past the snapshot moment.
    for _ in 0..48_000 {
        ring.push([0.0, 0.0]);
    }
    // Live ring is now silent, while snapshot stays intact.
    assert!(ring.read_back(500.0)[0].abs() < 1e-6);
    assert!((ring.read_snapshot(500.0)[0] - before[0]).abs() < 1e-6);

    // LiveCloud with Freeze=1.0 continues emitting pitched audio from the snapshot.
    let mut cloud = crate::studio::Cloud::default();
    cloud.seed(42);
    let mut k = [0.0f32; 11];
    k[0] = 1.0; // Cloud
    k[1] = 0.2; // Lookback
    k[2] = 0.3; // Size
    k[3] = 0.6; // Density
    k[6] = 0.5; // Width
    k[9] = 1.0; // Freeze >= 0.5 -> snapshot mode
    k[10] = 0.75; // +12 st grain pitch
    let mut energy = 0.0f32;
    let mut prev = 0.0f32;
    let mut zero_crossings = 0usize;
    for _ in 0..8192 {
        let out = cloud.tick_live::<2>(&k, &ring, sr, 1.0, false);
        assert!(out[0].is_finite() && out[1].is_finite());
        energy += out[0] * out[0];
        if (prev < 0.0 && out[0] >= 0.0) || (prev >= 0.0 && out[0] < 0.0) {
            zero_crossings += 1;
        }
        prev = out[0];
    }
    assert!(energy > 1.0, "frozen snapshot energy={energy}");
    assert!(
        zero_crossings > 100,
        "frozen grains must keep advancing, zero_crossings={zero_crossings}"
    );

    // An unfrozen LiveCloud on the same shared ring must stay on live (silent) input,
    // never leaking into the latched snapshot.
    let mut live_cloud = crate::studio::Cloud::default();
    live_cloud.seed(42);
    let mut k_live = k;
    k_live[9] = 0.0;
    let mut live_energy = 0.0f32;
    for _ in 0..4096 {
        let out = live_cloud.tick_live::<2>(&k_live, &ring, sr, 1.0, false);
        live_energy += out[0] * out[0];
    }
    assert!(
        live_energy < 1e-6,
        "unfrozen osc leaked frozen snapshot: live_energy={live_energy}"
    );
}

#[test]
fn live_cloud_per_voice_seeds_decorrelated_and_repeatable() {
    let sr = 48_000.0;
    let mut ring = crate::input::RingBuffer::new(sr);
    for i in 0..48_000 {
        let t = i as f32 / sr;
        let l = (t * 220.0 * std::f32::consts::TAU).sin() * 0.4
            + (t * 554.37 * std::f32::consts::TAU).sin() * 0.3;
        let r = (t * 329.63 * std::f32::consts::TAU).sin() * 0.4;
        ring.push([l, r]);
    }
    let mut k = [0.0f32; 11];
    k[0] = 1.0;
    k[1] = 0.35;
    k[2] = 0.32;
    k[3] = 0.75;
    k[4] = 0.6;
    k[5] = 0.3;
    k[6] = 0.85;
    k[7] = 0.4;
    k[10] = 0.5;

    let render = |seed: u32| -> Vec<[f32; 2]> {
        let mut cloud = crate::studio::Cloud::default();
        cloud.seed(crate::studio::mix_seed(seed, 1));
        cloud.set_live_options(0.5, 0.5, 0.0, 0.5);
        (0..4096)
            .map(|_| cloud.tick_live::<2>(&k, &ring, sr, 1.0, false))
            .collect()
    };

    let v1a = render(1);
    let v1b = render(1);
    let v2 = render(2);
    assert_eq!(v1a, v1b, "same voice seed must be bit-repeatable");

    let mut diff_energy = 0.0f32;
    for (a, b) in v1a.iter().zip(&v2) {
        diff_energy += (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2);
    }
    assert!(
        diff_energy > 1.0,
        "distinct voice seeds must decorrelate, diff_energy={diff_energy}"
    );
}

#[test]
fn live_cloud_octave_scatter_and_independent_timing() {
    let sr = 48_000.0;
    let mut ring = crate::input::RingBuffer::new(sr);
    for i in 0..48_000 {
        let s = (i as f32 * 220.0 * std::f32::consts::TAU / sr).sin() * 0.5;
        ring.push([s, s]);
    }
    // Octave scatter = 1.0, detune = 0.0, freeze = 1.0 -> distinct octave jumps vs un-scattered.
    let mut k = [0.0f32; 11];
    k[0] = 1.0;
    k[1] = 0.25;
    k[2] = 0.25;
    k[3] = 0.0; // 1 grain at a time to observe clean timing
    k[4] = 1.0; // Max position scatter
    k[5] = 0.0; // Zero continuous detune
    k[9] = 1.0; // Snapshot freeze
    k[10] = 0.5;

    let mut c_plain = crate::studio::Cloud::default();
    c_plain.seed(99);
    c_plain.set_live_options(0.0, 0.0, 0.0, 0.5);

    let mut c_oct = crate::studio::Cloud::default();
    c_oct.seed(99);
    c_oct.set_live_options(1.0, 0.0, 0.0, 0.5);

    let mut diff = 0.0f32;
    let mut timing_check_a = Vec::with_capacity(8000);
    let mut timing_check_b = Vec::with_capacity(8000);
    let mut c_pos0 = crate::studio::Cloud::default();
    c_pos0.seed(99);
    c_pos0.set_live_options(0.0, 0.0, 0.0, 0.5);
    let mut k_pos0 = k;
    k_pos0[4] = 0.0;

    for _ in 0..8000 {
        let a = c_plain.tick_live::<2>(&k, &ring, sr, 1.0, false);
        let b = c_oct.tick_live::<2>(&k, &ring, sr, 1.0, false);
        diff += (a[0] - b[0]).abs();
        timing_check_a.push(a[0]);
        timing_check_b.push(c_pos0.tick_live::<2>(&k_pos0, &ring, sr, 1.0, false)[0]);
    }
    assert!(diff > 10.0, "octave scatter should alter grain pitches, diff={diff}");

    // With timing_scatter = 0, changing position scatter must keep zero-envelope boundaries identical.
    let quiet = |buf: &[f32]| {
        buf.iter()
            .enumerate()
            .filter(|(_, x)| x.abs() < 1e-6)
            .map(|(i, _)| i)
            .count()
    };
    assert!(
        (quiet(&timing_check_a) as isize - quiet(&timing_check_b) as isize).abs() < 40,
        "timing should stay uniform when timing_scatter = 0"
    );
}

#[test]
fn live_cloud_pitch_independent_duration_and_filtered_feedback() {
    let sr = 48_000.0;
    let mut ring = crate::input::RingBuffer::new(sr);
    for i in 0..48_000 {
        let s = (i as f32 * 330.0 * std::f32::consts::TAU / sr).sin() * 0.5;
        ring.push([s, s]);
    }
    ring.capture_snapshot();

    // Measure grain active envelope length for -12 st vs +12 st.
    let active_len = |pitch_knob: f32| -> usize {
        let mut cloud = crate::studio::Cloud::default();
        cloud.seed(7);
        let mut k = [0.0f32; 11];
        k[0] = 1.0;
        k[1] = 0.3;
        k[2] = 0.25; // duration = 0.012 + 0.0625 * 0.48 = 0.042 s = 2016 samples
        k[3] = 0.0;
        k[9] = 1.0;
        k[10] = pitch_knob;
        let mut last_nonzero = 0;
        for i in 0..2016 {
            let out = cloud.tick_live::<2>(&k, &ring, sr, 1.0, false);
            if out[0].abs() > 1e-5 {
                last_nonzero = i;
            }
        }
        last_nonzero
    };
    let low = active_len(0.25); // -12 st
    let high = active_len(0.75); // +12 st
    assert!(
        (low as isize - high as isize).abs() < 20,
        "grain duration must be pitch-independent: low={low}, high={high}"
    );

    // Filtered feedback delay: stable under impulse, decays cleanly, attenuates HF.
    let mut fb = crate::studio::FeedbackDelay::new(sr);
    let mut peak = 0.0f32;
    let mut tail = 0.0f32;
    for i in 0..24_000 {
        let x = if i == 0 { [0.8, 0.8] } else { [0.0, 0.0] };
        let y = fb.tick(x, 0.72, 0.25, sr);
        assert!(y[0].is_finite() && y[1].is_finite());
        peak = peak.max(y[0].abs());
        if i >= 4000 {
            tail = tail.max(y[0].abs());
        }
    }
    assert!(peak < 2.0, "feedback must stay bounded, peak={peak}");
    assert!(tail > 0.01, "feedback must sustain a decaying return tail, tail={tail}");
}

#[test]
fn orbit_motion_kinematics_derive_speed_accel_dir_curvature_and_proximity() {
    use crate::studio::{OrbitMotion, Pad};

    let pad = Pad::default();
    let enabled = [true; SLOTS.len()];
    let dt = 0.01;

    // 1. Stationary right on planet 0 -> speed/accel/dir/curvature stay 0, proximity = 1.
    let mut m = OrbitMotion::default();
    for _ in 0..10 {
        m.step(pad.nodes[0], dt, &pad, enabled);
    }
    assert!(m.speed < 1e-4, "stationary speed={}", m.speed);
    assert!(m.accel < 1e-4, "stationary accel={}", m.accel);
    assert!(m.dir_x.abs() < 1e-4 && m.dir_y.abs() < 1e-4);
    assert!(m.curvature < 1e-4);
    assert!((m.proximity - 1.0).abs() < 1e-4, "on-planet prox={}", m.proximity);

    // 2. Straight rightward motion -> speed > 0, dir_x -> +1, dir_y ~ 0, curvature ~ 0.
    let mut m = OrbitMotion::default();
    for i in 0..40 {
        m.step([0.1 + i as f32 * 0.015, 0.5], dt, &pad, enabled);
    }
    assert!(m.speed > 0.5, "linear speed={}", m.speed);
    assert!(m.dir_x > 0.85 && m.dir_y.abs() < 0.05, "dir=({}, {})", m.dir_x, m.dir_y);
    assert!(m.curvature < 0.02, "straight curvature={}", m.curvature);

    // 3. Sharp reversal spikes acceleration and curvature.
    let accel_before = m.accel;
    m.step([0.65, 0.5], dt, &pad, enabled);
    m.step([0.55, 0.5], dt, &pad, enabled);
    assert!(m.accel > accel_before + 0.1, "reversal accel {} vs {}", m.accel, accel_before);

    // 4. Circular path -> positive curvature and rotating unit direction.
    let mut m = OrbitMotion::default();
    let r = 0.2;
    for i in 0..60 {
        let a = i as f32 * 0.12;
        m.step([0.5 + r * a.cos(), 0.5 + r * a.sin()], dt, &pad, enabled);
    }
    assert!(m.speed > 0.5, "circle speed={}", m.speed);
    assert!(m.curvature > 0.2, "circle curvature={}", m.curvature);
    assert!(m.dir_x.hypot(m.dir_y) > 0.5);

    // 5. Disabled scene planet is ignored by proximity.
    let mut no_p0 = enabled;
    no_p0[0] = false;
    let mut m = OrbitMotion::default();
    m.step(pad.nodes[0], dt, &pad, no_p0);
    assert!(m.proximity < 0.5, "disabled planet 0 prox={}", m.proximity);
}

#[test]
fn orbit_motion_formulas_and_engine_routes_work() {
    use crate::formula::Formula;
    use crate::modulation::Design;

    for (kw, idx) in [
        ("ospd", ORBIT_SPEED),
        ("oacc", ORBIT_ACCEL),
        ("odx", ORBIT_DIR_X),
        ("ody", ORBIT_DIR_Y),
        ("ocrv", ORBIT_CURVATURE),
        ("oprx", ORBIT_PROXIMITY),
    ] {
        let f = Formula::compile(kw).expect(kw);
        assert_eq!(f.source_mask(), 1u64 << idx, "mask mismatch for {kw}");
        let mut src = [0.; SOURCES.len()];
        src[idx] = 0.42;
        let out = f.evaluate(0., 0., &src);
        assert!((out - 0.42).abs() < 1e-6, "eval mismatch for {kw}: {out}");
    }

    // Verify Engine produces live Orbit motion sources and modulates audio when routed.
    let mut bank = Bank::default();
    let mut patch = bank.slots[0].as_ref().unwrap().sound;
    patch.knobs[CUTOFF] = 0.35;
    patch.knobs[RES] = 0.3;
    patch.knobs[199] = 1. / 5.; // Orbit playback: Forward
    patch.knobs[200] = 0.85; // Fast orbit
    let mut slot1 = patch;
    slot1.knobs[POS_A] = 0.65;
    bank.slots[0].as_mut().unwrap().sound = patch;
    if let Some(s1) = bank.slots[1].as_mut() {
        s1.sound = slot1;
    }

    let mut design = Design::default();
    design.pad.path[0] = [0.15, 0.25];
    design.pad.path[1] = [0.85, 0.25];
    design.pad.path[2] = [0.85, 0.75];
    design.pad.path[3] = [0.15, 0.75];
    design.pad.count = 4;
    design.pad.set_closed(true);

    let library = crate::assets::Library::default();
    let render = |routed: bool| {
        let mut e = Engine::new(48_000.);
        e.settings.design = design;
        let mut p = patch;
        if routed {
            p.depth[ORBIT_SPEED][CUTOFF] = 0.55;
            p.depth[ORBIT_DIR_X][RES] = 0.35;
            p.depth[ORBIT_CURVATURE][POS_A] = 0.4;
        }
        e.configure(&bank, p, LIVE, 0., [0.; SLOTS.len()], [Route::default(); CONNECTIONS]);
        e.note_on(0, 60, 0.85, None);
        let mut peak_speed = 0.0f32;
        let mut max_abs_dir_x = 0.0f32;
        let mut peak_curv = 0.0f32;
        let mut samples = Vec::with_capacity(24_000);
        for block in 0..(24_000 / CONTROL) {
            let start = block * CONTROL;
            e.render(&library, start..start + CONTROL, |_, pair| {
                samples.push((pair[0], pair[1]));
            });
            let f = e.frame();
            peak_speed = peak_speed.max(f.sources[ORBIT_SPEED]);
            max_abs_dir_x = max_abs_dir_x.max(f.sources[ORBIT_DIR_X].abs());
            peak_curv = peak_curv.max(f.sources[ORBIT_CURVATURE]);
        }
        assert!(peak_speed > 0.2, "expected live orbit speed, got {peak_speed}");
        assert!(max_abs_dir_x > 0.3, "expected live orbit dir X, got {max_abs_dir_x}");
        assert!(peak_curv > 0.05, "expected live orbit curvature, got {peak_curv}");
        samples
    };

    let before = render(false);
    let after = render(true);
    let rms_diff = (before
        .iter()
        .zip(&after)
        .map(|(&(bl, br), &(al, ar))| (al - bl).powi(2) + (ar - br).powi(2))
        .sum::<f32>()
        / (2. * before.len() as f32))
        .sqrt();
    assert!(rms_diff > 1e-3, "expected audible diff from Orbit motion routing, got {rms_diff}");
}

#[test]
#[ignore]
fn live_cloud_render_examples() {
    use std::f32::consts::TAU;
    let out_dir = std::env::temp_dir().join("tableau-examples/live-cloud");
    std::fs::create_dir_all(&out_dir).unwrap();
    let sr = 48_000.0f32;
    let total = 48_000 * 4; // 4 seconds: 1s warm live fill -> 3s frozen chord texture (live input goes silent at 1.2s)
    let chord_ratios = [1.0f32, 1.2599, 1.4983]; // C / E / G major triad

    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: sr as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let write_wav = |name: &str, buf: &[[f32; 2]]| {
        let path = out_dir.join(name);
        let mut w = hound::WavWriter::create(&path, spec).unwrap();
        for &[l, r] in buf {
            w.write_sample((l.clamp(-1.0, 1.0) * 32767.0) as i16).unwrap();
            w.write_sample((r.clamp(-1.0, 1.0) * 32767.0) as i16).unwrap();
        }
        w.finalize().unwrap();
        path.display().to_string()
    };

    let stats = |buf: &[[f32; 2]]| {
        let mut peak = 0.0f32;
        let mut sq = 0.0f64;
        let mut post_sq = 0.0f64;
        let mut lr = 0.0f64;
        let mut ll = 0.0f64;
        let mut rr = 0.0f64;
        for (i, &[l, r]) in buf.iter().enumerate() {
            peak = peak.max(l.abs()).max(r.abs());
            let e = (l as f64 * l as f64 + r as f64 * r as f64) * 0.5;
            sq += e;
            if i >= 48_000 * 2 {
                post_sq += e;
            }
            lr += l as f64 * r as f64;
            ll += l as f64 * l as f64;
            rr += r as f64 * r as f64;
        }
        let rms = (sq / buf.len() as f64).sqrt() as f32;
        let post_rms = (post_sq / (buf.len() / 2) as f64).sqrt() as f32;
        let corr = (lr / (ll.sqrt() * rr.sqrt()).max(1e-12)) as f32;
        (peak, rms, post_rms, corr)
    };

    // Rich stereo source phrase for the first 1.2s, then silence so freeze retention is unmistakable.
    let source_sample = |i: usize| -> [f32; 2] {
        if i >= (sr * 1.2) as usize {
            return [0.0, 0.0];
        }
        let t = i as f32 / sr;
        let env = (t * 8.0).min(1.0) * (1.0 - ((t - 0.9) / 0.3).clamp(0.0, 1.0));
        let l = ((t * 220.0 * TAU).sin() * 0.45
            + (t * 329.63 * TAU).sin() * 0.30
            + (t * 440.0 * TAU).sin() * 0.20
            + (t * 659.25 * TAU).sin() * 0.12)
            * env;
        let r = ((t * 220.0 * TAU + 0.4).sin() * 0.42
            + (t * 330.4 * TAU).sin() * 0.30
            + (t * 441.0 * TAU).sin() * 0.20
            + (t * 554.37 * TAU).sin() * 0.15)
            * env;
        [l * 0.65, r * 0.65]
    };

    // BEFORE: simulates previous LiveCloud behavior:
    // - identical RNG seed (0) across all 3 chord voices
    // - moving ring buffer with no snapshot freeze (g.pos stalled by 1-k[9])
    // - no octave scatter, no independent timing scatter, no filtered feedback
    let mut ring_before = crate::input::RingBuffer::new(sr);
    let mut before = vec![[0.0f32; 2]; total];
    struct OldGrain {
        pos: f32,
        step: f32,
        phase: f32,
        speed: f32,
        pan: f32,
    }
    struct OldCloud {
        grains: [OldGrain; 12],
        seed: u32,
        next: f32,
        slot: usize,
    }
    impl OldCloud {
        fn new() -> Self {
            Self {
                grains: std::array::from_fn(|_| OldGrain {
                    pos: 0.0,
                    step: 0.0,
                    phase: 0.0,
                    speed: 0.0,
                    pan: 0.0,
                }),
                seed: 0,
                next: 0.0,
                slot: 0,
            }
        }
        fn tick(&mut self, ring: &crate::input::RingBuffer, sr: f32, ratio: f32, freeze: f32) -> [f32; 2] {
            let len = ring.len().max(2) as f32;
            let duration = 0.012 + 0.42f32.powi(2) * 0.48;
            let density = 1.0 + 10.0 * 0.72;
            let scatter = 0.35f32;
            let width = 0.85f32;
            if self.next <= 0.0 {
                let lookback = (0.28 * 0.9 + (crate::studio::random(&mut self.seed) - 0.5) * scatter * 0.4)
                    .clamp(0.002, 0.98)
                    * len;
                let pitch = 0.12 * 24.0 * (crate::studio::random(&mut self.seed) - 0.5);
                let step = ratio
                    * (pitch / 12.0).exp2()
                    * if crate::studio::random(&mut self.seed) < 0.25 { -1.0 } else { 1.0 };
                self.grains[self.slot] = OldGrain {
                    pos: lookback,
                    step: 1.0 - step,
                    phase: 0.0,
                    speed: 1.0 / (duration * sr),
                    pan: (2.0 * crate::studio::random(&mut self.seed) - 1.0) * width,
                };
                self.slot = (self.slot + 1) % 12;
                self.next += duration * sr / density
                    * (1.0 + 0.15 * scatter * (2.0 * crate::studio::random(&mut self.seed) - 1.0));
            }
            self.next -= 1.0;
            let mut out = [0.0f32; 2];
            for g in &mut self.grains {
                if g.speed == 0.0 || g.phase >= 1.0 {
                    continue;
                }
                let win = (std::f32::consts::PI * g.phase).sin();
                let gain = win * (0.65 + 0.35 * win);
                let [l, r] = ring.read_back(g.pos);
                out[0] += l * gain * (1.0 - g.pan);
                out[1] += r * gain * (1.0 + g.pan);
                g.pos = (g.pos + g.step * (1.0 - freeze)).clamp(2.0, len - 2.0);
                g.phase += g.speed;
            }
            out.map(|x| x / density.sqrt())
        }
    }
    let mut old_voices = [OldCloud::new(), OldCloud::new(), OldCloud::new()];
    let mut old_v_out = [[0.0f32; 2]; 3];
    let mut old_corr_sum = 0.0f64;
    let mut old_e0 = 0.0f64;
    let mut old_e1 = 0.0f64;
    for i in 0..total {
        ring_before.push(source_sample(i));
        let freeze = if i >= 48_000 { 1.0 } else { 0.0 };
        let mut mix = [0.0f32; 2];
        for (vi, (&ratio, v)) in chord_ratios.iter().zip(&mut old_voices).enumerate() {
            let y = v.tick(&ring_before, sr, ratio, freeze);
            old_v_out[vi] = y;
            mix[0] += y[0] * 0.38;
            mix[1] += y[1] * 0.38;
        }
        old_corr_sum += old_v_out[0][0] as f64 * old_v_out[1][0] as f64;
        old_e0 += (old_v_out[0][0] as f64).powi(2);
        old_e1 += (old_v_out[1][0] as f64).powi(2);
        before[i] = mix;
    }
    let old_inter_voice_corr = (old_corr_sum / (old_e0.sqrt() * old_e1.sqrt()).max(1e-12)) as f32;

    // AFTER: new LiveCloud with:
    // - independent repeatable per-voice seeds
    // - true snapshot freeze while live input goes silent
    // - octave scatter for harmonic shimmer
    // - independent stochastic grain timing
    // - filtered delay feedback return path
    let mut ring_after = crate::input::RingBuffer::new(sr);
    let mut after = vec![[0.0f32; 2]; total];
    let mut new_voices = std::array::from_fn::<_, 3, _>(|vi| {
        let mut c = crate::studio::Cloud::default();
        c.seed(crate::studio::mix_seed(100 + vi as u32, vi as u32 + 1));
        c.set_live_options(0.45, 0.55, 0.52, 0.42);
        c
    });
    let mut new_fb = std::array::from_fn::<_, 3, _>(|_| crate::studio::FeedbackDelay::new(sr));
    let mut k = [0.0f32; 11];
    k[0] = 1.0; // Cloud
    k[1] = 0.28; // Lookback
    k[2] = 0.42; // Size
    k[3] = 0.72; // Density
    k[4] = 0.35; // Scatter
    k[5] = 0.12; // Detune
    k[6] = 0.85; // Width
    k[7] = 0.25; // Reverse
    k[8] = 0.35; // Window
    k[9] = 0.0; // Freeze toggled at 1.0s
    k[10] = 0.5; // Grain pitch
    let mut new_v_out = [[0.0f32; 2]; 3];
    let mut new_corr_sum = 0.0f64;
    let mut new_e0 = 0.0f64;
    let mut new_e1 = 0.0f64;
    for i in 0..total {
        ring_after.push(source_sample(i));
        let freeze = i >= 48_000;
        ring_after.set_snapshot_freeze(freeze);
        k[9] = if freeze { 1.0 } else { 0.0 };
        let mut mix = [0.0f32; 2];
        for (vi, &ratio) in chord_ratios.iter().enumerate() {
            let y = new_voices[vi].tick_live_with_feedback::<2>(
                &k,
                &ring_after,
                sr,
                ratio,
                false,
                Some(&mut new_fb[vi]),
            );
            new_v_out[vi] = y;
            mix[0] += y[0] * 0.30;
            mix[1] += y[1] * 0.30;
        }
        new_corr_sum += new_v_out[0][0] as f64 * new_v_out[1][0] as f64;
        new_e0 += (new_v_out[0][0] as f64).powi(2);
        new_e1 += (new_v_out[1][0] as f64).powi(2);
        after[i] = [mix[0].tanh(), mix[1].tanh()];
    }
    let new_inter_voice_corr = (new_corr_sum / (new_e0.sqrt() * new_e1.sqrt()).max(1e-12)) as f32;

    let before_path = write_wav("before.wav", &before);
    let after_path = write_wav("after.wav", &after);
    let (bp, br, bpost, bcorr) = stats(&before);
    let (ap, ar, apost, acorr) = stats(&after);
    println!("BEFORE path={before_path} peak={bp:.4} rms={br:.4} post_freeze_rms={bpost:.4} stereo_corr={bcorr:.4} inter_voice_corr={old_inter_voice_corr:.4}");
    println!("AFTER  path={after_path} peak={ap:.4} rms={ar:.4} post_freeze_rms={apost:.4} stereo_corr={acorr:.4} inter_voice_corr={new_inter_voice_corr:.4}");
}

#[test]
#[ignore]
fn render_orbit_motion_examples() {
    use crate::modulation::Design;
    use std::io::Write;
    let out_dir = std::env::temp_dir().join("tableau-examples/orbit-motion");
    std::fs::create_dir_all(&out_dir).expect("create output dir");

    let sr = 48_000u32;
    let total_samples = (sr as usize) * 4;
    let release_at = (sr as usize) * 32 / 10;

    let mut bank = Bank::default();
    let mut base = bank.slots[0].as_ref().unwrap().sound;
    base.knobs[CUTOFF] = 0.28;
    base.knobs[RES] = 0.28;
    base.knobs[ATTACK] = 0.14;
    base.knobs[DECAY] = 0.45;
    base.knobs[SUSTAIN] = 0.85;
    base.knobs[RELEASE] = 0.42;
    base.knobs[POS_A] = 0.18;
    base.knobs[POS_B] = 0.62;
    base.knobs[MIX] = 0.45;
    base.knobs[OUT] = 0.62;
    base.knobs[199] = 1. / 5.; // Forward orbit
    base.knobs[200] = 0.68; // Musical moving orbit speed

    let mut slot1 = base;
    slot1.knobs[POS_A] = 0.72;
    slot1.knobs[CUTOFF] = 0.42;
    let mut slot2 = base;
    slot2.knobs[POS_B] = 0.22;
    slot2.knobs[RES] = 0.48;
    bank.slots[0].as_mut().unwrap().sound = base;
    if let Some(s1) = bank.slots[1].as_mut() {
        s1.sound = slot1;
    }
    if let Some(s2) = bank.slots[2].as_mut() {
        s2.sound = slot2;
    }

    // Curved looping path with straight sweeps and tight bends near planets.
    let mut design = Design::default();
    let pts = [
        [0.50, 0.10],
        [0.88, 0.34],
        [0.64, 0.50],
        [0.78, 0.84],
        [0.24, 0.82],
        [0.40, 0.50],
        [0.12, 0.34],
    ];
    for (i, p) in pts.into_iter().enumerate() {
        design.pad.path[i] = p;
    }
    design.pad.count = pts.len() as u8;
    design.pad.set_closed(true);
    design.pad.rebuild_bends();

    let library = crate::assets::Library::default();
    let notes = [48u8, 55, 58, 62, 63]; // C3, G3, Bb3, D4, Eb4

    let render = |routed: bool| {
        let mut e = Engine::new(sr as f32);
        e.settings.design = design;
        let mut p = base;
        if routed {
            p.depth[ORBIT_SPEED][CUTOFF] = 0.48;
            p.depth[ORBIT_ACCEL][DRIVE_A] = 0.32;
            p.depth[ORBIT_DIR_X][FILTER_SPREAD[0]] = 0.65;
            p.depth[ORBIT_DIR_Y][RES] = 0.30;
            p.depth[ORBIT_CURVATURE][POS_A] = 0.42;
            p.depth[ORBIT_PROXIMITY][MIX] = 0.28;
        }
        e.configure(&bank, p, LIVE, 0., [0.; SLOTS.len()], [Route::default(); CONNECTIONS]);
        for &n in &notes {
            e.note_on(0, n, 0.78, None);
        }
        let mut peaks = [0.0f32; 6];
        let mut out = Vec::with_capacity(total_samples);
        let mut released = false;
        let mut pos = 0usize;
        while pos < total_samples {
            if !released && pos >= release_at {
                for &n in &notes {
                    e.note_off(0, n, None, false);
                }
                released = true;
            }
            let end = (pos + CONTROL).min(total_samples);
            e.render(&library, pos..end, |_, pair| {
                out.push((pair[0], pair[1]));
            });
            let f = e.frame();
            for (k, &s) in ORBIT_MOTION_SOURCES.iter().enumerate() {
                peaks[k] = peaks[k].max(f.sources[s].abs());
            }
            pos = end;
        }
        (out, peaks)
    };

    let (before, _) = render(false);
    let (after, peaks) = render(true);

    let write_wav = |path: &str, data: &[(f32, f32)]| {
        let mut file = std::fs::File::create(path).expect("create wav");
        let data_bytes = (data.len() * 4) as u32;
        file.write_all(b"RIFF").unwrap();
        file.write_all(&(36 + data_bytes).to_le_bytes()).unwrap();
        file.write_all(b"WAVEfmt ").unwrap();
        file.write_all(&16u32.to_le_bytes()).unwrap();
        file.write_all(&1u16.to_le_bytes()).unwrap();
        file.write_all(&2u16.to_le_bytes()).unwrap();
        file.write_all(&sr.to_le_bytes()).unwrap();
        file.write_all(&(sr * 4).to_le_bytes()).unwrap();
        file.write_all(&4u16.to_le_bytes()).unwrap();
        file.write_all(&16u16.to_le_bytes()).unwrap();
        file.write_all(b"data").unwrap();
        file.write_all(&data_bytes.to_le_bytes()).unwrap();
        for &(l, r) in data {
            let li = (l.clamp(-1., 1.) * 32767.0) as i16;
            let ri = (r.clamp(-1., 1.) * 32767.0) as i16;
            file.write_all(&li.to_le_bytes()).unwrap();
            file.write_all(&ri.to_le_bytes()).unwrap();
        }
    };

    let before_path = out_dir.join("before.wav");
    let after_path = out_dir.join("after.wav");
    write_wav(before_path.to_str().unwrap(), &before);
    write_wav(after_path.to_str().unwrap(), &after);

    let stats = |data: &[(f32, f32)]| {
        let n = data.len() as f32;
        let rms = (data.iter().map(|&(l, r)| l * l + r * r).sum::<f32>() / (2. * n)).sqrt();
        let peak = data.iter().map(|&(l, r)| l.abs().max(r.abs())).fold(0.0f32, f32::max);
        let mid_e: f32 = data.iter().map(|&(l, r)| (0.5 * (l + r)).powi(2)).sum();
        let side_e: f32 = data.iter().map(|&(l, r)| (0.5 * (l - r)).powi(2)).sum();
        let width = (side_e / mid_e.max(1e-12)).sqrt();
        let mut bright_e = 0.0f32;
        for w in data.windows(2) {
            let dl = w[1].0 - w[0].0;
            let dr = w[1].1 - w[0].1;
            bright_e += dl * dl + dr * dr;
        }
        let brightness = (bright_e / (2. * n)).sqrt() / rms.max(1e-12);
        (rms, peak, width, brightness)
    };
    let (b_rms, b_peak, b_width, b_bright) = stats(&before);
    let (a_rms, a_peak, a_width, a_bright) = stats(&after);
    let rms_diff = (before
        .iter()
        .zip(&after)
        .map(|(&(bl, br), &(al, ar))| (al - bl).powi(2) + (ar - br).powi(2))
        .sum::<f32>()
        / (2. * before.len() as f32))
        .sqrt();
    let peak_diff = before
        .iter()
        .zip(&after)
        .map(|(&(bl, br), &(al, ar))| (al - bl).abs().max((ar - br).abs()))
        .fold(0.0f32, f32::max);
    println!("before: rms={b_rms:.5} peak={b_peak:.5} width={b_width:.4} brightness={b_bright:.4}");
    println!("after:  rms={a_rms:.5} peak={a_peak:.5} width={a_width:.4} brightness={a_bright:.4}");
    println!("diff:   rms_diff={rms_diff:.5} peak_diff={peak_diff:.5}");
    println!("orbit_motion_peaks: speed={:.3} accel={:.3} dir_x={:.3} dir_y={:.3} curve={:.3} prox={:.3}",
        peaks[0], peaks[1], peaks[2], peaks[3], peaks[4], peaks[5]);
}
