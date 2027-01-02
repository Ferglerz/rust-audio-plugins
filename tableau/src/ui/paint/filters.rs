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
        let feed_ink = match aux_src {
            crate::input::AuxSendSource::Main => SOURCE[MAIN_MOD],
            crate::input::AuxSendSource::Aux => SOURCE[AUX_MOD],
            _ => LFO_COLORS[3],
        };
        let send_inks = [AQUA, IRIS, SKY, feed_ink];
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
                let sends = filter_sends(j, exp);
                let hover = d.is_hovered(r) && !d.is_hovered(sends) && !d.is_hovered(power);
                if hover {
                    d.panel_fill(r, tint(ink, 0.08));
                    d.outline(r, tint(ink, 0.45));
                }
                oscillators::draw_power(d, power, if off { MUTED } else { ink }, off);
                self.title(d, 49., y + 25., name, 13.5, if off { MUTED } else { TEXT });
                let core_fit = d.fit_text(&core_label, 76., 11.);
                d.text(33., y + 43., &core_fit, 11., if off { MUTED } else { ink });
                d.dimmed |= off;
                plots::response(d, f, ink, j, exp);
                d.dimmed = dimmed;
                self.draw_sends_frame(d, sends);
                let summary = format!(
                    "{}  ·  Res {}",
                    readout(cut, f.values[cut]),
                    readout(cut + 1, f.values[cut + 1]),
                );
                d.text(582., y + r.3 * 0.5 + 4., &summary, 11.5, MUTED);
                let btn = filter_expand_btn(j, exp);
                quiet(d, btn, "Expand ›", ink, hover);
                continue;
            }
            // Expanded filter panel
            d.outline(r, selection_outline(ink));
            oscillators::draw_power(d, power, if off { MUTED } else { ink }, off);
            self.title(d, 49., y + 26., name, 14.5, if off { MUTED } else { TEXT });
            d.line(24., y + 39., 864., y + 39., tint(LINE, 0.65), 1.);
            self.draw_sends_frame(d, filter_sends(j, exp));
            d.line(464., y + 42., 464., y + r.3 - 10., LINE, 1.);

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

            // Right column section titles and dividers
            let t = FILTER_TONES[j];
            let drive_on = f.values[t + 2] > 0.005;
            let fb_on = availability::feedback(&f.values, j);
            self.title(d, 476., y + 52., "CORE MORPH", 10.5, MUTED);
            d.line(476., y + 169., 860., y + 169., tint(LINE, 0.75), 1.);
            self.title(
                d,
                476.,
                y + 181.,
                "DRIVE",
                10.5,
                if drive_on { TEXT } else { MUTED },
            );
            d.line(476., y + 239., 860., y + 239., tint(LINE, 0.75), 1.);
            self.title(
                d,
                476.,
                y + 251.,
                "FEEDBACK",
                10.5,
                if fb_on { TEXT } else { MUTED },
            );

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

        // Visual downward serial arrows connecting Filter 1 -> Filter 2 and Filter 2 -> Filter 3
        for link in 0..2 {
            self.draw_serial_arrow(d, p, f, link, exp);
        }

        // 4-corner quadrant Core pad for the expanded filter
        d.dimmed |= design.bypass.filters[exp];
        self.draw_core_pads(d, f);
        d.dimmed = dimmed;

        // Bottom Filter Bus aligned to the x = 464 column spine
        d.panel_fill(FILTER_BUS, PANEL);
        let is_parallel = f.values[SERIES] <= 0.005 && f.values[PATHS] <= 0.005;
        let is_full_serial = f.values[SERIES] >= 0.995 && f.values[PATHS] >= 0.995;
        let is_mixed = !is_parallel && !is_full_serial;
        self.title(
            d,
            28.,
            551.,
            "CHAIN",
            10.5,
            if is_parallel { MUTED } else { GOLD },
        );
        if is_mixed {
            d.text_right(210., 551., "Mixed", 10., tint(GOLD, 0.9));
        }

        // Parallel | Serial segmented switch above bottom-left F1 -> F2 and F2 -> F3 sliders
        d.panel_fill(FILTER_CHAIN_SWITCH, tint(BG, 0.72));
        for (seg_r, label, on, partial, c) in [
            (FILTER_CHAIN_PARALLEL, "Parallel", is_parallel, false, AQUA),
            (FILTER_CHAIN_SERIAL, "Serial", is_full_serial, is_mixed, GOLD),
        ] {
            let hov = d.is_hovered(seg_r);
            if on || partial || hov {
                d.panel_fill(
                    seg_r,
                    tint(c, if on { 0.22 } else if hov { 0.14 } else { 0.12 }),
                );
                d.outline(
                    seg_r,
                    tint(c, if on { 0.75 } else if hov { 0.65 } else { 0.45 }),
                );
            }
            d.with_label_font(|d| {
                d.text_centered(
                    seg_r.0 + seg_r.2 * 0.5,
                    seg_r.1 + seg_r.3 * 0.5 + 4.,
                    label,
                    11.,
                    if on || partial || hov { c } else { MUTED },
                )
            });
        }

        d.line(219., 546., 219., 644., tint(LINE, 0.85), 1.);
        self.title(d, 228., 551., "OUTPUT MIX", 10.5, tint(TEXT, 0.9));
        self.draw_pad(d, p, f, pads::Pad::blend());
        self.title(d, 368., 551., "BUS IMAGE", 10.5, MUTED);

        d.line(FILTER_LOOP_DIVIDER_X, 546., FILTER_LOOP_DIVIDER_X, 644., LINE, 1.);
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
        button_sized(
            d,
            FILTER_LOOP_TOGGLE,
            if open { "Shared feedback  ▾" } else { "Shared feedback  ▸" },
            GOLD,
            open,
            12.,
        );
        d.with_label_font(|d| {
            d.text_right(
                855.,
                563.,
                status,
                12.,
                if status == "Off" { MUTED } else { GOLD },
            )
        });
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
                    d.text_centered(
                        cx,
                        r.1 + 18.,
                        &label,
                        12.,
                        if hover || in_use(j) { ink } else { TEXT },
                    );
                    d.text_centered(cx, r.1 + 41., &value, 11.5, MUTED);
                });
            }
        }

        filter_bars_view(exp, |key, r, label| {
            d.dimmed = dimmed || (design.bypass.filters[exp] && r.1 < FILTER_BUS.1 && !is_send(key));
            if let Some(src_i) = FILTER_SENDS
                .iter()
                .find_map(|&base| (base..base + 4).contains(&key).then_some(key - base))
            {
                if src_i == 3 {
                    d.dimmed |= design.bypass.noise;
                    let noise_lbl = if aux_src.is_noise() {
                        format!("{} Noise", aux_src.short())
                    } else {
                        aux_src.short().to_owned()
                    };
                    let val_w = d.text_width("100%", 10.5);
                    let fits = d.with_label_font(|d| d.text_width(&noise_lbl, 11.) <= r.2 - val_w - 11.);
                    let shown = if fits { noise_lbl.as_str() } else { aux_src.short() };
                    self.filter_field(d, p, f, key, r, shown, Some(send_inks[3]));
                } else {
                    d.dimmed |= bypass[src_i];
                    self.knob_state(key).draw(d, |d| {
                        self.filter_field(d, p, f, key, r, label, Some(send_inks[src_i]))
                    });
                }
                d.dimmed = dimmed;
            } else if FILTER_SPREAD.contains(&key) {
                // Already drawn inline with the 16-voice spread bar above.
            } else if matches!(key, SERIES | PATHS) {
                let link = if key == SERIES { "F1 → F2" } else { "F2 → F3" };
                self.knob_state(key).draw(d, |d| {
                    self.draw_track_cell(d, p, f, key, r, link, Track::SerialArrow, false);
                });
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
                        self.draw_compact_track(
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
                    3 => self.filter_field(d, p, f, key, r, label, None),
                    4 => self.draw_track_cell(d, p, f, key, r, label, Track::Feedback, false),
                    5 => self.draw_track_cell(d, p, f, key, r, label, Track::CutHigh, false),
                    _ => self.draw_track_cell(d, p, f, key, r, label, Track::Time, false),
                });
            }
        });
        d.dimmed = dimmed;
    }

    fn draw_sends_frame(&self, d: &mut Draw, r: Rect) {
        d.panel_fill(r, tint(BG, 0.70));
        d.with_label_font(|d| {
            d.text_centered(r.0 + 11., r.1 + r.3 * 0.5 + 3.5, "In", 10.5, MUTED);
        });
        d.line(r.0 + 21., r.1 + 5., r.0 + 21., r.1 + r.3 - 5., tint(LINE, 0.65), 1.);
    }

    fn draw_serial_arrow(&self, d: &mut Draw, p: &Patch, f: &Frame, link: usize, exp: usize) {
        let r = filter_serial_arrow(link, exp);
        let key = [SERIES, PATHS][link];
        let val = f.values[key];
        let edit = self.source();
        let active = edit.map_or(val > 0.005, |s| p.depth[s][key].abs() > 1e-5);
        let hov = d.is_hovered(r);
        let stem_x = 56.;
        let y_top = r.1;
        let y_bot = r.1 + r.3;
        let base = edit.map_or(if active || hov { GOLD } else { LINE }, |s| SOURCE[s]);
        let alpha = if active || hov || edit.is_some() { 0.95 } else { 0.35 };
        let col = tint(base, alpha);
        let lw = if active { 1.5 + 1.4 * val } else { 1.2 };

        if !active && !hov && edit.is_none() {
            let mut y = y_top;
            while y + 2.5 < y_bot - 3. {
                d.line(stem_x, y, stem_x, (y + 2.5).min(y_bot - 3.), col, lw);
                y += 5.;
            }
        } else {
            d.line(stem_x, y_top - 1., stem_x, y_bot - 3., col, lw);
        }
        d.fill_poly(
            &[
                (stem_x - 4.5, y_bot - 5.5),
                (stem_x, y_bot + 0.5),
                (stem_x + 4.5, y_bot - 5.5),
            ],
            col,
        );

        if active || hov || edit.is_some() {
            let pill = (70., y_top + 1., 92., 14.);
            let accent = edit.map_or(GOLD, |s| SOURCE[s]);
            d.panel_fill(pill, tint(accent, if hov { 0.22 } else { 0.12 }));
            d.outline(pill, tint(accent, if hov { 0.85 } else { 0.55 }));
            let lbl = if link == 0 { "F1 → F2" } else { "F2 → F3" };
            let txt = if let Some(s) = edit {
                format!("{:+.0}%", p.depth[s][key] * 100.)
            } else {
                format!("{:.0}%", val * 100.)
            };
            d.with_label_font(|d| d.text_middle(pill.0 + 6., pill.1 + 7., lbl, 9.5, TEXT));
            d.text_right(pill.0 + pill.2 - 6., pill.1 + 10.5, &txt, 9.5, accent);
        }
    }

    fn filter_field(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        key: usize,
        r: Rect,
        label: &str,
        send_ink: Option<Ink>,
    ) {
        let (x, y, w, h) = r;
        let n = p.knobs[key];
        let edit = self.source();
        let hover = d.is_hovered(r);
        let mut ink = edit.map_or_else(|| send_ink.unwrap_or_else(|| color(key)), |s| SOURCE[s]);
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
        if send {
            if hover {
                d.panel_fill(r, tint(ink, 0.14));
            }
            let c = if active || hover { ink } else { MUTED };
            let lbl_c = if active || hover {
                if edit.is_some() { TEXT } else { ink }
            } else {
                MUTED
            };
            let baseline = y + h * 0.5 + 3.;
            let available = w - d.text_width(&value, 10.5) - 11.;
            d.with_label_font(|d| {
                let size = 11. * (available / d.text_width(label, 11.)).min(1.);
                d.text(x + 4., baseline, label, size, lbl_c);
            });
            d.text_right(x + w - 4., baseline, &value, 10.5, c);
        } else {
            d.with_label_font(|d| d.text_centered(x + w * 0.5, y + 11., label, 11.5, TEXT));
            if edit.is_none() && crate::studio::choices(key).is_some() {
                let btn = (x, y + 16., w, h - 18.);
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
                d.line(start, cy, end, cy, ink, if send { 2.5 } else { 2. });
            }
            if edit.is_none() && (f.values[key] - n).abs() > 0.002 {
                d.circle(left + span * f.values[key], cy, 2., TEXT, true);
            }
        }
        if edit.is_none() {
            let (lbl, size, reserved) = if send {
                (label, 11., d.text_width(&value, 10.5) + 4.)
            } else {
                ("", 0., w)
            };
            super::oscillators::route_dots(d, p, key, r, lbl, size, reserved);
        }
    }
}
