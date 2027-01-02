use super::*;
use crate::{
    performance::{GlideMode, Mode, Scale, Setup, Zone},
    program,
};
use std::f32::consts::{FRAC_PI_2, TAU};

fn inline_select(d: &mut Draw, r: Rect, label: &str, c: Ink, on: bool, align_right: bool) {
    let (x, y, w, h) = r;
    let hover = d.is_hovered(r);
    if hover {
        d.rounded_rect(x, y, w, h, 5., tint(c, 0.12));
    }
    let ink = if on || hover {
        if d.light && c == AQUA { TEXT } else { c }
    } else {
        TEXT
    };
    let cy = y + h * 0.5;
    let max_text = (w - 18.).max(12.);
    let text_w = d.with_label_font(|d| {
        let fitted = d.fit_text(label, max_text, 11.5);
        let tw = d.text_width(&fitted, 11.5);
        if align_right {
            d.text_middle(x + w - 15. - tw, cy, &fitted, 11.5, ink);
        } else {
            d.text_middle(x + 4., cy, &fitted, 11.5, ink);
        }
        tw
    });
    let ax = if align_right {
        x + w - 7.
    } else {
        (x + 4. + text_w + 8.).min(x + w - 7.)
    };
    d.poly(
        &[(ax - 2.6, cy - 1.1), (ax, cy + 1.7), (ax + 2.6, cy - 1.1)],
        if on || hover { ink } else { MUTED },
        1.4,
    );
}

fn inline_action(d: &mut Draw, r: Rect, label: &str, c: Ink, on: bool) {
    let (x, y, w, h) = r;
    let hover = d.is_hovered(r);
    if on || hover {
        d.rounded_rect(x, y, w, h, 5., tint(c, if on { 0.15 } else { 0.10 }));
        if on {
            d.outline_rounded(
                x + 0.5,
                y + 0.5,
                w - 1.,
                h - 1.,
                4.5,
                tint(c, if hover { 0.85 } else { 0.55 }),
                1.,
            );
        }
    }
    let ink = if on || hover {
        if d.light && c == AQUA { TEXT } else { c }
    } else {
        MUTED
    };
    d.with_label_font(|d| {
        let fitted = d.fit_text(label, (w - 8.).max(8.), 11.);
        d.text_centered(x + w * 0.5, y + h * 0.5 + 3.5, &fitted, 11., ink);
    });
}

fn graph_badge(d: &mut Draw, r: Rect, label: &str, c: Ink, on: bool, chevron: bool) {
    let (x, y, w, h) = r;
    let hover = d.is_hovered(r);
    let fill = if on || hover {
        tint(c, if hover { 0.18 } else { 0.12 })
    } else {
        PANEL
    };
    let border = if on || hover {
        tint(c, if hover { 0.8 } else { 0.5 })
    } else {
        LINE
    };
    d.rounded_rect(x, y, w, h, 4.5, fill);
    d.outline_rounded(x + 0.5, y + 0.5, w - 1., h - 1., 4., border, 1.);
    let ink = if on || hover {
        if d.light && c == AQUA { TEXT } else { c }
    } else {
        MUTED
    };
    let cy = y + h * 0.5;
    if chevron {
        d.with_label_font(|d| {
            let fitted = d.fit_text(label, (w - 16.).max(8.), 10.);
            d.text_middle(x + 5., cy, &fitted, 10., ink);
        });
        let ax = x + w - 7.;
        d.poly(
            &[(ax - 2.2, cy - 0.9), (ax, cy + 1.4), (ax + 2.2, cy - 0.9)],
            ink,
            1.25,
        );
    } else {
        d.with_label_font(|d| {
            let fitted = d.fit_text(label, (w - 8.).max(8.), 10.);
            d.text_centered(x + w * 0.5, cy + 3.2, &fitted, 10., ink);
        });
    }
}

