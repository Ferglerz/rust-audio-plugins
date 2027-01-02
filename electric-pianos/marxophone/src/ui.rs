use crate::scale::{CHORD_LABELS, MELODY_HIGH, MELODY_LOW};
use crate::Parameters;
use nih_plug::prelude::*;
use nih_plug_vizia::{
    create_vizia_editor,
    vizia::{prelude::*, vg::FontId},
    ViziaTheming,
};
use pleasant_ui::{
    draw::{Draw, EditorViewport, TOOLTIP_HEIGHT},
    load_font_once, param,
    piano::Piano,
    playable_keyboard::{self, PlayableKeyboard},
    point_in_rect,
    preferences::Appearance,
    start_frame_timer,
    theme::{GOLD, LINE, MUTED, PANEL, TEAL, TEXT},
    FONT_JETBRAINS_MONO,
};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

pleasant_ui::appearance_store!("Marxophone");

type Rect = (f32, f32, f32, f32);
const THEME: Rect = (812., 12., 88., 28.);
const ACTION: Rect = (20., 64., 880., 188.);
const CHORDS_Y: f32 = 268.;
const PANEL_Y: f32 = 318.;
const KEYS: Rect = (20., 456., 880., 64.);
pub const SIZE: (f32, f32) = (920., KEYS.1 + KEYS.3 + TOOLTIP_HEIGHT);
const PIANO: Piano = Piano::new(KEYS, MELODY_LOW, MELODY_HIGH);
const LABELS: [&str; 4] = ["LEVEL", "SPRING", "STRIKE", "BEND"];
const HELP: [&str; 4] = [
    "Set the output level.",
    "Set how far a held hammer presses toward the string.",
    "Move every hammer along its string. Brightness shifts one note around this point.",
    "Set the widest slide, in semitones.",
];
const MPE: &str =
    "Pressure bounces the hammer. Slide tunes the course. Brightness moves the hammer.";

fn knob_rect(i: usize) -> Rect {
    (36. + i as f32 * 118., PANEL_Y + 28., 100., 108.)
}

fn chord_rect(i: usize) -> Rect {
    (36. + i as f32 * 92., CHORDS_Y, 80., 32.)
}

struct PanelView {
    params: Arc<Parameters>,
    keyboard: Rc<PlayableKeyboard>,
    wake: Rc<dyn Fn()>,
    font: Cell<Option<FontId>>,
    label_font: Cell<Option<FontId>>,
    hover: Option<(f32, f32)>,
    drag: Option<(usize, f32, f32)>,
}

impl PanelView {
    fn pot(&self, i: usize) -> &FloatParam {
        [
            &self.params.level,
            &self.params.spring,
            &self.params.strike,
            &self.params.bend,
        ][i]
    }

    fn end(&mut self, cx: &mut EventContext) {
        if let Some((i, _, _)) = self.drag.take() {
            param::end(cx, self.pot(i).as_ptr());
            cx.release();
            cx.needs_redraw();
        }
    }

    fn paint(&self, d: &mut Draw, appearance: Appearance) {
        let label_font = load_font_once(
            d.c,
            &self.label_font,
            nih_plug_vizia::assets::fonts::NOTO_SANS_REGULAR,
        );
        d.with_readable_style(label_font, |d| self.paint_content(d, appearance));
    }

    fn paint_content(&self, d: &mut Draw, appearance: Appearance) {
        d.hover = self.hover;
        d.square_rect(0., 0., SIZE.0, 52., PANEL);
        d.square_rect(0., 51., SIZE.0, 1., LINE);
        d.text(22., 34., "MARXOPHONE", 24., GOLD);
        d.appearance_button(THEME, appearance.label());
        self.draw_action(d);
        for (i, label) in CHORD_LABELS.iter().enumerate() {
            d.button(chord_rect(i), label, false, TEAL);
        }
        d.panel((20., PANEL_Y, 500., 124.), PANEL, LINE);
        d.text(
            34.,
            PANEL_Y + 20.,
            "HAMMER",
            11.,
            if d.light { TEXT } else { GOLD },
        );
        for (i, label) in LABELS.iter().enumerate() {
            let p = self.pot(i);
            let v = p.unmodulated_normalized_value();
            d.knob(
                knob_rect(i),
                label,
                &p.normalized_value_to_string(v, true),
                v,
                if i == 3 { TEAL } else { GOLD },
                false,
            );
        }
        self.keyboard.draw(d, PIANO);
        d.bottom_tooltip(
            (18., SIZE.1 - TOOLTIP_HEIGHT, 884., TOOLTIP_HEIGHT),
            self.help(),
            MUTED,
        );
    }

    fn draw_action(&self, d: &mut Draw) {
        d.panel(ACTION, PANEL, LINE);
        let (x, y, w, h) = ACTION;
        let n = usize::from(MELODY_HIGH - MELODY_LOW + 1);
        let gap = w / n as f32;
        let active = self.params.hammer_note.load(Ordering::Relaxed);
        let head = f32::from_bits(self.params.hammer_x.load(Ordering::Relaxed));
        let string_y = y + h * 0.72;
        for i in 0..n {
            let note = MELODY_LOW + i as u8;
            let cx = x + gap * (i as f32 + 0.5);
            d.line(cx - 3., string_y, cx - 3., y + h - 16., LINE, 1.);
            d.line(cx + 3., string_y, cx + 3., y + h - 16., LINE, 1.);
            let metres = if note == active { head } else { -0.0032 };
            let travel = ((-metres) / 0.008).clamp(0., 1.);
            let hy = string_y - 10. - travel * 52.;
            d.line(cx, y + 18., cx, hy, MUTED, 1.5);
            let down = self.keyboard.is_down(note);
            d.circle(cx, hy, 4.5, if down { TEAL } else { GOLD }, true);
        }
    }

