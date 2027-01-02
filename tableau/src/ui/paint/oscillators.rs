//! The selected tab on the left shares its outline with the editor on the right.
use super::*;

pub(super) fn draw_power(d: &mut Draw, power: Rect, ink: Ink, bypass: bool) {
    let (cx, cy) = (power.0 + 12., power.1 + 13.);
    if d.is_hovered(power) {
        d.circle(cx, cy, 11., tint(ink, 0.17), true);
    }
    let arc: [_; 31] = std::array::from_fn(|i| {
        let a = 0.58 + i as f32 * (std::f32::consts::TAU - 1.16) / 30.;
        (cx + 6. * a.sin(), cy - 6. * a.cos())
    });
    d.poly(&arc, ink, 1.6);
    if bypass {
        d.line(cx - 7., cy + 7., cx + 7., cy - 7., ink, 1.5);
    }
    d.line(cx, cy - 8., cx, cy, ink, 1.7);
}

impl Surface {
    pub(super) fn osc_overview(&self, page: Page, d: &mut Draw, p: &Patch, f: &Frame) {
        Self::osc_panel(d, page);
        let label_x = osc_column(0).0 + 33.;
        let library = self.controls.view_library();
        let k = &f.values;
        let dimmed = d.dimmed;
        let hover = d.hover.and_then(|(x, y)| self.raw_hit_at(x, y));
        for (j, pos) in POSITIONS.into_iter().enumerate() {
            let bypass = library.bypass[j];
            let ink = if bypass { MUTED } else { color(pos) };
            let r = osc_column(j);
            let y = r.1;
            let active = page.detail().is_some() && page.overview_osc() == Some(j);
            let accent = color(pos);
            if !active {
                d.panel_fill(r, tint(PANEL, 0.60));
            }
            if hover == Some(Hit::Page(page.select_osc(j))) && d.is_hovered(r) {
                d.panel_fill(osc_header(j), tint(accent, 0.18));
            }
            draw_power(d, osc_bypass(j), ink, bypass);
            d.dimmed |= bypass;
            self.title(
                d,
                label_x,
                y + 25.,
                ["Osc A", "Osc B", "Osc C"][j],
                13.,
                ink,
            );

            let kind = library.engines[j];
            choices::engine_button(d, osc_engine(j), kind.source(j, &p.knobs), ink);
            let r = osc_wave_for(j, kind.live());
            let (x, y, w, h) = r;
            d.panel_fill(r, tint(BG, 0.45));
            if !kind.cyclic() {
                self.generator_plot(d, f, &library, j, kind, r, ink)
            } else {
                let u = stack(j);
                let drive = DRIVES[j];

                let mut dry = [(0., 0.); 241];
                let points: [_; 241] = std::array::from_fn(|i| {
                    let t = i as f32 / 240.;
                    let sample = sources::preview_sample(kind, j, k, t, |phase| {
                        library.preview(j, k[pos], phase, k[u + 3], k[u + 4])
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
                self.live_toolbar(d, j, library.input_bus[j], ink);
            }
            d.dimmed = dimmed;
        }
        let bypass = self.controls.design.read().bypass;
        for (r, label, active, ink, off) in [
            (
                NOISE_TAB,
                "Noise",
                matches!(page, Page::Noise(_)),
                LFO_COLORS[3],
                bypass.noise,
            ),
            (
                OSC_MOD_TAB,
                "Osc Modulation",
                matches!(page, Page::OscMod(_)),
                TEXT,
                bypass.osc_mod,
            ),
            (
                RESONANCE_TAB,
                "Resonance",
                matches!(page, Page::Resonance(_)),
                color(BODY),
                bypass.resonance,
            ),
        ] {
            let power = power_rect(r);
            let hover = d.is_hovered(r) && !d.is_hovered(power);
            if !active {
                d.panel_fill(r, if hover { PANEL } else { tint(PANEL, 0.60) });
            }
            let ink = if off { MUTED } else { ink };
            draw_power(d, power, ink, off);
            d.with_label_font(|d| {
                d.text(
                    label_x,
                    r.1 + r.3 * 0.5 + 4.5,
                    label,
                    13.,
                    if hover || active {
                        ink
                    } else {
                        tint(ink, 0.85)
                    },
                )
            });
        }
    }

    fn vertical_label(d: &mut Draw, (x, y, w, h): Rect, label: &str, ink: Ink) {
        let (cx, cy) = (x + w * 0.5, y + h * 0.5);
        let px = d.ox + (cx + d.offset_x) * d.s;
        let py = d.oy + cy * d.s;
        d.c.save();
        d.c.translate(px, py);
        d.c.rotate(-std::f32::consts::FRAC_PI_2);
        d.c.translate(-px, -py);
        d.with_label_font(|d| {
            d.text_middle(cx - d.text_width(label, 12.) * 0.5, cy, label, 12., ink);
        });
        d.c.restore();
    }

    pub(super) fn accordion(&self, d: &mut Draw, p: &Patch, f: &Frame, osc: usize, active: Detail) {
        let accent = color(POSITIONS[osc]);
        let shares = self.detail_shares(active);
        let moving = shares != active.shares();
        if moving {
            self.animating.set(true);
        }
        let origin = d.offset_x;
        let alpha = d.alpha_mul;
        let hover = d.hover;
        for part in DETAILS {
            let share = shares[part as usize];
            let r = part.animated_rect(shares);
            let (x, y, w, h) = r;
            if share > 0. {
                if moving {
                    // Reveal the controls at their natural size. Only their
                    // centre moves with the folding panel, never their scale.
                    let normal = part.rect(part);
                    d.c.save();
                    d.scissor(origin + x, y, w, h);
                    d.offset_x += x - normal.0 + (w - normal.2) * 0.5;
                    d.hover = None;
                    d.alpha_mul = alpha * (share * 2.).min(1.);
                }
                match part {
                    Detail::Engine => self.oscillators(osc, d, p, f),
                    Detail::Unison => self.unison(d, p, f, osc),
                }
                self.knobs(d, p, f, part.page(osc));
                if moving {
                    d.c.restore();
                    d.offset_x = origin;
                    d.alpha_mul = alpha;
                    d.hover = hover;
                }
            }
            if share < 1. {
                let hovered = share < 0.08 && d.is_hovered(r);
                let label = match part {
                    Detail::Engine => ["Osc A", "Osc B", "Osc C"][osc],
                    Detail::Unison => "Sub & Drift",
                };
                let fade = (1. - share * 5.).max(0.);
                if fade > 0. {
                    d.alpha_mul = alpha * fade;
                    d.panel_fill(
                        r,
                        if hovered {
                            tint(accent, 0.16)
                        } else {
                            tint(LINE, 0.54)
                        },
                    );
                    Self::vertical_label(
                        d,
                        r,
                        label,
                        if hovered || part == Detail::Engine {
                            accent
                        } else {
                            TEXT
                        },
                    );
                }
                if hovered {
                    d.outline_rounded(x, y, w, h, pleasant_ui::theme::RADII.panel, accent, 1.);
                }
                d.alpha_mul = alpha;
            }
        }
    }

    fn osc_panel(d: &mut Draw, page: Page) {
        let ((x, y, _, h), ink) = match page {
            Page::Resonance(_) => (RESONANCE_TAB, color(BODY)),
            Page::OscMod(_) => (OSC_MOD_TAB, tint(MUTED, 0.85)),
            Page::Noise(_) => (NOISE_TAB, LFO_COLORS[3]),
            Page::Oscillators(j) | Page::Unison(j) => (osc_column(j), color(POSITIONS[j])),
            _ => unreachable!(),
        };
        let (left, top, width, height) = OSC_DETAIL;
        let (right, bottom) = (left + width, top + height);
        // Omit the concave corners at flush top and bottom edges.
        let mut points = [
            (x, y),
            (left, y),
            (left, top),
            (right, top),
            (right, bottom),
            (left, bottom),
            (left, y + h),
            (x, y + h),
        ];
        let count = if y == top {
            points.copy_within(3..8, 1);
            6
        } else if y + h == bottom {
            points[5] = (x, bottom);
            6
        } else {
            8
        };
        let contour = &points[..count];
        let radius = pleasant_ui::theme::RADII.panel;
        d.fill_rounded_poly(contour, radius, PANEL);
        d.stroke_rounded_poly(contour, radius, selection_outline(ink), 1.5);
    }

    pub(super) fn oscillators(&self, selected: usize, d: &mut Draw, p: &Patch, f: &Frame) {
        let library = self.controls.view_library();
        let accent = color(POSITIONS[selected]);
        let dimmed = d.dimmed;
        d.dimmed |= library.bypass[selected];
        let (rx, ry, ..) = OSC_RATE_BTN;
        d.with_label_font(|d| d.text(rx + 2., ry - 6., "Rate", 11.5, TEXT));
        let rate = library.rates[selected];
        choices::select(
            d,
            OSC_RATE_BTN,
            crate::assets::OscRate::LABELS[rate as usize],
            accent,
            rate != crate::assets::OscRate::Double,
        );
        if let Some(row) = self.oscillator_envelope(selected) {
            let (x, y, ..) = OSC_RETRIGGER;
            d.with_label_font(|d| d.text(x + 2., y - 6., "Retrigger", 11.5, TEXT));
            let mode = self.controls.setup.read().retrigger[row];
            choices::select(
                d,
                OSC_RETRIGGER,
                mode.label(),
                accent,
                mode != crate::performance::Retrigger::Follow,
            );
        } else {
            button(d, OSC_RETRIGGER, "Amp envelopes", accent, false);
        }
        d.dimmed = dimmed;
        d.line(538., 72., 538., 204., LINE, 1.);
        d.dimmed |= library.bypass[selected];
        self.source_page(d, selected, p, f);
        self.source_toolbar(d, selected);
        d.dimmed = dimmed;
    }

    pub(super) fn osc_slider(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        key: usize,
        r: Rect,
        name: &str,
    ) {
        let (ink, label, n) = self.field_value(p, key);
        if !self.knob_state(key).blocked() && (d.is_hovered(r) || self.source().is_some()) {
            d.outline(r, tint(ink, 0.55));
        }
        let editing = self.source().is_some();
        bar_from(d, r, name, &label, if editing { 0.5 } else { 0. }, n, ink);
        let cy = r.1 + r.3 - 8.5;
        if OSC_SYMMETRY.contains(&key) || editing {
            let cx = r.0 + r.2 * 0.5;
            d.line(cx, cy - 6., cx, cy + 6., TEXT, 1.);
        }
        if !editing {
            if !self.knob_state(key).blocked() {
                draw_track_coupling(d, f, key, r.0 + 3., cy, (r.2 - 6.).max(8.), n);
            }
            route_dots(d, p, key, r, name, 12., d.text_width(&label, 12.));
            let live = f.values[key];
            if (n - live).abs() > 0.002 {
                d.circle(r.0 + 3. + live * (r.2 - 6.), cy, 2.7, TEXT, true);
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
            (
                color(key),
                self.display_value(key, p.knobs[key]),
                p.knobs[key],
            )
        }
    }

    pub(super) fn osc_dial(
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
        let compact = h < 72.;
        let radius = ((h - 40.) * 0.5).min(28.).min(w * 0.5 - 8.);
        let (cx, cy, radius) = if compact {
            (x + 27., y + h * 0.5, 19.)
        } else {
            (x + w * 0.5, y + h * 0.5, radius)
        };
        let caption = if compact { x + w - 35. } else { cx };
        let label_y = if compact { cy - 3. } else { cy - radius - 7. };
        let value_y = if compact { cy + 13. } else { cy + radius + 13. };
        d.with_label_font(|d| d.text_centered(caption, label_y, label, 11.5, TEXT));
        d.text_centered(caption, value_y, &text, 11., ink);
        let center = (cx, cy);
        if d.is_hovered(r) || self.source().is_some() {
            d.circle(cx, cy, radius + 5., tint(ink, 0.48), false);
        }
        let origin = if self.source().is_some() { 0.5 } else { 0. };
        plots::dial(d, center, radius, origin, n, ink);
        plots::shaper(d, center, radius - 4., key, f, ink);
        let dimmed = d.dimmed;
        d.dimmed = false;
        let manual = p.knobs[key];
        let last = self
            .source()
            .or_else(|| p.depth.iter().rposition(|row| row[key].abs() > 1e-5));
        if let Some(s) = last {
            let depth = p.depth[s][key];
            if depth.abs() > 1e-5 {
                let start = if bipolar_source(s) {
                    manual - depth
                } else {
                    manual
                };
                plots::range(d, center, radius + 4., start, manual + depth, SOURCE[s]);
            }
        }
        if self.source().is_none() {
            if !self.knob_state(key).blocked() {
                draw_knob_coupling(d, f, key, cx, cy, radius, n);
            }
            route_dots(d, p, key, r, "", 11.5, 0.);
            if (manual - f.values[key]).abs() > 0.002 {
                plots::range(d, center, radius + 4., manual, f.values[key], TEXT);
            }
        }
        d.dimmed = dimmed;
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
    let step = ((w - 6.) / count.saturating_sub(1).max(1) as f32).min(5.);
    let (x, y) = if label.is_empty() {
        (x + (w - step * count.saturating_sub(1) as f32) * 0.5, y)
    } else if start + 5. * count as f32 + reserved + 4. <= w {
        (x + start, y + 10.)
    } else {
        (x + 3., y)
    };
    let mut dx = 0.;
    let dimmed = d.dimmed;
    d.dimmed = false;
    for (s, c) in SOURCE.into_iter().enumerate() {
        if p.depth[s][key].abs() > 1e-5 {
            d.circle(x + dx, y, 1.5, c, true);
            dx += step;
        }
    }
    d.dimmed = dimmed;
}
