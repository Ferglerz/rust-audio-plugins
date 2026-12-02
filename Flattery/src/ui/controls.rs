use super::*;
use graph::{BAND_ROW_Y, FREQ_AXIS};
type Rect = (f32, f32, f32, f32);

impl FlatteryView {
    pub(super) fn slider_rect(id: SliderId) -> Rect {
        if let Some(i) = KNOBS.iter().position(|&knob| knob == id) {
            return (
                SIDE_X + (i % 2) as f32 * 111.0,
                GRAPH_Y + (i / 2) as f32 * 120.0,
                KNOB_SIZE,
                KNOB_SIZE,
            );
        }
        let i = NODE_SLIDERS.iter().position(|&field| field == id).unwrap();
        let left = GRAPH_X + 118.0;
        let width = (GRAPH_W - 118.0) / 4.0;
        (left + width * i as f32, BAND_ROW_Y, width - 6.0, 44.0)
    }

    pub(super) fn knob_value_rect(id: SliderId) -> Rect {
        let r = Self::slider_rect(id);
        KnobLayout::new(r).value_rect(r.0 + 4.0, r.2 - 8.0)
    }

    pub(super) fn shape_rect() -> Rect {
        (GRAPH_X, BAND_ROW_Y + 4.0, 104.0, SIDE_BTN_H)
    }
    pub(super) fn fft_button_rect() -> Rect {
        (SIDE_X + 111.0, GRAPH_Y + 370.0, KNOB_SIZE, SIDE_BTN_H)
    }
    pub(super) fn domain_button_rect() -> Rect {
        (SIDE_X + 111.0, GRAPH_Y + 410.0, KNOB_SIZE, SIDE_BTN_H)
    }

    pub(super) fn radius_button_rect() -> Rect {
        (SIDE_X + 111.0, GRAPH_Y + 450.0, KNOB_SIZE, SIDE_BTN_H)
    }

    pub(super) fn inside(x: f32, y: f32, rect: Rect) -> bool {
        pleasant_ui::point_in_rect(x, y, rect)
    }

