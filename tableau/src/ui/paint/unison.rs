use super::*;
use crate::unison::{baseline, osc_range, SpreadRow};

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
    /// Draw a compact 16-voice spread bar grid (used by Source Envelopes Amp timing and Filter cutoff spread).
    pub(super) fn draw_inline_spread(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        target: SpreadRow,
        slider_rect: Rect,
        grid_rect: Rect,
        label: &str,
        ink: Ink,
    ) {
        let key = target.key();
        let (x, y, w, h) = slider_rect;
        let (value, n, c) = if let Some(s) = self.source() {
            let depth = p.depth[s][key];
            (
                format!("{:+.0}%", depth * 100.),
                0.5 + depth * 0.5,
                SOURCE[s],
            )
        } else {
            (readout(key, p.knobs[key]), p.knobs[key], ink)
        };
        if d.is_hovered(slider_rect) {
            d.panel_fill(slider_rect, tint(c, 0.10));
        }
        if self.source().is_some() || matches!(self.drag, Some(Drag::Route(_))) {
            d.outline(
                slider_rect,
                tint(c, if d.is_hovered(slider_rect) { 0.85 } else { 0.35 }),
            );
        }
        d.with_label_font(|d| d.text(x + 4., y + 12., label, 11.5, TEXT));
        d.text_right(x + w - 4., y + 12., &value, 11., c);
        let start = if self.source().is_some() { 0.5 } else { 0. };
        slider_fill(d, (x + 4., y + h - 7., w - 8.), 5., start, n, c);
        if self.source().is_none() {
            let reserved = d.text_width(&value, 11.) + 6.;
            super::oscillators::route_dots(d, p, key, slider_rect, label, 11.5, reserved);
        }

        // 16-voice offset bars
        let (gx, gy, gw, gh) = grid_rect;
        let design = self.controls.view_design();
        let selected = match self.drag {
            Some(Drag::Offset {
                target: t, voice, ..
            }) if t == target => Some(voice),
            _ => match self.hovered() {
                Some(Hit::Offset(t, v)) if t == target => Some(v),
                _ => None,
            },
        };
        let zero = gy + gh * 0.5;
        let half_h = (gh - 6.) * 0.5;
        let travel = f.values[key];
        d.line(gx, zero, gx + gw, zero, LINE, 1.);
        for v in 0..16 {
            self.state(Hit::Offset(target, v)).draw(d, |d| {
                let mid = gx + (v as f32 + 0.5) * gw / 16.;
                let active = f.cards & (1 << v) != 0;
                let focus = selected == Some(v);
                let coeff = design.offsets.coeff(target, v);
                let end = zero - half_h * coeff;
                if focus {
                    d.panel_fill((mid - gw / 32., gy, gw / 16., gh), tint(ink, 0.14));
                }
                let col = if focus || active {
                    ink
                } else {
                    tint(ink, 0.55)
                };
                d.line(mid, gy + 3., mid, gy + gh - 3., LINE, 1.);
                d.line(mid, zero, mid, end, tint(col, 0.22), 6.);
                d.line(mid, zero, mid, zero - half_h * coeff * travel, col, 5.5);
                if (coeff - baseline(target, v)).abs() > 0.001 {
                    d.rect(mid - 3., end - 1.2, 6., 2.4, ink);
                }
            });
        }
    }

    pub(super) fn unison(&self, d: &mut Draw, p: &Patch, f: &Frame, j: usize) {
        let k = &f.values;
        let design = self.controls.view_design();
        let count = self.effective_voices(j, k);
        let accent = super::color(POSITIONS[j]);
        let dimmed = d.dimmed;
        let bypass = self.controls.library.read().bypass[j];
        d.dimmed |= bypass;
        for (r, label) in [
            (LOW_PANEL, "Sub"),
            (HIGH_PANEL, "Upper"),
            (PITCH_MOTION, "Analog drift"),
        ] {
            self.title(d, r.0 + 13., r.1 + 19., label, 13., accent);
        }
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
            Some(Drag::Offset {
                target: SpreadRow::Osc { osc, row, stack },
                voice,
                ..
            }) if osc == j => Some((row, stack, voice)),
            _ => match self.hovered() {
                Some(Hit::Offset(SpreadRow::Osc { osc, row, stack }, v)) if osc == j => {
                    Some((row, stack, v))
                }
                _ => None,
            },
        };
        let heading = |d: &mut Draw, x, label: &str| self.title(d, x, top + 21., label, 12., TEXT);
        heading(
            d,
            SPREAD_PANEL.0 + 10.,
            if self.source().is_some() {
                "Route depth"
            } else {
                ["Osc A spread", "Osc B spread", "Osc C spread"][j]
            },
        );
        let notes = offset_grid(0, false);
        let lanes = offset_grid(0, true);
        let divider = (notes.0 + notes.2 + lanes.0) * 0.5;
        d.line(
            divider,
            top + 7.,
            divider,
            SPREAD_PANEL.1 + SPREAD_PANEL.3 - 6.,
            LINE,
            1.,
        );
        heading(d, notes.0, "Notes");
        heading(d, lanes.0, "Lanes");
        d.text_right(
            notes.0 + notes.2 - 5.,
            top + 21.,
            &format!("{} / 16", f.voices),
            11.,
            MUTED,
        );
        d.text_right(
            lanes.0 + lanes.2,
            top + 21.,
            &format!("{count} / 16"),
            11.,
            MUTED,
        );
        d.text_right(
            end,
            top + 21.,
            &selected.map_or("Range".into(), |(_, stack, v)| {
                format!("{} {:02}", if stack { "Lane" } else { "Note" }, v + 1)
            }),
            11.,
            TEXT,
        );
        let mix = if count > 1 { 0.5 } else { 0. };
        for (row, label) in SPREAD_LABELS.into_iter().enumerate() {
            let target = SpreadRow::Osc {
                osc: j,
                row,
                stack: false,
            };
            let key = target.key();
            let r = spread_row(row);
            let y = r.1;
            let ink = color(SpreadRow::Osc { osc: 0, row, stack: false }.key());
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
            d.with_label_font(|d| d.text(r.0 + 5., y + 16., label, 12., TEXT));
            d.text_right(r.0 + r.2 - 5., y + 32., &value, 11., c);
            slider_fill(d, (r.0 + 7., y + 43., r.2 - 14.), 6., 0., n, c);
            if self.source().is_none() {
                let step = ((r.2 - 14.) / SOURCES.len() as f32).min(6.);
                for (i, _) in p
                    .depth
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a[key].abs() > 1e-5)
                {
                    d.circle(r.0 + 7. + i as f32 * step, y + 52., 1.6, SOURCE[i], true);
                }
            }
            let limit = osc_range(k, j, row) * if row == 1 { 200. } else { 100. };
            let unit = if row == 0 { " ct" } else { "%" };
            let coeff = selected.map(|(_, stack, v)| {
                design
                    .offsets
                    .coeff(SpreadRow::Osc { osc: j, row, stack }, v)
            });
            let value = if let Some(n) = coeff {
                format!("{:+.1}{unit}", n * limit)
            } else {
                format!("{}{limit:.1}{unit}", if row == 2 { "−" } else { "±" })
            };
            d.text_right(end, y + 36., &value, 11., ink);
        }
        for stack in [false, true] {
            for row in 0..3 {
                let target = SpreadRow::Osc { osc: j, row, stack };
                let (x, y, w, h) = offset_grid(row, stack);
                let ink = color(SpreadRow::Osc { osc: 0, row, stack: false }.key());
                let level = row == 2;
                let zero = if level { y + 6. } else { y + h / 2. };
                let height = offset_travel(row);
                let travel = osc_range(k, j, row) / [0.4, 0.5, 0.6][row];
                d.line(x, zero, x + w, zero, LINE, 1.);
                for v in 0..16 {
                    self.state(Hit::Offset(target, v)).draw(d, |d| {
                        let mid = x + (v as f32 + 0.5) * w / 16.;
                        let active = if stack {
                            v < count && count > 1
                        } else {
                            f.cards & (1 << v) != 0
                        };
                        let focus = selected.is_some_and(|(_, st, i)| i == v && stack == st);
                        let coeff = design.offsets.coeff(target, v);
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
                        if (coeff - baseline(target, v)).abs() > 0.001 {
                            d.rect(mid - 4., end - 1.5, 8., 3., ink);
                        }
                        // On each active lane show all sounding cards after the balance.
                        if stack && active {
                            for card in 0..16 {
                                if f.cards & (1 << card) != 0 {
                                    let poly = design.offsets.coeff(
                                        SpreadRow::Osc {
                                            osc: j,
                                            row,
                                            stack: false,
                                        },
                                        card,
                                    );
                                    d.circle(
                                        mid,
                                        zero - height * (poly * (1. - mix) + coeff * mix) * travel,
                                        2.3,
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
        d.dimmed = dimmed;
    }
}
