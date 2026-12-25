use super::*;
use nih_plug::prelude::Params;
use nih_plug_vizia::{vizia::backend::BackendContext, widgets::RawParamEvent};
use std::cell::RefCell;

fn tap(ui: &mut Surface, ev: &mut EventContext, r: Rect) {
    let (x, y) = (r.0 + r.2 / 2., r.1 + r.3 / 2.);
    ui.input(ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    ui.input(ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
}
fn choose(ui: &mut Surface, ev: &mut EventContext, n: usize) {
    let r = ui.menu.as_ref().expect("open chooser").item(n);
    tap(ui, ev, r);
    assert!(ui.menu.is_none());
}

fn view() -> Surface {
    let monitor = Arc::<Monitor>::default();
    let keyboard = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), || {}));
    Surface::new(Arc::default(), monitor, keyboard)
}

#[test]
fn all_destinations_and_slots_have_distinct_pointer_targets() {
    let mut seen = [false; N];
    for page in [
        Page::Oscillators,
        Page::Motion(5),
        Page::Motion(6),
        Page::Sources(0),
        Page::Sources(1),
        Page::Sources(2),
    ] {
        knobs(page, |k, r, _| {
            assert_eq!(
                hit(page, None, r.0 + r.2 / 2., r.1 + r.3 / 2.),
                Some(Hit::Value(Value::Knob(k)))
            );
            seen[k] = true;
        });
    }
    assert_eq!(
        hit(Page::Filters, None, OUTPUT.0 + 10., OUTPUT.1 + 8.),
        Some(Hit::Value(Value::Knob(OUT)))
    );
    seen[OUT] = true;
    for i in [17, 18, 19, 20, 40, 41] {
        let (x, y, _, _) = motion_bar(i);
        assert_eq!(
            hit(
                Page::Motion(if i <= 20 { (i - RATE_1) / 2 } else { 0 }),
                None,
                x + 8.,
                y + 10.
            ),
            Some(Hit::Value(Value::Knob(i)))
        );
        seen[i] = true;
    }
    filter_bars(|key, (x, y, w, h), _| {
        assert_eq!(
            hit(Page::Filters, None, x + w * 0.5, y + h * 0.5),
            Some(Hit::Value(Value::Knob(key)))
        );
        seen[key] = true;
    });
    for j in 0..FILTERS {
        let (x, y, _, _) = filter_plot(j);
        assert_eq!(
            events::destination(hit(Page::Filters, None, x + 35., y + 35.)),
            Some(FILTER_KEYS[j])
        );
    }
    for u in 0..RACK_VISIBLE {
        for i in 0..STRIDE {
            let (x, y, w, h) = insert_control(u, i);
            assert_eq!(
                insert_hit(Default::default(), 0, x + w / 2., y + h / 2.),
                Some(Hit::Value(Value::Knob(effect(u) + i)))
            );
            seen[effect(u) + i] = true;
        }
    }
    for u in RACK_VISIBLE..UNITS {
        for i in 0..STRIDE {
            let vis = u - (UNITS - RACK_VISIBLE);
            let (x, y, w, h) = insert_control(vis, i);
            assert_eq!(
                insert_hit(Default::default(), UNITS - RACK_VISIBLE, x + w / 2., y + h / 2.),
                Some(Hit::Value(Value::Knob(effect(u) + i)))
            );
            seen[effect(u) + i] = true;
        }
    }
    assert_eq!(
        hit(Page::Settings, None, GLIDE_BAR.0 + 6., GLIDE_BAR.1 + 6.),
        Some(Hit::Value(Value::Knob(GLIDE)))
    );
    seen[GLIDE] = true;
    for (osc, pos) in POSITIONS.into_iter().enumerate() {
        let page = Page::Sources(osc);
        for (r, want) in [
            (SOURCE_ENGINE, Hit::Engine(osc)),
            (FRAME_POSITION, Hit::Wave(pos)),
        ] {
            assert_eq!(hit(page, None, r.0 + r.2 / 2., r.1 + r.3 / 2.), Some(want));
        }
        for (r, want) in [
            (osc_engine(osc), Hit::Engine(osc)),
            (osc_position(osc), Hit::Wave(pos)),
            (osc_wave(osc), Hit::Wave(pos)),
            (osc_edit(osc), Hit::Page(page)),
        ] {
            assert_eq!(
                hit(Page::Oscillators, None, r.0 + r.2 / 2., r.1 + r.3 / 2.),
                Some(want)
            );
        }
        seen[pos] = true;
    }
    for page in [
        Page::Filters,
        Page::Paths,
        Page::Motion(9),
        Page::Motion(10),
        Page::Body,
        Page::Unison(0),
        Page::Unison(1),
        Page::Unison(2),
    ] {
        knobs(page, |k, r, _| {
            assert_eq!(
                hit(page, None, r.0 + r.2 / 2., r.1 + r.3 / 2.),
                Some(Hit::Value(Value::Knob(k)))
            );
            seen[k] = true;
        });
    }
    for kind in [
        Kind::Sample,
        Kind::Granular,
        Kind::Additive,
        Kind::Resynthesis,
    ] {
        for j in 0..3 {
            let page = Page::Sources(j);
            knobs_for(page, [kind; 3], |key, (x, y, w, h), _| {
                assert_eq!(
                    hit_for(page, [kind; 3], None, x + w / 2., y + h / 2.),
                    Some(Hit::Value(Value::Knob(key)))
                );
                seen[key] = true;
            });
        }
    }
    for i in 0..9 {
        let x = TRANSFER.0 + (TRANSFER.2 * i as f32 / 8.).clamp(1., TRANSFER.2 - 1.);
        assert_eq!(
            hit(Page::Oscillators, None, x, TRANSFER.1 + 20.),
            Some(Hit::Value(Value::Knob(SHAPE + i)))
        );
        seen[SHAPE + i] = true;
    }
    let mut orbit = view();
    orbit.selected = Some(0);
    for key in [196, 197, 202].into_iter().chain(ORBIT_OPTIONS) {
        orbit.orbit_menu = ORBIT_OPTIONS.contains(&key);
        let (x, y, w, h) = orbit_control(key);
        assert_eq!(
            orbit.raw_hit_at(x + w * 0.5, y + h * 0.5),
            Some(Hit::Value(Value::Knob(key)))
        );
        assert!(!seen[key]);
        seen[key] = true;
    }
    path_controls(|key, r| {
        let (x, y, w, h) = r;
        assert_eq!(
            hit(Page::Paths, None, x + w / 2., y + h / 2.),
            Some(Hit::Value(Value::Knob(key)))
        );
        assert!(!seen[key]);
        seen[key] = true;
    });
    // The Voices dial has separate targets for the two legacy modulation channels.
    let mut matrix_ui = view();
    for j in 0..3 {
        matrix_ui.page = Page::Unison(j);
        matrix_ui.selected = Some(0);
        let (_, r) = matrix_ui.locate(stack(j)).unwrap();
        for i in [stack(j), cross(j) + 3] {
            let (x, y, w, h) = voice_depth_rect(r, i != stack(j));
            assert_eq!(
                matrix_ui.raw_hit_at(x + w / 2., y + h / 2.),
                Some(Hit::Value(Value::Knob(i)))
            );
            seen[i] = true;
        }
    }
    matrix_ui.selected = None;
    matrix_ui.page = Page::Paths;
    for n in 1..=3 {
        matrix_ui.network = n - 1;
        for key in (NETWORK + (n - 1) * 9..NETWORK + n * 9).chain([MATRIX_MIX]) {
            let (x, y, w, h) = network_cell(key);
            assert_eq!(
                matrix_ui.hit_at(x + w * 0.5, y + h * 0.5),
                Some(Hit::Value(Value::Knob(key)))
            );
            seen[key] = true;
        }
    }
    for j in 0..FILTERS {
        for (n, k) in core_corners(j).into_iter().enumerate() {
            let r = core_rect(j, n);
            assert_eq!(
                hit(Page::Filters, None, r.0 + 10., r.1 + 10.),
                Some(Hit::Value(Value::Knob(k)))
            );
            seen[k] = true;
        }
        for k in core_axes(j) {
            seen[k] = true;
        }
    }
    for k in STAGES {
        let page = matrix_ui.locate(k).unwrap().0;
        let expected = if FILTER_DRIVES.contains(&k) {
            Page::Filters
        } else if k == AMP {
            Page::Paths
        } else {
            Page::Oscillators
        };
        assert_eq!(page, expected);
        assert!(pads::Pad::find(page, k + 1).is_some());
        seen[curve_y(k)] = true;
    }
    assert_eq!(GROUPS[0].0, 0);
    assert!(GROUPS.windows(2).all(|g| g[0].0 < g[1].0));
    seen[BLEND_X] = true;
    seen[BLEND_Y] = true;
    matrix_ui.page = Page::Motion(MAIN_MOD);
    for (k, r) in [
        (IN_MAIN_GAIN, audio_bus_gain(0)),
        (IN_MAIN_WIDTH, audio_bus_width(0)),
        (IN_AUX_GAIN, audio_bus_gain(1)),
        (IN_AUX_WIDTH, audio_bus_width(1)),
        (IN_THRU_LEVEL, AUDIO_THRU_BAR),
        (IN_GATE_THRESH, AUDIO_GATE_BAR),
        (BODY_EXT_EXCITE, AUDIO_BODY_EXCITE_BAR),
    ] {
        assert_eq!(
            matrix_ui.hit_at(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5),
            Some(Hit::Value(Value::Knob(k)))
        );
        seen[k] = true;
    }
    matrix_ui.page = Page::Paths;
    for (k, r) in [
        (AUDIO_EXT_MAIN, PATH_EXT_MAIN),
        (AUDIO_EXT_AUX, PATH_EXT_AUX),
    ] {
        assert_eq!(
            matrix_ui.hit_at(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5),
            Some(Hit::Value(Value::Knob(k)))
        );
        seen[k] = true;
    }
    assert_eq!(seen, std::array::from_fn(|i| !retired(i)));
    matrix_ui.page = Page::Matrix;
    for i in 0..MATRIX_KEYS.len() {
        let first = (i / MATRIX_ROWS * MATRIX_ROWS).min(MATRIX_KEYS.len() - MATRIX_ROWS);
        matrix_ui.matrix.scroll(SLOTS.len() + first);
        for s in 0..SOURCES.len() {
            let (x, y, w, h) = matrix(i - first, s);
            assert_eq!(
                matrix_ui.raw_hit_at(x + w / 2., y + h / 2.),
                Some(Hit::Value(Value::Depth(s, MATRIX_KEYS[i])))
            );
        }
    }
    for i in 0..SLOTS.len() {
        for (r, h) in [
            (row(i), Hit::Cue(FIRST + i)),
            (arm(i), Hit::Arm(i)),
            (morph(i), Hit::Value(Value::Morph(i))),
        ] {
            assert_eq!(
                hit(Page::Oscillators, Some(i), r.0 + 8., r.1 + 22.),
                Some(h)
            );
        }
    }
}

#[test]
fn five_sections_remember_editors_and_active_tabs_go_home_without_sound_edits() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    assert_eq!(SIZE, (1348., 764.));
    assert_eq!(TABS.len(), 5);
    assert_eq!(ui.page, Page::Oscillators);
    assert_eq!(ui.page.position(), (Some(0), 0));
    assert_eq!(TABS[1].0, Page::Motion(0));
    assert_eq!(TABS[2].0, Page::Effects);
    for (i, &(home, _)) in TABS.iter().enumerate() {
        tap(&mut ui, &mut ev, tab(i));
        assert_eq!(ui.page, home);
        for (j, &(page, _)) in home.editors().iter().enumerate() {
            tap(&mut ui, &mut ev, editor_tab(home, j));
            assert_eq!(ui.page, page);
            assert_eq!(ui.page.position(), (Some(i), j));
            tap(&mut ui, &mut ev, tab((i + 1) % TABS.len()));
            tap(&mut ui, &mut ev, tab(i));
            assert_eq!(ui.page, page);
        }
        tap(&mut ui, &mut ev, tab(i));
        assert_eq!(ui.page, home);
    }
    ui.open_page(Page::Matrix);
    ui.matrix.scroll(37);
    tap(&mut ui, &mut ev, tab(1));
    tap(&mut ui, &mut ev, tab(Page::Matrix.section_index().unwrap()));
    assert_eq!(ui.page, Page::Matrix);
    assert_eq!(ui.matrix.first(), 37);
    assert_eq!(ui.sound(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn source_chevrons_open_the_matching_editor_and_leave_routing_alone() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    for s in (0..SOURCES.len()).rev() {
        let expected = match s {
            0..=2 | 5 | 6 | 9..=12 | 15..=20 | 23..=26 => Page::Motion(s),
            _ => {
                assert!(source_link(s).is_none());
                continue;
            }
        };
        tap(&mut ui, &mut ev, source_link(s).unwrap());
        assert_eq!(ui.page, expected, "{}", SOURCES[s]);
        assert!(ui.page.editors().is_empty());
        assert!(ui.selected.is_none());
        if (11..=12).contains(&s) {
            assert_eq!(ui.generator(), s - 11);
        }
    }
    ui.open_page(Page::Oscillators);
    for osc in 0..3 {
        tap(&mut ui, &mut ev, osc_edit(osc));
        assert_eq!(ui.page, Page::Sources(osc));
        tap(&mut ui, &mut ev, osc_tab((osc + 1) % 3));
        assert_eq!(ui.page, Page::Sources((osc + 1) % 3));
        tap(&mut ui, &mut ev, editor_tab(Page::Oscillators, 0));
        assert_eq!(ui.page, Page::Oscillators);
    }
    assert_eq!(ui.sound(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn active_routes_reveal_destinations_and_inspector_returns_from_scene_inputs() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    ui.open_page(Page::Active);
    let keys = ui.active_keys(&before);
    let n = keys
        .iter()
        .position(|&k| k == Value::Depth(0, POS_A))
        .unwrap();
    tap(&mut ui, &mut ev, (155., 145. + 45. * n as f32, 140., 34.));
    assert_eq!(ui.page, Page::Oscillators);
    assert_eq!(ui.highlight.unwrap().0, osc_position(0));
    assert_eq!(N, 479);
    for (i, name) in NAMES.iter().enumerate() {
        if retired(i) {
            assert!(ui.locate(i).is_none());
            continue;
        }
        ui.open_page(Page::Active);
        ui.reveal(Value::Depth(0, i));
        let (r, _) = ui.highlight.unwrap_or_else(|| panic!("Missing {i} {name}"));
        assert_eq!(ui.inspector.target, Value::Knob(i));
        let h = ui.raw_hit_at(r.0 + r.2 / 2., r.1 + r.3 / 2.);
        let actual = events::destination(h);
        if let Some(&stage) = STAGES.iter().find(|&&stage| curve_y(stage) == i) {
            assert_eq!(actual, Some(stage + 1));
        } else if let Some(j) = (0..3).find(|&j| cross(j) + 3 == i) {
            assert_eq!(actual, Some(stack(j)));
        } else if i == BLEND_Y {
            assert_eq!(actual, Some(BLEND_X));
        } else if let Some(j) = core_axis_filter(i) {
            assert_eq!(actual, Some(core_axes(j)[0]));
        } else {
            assert_eq!(actual, Some(i), "{i} {name}: {:?} {r:?} {h:?}", ui.page);
        }
    }
    for slot in 0..SLOTS.len() {
        ui.reveal(Value::SceneDepth(0, slot));
        assert_eq!(ui.highlight.unwrap().0, morph(slot));
        assert_eq!(ui.inspector.target, Value::Morph(slot));
    }
    assert!(ui.inspector.open);
    ui.inspector.set(Value::Knob(CUTOFF));
    ui.inspector.first = 1;
    ui.inspector.pinned = false;
    let chip = (0..SLOTS.len())
        .map(|i| (MOD_STRIP.0 + 9. + 27. * i as f32, 175., 23., 24.))
        .find(|r| matches!(ui.hit_at(r.0 + 2., r.1 + 2.), Some(Hit::InspectScene(_))))
        .unwrap();
    tap(&mut ui, &mut ev, chip);
    assert!(matches!(ui.inspector.target, Value::Morph(_)));
    tap(&mut ui, &mut ev, inspector::BACK);
    assert_eq!(ui.inspector.target, Value::Knob(CUTOFF));
    assert_eq!(ui.inspector.first, 1);
    assert!(!ui.inspector.pinned);
    assert_eq!(ui.sound(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn matrix_jumps_between_morphs_and_sound_without_losing_a_route_or_editing_it() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    ui.open_page(Page::Matrix);
    assert_eq!(Page::Active.editors().len(), 2);
    assert_eq!(MATRIX_TOTAL, 463 + 4);
    // Use a position between group boundaries and a cell away from row one.
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -17.), 400., 205.);
    // Cross modulation is available on the active Table engine.
    tap(&mut ui, &mut ev, matrix(1, 4));
    let key = Value::Depth(4, DESTINATIONS[18]);
    assert_eq!(ui.matrix.selected(), key);
    tap(&mut ui, &mut ev, MORPH_JUMP);
    assert_eq!(ui.matrix.first(), 0);
    assert_eq!(ui.matrix.cell(SLOTS.len(), 4), Value::Depth(4, POS_A));
    tap(&mut ui, &mut ev, matrix(2, 5));
    assert_eq!(ui.matrix.selected(), Value::SceneDepth(5, 2));
    let (x, y, ..) = MAPPING;
    assert_eq!(
        ui.hit_at(x + 3., y + 3.),
        Some(Hit::Response(Value::SceneDepth(5, 2)))
    );
    let (x, y, ..) = OPTIONS[0].1;
    assert_eq!(
        ui.hit_at(x + 3., y + 3.),
        Some(Hit::RouteOption(OptionKey::Scope))
    );
    // The two blocks share column positions and a single scroll range.
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -1.), 400., 205.);
    assert_eq!(ui.matrix.cell(1, 5), Value::SceneDepth(5, 2));
    assert_eq!(ui.matrix.cell(SLOTS.len() - 1, 4), Value::Depth(4, POS_A));
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), 400., 205.);
    tap(&mut ui, &mut ev, matrix_link(2));
    assert_eq!(ui.inspector.target, Value::Morph(2));
    tap(&mut ui, &mut ev, MORPH_JUMP);
    assert_eq!(ui.matrix.first(), SLOTS.len() + 17);
    assert_eq!(ui.matrix.selected(), key);
    assert_eq!(ui.hit_at(x + 3., y + 3.), None);
    assert_eq!(ui.sound(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn response_editor_is_connection_specific_lazy_and_undoes_whole_strokes() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let key = Value::Depth(0, POS_A);
    ui.open_page(Page::Active);
    tap(&mut ui, &mut ev, (564., 145., 96., 34.));
    choose(&mut ui, &mut ev, MAPS.len());
    assert_eq!(ui.response.as_ref().unwrap().key, key);
    tap(&mut ui, &mut ev, tab(1));
    ui.open_page(Page::Matrix);
    tap(&mut ui, &mut ev, MAPPING);
    choose(&mut ui, &mut ev, MAPS.len());
    assert_eq!(ui.response.as_ref().unwrap().key, key);
    assert!(ui.history.undo.is_empty());
    assert_eq!(ui.controls.design.read().map(0, POS_A), 0);
    let (x, y, w, h) = ui.response.as_ref().unwrap().plot;
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        x + 1.,
        y + 1.,
    );
    ui.input(&mut ev, &WindowEvent::MouseMove(x + w, y + h), x + w, y + h);
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        x + w,
        y + h,
    );
    assert_eq!(ui.history.undo.len(), 1);
    let design = ui.controls.design.read();
    assert_eq!(design.map(0, POS_A), 5);
    assert_eq!(design.scene[0][0], 0);
    let curve = design.responses.0[0];
    assert!(curve.windows(2).all(|p| p[0] > p[1]));
    assert_eq!(curve[16], 0);
    drop(design);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert!(ui.response.is_none());
    ui.inspector.show(true);
    ui.inspector.set(Value::Knob(POS_A));
    tap(&mut ui, &mut ev, inspector::row(0, key, false)[2].0);
    choose(&mut ui, &mut ev, MAPS.len());
    assert_eq!(ui.response.as_ref().unwrap().key, key);
    tap(&mut ui, &mut ev, tab(2));
    assert!(ui.response.is_none());
    assert_eq!(ui.page, Page::Matrix);
    assert_eq!(ui.history.undo.len(), 1);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.controls.design.read().map(0, POS_A), 0);
    tap(&mut ui, &mut ev, MORPH_JUMP);
    tap(&mut ui, &mut ev, matrix(2, 3));
    tap(&mut ui, &mut ev, MAPPING);
    choose(&mut ui, &mut ev, MAPS.len());
    assert_eq!(ui.response.as_ref().unwrap().key, Value::SceneDepth(3, 2));
    tap(&mut ui, &mut ev, (x + 2., y + 2., 1., 1.));
    assert_eq!(ui.controls.design.read().scene[3][2], 5);
    assert_eq!(ui.controls.design.read().map(0, POS_A), 0);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    for i in 1..32 {
        ui.controls.design.write().custom(0, i, false).unwrap();
    }
    tap(&mut ui, &mut ev, MORPH_JUMP);
    tap(&mut ui, &mut ev, MAPPING);
    choose(&mut ui, &mut ev, MAPS.len());
    tap(&mut ui, &mut ev, (x + 2., y + 2., 1., 1.));
    assert!(ui.response.as_ref().unwrap().full);
    assert_eq!(ui.controls.design.read().map(0, POS_A), 0);
    assert_eq!(ui.history.undo.len(), 1);
}

