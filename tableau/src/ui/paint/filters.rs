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
            let off = design.bypass.filters[j];
            let power = filter_power(j, exp);
            let core_label = if off { "Bypassed".into() } else { paths::filter_name(j, &f.values) };
            if j != exp {
                let hover = d.is_hovered(r)
                    && !d.is_hovered(filter_sends(j, exp)) && !d.is_hovered(power);
                if hover {
                    d.panel_fill(r, tint(ink, 0.08));
                    d.outline(r, tint(ink, 0.45));
                }
                oscillators::draw_power(d, power, if off { MUTED } else { ink }, off);
                self.title(d, 49., y + 28., name, 13.5, if off { MUTED } else { TEXT });
                let core_fit = d.fit_text(&core_label, 81., 11.);
                d.text(29., y + 46., &core_fit, 11., if off { MUTED } else { ink });
                d.dimmed |= off;
                plots::response(d, f, ink, j, exp);
                d.dimmed = dimmed;
                d.panel_fill(filter_sends(j, exp), tint(BG, 0.70));
                let summary = format!(
                    "{}  ·  Res {}",
                    readout(cut, f.values[cut]),
                    readout(cut + 1, f.values[cut + 1]),
                );
                d.text(560., y + 35., &summary, 11.5, MUTED);
                continue;
            }
            d.outline(r, selection_outline(ink));
            oscillators::draw_power(d, power, if off { MUTED } else { ink }, off);
            self.title(d, 49., y + 27., name, 14., if off { MUTED } else { TEXT });
            d.panel_fill(filter_sends(j, exp), tint(BG, 0.70));
            d.line(464., y + 44., 464., y + r.3 - 10., LINE, 1.);

            // Per-filter Cutoff spread + 16-voice spread bars in expanded header
            d.dimmed |= off;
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
            if off {
                d.dimmed = dimmed;
                self.title(d, graph.0 + 8., graph.1 + 15., "Bypassed", 12., TEXT);
                d.dimmed = true;
            }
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

            // Local Feedback section divider + functional label above Return / Damp / Delay
            d.line(476., y + 239., 860., y + 239., LINE, 1.);
            d.with_label_font(|d| d.text(476., y + 250., "Feedback", 10.5, MUTED));
            d.dimmed = dimmed;
        }

        // 4-corner quadrant Core pad for the expanded filter
        d.dimmed |= design.bypass.filters[exp];
        self.draw_core_pads(d, f);
        d.dimmed = dimmed;

        d.panel_fill(FILTER_BUS, PANEL);
        for x in [263., FILTER_LOOP_DIVIDER_X] {
            d.line(x, 553., x, 640., LINE, 1.);
        }
        let routing = match chain.links {
            [0., 0.] => "Separate",
            [1., 1.] => "Chained",
            _ => "Split",
        };
        self.title(d, 30., 566., routing, 12.5, TEXT);
        self.title(d, 291., 562., "Output mix", 12., TEXT);
        self.draw_pad(d, p, f, pads::Pad::blend());

        let open = self.view_state().loop_open;
        let in_use = |j: usize| !design.bypass.filters[j] && availability::feedback(&f.values, j);
        let status = match [0, 1, 2].map(in_use) {
            [false, false, false] => "Off",
            [true, false, false] => "Filter 1",
            [false, true, false] => "Filter 2",
            [false, false, true] => "Filter 3",
            [true, true, false] => "Filters 1 & 2",
            [true, false, true] => "Filters 1 & 3",
            [false, true, true] => "Filters 2 & 3",
            [true, true, true] => "All filters",
        };
        button_sized(d, FILTER_LOOP_TOGGLE, if open { "Shared feedback  ▾" } else { "Shared feedback  ▸" }, GOLD, open, 12.);
        d.with_label_font(|d| d.text_right(855., 566., status, 12., if status == "Off" { MUTED } else { GOLD }));
        if !open {
            for (j, &tone) in FILTER_TONES.iter().enumerate() {
                let r = filter_return_link(j);
                let ink = color(FILTER_KEYS[j]);
                let hover = d.is_hovered(r);
                if hover {
                    d.panel_fill(r, tint(ink, 0.08));
                }
                let label = format!("Filter {}  ›", j + 1);
                let value = if design.bypass.filters[j] {
                    "Bypassed".into()
                } else {
                    format!("Return {:.0}%", 100. * f.values[tone + 4])
                };
                d.with_label_font(|d| {
                    let cx = r.0 + r.2 * 0.5;
                    d.text_centered(cx, r.1 + 18., &label, 12., if hover || in_use(j) { ink } else { TEXT });
                    d.text_centered(cx, r.1 + 41., &value, 11.5, MUTED);
                });
            }
        }

        filter_bars_view(exp, |key, r, label| {
            d.dimmed = dimmed || (design.bypass.filters[exp] && r.1 < FILTER_BUS.1 && !is_send(key));
            if FILTER_SENDS.iter().any(|&base| key == base + 3) {
                d.dimmed |= design.bypass.noise;
                let noise_lbl = if aux_src.is_noise() {
                    format!("{} Noise", aux_src.short())
                } else {
                    aux_src.short().to_owned()
                };
                // Keep "Noise" beside the noise color when room permits without replacing the name.
                let val_w = d.text_width("100%", 11.);
                let fits = d.with_label_font(|d| d.text_width(&noise_lbl, 11.5) <= r.2 - val_w - 11.);
                let shown = if fits { noise_lbl.as_str() } else { aux_src.short() };
                self.filter_field(d, p, f, key, r, shown);
                d.dimmed = dimmed;
            } else if FILTER_SPREAD.contains(&key) {
                // Already drawn inline with the 16-voice spread bar above.
            } else if matches!(key, SERIES | PATHS) {
                let i = usize::from(key == PATHS);
                let link = format!("Send  {} → {}", chain.order[i] + 1, chain.order[i + 1] + 1);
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
        d.dimmed = dimmed;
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
            let [a, b, c] = crate::filters::Chain::new(&f.values).order.map(|j| j + 1);
            choices::select(d, r, &format!("Order   {a}   {b}   {c}"), ink, false);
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
            // Align title baseline (+13) and dropdown (+21..+51) cleanly with Drive & Pre|Post.
            d.with_label_font(|d| d.text_centered(x + w * 0.5, y + 13., label, 12., TEXT));
            if edit.is_none() && crate::studio::choices(key).is_some() {
                let btn = (x, y + 21., w, 30.);
                if matches!(key, 157 | 164 | 351) {
                    let shape = crate::studio::pick(n, crate::studio::SHAPES.len());
                    choices::select_shaper(d, btn, &value, ink, false, shape, &p.knobs);
                } else {
                    choices::select(d, btn, &value, ink, false);
                }
            } else {
                d.text_centered(x + w * 0.5, y + 36., &value, 11.5, ink);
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
