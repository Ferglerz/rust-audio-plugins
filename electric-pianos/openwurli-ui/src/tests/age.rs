use super::*;

fn set_age(plugin: &mut TestPiano, amount: f32) {
    Arc::get_mut(&mut plugin.params).unwrap().age = crate::params::percent_param("Age", amount);
}

fn play(plugin: &mut TestPiano, age: f32, mouse: bool, size: usize) -> Vec<f32> {
    set_age(plugin, age);
    plugin.reset();
    let mut samples = vec![0.; 8192];
    for (i, block) in samples.chunks_mut(size).enumerate() {
        let frame = i * size;
        let mut event = match frame {
            0 | 4096 if mouse => {
                plugin.params.keyboard.audition_at(Some(60), 0.8);
                None
            }
            3072 | 7168 if mouse => {
                plugin.params.keyboard.audition(None);
                None
            }
            0 | 4096 => Some(note_on(0, 60)),
            3072 | 7168 => Some(note_off(0, 60)),
            _ => None,
        };
        plugin.render_block(block, || event.take());
    }
    samples
}

#[test]
fn every_age_path_responds_and_can_return_to_fresh() {
    with_circuit_stack(|| {
        each_piano(|plugin, model, slot| {
            plugin.select(model);
            let label = studio::name(slot);
            for mouse in [false, true] {
                let clean = play(plugin, 0., mouse, 128);
                let worn = play(plugin, 1., mouse, 128);
                assert!(
                    worn.iter().all(|s| s.is_finite()),
                    "{label}, audition {mouse}"
                );
                assert!(
                    worn.iter().any(|s| s.abs() > 1e-6),
                    "{label}, audition {mouse}"
                );
                let diff = |a: &[f32], b: &[f32]| {
                    a.iter()
                        .zip(b)
                        .map(|(x, y)| (x - y).abs())
                        .fold(0., f32::max)
                };
                assert!(
                    diff(&clean, &worn) > 1e-6,
                    "unchanged {label}, audition {mouse}"
                );
                let repeat = play(plugin, 1., mouse, 256);
                assert!(
                    diff(&worn, &repeat) < 1e-6,
                    "repeat {label}, audition {mouse}, delta {}",
                    diff(&worn, &repeat)
                );
                let restored = play(plugin, 0., mouse, 128);
                assert!(
                    diff(&clean, &restored) < 1e-6,
                    "restore {label}, audition {mouse}, delta {}",
                    diff(&clean, &restored)
                );
            }
        })
    });
}

#[test]
fn wear_changes_sustain_and_can_brighten_or_darken_the_attack() {
    with_circuit_stack(|| {
        let mut brighter = false;
        let mut darker = false;
        each_piano(|plugin, model, slot| {
            plugin.select(model);
            let mut measure = |age| {
                set_age(plugin, age);
                plugin.reset();
                let mut event = Some(note_on(0, 60));
                let mut samples = vec![0.; 31000];
                for block in samples.chunks_mut(256) {
                    plugin.render_block(block, || event.take());
                }
                // Equal-length windows during the hold, well away from the
                // initial contact and damper. Any constant gain cancels.
                let energy = |start: usize| {
                    samples[start..start + 6000]
                        .iter()
                        .map(|&x| f64::from(x).powi(2))
                        .sum::<f64>()
                };
                // The first difference weights upper harmonics more heavily.
                // Measure brightness relative to energy in the same window.
                let high = samples[2400..8400]
                    .windows(2)
                    .map(|pair| f64::from(pair[1] - pair[0]).powi(2))
                    .sum::<f64>();
                let relative_db = |power: f64| 10. * (power / energy(2400)).log10();
                (relative_db(energy(25000)), relative_db(high))
            };
            let (fresh, clean_tone) = measure(0.);
            let (halfway, _) = measure(0.5);
            let (worn, worn_tone) = measure(1.);
            brighter |= worn_tone - clean_tone > 0.2;
            darker |= worn_tone - clean_tone < -1.;
            assert!(
                fresh - halfway > 0.7 && halfway - worn > 0.7 && worn.is_finite(),
                "{} held level in dB at 0/50/100% = {fresh}, {halfway}, {worn}",
                studio::name(slot)
            );
        });
        assert!(brighter && darker);
    });
}

#[test]
fn age_automation_does_not_bend_a_held_chord_or_its_release() {
    with_circuit_stack(|| {
        for model in [PianoType::Wurli, PianoType::Stage, PianoType::Grand] {
            let mut p = TestPiano::new();
            let params = Arc::get_mut(&mut p.params).unwrap();
            params.piano = EnumParam::new("Piano", model);
            params.grand_model = EnumParam::new("Grand", GrandModel::Cp70B);
            p.select(Instrument::Piano(model));
            let mut render = |change: f32| {
                p.reset();
                set_age(&mut p, 0.82);
                let mut out = vec![0.; 16384];
                let mut on = [pedal(1.), note_on(0, 55), note_on(0, 62)].into_iter();
                p.render_block(&mut out[..4096], || on.next());
                set_age(&mut p, change);
                let mut off = [note_off(0, 55), note_off(0, 62)].into_iter();
                p.render_block(&mut out[4096..8192], || off.next());
                let mut lift = Some(pedal(0.));
                p.render_block(&mut out[8192..], || lift.take());
                out
            };
            let a = render(0.82);
            let b = render(0.);
            assert!(a == b, "{model:?}");
        }
    });
}
