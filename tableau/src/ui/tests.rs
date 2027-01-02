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
        Page::Motion(2),
        Page::Oscillators(0),
        Page::Oscillators(1),
        Page::Oscillators(2),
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
    for exp in 0..FILTERS {
        let vs = ViewState {
            expanded_filter: exp,
            loop_open: true,
            cloud: [false; 3],
        };
        filter_bars_view(exp, |key, (x, y, w, h), _| {
            assert_eq!(
                hit_for_view(
                    Page::Filters,
                    [Kind::Table; 3],
                    vs,
                    None,
                    x + w * 0.5,
                    y + h * 0.5
                ),
                Some(Hit::Value(Value::Knob(key)))
            );
            seen[key] = true;
        });
        let (x, y, _, _) = filter_plot(exp, exp);
        assert_eq!(
            events::destination(hit_for_view(
                Page::Filters,
                [Kind::Table; 3],
                vs,
                None,
                x + 35.,
                y + 35.
            )),
            Some(FILTER_KEYS[exp])
        );
        seen[FILTER_KEYS[exp]] = true;
        let mut filter_ui = view();
        filter_ui.page = Page::Filters;
        filter_ui.expanded_filter = exp;
        filter_ui.selected = Some(0);
        for (is_res, key) in [(false, FILTER_KEYS[exp]), (true, FILTER_KEYS[exp] + 1)] {
            let (ox, oy, ow, oh) = filter_mod_overlay(exp, exp, is_res);
            assert_eq!(
                filter_ui.raw_hit_at(ox + ow * 0.5, oy + oh * 0.5),
                Some(Hit::Value(Value::Knob(key)))
            );
            seen[key] = true;
        }
        let pad = pads::Pad::response(exp);
        let (px, py, pw, ph) = filter_response_pad(exp);
        assert_eq!(
            hit_for_view(
                Page::Filters,
                [Kind::Table; 3],
                vs,
                None,
                px + pw * 0.5,
                py + ph * 0.5
            ),
            Some(Hit::Value(Value::Knob(FILTER_KEYS[exp] + 2)))
        );
        assert_eq!(pad.axis(py + 4.), FILTER_KEYS[exp] + 2);
        assert_eq!(pad.axis(py + ph - 4.), FILTER_MODE_Y[exp]);
        seen[FILTER_KEYS[exp] + 2] = true;
        seen[FILTER_MODE_Y[exp]] = true;
    }
    let order = crate::effects::Order::default();
    let rack_layout = RackLayout::build(order, [true; UNITS]);
    for (slot, u) in order.ids().into_iter().enumerate() {
        let scroll = rack_layout.ensure_visible(0., slot);
        let top = rack_layout.row_rect(slot, scroll).1;
        for i in 0..STRIDE {
            let (x, y, w, h) = insert_control_in(top, true, i);
            assert_eq!(
                insert_hit_layout(&rack_layout, scroll, x + w / 2., y + h / 2.),
                Some(Hit::Value(Value::Knob(effect(u) + i)))
            );
            seen[effect(u) + i] = true;
        }
    }
    assert_eq!(
        hit(Page::Library, None, GLIDE_BAR.0 + 6., GLIDE_BAR.1 + 6.),
        Some(Hit::Value(Value::Knob(GLIDE)))
    );
    seen[GLIDE] = true;
    for (osc, pos) in POSITIONS.into_iter().enumerate() {
        let page = Page::Oscillators(osc);
        for (r, want) in [
            (osc_engine(osc), Hit::Engine(osc)),
            (FRAME_POSITION, Hit::Wave(pos)),
        ] {
            assert_eq!(hit(page, None, r.0 + r.2 / 2., r.1 + r.3 / 2.), Some(want));
        }
        for (r, want) in [
            (osc_engine(osc), Hit::Engine(osc)),
            (osc_bypass(osc), Hit::OscBypass(osc)),
            (osc_wave(osc), Hit::Page(page)),
        ] {
            assert_eq!(
                hit(Page::Oscillators(0), None, r.0 + r.2 / 2., r.1 + r.3 / 2.),
                Some(want)
            );
        }
        seen[pos] = true;
    }
    let open_loop = ViewState {
        expanded_filter: 0,
        loop_open: true,
        cloud: [false; 3],
    };
    knobs_for_view(Page::Filters, [Kind::Table; 3], open_loop, |k, r, _| {
        assert_eq!(
            hit_for_view(
                Page::Filters,
                [Kind::Table; 3],
                open_loop,
                None,
                r.0 + r.2 / 2.,
                r.1 + r.3 / 2.
            ),
            Some(Hit::Value(Value::Knob(k)))
        );
        seen[k] = true;
    });
    for (slot, bus) in [EqBus::PreFx, EqBus::PostFx].into_iter().enumerate() {
        let r = flow_eq_power(slot);
        let key = eq_base(bus) + crate::effects::POWER;
        assert_eq!(
            hit(Page::Paths, None, r.0 + r.2 * 0.5, r.1 + r.3 * 0.5),
            Some(Hit::Value(Value::Knob(key)))
        );
        seen[key] = true;
    }
    for bus in [EqBus::DelayPre, EqBus::ReverbPre] {
        for col in 0..STRIDE {
            let r = insert_control(EQ_ROW, col);
            let key = eq_base(bus) + col;
            assert_eq!(
                eq_row_parameter(bus, EQ_ROW, r.0 + r.2 * 0.5, r.1 + r.3 * 0.5),
                Some(Hit::Value(Value::Knob(key)))
            );
            seen[key] = true;
        }
    }
    for page in [
        Page::Paths,
        Page::Resonance(0),
        Page::Effects,
        Page::Motion(9),
        Page::Motion(10),
        Page::OscMod(0),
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
        Kind::Basic,
        Kind::Sample,
        Kind::Noise,
        Kind::Additive,
        Kind::Resynthesis,
    ] {
        let clouds: &[bool] = if kind == Kind::Sample {
            &[false, true]
        } else {
            &[false]
        };
        for &cloud in clouds {
            let view = ViewState {
                expanded_filter: 0,
                loop_open: false,
                cloud: [cloud; 3],
            };
            for j in 0..3 {
                let page = Page::Oscillators(j);
                knobs_for_view(page, [kind; 3], view, |key, (x, y, w, h), _| {
                    assert_eq!(
                        hit_for_view(page, [kind; 3], view, None, x + w / 2., y + h / 2.),
                        Some(Hit::Value(Value::Knob(key)))
                    );
                    seen[key] = true;
                });
            }
        }
    }
    for j in 0..3 {
        let pad = pads::Pad::find(
            Page::Oscillators(j),
            [Kind::Basic; 3],
            ViewState::default(),
            WAVE_X[j],
        )
        .unwrap();
        assert_eq!(pad.axis(WAVE_PAD.1 + 4.), WAVE_X[j]);
        assert_eq!(pad.axis(WAVE_PAD.1 + WAVE_PAD.3 - 4.), WAVE_Y[j]);
        seen[WAVE_Y[j]] = true;
    }
    for i in 0..9 {
        let x = TRANSFER.0 + (TRANSFER.2 * i as f32 / 8.).clamp(1., TRANSFER.2 - 1.);
        assert_eq!(
            hit(Page::Effects, None, x, TRANSFER.1 + 20.),
            Some(Hit::Value(Value::Knob(SHAPE + i)))
        );
        seen[SHAPE + i] = true;
    }
    let mut orbit = view();
    orbit.selected = Some(0);
    for key in [196, 197].into_iter().chain(ORBIT_OPTIONS) {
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
            hit(Page::OscMod(0), None, x + w / 2., y + h / 2.),
            Some(Hit::Value(Value::Knob(key)))
        );
        assert!(!seen[key]);
        seen[key] = true;
    });
    let mut matrix_ui = view();
    matrix_ui.page = Page::OscMod(0);
    for key in matrix_controls() {
        let (x, y, w, h) = network_cell(key);
        assert_eq!(
            matrix_ui.hit_at(x + w * 0.5, y + h * 0.5),
            Some(Hit::Value(Value::Knob(key)))
        );
        seen[key] = true;
    }
    matrix_ui.page = Page::Noise(0);
    assert_eq!(
        matrix_ui.hit_at(NOISE_LEVEL.0 + 5., NOISE_LEVEL.1 + 5.),
        Some(Hit::Value(Value::Knob(AUX)))
    );
    seen[AUX] = true;
    for j in 0..FILTERS {
        let view = ViewState {
            expanded_filter: j,
            loop_open: false,
            cloud: [false; 3],
        };
        for (n, k) in core_corners(j).into_iter().enumerate() {
            let r = core_rect(j, n, j);
            assert_eq!(
                hit_for_view(
                    Page::Filters,
                    [Kind::Table; 3],
                    view,
                    None,
                    r.0 + 10.,
                    r.1 + 10.
                ),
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
        let expected = if k == MIX {
            Page::Paths
        } else {
            Page::OscMod(0)
        };
        assert_eq!(page, expected);
        assert!(pads::Pad::find(page, [Kind::Table; 3], ViewState::default(), k + 1).is_some());
        seen[curve_y(k)] = true;
    }
    assert_eq!(GROUPS[0].0, 0);
    assert!(GROUPS.windows(2).all(|g| g[0].0 < g[1].0));
    seen[BLEND_X] = true;
    seen[BLEND_Y] = true;
    matrix_ui.page = Page::Motion(MAIN_MOD);
    matrix_ui.controls.design.write().input.thru = crate::input::ThruMode::AudioGate;
    for (k, r) in [
        (AUDIO_EXT_MAIN, audio_bus_rate(0)),
        (AUDIO_EXT_AUX, audio_bus_rate(1)),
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
    for j in 0..2 {
        let k = AUDIO + j;
        matrix_ui.page = Page::Motion(j);
        let r = motion_bar(k);
        assert_eq!(
            matrix_ui.hit_at(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5),
            Some(Hit::Value(Value::Knob(k)))
        );
        seen[k] = true;
    }
    matrix_ui.page = Page::Motion(AMP_SOURCES[0]);
    for (x, y, w, h) in [ENV_LINK, ENV_PAGE_LINK] {
        assert_eq!(
            matrix_ui.hit_at(x + w * 0.5, y + h * 0.5),
            Some(Hit::Value(Value::Knob(AMP_LINK)))
        );
    }
    seen[AMP_LINK] = true;
    assert!(editing_linked(&matrix_ui.sound().knobs));
    knobs(matrix_ui.page, |k, (x, y, w, h), _| {
        if let Some(row) = env_index(k) {
            let linked = LINK_ADSR + (k - ADSR[row]);
            assert_eq!(
                matrix_ui.hit_at(x + w * 0.5, y + h * 0.5),
                Some(Hit::Value(Value::Knob(linked)))
            );
            seen[linked] = true;
        }
    });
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
            (scene_name(i), Hit::Cue(FIRST + i)),
            (arm(i), Hit::Arm(i)),
        ] {
            assert_eq!(
                hit(Page::Oscillators(0), Some(i), r.0 + 8., r.1 + 22.),
                Some(h)
            );
        }
    }
}

#[test]
fn header_output_knob_drags_vertically_and_undoes_as_one_gesture() {
    let mut ui = view();
    // Edit a scene directly since this test has no host to apply parameter writes.
    ui.controls.set_solo(Some(0));
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    let (x, y) = (OUTPUT.0 + OUTPUT.2 - 22., OUTPUT.1 + OUTPUT.3 * 0.5);
    assert_eq!(ui.hit_at(x, y), Some(Hit::Value(Value::Knob(OUT))));
    assert!(ui.hit_at(OUTPUT_SCOPE.0 + 8., y).is_none());
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    for dy in [6., 12.] {
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y - dy), x, y - dy);
    }
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y - 12.);
    assert!(ui.sound().knobs[OUT] > before.knobs[OUT]);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), before);
}

