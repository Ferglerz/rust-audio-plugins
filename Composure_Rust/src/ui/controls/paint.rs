//! Parameter control painting helpers (knobs, switches, activity arcs, harmonic icon buttons).
use super::{appearance::painter, display::UiDisplay, layout::*, EditorData};
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg::Color;
use nih_plug_vizia::widgets::param_base::ParamWidgetBase;
use pleasant_ui::{Draw, GOLD, LINE, MUTED, TEAL};

#[derive(Clone, Copy)]
pub enum Control {
    Knob,
    Switch,
}

pub(in crate::ui) fn harmonic_control_inactive(
    params: &crate::params::ComposureParams,
    name: &str,
) -> bool {
    matches!(
        name,
        "Harmonic Type" | "Drive" | "Harmonic Mix" | "Even" | "Odd"
    ) && (!params.harmonics_on.value()
        || (name != "Harmonic Mix" && params.harmonic_mix.value() == 0.0))
}

pub(in crate::ui) fn program_control_inactive(
    params: &crate::params::ComposureParams,
    name: &str,
) -> bool {
    let is_prog = matches!(
        name,
        "Input Threshold"
            | "Gain Threshold"
            | "Input Slew Rate"
            | "Input Dep"
            | "GR Dep"
            | "Input Rate"
    );
    !params.program_on.value() && is_prog
}

/// Draw a parameter control using the supported interface.
pub fn draw_control(
    cx: &mut DrawContext,
    canvas: &mut Canvas,
    param: &ParamWidgetBase,
    control: Control,
    norm: f32,
) {
    let b = cx.bounds();
    let scale = cx.scale_factor();
    let w = b.w / scale;
    let h = b.h / scale;
    let mut d = painter(cx, canvas, w);
    let value = param.normalized_value_to_string(param.modulated_normalized_value(), true);
    let harmonic_bypassed = harmonic_control_inactive(&EditorData::params.get(cx), param.name());
    let program_bypassed = program_control_inactive(&EditorData::params.get(cx), param.name());
    let inactive = harmonic_bypassed || program_bypassed;
    match control {
        Control::Knob => {
            let layout =
                pleasant_ui::draw::KnobLayout::new((0.0, 0.0, w, h)).with_text_sizes(13.0, 15.0);
            let accent = if param.name() == "Drive" {
                let t = norm.clamp(0.0, 1.0).powf(1.6);
                let burnt = Color::rgb(190, 66, 37);
                Color {
                    r: GOLD.r + (burnt.r - GOLD.r) * t,
                    g: GOLD.g + (burnt.g - GOLD.g) * t,
                    b: GOLD.b + (burnt.b - GOLD.b) * t,
                    a: GOLD.a,
                }
            } else {
                GOLD
            };
            let is_prog_knob = matches!(
                param.name(),
                "Input Threshold"
                    | "Gain Threshold"
                    | "Input Slew Rate"
                    | "Input Rate"
                    | "Input Dep"
                    | "GR Dep"
            );
            if is_prog_knob {
                d.knob_with_layout_bipolar(
                    &layout,
                    short_name(param.name()),
                    &value,
                    norm,
                    if inactive {
                        MUTED
                    } else if norm >= 0.5 {
                        TEAL
                    } else {
                        GOLD
                    },
                    inactive,
                );
            } else {
                d.knob_with_layout(
                    &layout,
                    short_name(param.name()),
                    &value,
                    norm,
                    accent,
                    inactive,
                );
            }
        }
        Control::Switch => {
            let value = match value.as_str() {
                "Transformer" => "Xformer",
                other => other,
            };
            if param.name() == "Harmonic Type" {
                let accent = if harmonic_bypassed {
                    MUTED
                } else if norm < 0.5 {
                    GOLD
                } else {
                    TEAL
                };
                harmonic_button(&mut d, w, h, &value.to_uppercase(), norm >= 0.5, accent);
            } else if param.name() == "Mid/Side" {
                button_tinted(
                    &mut d,
                    (0.0, 0.0, w, h),
                    if norm > 0.0 { "M/S" } else { "L/R" },
                    true,
                    if norm > 0.0 { GOLD } else { TEAL },
                );
            } else if matches!(param.name(), "Adaptive" | "Transient Preservation") {
                button(
                    &mut d,
                    (0.0, 0.0, w, h),
                    &param.name().to_uppercase(),
                    norm > 0.0,
                    TEAL,
                );
            } else if param.name() == "Detection Mode" {
                button_tinted(
                    &mut d,
                    (0.0, 0.0, w, h),
                    &value.to_uppercase(),
                    true,
                    if norm > 0.0 { GOLD } else { TEAL },
                );
            } else {
                d.text_centered(w * 0.5, 14.0, short_name(param.name()), 13.0, MUTED);
                button(
                    &mut d,
                    (0.0, 24.0, w, (h - 30.0).max(24.0)),
                    &value.to_uppercase(),
                    norm > 0.0,
                    TEAL,
                );
            }
        }
    }
}