#[test]
fn tab_keeps_keyboard_focus_and_ignores_repeat() {
    let mut cx = Context::default();
    let mut editor = view().build(&mut cx, Surface::listen_for_tab);
    let target = editor.entity();
    for expected in [Some(0), None, Some(0)] {
        let mut backend = BackendContext::new_with_event_manager(editor.context());
        for _ in 0..2 {
            backend.emit_origin(WindowEvent::KeyDown(Code::Tab, Some(Key::Tab)));
        }
        backend.emit_origin(WindowEvent::KeyUp(Code::Tab, Some(Key::Tab)));
        backend.process_events();
        assert_eq!(backend.focused(), target);
        let ui = editor.data::<Surface>().unwrap();
        assert_eq!(ui.selected, expected);
        assert!(!ui.tab_down);
        assert!(ui.history.undo.is_empty());
    }
}

#[test]
fn depth_mode_displays_the_editable_route_during_scene_modulation() {
    let mut ui = view();
    let mut frame = Frame {
        moving: true,
        ..Default::default()
    };
    frame.depth[0][POS_B] = 0.25;
    assert_eq!(ui.display_patch(&frame).depth[0][POS_B], 0.25);
    ui.toggle_depth(Some(Hit::Source(0)));
    assert_eq!(ui.display_patch(&frame).depth[0][POS_B], -0.11);
    ui.toggle_depth(None);
    assert_eq!(ui.display_patch(&frame).depth[0][POS_B], 0.25);
    ui.page = Page::Matrix;
    assert_eq!(ui.display_patch(&frame).depth[0][POS_B], -0.11);
}

fn cutoff_knob(ui: &mut Surface) -> (f32, f32) {
    let (page, (x, y, w, h)) = ui.locate(CUTOFF).unwrap();
    assert_eq!(page, Page::Filters);
    ui.page = page;
    (x + w * 0.5, y + h * 0.5)
}

#[test]
fn tab_routes_to_sound_and_scene_then_restores_manual_edits() {
    let mut ui = view();
    let (cut_x, cut_y) = cutoff_knob(&mut ui);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            if let RawParamEvent::SetParameterNormalized(ptr, n) = e {
                observed.borrow_mut().push((*ptr, *n));
            }
        })
    });
    let (mx, my, _, _) = morph(1);
    let (mx, my) = (mx + 20., my + 28.);
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        let mut input = |e, x, y| ui.input(&mut ev, &e, x, y);
        let down = || WindowEvent::KeyDown(Code::Tab, None);
        let up = || WindowEvent::KeyUp(Code::Tab, None);
        let (x, y, _, _) = source(5);
        input(down(), x + 12., y + 10.);
        input(up(), x + 12., y + 10.);
        for (x, y, dy) in [(cut_x, cut_y, 20.), (mx, my, -20.)] {
            input(WindowEvent::MouseDown(MouseButton::Left), x, y);
            input(down(), x, y);
            input(up(), x, y);
            input(WindowEvent::MouseMove(x, y + dy), x, y + dy);
            input(WindowEvent::MouseUp(MouseButton::Left), x, y + dy);
        }
        input(down(), mx, my);
        input(up(), mx, my);
        input(WindowEvent::MouseDown(MouseButton::Left), mx, my);
        input(WindowEvent::MouseMove(mx, my - 10.), mx, my - 10.);
        input(WindowEvent::MouseUp(MouseButton::Left), mx, my - 10.);
        input(down(), mx, my);
        input(up(), mx, my);
    }
    assert_eq!(ui.selected, Some(5));
    assert_eq!(ui.history.undo.len(), 3);
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let writes = changes.borrow();
    assert_eq!(writes.len(), 3);
    assert_eq!(
        writes[0].0,
        ui.controls.live[CHANNEL[CUTOFF]].routes[5].amount.as_ptr()
    );
    assert!(writes[0].1 < 0.5);
    assert_eq!(
        writes[1].0,
        ui.controls.connections[connection(5, 1)].depth.as_ptr()
    );
    assert!(writes[1].1 > 0.5);
    assert_eq!(writes[2].0, ui.controls.morph[1].amount.as_ptr());
}

#[test]
fn tab_respects_text_entry_and_all_source_tiles() {
    let mut ui = view();
    let (cut_x, cut_y) = cutoff_knob(&mut ui);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let mut tab = |ui: &mut Surface, x, y| {
        ui.input(&mut ev, &WindowEvent::KeyDown(Code::Tab, None), x, y);
        ui.input(&mut ev, &WindowEvent::KeyUp(Code::Tab, None), x, y);
    };
    for s in 0..SOURCES.len() {
        let (x, y, _, _) = source(s);
        tab(&mut ui, x + 9., y + 10.);
        assert_eq!(ui.selected, Some(s));
        tab(&mut ui, cut_x, cut_y);
        assert_eq!(ui.selected, None);
        tab(&mut ui, cut_x, cut_y);
        assert_eq!(ui.selected, Some(s));
        tab(&mut ui, cut_x, cut_y);
    }
    ui.rename = Some(SceneRename::new(0, "Aurora".into()));
    tab(&mut ui, 45., 550.);
    assert!(ui.selected.is_none() && ui.rename.is_some());
    ui.rename = None;
    ui.browser.naming = Some("Test".into());
    tab(&mut ui, 45., 550.);
    assert!(ui.selected.is_none() && ui.browser.naming.is_some());
    assert!(ui.history.undo.is_empty());
}

#[test]
fn source_drop_and_focus_loss_close_automation_gestures() {
    let mut ui = view();
    let (cut_x, cut_y) = cutoff_knob(&mut ui);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            let phase = match e {
                RawParamEvent::BeginSetParameter(p) => (*p, 0, 0.),
                RawParamEvent::SetParameterNormalized(p, n) => (*p, 1, *n),
                RawParamEvent::EndSetParameter(p) => (*p, 2, 0.),
                _ => return,
            };
            observed.borrow_mut().push(phase);
        })
    });
    {
        let mut event = EventContext::new_with_current(&mut cx, target);
        let down = WindowEvent::MouseDown(MouseButton::Left);
        let (x, y, _, _) = source(1);
        ui.input(&mut event, &down, x + 10., y + 12.);
        ui.input(
            &mut event,
            &WindowEvent::MouseUp(MouseButton::Left),
            cut_x,
            cut_y,
        );
        assert_eq!(ui.selected, Some(1));
        ui.input(&mut event, &down, cut_x, cut_y);
        ui.input(
            &mut event,
            &WindowEvent::MouseMove(cut_x, cut_y - 20.),
            cut_x,
            cut_y - 20.,
        );
        ui.input(&mut event, &WindowEvent::FocusOut, cut_x, cut_y - 20.);
        assert!(ui.drag.is_none());
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let ptr = ui.controls.live[CHANNEL[CUTOFF]].routes[1].amount.as_ptr();
    let changes = changes.borrow();
    assert_eq!(changes.len(), 6);
    for (i, (p, phase, _)) in changes.iter().enumerate() {
        assert_eq!((*p, *phase), (ptr, i % 3));
    }
    assert_eq!(changes[1].2, 0.6);
}