#[test]
fn header_tabs_remember_editors_and_active_tabs_go_home_without_sound_edits() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    assert_eq!(SIZE, (1436., 764.));
    assert_eq!(
        TABS.map(|(_, name)| name),
        ["Orbit", "Oscillators", "Filters", "Flow", "Effects"]
    );
    assert_eq!(ui.page, Page::Oscillators(0));
    for (i, &(home, _)) in TABS.iter().enumerate() {
        assert_eq!(tab(i).1 + tab(i).3 * 0.5, INPUTS.1 + INPUTS.3 * 0.5);
        assert_eq!(tab(i).2, INPUTS.2);
        assert!((tab(i + 1).0 - tab(i).0 - INPUTS.2).abs() < 0.001);
        tap(&mut ui, &mut ev, tab(i));
        assert_eq!(ui.page, home);
        assert_eq!(ui.page.section_index(), Some(i));
    }
    tap(&mut ui, &mut ev, tab(1));
    tap(&mut ui, &mut ev, osc_wave(2));
    for (r, page) in [
        (Detail::Unison.rect(Detail::Engine), Page::Unison(2)),
        (NOISE_TAB, Page::Noise(2)),
        (OSC_MOD_TAB, Page::OscMod(2)),
        (RESONANCE_TAB, Page::Resonance(2)),
    ] {
        tap(&mut ui, &mut ev, r);
        assert_eq!(ui.page, page);
        assert!(ui.slide.is_none());
        assert_eq!(ui.page.section_index(), Some(1));
        tap(&mut ui, &mut ev, tab(2));
        tap(&mut ui, &mut ev, tab(1));
        assert_eq!(ui.page, page);
        tap(&mut ui, &mut ev, tab(1));
        assert_eq!(ui.page, Page::Oscillators(2));
    }
    ui.open_page(Page::Matrix);
    ui.matrix.scroll(37);
    tap(&mut ui, &mut ev, tab(2));
    tap(&mut ui, &mut ev, ROUTE_LINKS[1].0);
    assert_eq!(ui.page, Page::Matrix);
    assert_eq!(ui.matrix.first(), 37);
    assert_eq!(ui.sound(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn group_headers_open_matching_editors_and_collapsible_rows_expand() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    for group in ModGroup::ALL {
        tap(&mut ui, &mut ev, group.header_rect());
        assert_eq!(ui.page, Page::Motion(group.default_source()), "{group:?}");
        assert!(ui.selected.is_none());
        if let Some(col) = ModGroup::collapsible_for(group.default_source()) {
            let sources = col.sources();
            for (row, &src) in sources.iter().enumerate() {
                let current_exp = match ui.page {
                    Page::Motion(cur) => sources.iter().position(|&id| id == cur).unwrap(),
                    _ => unreachable!(),
                };
                if row != current_exp {
                    let r = collapsible_row(row, current_exp, sources.len(), col.collapsed_height());
                    tap(&mut ui, &mut ev, motion_expand_btn(r));
                    assert_eq!(ui.page, Page::Motion(src), "{group:?} row {row}");
                }
                if (11..=12).contains(&src) {
                    assert_eq!(ui.generator(), src - 11);
                }
            }
            // Re-opening the group via the rail header returns to the last expanded row.
            let last = *sources.last().unwrap();
            ui.open_page(Page::Oscillators(0));
            tap(&mut ui, &mut ev, group.header_rect());
            assert_eq!(ui.page, Page::Motion(last));
        }
    }
    ui.open_page(Page::Oscillators(0));
    for osc in 0..3 {
        let (x, y, ..) = osc_header(osc);
        tap(&mut ui, &mut ev, (x + 32., y + 5., 46., 25.));
        assert!(ui.slide.is_none() || osc == 0);
        assert_eq!(ui.page, Page::Oscillators(osc));
        tap(&mut ui, &mut ev, osc_wave((osc + 1) % 3));
        assert_eq!(ui.page, Page::Oscillators((osc + 1) % 3));
        tap(&mut ui, &mut ev, tab(1));
        assert_eq!(ui.page, Page::Oscillators((osc + 1) % 3));
    }
    assert_eq!(ui.sound(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn active_routes_reveal_destinations_and_inspector_returns_from_scene_inputs() {
    let mut ui = view();
    // A bypassed, unrouted effect has only a header until enabled.
    for u in 0..UNITS {
        set_live(&mut ui, effect(u) + crate::effects::POWER, 1.);
    }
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
    assert_eq!(ui.page, Page::Oscillators(0));
    assert_eq!(ui.highlight.unwrap().0, FRAME_POSITION);
    assert_eq!(N, 583);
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
        } else if let Some(j) = FILTER_KEYS.iter().position(|&cut| cut + 1 == i) {
            assert_eq!(actual, Some(FILTER_KEYS[j]));
            ui.selected = Some(0);
            let ov = filter_mod_overlay(j, j, true);
            let hit = ui.raw_hit_at(ov.0 + ov.2 / 2., ov.1 + ov.3 / 2.);
            assert_eq!(events::destination(hit), Some(i));
            ui.selected = None;
        } else if let Some(j) = FILTER_MODE_Y.iter().position(|&k| k == i) {
            assert_eq!(actual, Some(FILTER_KEYS[j] + 2));
            ui.selected = Some(0);
            let hit = ui.raw_hit_at(r.0 + r.2 / 2., r.1 + 0.75 * r.3);
            assert_eq!(events::destination(hit), Some(i));
            ui.selected = None;
        } else if i == IN_GATE_THRESH {
            assert_eq!(h, Some(Hit::InputAction(InputControl::Trigger(2))));
            assert_eq!(
                ui.controls.design.read().input.thru,
                crate::input::ThruMode::Midi
            );
        } else if let Some(j) = WAVE_Y.iter().position(|&k| k == i) {
            // The pad has one unarmed hit target. With a source armed the
            // lower half routes to Y and the upper half routes to X.
            assert_eq!(actual, Some(WAVE_X[j]));
            ui.selected = Some(0);
            let hit = ui.raw_hit_at(r.0 + r.2 / 2., r.1 + 0.75 * r.3);
            assert_eq!(events::destination(hit), Some(i));
            ui.selected = None;
        } else if env_index(i).is_some() {
            assert_eq!(actual, Some(env_edit_key(&before.knobs, i)));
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
        assert_eq!(ui.highlight.unwrap().0, row(slot));
        assert_eq!(ui.inspector.target, Value::Morph(slot));
    }
    assert!(ui.inspector.open);
    ui.inspector.set(Value::Knob(CUTOFF));
    ui.inspector.first = 1;
    ui.inspector.pinned = false;
    let chip = (0..SLOTS.len())
        .map(|i| (RAIL_IN_X + 27. * i as f32, 175., 23., 24.))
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
    assert_eq!(Page::Active.section_index(), None);
    assert_eq!(MATRIX_TOTAL, DESTINATIONS.len() + SLOTS.len());
    // Use a position between group boundaries and a cell away from row one.
    let target = MATRIX_FM + 1;
    let offset = matrix_index(target) - 1;
    ui.input(
        &mut ev,
        &WindowEvent::MouseScroll(0., -(offset as f32)),
        400.,
        205.,
    );
    tap(&mut ui, &mut ev, matrix(1, 4));
    let key = Value::Depth(4, target);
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
    assert_eq!(ui.matrix.first(), SLOTS.len() + offset);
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
    tap(&mut ui, &mut ev, tab(2));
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
    for &i in &DESTINATIONS[1..32] {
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
    let (mx, my, _, _) = scene_name(1);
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
        ui.orbit_menu = ORBIT_MOTION_SOURCES.contains(&s);
        let (x, y, _, _) = source(s);
        tab(&mut ui, x + 9., y + 10.);
        assert_eq!(ui.selected, Some(s));
        tab(&mut ui, cut_x, cut_y);
        assert_eq!(ui.selected, None);
        tab(&mut ui, cut_x, cut_y);
        assert_eq!(ui.selected, Some(s));
        tab(&mut ui, cut_x, cut_y);
    }
    ui.orbit_menu = false;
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
        connection(0, 3)
    } else {
        connection(5, 2)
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
    let folder = std::env::var_os("TABLEAU_PREVIEW_OUTPUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/tableau"));
    std::fs::create_dir_all(&folder).unwrap();
    let mut ui = view();
    if preview.as_deref() == Some("OrbitStudy") {
        let output = std::env::var_os("TABLEAU_ORBIT_OUTPUT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| folder.join("orbit-preview"));
        return paint::galaxy::study::render(ui, &output);
    }
    if preview.as_deref() == Some("MotionGroups") {
        let mut gl = pleasant_ui::preview::OffscreenGl::new();
        ui.controls.design.write().gestures[0].apply_recipe(0);
        ui.controls.design.write().generators[0].mode = 1;
        for (name, page, light) in [
            ("MotionRailDark", Page::Oscillators(0), false),
            ("MotionRailLight", Page::Oscillators(0), true),
            ("MotionMacros1", Page::Motion(9), false),
            ("MotionMacros3", Page::Motion(11), false),
            ("MotionLfo1", Page::Motion(0), false),
            ("MotionLfo3", Page::Motion(15), false),
            ("MotionEnv5", Page::Motion(17), false),
            ("MotionRandom", Page::Motion(7), false),
            ("MotionExpression", Page::Motion(PRESSURE), false),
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
    if preview.as_deref() == Some("Rack") {
        use crate::effects::{CHORUS, ChorusMode, DELAY, PHASER, POWER, REVERB};
        let mut gl = pleasant_ui::preview::OffscreenGl::new();
        ui.page = Page::Effects;
        for name in ["EffectsActive", "EffectsMixed", "DelayPreEQ", "ChorusModes"] {
            ui.rack_detail = (name == "DelayPreEQ").then_some(RackDetail::DelayPreEq);
            for u in 0..UNITS {
                let on = name == "EffectsActive" || !matches!(u, PHASER | REVERB);
                set_live(&mut ui, effect(u) + POWER, if on { 1. } else { 0. });
                let mix = if name == "EffectsMixed" && u == DELAY {
                    0.
                } else {
                    0.6
                };
                set_live(&mut ui, effect(u) + 5, mix);
            }
            if name == "ChorusModes" {
                *ui.controls.edit_chorus_mode() = ChorusMode::AnalogDual;
                ui.rack_open[CHORUS] = true;
                let slot = ui.controls.view_design().order.slot(CHORUS);
                let top = ui.rack_layout().row_rect(slot, 0.).1;
                let r = rack_chorus_chip_in(top);
                ui.menu = ui.menu_for(Hit::ChorusMode, r.0, r.1);
                assert!(ui.menu.is_some());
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
        ui.controls.library.write().engines[0] = Kind::Basic;
        set_live(&mut ui, stack(0), 1.);
        for (name, page, hit) in [
            ("Voices", Page::Oscillators(0), None),
            ("VoiceDepth", Page::Oscillators(0), None),
            ("Engine", Page::Oscillators(0), Some(Hit::Engine(0))),
            ("EngineC", Page::Oscillators(0), Some(Hit::Engine(2))),
            ("Shaper", Page::OscMod(0), Some(Hit::Value(Value::Knob(DRIVE_A)))),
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
        set_live(&mut ui, stack(0), 1.);
        ui.controls.design.write().eco = true;
        for (name, page, target) in [
            ("Sync", Page::Motion(0), motion_bar(RATE_1)),
            ("Free", Page::Oscillators(0), panel_button(0)),
            ("Single", Page::Oscillators(0), ui.locate(stack(0) + 1).unwrap().1),
            ("Core", Page::Filters, core_pad(0, 0)),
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
            ("ThreeEngines", Page::Oscillators(0), false),
            ("ThreeEnginesLight", Page::Oscillators(0), true),
            ("ThreeGranular", Page::Oscillators(0), false),
            ("ThreeAdditive", Page::Oscillators(1), false),
            ("ThreeResynthesis", Page::Oscillators(2), true),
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
    if let Some(name @ ("Initial" | "InitialFilters" | "InitialInputs" | "InputsDrop" | "FullOrbit" | "Feedback" | "Bypass")) = preview.as_deref() {
        if matches!(name, "InitialInputs" | "InputsDrop") {
            ui.page = Page::Motion(MAIN_MOD);
            if name == "InputsDrop" {
                ui.drag = Some(events::Drag::Route(0));
                ui.hover = Some(orbit_screen(ORBIT_GRAPH, ui.controls.design.read().pad.nodes[2]));
                *ui.monitor.preview.write() = Some(Preview::Scene(0, 2, Some(0.65)));
            }
        } else if name == "FullOrbit" {
            ui.open_page(Page::Orbit);
            ui.orbit_slide = None;
            ui.slide = None;
        } else if matches!(name, "InitialFilters" | "Feedback" | "Bypass") {
            ui.page = Page::Filters;
            if name == "Feedback" {
                set_live(&mut ui, FILTER_TONES[0] + 4, 0.4);
                set_live(&mut ui, SERIES, 0.6);
                set_live(&mut ui, PATHS, 0.3);
                set_live(&mut ui, PATHS + 1, 0.55);
                set_live(&mut ui, PATHS + 2, 0.7);
                set_live(&mut ui, PATHS + 3, 0.24);
                ui.hover = Some((56., 598.));
            }
            if name == "Bypass" {
                ui.controls.design.write().bypass.filters = [true, false, true];
            }
            let values = ui.sound().knobs;
            ui.monitor.frame.write().values = values;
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
        gears.live.knobs[199] = 0.;
        gears.bank.save(0, &gears.live);
        gears.macros[2] = 0.5;
        gears.macros[3] = 4. / 6.;
        for (j, slot, expr) in [
            (0, 3, "tri(4*t+d)*(.3+.7*d)"),
            (1, 2, "max(p,v*tri(3*t)*e1)"),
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
        bloom.bank.save(0, &bloom.live);
        bloom.design.curves.shapes[4].mode = 1;
        bloom.design.curves.shapes[4].division = 5;
        bloom.design.curves.shapes[5].division = 7;
        bloom.design.curves.hold[3] = 2;
        for (source, slot, depth) in [(19, 3, 0.76), (20, 2, 0.62)] {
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
            (SERIES, 0.55),
            (PATHS, 0.28),
            (BLEND_X, 0.27),
            (BLEND_Y, 0.39),
            (SEND3 + 2, 1.),
            (CORE_PAD, crate::studio::core_value(4)),
            (CORE_PAD + 6, crate::studio::core_value(13)),
            (CORE_PAD + 3, 0.36),
            (CORE_PAD + 4, 0.53),
            (CORE_PAD + 8, 0.74),
            (CORE_PAD + 9, 0.2),
            (22, 0.37),
            (CURVE_Y, 0.48),
            (48, 0.63),
            (CURVE_Y + 2, 0.25),
            (49, 1.),
            (238, 0.25),
            (222, 0.28),
            (418, 0.55),
            (240, 0.53),
            (241, 0.42),
            (242, 0.77),
            (246, 0.62),
            (247, 0.49),
        ] {
            controls.bank.write().slots[0].as_mut().unwrap().sound.knobs[i] = n;
            let knob = &mut controls.live[CHANNEL[i]].knob;
            *knob = FloatParam::new(knob.name(), n, knob.range());
        }
    }
    if preview.as_deref() == Some("EnvBlend") {
        use nih_plug::prelude::FloatParam;
        let controls = Arc::get_mut(&mut ui.controls).unwrap();
        for kind in ["lfo", "env"] {
            show_route(controls, kind, 0.5);
        }
        let depth = &mut controls.live[CHANNEL[AMP_LINK]].routes[MOD_WHEEL].amount;
        *depth = FloatParam::new(depth.name(), 1., depth.range());
        set_live(&mut ui, AMP_LINK, 0.);
        for (row, start) in ADSR.into_iter().enumerate() {
            set_live(&mut ui, start, [0.08, 0.58, 0.32, 0.16][row]);
            set_live(&mut ui, start + 2, [0.12, 0.8, 0.62, 0.31][row]);
        }
        engine.cc(0, 1, 0.56);
    }
    if preview.as_deref() == Some("Paths") {
        // Show all three traces and the reordered chain without scene motion
        // diverting the preview to a patch with a silent third oscillator.
        let controls = Arc::get_mut(&mut ui.controls).unwrap();
        for source in ["lfo", "env"] {
            show_route(controls, source, 0.5);
        }
        set_live(&mut ui, POS_C + 4, 0.25);
        set_live(&mut ui, BODY, 0.2);
        set_live(&mut ui, AUX, 0.12);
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
        ("Orbit", Page::Oscillators(0), false),
        ("OrbitExpanded", Page::Oscillators(0), false),
        ("OrbitExpandedLight", Page::Oscillators(0), true),
        ("OrbitLight", Page::Oscillators(0), true),
        ("Tone", Page::Filters, false),
        ("ToneLight", Page::Filters, true),
        ("Corners", Page::Filters, false),
        ("Pads", Page::Oscillators(0), true),
        ("Slide", Page::Effects, false),
        ("Paths", Page::Paths, false),
        ("Resonance", Page::Resonance(0), false),
        ("VelocityShape", Page::Motion(VELOCITY), false),
        ("PressureMode", Page::Motion(PRESSURE), false),
        ("SlideFormula", Page::Motion(SLIDE), false),
        ("BrowserSlide", Page::Library, false),
        ("Network", Page::OscMod(0), false),
        ("Timing", Page::Active, false),
        ("ExtraEnvs", Page::Motion(19), false),
        ("Env", Page::Motion(5), true),
        ("EnvUnlinked", Page::Motion(5), false),
        ("EnvBlend", Page::Motion(5), false),
        ("EnvShared", Page::Motion(5), false),
        ("Processor", Page::Motion(9), false),
        ("Macros", Page::Motion(11), false),
        ("Formula", Page::Motion(11), false),
        ("NetworkLight", Page::OscMod(0), true),
        ("LiveOverview", Page::Unison(1), false),
        ("OscHover", Page::Oscillators(1), false),
        ("Accordion", Page::Unison(1), false),
        ("Noise", Page::Noise(0), false),
        ("NoiseLight", Page::Noise(0), true),
        ("UnisonHover", Page::Unison(2), false),
        ("FilterDetail", Page::Filters, false),
        ("SceneAdjust", Page::Oscillators(0), false),
        ("OscC", Page::Oscillators(2), true),
        ("SampleLight", Page::Oscillators(0), true),
        ("OscillatorsLight", Page::Oscillators(0), true),
        ("Inspector", Page::Filters, false),
        ("InspectorLight", Page::Filters, true),
        ("InspectorSlide", Page::Filters, false),
        ("VoiceSlide", Page::Unison(0), false),
        ("Drift", Page::Unison(0), false),
        ("VoiceOffsets", Page::Unison(0), false),
        ("Partials", Page::Oscillators(1), false),
        ("Resynthesis", Page::Oscillators(2), true),
        ("Engines", Page::Oscillators(0), false),
        ("EnginesLight", Page::Oscillators(0), true),
        ("MixedPaths", Page::Paths, false),
        ("Curves", Page::Motion(15), false),
        ("CurvesLight", Page::Motion(15), true),
        ("Active", Page::Active, false),
        ("GlideCurves", Page::Library, false),
        ("Presets", Page::Library, false),
        ("PresetsLight", Page::Library, true),
        ("PresetOptions", Page::Library, true),
        ("Banks", Page::Library, false),
        ("Oberheim", Page::Library, true),
        ("Prophet-5", Page::Library, false),
        ("Jupiter-8", Page::Library, true),
        ("CS-80", Page::Library, false),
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
        ("Sources", Page::Oscillators(2), false),
        ("Spectrum", Page::Oscillators(2), false),
        ("SpectrumLight", Page::Oscillators(2), true),
        ("Phase", Page::Oscillators(2), false),
        ("SourceSlide", Page::Oscillators(2), false),
        ("PathsLight", Page::Paths, true),
        ("Sample", Page::Oscillators(0), false),
        ("Effects", Page::Effects, false),
        ("EffectsLight", Page::Effects, true),
        ("EffectRoutes", Page::Matrix, false),
        ("DragEffect", Page::Effects, false),
        ("Takeover", Page::Library, false),
        ("FilterRoutes", Page::Matrix, false),
        ("Motion", Page::Motion(0), false),
        ("MotionLight", Page::Motion(0), true),
        ("Oscillators", Page::Oscillators(0), false),
        ("KnotDepth", Page::Effects, false),
        ("Routes", Page::Matrix, false),
        ("Groups", Page::Matrix, false),
        ("SceneRoutes", Page::Matrix, false),
        ("MatrixLight", Page::Matrix, true),
        ("SourcesLight", Page::Oscillators(0), true),
        ("DriftLight", Page::Unison(0), true),
        ("VoiceSlideLight", Page::Unison(0), true),
        ("SourceSlideLight", Page::Oscillators(0), true),
        ("ActiveLight", Page::Active, true),
        ("Back", Page::Filters, false),
        ("FrameDepth", Page::Oscillators(0), false),
        ("Response", Page::Matrix, false),
        ("ResponseLight", Page::Filters, true),
        ("LongNames", Page::Filters, false),
        ("LongNamesLight", Page::Filters, true),
        ("Audition", Page::Filters, false),
        ("OrbitMenu", Page::Library, false),
        ("OrbitMenuLight", Page::Library, true),
        ("OrbitRoute", Page::Motion(0), false),
        ("OrbitRouteLight", Page::Motion(0), true),
        ("OrbitRecord", Page::Oscillators(0), false),
        ("OrbitRecordLight", Page::Oscillators(0), true),
        ("Silent", Page::Library, false),
        ("SilentLight", Page::Library, true),
        ("NoiseInput", Page::Noise(0), false),
    ] {
        if let Some(names) = &preview {
            if !names.split(',').any(|n| n.trim() == name) {
                continue;
            }
        }
        ui.page = page;
        ui.orbit_expanded = name.starts_with("OrbitExpanded");
        if name == "NoiseInput" {
            ui.controls.design.write().input.aux_send = crate::input::AuxSendSource::Both;
        }
        ui.set_orbit_latch(ui.orbit_expanded);
        if matches!(name, "EnvUnlinked" | "EnvShared") {
            set_live(&mut ui, AMP_LINK, 0.);
            ui.monitor.frame.write().values[AMP_LINK] = 0.;
            ui.monitor.frame.write().knobs[AMP_LINK] = 0.;
            let mut design = ui.controls.design.write();
            if name == "EnvShared" {
                design
                    .amp_routing
                    .targets
                    .fill(crate::modulation::AmpTarget::OscA);
                design.amp_routing.targets[0] = crate::modulation::AmpTarget::OscABCFeed;
                design.amp_routing.ops[2] = crate::modulation::AmpOp::Multiply;
            }
        }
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
                [Kind::Sample, Kind::Additive, Kind::Resynthesis]
            } else if name == "LiveOverview" {
                [Kind::LiveCloud; 3]
            } else {
                [Kind::Table; 3]
            };
        }
        let at = std::time::Instant::now() - std::time::Duration::from_millis(77);
        ui.slide = match name {
            "Slide" | "BrowserSlide" => Some((Page::Oscillators(0), at)),
            "VoiceSlide" | "VoiceSlideLight" => Some((Page::Paths, at)),
            _ => None,
        };
        ui.inspector.open = name.starts_with("Inspector")
            || matches!(name, "Tone" | "Pads" | "SceneInspector" | "Timing");
        ui.inspector.slide = (name == "InspectorSlide").then_some(at);
        ui.rack_detail = matches!(name, "Slide" | "EQ" | "EQLight")
            .then_some(RackDetail::DelayPreEq);
        ui.drag = None;
        ui.hover = None;
        ui.accordion = (name == "Accordion").then(|| {
            (
                Detail::Engine.shares(),
                std::time::Instant::now() - std::time::Duration::from_millis(121),
            )
        });
        if name == "SceneAdjust" {
            ui.drag = Some(events::Drag::Adjust {
                key: Value::Morph(3),
                last: (0., 0.),
                n: 0.53,
                started: true,
            });
        }
        if name == "UnisonHover" {
            let r = Detail::Engine.rect(Detail::Unison);
            ui.hover = Some((r.0 + 3., r.1 + 14.));
        }
        if name == "OscHover" {
            let r = osc_column(2);
            ui.hover = Some((r.0 + 2., r.1 + r.3 - 5.));
        }
        if name == "VoiceOffsets" {
            ui.hover = Some((455., spread_row(2).1 + 35.));
        }
        if name == "DragEffect" {
            ui.drag = Some(events::Drag::Insert {
                slot: 0,
                grab: 34.,
                start_y: 138.,
                moved: true,
            });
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
        if page == Page::Library {
            ui.browser = library::Browser::default();
            ui.browser.refresh_in(None);
        }
        ui.menu = if name == "PressureMode" {
            let btn = gesture_mode_btn(gesture_row_index(PRESSURE));
            ui.menu_for(Hit::GestureMode, btn.0, btn.1)
        } else if name == "GlideCurves" {
            ui.menu_for(Hit::GlideCurve, GLIDE_CURVE.0, GLIDE_CURVE.1)
        } else if name == "Takeover" {
            ui.controls.setup.write().zone = crate::performance::Zone::Lower;
            let menu = ui
                .menu_for(Hit::Takeover, TAKEOVER.0 + 20., TAKEOVER.1 + 13.)
                .unwrap();
            let r = menu.item(2);
            ui.hover = Some((r.0 + 16., r.1 + 15.));
            Some(menu)
        } else if name == "Corners" {
            let (x, y, w, h) = core_rect(0, 0, 0);
            ui.menu_for(Hit::Value(Value::Knob(TONE)), x + w * 0.5, y + h * 0.5)
        } else if matches!(
            name,
            "Banks" | "Oberheim" | "Prophet-5" | "Jupiter-8" | "CS-80"
        ) {
            if name == "Banks" {
                ui.menu_for(Hit::PresetBank, BANK_SELECTOR.0, BANK_SELECTOR.1)
            } else {
                let label = if name == "Oberheim" {
                    "Oberheim Classics"
                } else {
                    name
                };
                let index = ui
                    .browser
                    .banks
                    .iter()
                    .position(|bank| bank.label() == label)
                    .unwrap();
                ui.browser.choose_bank(index);
                None
            }
        } else if name == "PresetOptions" {
            ui.browser.filter_tags = crate::program::tag_mask(&["Pad", "Texture"]);
            ui.browser.filter();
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
        ui.timing = name == "Timing";
        ui.group_menu = name == "Groups";
        if name == "Formula" {
            let mut design = ui.controls.design.write();
            design.generators[0].mode = 5;
            design.generators[0].formula =
                crate::formula::Formula::compile("tri(4*t+d)*(.3+.7*d)").unwrap();
        } else if name == "VelocityShape" {
            ui.controls.design.write().gestures[2].apply_recipe(crate::studio::VELOCITY_CURVE);
        } else if name == "SlideFormula" {
            ui.controls.design.write().gestures[1].mode = crate::studio::ExpressionMode::Formula;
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
                    .jump_group(sound_group(matrix_index(effect(crate::effects::DELAY)))),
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
                ui.hover = Some(orbit_screen(ORBIT_GRAPH, design.pad.path[23]));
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
        if matches!(name, "EnvUnlinked" | "EnvShared") {
            set_live(&mut ui, AMP_LINK, 1.);
            *ui.monitor.frame.write() = demo_frame(&engine, &ui.controls);
            let mut design = ui.controls.design.write();
            design.amp_routing = Default::default();
        }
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
    let toolbar = (tab(0).0, 2., 728. - tab(0).0, 56.);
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
    let dir = std::env::var_os("TABLEAU_DEMO_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/tableau")
        });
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
                    c.cue = IntParam::new(
                        "Cue",
                        value as i32,
                        IntRange::Linear {
                            min: 0,
                            max: SLOTS.len() as i32,
                        },
                    )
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
        c.cue = IntParam::new(
            "Cue",
            cue as i32,
            IntRange::Linear {
                min: 0,
                max: SLOTS.len() as i32,
            },
        );
        let env = routes[connection(5, 2)];
        let lfo = routes[connection(0, 3)];
        show_route(c, "lfo", 0.5 + 0.5 * lfo.depth);
        show_route(c, "env", 0.5 + 0.5 * env.depth);
        show_route(c, "poly", u8::from(env.per_note) as f32);
        ui.matrix.select(if env.active() {
            Value::SceneDepth(5, 2)
        } else {
            Value::SceneDepth(0, 3)
        });
        ui.page = match i {
            0..=118 | 293..=375 => Page::Oscillators(0),
            119..=175 => Page::Filters,
            176..=224 => Page::Paths,
            376..=435 => Page::Oscillators(0),
            225..=259 => Page::Oscillators(2),
            260..=292 => Page::Matrix,
            436..=492 => Page::OscMod(0),
            _ => Page::Library,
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
    let original = *ui.controls.bank.read().scene(2).unwrap();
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
        ui.input(&mut ev, &down, arm(4).0 + 10., arm(4).1 + 12.);
        assert_eq!(ui.armed, Some(4));
        tap(&mut ui, &mut ev, scene_name(2));
        Arc::get_mut(&mut ui.controls).unwrap().cue = nih_plug::prelude::IntParam::new(
            "Cue",
            (FIRST + 2) as i32,
            nih_plug::prelude::IntRange::Linear {
                min: 0,
                max: SLOTS.len() as i32,
            },
        );
        let (page, (x, y, w, h)) = ui.locate(RELEASE).unwrap();
        ui.open_page(page);
        let (x, y) = (x + w / 2., y + h / 2.);
        assert_eq!(ui.hit_at(x, y), Some(Hit::Value(Value::Knob(LINK_ADSR + 3))));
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
    c.cue = nih_plug::prelude::IntParam::new(
        "Cue",
        LIVE as i32,
        nih_plug::prelude::IntRange::Linear {
            min: 0,
            max: SLOTS.len() as i32,
        },
    );
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        ui.input(&mut ev, &down, arm(4).0 + 10., arm(4).1 + 12.);
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert_eq!(ui.armed, None);
    let bank = ui.controls.bank.read();
    let saved = *bank.scene(4).unwrap();
    assert_eq!(*bank.scene(2).unwrap(), original);
    // The initial patch seeds all four independent contours from the linked
    // one, so this gesture writes five releases and no other settings.
    assert!(saved.knobs[LINK_ADSR + 3] > original.knobs[LINK_ADSR + 3]);
    assert_eq!(saved.changes(&original).count(), CONTOURS.len());
    for start in ADSR {
        assert_eq!(saved.knobs[start + 3], saved.knobs[LINK_ADSR + 3]);
    }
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
    let (x, y, _, _) = scene_name(2);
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
    let base = *c.bank.read().scene(0).unwrap();
    for (d, n) in c.live.iter_mut().zip(DESTINATIONS.map(|i| base.knobs[i])) {
        d.knob = FloatParam::new(d.knob.name(), n, d.knob.range());
    }
    let route = &mut c.connections[connection(PRESSURE, 1)].depth;
    *route = FloatParam::new(route.name(), 0.55, route.range());
    for (s, row) in base.depth.iter().enumerate() {
        for (i, &n) in row.iter().enumerate().skip(INPUT_BASE) {
            if retired(i) {
                continue;
            }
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
        ui.orbit_menu = ORBIT_MOTION_SOURCES.contains(&s);
        let r = source(s);
        ui.input(&mut ev, &down, r.0 + 12., r.1 + 12.);
        for i in 0..4 {
            let (x, y, _, _) = scene_name(i);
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
    ui.orbit_menu = false;
}

#[test]
fn wavetable_pencil_commits_on_release_and_cancels_on_escape() {
    let mut ui = view();
    ui.page = Page::Oscillators(2);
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
        ui.expanded_filter = 1;
        let (x, y, w, h) = filter_plot(1, 1);
        let (px, py) = (x + 0.25 * w, y + 0.25 * h);
        ui.input(&mut ev, &down, px, py);
        ui.input(&mut ev, &up, px, py);
        let (ox, oy, ow, oh) = filter_mod_overlay(1, 1, false);
        let r = source(6);
        ui.input(&mut ev, &down, r.0 + 8., r.1 + 8.);
        ui.input(&mut ev, &up, ox + ow * 0.5, oy + oh * 0.5);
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
fn matrix_pre_eq_navigation_follows_rack_detail_and_preserves_the_selected_cell() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let delay = crate::effects::DELAY;
    let mut order = ui.controls.design.read().order;
    let slot = order.ids().iter().position(|&unit| unit == delay).unwrap();
    order.move_to(slot, 0);
    ui.controls.design.write().order = order;
    let before = ui.sound();
    ui.open_page(Page::Effects);
    let top = ui.rack_layout().row_rect(0, 0.).1;
    tap(&mut ui, &mut ev, rack_thin_graph_btn(top));
    assert_eq!(ui.page, Page::Effects);
    assert_eq!(ui.rack_detail, Some(RackDetail::DelayPreEq));
    tap(&mut ui, &mut ev, PRE_EQ_CLOSE_BTN);
    assert_eq!(ui.rack_detail, None);

    let gain = DELAY_PRE_EQ + 2;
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
    assert_eq!(ui.rack_detail, Some(RackDetail::DelayPreEq));
    assert_eq!(ui.highlight.unwrap().0, insert_control(EQ_ROW, 2));
    tap(&mut ui, &mut ev, ROUTE_LINKS[1].0);
    assert_eq!(ui.page, Page::Matrix);
    assert_eq!(ui.matrix.first(), first);
    assert_eq!(ui.matrix.selected(), key);
    let effects = tab(Page::Effects.section_index().unwrap());
    tap(&mut ui, &mut ev, effects);
    assert_eq!(ui.rack_detail, Some(RackDetail::DelayPreEq));
    tap(&mut ui, &mut ev, effects);
    assert_eq!(ui.rack_detail, None);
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
    let mut expected = crate::effects::Order::default().ids();
    expected[..=5].rotate_left(1);
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        let down = WindowEvent::MouseDown(MouseButton::Left);
        let up = WindowEvent::MouseUp(MouseButton::Left);
        ui.input(&mut ev, &down, 90., start);
        ui.input(&mut ev, &up, 90., y);
        assert_eq!(ui.controls.design.read().order.ids(), expected);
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
    assert_eq!(restored.design.read().order.ids(), expected);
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
    ui.page = Page::Library;
    click(&mut ui, &mut ev, VOICING[3].0);
    assert_eq!(ui.controls.playing_mode(), Mode::Legato);
    click(&mut ui, &mut ev, UNDO);
    assert_eq!(ui.controls.playing_mode(), Mode::Poly);
    click(&mut ui, &mut ev, REDO);
    assert_eq!(ui.controls.playing_mode(), Mode::Legato);
    ui.page = Page::Library;
    ui.browser.refresh_in(None);
    let expected = ui.browser.entries[3].name.clone();
    click(&mut ui, &mut ev, preset_row(3));
    assert_eq!(ui.controls.setup.read().name, expected);
    click(&mut ui, &mut ev, UNDO);
    assert_eq!(ui.controls.setup.read().name, "Initial sound");
    ui.page = Page::Oscillators(1);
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

fn click_frame(ui: &mut Surface, ev: &mut EventContext, frame: usize, action: Hit) {
    let Page::Oscillators(osc) = ui.page else {
        panic!()
    };
    let count = ui.frame_count(osc);
    let (l, t, w, h) = FRAME_STRIP;
    let x = l + w * (frame as f32 + 0.5) / count as f32;
    let y = t + h * 0.5;
    ui.input(ev, &WindowEvent::MouseMove(x, y), x, y);
    let (_, r) = frame_actions(frame, count)
        .into_iter()
        .find(|(hit, _)| *hit == action)
        .unwrap();
    let (x, y) = (r.0 + 12., r.1 + 12.);
    ui.input(ev, &WindowEvent::MouseMove(x, y), x, y);
    assert_eq!(ui.hit_at(x, y), Some(action));
    tap(ui, ev, r);
}

#[test]
fn spectral_tools_commit_undo_and_transfer_between_oscillators() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Oscillators(0);
    let mut click = |ui: &mut Surface, tool: TableTool| {
        if matches!(tool, TableTool::Copy | TableTool::Paste) {
            click_frame(
                ui,
                &mut ev,
                if tool == TableTool::Copy { 2 } else { 0 },
                Hit::Wavetable(tool),
            );
            assert_eq!(ui.assets.frame, 0);
            return;
        }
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
    ui.page = Page::Oscillators(1);
    click(&mut ui, TableTool::Paste);
    let source = ui.table_drawing(0);
    assert_eq!(source.cycles[2], ui.table_drawing(1).cycles[0]);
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
    drag(&mut ui, filter_drive_place(0), 0);
    assert!(ui.controls.design.read().filter_post_drive[0]);
    ui.page = Page::Oscillators(0);
    drag(&mut ui, arm(4), 0);
    drag(&mut ui, full_arm(4), 0);
    assert!(ui.controls.library.read().snapshot(FIRST + 4).is_some());
    drag(&mut ui, panel_button(0), 0);
    drag(&mut ui, ORBIT_GRAPH, 60);
    assert!(!ui.record_path);
    assert!((2..=crate::studio::ORBIT_POINTS as u8).contains(&ui.controls.design.read().pad.count));
    drag(&mut ui, UNDO, 0);
    assert_eq!(ui.controls.design.read().pad.count, 0);
    drag(&mut ui, REDO, 0);
    assert!(ui.controls.design.read().pad.count > 0);
    ui.page = Page::Motion(11);
    drag(&mut ui, generator_graph_rect(0, false), 16);
    assert_eq!(ui.controls.design.read().generators[0].mode, 1);
    drag(&mut ui, gen_button(0, 4), 0);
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
    click(&mut ui, motion_expand_btn(mod_env_row(2, 0)));
    assert_eq!(
        ui.hit_at(curve(6).0 + 12., curve(6).1 + 20.),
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
    assert_eq!(ui.sound(), *bank.scene(1).unwrap());
    let mut pan = (0., 0., 0., 0.);
    ui.page = Page::Oscillators(0);
    knobs(ui.page, |k, r, _| {
        if k == 3 {
            pan = r
        }
    });
    click(&mut ui, (pan.0 + pan.2 - 11., pan.1, 4., pan.3));
    assert!(ui.sound().knobs[3] > 0.96);
    assert_eq!(controls.working(), live);
    assert_eq!(
        *controls.bank.read().scene(0).unwrap(),
        *bank.scene(0).unwrap()
    );
    click(&mut ui, UNDO);
    assert_eq!(ui.sound(), *bank.scene(1).unwrap());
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
fn solo_snapshots_detach_and_copy_to_another_scene() {
    let mut ui = view();
    let c = ui.controls.clone();
    let original = *c.design.read();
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
    tap(&mut ui, &mut ev, arm(4));
    tap(&mut ui, &mut ev, full_arm(4));
    assert_eq!(c.solo(), None);
    assert!(c.library.read().snapshot(FIRST + 4).unwrap().tables[0].is_some());
    assert!(c.library.read().tables[0].is_none());
    c.set_solo(Some(0));
    c.bank.write().slots[0] = None;
    assert_eq!(ui.sound(), c.working());
    assert_eq!(c.solo(), None);
}

#[test]
fn source_retrigger_is_independent_undoable_and_saved_with_performance() {
    use crate::performance::Retrigger::*;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Motion(AMP_SOURCES[0]);
    for j in 0..4 {
        let r = env_retrigger(j);
        assert_eq!(ui.hit_at(r.0 + 5., r.1 + 5.), Some(Hit::Retrigger(j)));
        tap(&mut ui, &mut ev, r);
        choose(&mut ui, &mut ev, 1);
        assert_eq!(ui.controls.setup.read().retrigger[j], Always);
        tap(&mut ui, &mut ev, r);
        choose(&mut ui, &mut ev, 2);
        assert_eq!(ui.controls.setup.read().retrigger[j], Hold);
    }
    tap(&mut ui, &mut ev, UNDO);
    let expected = [Hold, Hold, Hold, Always];
    assert_eq!(ui.controls.setup.read().retrigger, expected);
    let saved = Controls::default();
    saved.deserialize_fields(&ui.controls.serialize_fields());
    assert_eq!(saved.setup.read().retrigger, expected);
    tap(&mut ui, &mut ev, REDO);
    assert_eq!(ui.controls.setup.read().retrigger, [Hold; 4]);
}

#[test]
fn amp_routing_is_independent_of_link_and_undoable() {
    use crate::modulation::{AmpOp, AmpTarget};
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Motion(AMP_SOURCES[0]);
    for row in 1..4 {
        tap(&mut ui, &mut ev, env_target(row, 0));
        assert_eq!(
            amp_label(row, ui.controls.design.read().amp_routing.targets[row]),
            SOURCES[AMP_SOURCES[row]]
        );
        tap(&mut ui, &mut ev, env_target(row, row));
    }
    tap(&mut ui, &mut ev, env_op(3));
    choose(&mut ui, &mut ev, 1);
    let routing = ui.controls.design.read().amp_routing;
    assert_eq!(routing.targets, [AmpTarget::OscA; 4]);
    assert_eq!(routing.ops[3], AmpOp::Multiply);
    assert_eq!(ui.oscillator_envelope(0), None);
    assert_eq!(ui.oscillator_envelope(1), None);
    tap(&mut ui, &mut ev, UNDO);
    assert_eq!(ui.controls.design.read().amp_routing.ops[3], AmpOp::Add);
    tap(&mut ui, &mut ev, REDO);
    tap(&mut ui, &mut ev, ENV_PAGE_LINK);
    assert_eq!(ui.controls.design.read().amp_routing, routing);
    let saved = Controls::default();
    saved.deserialize_fields(&ui.controls.serialize_fields());
    assert_eq!(saved.design.read().amp_routing, routing);
    tap(&mut ui, &mut ev, env_target(3, 1));
    let shared = ui.controls.design.read().amp_routing;
    assert_eq!(amp_label(3, shared.targets[3]), "Env 4");
    saved.deserialize_fields(&ui.controls.serialize_fields());
    assert_eq!(saved.design.read().amp_routing, shared);
    tap(&mut ui, &mut ev, env_target(3, 0));
    assert_eq!(
        amp_label(3, ui.controls.design.read().amp_routing.targets[3]),
        "Osc B"
    );
    assert_eq!(ui.oscillator_envelope(1), Some(3));
}

#[test]
fn envelope_link_and_shared_page_preserve_independent_gestures() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    tap(&mut ui, &mut ev, ENV_LINK);
    assert_eq!(ui.page, Page::default());
    assert_eq!(ui.sound().knobs[AMP_LINK], 0.);
    tap(&mut ui, &mut ev, ENV_LINK);
    assert!(editing_linked(&ui.sound().knobs));
    tap(&mut ui, &mut ev, ENV_OPEN);
    assert_eq!(ui.page, Page::Motion(2));
    for row in 0..4 {
        let (x, y, _, _) = env_handle(row);
        assert_eq!(
            ui.hit_at(x + 8., y + 10.),
            Some(Hit::Source(AMP_SOURCES[row]))
        );
        let (x, y, w, h) = source(AMP_SOURCES[row]);
        assert_eq!(
            ui.hit_at(x + w / 2., y + h / 2.),
            Some(Hit::Source(AMP_SOURCES[row]))
        );
        for (x, y, w, _) in env_stages(row, &ui.sound().knobs) {
            assert!(w >= 11.);
            assert_eq!(
                ui.hit_at(x + 5., y + 5.),
                Some(Hit::Source(AMP_SOURCES[row]))
            );
        }
    }
    Value::Knob(ADSR[3]).once(&ui, &mut ev, 0.24);
    for key in ADSR {
        assert_eq!(ui.sound().knobs[key], 0.24);
    }
    let mut before = ui.sound();
    assert_eq!(before.knobs[LINK_ADSR], 0.24);
    before.knobs[AMP_LINK] = 0.;
    tap(&mut ui, &mut ev, ENV_PAGE_LINK);
    assert_eq!(ui.sound().knobs[AMP_LINK], 0.);
    assert_eq!(before, ui.sound());
    Value::Knob(ENV2).once(&ui, &mut ev, 0.61);
    assert_eq!(ui.sound().knobs[ENV2], 0.61);
    assert_eq!(ui.sound().knobs[ATTACK], 0.24);
    Value::Knob(ATTACK).once(&ui, &mut ev, 0.13);
    tap(&mut ui, &mut ev, ENV_PAGE_LINK);
    assert_eq!(Value::Knob(ATTACK).value(&ui), 0.24);
    assert_eq!(ui.sound().knobs[ENV2], 0.61);
    Value::Knob(LINK_ADSR).once(&ui, &mut ev, 0.42);
    tap(&mut ui, &mut ev, ENV_LINK);
    assert_eq!(Value::Knob(ATTACK).value(&ui), 0.13);
    assert_eq!(ui.sound().knobs[ENV2], 0.61);
    assert_eq!(ui.sound().knobs[LINK_ADSR], 0.42);

    let (x, y, _, _) = ENV_PAGE_LINK;
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x + 8., y + 8.);
    ui.input(&mut ev, &WindowEvent::MouseMove(x + 8., y - 82.), x + 8., y - 82.);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x + 8., y - 82.);
    assert!((0.45..0.55).contains(&ui.sound().knobs[AMP_LINK]));
    Value::Knob(AMP_LINK).once(&ui, &mut ev, 0.);
    assert_eq!(ui.sound().drop_depth(AMP_LINK), 1.);
    let (wx, wy, w, h) = source(MOD_WHEEL);
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), wx + w * 0.5, wy + h * 0.5);
    ui.input(&mut ev, &WindowEvent::MouseMove(x + 8., y + 8.), x + 8., y + 8.);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x + 8., y + 8.);
    assert_eq!(ui.sound().depth[MOD_WHEEL][AMP_LINK], 1.);
}

#[test]
fn solo_graph_drag_and_depth_edits_keep_their_own_undo_steps() {
    let mut ui = view();
    ui.page = Page::Motion(2);
    ui.controls.set_solo(Some(0));
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let original = ui.sound();
    let (x, y) = plots::envelope_nodes(&original.knobs, ATTACK, env_plot(0))[1];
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
    assert_eq!(edited.changes(&original).count(), 2 * CONTOURS.len());
    ui.selected = Some(19);
    let mut pan = (0., 0.);
    ui.page = Page::Oscillators(0);
    knobs(ui.page, |key, r, _| {
        if key == 3 {
            pan = (r.0 + r.2 / 2., r.1 + r.3 / 2.);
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
    click(&mut ui, &mut ev, tab(1));
    let previous = ui.page;
    click(&mut ui, &mut ev, PRESET);
    assert_eq!(ui.page, Page::Orbit);
    assert!(ui.orbit_expanded && ui.orbit_panels.presets);
    click(&mut ui, &mut ev, PRESET);
    assert!(!ui.orbit_panels.presets);
    assert_eq!(ui.page, Page::Orbit);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert_eq!(ui.page, previous);
    for (r, page) in [
        (SETTINGS_COG, Page::Library),
        (SETTINGS_COG, previous),
        (ROUTE_LINKS[0].0, Page::Active),
        (ROUTE_LINKS[1].0, Page::Matrix),
    ] {
        click(&mut ui, &mut ev, r);
        assert_eq!(ui.page, page);
        assert_eq!(ui.page.section_index(), page.section_index());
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
fn rail_usage_counts_gates_indirect_sources_and_zero_value_macros() {
    let ui = view();
    let mut p = ui.sound();
    let mut d = ui.controls.view_design();
    p.depth.fill([0.; N]);
    p.knobs[AUDIO..AUDIO + 2].fill(0.);
    p.knobs[POS_A + 4] = 0.4;
    p.knobs[FILTER_SENDS[0]] = 1.;
    p.knobs[AUX] = 0.;
    p.depth[9][CUTOFF] = 0.5;
    *d.modifiers.get_mut(9, CUTOFF) = 16; // LFO 3 as Via.
    let (assigned, used) = ui.rail_usage(&p, &d);
    assert_ne!(assigned & (1 << 9), 0);
    assert_ne!(used & (1 << 9), 0);
    assert_ne!(used & (1 << 15), 0);
    assert_ne!(used & (1 << AMP_SOURCES[0]), 0);
    assert_eq!(used & (1 << AMP_SOURCES[3]), 0);
    assert_eq!(used & (1 << 17), 0);
    *d.modifiers.get_mut(9, CUTOFF) = crate::modulation::MUTE;
    assert_eq!(ui.rail_usage(&p, &d).1 & (1 << 9), 0);
}

#[test]
fn rail_groups_macros_across_top_and_grids_without_overlap() {
    let ui = view();
    assert!(rail_tab(false).0 - MOD_STRIP.0 >= 10.);
    assert!(MOD_STRIP.1 + MOD_STRIP.3 - ROUTE_LINKS[0].0.1 - ROUTE_LINKS[0].0.3 >= 10.);
    let tabs_bottom = rail_tab(false).1 + rail_tab(false).3;
    assert!(tabs_bottom <= MACRO_HEADER.1);
    // 4 macro knobs sit horizontally across the top below the Macros header.
    let mut prev_right = MOD_STRIP.0;
    let macro_y = source(9).1;
    for j in 0..4 {
        let (x, y, w, h) = source(9 + j);
        let (dx, dy, dw, dh) = macro_dial(j);
        assert_eq!(y, macro_y);
        assert!(y >= MACRO_HEADER.1 + MACRO_HEADER.3);
        assert!(x >= prev_right && x + w <= MOD_STRIP.0 + MOD_STRIP.2);
        assert!(dx >= x && dx + dw <= x + w && dy > y && dy + dh <= y + h);
        prev_right = x + w;
    }
    // LFO 1 & 2 share row 1, LFO 3 & 4 share row 2.
    assert_eq!(source(0).1, source(1).1);
    assert!(source(0).0 + source(0).2 < source(1).0);
    assert_eq!(source(15).1, source(16).1);
    assert!(source(15).1 > source(0).1 + source(0).3);
    assert!(source(15).0 + source(15).2 < source(16).0);
    // Random Hold and Smooth sit side by side inside RANDOM_PANEL with rate bars below labels.
    let (rleft, rtop, rwidth, rheight) = RANDOM_PANEL;
    assert!(rleft >= MOD_STRIP.0 && rleft + rwidth <= MOD_STRIP.0 + MOD_STRIP.2);
    assert_eq!(source(7).1, source(8).1);
    assert!(source(7).0 + source(7).2 < source(8).0);
    for s in [7, 8] {
        let (x, y, w, h) = source(s);
        let (l, t, bar_w, bar_h) = motion_bar(RANDOM + s - 7);
        assert!(y >= rtop + 18. && y + h <= rtop + rheight);
        assert!(l >= x && l + bar_w <= x + w && t > y && t + bar_h <= y + h);
        assert_eq!(ui.hit_at(x + 12., y + 8.), Some(Hit::Source(s)));
        assert_eq!(
            ui.hit_at(l + bar_w * 0.5, t + bar_h * 0.5),
            Some(Hit::Value(Value::Knob(RANDOM + s - 7)))
        );
    }
    // All 27 rail sources, group headers, and route links stay inside MOD_STRIP without overlap.
    let mut boxes: Vec<(&str, Rect)> = Vec::new();
    for group in ModGroup::ALL {
        boxes.push((group.title(), group.header_rect()));
    }
    boxes.push(("env_link", ENV_LINK));
    for (r, _, label) in ROUTE_LINKS {
        boxes.push((label, r));
    }
    for s in 0..SOURCES.len() {
        if matches!(
            s,
            MOD_WHEEL | PITCH_WHEEL | CHORD_SIZE | CHORD_SPAN | ORBIT_SPEED..=ORBIT_PROXIMITY
        ) {
            continue;
        }
        boxes.push((SOURCES[s], source(s)));
    }
    for (i, &(name_a, a)) in boxes.iter().enumerate() {
        assert!(
            a.0 >= MOD_STRIP.0
                && a.1 >= tabs_bottom
                && a.0 + a.2 <= MOD_STRIP.0 + MOD_STRIP.2
                && a.1 + a.3 <= MOD_STRIP.1 + MOD_STRIP.3,
            "{name_a} out of MOD_STRIP: {a:?}"
        );
        for &(name_b, b) in &boxes[i + 1..] {
            let overlaps =
                a.0 < b.0 + b.2 && a.0 + a.2 > b.0 && a.1 < b.1 + b.3 && a.1 + a.3 > b.1;
            assert!(!overlaps, "{name_a} {a:?} overlaps {name_b} {b:?}");
        }
    }
}

#[test]
fn source_labels_and_tuning_fields_keep_separate_edit_and_route_targets() {
    let mut ui = view();
    for j in 0..4 {
        let (x, y, w, _) = source(9 + j);
        assert_eq!(ui.hit_at(x + w / 2., y + 8.), Some(Hit::Source(j + 9)));
        let (dx, dy, dw, dh) = macro_dial(j);
        assert_eq!(
            ui.hit_at(dx + dw / 2., dy + dh / 2.),
            Some(Hit::Value(Value::Macro(j)))
        );
    }
    for group in ModGroup::ALL {
        let (hx, hy, hw, hh) = group.header_rect();
        assert_eq!(
            ui.hit_at(hx + hw / 2., hy + hh / 2.),
            Some(Hit::EditGroup(group))
        );
    }
    for j in 0..2 {
        let (x, y, _, _) = source(7 + j);
        assert_eq!(ui.hit_at(x + 25., y + 8.), Some(Hit::Source(7 + j)));
        let (bx, by, bw, bh) = motion_bar(RANDOM + j);
        assert_eq!(
            ui.hit_at(bx + bw / 2., by + bh / 2.),
            Some(Hit::Value(Value::Knob(RANDOM + j)))
        );
    }
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    let before = ui.sound();
    ui.page = Page::Oscillators(0);
    let (_, (x, y, w, h)) = ui.locate(POS_A + 1).unwrap();
    let (px, py) = (x + w / 2., y + h / 2.);
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), px, py);
    assert!((pitch(ui.sound().knobs[1]) - pitch(before.knobs[1]) - 1.).abs() < 1e-4);
    assert_eq!(ui.sound().knobs[3], before.knobs[3]);
    let bent = ui.sound();
    // Option tap toggles Inspector and inspects hovered control without changing its value.
    ui.hover = Some((px, py));
    ui.input(
        &mut ev,
        &WindowEvent::KeyDown(Code::AltLeft, None),
        px,
        py,
    );
    ui.input(
        &mut ev,
        &WindowEvent::KeyUp(Code::AltLeft, None),
        px,
        py,
    );
    assert!(ui.inspector.open && ui.inspector.pinned);
    assert_eq!(ui.inspector.target, Value::Knob(1));
    assert_eq!(ui.sound(), bent);
    // Second Option tap closes Inspector.
    ui.input(
        &mut ev,
        &WindowEvent::KeyDown(Code::AltLeft, None),
        px,
        py,
    );
    ui.input(
        &mut ev,
        &WindowEvent::KeyUp(Code::AltLeft, None),
        px,
        py,
    );
    assert!(!ui.inspector.open);
    *BackendContext::new(&mut cx).modifiers() = Modifiers::SHIFT;
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), px, py);
    assert!((pitch(ui.sound().knobs[1]) - pitch(bent.knobs[1]) - 0.01).abs() < 1e-4);
    *BackendContext::new(&mut cx).modifiers() = Modifiers::empty();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    // Plain double-click resets parameter to default.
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
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), px, py);
    assert_eq!(ui.selected, Some(16));
    assert!(ui.sound().depth[16][1] > 0.);
    assert_eq!(ui.sound().knobs, before.knobs);
    assert_eq!(ui.sound().depth[16][3], before.depth[16][3]);
}

#[test]
fn oscillator_shortcuts_reset_and_fine_tune_while_bypassed() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    ui.page = Page::Oscillators(0);
    ui.controls.set_solo(Some(0));
    ui.controls.library.write().bypass[0] = true;
    let pan = POS_A + 3;
    let r = ui.locate(pan).unwrap().1;
    let (x, y) = (r.0 + 5., r.1 + r.3 * 0.5);
    let before = ui.sound().knobs[pan];
    *BackendContext::new(&mut cx).modifiers() = Modifiers::SHIFT;
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    assert_eq!(ui.sound().knobs[pan], before);
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y - 10.), x, y - 10.);
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        x,
        y - 10.,
    );
    assert!((ui.sound().knobs[pan] - before - 0.0055).abs() < 1e-5);
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), x, y);
    assert!((ui.sound().knobs[pan] - before - 0.0065).abs() < 1e-5);
    for modifier in [
        Modifiers::ALT,
        Modifiers::CTRL,
        #[cfg(target_os = "macos")]
        Modifiers::LOGO,
    ] {
        *BackendContext::new(&mut cx).modifiers() = modifier;
        let mut ev = EventContext::new_with_current(&mut cx, target);
        ui.controls.bank.write().slots[0]
            .as_mut()
            .unwrap()
            .sound
            .knobs[pan] = 0.1;
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
        assert!(ui.drag.is_none() && ui.menu.is_none());
        ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
        let default = ui.controls.live[CHANNEL[pan]]
            .knob
            .default_normalized_value();
        assert_eq!(ui.sound().knobs[pan], default);
    }
    assert!(ui.controls.library.read().bypass[0]);
}

#[test]
fn gesture_bar_shortcuts_keep_other_settings_intact() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    ui.page = Page::Motion(PRESSURE);
    ui.controls.design.write().gestures[0].apply_recipe(0);
    let original = crate::studio::GestureSpec::default();
    ui.controls.design.write().gestures[0].spec = original;
    let row = gesture_row_index(PRESSURE);
    let bar0 = gesture_bar(row, 0);
    let (x, y, w, _) = bar0;
    let (x, y) = (x + 10., y + 10.);
    *BackendContext::new(&mut cx).modifiers() = Modifiers::SHIFT;
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    let next = x + 0.5 * w;
    ui.input(&mut ev, &WindowEvent::MouseMove(next, y), next, y);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), next, y);
    let spec = ui.controls.design.read().gestures[0].spec;
    assert!((spec.curve - original.curve - 0.05).abs() < 1e-5);
    *BackendContext::new(&mut cx).modifiers() = Modifiers::ALT;
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, bar0);
    assert!(ui.controls.design.read().gestures[0].spec == original);
}

#[test]
fn sources_reserve_full_width_pan_fields_on_every_oscillator() {
    assert_eq!(RAIL_WIDTH, 264.);
    assert_eq!(KEYS.0 - (WHEEL_PANEL.0 + WHEEL_PANEL.2), 12.);
    assert_eq!(MOD_STRIP.0 + MOD_STRIP.2 + 12., osc_column(0).0);
    let (x, y, w, h) = OSC_DETAIL;
    for (osc, first) in POSITIONS.into_iter().enumerate() {
        let (page, pan) = view().locate(first + 3).unwrap();
        assert_eq!(page, Page::Oscillators(osc));
        assert!(pan.2 >= 81., "pan width on row {osc}");
        let (_, pitch) = view().locate(first + 1).unwrap();
        let (_, level) = view().locate(first + 4).unwrap();
        assert!(level.0 + level.2 <= pan.0);
        let field = fields::Field::new(first + 3, pan).unwrap();
        assert_eq!(field.value(pan.0 + pan.2 / 2.), 0.5);
        assert_eq!(field.value(pan.0), 0.);
        assert_eq!(field.value(pan.0 + pan.2), 1.);
        assert!(retired(first + 2));
        assert!(pan.0 + pan.2 <= pitch.0);
        assert!(pitch.0 + pitch.2 < x + w);
        let mut found = 0;
        knobs(Page::Oscillators(osc), |key, r, _| {
            if !(first + 1..first + 5).contains(&key) {
                return;
            }
            assert!(r.0 >= x && r.0 + r.2 <= x + w && r.1 >= y && r.1 + r.3 <= y + h);
            found += 1;
        });
        assert_eq!(found, 3);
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
    ui.page = Page::OscMod(0);
    path_controls(|key, r| {
        if key == 175 {
            tap(&mut ui, &mut ev, r);
            choose(&mut ui, &mut ev, 2);
            assert_eq!(ui.sound().knobs[key], 0.75);
        }
    });
    knobs(Page::OscMod(0), |key, r, _| {
        if DRIVES.contains(&key) {
            let (x, y) = (r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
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
    ui.page = Page::Effects;
    ui.set_rack_view(Some(crate::effects::SHAPER));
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
    assert_eq!(ui.history.undo.len(), 5);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), before);
    ui.controls.set_solo(Some(0));
    ui.controls.library.write().engines[0] = Kind::Sample;
    ui.controls.library.write().clips[0] = Some(Arc::new(crate::assets::Clip::strike()));
    ui.controls.bank.write().slots[0]
        .as_mut()
        .unwrap()
        .sound
        .knobs[GRAIN] = 0.5;
    ui.page = Page::Oscillators(0);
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
    let row_x = spread_row(0).0 + spread_row(0).2 * 0.5;
    let drag = |ui: &mut Surface, ev: &mut EventContext, y: f32, dy: f32| {
        ui.input(ev, &WindowEvent::MouseDown(MouseButton::Left), row_x, y);
        ui.input(ev, &WindowEvent::MouseMove(row_x, y + dy), row_x, y + dy);
        ui.input(ev, &WindowEvent::MouseUp(MouseButton::Left), row_x, y + dy);
    };
    for i in 0..3 {
        let key = crate::unison::SpreadRow::Osc {
            osc: 0,
            row: i,
            stack: false,
        }
        .key();
        let r = spread_row(i);
        ui.reveal(Value::Depth(0, key));
        assert_eq!(ui.page, Page::Unison(0));
        assert_eq!(ui.highlight.unwrap().0, r);
        // The reveal opens the accordion before the first drag.
        ui.accordion = None;
        let y = r.1 + r.3 * 0.5;
        let before = ui.sound();
        drag(&mut ui, &mut ev, y, -24.);
        assert!(ui.sound().knobs[key] > before.knobs[key]);
        assert_eq!(ui.history.undo.len(), 1);
        ui.history_step(&mut ev, false);
        assert_eq!(ui.sound(), before);
    }
    let key = crate::unison::SpreadRow::Osc {
        osc: 0,
        row: 1,
        stack: false,
    }
    .key();
    let y = spread_row(1).1 + 22.;
    let amount = ui.sound().knobs[key];
    let (x, top, _, _) = source(1);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        x + 15.,
        top + 10.,
    );
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), row_x, y);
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
    assert_eq!(ui.highlight.unwrap().0, ui.locate(BODY).unwrap().1);
    assert_eq!(ui.page, Page::Resonance(0));
}

#[test]
fn scene_row_cues_across_the_old_dial_area_and_keeps_arm_and_solo_separate() {
    let mut ui = view();
    for i in 0..SLOTS.len() {
        let (x, y, _, h) = scene_name(i);
        let cy = y + h / 2.;
        for (pos, target) in [
            (x + 40., Hit::Cue(FIRST + i)),
            (arm(i).0 + 13., Hit::Arm(i)),
            (solo(i).0 + 13., Hit::Solo(i)),
            (row(i).0 + 24., Hit::Cue(FIRST + i)),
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
            if ORBIT_MOTION_SOURCES.contains(&s) {
                continue;
            }
            let (x, y, w, h) = source(s);
            assert!(x >= MOD_STRIP.0 && x + w <= MOD_STRIP.0 + MOD_STRIP.2);
            assert!(
                y >= MOD_STRIP.1
                    && y + h
                        <= if matches!(s, PITCH_WHEEL | MOD_WHEEL) {
                            wheel_rect(1).1
                        } else if matches!(s, CHORD_SIZE | CHORD_SPAN) {
                            WHEEL_PANEL.1 + WHEEL_PANEL.3
                        } else {
                            MOD_STRIP.1 + MOD_STRIP.3
                        }
            );
            assert_eq!(
                ui.hit_at(x + 12., y + 10.),
                Some(Hit::Source(s)),
                "{page:?}"
            );
        }
    }
    for link in [path_filter(0), path_filter(1), path_filter(2), PATH_MIX_NODE] {
        ui.page = Page::Paths;
        tap(&mut ui, &mut ev, link);
        assert_eq!(ui.page, Page::Filters);
    }
    for drive in DRIVES.into_iter().chain([MIX]) {
        ui.reveal(Value::Knob(drive));
        assert_eq!(
            ui.page,
            if drive == MIX {
                Page::Paths
            } else {
                Page::OscMod(0)
            }
        );
        assert_eq!(ui.inspector.target, Value::Knob(drive));
    }
    ui.page = Page::Motion(0);
    tap(&mut ui, &mut ev, motion_expand_btn(lfo_row(2, 0)));
    assert_eq!(ui.page, Page::Motion(15));
    ui.page = Page::Paths;
    tap(&mut ui, &mut ev, path_preview(2));
    assert_eq!(ui.page, Page::Oscillators(2));
    assert_eq!(ui.highlight.unwrap().0, osc_column(2));
    assert!(ui.history.undo.is_empty());
    ui.page = Page::Library;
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
fn mono_priority_and_glide_controls_are_undoable_preset_choices() {
    use crate::performance::{GlideCurve, GlideMode, Priority, Setup};
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Library;
    tap(&mut ui, &mut ev, VOICING[2].0);
    tap(&mut ui, &mut ev, PRIORITY);
    choose(&mut ui, &mut ev, 1);
    tap(&mut ui, &mut ev, GLIDE_MODE);
    choose(&mut ui, &mut ev, 1);
    tap(&mut ui, &mut ev, GLIDE_CURVE);
    choose(&mut ui, &mut ev, 3);
    let saved = serde_json::to_vec(&*ui.controls.setup.read()).unwrap();
    let loaded = serde_json::from_slice::<Setup>(&saved).unwrap();
    assert_eq!(loaded.priority, Priority::Low);
    assert_eq!(loaded.glide_mode, GlideMode::Rate);
    assert_eq!(loaded.glide_curve, GlideCurve::SCurve);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.controls.setup.read().glide_curve, GlideCurve::Linear);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.controls.setup.read().glide_mode, GlideMode::Time);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.controls.setup.read().priority, Priority::Last);
    ui.history_step(&mut ev, true);
    assert_eq!(ui.controls.setup.read().priority, Priority::Low);
}

