use super::*;
use nih_plug::wrapper::state::ParamValue;
use std::collections::{BTreeMap, HashSet};

#[test]
fn every_menu_model_and_revision_has_a_distinct_bypassed_setup() {
    let mut p = OpenWurliUiParams::default();
    let mut slots = HashSet::new();
    let mut check = |p: &OpenWurliUiParams, model| {
        let slot = p.studio_slot(model);
        assert!(slots.insert(slot), "duplicate setup for {model:?}");
        assert_eq!(p.studio.active(slot), slot);
        assert!(!p.studio.setup(slot).enabled.value());
    };
    check(&p, Instrument::Piano(PianoType::Wurli));
    for model in Instrument::extra_models() {
        check(&p, model);
    }
    for era in Era::ALL {
        p.stage.era = EnumParam::new("Era", era);
        check(&p, Instrument::Piano(PianoType::Stage));
    }
    for grand in [GrandModel::Cp70B, GrandModel::Cp80] {
        p.grand_model = EnumParam::new("Grand", grand);
        check(&p, Instrument::Piano(PianoType::Grand));
    }
    assert_eq!(slots.len(), 32);
    let ids: HashSet<_> = p.param_map().into_iter().map(|(id, _, _)| id).collect();
    for n in 1..=32 {
        for field in ["on", "rig", "input", "output"] {
            let id = format!("studio_{field}_{n}");
            assert!(ids.contains(&id), "{id}");
        }
    }
}

// Capture exactly what the editor would write to the host. Apply that project
// state to a second instance while locked, then continue the comparison.
fn gesture(p: &OpenWurliUiParams, slot: usize, state: &mut PluginState) {
    let mut writes = vec![];
    p.studio.toggle_lock(slot, |ptr, v| writes.push((ptr, v)));
    assert_eq!(writes.len(), 5);
    let dest = if p.studio.locked.value() {
        slot
    } else {
        COMPARISON
    };
    let setup = p.studio.setup(dest);
    let map = p.param_map();
    for (ptr, value) in writes {
        let id = &map.iter().find(|(_, q, _)| *q == ptr).unwrap().0;
        let v = if ptr == setup.rig.as_ptr() {
            let i = setup.rig.preview_plain(value).to_index();
            ParamValue::String(Rig::ids().unwrap()[i].into())
        } else if ptr == setup.enabled.as_ptr() || ptr == p.studio.locked.as_ptr() {
            ParamValue::Bool(value > 0.5)
        } else {
            assert!(ptr == setup.input.as_ptr() || ptr == setup.output.as_ptr());
            ParamValue::F32(setup.input.preview_plain(value))
        };
        state.params.insert(id.clone(), v);
    }
    state.apply_to(p, None);
}