#[cfg(target_os = "macos")]
fn show_route(c: &mut Controls, kind: &str, n: f32) {
    use nih_plug::prelude::{BoolParam, FloatParam, FloatRange};
    let route = if kind == "lfo" {
        connection(0, 2)
    } else {
        connection(5, 1)
    };
    let r = &mut c.connections[route];
    match kind {
        "lfo" | "env" => {
            r.depth = FloatParam::new(
                r.depth.name(),
                n * 2. - 1.,
                FloatRange::Linear { min: -1., max: 1. },
            )
        }
        "poly" => r.per_note = BoolParam::new(r.per_note.name(), n > 0.5),
        _ => unreachable!(),
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "Offscreen editor proof"]
fn render_editor() {
    // Request a few native views without rewriting the demo presets or
    // comparing against slide captures from another render.
    let preview = std::env::var("TABLEAU_PREVIEW_PAGES").ok();
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/tableau");
    std::fs::create_dir_all(&folder).unwrap();
    let mut ui = view();
    if preview.as_deref() == Some("Rack") {
        use crate::effects::{DELAY, EQ, PHASER, POWER, REVERB};
        let mut gl = pleasant_ui::preview::OffscreenGl::new();
        ui.page = Page::Effects;
        for name in ["EffectsActive", "EffectsMixed", "EQBypass"] {
            ui.eq_expanded = name == "EQBypass";
            for u in 0..UNITS {
                let on = name == "EffectsActive" || !matches!(u, PHASER | REVERB | EQ);
                set_live(&mut ui, effect(u) + POWER, if on { 1. } else { 0. });
                let mix = if name == "EffectsMixed" && u == DELAY {
                    0.
                } else {
                    0.6
                };
                set_live(&mut ui, effect(u) + 5, mix);
            }
            for (light, theme) in [(false, "Dark"), (true, "Light")] {
                gl.render_ppm(
                    SIZE.0 as u32,
                    SIZE.1 as u32,
                    folder.join(format!("{name}{theme}.ppm")),
                    |canvas| {
                        ui.render(
                            canvas,
                            (0., 0., SIZE.0, SIZE.1),
                            light,
                            if light { "LIGHT" } else { "DARK" },
                        );
                    },
                );
            }
        }
        return;
    }
    if preview.as_deref() == Some("VoiceMenus") {
        let mut gl = pleasant_ui::preview::OffscreenGl::new();
        ui.controls.library.write().engines[0] = Kind::Sine;
        set_live(&mut ui, stack(0), 1.);
        set_live(&mut ui, cross(0) + 3, 0.5);
        set_live(&mut ui, DRIFT_MIX, 0.5);
        for (name, page, hit) in [
            ("Voices", Page::Unison(0), None),
            ("VoiceDepth", Page::Unison(0), None),
            ("Engine", Page::Sources(0), Some(Hit::Engine(0))),
            ("EngineC", Page::Oscillators, Some(Hit::Engine(2))),
            ("Shaper", Page::Filters, Some(Hit::Value(Value::Knob(157)))),
            (
                "Mapping",
                Page::Matrix,
                Some(Hit::Response(Value::Depth(0, POS_B))),
            ),
        ] {
            ui.page = page;
            ui.selected = (name == "VoiceDepth").then_some(0);
            ui.matrix.select(Value::Depth(0, POS_B));
            ui.menu = hit.map(|h| ui.menu_for(h, 0., 0.).unwrap());
            for (light, theme) in [(false, "Dark"), (true, "Light")] {
                gl.render_ppm(
                    SIZE.0 as u32,
                    SIZE.1 as u32,
                    folder.join(format!("{name}{theme}.ppm")),
                    |canvas| {
                        ui.render(
                            canvas,
                            (0., 0., SIZE.0, SIZE.1),
                            light,
                            if light { "LIGHT" } else { "DARK" },
                        );
                    },
                );
            }
        }
        return;
    }
    if preview.as_deref() == Some("Availability") {
        let mut gl = pleasant_ui::preview::OffscreenGl::new();
        ui.controls.design.write().lfos[0].division = 3;
        ui.controls.design.write().lfos[0].custom = true;
        ui.controls.design.write().pad.count = 2;
        ui.controls.design.write().pad.path[1] = [0.8, 0.6];
        ui.controls.design.write().generators[0].mode = 1;
        set_live(&mut ui, 199, 1.);
        set_live(&mut ui, 200, 0.5);
        set_live(&mut ui, cross(0) + 3, 0.5);
        ui.controls.design.write().eco = true;
        for (name, page, target) in [
            ("Sync", Page::Motion(0), motion_bar(RATE_1)),
            ("Free", Page::Oscillators, panel_button(0)),
            ("Single", Page::Unison(0), ui.locate(DRIFT_MIX).unwrap().1),
            ("Core", Page::Filters, core_pad(0)),
            ("Manual", Page::Motion(9), ui.locate(MATH + 1).unwrap().1),
        ] {
            ui.page = page;
            ui.hover = Some((target.0 + target.2 / 2., target.1 + target.3 / 2.));
            for (light, theme) in [(false, "Dark"), (true, "Light")] {
                gl.render_ppm(
                    SIZE.0 as u32,
                    SIZE.1 as u32,
                    folder.join(format!("Availability{name}{theme}.ppm")),
                    |canvas| {
                        ui.render(
                            canvas,
                            (0., 0., SIZE.0, SIZE.1),
                            light,
                            if light { "LIGHT" } else { "DARK" },
                        );
                    },
                );
            }
        }
        return;
    }
    if preview.as_deref() == Some("ThreeEngines") {
        use nih_plug::prelude::FloatParam;
        let program = crate::program::Program::shipped(47);
        let c = Arc::get_mut(&mut ui.controls).unwrap();
        for (dest, key) in c.live.iter_mut().zip(DESTINATIONS) {
            dest.knob =
                FloatParam::new(dest.knob.name(), program.live.knobs[key], dest.knob.range());
            for (route, depth) in dest.routes.iter_mut().zip(program.live.depth.iter()) {
                let d = &mut route.amount;
                *d = FloatParam::new(d.name(), depth[key], d.range());
            }
        }
        *c.setup.write() = program.setup;
        *c.library.write() = program.library;
        *c.bank.write() = *program.bank;
        *c.design.write() = *program.design;
        let mut gl = pleasant_ui::preview::OffscreenGl::new();
        for (name, page, light) in [
            ("ThreeEngines", Page::Oscillators, false),
            ("ThreeEnginesLight", Page::Oscillators, true),
            ("ThreeGranular", Page::Sources(0), false),
            ("ThreeAdditive", Page::Sources(1), false),
            ("ThreeResynthesis", Page::Sources(2), true),
            ("ThreePaths", Page::Paths, false),
        ] {
            ui.page = page;
            gl.render_ppm(
                SIZE.0 as u32,
                SIZE.1 as u32,
                folder.join(format!("{name}.ppm")),
                |canvas| {
                    ui.render(
                        canvas,
                        (0., 0., SIZE.0, SIZE.1),
                        light,
                        if light { "LIGHT" } else { "DARK" },
                    );
                },
            );
        }
        return;
    }
    if let Some(name @ ("Initial" | "InitialFilters")) = preview.as_deref() {
        if name == "InitialFilters" {
            ui.page = Page::Filters;
        }
        let mut gl = pleasant_ui::preview::OffscreenGl::new();
        gl.render_ppm(
            SIZE.0 as u32,
            SIZE.1 as u32,
            folder.join(format!("{name}.ppm")),
            |canvas| {
                ui.render(canvas, (0., 0., SIZE.0, SIZE.1), false, "DARK");
            },
        );
        return;
    }
    let mut engine = crate::engine::Engine::new(48000.);
    demo_sources(&mut ui, &folder);
    show_route(Arc::get_mut(&mut ui.controls).unwrap(), "lfo", 1.);
    if preview.is_none() && folder.join("Tableau.sources.json").exists() {
        // Export the opening patch before the second pass adds per-note Env 2.
        use crate::program::Program;
        let preset = Program::capture(&ui.controls);
        let path = folder.join("Orbit glass.tableau");
        let bytes = serde_json::to_vec(&preset).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        let loaded = Program::load(&path).unwrap();
        assert!(serde_json::to_vec(&loaded).unwrap() == bytes);
        ui.browser.refresh_in(Some(&folder));
        let mut gears = loaded;
        gears.setup.name = "Glass gears".into();
        gears.routes.fill(Default::default());
        gears.live.knobs[202] = 0.;
        gears.bank.base = *gears.live;
        gears.macros[2] = 0.5;
        gears.macros[3] = 4. / 6.;
        for (j, slot, expr) in [
            (0, 2, "tri(4*t+d)*(.3+.7*d)"),
            (1, 1, "max(p,v*tri(3*t)*e1)"),
        ] {
            let g = &mut gears.design.generators[j];
            g.mode = 5;
            g.sync = true;
            g.formula = crate::formula::Formula::compile(expr).unwrap();
            let route = &mut gears.routes[crate::morph::connection(11 + j, slot)];
            route.depth = 1.;
            route.per_note = j == 1;
        }
        let path = folder.join("Glass gears.tableau");
        let bytes = serde_json::to_vec(&gears).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        assert!(serde_json::to_vec(&Program::load(&path).unwrap()).unwrap() == bytes);
        ui.browser.refresh_in(Some(&folder));
        let mut bloom = gears;
        bloom.setup.name = "Phase bloom".into();
        bloom.routes.fill(Default::default());
        bloom.design.generators = Default::default();
        bloom.macros = [0.; 4];
        bloom.live.knobs[NETWORK + 1] = 0.18;
        bloom.live.knobs[NETWORK + 5] = 0.12;
        bloom.live.knobs[NETWORK + 15] = 0.11;
        bloom.live.knobs[NETWORK + 19] = 0.1;
        bloom.live.depth[19][NETWORK + 1] = 0.24;
        bloom.live.depth[20][NETWORK + 5] = 0.21;
        bloom.bank.base = *bloom.live;
        bloom.design.curves.shapes[4].mode = 1;
        bloom.design.curves.shapes[4].division = 5;
        bloom.design.curves.shapes[5].division = 7;
        bloom.design.curves.hold[3] = 2;
        for (source, slot, depth) in [(19, 2, 0.76), (20, 1, 0.62)] {
            let route = &mut bloom.routes[connection(source, slot)];
            route.depth = depth;
            route.per_note = source == 20;
            bloom.design.timing.set(crate::timing::Setting {
                key: crate::timing::id(source, N + slot),
                time: 6,
                steps: 4,
                fall: 0,
            });
        }
        let path = folder.join("Phase bloom.tableau");
        let bytes = serde_json::to_vec(&bloom).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        assert!(serde_json::to_vec(&Program::load(&path).unwrap()).unwrap() == bytes);
        ui.browser.refresh_in(Some(&folder));
    }
    for (kind, n) in [("poly", 1.), ("env", 0.85)] {
        show_route(Arc::get_mut(&mut ui.controls).unwrap(), kind, n);
    }
    {
        use nih_plug::prelude::FloatParam;
        let controls = Arc::get_mut(&mut ui.controls).unwrap();
        for (i, n) in [
            (CHAIN_ORDER, 4. / 5.),
            (SERIES, 0.55),
            (PATHS, 0.28),
            (BLEND_X, 0.27),
            (BLEND_Y, 0.39),
            (SEND3 + 2, 1.),
            (CORE_PAD, 3. / 12.),
            (CORE_PAD + 6, 10. / 12.),
            (CORE_PAD + 3, 0.36),
            (CORE_PAD + 4, 0.53),
            (CORE_PAD + 8, 0.74),
            (CORE_PAD + 9, 0.2),
            (22, 0.37),
            (CURVE_Y, 0.48),
            (48, 0.63),
            (CURVE_Y + 2, 0.25),
            (49, 1.),
            (143, 0.33),
            (238, 0.25),
            (222, 0.28),
            (418, 0.55),
            (240, 0.53),
            (241, 0.42),
            (242, 0.77),
            (246, 0.62),
            (247, 0.49),
        ] {
            controls.bank.write().base.knobs[i] = n;
            let knob = &mut controls.live[CHANNEL[i]].knob;
            *knob = FloatParam::new(knob.name(), n, knob.range());
        }
    }
    ui.controls.update_engine(&mut engine, None);
    for key in [48, 55, 63, 70] {
        engine.note_on(0, key, 0.82, None);
    }
    engine.pressure(0, 0.71);
    engine.cc(0, 74, 0.42);
    for _ in 0..27000 {
        ui.monitor
            .trace
            .write()
            .push(engine.tick_with(&ui.controls.library.read()));
    }
    *ui.monitor.frame.write() = demo_frame(&engine, &ui.controls);
    ui.monitor.keyboard.publish(|| engine.held());
    ui.keyboard.poll();
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    for (name, page, light) in [
        ("Orbit", Page::Oscillators, false),
        ("OrbitLight", Page::Oscillators, true),
        ("Tone", Page::Filters, false),
        ("ToneLight", Page::Filters, true),
        ("Corners", Page::Filters, false),
        ("Pads", Page::Oscillators, true),
        ("Slide", Page::Effects, false),
        ("Paths", Page::Paths, false),
        ("Network", Page::Paths, false),
        ("Timing", Page::Active, false),
        ("ExtraEnvs", Page::Motion(19), false),
        ("Env", Page::Motion(5), true),
        ("Processor", Page::Motion(9), false),
        ("Macros", Page::Motion(11), false),
        ("Formula", Page::Motion(11), false),
        ("Body", Page::Body, false),
        ("SampleLight", Page::Sources(0), true),
        ("OscillatorsLight", Page::Oscillators, true),
        ("Inspector", Page::Filters, false),
        ("InspectorLight", Page::Filters, true),
        ("InspectorSlide", Page::Filters, false),
        ("VoiceSlide", Page::Unison(0), false),
        ("Drift", Page::Unison(0), false),
        ("VoiceOffsets", Page::Unison(0), false),
        ("Partials", Page::Sources(1), false),
        ("Resynthesis", Page::Sources(2), true),
        ("Engines", Page::Oscillators, false),
        ("EnginesLight", Page::Oscillators, true),
        ("MixedPaths", Page::Paths, false),
        ("Curves", Page::Motion(15), false),
        ("CurvesLight", Page::Motion(15), true),
        ("Active", Page::Active, false),
        ("Settings", Page::Settings, false),
        ("SettingsLight", Page::Settings, true),
        ("Presets", Page::Library, false),
        ("PresetsLight", Page::Library, true),
        ("PresetOptions", Page::Library, true),
        ("EQ", Page::Effects, false),
        ("EQLight", Page::Effects, true),
        ("SceneInspector", Page::Filters, false),
        ("Scroll", Page::Matrix, false),
        ("Tableau", Page::Filters, false),
        ("Solo", Page::Filters, false),
        ("SoloLight", Page::Filters, true),
        ("Depth", Page::Filters, false),
        ("DepthLight", Page::Filters, true),
        ("Light", Page::Filters, true),
        ("Sources", Page::Sources(2), false),
        ("Spectrum", Page::Sources(2), false),
        ("SpectrumLight", Page::Sources(2), true),
        ("Phase", Page::Sources(2), false),
        ("SourceSlide", Page::Sources(2), false),
        ("PathsLight", Page::Paths, true),
        ("Sample", Page::Sources(0), false),
        ("Effects", Page::Effects, false),
        ("EffectsLight", Page::Effects, true),
        ("EffectRoutes", Page::Matrix, false),
        ("DragEffect", Page::Effects, false),
        ("Takeover", Page::Settings, false),
        ("FilterRoutes", Page::Matrix, false),
        ("Motion", Page::Motion(0), false),
        ("MotionLight", Page::Motion(0), true),
        ("Oscillators", Page::Oscillators, false),
        ("KnotDepth", Page::Oscillators, false),
        ("Routes", Page::Matrix, false),
        ("Groups", Page::Matrix, false),
        ("SceneRoutes", Page::Matrix, false),
        ("MatrixLight", Page::Matrix, true),
        ("SourcesLight", Page::Sources(0), true),
        ("DriftLight", Page::Unison(0), true),
        ("VoiceSlideLight", Page::Unison(0), true),
        ("SourceSlideLight", Page::Sources(0), true),
        ("ActiveLight", Page::Active, true),
        ("Back", Page::Filters, false),
        ("FrameDepth", Page::Sources(0), false),
        ("Response", Page::Matrix, false),
        ("ResponseLight", Page::Filters, true),
        ("LongNames", Page::Filters, false),
        ("LongNamesLight", Page::Filters, true),
        ("Audition", Page::Filters, false),
        ("OrbitMenu", Page::Settings, false),
        ("OrbitMenuLight", Page::Settings, true),
        ("OrbitRoute", Page::Motion(0), false),
        ("OrbitRouteLight", Page::Motion(0), true),
        ("OrbitRecord", Page::Oscillators, false),
        ("OrbitRecordLight", Page::Oscillators, true),
        ("Silent", Page::Settings, false),
        ("SilentLight", Page::Settings, true),
    ] {
        if let Some(names) = &preview {
            if !names.split(',').any(|n| n.trim() == name) {
                continue;
            }
        }
        ui.page = page;
        {
            let mut lib = ui.controls.library.write();
            lib.engines = if matches!(
                name,
                "Sample"
                    | "SampleLight"
                    | "Partials"
                    | "Resynthesis"
                    | "Engines"
                    | "EnginesLight"
                    | "MixedPaths"
            ) {
                let wav = Arc::new(crate::assets::Clip::strike());
                lib.clips = [Some(wav.clone()), None, Some(wav)];
                [Kind::Granular, Kind::Additive, Kind::Resynthesis]
            } else {
                [Kind::Table; 3]
            };
        }
        let at = std::time::Instant::now() - std::time::Duration::from_millis(77);
        ui.slide = match name {
            "Slide" => Some((Page::Oscillators, at)),
            "VoiceSlide" | "VoiceSlideLight" => Some((Page::Paths, at)),
            "SourceSlideLight" => Some((Page::Sources(1), at)),
            "SourceSlide" => Some((Page::Sources(0), at)),
            _ => None,
        };
        ui.inspector.open = name.starts_with("Inspector")
            || matches!(name, "Tone" | "Pads" | "SceneInspector" | "Timing");
        ui.inspector.slide = (name == "InspectorSlide").then_some(at);
        ui.eq_expanded = matches!(name, "Slide" | "EQ" | "EQLight");
        ui.drag = None;
        ui.hover = None;
        if name == "VoiceOffsets" {
            ui.hover = Some((455., spread_row(2).1 + 35.));
        }
        if name == "DragEffect" {
            ui.drag = Some(events::Drag::Insert(0, 34.));
            // Exercise intermediate frames so the proof includes the easing
            // of the neighbors, as it would during an actual pointer drag.
            let path = folder.join("DragEffect.ppm");
            for y in [138., 194., 250., 302., 358., 390., 390.] {
                ui.hover = Some((119., y));
                gl.render_ppm(SIZE.0 as u32, SIZE.1 as u32, &path, |canvas| {
                    ui.render(canvas, (0., 0., SIZE.0, SIZE.1), false, "DARK");
                });
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
        ui.menu = if name == "Takeover" {
            ui.controls.setup.write().zone = crate::performance::Zone::Lower;
            let menu = ui
                .menu_for(Hit::Takeover, TAKEOVER.0 + 20., TAKEOVER.1 + 13.)
                .unwrap();
            let r = menu.item(2);
            ui.hover = Some((r.0 + 16., r.1 + 15.));
            Some(menu)
        } else if name == "Corners" {
            let (x, y, w, h) = core_rect(0, 0);
            ui.menu_for(Hit::Value(Value::Knob(TONE)), x + w * 0.5, y + h * 0.5)
        } else if name == "PresetOptions" {
            ui.browser.refresh_in(None);
            ui.browser.filter_tags = crate::program::tag_mask(&["Pad", "Texture"]);
            ui.browser.load_parts = 0b00_1011;
            None
        } else {
            None
        };
        ui.inspector.set(if name == "Pads" {
            Value::Knob(DRIVE_A + 1)
        } else if name == "Tone" {
            Value::Knob(core_axes(0)[0])
        } else if name == "SceneInspector" {
            Value::Morph(2)
        } else {
            Value::Knob(CUTOFF)
        });
        if name == "Solo" || ui.controls.solo().is_some() || name == "Depth" {
            ui.controls.set_solo((name == "Solo").then_some(2));
            ui.controls.update_engine(&mut engine, None);
            for _ in 0..4096 {
                engine.tick_with(&ui.controls.library.read());
            }
            *ui.monitor.frame.write() = demo_frame(&engine, &ui.controls);
        }
        ui.network = usize::from(name == "Network");
        ui.timing = name == "Timing";
        ui.group_menu = name == "Groups";
        if name == "Formula" {
            let mut design = ui.controls.design.write();
            design.generators[0].mode = 5;
            design.generators[0].formula =
                crate::formula::Formula::compile("tri(4*t+d)*(.3+.7*d)").unwrap();
        } else if name == "Body" {
            ui.controls.design.write().generators[0] = Default::default();
        }
        ui.assets.mode = match name {
            "Spectrum" | "SpectrumLight" => TableTool::Levels,
            "Phase" => TableTool::Phase,
            _ => TableTool::Wave,
        };
        if name == "Depth" {
            ui.toggle_depth(Some(Hit::Source(0)));
        } else if name == "Light" {
            ui.selected = None;
        }
        if name == "KnotDepth" {
            ui.armed = Some(3);
            ui.selected = Some(1);
        }
        if page == Page::Matrix {
            ui.selected = None;
            ui.armed = None;
            ui.matrix = Default::default();
            match name {
                "SceneRoutes" | "MatrixLight" => ui.matrix.select(Value::SceneDepth(5, 1)),
                "EffectRoutes" => ui
                    .matrix
                    .jump_group(sound_group(matrix_index(effect(crate::effects::EQ)))),
                "FilterRoutes" => ui.matrix.jump_group(sound_group(matrix_index(CUT2))),
                "Scroll" => ui.matrix.scroll(SLOTS.len() + 17),
                _ => (),
            }
        }
        ui.response = match name {
            "Response" => Some(response::Editor::new(Value::Depth(0, POS_A), false)),
            "ResponseLight" => {
                ui.inspector.open = true;
                ui.inspector.set(Value::Knob(POS_A));
                Some(response::Editor::new(Value::Depth(0, POS_A), true))
            }
            _ => None,
        };
        if name == "Back" {
            ui.inspector.open = true;
            ui.inspector.inspect_scene(2);
        }
        if name == "FrameDepth" {
            ui.selected = Some(0);
        }
        if name.starts_with("LongNames") {
            ui.inspector.open = true;
            ui.controls.setup.write().name = "Inharmonic orchestral dissolves".into();
            ui.controls.bank.write().slots[0].as_mut().unwrap().name =
                "Granular transposition".into();
            ui.inspector.set(Value::Knob(
                NAMES
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, s)| s.len())
                    .unwrap()
                    .0,
            ));
        }
        if ["OrbitMenu", "OrbitRoute", "OrbitRecord", "Silent"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
        {
            ui.orbit_menu = name.starts_with("OrbitMenu");
            ui.record_path = name.starts_with("OrbitRecord");
            ui.selected = None;
            ui.armed = None;
            ui.drag = None;
            ui.hover = None;
            ui.inspector.show(false);
            *ui.monitor.preview.write() = None;
            if name.starts_with("OrbitRoute") {
                ui.drag = Some(events::Drag::Route(0));
                let (x, y, w, h) = orbit_control(196);
                ui.hover = Some((x + w / 2., y + h / 2.));
                *ui.monitor.preview.write() = Some(Preview::Sound(0, 196, Some(-0.55)));
            } else if ui.record_path {
                let mut design = ui.controls.design.write();
                design.pad.count = 24;
                for j in 0..24 {
                    let t = j as f32 / 23.;
                    design.pad.path[j] = [
                        0.05 + 0.9 * t,
                        0.5 - 0.29 * (t * std::f32::consts::TAU).sin(),
                    ];
                }
                ui.hover = Some(screen(design.pad.path[23]));
                ui.drag = Some(events::Drag::Graph(9));
            } else if name.starts_with("Silent") {
                ui.controls.design.write().pad = Default::default();
                *ui.monitor.frame.write() = Frame {
                    values: ui.sound().knobs,
                    ..Default::default()
                };
                ui.monitor.keyboard.publish(|| 0);
                ui.keyboard.poll();
                *ui.scope.borrow_mut() = scope::Analyzer::default();
            }
        }
        if name == "Audition" {
            ui.drag = Some(events::Drag::Route(1));
            ui.hover = Some((1100., 175.));
            *ui.monitor.preview.write() = Some(Preview::Scene(1, 0, None));
        }
        gl.render_ppm(
            SIZE.0 as u32,
            SIZE.1 as u32,
            folder.join(format!("{name}.ppm")),
            |canvas| {
                ui.render(
                    canvas,
                    (0., 0., SIZE.0, SIZE.1),
                    light,
                    if light { "LIGHT" } else { "DARK" },
                );
            },
        );
    }

    if preview.is_some() {
        return;
    }
    // Compare actual rendered pixels, including the highlighted tab. The shared
    // controls must stay fixed through a slide even while the content changes.
    let compare = |slide: &str, settled: &str, r: Rect| {
        let read = |name: &str| std::fs::read(folder.join(format!("{name}.ppm"))).unwrap();
        let (a, b) = (read(slide), read(settled));
        let stride = SIZE.0 as usize * 3;
        let start = a.len() - stride * SIZE.1 as usize;
        for y in r.1 as usize..(r.1 + r.3) as usize {
            let i = start + stride * y + (r.0 + LEFT) as usize * 3;
            let range = i..i + r.2 as usize * 3;
            assert!(
                a[range.clone()] == b[range],
                "{slide} moved shared controls at y={y}"
            );
        }
    };
    let toolbar = (70., 2., 658., 56.);
    compare("VoiceSlide", "Drift", toolbar);
    compare("VoiceSlideLight", "DriftLight", toolbar);
    compare("SourceSlideLight", "SourcesLight", toolbar);
    compare("SourceSlideLight", "SourcesLight", (16., 64., 858., 30.));
    compare("SourceSlide", "Sources", toolbar);
    compare("SourceSlide", "Sources", (16., 64., 858., 30.));
    compare(
        "InspectorSlide",
        "Inspector",
        (MOD_STRIP.0, 64., RAIL_WIDTH, 35.),
    );
    compare("InspectorSlide", "Inspector", (16., 64., 858., 588.));
}

/// Pair the actual installed CLAP recording with the native editor. A second
/// render must match the recording before its display data is used.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "Requires check-installed.py --demo target/tableau/Tableau.wav and ffmpeg"]
fn render_editor_performance() {
    use nih_plug::prelude::{IntParam, IntRange};
    use std::{
        fs,
        process::{Command, Stdio},
    };
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/tableau");
    let score = fs::read_to_string(dir.join("Tableau.events")).unwrap();
    let mut events = score
        .lines()
        .map(|line| {
            let mut columns = line.split_whitespace();
            let sample = columns.next().unwrap().parse::<usize>().unwrap();
            let kind = columns.next().unwrap();
            let key = columns.next().unwrap().parse::<u8>().unwrap();
            let value = columns.next().unwrap().parse::<f32>().unwrap();
            (sample, kind, key, value)
        })
        .peekable();
    let mut audio = hound::WavReader::open(dir.join("Tableau.wav")).unwrap();
    let mut ui = view();
    let mut engine = crate::engine::Engine::new(48000.);
    demo_sources(&mut ui, &dir);
    let mut frames = Vec::new();
    let duration = audio.duration() as usize;
    let mut samples = audio.samples::<i16>();
    let mut trace = scope::Trace::default();
    for index in 0..duration {
        while events.peek().is_some_and(|e| e.0 == index) {
            let (_, kind, key, value) = events.next().unwrap();
            let c = Arc::get_mut(&mut ui.controls).unwrap();
            match kind {
                "pressure" => engine.pressure(0, value / 127.),
                "slide" => engine.cc(0, 74, value / 127.),
                "note" if value == 0. => engine.note_off(0, key, None, false),
                "note" => engine.note_on(0, key, value / 127., None),
                "cue" => {
                    c.cue = IntParam::new("Cue", value as i32, IntRange::Linear { min: 0, max: 7 })
                }
                _ => show_route(c, kind, value),
            }
            ui.controls.update_engine(&mut engine, None);
        }
        let pair = engine.tick_with(&ui.controls.library.read());
        trace.push(pair);
        for output in pair {
            let recorded = f32::from(samples.next().unwrap().unwrap());
            assert!(
                (output * 32767. - recorded).abs() < 2.,
                "CLAP diverged at sample {index}"
            );
        }
        if index % 1600 == 800 {
            frames.push((
                ui.cue(),
                ui.controls.routes(None),
                demo_frame(&engine, &ui.controls),
                engine.held(),
                Box::new(trace.clone()),
            ));
        }
    }
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    let mut encoder = Command::new("ffmpeg")
        .current_dir(&dir)
        .args([
            "-v",
            "error",
            "-y",
            "-f",
            "image2pipe",
            "-framerate",
            "30",
            "-vcodec",
            "ppm",
            "-i",
            "-",
            "-i",
            "Tableau.wav",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "14",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "256k",
            "-movflags",
            "+faststart",
            "Tableau.mp4",
        ])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = encoder.stdin.take().unwrap();
    let file = dir.join("Frame.ppm");
    for (i, (cue, routes, frame, notes, trace)) in frames.into_iter().enumerate() {
        let c = Arc::get_mut(&mut ui.controls).unwrap();
        c.cue = IntParam::new("Cue", cue as i32, IntRange::Linear { min: 0, max: 7 });
        let env = routes[connection(5, 1)];
        let lfo = routes[connection(0, 2)];
        show_route(c, "lfo", 0.5 + 0.5 * lfo.depth);
        show_route(c, "env", 0.5 + 0.5 * env.depth);
        show_route(c, "poly", u8::from(env.per_note) as f32);
        ui.matrix.select(if env.active() {
            Value::SceneDepth(5, 1)
        } else {
            Value::SceneDepth(0, 2)
        });
        ui.page = match i {
            0..=118 | 293..=375 => Page::Oscillators,
            119..=175 => Page::Filters,
            176..=224 => Page::Paths,
            376..=435 => Page::Sources(0),
            225..=259 => Page::Sources(2),
            260..=292 => Page::Matrix,
            436..=492 => Page::Body,
            _ => Page::Settings,
        };
        ui.assets.mode = match i {
            0..=118 => TableTool::Levels,
            293..=375 => TableTool::Phase,
            _ => TableTool::Wave,
        };
        *ui.monitor.frame.write() = frame;
        *ui.monitor.trace.write() = *trace;
        ui.monitor.keyboard.publish(|| notes);
        ui.keyboard.poll();
        gl.render_ppm(SIZE.0 as u32, SIZE.1 as u32, &file, |canvas| {
            ui.render(canvas, (0., 0., SIZE.0, SIZE.1), false, "DARK");
        });
        std::io::copy(&mut fs::File::open(&file).unwrap(), &mut input).unwrap();
    }
    drop(input);
    assert!(encoder.wait().unwrap().success());
}

#[test]
fn arm_cue_adjust_save_through_the_editor() {
    use nih_plug::prelude::{FloatParam, ParamPtr};
    // Stand in for a host returning the normalized Live edits to the editor.
    let mut ui = view();
    let initial = ui.sound();
    let original = ui.controls.bank.read().overlay(1, &initial);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            if let RawParamEvent::SetParameterNormalized(ptr, n) = e {
                observed.borrow_mut().push((*ptr, *n));
            }
        })
    });
    let down = WindowEvent::MouseDown(MouseButton::Left);
    let up = WindowEvent::MouseUp(MouseButton::Left);
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        ui.input(&mut ev, &down, arm(3).0 + 10., arm(3).1 + 12.);
        assert_eq!(ui.armed, Some(3));
        ui.input(&mut ev, &down, row(1).0 + 20., row(1).1 + 18.);
        let (page, (x, y, w, h)) = ui.locate(RELEASE).unwrap();
        ui.open_page(page);
        let (x, y) = (x + w / 2., y + h / 2.);
        assert_eq!(ui.hit_at(x, y), Some(Hit::Value(Value::Knob(RELEASE))));
        ui.input(&mut ev, &down, x, y);
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y - 26.), x, y - 26.);
        ui.input(&mut ev, &up, x, y - 26.);
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let write = |p: &mut FloatParam, ptr: ParamPtr, n| {
        if p.as_ptr() == ptr {
            *p = FloatParam::new(p.name(), p.preview_plain(n), p.range());
        }
    };
    let c = Arc::get_mut(&mut ui.controls).unwrap();
    for (ptr, n) in changes.borrow_mut().drain(..) {
        for dest in &mut c.live {
            write(&mut dest.knob, ptr, n);
            for route in &mut dest.routes {
                write(&mut route.amount, ptr, n);
            }
        }
    }
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        ui.input(&mut ev, &down, arm(3).0 + 10., arm(3).1 + 12.);
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert_eq!(ui.armed, None);
    let bank = ui.controls.bank.read();
    let saved = bank.overlay(3, &bank.base);
    assert_eq!(bank.overlay(1, &bank.base), original);
    assert!(saved.knobs[RELEASE] > original.knobs[RELEASE]);
    assert_eq!(saved.changes(&original).count(), 1);
    let cue = ui.controls.cue.as_ptr();
    assert!(changes
        .borrow()
        .contains(&(cue, ui.controls.cue.preview_normalized(5))));
}

