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
            d.rect(28., y + 12., 3., 14., ink);
            self.title(
                d,
                37.,
                y + 24.,
                ["Filter 1", "Filter 2", "Filter 3"][j],
                14.,
                TEXT,
            );
            d.panel_fill(filter_sends(j), tint(BG, 0.70));
            plots::response(d, f, ink, j);
            if let Some(Drag::Route(s)) = self.drag {
                d.outline(filter_plot(j), tint(SOURCE[s], 0.48));
            }
        }
        self.draw_core_pads(d, f);
        d.panel_fill(FILTER_BUS, PANEL);
        self.draw_pad(d, p, f, pads::Pad::blend());
        for x in [318., 749.] {
            d.line(x, 553., x, 640., LINE, 1.);
        }
        button(
            d,
            FILTER_FM,
            "Filter FM",
            IRIS,
            self.controls.view_design().filter_fm,
        );
        let aux_src = self.controls.view_design().input.aux_send;
        for (j, r) in FILTER_RATES.into_iter().enumerate() {
            if d.is_hovered(r) {
                d.panel_fill(r, tint(SOURCE[j], 0.1));
            }
            d.with_label_font(|d| {
                d.text(
                    r.0 + 4.,
                    r.1 + 16.,
                    ["LFO 1 rate", "LFO 2 rate"][j],
                    12.,
                    TEXT,
                )
            });
            chevron(d, r, SOURCE[j]);
        }
        let chain = crate::filters::Chain::new(&f.values);
        let bypass = self.controls.library.read().bypass;
        let dimmed = d.dimmed;
        filter_bars(|key, r, label| {
            if FILTER_SENDS.iter().any(|&base| key == base + 3) {
                self.filter_field(d, p, f, key, r, aux_src.short());
            } else if matches!(key, SERIES | PATHS) {
                let i = usize::from(key == PATHS);
                let link = format!("F{} → F{}", chain.order[i] + 1, chain.order[i + 1] + 1);
                self.filter_field(d, p, f, key, r, &link);
            } else {
                d.dimmed |= FILTER_SENDS
                    .iter()
                    .any(|&base| (base..base + 3).contains(&key) && bypass[key - base]);
                self.knob_state(key)
                    .draw(d, |d| self.filter_field(d, p, f, key, r, label));
                d.dimmed = dimmed;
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
        } else if let Some(j) = FILTER_KEYS
            .iter()
            .position(|&cut| key == cut + 2)
            .filter(|&j| availability::uses_original_model(&p.knobs, j))
        {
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
            if hover {
                d.panel_fill(r, tint(ink, 0.14));
            }
            let c = if active || hover { ink } else { MUTED };
            let baseline = y + h * 0.5 + 3.;
            // Signed depths and longer input names share this narrow field.
            let available = w - d.text_width(&value, 11.5) - 13.;
            d.with_label_font(|d| {
                let size = 12. * (available / d.text_width(name, 12.)).min(1.);
                d.text(x + 5., baseline, name, size, if active { TEXT } else { MUTED });
            });
            d.text_right(x + w - 5., baseline, &value, 11.5, c);
        } else if horizontal_filter(key) {
            // Keep long model morph names readable at intermediate positions.
            let size = if d.text_width(&value, 12.) > w - 4. { 10. } else { 12. };
            let available = w - 10. - d.text_width(&value, size);
            d.with_label_font(|d| {
                if d.text_width(name, 12.5) <= available {
                    d.text(x + 2., y + h * 0.5 + 2., name, 12.5, TEXT);
                }
            });
            d.text_right(x + w - 2., y + h * 0.5 + 2., &value, size, ink);
        } else {
            d.with_label_font(|d| d.text_centered(x + w * 0.5, y + 11., name, 12., TEXT));
            if edit.is_none() && crate::studio::choices(key).is_some() {
                choices::select(d, (x, y + 14., w, h - 14.), &value, ink, false);
            } else {
                d.text_centered(x + w * 0.5, y + 29., &value, 11.5, ink);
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
                    4.
                } else {
                    2.
                };
            let start = left + if edit.is_some() { span * 0.5 } else { 0. };
            let end = left + span * pos;
            if horizontal_filter(key) && !send {
                slider_fill(
                    d,
                    (left, cy, span),
                    4.,
                    if edit.is_some() { 0.5 } else { 0. },
                    pos,
                    if active { ink } else { MUTED },
                );
            } else {
                d.line(left, cy, left + span, cy, LINE, 2.);
                if active {
                    d.line(start, cy, end, cy, ink, if send { 3. } else { 2. });
                }
            }
            if edit.is_none() && (f.values[key] - n).abs() > 0.002 {
                d.circle(left + span * f.values[key], cy, 2., TEXT, true);
            }
        }
        if edit.is_none() {
            let (label, size, reserved) = if send {
                (name, 12., d.text_width(&value, 11.5) + 4.)
            } else if horizontal_filter(key) && key != CHAIN_ORDER {
                (name, 12.5, d.text_width(&value, 12.))
            } else {
                // Centered labels and dropdowns only have space on the rim.
                ("", 0., w)
            };
            super::oscillators::route_dots(d, p, key, r, label, size, reserved);
        }
    }
}
