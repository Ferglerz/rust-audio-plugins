use super::*;
use crate::{
    performance::{Mode, Zone},
    program::FACTORY,
};

impl Surface {
    pub(super) fn library_page(&self, d: &mut Draw) {
        let current = self.controls.setup.read().name.clone();
        d.panel((16., 64., 314., 588.), PANEL, LINE);
        d.panel((346., 64., 528., 588.), PANEL, LINE);
        self.title(d, 32., 100., "Factory", 17., TEXT);
        self.title(d, 362., 100., "User", 17., TEXT);
        let b = &self.browser;
        if let Some(name) = &b.naming {
            d.rect(420., 78., 310., 32., BG);
            d.outline((420., 78., 310., 32.), AQUA);
            let text = d.fit_text(&format!("{name}│"), 294., 13.).into_owned();
            d.text(428., 99., &text, 13., TEXT);
        } else {
            let count = b.paths.len();
            let label = if count == 1 { "preset" } else { "presets" };
            d.text_right(723., 99., &format!("{count} {label}"), 12., MUTED);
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
        scroll::List::Factory.draw(d, b.factory, FACTORY.len(), PRESET_ROWS);
        scroll::List::User.draw(d, b.first, b.paths.len(), PRESET_ROWS);
        d.text_right(311., 99., &format!("{} presets", FACTORY.len()), 12., MUTED);
        for i in 0..PRESET_ROWS {
            for user in [false, true] {
                let r = preset_row(i, user);
                let (x, y, w, h) = r;
                let n = if user { b.first + i } else { b.factory + i };
                let name = if user {
                    let Some(file) = b.paths.get(n) else {
                        continue;
                    };
                    file.file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                } else {
                    FACTORY[n].to_string()
                };
                let active = current == name;
                let c = if user { IRIS } else { AQUA };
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
                }
                d.text(x + 12., y + 24., &format!("{:02}", n + 1), 11., c);
                let name = d.with_label_font(|d| {
                    d.fit_text(&name, w - if user { 194. } else { 74. }, 13.)
                        .into_owned()
                });
                d.with_label_font(|d| d.text(x + 45., y + 25., &name, 13., TEXT));
                if user {
                    let (category, star) = b.tags(&b.paths[n]);
                    choices::select(
                        d,
                        tag_rect(i, false),
                        if category < 2 {
                            "Tag"
                        } else {
                            CATEGORIES.get(category).copied().unwrap_or("Tag")
                        },
                        IRIS,
                        category > 1,
                    );
                    button(d, tag_rect(i, true), "Fav", GOLD, star);
                }
                if active && !user {
                    d.circle(x + w - 17., y + 20., 3.5, c, true);
                }
            }
        }
        d.text(32., 579., "Load from preset", 12., MUTED);
        choices::select(
            d,
            library_option(LibraryControl::Component),
            IMPORTS[b.component],
            AQUA,
            b.component > 0,
        );
        choices::select(
            d,
            library_option(LibraryControl::Category),
            CATEGORIES[b.filter],
            IRIS,
            b.filter > 0,
        );
        if b.paths.is_empty() {
            d.text_centered(609., 284., "No saved presets", 14., MUTED);
        }
        button(d, REFRESH, "Refresh", IRIS, false);
        if let Some(message) = b.status {
            d.text(
                363.,
                623.,
                message,
                12.,
                if matches!(message, "Saved" | "Loaded") {
                    AQUA
                } else {
                    ROSE
                },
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
