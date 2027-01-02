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
        let (font, label_font) = self.fonts.load(canvas);
        load_font_once(
            canvas,
            &self.bold_font,
            nih_plug_vizia::assets::fonts::NOTO_SANS_BOLD,
        );

        let Some(mut d) = Draw::new_fitted(
            canvas,
            light,
            (bounds.x, bounds.y, bounds.w, bounds.h),
            (WINDOW_W, WINDOW_H),
            font,
        ) else {
            return;
        };
        d.hover = self.idle_hover();
        d.with_readable_style(label_font, |d| self.paint(d, appearance));
    }

    fn paint(&self, d: &mut Draw, appearance: &str) {
        d.square_rect(0.0, 0.0, WINDOW_W, HEADER_HEIGHT, PANEL);
        d.text(36.0, 44.0, "FLATTERY", 24.0, GOLD);

        let preset_label = self
            .active_preset
            .and_then(|i| PRESETS.get(i))
            .map_or("Custom ▾", |p| p.name);
        let preset_text = if self.active_preset.is_some() {
            format!("{preset_label} ▾")
        } else {
            preset_label.into()
        };
        d.button(PRESET_BUTTON, &preset_text, self.preset_menu_open, GOLD);

        let quality = self.params.quality.value();
        let auto_gain = self.params.auto_gain.value();
        let delta = self.params.delta.value();
        let bypassed = self.params.bypass.value();

        d.button(QUALITY_BUTTON, quality.short_label(), false, GOLD);
        d.button_tinted(AUTO_GAIN_BUTTON, "Auto Gain", auto_gain, TEAL);
        d.button_tinted(DELTA_BUTTON, "Delta", delta, COLORS[0]);
        d.button(BYPASS_BUTTON, "Bypass", bypassed, GOLD);
        d.appearance_button(THEME_BUTTON, appearance);
        d.fullscreen_button(FULLSCREEN, &self.params.editor_state);

        let module = (
            16.0,
            HEADER_HEIGHT + 16.0,
            WINDOW_W - 32.0,
            graph::CONTENT_H - HEADER_HEIGHT - 32.0,
        );
        d.panel(module, PANEL, LINE);

        let srate = f64::from(self.shared.sample_rate.load(Ordering::Relaxed));
        let fft_size = quality.fft_size();
        let bin_hz = srate / fft_size as f64;
        let layout = &self.layout;
        layout.draw_grid(d);
        d.with_readable_style(self.bold_font.get(), |d| layout.draw_direction_labels(d));

        let overall_pct = f64::from(self.params.amount.value());
        let mut curves = self.responses.borrow_mut();
        curves.update(*layout, &self.nodes(), self.selected, overall_pct);
        let nodes = curves.nodes();
        let hint = self.control_hint(nodes);

        let mut display = self.display.borrow_mut();
        display.refresh(&self.shared, fft_size, srate);

        d.scissor(layout.gx, layout.gy, layout.gw, layout.gh);
        layout.draw_analysis(
            d,
            &display.spec_in,
            &display.spec_out,
            &display.gain_db,
            bin_hz,
            bypassed,
        );
        layout.draw_curve(d, self.selected, overall_pct, bypassed, &curves);
        d.reset_scissor();

        let reading = self
            .idle_hover()
            .filter(|&(x, y)| {
                layout.in_graph(x, y)
                    && hint.is_none()
                    && self.edit.is_none()
                    && !self.preset_menu_open
            })
            .and_then(|(x, _)| display.reading(layout, x, fft_size, bin_hz, bypassed));
        if let Some(reading) = &reading {
            reading.paint(d, layout);
        }

        self.paint_meters(d, bypassed);

        for &id in KNOBS {
            let rect = Self::slider_rect(id);
            let knob = KnobLayout::new(rect).with_text_sizes(READABLE_LABEL_SIZE, 13.0);
            let (label, value, color) = self.slider_info(id);
            let edit = self.edit.as_ref().filter(|e| e.target == id);
            let value = if edit.is_some() { "" } else { &value };
            let norm = self.get_slider_norm(id);
            if matches!(id, SliderId::Amount | SliderId::Color | SliderId::Tilt) {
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
                let (label, val_str, color) = Self::node_info(id, node);
                let n = Self::node_norm(id, node);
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
                let anchor = if id == SliderId::NodeAmount {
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

        if self.preset_menu_open {
            let names: Vec<&str> = PRESETS.iter().map(|p| p.name).collect();
            d.dropdown_menu(Self::preset_menu_rect(), &names, self.active_preset, GOLD);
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
                "Bypassed · Input spectrum is still visible."
            } else if delta {
                "Delta · Listening to processed difference only."
            } else {
                "Flatten tames peaks · Drive adds harmonics · Space widens above 120 Hz · Double-click graph to add a band"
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

    fn paint_meters(&self, d: &mut Draw, bypassed: bool) {
        let track_y = GRAPH_Y + 20.0;
        let track_h = GRAPH_H - 42.0;
        let bar_w = 18.0;
        let gr_x = METER_X + 6.0;
        let out_x = METER_X + 32.0;
        let track_bg = if d.light {
            pleasant_ui::theme::with_alpha(LINE, 0.5)
        } else {
            pleasant_ui::theme::rgb(20, 24, 29)
        };

        d.with_label_font(|d| {
            d.text_centered(gr_x + bar_w * 0.5, GRAPH_Y + 12.0, "GR", 11.0, MUTED);
            d.text_centered(out_x + bar_w * 0.5, GRAPH_Y + 12.0, "OUT", 11.0, MUTED);
        });

        d.rounded_rect(gr_x, track_y, bar_w, track_h, 3.0, track_bg);
        d.rounded_rect(out_x, track_y, bar_w, track_h, 3.0, track_bg);

        let gr_db = if bypassed {
            0.0
        } else {
            self.shared.gr_db.load(Ordering::Relaxed).max(0.0)
        };
        let out_db = self.shared.out_peak_db.load(Ordering::Relaxed);

        let gr_norm = (gr_db / 18.0).clamp(0.0, 1.0);
        if gr_norm > 0.005 {
            d.rounded_rect(gr_x + 2.0, track_y + 2.0, bar_w - 4.0, (track_h - 4.0) * gr_norm, 2.0, COLORS[0]);
        }

        let out_norm = ((out_db + 60.0) / 60.0).clamp(0.0, 1.0);
        if out_norm > 0.005 {
            let h = (track_h - 4.0) * out_norm;
            let fill = if out_db >= self.params.ceiling_db.value() - 0.1 {
                GOLD
            } else {
                TEAL
            };
            d.rounded_rect(out_x + 2.0, track_y + track_h - 2.0 - h, bar_w - 4.0, h, 2.0, fill);
        }

        // Ceiling marker line on OUT bar
        let ceil_norm = ((self.params.ceiling_db.value() + 60.0) / 60.0).clamp(0.0, 1.0);
        let ceil_y = track_y + track_h - track_h * ceil_norm;
        d.line(out_x - 2.0, ceil_y, out_x + bar_w + 2.0, ceil_y, GOLD, 1.6);

        let gr_text = if gr_db < 0.05 {
            "0.0".into()
        } else {
            format!("-{gr_db:.1}")
        };
        let out_text = if out_db <= -60.0 {
            "-∞".into()
        } else {
            format!("{out_db:.0}")
        };
        d.text_centered(gr_x + bar_w * 0.5, GRAPH_Y + GRAPH_H - 6.0, &gr_text, 10.5, MUTED);
        d.text_centered(out_x + bar_w * 0.5, GRAPH_Y + GRAPH_H - 6.0, &out_text, 10.5, MUTED);
    }
}