#[test]
fn scene_audition_is_transient_and_only_drop_writes_a_gesture() {
    let mut ui = view();
    let (cut_x, cut_y) = cutoff_knob(&mut ui);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            let step = match e {
                RawParamEvent::BeginSetParameter(p) => (*p, 0, 0.),
                RawParamEvent::SetParameterNormalized(p, n) => (*p, 1, *n),
                RawParamEvent::EndSetParameter(p) => (*p, 2, 0.),
                _ => return,
            };
            observed.borrow_mut().push(step);
        })
    });
    let down = WindowEvent::MouseDown(MouseButton::Left);
    let up = WindowEvent::MouseUp(MouseButton::Left);
    let (x, y, _, _) = morph(2);
    let (x, y) = (x + 28., y + 30.);
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        for cancel in [
            WindowEvent::FocusOut,
            WindowEvent::KeyDown(Code::Escape, None),
            WindowEvent::MouseLeave,
        ] {
            ui.input(&mut ev, &down, source(0).0 + 18., source(0).1 + 15.);
            ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
            assert_eq!(ui.preview(), Some(Preview::Scene(0, 2, None)));
            assert_eq!(ui.route(0, 2).depth, 1.);
            ui.input(&mut ev, &WindowEvent::MouseScroll(0., -25.), x, y);
            assert_eq!(ui.route(0, 2).depth, 0.5);
            assert_eq!(ui.controls.routes(None)[connection(0, 2)].depth, 0.);
            ui.input(&mut ev, &cancel, x, y);
            assert_eq!(ui.preview(), None);
            ui.input(&mut ev, &up, 0., 0.);
        }
        ui.input(&mut ev, &down, source(0).0 + 18., source(0).1 + 15.);
        ui.input(&mut ev, &WindowEvent::MouseMove(cut_x, cut_y), cut_x, cut_y);
        assert_eq!(ui.preview(), Some(Preview::Sound(0, CUTOFF, None)));
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
        ui.input(&mut ev, &up, x, y);
        assert_eq!(ui.matrix.selected(), Value::SceneDepth(0, 2));
        assert_eq!(ui.preview(), None);
        ui.page = Page::Matrix;
        for i in 0..SLOTS.len() {
            for s in 0..SOURCES.len() {
                let (x, y, _, _) = matrix(i, s);
                assert_eq!(
                    ui.hit_at(x + 15., y + 10.),
                    ui.controls.bank.read().slots[i]
                        .as_ref()
                        .map(|_| Hit::Value(Value::SceneDepth(s, i)))
                );
            }
        }
        for (_, r) in &OPTIONS[..3] {
            ui.input(&mut ev, &down, r.0 + 10., r.1 + 14.);
        }
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let r = &ui.controls.connections[connection(0, 2)];
    let changes = changes.borrow();
    assert_eq!(changes.len(), 12);
    for (p, gesture) in [
        r.depth.as_ptr(),
        r.per_note.as_ptr(),
        r.bipolar.as_ptr(),
        r.bypass.as_ptr(),
    ]
    .into_iter()
    .zip(changes.chunks(3))
    {
        assert_eq!(gesture, &[(p, 0, 0.), (p, 1, 1.), (p, 2, 0.)]);
    }
}

#[cfg(target_os = "macos")]
fn demo_sources(ui: &mut Surface, dir: &std::path::Path) {
    use nih_plug::prelude::FloatParam;
    let path = dir.join("Tableau.sources.json");
    if !path.exists() {
        return;
    }
    let fields = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let c = Arc::get_mut(&mut ui.controls).unwrap();
    c.deserialize_fields(&fields);
    let base = c.bank.read().base;
    for (d, n) in c.live.iter_mut().zip(DESTINATIONS.map(|i| base.knobs[i])) {
        d.knob = FloatParam::new(d.knob.name(), n, d.knob.range());
    }
    let route = &mut c.connections[connection(PRESSURE, 0)].depth;
    *route = FloatParam::new(route.name(), 0.55, route.range());
    for (s, row) in base.depth.iter().enumerate() {
        for (i, &n) in row.iter().enumerate().skip(CROSS) {
            let amount = &mut c.live[CHANNEL[i]].routes[s].amount;
            *amount = FloatParam::new(amount.name(), n, amount.range());
        }
    }
    let slide = &mut c.live[CHANNEL[RES]].routes[SLIDE].amount;
    *slide = FloatParam::new(slide.name(), base.depth[SLIDE][RES], slide.range());
    ui.assets.frame = 2;
}
#[cfg(target_os = "macos")]
fn demo_frame(engine: &crate::engine::Engine, _c: &Controls) -> crate::engine::Frame {
    let mut f = engine.frame();
    f.sample_position = engine.sample_position();
    f
}

#[test]
fn edit_bend_delete_and_restore_points_and_preview_each_source() {
    let mut ui = view();
    ui.page = Page::Motion(0);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let down = WindowEvent::MouseDown(MouseButton::Left);
    let up = WindowEvent::MouseUp(MouseButton::Left);
    let (x, y, w, h) = curve(0);
    let (nx, ny) = (x + 0.125 * w, y + 0.65 * h);
    ui.input(&mut ev, &down, nx, ny);
    ui.input(&mut ev, &WindowEvent::MouseMove(nx, ny + 10.), nx, ny + 10.);
    ui.input(&mut ev, &up, nx, ny + 10.);
    let l = ui.controls.design.read().lfos[0];
    assert!(l.custom);
    assert_eq!(l.count, 6);
    let (bx, by) = (x + 0.1875 * w, y + (1. - l.sample(0.1875, 0.)) * h * 0.5);
    ui.input(&mut ev, &down, bx, by);
    ui.input(&mut ev, &WindowEvent::MouseMove(bx, by + 20.), bx, by + 20.);
    ui.input(&mut ev, &up, bx, by + 20.);
    let saved = ui.controls.serialize_fields();
    let copy = Controls::default();
    copy.deserialize_fields(&saved);
    assert!(copy.design.read().lfos[0].points[1].bend > 0.);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Right),
        nx,
        ny + 10.,
    );
    assert_eq!(ui.controls.design.read().lfos[0].count, 5);
    for s in 0..SOURCES.len() {
        let r = source(s);
        ui.input(&mut ev, &down, r.0 + 12., r.1 + 12.);
        for i in 0..4 {
            let (x, y, _, _) = morph(i);
            ui.input(
                &mut ev,
                &WindowEvent::MouseMove(x + 10., y + 10.),
                x + 10.,
                y + 10.,
            );
            assert_eq!(ui.preview(), Some(Preview::Scene(s, i, None)));
        }
        ui.input(&mut ev, &up, 0., 0.);
        assert_eq!(ui.preview(), None);
    }
}

#[test]
fn wavetable_pencil_commits_on_release_and_cancels_on_escape() {
    let mut ui = view();
    ui.page = Page::Sources(2);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let (x, y, w, h) = DRAWING;
    let (x1, y1) = (x + w * 0.002, y + h * 0.24);
    let (x2, y2) = (x + w * 0.98, y + h * 0.78);
    for cancel in [true, false] {
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x1, y1);
        ui.input(&mut ev, &WindowEvent::MouseMove(x2, y2), x2, y2);
        assert!(ui.controls.library.read().tables[2].is_none());
        if cancel {
            ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), x2, y2);
        }
        ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x2, y2);
        assert_eq!(ui.controls.library.read().tables[2].is_none(), cancel);
    }
    let saved = ui.controls.serialize_fields();
    let c = Controls::default();
    c.deserialize_fields(&saved);
    let library = c.library.read();
    let frame = &library.tables[2].as_ref().unwrap().drawing.cycles[0];
    assert!(frame[12] > 0.35 && frame[960] < -0.25);
}

#[test]
fn second_plot_edits_only_its_own_parameters_and_accepts_modulation() {
    let mut ui = view();
    ui.page = Page::Filters;
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            if let RawParamEvent::SetParameterNormalized(ptr, n) = e {
                observed.borrow_mut().push((*ptr, *n));
            }
        })
    });
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        let down = WindowEvent::MouseDown(MouseButton::Left);
        let up = WindowEvent::MouseUp(MouseButton::Left);
        let (x, y, w, h) = filter_plot(1);
        let (x, y) = (x + 0.25 * w, y + 0.25 * h);
        ui.input(&mut ev, &down, x, y);
        ui.input(&mut ev, &up, x, y);
        let r = source(6);
        ui.input(&mut ev, &down, r.0 + 8., r.1 + 8.);
        ui.input(&mut ev, &up, x, y);
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert_eq!(
        changes.borrow().as_slice(),
        &[
            (ui.controls.live[CHANNEL[CUT2]].knob.as_ptr(), 0.25),
            (ui.controls.live[CHANNEL[RES2]].knob.as_ptr(), 0.75),
            (
                ui.controls.live[CHANNEL[CUT2]].routes[6].amount.as_ptr(),
                0.6
            )
        ]
    );
}

#[test]
fn matrix_eq_navigation_follows_rack_order_and_preserves_the_selected_cell() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let eq = crate::effects::EQ;
    let mut order = ui.controls.design.read().order;
    let slot = order.ids().iter().position(|&unit| unit == eq).unwrap();
    order.move_to(slot, 0);
    ui.controls.design.write().order = order;
    let before = ui.sound();
    ui.open_page(Page::Effects);
    tap(&mut ui, &mut ev, chain_item(0));
    assert_eq!(ui.page, Page::Effects);
    assert!(ui.eq_expanded);
    tap(&mut ui, &mut ev, chain_item(1));
    assert!(!ui.eq_expanded);
    assert_eq!(ui.highlight.unwrap().0, insert_row(1));

    let gain = effect(eq) + 2;
    let key = Value::Depth(1, gain);
    ui.open_page(Page::Matrix);
    ui.matrix.select(key);
    let first = ui.matrix.first();
    tap(
        &mut ui,
        &mut ev,
        matrix_link(SLOTS.len() + matrix_index(gain) - first),
    );
    assert_eq!(ui.page, Page::Effects);
    assert!(ui.eq_expanded);
    assert_eq!(ui.highlight.unwrap().0, insert_control(EQ_ROW, 2));
    tap(&mut ui, &mut ev, tab(Page::Matrix.section_index().unwrap()));
    assert_eq!(ui.page, Page::Matrix);
    assert_eq!(ui.matrix.first(), first);
    assert_eq!(ui.matrix.selected(), key);
    let effects = tab(Page::Effects.section_index().unwrap());
    tap(&mut ui, &mut ev, effects);
    assert!(ui.eq_expanded);
    tap(&mut ui, &mut ev, effects);
    assert!(!ui.eq_expanded);
    assert_eq!(ui.sound(), before);
    assert_eq!(ui.controls.design.read().order, order);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn effect_drop_moves_insert_and_its_modulation_destinations() {
    let mut ui = view();
    ui.page = Page::Effects;
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let moves = Rc::new(RefCell::new(Vec::new()));
    let observed = moves.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            if let RawParamEvent::SetParameterNormalized(ptr, n) = e {
                observed.borrow_mut().push((*ptr, *n));
            }
        });
    });
    let y = insert_row(5).1 + 24.;
    let start = insert_row(0).1 + 24.;
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        let down = WindowEvent::MouseDown(MouseButton::Left);
        let up = WindowEvent::MouseUp(MouseButton::Left);
        ui.input(&mut ev, &down, 90., start);
        ui.input(&mut ev, &up, 90., y);
        assert_eq!(
            ui.controls.design.read().order.ids(),
            [1, 2, 3, 4, 5, 0, 6, 7, 8, 9]
        );
        ui.input(&mut ev, &down, 90., y);
        ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 90., y);
        ui.input(&mut ev, &up, 90., start);
        assert_eq!(ui.controls.design.read().order.ids()[5], 0);
        ui.input(&mut ev, &down, 56., y);
        ui.input(&mut ev, &up, 56., y);
        let (x, y, _, _) = insert_control(5, 5);
        let r = source(5);
        ui.input(&mut ev, &down, r.0 + 8., r.1 + 8.);
        ui.input(&mut ev, &up, x + 24., y + 18.);
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let changes = moves.borrow();
    assert!(changes.contains(&(ui.controls.live[CHANNEL[FX + 6]].knob.as_ptr(), 1.)));
    assert!(changes.contains(&(
        ui.controls.live[CHANNEL[FX + 5]].routes[5].amount.as_ptr(),
        0.6
    )));
    let restored = Controls::default();
    restored.deserialize_fields(&ui.controls.serialize_fields());
    assert_eq!(
        restored.design.read().order.ids(),
        [1, 2, 3, 4, 5, 0, 6, 7, 8, 9]
    );
}

#[test]
fn undo_groups_draws_and_restores_modes_and_presets() {
    use crate::performance::Mode;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let click = |u: &mut Surface, cx: &mut EventContext, r: Rect| {
        u.input(
            cx,
            &WindowEvent::MouseDown(MouseButton::Left),
            r.0 + 10.,
            r.1 + 10.,
        );
        u.input(
            cx,
            &WindowEvent::MouseUp(MouseButton::Left),
            r.0 + 10.,
            r.1 + 10.,
        );
    };
    ui.page = Page::Settings;
    click(&mut ui, &mut ev, MODES_ROW[2]);
    assert_eq!(ui.controls.setup.read().mode, Mode::Legato);
    click(&mut ui, &mut ev, UNDO);
    assert_eq!(ui.controls.setup.read().mode, Mode::Poly);
    click(&mut ui, &mut ev, REDO);
    assert_eq!(ui.controls.setup.read().mode, Mode::Legato);
    ui.page = Page::Library;
    ui.browser.refresh_in(None);
    let expected = ui.browser.entries[3].name.clone();
    click(&mut ui, &mut ev, preset_row(3));
    assert_eq!(ui.controls.setup.read().name, expected);
    click(&mut ui, &mut ev, UNDO);
    assert_eq!(ui.controls.setup.read().name, "Initial sound");
    ui.page = Page::Sources(1);
    let (x, y, _, _) = DRAWING;
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        x + 4.,
        y + 6.,
    );
    for i in 1..24 {
        ui.input(
            &mut ev,
            &WindowEvent::MouseMove(x, y),
            x + 4. + i as f32,
            y + 20.,
        );
    }
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        x + 30.,
        y + 20.,
    );
    assert!(ui.controls.library.read().tables[1].is_some());
    assert!(ui.history.redo.is_empty());
    click(&mut ui, &mut ev, UNDO);
    assert!(ui.controls.library.read().tables[1].is_none());
    click(&mut ui, &mut ev, REDO);
    assert!(ui.controls.library.read().tables[1].is_some());
}

#[test]
fn analyzer_measures_antiphase_audio_and_wraps() {
    let mut t = scope::Trace::default();
    for i in 0..scope::SIZE + 1000 {
        let x = 0.5 * (i as f32 * std::f32::consts::TAU * 32. / scope::SIZE as f32).sin();
        t.push([x, -x]);
    }
    let mut analysis = scope::Analyzer::default();
    analysis.trace = t.clone();
    analysis.analyze();
    let bins = analysis.levels;
    assert!((bins[32] + 6.02).abs() < 0.01);
    assert_eq!(
        bins.iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0,
        32
    );
    assert!(t.wave(48000.).iter().any(|s| s[0] > 0.45 && s[1] < -0.45));
}

#[test]
fn active_route_drop_mute_and_undo_preserve_destination() {
    let mut ui = view();
    ui.page = Page::Active;
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let down = WindowEvent::MouseDown(MouseButton::Left);
    let up = WindowEvent::MouseUp(MouseButton::Left);
    let (x, y, _, _) = source(17);
    ui.input(&mut ev, &down, x + 10., y + 10.);
    ui.input(&mut ev, &up, 545., 160.);
    assert_eq!(ui.controls.design.read().modifiers.get(0, POS_A), 18);
    ui.input(&mut ev, &down, 680., 160.);
    ui.input(&mut ev, &up, 680., 160.);
    assert_eq!(
        ui.controls.design.read().modifiers.get(0, POS_A),
        18 | crate::modulation::MUTE
    );
    ui.input(&mut ev, &down, UNDO.0 + 3., UNDO.1 + 3.);
    assert_eq!(ui.controls.design.read().modifiers.get(0, POS_A), 18);
    assert_eq!(ui.sound().depth[0][POS_A], 0.16);
}

#[test]
fn spectral_tools_commit_undo_and_transfer_between_oscillators() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Sources(0);
    let mut click = |ui: &mut Surface, tool: TableTool| {
        let (_, r) = TABLE_TOOLS.iter().find(|(t, _)| *t == tool).unwrap();
        let (x, y) = (r.0 + 8., r.1 + 8.);
        assert_eq!(ui.hit_at(x, y), Some(Hit::Wavetable(tool)));
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
        ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
        match tool {
            TableTool::Transform => choose(ui, &mut ev, 1),
            TableTool::Band => choose(ui, &mut ev, 7),
            _ => (),
        }
    };
    click(&mut ui, TableTool::Copy);
    ui.page = Page::Sources(1);
    click(&mut ui, TableTool::Paste);
    let source = ui.table_drawing(0);
    assert_eq!(source.cycles[0], ui.table_drawing(1).cycles[0]);
    click(&mut ui, TableTool::Transform);
    click(&mut ui, TableTool::Tween);
    click(&mut ui, TableTool::Bake);
    click(&mut ui, TableTool::Phase);
    click(&mut ui, TableTool::Levels);
    click(&mut ui, TableTool::Band);
    assert_eq!(
        ui.assets
            .coordinate(DRAWING.0 + DRAWING.2, DRAWING.1 + 5.)
            .0,
        256
    );
    let before = ui.table_drawing(1);
    assert_eq!(before.transform, crate::spectrum::Transform::Shift);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        DRAWING.0 + DRAWING.2 - 6.,
        DRAWING.1 + 18.,
    );
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        DRAWING.0 + DRAWING.2 - 6.,
        DRAWING.1 + 18.,
    );
    let after = ui.table_drawing(1);
    assert_ne!(before.cycles, after.cycles);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.table_drawing(1).cycles, before.cycles);
    ui.history_step(&mut ev, true);
    assert_eq!(ui.table_drawing(1).cycles, after.cycles);
}

