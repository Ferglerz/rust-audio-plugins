//! Editor backdrop, module chrome, bypass switches, and appearance selector.
use super::{
    appearance::{painter, store, ToggleAppearance},
    layout::*,
    EditorData,
};
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg::Color;
use nih_plug_vizia::widgets::param_base::ParamWidgetBase;
use pleasant_ui::{Draw, BG, GOLD, LINE, MUTED, PANEL, TEAL, TEXT};

pub struct Background {
    was_in_harmonics: bool,
}

impl Background {
    pub fn new(cx: &mut Context) -> Handle<'_, Self> {
        Self {
            was_in_harmonics: false,
        }
        .build(cx, |_| {})
    }
}

impl View for Background {
    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window_event, _| {
            if matches!(
                window_event,
                WindowEvent::MouseMove(..) | WindowEvent::MouseEnter | WindowEvent::MouseLeave
            ) {
                let scale = cx.scale_factor();
                let mouse_x = cx.mouse().cursorx / scale;
                let mouse_y = cx.mouse().cursory / scale;
                let in_harmonics = mouse_x >= HARM_X
                    && mouse_x <= HARM_X + HARM_W
                    && mouse_y >= ENV_Y + HEADER_H
                    && mouse_y <= ENV_Y + HEADER_H + HARM_H;
                if in_harmonics != self.was_in_harmonics {
                    self.was_in_harmonics = in_harmonics;
                    cx.needs_redraw();
                }
            }
        });
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let width = cx.bounds().w / cx.scale_factor();
        let height = cx.bounds().h / cx.scale_factor();
        let mut d = painter(cx, canvas, width);
        d.square_rect(0.0, 0.0, width, height, BG);
        d.square_rect(0.0, 0.0, width, HEADER_H, PANEL);
        d.line(24.0, HEADER_H, width - 24.0, HEADER_H, LINE, 1.0);
        d.text(30.0, 40.0, "COMPOSURE", 24.0, GOLD);

        let y = ENV_Y + HEADER_H;
        let expansion =
            super::graph_pages::GraphPages::progress.get(cx) * super::graph_pages::EXPANSION_W;
        let params = EditorData::params.get(cx);
        let modules = [
            (ENV_X, y, ENV_W + expansion, SIDE_H, "ENVELOPE", false),
            (TRANS_X + expansion, y, TRANS_W - expansion, MID_H, "", false),
            (
                HARM_X,
                y,
                HARM_W,
                HARM_H,
                "HARMONICS",
                !params.harmonics_on.value() || params.harmonic_mix.value() == 0.0,
            ),
            (
                HARM_X,
                OUTPUT_Y + HEADER_H,
                HARM_W,
                OUTPUT_H,
                "OUTPUT",
                false,
            ),
        ];
        for (x, y, w, h, title, bypassed) in modules {
            draw_module(&mut d, x, y, w, h, title, bypassed);
        }
        // The program controls belong to the envelope surface, without a second frame.
        let title_y = PROG_Y + HEADER_H + MODULE_HEADER_H * 0.5 + MODULE_TITLE_SIZE * 0.35;
        d.with_label_font(|d| {
            d.text(
                ENV_X + 10.0 + MODULE_HEADER_CTRL + 6.0,
                title_y,
                "PROGRAM DEPENDENCE",
                MODULE_TITLE_SIZE,
                if params.program_on.value() {
                    TEXT
                } else {
                    MUTED
                },
            );
        });
    }
}

fn draw_module(d: &mut Draw, x: f32, y: f32, w: f32, h: f32, title: &str, bypassed: bool) {
    const INSET: f32 = 10.0;
    d.panel((x, y, w, h), PANEL, LINE);
    if title.is_empty() {
        return;
    }
    let size = MODULE_TITLE_SIZE;
    let mid = y + MODULE_HEADER_H * 0.5;
    let title_x = if title == "HARMONICS" || title == "PROGRAM DEPENDENCE" {
        x + INSET + MODULE_HEADER_CTRL + 6.0
    } else {
        x + INSET
    };
    d.with_label_font(|d| {
        d.text(
            title_x,
            mid + size * 0.35,
            title,
            size,
            if bypassed { MUTED } else { TEXT },
        );
    });
}

struct ModuleBypass {
    param: ParamWidgetBase,
    accent: Color,
}

impl View for ModuleBypass {
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let mut d = painter(cx, canvas, MODULE_HEADER_CTRL);
        d.bypass_button_static(
            (0.0, 0.0, MODULE_HEADER_CTRL, MODULE_HEADER_CTRL),
            self.param.modulated_normalized_value() < 0.5,
            self.accent,
        );
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window_event, meta| {
            if matches!(window_event, WindowEvent::MouseDown(MouseButton::Left)) {
                super::param_widget_ext::toggle_bool_param(cx, &self.param);
                cx.needs_redraw();
                meta.consume();
            }
        });
    }
}

pub fn build_program_bypass(cx: &mut Context) {
    ModuleBypass {
        param: ParamWidgetBase::new(cx, EditorData::params, |p| &p.program_on),
        accent: TEAL,
    }
    .build(cx, |_| {})
    .position_type(PositionType::SelfDirected)
    .left(Pixels(ENV_X + 10.0))
    .top(Pixels(
        PROG_Y + (MODULE_HEADER_H - MODULE_HEADER_CTRL) * 0.5,
    ))
    .width(Pixels(MODULE_HEADER_CTRL))
    .height(Pixels(MODULE_HEADER_CTRL));
}

pub fn build_harmonics_bypass(cx: &mut Context) {
    ModuleBypass {
        param: ParamWidgetBase::new(cx, EditorData::params, |p| &p.harmonics_on),
        accent: GOLD,
    }
    .build(cx, |_| {})
    .position_type(PositionType::SelfDirected)
    .left(Pixels(HARM_X + 10.0))
    .top(Pixels(ENV_Y + (MODULE_HEADER_H - MODULE_HEADER_CTRL) * 0.5))
    .width(Pixels(MODULE_HEADER_CTRL))
    .height(Pixels(MODULE_HEADER_CTRL));
}

struct AppearanceSelector(bool);

impl View for AppearanceSelector {
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let _ = EditorData::appearance.get(cx);
        let width = if self.0 { WINDOW_BUTTONS.1.2 } else { WINDOW_BUTTONS.0.2 };
        let mut d = painter(cx, canvas, width);
        if self.0 {
            d.fullscreen_button((0., 0., width, 28.), &EditorData::params.get(cx).editor_state);
        } else {
            d.appearance_button((0., 0., width, 28.), store().label());
        }
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window_event, meta| {
            if matches!(window_event, WindowEvent::MouseDown(MouseButton::Left)) {
                if self.0 {
                    EditorData::params.get(cx).editor_state.toggle_fullscreen();
                } else {
                    cx.emit(ToggleAppearance);
                }
                meta.consume();
            }
        });
    }
}

pub fn build_selector(cx: &mut Context) {
    for (fullscreen, (x, y, w, h)) in [(false, WINDOW_BUTTONS.0), (true, WINDOW_BUTTONS.1)] {
        AppearanceSelector(fullscreen)
            .build(cx, |_| {})
            .z_index(10)
            .position_type(PositionType::SelfDirected)
            .left(Pixels(x))
            .top(Pixels(y))
            .width(Pixels(w))
            .height(Pixels(h));
    }
}