#[test]
fn frame_overlay_keeps_the_target_at_both_edges_of_a_full_strip() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Oscillators(0);
    let mut drawing = ui.table_drawing(0);
    let last = drawing.cycles[2].clone();
    drawing.cycles.resize(60, last.clone());
    ui.publish_table(0, drawing).unwrap();
    ui.assets.frame = 30;
    click_frame(&mut ui, &mut ev, 59, Hit::Wavetable(TableTool::Copy));
    assert_eq!(ui.assets.clipboard.as_ref(), Some(&last));
    click_frame(&mut ui, &mut ev, 0, Hit::Wavetable(TableTool::Paste));
    assert_eq!(ui.table_drawing(0).cycles[0], last);
    assert_eq!(ui.assets.frame, 30);
    let (_, r) = frame_actions(0, 60)[2];
    assert_eq!(ui.hit_at(r.0 + 5., r.1 + 5.), None);
    ui.input(&mut ev, &WindowEvent::MouseLeave, 0., 0.);
    assert_eq!(ui.hit_at(r.0 + 5., r.1 + 5.), Some(Hit::Pencil));
}

#[test]
fn frame_strip_scrubs_across_all_frames_without_changing_playback_or_undo() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, tab(1));
    tap(&mut ui, &mut ev, osc_wave(2));
    assert_eq!(ui.page, Page::Oscillators(2));
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert_eq!(ui.page, Page::Oscillators(2));
    tap(&mut ui, &mut ev, osc_wave(2));
    click_frame(&mut ui, &mut ev, 0, Hit::DuplicateFrame);
    assert_eq!(ui.frame_count(2), 6);
    assert_eq!(ui.assets.frame, 1);
    click_frame(&mut ui, &mut ev, 1, Hit::DeleteFrame);
    assert_eq!(ui.frame_count(2), 5);
    for _ in 0..5 {
        click_frame(&mut ui, &mut ev, 0, Hit::DuplicateFrame);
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
    ui.open_page(Page::Oscillators(1));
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
        assert_eq!(
            hit(Page::Library, None, x + 2., y + 2.),
            Some(Hit::LibraryOption(option))
        );
    }
    ui.open_page(Page::Library);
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
    tap(&mut ui, &mut ev, SETTINGS_COG);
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
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -3.), 200., 300.);
    assert_eq!(ui.browser.first, 3);
    // Drag scrollbar thumb to bottom of unified list
    let x = PRESET_TRACK.0 + 8.;
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, 160.);
    ui.input(&mut ev, &WindowEvent::MouseMove(x, 599.), x, 599.);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, 599.);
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
    for &i in &DESTINATIONS[..12] {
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
    // The user preset shadows a built-in of the same name.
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

    ui.browser.filter_tags = tag_mask(&["Deep"]);
    ui.browser.refresh_in(Some(&folder));
    assert_eq!(ui.browser.entries.len(), 101);
    assert!(ui
        .browser
        .entries
        .iter()
        .all(|e| e.tags & tag_mask(&["Pad"]) != 0));

    ui.browser.filter_tags = tag_mask(&["Cosmic"]);
    ui.browser.refresh_in(Some(&folder));
    assert_eq!(ui.browser.entries.len(), 17);
    assert!(ui
        .browser
        .entries
        .iter()
        .all(|e| e.tags & tag_mask(&["Deep"]) != 0));

    ui.browser.filter_tags = tag_mask(&["Percussion"]);
    ui.browser.refresh_in(Some(&folder));
    assert_eq!(ui.browser.entries.len(), 128);

    ui.browser.filter_tags = tag_mask(&["Pluck"]);
    ui.browser.refresh_in(Some(&folder));
    assert_eq!(ui.browser.entries.len(), 168);

    ui.browser.filter_tags = tag_mask(&["Brass"]);
    ui.browser.refresh_in(Some(&folder));
    assert_eq!(ui.browser.entries.len(), 67);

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
    let (tags, _) = ui.browser.meta_for("Acid diode");
    assert!(ui
        .browser
        .set_tags_in(Some(&folder), "Acid diode", tags | (1 << 10))); // Hybrid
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
    drop(emitted);

    // A partial Motion load must bring the blend and both endpoints.
    changes.borrow_mut().clear();
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        ui.browser.load_parts = 1 << 2;
        ui.browser.filter_tags = tag_mask(&["Deep"]);
        ui.browser.first = 0;
        ui.browser.refresh_in(Some(&folder));
        tap(&mut ui, &mut ev, preset_row(0));
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let link = ui.controls.live[CHANNEL[AMP_LINK]].knob.as_ptr();
    assert!(changes.borrow().iter().any(|&(ptr, value)| ptr == link && value == 0.));

    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn preset_arrows_follow_filters_and_apply_the_voicing_override() {
    use crate::performance::Mode;
    let mut ui = view();
    ui.page = Page::Library;
    ui.browser.filter_tags = crate::program::tag_mask(&["Deep"]);
    ui.browser.refresh_in(None);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    assert_eq!(*ui.controls.mode_override.read(), None);
    tap(&mut ui, &mut ev, VOICING[3].0);
    assert_eq!(ui.controls.playing_mode(), Mode::Legato);
    assert_eq!(ui.controls.setup.read().mode, Mode::Poly);
    for i in 0..=PRESET_ROWS {
        ui.input(
            &mut ev,
            &WindowEvent::KeyDown(Code::ArrowDown, None),
            0.,
            0.,
        );
        assert_eq!(ui.controls.setup.read().name, ui.browser.entries[i].name);
        assert_eq!(ui.controls.playing_mode(), Mode::Legato);
    }
    assert_eq!(ui.browser.first, 1);
    assert_eq!(ui.controls.setup.read().mode, Mode::Poly);
    tap(&mut ui, &mut ev, VOICING[0].0);
    assert_eq!(ui.controls.playing_mode(), Mode::Poly);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::ArrowUp, None), 0., 0.);
    assert_eq!(
        ui.controls.setup.read().name,
        ui.browser.entries[PRESET_ROWS - 1].name
    );
    assert_eq!(ui.controls.playing_mode(), Mode::Poly);
}