#[test]
fn studio_records_edits_and_restores_controls() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let mut drag = |ui: &mut Surface, r: Rect, n: usize| {
        let x = r.0 + 8.;
        let y = r.1 + 8.;
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
        for j in 1..=n {
            let px = x + 780. * j as f32 / n as f32;
            ui.input(&mut ev, &WindowEvent::MouseMove(px, y), px, y + 70.);
        }
        ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
    };
    ui.page = Page::Filters;
    drag(&mut ui, FILTER_FM, 0);
    assert!(ui.controls.design.read().filter_fm);
    ui.page = Page::Oscillators;
    drag(&mut ui, CAPTURE, 0);
    assert!(ui.controls.library.read().snapshot(BASE).is_some());
    drag(&mut ui, panel_button(0), 0);
    drag(&mut ui, ORBIT_GRAPH, 60);
    assert!(!ui.record_path);
    assert!((16..=32).contains(&ui.controls.design.read().pad.count));
    drag(&mut ui, UNDO, 0);
    assert_eq!(ui.controls.design.read().pad.count, 0);
    drag(&mut ui, REDO, 0);
    assert!(ui.controls.design.read().pad.count > 0);
    ui.page = Page::Motion(11);
    drag(&mut ui, GENERATOR_GRAPH, 16);
    assert_eq!(ui.controls.design.read().generators[0].mode, 1);
    drag(&mut ui, gen_button(4), 0);
    assert!(ui.expression.is_some());
    for ch in "tri(t)*v".chars() {
        ui.input(&mut ev, &WindowEvent::CharInput(ch), 0., 0.);
    }
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Enter, None), 0., 0.);
    assert!(ui.expression.is_none());
    assert_eq!(
        ui.controls.design.read().generators[0].formula.text(),
        "tri(t)*v"
    );
    ui.history_step(&mut ev, false);
    assert_eq!(ui.controls.design.read().generators[0].mode, 1);
}

#[test]
fn switching_envelopes_and_route_timing_does_not_change_depth() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let mut click = |ui: &mut Surface, r: Rect| {
        let x = r.0 + 10.;
        let y = r.1 + 10.;
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
        ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
        if ui.menu.is_some() {
            choose(ui, &mut ev, usize::from(ui.page == Page::Active));
        }
    };
    ui.page = Page::Motion(17);
    click(&mut ui, source_link(19).unwrap());
    assert_eq!(
        ui.hit_at(curve(4).0 + 12., curve(4).1 + 20.),
        Some(Hit::Curve(6))
    );
    click(&mut ui, marker(6, false));
    assert_eq!(ui.controls.design.read().curves.hold, [0, 0, 1, 0]);
    ui.page = Page::Active;
    click(&mut ui, (423., 76., 128., 30.));
    click(&mut ui, (334., 145., 113., 34.));
    click(&mut ui, (570., 145., 96., 34.));
    let opts = ui.controls.design.read().timing.0[0];
    assert_eq!(
        (opts.key, opts.ms(), opts.levels()),
        (crate::timing::id(0, POS_A), 1, 2)
    );
    assert_eq!(ui.sound().depth[0][POS_A], 0.16);
    click(&mut ui, UNDO);
    assert_eq!(ui.controls.design.read().timing.0[0].levels(), 0);
}

#[test]
fn solo_field_edits_are_local_undoable_and_temporary() {
    let mut ui = view();
    let controls = ui.controls.clone();
    let live = controls.working();
    let bank = controls.bank.read().clone();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let mut click = |ui: &mut Surface, r: Rect| {
        let x = r.0 + r.2 / 2.;
        let y = r.1 + r.3 / 2.;
        for e in [
            WindowEvent::MouseDown(MouseButton::Left),
            WindowEvent::MouseUp(MouseButton::Left),
        ] {
            ui.input(&mut ev, &e, x, y);
        }
    };
    let (x, y, w, h) = full_arm(3);
    ui.controls.bank.write().slots[3] = None;
    assert_eq!(ui.hit_at(x + w / 2., y + h / 2.), Some(Hit::Arm(3)));
    click(&mut ui, solo(1));
    assert_eq!(controls.solo(), Some(1));
    assert_eq!(ui.sound(), bank.overlay(1, &bank.base));
    let mut pan = (0., 0., 0., 0.);
    ui.page = Page::Sources(0);
    knobs(ui.page, |k, r, _| {
        if k == 3 {
            pan = r
        }
    });
    click(&mut ui, (pan.0 + pan.2 - 11., pan.1, 4., pan.3));
    assert!(ui.sound().knobs[3] > 0.96);
    assert_eq!(controls.working(), live);
    assert_eq!(controls.bank.read().base, bank.base);
    assert_eq!(
        controls.bank.read().overlay(0, &bank.base),
        bank.overlay(0, &bank.base)
    );
    click(&mut ui, UNDO);
    assert_eq!(ui.sound(), bank.overlay(1, &bank.base));
    click(&mut ui, REDO);
    assert!(ui.sound().knobs[3] > 0.96);
    click(&mut ui, solo(1));
    assert_eq!(controls.solo(), None);
    assert_eq!(ui.sound(), live);
    click(&mut ui, solo(0));
    drop(ui);
    assert_eq!(controls.solo(), None);
}

#[test]
fn solo_snapshots_detach_from_base_and_live() {
    let mut ui = view();
    let c = ui.controls.clone();
    let original = *c.design.read();
    {
        let mut lib = c.library.write();
        lib.capture = true;
        lib.store(0, &original);
    }
    c.set_solo(Some(0));
    c.edit_curve(0).stereo = 3;
    c.edit_curves().rates[3] = 0.732;
    c.edit_order().move_to(0, 2);
    ui.publish_table(0, crate::assets::Drawing::factory(1))
        .unwrap();
    assert_eq!(c.view_design().lfos[0].stereo, 3);
    assert_eq!(c.view_design().curves.rates[3], 0.732);
    assert!(c.view_design().order != original.order);
    assert!(c.view_library().tables[0].is_some());
    for slot in [Some(1), None] {
        c.set_solo(slot);
        assert!(c.view_design() == original);
        assert!(c.view_library().tables[0].is_none());
    }
    c.set_solo(Some(0));
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    for e in [
        WindowEvent::MouseDown(MouseButton::Left),
        WindowEvent::MouseUp(MouseButton::Left),
    ] {
        ui.input(&mut ev, &e, SET_BASE.0 + 5., SET_BASE.1 + 5.);
    }
    assert_eq!(c.solo(), None);
    assert!(c.library.read().snapshot(BASE).unwrap().tables[0].is_some());
    assert!(c.library.read().tables[0].is_none());
    c.set_solo(Some(0));
    c.bank.write().slots[0] = None;
    assert_eq!(ui.sound(), c.working());
    assert_eq!(c.solo(), None);
}

#[test]
fn solo_graph_drag_and_depth_edits_keep_their_own_undo_steps() {
    let mut ui = view();
    ui.page = Page::Paths;
    ui.controls.set_solo(Some(0));
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let original = ui.sound();
    let (x, y) = plots::envelope_nodes(&original.knobs, ATTACK, ENV_PLOT)[1];
    assert_eq!(ui.hit_at(x, y), Some(Hit::EnvPoint(ATTACK, 1)));
    let down = WindowEvent::MouseDown(MouseButton::Left);
    let up = WindowEvent::MouseUp(MouseButton::Left);
    ui.input(&mut ev, &down, x, y);
    ui.input(
        &mut ev,
        &WindowEvent::MouseMove(x - 16., y + 8.),
        x - 16.,
        y + 8.,
    );
    ui.input(&mut ev, &up, x - 16., y + 8.);
    let edited = ui.sound();
    assert!(edited.knobs[DECAY] < original.knobs[DECAY]);
    assert!(edited.knobs[SUSTAIN] < original.knobs[SUSTAIN]);
    assert_eq!(edited.changes(&original).count(), 2);
    ui.selected = Some(19);
    let mut pan = (0., 0.);
    ui.page = Page::Sources(0);
    knobs(ui.page, |key, r, _| {
        if key == 3 {
            pan = (r.0 + r.2 / 2., r.1 + 40.);
        }
    });
    let (x, y) = pan;
    ui.input(&mut ev, &down, x, y);
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y - 30.), x, y - 30.);
    ui.input(&mut ev, &up, x, y - 30.);
    assert!(ui.sound().depth[19][3] > 0.3);
    assert_eq!(ui.sound().knobs[3], edited.knobs[3]);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), edited);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), original);
}

#[test]
fn compact_navigation_and_destination_picker_are_non_destructive() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let click = |ui: &mut Surface, ev: &mut EventContext, r: Rect| {
        for event in [
            WindowEvent::MouseDown(MouseButton::Left),
            WindowEvent::MouseUp(MouseButton::Left),
        ] {
            ui.input(ev, &event, r.0 + r.2 / 2., r.1 + r.3 / 2.);
        }
    };
    let start = ui.sound();
    for (i, (page, _)) in TABS.into_iter().enumerate() {
        click(&mut ui, &mut ev, tab(i));
        assert_eq!(ui.page, page);
    }
    let previous = ui.page;
    click(&mut ui, &mut ev, PRESET);
    assert_eq!(ui.page, Page::Library);
    click(&mut ui, &mut ev, PRESET);
    assert_eq!(ui.page, previous);
    assert_eq!(ui.slide.unwrap().0, Page::Library);
    click(
        &mut ui,
        &mut ev,
        tab(TABS.iter().position(|e| e.0 == Page::Active).unwrap()),
    );
    for i in [1, 0, 1] {
        click(&mut ui, &mut ev, editor_tab(Page::Active, i));
        assert_eq!(ui.page, Page::Active.editors()[i].0);
    }
    for (i, &(start, _)) in GROUPS.iter().enumerate() {
        click(&mut ui, &mut ev, GROUP_MENU);
        assert!(ui.group_menu);
        click(&mut ui, &mut ev, group_tab(i));
        assert!(!ui.group_menu);
        assert_eq!(ui.page, Page::Matrix);
        assert_eq!(
            ui.matrix.first(),
            (SLOTS.len() + start).min(MATRIX_TOTAL - MATRIX_ROWS)
        );
        assert_eq!(ui.matrix.group(), i);
        assert_eq!(ui.matrix.selected(), Value::Depth(0, MATRIX_KEYS[start]));
    }
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -20.), 349., 180.);
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), 349., 180.);
    assert_eq!(ui.matrix.first(), MATRIX_TOTAL - MATRIX_ROWS - 1);
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -2.), 349., 180.);
    assert_eq!(ui.matrix.first(), MATRIX_TOTAL - MATRIX_ROWS);
    click(&mut ui, &mut ev, GROUP_MENU);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert!(!ui.group_menu);
    click(&mut ui, &mut ev, GROUP_MENU);
    click(&mut ui, &mut ev, solo(0));
    assert!(!ui.group_menu);
    assert_eq!(ui.controls.solo(), None);
    assert!(ui.history.undo.is_empty());
    assert_eq!(ui.sound(), start);
}

#[test]
fn source_labels_and_tuning_fields_keep_separate_edit_and_route_targets() {
    let mut ui = view();
    for j in 0..4 {
        let (x, y, _, _) = source(9 + j);
        assert_eq!(ui.hit_at(x + 30., y + 14.), Some(Hit::Source(j + 9)));
        let (x, y, w, h) = macro_bar(j);
        assert_eq!(
            ui.hit_at(x + w / 2., y + h / 2.),
            Some(Hit::Value(Value::Macro(j)))
        );
    }
    for j in 0..2 {
        let (x, y, _, _) = source(7 + j);
        assert_eq!(ui.hit_at(x + 35., y + 12.), Some(Hit::Source(7 + j)));
        assert_eq!(
            ui.hit_at(x + 45., y + 28.),
            Some(Hit::Value(Value::Knob(RANDOM + j)))
        );
    }
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    let before = ui.sound();
    let mut positions = [(0., 0.); 2];
    ui.page = Page::Sources(0);
    knobs(ui.page, |k, r, _| {
        if matches!(k, 1 | 2) {
            positions[k - 1] = (r.0 + r.2 / 2., r.1 + 45.);
        }
    });
    let [(px, py), (fx, fy)] = positions;
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), px, py);
    assert!((pitch(ui.sound().knobs[1]) - pitch(before.knobs[1]) - 1.).abs() < 1e-4);
    assert_eq!(ui.sound().knobs[2], before.knobs[2]);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDoubleClick(MouseButton::Left),
        px,
        py,
    );
    assert_eq!(ui.sound(), before);
    let (x, y, _, _) = source(16);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        x + 24.,
        y + 15.,
    );
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), fx, fy);
    assert_eq!(ui.selected, Some(16));
    assert!(ui.sound().depth[16][2] > 0.);
    assert_eq!(ui.sound().knobs, before.knobs);
    assert_eq!(ui.sound().depth[16][1], before.depth[16][1]);
}

#[test]
fn sources_reserve_full_width_pan_fields_on_every_oscillator() {
    assert_eq!(RAIL_WIDTH, (234_f32 * 0.75).round());
    assert_eq!(MOD_STRIP.0 + MOD_STRIP.2 + 12., FRAME_STRIP.0 - 13.);
    for (osc, first) in POSITIONS.into_iter().enumerate() {
        let (_, pan) = view().locate(first + 3).unwrap();
        assert!(pan.2 >= 81., "pan width on row {osc}");
        let (x, w) = (engine_row(2).0, engine_row(2).2);
        let mut right = x;
        let mut found = 0;
        knobs(Page::Sources(osc), |key, r, _| {
            if !(first + 1..first + 5).contains(&key) {
                return;
            }
            assert!(r.0 >= right && r.0 + r.2 <= x + w);
            right = r.0 + r.2;
            found += 1;
            if key == first + 3 {
                assert!(r.2 >= 81., "oscillator {osc} lost its 69 px pan field");
                let field = fields::Field::new(key, r).unwrap();
                let mid = r.0 + r.2 * 0.5;
                assert_eq!(field.value(mid), 0.5);
                assert!(field.value(mid - 30.) > 0. && field.value(mid + 30.) < 1.);
            }
        });
        assert_eq!(found, 4);
    }
}

#[test]
fn inspector_slide_keeps_a_route_drag_and_replaces_the_source_hit_targets() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let (x, y, ..) = motion_bar(RANDOM);
    ui.input(
        &mut ev,
        &WindowEvent::MouseMove(x + 3., y + 5.),
        x + 3.,
        y + 5.,
    );
    assert_eq!(ui.inspector.target, Value::Knob(RANDOM));
    ui.page = Page::Matrix;
    tap(&mut ui, &mut ev, matrix(POS_A, 0));
    let (sx, sy, ..) = source(5);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        sx + 8.,
        sy + 8.,
    );
    let (x, y, ..) = rail_tab(true);
    ui.input(
        &mut ev,
        &WindowEvent::MouseMove(x + 9., y + 9.),
        x + 9.,
        y + 9.,
    );
    assert!(ui.inspector.open && ui.inspector.slide.is_some());
    assert_eq!(ui.inspector.target, Value::Knob(POS_A));
    assert!(!matches!(ui.hit_at(sx + 8., sy + 8.), Some(Hit::Source(_))));
    let key = Value::Depth(0, POS_A);
    let (via, _) = inspector::row(0, key, false)[1];
    assert_eq!(ui.hit_at(via.0 + 4., via.1 + 4.), Some(Hit::Via(key)));
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        via.0 + 4.,
        via.1 + 4.,
    );
    assert_eq!(ui.controls.design.read().modifiers.get(0, POS_A), 6);
    tap(&mut ui, &mut ev, rail_tab(false));
    assert_eq!(ui.hit_at(sx + 8., sy + 8.), Some(Hit::Source(5)));
    assert!(ui.inspector.pinned);
    assert_eq!(ui.history.undo.len(), 1);
}

#[test]
fn inline_paths_transfer_and_grain_controls_edit_the_intended_scene_values() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    let live = ui.controls.working();
    ui.page = Page::Paths;
    path_controls(|key, r| {
        if key == 175 {
            tap(&mut ui, &mut ev, r);
            choose(&mut ui, &mut ev, 2);
            assert_eq!(ui.sound().knobs[key], 0.75);
        } else if (178..=181).contains(&key) {
            let (x, y) = (r.0 + 25., r.1 + 20.);
            let before = ui.sound().knobs[key];
            ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
            ui.input(&mut ev, &WindowEvent::MouseMove(x, y - 17.), x, y - 17.);
            ui.input(
                &mut ev,
                &WindowEvent::MouseUp(MouseButton::Left),
                x,
                y - 17.,
            );
            assert!(ui.sound().knobs[key] > before);
            assert_eq!(ui.inspector.target, Value::Knob(key));
        }
    });
    ui.page = Page::Oscillators;
    let before = ui.sound();
    let (x, y, w, h) = TRANSFER;
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        x + w * 0.5,
        y + 0.2 * h,
    );
    let (mx, my) = (x + w * 0.625, y + 0.4 * h);
    ui.input(&mut ev, &WindowEvent::MouseMove(mx, my), mx, my);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), mx, my);
    assert!((ui.sound().knobs[SHAPE + 4] - 0.8).abs() < 1e-5);
    assert!((ui.sound().knobs[SHAPE + 5] - 0.6).abs() < 1e-5);
    assert_eq!(ui.history.undo.len(), 6);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), before);
    ui.controls.set_solo(Some(0));
    ui.controls.library.write().engines[0] = Kind::Sample;
    ui.controls.library.write().clips[0] = Some(Arc::new(crate::assets::Clip::strike()));
    ui.page = Page::Sources(0);
    let (x, y, w, h) = SAMPLE_WAVE;
    for (key, fraction, dy) in [
        (trim(0), 0.19, 10.),
        (trim(0) + 1, 0.86, 10.),
        (GRAIN + 1, 0.58, h - 10.),
    ] {
        tap(&mut ui, &mut ev, (x + w * fraction, y + dy, 0., 0.));
        assert!(
            (ui.sound().knobs[key] - fraction).abs() < 1e-5,
            "marker {key}"
        );
    }
    assert_eq!(live, ui.controls.working());
}

#[test]
fn drift_rows_edit_shared_spread_and_signed_depth_in_solo() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    let live = ui.controls.working();
    let drag = |ui: &mut Surface, ev: &mut EventContext, y: f32, dy: f32| {
        ui.input(ev, &WindowEvent::MouseDown(MouseButton::Left), 110., y);
        ui.input(ev, &WindowEvent::MouseMove(110., y + dy), 110., y + dy);
        ui.input(ev, &WindowEvent::MouseUp(MouseButton::Left), 110., y + dy);
    };
    for i in 0..5 {
        let key = crate::unison::row_key(0, i);
        let r = spread_row(i);
        ui.reveal(Value::Depth(0, key));
        assert_eq!(ui.page, Page::Unison(0));
        assert_eq!(ui.highlight.unwrap().0, r);
        let y = r.1 + r.3 * 0.5;
        let before = ui.sound();
        drag(&mut ui, &mut ev, y, -24.);
        assert!(ui.sound().knobs[key] > before.knobs[key]);
        assert_eq!(ui.history.undo.len(), 1);
        ui.history_step(&mut ev, false);
        assert_eq!(ui.sound(), before);
    }
    let key = crate::unison::row_key(0, 3);
    let y = spread_row(3).1 + 22.;
    let amount = ui.sound().knobs[key];
    let (x, top, _, _) = source(1);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        x + 15.,
        top + 10.,
    );
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), 110., y);
    assert!(ui.sound().depth[1][key] > 0.);
    ui.toggle_depth(None);
    ui.toggle_depth(Some(Hit::Source(1)));
    drag(&mut ui, &mut ev, y, 52.);
    assert!(ui.sound().depth[1][key] < 0.);
    assert_eq!(ui.sound().knobs[key], amount);
    assert_eq!(ui.controls.working(), live);
}

#[test]
fn body_navigation_works_during_solo() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    ui.page = Page::Paths;
    tap(&mut ui, &mut ev, BODY_LINK);
    assert_eq!(ui.page, Page::Body);
    tap(&mut ui, &mut ev, BODY_BACK);
    assert_eq!(ui.page, Page::Paths);
}