fn knob_arc(
    d: &mut Draw,
    layout: &pleasant_ui::draw::KnobLayout,
    radius: f32,
    start: f32,
    sweep: f32,
    color: Color,
    width: f32,
) {
    if sweep.abs() < 0.001 {
        return;
    }
    let points: [(f32, f32); 49] = std::array::from_fn(|i| {
        let angle = start + sweep * i as f32 / 48.0;
        (
            layout.cx + radius * angle.cos(),
            layout.cy + radius * angle.sin(),
        )
    });
    d.poly(&points, color, width);
}

pub(in crate::ui) fn draw_knob_activity(
    cx: &DrawContext,
    canvas: &mut Canvas,
    name: &str,
    display: &UiDisplay,
) {
    use std::sync::atomic::Ordering;
    let params = EditorData::params.get(cx);
    let activity = match name {
        "Input Slew Rate" | "Input Rate"
            if params.input_rate_amount.value() != 0.0 && params.program_on.value() =>
        {
            display.input_rate_activity.load(Ordering::Relaxed)
        }
        "Input Threshold" | "Input Dep" if params.program_input_enabled() => {
            display.input_dependence_activity.load(Ordering::Relaxed)
        }
        "Gain Threshold" | "GR Dep" if params.program_gr_enabled() => {
            display.gr_dependence_activity.load(Ordering::Relaxed)
        }
        _ => return,
    };
    let w = cx.bounds().w / cx.scale_factor();
    let h = cx.bounds().h / cx.scale_factor();
    let layout = pleasant_ui::draw::KnobLayout::new((0.0, 0.0, w, h)).with_text_sizes(13.0, 15.0);
    let mut d = painter(cx, canvas, w);
    let start = 135.0_f32.to_radians();
    let sweep = 270.0_f32.to_radians();
    let color = if activity >= 0.0 { TEAL } else { GOLD };
    knob_arc(
        &mut d,
        &layout,
        layout.radius + 5.0,
        start,
        sweep,
        Color { a: 0.3, ..LINE },
        2.5,
    );
    // One octave (2x speed) fills two thirds of the corresponding half-ring.
    let amount = activity.abs() / (activity.abs() + 0.5);
    let origin = start + sweep * 0.5;
    let extent = sweep * 0.5 * amount * activity.signum();
    knob_arc(
        &mut d,
        &layout,
        layout.radius + 5.0,
        origin,
        extent,
        color,
        3.0,
    );
}

pub(in crate::ui) fn draw_knob_guide(
    cx: &DrawContext,
    canvas: &mut Canvas,
    name: &str,
    norm: f32,
    hovered: bool,
) {
    if name != "Harmonic Mix" || norm > 0.005 {
        return;
    }
    let params = EditorData::params.get(cx);
    if !params.harmonics_on.value() {
        return;
    }
    let scale = cx.scale_factor();
    let mouse_x = cx.mouse().cursorx / scale;
    let mouse_y = cx.mouse().cursory / scale;
    let module_hovered = mouse_x >= HARM_X
        && mouse_x <= HARM_X + HARM_W
        && mouse_y >= ENV_Y + HEADER_H
        && mouse_y <= ENV_Y + HEADER_H + HARM_H;
    if !module_hovered {
        return;
    }
    let mut color = GOLD;
    if hovered {
        color.a *= 0.5;
    }
    let w = cx.bounds().w / scale;
    let h = cx.bounds().h / scale;
    let layout = pleasant_ui::draw::KnobLayout::new((0.0, 0.0, w, h)).with_text_sizes(13.0, 15.0);
    let mut d = painter(cx, canvas, w);
    let start = 135.0_f32.to_radians();
    let sweep = 270.0_f32.to_radians();
    knob_arc(
        &mut d,
        &layout,
        layout.radius + 5.0,
        start,
        sweep,
        color,
        2.0,
    );
}

