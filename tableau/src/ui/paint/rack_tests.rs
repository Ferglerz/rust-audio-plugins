use super::*;
use crate::input::{InputDesign, VocoderRouting};
use nih_plug_vizia::{vizia::backend::BackendContext, widgets::RawParamEvent};
use std::{cell::RefCell, sync::atomic::Ordering};

fn rack() -> Surface {
    let monitor = Arc::<Monitor>::default();
    let keyboard = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), || {}));
    let mut ui = Surface::new(Arc::default(), monitor, keyboard);
    ui.page = Page::Effects;
    ui
}

fn center((x, y, w, h): Rect) -> (f32, f32) {
    (x + w * 0.5, y + h * 0.5)
}

fn tap(ui: &mut Surface, ev: &mut EventContext, r: Rect) {
    let (x, y) = center(r);
    ui.input(ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    ui.input(ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
}

#[test]
fn unified_chorus_mode_is_editable_per_scene_after_reordering() {
    let mut ui = rack();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let before = ui.sound();
    let slot = ui.controls.view_design().order.slot(CHORUS);
    ui.controls.edit_order().move_to(slot, UNITS - 1);
    ui.focus_rack_slot(UNITS - 1);
    ui.controls.set_solo(Some(0));
    let layout = ui.rack_layout();
    let scroll = layout.clamp_scroll(ui.rack_scroll);
    let top = layout.row_rect(UNITS - 1, scroll).1;
    let open = layout.entries[UNITS - 1].open;
    tap(&mut ui, &mut ev, insert_control_in(top, open, POWER));
    let layout = ui.rack_layout();
    let scroll = layout.ensure_visible(ui.rack_scroll, UNITS - 1);
    ui.rack_scroll = scroll;
    let top = layout.row_rect(UNITS - 1, scroll).1;
    for (idx, expected) in [
        (1, ChorusMode::AnalogI),
        (2, ChorusMode::AnalogII),
        (3, ChorusMode::AnalogDual),
        (0, ChorusMode::Modern),
    ] {
        tap(&mut ui, &mut ev, rack_chorus_chip_in(top));
        let item = ui.menu.as_ref().expect("Chorus mode selector").item(idx);
        tap(&mut ui, &mut ev, item);
        assert_eq!(ui.controls.view_design().chorus_mode, expected);
    }
    ui.history_step(&mut ev, false);
    assert_eq!(ui.controls.view_design().chorus_mode, ChorusMode::AnalogDual);
    ui.controls.set_solo(None);
    assert_eq!(ui.sound(), before);
}

#[test]
fn scrolled_cards_hit_and_toggle_the_painted_insert() {
    let mut ui = rack();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let received = changes.clone();
    cx.add_global_listener(move |_, event| {
        event.map(|e: &RawParamEvent, _| {
            if let RawParamEvent::SetParameterNormalized(ptr, value) = e {
                received.borrow_mut().push((*ptr, *value));
            }
        });
    });
    let mut expected = Vec::new();
    {
        let mut ev = EventContext::new_with_current(&mut cx, target);
        for rotation in [0, RACK_VISIBLE] {
            let mut ids = Order::default().ids();
            ids.rotate_left(rotation);
            let order = Order::from(ids);
            ui.controls.design.write().order = order;
            let open = [true; UNITS];
            ui.rack_open = open;
            for (slot, &unit) in ids.iter().enumerate() {
                let key = effect(unit) + POWER;
                Arc::get_mut(&mut ui.controls).unwrap().live[CHANNEL[key]].knob =
                    nih_plug::prelude::FloatParam::new("Power", 1., nih_plug::prelude::FloatRange::Linear { min: 0., max: 1. });
                let layout = ui.rack_layout();
                let motion = RackMotion::new(&layout, std::time::Instant::now());
                let scroll = layout.ensure_visible(ui.rack_scroll, slot);
                ui.rack_scroll = scroll;
                let top = layout.row_rect(slot, scroll).1;
                assert_eq!(motion.offset(unit, layout.entries[slot].y), 0.);
                for col in 0..STRIDE {
                    let key = effect(unit) + col;
                    assert_eq!(parameter(key), Some((unit, col)));
                    let (x, y) = center(insert_control_in(top, true, col));
                    assert_eq!(ui.hit_at(x, y), Some(Hit::Value(Value::Knob(key))));
                }
                expected.push((ui.controls.live[CHANNEL[key]].knob.as_ptr(), 0.));
                tap(&mut ui, &mut ev, insert_control_in(top, true, POWER));
                assert!(ui.drag.is_none());
            }
        }
        for unit in [VOCODER, SHAPER] {
            ui.set_rack_view(Some(unit));
            let key = effect(unit) + POWER;
            expected.push((ui.controls.live[CHANNEL[key]].knob.as_ptr(), 1.));
            tap(&mut ui, &mut ev, insert_control(EQ_ROW, POWER));
        }
        for (detail, bus) in [
            (RackDetail::DelayPreEq, EqBus::DelayPre),
            (RackDetail::ReverbPreEq, EqBus::ReverbPre),
        ] {
            ui.set_rack_detail(Some(detail));
            let key = eq_base(bus) + POWER;
            expected.push((ui.controls.live[CHANNEL[key]].knob.as_ptr(), 1.));
            tap(&mut ui, &mut ev, insert_control(EQ_ROW, POWER));
        }
    }
    BackendContext::new_with_event_manager(&mut cx).process_events();
    let received = changes.borrow();
    assert_eq!(received.len(), expected.len());
    assert!(received.iter().eq(&expected));
    assert_eq!(parameter(GLIDE), None);
    assert_eq!(parameter(IN_MAIN_GAIN), None);
    assert_eq!(parameter(FX_END), None);
}

#[test]
fn scroll_drag_and_drop_keep_the_original_grab_point_and_absolute_slots() {
    let mut ui = rack();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let mut expected = Order::default();
    let layout = ui.rack_layout();
    let from = layout.row_rect(0, 0.).1 + 10.;
    let to = layout.row_rect(4, 0.).1 + 10.;
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), 26., from);
    assert!(matches!(
        ui.drag,
        Some(Drag::Insert { slot: 0, grab, moved: false, .. }) if (grab - 10.).abs() < 1e-3
    ));
    ui.input(&mut ev, &WindowEvent::MouseMove(26., to), 26., to);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), 26., to);
    expected.move_to(0, 4);
    assert_eq!(ui.controls.view_design().order, expected);
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), 26., to);
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 26., from);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), 26., from);
    assert_eq!(ui.controls.view_design().order, expected);
}