#[test]
fn preset_voicing_override_is_per_instance_and_restores_the_current_patch() {
    use crate::performance::Mode;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.open_page(Page::Library);
    ui.browser.refresh_in(None);
    ui.controls.setup.write().mode = Mode::Legato;
    tap(&mut ui, &mut ev, VOICING[1].0);
    assert_eq!(ui.controls.playing_mode(), Mode::Poly);
    assert!(matches!(ui.state(Hit::Priority), ControlState::Quiet(_)));
    ui.browser.filter_tags = crate::program::tag_mask(&["Deep"]);
    ui.browser.filter();
    ui.browser.load_parts = 1 << 3;
    tap(&mut ui, &mut ev, preset_row(0));
    assert_eq!(ui.controls.setup.read().mode, Mode::Legato);
    assert_eq!(ui.controls.playing_mode(), Mode::Poly);
    let restored = Controls::default();
    restored.deserialize_fields(&ui.controls.serialize_fields());
    assert_eq!(restored.playing_mode(), Mode::Poly);
    assert_eq!(restored.setup.read().mode, Mode::Legato);
    tap(&mut ui, &mut ev, VOICING[0].0);
    assert_eq!(ui.controls.playing_mode(), Mode::Legato);
    tap(&mut ui, &mut ev, VOICING[2].0);
    ui.browser.load_parts = LOAD_ALL;
    tap(&mut ui, &mut ev, preset_row(0));
    assert_eq!(ui.controls.playing_mode(), Mode::Mono);
    assert_eq!(ui.controls.setup.read().mode, Mode::Poly);
    tap(&mut ui, &mut ev, VOICING[0].0);
    assert_eq!(ui.controls.playing_mode(), Mode::Poly);
    tap(&mut ui, &mut ev, UNDO);
    assert_eq!(ui.controls.playing_mode(), Mode::Mono);
    tap(&mut ui, &mut ev, UNDO);
    assert_eq!(ui.controls.setup.read().mode, Mode::Legato);
    assert_eq!(ui.controls.playing_mode(), Mode::Mono);
}

#[test]
fn preset_sidebar_and_keyboard_sources_share_no_targets_with_hidden_controls() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.inspector.show(true);
    tap(&mut ui, &mut ev, SETTINGS_COG);
    let hit = |ui: &Surface, r: Rect| ui.raw_hit_at(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
    for i in 0..crate::program::TAGS.len() {
        assert_eq!(hit(&ui, filter_tag_chip(i)), Some(Hit::FilterTag(i)));
    }
    for i in 0..LOAD_PARTS.len() {
        assert_eq!(hit(&ui, load_part_chip(i)), Some(Hit::LoadPart(i)));
    }
    for s in [PITCH_WHEEL, MOD_WHEEL, CHORD_SIZE, CHORD_SPAN] {
        assert_eq!(hit(&ui, source(s)), Some(Hit::Source(s)));
    }
    let size = source(CHORD_SIZE);
    let span = source(CHORD_SPAN);
    assert!(size.0 > wheel_rect(1).0 + wheel_rect(1).2);
    assert_eq!(size.0, span.0);
    assert!(size.1 + size.3 < span.1 && span.0 + span.2 < KEYS.0);
    for i in 0..2 {
        assert_eq!(hit(&ui, wheel_rect(i)), Some(Hit::Wheel(i)));
    }
    tap(&mut ui, &mut ev, SETTINGS_COG);
    assert!(ui.inspector.open);
    assert_eq!(hit(&ui, rail_tab(false)), Some(Hit::Rail(false)));
    tap(&mut ui, &mut ev, rail_tab(false));
    let (x, y, _, _) = source(0);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        x + 8.,
        y + 10.,
    );
    for (x, y, _, _) in [SETTINGS_COG, GLIDE_BAR] {
        ui.input(
            &mut ev,
            &WindowEvent::MouseMove(x + 5., y + 5.),
            x + 5.,
            y + 5.,
        );
    }
    assert_eq!(ui.page, Page::Library);
    assert_eq!(ui.preview(), Some(Preview::Sound(0, GLIDE, None)));
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        GLIDE_BAR.0 + 5.,
        GLIDE_BAR.1 + 5.,
    );
    assert_eq!(ui.source(), Some(0));
}

#[test]
fn preset_tag_edits_are_modal_and_escape_discards_the_draft() {
    let mut ui = view();
    ui.page = Page::Library;
    ui.browser.refresh_in(None);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, preset_row(0));
    let name = ui.controls.setup.read().name.clone();
    let before = ui.browser.meta_for(&name);
    tap(&mut ui, &mut ev, EDIT_PRESET_TAGS);
    assert_eq!(ui.browser.tag_editor.as_ref().unwrap().name, name);
    tap(&mut ui, &mut ev, tag_checkbox(0));
    assert_ne!(ui.browser.tag_editor.as_ref().unwrap().tags, before.0);
    ui.input(
        &mut ev,
        &WindowEvent::KeyDown(Code::ArrowDown, None),
        0.,
        0.,
    );
    assert_eq!(ui.controls.setup.read().name, name);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert!(ui.browser.tag_editor.is_none());
    assert_eq!(ui.browser.meta_for(&name), before);
}

#[test]
fn inspector_depth_keeps_its_row_while_crossing_zero() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    let level = POS_A + 4;
    {
        let mut bank = ui.controls.bank.write();
        let p = &mut bank.slots[0].as_mut().unwrap().sound;
        for (s, row) in p.depth.iter_mut().enumerate() {
            row[level] = if s < 7 { 0.22 } else { 0. };
        }
    }
    ui.inspect_parameter(Hit::Value(Value::Knob(level)));
    let keys = ui.inspector_keys();
    assert_eq!(keys.len(), ui.inspector.rows());
    for (j, &key) in keys.iter().enumerate() {
        for ((x, y, w, h), hit) in inspector::row(j, key, false) {
            assert_eq!(ui.hit_at(x + w * 0.5, y + h * 0.5), Some(hit));
        }
    }
    let key = keys[3];
    let (x, y, w, h) = inspector::row(3, key, false)[0].0;
    let (x, y) = (x + w * 0.5, y + h * 0.5);
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    for (dx, expected) in [(-20., 0.), (-40., -0.22)] {
        ui.input(&mut ev, &WindowEvent::MouseMove(x + dx, y), x + dx, y);
        assert_eq!(ui.inspector_keys(), keys);
        assert!((inspector::dragged_depth(&ui, key).unwrap() - expected).abs() < 1e-5);
    }
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        x - 40.,
        y,
    );
    assert!(inspector::dragged_depth(&ui, key).is_none());
    assert!((ui.sound().depth[3][level] + 0.22).abs() < 1e-5);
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
    let expected: Vec<_> = ui
        .sound()
        .depth
        .iter()
        .enumerate()
        .filter(|(_, row)| row[POS_A].abs() > 1e-5)
        .map(|(source, _)| Value::Depth(source, POS_A))
        .collect();
    assert_eq!(expected.first(), Some(&k));
    assert_eq!(ui.inspector_keys(), expected);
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
    tap(&mut ui, &mut ev, scene_name(2));
    assert_eq!(ui.inspector.target, Value::Morph(2));
    assert_eq!(ui.inspector_keys(), vec![Value::SceneDepth(3, 2)]);
    tap(&mut ui, &mut ev, map);
    choose(&mut ui, &mut ev, 2);
    assert_eq!(ui.controls.design.read().scene[3][2], 2);
    assert_eq!(ui.controls.design.read().map(0, POS_A), 3);
}

#[test]
fn pre_eq_expansion_keeps_parameter_targets_after_reordering() {
    use crate::effects::{DELAY, POWER};
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Effects;
    set_live(&mut ui, effect(DELAY) + POWER, 1.);
    ui.rack_open[DELAY] = true;
    let delay_slot = ui.controls.view_design().order.slot(DELAY);
    ui.controls.edit_order().move_to(delay_slot, 1);
    let order = ui.controls.view_design().order;
    let sound = ui.sound();
    let top = ui.rack_layout().row_rect(1, 0.).1;
    tap(&mut ui, &mut ev, rack_pre_eq_btn_in(top));
    assert_eq!(ui.page, Page::Effects);
    assert_eq!(ui.rack_detail, Some(RackDetail::DelayPreEq));
    assert!(ui.slide.is_none());
    for i in 0..STRIDE {
        let (x, y, w, h) = insert_control(EQ_ROW, i);
        assert_eq!(
            ui.hit_at(x + w * 0.5, y + h * 0.5),
            Some(Hit::Value(Value::Knob(DELAY_PRE_EQ + i)))
        );
    }
    tap(&mut ui, &mut ev, PRE_EQ_CLOSE_BTN);
    assert_eq!(ui.rack_detail, None);
    tap(&mut ui, &mut ev, rack_pre_eq_btn_in(top));
    assert_eq!(ui.rack_detail, Some(RackDetail::DelayPreEq));
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert_eq!(ui.rack_detail, None);
    let bell = eq::bell(EqBus::DelayPre);
    ui.reveal(Value::Depth(1, bell));
    assert_eq!(ui.rack_detail, Some(RackDetail::DelayPreEq));
    assert_eq!(ui.highlight.unwrap().0, insert_control(EQ_ROW, 2));
    ui.reveal(Value::Depth(1, FX));
    assert_eq!(ui.rack_detail, None);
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
    ui.set_rack_detail(Some(RackDetail::ReverbPreEq));
    ui.controls.set_solo(Some(1));
    let live = ui.controls.working();
    let before = ui.sound();
    let bell = eq::bell(EqBus::ReverbPre);
    let (x, y) = eq::point(EqBus::ReverbPre, bell, &before.knobs, EQ_GRAPH);
    assert_eq!(ui.hit_at(x, y), Some(Hit::EqPoint(EqBus::ReverbPre, bell)));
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
    for j in [bell - 1, bell] {
        assert!(ui.sound().knobs[j] > before.knobs[j]);
    }
    assert_eq!(ui.history.undo.len(), 1);
    assert_eq!(ui.controls.working(), live);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), before);
}

#[test]
fn core_choices_set_corner_and_undo_cleanly() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(1));
    ui.page = Page::Filters;
    let before = ui.sound();
    for (j, tone) in FILTER_TONES.into_iter().enumerate() {
        ui.expanded_filter = j;
        for kind in [0, 4, 8, 12, 16, 20] {
            tap(&mut ui, &mut ev, core_rect(j, 0, j));
            choose(&mut ui, &mut ev, kind);
            let patch = ui.sound();
            assert_eq!(patch.knobs[tone], crate::studio::core_value(kind));
            ui.history_step(&mut ev, false);
            assert_eq!(ui.sound(), before);
        }
    }
}

#[test]
fn pad_route_preview_and_commit_undo_cleanly() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(1));
    ui.page = Page::Filters;
    let before = ui.sound();
    let (sx, sy, _, _) = source(0);
    let (x, y, w, h) = core_pad(0, 0);
    let (x, y) = (x + w * 0.5, y + h * 0.25);
    let axis = core_axes(0)[0];
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        sx + 12.,
        sy + 12.,
    );
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
    assert_eq!(ui.preview(), Some(Preview::Sound(0, axis, None)));
    let audition = ui.display_patch(&Frame::default());
    assert_eq!(ui.sound(), before);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
    assert!((ui.sound().depth[0][axis] - audition.depth[0][axis]).abs() < 1e-6);
    assert_eq!(ui.history.undo.len(), 1);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), before);

    let mut modulated = before;
    modulated.knobs[axis] = 1.;
    modulated.preview_route(0, axis, None);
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
        ui.page = Page::Oscillators(j);
        let (x, y, w, h) = FRAME_POSITION;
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
    ui.page = Page::OscMod(0);
    let mut rect = (0., 0., 0., 0.);
    knobs(Page::OscMod(0), |key, r, _| {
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
    ui.expanded_filter = 1;
    for (page, r, keys) in [
        (Page::OscMod(0), rect, [DRIVE_A + 1, CURVE_Y]),
        (Page::Filters, core_pad(1, 1), core_axes(1)),
        (Page::Filters, filter_response_pad(1), [MODE2, FILTER_MODE_Y[1]]),
        (Page::Filters, FILTER_BLEND, [BLEND_X, BLEND_Y]),
    ] {
        ui.page = page;
        for (index, k) in keys.into_iter().enumerate() {
            let y = r.1 + (index as f32 * 0.5 + 0.25) * r.3;
            assert_eq!(ui.hit_at(r.0 + 11., y), Some(Hit::Value(Value::Knob(k))));
        }
    }
    ui.selected = None;
    tap(&mut ui, &mut ev, FILTER_CHAIN_SERIAL);
    assert_eq!(ui.sound().knobs[SERIES], 1.);
    assert_eq!(ui.sound().knobs[PATHS], 1.);
    let (x, y, w, _) = FILTER_BLEND;
    tap(&mut ui, &mut ev, (x + w / 2. - 2., y, 4., 4.));
    assert_eq!(ui.sound().knobs[BLEND_Y], 1.);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound().knobs[BLEND_Y], original.knobs[BLEND_Y]);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), original);
    tap(&mut ui, &mut ev, core_rect(1, 3, 1));
    choose(&mut ui, &mut ev, 9);
    assert_eq!(
        ui.sound().knobs[core_corners(1)[3]],
        9. / (crate::studio::CORES.len() - 1) as f32
    );
    tap(&mut ui, &mut ev, core_pad(1, 1));
    tap(&mut ui, &mut ev, rail_tab(true));
    tap(&mut ui, &mut ev, inspector::axis_button(1));
    assert_eq!(ui.inspector.target, Value::Knob(core_axes(1)[1]));
    for k in core_axes(1) {
        assert!((ui.sound().knobs[k] - 0.5).abs() < 0.001);
    }
    ui.page = Page::Active;
    ui.matrix
        .select(Value::Depth(2, *DESTINATIONS.last().unwrap()));
    tap(&mut ui, &mut ev, rail_tab(false));
    tap(&mut ui, &mut ev, ROUTE_LINKS[1].0);
    assert_eq!(ui.page, Page::Matrix);
    assert_eq!(ui.matrix.first(), MATRIX_TOTAL - MATRIX_ROWS);
}

#[test]
fn basic_wave_shortcuts_and_xy_preserve_tuning_and_modulation() {
    use crate::assets::Source;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    let j = 1;
    let before = ui.sound();
    for source in [Source::Pulse, Source::Triangle, Source::Sine, Source::Saw] {
        let count = ui.history.undo.len();
        tap(&mut ui, &mut ev, osc_engine(j));
        choose(&mut ui, &mut ev, source as usize);
        let p = ui.sound();
        assert_eq!(ui.history.undo.len(), count + 1);
        assert_eq!(ui.page, Page::Oscillators(j));
        assert_eq!(ui.engines()[j], Kind::Basic);
        assert_eq!(ui.engines()[j].source(j, &p.knobs), source);
        assert_eq!(p.depth, before.depth);
        assert_eq!(&p.knobs[POS_B..POS_B + 5], &before.knobs[POS_B..POS_B + 5]);
    }
    let corner = ui.sound();
    tap(&mut ui, &mut ev, WAVE_PAD);
    let p = ui.sound();
    for key in [WAVE_X[j], WAVE_Y[j]] {
        assert!((p.knobs[key] - 0.5).abs() < 0.001);
        assert_eq!(ui.locate(key), Some((Page::Oscillators(j), WAVE_PAD)));
    }
    assert_eq!(ui.engines()[j].source(j, &p.knobs), Source::Basic);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), corner);
    ui.selected = Some(1);
    for (axis, key) in [WAVE_X[j], WAVE_Y[j]].into_iter().enumerate() {
        let (x, y, w, h) = WAVE_PAD;
        assert_eq!(
            ui.hit_at(x + w * 0.5, y + (axis as f32 * 0.5 + 0.25) * h),
            Some(Hit::Value(Value::Knob(key)))
        );
    }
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
    choose(&mut ui, &mut ev, crate::assets::Source::Sample as usize);
    assert_eq!(ui.page, Page::Oscillators(0));
    assert_eq!(ui.engines(), [Kind::Table, Kind::Sample, Kind::Table]);
    tap(&mut ui, &mut ev, osc_wave(1));
    assert_eq!(ui.page, Page::Oscillators(1));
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
    tap(&mut ui, &mut ev, tab(1));
    assert_eq!(ui.engines()[1], Kind::Sample);
    assert_eq!(ui.history.undo.len(), old);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.engines()[1], Kind::Table);
}

#[test]
fn unison_offsets_follow_tabs_and_undo_one_drag() {
    use crate::unison::SpreadRow;
    let mut ui = view();
    let voices = &mut Arc::get_mut(&mut ui.controls).unwrap().live[CHANNEL[stack(2)]].knob;
    *voices = nih_plug::prelude::FloatParam::new(voices.name(), voice_value(4), voices.range());
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, Detail::Unison.rect(Detail::Engine));
    tap(&mut ui, &mut ev, osc_wave(1));
    assert_eq!(ui.page, Page::Unison(1));
    assert_eq!(ui.page.section_index(), Some(1));
    tap(&mut ui, &mut ev, osc_wave(2));
    assert_eq!(ui.page, Page::Unison(2));
    ui.accordion = None;
    let (x, y, w, h) = offset_grid(0, true);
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
    let stack_row = SpreadRow::Osc {
        osc: 2,
        row: 0,
        stack: true,
    };
    let other_osc = SpreadRow::Osc {
        osc: 1,
        row: 0,
        stack: true,
    };
    let note_row = SpreadRow::Osc {
        osc: 2,
        row: 0,
        stack: false,
    };
    assert_ne!(before.coeff(stack_row, 0), after.coeff(stack_row, 0));
    assert_eq!(before.coeff(other_osc, 0), after.coeff(other_osc, 0));
    assert_eq!(before.coeff(note_row, 0), after.coeff(note_row, 0));
    assert_eq!(ui.history.undo.len(), 1);
    ui.history_step(&mut ev, false);
    assert!(ui.controls.view_design().offsets == before);
    ui.history_step(&mut ev, true);
    *BackendContext::new(&mut cx).modifiers() = Modifiers::SHIFT;
    let mut ev = EventContext::new_with_current(&mut cx, target);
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
        ui.page = Page::Library;
        ui.controls.setup.write().zone = crate::performance::Zone::Off;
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
    use crate::unison::SpreadRow;
    let mut ui = view();
    set_live(&mut ui, stack(0), 0.);
    assert!(ui.knob_state(stack(0) + 1).blocked());
    set_live(&mut ui, stack(0), voice_value(8));
    assert!(!ui.knob_state(stack(0) + 1).blocked());
    assert!(!ui.knob_state(stack(0) + 2).blocked());
    ui.controls.design.write().eco = true;
    assert_eq!(ui.effective_voices(0, &ui.sound().knobs), 4);
    let row = SpreadRow::Osc {
        osc: 0,
        row: 0,
        stack: true,
    };
    assert!(!ui.state(Hit::Offset(row, 2)).blocked());
    assert!(ui.state(Hit::Offset(row, 4)).blocked());
    ui.controls.design.write().eco = false;
    ui.controls.set_solo(Some(0));
    ui.controls.bank.write().slots[0]
        .as_mut()
        .unwrap()
        .sound
        .depth[1][stack(0)] = 0.8;
    assert!(!ui.knob_state(stack(0) + 2).blocked());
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
    ui.open_page(Page::Oscillators(0));
    ui.controls.library.write().engines[0] = Kind::Basic;
    assert_eq!(ui.destination_name(POS_A), "A pulse width");
    assert!(!ui.knob_state(POS_A).blocked());
    ui.controls.library.write().engines[0] = Kind::Noise;
    assert_eq!(ui.destination_name(POS_A), "A color tilt");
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
    ui.page = Page::Oscillators(0);
    ui.hover = Some((panel_button(0).0 + 5., panel_button(0).1 + 5.));
    assert!(ui.tooltip().contains("loop"));
    assert!(ui.knob_state(200).blocked());
    ui.controls.bank.write().slots[3] = None;
    assert!(ui.state(Hit::Value(Value::Morph(3))).blocked());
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
    for i in (0..N).filter(|&i| !retired(i)).take(crate::timing::LIMIT) {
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
    ui.controls.library.write().engines[0] = Kind::LiveIn;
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
    ui.page = Page::Library;
    assert!(ui
        .state(Hit::LibraryOption(LibraryControl::Clear))
        .blocked());
    ui.controls.setup.write().zone = crate::performance::Zone::Off;
    assert!(ui.menu_for(Hit::Takeover, 0., 0.).is_none());
    ui.page = Page::Oscillators(0);
    assert!(ui.state(Hit::Restore).blocked());
    let mut drawing = ui.table_drawing(0);
    drawing.cycles.resize(60, drawing.cycles[0].clone());
    ui.publish_table(0, drawing).unwrap();
    assert!(!ui.state(Hit::Restore).blocked());
    assert!(ui.state(Hit::DuplicateFrame).blocked());
    ui.controls.library.write().engines[0] = Kind::Sample;
    assert!(ui.state(Hit::Restore).blocked());
    assert!(!ui.state(Hit::Import).blocked());
}

#[test]
fn voice_dial_steps_through_all_sixteen_voices_in_one_history_step() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    ui.page = Page::Oscillators(0);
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
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., -1.), x, y);
    assert_eq!(ui.effective_voices(0, &ui.sound().knobs), 3);
    ui.controls.design.write().eco = false;
    *BackendContext::new(&mut cx).modifiers() = Modifiers::SHIFT;
    let mut ev = EventContext::new_with_current(&mut cx, target);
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
            (Page::Oscillators(j), osc_engine(j)),
            (Page::Oscillators(0), osc_engine(j)),
        ] {
            ui.page = page;
            let mut previous = None;
            for (px, py) in [(x + 2., y + 2.), (x + w - 2., y + h - 2.)] {
                ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), px, py);
                let menu = ui.menu.as_ref().unwrap();
                let first = menu.item(0);
                let last = menu.item(crate::assets::Source::LiveCloud as usize);
                assert_eq!((first.0 + last.0 + last.2) / 2., x + w / 2.);
                for index in 0..crate::assets::Source::Basic as usize {
                    let (left, top, width, height) = menu.item(index);
                    assert!(top > y + h && top + height <= 652.);
                    assert!(left >= -LEFT && left + width <= 1144.);
                }
                if let Some(r) = previous {
                    assert_eq!(r, first);
                }
                previous = Some(first);
                ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), px, py);
            }
        }
    }
    ui.page = Page::Oscillators(0);
    tap(&mut ui, &mut ev, osc_engine(2));
    choose(&mut ui, &mut ev, crate::assets::Source::Resynthesis as usize);
    assert_eq!(ui.engines()[2], Kind::Resynthesis);
}

