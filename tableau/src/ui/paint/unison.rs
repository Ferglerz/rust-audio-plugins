use super::*;
use crate::unison::{baseline, range, row_key};

pub(super) fn color(key: usize) -> Ink {
    match key {
        241 => AQUA,
        242 => APRICOT,
        246 => SKY,
        247 => LIME,
        243..=245 => GOLD,
        _ => IRIS,
    }
}
impl Surface {
    pub(in crate::ui) fn stack_summary(&self, d: &mut Draw, f: &Frame, j: usize, detail: bool) {
        let r = stack_link(j, detail);
        let (x, y, w, h) = r;
        let c = super::color(POSITIONS[j]);
        let count = self.effective_voices(j, &f.values);
        let u = stack(j);
        let (detune, width) = (f.values[u + 1], f.values[u + 2]);
        d.panel(
            r,
            tint(c, if d.is_hovered(r) { 0.11 } else { 0.035 }),
            if d.is_hovered(r) { c } else { LINE },
        );
        self.title(d, x + 12., y + 20., "Unison", 12., TEXT);
        d.text_right(x + w - 23., y + 20., &format!("{count}×"), 12., c);
        chevron(d, (x, y + 3., w - 2., 25.), c);
        let mid = x + w * 0.5;
        let cy = y + 45.;
        d.line(x + 12., cy, x + w - 12., cy, LINE, 1.);
        for i in 0..count {
            let side = if count == 1 {
                0.
            } else {
                2. * i as f32 / (count - 1) as f32 - 1.
            };
            let px = mid + side * (w * 0.42 * width).max((count - 1) as f32 * 3.);
            let py = cy - side * detune * 13.;
            d.line(px, cy, px, py, c, 1.5);
            d.circle(px, py, 3., c, true);
        }
        let c = if count > 1 { c } else { MUTED };
        d.text(x + 12., y + h - 9., &readout(u + 1, detune), 11., c);
        d.text_right(
            x + w - 12.,
            y + h - 9.,
            &format!("{:.0}% wide", width * 100.),
            11.,
            c,
        );
    }
    pub(super) fn voices(&self, d: &mut Draw, j: usize, p: &Patch, r: Rect) {
        let key = stack(j);
        let extra = cross(j) + 3;
        if let Some(s) = self.source() {
            for (i, name) in [(key, "Base"), (extra, "Added")] {
                let rect = voice_depth_rect(r, i != key);
                let depth = p.depth[s][i];
                self.knob_state(i).draw(d, |d| {
                    bar(
                        d,
                        rect,
                        name,
                        &format!("{:+.0}%", 100. * depth),
                        0.5 + 0.5 * depth,
                        SOURCE[s],
                    );
                });
            }
            return;
        }
        self.knob_state(key).draw(d, |d| {
            let eco = self.controls.design.read().eco;
            let count = if eco {
                lanes(p.knobs[key])
            } else {
                voice_count(j, &p.knobs)
            };
            let value = (count - 1) as f32 / if eco { 3. } else { 15. };
            let mut layout = KnobLayout::new(r).with_text_sizes(12., 11.5);
            layout.radius = 18.;
            layout.cy = r.1 + 45.;
            layout.label_y = r.1 + 14.;
            layout.value_y = r.1 + 82.;
            let c = super::color(key);
            if d.is_hovered(r) {
                d.soft_circle(layout.cx, layout.cy, 33., tint(c, 0.28));
            }
            d.knob_with_layout(&layout, "Voices", &format!("{count}×"), value, c, false);
            let mut dot = 0;
            for (s, &ink) in SOURCE.iter().enumerate() {
                if p.depth[s][key].abs() > 1e-5 || p.depth[s][extra].abs() > 1e-5 {
                    d.circle(
                        layout.cx + 27. + (dot / 7) as f32 * 5.,
                        layout.cy - 14. + (dot % 7) as f32 * 5.,
                        2.,
                        ink,
                        true,
                    );
                    dot += 1;
                }
            }
        });
    }

