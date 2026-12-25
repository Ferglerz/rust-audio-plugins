//! Three live oscillators. The name beside each engine opens its detail editor.
use super::*;

impl Surface {
    pub(super) fn oscillators(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let library = self.controls.view_library();
        let k = &f.values;
        let source = self.source();
        for (j, pos) in POSITIONS.into_iter().enumerate() {
            let ink = color(pos);
            let r = osc_column(j);
            let y = r.1;
            d.panel_fill(r, PANEL);
            d.rect(r.0 + 9., y + 13., 3., 13., ink);
            self.title(
                d,
                r.0 + 16.,
                y + 24.,
                ["Osc A", "Osc B", "Osc C"][j],
                13.,
                ink,
            );

            let kind = library.engines[j];
            choices::engine_button(d, osc_engine(j), kind, ink);
            let edit = osc_edit(j);
            if d.is_hovered(edit) {
                d.panel_fill(edit, tint(ink, 0.12));
            }
            let name = if kind.file() {
                library.clips[j]
                    .as_ref()
                    .map_or("Load WAV", |v| v.name.as_str())
            } else if kind == Kind::Table {
                library.tables[j]
                    .as_ref()
                    .map_or(sources::TABLE_NAMES[j], |t| t.drawing.name.as_str())
            } else if kind == Kind::Additive {
                "Harmonics"
            } else {
                "Edit"
            };
            d.with_label_font(|d| {
                let label = d.fit_text(name, edit.2 - 16., 11.).into_owned();
                d.text_middle(
                    edit.0 + 2.,
                    edit.1 + edit.3 * 0.5,
                    &label,
                    11.,
                    if d.is_hovered(edit) { ink } else { TEXT },
                );
            });
            chevron(d, edit, ink);

            let mut r = osc_wave(j);
            if primary(j, kind).is_none() {
                r.3 += 36.
            }
            let (x, y, w, h) = r;
            plots::grid(d, r, 8);
            if !kind.cyclic() {
                self.generator_plot(d, f, &library, j, kind, r, ink)
            } else {
                let u = stack(j);
                let drive = DRIVES[j];
                let model = kind as usize;
                let mut dry = [(0., 0.); 241];
                let points: [_; 241] = std::array::from_fn(|i| {
                    let t = i as f32 / 240.;
                    let sample = crate::voice::engine_sample(model, t, k[pos], || {
                        library.preview(j, k[pos], t, k[u + 3], k[u + 4])
                    });
                    let point = |amp: f32| {
                        (
                            x + 2. + (w - 4.) * t,
                            y + h * 0.5 - amp.clamp(-1., 1.) * (h * 0.5 - 4.),
                        )
                    };
                    dry[i] = point(sample);
                    point(crate::waves::shape(
                        sample,
                        k[drive],
                        k[drive + 1],
                        k[curve_y(drive)],
                    ))
                });
                if k[drive] > 0.001 {
                    d.poly(&dry, tint(MUTED, 0.5), 1.);
                }
                d.area(&points, y + h * 0.5, tint(ink, 0.10));
                plots::glow(d, &points, ink);
            }
            if kind.live() {
                let bus = library.input_bus[j];
                choices::select(
                    d,
                    osc_bus_btn(j),
                    if bus == 0 { "Main in" } else { "Aux in" },
                    ink,
                    true,
                );
                button(d, osc_capture_sample(j), "→ Sample", ink, false);
                button(d, osc_capture_table(j), "→ Table", ink, false);
                continue;
            }
            let Some((pos, name)) = primary(j, kind) else {
                continue;
            };
            let state = self.knob_state(pos);
            state.draw(d, |d| {
                let r = osc_position(j);
                let (v, label, c) = if let Some(s) = source {
                    let depth = p.depth[s][pos];
                    (
                        0.5 + depth * 0.5,
                        format!("{:+.1}%", depth * 100.),
                        SOURCE[s],
                    )
                } else {
                    (p.knobs[pos], readout(pos, p.knobs[pos]), ink)
                };
                if !state.blocked() && (d.is_hovered(osc_wave(j)) || source.is_some()) {
                    d.outline(osc_wave(j), tint(c, 0.55));
                }
                bar(d, r, name, &label, v, c);
                if source.is_none() {
                    route_dots(d, p, pos, r, name, 12., d.text_width(&label, 12.));
                    if (v - k[pos]).abs() > 0.002 {
                        d.circle(
                            r.0 + 3. + k[pos] * (r.2 - 6.),
                            r.1 + r.3 - 8.5,
                            2.7,
                            TEXT,
                            true,
                        );
                    }
                }
            });
        }
        d.panel_fill((16., 541., 242., 111.), PANEL);
        d.panel_fill((266., 541., 608., 111.), PANEL);
        self.knob_state(SHAPE)
            .draw(d, |d| self.transfer_curve(d, p, f));
    }