#[test]
fn comparison_reopens_locked_then_commits_only_to_selected_piano() {
    let p = OpenWurliUiParams::default();
    let stage = p.studio_slot(Instrument::Piano(PianoType::Stage));
    let duo = p.studio_slot(Instrument::Duo);
    let wurli = p.studio_slot(Instrument::Piano(PianoType::Wurli));
    let mut state = PluginState {
        version: crate::OpenWurliUi::VERSION.into(),
        params: BTreeMap::from([
            ("age".into(), ParamValue::F32(0.72)),
            (format!("studio_on_{}", stage + 1), ParamValue::Bool(true)),
            (format!("studio_input_{}", stage + 1), ParamValue::F32(3.)),
            (format!("studio_output_{}", stage + 1), ParamValue::F32(-2.)),
            (
                format!("studio_rig_{}", stage + 1),
                ParamValue::String("drive".into()),
            ),
            (format!("studio_input_{}", duo + 1), ParamValue::F32(-6.)),
            (format!("studio_on_{}", duo + 1), ParamValue::Bool(false)),
            (format!("studio_output_{}", duo + 1), ParamValue::F32(0.)),
            (
                format!("studio_rig_{}", duo + 1),
                ParamValue::String("desk".into()),
            ),
        ]),
        fields: Default::default(),
    };
    state.apply_to(&p, None);
    gesture(&p, stage, &mut state);
    let active = p.studio.setup(p.studio.active(duo));
    assert!(active.enabled.value());
    assert_eq!(active.rig.value(), Rig::Driven);
    assert_eq!(active.input.value(), 3.);
    assert_eq!(active.output.value(), -2.);
    state
        .params
        .insert("studio_comparison_input".into(), ParamValue::F32(4.));
    let reopened = OpenWurliUiParams::default();
    crate::OpenWurliUi::filter_state(&mut state);
    state.apply_to(&reopened, None);
    let b = &reopened.studio;
    assert!(b.locked.value());
    assert_eq!(reopened.age.value(), 0.72);
    assert_eq!(b.setup(b.active(wurli)).input.value(), 4.);
    assert!(!b.setup(wurli).enabled.value());
    gesture(&reopened, wurli, &mut state);
    assert!(!b.locked.value());
    assert_eq!(reopened.age.value(), 0.72);
    assert_eq!(b.setup(b.active(stage)).input.value(), 3.);
    assert_eq!(b.setup(b.active(duo)).input.value(), -6.);
    assert!(!b.setup(duo).enabled.value());
    let selected = b.setup(b.active(wurli));
    assert_eq!(selected.input.value(), 4.);
    assert_eq!(selected.output.value(), -2.);
    assert!(selected.enabled.value());
    assert_eq!(selected.rig.value(), Rig::Driven);
}

#[test]
fn invalid_or_absent_setup_cannot_inherit_a_previous_instances_drive_or_lock() {
    let p = OpenWurliUiParams::default();
    let mut state = PluginState {
        version: crate::OpenWurliUi::VERSION.into(),
        params: Default::default(),
        fields: Default::default(),
    };
    validate_state(&mut state);
    state
        .params
        .insert("studio_on_1".into(), ParamValue::Bool(true));
    state
        .params
        .insert("studio_input_1".into(), ParamValue::F32(10.));
    state
        .params
        .insert("studio_lock".into(), ParamValue::Bool(true));
    state.apply_to(&p, None);
    assert!(p.studio.locked.value() && p.studio.setup(0).enabled.value());
    state
        .params
        .insert("studio_input_1".into(), ParamValue::F32(f32::NAN));
    state
        .params
        .retain(|k, _| !k.starts_with("studio_comparison_"));
    validate_state(&mut state);
    state.apply_to(&p, None);
    assert!(!p.studio.locked.value());
    assert!(!p.studio.setup(0).enabled.value());
    assert_eq!(p.studio.setup(0).input.value(), 0.);
}

#[test]
fn dry_is_exact_rigs_are_distinct_and_channels_and_sources_are_isolated() {
    for rate in [22050., 44100., 48000., 96000., 192000.] {
        let mut processor = Processor::new(rate);
        let mut setup = Setup::new("Test");
        let mut signatures = vec![];
        for rig in Rig::ALL {
            setup.rig = EnumParam::new("Rig", rig);
            setup.enabled = BoolParam::new("On", false);
            processor.prepare(0, &setup);
            assert_eq!(processor.tail_samples(), 0);
            for input in [[0., -0.], [0.319, -0.71], [1.5, 0.00001]] {
                assert_eq!(
                    processor.process(input).map(f32::to_bits),
                    input.map(f32::to_bits)
                );
            }
            setup.enabled = BoolParam::new("On", true);
            assert!(processor.prepare(0, &setup));
            let impulse = processor.process([1., 0.]);
            assert_eq!(impulse[1], 0.);
            assert!(impulse[0] > 0. && !signatures.contains(&impulse[0]));
            signatures.push(impulse[0]);
            assert!(!processor.prepare(0, &setup));
            assert_ne!(processor.process([0.; 2])[0], 0.);
            assert!(processor.prepare(1, &setup));
            assert_eq!(processor.process([0.; 2]), [0.; 2]);
            for i in 0..4096 {
                let sample = (0.19 * i as f32).sin();
                let [a, b] = processor.process([sample; 2]);
                assert_eq!(a, b);
                assert!(a.is_finite());
            }
        }
    }
}
