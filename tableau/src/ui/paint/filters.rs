//! Three paired rows. The response handle edits cutoff and resonance together.
//! The fields use normal parameter gestures, including signed modulation depths.
use super::*;

impl Surface {
    pub(super) fn filters(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        for (j, &cut) in FILTER_KEYS.iter().enumerate() {
            let r = voice_row(j);
            let y = r.1;
            let ink = color(cut);
            d.panel_fill(r, PANEL);
            for x in [381., 725.] {
                d.line(x, y + 10., x, y + r.3 - 10., LINE, 1.);
            }
            d.rect(28., y + 13., 3., 13., ink);
            self.title(
                d,
                37.,
                y + 24.,
                ["Filter 1", "Filter 2", "Filter 3"][j],
                14.,
                TEXT,
            );
            plots::response(d, f, ink, j);
            if let Some(Drag::Route(s)) = self.drag {
                d.outline(filter_plot(j), tint(SOURCE[s], 0.48));
            }
        }
        self.draw_core_pads(d, f);
        d.panel_fill((16., 541., 858., 111.), PANEL);
        self.draw_pad(d, p, f, pads::Pad::blend());
        d.line(335., 554., 335., 639., LINE, 1.);
        button(
            d,
            FILTER_FM,
            "Filter FM",
            IRIS,
            self.controls.view_design().filter_fm,
        );
        let aux_src = self.controls.view_design().input.aux_send;
        choices::select(
            d,
            FILTER_AUX_SRC,
            &format!("Aux: {}", aux_src.label()),
            IRIS,
            aux_src != crate::input::AuxSendSource::Noise,
        );
        if d.is_hovered(FILTER_RATES) {
            d.panel_fill(FILTER_RATES, tint(IRIS, 0.1));
        }
        d.with_label_font(|d| {
            d.text(
                FILTER_RATES.0 + 8.,
                FILTER_RATES.1 + 19.,
                "LFO rates",
                12.,
                TEXT,
            )
        });
        chevron(d, FILTER_RATES, IRIS);
        let chain = crate::filters::Chain::new(&f.values);
        filter_bars(|key, r, label| {
            if matches!(key, SERIES | PATHS) {
                let i = usize::from(key == PATHS);
                let link = format!("F{} → F{}", chain.order[i] + 1, chain.order[i + 1] + 1);
                self.filter_field(d, p, f, key, r, &link);
            } else {
                self.knob_state(key)
                    .draw(d, |d| self.filter_field(d, p, f, key, r, label));
            }
        });
    }

    fn filter_field(&self, d: &mut Draw, p: &Patch, f: &Frame, key: usize, r: Rect, label: &str) {
        let (x, y, w, h) = r;
        let n = p.knobs[key];
        let edit = self.source();
        let hover = d.is_hovered(r);
        let mut ink = edit.map_or_else(|| color(key), |s| SOURCE[s]);
        let mut name = label;
        let mut pos = n;
        let mut value = readout(key, n);
        let send = is_send(key);
        if let Some(s) = edit {
            let depth = p.depth[s][key];
            pos = 0.5 + 0.5 * depth;
            value = format!("{:+.0}%", 100. * depth);
            if !hover && depth.abs() < 1e-5 {
                ink = MUTED;
            }
        } else if send {
            value = format!("{:.0}%", 100. * n);
        } else if let Some(j) = FILTER_KEYS.iter().position(|&cut| key == cut + 2) {
            match (p.knobs[FILTER_MODELS[j]] * 3.).round() as usize {
                2 => {
                    name = "All-pass";
                    value = format!("{:.0}%", n * 100.);
                }
                3 => {
                    name = "Gain";
                    value = format!("{:+.1} dB", 20. * (2.5 - 2.25 * n).log10());
                }
                _ => (),
            }
        }
        let active = edit.map_or(n > 0., |s| p.depth[s][key].abs() > 1e-5);
        if key == CHAIN_ORDER && edit.is_none() {
            choices::select(d, r, &readout(key, f.values[key]), ink, false);
        } else if send {
            // A send is continuous. Its fill and figure describe the same gain.
            d.panel_fill(
                r,
                tint(
                    if active { ink } else { LINE },
                    if active { 0.12 } else { 0.46 },
                ),
            );
            let c = if active || hover { ink } else { MUTED };
            d.with_label_font(|d| {
                d.text(
                    x + 5.,
                    y + 17.,
                    name,
                    11.,
                    if active { TEXT } else { MUTED },
                )
            });
            d.text_right(x + w - 5., y + 17., &value, 10.5, c);
        } else if horizontal_filter(key) {
            // Keep long model morph names readable at intermediate positions.
            let w_value = d.text_width(&value, 11.);
            if w_value + 42. < w {
                d.with_label_font(|d| d.text(x + 2., y + 14., name, 11.5, TEXT));
            }
            d.text_right(x + w - 2., y + 14., &value, 11., ink);
        } else {
            d.with_label_font(|d| d.text_centered(x + w * 0.5, y + 12., name, 11.5, TEXT));
            if edit.is_none() && crate::studio::choices(key).is_some() {
                choices::select(d, (x, y + 15., w, 24.), &value, ink, false);
            } else {
                d.text_centered(x + w * 0.5, y + 29., &value, 11., ink);
            }
        }
        if hover || matches!(self.drag, Some(Drag::Route(_))) {
            d.outline(r, tint(ink, if hover { 0.72 } else { 0.35 }));
        }
        let left = x + 4.;
        let span = w - 8.;
        let bottom = y + h;
        if edit.is_some() || crate::studio::choices(key).is_none() {
            let cy = bottom
                - if horizontal_filter(key) && !send {
                    8.
                } else {
                    3.
                };
            let start = left + if edit.is_some() { span * 0.5 } else { 0. };
            let end = left + span * pos;
            d.line(left, cy, left + span, cy, LINE, 2.);
            if active {
                d.line(start, cy, end, cy, ink, 2.);
            }
            if horizontal_filter(key) && !send {
                d.circle(end, cy, if hover { 4. } else { 3. }, ink, true);
            }
            if edit.is_none() && (f.values[key] - n).abs() > 0.002 {
                d.circle(left + span * f.values[key], cy, 2., TEXT, true);
            }
        }
        if edit.is_none() {
            let (label, size, reserved) = if send {
                (name, 11., d.text_width(&value, 10.5) + 4.)
            } else if horizontal_filter(key) && key != CHAIN_ORDER {
                (name, 11.5, d.text_width(&value, 11.))
            } else {
                // Centered labels and dropdowns only have space on the rim.
                ("", 0., w)
            };
            super::oscillators::route_dots(d, p, key, r, label, size, reserved);
        }
    }
}