#[test]
fn vocoder_navigation_and_escape_preserve_scroll_and_order() {
    let mut ui = rack();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let slot = ui.controls.view_design().order.slot(VOCODER);
    ui.controls.edit_order().move_to(slot, UNITS - 2);
    let order = ui.controls.view_design().order;
    let layout = ui.rack_layout();
    let top = layout.row_rect(UNITS - 2, 0.).1;
    tap(&mut ui, &mut ev, rack_thin_graph_btn(top));
    assert_eq!(ui.rack_detail, Some(RackDetail::Vocoder));
    for col in 0..STRIDE {
        let (x, y) = center(insert_control(EQ_ROW, col));
        assert_eq!(
            ui.hit_at(x, y),
            Some(Hit::Value(Value::Knob(effect(VOCODER) + col)))
        );
    }
    ui.input(&mut ev, &WindowEvent::KeyDown(Code::Escape, None), 0., 0.);
    assert_eq!(ui.rack_detail, None);
    ui.set_rack_detail(Some(RackDetail::DelayPreEq));
    tap(&mut ui, &mut ev, VOC_TOGGLE);
    assert_eq!(ui.rack_detail, Some(RackDetail::Vocoder));
    ui.reveal(Value::Knob(DELAY_PRE_EQ));
    assert_eq!(ui.rack_detail, Some(RackDetail::DelayPreEq));
    ui.reveal(Value::Depth(1, effect(VOCODER) + 3));
    assert_eq!(ui.rack_detail, Some(RackDetail::Vocoder));
    assert_eq!(ui.highlight.unwrap().0, insert_control(EQ_ROW, 3));
    ui.focus_rack_slot(0);
    assert_eq!(ui.rack_detail, None);
    assert_eq!(ui.rack_scroll, 0.);
    assert_eq!(ui.controls.view_design().order, order);
    assert!(ui.history.undo.is_empty());
}

