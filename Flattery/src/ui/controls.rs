use super::*;
use graph::BAND_ROW_Y;
use graph::FREQ_AXIS;
type Rect = (f32, f32, f32, f32);

impl FlatteryView {
    pub(super) fn preset_menu_rect() -> Rect {
        (
            PRESET_BUTTON.0,
            PRESET_BUTTON.1 + PRESET_BUTTON.3 + 4.0,
            PRESET_BUTTON.2,
            PRESETS.len() as f32 * 26.0 + 8.0,
        )
    }

    pub(super) fn slider_rect(id: SliderId) -> Rect {
        if let Some(i) = KNOBS.iter().position(|&knob| knob == id) {
            return (
                SIDE_X + (i % 2) as f32 * 112.0,
                GRAPH_Y + (i / 2) as f32 * 116.0,
                KNOB_SIZE,
                KNOB_SIZE,
            );
        }
        let i = NODE_SLIDERS.iter().position(|&field| field == id).unwrap();
        let left = GRAPH_X + 118.0;
        let width = (GRAPH_W - 118.0) / 3.0;
        (left + width * i as f32, BAND_ROW_Y, width - 8.0, 44.0)
    }

    pub(super) fn knob_value_rect(id: SliderId) -> Rect {
        let r = Self::slider_rect(id);
        KnobLayout::new(r).value_rect(r.0 + 4.0, r.2 - 8.0)
    }

    pub(super) fn shape_rect() -> Rect {
        (GRAPH_X, BAND_ROW_Y + 8.0, 104.0, SIDE_BTN_H)
    }

    pub(super) fn meter_rect() -> Rect {
        (METER_X, GRAPH_Y, METER_W, GRAPH_H)
    }

    pub(super) fn inside(x: f32, y: f32, rect: Rect) -> bool {
        pleasant_ui::point_in_rect(x, y, rect)
    }