fn glide_graph(
    d: &mut Draw,
    p: &Patch,
    f: &Frame,
    setup: &Setup,
    source: Option<usize>,
) {
    let (x, y, w, h) = GLIDE_BAR;
    let hover = d.is_hovered(GLIDE_BAR)
        && !d.is_hovered(GLIDE_MODE)
        && !d.is_hovered(GLIDE_CURVE);
    d.rounded_rect(x, y, w, h, 8., BG);
    for i in 1..4 {
        let gx = x + w * i as f32 / 4.;
        d.line(gx, y + 2., gx, y + h - 2., tint(LINE, 0.42), 0.8);
    }
    let frame_ink = if let Some(s) = source {
        SOURCE[s]
    } else if hover {
        tint(AQUA, 0.55)
    } else {
        LINE
    };
    d.outline_rounded(x + 0.5, y + 0.5, w - 1., h - 1., 7.5, frame_ink, 1.);

    let left = x + 14.;
    let right = x + w - 14.;
    let bottom = y + h - 11.;
    let top = y + 28.;
    let sample = |val: f32| -> (f32, [(f32, f32); 26]) {
        let gx = left + (right - left) * val.clamp(0., 1.);
        let mut pts = [(0., 0.); 26];
        for (i, pt) in pts[..25].iter_mut().enumerate() {
            let t = i as f32 / 24.;
            *pt = (
                left + (gx - left) * t,
                bottom - (bottom - top) * setup.glide_curve.position(t),
            );
        }
        pts[25] = (right, top);
        (gx, pts)
    };

    let rate = setup.glide_mode == GlideMode::Rate;
    if let Some(s) = source {
        let (_, base_pts) = sample(p.knobs[GLIDE]);
        d.poly(&base_pts, tint(MUTED, 0.45), 1.2);
        let depth = p.depth[s][GLIDE];
        let mod_val = (p.knobs[GLIDE] + depth).clamp(0., 1.);
        let (mx, mod_pts) = sample(mod_val);
        let sc = SOURCE[s];
        d.area(&mod_pts[..25], bottom, tint(sc, 0.14));
        plots::glow(d, &mod_pts, sc);
        d.soft_circle(mx, top, 8., tint(sc, 0.45));
        d.circle(mx, top, 3.6, sc, true);
        d.circle(mx, top, 1.5, TEXT, true);

        d.with_label_font(|d| d.text(x + 11., y + 15., "Glide", 11., MUTED));
        d.text(x + 44., y + 15., &format!("{:+.0}%", depth * 100.), 11.5, sc);
    } else {
        let (gx, pts) = sample(p.knobs[GLIDE]);
        d.area(&pts[..25], bottom, tint(AQUA, 0.12));
        plots::glow(d, &pts, AQUA);
        if (p.knobs[GLIDE] - f.values[GLIDE]).abs() > 0.001 {
            let lx = left + (right - left) * f.values[GLIDE].clamp(0., 1.);
            d.line(lx, top - 5., lx, top + 5., TEXT, 2.);
        }
        d.soft_circle(gx, top, 9., tint(AQUA, 0.45));
        d.circle(gx, top, 3.8, AQUA, true);
        d.circle(gx, top, 1.6, TEXT, true);

        let mut time = readout(GLIDE, p.knobs[GLIDE]);
        if rate && p.knobs[GLIDE] > 0. {
            time.push_str("/oct");
        }
        d.with_label_font(|d| d.text(x + 11., y + 15., "Glide", 11., MUTED));
        d.text(
            x + 44.,
            y + 15.,
            &time,
            11.5,
            if d.light { TEXT } else { AQUA },
        );
    }

    graph_badge(
        d,
        GLIDE_MODE,
        if rate { "Rate" } else { "Time" },
        AQUA,
        rate,
        false,
    );
    graph_badge(
        d,
        GLIDE_CURVE,
        setup.glide_curve.label(),
        AQUA,
        false,
        true,
    );
}

fn mpe_xy_scope(d: &mut Draw, r: Rect, pressure: f32, slide: f32) {
    let (x, y, w, h) = r;
    d.rounded_rect(x, y, w, h, 8., BG);
    d.outline_rounded(x + 0.5, y + 0.5, w - 1., h - 1., 7.5, tint(LINE, 0.85), 1.);
    d.line(x + w * 0.5, y + 2., x + w * 0.5, y + h - 2., tint(LINE, 0.42), 0.8);
    d.line(x + 2., y + h * 0.5, x + w - 2., y + h * 0.5, tint(LINE, 0.42), 0.8);

    let p_clamped = pressure.clamp(0., 1.);
    let s_clamped = slide.clamp(0., 1.);
    let px = x + 12. + (w - 24.) * s_clamped;
    let py = y + h - 12. - (h - 24.) * p_clamped;
    let pc = SOURCE[PRESSURE];
    let sc = SOURCE[SLIDE];
    d.line(px, y + 2., px, y + h - 2., tint(sc, 0.30), 1.);
    d.line(x + 2., py, x + w - 2., py, tint(pc, 0.30), 1.);
    d.soft_circle(px, py, 9., tint(sc, 0.35));
    d.circle(px, py, 3.4, pc, true);
    d.circle(px, py, 1.4, TEXT, true);

    d.text(x + 6., y + 13., &format!("P {:.0}%", 100. * p_clamped), 9.5, pc);
    d.text_right(
        x + w - 6.,
        y + h - 5.,
        &format!("S {:.0}%", 100. * s_clamped),
        9.5,
        sc,
    );
}

