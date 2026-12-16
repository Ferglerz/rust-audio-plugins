use super::*;

impl FlatteryView {
    pub(super) fn handle_event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window_event, meta| {
            if matches!(
                window_event,
                WindowEvent::MouseUp(MouseButton::Left)
                    | WindowEvent::FocusOut
                    | WindowEvent::MouseDoubleClick(MouseButton::Left)
                    | WindowEvent::KeyDown(Code::Escape, _)
                    | WindowEvent::MouseDown(MouseButton::Left)
            ) {
                if let Some(ptr) = self.drag_param() {
                    pleasant_ui::param::end(cx, ptr);
                    self.drag = None;
                    cx.release();
                }
            }
            if matches!(
                window_event,
                WindowEvent::FocusOut | WindowEvent::MouseLeave
            ) {
                self.hover = None;
                cx.needs_redraw();
            }
            let bounds = cx.bounds();
            let Some(viewport) = pleasant_ui::draw::EditorViewport::fit(
                (bounds.x, bounds.y, bounds.w, bounds.h),
                (WINDOW_W, WINDOW_H),
            ) else {
                return;
            };
            let (mouse_x, mouse_y) = viewport.to_local(cx.mouse().cursorx, cx.mouse().cursory);

            if let WindowEvent::MouseScroll(_, dy) = window_event {
                if *dy != 0.0 {
                    if Self::inside(mouse_x, mouse_y, Self::radius_button_rect()) {
                        let p = &self.params.neighbor_radius;
                        let value = (p.value() + dy.signum() as i32).clamp(1, 12);
                        self.emit_param_norm(cx, p.as_ptr(), p.preview_normalized(value));
                        nih_plug_vizia::consume_window_event(cx, window_event, meta);
                        cx.needs_redraw();
                        return;
                    }
                    if let Some(id) = self.readout_at(mouse_x, mouse_y) {
                        if self.edit.is_some() {
                            self.commit_edit(cx);
                        }
                        let step = if id == SliderId::NodeRadius {
                            dy.signum() / 11.0
                        } else {
                            *dy * if cx.modifiers().shift() { 0.001 } else { 0.01 }
                        };
                        self.set_slider_norm(
                            cx,
                            id,
                            (self.get_slider_norm(id) + step).clamp(0.0, 1.0),
                        );
                        nih_plug_vizia::consume_window_event(cx, window_event, meta);
                        cx.needs_redraw();
                        return;
                    }
                }
            }

            use pleasant_ui::readout::{self, EditAction, PressAction};
            match readout::handle_press(&mut self.value_press, window_event, (mouse_x, mouse_y)) {
                PressAction::Inactive => {}
                PressAction::Blocked => return,
                PressAction::BeginDrag(press) => {
                    self.drag = Some(DragState::Value {
                        id: press.target,
                        start_x: press.origin.0,
                        start_y: press.origin.1,
                        start_norm: self.get_slider_norm(press.target),
                    });
                    if let Some(ptr) = self.drag_param() {
                        pleasant_ui::param::begin(cx, ptr);
                    }
                }
                PressAction::BeginEdit(press) => {
                    cx.release();
                    let (_, value, _) = self.slider_info(press.target);
                    self.start_edit(cx, press.target, press.rect, value);
                    nih_plug_vizia::consume_window_event(cx, window_event, meta);
                    cx.needs_redraw();
                    return;
                }
                PressAction::Released => {
                    cx.release();
                    nih_plug_vizia::consume_window_event(cx, window_event, meta);
                    cx.needs_redraw();
                    return;
                }
                PressAction::Cancelled => {
                    cx.release();
                    cx.needs_redraw();
                    return;
                }
            }
            if let Some(edit) = self.edit.as_mut() {
                let action = readout::handle_edit(edit, cx, window_event, (mouse_x, mouse_y));
                match action {
                    EditAction::Blocked => return,
                    EditAction::Handled => {}
                    EditAction::Commit | EditAction::CommitAndContinue => self.commit_edit(cx),
                    EditAction::Cancel => self.edit = None,
                }
                if action != EditAction::CommitAndContinue {
                    nih_plug_vizia::consume_window_event(cx, window_event, meta);
                    cx.needs_redraw();
                    return;
                }
            }

            match window_event {
                WindowEvent::KeyDown(Code::Delete | Code::Backspace, _) => {
                    if self.selected.is_some() {
                        self.delete_selected();
                        nih_plug_vizia::consume_window_event(cx, window_event, meta);
                        cx.needs_redraw();
                    }
                }

                WindowEvent::MouseDown(MouseButton::Right) => {
                    let hit = self.hit_node(mouse_x, mouse_y);
                    if let Some(id) = hit {
                        self.selected = Some(id);
                        self.delete_selected();
                        nih_plug_vizia::consume_window_event(cx, window_event, meta);
                    }
                }
                WindowEvent::MouseDown(MouseButton::Left) => {
                    cx.focus();
                    if Self::inside(mouse_x, mouse_y, THEME_BUTTON) {
                        prefs().toggle();
                    } else if Self::inside(mouse_x, mouse_y, BYPASS_BUTTON) {
                        let p = &self.params.bypass;
                        self.emit_param_norm(cx, p.as_ptr(), f32::from(!p.value()));
                    } else if Self::inside(mouse_x, mouse_y, Self::fft_button_rect()) {
                        let next = (self.params.fft_size.value().size().ilog2() - 7 + 1) % 7;
                        self.emit_param_norm(cx, self.params.fft_size.as_ptr(), next as f32 / 6.0);
                    } else if Self::inside(mouse_x, mouse_y, Self::radius_button_rect()) {
                        let p = &self.params.neighbor_radius;
                        self.emit_param_norm(
                            cx,
                            p.as_ptr(),
                            p.preview_normalized(1 + p.value() % 12),
                        );
                    } else if Self::inside(mouse_x, mouse_y, Self::domain_button_rect()) {
                        let norm = if self.params.ms_mode.value() == ProcessDomain::LR {
                            1.0
                        } else {
                            0.0
                        };
                        self.emit_param_norm(cx, self.params.ms_mode.as_ptr(), norm);
                    } else if self.selected.is_some()
                        && Self::inside(mouse_x, mouse_y, Self::shape_rect())
                    {
                        self.change_selected(|n| n.shape = n.shape.next());
                    } else if let Some(id) = self.readout_at(mouse_x, mouse_y) {
                        let rect = if self.knob_param(id).is_some() {
                            Self::knob_value_rect(id)
                        } else {
                            slider_value_rect(Self::slider_rect(id))
                        };
                        self.press_value(cx, id, rect, (mouse_x, mouse_y));
                    } else if let Some(&id) = KNOBS
                        .iter()
                        .find(|&&id| Self::inside(mouse_x, mouse_y, Self::slider_rect(id)))
                    {
                        self.drag = Some(DragState::Knob {
                            id,
                            start_y: mouse_y,
                            start_norm: self.get_slider_norm(id),
                        });
                        cx.capture();
                    } else if let Some(&id) = NODE_SLIDERS
                        .iter()
                        .filter(|_| self.selected.is_some())
                        .find(|&&id| Self::inside(mouse_x, mouse_y, Self::slider_rect(id)))
                    {
                        self.drag = Some(DragState::Slider { id });
                        self.set_slider_from_x(cx, id, mouse_x);
                        cx.capture();
                    } else if self.layout.hit_op_min(
                        mouse_x,
                        mouse_y,
                        self.params.min_operate_db.value(),
                    ) {
                        self.drag = Some(DragState::OpMin {
                            start_y: mouse_y,
                            start_val: self.params.min_operate_db.value(),
                        });
                        cx.capture();
                    } else if self.layout.hit_op_max(
                        mouse_x,
                        mouse_y,
                        self.params.max_operate_db.value(),
                    ) {
                        self.drag = Some(DragState::OpMax {
                            start_y: mouse_y,
                            start_val: self.params.max_operate_db.value(),
                        });
                        cx.capture();
                    } else if self.layout.in_graph(mouse_x, mouse_y) {
                        let hit = self.hit_node(mouse_x, mouse_y);
                        self.last_graph_press = hit;
                        if let Some(id) = hit {
                            self.selected = Some(id);
                            self.drag = Some(DragState::StrengthNode {
                                id,
                                last_y: mouse_y,
                            });
                        } else if self.selected.is_none() {
                            self.create_node(mouse_x, mouse_y);
                        } else {
                            self.drag = Some(DragState::Create {
                                x: mouse_x,
                                y: mouse_y,
                            });
                        }
                        cx.capture();
                    }
                    if let Some(ptr) = self.drag_param() {
                        pleasant_ui::param::begin(cx, ptr);
                    }
                }
                WindowEvent::MouseDoubleClick(MouseButton::Left) => {
                    if self.layout.in_graph(mouse_x, mouse_y) {
                        let hit = self.hit_node(mouse_x, mouse_y);
                        if let Some(id) = hit {
                            self.selected = Some(id);
                            if self.last_graph_press == Some(id) {
                                self.change_selected(|n| n.enabled = !n.enabled);
                            }
                            self.drag = None;
                        } else {
                            self.create_node(mouse_x, mouse_y);
                            cx.capture();
                        }
                    } else if self.readout_at(mouse_x, mouse_y).is_none() {
                        if let Some(&id) = KNOBS
                            .iter()
                            .find(|&&id| Self::inside(mouse_x, mouse_y, Self::slider_rect(id)))
                        {
                            let p = self.knob_param(id).unwrap();
                            self.emit_param_norm(cx, p.as_ptr(), p.default_normalized_value());
                        } else if let Some(&id) = NODE_SLIDERS
                            .iter()
                            .filter(|_| self.selected.is_some())
                            .find(|&&id| Self::inside(mouse_x, mouse_y, Self::slider_rect(id)))
                        {
                            self.change_selected(|n| match id {
                                SliderId::NodeFreq => n.freq = 1000.0,
                                SliderId::NodeGain => n.gain_db = 0.0,
                                SliderId::NodeQ => n.q = DEFAULT_NODE_Q,
                                SliderId::NodeRadius => {
                                    n.radius = self.params.neighbor_radius.value() as usize
                                }
                                _ => unreachable!(),
                            });
                        }
                        self.drag = None;
                    }
                }
                WindowEvent::MouseUp(MouseButton::Left) | WindowEvent::FocusOut => {
                    if matches!(self.drag, Some(DragState::Create { .. })) {
                        self.selected = None;
                    }
                    self.drag = None;
                    cx.release();
                }
                WindowEvent::MouseScroll(_, dy)
                    if *dy != 0.0 && self.layout.in_graph(mouse_x, mouse_y) =>
                {
                    let hit = self.hit_node(mouse_x, mouse_y);
                    if let Some(id) = self.selected.or(hit) {
                        self.selected = Some(id);
                        self.change_selected(|n| {
                            if cx.modifiers().alt() {
                                n.radius =
                                    (n.radius as i32 + dy.signum() as i32).clamp(1, 12) as usize;
                            } else {
                                n.q *= 1.0 + f64::from(*dy) * 0.08;
                            }
                        });
                    } else if cx.modifiers().alt() {
                        let p = &self.params.neighbor_radius;
                        self.emit_param_norm(
                            cx,
                            p.as_ptr(),
                            p.preview_normalized((p.value() + dy.signum() as i32).clamp(1, 12)),
                        );
                    } else {
                        return;
                    }
                    nih_plug_vizia::consume_window_event(cx, window_event, meta);
                }
                WindowEvent::MouseMove(_, _) => {
                    self.hover = Some((mouse_x, mouse_y));
                    if let Some(DragState::Create { x, y }) = self.drag {
                        if (x - mouse_x).hypot(y - mouse_y) >= 4.0 {
                            self.create_node(x, y);
                        }
                    }
                    match self.drag {
                        Some(DragState::StrengthNode { id, last_y }) => {
                            let freq = self.layout.x_to_freq(mouse_x);
                            let gain_delta =
                                self.layout.y_to_db(mouse_y) - self.layout.y_to_db(last_y);
                            self.change_selected(|n| {
                                if cx.modifiers().shift() {
                                    n.q *= 1.0 + f64::from(mouse_y - last_y) * 0.025;
                                } else {
                                    n.freq = freq;
                                    n.gain_db += gain_delta;
                                }
                            });
                            self.drag = Some(DragState::StrengthNode {
                                id,
                                last_y: mouse_y,
                            });
                        }
                        Some(DragState::OpMin { start_y, start_val })
                        | Some(DragState::OpMax { start_y, start_val }) => {
                            let db = self.layout.y_to_mag(
                                self.layout.mag_to_y(start_val as f64) + mouse_y - start_y,
                            ) as f32;
                            let (p, value) = if matches!(self.drag, Some(DragState::OpMin { .. })) {
                                (
                                    &self.params.min_operate_db,
                                    db.min(self.params.max_operate_db.value()),
                                )
                            } else {
                                (
                                    &self.params.max_operate_db,
                                    db.max(self.params.min_operate_db.value()),
                                )
                            };
                            self.emit_param_norm(cx, p.as_ptr(), p.preview_normalized(value));
                        }
                        Some(DragState::Value {
                            id,
                            start_x,
                            start_y,
                            start_norm,
                        }) => {
                            let delta = pleasant_ui::pointer::readout_drag_delta(
                                mouse_x - start_x,
                                mouse_y - start_y,
                                cx.modifiers().shift(),
                            );
                            self.set_slider_norm(cx, id, start_norm + delta);
                        }
                        Some(DragState::Slider { id }) => self.set_slider_from_x(cx, id, mouse_x),
                        Some(DragState::Knob {
                            id,
                            start_y,
                            start_norm,
                        }) => {
                            let sensitivity = if cx.modifiers().shift() { 0.001 } else { 0.005 };
                            self.set_slider_norm(
                                cx,
                                id,
                                start_norm + (start_y - mouse_y) * sensitivity,
                            );
                        }
                        _ => {}
                    }
                }
                _ => return,
            }
            cx.needs_redraw();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug_vizia::{vizia::backend::BackendContext, widgets::RawParamEvent};
    use std::rc::Rc;

    #[test]
    fn knob_drag_emits_one_host_gesture_on_release_or_focus_loss() {
        for end in [
            WindowEvent::MouseUp(MouseButton::Left),
            WindowEvent::FocusOut,
        ] {
            let params = Arc::new(FlatteryParams::default());
            let ptr = params.contrast_db.as_ptr();
            let mut view = FlatteryView::new(params, Arc::new(Shared::new()));
            let mut cx = Context::default();
            let target = Element::new(&mut cx).entity();
            BackendContext::new(&mut cx).cache().set_bounds(
                target,
                BoundingBox::from_min_max(0.0, 0.0, WINDOW_W, WINDOW_H),
            );
            let phases = Rc::new(RefCell::new(Vec::new()));
            let observed = Rc::clone(&phases);
            cx.add_global_listener(move |_, event| {
                event.map(|event: &RawParamEvent, _| match event {
                    RawParamEvent::BeginSetParameter(p) if *p == ptr => {
                        observed.borrow_mut().push(0)
                    }
                    RawParamEvent::SetParameterNormalized(p, _) if *p == ptr => {
                        observed.borrow_mut().push(1)
                    }
                    RawParamEvent::EndSetParameter(p) if *p == ptr => observed.borrow_mut().push(2),
                    _ => (),
                });
            });
            let (x, y, _, _) = FlatteryView::slider_rect(SliderId::Overall);
            for (dy, event) in [
                (0.0, WindowEvent::MouseDown(MouseButton::Left)),
                (3.0, WindowEvent::MouseMove(x, y)),
                (6.0, WindowEvent::MouseMove(x, y)),
                (6.0, end),
            ] {
                let mut backend = BackendContext::new_with_event_manager(&mut cx);
                backend.emit_origin(WindowEvent::MouseMove(x + 30.0, y + 30.0 - dy));
                backend.process_events();
                view.event(
                    &mut EventContext::new_with_current(&mut cx, target),
                    &mut Event::new(event),
                );
                BackendContext::new_with_event_manager(&mut cx).process_events();
            }
            assert_eq!(&*phases.borrow(), &[0, 1, 1, 2]);
        }
    }
}
