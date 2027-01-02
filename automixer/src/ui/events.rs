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
        if self.setup_contains(point) {
            return None;
        }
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
        if self.setup_contains(point) {
            return None;
        }
        self.page_strips().iter().find_map(|(slot, rect)| {
            inside(point, StripLayout::new(rect).midi)
                .then(|| self.network.slots[slot].mic.load(Ordering::Acquire))
        })
    }

    pub(super) fn menu_index_at(&self, point: (f32, f32)) -> Option<(MenuKind, i32)> {
        let OpenMenu::Midi { mic, scroll } = self.menu? else {
            return None;
        };
        let body = self.midi_menu_body()?;
        for row in 0..CHANNELS {
            if inside(point, Self::menu_row(body, 0, row)) {
                return Some((MenuKind::Channel(mic), row));
            }
            if inside(point, Self::menu_row(body, 1, row)) {
                return Some((MenuKind::Cc(mic), scroll + row));
            }
        }
        None
    }

    pub(super) fn group_menu_choice_at(&self, point: (f32, f32)) -> Option<(usize, MicGroup)> {
        let OpenMenu::Group { mic } = self.menu? else {
            return None;
        };
        let body = self.group_menu_body()?;
        GROUP_CHOICES
            .into_iter()
            .enumerate()
            .find_map(|(i, group)| inside(point, Self::group_menu_row(body, i)).then_some((mic, group)))
    }

    pub(super) fn open_midi_menu(&mut self, mic: usize) {
        if matches!(self.menu, Some(OpenMenu::Midi { mic: open, .. }) if open == mic) {
            self.menu = None;
            return;
        }
        let current = self.network.params.mics[mic].midi_cc.value();
        self.menu = Some(OpenMenu::Midi {
            mic,
            scroll: (current - CC_VISIBLE / 2).clamp(0, CC_COUNT - CC_VISIBLE),
        });
    }

    pub(super) fn open_group_menu(&mut self, mic: usize) {
        if matches!(self.menu, Some(OpenMenu::Group { mic: open }) if open == mic) {
            self.menu = None;
        } else {
            self.menu = Some(OpenMenu::Group { mic });
        }
    }

    pub(super) fn scroll_menu(&mut self, dy: f32) {
        if let Some(OpenMenu::Midi { scroll, .. }) = &mut self.menu {
            let step = if dy > 0.0 {
                -1
            } else if dy < 0.0 {
                1
            } else {
                0
            };
            *scroll = (*scroll + step).clamp(0, CC_COUNT - CC_VISIBLE);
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

    pub(super) fn choose_group(&mut self, cx: &mut EventContext, mic: usize, group: MicGroup) {
        let normalized = match group {
            MicGroup::Voice => 0.0,
            MicGroup::Other => 0.5,
            MicGroup::Drums => 1.0,
        };
        param::set_normalized_once(
            cx,
            self.linked_ptr(self.network.params.mics[mic].group.as_ptr()),
            normalized,
        );
        self.menu = None;
    }

    pub(super) fn group_at(&self, point: (f32, f32)) -> Option<usize> {
        if self.setup_contains(point) {
            return None;
        }
        self.page_strips().iter().find_map(|(slot, rect)| {
            inside(point, StripLayout::new(rect).group)
                .then(|| self.network.slots[slot].mic.load(Ordering::Acquire))
        })
    }

    pub(super) fn speech_at(&self, point: (f32, f32)) -> bool {
        if self.setup_contains(point) {
            return false;
        }
        self.page_strips()
            .iter()
            .any(|(_, rect)| inside(point, StripLayout::new(rect).speech))
    }

    fn begin_control_press(&mut self, cx: &mut EventContext, id: Control, r: Rect, point: (f32, f32)) {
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

    pub(super) fn handle_event(&mut self, cx: &mut EventContext, event: &mut Event) {
        if let Some(mic) = self.menu.map(|menu| menu.mic()) {
            if self.strip_rect_for_mic(mic).is_none() {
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
            match window {
                WindowEvent::MouseDown(MouseButton::Left) => {
                    if self.menu.is_some() {
                        if let Some((mic, group)) = self.group_menu_choice_at(point) {
                            self.choose_group(cx, mic, group);
                        } else if let Some((kind, index)) = self.menu_index_at(point) {
                            self.choose_menu(cx, kind, index);
                        } else if !self.active_menu_body().is_some_and(|body| inside(point, body)) {
                            let prev = self.menu;
                            self.menu = None;
                            if let Some(mic) = self.group_at(point) {
                                if !matches!(prev, Some(OpenMenu::Group { mic: m }) if m == mic) {
                                    self.open_group_menu(mic);
                                }
                            } else if let Some(mic) = self.midi_at(point) {
                                if !matches!(prev, Some(OpenMenu::Midi { mic: m, .. }) if m == mic) {
                                    self.open_midi_menu(mic);
                                }
                            }
                        }
                    } else if self.setup_open
                        && inside(point, Self::setup_close_rect(self.spectral_setup))
                    {
                        self.setup_open = false;
                    } else if self.setup_contains(point) {
                        if let Some((id, r)) = self.control_at(point) {
                            self.begin_control_press(cx, id, r, point);
                        }
                    } else if inside(point, LINK_GROUP) {
                        self.setup_open = false;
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
                    } else if inside(point, FULLSCREEN) {
                        self.params.editor_state.toggle_fullscreen();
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
                        self.menu = None;
                        self.setup_open = !self.setup_open || !self.spectral_setup;
                        self.spectral_setup = true;
                    } else if inside(point, Self::module_cog(GAIN_MODULE)) {
                        self.menu = None;
                        self.setup_open = !self.setup_open || self.spectral_setup;
                        self.spectral_setup = false;
                    } else if self.setup_open
                        && !inside(
                            point,
                            if self.spectral_setup {
                                SPECTRAL_MODULE
                            } else {
                                GAIN_MODULE
                            },
                        )
                    {
                        // Dismiss anchored setup popover when clicking outside its module.
                        self.setup_open = false;
                    } else if self.toggle_bypass_at(point) {
                    } else if self.page_count_now() > 1 && inside(point, PAGE_PREV) {
                        self.change_page(false);
                    } else if self.page_count_now() > 1 && inside(point, PAGE_NEXT) {
                        self.change_page(true);
                    } else if let Some(mic) = self.midi_at(point) {
                        self.open_midi_menu(mic);
                    } else if let Some(mic) = self.group_at(point) {
                        self.open_group_menu(mic);
                    } else if let Some((id, r)) = self.control_at(point) {
                        self.begin_control_press(cx, id, r, point);
                    }
                }
                WindowEvent::MouseDoubleClick(MouseButton::Left) => {
                    self.menu = None;
                    self.end_drag(cx);
                    if !self.setup_contains(point) {
                        if let Some((slot, r)) = self
                            .page_strips()
                            .iter()
                            .find(|(_, r)| inside(point, StripLayout::new(*r).name))
                        {
                            let mic = self.network.slots[slot].mic.load(Ordering::Acquire);
                            let name = self.network.params.mics[mic]
                                .name
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .clone();
                            let layout = StripLayout::new(r);
                            self.edit = Some(ValueEdit::new(Target::Name(mic), layout.name, name));
                            nih_plug_vizia::consume_window_event(cx, window, meta);
                            cx.needs_redraw();
                            return;
                        }
                    }
                    if let Some((id, _)) = self.control_at(point) {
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
                WindowEvent::MouseScroll(_, dy)
                    if matches!(self.menu, Some(OpenMenu::Midi { .. })) =>
                {
                    self.scroll_menu(*dy);
                }
                WindowEvent::MouseScroll(_, dy) if self.drag.is_none() && self.menu.is_none() => {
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
                    self.end_drag(cx);
                }
                WindowEvent::FocusOut
                | WindowEvent::KeyDown(Code::Escape, _)
                | WindowEvent::MouseDown(MouseButton::Right) => {
                    self.menu = None;
                    self.setup_open = false;
                    self.end_drag(cx);
                    self.pull_motion.set(PullMotion::default());
                    self.hover = None;
                }
                WindowEvent::MouseLeave => {
                    self.hover = None;
                    self.menu = None;
                    self.pull_motion.set(PullMotion::default());
                }
                _ => return,
            }
            nih_plug_vizia::consume_window_event(cx, window, meta);
            cx.needs_redraw();
        });
    }
}