#[test]
fn voice_dial_groups_host_writes_cleanly() {
    let mut ui = view();
    ui.page = Page::Oscillators(0);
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
        let ptr = ui.controls.live[CHANNEL[stack(0)]].knob.as_ptr();
        let trace = log
            .borrow()
            .iter()
            .filter_map(|&(p, e)| (p == ptr).then_some(e))
            .collect::<Vec<_>>();
        let expected = if steps == 0 {
            vec![]
        } else {
            let mut events = vec![0];
            events.extend(vec![1; steps]);
            events.push(2);
            events
        };
        assert_eq!(trace, expected);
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
    ui.open_page(Page::Filters);
    tap(&mut ui, &mut ev, ModGroup::Lfos.header_rect());
    assert_eq!(ui.page.section_index(), None);
    tap(&mut ui, &mut ev, tab(2));
    assert_eq!(ui.page, Page::Filters);
    tap(&mut ui, &mut ev, ModGroup::Lfos.header_rect());
    for s in 0..SOURCES.len() {
        if ORBIT_MOTION_SOURCES.contains(&s) {
            continue;
        }
        let (x, y, _, _) = source(s);
        tap(&mut ui, &mut ev, (x + 5., y + 5., 8., 8.));
        assert_eq!(ui.page, Page::Motion(s), "{}", SOURCES[s]);
        assert_eq!(ui.selected, None);
        assert_eq!(ui.page.section_index(), None);
        match s {
            0 | 1 => {
                let c = curve(s);
                assert_eq!(ui.hit_at(c.0 + 40., c.1 + 40.), Some(Hit::Curve(s)));
            }
            15..=20 => {
                let j = s - 13;
                let c = curve(j);
                assert_eq!(ui.hit_at(c.0 + 40., c.1 + 40.), Some(Hit::Curve(j)));
            }
            11 | 12 => {
                let g = generator_graph_rect(s - 11, false);
                assert_eq!(ui.hit_at(g.0 + 40., g.1 + 40.), Some(Hit::MotionGraph));
            }
            _ => {
                let hit = ui.hit_at(164., 212.);
                assert!(!matches!(hit, Some(Hit::Curve(_) | Hit::MotionGraph)));
            }
        }
    }
    for page in [
        Page::Filters,
        Page::Motion(12),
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
    assert_eq!(ui.sound(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn scene_rows_and_compact_planets_share_one_drop_and_depth() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let down = WindowEvent::MouseDown(MouseButton::Left);
    let up = WindowEvent::MouseUp(MouseButton::Left);
    let (sx, sy, ..) = source(0);
    let nodes = ui.controls.design.read().pad.nodes;
    for (i, node) in nodes.into_iter().enumerate() {
        let (x, y) = orbit_screen(ORBIT_GRAPH, node);
        assert_eq!(ui.hit_at(x, y), Some(Hit::OrbitPad));
        ui.input(&mut ev, &down, sx + 18., sy + 15.);
        for target in [scene_name(i), arm(i), solo(i)] {
            let (px, py) = (target.0 + 8., target.1 + 12.);
            ui.input(&mut ev, &WindowEvent::MouseMove(px, py), px, py);
            assert_eq!(ui.preview(), Some(Preview::Scene(0, i, None)));
        }
        ui.input(&mut ev, &WindowEvent::MouseScroll(0., -25.), x, y);
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
        assert_eq!(ui.preview(), Some(Preview::Scene(0, i, Some(0.5))));
        ui.input(&mut ev, &up, x, y);
        assert_eq!(ui.matrix.selected(), Value::SceneDepth(0, i));
        assert_eq!(ui.preview(), None);
        assert_eq!(ui.armed, None);
        assert_eq!(ui.controls.solo(), None);
        ui.selected = None;
    }
    ui.controls.bank.write().slots[2] = None;
    ui.input(&mut ev, &down, sx + 18., sy + 15.);
    for i in [2, 3] {
        if i == 3 {
            ui.controls.set_solo(Some(0));
        }
        let (x, y) = orbit_screen(ORBIT_GRAPH, nodes[i]);
        for (px, py) in [(x, y), (row(i).0 + 10., row(i).1 + 15.)] {
            ui.input(&mut ev, &WindowEvent::MouseMove(px, py), px, py);
            assert_eq!(ui.preview(), None);
        }
    }
    ui.input(&mut ev, &up, 0., 0.);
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
fn orbit_drives_scene_blend_and_recording_before_the_first_note() {
    let mut ui = view();
    let node = ui.controls.design.read().pad.nodes[3];
    set_live(&mut ui, 196, (0.5 + node[0]) / 2.);
    set_live(&mut ui, 197, (0.5 + node[1]) / 2.);
    let p = ui.sound();
    assert!((Value::Morph(3).value(&ui) - 0.5).abs() < 1e-5);
    let amounts = ui.scene_weights(&ui.controls.bank.read(), &p, &Frame::default());
    assert!((amounts[3] - 0.5).abs() < 1e-5);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, arm(4));
    tap(&mut ui, &mut ev, full_arm(4));
    assert_eq!(*ui.controls.bank.read().scene(4).unwrap(), p);
    assert!(ui.controls.library.read().snapshot(FIRST + 4).is_some());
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
    let (x, y, _, _) = orbit_control(209);
    assert_eq!(
        ui.hit_at(x + 5., y + 4.),
        Some(Hit::Value(Value::Knob(209)))
    );
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), x, y);
    assert!(!ui.orbit_menu);
    assert_ne!(
        ui.hit_at(x + 5., y + 4.),
        Some(Hit::Value(Value::Knob(209)))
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
    for expanded in [false, true] {
        ui.orbit_expanded = expanded;
        let keys = piano(ui.key_bounds());
        let mut notes = Vec::new();
        for n in 21..=108 {
            let (x, y, w, h) = keys.key_rect(n);
            let (x, y) = (x + w * 0.5, y + h * 0.5);
            assert_eq!(ui.hit_at(x, y), Some(Hit::Piano));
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
    }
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
    for (x, y, _, _) in [panel_button(2), orbit_control(209)] {
        ui.input(
            &mut ev,
            &WindowEvent::MouseMove(x + 5., y + 5.),
            x + 5.,
            y + 5.,
        );
    }
    assert!(ui.orbit_menu);
    assert_eq!(ui.preview(), Some(Preview::Sound(0, 209, None)));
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
    for j in [0, 2] {
        ui.open_page(Page::Oscillators(j));
        tap(&mut ui, &mut ev, OSC_RATE_BTN);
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
    ui.open_page(Page::Oscillators(0));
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
    for page in [
        Page::Oscillators(0),
        Page::OscMod(0),
        Page::Filters,
        Page::Paths,
    ] {
        for engines in [[Kind::Table; 3], [Kind::Sample; 3]] {
            knobs_for(page, engines, |key, r, label| {
                if let Some(pad) = pads::Pad::triangle(key, r) {
                    assert_equilateral(pad, label);
                    assert_eq!(
                        pads::Pad::find(page, engines, ViewState::default(), key)
                            .unwrap()
                            .plot(),
                        pad.plot()
                    );
                }
            });
        }
    }
    assert_equilateral(pads::Pad::blend(), "FILTER_BLEND");
    for j in 0..FILTERS {
        assert_equilateral(pads::Pad::response(j), "FILTER_RESPONSE");
    }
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
        assert_eq!(cached.frames.len(), count);
        assert!(std::ptr::eq(cached.spectrum(1), cached.spectrum(1)));
        for i in 0..count {
            assert_eq!(cached.frames[i], expected[i]);
        }
        cached.frames.as_ptr()
    };
    // Repeat call with identical inputs hits cache without reallocating.
    let second_ptr = {
        let cached = editor.cached_tween(0, count, &drawing.cycles[0], &drawing.cycles[count - 1]);
        cached.frames.as_ptr()
    };
    assert_eq!(first_ptr, second_ptr);

    // Changing last frame invalidates and recomputes.
    let mut alt_last = drawing.cycles[count - 1].clone();
    alt_last[0] = -alt_last[0];
    let mut alt_expected = drawing.cycles.clone();
    alt_expected[count - 1] = alt_last.clone();
    crate::spectrum::Spectrum::tween(&mut alt_expected);
    let cached = editor.cached_tween(0, count, &drawing.cycles[0], &alt_last);
    assert_eq!(cached.frames[2], alt_expected[2]);
}

#[test]
fn scene_rename_uses_double_click_and_standard_text_editing() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let (rx, ry, _, _) = scene_name(0);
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
fn oscillator_overview_stays_interactive_beside_all_detail_panels() {
    let tabs = [
        osc_column(0),
        osc_column(1),
        osc_column(2),
        NOISE_TAB,
        OSC_MOD_TAB,
        RESONANCE_TAB,
    ];
    let mut top = OSC_DETAIL.1;
    for (i, (x, y, w, h)) in tabs.into_iter().enumerate() {
        assert_eq!(y, top);
        assert_eq!(x + w + 6., OSC_DETAIL.0);
        let gap = if i < 3 { 20. } else { 6. };
        if i < 3 {
            assert_eq!(
                hit(Page::Oscillators(i), None, x + w / 2., y + h + gap / 2.),
                None
            );
        }
        top = y + h + gap;
    }
    assert_eq!(top - 6., OSC_DETAIL.1 + OSC_DETAIL.3);
    for page in [
        Page::Oscillators(1),
        Page::Unison(1),
        Page::Noise(1),
        Page::OscMod(1),
        Page::Resonance(1),
    ] {
        for j in 0..3 {
            for (r, expected) in [
                (osc_engine(j), Hit::Engine(j)),
                (RESONANCE_TAB, Hit::Page(Page::Resonance(1))),
                (osc_bypass(j), Hit::OscBypass(j)),
                (osc_wave(j), Hit::Page(page.select_osc(j))),
                (osc_capture_rect(j), Hit::CaptureLive(j)),
                (osc_input_rect(j), Hit::OscInputBus(j)),
                (OSC_MOD_TAB, Hit::Page(Page::OscMod(1))),
                (NOISE_TAB, Hit::Page(Page::Noise(1))),
            ] {
                let (x, y, w, h) = r;
                for (width, height) in [SIZE, (1024., 700.), (1600., 800.)] {
                    let view = EditorViewport::fit((0., 0., width, height), SIZE).unwrap();
                    for px in [x + 0.5, x + w / 2., x + w - 0.5] {
                        let (lx, ly) = view.to_local(
                            view.x + (px + LEFT) * view.scale,
                            view.y + (y + h / 2.) * view.scale,
                        );
                        assert_eq!(
                            hit_for(page, [Kind::LiveCloud; 3], None, lx - LEFT, ly),
                            Some(expected)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn oscillator_backgrounds_and_accordion_select_without_editing_sound() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    for j in 0..3 {
        let (x, y, w, h) = osc_column(j);
        for area in [
            (x + 32., y + 5., 46., 25.),
            osc_wave(j),
            (x + 1., y + h - 8., 3., 5.),
            (x + w - 2., y + 86., 1., 16.),
            (x + 69., y + 80., 1., 40.),
        ] {
            ui.open_page(Page::Oscillators((j + 1) % 3));
            tap(&mut ui, &mut ev, area);
            assert_eq!(ui.page, Page::Oscillators(j));
            tap(&mut ui, &mut ev, Detail::Unison.rect(Detail::Engine));
            assert_eq!(ui.page, Page::Unison(j));
            assert!(ui.accordion.is_some() && ui.slide.is_none());
            ui.accordion = None;
            tap(&mut ui, &mut ev, osc_wave((j + 1) % 3));
            assert_eq!(ui.page, Page::Unison((j + 1) % 3));
            tap(&mut ui, &mut ev, area);
            assert_eq!(ui.page, Page::Unison(j));
            tap(&mut ui, &mut ev, Detail::Engine.rect(Detail::Unison));
            assert_eq!(ui.page, Page::Oscillators(j));
            ui.accordion = None;
        }
    }
    assert_eq!(ui.sound(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn scene_readouts_only_follow_adjustments_and_expire_after_scroll() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let (x, y, w, h) = scene_name(1);
    let (x, y) = (x + w * 0.5, y + h * 0.5);
    for src in [None, Some(1)] {
        ui.selected = src;
        let key = src.map_or(Value::Morph(1), |s| Value::SceneDepth(s, 1));
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
        assert_eq!(ui.active_adjustment(), None);
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y - 10.), x, y - 10.);
        assert_eq!(ui.active_adjustment(), Some(key));
        ui.input(
            &mut ev,
            &WindowEvent::MouseUp(MouseButton::Left),
            x,
            y - 10.,
        );
        assert_eq!(ui.active_adjustment(), None);
        ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), x, y);
        assert_eq!(ui.active_adjustment(), Some(key));
        ui.recent_scroll.as_mut().unwrap().1 -= std::time::Duration::from_secs(1);
        assert_eq!(ui.active_adjustment(), None);
    }
}

#[test]
fn sliding_details_only_accept_folded_tabs_and_remember_the_current_oscillator() {
    let mut ui = view();
    ui.open_page(Page::Oscillators(2));
    ui.open_page(Page::Unison(2));
    let (_, started) = ui.accordion.as_mut().unwrap();
    *started -= std::time::Duration::from_millis(110);
    let (x, y, w, h) = spread_row(0);
    assert_eq!(ui.hit_at(x + w * 0.5, y + h * 0.5), None);
    let (x, y, w, h) = tab(2);
    assert_eq!(
        ui.hit_at(x + w * 0.5, y + h * 0.5),
        Some(Hit::Page(Page::Filters))
    );
    ui.open_page(Page::Oscillators(2));
    let (shares, _) = ui.accordion.unwrap();
    assert!(shares[0] > 0. && shares[1] > 0.);
    ui.open_page(Page::Filters);
    assert!(ui.accordion.is_none());
    assert_eq!(ui.last_osc, 2);
    let (x, y, w, h) = filter_plot(0, 0);
    assert_eq!(ui.hit_at(x + w * 0.5, y + h * 0.5), Some(Hit::Filter(0)));
    ui.open_page(Page::Paths);
    ui.reveal(Value::Knob(CUTOFF));
    assert_eq!(ui.page, Page::Filters);
}

#[test]
fn accordion_tabs_span_the_editor_and_share_their_painted_hit_bounds() {
    for active in DETAILS {
        let page = active.page(2);
        for part in DETAILS {
            let (x, y, w, h) = part.rect(active);
            assert_eq!((y, h), (OSC_DETAIL.1 + 11., OSC_DETAIL.3 - 22.));
            if active != part {
                for px in [x + 1., x + w * 0.5, x + w - 1.] {
                    for py in [y + 1., y + h * 0.5, y + h - 1.] {
                        assert_eq!(hit(page, None, px, py), Some(Hit::Page(part.page(2))));
                    }
                }
            }
        }
        let (x, y, w, h) = active.rect(active);
        let within = |r: Rect| {
            assert!(
                r.0 >= x && r.0 + r.2 <= x + w && r.1 >= y - 1. && r.1 + r.3 <= y + h,
                "{page:?}: {r:?}"
            );
        };
        knobs(page, |_, r, _| {
            if r.0 >= OSC_DETAIL.0 {
                within(r)
            }
        });
    }
    for shares in [[0.5, 0.5], [0.2, 0.8], [0.1, 0.9]] {
        let panels = DETAILS.map(|d| d.animated_rect(shares));
        for pair in panels.windows(2) {
            assert!((pair[1].0 - pair[0].0 - pair[0].2 - 5.).abs() < 0.001);
        }
        assert!((panels[1].0 + panels[1].2 - 869.).abs() < 0.001);
    }
}

#[test]
fn unison_drift_sits_below_spread_and_leaves_all_lanes_editable() {
    use crate::unison::SpreadRow;
    assert!(LOW_PANEL.1 + LOW_PANEL.3 < SPREAD_PANEL.1);
    assert!(HIGH_PANEL.1 + HIGH_PANEL.3 < SPREAD_PANEL.1);
    assert!(SPREAD_PANEL.1 + SPREAD_PANEL.3 < PITCH_MOTION.1);
    assert_eq!(PITCH_MOTION.0, SPREAD_PANEL.0);
    assert_eq!(PITCH_MOTION.2, SPREAD_PANEL.2);
    assert_eq!(
        HIGH_PANEL.0 + HIGH_PANEL.2,
        SPREAD_PANEL.0 + SPREAD_PANEL.2
    );
    assert!(PITCH_MOTION.1 + PITCH_MOTION.3 <= OSC_DETAIL.1 + OSC_DETAIL.3);
    for stack in [false, true] {
        for row in 0..3 {
            let (x, y, w, h) = offset_grid(row, stack);
            assert!(x + w <= SPREAD_PANEL.0 + SPREAD_PANEL.2 && w / 16. >= 11.);
            for lane in 0..16 {
                assert_eq!(
                    hit(
                        Page::Unison(2),
                        None,
                        x + (lane as f32 + 0.5) * w / 16.,
                        y + h / 2.
                    ),
                    Some(Hit::Offset(
                        SpreadRow::Osc {
                            osc: 2,
                            row,
                            stack
                        },
                        lane
                    ))
                );
            }
        }
    }
}

#[test]
fn noise_controls_and_matrix_links_preserve_selection_and_share_the_same_sound() {
    let mut ui = view();
    let mut cx = Context::default();
    let entity = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, entity);
    ui.open_page(Page::Oscillators(2));
    ui.controls.set_solo(Some(0));
    tap(&mut ui, &mut ev, NOISE_TAB);
    for (key, (x, y, w, h)) in noise_bars() {
        tap(&mut ui, &mut ev, (x + 2., y, w - 4., h));
        assert!(
            (ui.sound().knobs[key] - 0.5).abs() < 0.001,
            "{}",
            NAMES[key]
        );
    }
    tap(&mut ui, &mut ev, NOISE_MATRIX);
    assert_eq!(ui.page, Page::OscMod(2));
    let key = matrix_key(2, 3, 0);
    let (x, y, _, _) = network_cell(key);
    assert_eq!(
        ui.hit_at(x + 4., y + 4.),
        Some(Hit::Value(Value::Knob(key)))
    );
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), x + 4., y + 4.);
    assert_eq!(ui.active_adjustment(), Some(Value::Knob(key)));
    let amount = ui.sound().knobs[key];
    assert!(amount > 0.);
    tap(&mut ui, &mut ev, noise_link());
    assert_eq!(ui.page, Page::Noise(2));
    assert_eq!(ui.sound().knobs[key], amount);
    tap(&mut ui, &mut ev, tab(1));
    assert_eq!(ui.page, Page::Oscillators(2));
}

#[test]
fn feed_noise_selectors_agree_and_input_drive_has_separate_loop_choices() {
    use crate::input::AuxSendSource;
    let mut ui = view();
    let mut cx = Context::default();
    let entity = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, entity);
    ui.page = Page::Noise(0);
    for (i, source) in AuxSendSource::ALL.into_iter().enumerate() {
        tap(&mut ui, &mut ev, NOISE_SOURCE);
        choose(&mut ui, &mut ev, i);
        assert_eq!(ui.controls.design.read().input.aux_send, source);
    }
    tap(&mut ui, &mut ev, INPUTS);
    tap(&mut ui, &mut ev, AUDIO_AUX_SEND_BTN);
    choose(&mut ui, &mut ev, 1);
    assert_eq!(
        ui.controls.design.read().input.aux_send,
        AuxSendSource::Pink
    );
    tap(&mut ui, &mut ev, INPUTS);
    tap(&mut ui, &mut ev, tab(2));
    ui.controls.set_solo(Some(0));
    for (j, t) in FILTER_TONES.into_iter().enumerate() {
        if ui.expanded_filter != j {
            let (x, y, _, h) = filter_row(j, ui.expanded_filter);
            tap(&mut ui, &mut ev, (x, y, 96., h));
            assert_eq!(ui.expanded_filter, j);
        }
        Value::Knob(t + 2).once(&ui, &mut ev, 0.3);
        let (_, button) = ui.locate(t + 3).unwrap();
        for i in [8, 9, 10] {
            tap(&mut ui, &mut ev, button);
            choose(&mut ui, &mut ev, i);
            assert_eq!(ui.sound().knobs[t + 3], i as f32 / 10.);
            let users = availability::curve_users(&ui.sound().knobs);
            assert_eq!(users.contains(&format!("F{}", j + 1)), i == 8);
        }
    }
}

#[test]
fn audio_workflow_navigation_selectors_status_and_links() {
    use crate::input::{FeatureMode, ThruMode};
    let mut ui = view();
    let mut cx = Context::default();
    let entity = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, entity);
    ui.inspector.show(true);
    for page in [
        Page::Effects,
        Page::Filters,
        Page::Paths,
        Page::Oscillators(2),
        Page::Matrix,
        Page::Motion(1),
        Page::Library,
    ] {
        ui.page = page;
        ui.back.clear();
        tap(&mut ui, &mut ev, INPUTS);
        assert!(ui.page.inputs());
        tap(&mut ui, &mut ev, INPUTS);
        assert_eq!(ui.page, page);
    }
    ui.page = Page::Filters;
    tap(&mut ui, &mut ev, INPUTS);
    assert!(ui.inspector.open);
    assert_eq!(ui.trigger_status(&Frame::default()), "Waiting for MIDI");
    assert_eq!(
        ui.hit_at(AUDIO_GATE_BAR.0 + 10., AUDIO_GATE_BAR.1 + 10.),
        None
    );
    tap(&mut ui, &mut ev, audio_trigger(2));
    assert_eq!(ui.controls.design.read().input.thru, ThruMode::AudioGate);
    assert_eq!(ui.trigger_status(&Frame::default()), "Gate closed");
    tap(&mut ui, &mut ev, AUDIO_GATE_SRC_BTN);
    choose(&mut ui, &mut ev, 1);
    assert_eq!(ui.controls.design.read().input.gate_source, 1);
    tap(&mut ui, &mut ev, audio_bus_feature(0));
    choose(&mut ui, &mut ev, 2);
    assert_eq!(
        ui.controls.design.read().input.buses[0].feature,
        FeatureMode::Brightness
    );
    tap(&mut ui, &mut ev, audio_trigger(0));
    ui.controls.library.write().engines[0] = Kind::LiveCloud;
    let mut frame = Frame::default();
    assert_eq!(ui.bus_status(&frame, 0), "No bus");
    frame.has_main_input = true;
    assert_eq!(ui.bus_status(&frame, 0), "Silent");
    frame.input_peaks[0] = [0.25, 0.5];
    assert_eq!(ui.bus_status(&frame, 0), "Signal");
    let links = ui.destinations(&ui.sound(), &frame, 0);
    assert_eq!(links[0].state, "Waiting for MIDI");
    let before = ui.sound();
    tap(&mut ui, &mut ev, audio_disclosure(0));
    tap(&mut ui, &mut ev, audio_destination(0, 0));
    assert_eq!(ui.page, Page::Oscillators(0));
    assert!(ui.highlight.is_some());
    tap(&mut ui, &mut ev, BACK);
    assert!(ui.page.inputs());
    tap(&mut ui, &mut ev, AUDIO_FLOW);
    assert_eq!(ui.page, Page::Paths);
    tap(&mut ui, &mut ev, BACK);
    tap(&mut ui, &mut ev, BACK);
    assert_eq!(ui.page, Page::Filters);
    assert!(ui.sound() == before);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "Native offscreen proof of the audio editors"]
fn render_audio_editors() {
    use crate::effects::{POWER, SC_COMP, SPECTRAL, VOCODER};
    use crate::input::{AuxSendSource, FeatureMode, RingBuffer, ThruMode};
    let paired = std::env::var("TABLEAU_PREVIEW_PAGES").as_deref() == Ok("Paired");
    let folder = std::env::var_os("TABLEAU_PREVIEW_OUTPUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/tableau/audio-ui"));
    std::fs::create_dir_all(&folder).unwrap();
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    let mut ring = RingBuffer::new(48000.);
    for i in 0..86400 {
        let t = i as f32 / 48000.;
        let x = (t * 440. * std::f32::consts::TAU).sin() * (0.38 + 0.28 * (t * 21.).cos());
        ring.push([x, x * 0.7]);
    }
    for (name, page) in [
        ("Home", Page::Oscillators(0)),
        ("Inputs", Page::Motion(MAIN_MOD)),
        ("Gate", Page::Motion(AUX_MOD)),
        ("Routing", Page::Motion(MAIN_MOD)),
        ("Destinations", Page::Motion(MAIN_MOD)),
        ("Signal-flow", Page::Paths),
        ("Filters", Page::Filters),
        ("Live", Page::Oscillators(0)),
        ("Cloud", Page::Oscillators(1)),
        ("Capture", Page::Oscillators(0)),
        ("Rack", Page::Effects),
        ("Vocoder", Page::Effects),
        ("Matrix", Page::Matrix),
    ] {
        if paired && !page.inputs() {
            continue;
        }
        let mut ui = view();
        if name != "Home" {
            ui.open_page(page);
            ui.slide = None;
            ui.monitor.histories.write()[0] = Some(ring.history.clone());
            ui.controls.library.write().engines = [Kind::LiveIn, Kind::LiveCloud, Kind::Table];
            set_live(&mut ui, IN_THRU_LEVEL, 0.35);
            set_live(&mut ui, 9, 0.63);
            for u in [SC_COMP, VOCODER, SPECTRAL] {
                set_live(&mut ui, effect(u) + POWER, 1.);
                set_live(&mut ui, effect(u) + 5, 0.65);
            }
            let p = &mut Arc::get_mut(&mut ui.controls).unwrap().live[CHANNEL[CUTOFF]].routes
                [MAIN_MOD]
                .amount;
            *p = nih_plug::prelude::FloatParam::new(p.name(), 0.25, p.range());
            let mut design = ui.controls.design.write();
            design.input.buses[0].feature = FeatureMode::Brightness;
            design.input.aux_send = AuxSendSource::Aux;
            if name == "Gate" {
                design.input.thru = ThruMode::AudioGate;
            }
        }
        if name == "Destinations" {
            ui.input_pages = [Some(0); 2];
        }
        if name == "Routing" {
            ui.selected = Some(MAIN_MOD);
        }
        if name == "Rack" {
            ui.rack_scroll = ui.rack_layout().max_scroll();
        }
        if name == "Vocoder" {
            ui.rack_detail = Some(RackDetail::Vocoder);
        }
        if name == "Capture" {
            ui.capture_audio(0, 0);
        }
        let mut f = Frame {
            values: ui.sound().knobs,
            ..Default::default()
        };
        if name != "Home" {
            f.has_main_input = true;
            f.has_aux_input = matches!(name, "Gate" | "Destinations");
            if name == "Destinations" {
                f.input_peaks[1] = [0.26, 0.17];
            }
            f.input_seconds[0] = 1.8;
            f.input_peaks[0] = [0.72, 0.5];
            f.shared[MAIN_MOD] = 0.41;
            f.peak = [0.22, 0.18];
        }
        *ui.monitor.frame.write() = f;
        let light = name == "Gate";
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
                )
            },
        );
    }
}

#[test]
fn paired_inputs_disclose_each_bus_independently_and_keep_meters_and_gain_in_place() {
    let mut ui = view();
    let mut cx = Context::default();
    let entity = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, entity);
    ui.open_page(Page::Motion(MAIN_MOD));
    let hit = |ui: &Surface, r: Rect| ui.hit_at(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
    for b in 0..2 {
        assert_eq!(hit(&ui, audio_disclosure(b)), None);
        assert_eq!(hit(&ui, audio_bus_handle(b)), Some(Hit::Source(MAIN_MOD + b)));
    }
    ui.controls.design.write().input.aux_send = crate::input::AuxSendSource::Both;
    for b in 0..2 {
        assert_eq!(hit(&ui, audio_disclosure(b)), Some(Hit::InputDestinations(b)));
        tap(&mut ui, &mut ev, audio_disclosure(b));
        assert_eq!(hit(&ui, audio_bus_gain(b)), Some(Hit::Value(Value::Knob(IN_MAIN_GAIN + 2 * b))));
        assert_eq!(hit(&ui, audio_destination(b, 0)), Some(Hit::Reveal(Value::Knob(AUX))));
        assert_eq!(hit(&ui, audio_bus_feature(b)), None);
        assert_eq!(hit(&ui, audio_bus_rate(b)), None);
    }
    tap(&mut ui, &mut ev, audio_disclosure(0));
    assert_eq!(ui.input_pages, [None, Some(0)]);
    assert_eq!(hit(&ui, audio_bus_rate(0)), Some(Hit::Value(Value::Knob(AUDIO_EXT_MAIN))));
    assert!(ui.history.undo.is_empty());
}

