//! Collapsible filter rows with gridless floating response graphs, hover/mod-drag
//! Cutoff & Resonance overlays, equilateral LP/BP/HP triangle, 4-corner quadrant core
//! pad, unified Pre/Post Drive, Feedback, and per-filter Cutoff spread.
use super::*;
use crate::ui::tracks::{self, Track};

impl Surface {
    pub(super) fn filters(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let exp = self.expanded_filter;
        let design = self.controls.view_design();
        let aux_src = design.input.aux_send;
        let chain = crate::filters::Chain::new(&f.values);
        let bypass = self.controls.library.read().bypass;
        let dimmed = d.dimmed;

        for (j, &cut) in FILTER_KEYS.iter().enumerate() {
            let r = filter_row(j, exp);
            let y = r.1;
            let ink = color(cut);
            d.panel_fill(r, PANEL);
            let name = ["Filter 1", "Filter 2", "Filter 3"][j];
            let core_label = paths::filter_name(j, &f.values);
            if j != exp {
                let hover = d.is_hovered(r)
                    && !d.is_hovered(filter_sends(j, exp));
                if hover {
                    d.panel_fill(r, tint(ink, 0.08));
                    d.outline(r, tint(ink, 0.45));
                }
                d.rect(24., y + 14., 3., 33., ink);
                self.title(d, 33., y + 28., name, 13.5, TEXT);
                let core_fit = d.fit_text(&core_label, 76., 11.);
                d.text(33., y + 46., &core_fit, 11., ink);
                plots::response(d, f, ink, j, exp);
                d.panel_fill(filter_sends(j, exp), tint(BG, 0.70));
                let summary = format!(
                    "{}  ·  Res {}",
                    readout(cut, f.values[cut]),
                    readout(cut + 1, f.values[cut + 1]),
                );
                d.text(560., y + 35., &summary, 11.5, MUTED);
                let btn = filter_expand_btn(j, exp);
                quiet(d, btn, "Expand ›", ink, hover);
                continue;
            }
            // Expanded filter panel
            d.rect(28., y + 14., 3., 16., ink);
            self.title(d, 38., y + 27., name, 14.5, TEXT);
            d.panel_fill(filter_sends(j, exp), tint(BG, 0.70));
            d.line(464., y + 44., 464., y + r.3 - 10., LINE, 1.);

            // Per-filter Cutoff spread + 16-voice spread bars in expanded header
            self.draw_inline_spread(
                d,
                p,
                f,
                crate::unison::SpreadRow::FilterCutoff(j),
                filter_spread_bar(j),
                filter_spread_grid(j),
                "Spread",
                ink,
            );

            // Gridless floating response graph + live Cutoff / Res readout
            let graph = filter_plot(j, exp);
            plots::response(d, f, ink, j, exp);
            let readout_str = format!(
                "Cutoff {}  ·  Res {}",
                readout(cut, f.values[cut]),
                readout(cut + 1, f.values[cut + 1]),
            );
            d.text_right(graph.0 + graph.2 - 6., graph.1 + 14., &readout_str, 11.5, ink);

            // Show Cutoff / Resonance depth overlay bars inside the graph during mod routing / drag
            if let Some(s) = self.source() {
                let c = SOURCE[s];
                d.outline(graph, tint(c, 0.45));
                for (is_res, key, label) in [(false, cut, "Cutoff"), (true, cut + 1, "Resonance")] {
                    let ov = filter_mod_overlay(j, exp, is_res);
                    let hov = d.is_hovered(ov);
                    let depth = p.depth[s][key];
                    d.panel_fill(ov, tint(BG, if hov { 0.88 } else { 0.74 }));
                    d.outline(ov, tint(c, if hov { 0.92 } else { 0.55 }));
                    d.with_label_font(|d| d.text(ov.0 + 8., ov.1 + 14., label, 11.5, TEXT));
                    d.text_right(
                        ov.0 + ov.2 - 8.,
                        ov.1 + 14.,
                        &format!("{:+.0}%", depth * 100.),
                        11.5,
                        c,
                    );
                    let by = ov.1 + ov.3 - 8.;
                    slider_fill(d, (ov.0 + 8., by, ov.2 - 16.), 5., 0.5, 0.5 + 0.5 * depth, c);
                    d.line(ov.0 + ov.2 * 0.5, by - 4.5, ov.0 + ov.2 * 0.5, by + 4.5, MUTED, 1.);
                }
            }

            // Equilateral LP / BP / HP response triangle
            self.draw_pad(d, p, f, pads::Pad::response(j));

            // Unified Pre | Post drive toggle
            tracks::draw_pre_post_toggle(
                d,
                filter_drive_place(j),
                design.filter_post_drive[j],
                ink,
            );
        }

        // 4-corner quadrant Core pad for the expanded filter
        self.draw_core_pads(d, f);

        // Clean Filter Bus (no Filter FM / LFO 1/2 rate buttons)
        d.panel_fill(FILTER_BUS, PANEL);
        self.draw_pad(d, p, f, pads::Pad::blend());
        d.line(359., 551., 359., 642., LINE, 1.);

        filter_bars_view(exp, |key, r, label| {
            if FILTER_SENDS.iter().any(|&base| key == base + 3) {
                d.dimmed |= design.bypass.noise;
                self.filter_field(d, p, f, key, r, aux_src.short());
                d.dimmed = dimmed;
            } else if FILTER_SPREAD.contains(&key) {
                // Already drawn inline with the 16-voice spread bar above.
            } else if matches!(key, SERIES | PATHS) {
                let i = usize::from(key == PATHS);
                let link = format!("F{} → F{}", chain.order[i] + 1, chain.order[i + 1] + 1);
                self.knob_state(key).draw(d, |d| {
                    self.draw_track_cell(d, p, f, key, r, &link, Track::SerialArrow, false);
                });
            } else if key == CHAIN_ORDER {
                self.filter_field(d, p, f, key, r, label);
            } else if is_send(key) {
                d.dimmed |= FILTER_SENDS
                    .iter()
                    .any(|&base| (base..base + 3).contains(&key) && bypass[key - base]);
                self.knob_state(key)
                    .draw(d, |d| self.filter_field(d, p, f, key, r, label));
                d.dimmed = dimmed;
            } else if FILTER_TRACKS.contains(&key) {
                self.knob_state(key).draw(d, |d| {
                    self.draw_track_cell(d, p, f, key, r, label, Track::KeyTrack, false);
                });
            } else if FILTER_MIX.contains(&key) {
                self.knob_state(key).draw(d, |d| {
                    self.draw_track_cell(d, p, f, key, r, label, Track::Mix, false);
                });
            } else if let Some(j) = FILTER_TONES.iter().position(|&t| (t + 2..=t + 6).contains(&key)) {
                let t = FILTER_TONES[j];
                let offset = key - t;
                self.knob_state(key).draw(d, |d| match offset {
                    2 => {
                        let shape = crate::studio::pick(p.knobs[t + 3], crate::studio::SHAPES.len());
                        self.draw_track_cell(
                            d,
                            p,
                            f,
                            key,
                            r,
                            label,
                            Track::ShaperCurve { shape },
                            false,
                        );
                    }
                    3 => self.filter_field(d, p, f, key, r, label),
                    4 => self.draw_track_cell(d, p, f, key, r, label, Track::Feedback, false),
                    5 => self.draw_track_cell(d, p, f, key, r, label, Track::CutHigh, false),
                    _ => self.draw_track_cell(d, p, f, key, r, label, Track::Time, false),
                });
            }
        });
    }