    pub(super) fn control_hint(&self, nodes: &[StrengthNode]) -> Option<&'static str> {
        let (x, y) = self.hover?;
        for (rect, hint) in [
            (
                BYPASS_BUTTON,
                "Bypass spectral processing and keep input analysis visible.",
            ),
            (
                THEME_BUTTON,
                "Cycle through Dark, Light and Auto appearance.",
            ),
            (
                Self::fft_button_rect(),
                "Choose FFT resolution. Larger sizes add latency.",
            ),
            (Self::radius_button_rect(), "Click to cycle the default neighbor radius. Scroll to adjust it one bin at a time."),
            (
                Self::domain_button_rect(),
                "Switch between left/right and mid/side processing.",
            ),
        ] {
            if Self::inside(x, y, rect) {
                return Some(hint);
            }
        }
        if self.selected.is_some() && Self::inside(x, y, Self::shape_rect()) {
            return Some("Choose a bell, low shelf or high shelf for the selected band.");
        }
        for (id, hint) in [
            (
                SliderId::Overall,
                "Shift contrast across the whole spectrum. Zero leaves the bands to shape it.",
            ),
            (
                SliderId::MaxChange,
                "Limit the boost or cut applied to each bin, in dB.",
            ),
            (
                SliderId::Attack,
                "Set the attack time of spectral gain changes.",
            ),
            (
                SliderId::Release,
                "Set the release time of spectral gain changes.",
            ),
            (
                SliderId::InputRms,
                "Set the averaging time of the input level detector.",
            ),
            (
                SliderId::StereoLink,
                "Link gain changes between the two processing channels.",
            ),
            (SliderId::OutputGain, "Adjust the output level."),
            (
                SliderId::NodeFreq,
                "Set the selected band's center frequency.",
            ),
            (
                SliderId::NodeGain,
                "Boost to accentuate differences between neighboring bins. Cut to flatten them.",
            ),
            (
                SliderId::NodeQ,
                "Set the width or resonance of the selected band.",
            ),
            (
                SliderId::NodeRadius,
                "Choose how many neighboring bins on each side provide the reference level.",
            ),
        ] {
            if (self.selected.is_some() || KNOBS.contains(&id))
                && Self::inside(x, y, Self::slider_rect(id))
            {
                return Some(hint);
            }
        }
        if self
            .layout
            .hit_node(nodes, f64::from(self.params.contrast_db.value()), x, y)
            .is_some()
        {
            return Some("Drag for frequency and contrast · Shift-drag or scroll for Q · Alt-scroll for radius · Double-click to bypass · Right-click to remove");
        }
        if self
            .layout
            .hit_op_min(x, y, self.params.min_operate_db.value())
            || self
                .layout
                .hit_op_max(x, y, self.params.max_operate_db.value())
        {
            return Some("Drag to change the input level range for processing.");
        }
        if self.layout.in_graph(x, y) && nodes.is_empty() {
            return Some(
                "Click or drag to add a band · Alt-scroll adjusts the default neighbor radius",
            );
        }
        None
    }

    pub(super) fn idle_hover(&self) -> Option<(f32, f32)> {
        pleasant_ui::idle_hover(self.hover, self.drag.is_some())
    }
    pub(super) fn emit_param_norm(&self, cx: &mut EventContext, ptr: ParamPtr, norm: f32) {
        if self.drag_param() == Some(ptr) {
            pleasant_ui::param::set_normalized(cx, ptr, norm);
        } else {
            pleasant_ui::param::set_normalized_once(cx, ptr, norm);
        }
    }

    pub(super) fn drag_param(&self) -> Option<ParamPtr> {
        match self.drag? {
            DragState::Knob { id, .. } | DragState::Value { id, .. } => {
                self.knob_param(id).map(Param::as_ptr)
            }
            DragState::OpMin { .. } => Some(self.params.min_operate_db.as_ptr()),
            DragState::OpMax { .. } => Some(self.params.max_operate_db.as_ptr()),
            _ => None,
        }
    }

    pub(super) fn knob_param(&self, id: SliderId) -> Option<&FloatParam> {
        Some(match id {
            SliderId::Overall => &self.params.contrast_db,
            SliderId::MaxChange => &self.params.max_change_db,
            SliderId::Attack => &self.params.attack_ms,
            SliderId::Release => &self.params.release_ms,
            SliderId::InputRms => &self.params.input_rms_ms,
            SliderId::StereoLink => &self.params.stereo_link,
            SliderId::OutputGain => &self.params.output_gain_db,
            _ => return None,
        })
    }

    pub(super) fn get_slider_norm(&self, id: SliderId) -> f32 {
        if let Some(p) = self.knob_param(id) {
            return p.unmodulated_normalized_value();
        }
        self.selected_node()
            .as_ref()
            .map_or(0.0, |node| Self::node_norm(id, node))
    }

    pub(super) fn node_norm(id: SliderId, node: &StrengthNode) -> f32 {
        match id {
            SliderId::NodeFreq => FREQ_AXIS.value_to_position(node.freq) as f32,
            SliderId::NodeGain => ((node.gain_db / CONTRAST_RANGE_DB + 1.0) * 0.5) as f32,
            SliderId::NodeQ => q_to_norm(node.q) as f32,
            SliderId::NodeRadius => (node.radius - 1) as f32 / 11.0,
            _ => unreachable!(),
        }
    }

    pub(super) fn slider_info(&self, id: SliderId) -> (&'static str, String, Color) {
        if let Some(p) = self.knob_param(id) {
            let (label, color) = match id {
                SliderId::Overall => ("Overall contrast", GOLD),
                SliderId::MaxChange => ("Max change", GOLD),
                SliderId::Attack => ("Attack", COLORS[3]),
                SliderId::Release => ("Release", COLORS[3]),
                SliderId::InputRms => ("Input RMS", COLORS[1]),
                SliderId::StereoLink => ("Stereo link", TEAL),
                SliderId::OutputGain => ("Output gain", GOLD),
                _ => unreachable!(),
            };
            return (label, p.to_string(), color);
        }
        let Some(node) = self.selected_node() else {
            return ("", String::new(), MUTED);
        };
        Self::node_info(id, &node)
    }

    pub(super) fn node_info(id: SliderId, node: &StrengthNode) -> (&'static str, String, Color) {
        let (label, value) = match id {
            SliderId::NodeFreq => ("Freq", format!("{:.0} Hz", node.freq)),
            SliderId::NodeGain => ("Contrast", format!("{:+.1} dB", node.gain_db)),
            SliderId::NodeQ => ("Q", format!("{:.2}", node.q)),
            SliderId::NodeRadius => (
                "Radius",
                if node.radius == 1 {
                    "1 bin".into()
                } else {
                    format!("{} bins", node.radius)
                },
            ),
            _ => unreachable!(),
        };
        (label, value, graph::band_color(node.id))
    }

    pub(super) fn readout_at(&self, x: f32, y: f32) -> Option<SliderId> {
        KNOBS
            .iter()
            .copied()
            .find(|&id| Self::inside(x, y, Self::knob_value_rect(id)))
            .or_else(|| {
                NODE_SLIDERS
                    .iter()
                    .copied()
                    .filter(|_| self.selected.is_some())
                    .find(|&id| Self::inside(x, y, slider_value_rect(Self::slider_rect(id))))
            })
    }

    pub(super) fn set_slider_from_x(&self, cx: &mut EventContext, id: SliderId, x: f32) {
        let r = Self::slider_rect(id);
        self.set_slider_norm(cx, id, (x - r.0 - 8.0) / (r.2 - 16.0));
    }

    pub(super) fn set_slider_norm(&self, cx: &mut EventContext, id: SliderId, norm: f32) {
        let norm = norm.clamp(0.0, 1.0);
        if let Some(p) = self.knob_param(id) {
            let norm = if matches!(id, SliderId::Attack | SliderId::Release) {
                p.preview_normalized(quantize_time_ms(p.preview_plain(norm)))
            } else {
                norm
            };
            self.emit_param_norm(cx, p.as_ptr(), norm);
            return;
        }
        self.change_selected(|n| match id {
            SliderId::NodeFreq => n.freq = FREQ_AXIS.position_to_value(norm as f64),
            SliderId::NodeGain => n.gain_db = (2.0 * norm as f64 - 1.0) * CONTRAST_RANGE_DB,
            SliderId::NodeQ => n.q = norm_to_q(norm as f64),
            SliderId::NodeRadius => n.radius = 1 + (norm * 11.0).round() as usize,
            _ => unreachable!(),
        });
    }
}