fn channel_telemetry(d: &mut Draw, f: &Frame, master: Option<usize>) {
    let strip = (552., 386., 302., 24.);
    d.rounded_rect(strip.0, strip.1, strip.2, strip.3, 6., BG);
    d.outline_rounded(
        strip.0 + 0.5,
        strip.1 + 0.5,
        strip.2 - 1.,
        strip.3 - 1.,
        5.5,
        tint(LINE, 0.72),
        1.,
    );
    let baseline = strip.1 + strip.3 - 4.5;
    for (i, [live, frozen]) in f.channel_voices.into_iter().enumerate() {
        let bx = 559. + i as f32 * 18.2;
        let bw = 14.2;
        if master == Some(i) {
            d.rounded_rect(bx, baseline - 11., bw, 11., 2., GOLD);
        } else if live + frozen == 0 {
            d.rounded_rect(bx, baseline - 2.5, bw, 2.5, 1.2, tint(LINE, 0.9));
        } else {
            let total = (live + frozen).min(6);
            let full_h = 4.5 + 1.8 * total as f32;
            let live_h = full_h * (live as f32 / (live + frozen) as f32);
            let frozen_h = full_h - live_h;
            if frozen > 0 {
                d.rounded_rect(bx, baseline - full_h, bw, frozen_h.max(2.), 1.8, IRIS);
            }
            if live > 0 {
                d.rounded_rect(bx, baseline - live_h, bw, live_h.max(2.), 1.8, AQUA);
            }
        }
    }
    d.text(553., 424., "CH 1–16", 10., MUTED);
    for (x, name, ink) in [
        (706., "Master", GOLD),
        (764., "Follow", AQUA),
        (821., "Held", IRIS),
    ] {
        d.circle(x, 420.5, 2.6, ink, true);
        d.with_label_font(|d| d.text(x + 7., 424., name, 10., MUTED));
    }
}

fn tuning_wheel(d: &mut Draw, cx: f32, cy: f32, r: f32, scale: Option<&Scale>) {
    d.circle(cx, cy, r, BG, true);
    d.circle(cx, cy, r, tint(LINE, 0.9), false);
    let (count, custom) = match scale {
        Some(sc) => {
            let n = sc.degrees.len();
            let period = sc.degrees.last().copied().unwrap_or(12.).max(0.01);
            let step = (n / 48).max(1);
            // Root degree at 12 o'clock.
            d.line(cx, cy - r + 1., cx, cy - r + 8., IRIS, 2.1);
            for (idx, &deg) in sc.degrees.iter().take(n.saturating_sub(1)).enumerate() {
                if idx % step != 0 {
                    continue;
                }
                let ang = (deg / period) * TAU - FRAC_PI_2;
                let (s, c) = ang.sin_cos();
                d.line(
                    cx + c * (r - 6.5),
                    cy + s * (r - 6.5),
                    cx + c * (r - 0.5),
                    cy + s * (r - 0.5),
                    IRIS,
                    1.4,
                );
            }
            (n, true)
        }
        None => {
            for i in 0..12 {
                let ang = (i as f32 / 12.) * TAU - FRAC_PI_2;
                let (s, c) = ang.sin_cos();
                let root = i == 0;
                d.line(
                    cx + c * (r - if root { 8. } else { 6. }),
                    cy + s * (r - if root { 8. } else { 6. }),
                    cx + c * (r - 0.5),
                    cy + s * (r - 0.5),
                    if root { IRIS } else { tint(MUTED, 0.8) },
                    if root { 2.1 } else { 1.35 },
                );
            }
            (12, false)
        }
    };
    d.text_centered(
        cx,
        cy + 3.8,
        &count.to_string(),
        11.,
        if custom { IRIS } else { MUTED },
    );
}