fn short_name(name: &str) -> &str {
    match name {
        "Harmonic Mix" => "Mix",
        "Input Slew Rate" | "Input Rate" => "INPUT SLEW",
        "Input Threshold" | "Input Dep" => "INPUT THRESH",
        "Gain Threshold" | "GR Dep" => "GAIN THRESH",
        "Input Offset" => "Offset",
        "Makeup Gain" => "Gain",
        "Adaptive" => "ADAPTIVE",
        "Mid/Side Mode" => "MID / SIDE",
        "Harmonic Type" => "HARMONICS",
        "Detection Mode" => "DETECTION",
        _ => name,
    }
}

pub fn value_rect(control: Control, w: f32, h: f32) -> (f32, f32, f32, f32) {
    match control {
        Control::Knob => pleasant_ui::draw::KnobLayout::new((0.0, 0.0, w, h))
            .with_text_sizes(13.0, 15.0)
            .value_rect(0.0, w),
        _ => (w - 72.0, 0.0, 72.0, 20.0),
    }
}

pub fn button(d: &mut Draw, rect: (f32, f32, f32, f32), label: &str, on: bool, color: Color) {
    d.button(rect, label, on, color);
}

pub fn button_tinted(
    d: &mut Draw,
    rect: (f32, f32, f32, f32),
    label: &str,
    on: bool,
    color: Color,
) {
    d.button_tinted(rect, label, on, color);
}

fn harmonic_button(d: &mut Draw, w: f32, h: f32, label: &str, transformer: bool, color: Color) {
    d.button_tinted((0.0, 0.0, w, h), "", true, color);
    let text_w = d.text_width(label, 13.0);
    let icon_w = 22.0;
    let gap = 8.0;
    let x = (w - icon_w - gap - text_w) * 0.5;
    let y = h * 0.5 - 12.0;
    if transformer {
        // Opposing windings with the two lines of a magnetic core between them.
        for (coil_x, direction) in [(x + 6.0, 1.0), (x + 16.0, -1.0)] {
            for winding in 0..3 {
                let cy = y + 6.0 + winding as f32 * 4.0;
                let points: [(f32, f32); 13] = std::array::from_fn(|i| {
                    let angle = std::f32::consts::PI * i as f32 / 12.0;
                    (
                        coil_x + direction * 2.5 * angle.sin(),
                        cy - 2.0 * angle.cos(),
                    )
                });
                d.poly(&points, color, 1.4);
            }
            let outer_x = coil_x - direction * 5.0;
            d.poly(
                &[(outer_x, y + 2.0), (coil_x, y + 2.0), (coil_x, y + 4.0)],
                color,
                1.4,
            );
            d.poly(
                &[(coil_x, y + 16.0), (coil_x, y + 18.0), (outer_x, y + 18.0)],
                color,
                1.4,
            );
        }
        d.line(x + 10.0, y + 3.0, x + 10.0, y + 19.0, color, 1.2);
        d.line(x + 12.0, y + 3.0, x + 12.0, y + 19.0, color, 1.2);
    } else {
        // Glass dome, base, pins, and the heater inside the vacuum tube.
        let mut glass = [(0.0, 0.0); 21];
        glass[0] = (x + 4.0, y + 19.0);
        glass[1] = (x + 4.0, y + 8.0);
        for i in 0..=16 {
            let angle = std::f32::consts::PI * i as f32 / 16.0;
            glass[2 + i] = (x + 11.0 - 7.0 * angle.cos(), y + 8.0 - 7.0 * angle.sin());
        }
        glass[19] = (x + 18.0, y + 19.0);
        glass[20] = (x + 4.0, y + 19.0);
        d.poly(&glass, color, 1.4);
        d.line(x + 4.0, y + 21.0, x + 18.0, y + 21.0, color, 1.4);
        for pin in [7.0, 11.0, 15.0] {
            d.line(x + pin, y + 21.0, x + pin, y + 24.0, color, 1.4);
        }
        d.line(x + 7.0, y + 9.0, x + 15.0, y + 9.0, color, 1.4);
        d.poly(
            &[
                (x + 8.0, y + 17.0),
                (x + 8.0, y + 13.0),
                (x + 11.0, y + 16.0),
                (x + 14.0, y + 13.0),
                (x + 14.0, y + 17.0),
            ],
            color,
            1.2,
        );
    }
    d.with_label_font(|d| d.text(x + icon_w + gap, h * 0.5 + 4.5, label, 13.0, color));
}