    fn help(&self) -> &'static str {
        if self.drag.is_some() {
            return "Drag vertically to adjust.";
        }
        let Some((x, y)) = self.hover else {
            return MPE;
        };
        if point_in_rect(x, y, KEYS) || point_in_rect(x, y, ACTION) {
            return playable_keyboard::HELP;
        }
        if point_in_rect(x, y, THEME) {
            return "Cycle Dark, Light and Auto. Auto follows the system appearance.";
        }
        if let Some(i) = (0..4).find(|i| point_in_rect(x, y, chord_rect(*i))) {
            return match i {
                0 => "Pluck the C chord group.",
                1 => "Pluck the G chord group.",
                2 => "Pluck the F chord group.",
                _ => "Pluck the A minor chord group.",
            };
        }
        if let Some(i) = (0..4).find(|i| point_in_rect(x, y, knob_rect(*i))) {
            return HELP[i];
        }
        MPE
    }
}

impl View for PanelView {
    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|e, _| {
            let b = cx.bounds();
            let Some(v) = EditorViewport::fit((b.x, b.y, b.w, b.h), SIZE) else {
                return;
            };
            let (x, y) = v.to_local(cx.mouse().cursorx, cx.mouse().cursory);
            self.keyboard.event_for_note(cx, e, || {
                PIANO.note_at(x, y).or_else(|| hammer_note_at(x, y))
            });
            let hit = (0..4).find(|i| point_in_rect(x, y, knob_rect(*i)));
            match e {
                WindowEvent::MouseDown(MouseButton::Left) => {
                    self.end(cx);
                    if point_in_rect(x, y, THEME) {
                        prefs().toggle();
                    } else if let Some(i) = hit {
                        let p = self.pot(i);
                        param::begin(cx, p.as_ptr());
                        self.drag = Some((i, y, p.unmodulated_normalized_value()));
                        cx.capture();
                    } else if let Some(i) = (0..4).find(|i| point_in_rect(x, y, chord_rect(*i))) {
                        self.params.chords.fetch_or(1 << i, Ordering::Relaxed);
                        (self.wake)();
                    }
                    cx.needs_redraw();
                }
                WindowEvent::MouseDoubleClick(MouseButton::Left) => {
                    if let Some(i) = hit {
                        self.end(cx);
                        let p = self.pot(i);
                        param::set_normalized_once(cx, p.as_ptr(), p.default_normalized_value());
                    }
                }
                WindowEvent::MouseMove(_, _) => {
                    self.hover = Some((x, y));
                    if let Some((i, start, initial)) = self.drag {
                        param::set_normalized(
                            cx,
                            self.pot(i).as_ptr(),
                            (initial + (start - y) / 140.).clamp(0., 1.),
                        );
                    }
                    cx.needs_redraw();
                }
                WindowEvent::MouseLeave => {
                    self.hover = None;
                    cx.needs_redraw();
                }
                WindowEvent::MouseUp(MouseButton::Left) | WindowEvent::FocusOut => self.end(cx),
                _ => {}
            }
        });
    }

    fn draw(&self, cx: &mut DrawContext, c: &mut Canvas) {
        let b = cx.bounds();
        load_font_once(c, &self.font, FONT_JETBRAINS_MONO);
        let appearance = prefs().mode();
        if let Some(mut d) = Draw::new_fitted(
            c,
            appearance.resolved() == Appearance::Light,
            (b.x, b.y, b.w, b.h),
            SIZE,
            self.font.get(),
        ) {
            self.paint(&mut d, appearance);
        }
    }
}

fn hammer_note_at(x: f32, y: f32) -> Option<u8> {
    if !point_in_rect(x, y, ACTION) {
        return None;
    }
    let n = f32::from(MELODY_HIGH - MELODY_LOW + 1);
    let i = ((x - ACTION.0) / ACTION.2 * n).floor();
    if (0. ..n).contains(&i) {
        Some(MELODY_LOW + i as u8)
    } else {
        None
    }
}

pub fn create(params: Arc<Parameters>) -> Option<Box<dyn Editor>> {
    create_vizia_editor(
        params.editor.clone(),
        ViziaTheming::Custom,
        move |cx, gui| {
            let wake: Rc<dyn Fn()> = Rc::new(move || gui.request_process());
            let keyboard = Rc::new(PlayableKeyboard::new(params.keyboard.clone(), {
                let wake = wake.clone();
                move || wake()
            }));
            let poll = params.clone();
            let watch = pleasant_ui::param::ParameterWatch::new(params.clone());
            let previous = Cell::new(0u32);
            PanelView {
                params: params.clone(),
                keyboard: keyboard.clone(),
                wake,
                font: Cell::new(None),
                label_font: Cell::new(None),
                hover: None,
                drag: None,
            }
            .build(cx, |cx| {
                start_frame_timer(cx, Duration::from_millis(33), move |cx| {
                    let note = poll.hammer_note.load(Ordering::Relaxed);
                    let head = poll.hammer_x.load(Ordering::Relaxed);
                    let keys = keyboard.poll();
                    let mark = note as u32 ^ head ^ u32::from(keys);
                    if watch.changed() || previous.replace(mark) != mark {
                        cx.needs_redraw();
                    }
                })
            })
            .width(Stretch(1.))
            .height(Stretch(1.));
        },
    )
}