fn chip(d: &mut Draw, r: Rect, text: &str, c: Ink, on: bool) {
    let hover = d.is_hovered(r);
    let (x, y, w, h) = r;
    let rad = (h * 0.5).min(12.);
    let border = if on || hover {
        tint(c, if hover { 0.9 } else { 0.65 })
    } else {
        LINE
    };
    let fill = if on {
        tint(c, 0.20)
    } else if hover {
        tint(c, 0.08)
    } else {
        tint(BG, 0.55)
    };
    d.rounded_rect(x, y, w, h, rad, fill);
    d.outline_rounded(x + 0.5, y + 0.5, w - 1., h - 1., rad - 0.5, border, 1.);
    d.with_label_font(|d| {
        let fitted = d.fit_text(text, (w - 10.).max(8.), 11.).into_owned();
        d.text_centered(x + w / 2., y + h / 2. + 3.5, &fitted, 11., TEXT);
    });
}

fn favourite(d: &mut Draw, r: Rect, on: bool) {
    let (x, y, w, h) = r;
    let hover = d.is_hovered(r);
    if hover {
        d.panel_fill(r, tint(GOLD, 0.12));
    }
    let points: [(f32, f32); 10] = std::array::from_fn(|i| {
        let angle = i as f32 * std::f32::consts::TAU / 10.;
        let radius = if i % 2 == 0 { 8. } else { 3.7 };
        (
            x + w * 0.5 + radius * angle.sin(),
            y + h * 0.5 - radius * angle.cos(),
        )
    });
    if on {
        d.fill_rounded_poly(&points, 0.65, GOLD);
    } else {
        d.stroke_rounded_poly(&points, 0.65, if hover { GOLD } else { MUTED }, 1.3);
    }
}

impl Surface {
    pub(super) fn draw_tag_editor(&self, d: &mut Draw, editor: &library::TagEditor) {
        d.rect(-LEFT, 0., SIZE.0, 720., tint(BG, 0.78));
        d.panel(TAG_DIALOG, PANEL, LINE);
        self.title(d, 392., 217., "Edit Tags", 17., TEXT);
        let name = d.fit_text(&editor.name, 366., 13.).into_owned();
        d.text(392., 240., &name, 13., AQUA);
        for (i, &label) in program::TAGS.iter().enumerate() {
            let r = tag_checkbox(i);
            let (x, y, _, _) = r;
            let on = editor.tags & (1 << i) != 0;
            if d.is_hovered(r) {
                d.panel_fill(r, tint(IRIS, 0.11));
            }
            d.outline((x + 5., y + 6., 16., 16.), if on { IRIS } else { MUTED });
            if on {
                d.poly(
                    &[(x + 8., y + 14.), (x + 12., y + 18.), (x + 18., y + 10.)],
                    IRIS,
                    1.8,
                );
            }
            d.text_middle(x + 29., y + 14., label, 12., TEXT);
        }
        button(d, TAG_CANCEL, "Cancel", MUTED, false);
        button(d, TAG_DONE, "Done", AQUA, true);
    }

    pub(super) fn library_filters(&self, d: &mut Draw) {
        let setup = self.controls.setup.read();
        let b = &self.browser;
        let (x, _, w, _) = FILTER_FAV;
        self.title(d, x, 94., "Filter", 15., TEXT);
        chip(
            d,
            FILTER_MODE,
            if b.match_all { "All" } else { "Any" },
            IRIS,
            b.match_all,
        );
        let filtering = b.filter_tags != 0 || b.fav_only || b.bank != library::PresetBank::All;
        chip(d, FILTER_ALL, "Clear", AQUA, filtering);
        chip(d, FILTER_FAV, "Favourites", GOLD, b.fav_only);
        for (i, &tag) in program::TAGS.iter().enumerate() {
            let on = (b.filter_tags & (1 << i)) != 0;
            chip(d, filter_tag_chip(i), tag, IRIS, on);
        }

        let target = b
            .tag_target
            .as_deref()
            .or(b.selected.as_deref())
            .unwrap_or(&setup.name);
        button(d, EDIT_PRESET_TAGS, "Edit Tags", AQUA, false);
        let name = d
            .fit_text(target, w - EDIT_PRESET_TAGS.2 - 8., 11.)
            .into_owned();
        d.text_right(x + w, 312., &name, 11., MUTED);
        d.line(x, 335., x + w, 335., LINE, 1.);
        self.title(d, x, 363., "Load parts", 15., TEXT);
        chip(d, LOAD_ALL_CHIP, "All", AQUA, b.load_parts == LOAD_ALL);
        for (i, &part) in LOAD_PARTS.iter().enumerate() {
            let on = (b.load_parts & (1 << i)) != 0;
            chip(d, load_part_chip(i), part, AQUA, on);
        }
        chip(
            d,
            KEEP_PATCH_TAILS,
            "Keep patch tails",
            AQUA,
            *self.controls.keep_patch_tails.read(),
        );
        d.line(x, 535., x + w, 535., LINE, 1.);
        button(d, IMPORT_PRESET, "Import", AQUA, false);
        button(d, REFRESH, "Refresh", IRIS, false);
        button(d, NEW_BANK, "New galaxy", AQUA, false);
    }