    pub(super) fn control_hint(&self, nodes: &[StrengthNode]) -> Option<&'static str> {
        let (x, y) = self.hover?;
        if self.preset_menu_open && Self::inside(x, y, Self::preset_menu_rect()) {
            return Some("Choose a quick-start preset.");
        }
        for (rect, hint) in [
            (
                PRESET_BUTTON,
                "Open quick-start presets for limiting, space, density, and harmonic drive.",
            ),
            (
                QUALITY_BUTTON,
                "Switch FFT resolution: Low Lat (512), Normal (1024), or High Res (2048).",
            ),
            (
                AUTO_GAIN_BUTTON,
                "Match output loudness to input while adjusting Flatten, Space, and Drive.",
            ),
            (
                DELTA_BUTTON,
                "Audition only the difference (wet minus dry) added or removed by Flattery.",
            ),
            (
                BYPASS_BUTTON,
                "Bypass processing and keep input spectrum visible.",
            ),
            (FULLSCREEN, pleasant_ui::editor::FULLSCREEN_HELP),
            (
                THEME_BUTTON,
                "Cycle through Dark, Light, and Auto appearance.",
            ),
            (
                Self::meter_rect(),
                "GR shows ceiling limiter reduction. OUT shows peak level with the ceiling marker.",
            ),
        ] {
            if Self::inside(x, y, rect) {
                return Some(hint);
            }
        }
        if self.selected.is_some() && Self::inside(x, y, Self::shape_rect()) {
            return Some("Choose Bell, Low shelf, or High shelf for the selected band.");
        }
        for (id, hint) in [
            (
                SliderId::Amount,
                "Negative flattens spectral peaks and adds density. Positive emphasizes contrast.",
            ),
            (
                SliderId::Drive,
                "Push the spectrally balanced signal into anti-aliased harmonic saturation.",
            ),
            (
                SliderId::Color,
                "Blend between warm even harmonics (left) and gritty odd harmonics (right).",
            ),
            (
                SliderId::Space,
                "Unmask the Mid channel and open Side air above 120 Hz while keeping bass mono.",
            ),
            (
                SliderId::Speed,
                "Set spectral response speed from smooth (0%) to fast (100%).",
            ),
            (
                SliderId::Tilt,
                "Set the target tonal slope in dB/oct. -3.0 is a natural pink balance.",
            ),
            (
                SliderId::Ceiling,
                "Set the lookahead safety limiter ceiling in dB.",
            ),
            (
                SliderId::Mix,
                "Blend between latency-aligned dry and processed signal.",
            ),
            (
                SliderId::NodeFreq,
                "Set the selected band's center frequency.",
            ),
            (
                SliderId::NodeAmount,
                "Drag down to flatten peaks more here, or up to emphasize contrast.",
            ),
            (
                SliderId::NodeQ,
                "Set the width or resonance of the selected band.",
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
            .hit_node(nodes, f64::from(self.params.amount.value()), x, y)
            .is_some()
        {
            return Some("Drag to move · Shift-drag or scroll for Q · Double-click to bypass band · Right-click to remove");
        }
        if self.layout.in_graph(x, y) && nodes.is_empty() {
            return Some("Double-click or click to add a curve band shaping Flatten / Emphasize by frequency.");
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
            _ => None,
        }
    }

    pub(super) fn knob_param(&self, id: SliderId) -> Option<&FloatParam> {
        Some(match id {
            SliderId::Amount => &self.params.amount,
            SliderId::Drive => &self.params.drive,
            SliderId::Color => &self.params.color,
            SliderId::Space => &self.params.space,
            SliderId::Speed => &self.params.speed,
            SliderId::Tilt => &self.params.tilt,
            SliderId::Ceiling => &self.params.ceiling_db,
            SliderId::Mix => &self.params.mix,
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
            SliderId::NodeAmount => ((node.amount_pct / AMOUNT_RANGE_PCT + 1.0) * 0.5) as f32,
            SliderId::NodeQ => q_to_norm(node.q) as f32,
            _ => unreachable!(),
        }
    }

    pub(super) fn slider_info(&self, id: SliderId) -> (&'static str, String, Color) {
        if let Some(p) = self.knob_param(id) {
            let (label, color) = match id {
                SliderId::Amount => ("Flatten / Emph", GOLD),
                SliderId::Drive => ("Drive", COLORS[0]),
                SliderId::Color => ("Color", COLORS[1]),
                SliderId::Space => ("Space", TEAL),
                SliderId::Speed => ("Speed", COLORS[3]),
                SliderId::Tilt => ("Tilt", GOLD),
                SliderId::Ceiling => ("Ceiling", GOLD),
                SliderId::Mix => ("Mix", TEAL),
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
            SliderId::NodeAmount => ("Amount", format!("{:+.0} %", node.amount_pct)),
            SliderId::NodeQ => ("Q", format!("{:.2}", node.q)),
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

    pub(super) fn set_slider_from_x(&mut self, cx: &mut EventContext, id: SliderId, x: f32) {
        let r = Self::slider_rect(id);
        self.set_slider_norm(cx, id, (x - r.0 - 8.0) / (r.2 - 16.0));
    }

    pub(super) fn set_slider_norm(&mut self, cx: &mut EventContext, id: SliderId, norm: f32) {
        let norm = norm.clamp(0.0, 1.0);
        if let Some(p) = self.knob_param(id) {
            self.emit_param_norm(cx, p.as_ptr(), norm);
            self.active_preset = None;
            return;
        }
        self.change_selected(|n| match id {
            SliderId::NodeFreq => n.freq = FREQ_AXIS.position_to_value(norm as f64),
            SliderId::NodeAmount => n.amount_pct = (2.0 * norm as f64 - 1.0) * AMOUNT_RANGE_PCT,
            SliderId::NodeQ => n.q = norm_to_q(norm as f64),
            _ => unreachable!(),
        });
        self.active_preset = None;
    }
}