#[test]
fn audio_selectors_open_their_own_menus_after_scrolling() {
    use crate::input::{ScSource, SpectralMode};
    let mut ui = rack();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    for unit in [SC_COMP, SPECTRAL] {
        let key = effect(unit) + POWER;
        Arc::get_mut(&mut ui.controls).unwrap().live[CHANNEL[key]].knob =
            nih_plug::prelude::FloatParam::new("Power", 1., nih_plug::prelude::FloatRange::Linear { min: 0., max: 1. });
        ui.rack_open[unit] = true;
    }
    let order = ui.controls.view_design().order;
    let mut select = |ui: &mut Surface, unit, make_rect: fn(f32) -> Rect, index| {
        let slot = order.slot(unit);
        let layout = ui.rack_layout();
        ui.rack_scroll = layout.ensure_visible(ui.rack_scroll, slot);
        let top = layout.row_rect(slot, ui.rack_scroll).1;
        let before = ui.controls.view_design().input;
        tap(ui, &mut ev, make_rect(top));
        assert_eq!(ui.controls.view_design().input, before);
        let item = ui.menu.as_ref().expect("open selector").item(index);
        tap(ui, &mut ev, item);
        assert!(ui.menu.is_none());
    };
    select(&mut ui, SC_COMP, rack_mode_chip_in, 2);
    select(&mut ui, SPECTRAL, rack_mode_chip_in, 1);
    select(&mut ui, SPECTRAL, rack_source_in, 1);
    ui.focus_rack_slot(order.slot(VOCODER));
    tap(&mut ui, &mut ev, VOC_ROUTING_BTN);
    let item = ui.menu.as_ref().expect("open selector").item(2);
    tap(&mut ui, &mut ev, item);
    let input = ui.controls.view_design().input;
    assert_eq!(input.sc_source, ScSource::SelfBus);
    assert_eq!(input.spectral_mode, SpectralMode::Imprint);
    assert_eq!(input.spectral_source, 1);
    assert_eq!(input.vocoder_routing, VocoderRouting::MainBySynth);
}

#[test]
fn detector_listen_is_momentary_and_never_edits_the_patch() {
    let mut ui = rack();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let key = effect(SC_COMP) + POWER;
    Arc::get_mut(&mut ui.controls).unwrap().live[CHANNEL[key]].knob =
        nih_plug::prelude::FloatParam::new("Power", 1., nih_plug::prelude::FloatRange::Linear { min: 0., max: 1. });
    ui.rack_open[SC_COMP] = true;
    let slot = ui.controls.view_design().order.slot(SC_COMP);
    let layout = ui.rack_layout();
    ui.rack_scroll = layout.ensure_visible(0., slot);
    let top = layout.row_rect(slot, ui.rack_scroll).1;
    let monitor = ui.monitor.clone();
    let before = ui.controls.view_design().input;
    let (x, y) = center(rack_listen_in(top));
    for end in [
        WindowEvent::MouseUp(MouseButton::Left),
        WindowEvent::FocusOut,
        WindowEvent::KeyDown(Code::Escape, None),
    ] {
        ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
        assert!(monitor.sc_listen.load(Ordering::Relaxed));
        ui.input(&mut ev, &end, 0., 0.);
        assert!(!monitor.sc_listen.load(Ordering::Relaxed));
        assert_eq!(ui.controls.view_design().input, before);
        assert!(ui.history.undo.is_empty());
    }
    ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
    drop(ui);
    assert!(!monitor.sc_listen.load(Ordering::Relaxed));
}

#[test]
fn detector_audition_is_filtered_and_independent_of_insert_power() {
    let mut dsp = Rack::new(48000.);
    let input = InputDesign::default();
    let knobs = Patch::default().knobs;
    let dry = [0.12; 2];
    let sample = |dsp: &mut Rack, n: usize| {
        if n % 8 == 0 {
            dsp.prepare(&knobs, Order::default(), &input, ChorusMode::Modern, false);
        }
        dsp.tick(dry, [0.; 2], [if n % 2 == 0 { 0.6 } else { -0.6 }, 0.])
    };
    pleasant_test::assert_no_allocations_or_frees(|| {
        assert_eq!(sample(&mut dsp, 0), dry);
        dsp.set_sc_listen(true);
        for n in 0..512 {
            let out = sample(&mut dsp, n);
            if n > 256 {
                assert!(out[0].abs() > 0.3);
                assert!(out[1].abs() < 1e-6);
            }
        }
        assert!(dsp.display().sc_key > 0.3);
        for _ in 0..4800 {
            dsp.tick(dry, [0.; 2], [0.6; 2]);
        }
        assert!(dsp.tick(dry, [0.; 2], [0.6; 2])[0].abs() < 0.001);
        dsp.set_sc_listen(false);
        for n in 0..512 {
            sample(&mut dsp, n);
        }
        assert_eq!(sample(&mut dsp, 0), dry);
    });
}

#[test]
fn audition_never_sends_the_key_into_the_next_delay() {
    let mut dsp = Rack::new(48000.);
    let input = InputDesign {
        sc_listen: true, // A stale field in a legacy patch cannot latch listen.
        ..InputDesign::default()
    };
    let mut order = Order::default();
    order.move_to(order.slot(SC_COMP), order.slot(DELAY));
    let mut knobs = Patch::default().knobs;
    for unit in [SC_COMP, DELAY] {
        knobs[effect(unit) + POWER] = 1.;
        knobs[effect(unit) + 5] = 1.;
    }
    knobs[effect(DELAY)] = 0.; // 480 samples
    dsp.prepare(&knobs, order, &input, ChorusMode::Modern, false);
    let mut heard = 0f32;
    for n in 0..1500 {
        dsp.set_sc_listen(n < 256);
        let key = if n < 256 && n % 2 == 0 { 0.7 } else { 0. };
        let [out, _] = dsp.tick([0.; 2], [0.; 2], [key; 2]);
        if n < 256 {
            heard = heard.max(out.abs());
        } else if n >= 480 {
            assert_eq!(out, 0.);
        }
    }
    assert!(heard > 0.1);
}

