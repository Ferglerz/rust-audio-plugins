//! Pointer, keyboard, menu, and parameter interaction handling for the Automixer editor.
use super::{layout::*, *};

impl AutomixerView {
    pub(super) fn toggle_bool(&self, cx: &mut EventContext, param: &BoolParam) {
        param::set_normalized_once(
            cx,
            self.linked_ptr(param.as_ptr()),
            if param.value() { 0.0 } else { 1.0 },
        );
    }

    pub(super) fn bypass_at(&self, point: (f32, f32)) -> Option<BypassButton> {
        self.bypass_buttons
            .get()
            .into_iter()
            .flatten()
            .find(|button| inside(point, button.rect))
    }

    pub(super) fn toggle_bypass_at(&self, point: (f32, f32)) -> bool {
        let Some(button) = self.bypass_at(point) else {
            return false;
        };
        if let Some(params) = self.network.slots[button.slot].editor_params(button.owner) {
            params.toggle_strip_bypass();
        }
        true
    }

    pub(super) fn change_page(&mut self, forward: bool) {
        let mut slots = [0usize; CAPACITY];
        let count = Self::collect_slots(&self.network, &mut slots);
        let last = Self::page_count(count) - 1;
        let current = self.page.min(last);
        let next = if forward {
            (current + 1).min(last)
        } else {
            current.saturating_sub(1)
        };
        if next != current {
            self.bypass_buttons.set([None; PER_PAGE]);
            self.pull_motion.set(PullMotion::default());
        }
        self.page = next;
        self.menu = None;
        if let Some((slot, _)) = self.page_strips().first() {
            self.selected = self.network.slots[slot].mic.load(Ordering::Acquire);
        }
    }

    pub(super) fn end_drag(&mut self, cx: &mut EventContext) {
        if let Some((id, _, _)) = self.drag.take() {
            param::end(cx, self.control_ptr(id));
        }
        self.press = None;
        cx.release();
    }

