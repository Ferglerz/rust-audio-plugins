use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::widgets::util::ModifiersExt;
use std::ops::Range;

/// Keep the native keyboard owner in sync with a custom canvas value editor.
/// The Vizia backend uses StartEdit/EndEdit and the focused view's checked state
/// to capture text keys before macOS forwards them to its default responder.
pub fn sync_text_input(cx: &mut EventContext, was_editing: bool, is_editing: bool) {
    if was_editing != is_editing {
        cx.set_checked(is_editing);
        cx.emit_to(
            cx.current(),
            if is_editing {
                TextEvent::StartEdit
            } else {
                TextEvent::EndEdit
            },
        );
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValueEdit<T> {
    pub target: T,
    pub rect: (f32, f32, f32, f32),
    pub text: String,
    pub original: String,
    pub cursor: usize,
    pub anchor: usize,
    pub invalid: bool,
}

impl<T> ValueEdit<T> {
    pub fn new(target: T, rect: (f32, f32, f32, f32), initial: String) -> Self {
        let len = initial.len();
        Self {
            target,
            rect,
            text: initial.clone(),
            original: initial,
            cursor: len,
            anchor: 0,
            invalid: false,
        }
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.text[..offset]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        offset + self.text[offset..].chars().next().map_or(0, char::len_utf8)
    }

    pub(crate) fn visible_range(&self) -> Range<usize> {
        let capacity = ((self.rect.2 - 8.0) / 6.6) as usize;
        let start = self.text[..self.cursor]
            .char_indices()
            .rev()
            .take(capacity)
            .last()
            .map_or(self.cursor, |(i, _)| i);
        let end = self.text[start..]
            .char_indices()
            .nth(capacity)
            .map_or(self.text.len(), |(i, _)| start + i);
        start..end
    }

    pub fn selection(&self) -> Range<usize> {
        self.cursor.min(self.anchor)..self.cursor.max(self.anchor)
    }

    pub fn insert(&mut self, text: &str) {
        let text = text
            .trim_matches(['\r', '\n'])
            .replace('−', "-")
            .replace('\u{a0}', " ");
        if !text.is_ascii() || text.chars().any(|c| c.is_control()) {
            return;
        }
        let selection = self.selection();
        if self.text.len() - selection.len() + text.len() > 24 {
            return;
        }
        self.cursor = selection.start + text.len();
        self.anchor = self.cursor;
        self.text.replace_range(selection, &text);
        self.invalid = false;
    }

    pub fn erase(&mut self, backwards: bool) {
        if self.cursor == self.anchor {
            if backwards {
                self.anchor = self.previous_boundary(self.cursor);
            } else {
                self.anchor = self.next_boundary(self.cursor);
            }
        }
        self.insert("");
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.len();
    }

    pub fn handle_mouse_down(&mut self, x: f32) {
        let visible = self.visible_range();
        let column = ((x - self.rect.0 - 4.0) / 6.6).round().max(0.0) as usize;
        self.cursor = self.text[visible.clone()]
            .char_indices()
            .nth(column)
            .map_or(visible.end, |(i, _)| visible.start + i);
        self.anchor = self.cursor;
    }

    pub fn handle_key(&mut self, cx: &mut EventContext, code: Code) {
        let command = cx.modifiers().command();
        match code {
            Code::KeyA if command => {
                self.select_all();
            }
            Code::KeyC | Code::KeyX if command => {
                let _ = cx.set_clipboard(self.text[self.selection()].to_string());
                if code == Code::KeyX {
                    self.insert("");
                }
            }
            Code::KeyV if command => {
                if let Ok(text) = cx.get_clipboard() {
                    self.insert(&text);
                }
            }
            Code::Backspace => self.erase(true),
            Code::Delete => self.erase(false),
            Code::ArrowLeft | Code::ArrowRight | Code::Home | Code::End => {
                let selecting = cx.modifiers().shift();
                self.cursor = match code {
                    Code::Home => 0,
                    Code::End => self.text.len(),
                    Code::ArrowLeft if !selecting && self.cursor != self.anchor => {
                        self.selection().start
                    }
                    Code::ArrowRight if !selecting && self.cursor != self.anchor => {
                        self.selection().end
                    }
                    Code::ArrowLeft => self.previous_boundary(self.cursor),
                    _ => self.next_boundary(self.cursor),
                };
                if !selecting {
                    self.anchor = self.cursor;
                }
            }
            _ => {}
        }
    }
}

/// Meter threshold readouts are the reference: underline 7px below the baseline.
pub const VALUE_UNDERLINE_OFFSET: f32 = 7.0;
/// Extra room between a readout underline and a horizontal slider track.
pub const SLIDER_SPACING_EXTRA: f32 = 4.0;

pub fn value_underline_y(baseline: f32) -> f32 {
    baseline + VALUE_UNDERLINE_OFFSET
}

pub fn slider_value_rect(r: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    (r.0 + r.2 - 80.0, r.1 + 4.0, 72.0, 20.0)
}

pub fn typed_char(code: Code, shift: bool) -> Option<char> {
    Some(match code {
        Code::Digit0 | Code::Numpad0 => '0',
        Code::Digit1 | Code::Numpad1 => '1',
        Code::Digit2 | Code::Numpad2 => '2',
        Code::Digit3 | Code::Numpad3 => '3',
        Code::Digit4 | Code::Numpad4 => '4',
        Code::Digit5 | Code::Numpad5 => '5',
        Code::Digit6 | Code::Numpad6 => '6',
        Code::Digit7 | Code::Numpad7 => '7',
        Code::Digit8 | Code::Numpad8 => '8',
        Code::Digit9 | Code::Numpad9 => '9',
        Code::Period | Code::NumpadDecimal => '.',
        Code::Comma => ',',
        Code::Minus | Code::NumpadSubtract => '-',
        Code::Equal => {
            if shift {
                '+'
            } else {
                '='
            }
        }
        Code::NumpadAdd => '+',
        Code::Slash | Code::NumpadDivide => '/',
        Code::Space => ' ',
        Code::KeyA => letter(shift, 'a'),
        Code::KeyB => letter(shift, 'b'),
        Code::KeyC => letter(shift, 'c'),
        Code::KeyD => letter(shift, 'd'),
        Code::KeyE => letter(shift, 'e'),
        Code::KeyF => letter(shift, 'f'),
        Code::KeyG => letter(shift, 'g'),
        Code::KeyH => letter(shift, 'h'),
        Code::KeyI => letter(shift, 'i'),
        Code::KeyJ => letter(shift, 'j'),
        Code::KeyK => letter(shift, 'k'),
        Code::KeyL => letter(shift, 'l'),
        Code::KeyM => letter(shift, 'm'),
        Code::KeyN => letter(shift, 'n'),
        Code::KeyO => letter(shift, 'o'),
        Code::KeyP => letter(shift, 'p'),
        Code::KeyQ => letter(shift, 'q'),
        Code::KeyR => letter(shift, 'r'),
        Code::KeyS => letter(shift, 's'),
        Code::KeyT => letter(shift, 't'),
        Code::KeyU => letter(shift, 'u'),
        Code::KeyV => letter(shift, 'v'),
        Code::KeyW => letter(shift, 'w'),
        Code::KeyX => letter(shift, 'x'),
        Code::KeyY => letter(shift, 'y'),
        Code::KeyZ => letter(shift, 'z'),
        _ => return None,
    })
}

fn letter(shift: bool, c: char) -> char {
    if shift {
        c.to_ascii_uppercase()
    } else {
        c
    }
}

pub fn parse_number_with_units(text: &str, suffixes: &[(&str, f64)]) -> Option<f64> {
    let text = text.trim().to_ascii_lowercase();
    for &(suffix, mult) in suffixes {
        if let Some(num_str) = text.strip_suffix(suffix) {
            if let Ok(val) = num_str.trim().parse::<f64>() {
                return Some(val * mult);
            }
        }
    }
    text.parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug_vizia::vizia::backend::BackendContext;
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn multibyte_units_can_be_scrolled_selected_and_erased() {
        let mut edit = ValueEdit::new((), (0., 0., 22., 18.), "−2 µ°".into());
        edit.cursor = edit.text.len();
        edit.anchor = edit.cursor;
        assert_eq!(&edit.text[edit.visible_range()], "µ°");
        edit.erase(true);
        assert_eq!(edit.text, "−2 µ");
        edit.handle_mouse_down(4.);
        edit.erase(false);
        assert_eq!(edit.text, "−2µ");
    }

    #[test]
    fn canvas_editing_announces_and_releases_native_keyboard_ownership() {
        let mut cx = Context::default();
        let transitions = Rc::new(RefCell::new(Vec::new()));
        let observed = transitions.clone();
        cx.add_global_listener(move |_, event| {
            event.map(|event: &TextEvent, meta| match event {
                TextEvent::StartEdit => observed.borrow_mut().push((meta.target, true)),
                TextEvent::EndEdit => observed.borrow_mut().push((meta.target, false)),
                _ => {}
            });
        });
        let target = Element::new(&mut cx).entity();
        {
            let mut event_cx = EventContext::new_with_current(&mut cx, target);
            sync_text_input(&mut event_cx, false, true);
            assert!(event_cx.is_checked());
            sync_text_input(&mut event_cx, true, true);
        }
        BackendContext::new_with_event_manager(&mut cx).process_events();
        assert_eq!(&*transitions.borrow(), &[(target, true)]);
        {
            let mut event_cx = EventContext::new_with_current(&mut cx, target);
            sync_text_input(&mut event_cx, true, false);
            assert!(!event_cx.is_checked());
        }
        BackendContext::new_with_event_manager(&mut cx).process_events();
        assert_eq!(&*transitions.borrow(), &[(target, true), (target, false)]);
    }
}
