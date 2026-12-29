use super::*;
use crate::{
    performance::{GlideMode, Mode, Zone},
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
        button(d, NEW_BANK, "New bank", AQUA, false);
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
            if new_bank { "Bank" } else { "Presets" },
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

            // Inline tag chips (up to 3) right-aligned before the star.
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
                if matches!(message, "Saved" | "Loaded" | "Imported" | "Bank created") {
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
        self.title(d, 546., 584., "MIDI assignment", 14., TEXT);
        let b = &self.browser;
        let design = self.controls.design.read();
        let learned = design.midi[b.target];
        let target = if b.target < 4 {
            format!("Macro {}", b.target + 1)
        } else {
            format!("Gravity {}", SLOTS[b.target - 4])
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

    pub(super) fn settings_panel(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        d.panel(SETTINGS_PANEL, PANEL, LINE);
        for y in [218., 352., 461., 555.] {
            d.line(546., y, 860., y, LINE, 1.);
        }
        self.midi_assignment(d);
        let mpe = self.state(Hit::Range);
        let priority = self.state(Hit::Priority);
        let override_mode = *self.controls.mode_override.read();
        let setup = self.controls.setup.read();
        self.title(d, 546., 94., "Voicing", 15., TEXT);
        let saved = format!("As saved · {}", setup.mode.label());
        for (r, mode) in VOICING {
            let label = mode.map(Mode::label).unwrap_or(&saved);
            button(d, r, label, AQUA, override_mode == mode);
        }
        priority.draw(d, |d| {
            choices::select(
                d,
                PRIORITY,
                &format!("Priority   {}", setup.priority.label()),
                AQUA,
                override_mode.unwrap_or(setup.mode) != Mode::Poly,
            );
        });
        let rate = setup.glide_mode == GlideMode::Rate;
        choices::select(d, GLIDE_MODE, setup.glide_mode.label(), AQUA, rate);
        choices::select(d, GLIDE_CURVE, setup.glide_curve.label(), AQUA, false);
        menu_icons::Icons::Response.draw(
            d,
            (
                GLIDE_CURVE.0 + GLIDE_CURVE.2 - 51.,
                GLIDE_CURVE.1 + GLIDE_CURVE.3 * 0.5,
            ),
            AQUA,
            setup.glide_curve as usize,
            &p.knobs,
        );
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
            let mut time = readout(GLIDE, p.knobs[GLIDE]);
            if rate && p.knobs[GLIDE] > 0. {
                time.push_str("/oct");
            }
            bar(d, GLIDE_BAR, "Glide", &time, p.knobs[GLIDE], AQUA);
            let (x, y, w, h) = GLIDE_BAR;
            let px = x + 3. + (w - 6.) * f.values[GLIDE];
            if (p.knobs[GLIDE] - f.values[GLIDE]).abs() > 0.001 {
                d.line(px, y + h - 14., px, y + h - 3., TEXT, 2.);
            }
        }
        self.title(d, 546., 246., "Expression", 14., TEXT);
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
        let p_ms = crate::timing::TIMES[setup.touch_persist as usize % crate::timing::TIMES.len()];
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
            let x = 546. + i as f32 * 167.;
            let n = f.sources[PRESSURE + i];
            let c = SOURCE[PRESSURE + i];
            d.with_label_font(|d| d.text(x, 339., name, 11.5, TEXT));
            slider_fill(d, (x + 54., 335., 58.), 4., 0., n, c);
            d.text_right(x + 147., 339., &format!("{:.0}%", 100. * n), 11., c);
        }
        let master = setup.zone.master();
        self.title(d, 546., 379., "Channel takeover", 14., TEXT);
        mpe.draw(d, |d| {
            choices::select(d, TAKEOVER, setup.takeover.label(), SKY, master.is_some());
        });
        for (x, name, ink) in [
            (550., "Master", GOLD),
            (635., "Following", AQUA),
            (734., "Held expression", IRIS),
        ] {
            d.circle(x, 446., 3., ink, true);
            d.with_label_font(|d| d.text(x + 9., 450., name, 11., MUTED));
        }
        for (i, [live, frozen]) in f.channel_voices.into_iter().enumerate() {
            let x = 546. + i as f32 * 19.75;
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
                (x, 396., 17.75, 38.),
                tint(
                    ink,
                    if live + frozen > 0 || master == Some(i) {
                        0.16
                    } else {
                        0.06
                    },
                ),
            );
            d.text_centered(x + 8.875, 409., &(i + 1).to_string(), 10., ink);
            // Four rows of four dots cover the full 16-voice pool.
            let n = live + frozen;
            for j in 0..n {
                let row = j / 4;
                let columns = (n - row * 4).min(4);
                let cx = x + 8.875 + 3.7 * (j % 4) as f32 - 1.85 * (columns - 1) as f32;
                d.circle(
                    cx,
                    416. + row as f32 * 4.,
                    1.55,
                    if j < live { AQUA } else { IRIS },
                    true,
                );
            }
        }

        self.title(d, 546., 483., "Tuning", 14., TEXT);
        d.text_right(860., 483., "A4  440 Hz", 11., MUTED);
        if f.voices > 0 {
            let hz = 440. * ((f.note - 69.) / 12.).exp2();
            d.text_right(770., 483., &format!("{hz:.2} Hz"), 11., IRIS);
        }
        if let Some(message) = self.assets.error {
            d.text(546., 507., message, 12., ROSE);
        } else {
            let (name, size) = setup.scale.as_ref().map_or(("Equal temperament", 12), |s| {
                (s.name.as_str(), s.degrees.len())
            });
            d.with_label_font(|d| {
                let name = d.fit_text(name, 230., 12.).into_owned();
                d.text(546., 507., &name, 12., TEXT);
            });
            d.text_right(860., 507., &format!("{size} steps"), 11., MUTED);
        }
        button(d, SCALE, "Load .scl", IRIS, setup.scale.is_some());
        button(d, EQUAL, "12-TET", IRIS, setup.scale.is_none());
    }
}
