//! One editor for the exact sound or scene connection chosen in either matrix
//! or the inspector. Merely opening it never allocates a custom response.
use super::*;
use paint::{quiet, SOURCE};
use pleasant_ui::{with_alpha as tint, BG, LINE, MUTED, PANEL, TEXT};

pub(super) struct Editor {
    pub key: Value,
    pub plot: Rect,
    pub full: bool,
    last: Option<(usize, u8)>,
}

impl Editor {
    pub fn new(key: Value, inspector: bool) -> Self {
        Self {
            key,
            plot: (if inspector { 48. } else { 165. }, 286., 560., 221.),
            full: false,
            last: None,
        }
    }
    fn panel(&self) -> Rect {
        let (x, y, w, h) = self.plot;
        (x - 22., y - 63., w + 44., h + 89.)
    }
    fn close_button(&self) -> Rect {
        let (x, y, w, _) = self.plot;
        (x + w - 59., y - 52., 64., 32.)
    }
    pub fn draw(&self, ui: &Surface, d: &mut Draw) {
        let (s, i, scene) = routing::parts(self.key);
        let ink = SOURCE[s];
        let (x, y, w, h) = self.plot;
        let (l, t, width, height) = self.panel();
        d.panel_fill((14., 62., 862., 592.), tint(BG, 0.51));
        d.panel((l, t, width, height), PANEL, LINE);
        let name = if scene {
            format!("Gravity {}", SLOTS[i])
        } else {
            ui.destination_name(i).to_string()
        };
        ui.title(
            d,
            x,
            y - 31.,
            &format!("{}   →   {name}", SOURCES[s]),
            14.,
            ink,
        );
        quiet(d, self.close_button(), "Done", ink, false);
        let design = ui.controls.design.read();
        let mode = if scene {
            design.scene[s][i]
        } else {
            design.map(s, i)
        };
        d.text_right(
            x + w - 78.,
            y - 31.,
            if self.full {
                "32 custom mappings in use"
            } else {
                MAPS.get(mode as usize).copied().unwrap_or("Custom")
            },
            12.,
            if self.full { paint::ROSE } else { MUTED },
        );
        plots::grid(d, self.plot, 16);
        d.line(x, y + h, x + w, y, LINE, 1.3);
        let points: [_; 257] = std::array::from_fn(|j| {
            let t = j as f32 / 256.;
            (x + w * t, y + h * (1. - design.responses.map(mode, t)))
        });
        d.area(&points, y + h, tint(ink, 0.09));
        d.poly(&points, ink, 1.8);
        for &(px, py) in points.iter().step_by(16) {
            d.circle(
                px,
                py,
                4.,
                if d.is_hovered((px - 7., py - 7., 14., 14.)) {
                    TEXT
                } else {
                    ink
                },
                true,
            );
        }
    }

    fn draw_to(&mut self, ui: &Surface, x: f32, y: f32) -> bool {
        let (l, t, w, h) = self.plot;
        let next = (
            crate::studio::pick((x - l) / w, 17),
            ((1. - (y - t) / h).clamp(0., 1.) * 255.).round() as u8,
        );
        let prev = self.last.unwrap_or(next);
        let (s, i, scene) = routing::parts(self.key);
        let mut design = ui.controls.design.write();
        let Some(id) = design.custom(s, i, scene) else {
            self.full = true;
            return false;
        };
        let row = &mut design.responses.0[id];
        // Fast drags can jump over several handles between events.
        let start = prev.0.min(next.0);
        let end = prev.0.max(next.0);
        for (n, point) in row.iter_mut().enumerate().take(end + 1).skip(start) {
            let u = if start == end {
                1.
            } else {
                n.abs_diff(prev.0) as f32 / (end - start) as f32
            };
            *point = (prev.1 as f32 + (next.1 as f32 - prev.1 as f32) * u).round() as u8;
        }
        self.last = Some(next);
        self.full = false;
        true
    }
}

impl Surface {
    pub(super) fn response_input(
        &mut self,
        cx: &mut EventContext,
        e: &WindowEvent,
        x: f32,
        y: f32,
    ) {
        let mut editor = self.response.take().unwrap();
        let dismiss = self.state(Hit::Response(editor.key)).blocked()
            || matches!(
                e,
                WindowEvent::FocusOut | WindowEvent::KeyDown(Code::Escape, _)
            );
        if editor.last.is_some()
            && (dismiss || matches!(e, WindowEvent::MouseUp(MouseButton::Left)))
        {
            editor.last = None;
            cx.release();
            self.bank_edited(cx);
            self.history.commit();
        }
        if dismiss {
            return;
        }
        match e {
            WindowEvent::MouseDown(MouseButton::Left) if editor.last.is_none() => {
                if !point_in_rect(x, y, editor.panel())
                    || point_in_rect(x, y, editor.close_button())
                {
                    return;
                }
                if point_in_rect(x, y, editor.plot) {
                    self.history.staged =
                        Some(Box::new(crate::program::Program::capture(&self.controls)));
                    if editor.draw_to(self, x, y) {
                        cx.capture();
                    } else {
                        self.history.staged = None;
                    }
                }
            }
            WindowEvent::MouseMove(..) => {
                self.hover = Some((x, y));
                if editor.last.is_some() {
                    editor.draw_to(self, x, y);
                }
            }
            WindowEvent::KeyDown(Code::Enter | Code::NumpadEnter, _) if editor.last.is_none() => {
                return
            }
            _ => (),
        }
        self.response = Some(editor);
    }
}
