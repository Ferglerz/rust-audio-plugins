//! Module frames and control positions for the Composure editor.
use super::theme;

/// Title band above the plugin modules.
pub const HEADER_H: f32 = 56.0;

/// Shared module chrome with 24px bypass and a readable 15px title (following Damian Channel Strip).
pub const MODULE_HEADER_H: f32 = 44.0;
pub const MODULE_HEADER_CTRL: f32 = 24.0;
pub const MODULE_TITLE_SIZE: f32 = 15.0;
pub const MODULE_GAP: f32 = 12.0;
pub const MODULE_MARGIN: f32 = 16.0;

/// Widget-space frames. Screen y is `widget_y + HEADER_H`.
pub const ENV_X: f32 = MODULE_MARGIN;
pub const ENV_Y: f32 = 12.0;
pub const ENV_W: f32 = 381.0;
pub const PLEASANT_EDITOR_WIDTH: u32 = 1449;
pub const WINDOW_BUTTONS: (pleasant_ui::layout::Rect, pleasant_ui::layout::Rect) =
    pleasant_ui::layout::window_buttons(PLEASANT_EDITOR_WIDTH as f32 - 24., 14., 108., 28.);
pub const HARM_W: f32 = 168.0;
pub const HARMONIC_BUTTON_W: f32 = 120.0;
pub const HARMONIC_KNOB_W: f32 = 74.0;
pub const HARMONIC_KNOB_H: f32 = 112.0;
pub const HARM_X: f32 = PLEASANT_EDITOR_WIDTH as f32 - MODULE_MARGIN - HARM_W;
pub const TRANS_X: f32 = ENV_X + ENV_W + MODULE_GAP;
pub const TRANS_W: f32 = HARM_X - MODULE_GAP - TRANS_X;
pub const MID_H: f32 = SIDE_H;
pub const OUTPUT_H: f32 = MODULE_HEADER_H + 8.0 + theme::KNOB_SIZE + 12.0 + 28.0 + 12.0;
pub const GAIN_KNOB_SIZE: f32 = OUTPUT_H - MODULE_HEADER_H - 16.0;
pub const MS_BUTTON_W: f32 = 52.0;
pub const HARM_H: f32 = SIDE_H - MODULE_GAP - OUTPUT_H;
pub const OUTPUT_Y: f32 = ENV_Y + HARM_H + MODULE_GAP;
pub const DETECTION_BUTTON_W: f32 = 100.0;
pub const SC_EQ_BUTTON_W: f32 = 120.0;
pub const ADAPTIVE_GAP: f32 = 16.0;
pub const ADAPTIVE_BUTTON_H: f32 = 28.0;
pub const STRENGTH_KNOB_SIZE: f32 = theme::KNOB_SIZE;
// Keep its top and horizontal center, extending the value to the button text center.
// Knob values sit 12 px above the slot bottom; 15 px text has a 5.25 px baseline offset.
pub const STRENGTH_KNOB_H: f32 =
    theme::KNOB_SIZE + ADAPTIVE_GAP + ADAPTIVE_BUTTON_H * 0.5 + 12.0 + 5.25;
pub const ENVELOPE_GRAPH_X: f32 = ENV_X + 10.0;
pub const ENVELOPE_GRAPH_Y: f32 = ENV_Y + MODULE_HEADER_H + 8.0;
pub const ENVELOPE_GRAPH_W: f32 = ENV_W - 20.0;
pub const ENVELOPE_GRAPH_H: f32 = 240.0;
pub const PRESERVATION_W: f32 = 180.0;
pub const PRESERVATION_RECT: (f32, f32, f32, f32) = (
    ENVELOPE_GRAPH_X + ENVELOPE_GRAPH_W - 12.0 - PRESERVATION_W,
    ENVELOPE_GRAPH_Y + 8.0,
    PRESERVATION_W,
    30.0,
);
pub const QUALITY_RECT: (f32, f32, f32, f32) = (HARM_X + 10.0, 359.0, HARM_W - 20.0, 56.0);
pub const ENVELOPE_CONTROLS_Y: f32 = ENVELOPE_GRAPH_Y + ENVELOPE_GRAPH_H + 12.0;
pub const ENVELOPE_H: f32 = 469.0;
pub const PROG_Y: f32 = ENV_Y + ENVELOPE_H + MODULE_GAP;
pub const PROG_H: f32 = 175.0;
pub const PROG_KNOB_Y: f32 = PROG_Y + MODULE_HEADER_H + 10.0;
pub const SIDE_H: f32 = ENVELOPE_H + MODULE_GAP + PROG_H; // 656.0
pub const PLEASANT_EDITOR_HEIGHT: u32 =
    (HEADER_H + ENV_Y + SIDE_H + pleasant_ui::draw::TOOLTIP_HEIGHT) as u32;