    pub(super) fn library_page(&self, d: &mut Draw) {
        let b = &self.browser;
        let setup = self.controls.setup.read();
        d.panel(PRESET_PANEL, PANEL, LINE);
        let new_bank = b.naming.is_some() && b.creating_bank;
        self.title(
            d,
            32.,
            99.,
            if new_bank { "Galaxy" } else { "Presets" },
            17.,
            TEXT,
        );
        if let Some(name) = &b.naming {
            let (x, y, w, h) = PRESET_NAME;
            d.rect(x, y, w, h, BG);
            d.outline(PRESET_NAME, AQUA);
            let text = d.fit_text(&format!("{name}│"), w - 16., 13.).into_owned();
            d.text(x + 8., y + 20., &text, 13., TEXT);
        } else {
            let count_text = if b.entries.len() == b.total {
                let label = if b.total == 1 { "preset" } else { "presets" };
                format!("{} {label}", b.total)
            } else {
                format!("{} of {}", b.entries.len(), b.total)
            };
            d.text(110., 99., &count_text, 12., MUTED);
            button(d, SAVE_DIRECT, "Save", AQUA, false);
        }
        button(
            d,
            SAVE,
            if new_bank {
                "Create"
            } else if b.naming.is_some() {
                "Save"
            } else {
                "Save as"
            },
            AQUA,
            b.naming.is_some(),
        );

        choices::select(
            d,
            BANK_SELECTOR,
            &b.bank.menu_label(),
            IRIS,
            b.bank != library::PresetBank::All,
        );
        // Search box
        d.rect(SEARCH_BOX.0, SEARCH_BOX.1, SEARCH_BOX.2, SEARCH_BOX.3, BG);
        d.outline(SEARCH_BOX, if b.searching { AQUA } else { LINE });
        if b.query.is_empty() && !b.searching {
            d.with_label_font(|d| {
                d.text(
                    SEARCH_BOX.0 + 10.,
                    SEARCH_BOX.1 + 18.,
                    "Search presets…",
                    12.,
                    MUTED,
                );
            });
        } else {
            let shown = if b.searching {
                format!("{}│", b.query)
            } else {
                b.query.clone()
            };
            let text = d.fit_text(&shown, SEARCH_BOX.2 - 42., 12.).into_owned();
            d.text(SEARCH_BOX.0 + 10., SEARCH_BOX.1 + 18., &text, 12., TEXT);
        }
        if !b.query.is_empty() {
            quiet(d, SEARCH_CLEAR, "×", MUTED, false);
        }

        // Unified preset list
        scroll::List::Presets.draw(d, b.first, b.entries.len(), PRESET_ROWS);
        let grey = if d.light { 86 } else { 168 };
        let number_ink = rgb(grey, grey, grey);
        for i in 0..PRESET_ROWS {
            let n = b.first + i;
            let Some(entry) = b.entries.get(n) else {
                continue;
            };
            let r = preset_row(i);
            let (x, y, w, h) = r;
            let active = b.selected.as_deref().unwrap_or(&setup.name) == entry.key;
            let targeted = b.tag_target.as_deref() == Some(entry.key.as_str());
            let c = AQUA;
            d.rect(
                x,
                y,
                w,
                h,
                if active {
                    tint(c, 0.16)
                } else {
                    tint(BG, 0.62)
                },
            );
            if active || d.is_hovered(r) {
                d.outline(r, tint(c, 0.7));
            } else if targeted {
                d.outline(r, tint(IRIS, 0.75));
            }
            let num = if b.total >= 100 {
                format!("{:03}", n + 1)
            } else {
                format!("{:02}", n + 1)
            };
            d.with_raw_colors(|d| d.text(x + 12., y + 24., &num, 11., number_ink));

            // Fit the tag chips and name before the preset actions.
            let mut right_edge = damage_marker(d, r, fav_rect(i), b, entry) - 8.;
            let mut shown_tags = 0usize;
            for (ti, &label) in program::TAGS.iter().enumerate() {
                if (entry.tags & (1 << ti)) == 0 {
                    continue;
                }
                if shown_tags >= 3 {
                    break;
                }
                let pw = (label.len() as f32 * 6.4 + 14.).clamp(38., 74.);
                let px = right_edge - pw;
                if px < x + 195. {
                    break;
                }
                let pr = (px, y + 9., pw, 20.);
                d.rounded_rect(pr.0, pr.1, pr.2, pr.3, 10., tint(IRIS, 0.16));
                d.with_label_font(|d| {
                    d.text_centered(pr.0 + pr.2 / 2., pr.1 + 13.5, label, 10., IRIS);
                });
                right_edge = px - 4.;
                shown_tags += 1;
            }

            let name_left = x + if b.total >= 100 { 46. } else { 38. };
            let name_max = (right_edge - name_left - 8.).max(60.);
            let fitted_name =
                d.with_label_font(|d| d.fit_text(&entry.name, name_max, 13.).into_owned());
            d.with_label_font(|d| {
                if b.bank == library::PresetBank::All {
                    d.text(name_left, y + 17., &fitted_name, 13., TEXT);
                    let bank = d.fit_text(entry.bank.label(), name_max, 10.);
                    d.text(name_left, y + 31., &bank, 10., MUTED);
                } else {
                    d.text(name_left, y + 24., &fitted_name, 13., TEXT);
                }
            });

            favourite(d, fav_rect(i), entry.fav);
        }

        if b.entries.is_empty() {
            d.text_centered(
                PRESET_PANEL.0 + PRESET_PANEL.2 * 0.5,
                340.,
                "No matching presets",
                14.,
                MUTED,
            );
        }

        // Bottom status line
        if let Some(message) = b.status {
            d.text(
                32.,
                630.,
                message,
                12.,
                if matches!(message, "Saved" | "Loaded" | "Imported" | "Galaxy created") {
                    AQUA
                } else {
                    ROSE
                },
            );
        }
        if b.load_parts != LOAD_ALL {
            let count = b.load_parts.count_ones();
            let badge = if count == 0 {
                "Load: none".to_owned()
            } else {
                format!("Load: {count}/{} parts", LOAD_PARTS.len())
            };
            d.text_right(
                504.,
                630.,
                &badge,
                12.,
                if count == 0 { ROSE } else { GOLD },
            );
        }
    }

