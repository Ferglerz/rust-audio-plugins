use super::*;

impl FlatteryView {
    pub(super) fn render(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        self.paint_editor(canvas, cx.bounds(), prefs().light(), prefs().label());
    }

    pub(super) fn paint_editor(
        &self,
        canvas: &mut Canvas,
        bounds: BoundingBox,
        light: bool,
        appearance: &str,
    ) {
        if bounds.w <= 0.0 || bounds.h <= 0.0 {
            return;
        }
        load_font_once(canvas, &self.font, FONT_JETBRAINS_MONO);
        let label_font = load_font_once(
            canvas,
            &self.label_font,
            nih_plug_vizia::assets::fonts::NOTO_SANS_REGULAR,
        );
        load_font_once(
            canvas,
            &self.bold_font,
            nih_plug_vizia::assets::fonts::NOTO_SANS_BOLD,
        );

        let mut d = Draw::new(
            canvas,
            light,
            bounds.w / WINDOW_W,
            bounds.x,
            bounds.y,
            self.font.get(),
        )
        .with_hover(self.idle_hover());
        d.with_readable_style(label_font, |d| self.paint(d, appearance));
    }

    fn paint(&self, d: &mut Draw, appearance: &str) {
        d.rounded_rect(0.0, 0.0, WINDOW_W, WINDOW_H, 0.0, BG);
        d.rounded_rect(0.0, 0.0, WINDOW_W, HEADER_HEIGHT, 0.0, PANEL);
        d.text(36.0, 44.0, "FLATTERY", 24.0, GOLD);

        d.appearance_button(THEME_BUTTON, appearance);

        let module = (
            16.0,
            HEADER_HEIGHT + 16.0,
            WINDOW_W - 32.0,
            graph::CONTENT_H - HEADER_HEIGHT - 32.0,
        );
        d.panel(module, PANEL, LINE);

        let srate = self.shared.sample_rate.load(Ordering::Relaxed) as f64;
        let fft_size = self.params.fft_size.value().size();
        let bin_hz = srate / fft_size as f64;
        let bypassed =
            self.params.bypass.value() || self.shared.is_bypassed.load(Ordering::Relaxed);
        let layout = &self.layout;
        self.stripes
            .borrow_mut()
            .draw(d, *layout, fft_size / 2, bin_hz);
        layout.draw_grid(d);
        d.with_readable_style(self.bold_font.get(), |d| layout.draw_direction_labels(d));
        layout.draw_operate_window(
            d,
            self.params.min_operate_db.value() as f64,
            self.params.max_operate_db.value() as f64,
        );
        let nodes = self.nodes().clone();
        let hint = self.control_hint();
        let mut display = self.display.borrow_mut();
        display.refresh(&self.shared, fft_size, srate);
        d.scissor(layout.gx, layout.gy, layout.gw, layout.gh);
        layout.draw_analysis(
            d,
            &display.spectrum,
            if bypassed { &[] } else { &display.filters },
            bin_hz,
        );
        layout.draw_curve(
            d,
            &nodes,
            self.selected,
            self.params.contrast_db.value() as f64,
            bypassed,
            &mut self.responses.borrow_mut(),
        );
        d.reset_scissor();
        let reading = self
            .idle_hover()
            .filter(|&(x, y)| layout.in_graph(x, y) && hint.is_none() && self.edit.is_none())
            .and_then(|(x, _)| display.reading(layout, x, fft_size, bin_hz, bypassed));
        if let Some(reading) = &reading {
            reading.paint(d, layout);
        }

        let fft_rect = Self::fft_button_rect();
        d.button(fft_rect, &format!("FFT {fft_size}"), false, GOLD);
        let domain_label = match self.params.ms_mode.value() {
            ProcessDomain::LR => "L/R",
            ProcessDomain::MS => "M/S",
        };
        d.button_tinted(Self::domain_button_rect(), domain_label, true, TEAL);

        for &id in KNOBS {
            let rect = Self::slider_rect(id);
            let knob = KnobLayout::new(rect).with_text_sizes(READABLE_LABEL_SIZE, 13.0);
            let (label, value, color) = self.slider_info(id);
            let edit = self.edit.as_ref().filter(|e| e.target == id);
            let value = if edit.is_some() { "" } else { &value };
            let norm = self.get_slider_norm(id);
            if matches!(id, SliderId::Overall | SliderId::OutputGain) {
                d.knob_with_layout_bipolar(&knob, label, value, norm, color, bypassed);
            } else {
                d.knob_with_layout(&knob, label, value, norm, color, bypassed);
            }
            if let Some(edit) = edit {
                d.value_edit(edit, color);
            } else {
                let rect = Self::knob_value_rect(id);
                if self
                    .idle_hover()
                    .is_some_and(|(x, y)| Self::inside(x, y, rect))
                {
                    d.value_underline(rect, knob.value_y, color);
                }
            }
        }

        if let Some(node) = nodes.iter().find(|n| Some(n.id) == self.selected) {
            d.button_tinted(
                Self::shape_rect(),
                node.shape.label(),
                node.enabled,
                graph::band_color(node.id),
            );
            for &id in NODE_SLIDERS {
                let r = Self::slider_rect(id);
                let (label, val_str, color) = self.slider_info(id);
                let n = self.get_slider_norm(id);
                let val_r = slider_value_rect(r);
                let baseline = r.1 + 16.0;
                d.with_label_font(|d| {
                    d.text(r.0 + 8.0, baseline, label, READABLE_LABEL_SIZE, MUTED)
                });
                let editing = self.edit.as_ref().is_some_and(|edit| edit.target == id);
                if editing {
                    if let Some(edit) = &self.edit {
                        d.value_edit(edit, color);
                    }
                } else {
                    d.text_centered(val_r.0 + val_r.2 * 0.5, baseline, &val_str, 13.0, TEXT);
                    if let Some((hx, hy)) = self.idle_hover() {
                        if Self::inside(hx, hy, val_r) {
                            d.value_underline(val_r, baseline, color);
                        }
                    }
                }
                let bar_x = r.0 + 8.0;
                let bar_w = r.2 - 16.0;
                let bar_y = r.1 + 24.0 + pleasant_ui::value_edit::SLIDER_SPACING_EXTRA;
                d.rect(bar_x, bar_y, bar_w, 5.0, LINE);
                let anchor = if id == SliderId::NodeGain {
                    0.5
                } else {
                    0.0_f32
                };
                d.rect(
                    bar_x + bar_w * anchor.min(n),
                    bar_y,
                    bar_w * (n - anchor).abs(),
                    5.0,
                    color,
                );
            }
        }

        let footer_y = WINDOW_H - pleasant_ui::draw::TOOLTIP_BASELINE_INSET;
        if let Some(reading) = reading {
            reading.paint_footer(d, GRAPH_X, footer_y);
        } else {
            let hint = if self.edit.is_some() {
                "Enter applies the value. Escape cancels."
            } else if let Some(hint) = hint {
                hint
            } else if bypassed {
                "Bypassed · Input analysis is still visible."
            } else {
                "Drag or double-click to add a band · Boost to accentuate bin differences · Cut to flatten them"
            };
            d.bottom_tooltip(
                (
                    GRAPH_X,
                    graph::CONTENT_H,
                    WINDOW_W - GRAPH_X - 30.0,
                    pleasant_ui::draw::TOOLTIP_HEIGHT,
                ),
                hint,
                MUTED,
            );
        }
    }
}