/// Square graph fills the transfer module while reserving the axis and meter gutters.
pub const PLEASANT_GRAPH_X: f32 = TRANS_X + 46.0;
// Reserve the axis gutter, meter handles, and readouts; use the rest for the graph.
pub const PLEASANT_GRAPH_SIZE: f32 = TRANS_W - 46.0 - 12.0 - PLEASANT_METERS_W - 12.0;
pub const PLEASANT_GRAPH_Y: f32 = ENV_Y + 44.0;
pub const PLEASANT_METER_HEIGHT: f32 = SIDE_H - (PLEASANT_GRAPH_Y - ENV_Y) - 12.0;
pub const PLEASANT_METER_W: f32 = 44.0;
pub const PLEASANT_METER_GAP: f32 = 16.0;
pub const PLEASANT_METER_INSET: f32 = 7.0;
pub const PLEASANT_METERS_W: f32 =
    3.0 * PLEASANT_METER_W + 2.0 * (PLEASANT_METER_INSET + PLEASANT_METER_GAP);

pub fn meter_x() -> (f32, f32) {
    let x = PLEASANT_GRAPH_X + PLEASANT_GRAPH_SIZE + 12.0;
    (x, x + PLEASANT_METER_W + PLEASANT_METER_GAP)
}
pub fn graph_x() -> f32 {
    PLEASANT_GRAPH_X
}
pub fn graph_y() -> f32 {
    PLEASANT_GRAPH_Y
}
pub fn graph_size() -> f32 {
    PLEASANT_GRAPH_SIZE
}
pub fn editor_width() -> u32 {
    PLEASANT_EDITOR_WIDTH
}
pub fn editor_height() -> u32 {
    PLEASANT_EDITOR_HEIGHT
}
pub fn content_offset() -> f32 {
    HEADER_H
}

#[derive(Debug, Clone, Copy)]
pub struct ControlLayout {
    pub input_dependence_knob: (f32, f32, f32),
    pub detection_btn: (f32, f32),
    pub harmonic_type_switch: (f32, f32),
    pub harmonic_drive: (f32, f32),
    pub harmonic_mix: (f32, f32),
    pub harmonic_even: (f32, f32),
    pub harmonic_odd: (f32, f32),
    pub makeup_knob: (f32, f32),
    pub strength_knob: (f32, f32),
    pub ms_switch: (f32, f32),
    pub norm_switch: (f32, f32),
    pub rms_knob: (f32, f32),
    pub offset_knob: (f32, f32),
}