    pub(super) fn commit(&mut self, cx: &mut EventContext) {
        let Some(mut edit) = self.edit.take() else {
            return;
        };
        match edit.target {
            Target::Parameter(id) => {
                if let Some(value) = self
                    .parameter(id)
                    .parse(&edit.text)
                    .filter(|v| v.is_finite())
                {
                    self.prepare_edit(id, value);
                    param::set_normalized_once(cx, self.control_ptr(id), value);
                } else {
                    edit.invalid = true;
                    self.edit = Some(edit);
                }
            }
            Target::LinkGroup => self.params.request_group(&edit.text),
            Target::Name(i) => {
                let name = edit
                    .text
                    .trim()
                    .chars()
                    .take(NAME_LIMIT)
                    .collect::<String>();
                *self.network.params.mics[i]
                    .name
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) = name;
            }
        }
    }

    pub(super) fn midi_at(&self, point: (f32, f32)) -> Option<usize> {
        self.page_strips().iter().find_map(|(slot, rect)| {
            inside(point, StripLayout::new(rect, false).midi)
                .then(|| self.network.slots[slot].mic.load(Ordering::Acquire))
        })
    }

    pub(super) fn menu_index_at(&self, point: (f32, f32)) -> Option<(MenuKind, i32)> {
        let menu = self.menu.as_ref()?;
        let body = self.menu_body()?;
        for row in 0..CHANNELS {
            if inside(point, Self::menu_row(body, 0, row)) {
                return Some((MenuKind::Channel(menu.mic), row));
            }
            if inside(point, Self::menu_row(body, 1, row)) {
                return Some((MenuKind::Cc(menu.mic), menu.scroll + row));
            }
        }
        None
    }

    pub(super) fn open_menu(&mut self, mic: usize) {
        let current = self.network.params.mics[mic].midi_cc.value();
        self.menu = Some(OpenMenu {
            mic,
            scroll: (current - CC_VISIBLE / 2).clamp(0, CC_COUNT - CC_VISIBLE),
        });
    }

    pub(super) fn scroll_menu(&mut self, dy: f32) {
        if let Some(menu) = &mut self.menu {
            let step = if dy > 0.0 {
                -1
            } else if dy < 0.0 {
                1
            } else {
                0
            };
            menu.scroll = (menu.scroll + step).clamp(0, CC_COUNT - CC_VISIBLE);
        }
    }

    pub(super) fn choose_menu(&mut self, cx: &mut EventContext, kind: MenuKind, index: i32) {
        let mic = match kind {
            MenuKind::Channel(mic) | MenuKind::Cc(mic) => mic,
        };
        let param = match kind {
            MenuKind::Channel(_) => &self.network.params.mics[mic].midi_channel,
            MenuKind::Cc(_) => &self.network.params.mics[mic].midi_cc,
        };
        if let Some(value) = param.string_to_normalized_value(&index.to_string()) {
            param::set_normalized_once(cx, self.linked_ptr(param.as_ptr()), value);
        }
    }

    pub(super) fn group_at(&self, point: (f32, f32)) -> Option<usize> {
        self.page_strips().iter().find_map(|(slot, rect)| {
            let layout = StripLayout::new(rect, Some(slot) == self.local_slot);
            inside(point, layout.group)
                .then(|| self.network.slots[slot].mic.load(Ordering::Acquire))
        })
    }

    pub(super) fn speech_at(&self, point: (f32, f32)) -> bool {
        self.page_strips().iter().any(|(slot, rect)| {
            let layout = StripLayout::new(rect, Some(slot) == self.local_slot);
            inside(point, layout.speech)
        })
    }

    pub(super) fn finish_group(&mut self, cx: &mut EventContext, point: (f32, f32)) {
        let Some(mic) = self.group_press.take() else {
            return;
        };
        if self.group_at(point) != Some(mic) {
            return;
        }
        let next = match self.network.params.mics[mic].group.value() {
            MicGroup::Voice => 0.5,
            MicGroup::Other => 1.0,
            MicGroup::Drums => 0.0,
        };
        param::set_normalized_once(
            cx,
            self.linked_ptr(self.network.params.mics[mic].group.as_ptr()),
            next,
        );
    }

    pub(super) fn handle_event(&mut self, cx: &mut EventContext, event: &mut Event) {
        let visible = self.page_strips();
        if !visible
            .iter()
            .any(|(slot, _)| self.network.slots[slot].mic.load(Ordering::Acquire) == self.selected)
        {
            if let Some((slot, _)) = visible.first() {
                self.selected = self.network.slots[slot].mic.load(Ordering::Acquire);
                self.menu = None;
            }
        }
        event.map(|window: &WindowEvent, meta| {
            let b = cx.bounds();
            let Some(viewport) = EditorViewport::fit((b.x, b.y, b.w, b.h), SIZE) else {
                return;
            };
            let point = viewport.to_local(cx.mouse().cursorx, cx.mouse().cursory);
            match readout::handle_press(&mut self.press, window, point) {
                PressAction::Inactive => {}
                PressAction::Blocked => return,
                PressAction::BeginDrag(press) => {
                    let initial = self.normalized(press.target);
                    param::begin(cx, self.control_ptr(press.target));
                    self.drag = Some((press.target, press.origin, initial));
                }
                PressAction::BeginEdit(press) => {
                    cx.release();
                    self.edit = Some(ValueEdit::new(
                        Target::Parameter(press.target),
                        press.rect,
                        self.parameter(press.target)
                            .text(self.normalized(press.target), false),
                    ));
                    nih_plug_vizia::consume_window_event(cx, window, meta);
                    cx.needs_redraw();
                    return;
                }
                PressAction::Released | PressAction::Cancelled => {
                    cx.release();
                }
            }
            if let Some(edit) = &mut self.edit {
                match readout::handle_edit(edit, cx, window, point) {
                    EditAction::Commit => {
                        self.commit(cx);
                    }
                    EditAction::CommitAndContinue => {
                        self.commit(cx);
                        self.end_drag(cx);
                    }
                    EditAction::Cancel => {
                        self.edit = None;
                    }
                    EditAction::Handled => {}
                    EditAction::Blocked => return,
                }
                nih_plug_vizia::consume_window_event(cx, window, meta);
                cx.needs_redraw();
                return;
            }
            if point.1 >= SETUP_TRAY.1
                && point.1 < SETUP_TRAY.1 + SETUP_TRAY.3 + 2.0
                && !self.tray_ready()
                && matches!(
                    window,
                    WindowEvent::MouseDown(_)
                        | WindowEvent::MouseScroll(_, _)
                        | WindowEvent::MouseDoubleClick(_)
                )
            {
                return;
            }
            match window {
                WindowEvent::MouseDown(MouseButton::Left) => {
                    if self.menu.is_some() {
                        if let Some((kind, index)) = self.menu_index_at(point) {
                            self.choose_menu(cx, kind, index);
                        } else if !self.menu_body().is_some_and(|body| inside(point, body)) {
                            self.menu = None;
                        }
                    } else if inside(point, LINK_GROUP) {
                        self.end_drag(cx);
                        self.edit = Some(ValueEdit::new(
                            Target::LinkGroup,
                            LINK_GROUP,
                            self.params.requested_group().label,
                        ));
                    } else if inside(point, SPECTRAL_AUDITION) && self.spectral() {
                        self.network
                            .params
                            .spectral_audition
                            .fetch_xor(true, Ordering::Relaxed);
                    } else if inside(point, THEME) {
                        prefs().toggle();
                    } else if inside(point, Self::module_power(GAIN_MODULE)) {
                        self.end_drag(cx);
                        self.toggle_bool(cx, &self.network.params.gain_bypass);
                    } else if inside(point, Self::module_power(SPECTRAL_MODULE)) {
                        self.end_drag(cx);
                        self.menu = None;
                        self.toggle_bool(cx, &self.network.params.spectral_bypass);
                    } else if inside(point, Self::module_cog(SPECTRAL_MODULE)) {
                        self.setup_open = !self.setup_open || !self.spectral_setup;
                        self.spectral_setup = true;
                        self.tray_started = Instant::now();
                    } else if inside(point, Self::module_cog(GAIN_MODULE)) {
                        self.setup_open = !self.setup_open || self.spectral_setup;
                        self.spectral_setup = false;
                        self.tray_started = Instant::now();
                    } else if self.toggle_bypass_at(point) {
                    } else if self.page_count_now() > 1 && inside(point, PAGE_PREV) {
                        self.change_page(false);
                    } else if self.page_count_now() > 1 && inside(point, PAGE_NEXT) {
                        self.change_page(true);
                    } else if let Some(mic) = self.midi_at(point) {
                        self.selected = mic;
                        self.open_menu(mic);
                    } else if let Some(mic) = self.group_at(point) {
                        self.selected = mic;
                        self.group_press = Some(mic);
                    } else {
                        if let Some((slot, _)) =
                            self.page_strips().iter().find(|(_, r)| inside(point, *r))
                        {
                            self.selected = self.network.slots[slot].mic.load(Ordering::Acquire);
                        }
                        if let Some((id, r)) = self.control_at(point) {
                            let value_rect = Self::value_rect(id, r);
                            if inside(point, value_rect) {
                                self.press = Some(ValuePress::new(id, value_rect, point));
                            } else {
                                let initial = self.normalized(id);
                                param::begin(cx, self.control_ptr(id));
                                self.drag = Some((id, point, initial));
                            }
                            cx.capture();
                        }
                    }
                }
                WindowEvent::MouseDoubleClick(MouseButton::Left) => {
                    self.group_press = None;
                    self.menu = None;
                    self.end_drag(cx);
                    if let Some((slot, r)) = self.page_strips().iter().find(|(slot, r)| {
                        let layout = StripLayout::new(*r, Some(*slot) == self.local_slot);
                        inside(point, layout.name)
                    }) {
                        let mic = self.network.slots[slot].mic.load(Ordering::Acquire);
                        let name = self.network.params.mics[mic]
                            .name
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .clone();
                        let layout = StripLayout::new(r, Some(slot) == self.local_slot);
                        self.edit = Some(ValueEdit::new(Target::Name(mic), layout.name, name));
                    } else if let Some((id, _)) = self.control_at(point) {
                        self.prepare_edit(id, self.parameter(id).default());
                        param::set_normalized_once(
                            cx,
                            self.control_ptr(id),
                            self.parameter(id).default(),
                        );
                    }
                }
                WindowEvent::MouseMove(_, _) => {
                    self.hover = Some(point);
                    if let Some((id, origin, initial)) = self.drag {
                        let scale = if cx.modifiers().shift() {
                            0.0005
                        } else {
                            0.005
                        };
                        let value = initial + (point.0 - origin.0 + origin.1 - point.1) * scale;
                        self.prepare_edit(id, value);
                        param::set_normalized(cx, self.control_ptr(id), value);
                    }
                }
                WindowEvent::MouseScroll(_, dy) if self.menu.is_some() => self.scroll_menu(*dy),
                WindowEvent::MouseScroll(_, dy) if self.drag.is_none() => {
                    if let Some((id, _)) = self.control_at(point) {
                        let value = self.parameter(id).step(
                            self.normalized(id),
                            *dy > 0.0,
                            cx.modifiers().shift(),
                        );
                        self.prepare_edit(id, value);
                        param::set_normalized_once(cx, self.control_ptr(id), value);
                    }
                }
                WindowEvent::MouseUp(MouseButton::Left) => {
                    self.finish_group(cx, point);
                    self.end_drag(cx);
                }
                WindowEvent::FocusOut
                | WindowEvent::KeyDown(Code::Escape, _)
                | WindowEvent::MouseDown(MouseButton::Right) => {
                    self.menu = None;
                    self.group_press = None;
                    self.setup_open = false;
                    self.end_drag(cx);
                    self.pull_motion.set(PullMotion::default());
                    self.hover = None;
                }
                WindowEvent::MouseLeave => {
                    self.hover = None;
                    self.menu = None;
                    self.group_press = None;
                    self.pull_motion.set(PullMotion::default());
                }
                _ => return,
            }
            nih_plug_vizia::consume_window_event(cx, window, meta);
            cx.needs_redraw();
        });
    }
}