    fn filter_field(&self, d: &mut Draw, p: &Patch, f: &Frame, key: usize, r: Rect, label: &str) {
        let (x, y, w, h) = r;
        let n = p.knobs[key];
        let edit = self.source();
        let hover = d.is_hovered(r);
        let mut ink = edit.map_or_else(|| color(key), |s| SOURCE[s]);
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
        }
        let active = edit.map_or(n > 0., |s| p.depth[s][key].abs() > 1e-5);
        if key == CHAIN_ORDER && edit.is_none() {
            choices::select(d, r, &readout(key, f.values[key]), ink, false);
        } else if send {
            if hover {
                d.panel_fill(r, tint(ink, 0.14));
            }
            let c = if active || hover { ink } else { MUTED };
            let baseline = y + h * 0.5 + 3.;
            let available = w - d.text_width(&value, 11.) - 11.;
            d.with_label_font(|d| {
                let size = 11.5 * (available / d.text_width(label, 11.5)).min(1.);
                d.text(x + 4., baseline, label, size, if active { TEXT } else { MUTED });
            });
            d.text_right(x + w - 4., baseline, &value, 11., c);
        } else {
            d.with_label_font(|d| d.text_centered(x + w * 0.5, y + 11., label, 12., TEXT));
            if edit.is_none() && crate::studio::choices(key).is_some() {
                choices::select(d, (x, y + 16., w, h - 16.), &value, ink, false);
            } else {
                d.text_centered(x + w * 0.5, y + 31., &value, 11.5, ink);
            }
        }
        if hover || matches!(self.drag, Some(Drag::Route(_))) {
            d.outline(r, tint(ink, if hover { 0.72 } else { 0.35 }));
        }
        let left = x + 4.;
        let span = w - 8.;
        let bottom = y + h;
        if edit.is_some() || crate::studio::choices(key).is_none() {
            let cy = bottom - 2.;
            let start = left + if edit.is_some() { span * 0.5 } else { 0. };
            let end = left + span * pos;
            d.line(left, cy, left + span, cy, LINE, 2.);
            if active {
                d.line(start, cy, end, cy, ink, if send { 3. } else { 2. });
            }
            if edit.is_none() && (f.values[key] - n).abs() > 0.002 {
                d.circle(left + span * f.values[key], cy, 2., TEXT, true);
            }
        }
        if edit.is_none() {
            let (lbl, size, reserved) = if send {
                (label, 11.5, d.text_width(&value, 11.) + 4.)
            } else {
                ("", 0., w)
            };
            super::oscillators::route_dots(d, p, key, r, lbl, size, reserved);
        }
    }
}