    pub(super) fn osc_field(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        key: usize,
        r: Rect,
        label: &str,
    ) {
        let (x, y, w, h) = r;
        let (c, text, n) = self.field_value(p, key);
        let hover = d.is_hovered(r);
        d.panel_fill(r, tint(c, if hover { 0.14 } else { 0.045 }));
        d.with_label_font(|d| d.text(x + 5., y + 15., label, 11.5, TEXT));
        d.text_right(x + w - 5., y + 29., &text, 11., c);
        let live = f.values[key];
        let tuning = matches!(key, 1 | 2 | 6 | 7 | 43 | 44);
        let start = if tuning || self.source().is_some() {
            0.5
        } else {
            0.
        };
        let at = |n: f32| x + 4. + n * (w - 8.);
        d.line(at(0.), y + h - 2., at(1.), y + h - 2., LINE, 1.);
        d.line(at(start), y + h - 2., at(n), y + h - 2., c, 2.);
        if self.source().is_none() {
            route_dots(d, p, key, r, label, 11.5, 0.);
            if (live - n).abs() > 0.002 {
                d.circle(at(live), y + h - 2., 2., TEXT, true);
            }
        }
    }

    fn field_value(&self, p: &Patch, key: usize) -> (Ink, String, f32) {
        if let Some(s) = self.source() {
            let depth = p.depth[s][key];
            (
                SOURCE[s],
                format!("{:+.1}%", depth * 100.),
                0.5 + 0.5 * depth,
            )
        } else {
            (color(key), readout(key, p.knobs[key]), p.knobs[key])
        }
    }

    pub(super) fn drive_field(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        key: usize,
        r: Rect,
        label: &str,
    ) {
        let (x, y, w, h) = r;
        let (ink, text, n) = self.field_value(p, key);
        let graph = (x, y + 19., w, h - 22.);
        plots::shaper(d, graph, key, f, ink);
        d.with_label_font(|d| d.text(x, y + 13., label, 11.5, TEXT));
        d.text_right(x + w, y + 13., &text, 11., ink);
        if d.is_hovered(r) || self.source().is_some() {
            d.outline(graph, tint(ink, 0.55));
        }
        let start = if self.source().is_some() { 0.5 } else { 0. };
        d.line(x, y + h - 1., x + w, y + h - 1., LINE, 2.);
        d.line(x + w * start, y + h - 1., x + w * n, y + h - 1., ink, 2.);
        if self.source().is_none() {
            route_dots(d, p, key, r, label, 11.5, d.text_width(&text, 11.));
            if (n - f.values[key]).abs() > 0.002 {
                d.circle(x + w * f.values[key], y + h - 1., 2.5, TEXT, true);
            }
        }
    }
}

pub(super) fn route_dots(
    d: &mut Draw,
    p: &Patch,
    key: usize,
    (x, y, w, _): Rect,
    label: &str,
    size: f32,
    reserved: f32,
) {
    let start = if label.is_empty() {
        w
    } else {
        d.with_label_font(|d| d.text_width(label, size)) + 11.
    };
    let count = p.depth.iter().filter(|row| row[key].abs() > 1e-5).count();
    let (x, y) = if start + 5. * count as f32 + reserved + 4. <= w {
        (x + start, y + 10.)
    } else {
        (x + 3., y)
    };
    let mut dx = 0.;
    for (s, c) in SOURCE.into_iter().enumerate() {
        if p.depth[s][key].abs() > 1e-5 {
            d.circle(x + dx, y, 1.5, c, true);
            dx += ((w - 6.) / SOURCES.len() as f32).min(5.);
        }
    }
}
