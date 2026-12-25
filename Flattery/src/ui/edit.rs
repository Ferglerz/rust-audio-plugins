use super::*;

impl FlatteryView {
    pub(super) fn press_value(
        &mut self,
        cx: &mut EventContext,
        target: SliderId,
        rect: (f32, f32, f32, f32),
        origin: (f32, f32),
    ) {
        pleasant_ui::begin_value_press(cx, &mut self.value_press, target, rect, origin);
    }

    pub(super) fn start_edit(
        &mut self,
        cx: &mut EventContext,
        target: SliderId,
        rect: (f32, f32, f32, f32),
        val_str: String,
    ) {
        cx.focus();
        self.edit = Some(ValueEdit::new(target, rect, val_str));
    }

    pub(super) fn commit_edit(&mut self, cx: &mut EventContext) {
        let Some(edit) = self.edit.take() else { return };
        let value = match edit.target {
            SliderId::Amount | SliderId::Color | SliderId::Speed => {
                parse_labeled_percent(&edit.text, edit.target)
            }
            SliderId::NodeFreq => {
                parse_number_with_units(&edit.text, &[("khz", 1000.0), ("k", 1000.0), ("hz", 1.0)])
            }
            SliderId::NodeQ => parse_number_with_units(&edit.text, &[]),
            SliderId::Tilt => parse_number_with_units(&edit.text, &[("db/oct", 1.0), ("db", 1.0)]),
            SliderId::Ceiling => parse_number_with_units(&edit.text, &[("db", 1.0)]),
            _ => parse_number_with_units(&edit.text, &[("%", 1.0)]),
        };
        let Some(value) = value.filter(|v| v.is_finite()) else {
            return;
        };
        if let Some(param) = self.knob_param(edit.target) {
            self.set_slider_norm(cx, edit.target, param.preview_normalized(value as f32));
        } else {
            self.change_selected(|n| match edit.target {
                SliderId::NodeFreq => n.freq = value,
                SliderId::NodeAmount => n.amount_pct = value,
                SliderId::NodeQ => n.q = value,
                _ => unreachable!(),
            });
            self.active_preset = None;
        }
    }
}

fn parse_labeled_percent(text: &str, target: SliderId) -> Option<f64> {
    let trimmed = text.trim().to_ascii_lowercase();
    if trimmed == "bal" || trimmed == "balanced" {
        return Some(0.0);
    }
    let (sign, rest) = if target == SliderId::Amount {
        if let Some(r) = trimmed.strip_prefix("flat") {
            (-1.0, r.trim())
        } else if let Some(r) = trimmed.strip_prefix("emph") {
            (1.0, r.trim())
        } else {
            (1.0, trimmed.as_str())
        }
    } else if target == SliderId::Color {
        if let Some(r) = trimmed.strip_prefix("warm") {
            (-1.0, r.trim())
        } else if let Some(r) = trimmed.strip_prefix("grit") {
            (1.0, r.trim())
        } else {
            (1.0, trimmed.as_str())
        }
    } else if let Some(r) = trimmed
        .strip_prefix("slow")
        .or_else(|| trimmed.strip_prefix("med"))
        .or_else(|| trimmed.strip_prefix("fast"))
    {
        (1.0, r.trim())
    } else {
        (1.0, trimmed.as_str())
    };
    parse_number_with_units(rest, &[("%", 1.0)]).map(|v| sign * v)
}
