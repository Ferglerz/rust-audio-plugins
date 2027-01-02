//! Bottom hover help, drawn separately from the parameter widgets.
use super::{appearance::*, layout::ControlLayout, theme, EditorData};
use crate::params::ComposureParams;
use nih_plug_vizia::vizia::prelude::*;
use pleasant_ui::{draw::TOOLTIP_HEIGHT, point_in_rect, BG, MUTED};

struct TooltipView;

pub(super) fn build(cx: &mut Context) {
    TooltipView
        .build(cx, |cx| {
            // Observe sibling controls even when they capture pointer events.
            cx.add_listener(|_: &mut TooltipView, cx, event| {
                event.map(|event: &WindowEvent, _| {
                    if matches!(
                        event,
                        WindowEvent::MouseMove(..)
                            | WindowEvent::MouseEnter
                            | WindowEvent::MouseLeave
                    ) {
                        cx.needs_redraw();
                    }
                });
            });
        })
        .hoverable(false)
        .position_type(PositionType::SelfDirected)
        .left(Pixels(0.0))
        .top(Pixels(PLEASANT_EDITOR_HEIGHT as f32 - TOOLTIP_HEIGHT))
        .width(Pixels(PLEASANT_EDITOR_WIDTH as f32))
        .height(Pixels(TOOLTIP_HEIGHT));
}

impl View for TooltipView {
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let b = cx.bounds();
        let scale = b.w / PLEASANT_EDITOR_WIDTH as f32;
        if scale <= 0.0 {
            return;
        }
        let x = (cx.mouse().cursorx - b.x) / scale;
        let y = (cx.mouse().cursory - b.y) / scale + PLEASANT_EDITOR_HEIGHT as f32 - TOOLTIP_HEIGHT;
        let params = EditorData::params.get(cx);
        let mut d = super::appearance::painter(cx, canvas, PLEASANT_EDITOR_WIDTH as f32);
        d.square_rect(0.0, 0.0, PLEASANT_EDITOR_WIDTH as f32, TOOLTIP_HEIGHT, BG);
        d.bottom_tooltip(
            (
                32.0,
                0.0,
                PLEASANT_EDITOR_WIDTH as f32 - 64.0,
                TOOLTIP_HEIGHT,
            ),
            hover_help(x, y, &params),
            MUTED,
        );
    }
}