#[test]
fn vocoder_meter_uses_the_rack_input_and_roles_match_each_route() {
    use VocoderRouting::*;
    let frame = Frame {
        has_main_input: true,
        ..Default::default()
    };
    let mut input = InputDesign::default();
    for unit in [SC_COMP, VOCODER, SPECTRAL] {
        assert_eq!(missing_bus(unit, &frame, &input), Some("No Aux In"));
    }
    input.vocoder_routing = MainBySynth;
    input.sc_source = crate::input::ScSource::SelfBus;
    input.spectral_source = 1;
    for unit in [SC_COMP, VOCODER, SPECTRAL] {
        assert_eq!(missing_bus(unit, &frame, &input), None);
    }
    for (routing, roles) in [
        (SynthByAux, [0, 2]),
        (SynthByMain, [0, 1]),
        (MainBySynth, [1, 0]),
        (MainByAux, [1, 2]),
    ] {
        assert_eq!(routing.sources(0, 1, 2), roles);
    }
    let mut dsp = Rack::new(48000.);
    let mut knobs = Patch::default().knobs;
    knobs[effect(VOCODER) + POWER] = 1.;
    knobs[effect(VOCODER) + 5] = 1.;
    dsp.prepare(
        &knobs,
        Order::default(),
        &InputDesign::default(),
        ChorusMode::Modern,
        false,
    );
    dsp.tick([0.1, -0.57], [0.3; 2], [0.2; 2]);
    assert_eq!(dsp.display().vocoder_input, 0.57);
    assert_eq!(crate::effects::readout(effect(VOCODER) + 3, 0.5), "50%");
}

#[test]
fn effects_node_opens_rack_and_navigation_follows_the_reordered_waveshaper() {
    let mut ui = rack();
    let mut cx = Context::default();
    let target = Element::new(&mut cx).entity();
    let mut ev = EventContext::new_with_current(&mut cx, target);
    let slot = ui.controls.view_design().order.slot(SHAPER);
    ui.controls.edit_order().move_to(slot, 1);
    let order = ui.controls.view_design().order;
    let before = ui.sound();
    ui.open_page(Page::Paths);
    tap(&mut ui, &mut ev, PATH_FX);
    assert_eq!(ui.page, Page::Effects);
    assert!(!ui.rack_expanded());
    for (slot, unit) in order.ids().into_iter().enumerate() {
        ui.focus_rack_slot(slot);
        assert_eq!(ui.page, Page::Effects);
        assert_eq!(
            ui.rack_detail == Some(RackDetail::Shaper),
            unit == SHAPER
        );
        assert_eq!(
            ui.rack_detail == Some(RackDetail::Vocoder),
            unit == VOCODER
        );
        if !ui.rack_expanded() {
            let layout = ui.rack_layout();
            let scroll = layout.clamp_scroll(ui.rack_scroll);
            let top = layout.row_rect(slot, scroll).1;
            let open = layout.entries[slot].open;
            let (x, y) = center(insert_control_in(top, open, POWER));
            assert_eq!(
                ui.hit_at(x, y),
                Some(Hit::Value(Value::Knob(effect(unit) + POWER)))
            );
        }
    }
    assert_eq!(ui.sound(), before);
    assert_eq!(ui.controls.view_design().order, order);
    assert!(ui.history.undo.is_empty());
    ui.reveal(Value::Depth(0, SHAPE + 2));
    assert_eq!(ui.rack_detail, Some(RackDetail::Shaper));
    ui.controls.set_solo(Some(0));
    let original = ui.sound();
    tap(&mut ui, &mut ev, shape_preset(3));
    assert_eq!(ui.sound().knobs[SHAPE..SHAPE + 9], shape_points(3));
    assert_eq!(ui.history.undo.len(), 1);
    ui.history_step(&mut ev, false);
    assert_eq!(ui.sound(), original);
    let (sx, sy, ..) = source(5);
    let (x, y) = center(TRANSFER);
    ui.input(
        &mut ev,
        &WindowEvent::MouseDown(MouseButton::Left),
        sx + 8.,
        sy + 8.,
    );
    ui.input(&mut ev, &WindowEvent::MouseMove(x, y), x, y);
    ui.input(&mut ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
    assert_ne!(ui.sound().depth[5][SHAPE + 4], 0.);
    assert_eq!(ui.rack_detail, Some(RackDetail::Shaper));
}