#[test]
fn single_line_scene_actions_keep_cue_save_and_morph_separate() {
    let mut ui = view();
    for i in 0..4 {
        let (x, y, w, h) = row(i);
        let cy = y + h / 2.;
        for (pos, target) in [
            (x + 40., Hit::Cue(FIRST + i)),
            (arm(i).0 + 13., Hit::Arm(i)),
            (solo(i).0 + 13., Hit::Solo(i)),
            (morph(i).0 + 12., Hit::Value(Value::Morph(i))),
            (x + w - 29., Hit::Value(Value::Morph(i))),
        ] {
            assert_eq!(ui.hit_at(pos, cy - 5.), Some(target));
        }
        ui.armed = Some(i);
        assert_eq!(ui.hit_at(solo(i).0 + 13., cy), Some(Hit::Arm(i)));
        assert_eq!(ui.hit_at(x + 40., cy - 5.), Some(Hit::Cue(FIRST + i)));
        ui.armed = None;
    }
    for i in 0..SLOTS.len() {
        ui.controls.bank.write().slots[i] = None;
        let (x, y, w, h) = row(i);
        for pos in [x + 15., x + w - 29.] {
            assert_eq!(ui.hit_at(pos, y + h / 2.), Some(Hit::Arm(i)));
        }
    }
}

#[test]
fn left_sources_and_signal_path_links_work_across_the_compact_pages() {
    use crate::performance::Takeover;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    for (page, _) in TABS {
        ui.page = page;
        for s in 0..SOURCES.len() {
            let (x, y, w, h) = source(s);
            assert!(x >= MOD_STRIP.0 && x + w <= MOD_STRIP.0 + MOD_STRIP.2);
            assert!(y >= MOD_STRIP.1 && y + h <= MOD_STRIP.1 + MOD_STRIP.3);
            assert_eq!(
                ui.hit_at(x + 12., y + 10.),
                Some(Hit::Source(s)),
                "{page:?}"
            );
        }
    }
    ui.page = Page::Filters;
    tap(&mut ui, &mut ev, FILTER_RATES);
    assert_eq!(ui.page, Page::Paths);
    for link in [path_filter(0), path_filter(1), path_filter(2), PATH_SERIAL] {
        ui.page = Page::Paths;
        tap(&mut ui, &mut ev, link);
        assert_eq!(ui.page, Page::Filters);
    }
    for drive in FILTER_DRIVES.into_iter().chain([AMP]) {
        ui.reveal(Value::Knob(drive));
        assert_eq!(
            ui.page,
            if drive == AMP {
                Page::Paths
            } else {
                Page::Filters
            }
        );
        assert_eq!(ui.inspector.target, Value::Knob(drive));
    }
    ui.page = Page::Motion(0);
    tap(&mut ui, &mut ev, source_link(15).unwrap());
    assert_eq!(ui.page, Page::Motion(15));
    ui.page = Page::Paths;
    tap(&mut ui, &mut ev, path_preview(2));
    assert_eq!(ui.page, Page::Oscillators);
    assert_eq!(ui.highlight.unwrap().0, osc_column(2));
    assert!(ui.history.undo.is_empty());
    ui.page = Page::Settings;
    ui.controls.setup.write().zone = crate::performance::Zone::Lower;
    tap(&mut ui, &mut ev, TAKEOVER);
    let r = ui.menu.as_ref().unwrap().item(2);
    ui.input(
        &mut ev,
        &WindowEvent::MouseMove(r.0 + 8., r.1 + 8.),
        r.0 + 8.,
        r.1 + 8.,
    );
    assert!(ui.hovered().is_none());
    assert!(ui.hit_at(OUTPUT.0 + 10., OUTPUT.1 + 8.).is_none());
    choose(&mut ui, &mut ev, 2);
    assert_eq!(ui.controls.setup.read().takeover, Takeover::OnRelease);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.controls.setup.read().takeover, Takeover::Follow);
}

#[test]
fn frame_strip_scrubs_across_all_frames_without_changing_playback_or_undo() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, tab(0));
    tap(&mut ui, &mut ev, osc_edit(2));
    assert_eq!(ui.page, Page::Sources(2));
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert_eq!(ui.page, Page::Oscillators);
    tap(&mut ui, &mut ev, osc_edit(2));
    tap(&mut ui, &mut ev, FRAME_DUPLICATE);
    assert_eq!(ui.frame_count(2), 6);
    assert_eq!(ui.assets.frame, 1);
    tap(&mut ui, &mut ev, FRAME_DELETE);
    assert_eq!(ui.frame_count(2), 5);
    for _ in 0..5 {
        tap(&mut ui, &mut ev, FRAME_DUPLICATE);
    }
    let position = ui.sound().knobs[POS_C];
    let edits = ui.history.undo.len();
    let (left, top, width, _) = FRAME_STRIP;
    let y = top + 10.;
    let right = left + width - 1.;
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        left + 8.,
        y,
    );
    assert_eq!(ui.assets.frame, 0);
    ui.input(&mut ev, &WindowEvent::MouseMove(right, y), right, y);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), right, y);
    assert_eq!(ui.assets.frame, 9);
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), right, y);
    assert_eq!(ui.assets.frame, 8);
    assert_eq!(ui.history.undo.len(), edits);
    assert_eq!(ui.sound().knobs[POS_C], position);
    let (start, span) = frame_span(10);
    ui.controls.set_solo(Some(0));
    tap(
        &mut ui,
        &mut ev,
        (start + span * 0.7 - 1., FRAME_POSITION.1 + 4., 2., 8.),
    );
    assert!((ui.sound().knobs[POS_C] - 0.7).abs() < 0.001);
    assert_eq!(ui.assets.frame, 8);
    assert_eq!(ui.history.undo.len(), edits + 1);
}

#[test]
fn frame_position_emits_the_original_host_parameter_and_depth_gestures() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            let entry = match e {
                RawParamEvent::BeginSetParameter(p) => (*p, 0),
                RawParamEvent::SetParameterNormalized(p, _) => (*p, 1),
                RawParamEvent::EndSetParameter(p) => (*p, 2),
                _ => return,
            };
            observed.borrow_mut().push(entry);
        })
    });
    ui.open_page(Page::Sources(1));
    let (x, y, w, h) = FRAME_POSITION;
    let px = x + w * 0.3;
    let py = y + h * 0.5;
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        tap(&mut ui, &mut ev, (px, py, 0., 0.));
        let (sx, sy, _, _) = source(20);
        ui.input(
            &mut ev,
            &WindowEvent::MouseDown(MouseButton::Left),
            sx + 12.,
            sy + 10.,
        );
        ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), px, py);
        assert_eq!(ui.selected, Some(20));
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), px, py);
        ui.input(&mut ev, &WindowEvent::MouseMove(px, py - 21.), px, py - 21.);
        ui.input(
            &mut ev,
            &WindowEvent::MouseUp(MouseButton::Left),
            px,
            py - 21.,
        );
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let manual = ui.controls.live[CHANNEL[POS_B]].knob.as_ptr();
    let depth = ui.controls.live[CHANNEL[POS_B]].routes[20].amount.as_ptr();
    let events = changes.borrow();
    assert_eq!(events.len(), 9);
    for (i, &(ptr, step)) in events.iter().enumerate() {
        assert_eq!(ptr, if i < 3 { manual } else { depth });
        assert_eq!(step, i % 3);
    }
    assert_eq!(ui.history.undo.len(), 3);
}

#[test]
fn performance_owns_controller_learning_and_clear_is_undoable() {
    use std::sync::atomic::Ordering;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    for option in [
        LibraryControl::Target,
        LibraryControl::Learn,
        LibraryControl::Clear,
    ] {
        let (x, y, _, _) = library_option(option);
        assert!(!matches!(
            hit(Page::Library, None, x + 2., y + 2.),
            Some(Hit::LibraryOption(_))
        ));
        assert_eq!(
            hit(Page::Settings, None, x + 2., y + 2.),
            Some(Hit::LibraryOption(option))
        );
    }
    ui.open_page(Page::Settings);
    tap(&mut ui, &mut ev, library_option(LibraryControl::Target));
    choose(&mut ui, &mut ev, 7);
    tap(&mut ui, &mut ev, library_option(LibraryControl::Learn));
    assert_eq!(ui.monitor.learn.load(Ordering::Relaxed), 8);
    assert!(ui.history.undo.is_empty());
    ui.controls.design.write().midi[7] = 74;
    tap(&mut ui, &mut ev, library_option(LibraryControl::Clear));
    assert_eq!(ui.monitor.learn.load(Ordering::Relaxed), 0);
    assert_eq!(ui.controls.design.read().midi[7], 0);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.controls.design.read().midi[7], 74);
}

#[test]
fn presets_and_route_lists_scroll_independently_and_eco_survives_recall() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, ECO);
    assert!(ui.controls.design.read().eco);
    tap(&mut ui, &mut ev, PRESET);
    ui.browser.refresh_in(None);
    assert_eq!(ui.browser.load_parts, LOAD_ALL);
    // Toggle off Oscillators chip (bit 0)
    tap(&mut ui, &mut ev, load_part_chip(0));
    assert_eq!(ui.browser.load_parts, LOAD_ALL & !1);
    // Right-click solo Effects chip (bit 3)
    let r = load_part_chip(3);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Right),
        r.0 + 4.,
        r.1 + 4.,
    );
    assert_eq!(ui.browser.load_parts, 1 << 3);
    // Click All chip to restore all 6 parts
    tap(&mut ui, &mut ev, LOAD_ALL_CHIP);
    assert_eq!(ui.browser.load_parts, LOAD_ALL);
    // Wheel scroll unified list
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -3.), 600., 300.);
    assert_eq!(ui.browser.first, 3);
    // Drag scrollbar thumb to bottom of unified list
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        858.,
        160.,
    );
    ui.input(&mut ev, &WindowEvent::MouseMove(858., 599.), 858., 599.);
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        858.,
        599.,
    );
    let expected_first = ui.browser.entries.len() - PRESET_ROWS;
    assert_eq!(ui.browser.first, expected_first);
    assert!(ui.history.undo.is_empty());
    let last_name = ui.browser.entries.last().unwrap().name.clone();
    tap(&mut ui, &mut ev, preset_row(PRESET_ROWS - 1));
    assert_eq!(ui.controls.setup.read().name, last_name);
    assert!(ui.controls.design.read().eco);
    tap(&mut ui, &mut ev, ECO);
    ui.history_step(&mut ev, false);
    assert!(!ui.controls.design.read().eco);

    let controls = Arc::get_mut(&mut ui.controls).unwrap();
    for i in 0..12 {
        let amount = &mut controls.live[CHANNEL[i]].routes[0].amount;
        *amount = nih_plug::prelude::FloatParam::new(amount.name(), 0.2, amount.range());
    }
    ui.page = Page::Active;
    let keys = ui.active_keys(&ui.sound());
    let count = ui.history.undo.len();
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -2.), 402., 165.);
    assert_eq!(ui.hit_at(402., 165.), Some(Hit::Value(keys[2])));
    assert_eq!(ui.history.undo.len(), count);
}

#[test]
fn unified_preset_browser_merges_overwrites_filters_and_partial_loads() {
    use crate::program::{tag_mask, Program, SHIPPED};
    let folder = std::env::temp_dir().join(format!(
        "tableau-browser-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&folder).unwrap();

    // Seed a legacy index file to verify automatic migration
    let mut legacy = std::collections::BTreeMap::<std::path::PathBuf, (usize, bool)>::new();
    legacy.insert(folder.join("Custom User.tableau"), (2, true)); // Bass + Fav
    std::fs::write(
        folder.join(".tableau-index.json"),
        serde_json::to_vec(&legacy).unwrap(),
    )
    .unwrap();

    // Save a custom preset and an overwrite of a shipped preset
    {
        let mut custom = Program::shipped(0);
        custom.live.knobs[CUTOFF] = 0.81;
        custom.live.knobs[POS_A] = 0.12;
        custom.save(&folder, "Custom User").unwrap();
    }
    {
        let mut overwritten = Program::shipped(1);
        overwritten.live.knobs[CUTOFF] = 0.19;
        overwritten.save(&folder, SHIPPED[1].name).unwrap();
    }

    let mut ui = view();
    ui.browser.refresh_in(Some(&folder));
    // Unified count: 98 shipped + 1 custom (overwritten shipped shadows built-in)
    assert_eq!(ui.browser.total, SHIPPED.len() + 1);
    assert_eq!(
        ui.browser
            .entries
            .iter()
            .filter(|e| e.name == SHIPPED[1].name)
            .count(),
        1
    );
    let custom_entry = ui
        .browser
        .entries
        .iter()
        .find(|e| e.name == "Custom User")
        .unwrap();
    assert!(custom_entry.fav);
    assert_eq!(custom_entry.tags, tag_mask(&["Bass"]));

    // Filter Any vs All mode
    ui.browser.filter_tags = tag_mask(&["Pad", "Texture"]);
    ui.browser.match_all = false;
    ui.browser.refresh_in(Some(&folder));
    let any_count = ui.browser.entries.len();
    ui.browser.match_all = true;
    ui.browser.refresh_in(Some(&folder));
    let all_count = ui.browser.entries.len();
    assert!(all_count > 0 && all_count < any_count);

    // Favourites filter + search
    ui.browser.filter_tags = 0;
    ui.browser.fav_only = true;
    ui.browser.refresh_in(Some(&folder));
    assert_eq!(ui.browser.entries.len(), 1);
    assert_eq!(ui.browser.entries[0].name, "Custom User");

    ui.browser.fav_only = false;
    ui.browser.query = "acid diode".into();
    ui.browser.refresh_in(Some(&folder));
    assert_eq!(ui.browser.entries.len(), 1);
    assert_eq!(ui.browser.entries[0].name, "Acid diode");
    ui.browser.query.clear();

    // Toggling tag on a shipped preset persists in .tableau-index.json
    ui.browser.toggle_tag_in(Some(&folder), "Acid diode", 10); // Hybrid
    let (tags, _) = ui.browser.meta_for("Acid diode");
    assert!((tags & (1 << 10)) != 0);

    // Multi-part chip loading: Effects + Filters only updates CUTOFF and skips POS_A
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            if let RawParamEvent::SetParameterNormalized(ptr, n) = e {
                observed.borrow_mut().push((*ptr, *n));
            }
        })
    });
    let pos_a_ptr = ui.controls.live[CHANNEL[POS_A]].knob.as_ptr();
    let cutoff_ptr = ui.controls.live[CHANNEL[CUTOFF]].knob.as_ptr();
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        ui.page = Page::Library;
        ui.browser.load_parts = (1 << 1) | (1 << 3); // Filters + Effects
        ui.browser.refresh_in(Some(&folder));
        let pos = ui
            .browser
            .entries
            .iter()
            .position(|e| e.name == "Custom User")
            .unwrap();
        ui.browser.first = pos;
        tap(&mut ui, &mut ev, preset_row(0));
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let emitted = changes.borrow();
    assert!(!emitted.iter().any(|(p, _)| *p == pos_a_ptr));
    let cutoff_val = emitted
        .iter()
        .find(|(p, _)| *p == cutoff_ptr)
        .map(|(_, v)| *v);
    assert!(cutoff_val.is_some_and(|v| (v - 0.81).abs() < 1e-5));

    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn inspecting_parameter_and_scene_edits_the_shared_routes() {
    use crate::modulation::MUTE;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Matrix;
    let r = matrix(POS_A, 0);
    let (x, y) = (r.0 + 4., r.1 + 4.);
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
    assert_eq!(ui.inspector.target, Value::Knob(POS_A));
    tap(&mut ui, &mut ev, r);
    assert!(ui.inspector.pinned);
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y + 30.), x, y + 30.);
    let k = Value::Depth(0, POS_A);
    assert_eq!(ui.inspector_keys(), vec![k]);
    tap(&mut ui, &mut ev, rail_tab(true));
    assert!(ui.inspector.open);
    let [(depth, _), (via, _), (map, _), (mute, _), _] = inspector::row(0, k, false);
    assert_eq!(ui.hit_at(depth.0 + 30., depth.1 + 10.), Some(Hit::Value(k)));
    tap(&mut ui, &mut ev, mute);
    assert_eq!(ui.controls.design.read().modifiers.get(0, POS_A), MUTE);
    tap(&mut ui, &mut ev, via);
    choose(&mut ui, &mut ev, 19);
    assert_eq!(ui.controls.design.read().modifiers.get(0, POS_A), MUTE | 19);
    tap(&mut ui, &mut ev, map);
    choose(&mut ui, &mut ev, 3);
    assert_eq!(ui.controls.design.read().map(0, POS_A), 3);
    tap(&mut ui, &mut ev, inspector::TIMING);
    assert_eq!(
        ui.hit_at(depth.0 + 30., depth.1 + 10.),
        Some(Hit::TimingValue(k, 0))
    );
    tap(&mut ui, &mut ev, depth);
    choose(&mut ui, &mut ev, 5);
    assert_eq!(ui.controls.design.read().timing.0[0].ms(), 25);
    tap(&mut ui, &mut ev, inspector::TIMING);
    let d = &mut Arc::get_mut(&mut ui.controls).unwrap().connections[connection(3, 2)].depth;
    *d = nih_plug::prelude::FloatParam::new(d.name(), 0.4, d.range());
    tap(&mut ui, &mut ev, morph(2));
    assert_eq!(ui.inspector.target, Value::Morph(2));
    assert_eq!(ui.inspector_keys(), vec![Value::SceneDepth(3, 2)]);
    tap(&mut ui, &mut ev, map);
    choose(&mut ui, &mut ev, 2);
    assert_eq!(ui.controls.design.read().scene[3][2], 2);
    assert_eq!(ui.controls.design.read().map(0, POS_A), 3);
}

#[test]
fn eq_expansion_keeps_the_chain_and_parameter_targets_after_reordering() {
    use crate::effects::EQ;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Effects;
    ui.controls.edit_order().move_to(EQ, 1);
    let order = ui.controls.view_design().order;
    let sound = ui.sound();
    tap(&mut ui, &mut ev, insert_preview(1));
    assert_eq!(ui.page, Page::Effects);
    assert!(ui.eq_expanded && ui.slide.is_none());
    assert_eq!(ui.hit_at(90., 135.), None);
    for i in 0..STRIDE {
        let (x, y, w, h) = insert_control(EQ_ROW, i);
        assert_eq!(
            ui.hit_at(x + w * 0.5, y + h * 0.5),
            Some(Hit::Value(Value::Knob(effect(EQ) + i)))
        );
    }
    tap(&mut ui, &mut ev, chain_item(2));
    assert!(!ui.eq_expanded);
    assert_eq!(ui.highlight.unwrap().0, insert_row(2));
    tap(&mut ui, &mut ev, chain_item(1));
    assert!(ui.eq_expanded);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert!(!ui.eq_expanded);
    ui.reveal(Value::Depth(1, eq::BELL));
    assert!(ui.eq_expanded);
    assert_eq!(ui.highlight.unwrap().0, insert_control(EQ_ROW, 2));
    ui.reveal(Value::Depth(1, FX));
    assert!(!ui.eq_expanded);
    assert_eq!(ui.highlight.unwrap().0, insert_control(0, 0));
    assert_eq!(ui.sound(), sound);
    assert_eq!(ui.controls.view_design().order, order);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn eq_bell_drag_groups_frequency_and_gain_and_honours_solo() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Effects;
    tap(&mut ui, &mut ev, EQ_TOGGLE);
    ui.controls.set_solo(Some(1));
    let live = ui.controls.working();
    let before = ui.sound();
    let (x, y) = eq::point(eq::BELL, &before.knobs);
    assert_eq!(ui.hit_at(x, y), Some(Hit::EqPoint(eq::BELL)));
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    ui.input(
        &mut ev,
        &WindowEvent::MouseMove(x + 47., y - 28.),
        x + 47.,
        y - 28.,
    );
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        x + 47.,
        y - 28.,
    );
    for j in [eq::BELL - 1, eq::BELL] {
        assert!(ui.sound().knobs[j] > before.knobs[j]);
    }
    assert_eq!(ui.history.undo.len(), 1);
    assert_eq!(ui.controls.working(), live);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), before);
}