fn hover_help(x: f32, screen_y: f32, params: &ComposureParams) -> &'static str {
    if screen_y < HEADER_H {
        return if point_in_rect(x, screen_y, WINDOW_BUTTONS.1) {
            pleasant_ui::editor::FULLSCREEN_HELP
        } else if point_in_rect(x, screen_y, WINDOW_BUTTONS.0) {
            "Cycle Dark, Light, and Auto appearance."
        } else {
            "Hover a control for help · Drag to adjust · Click a value to type · Shift for fine adjustment"
        };
    }
    let y = screen_y - HEADER_H;
    let l = ControlLayout::pleasant();
    let standard = |pos: (f32, f32)| (pos.0, pos.1, theme::KNOB_SIZE, theme::KNOB_SIZE);
    let harmonic = |pos: (f32, f32)| (pos.0, pos.1, HARMONIC_KNOB_W, HARMONIC_KNOB_H);
    for (rect, text) in [
        (PRESERVATION_RECT, "Transient Preservation holds cuts until the delayed peak passes. Works with feedforward detection or an external sidechain."),
        (QUALITY_RECT, "Low Latency keeps the clean signal immediate. High Quality uses 4× filtering and adds 64 samples of latency."),
        (standard(l.rms_knob), "RMS: set the detector's averaging time. Drag to adjust; click the value to type."),
        ((l.strength_knob.0, l.strength_knob.1, STRENGTH_KNOB_SIZE, STRENGTH_KNOB_H), "Strength: scale the gain change produced by the transfer curve. Shift for fine adjustment."),
        (standard(l.offset_knob), "Offset: shift the input level used by the transfer curve. Click the value to type."),
        (standard((l.input_dependence_knob.0, l.input_dependence_knob.1)), "Input Thresh: modulates release around the INPUT meter marker · Right (+): faster above, slower below · Left (−): faster below · Drag the teal meter bar for threshold, shaded zone for knee."),
        (standard((ENV_X + 136.0, PROG_KNOB_Y)), "Gain Thresh: modulates release around CUT/BOOST meter markers · Right (+): faster on light GR, slower on heavy GR · Left (−): inverts · Drag meter bars for threshold, shaded zone for knee."),
        (standard((ENV_X + 258.0, PROG_KNOB_Y)), "Input Slew: modulates release when incoming level drops quickly · Right (+): faster release on drops · Left (−): slower release on drops · No meter threshold."),
        (harmonic(l.harmonic_drive), "Drive: set the amount of harmonic coloration. Enable Harmonics and raise Mix to hear it."),
        (harmonic(l.harmonic_mix), "Mix: blend the harmonic coloration with the clean signal."),
        (harmonic(l.harmonic_even), "Even: adjust the even-harmonic contribution."),
        (harmonic(l.harmonic_odd), "Odd: adjust the odd-harmonic contribution."),
        ((l.harmonic_type_switch.0, l.harmonic_type_switch.1, HARMONIC_BUTTON_W, 38.0), "Choose the harmonic circuit character."),
        ((l.makeup_knob.0, l.makeup_knob.1, GAIN_KNOB_SIZE, GAIN_KNOB_SIZE), "Gain: adjust output makeup gain. Drag to adjust; click the value to type."),
        ((l.ms_switch.0, l.ms_switch.1, MS_BUTTON_W, 28.0), "Switch between left/right and mid/side processing."),
        ((l.detection_btn.0, l.detection_btn.1, DETECTION_BUTTON_W, ADAPTIVE_BUTTON_H), "Switch the level detection mode."),
        ((l.norm_switch.0, l.norm_switch.1, theme::SWITCH_SLOT_W, 28.0), "Toggle adaptive RMS normalization."),
    ] {
        if point_in_rect(x, y, rect) { return text; }
    }
    if point_in_rect(x, y, (ENVELOPE_GRAPH_X, ENVELOPE_GRAPH_Y, ENVELOPE_GRAPH_W, ENVELOPE_GRAPH_H)) {
        let local_y = y - ENVELOPE_GRAPH_Y;
        if local_y < 42.0 {
            return "Lookahead: delays audio so compression anticipates transients · Drag to adjust · Shift for fine.";
        }
        if local_y < 128.0 {
            return "Envelope preview: shows Attack, Hold, Release curves and active Program Dependence release spread · Drag curve nodes to shape attack/release.";
        }
        if local_y < 166.0 {
            return "Attack: drag slider directly to set attack time · Click value to type · Shift for fine · Cmd+click to reset.";
        }
        if local_y < 202.0 {
            return "Hold: drag slider directly to hold peak gain change before release · Click value to type · Shift for fine · Cmd+click to reset.";
        }
        return "Release: drag slider directly to set base release time (modulated by Program Dependence when active) · Click value to type · Shift for fine · Cmd+click to reset.";
    }
    let meters_x = meter_x().0;
    if point_in_rect(x, y, (meters_x, graph_y(), PLEASANT_METERS_W, PLEASANT_METER_HEIGHT)) {
        let input_end = meters_x + PLEASANT_METER_INSET + PLEASANT_METER_W + PLEASANT_METER_GAP * 0.5;
        if x < input_end {
            return if params.program_input_enabled() {
                "INPUT meter: post-EQ detector level · Drag the teal marker to set the Input Thresh crossover · Drag the shaded zone (or Cmd+drag) to adjust knee width."
            } else {
                "INPUT meter: post-EQ detector level · Turn Input Thresh away from 0% to reveal its draggable release threshold and knee here."
            };
        }
        return if params.program_gr_enabled() {
            "CUT / BOOST meters: gain reduction and boost · Drag a marker to set its Gain Thresh crossover · Drag the shaded zone (or Cmd+drag) to adjust knee width."
        } else {
            "CUT / BOOST meters: gain reduction and boost · Turn Gain Thresh away from 0% to reveal draggable release thresholds and knees here."
        };
    }
    if point_in_rect(x, y, (TRANS_X, ENV_Y, TRANS_W, SIDE_H)) {
        return "Edit the transfer curve to shape dynamics · Ctrl/Cmd for fine adjust · Use SC EQ to edit detector filtering";
    }
    if point_in_rect(x, y, (HARM_X, ENV_Y, HARM_W, HARM_H)) {
        return "Harmonics: use the power icon to enable or bypass coloration; Mix blends it with the clean signal.";
    }
    if point_in_rect(x, y, (ENV_X, PROG_Y, ENV_W, PROG_H)) {
        return "Program Dependence: varies release speed with input level, gain reduction, or input slew · Use the power icon to bypass.";
    }
    "Hover a control for help · Drag to adjust · Click a value to type · Shift for fine adjustment"
}
