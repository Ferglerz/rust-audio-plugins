use super::*;
use crate::ui::tests::view;

#[test]
fn tone_panels_expose_only_their_original_axes_and_change_the_curve() {
    for circuit in [
        Grand(GrandModel::Cp70B),
        Grand(GrandModel::Cp80),
        Early,
        Stage,
        Jordan,
        Peterson,
        Passive,
        Stereo,
        Mk8,
        Vibanet,
        Elepian,
        Valente,
        Pianotron,
    ] {
        let instrument = match circuit {
            Tabs(_) | Duo | Registers => unreachable!(),
            Grand(_) => Instrument::Piano(PianoType::Grand),
            Early | Stage | Jordan | Peterson => Instrument::Piano(PianoType::Stage),
            Passive => Instrument::Vv64,
            Stereo => Instrument::StereoVibe,
            Mk8 => Instrument::Mk8,
            Vibanet => Instrument::Vibanet,
            Elepian => Instrument::Elepian,
            Valente => Instrument::Valente,
            Pianotron => Instrument::Claviset(pianet_n::claviset::Instrument::Pianotron),
        };
        let era = match circuit {
            Early => Era::EarlyI,
            Jordan => Era::Sparkletop,
            _ => Era::LateI,
        };
        let mut v = view(
            if let Instrument::Piano(m) = instrument {
                m
            } else {
                PianoType::Wurli
            },
            era,
        );
        let p = Arc::get_mut(&mut v.params).unwrap();
        p.select_model(instrument);
        p.stage.peterson = BoolParam::new("Peterson", circuit == Peterson);
        if let Grand(m) = circuit {
            p.grand_model = EnumParam::new("Grand", m);
        }
        v.slide = Slide::new(instrument);
        assert_eq!(Circuit::selected(p, p.instrument()), Some(circuit));
        let graph = Graph::new(circuit, p);
        assert_eq!(graph, graph.reference());
        assert!(
            v.eq_cache
                .borrow_mut()
                .response(graph)
                .iter()
                .all(|x| x.abs() < 0.01),
            "{circuit:?}"
        );
        for band in circuit.bands() {
            let (x, y) = Plot::new(graph, &mut v.eq_cache.borrow_mut()).handle(band);
            assert_eq!(v.hit(x, y), Some(Target::Eq(band)));
            let gesture = Gesture::new(&v, band, (x, y));
            let (value, hz) = gesture.values(x + PLOT.2, y);
            assert_eq!(value, graph.gains[band.index]);
            if circuit == Mk8 && band.index == 1 {
                assert_eq!(hz, Some(2000.));
                assert_eq!(gesture.values(x - PLOT.2, y).1, Some(100.));
            } else {
                assert_eq!(hz, None);
            }
            let mut changed = graph;
            changed.gains[band.index] = gesture.values(x, y + PLOT.3).0;
            assert_eq!(changed.gains[band.index], 0.);
            let mut cache = v.eq_cache.borrow_mut();
            let curve = cache.response(changed);
            assert!(curve.iter().all(|x| x.is_finite()), "{band:?}");
            assert!(curve.iter().any(|x| x.abs() > 0.1), "{band:?}");
        }
    }
}

#[test]
fn vibanet_snaps_and_mk8_peak_tracks_the_frequency() {
    let v = view(PianoType::Wurli, Era::LateI);
    let drag = Gesture::new(&v, Vibanet.bands().next().unwrap(), (0., 0.));
    for (y, expected) in [(40., 0.), (14., 0.25), (3., 0.5), (-13., 0.75), (-40., 1.)] {
        assert_eq!(drag.values(0., y), (expected, None));
    }
    let mut graph = Graph::new(Mk8, &v.params);
    graph.gains[1] = 0.9;
    for freq in [125., 1500.] {
        graph.anchors[1] = freq;
        let mut cache = v.eq_cache.borrow_mut();
        let curve = cache.response(graph);
        let (i, peak) = curve
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap();
        let peak_hz = graph
            .axis()
            .position_to_value(i as f64 / (response::N - 1) as f64);
        assert!((peak_hz / freq - 1.).abs() < 0.02);
        assert!((peak - 12.).abs() < 0.1);
    }
}

#[test]
fn lower_host_rates_stop_below_nyquist_and_mid_res_narrows_the_bell() {
    let v = view(PianoType::Wurli, Era::LateI);
    let mut cache = v.eq_cache.borrow_mut();
    for circuit in [Stereo, Passive, Mk8] {
        let mut graph = Graph::new(circuit, &v.params);
        graph.rate = 22050.;
        graph.gains[1] = 0.9;
        assert!(graph.axis().maximum_hz < graph.rate / 2.);
        assert!(cache.response(graph).iter().all(|db| db.is_finite()));
        if circuit == Mk8 {
            let octave = (graph.axis().value_to_position(graph.anchors[1] * 2.)
                * (response::N - 1) as f64)
                .round() as usize;
            graph.resonance = 0.;
            let broad = cache.response(graph)[octave];
            graph.resonance = 1.;
            assert!(cache.response(graph)[octave] < broad - 3.);
        }
    }
}

