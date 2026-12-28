//! The popup uses the same host parameters as the moving pickups in the action views.
use super::{Instrument, PianoView, Rect, Target};
use crate::params::PianoType;
use crate::regulation::{adjustments, param, Adjustment};
use nih_plug::prelude::Param;
use pleasant_ui::{
    draw::Draw,
    point_in_rect,
    theme::{LINE, MUTED, PANEL, TEAL},
};

pub(super) const BUTTON: Rect = (746., 452., 194., 30.);
const WIDTH: f32 = super::studio::CARD.2;
const ROW: f32 = 39.;

pub(super) fn panel(model: Instrument) -> Rect {
    let h = 12. + ROW * adjustments(model).len() as f32;
    (
        BUTTON.0 + (BUTTON.2 - WIDTH) * 0.5,
        BUTTON.1 - h - 5.,
        WIDTH,
        h,
    )
}

pub(super) fn row(model: Instrument, control: Adjustment) -> Rect {
    let slot = adjustments(model)
        .iter()
        .position(|&p| p == control)
        .unwrap();
    let (x, y, w, _) = panel(model);
    (x + 6., y + 6. + slot as f32 * ROW, w - 12., ROW)
}

pub(super) fn slider_value(model: Instrument, control: Adjustment, x: f32) -> f32 {
    super::slider_position(x, row(model, control), 6.)
}

impl PianoView {
    pub(super) fn regulation_hit(&self, model: Instrument, x: f32, y: f32) -> Option<Target> {
        if point_in_rect(x, y, BUTTON) {
            return Some(Target::PickupMenu);
        }
        adjustments(model)
            .iter()
            .find(|&&control| point_in_rect(x, y, row(model, control)))
            .map(|&control| Target::PickupSetting(model, control))
    }
    pub(super) fn paint_regulation(&self, d: &mut Draw, model: Instrument) {
        let area = panel(model);
        d.panel(area, PANEL, LINE);
        for &control in adjustments(model) {
            let p = param(&self.params, model, control);
            let n = p.unmodulated_normalized_value();
            d.horizontal_slider(
                row(model, control),
                control.label(model),
                &p.normalized_value_to_string(n, true),
                n,
                TEAL,
            );
        }
    }
    pub(super) fn paint_pickup_button(&self, d: &mut Draw, model: Instrument) {
        if model == Instrument::Piano(PianoType::Grand) {
            d.text_centered(
                BUTTON.0 + BUTTON.2 / 2.,
                BUTTON.1 + 19.,
                "Bonded piezos",
                12.,
                MUTED,
            );
        } else {
            d.button(BUTTON, "Pickups", self.regulation_open, TEAL);
            let x = BUTTON.0 + BUTTON.2 - 16.;
            d.poly(&[(x - 4., 469.), (x, 465.), (x + 4., 469.)], MUTED, 1.4);
        }
    }
}
