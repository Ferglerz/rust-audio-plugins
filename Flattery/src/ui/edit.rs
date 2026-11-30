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
        let units: &[(&str, f64)] = match edit.target {
            SliderId::Attack | SliderId::Release | SliderId::InputRms => {
                &[("ms", 1.0), ("s", 1000.0)]
            }
            SliderId::StereoLink => &[("%", 1.0)],
            SliderId::NodeFreq => &[("khz", 1000.0), ("k", 1000.0), ("hz", 1.0)],
            SliderId::NodeRadius => &[("bins", 1.0), ("bin", 1.0)],
            SliderId::NodeQ => &[],
            _ => &[("db", 1.0)],
        };
        let Some(value) = parse_number_with_units(&edit.text, units).filter(|v| v.is_finite())
        else {
            return;
        };
        if let Some(param) = self.knob_param(edit.target) {
            self.set_slider_norm(cx, edit.target, param.preview_normalized(value as f32));
        } else {
            self.change_selected(|n| match edit.target {
                SliderId::NodeFreq => n.freq = value,
                SliderId::NodeGain => n.gain_db = value,
                SliderId::NodeQ => n.q = value,
                SliderId::NodeRadius => n.radius = value.round() as usize,
                _ => unreachable!(),
            });
        }
    }
}