#[test]
fn tone_tabs_and_registers_change_the_trace_and_only_active_sections_can_move() {
    for model in [
        Instrument::Clavinet(ClavinetModel::D6),
        Instrument::Clavinet(ClavinetModel::E7),
        Instrument::Duo,
        Instrument::Claviset(pianet_n::claviset::Instrument::Claviset200),
    ] {
        let mut v = view(PianoType::Wurli, Era::LateI);
        v.slide = Slide::new(model);
        let p = Arc::get_mut(&mut v.params).unwrap();
        p.select_model(model);
        let circuit = Circuit::selected(p, model).unwrap();
        let stock = Graph::new(circuit, p);
        assert_eq!(stock, stock.reference());
        assert!(circuit.bands().all(|b| !stock.enabled(b)));
        p.eq.enabled = BoolParam::new("Override", true);
        let graph = Graph::new(circuit, p);
        for band in circuit.bands() {
            let (x, y) = Plot::new(graph, &mut v.eq_cache.borrow_mut()).handle(band);
            assert_eq!(v.hit(x, y), Some(Target::Eq(band)));
            let drag = Gesture::new(&v, band, (x, y));
            assert_eq!(drag.values(x, y - 40.).0, 0.);
            assert!(drag.values(x + PLOT.2, y).1.unwrap() > graph.hz(band.index) as f32);
            let mut changed = graph;
            if circuit == Registers {
                changed.register = 8;
            } else {
                changed.tabs &= !(1 << band.index);
                assert!(!changed.enabled(band));
            }
            let curve = *v.eq_cache.borrow_mut().response(changed);
            assert!(curve.iter().all(|x| x.is_finite()), "{band:?}");
            assert!(curve.iter().any(|x| x.abs() > 0.1), "{band:?}");
            if circuit != Registers {
                changed.ratios[band.index] = 1.2;
                assert_eq!(v.eq_cache.borrow_mut().response(changed), &curve);
            }
        }
        if circuit != Registers {
            let p = Arc::get_mut(&mut v.params).unwrap();
            p.d6.treble = BoolParam::new("Treble", false);
            p.duo.treble = BoolParam::new("Treble", false);
            let graph = Graph::new(circuit, p);
            assert_eq!(graph.tabs, 11);
            let b = circuit.bands().nth(2).unwrap();
            let (x, y) = Plot::new(graph, &mut v.eq_cache.borrow_mut()).handle(b);
            assert_eq!(v.hit(x, y), None);
        }
    }
}

#[test]
fn override_retunes_every_fixed_section_within_its_frequency_range() {
    let mut v = view(PianoType::Wurli, Era::LateI);
    Arc::get_mut(&mut v.params).unwrap().eq.enabled = BoolParam::new("Override", true);
    for circuit in [
        Grand(GrandModel::Cp70B),
        Grand(GrandModel::Cp80),
        Early,
        Stage,
        Jordan,
        Peterson,
        Passive,
        Stereo,
        Mk8,
        Vibanet,
        Elepian,
        Valente,
        Pianotron,
        Registers,
        Tabs(ClavinetModel::D6),
        Tabs(ClavinetModel::E7),
        Duo,
    ] {
        let mut graph = Graph::new(circuit, &v.params);
        graph.gains = [0.25; 3];
        let base = *v.eq_cache.borrow_mut().response(graph);
        let mut last = 0.;
        for b in circuit.bands() {
            let gesture = Gesture::new(&v, b, (0., 0.));
            let min = gesture.values(-PLOT.2, 0.).1.unwrap() as f64;
            let max = gesture.values(PLOT.2, 0.).1.unwrap() as f64;
            assert!(
                min > last && min < graph.hz(b.index) && graph.hz(b.index) < max,
                "{b:?}"
            );
            last = max;
            if b.tuning(&v.params).is_none() {
                continue;
            }
            for hz in [min, max] {
                let mut shifted = graph;
                shifted.ratios[b.index] = hz / graph.anchors[b.index];
                let curve = *v.eq_cache.borrow_mut().response(shifted);
                assert!(
                    curve.iter().all(|x| x.is_finite() && x.abs() < 120.),
                    "{b:?}"
                );
                assert!(
                    curve.iter().zip(base).any(|(x, y)| (x - y).abs() > 0.005),
                    "{b:?} at {hz}"
                );
            }
        }
    }
}

#[test]
fn registers_remember_separate_tunings_and_cancel_old_gestures() {
    use crate::claviset::ToneTab;
    let model = Instrument::Claviset(pianet_n::claviset::Instrument::Claviset200);
    let mut v = view(PianoType::Wurli, Era::LateI);
    let p = Arc::get_mut(&mut v.params).unwrap();
    p.select_model(model);
    p.eq.enabled = BoolParam::new("EQ Override", true);
    let f = &mut p.eq.claviset.bands[3].hz;
    *f = FloatParam::new("Piano", 1700., f.range());
    assert_eq!(Graph::new(Registers, p).hz(0), 1700.);
    let gesture = Gesture::new(&v, Registers.bands().next().unwrap(), (0., 0.));
    let p = Arc::get_mut(&mut v.params).unwrap();
    for (i, tab) in ToneTab::ALL.into_iter().enumerate() {
        p.claviset.register = EnumParam::new("Register", tab);
        let graph = Graph::new(Registers, p);
        assert_eq!(gesture.valid(p), i == 3);
        assert_eq!(graph.ratios[0] == 1., i != 3);
        assert!(v
            .eq_cache
            .borrow_mut()
            .response(graph)
            .iter()
            .any(|x| x.abs() > 0.01));
    }
}