    fn midi_assignment(&self, d: &mut Draw) {
        let b = &self.browser;
        let design = self.controls.design.read();
        let learned = design.midi[b.target];
        let listening = self
            .monitor
            .learn
            .load(std::sync::atomic::Ordering::Relaxed)
            > 0;
        let target = if b.target < 4 {
            format!("Macro {}", b.target + 1)
        } else {
            format!("Gravity {}", SLOTS[b.target - 4])
        };
        let label = if listening {
            "Listening…".to_owned()
        } else if learned > 0 {
            format!("CC {}", learned - 1)
        } else {
            "Learn".to_owned()
        };

        let strip = (552., 598., 302., 42.);
        d.rounded_rect(strip.0, strip.1, strip.2, strip.3, 9., BG);
        d.outline_rounded(
            strip.0 + 0.5,
            strip.1 + 0.5,
            strip.2 - 1.,
            strip.3 - 1.,
            8.5,
            if listening { tint(AQUA, 0.7) } else { LINE },
            1.,
        );
        self.title(d, 565., 623., "MIDI", 11.5, MUTED);

        inline_select(
            d,
            library_option(LibraryControl::Target),
            &target,
            AQUA,
            false,
            false,
        );

        let learn_r = library_option(LibraryControl::Learn);
        self.state(Hit::LibraryOption(LibraryControl::Learn))
            .draw(d, |d| {
                let hover = d.is_hovered(learn_r);
                let active = listening || learned > 0;
                if active || hover {
                    d.rounded_rect(
                        learn_r.0,
                        learn_r.1,
                        learn_r.2,
                        learn_r.3,
                        6.,
                        tint(
                            if listening { IRIS } else { AQUA },
                            if hover { 0.18 } else { 0.11 },
                        ),
                    );
                }
                let cy = learn_r.1 + learn_r.3 * 0.5;
                let led = if listening {
                    IRIS
                } else if learned > 0 {
                    AQUA
                } else {
                    MUTED
                };
                if active {
                    d.soft_circle(learn_r.0 + 11., cy, 6., tint(led, 0.45));
                }
                d.circle(learn_r.0 + 11., cy, 3., led, true);
                let text_ink = if listening {
                    IRIS
                } else if learned > 0 || hover {
                    if d.light { TEXT } else { AQUA }
                } else {
                    TEXT
                };
                d.with_label_font(|d| {
                    let fitted = d.fit_text(&label, learn_r.2 - 22., 11.5);
                    d.text_middle(learn_r.0 + 20., cy, &fitted, 11.5, text_ink);
                });
            });

        let clear_r = library_option(LibraryControl::Clear);
        self.state(Hit::LibraryOption(LibraryControl::Clear))
            .draw(d, |d| {
                quiet(d, clear_r, "×", MUTED, false);
            });
    }

