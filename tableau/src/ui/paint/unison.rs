use super::*;
use crate::unison::{baseline, range, row_key};

pub(super) fn color(key: usize) -> Ink {
    match key {
        241 => AQUA,
        242 => APRICOT,
        246 => SKY,
        247 => LIME,
        243 => GOLD,
        _ => IRIS,
    }
}
impl Surface {
    pub(super) fn voices(&self, d: &mut Draw, j: usize, p: &Patch, r: Rect) {
        let key = stack(j);
        let extra = EXTRA_VOICES + j;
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
            labeled_dial(d, &layout, "Voices", &format!("{count}×"), 0., value, c);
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
        let accent = super::color(POSITIONS[j]);
        let dimmed = d.dimmed;
        let bypass = self.controls.library.read().bypass[j];
        d.dimmed |= bypass;
        for (r, label) in [
            (
                STACK_PANEL,
                ["Osc A Unison", "Osc B Unison", "Osc C Unison"][j],
            ),
            (LOW_PANEL, "Sub"),
            (HIGH_PANEL, "Upper"),
            (PITCH_MOTION, "Drift"),
        ] {
            self.title(d, r.0 + 13., r.1 + 19., label, 13., accent);
        }
        let status = if !cyclic {
            "Single voice".into()
        } else if design.eco {
            let requested = voice_count(j, &p.knobs);
            format!("Eco {requested}× → {count}×")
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
        let end = SPREAD_PANEL.0 + SPREAD_PANEL.2 - 10.;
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
            SPREAD_PANEL.0 + 10.,
            if self.source().is_some() {
                "Route depth"
            } else {
                "Voice spread"
            },
        );
        let notes = offset_grid(0);
        let lanes = offset_grid(5);
        let divider = (notes.0 + notes.2 + lanes.0) * 0.5;
        d.line(divider, top + 7., divider, spread_row(3).1 - 3., LINE, 1.);
        heading(d, notes.0, "Notes");
        heading(d, lanes.0, "Lanes");
        d.text_right(
            notes.0 + notes.2 - 5.,
            top + 21.,
            &format!("{:.0}%  ·  {} / 16", (1. - mix) * 100., f.voices),
            11.,
            MUTED,
        );
        d.text_right(
            lanes.0 + lanes.2,
            top + 21.,
            &format!("{:.0}%  ·  {count} / 16", mix * 100.),
            11.,
            MUTED,
        );
        d.text_right(
            end,
            top + 21.,
            &selected.map_or("Range".into(), |(row, v)| {
                format!("{} {:02}", if row >= 5 { "Lane" } else { "Note" }, v + 1)
            }),
            11.,
            TEXT,
        );
        for (row, label) in SPREAD_LABELS.into_iter().enumerate() {
            d.dimmed = dimmed || (bypass && row < 3);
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
            d.line(SPREAD_PANEL.0 + 10., y - 1., end, y - 1., LINE, 1.);
            if d.is_hovered(r) {
                d.panel_fill(r, tint(c, 0.1));
            }
            // Stack the readouts to keep all sixteen lane targets 12 units wide.
            d.with_label_font(|d| d.text(r.0 + 5., y + 14., label, 12., TEXT));
            d.text_right(r.0 + r.2 - 5., y + 28., &value, 11., c);
            slider_fill(d, (r.0 + 7., y + 37., r.2 - 14.), 6., 0., n, c);
            if self.source().is_none() {
                let step = ((r.2 - 14.) / SOURCES.len() as f32).min(6.);
                for (i, _) in p
                    .depth
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a[key].abs() > 1e-5)
                {
                    d.circle(r.0 + 7. + i as f32 * step, y + 45., 1.6, SOURCE[i], true);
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
            d.text_right(end, y + 32., &value, 11., ink);
        }
        for row in 0..8 {
            d.dimmed = dimmed || (bypass && row % 5 < 3);
            let (x, y, w, h) = offset_grid(row);
            let stack = row >= 5;
            let ink = color(row_key(0, row % 5));
            let level = row % 5 == 2;
            let zero = if level { y + 6. } else { y + h / 2. };
            let height = offset_travel(row);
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
        d.dimmed = dimmed;
    }
}