#[test]
fn audio_workflow_modulation_links_and_paging_follow_the_chosen_feature() {
    use crate::input::FeatureMode;
    let mut ui = view();
    let mut cx = Context::default();
    let entity = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, entity);
    ui.open_page(Page::Motion(MAIN_MOD));
    for i in [POS_A, POS_B, CUTOFF, RES, DRIVE_A] {
        let p =
            &mut Arc::get_mut(&mut ui.controls).unwrap().live[CHANNEL[i]].routes[MAIN_MOD].amount;
        *p = nih_plug::prelude::FloatParam::new(p.name(), -0.25, p.range());
    }
    ui.controls.design.write().input.buses[0].feature = FeatureMode::Brightness;
    set_live(&mut ui, AUDIO_EXT_MAIN, 0.5);
    let mut f = Frame::default();
    assert_eq!(ui.destinations(&ui.sound(), &f, 0)[0].state, "Brightness -25% · No bus");
    f.has_main_input = true;
    f.input_peaks[0] = [0.25, 0.5];
    *ui.monitor.frame.write() = f;
    let links = ui.destinations(&ui.sound(), &f, 0);
    assert_eq!(links.len(), 5);
    assert_eq!(links[0].state, "Brightness -25%");
    assert_eq!(links[4].state, "Audio rate -25%");
    tap(&mut ui, &mut ev, audio_disclosure(0));
    tap(&mut ui, &mut ev, audio_page(0, true));
    let (x, y, ..) = audio_bus_rate(0);
    assert_eq!(ui.hit_at(x + 12., y + 10.), None);
    let r = audio_destination(0, 0);
    assert_eq!(
        ui.hit_at(r.0 + 10., r.1 + 10.),
        Some(Hit::Reveal(Value::Depth(MAIN_MOD, DRIVE_A)))
    );
    tap(&mut ui, &mut ev, r);
    assert_eq!(ui.page, Page::OscMod(0));
    assert_eq!(ui.inspector.target, Value::Knob(DRIVE_A));
    tap(&mut ui, &mut ev, BACK);
    assert!(ui.page.inputs());
    assert_eq!(ui.input_pages[0], Some(1));
    tap(&mut ui, &mut ev, audio_page(0, false));
    assert_eq!(ui.input_pages[0], Some(0));
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert_eq!(ui.input_pages, [None; 2]);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn shared_shaping_and_unison_have_dedicated_destinations() {
    let ui = view();
    for j in 0..3 {
        for key in stack(j)..stack(j) + 3 {
            assert_eq!(ui.locate(key).unwrap().0, Page::Oscillators(j));
        }
        assert_eq!(ui.locate(DRIVES[j]).unwrap().0, Page::OscMod(0));
        assert_eq!(ui.locate(FILTER_SPREAD[j]).unwrap().0, Page::Filters);
    }
    assert_eq!(ui.locate(241).unwrap().0, Page::Motion(2));
    for key in SHAPE..SHAPE + 9 {
        assert_eq!(ui.locate(key).unwrap().0, Page::Effects);
    }
    for key in [MIX, MIX + 1, curve_y(MIX)] {
        assert_eq!(ui.locate(key).unwrap().0, Page::Paths);
    }
}

#[test]
fn routing_shortcuts_do_not_interrupt_a_drag_to_control() {
    for start in ADSR {
        for control in start..start + 4 {
            drag_to_control(control);
        }
    }
    for control in [
        DRIVE_A,
        MIX,
        241,
        FILTER_SPREAD[0],
        AUDIO,
        AUDIO + 1,
        AUDIO_EXT_MAIN,
        AUDIO_EXT_AUX,
        MATRIX_MIX,
        SYNC_DEPTH,
    ] {
        drag_to_control(control);
    }
    for control in (NETWORK..MATRIX_MIX).chain(NOISE_PM..NOISE_END) {
        drag_to_control(control);
    }
}

fn drag_to_control(control: usize) {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    // Scene edits commit locally. Live edits need the host parameter event loop.
    ui.controls.set_solo(Some(0));
    if env_index(control).is_some() {
        // Each envelope must be independent to address its own stage.
        Value::Knob(AMP_LINK).once(&ui, &mut ev, 0.);
    }
    if (AUDIO..TONE).contains(&control) {
        let mut design = ui.controls.design.write();
        design.lfos[control - AUDIO].division = 3;
        design.lfos[control - AUDIO].custom = true;
    }
    if matrix_address(control).is_some() {
        ui.reveal(Value::Knob(control));
        assert_eq!(ui.page, Page::OscMod(0));
    }
    let (sx, sy, ..) = source(5);
    let (page, (x, y, w, h)) = ui.locate(control).unwrap();
    ui.page = page;
    let (x, y) = (x + w / 2., y + h / 2.);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        sx + 8.,
        sy + 8.,
    );
    for ((l, t, ..), _, _) in ROUTE_LINKS {
        let (a, b) = (l + 9., t + 9.);
        ui.input(&mut ev, &WindowEvent::MouseMove(a, b), a, b);
        assert_eq!(ui.page, page);
        assert_eq!(ui.source(), Some(5));
    }
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
    assert_eq!(ui.preview(), Some(Preview::Sound(5, control, None)),
        "target {control} on {page:?} at {x},{y} hit {:?}", ui.hit_at(x, y));
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), x, y);
    let Some(Preview::Sound(5, key, Some(depth))) = ui.preview() else {
        panic!("Wheel did not update the modulation preview");
    };
    assert_eq!(key, control);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
    assert!((ui.sound().depth[5][control] - depth).abs() < 1e-5);
    assert_ne!(ui.sound().depth[5][control], 0.);
    assert_eq!(ui.page, page);
}

#[test]
fn shared_editor_keeps_common_targets_fixed_and_follows_detail_links() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    for (i, selected) in [
        (POS_B + 4, 0),
        (stack(1) + 3, 1),
        (POS_C, 2),
        (stack(0), 0),
        (OSC_SYMMETRY[2], 2),
        (OSC_TRACK[1], 1),
    ] {
        ui.open_page(Page::Matrix);
        ui.reveal(Value::Depth(0, i));
        assert_eq!(ui.page, Page::Oscillators(selected));
        let ((x, y, w, h), _) = ui.highlight.unwrap();
        assert_eq!(
            events::destination(ui.raw_hit_at(x + w / 2., y + h / 2.)),
            Some(i)
        );
    }
    assert_eq!(ui.sound(), before);
    ui.inspector.show(false);
    ui.controls.set_solo(Some(0));
    let before = ui.sound();
    let (sx, sy, ..) = source(5);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        sx + 8.,
        sy + 8.,
    );
    for j in 0..3 {
        let (x, y, ..) = osc_wave(j);
        ui.input(
            &mut ev,
            &WindowEvent::MouseMove(x + 8., y + 8.),
            x + 8.,
            y + 8.,
        );
        assert_eq!(ui.page, Page::Oscillators(1));
        assert_eq!(ui.source(), Some(5));
    }
    let (_, (x, y, w, h)) = ui.locate(POS_C + 4).unwrap();
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        x + w / 2.,
        y + h / 2.,
    );
    assert_eq!(ui.page, Page::Oscillators(1));
    assert_ne!(ui.sound().depth[5][POS_C + 4], before.depth[5][POS_C + 4]);
    assert_eq!(ui.sound().changes(&before).count(), 1);
}

#[test]
fn selected_oscillator_owns_symmetry_drive_and_retrigger() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    for j in 0..3 {
        ui.open_page(Page::Oscillators(j));
        let mut voices = Vec::new();
        knobs(ui.page, |key, _, _| {
            if key == stack(j) {
                voices.push(key);
            }
        });
        assert_eq!(voices, [stack(j)]);
        assert_eq!(
            ui.locate(OSC_SYMMETRY[j]),
            Some((ui.page, OSC_SYMMETRY_BAR))
        );
        for kind in Kind::ALL {
            ui.controls.library.write().engines[j] = kind;
            assert_eq!(
                ui.knob_state(OSC_SYMMETRY[j]).blocked(),
                !kind.supports_symmetry()
            );
        }
        ui.controls.library.write().engines[j] = Kind::Basic;
        tap(&mut ui, &mut ev, OSC_RETRIGGER);
        choose(&mut ui, &mut ev, 1);
        assert_eq!(
            ui.controls.setup.read().retrigger[j],
            crate::performance::Retrigger::Always
        );
        ui.history_step(&mut ev, false);
        assert_eq!(
            ui.controls.setup.read().retrigger[j],
            crate::performance::Retrigger::Follow
        );
        ui.controls.set_solo(Some(1));
        let before = ui.sound();
        let (x, y, w, h) = OSC_SYMMETRY_BAR;
        tap(&mut ui, &mut ev, (x + 3. + 0.75 * (w - 6.) - 1., y, 2., h));
        assert!((ui.sound().knobs[OSC_SYMMETRY[j]] - 0.75).abs() < 1e-5);
        assert_eq!(ui.sound().changes(&before).count(), 1);
        ui.history_step(&mut ev, false);
        assert_eq!(ui.sound(), before);
        ui.controls.set_solo(None);
    }
}

#[test]
fn all_engine_panels_keep_controls_inside_their_bounds() {
    for kind in Kind::ALL {
        for j in 0..3 {
            let page = Page::Oscillators(j);
            let engines = [kind; 3];
            let (left, top, width, height) = osc_header(j);
            let (ex, ey, ew, eh) = osc_engine(j);
            let (wx, wy, ww, wh) = osc_wave_for(j, kind.live());
            assert!(left + width * 0.5 <= ex && ex + ew <= left + width);
            assert!(ey >= top && ey + eh <= top + height);
            let mut controls_top = top + height;
            if kind.live() {
                let (ix, iy, iw, ih) = osc_input_rect(j);
                let (cx, cy, cw, ch) = osc_capture_rect(j);
                assert!(ix >= left && ix + iw < cx && cx + cw <= left + width);
                assert!(iy >= controls_top);
                assert_eq!((iy, ih), (cy, ch));
                controls_top = cy + ch;
            }
            assert!(wx >= left && wx + ww <= left + width);
            assert!(wy >= controls_top && wy + wh <= top + osc_column(j).3);
            let mut targets = Vec::new();
            knobs_for(page, engines, |key, r, _| {
                let (x, y, w, h) = r;
                if x < OSC_DETAIL.0 && y >= top && y < top + osc_column(j).3 {
                    assert!(
                        y >= controls_top,
                        "{kind:?} {key} overlaps the header or live input"
                    );
                }
                assert!(
                    x >= 16. && x + w <= 874. && y >= 64. && y + h <= 652.,
                    "{kind:?} {key} {r:?}"
                );
                assert_eq!(
                    hit_for(page, engines, None, x + w / 2., y + h / 2.),
                    Some(Hit::Value(Value::Knob(key))),
                    "{kind:?} {key}"
                );
                for &(other, (l, t, width, height)) in &targets {
                    assert!(
                        x + w <= l + 0.001
                            || x + 0.001 >= l + width
                            || y + h <= t + 0.001
                            || y + 0.001 >= t + height,
                        "{kind:?} {key} overlaps {other}"
                    );
                }
                targets.push((key, r));
            });
            if kind == Kind::Table {
                for (tool, (x, y, w, h)) in TABLE_TOOLS {
                    assert_eq!(
                        hit_for(page, engines, None, x + w / 2., y + h / 2.),
                        Some(Hit::Wavetable(tool))
                    );
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "Offscreen oscillator layout proofs"]
fn render_oscillator_engines() {
    let folder =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/tableau/oscillators");
    std::fs::create_dir_all(&folder).unwrap();
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    let clip = Arc::new(crate::assets::Clip::strike());
    for (index, kind) in Kind::ALL.into_iter().chain([Kind::Table; 24]).enumerate() {
        let mut ui = view();
        let j = index % 3;
        let name = if index == Kind::ALL.len() {
            ui.selected = Some(0);
            ui.assets.mode = TableTool::Levels;
            "Modulating".to_owned()
        } else {
            format!("{kind:?}")
        };
        let (name, page) = match index.checked_sub(Kind::ALL.len()) {
            Some(23) => {
                ui.controls.design.write().bypass.osc_mod = true;
                ui.controls.design.write().bypass.noise = true;
                ("SectionBypass".to_owned(), Page::OscMod(j))
            }
            Some(22) => {
                set_live(&mut ui, POSITIONS[j] + 1, pitch_value(6.));
                ui.hover = Some((OSC_TRACK_BAR.0 + 12., OSC_TRACK_BAR.1 + 10.));
                ("Tracking".to_owned(), Page::Oscillators(j))
            }
            Some(i @ 18..=21) => {
                use nih_plug::prelude::FloatParam;
                let pos = POSITIONS[j];
                ui.controls.library.write().bypass[j] = true;
                set_live(&mut ui, pos + 1, 1.);
                set_live(&mut ui, stack(j), 0.75);
                let key = pos + 4;
                let controls = Arc::get_mut(&mut ui.controls).unwrap();
                for (n, s) in [0, MOD_WHEEL, 7, 13, 16, 23, PITCH_WHEEL]
                    .into_iter()
                    .enumerate()
                {
                    let a = &mut controls.live[CHANNEL[key]].routes[s].amount;
                    *a = FloatParam::new(a.name(), 0.2 + n as f32 * 0.1, a.range());
                    *controls.design.write().map_mut(s, key, false) = n.min(5) as u8;
                }
                *controls.design.write().modifiers.get_mut(7, key) = crate::modulation::MUTE;
                *controls.design.write().modifiers.get_mut(13, key) = PITCH_WHEEL as u8 + 1;
                for k in [pos + 1, pos + 3] {
                    let route = &mut controls.live[CHANNEL[k]].routes[PITCH_WHEEL].amount;
                    *route = FloatParam::new(route.name(), -0.4, route.range());
                }
                ui.inspector.open = true;
                ui.inspector.set(Value::Knob(key));
                if i == 19 {
                    ui.drag = Some(events::Drag::Adjust {
                        key: Value::Depth(16, key),
                        last: (0., 0.),
                        n: 0.,
                        started: true,
                    });
                }
                match i {
                    18 => ("Bypass".to_owned(), Page::Oscillators(j)),
                    19 => ("DepthDrag".to_owned(), Page::Oscillators(j)),
                    20 => ("Unison".to_owned(), Page::Unison(j)),
                    _ => ("WheelMatrix".to_owned(), Page::Matrix),
                }
            }
            Some(1) => ("Flow".to_owned(), Page::Paths),
            Some(15) => {
                ui.assets.hovered_frame = Some((j, 2));
                ui.hover = Some((FRAME_STRIP.0 + FRAME_STRIP.2 * 0.5, FRAME_STRIP.1 + 15.));
                ("FrameHover".to_owned(), Page::Oscillators(j))
            }
            Some(16) => {
                ui.orbit_expanded = true;
                ("WideOrbit".to_owned(), Page::Oscillators(j))
            }
            Some(17) => {
                ui.assets.mode = TableTool::Levels;
                ui.assets.frame = 2;
                let (_, r) = TABLE_TOOLS
                    .iter()
                    .find(|(tool, _)| *tool == TableTool::Tween)
                    .unwrap();
                ui.hover = Some((r.0 + 8., r.1 + 8.));
                ("TweenLevels".to_owned(), Page::Oscillators(j))
            }
            Some(14) => {
                set_live(&mut ui, MATRIX_FM + 1, 0.42);
                set_live(&mut ui, NETWORK + 6, 0.20);
                set_live(&mut ui, MATRIX_RING + 5, 0.67);
                ui.drag = Some(events::Drag::Adjust {
                    key: Value::Knob(MATRIX_FM + 1),
                    last: (0., 0.),
                    n: 0.42,
                    started: true,
                });
                ("FlowEdit".to_owned(), Page::OscMod(j))
            }
            Some(2) => {
                ui.selected = Some(0);
                ("FlowDepth".to_owned(), Page::OscMod(j))
            }
            Some(12) => ("Envelopes".to_owned(), Page::Motion(2)),
            Some(13) => {
                ui.selected = Some(ENV4_SOURCE);
                set_live(&mut ui, AMP_LINK, 0.);
                ("EnvDepth".to_owned(), Page::Motion(ENV4_SOURCE))
            }
            Some(8) => {
                set_live(&mut ui, AUDIO, 0.5);
                ("LfoRate".to_owned(), Page::Motion(0))
            }
            Some(9) => ("BusRate".to_owned(), Page::Motion(MAIN_MOD)),
            Some(10) => ("FilterRates".to_owned(), Page::Filters),
            Some(11) => {
                ui.selected = Some(5);
                ("FlowRing".to_owned(), Page::OscMod(j))
            }
            Some(i @ 6..=7) => {
                use crate::studio::BodyPlace;
                set_live(&mut ui, BODY, 0.45);
                let mut design = ui.controls.design.write();
                design.body_place = if i == 6 {
                    BodyPlace::PreFilters
                } else {
                    BodyPlace::Parallel
                };
                design.input.body_excite = crate::input::BodyExciteSource::Main;
                (
                    if i == 6 { "FlowPre" } else { "FlowParallel" }.to_owned(),
                    Page::Paths,
                )
            }
            Some(i @ 3..=5) => {
                let base = effect(crate::effects::SHAPER);
                set_live(&mut ui, base + crate::effects::POWER, 1.);
                for (j, n) in shape_points(3).into_iter().enumerate() {
                    set_live(&mut ui, SHAPE + j, n);
                }
                let slot = ui.controls.view_design().order.slot(crate::effects::SHAPER);
                ui.controls.edit_order().move_to(slot, 0);
                if i == 5 {
                    ("Rack".to_owned(), Page::Effects)
                } else {
                    ui.set_rack_view(Some(crate::effects::SHAPER));
                    ui.selected = (i == 4).then_some(0);
                    (
                        if i == 4 { "ShaperDepth" } else { "Shaper" }.to_owned(),
                        Page::Effects,
                    )
                }
            }
            _ => (name, Page::Oscillators(j)),
        };
        ui.page = page;
        {
            let mut lib = ui.controls.library.write();
            lib.engines[j] = kind;
            if kind.file() {
                lib.clips[j] = Some(clip.clone());
            }
        }
        let light = index % 2 == 1;
        if matches!(kind, Kind::Basic | Kind::Dsf) {
            ui.hover = Some((OSC_TRACK_BAR.0 + 12., OSC_TRACK_BAR.1 + 10.));
            ui.controls.set_solo(Some(0));
            ui.controls.bank.write().slots[0]
                .as_mut()
                .unwrap()
                .sound
                .knobs[OSC_TRACK[j]] = if kind == Kind::Basic { 0.5 } else { 0. };
        }
        *ui.monitor.frame.write() = if ui.controls.library.read().bypass[j] {
            let mut synth = crate::engine::Engine::new(48000.);
            let library = ui.controls.view_library();
            synth.settings.design = ui.controls.view_design();
            synth.settings.engines = library.engines;
            synth.target(ui.sound(), LIVE, 0.);
            synth.note_on(0, 60, 0.8, None);
            synth.play_wheels([Some(0.75), Some(0.3)]);
            for _ in 0..1024 {
                synth.tick_with(&library);
            }
            synth.frame()
        } else {
            Frame {
                values: ui.sound().knobs,
                ..Default::default()
            }
        };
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
}

#[test]
fn preset_bank_picker_filters_without_loading_and_supports_long_lists() {
    let mut ui = view();
    ui.page = Page::Library;
    ui.browser.refresh_in(None);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, BANK_SELECTOR);
    let ob_idx = ui
        .browser
        .banks
        .iter()
        .position(|b| b.label() == "Oberheim Classics")
        .unwrap();
    choose(&mut ui, &mut ev, ob_idx);
    assert_eq!(ui.browser.bank.label(), "Oberheim Classics");
    assert_eq!(ui.browser.entries.len(), 20);
    assert_eq!(ui.controls.setup.read().name, "Initial sound");
    assert!(ui.history.undo.is_empty());
    tap(&mut ui, &mut ev, filter_tag_chip(0));
    assert_eq!(ui.browser.entries.len(), 2);
    ui.input(
        &mut ev,
        &WindowEvent::KeyDown(Code::ArrowDown, None),
        0.,
        0.,
    );
    assert_eq!(ui.controls.setup.read().name, ui.browser.entries[0].name);
    tap(&mut ui, &mut ev, FILTER_ALL);
    assert_eq!(ui.browser.entries.len(), crate::program::SHIPPED.len());

    for (name, patch) in [
        ("Minimoog Model D", "Walnut Bass"),
        ("JUNO-60", "Pulse Bell"),
        ("DX7", "Studio Tines"),
        ("Prophet-5", "Poly Mod Bell"),
        ("Jupiter-8", "Sync Ribbon"),
        ("CS-80", "Brass Horizon"),
    ] {
        let index = ui
            .browser
            .banks
            .iter()
            .position(|bank| bank.label() == name)
            .unwrap();
        tap(&mut ui, &mut ev, BANK_SELECTOR);
        choose(&mut ui, &mut ev, index);
        assert_eq!(ui.browser.entries.len(), 20, "{name}");
        assert!(ui
            .browser
            .entries
            .iter()
            .all(|entry| entry.bank.label() == name));
        assert!(ui.browser.entries.iter().any(|entry| entry.name == patch));
        let first = ui.browser.entries[0].name.clone();
        tap(&mut ui, &mut ev, preset_row(0));
        assert_eq!(ui.controls.setup.read().name, first);
        assert!(ui.controls.bank.read().slots.iter().all(Option::is_some));
    }
    tap(&mut ui, &mut ev, FILTER_ALL);
    ui.browser
        .banks
        .extend((0..120).map(|i| library::PresetBank::Folder(format!("Folder {i}"))));
    tap(&mut ui, &mut ev, BANK_SELECTOR);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::ArrowUp, None), 0., 0.);
    let last = ui.browser.banks.len() - 1;
    choose(&mut ui, &mut ev, last);
    assert_eq!(ui.browser.bank.label(), "Folder 119");
    tap(&mut ui, &mut ev, BANK_SELECTOR);
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), BANK_SELECTOR.0 + 10., 200.);
    choose(&mut ui, &mut ev, last - 12);
    assert_eq!(ui.browser.bank.label(), "Folder 107");
}

