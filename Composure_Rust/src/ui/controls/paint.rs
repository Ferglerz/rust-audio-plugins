//! Parameter control painting helpers (knobs, switches, activity arcs, harmonic icon buttons).
use super::{
    appearance::painter,
    display::{ProgramFocus, UiDisplay},
    draw_helpers::gr_vg_color,
    layout::*,
    EditorData,
};
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg::{Color, LineCap, Paint, Path};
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

pub(in crate::ui) fn program_focus_for_name(name: &str) -> Option<ProgramFocus> {
    match name {
        "Input Threshold" | "Input Dep" => Some(ProgramFocus::InputThresh),
        "Gain Threshold" | "GR Dep" => Some(ProgramFocus::GainThresh),
        "Input Slew Rate" | "Input Rate" => Some(ProgramFocus::InputSlew),
        _ => None,
    }
}

fn draw_gradient_vertical_arrow(
    d: &mut Draw,
    x: f32,
    tail_y: f32,
    tip_y: f32,
    color: Color,
    alpha: f32,
) {
    let dir = (tip_y - tail_y).signum();
    let head_len = 5.6;
    let half_w = 4.2;
    let shaft_end = tip_y - dir * (head_len - 0.8);
    let sx = d.ox + (x + d.offset_x) * d.s;
    let sy0 = d.oy + tail_y * d.s;
    let sy1 = d.oy + shaft_end * d.s;

    let tip_col = d.color(Color { a: alpha, ..color });
    let tail_col = Color {
        a: tip_col.a * 0.12,
        ..tip_col
    };

    let mut shaft = Path::new();
    shaft.move_to(sx, sy0);
    shaft.line_to(sx, sy1);
    let mut paint = Paint::linear_gradient(sx, sy0, sx, sy1, tail_col, tip_col);
    paint.set_line_width(2.6 * d.s);
    paint.set_line_cap(LineCap::Round);
    d.c.stroke_path(&shaft, &paint);

    let head_base = tip_y - dir * head_len;
    d.fill_poly(
        &[
            (x, tip_y),
            (x - half_w, head_base),
            (x + half_w, head_base),
        ],
        Color { a: alpha, ..color },
    );
}

fn draw_gradient_chevrons(
    d: &mut Draw,
    x: f32,
    cy: f32,
    point_right: bool,
    color: Color,
    alpha: f32,
) {
    let dir = if point_right { 1.0 } else { -1.0 };
    // Two nested chevrons fading from tail to leading tip.
    for (offset, weight) in [(-2.8, 0.45), (2.6, 1.0)] {
        let tip_x = x + dir * offset;
        let back_x = tip_x - dir * 4.8;
        d.poly(
            &[(back_x, cy - 5.5), (tip_x, cy), (back_x, cy + 5.5)],
            Color {
                a: alpha * weight,
                ..color
            },
            2.0,
        );
    }
}

fn meter_tint(gr_sign: f32) -> Color {
    let c = gr_vg_color(gr_sign, 1.0);
    Color {
        r: c.r + (1.0 - c.r) * 0.14,
        g: c.g + (1.0 - c.g) * 0.14,
        b: c.b + (1.0 - c.b) * 0.14,
        a: 1.0,
    }
}

/// Flanking bipolar gradient cues around Program Dependence knobs linking direction and meter markers.
pub(in crate::ui) fn draw_program_knob_cues(
    cx: &DrawContext,
    canvas: &mut Canvas,
    name: &str,
    norm: f32,
    display: &UiDisplay,
) {
    let Some(kind) = program_focus_for_name(name) else {
        return;
    };
    let params = EditorData::params.get(cx);
    let inactive = !params.program_on.value();
    let focused = !inactive && display.program_focus() == kind;

    let scale = cx.scale_factor();
    let w = cx.bounds().w / scale;
    let h = cx.bounds().h / scale;
    let layout = pleasant_ui::draw::KnobLayout::new((0.0, 0.0, w, h)).with_text_sizes(13.0, 15.0);
    let mut d = painter(cx, canvas, w);

    let signed = (norm - 0.5) * 2.0;
    let mag = signed.abs();
    let (left_alpha, right_alpha) = if inactive {
        (0.20, 0.20)
    } else if mag < 0.01 {
        let a = if focused { 0.78 } else { 0.44 };
        (a, a)
    } else if signed > 0.0 {
        (
            if focused { 0.42 } else { 0.22 },
            (0.60 + 0.40 * mag).min(1.0),
        )
    } else {
        (
            (0.60 + 0.40 * mag).min(1.0),
            if focused { 0.42 } else { 0.22 },
        )
    };

    let left_col = if inactive { MUTED } else { GOLD };
    let right_col = if inactive { MUTED } else { TEAL };
    let cy = layout.cy;
    let xl = 9.0;
    let xr = w - 9.0;

    match kind {
        ProgramFocus::InputThresh => {
            let bar_col = if inactive { MUTED } else { TEAL };
            for (x, a) in [(xl, left_alpha), (xr, right_alpha)] {
                let bar_a = (a * 0.85).max(if focused { 0.65 } else { 0.30 });
                d.line(x - 5.0, cy, x + 5.0, cy, Color { a: bar_a, ..bar_col }, 2.0);
            }
            // Left (-): faster ABOVE input threshold; Right (+): faster BELOW input threshold.
            draw_gradient_vertical_arrow(&mut d, xl, cy - 2.0, cy - 19.0, left_col, left_alpha);
            draw_gradient_vertical_arrow(&mut d, xr, cy + 2.0, cy + 19.0, right_col, right_alpha);
        }
        ProgramFocus::GainThresh => {
            let cut_col = if inactive { MUTED } else { meter_tint(-1.0) };
            let boost_col = if inactive { MUTED } else { meter_tint(1.0) };
            for (x, a) in [(xl, left_alpha), (xr, right_alpha)] {
                let bar_a = (a * 0.85).max(if focused { 0.65 } else { 0.30 });
                d.line(x - 5.0, cy, x, cy, Color { a: bar_a, ..cut_col }, 2.0);
                d.line(x, cy, x + 5.0, cy, Color { a: bar_a, ..boost_col }, 2.0);
            }
            // Matches CUT meter: Left (-) faster deeper past threshold; Right (+) faster lighter above.
            draw_gradient_vertical_arrow(&mut d, xl, cy + 2.0, cy + 19.0, left_col, left_alpha);
            draw_gradient_vertical_arrow(&mut d, xr, cy - 2.0, cy - 19.0, right_col, right_alpha);
        }
        ProgramFocus::InputSlew => {
            // No meter threshold bar: horizontal gradient chevrons show slower (-) vs faster (+) on drops.
            draw_gradient_chevrons(&mut d, xl, cy, false, left_col, left_alpha);
            draw_gradient_chevrons(&mut d, xr, cy, true, right_col, right_alpha);
        }
        ProgramFocus::None => {}
    }

    if focused {
        let halo_col = if mag < 0.01 || signed >= 0.0 {
            TEAL
        } else {
            GOLD
        };
        let start = 135.0_f32.to_radians();
        let sweep = 270.0_f32.to_radians();
        knob_arc(
            &mut d,
            &layout,
            layout.radius + 8.5,
            start,
            sweep,
            Color { a: 0.48, ..halo_col },
            1.4,
        );
    }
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