    pub(super) fn unison(&self, d: &mut Draw, p: &Patch, f: &Frame, j: usize) {
        let k = &f.values;
        let design = self.controls.view_design();
        let cyclic = self.engines()[j].cyclic();
        let count = self.effective_voices(j, k);
        for osc in 0..3 {
            let c = super::color(POSITIONS[osc]);
            let r = unison_tab(osc);
            d.panel_fill(r, PANEL);
            quiet(d, r, &format!("Osc {}", OSC_NAMES[osc]), c, j == osc);
            if j == osc {
                d.rect(r.0, r.1 + r.3 - 2., r.2, 2., c);
            }
        }
        let accent = super::color(POSITIONS[j]);
        // The stack controls join the lane graph along its column boundary.
        d.panel_fill(SPREAD_PANEL, PANEL);
        d.rect(
            STACK_PANEL.0,
            STACK_PANEL.1 + STACK_PANEL.3 - 10.,
            STACK_PANEL.2,
            SPREAD_PANEL.1 - (STACK_PANEL.1 + STACK_PANEL.3) + 20.,
            PANEL,
        );
        for (r, label, c) in [
            (STACK_PANEL, "Unison", accent),
            (LOW_PANEL, "Sub", accent),
            (HIGH_PANEL, "Upper", accent),
            (PITCH_MOTION, "Drift", accent),
            (VOICE_CHARACTER, "Shared character", GOLD),
        ] {
            d.panel_fill(r, PANEL);
            self.title(d, r.0 + 13., r.1 + 19., label, 13., c);
        }
        let status = if !cyclic {
            "Single-voice engine".into()
        } else if design.eco {
            let requested = voice_count(j, &p.knobs);
            format!("{requested}× → {count}× · Eco")
        } else if count == 1 {
            "Single voice".into()
        } else if count != voice_count(j, &p.knobs) {
            format!("{count}× live")
        } else {
            String::new()
        };
        d.text_right(
            STACK_PANEL.0 + STACK_PANEL.2 - 15.,
            STACK_PANEL.1 + 19.,
            &status,
            11.5,
            TEXT,
        );
        for (r, keys) in [(LOW_PANEL, LOWER[j]), (HIGH_PANEL, UPPER[j])] {
            let wave: [_; 49] = std::array::from_fn(|i| {
                let t = i as f32 / 48.;
                (
                    r.0 + r.2 - 83. + t * 68.,
                    r.1 + 15. - 7. * crate::waves::lfo(t, k[keys[1]]),
                )
            });
            d.poly(&wave, if k[keys[0]] > 0. { accent } else { MUTED }, 1.5);
        }
        let top = SPREAD_PANEL.1;
        d.line(STACK_PANEL.0 + 12., top, 862., top, LINE, 1.);
        let selected = match self.drag {
            Some(Drag::Offset { row, voice, .. }) => Some((row, voice)),
            _ => match self.hovered() {
                Some(Hit::Offset(_, row, v)) => Some((row, v)),
                _ => None,
            },
        };
        let mix = if count > 1 { k[DRIFT_MIX + j] } else { 0. };
        let heading = |d: &mut Draw, x, label: &str| self.title(d, x, top + 21., label, 12., TEXT);
        heading(
            d,
            30.,
            if self.source().is_some() {
                "Route depth"
            } else {
                "Voice spread"
            },
        );
        heading(d, 203., "Played notes");
        heading(d, 497., "Stack lanes");
        d.line(
            STACK_PANEL.0,
            top + 7.,
            STACK_PANEL.0,
            spread_row(3).1 - 3.,
            LINE,
            1.,
        );
        d.panel_fill((23., spread_row(3).1, 843., 102.), tint(GOLD, 0.035));
        d.text_right(
            474.,
            top + 21.,
            &format!("{:.0}%  ·  {} / 16", (1. - mix) * 100., f.voices),
            11.,
            MUTED,
        );
        d.text_right(
            769.,
            top + 21.,
            &format!("{:.0}%  ·  {count} / 16", mix * 100.),
            11.,
            MUTED,
        );
        d.text_right(
            859.,
            top + 21.,
            &selected.map_or("Range".into(), |(row, v)| {
                format!("{} {:02}", if row >= 5 { "Lane" } else { "Note" }, v + 1)
            }),
            11.,
            TEXT,
        );
        for (row, label) in SPREAD_LABELS.into_iter().enumerate() {
            let key = row_key(j, row);
            let r = spread_row(row);
            let y = r.1;
            let ink = color(row_key(0, row));
            let (value, n, c) = if let Some(s) = self.source() {
                let depth = p.depth[s][key];
                (
                    format!("{:+.1}%", depth * 100.),
                    0.5 + depth * 0.5,
                    SOURCE[s],
                )
            } else {
                (readout(key, p.knobs[key]), p.knobs[key], ink)
            };
            d.line(28., y - 1., 862., y - 1., LINE, 1.);
            if d.is_hovered(r) {
                d.panel_fill(r, tint(c, 0.1));
            }
            bar(d, (r.0 + 4., y + 6., r.2 - 8., 40.), label, &value, n, c);
            if self.source().is_none() {
                for (i, _) in p
                    .depth
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a[key].abs() > 1e-5)
                {
                    d.circle(r.0 + 7. + i as f32 * 7., y + 45., 1.6, SOURCE[i], true);
                }
            }
            let limit = range(k, j, row) * if row == 1 { 200. } else { 100. };
            let unit = if row == 0 { " ct" } else { "%" };
            let coeff = selected
                .filter(|&(which, _)| row < 3 || which < 5)
                .map(|(which, v)| {
                    design
                        .offsets
                        .coefficient(j, if which >= 5 { 5 + row } else { row }, v)
                });
            let value = if let Some(n) = coeff {
                format!("{:+.1}{unit}", n * limit)
            } else {
                format!("{}{limit:.1}{unit}", if row == 2 { "−" } else { "±" })
            };
            d.text_right(859., y + 29., &value, 11., ink);
        }
        for row in 0..8 {
            let (x, y, w, h) = offset_grid(row);
            let stack = row >= 5;
            let ink = color(row_key(0, row % 5));
            let level = row % 5 == 2;
            let zero = if level { y + 6. } else { y + h / 2. };
            let height = if level { h - 12. } else { h / 2. - 6. };
            let travel = range(k, j, row % 5) / [0.4, 0.5, 0.6, 0.15, 0.1125][row % 5];
            d.line(x, zero, x + w, zero, LINE, 1.);
            for v in 0..16 {
                self.state(Hit::Offset(j, row, v)).draw(d, |d| {
                    let mid = x + (v as f32 + 0.5) * w / 16.;
                    let active = if stack {
                        v < count && count > 1
                    } else {
                        f.cards & (1 << v) != 0
                    };
                    let focus = selected.is_some_and(|(which, i)| i == v && stack == (which >= 5));
                    let coeff = design.offsets.coefficient(j, row, v);
                    let end = zero - height * coeff;
                    if focus {
                        d.panel_fill((mid - w / 32., y, w / 16., h), tint(ink, 0.13));
                    }
                    let c = if focus || active {
                        ink
                    } else {
                        tint(ink, if stack { 0.34 } else { 0.6 })
                    };
                    d.line(mid, y + 5., mid, y + h - 5., LINE, 1.);
                    d.line(mid, zero, mid, end, tint(c, 0.18), 8.);
                    d.line(mid, zero, mid, zero - height * coeff * travel, c, 7.);
                    d.line(mid - 4., end, mid + 4., end, c, 1.8);
                    if (coeff - baseline(row, v)).abs() > 0.001 {
                        d.rect(mid - 4., end - 1.5, 8., 3., ink);
                    }
                    // On each active lane show all sounding cards after the balance.
                    if stack && active {
                        for card in 0..16 {
                            if f.cards & (1 << card) != 0 {
                                let poly = design.offsets.coefficient(j, row - 5, card);
                                d.circle(
                                    mid,
                                    zero - height * travel * (poly * (1. - mix) + coeff * mix),
                                    1.7,
                                    TEXT,
                                    true,
                                );
                            }
                        }
                    }
                });
            }
        }
    }
}