impl ControlLayout {
    pub fn pleasant() -> Self {
        let env_x = ENV_X;
        let env_controls_y = ENVELOPE_CONTROLS_Y;
        let prog_knob_y = PROG_KNOB_Y;
        let harm_cx = HARM_X + HARM_W * 0.5;
        let makeup_knob = (
            harm_cx - GAIN_KNOB_SIZE * 0.5,
            OUTPUT_Y + MODULE_HEADER_H + 8.0,
        );
        let quad_left = HARM_X + 10.0;
        let quad_right = HARM_X + HARM_W - 10.0 - HARMONIC_KNOB_W;
        Self {
            input_dependence_knob: (ENV_X + 14.0, prog_knob_y, theme::KNOB_SIZE),
            detection_btn: (
                ENV_X + ENV_W - 10.0 - DETECTION_BUTTON_W,
                env_controls_y + theme::KNOB_SIZE + ADAPTIVE_GAP,
            ),
            harmonic_type_switch: (harm_cx - HARMONIC_BUTTON_W * 0.5, 55.0),
            harmonic_drive: (quad_left, 110.0),
            harmonic_mix: (quad_right, 110.0),
            harmonic_even: (quad_left, 240.0),
            harmonic_odd: (quad_right, 240.0),
            makeup_knob,
            strength_knob: (
                ENV_X + (ENV_W - STRENGTH_KNOB_SIZE) * 0.5,
                env_controls_y,
            ),
            ms_switch: (
                HARM_X + HARM_W - 10.0 - MS_BUTTON_W,
                OUTPUT_Y + (MODULE_HEADER_H - 28.0) * 0.5,
            ),
            norm_switch: (
                env_x + (theme::KNOB_SIZE - theme::SWITCH_SLOT_W) * 0.5,
                env_controls_y + theme::KNOB_SIZE + ADAPTIVE_GAP,
            ),
            rms_knob: (env_x, env_controls_y),
            offset_knob: (ENV_X + ENV_W - theme::KNOB_SIZE, env_controls_y),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn envelope_program_and_bottom_controls_do_not_overlap() {
        let l = ControlLayout::pleasant();
        let program_y = l.input_dependence_knob.1;
        let rects = [
            (
                l.offset_knob.0,
                l.offset_knob.1,
                theme::KNOB_SIZE,
                theme::KNOB_SIZE,
            ),
            (
                l.input_dependence_knob.0,
                program_y,
                theme::KNOB_SIZE,
                theme::KNOB_SIZE,
            ),
            (ENV_X + 136.0, program_y, theme::KNOB_SIZE, theme::KNOB_SIZE),
            (ENV_X + 258.0, program_y, theme::KNOB_SIZE, theme::KNOB_SIZE),
            (
                l.rms_knob.0,
                l.rms_knob.1,
                theme::KNOB_SIZE,
                theme::KNOB_SIZE,
            ),
            (
                l.norm_switch.0,
                l.norm_switch.1,
                theme::SWITCH_SLOT_W,
                ADAPTIVE_BUTTON_H,
            ),
            (
                l.detection_btn.0,
                l.detection_btn.1,
                DETECTION_BUTTON_W,
                28.0,
            ),
            (
                l.strength_knob.0,
                l.strength_knob.1,
                STRENGTH_KNOB_SIZE,
                STRENGTH_KNOB_H,
            ),
        ];
        for (i, &(x, y, w, h)) in rects.iter().enumerate() {
            assert!(x >= ENV_X && x + w <= ENV_X + ENV_W);
            assert!(y >= ENVELOPE_GRAPH_Y + ENVELOPE_GRAPH_H);
            assert!(y + h <= ENV_Y + SIDE_H - 10.0);
            for &(ox, oy, ow, oh) in &rects[i + 1..] {
                assert!(
                    x + w <= ox || ox + ow <= x || y + h <= oy || oy + oh <= y,
                    "controls {i} and ({ox}, {oy}) overlap"
                );
            }
        }
        assert_eq!(l.rms_knob.1, l.strength_knob.1);
        assert_eq!(
            l.strength_knob.0 + STRENGTH_KNOB_SIZE * 0.5,
            ENV_X + ENV_W * 0.5
        );
        assert!(PLEASANT_GRAPH_Y + PLEASANT_GRAPH_SIZE <= ENV_Y + SIDE_H - 12.0);
        assert_eq!(
            PLEASANT_GRAPH_Y + PLEASANT_METER_HEIGHT,
            ENV_Y + SIDE_H - 12.0
        );
        assert_eq!(l.offset_knob.1, l.rms_knob.1);
        assert_eq!(
            l.offset_knob.0 + theme::KNOB_SIZE * 0.5
                - (l.strength_knob.0 + STRENGTH_KNOB_SIZE * 0.5),
            l.strength_knob.0 + STRENGTH_KNOB_SIZE * 0.5 - (l.rms_knob.0 + theme::KNOB_SIZE * 0.5)
        );
        let strength = pleasant_ui::draw::KnobLayout::new((
            l.strength_knob.0,
            l.strength_knob.1,
            STRENGTH_KNOB_SIZE,
            STRENGTH_KNOB_H,
        ))
        .with_text_sizes(13.0, 15.0);
        let readout_center = strength.value_y - strength.value_size * 0.35;
        for button_y in [l.norm_switch.1, l.detection_btn.1] {
            assert!((readout_center - button_y - 14.0).abs() < 0.1);
        }
        let standard =
            pleasant_ui::draw::KnobLayout::new((0.0, 0.0, theme::KNOB_SIZE, theme::KNOB_SIZE))
                .with_text_sizes(13.0, 15.0);
        assert!(strength.radius > standard.radius);
        assert!(l.strength_knob.1 + STRENGTH_KNOB_H <= ENV_Y + ENVELOPE_H);
    }
}