#[test]
fn preset_bank_authoring_keeps_same_named_files_and_metadata_independent() {
    use crate::program::{tag_mask, Program};
    let folder = std::env::temp_dir().join(format!(
        "tableau-bank-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut ui = view();
    ui.page = Page::Library;
    ui.browser.root = Some(folder.clone());
    ui.browser.refresh();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let enter = |ui: &mut Surface, ev: &mut EventContext, r, name: &str| {
        tap(ui, ev, r);
        for ch in name.chars() {
            ui.input(ev, &WindowEvent::CharInput(ch), 0., 0.);
        }
        ui.input(ev, &WindowEvent::KeyDown(Code::Enter, None), 0., 0.);
    };
    enter(&mut ui, &mut ev, NEW_BANK, "../Invalid");
    assert_eq!(ui.browser.status, Some("Invalid galaxy name"));
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    for name in ["A", "B"] {
        enter(&mut ui, &mut ev, NEW_BANK, name);
        assert_eq!(ui.browser.bank.label(), name);
        enter(&mut ui, &mut ev, SAVE, "Copper");
        assert_eq!(ui.browser.entries.len(), 1);
        assert_eq!(ui.browser.entries[0].key, format!("{name}/Copper"));
        assert!(Program::load(&folder.join(name).join("Copper.tableau")).is_ok());
    }
    tap(&mut ui, &mut ev, fav_rect(0));
    tap(&mut ui, &mut ev, EDIT_PRESET_TAGS);
    tap(&mut ui, &mut ev, tag_checkbox(0));
    tap(&mut ui, &mut ev, TAG_DONE);
    ui.browser.catalog.clear();
    ui.browser.refresh();
    assert_eq!(ui.browser.meta_for("B/Copper"), (tag_mask(&["Bass"]), true));
    assert_eq!(ui.browser.meta_for("A/Copper"), (0, false));
    tap(&mut ui, &mut ev, FILTER_ALL);
    ui.browser.query = "Copper".into();
    ui.browser.filter();
    tap(&mut ui, &mut ev, preset_row(0));
    assert_eq!(ui.browser.selected.as_deref(), Some("A/Copper"));
    ui.input(
        &mut ev,
        &WindowEvent::KeyDown(Code::ArrowDown, None),
        0.,
        0.,
    );
    assert_eq!(ui.browser.selected.as_deref(), Some("B/Copper"));
    tap(&mut ui, &mut ev, VOICING[2].0);
    tap(&mut ui, &mut ev, SAVE_DIRECT);
    assert_eq!(ui.browser.bank.label(), "B");
    // A/Copper must remain a selectable star when B/Copper is loaded.
    ui.browser.bank = library::PresetBank::Folder("A".into());
    ui.ensure_galaxy_neighbors();
    {
        let sky = ui.galaxy.borrow();
        assert!(sky.outside_bank);
        assert_eq!(sky.neighbors().len(), 1);
        assert_eq!(sky.neighbors()[0].key, "A/Copper");
    }
    ui.browser.bank = library::PresetBank::Folder("B".into());
    ui.ensure_galaxy_neighbors();
    assert!(!ui.galaxy.borrow().outside_bank);
    let saved = Program::load(&folder.join("B/Copper.tableau")).unwrap();
    assert_eq!(saved.setup.mode, crate::performance::Mode::Mono);
    tap(&mut ui, &mut ev, VOICING[0].0);
    assert_eq!(ui.controls.playing_mode(), saved.setup.mode);
    assert!(!folder.join("Copper.tableau").exists());

    // Simulate an author distributing a renamed copy in a third bank.
    let shipped = folder.join("My Pack");
    std::fs::create_dir(&shipped).unwrap();
    std::fs::copy(
        folder.join("B/Copper.tableau"),
        shipped.join("Bronze.tableau"),
    )
    .unwrap();
    tap(&mut ui, &mut ev, REFRESH);
    tap(&mut ui, &mut ev, FILTER_ALL);
    ui.browser.query = "my pack".into();
    ui.browser.filter();
    assert_eq!(ui.browser.entries.len(), 1);
    tap(&mut ui, &mut ev, preset_row(0));
    assert_eq!(ui.controls.setup.read().name, "Bronze");
    tap(&mut ui, &mut ev, SAVE_DIRECT);
    assert!(!shipped.join("Copper.tableau").exists());
    assert_eq!(
        Program::load(&shipped.join("Bronze.tableau"))
            .unwrap()
            .setup
            .name,
        "Bronze"
    );
    std::fs::rename(&shipped, folder.join("Moved")).unwrap();
    tap(&mut ui, &mut ev, SAVE_DIRECT);
    assert_eq!(ui.browser.status, Some("Galaxy unavailable"));
    assert!(!folder.join("Bronze.tableau").exists());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn orbit_latch_groups_hover_and_keeps_motion_controls() {
    let mut ui = view();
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
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, panel_button(4));
    tap(&mut ui, &mut ev, tab(0));
    assert!(ui.orbit_latch() && ui.orbit_expanded);
    assert!(ui.history.undo.is_empty());
    ui.orbit_slide = None;
    tap(&mut ui, &mut ev, DOCK_MORE_BTN);
    // Empty sky between Left Preset Drawer and Bottom Dock hits GalaxySpace.
    let sky = (ORBIT_PRESET_DRAWER.0 + ORBIT_PRESET_DRAWER.2 + 40., 160.);
    assert_eq!(ui.hit_at(sky.0, sky.1), Some(Hit::GalaxySpace));
    assert!(ui.orbit_panels.motion);
    assert!(!matches!(ui.hit_at(1100., 137.),Some(Hit::Arm(_))));
    for key in ORBIT_OPTIONS {
        let (x, y, _, _) = ui.orbit_field(key);
        assert_eq!(
            ui.raw_hit_at(x + 5., y + 5.),
            Some(Hit::Value(Value::Knob(key)))
        );
    }
    tap(&mut ui, &mut ev, DOCK_MORE_BTN);
    for v in [[0.25, 0.75], [0.75, 0.25]] {
        let (x, y) = ui.orbit_point_screen(v);
        assert_eq!(ui.hit_at(x, y), Some(Hit::OrbitPad));
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
    }
    assert!(ui.orbit_tracking);
    ui.input(&mut ev, &WindowEvent::MouseLeave, 0., 0.);
    assert!(!ui.orbit_tracking);
    assert_eq!(ui.history.undo.len(), 1);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert!(!ui.orbit_expanded);
    tap(&mut ui, &mut ev, panel_button(0));
    assert!(ui.record_path && !ui.orbit_latch());
    BackendContext::new_with_event_manager(&mut cx).process_events();
    for (i, a, b) in [(196, 0.25, 0.75), (197, 0.75, 0.25)] {
        let ptr = ui.controls.live[CHANNEL[i]].knob.as_ptr();
        let events: Vec<_> = changes
            .borrow()
            .iter()
            .filter(|e| e.0 == ptr)
            .map(|e| (e.1, e.2))
            .collect();
        assert_eq!(events.len(), 4);
        assert_eq!(events[0], (0, 0.));
        assert!((events[1].1 - a).abs() < 1e-3 && events[1].0 == 1);
        assert!((events[2].1 - b).abs() < 1e-3 && events[2].0 == 1);
        assert_eq!(events[3], (2, 0.));
    }
}

#[test]
fn galaxy_browsing_docks_the_live_patch_until_a_full_load_or_return() {
    let mut ui = view();
    ui.browser.root = None;
    ui.browser.refresh_in(None);
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let at = |ui: &Surface, r: Rect| ui.hit_at(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
    tap(&mut ui, &mut ev, tab(0));
    ui.orbit_slide = None;
    tap(&mut ui, &mut ev, ORBIT_VIEW_GALAXY);
    let bank = library::PresetBank::Factory("JUNO-60");
    let galaxy = {
        let sky = ui.galaxy.borrow();
        let pos = sky.galaxy_profile(&bank).unwrap().atlas_world_pos;
        sky.active_camera().project_world(WIDE_ORBIT, pos).unwrap()
    };
    tap(&mut ui, &mut ev, (galaxy.sx, galaxy.sy, 0., 0.));
    assert_eq!(ui.browser.bank, bank);
    assert!(ui.browsing_galaxy());
    assert_eq!(ui.controls.setup.read().name, "Initial sound");
    assert!(ui.history.undo.is_empty());
    assert!(!matches!(at(&ui, WIDE_ORBIT), Some(Hit::OrbitPad)));
    assert_ne!(at(&ui, DOCK_PLAY_BTN), Some(Hit::OrbitButton(1)));
    assert_eq!(at(&ui, ORBIT_HIT), Some(Hit::OrbitPad));
    assert_eq!(at(&ui, FADE), Some(Hit::Value(Value::Fade)));
    let mut right = FADE.0 + FADE.2;
    for button in [0, 1, 6] {
        let r = panel_button(button);
        assert!(r.0 > right && r.1 >= FADE.1 && r.1 + r.3 <= FADE.1 + FADE.3);
        let hit = ui.raw_hit_at(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
        assert_eq!(hit, Some(Hit::OrbitButton(button)));
        right = r.0 + r.2;
    }
    for i in 0..SLOTS.len() {
        assert_eq!(at(&ui, scene_name(i)), Some(Hit::Cue(FIRST + i)));
        assert_eq!(at(&ui, solo(i)), Some(Hit::Solo(i)));
    }
    tap(&mut ui, &mut ev, solo(1));
    assert_eq!(ui.controls.solo(), Some(1));
    tap(&mut ui, &mut ev, CANCEL);
    assert!(ui.controls.solo().is_none());
    tap(&mut ui, &mut ev, arm(2));
    assert_eq!(ui.armed, Some(2));
    tap(&mut ui, &mut ev, CANCEL);
    assert!(ui.armed.is_none());
    tap(&mut ui, &mut ev, panel_button(2));
    assert!(ui.orbit_menu);
    assert_eq!(at(&ui, orbit_control(209)), Some(Hit::Value(Value::Knob(209))));
    tap(&mut ui, &mut ev, panel_button(2));
    tap(&mut ui, &mut ev, panel_button(4));
    assert!(ui.orbit_latch());
    let (x, y) = orbit_screen(ORBIT_GRAPH, [0.32, 0.84]);
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
    assert!(ui.orbit_tracking);
    ui.input(&mut ev, &WindowEvent::MouseLeave, 0., 0.);
    let clear = ui.orbit_panels.clear_button(true);
    tap(&mut ui, &mut ev, clear);
    assert!(ui.orbit_panels.clear);
    assert_ne!(at(&ui, ORBIT_HIT), Some(Hit::OrbitPad));
    tap(&mut ui, &mut ev, ORBIT_CLEAR_SKY_BTN);
    assert_eq!(at(&ui, ORBIT_HIT), Some(Hit::OrbitPad));
    tap(&mut ui, &mut ev, ORBIT_VIEW_SOLAR);
    assert_eq!(ui.browser.bank.label(), "Tableau");
    assert!(!ui.browsing_galaxy());
    assert!(ui.orbit_latch());
    assert_eq!(at(&ui, WIDE_ORBIT), Some(Hit::OrbitPad));

    tap(&mut ui, &mut ev, ORBIT_BANK_SELECTOR);
    let index = ui.browser.banks.iter().position(|b| *b == bank).unwrap();
    choose(&mut ui, &mut ev, index);
    assert!(ui.browsing_galaxy());
    tap(&mut ui, &mut ev, PRESET);
    ui.browser.load_parts = 1;
    tap(&mut ui, &mut ev, orbit_preset_row(0, false));
    assert_eq!(ui.controls.setup.read().name, "Initial sound");
    assert!(ui.browsing_galaxy());
    ui.browser.load_parts = LOAD_ALL;
    let (star, name) = {
        let sky = ui.galaxy.borrow();
        let s = &sky.neighbors()[0];
        let bounds = ui.orbit_panels.sky_bounds(true);
        let p = sky.active_camera().project_world(bounds, s.world_pos).unwrap();
        ((p.sx, p.sy, 0., 0.), s.name.clone())
    };
    assert_eq!(at(&ui, star), Some(Hit::GalaxyPreset(0)));
    tap(&mut ui, &mut ev, star);
    assert_eq!(ui.controls.setup.read().name, name);
    assert!(!ui.browsing_galaxy());
    assert!(ui.galaxy.borrow().neighbors().iter().all(|s| s.name != name));
    assert_ne!(at(&ui, ORBIT_HIT), Some(Hit::OrbitPad));
}

#[test]
fn expanded_orbit_galaxy_camera_and_preset_warp() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, tab(0));
    assert!(ui.orbit_expanded);
    ui.orbit_slide = None;
    // Collapse panels so the full galaxy sky is unobstructed for camera & star tests.
    tap(&mut ui, &mut ev, ORBIT_CLEAR_SKY_BTN);
    assert!(ui.orbit_panels.clear);
    ui.ensure_galaxy_neighbors();

    // Dragging empty interstellar space orbits the 3D camera without polluting undo history.
    let space = (ORBIT_PRESET_DRAWER.0 + 40., 160.);
    assert_eq!(ui.hit_at(space.0, space.1), Some(Hit::GalaxySpace));
    let yaw_before = ui.galaxy.borrow().camera.yaw;
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        space.0,
        space.1,
    );
    ui.input(
        &mut ev,
        &WindowEvent::MouseMove(space.0 + 60., space.1 + 20.),
        space.0 + 60.,
        space.1 + 20.,
    );
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        space.0 + 60.,
        space.1 + 20.,
    );
    assert!((ui.galaxy.borrow().camera.yaw - yaw_before).abs() > 0.1);
    assert!(ui.history.undo.is_empty());

    // Scrolling zooms the 3D camera and double-clicking empty space resets it.
    let zoom_before = ui.galaxy.borrow().camera.zoom;
    ui.input(&mut ev, &WindowEvent::MouseScroll(0., 2.), space.0, space.1);
    assert!(ui.galaxy.borrow().camera.zoom > zoom_before);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDoubleClick(MouseButton::Left),
        space.0,
        space.1,
    );
    assert!((ui.galaxy.borrow().camera.yaw - yaw_before).abs() < 1e-5);
    assert!((ui.galaxy.borrow().camera.zoom - zoom_before).abs() < 1e-5);

    // Clicking a nearby preset star in the galaxy warps to that preset and records undo.
    let original_name = ui.controls.setup.read().name.clone();
    let (star_idx, star_name, star_pos) = {
        let g = ui.galaxy.borrow();
        let cam = g.active_camera();
        g.neighbors()
            .iter()
            .enumerate()
            .find_map(|(i, s)| {
                let p = cam.project_world(WIDE_ORBIT, s.world_pos)?;
                let in_open_sky = p.sx > WIDE_ORBIT.0 + 36.
                    && p.sx < WIDE_ORBIT.0 + WIDE_ORBIT.2 - 36.
                    && p.sy > 112.
                    && p.sy < ORBIT_TRANSPORT.1 - 12.;
                in_open_sky.then(|| (i, s.name.clone(), (p.sx, p.sy)))
            })
            .expect("at least one visible neighbor preset star")
    };
    assert_eq!(
        ui.hit_at(star_pos.0, star_pos.1),
        Some(Hit::GalaxyPreset(star_idx))
    );
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        star_pos.0,
        star_pos.1,
    );
    ui.input(
        &mut ev,
        &WindowEvent::MouseUp(MouseButton::Left),
        star_pos.0,
        star_pos.1,
    );
    assert_eq!(ui.controls.setup.read().name, star_name);
    assert_ne!(star_name, original_name);
    assert!(ui.galaxy.borrow().warp_progress().is_some());
    assert_eq!(ui.history.undo.len(), 1);
}

#[test]
fn keep_patch_tails_is_a_browser_preference() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let (x, y, _, _) = KEEP_PATCH_TAILS;
    assert_ne!(ui.hit_at(x + 5., y + 5.), Some(Hit::KeepPatchTails));
    ui.open_page(Page::Library);
    let before = *ui.controls.keep_patch_tails.read();
    tap(&mut ui, &mut ev, KEEP_PATCH_TAILS);
    assert_ne!(*ui.controls.keep_patch_tails.read(), before);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn brightness_estimation_orders_dark_vs_bright_presets() {
    use crate::program::{estimate_brightness, Program};
    let mut dark = Program::shipped(0);
    dark.live.knobs[CUTOFF] = 0.12;
    dark.live.knobs[FILTER_MIX[0]] = 1.0;
    dark.live.knobs[MODE] = 0.0;
    dark.live.knobs[WAVE_X[0]] = 0.0;
    dark.live.knobs[WAVE_Y[0]] = 0.0;
    dark.library.engines[0] = Kind::Basic;

    let mut bright = dark.clone();
    bright.live.knobs[CUTOFF] = 0.94;
    bright.live.knobs[MODE] = 0.85;
    bright.live.knobs[WAVE_X[0]] = 0.5;
    bright.live.knobs[WAVE_Y[0]] = 1.0;
    bright.live.knobs[DRIVES[0]] = 0.7;

    let b_dark = estimate_brightness(&dark);
    let b_bright = estimate_brightness(&bright);
    assert!((0. ..=1.).contains(&b_dark) && (0. ..=1.).contains(&b_bright));
    assert!(
        b_bright > b_dark + 0.35,
        "expected bright ({b_bright}) >> dark ({b_dark})"
    );
}

#[test]
fn orbit_jump_speed_is_project_only_and_locks_preserve_latch_and_orbit() {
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

    let fade_ptr = ui.controls.fade.as_ptr();
    let mode_ptr = ui.controls.live[CHANNEL[199]].knob.as_ptr();

    // Open full-screen Orbit, enable Mouse latch, customize pad, and lock latch and playback.
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        tap(&mut ui, &mut ev, PRESET);
        ui.orbit_slide = None;
        ui.browser.refresh_in(None);
        assert_eq!(ui.page, Page::Orbit);

        tap(&mut ui, &mut ev, DOCK_LATCH_BTN);
        assert!(ui.orbit_latch());
        {
            let mut design = ui.controls.design.write();
            design.pad.per_voice = true;
            design.pad.closed = true;
            design.pad.count = 3;
            design.pad.path[0] = [0.2, 0.2];
            design.pad.path[1] = [0.8, 0.3];
            design.pad.path[2] = [0.5, 0.8];
        }

        tap(&mut ui, &mut ev, DOCK_LATCH_LOCK);
        tap(&mut ui, &mut ev, DOCK_ORBIT_LOCK);
        let locks = *ui.controls.orbit_locks.read();
        assert!(locks.mouse_latch && locks.orbit_playback);

        // Build a preset with very different orbit playback, then load it while locked.
        let mut incoming = crate::program::Program::shipped(2);
        incoming.live.knobs[199] = 0.2; // Loop
        incoming.live.knobs[200] = 0.1;
        incoming.design.pad.per_voice = false;
        incoming.design.pad.closed = false;
        incoming.design.pad.count = 0;
        ui.load_component(&mut ev, incoming);
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();

    assert!(
        !changes.borrow().iter().any(|&(p, _)| p == fade_ptr),
        "preset loads must leave Jump Speed alone"
    );
    assert!(
        !changes.borrow().iter().any(|&(p, _)| p == mode_ptr),
        "locked orbit playback must not be overwritten by preset load"
    );
    assert!(ui.orbit_latch());
    assert!(ui.controls.design.read().pad.per_voice);
    assert!(ui.controls.design.read().pad.closed);
    assert_eq!(ui.controls.design.read().pad.count, 3);

    // Unlock latch and playback and load again -> incoming values apply and latch disengages on Loop playback.
    changes.borrow_mut().clear();
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        tap(&mut ui, &mut ev, DOCK_LATCH_LOCK);
        tap(&mut ui, &mut ev, DOCK_ORBIT_LOCK);
        let mut incoming = crate::program::Program::shipped(2);
        incoming.live.knobs[199] = 0.2; // Loop
        incoming.design.pad.per_voice = false;
        incoming.design.pad.closed = false;
        incoming.design.pad.count = 0;
        ui.load_component(&mut ev, incoming);
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();

    assert!(!changes.borrow().iter().any(|&(p, _)| p == fade_ptr));
    assert!(changes
        .borrow()
        .iter()
        .any(|&(p, n)| p == mode_ptr && (n - 0.2).abs() < 1e-4));
    assert!(!ui.orbit_latch());
    assert!(!ui.controls.design.read().pad.per_voice);
    assert_eq!(ui.controls.design.read().pad.count, 0);
    // Partial imports also preserve the project value, including scene and performance data.
    changes.borrow_mut().clear();
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        for i in 0..LOAD_PARTS.len() {
            ui.browser.load_parts = 1 << i;
            ui.load_component(&mut ev, crate::program::Program::shipped(1));
        }
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    assert!(!changes.borrow().iter().any(|&(p, _)| p == fade_ptr));
}

#[test]
fn orbit_floating_controls_and_clear_sky() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, tab(0));
    ui.orbit_slide = None;
    assert_eq!(ui.page, Page::Orbit);
    assert!(!ui.orbit_panels.presets && !ui.orbit_panels.motion);
    tap(&mut ui, &mut ev, PRESET);
    assert!(ui.orbit_panels.presets);
    tap(&mut ui, &mut ev, ORBIT_PRESET_COLLAPSE);
    assert!(!ui.orbit_panels.presets);
    tap(&mut ui, &mut ev, DOCK_MORE_BTN);
    assert!(ui.orbit_panels.motion);
    for (i, &source) in ORBIT_MOTION_SOURCES.iter().enumerate() {
        let (x, y, _, _) = orbit_motion_chip(i, true);
        assert_eq!(ui.hit_at(x + 6., y + 7.), Some(Hit::Source(source)));
    }
    tap(&mut ui, &mut ev, ORBIT_CLEAR_SKY_BTN);
    assert!(ui.orbit_panels.clear && !ui.orbit_panels.motion);
    let (x, y, _, _) = DOCK_FADE_BAR;
    assert_ne!(ui.hit_at(x + 4., y + 4.), Some(Hit::Value(Value::Fade)));
    tap(&mut ui, &mut ev, ORBIT_CLEAR_SKY_BTN);
    assert!(!ui.orbit_panels.clear);
    assert_eq!(ui.hit_at(x + 4., y + 4.), Some(Hit::Value(Value::Fade)));
}

#[test]
fn drag_bank_galaxy_to_keyboard_loads_dark_and_bright_presets_and_updates_recents() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);

    tap(&mut ui, &mut ev, PRESET);
    ui.orbit_slide = None;
    ui.browser.root = None; // Keep unit test isolated from disk index.
    ui.browser.refresh_in(None);
    ui.ensure_galaxy_neighbors();

    // Drag active galaxy selector (All galaxies) onto the lowest key (darkest) vs highest key (brightest).
    let sx = ORBIT_BANK_SELECTOR.0 + ORBIT_BANK_SELECTOR.2 * 0.5;
    let sy = ORBIT_BANK_SELECTOR.1 + ORBIT_BANK_SELECTOR.3 * 0.5;
    assert_eq!(ui.hit_at(sx, sy), Some(Hit::PresetBank));

    let bounds = ui.key_bounds();
    let low_x = bounds.0 + 12.;
    let high_x = bounds.0 + bounds.2 - 12.;
    let ky = KEYS.1 + KEYS.3 * 0.5;

    for (tx, expected_dark) in [(low_x, true), (high_x, false)] {
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), sx, sy);
        ui.input(&mut ev, &WindowEvent::MouseMove(tx, ky), tx, ky);
        ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), tx, ky);
        let loaded_name = ui.controls.setup.read().name.clone();
        let loaded_entry = ui
            .browser
            .all_entries()
            .iter()
            .find(|e| e.name == loaded_name)
            .expect("loaded preset exists in catalog");
        if expected_dark {
            assert!(loaded_entry.brightness < 0.42, "expected dark preset, got {} ({})", loaded_name, loaded_entry.brightness);
        } else {
            assert!(loaded_entry.brightness > 0.58, "expected bright preset, got {} ({})", loaded_name, loaded_entry.brightness);
        }
    }

    // Both loaded presets should now populate the Recents galaxy!
    let recents = ui.browser.entries_for_bank(&library::PresetBank::Recents);
    assert!(recents.len() >= 2, "expected at least 2 recent presets, got {}", recents.len());
}

#[test]
fn section_bypass_switches_are_independent_of_tab_selection_and_undoable() {
    use crate::modulation::SectionBypass;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let on = SectionBypass::default();
    let before = ui.sound();
    for (tab, page, off) in [
        (NOISE_TAB, Page::Noise(2), SectionBypass { noise: true, ..on }),
        (OSC_MOD_TAB, Page::OscMod(2), SectionBypass { osc_mod: true, ..on }),
        (RESONANCE_TAB, Page::Resonance(2), SectionBypass { resonance: true, ..on }),
    ] {
        ui.page = Page::Oscillators(2);
        tap(&mut ui, &mut ev, power_rect(tab));
        assert_eq!(ui.page, Page::Oscillators(2));
        assert_eq!(ui.controls.design.read().bypass, off);
        let saved = Controls::default();
        saved.deserialize_fields(&ui.controls.serialize_fields());
        assert_eq!(saved.design.read().bypass, off);
        ui.history_step(&mut ev, false);
        assert_eq!(ui.controls.design.read().bypass, on);
        ui.history_step(&mut ev, true);
        assert_eq!(ui.controls.design.read().bypass, off);
        tap(&mut ui, &mut ev, tab);
        assert_eq!(ui.page, page);
        assert_eq!(ui.controls.design.read().bypass, off);
        tap(&mut ui, &mut ev, power_rect(tab));
        assert_eq!(ui.controls.design.read().bypass, on);
        assert_eq!(ui.sound(), before);
    }
}

#[test]
fn oscillator_bypass_and_fm_editor_keep_their_own_targets() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    for (j, pos) in POSITIONS.into_iter().enumerate() {
        ui.page = Page::Oscillators(j);
        let before = ui.sound();
        tap(&mut ui, &mut ev, osc_bypass(j));
        let expected = std::array::from_fn(|i| i == j);
        assert_eq!(ui.controls.library.read().bypass, expected);
        assert_eq!(ui.sound(), before);
        let saved = Controls::default();
        saved.deserialize_fields(&ui.controls.serialize_fields());
        assert_eq!(saved.library.read().bypass, expected);
        ui.history_step(&mut ev, false);
        assert_eq!(ui.controls.library.read().bypass, [false; 3]);
        ui.controls.library.write().engines[j] = Kind::Noise;
        let (x, y, w, h) = position_slider(Kind::Noise);
        assert_eq!(
            ui.hit_at(x + w / 2., y + h / 2.),
            Some(Hit::Value(Value::Knob(pos)))
        );
        ui.controls.set_solo(Some(0));
        tap(&mut ui, &mut ev, position_slider(Kind::Noise));
        assert!((ui.sound().knobs[pos] - 0.5).abs() < 1e-5);
        ui.controls.set_solo(None);
    }
}

#[test]
fn performance_wheels_spring_latch_and_keep_mod_routing() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let down = WindowEvent::MouseDown(MouseButton::Left);
    let up = WindowEvent::MouseUp(MouseButton::Left);
    for i in [1, 0] {
        let (x, y, w, h) = wheel_rect(i);
        ui.input(&mut ev, &down, x + w / 2., y + h / 2.);
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
        assert_eq!(ui.monitor.wheels.lock()[i], Some(1.));
        ui.input(&mut ev, &up, x, y);
    }
    assert_eq!(*ui.monitor.wheels.lock(), [Some(0.5), Some(1.)]);
    let (x, y, ..) = wheel_rect(0);
    ui.input(&mut ev, &down, x + 10., y + 3.);
    ui.input(&mut ev, &WindowEvent::FocusOut, x, y);
    assert_eq!(ui.monitor.wheels.lock()[0], Some(0.5));
    assert!(ui.history.undo.is_empty());
    tap(&mut ui, &mut ev, source(MOD_WHEEL));
    assert_eq!(ui.source(), Some(MOD_WHEEL));
    ui.page = Page::Oscillators(0);
    ui.controls.set_solo(Some(0));
    ui.controls.library.write().bypass[0] = true;
    let level = POS_A + 4;
    let before = ui.sound();
    let (sx, sy, sw, sh) = source(PITCH_WHEEL);
    ui.input(&mut ev, &down, sx + sw / 2., sy + sh / 2.);
    let r = ui.locate(level).unwrap().1;
    let (x, y) = (r.0 + r.2 / 2., r.1 + r.3 / 2.);
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
    assert_eq!(ui.preview(), Some(Preview::Sound(PITCH_WHEEL, level, None)));
    ui.input(&mut ev, &up, x, y);
    assert_eq!(ui.source(), Some(PITCH_WHEEL));
    assert!((ui.sound().depth[PITCH_WHEEL][level] - 0.2).abs() < 1e-5);
    assert_eq!(*ui.monitor.wheels.lock(), [Some(0.5), Some(1.)]);
    *BackendContext::new(&mut cx).modifiers() = Modifiers::CTRL;
    let mut ev = EventContext::new_with_current(&mut cx, target);
    tap(&mut ui, &mut ev, r);
    assert_eq!(ui.sound(), before);
}

#[test]
fn tracking_slider_edits_the_selected_oscillator_only() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.controls.set_solo(Some(0));
    for (j, key) in OSC_TRACK.into_iter().enumerate() {
        ui.page = Page::Oscillators(j);
        let before = ui.sound();
        let (x, y, w, h) = OSC_TRACK_BAR;
        for n in [0., 0.5, 1.] {
            tap(&mut ui, &mut ev, (x + 2. + n * (w - 6.), y, 2., h));
            assert!((ui.sound().knobs[key] - n).abs() < 1e-6);
            assert_eq!(ui.tracking_oscillator(), Some(j));
        }
        assert_eq!(before, ui.sound());
    }
}

#[test]
fn tracking_preview_follows_pitch_or_tracking_only_while_hovering_or_dragging() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Oscillators(1);
    ui.controls.set_solo(Some(0));
    let (px, py) = (KEYS.0 + 12., KEYS.1 + 10.);
    for (key, osc) in [(OSC_TRACK[1], 1), (POS_C + 1, 2)] {
        let (_, (x, y, w, h)) = ui.locate(key).unwrap();
        let (x, y) = (x + w / 2., y + h / 2.);
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
        assert_eq!(ui.tracking_oscillator(), Some(osc));
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
        ui.input(&mut ev, &WindowEvent::MouseMove(px, py), px, py);
        assert_eq!(ui.tracking_oscillator(), Some(osc));
        assert_eq!(ui.hit_at(px, py), Some(Hit::Piano));
        ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), px, py);
        assert_eq!(ui.tracking_oscillator(), None);
    }
    ui.controls.library.write().engines[1] = Kind::LiveIn;
    ui.hover = Some((OSC_TRACK_BAR.0 + 10., OSC_TRACK_BAR.1 + 10.));
    assert_eq!(ui.tracking_oscillator(), None);
}

