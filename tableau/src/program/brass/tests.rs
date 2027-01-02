use super::*;
use crate::{engine::Engine, program::BRASS_START};

#[test]
fn brass_lip_table_opens_from_a_sine() {
    let table = lip_table();
    let mut last = -1.;
    for (j, row) in table.drawing.cycles.iter().enumerate() {
        // Ratio of the second harmonic to the fundamental, independent
        // of level. The attack must open continuously and stay in phase.
        let partial = |n: f32| {
            row.iter()
                .enumerate()
                .map(|(i, v)| v * (TAU * n * i as f32 / LEN as f32).sin())
                .sum::<f32>()
        };
        let q = -partial(2.) / partial(1.);
        if j == 0 {
            assert!(q.abs() < 0.00001);
        }
        assert!(partial(1.) > 0. && q > last && q < 1.);
        assert!(row.iter().all(|v| v.is_finite() && v.abs() <= 1.0001));
        last = q;
    }
    assert!(last > 0.9);
}

#[test]
fn brass_players_and_controls() {
    assert_eq!(COUNT, 20);
    for (i, h) in HORNS.iter().enumerate() {
        let p = Program::shipped(BRASS_START + i);
        let name = h.preset.name;
        assert!(h.preset.tags.contains(&"Brass") && p.valid(), "{name}");
        assert_eq!(p.setup.name, name);
        assert!(p.live.knobs[crate::patch::AMP_LINK] == 0.);
        assert_eq!(
            p.design.amp_routing.targets,
            crate::modulation::AmpTarget::ALL
        );
        assert!(p.library.clips.iter().all(Option::is_none));
        assert!(p.library.tables[0].is_some());
        let expected = match h.players {
            Players::Section(n, _) => n,
            _ => 1,
        };
        assert_eq!(voice_count(0, &p.live.knobs), expected, "{name}");
        assert_eq!(p.routes[connection(4, 3)].depth, 1.);
        assert_eq!(p.design.modifiers.get(1, POS_A + 1), 5);
        for slot in 0..5 {
            let s = p.bank.scene(slot).unwrap();
            for src in [3, 9, 10, 11, 12, PRESSURE, SLIDE, KEY_SOURCE] {
                assert!(
                    s.depth[src].iter().any(|&v| v != 0.),
                    "{name} scene {slot} missing {}",
                    SOURCES[src]
                );
            }
        }
    }
}

#[test]
#[ignore = "play each brass voice through attack, pressure, wheel and release"]
fn brass_phrasing() {
    let mut engine = Engine::new(48000.);
    for i in 0..COUNT {
        let p = Program::shipped(BRASS_START + i);
        let name = &p.setup.name;
        engine.reset();
        engine.set_performance(p.setup.performance());
        engine.settings.design = *p.design;
        engine.settings.macros = p.macros;
        engine.configure(
            &p.bank,
            *p.live,
            LIVE,
            0.,
            p.morph,
            std::array::from_fn(|j| p.routes[j]),
        );
        engine.select_structure(&p.library);
        engine.note_on(1, 60, 0.84, None);
        let capture =
            |_: usize, s: [f32; 2]| assert!(s.into_iter().all(|x| x.abs() < 0.95), "{name}");
        engine.render(&p.library, 0..144, capture);
        let attack = engine.frame().values;
        engine.render(&p.library, 144..19200, capture);
        let held = engine.frame().values;
        assert!(held[POS_A] > attack[POS_A] + 0.07, "{name} lip opening");
        assert!(
            held[POS_A + 1] > attack[POS_A + 1] + 0.08 / 48.,
            "{name} pitch onset"
        );
        engine.pressure(1, 0.7);
        engine.render(&p.library, 19200..24000, capture);
        assert!(
            engine.frame().values[POS_A] > held[POS_A] + 0.04,
            "{name} pressure"
        );
        engine.cc(0, 1, 1.);
        engine.render(&p.library, 24000..36000, capture);
        assert_eq!(engine.frame().weights[3], 1., "{name}");
        engine.note_off(1, 60, None, false);
        engine.render(&p.library, 36000..90000, capture);
        assert_eq!(engine.frame().voices, 0, "{name} did not release");
    }
}