#[test]
fn pad_route_preview_and_commit_share_blend_and_undo() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(1));
    ui.page = Page::Filters;
    let before = ui.sound();
    let (sx, sy, _, _) = source(0);
    let (x, y, w, h) = core_pad(0);
    let (x, y) = (x + w * 0.5, y + h * 0.25);
    let axis = core_axes(0)[0];
    let blend = TONE + 1;
    assert_eq!(before.knobs[blend], 0.);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        sx + 12.,
        sy + 12.,
    );
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
    assert_eq!(ui.preview(), Some(Preview::Sound(0, axis, None)));
    let audition = ui.display_patch(&Frame::default());
    assert_eq!(audition.knobs[blend], 1.);
    assert_eq!(ui.sound(), before);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
    assert_eq!(ui.sound().knobs[blend], 1.);
    assert!((ui.sound().depth[0][axis] - audition.depth[0][axis]).abs() < 1e-6);
    assert_eq!(ui.history.undo.len(), 1);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), before);

    let mut modulated = before;
    modulated.depth[3][blend] = 0.5;
    modulated.knobs[axis] = 1.;
    modulated.preview_route(0, axis, None);
    assert_eq!(modulated.knobs[blend], 0.);
    assert!(modulated.depth[0][axis] < 0.);
    modulated.knobs[CURVE_Y] = 1.;
    modulated.preview_route(0, CURVE_Y, None);
    assert!(modulated.depth[0][CURVE_Y] < 0.);
}

#[test]
fn inline_shapers_edit_only_their_own_drive_and_route_both_axes() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    let before = ui.sound();
    for key in STAGES {
        let (page, (x, y, w, h)) = ui.locate(key).unwrap();
        ui.page = page;
        let (x, y) = (x + w / 2., y + h * 0.6);
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y - 15.), x, y - 15.);
        ui.input(
            &mut ev,
            &WindowEvent::MouseUp(MouseButton::Left),
            x,
            y - 15.,
        );
        assert!(ui.sound().knobs[key] > before.knobs[key], "{}", NAMES[key]);
        assert_eq!(ui.sound().changes(&before).count(), 1);
        ui.history_step(&mut ev, false);
        assert_eq!(ui.sound(), before);
        ui.selected = Some(1);
        let (pad_page, (x, y, w, h)) = ui.locate(key + 1).unwrap();
        assert_eq!(pad_page, page);
        for (i, axis) in [key + 1, curve_y(key)].into_iter().enumerate() {
            assert_eq!(
                events::destination(ui.hit_at(x + w / 2., y + h * (0.25 + 0.5 * i as f32))),
                Some(axis)
            );
        }
        ui.selected = None;
    }
    for (j, pos) in POSITIONS.into_iter().enumerate() {
        ui.page = Page::Oscillators;
        let (x, y, w, h) = osc_position(j);
        tap(&mut ui, &mut ev, (x + w / 2. - 1., y, 2., h));
        assert!((ui.sound().knobs[pos] - 0.5).abs() < 1e-5);
        ui.history_step(&mut ev, false);
        assert_eq!(ui.sound(), before);
    }
}

#[test]
fn pad_gestures_route_each_axis_and_edit_solo_as_one_gesture() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(1));
    let original = ui.sound();
    ui.page = Page::Oscillators;
    let mut rect = (0., 0., 0., 0.);
    knobs(Page::Oscillators, |key, r, _| {
        if key == DRIVE_A + 1 {
            rect = r;
        }
    });
    tap(&mut ui, &mut ev, rect);
    assert!((ui.sound().knobs[DRIVE_A + 1] - 0.5).abs() < 0.001);
    assert!(ui.sound().knobs[CURVE_Y] > 0.25);
    assert_eq!(ui.history.undo.len(), 1);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), original);
    ui.selected = Some(2);
    for (page, r, keys) in [
        (Page::Oscillators, rect, [DRIVE_A + 1, CURVE_Y]),
        (Page::Filters, core_pad(1), core_axes(1)),
        (Page::Filters, FILTER_BLEND, [BLEND_X, BLEND_Y]),
    ] {
        ui.page = page;
        for (index, k) in keys.into_iter().enumerate() {
            let y = r.1 + (index as f32 * 0.5 + 0.25) * r.3;
            assert_eq!(ui.hit_at(r.0 + 11., y), Some(Hit::Value(Value::Knob(k))));
        }
    }
    ui.selected = None;
    tap(&mut ui, &mut ev, ORDER_MENU);
    choose(&mut ui, &mut ev, 5);
    assert_eq!(ui.sound().knobs[CHAIN_ORDER], 1.);
    let (x, y, w, _) = FILTER_BLEND;
    tap(&mut ui, &mut ev, (x + w / 2. - 2., y, 4., 4.));
    assert_eq!(ui.sound().knobs[BLEND_Y], 1.);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound().knobs[BLEND_Y], original.knobs[BLEND_Y]);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), original);
    tap(&mut ui, &mut ev, core_rect(1, 3));
    choose(&mut ui, &mut ev, 9);
    assert_eq!(
        ui.sound().knobs[core_corners(1)[3]],
        9. / (crate::studio::CORES.len() - 1) as f32
    );
    tap(&mut ui, &mut ev, core_pad(1));
    tap(&mut ui, &mut ev, rail_tab(true));
    tap(&mut ui, &mut ev, inspector::axis_button(1));
    assert_eq!(ui.inspector.target, Value::Knob(core_axes(1)[1]));
    for k in core_axes(1) {
        assert!((ui.sound().knobs[k] - 0.5).abs() < 0.001);
    }
    ui.page = Page::Active;
    ui.matrix.select(Value::Depth(2, DESTINATIONS[N - 1]));
    tap(&mut ui, &mut ev, editor_tab(Page::Active, 1));
    assert_eq!(ui.page, Page::Matrix);
    assert_eq!(ui.matrix.first(), MATRIX_TOTAL - MATRIX_ROWS);
}

#[test]
fn oscillator_engine_choices_and_shortcuts_keep_scenes_structural() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let clip = Arc::new(crate::assets::Clip::strike());
    ui.controls.library.write().clips[1] = Some(clip.clone());
    ui.controls.set_solo(Some(0));
    tap(&mut ui, &mut ev, osc_engine(1));
    choose(&mut ui, &mut ev, Kind::Granular as usize);
    assert_eq!(ui.engines(), [Kind::Table, Kind::Granular, Kind::Table]);
    assert_eq!(ui.sound().knobs[grain(1)], 1.);
    tap(&mut ui, &mut ev, osc_edit(1));
    assert_eq!(ui.page, Page::Sources(1));
    tap(&mut ui, &mut ev, SOURCE_ENGINE);
    choose(&mut ui, &mut ev, Kind::Sample as usize);
    assert_eq!(ui.sound().knobs[grain(1)], 0.);
    assert!(Arc::ptr_eq(
        &clip,
        ui.controls.library.read().clips[1].as_ref().unwrap()
    ));
    ui.controls.set_solo(None);
    assert_eq!(ui.engines()[1], Kind::Sample);
    let old = ui.history.undo.len();
    ui.reveal(Value::Knob(additive(1) + 2));
    assert_eq!(ui.engines()[1], Kind::Additive);
    assert_eq!(ui.controls.library.read().engines[1], Kind::Sample);
    tap(&mut ui, &mut ev, editor_tab(Page::Oscillators, 0));
    assert_eq!(ui.engines()[1], Kind::Sample);
    assert_eq!(ui.history.undo.len(), old);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.engines()[1], Kind::Granular);
}

#[test]
fn unison_offsets_follow_tabs_and_undo_one_drag() {
    let mut ui = view();
    let voices = &mut Arc::get_mut(&mut ui.controls).unwrap().live[CHANNEL[stack(2)]].knob;
    *voices = nih_plug::prelude::FloatParam::new(voices.name(), 1. / 3., voices.range());
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, editor_tab(Page::Oscillators, 2));
    tap(&mut ui, &mut ev, osc_tab(1));
    assert_eq!(ui.page, Page::Unison(1));
    assert_eq!(ui.page.position(), (Some(0), 2));
    tap(&mut ui, &mut ev, osc_tab(2));
    assert_eq!(ui.page, Page::Unison(2));
    let (x, y, w, h) = offset_grid(5);
    let (x, y) = (x + w / 32., y + h / 2.);
    let before = ui.controls.view_design().offsets;
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    for dy in [5., 10.] {
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y + dy), x, y + dy);
    }
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        x,
        y + 10.,
    );
    let after = ui.controls.view_design().offsets;
    assert_ne!(before.coefficient(2, 5, 0), after.coefficient(2, 5, 0));
    assert_eq!(before.coefficient(1, 5, 0), after.coefficient(1, 5, 0));
    assert_eq!(before.coefficient(2, 0, 0), after.coefficient(2, 0, 0));
    assert_eq!(ui.history.undo.len(), 1);
    ui.history_step(&mut ev, false);
    assert!(ui.controls.view_design().offsets == before);
    ui.history_step(&mut ev, true);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDoubleClick(MouseButton::Left),
        x,
        y,
    );
    assert!(ui.controls.view_design().offsets == before);
}

#[test]
fn wheel_route_auditions_signed_depth_and_commits_only_on_drop() {
    let mut ui = view();
    ui.controls.set_solo(Some(0));
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let src = source(1);
    let (x, y, _, _) = ui.locate(OUT).unwrap().1;
    let (x, y) = (x + 16., y + 8.);
    let before = ui.sound();
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        src.0 + 10.,
        src.1 + 10.,
    );
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -25.), x, y);
    ui.input(&mut ev, &WindowEvent::MouseMove(x + 1., y), x + 1., y);
    let audio = ui.display_patch(&Frame::default());
    assert!((audio.depth[1][OUT] + 0.30).abs() < 1e-5);
    assert_eq!(ui.sound(), before);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
    assert!((ui.sound().depth[1][OUT] + 0.30).abs() < 1e-5);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        src.0 + 10.,
        src.1 + 10.,
    );
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 5.), x, y);
    assert!((ui.display_patch(&Frame::default()).depth[1][OUT] + 0.20).abs() < 1e-5);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), x, y);
    assert_eq!(ui.preview(), None);
    assert!((ui.sound().depth[1][OUT] + 0.30).abs() < 1e-5);
}

fn set_live(ui: &mut Surface, key: usize, value: f32) {
    let p = &mut Arc::get_mut(&mut ui.controls).unwrap().live[CHANNEL[key]].knob;
    *p = nih_plug::prelude::FloatParam::new(p.name(), value, p.range());
}

#[test]
fn availability_blocks_gestures_and_route_previews_before_automation() {
    let mut ui = view();
    ui.page = Page::Motion(0);
    ui.controls.design.write().lfos[0].division = 3;
    ui.controls.design.write().lfos[0].custom = true;
    let before = ui.sound();
    let cue = ui.cue();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(Cell::new(0));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|_: &RawParamEvent, _| observed.set(observed.get() + 1))
    });
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        for (key, word) in [(RATE_1, "tempo"), (RATE_1 + 1, "Classic")] {
            let (x, y, w, h) = motion_bar(key);
            let (x, y) = (x + w / 2., y + h / 2.);
            assert_eq!(ui.raw_hit_at(x, y), Some(Hit::Value(Value::Knob(key))));
            assert_eq!(ui.hit_at(x, y), None);
            ui.hover = Some((x, y));
            assert!(ui.tooltip().to_lowercase().contains(&word.to_lowercase()));
            for event in [
                WindowEvent::MouseDown(MouseButton::Left),
                WindowEvent::MouseMove(x + 20., y),
                WindowEvent::MouseUp(MouseButton::Left),
                WindowEvent::MouseDoubleClick(MouseButton::Left),
                WindowEvent::MouseScroll(0., 1.),
                WindowEvent::MouseDown(MouseButton::Right),
                WindowEvent::KeyDown(Code::Tab, None),
                WindowEvent::KeyUp(Code::Tab, None),
            ] {
                ui.input(&mut ev, &event, x, y);
            }
            assert!(ui.selected.is_none());
            let (sx, sy, _, _) = source(1);
            ui.input(
                &mut ev,
                &WindowEvent::MouseDown(MouseButton::Left),
                sx + 7.,
                sy + 10.,
            );
            ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
            assert!(ui.preview().is_none());
            ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
            let v = Value::Depth(1, key);
            for hit in [
                Hit::Value(v),
                Hit::Via(v),
                Hit::Response(v),
                Hit::TimingValue(v, 2),
                Hit::Silence(v),
            ] {
                assert!(ui.state(hit).blocked());
            }
            assert!(!ui.state(Hit::Delete(v)).blocked());
        }
        ui.page = Page::Settings;
        tap(&mut ui, &mut ev, RANGE);
        tap(&mut ui, &mut ev, TAKEOVER);
        assert!(ui.menu.is_none());
        ui.controls.setup.write().zone = crate::performance::Zone::Lower;
        tap(&mut ui, &mut ev, RANGE);
        assert!(ui.menu.is_some());
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert_eq!(changes.get(), 0);
    assert_eq!(ui.sound(), before);
    assert_eq!(ui.cue(), cue);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn availability_follows_engine_modes_and_modulated_prerequisites() {
    let mut ui = view();
    set_live(&mut ui, stack(0), 0.);
    set_live(&mut ui, cross(0) + 3, 0.);
    assert!(ui.knob_state(stack(0) + 1).blocked());
    set_live(&mut ui, cross(0) + 3, 1.);
    assert!(!ui.knob_state(DRIFT_MIX).blocked());
    ui.controls.design.write().eco = true;
    assert!(ui.knob_state(cross(0) + 3).blocked());
    assert!(ui.knob_state(stack(0) + 2).blocked());
    assert_eq!(ui.sound().knobs[cross(0) + 3], 1.);
    ui.controls.set_solo(Some(0));
    ui.controls.bank.write().slots[0]
        .as_mut()
        .unwrap()
        .edits
        .depth[1][stack(0)] = Some(0.8);
    assert!(!ui.knob_state(stack(0) + 2).blocked());
    assert!(!ui.state(Hit::Offset(0, 5, 2)).blocked());
    assert!(ui.state(Hit::Offset(0, 5, 4)).blocked());
    ui.controls.set_solo(None);
    ui.controls.library.write().engines[0] = Kind::Sample;
    assert!(ui.knob_state(stack(0)).blocked());
    assert!(!ui.knob_state(LOWER[0][0]).blocked());
    assert!(ui.knob_state(grain(0)).blocked());
    ui.controls.library.write().clips[0] = Some(Arc::new(crate::assets::Clip::strike()));
    assert!(matches!(
        ui.knob_state(grain(0) + 1),
        ControlState::Quiet(_)
    ));
    ui.reveal(Value::Knob(POS_A));
    assert!(ui.state(Hit::Pencil).blocked());
    assert!(ui.state(Hit::Import).blocked());
    assert!(!ui.state(Hit::Engine(0)).blocked());
    assert!(!ui.knob_state(POS_A + 1).blocked());
    ui.open_page(Page::Oscillators);
    ui.controls.library.write().engines[0] = Kind::Pulse;
    assert_eq!(ui.destination_name(POS_A), "A pulse width");
    assert!(!ui.knob_state(POS_A).blocked());
    ui.controls.library.write().engines[0] = Kind::Fm;
    assert_eq!(ui.destination_name(POS_A), "A FM index");
}

#[test]
fn availability_macro_orbit_solo_and_limits() {
    let mut ui = view();
    for i in MATH + 1..MATH + 7 {
        assert!(ui.knob_state(i).blocked());
    }
    set_live(&mut ui, MATH, 5. / 12.);
    assert!(!ui.knob_state(MATH + 1).blocked());
    assert!(ui.knob_state(MATH + 2).blocked());
    set_live(&mut ui, MATH, 2. / 12.);
    assert!(!ui.knob_state(MATH + 2).blocked());
    ui.page = Page::Oscillators;
    ui.hover = Some((panel_button(0).0 + 5., panel_button(0).1 + 5.));
    assert!(ui.tooltip().contains("Loop"));
    assert!(ui.knob_state(200).blocked());
    ui.controls.bank.write().slots[3] = None;
    assert!(ui.knob_state(206).blocked());
    set_live(&mut ui, 209, 1.);
    assert!(!ui.knob_state(200).blocked());
    assert!(ui.knob_state(201).blocked());
    ui.controls.design.write().pad.count = 2;
    set_live(&mut ui, 199, 1.);
    assert!(ui.display_value(200, 0.5).contains("0.40 Hz"));
    assert!(ui.menu_for(Hit::Value(Value::Knob(200)), 0., 0.).is_none());
    ui.controls.set_solo(Some(1));
    ui.selected = Some(0);
    for h in [
        Hit::Value(Value::Morph(0)),
        Hit::Value(Value::SceneDepth(0, 0)),
        Hit::Via(Value::SceneDepth(0, 0)),
        Hit::OrbitPad,
        Hit::OrbitButton(0),
    ] {
        assert!(ui.state(h).blocked());
    }
    assert!(!ui.state(Hit::Value(Value::Depth(0, CUTOFF))).blocked());
    ui.controls.set_solo(None);
    ui.armed = Some(3);
    assert!(ui.hit_at(CLEAR.0 + 1., CLEAR.1 + 1.).is_none());
    assert!(ui.state(Hit::History(false)).blocked());
    assert!(ui.state(Hit::History(true)).blocked());
    for i in 0..crate::timing::LIMIT {
        assert!(ui
            .controls
            .design
            .write()
            .timing
            .set(crate::timing::Setting {
                key: crate::timing::id(0, i),
                time: 1,
                steps: 0,
                fall: 0,
            }));
    }
    assert!(ui
        .state(Hit::TimingValue(Value::Depth(1, CUTOFF), 2))
        .blocked());
    assert!(!ui
        .state(Hit::TimingValue(Value::Depth(0, CUTOFF), 0))
        .blocked());
}

#[test]
fn unavailable_assignment_can_be_removed_but_not_edited() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.library.write().engines[0] = Kind::Sine;
    ui.controls.set_solo(Some(0));
    let before = ui.sound();
    let key = Value::Depth(0, POS_A);
    assert_ne!(before.depth[0][POS_A], 0.);
    let check = |ui: &mut Surface, ev: &mut EventContext, r: Rect| {
        let (x, y) = (r.0 + r.2 / 2., r.1 + r.3 / 2.);
        assert_eq!(ui.raw_hit_at(x, y), Some(Hit::Value(key)));
        assert_eq!(ui.hit_at(x, y), None);
        ui.hover = Some((x, y));
        assert!(ui.tooltip().contains("Table"));
        tap(ui, ev, r);
        assert!(ui.history.undo.is_empty());
        assert_eq!(ui.sound(), before);
    };
    ui.open_page(Page::Matrix);
    check(&mut ui, &mut ev, matrix(0, 0));
    ui.open_page(Page::Active);
    let n = ui
        .active_keys(&before)
        .iter()
        .position(|k| *k == key)
        .unwrap();
    check(&mut ui, &mut ev, (334., 145. + n as f32 * 45., 113., 34.));
    ui.inspector.set(Value::Knob(POS_A));
    ui.inspector.show(true);
    let row = inspector::row(0, key, false);
    check(&mut ui, &mut ev, row[0].0);
    tap(&mut ui, &mut ev, row[4].0);
    assert_eq!(ui.sound().depth[0][POS_A], 0.);
    assert_eq!(ui.history.undo.len(), 1);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound().depth[0][POS_A], before.depth[0][POS_A]);
}