    pub(super) fn settings_panel(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        d.panel(SETTINGS_PANEL, PANEL, LINE);
        self.midi_assignment(d);
        let mpe = self.state(Hit::Range);
        let priority = self.state(Hit::Priority);
        let override_mode = *self.controls.mode_override.read();
        let setup = self.controls.setup.read();

        // 1. Voicing (Recessed detent rail + direct-drag Portamento slope graph)
        self.title(d, 552., 94., "Voicing", 15., TEXT);
        priority.draw(d, |d| {
            let mono = override_mode.unwrap_or(setup.mode) != Mode::Poly;
            inline_select(
                d,
                PRIORITY,
                &format!("Priority  {}", setup.priority.label()),
                AQUA,
                mono,
                true,
            );
        });

        let rail = (552., 109., 302., 28.);
        d.rounded_rect(rail.0, rail.1, rail.2, rail.3, 7., BG);
        d.outline_rounded(
            rail.0 + 0.5,
            rail.1 + 0.5,
            rail.2 - 1.,
            rail.3 - 1.,
            6.5,
            LINE,
            1.,
        );
        let saved = format!("Saved · {}", setup.mode.label());
        for (r, mode) in VOICING {
            let label = mode.map(Mode::label).unwrap_or(&saved);
            let on = override_mode == mode;
            let hover = d.is_hovered(r);
            if on {
                d.rounded_rect(r.0, r.1, r.2, r.3, 5., tint(AQUA, 0.18));
                d.outline_rounded(
                    r.0 + 0.5,
                    r.1 + 0.5,
                    r.2 - 1.,
                    r.3 - 1.,
                    4.5,
                    tint(AQUA, if hover { 0.85 } else { 0.6 }),
                    1.,
                );
            } else if hover {
                d.rounded_rect(r.0, r.1, r.2, r.3, 5., tint(AQUA, 0.08));
            }
            let ink = if on {
                if d.light { TEXT } else { AQUA }
            } else if hover {
                TEXT
            } else {
                MUTED
            };
            d.with_label_font(|d| {
                let fitted = d.fit_text(label, r.2 - 8., 11.);
                d.text_centered(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5 + 3.5, &fitted, 11., ink);
            });
        }

        glide_graph(d, p, f, &setup, self.source());

        // 2. Expression (2D live Pressure x Slide scope + borderless specs + passive channel strip)
        self.title(d, 552., 266., "Expression", 15., TEXT);
        inline_action(d, EXPRESSIVE_SETUP, "Expressive setup ↗", AQUA, false);

        mpe_xy_scope(
            d,
            (552., 282., 88., 88.),
            f.sources[PRESSURE],
            f.sources[SLIDE],
        );

        let zone = match setup.zone {
            Zone::Off => "MPE off",
            Zone::Lower => "MPE lower",
            Zone::Upper => "MPE upper",
        };
        inline_select(d, ZONE, zone, SKY, setup.zone != Zone::Off, false);
        mpe.draw(d, |d| {
            inline_select(
                d,
                RANGE,
                &format!("±{} st", setup.range),
                SKY,
                setup.zone != Zone::Off,
                true,
            );
        });
        inline_select(
            d,
            SETTINGS_AMP_MODE,
            setup.amp_mode.label(),
            SKY,
            setup.amp_mode != crate::performance::AmpMode::Envelope,
            false,
        );
        let p_ms = crate::timing::TIMES[setup.touch_persist as usize % crate::timing::TIMES.len()];
        let p_label = if p_ms == 0 {
            "Off".into()
        } else {
            format!("{p_ms}ms")
        };
        inline_select(
            d,
            SETTINGS_TOUCH_PERSIST,
            &p_label,
            SKY,
            setup.amp_mode != crate::performance::AmpMode::Envelope && p_ms > 0,
            true,
        );

        d.line(654., 340., 854., 340., tint(LINE, 0.55), 1.);
        d.with_label_font(|d| d.text_middle(658., TAKEOVER.1 + TAKEOVER.3 * 0.5, "Takeover", 11., MUTED));
        let master = setup.zone.master();
        mpe.draw(d, |d| {
            inline_select(d, TAKEOVER, setup.takeover.label(), SKY, master.is_some(), true);
        });

        channel_telemetry(d, f, master);

        // Subtle separator into bottom utility tier
        d.line(552., 442., 854., 442., tint(LINE, 0.58), 1.);

        // 3. Tuning (360° real scale-degree pitch wheel + quiet inline actions)
        tuning_wheel(d, 579., 484., 22., setup.scale.as_ref());
        self.title(d, 618., 464., "Tuning", 14., TEXT);
        d.text_right(854., 464., "A4 440 Hz", 10.5, MUTED);
        if f.voices > 0 {
            let hz = 440. * ((f.note - 69.) / 12.).exp2();
            d.text_right(786., 464., &format!("{hz:.1} Hz"), 10.5, IRIS);
        }
        if let Some(message) = self.assets.error {
            d.text(618., 485., message, 12., ROSE);
        } else {
            let (name, size) = setup.scale.as_ref().map_or(("Equal temperament", 12), |s| {
                (s.name.as_str(), s.degrees.len())
            });
            d.with_label_font(|d| {
                let name = d.fit_text(name, 236., 12.).into_owned();
                d.text(618., 485., &name, 12., TEXT);
            });
            d.text(618., 509., &format!("{size} steps"), 10.5, MUTED);
        }
        inline_action(d, SCALE, "Load .scl", IRIS, setup.scale.is_some());
        inline_action(d, EQUAL, "12-TET", IRIS, setup.scale.is_none());

        // 4. Probabilistic Excitation (compact toggle + target + rate + behavior row)
        d.line(552., 524., 854., 524., tint(LINE, 0.58), 1.);
        let pe = self.controls.design.read().prob_excite.sanitized();
        self.title(d, 552., 550., "Excite", 14., TEXT);
        inline_action(
            d,
            PROB_EXCITE_ON,
            if pe.enabled { "On" } else { "Off" },
            AQUA,
            pe.enabled,
        );
        inline_action(d, PROB_EXCITE_TARGET, pe.target.label(), SKY, pe.enabled);
        let rate_label = if pe.rate_hz >= 10. {
            format!("{:.0} Hz", pe.rate_hz)
        } else {
            format!("{:.1} Hz", pe.rate_hz)
        };
        inline_action(d, PROB_EXCITE_RATE, &rate_label, SKY, pe.enabled);
        inline_action(
            d,
            PROB_EXCITE_PROB,
            &format!("Prob {:.0}%", pe.probability * 100.),
            IRIS,
            pe.enabled,
        );
        inline_action(
            d,
            PROB_EXCITE_REG,
            &format!("Reg {:.0}%", pe.regularity * 100.),
            IRIS,
            pe.enabled,
        );
        inline_action(
            d,
            PROB_EXCITE_DRIVE,
            &format!("Prs {:.0}%", pe.pressure_drive * 100.),
            IRIS,
            pe.enabled,
        );
        inline_action(
            d,
            PROB_EXCITE_QUANT,
            &format!("Grid {:.0}%", pe.slide_quantize * 100.),
            IRIS,
            pe.enabled,
        );
    }
}
