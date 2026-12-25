use super::*;
use crate::{
    performance::{Mode, Zone},
    program,
};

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
    d.rounded_rect(x, y, w, h, rad, border);
    if w > 2. && h > 2. {
        d.rounded_rect(x + 1., y + 1., w - 2., h - 2., (rad - 1.).max(0.), fill);
    }
    let ink = if on || hover { c } else { TEXT };
    d.with_label_font(|d| {
        let fitted = d.fit_text(text, (w - 10.).max(8.), 11.).into_owned();
        d.text_centered(x + w / 2., y + h / 2. + 3.5, &fitted, 11., ink);
    });
}

impl Surface {
    pub(super) fn library_page(&self, d: &mut Draw) {
        let current = self.controls.setup.read().name.clone();
        let b = &self.browser;
        d.panel((16., 64., 300., 588.), PANEL, LINE);
        d.panel((332., 64., 542., 588.), PANEL, LINE);

        // Left panel: Filter chips
        self.title(d, 30., 94., "Filter", 15., TEXT);
        chip(
            d,
            FILTER_MODE,
            if b.match_all { "All" } else { "Any" },
            IRIS,
            b.match_all,
        );
        let filtering = b.filter_tags != 0 || b.fav_only;
        chip(d, FILTER_ALL, "Clear", AQUA, filtering);
        chip(d, FILTER_FAV, "Favourites", GOLD, b.fav_only);
        for (i, &tag) in program::TAGS.iter().enumerate() {
            let on = (b.filter_tags & (1 << i)) != 0;
            chip(d, filter_tag_chip(i), tag, IRIS, on);
        }

        d.line(30., 269., 302., 269., LINE, 1.);

        // Left panel: Active / targeted preset tag chips
        let target_name = b.tag_target.as_deref().unwrap_or(current.as_str());
        let (target_tags, _) = b.meta_for(target_name);
        self.title(d, 30., 294., "Tags", 15., TEXT);
        let short_target = d.with_label_font(|d| d.fit_text(target_name, 195., 11.5).into_owned());
        d.with_label_font(|d| d.text_right(302., 294., &short_target, 11.5, AQUA));
        for (i, &tag) in program::TAGS.iter().enumerate() {
            let on = (target_tags & (1 << i)) != 0;
            chip(d, preset_tag_chip(i), tag, IRIS, on);
        }

        d.line(30., 434., 302., 434., LINE, 1.);

        // Left panel: Load-part chips
        self.title(d, 30., 458., "Load parts", 15., TEXT);
        chip(d, LOAD_ALL_CHIP, "All", AQUA, b.load_parts == LOAD_ALL);
        for (i, &part) in LOAD_PARTS.iter().enumerate() {
            let on = (b.load_parts & (1 << i)) != 0;
            chip(d, load_part_chip(i), part, AQUA, on);
        }

        button(d, IMPORT_PRESET, "Import", AQUA, false);
        button(d, REFRESH, "Refresh", IRIS, false);

        // Right panel: Header & Save actions
        self.title(d, 348., 99., "Presets", 17., TEXT);
        if let Some(name) = &b.naming {
            d.rect(434., 78., 322., 30., BG);
            d.outline((434., 78., 322., 30.), AQUA);
            let text = d.fit_text(&format!("{name}│"), 306., 13.).into_owned();
            d.text(442., 98., &text, 13., TEXT);
        } else {
            let count_text = if b.entries.len() == b.total {
                let label = if b.total == 1 { "preset" } else { "presets" };
                format!("{} {label}", b.total)
            } else {
                format!("{} of {}", b.entries.len(), b.total)
            };
            d.text(426., 99., &count_text, 12., MUTED);
            button(d, SAVE_DIRECT, "Save", AQUA, false);
        }
        button(
            d,
            SAVE,
            if b.naming.is_some() {
                "Save"
            } else {
                "Save as"
            },
            AQUA,
            b.naming.is_some(),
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
        for i in 0..PRESET_ROWS {
            let n = b.first + i;
            let Some(entry) = b.entries.get(n) else {
                continue;
            };
            let r = preset_row(i);
            let (x, y, w, h) = r;
            let active = current == entry.name;
            let targeted = b.tag_target.as_deref() == Some(entry.name.as_str());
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
            d.text(x + 12., y + 24., &num, 11., c);

            // Inline tag chips (up to 3) right-aligned before Fav button
            let mut right_edge = fav_rect(i).0 - 8.;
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
            let fitted_name = d.with_label_font(|d| d.fit_text(&entry.name, name_max, 13.).into_owned());
            d.with_label_font(|d| d.text(name_left, y + 24., &fitted_name, 13., TEXT));

            button(d, fav_rect(i), "Fav", GOLD, entry.fav);
        }

        if b.entries.is_empty() {
            d.text_centered(603., 340., "No matching presets", 14., MUTED);
        }

        // Bottom status line
        if let Some(message) = b.status {
            d.text(
                348.,
                630.,
                message,
                12.,
                if matches!(message, "Saved" | "Loaded" | "Imported") {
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
                858.,
                630.,
                &badge,
                12.,
                if count == 0 { ROSE } else { GOLD },
            );
        }
    }

    fn midi_assignment(&self, d: &mut Draw) {
        d.panel((450., 259., 424., 195.), PANEL, LINE);
        self.title(d, 468., 292., "MIDI assignment", 15., TEXT);
        let b = &self.browser;
        let design = self.controls.design.read();
        let learned = design.midi[b.target];
        let target = if b.target < 4 {
            format!("Macro {}", b.target + 1)
        } else {
            format!("Morph {}", SLOTS[b.target - 4])
        };
        let label = if self
            .monitor
            .learn
            .load(std::sync::atomic::Ordering::Relaxed)
            > 0
        {
            "Listening…".to_owned()
        } else if learned > 0 {
            format!("CC {}", learned - 1)
        } else {
            "MIDI learn".to_owned()
        };

        choices::select(
            d,
            library_option(LibraryControl::Target),
            &target,
            AQUA,
            false,
        );
        self.state(Hit::LibraryOption(LibraryControl::Learn))
            .draw(d, |d| {
                button(
                    d,
                    library_option(LibraryControl::Learn),
                    &label,
                    AQUA,
                    learned > 0 || label == "Listening…",
                );
            });
        self.state(Hit::LibraryOption(LibraryControl::Clear))
            .draw(d, |d| {
                button(
                    d,
                    library_option(LibraryControl::Clear),
                    "Clear CC",
                    MUTED,
                    false,
                );
            });
    }
    pub(super) fn settings_page(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        self.midi_assignment(d);
        let mpe = self.state(Hit::Range);
        let setup = self.controls.setup.read();
        d.panel((16., 64., 424., 185.), PANEL, LINE);
        d.panel((450., 64., 424., 185.), PANEL, LINE);
        self.title(d, 34., 97., "Voicing", 15., TEXT);
        for (r, (label, mode)) in MODES_ROW.into_iter().zip([
            ("Poly", Mode::Poly),
            ("Mono", Mode::Mono),
            ("Legato", Mode::Legato),
        ]) {
            button(d, r, label, AQUA, setup.mode == mode);
        }
        if let Some(s) = self.source() {
            let depth = p.depth[s][GLIDE];
            bar(
                d,
                GLIDE_BAR,
                "Glide",
                &format!("{:+.0}%", depth * 100.),
                0.5 + 0.5 * depth,
                SOURCE[s],
            );
            d.outline(GLIDE_BAR, SOURCE[s]);
        } else {
            bar(
                d,
                GLIDE_BAR,
                "Glide",
                &readout(GLIDE, p.knobs[GLIDE]),
                p.knobs[GLIDE],
                AQUA,
            );
            let (x, y, w, h) = GLIDE_BAR;
            let px = x + 3. + (w - 6.) * f.values[GLIDE];
            if (p.knobs[GLIDE] - f.values[GLIDE]).abs() > 0.001 {
                d.line(px, y + h - 14., px, y + h - 3., TEXT, 2.);
            }
        }
        d.panel((16., 259., 424., 195.), PANEL, LINE);
        self.title(d, 34., 292., "Expression", 15., TEXT);
        let zone = match setup.zone {
            Zone::Off => "MPE off",
            Zone::Lower => "MPE lower",
            Zone::Upper => "MPE upper",
        };
        choices::select(d, ZONE, zone, SKY, setup.zone != Zone::Off);
        mpe.draw(d, |d| {
            choices::select(
                d,
                RANGE,
                &format!("±{} st", setup.range),
                SKY,
                setup.zone != Zone::Off,
            );
        });
        choices::select(
            d,
            SETTINGS_AMP_MODE,
            setup.amp_mode.label(),
            SKY,
            setup.amp_mode != crate::performance::AmpMode::Envelope,
        );
        let p_ms = crate::timing::TIMES
            [setup.touch_persist as usize % crate::timing::TIMES.len()];
        let p_label = if p_ms == 0 {
            "Persist Off".into()
        } else {
            format!("Persist {p_ms}ms")
        };
        choices::select(
            d,
            SETTINGS_TOUCH_PERSIST,
            &p_label,
            SKY,
            setup.amp_mode != crate::performance::AmpMode::Envelope && p_ms > 0,
        );
        button(d, EXPRESSIVE_SETUP, "Expressive setup", AQUA, false);
        for (i, name) in ["Pressure", "Slide"].into_iter().enumerate() {
            let y = 379. + i as f32 * 34.;
            let n = f.sources[PRESSURE + i];
            let c = SOURCE[PRESSURE + i];
            d.with_label_font(|d| d.text(34., y + 9., name, 12., TEXT));
            d.rect(116., y + 3., 250., 4., LINE);
            d.rect(116., y + 3., 250. * n, 4., c);
            d.text_right(422., y + 9., &format!("{:.0}%", 100. * n), 12., c);
        }
        let master = setup.zone.master();
        d.panel((16., 464., 858., 188.), PANEL, LINE);
        self.title(d, 34., 503., "Channel takeover", 15., TEXT);
        mpe.draw(d, |d| {
            choices::select(d, TAKEOVER, setup.takeover.label(), SKY, master.is_some());
        });
        for (i, (name, ink)) in [
            ("Master", GOLD),
            ("Following", AQUA),
            ("Held expression", IRIS),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 517. + i as f32 * 103.;
            d.circle(x, 498., 3., ink, true);
            d.with_label_font(|d| d.text(x + 10., 502., name, 11.5, MUTED));
        }
        for (i, [live, frozen]) in f.channel_voices.into_iter().enumerate() {
            let x = 31. + i as f32 * 52.;
            let ink = if master == Some(i) {
                GOLD
            } else if live > 0 {
                AQUA
            } else if frozen > 0 {
                IRIS
            } else {
                MUTED
            };
            d.panel_fill(
                (x, 537., 46., 96.),
                tint(
                    ink,
                    if live + frozen > 0 || master == Some(i) {
                        0.16
                    } else {
                        0.06
                    },
                ),
            );
            d.text_centered(x + 23., 570., &(i + 1).to_string(), 13., ink);
            let n = live + frozen;
            for j in 0..n {
                let cx = x + 23. + (j % 6) as f32 * 6.
                    - (n.saturating_sub(j / 6 * 6).min(6) - 1) as f32 * 3.;
                d.circle(
                    cx,
                    598. + (j / 6) as f32 * 7.,
                    2.3,
                    if j < live { AQUA } else { IRIS },
                    true,
                );
            }
        }
        self.title(d, 468., 97., "Tuning", 15., TEXT);
        d.text_right(856., 97., "A4  440 Hz", 12., MUTED);
        let label = setup
            .scale
            .as_ref()
            .map_or("Equal temperament", |s| s.name.as_str());
        let name = d.with_label_font(|d| d.fit_text(label, 380., 16.).into_owned());
        self.title(d, 468., 138., &name, 16., IRIS);
        if let Some(message) = self.assets.error {
            d.text(468., 166., message, 12., ROSE);
        } else {
            let size = setup.scale.as_ref().map_or(12, |s| s.degrees.len());
            d.text(468., 166., &format!("{size} steps"), 12., MUTED);
            if f.voices > 0 {
                d.text_right(
                    857.,
                    166.,
                    &format!("{:.2} Hz", 440. * ((f.note - 69.) / 12.).exp2()),
                    12.,
                    IRIS,
                );
            }
        }
        button(d, SCALE, "Load .scl", IRIS, setup.scale.is_some());
        button(d, EQUAL, "12-TET", IRIS, setup.scale.is_none());
    }
}