#[test]
fn availability_separates_stored_settings_from_unavailable_tools() {
    let mut ui = view();
    let power = effect(0) + crate::effects::POWER;
    let mix = effect(0) + 5;
    for (on, amount) in [(0., 1.), (1., 0.)] {
        set_live(&mut ui, power, on);
        set_live(&mut ui, mix, amount);
        assert!(matches!(ui.knob_state(effect(0)), ControlState::Quiet(_)));
        assert_eq!(ui.knob_state(power), ControlState::Active);
        assert_eq!(ui.knob_state(mix), ControlState::Active);
    }
    ui.page = Page::Motion(15);
    for j in 2..8 {
        ui.controls.design.write().curves.shapes[j - 2].division = 2;
        ui.page = Page::Motion(j + 13);
        let r = speed_bar(j);
        assert_eq!(ui.raw_hit_at(r.0 + 5., r.1 + 7.), Some(Hit::Speed(j)));
        assert_eq!(ui.hit_at(r.0 + 5., r.1 + 7.), None);
    }
    ui.page = Page::Settings;
    assert!(ui
        .state(Hit::LibraryOption(LibraryControl::Clear))
        .blocked());
    assert!(ui.menu_for(Hit::Takeover, 0., 0.).is_none());
    ui.page = Page::Sources(0);
    assert!(ui.state(Hit::Restore).blocked());
    let mut drawing = ui.table_drawing(0);
    drawing.cycles.resize(60, drawing.cycles[0].clone());
    ui.publish_table(0, drawing).unwrap();
    assert!(!ui.state(Hit::Restore).blocked());
    assert!(ui.state(Hit::DuplicateFrame).blocked());
    ui.controls.library.write().engines[0] = Kind::Granular;
    assert!(ui.state(Hit::Restore).blocked());
    assert!(!ui.state(Hit::Import).blocked());
}

#[test]
fn voice_dial_crosses_both_channels_in_one_history_step() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    ui.page = Page::Unison(0);
    let before = ui.sound();
    let (x, y, w, h) = ui.locate(stack(0)).unwrap().1;
    let (x, y) = (x + w / 2., y + h / 2.);
    assert_eq!(voice_count(0, &before.knobs), 1);
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    for count in 1..=17 {
        let py = y - (count - 1) as f32 * 10.;
        ui.input(&mut ev, &WindowEvent::MouseMove(x, py), x, py);
        assert_eq!(voice_count(0, &ui.sound().knobs), count.min(16));
    }
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        x,
        y - 160.,
    );
    assert_eq!(ui.history.undo.len(), 1);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), before);
    ui.history_step(&mut ev, true);
    assert_eq!(voice_count(0, &ui.sound().knobs), 16);
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -1.), x, y);
    assert_eq!(voice_count(0, &ui.sound().knobs), 15);
    ui.controls.design.write().eco = true;
    let extra = ui.sound().knobs[cross(0) + 3];
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -1.), x, y);
    assert_eq!(ui.effective_voices(0, &ui.sound().knobs), 3);
    assert_eq!(ui.sound().knobs[cross(0) + 3], extra);
    ui.controls.design.write().eco = false;
    ui.input(
        &mut ev,
        &WindowEvent::MouseDoubleClick(MouseButton::Left),
        x,
        y,
    );
    assert_eq!(voice_count(0, &ui.sound().knobs), 1);
    assert_eq!(ui.sound().depth, before.depth);
    assert!(ui.menu.is_none());
}

#[test]
fn engine_menus_center_below_buttons_and_ignore_click_offset() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    for j in 0..3 {
        for (page, (x, y, w, h)) in [
            (Page::Sources(j), SOURCE_ENGINE),
            (Page::Oscillators, osc_engine(j)),
        ] {
            ui.page = page;
            let mut previous = None;
            for (px, py) in [(x + 2., y + 2.), (x + w - 2., y + h - 2.)] {
                ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), px, py);
                let menu = ui.menu.as_ref().unwrap();
                let first = menu.item(0);
                let last = menu.item(11);
                assert_eq!((first.0 + last.0 + last.2) / 2., x + w / 2.);
                assert!(first.1 > y + h && last.1 + last.3 <= 652.);
                if let Some(r) = previous {
                    assert_eq!(r, first);
                }
                previous = Some(first);
                ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), px, py);
            }
        }
    }
    ui.page = Page::Oscillators;
    tap(&mut ui, &mut ev, osc_engine(2));
    choose(&mut ui, &mut ev, 11);
    assert_eq!(ui.engines()[2], Kind::Resynthesis);
}

#[test]
fn voice_dial_groups_host_writes_and_leaves_untouched_channels_alone() {
    let mut ui = view();
    ui.page = Page::Unison(0);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let log = Rc::new(RefCell::new(Vec::new()));
    let seen = log.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            seen.borrow_mut().push(match e {
                RawParamEvent::BeginSetParameter(p) => (*p, 0),
                RawParamEvent::SetParameterNormalized(p, _) => (*p, 1),
                RawParamEvent::ParametersChanged => return,
                RawParamEvent::EndSetParameter(p) => (*p, 2),
            });
        });
    });
    let (x, y, w, h) = ui.locate(stack(0)).unwrap().1;
    let (x, y) = (x + w / 2., y + h / 2.);
    for steps in [0usize, 2, 7] {
        {
            let mut ev = EventContext::new_with_current(&mut cx, target);
            ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
            for step in 1..=steps {
                let py = y - step as f32 * 10.;
                ui.input(&mut ev, &WindowEvent::MouseMove(x, py), x, py);
            }
            ui.input(
                &mut ev,
                &WindowEvent::MouseUp(MouseButton::Left),
                x,
                y - steps as f32 * 10.,
            );
        }
        BackendContext::new_with_event_manager(&mut cx).process_events();
        for (i, writes) in [
            (stack(0), steps.min(3)),
            (cross(0) + 3, steps.saturating_sub(3)),
        ] {
            let ptr = ui.controls.live[CHANNEL[i]].knob.as_ptr();
            let trace = log
                .borrow()
                .iter()
                .filter_map(|&(p, e)| (p == ptr).then_some(e))
                .collect::<Vec<_>>();
            let expected = if writes == 0 {
                vec![]
            } else {
                let mut events = vec![0];
                events.extend(vec![1; writes]);
                events.push(2);
                events
            };
            assert_eq!(trace, expected);
        }
        log.borrow_mut().clear();
    }
}

#[test]
fn motion_follows_rail_and_orbit_is_independent_of_the_center_editor() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    let motion_tab = tab(Page::Motion(0).section_index().unwrap());
    tap(&mut ui, &mut ev, motion_tab);
    for s in 0..SOURCES.len() {
        let (x, y, _, _) = source(s);
        tap(&mut ui, &mut ev, (x + 5., y + 5., 8., 8.));
        assert_eq!(ui.page, Page::Motion(s), "{}", SOURCES[s]);
        assert!(ui.page.editors().is_empty());
        assert_eq!(ui.selected, None);
        tap(&mut ui, &mut ev, motion_tab);
        assert_eq!(ui.page, Page::Motion(s));
        let hit = ui.hit_at(164., 212.);
        match s {
            0 | 1 => assert_eq!(hit, Some(Hit::Curve(s))),
            15..=20 => assert_eq!(hit, Some(Hit::Curve(s - 13))),
            11 | 12 => assert_eq!(hit, Some(Hit::MotionGraph)),
            _ => assert!(!matches!(hit, Some(Hit::Curve(_) | Hit::MotionGraph))),
        }
    }
    for page in [
        Page::Filters,
        Page::Motion(12),
        Page::Settings,
        Page::Library,
        Page::Matrix,
        Page::Effects,
    ] {
        ui.open_page(page);
        assert_eq!(ui.hit_at(1015., 430.), Some(Hit::OrbitPad));
        tap(&mut ui, &mut ev, panel_button(0));
        assert!(ui.record_path);
        tap(&mut ui, &mut ev, panel_button(0));
        assert!(!ui.record_path);
        assert_eq!(ui.page, page);
    }
    assert!(!ui.controls.design.read().filter_fm);
    assert_eq!(ui.sound(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn orbit_axes_are_transient_independent_modulation_targets() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let observed = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            if let RawParamEvent::SetParameterNormalized(ptr, n) = e {
                observed.borrow_mut().push((*ptr, *n));
            }
        })
    });
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    for i in [196, 197] {
        let (x, y, w, h) = orbit_control(i);
        let (x, y) = (x + w * 0.5, y + h * 0.5);
        assert_eq!(ui.hit_at(x, y), Some(Hit::OrbitPad));
        ui.input(
            &mut ev,
            &WindowEvent::MouseDown(MouseButton::Left),
            source(0).0 + 18.,
            source(0).1 + 15.,
        );
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
        assert_eq!(ui.preview(), Some(Preview::Sound(0, i, None)));
        ui.input(&mut ev, &WindowEvent::MouseScroll(0., -20.), x, y);
        assert!(matches!(ui.preview(),Some(Preview::Sound(0,j,Some(_))) if j==i));
        ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), x, y);
        ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
        assert_eq!(ui.preview(), None);
        assert_eq!(ui.sound(), before);
        assert!(ui.history.undo.is_empty());
        assert_eq!(ui.hit_at(x, y), Some(Hit::OrbitPad));
    }
    ui.selected = Some(0);
    for i in [196, 197] {
        let (x, y, _, _) = orbit_control(i);
        assert_eq!(ui.hit_at(x + 4., y + 4.), Some(Hit::Value(Value::Knob(i))));
        ui.input(&mut ev, &WindowEvent::MouseScroll(0., -4.), x + 4., y + 4.);
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let writes = changes.borrow();
    assert_eq!(writes.len(), 2);
    for (i, (ptr, n)) in [196, 197].into_iter().zip(writes.iter()) {
        let param = &ui.controls.live[CHANNEL[i]].routes[0].amount;
        assert_eq!(*ptr, param.as_ptr());
        assert!(param.preview_plain(*n) < 0.);
    }
    assert_eq!(ui.sound().knobs, before.knobs);
}
#[test]
fn orbit_menu_and_pause_preserve_position_and_existing_programs() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, panel_button(1));
    assert!(ui.history.undo.is_empty());
    tap(&mut ui, &mut ev, panel_button(2));
    assert!(ui.orbit_menu);
    let (x, y, _, _) = orbit_control(198);
    assert_eq!(
        ui.hit_at(x + 5., y + 4.),
        Some(Hit::Value(Value::Knob(198)))
    );
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), x, y);
    assert!(!ui.orbit_menu);
    assert_ne!(
        ui.hit_at(x + 5., y + 4.),
        Some(Hit::Value(Value::Knob(198)))
    );
    assert!(ui.history.undo.is_empty());
    ui.controls.design.write().pad.count = 2;
    set_live(&mut ui, 199, 0.2);
    tap(&mut ui, &mut ev, panel_button(1));
    let pad = ui.controls.design.read().pad;
    assert!(pad.paused);
    let k = ui.sound().knobs;
    assert_eq!(pad.advance(0.37, 0.01, &k, 120.), 0.37);
    assert_eq!(ui.history.undo.len(), 1);
    tap(&mut ui, &mut ev, UNDO);
    assert!(!ui.controls.design.read().pad.paused);
    tap(&mut ui, &mut ev, REDO);
    assert!(ui.controls.design.read().pad.paused);
    let mut old = serde_json::to_value(pad).unwrap();
    old.as_object_mut().unwrap().remove("paused");
    let loaded: crate::studio::Pad = serde_json::from_value(old).unwrap();
    assert!(!loaded.paused);
    tap(&mut ui, &mut ev, panel_button(1));
    assert_ne!(
        ui.controls.design.read().pad.advance(0.37, 0.01, &k, 120.),
        0.37
    );
    assert_eq!(k, ui.sound().knobs);
}

#[test]
fn keyboard_glissando_reaches_both_ends_and_accidentals() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let mut notes = Vec::new();
    for n in 21..=108 {
        let (x, y, w, h) = PIANO.key_rect(n);
        let (x, y) = (x + w * 0.5, y + h * 0.5);
        let e = if n == 21 {
            WindowEvent::MouseDown(MouseButton::Left)
        } else {
            WindowEvent::MouseMove(x, y)
        };
        ui.input(&mut ev, &e, x, y);
        ui.monitor
            .keyboard
            .drain_auditions(0..=127, |key, _| notes.push(key));
    }
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), 0., 0.);
    ui.monitor
        .keyboard
        .drain_auditions(0..=127, |key, _| notes.push(key));
    assert_eq!(
        notes,
        (21..=108).map(Some).chain([None]).collect::<Vec<_>>()
    );
    assert!(ui.history.undo.is_empty());
}

#[test]
fn escape_cancels_a_cable_over_orbit_options() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        source(0).0 + 18.,
        source(0).1 + 15.,
    );
    for (x, y, _, _) in [panel_button(2), orbit_control(198)] {
        ui.input(
            &mut ev,
            &WindowEvent::MouseMove(x + 5., y + 5.),
            x + 5.,
            y + 5.,
        );
    }
    assert!(ui.orbit_menu);
    assert_eq!(ui.preview(), Some(Preview::Sound(0, 198, None)));
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert!(!ui.orbit_menu);
    assert_eq!(ui.preview(), None);
    assert!(ui.drag.is_none());
    assert!(ui.history.undo.is_empty());
}

#[test]
fn rate_selector_and_two_axis_slider_edits() {
    use crate::assets::{Library, OscRate};
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.open_page(Page::Paths);
    for j in [0, 2] {
        tap(&mut ui, &mut ev, osc_rate(j));
        choose(&mut ui, &mut ev, j);
    }
    let mut json = serde_json::to_value(ui.controls.view_library()).unwrap();
    assert_eq!(
        serde_json::from_value::<Library>(json.clone())
            .unwrap()
            .rates,
        OscRate::ALL
    );
    json.as_object_mut().unwrap().remove("rates");
    assert_eq!(
        serde_json::from_value::<Library>(json).unwrap().rates,
        [OscRate::Double; 3]
    );
    ui.history_step(&mut ev, false);
    assert_eq!(ui.controls.view_library().rates[2], OscRate::Double);
    ui.open_page(Page::Oscillators);
    ui.controls.set_solo(Some(0));
    let key = stack(0) + 3;
    let (_, (x, y, _, _)) = ui.locate(key).unwrap();
    let (x, y) = (x + 10., y + 10.);
    let before = ui.sound().knobs[key];
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    for (dx, dy, change) in [
        (20., 0., 0.11),
        (20., -20., 0.22),
        (0., -20., 0.11),
        (0., 0., 0.),
    ] {
        ui.input(
            &mut ev,
            &WindowEvent::MouseMove(x + dx, y + dy),
            x + dx,
            y + dy,
        );
        assert!((ui.sound().knobs[key] - before - change).abs() < 1e-5);
    }
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
}

#[test]
fn triangle_pads_are_strictly_equilateral() {
    let assert_equilateral = |pad: pads::Pad, label: &str| {
        let (x, y, w, h) = pad.plot();
        let a = (x, y + h);
        let b = (x + w * 0.5, y);
        let c = (x + w, y + h);
        let d1 = (a.0 - b.0).hypot(a.1 - b.1);
        let d2 = (b.0 - c.0).hypot(b.1 - c.1);
        let d3 = (c.0 - a.0).hypot(c.1 - a.1);
        assert!(
            (d1 - d2).abs() < 1e-3 && (d2 - d3).abs() < 1e-3 && (d1 - d3).abs() < 1e-3,
            "{label} is not equilateral: {d1}, {d2}, {d3}"
        );
    };
    for page in [Page::Oscillators, Page::Filters, Page::Paths] {
        for engines in [[Kind::Table; 3], [Kind::Sample; 3]] {
            knobs_for(page, engines, |key, r, label| {
                if let Some(pad) = pads::Pad::triangle(key, r) {
                    assert_equilateral(pad, label);
                }
            });
        }
    }
    assert_equilateral(pads::Pad::blend(), "FILTER_BLEND");
}

#[test]
fn tween_cache_matches_spectrum_tween_and_invalidates_on_endpoint_change() {
    let editor = sources::AssetEditor::default();
    let drawing = crate::assets::Drawing::factory(0);
    let count = drawing.cycles.len();
    assert!(count > 2);
    let mut expected = drawing.cycles.clone();
    crate::spectrum::Spectrum::tween(&mut expected);

    let first_ptr = {
        let cached = editor.cached_tween(0, count, &drawing.cycles[0], &drawing.cycles[count - 1]);
        assert_eq!(cached.len(), count);
        for i in 0..count {
            assert_eq!(cached[i], expected[i]);
        }
        cached.as_ptr()
    };
    // Repeat call with identical inputs hits cache without reallocating.
    let second_ptr = {
        let cached = editor.cached_tween(0, count, &drawing.cycles[0], &drawing.cycles[count - 1]);
        cached.as_ptr()
    };
    assert_eq!(first_ptr, second_ptr);

    // Changing last frame invalidates and recomputes.
    let mut alt_last = drawing.cycles[count - 1].clone();
    alt_last[0] = -alt_last[0];
    let mut alt_expected = drawing.cycles.clone();
    alt_expected[count - 1] = alt_last.clone();
    crate::spectrum::Spectrum::tween(&mut alt_expected);
    let cached = editor.cached_tween(0, count, &drawing.cycles[0], &alt_last);
    assert_eq!(cached[2], alt_expected[2]);
}

#[test]
fn scene_rename_uses_double_click_and_standard_text_editing() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let (rx, ry, _, _) = row(0);
    let (x, y) = (rx + 28., ry + 20.);

    // Right-click must NOT start renaming.
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Right), x, y);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Right), x, y);
    assert!(ui.rename.is_none());

    // Double-click starts renaming with the whole name selected.
    ui.input(
        &mut ev,
        &WindowEvent::MouseDoubleClick(MouseButton::Left),
        x,
        y,
    );
    let rename = ui.rename.as_ref().expect("double-click starts rename");
    assert_eq!(rename.slot, 0);
    assert_eq!(rename.selection(), 0..rename.text.len());

    // Typing replaces the selected text.
    ui.input(&mut ev, &WindowEvent::CharInput('a'), x, y);
    ui.input(&mut ev, &WindowEvent::CharInput('b'), x, y);
    ui.input(&mut ev, &WindowEvent::CharInput(' '), x, y);
    ui.input(&mut ev, &WindowEvent::CharInput('c'), x, y);
    ui.input(&mut ev, &WindowEvent::CharInput('d'), x, y);
    assert_eq!(ui.rename.as_ref().unwrap().text, "ab cd");

    // Option+Backspace deletes previous word.
    let mut r = ui.rename.take().unwrap();
    r.erase_word(true);
    assert_eq!(r.text, "ab ");
    r.move_to(0, false);
    r.erase_word(false);
    assert_eq!(r.text, " ");
    r.erase_word(false);
    assert_eq!(r.text, "");
    r.replace_selection("warm pad");
    assert_eq!(r.text, "warm pad");
    r.select_all();
    assert_eq!(r.selection(), 0..8);
    r.move_to(r.text.len(), false);
    r.erase_to_edge(true);
    assert_eq!(r.text, "");
    r.replace_selection("Lead");
    ui.rename = Some(r);

    // Enter commits and records undo.
    let prev_name = ui.controls.bank.read().slots[0]
        .as_ref()
        .unwrap()
        .name
        .clone();
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Enter, None), x, y);
    assert!(ui.rename.is_none());
    assert_eq!(
        ui.controls.bank.read().slots[0].as_ref().unwrap().name,
        "Lead"
    );
    ui.history_step(&mut ev, false);
    assert_eq!(
        ui.controls.bank.read().slots[0].as_ref().unwrap().name,
        prev_name
    );

    // Escape cancels without editing.
    ui.input(
        &mut ev,
        &WindowEvent::MouseDoubleClick(MouseButton::Left),
        x,
        y,
    );
    ui.input(&mut ev, &WindowEvent::CharInput('X'), x, y);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), x, y);
    assert!(ui.rename.is_none());
    assert_eq!(
        ui.controls.bank.read().slots[0].as_ref().unwrap().name,
        prev_name
    );
}

#[test]
fn page_osc_keeps_tabs_shared_between_sources_and_unison() {
    assert_eq!(paint::page_osc(Page::Sources(0)), Some(0));
    assert_eq!(paint::page_osc(Page::Sources(2)), Some(2));
    assert_eq!(paint::page_osc(Page::Unison(1)), Some(1));
    assert_eq!(paint::page_osc(Page::Oscillators), None);
    assert_eq!(paint::page_osc(Page::Filters), None);
}