#[test]
fn expression_modes_share_one_source_and_hide_inactive_controls() {
    use crate::studio::ExpressionMode;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let (_, y, _, h) = macro_dial(3);
    let macro_bottom = y + h;
    for id in [VELOCITY, PRESSURE, SLIDE, KEY_SOURCE, STRIKE_SOURCE, GLIDE_VELOCITY] {
        let (x, y, w, _) = source(id);
        assert!(y >= macro_bottom && x >= MOD_STRIP.0 && x + w <= MOD_STRIP.0 + MOD_STRIP.2);
    }
    tap(&mut ui, &mut ev, ModGroup::Expression.header_rect());
    for (row, id) in EXPRESSION_ORDER.into_iter().enumerate() {
        let j = EXPRESSION_SOURCES.iter().position(|&src| src == id).unwrap();
        let current_row = ui.page_gesture_row().unwrap();
        if row != current_row {
            tap(&mut ui, &mut ev, motion_expand_btn(gesture_row(row, current_row)));
        }
        assert_eq!(ui.page, Page::Motion(id));
        assert!(ui.controls.design.read().gestures[j].mode == ExpressionMode::Direct);
        let mode_btn = gesture_mode_btn(row);
        let recipe_btn = gesture_recipe_btn(row);
        let rise_btn = gesture_rise_btn(row);
        let bar0 = gesture_bar(row, 0);
        let handle = motion_source_handle(gesture_row(row, row).1);
        for n in [1, 2, 0] {
            tap(&mut ui, &mut ev, mode_btn);
            choose(&mut ui, &mut ev, n);
            assert!(ui.controls.design.read().gestures[j].mode == ExpressionMode::ALL[n]);
            assert_eq!(
                ui.hit_at(bar0.0 + 14., bar0.1 + 14.),
                (n == 1).then_some(Hit::GestureBar(0))
            );
            assert_eq!(
                ui.hit_at(rise_btn.0 + 10., rise_btn.1 + 12.),
                (n != 0).then_some(Hit::GestureRise)
            );
            assert_eq!(
                ui.hit_at(recipe_btn.0 + 20., recipe_btn.1 + 12.),
                [None, Some(Hit::GestureRecipe), Some(Hit::Generator(4))][n]
            );
            assert_eq!(
                ui.hit_at(handle.0 + 30., handle.1 + 14.),
                Some(Hit::Source(id))
            );
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "Offscreen header FX proof"]
fn effects_header_tab_visual_modulation() {
    use crate::effects::{CHORUS, DELAY, FLANGER, PHASER, POWER, REVERB};
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    let out_dir = std::env::var_os("TABLEAU_FX_TAB_PROOF_DIR").map(std::path::PathBuf::from);
    if let Some(dir) = &out_dir {
        std::fs::create_dir_all(dir).unwrap();
    }
    let tmp = out_dir
        .clone()
        .unwrap_or_else(|| std::env::temp_dir().join("tableau_fx_tab_test"));
    std::fs::create_dir_all(&tmp).unwrap();

    let render_bytes = |gl: &mut pleasant_ui::preview::OffscreenGl,
                        ui: &Surface,
                        name: &str,
                        light: bool|
     -> Vec<u8> {
        let path = tmp.join(format!("{name}.ppm"));
        gl.render_ppm(SIZE.0 as u32, SIZE.1 as u32, &path, |canvas| {
            ui.render(
                canvas,
                (0., 0., SIZE.0, SIZE.1),
                light,
                if light { "LIGHT" } else { "DARK" },
            );
        });
        let raw = std::fs::read(&path).unwrap();
        if out_dir.is_none() {
            let _ = std::fs::remove_file(&path);
        }
        let body = SIZE.0 as usize * SIZE.1 as usize * 3;
        raw[raw.len() - body..].to_vec()
    };

    let region_diff = |a: &[u8], b: &[u8], r: Rect| -> usize {
        let stride = SIZE.0 as usize * 3;
        let x0 = (r.0 + LEFT).max(0.) as usize;
        let x1 = (r.0 + r.2 + LEFT).min(SIZE.0) as usize;
        let y0 = r.1.max(0.) as usize;
        let y1 = (r.1 + r.3).min(SIZE.1) as usize;
        let mut diff = 0usize;
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * stride + x * 3;
                if a[i..i + 3] != b[i..i + 3] {
                    diff += 1;
                }
            }
        }
        diff
    };

    let clear_fx = |ui: &mut Surface| {
        for u in 0..UNITS {
            set_live(ui, effect(u) + POWER, 0.);
            set_live(ui, effect(u) + 5, 0.);
        }
    };

    let mut ui = view();
    ui.page = Page::Oscillators(0);
    clear_fx(&mut ui);
    let dry_dark = render_bytes(&mut gl, &ui, "00_dry_dark", false);
    let dry_light = render_bytes(&mut gl, &ui, "00_dry_light", true);

    let cases: &[(&str, &[(usize, f32, &[(usize, f32)])])] = &[
        ("02_reverb", &[(REVERB, 0.85, &[(0, 0.8), (1, 0.85), (2, 0.35), (3, 0.9), (4, 0.35)])]),
        ("03_delay", &[(DELAY, 0.85, &[(0, 0.6), (1, 0.78), (2, 0.0), (3, 0.2), (4, 0.7)])]),
        ("04_delay_pong", &[(DELAY, 0.85, &[(0, 0.65), (1, 0.85), (2, 1.0), (3, 0.15), (4, 0.75)])]),
        ("05_chorus", &[(CHORUS, 0.85, &[(0, 0.65), (1, 0.8), (2, 0.6), (3, 0.9), (4, 0.5)])]),
        ("07_phaser", &[(PHASER, 0.85, &[(0, 0.65), (1, 0.85), (2, 0.5), (3, 0.8), (4, 0.8)])]),
        ("08_flanger", &[(FLANGER, 0.85, &[(0, 0.65), (1, 0.8), (2, 0.55), (3, 0.65), (4, 0.75)])]),
        (
            "09_stacked",
            &[
                (REVERB, 0.7, &[(0, 0.75), (1, 0.8), (2, 0.4), (3, 0.85)]),
                (DELAY, 0.7, &[(0, 0.55), (1, 0.75), (2, 0.9), (4, 0.65)]),
                (CHORUS, 0.7, &[(0, 0.55), (1, 0.75), (3, 0.85)]),
                (PHASER, 0.7, &[(0, 0.6), (1, 0.8), (2, 0.5), (4, 0.75)]),
            ],
        ),
    ];

    let full_header = (-LEFT, 0., SIZE.0, 58.);
    let behind_modules = (-LEFT, 60., SIZE.0, SIZE.1 - 60.);

    for &(label, setup) in cases {
        clear_fx(&mut ui);
        for &(unit, mix, params) in setup {
            set_live(&mut ui, effect(unit) + POWER, 1.);
            set_live(&mut ui, effect(unit) + 5, mix);
            for &(idx, val) in params {
                set_live(&mut ui, effect(unit) + idx, val);
            }
        }
        let dark = render_bytes(&mut gl, &ui, &format!("{label}_dark"), false);
        let light = render_bytes(&mut gl, &ui, &format!("{label}_light"), true);
        let fx_tab = tab(Page::Effects.section_index().unwrap());
        assert!(
            region_diff(&dry_dark, &dark, fx_tab) > 25,
            "{label} dark did not visibly modulate Effects tab"
        );
        assert!(
            region_diff(&dry_light, &light, fx_tab) > 25,
            "{label} light did not visibly modulate Effects tab"
        );
        assert!(
            region_diff(&dry_dark, &dark, full_header) > 200,
            "{label} dark did not spread across header"
        );
        if matches!(label, "02_reverb" | "03_delay" | "04_delay_pong" | "05_chorus" | "07_phaser" | "09_stacked") {
            assert!(
                region_diff(&dry_dark, &dark, behind_modules) > 100,
                "{label} dark did not spill into background behind modules"
            );
        }
    }

    // Live audio + Reverb & Delay patchy/pulsy synergy proof: compare quiet vs loud chord hit!
    clear_fx(&mut ui);
    set_live(&mut ui, effect(REVERB) + POWER, 1.);
    set_live(&mut ui, effect(REVERB) + 5, 0.8);
    set_live(&mut ui, effect(REVERB) + 0, 0.75);
    set_live(&mut ui, effect(REVERB) + 1, 0.85);
    set_live(&mut ui, effect(REVERB) + 3, 0.9);
    set_live(&mut ui, effect(DELAY) + POWER, 1.);
    set_live(&mut ui, effect(DELAY) + 5, 0.8);
    set_live(&mut ui, effect(DELAY) + 0, 0.55);
    set_live(&mut ui, effect(DELAY) + 1, 0.8);
    set_live(&mut ui, effect(DELAY) + 2, 0.85);

    let rev_del_idle_dark = render_bytes(&mut gl, &ui, "10_rev_del_idle_dark", false);
    let rev_del_idle_light = render_bytes(&mut gl, &ui, "10_rev_del_idle_light", true);

    let knobs = ui.sound().knobs;
    {
        let mut frame = ui.monitor.frame.write();
        frame.voices = 5;
        frame.note = 67.;
        frame.peak = [0.85, 0.65];
        frame.sources[2] = 0.92;
        frame.lfo = [0.6, -0.4];
        frame.phase = [0.22, 0.61];
        frame.weights = [0.2, 0.5, 0.1, 0.2, 0.];
        frame.orbit_xy = [0.68, 0.38];
        frame.effects.tail = true;
        frame.effects.levels[REVERB] = 0.78;
        frame.effects.levels[DELAY] = 0.92;
        frame.values = knobs;
        frame.values[CUTOFF] = 0.88;
        frame.values[RES] = 0.65;
        frame.values[CUT2] = 0.82;
    }
    let rev_del_loud_dark = render_bytes(&mut gl, &ui, "11_rev_del_loud_dark", false);
    let rev_del_loud_light = render_bytes(&mut gl, &ui, "11_rev_del_loud_light", true);
    assert!(
        region_diff(&rev_del_idle_dark, &rev_del_loud_dark, behind_modules) > 400,
        "Live audio did not visibly pulse Reverb+Delay backdrop behind modules (dark)"
    );
    assert!(
        region_diff(&rev_del_idle_light, &rev_del_loud_light, behind_modules) > 400,
        "Live audio did not visibly pulse Reverb+Delay backdrop behind modules (light)"
    );

    // Stacked + live audio + Phaser + Chorus cross-influence proof
    set_live(&mut ui, effect(PHASER) + POWER, 1.);
    set_live(&mut ui, effect(PHASER) + 5, 0.7);
    set_live(&mut ui, effect(PHASER) + 0, 0.65);
    set_live(&mut ui, effect(PHASER) + 1, 0.8);
    set_live(&mut ui, effect(CHORUS) + POWER, 1.);
    set_live(&mut ui, effect(CHORUS) + 5, 0.7);
    set_live(&mut ui, effect(CHORUS) + 3, 0.85);
    let knobs = ui.sound().knobs;
    {
        let mut frame = ui.monitor.frame.write();
        frame.values = knobs;
        frame.values[CUTOFF] = 0.9;
        frame.values[RES] = 0.7;
        frame.effects.levels[PHASER] = 0.75;
        frame.effects.levels[CHORUS] = 0.72;
        frame.effects.phases[PHASER] = 0.34;
        frame.effects.phases[CHORUS] = 0.18;
    }
    let _ = render_bytes(&mut gl, &ui, "12_stacked_loud_dark", false);
    let _ = render_bytes(&mut gl, &ui, "12_stacked_loud_light", true);
}

#[test]
fn orbit_biosphere_is_local_undoable_and_follows_scene_imports() {
    use crate::{biosphere::Biosphere, program::Program};
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.browser.refresh_in(None);
    ui.open_page(Page::Orbit);
    ui.orbit_slide = None;
    ui.controls.set_solo(Some(1));
    let original = Program::capture(&ui.controls);
    let family = |ui: &Surface| ui.controls.bank.read().slots[1].as_ref().unwrap().biosphere;
    assert_eq!(family(&ui), Some(Biosphere::Lagoon));
    tap(&mut ui, &mut ev, ORBIT_BIOSPHERES);
    tap(&mut ui, &mut ev, biosphere_choice(0));
    assert_eq!(family(&ui), Some(Biosphere::Dune));
    assert_eq!(ui.controls.solo(), Some(1));
    assert_eq!(ui.history.undo.len(), 1);
    let saved = Program::capture(&ui.controls);
    assert_eq!(saved.live, original.live);
    assert_eq!(saved.cue, original.cue);
    assert_eq!(saved.morph, original.morph);
    for i in 0..SLOTS.len() {
        assert_eq!(saved.bank.scene(i), original.bank.scene(i));
        if i != 1 {
            assert!(saved.bank.slots[i] == original.bank.slots[i]);
        }
    }
    tap(&mut ui, &mut ev, UNDO);
    assert_eq!(family(&ui), Some(Biosphere::Lagoon));
    tap(&mut ui, &mut ev, REDO);
    assert_eq!(family(&ui), Some(Biosphere::Dune));
    use crate::Tableau;
    use nih_plug::{
        prelude::{Plugin, PluginState},
        wrapper::state::ParamValue,
    };
    let state = PluginState {
        version: Tableau::VERSION.into(),
        params: [("t47_fade".into(), ParamValue::F32(0.79))].into(),
        fields: ui.controls.serialize_fields(),
    };
    let mut project: PluginState =
        serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    Tableau::filter_state(&mut project);
    let restored = Controls::default();
    project.apply_to(&restored, None);
    assert_eq!(restored.fade.value(), 0.79);
    assert!(*restored.bank.read() == *saved.bank);
    ui.arm_scene(3);
    tap(&mut ui, &mut ev, ORBIT_EXIT_SOLO);
    assert_eq!(ui.controls.solo(), None);
    assert_eq!(ui.armed, Some(3));
    assert!(!ui.orbit_panels.biospheres);
    ui.disarm();
    ui.browser.load_parts = 1;
    ui.load_component(&mut ev, original.clone());
    assert_eq!(family(&ui), Some(Biosphere::Dune));
    ui.browser.load_parts = 1 << 4;
    ui.load_component(&mut ev, original);
    assert_eq!(family(&ui), Some(Biosphere::Lagoon));
}

#[test]
fn orbit_jump_speed_has_independent_undo_and_a_host_parameter() {
    use crate::program::Edit;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let speed = &ui.controls.fade;
    assert_eq!(speed.name(), "Jump Speed");
    assert!(ui
        .controls
        .param_map()
        .iter()
        .any(|(id, p, _)| id == "t47_fade" && *p == speed.as_ptr()));
    let before = speed.unmodulated_normalized_value();
    ui.input(
        &mut ev,
        &WindowEvent::MouseScroll(0., 1.),
        FADE.0 + 15.,
        FADE.1 + 12.,
    );
    assert!(matches!(ui.history.undo.last(), Some(Edit::JumpSpeed(n)) if *n == before));
}

#[test]
fn orbit_record_tilts_camera_top_down_and_stays_after_recording() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.open_page(Page::Orbit);
    ui.orbit_slide = None;
    let initial_pitch = ui.galaxy.borrow().camera.pitch;
    assert!(initial_pitch < paint::galaxy::RECORD_TOP_DOWN_PITCH - 0.1);

    tap(&mut ui, &mut ev, DOCK_REC_BTN);
    assert!(ui.record_path);
    std::thread::sleep(std::time::Duration::from_millis(460));
    assert!(!ui.galaxy.borrow_mut().step_camera_anim());
    assert!(
        (ui.galaxy.borrow().camera.pitch - paint::galaxy::RECORD_TOP_DOWN_PITCH).abs() < 1e-3,
        "Record must tilt camera smoothly to top-down pitch"
    );

    // Cancel/finish recording: camera remains top-down (Option B).
    tap(&mut ui, &mut ev, DOCK_REC_BTN);
    assert!(!ui.record_path);
    assert!(
        (ui.galaxy.borrow().camera.pitch - paint::galaxy::RECORD_TOP_DOWN_PITCH).abs() < 1e-3
    );

    // Manual camera tilt still works normally afterward.
    ui.galaxy.borrow_mut().camera.orbit_by(0., -40.);
    assert!(ui.galaxy.borrow().camera.pitch < paint::galaxy::RECORD_TOP_DOWN_PITCH - 0.05);
}

#[test]
fn orbit_load_parts_popover_voicing_selector_updates_override() {
    use crate::performance::Mode;
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.open_page(Page::Orbit);
    ui.orbit_slide = None;
    ui.orbit_panels.presets = true;
    ui.orbit_panels.load_parts = true;

    for (idx, expected) in [
        (1, Some(Mode::Poly)),
        (2, Some(Mode::Mono)),
        (3, Some(Mode::Legato)),
        (0, None),
    ] {
        let (r, mode) = ORBIT_VOICING[idx];
        assert_eq!(mode, expected);
        assert_eq!(
            ui.hit_at(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5),
            Some(Hit::Voicing(expected))
        );
        tap(&mut ui, &mut ev, r);
        assert_eq!(*ui.controls.mode_override.read(), expected);
    }
}

#[test]
fn filter_menu_descriptions_follow_pointer_and_arrow_keys_without_committing() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Filters;
    let before = ui.sound();
    tap(&mut ui, &mut ev, core_rect(0, 0, 0));
    for (i, name) in crate::studio::CORES.iter().enumerate() {
        let (x, y, w, h) = ui.menu.as_ref().unwrap().item(i);
        let (x, y) = (x + w * 0.5, y + h * 0.5);
        ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
        assert!(ui.tooltip().starts_with(name), "{}", ui.tooltip());
    }
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::ArrowDown, None), 0., 0.);
    assert!(ui.tooltip().starts_with(crate::studio::CORES[1]));
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert!(ui.sound() == before);
}

#[test]
fn filter_bypass_is_independent_of_expansion_and_round_trips() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Filters;
    let before = ui.sound();
    for exp in 0..FILTERS {
        ui.expanded_filter = exp;
        for j in 0..FILTERS {
            let r = filter_power(j, exp);
            tap(&mut ui, &mut ev, r);
            let expected = std::array::from_fn(|i| i == j);
            assert_eq!(ui.controls.design.read().bypass.filters, expected);
            assert_eq!(ui.expanded_filter, exp);
            assert!(ui.sound() == before);
            let saved = Controls::default();
            saved.deserialize_fields(&ui.controls.serialize_fields());
            assert_eq!(saved.design.read().bypass.filters, expected);
            ui.history_step(&mut ev, false);
            assert_eq!(ui.controls.design.read().bypass.filters, [false; FILTERS]);
            ui.history_step(&mut ev, true);
            assert_eq!(ui.controls.design.read().bypass.filters, expected);
            tap(&mut ui, &mut ev, r);
        }
    }
}

#[test]
fn filters_chain_switch_serial_arrows_and_non_overlapping_bounds() {
    let mut ui = view();
    ui.page = Page::Filters;
    ui.controls.set_solo(Some(0));
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let initial = ui.sound();
    assert_eq!(initial.knobs[SERIES], 0.);
    assert_eq!(initial.knobs[PATHS], 0.);

    // No-op click on Parallel when already parallel should not push undo history.
    tap(&mut ui, &mut ev, FILTER_CHAIN_PARALLEL);
    assert!(ui.history.undo.is_empty());

    // Serial sets both links to 100% in one undoable step; Parallel resets both to 0%.
    tap(&mut ui, &mut ev, FILTER_CHAIN_SERIAL);
    assert_eq!(ui.sound().knobs[SERIES], 1.);
    assert_eq!(ui.sound().knobs[PATHS], 1.);
    tap(&mut ui, &mut ev, FILTER_CHAIN_PARALLEL);
    assert_eq!(ui.sound().knobs[SERIES], 0.);
    assert_eq!(ui.sound().knobs[PATHS], 0.);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound().knobs[SERIES], 1.);
    assert_eq!(ui.sound().knobs[PATHS], 1.);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), initial);

    // Between-module serial arrows hit-test SERIES and PATHS across all expanded rows.
    for exp in 0..FILTERS {
        ui.expanded_filter = exp;
        for (link, key) in [(0, SERIES), (1, PATHS)] {
            let r = filter_serial_arrow(link, exp);
            assert_eq!(
                ui.hit_at(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5),
                Some(Hit::Value(Value::Knob(key))),
                "exp={exp} link={link}"
            );
        }
    }

    // Verify bounds and zero collisions across Filters (all expanded rows) and Flow (all BodyPlace).
    let inside = |outer: Rect, inner: Rect| {
        inner.0 >= outer.0 - 0.1
            && inner.1 >= outer.1 - 0.1
            && inner.0 + inner.2 <= outer.0 + outer.2 + 0.1
            && inner.1 + inner.3 <= outer.1 + outer.3 + 0.1
    };
    let overlaps = |a: Rect, b: Rect| {
        a.0 < b.0 + b.2 - 0.5
            && a.0 + a.2 > b.0 + 0.5
            && a.1 < b.1 + b.3 - 0.5
            && a.1 + a.3 > b.1 + 0.5
    };
    let canvas: Rect = (16., 64., 858., 588.);
    for exp in 0..FILTERS {
        let mut rects: Vec<(&str, Rect)> = vec![
            ("FILTER_CHAIN_PARALLEL", FILTER_CHAIN_PARALLEL),
            ("FILTER_CHAIN_SERIAL", FILTER_CHAIN_SERIAL),
            ("FILTER_BLEND", FILTER_BLEND),
            ("FILTER_LOOP_TOGGLE", FILTER_LOOP_TOGGLE),
            ("filter_plot", filter_plot(exp, exp)),
            ("filter_response_pad", filter_response_pad(exp)),
            ("filter_spread_grid", filter_spread_grid(exp)),
            ("filter_drive_place", filter_drive_place(exp)),
            ("core_pad", core_pad(exp, exp)),
            ("serial_arrow_0", filter_serial_arrow(0, exp)),
            ("serial_arrow_1", filter_serial_arrow(1, exp)),
        ];
        for n in 0..4 {
            rects.push(("core_rect", core_rect(exp, n, exp)));
        }
        filter_bars_view(exp, |_, r, lbl| rects.push((lbl, r)));
        knobs_for_view(
            Page::Filters,
            [Kind::Table; 3],
            ViewState {
                expanded_filter: exp,
                loop_open: true,
                ..ViewState::default()
            },
            |_, r, lbl| rects.push((lbl, r)),
        );
        for (name, r) in &rects {
            assert!(inside(canvas, *r), "Filters exp={exp} {name} out of bounds: {r:?}");
        }
        for i in 0..rects.len() {
            for j in (i + 1)..rects.len() {
                assert!(
                    !overlaps(rects[i].1, rects[j].1),
                    "Filters exp={exp} overlap: {} {:?} vs {} {:?}",
                    rects[i].0,
                    rects[i].1,
                    rects[j].0,
                    rects[j].1
                );
            }
        }
    }

    for place in crate::studio::BodyPlace::ALL {
        let mut rects: Vec<(&str, Rect)> = vec![
            ("PATH_AUX", PATH_AUX),
            ("PATH_MAIN", PATH_MAIN),
            ("PATH_DIRECT", PATH_DIRECT),
            ("DRIVE_PANEL", DRIVE_PANEL),
            ("PATH_MIX_NODE", PATH_MIX_NODE),
            ("path_body", path_body(place)),
            ("PATH_PRE_EQ", PATH_PRE_EQ),
            ("PATH_FX", PATH_FX),
            ("PATH_POST_EQ", PATH_POST_EQ),
            ("PATH_OUT", PATH_OUT),
            ("FLOW_EQ_CARD_0", FLOW_EQ_CARD[0]),
            ("FLOW_EQ_CARD_1", FLOW_EQ_CARD[1]),
        ];
        for i in 0..4 {
            rects.push(("path_preview", path_preview(i)));
        }
        for j in 0..FILTERS {
            rects.push(("path_filter", path_filter(j)));
        }
        for (name, r) in &rects {
            assert!(inside(canvas, *r), "Flow {place:?} {name} out of bounds: {r:?}");
        }
        for i in 0..rects.len() {
            for j in (i + 1)..rects.len() {
                assert!(
                    !overlaps(rects[i].1, rects[j].1),
                    "Flow {place:?} overlap: {} {:?} vs {} {:?}",
                    rects[i].0,
                    rects[i].1,
                    rects[j].0,
                    rects[j].1
                );
            }
        }
    }
}

#[test]
fn filter_global_loop_collapses_when_returns_are_zero_and_toggles_cleanly() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Filters;
    for j in 0..FILTERS {
        set_live(&mut ui, FILTER_TONES[j] + 4, 0.);
    }
    assert!(!ui.view_state().loop_open);
    tap(&mut ui, &mut ev, FILTER_LOOP_TOGGLE);
    assert!(ui.view_state().loop_open);
    tap(&mut ui, &mut ev, FILTER_LOOP_TOGGLE);
    assert!(!ui.view_state().loop_open);

    // Raising any filter Return automatically opens Global Loop controls.
    set_live(&mut ui, FILTER_TONES[0] + 4, 0.4);
    assert!(ui.view_state().loop_open);
    tap(&mut ui, &mut ev, FILTER_LOOP_TOGGLE);
    assert!(!ui.view_state().loop_open);
    for (j, &tone) in FILTER_TONES.iter().enumerate() {
        tap(&mut ui, &mut ev, filter_return_link(j));
        assert_eq!(ui.expanded_filter, j);
        assert_eq!(ui.inspector.target, Value::Knob(tone + 4));
    }
    assert_eq!(ui.sound().knobs[FILTER_TONES[0] + 4], 0.4);
}

#[test]
fn flow_bus_eq_nodes_and_interactive_handles_edit_pre_and_post_fx_eq() {
    let mut ui = view();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    ui.page = Page::Paths;

    for (slot, bus, node_rect) in [
        (0, EqBus::PreFx, PATH_PRE_EQ),
        (1, EqBus::PostFx, PATH_POST_EQ),
    ] {
        assert_eq!(
            ui.hit_at(
                node_rect.0 + node_rect.2 * 0.5,
                node_rect.1 + node_rect.3 * 0.5
            ),
            Some(Hit::FlowEqFocus(bus))
        );
        tap(&mut ui, &mut ev, node_rect);
        assert_eq!(ui.highlight.unwrap().0, FLOW_EQ_CARD[slot]);

        let bell = eq::bell(bus);
        let graph = flow_eq_graph(slot);
        let (x, y) = eq::point(bus, bell, &ui.sound().knobs, graph);
        assert_eq!(ui.hit_at(x, y), Some(Hit::EqPoint(bus, bell)));
    }
}

#[test]
fn unified_chorus_switches_mode_aware_labels_and_readouts() {
    use crate::effects::{unit_label, ChorusMode, CHORUS};
    let ui = view();
    let base = effect(CHORUS);
    assert_eq!(unit_label(CHORUS, 2, ChorusMode::Modern), "Tap delay");
    assert_eq!(unit_label(CHORUS, 2, ChorusMode::AnalogI), "Color");
    assert_eq!(unit_label(CHORUS, 4, ChorusMode::Modern), "Feedback");
    assert_eq!(unit_label(CHORUS, 4, ChorusMode::AnalogDual), "Noise");
    *ui.controls.edit_chorus_mode() = ChorusMode::AnalogII;
    assert_eq!(ui.destination_name(base + 2), "Chorus color");
    assert_eq!(ui.destination_name(base + 4), "Chorus noise");
    assert!(ui.display_value(base + 2, 0.5).ends_with(" k"));
    *ui.controls.edit_chorus_mode() = ChorusMode::Modern;
    assert_eq!(ui.destination_name(base + 2), "Chorus delay");
    assert!(ui.display_value(base + 2, 0.5).contains("ms"));
}
