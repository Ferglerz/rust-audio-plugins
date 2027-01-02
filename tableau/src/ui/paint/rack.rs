use super::*;
use crate::effects::*;
use std::f32::consts::TAU;

pub(super) const COLORS: [Ink; UNITS] = [
    AQUA,
    IRIS,
    ROSE,
    SKY,
    APRICOT,
    GOLD,
    rgb(255, 130, 96),
    AQUA,
    IRIS,
    ROSE,
    rgb(138, 232, 198),
    rgb(112, 224, 245),
    rgb(242, 184, 102),
    rgb(186, 152, 255),
    rgb(255, 208, 96),
];

#[derive(Clone, Copy)]
pub(in crate::ui) struct RackMotion {
    y: [f32; UNITS],
    time: std::time::Instant,
}

impl RackMotion {
    fn new(layout: &RackLayout, time: std::time::Instant) -> Self {
        let mut y = [0.; UNITS];
        for e in &layout.entries {
            y[e.unit] = e.y;
        }
        Self { y, time }
    }

    fn offset(&self, u: usize, target_y: f32) -> f32 {
        self.y[u] - target_y
    }
}

fn disclosure_chevron(d: &mut Draw, r: Rect, open: bool, ink: Ink) {
    let cx = r.0 + r.2 * 0.5;
    let cy = r.1 + r.3 * 0.5;
    if open {
        d.poly(&[(cx - 3.5, cy - 2.), (cx, cy + 2.5), (cx + 3.5, cy - 2.)], ink, 1.45);
    } else {
        d.poly(&[(cx - 2., cy - 3.5), (cx + 2.5, cy), (cx - 2., cy + 3.5)], ink, 1.45);
    }
}

fn thin_grip(d: &mut Draw, x: f32, y: f32, c: Ink) {
    for j in 0..2 {
        for i in 0..2 {
            d.circle(x + i as f32 * 4., y + j as f32 * 4.5, 1.05, c, true);
        }
    }
}

impl Surface {
    fn draw_pre_eq_mini_btn(&self, d: &mut Draw, r: Rect, bus: EqBus, f: &Frame, accent: Ink) {
        let base = eq_base(bus);
        let row = &f.values[base..];
        let enabled = row[POWER] > 0.001;
        let wet = enabled && row[5] > 0.001;
        let hover = d.is_hovered(r);
        let (x, y, w, h) = r;
        let ink = if enabled { accent } else { MUTED };
        d.panel_fill(
            r,
            if hover {
                tint(accent, 0.16)
            } else if wet {
                tint(accent, 0.08)
            } else {
                BG
            },
        );
        d.outline(
            r,
            if hover {
                tint(accent, 0.92)
            } else if wet {
                tint(accent, 0.52)
            } else {
                LINE
            },
        );
        d.with_label_font(|d| {
            d.text(x + 4., y + 11.5, "Pre EQ", 9.5, if enabled || hover { TEXT } else { MUTED });
        });
        chevron(d, (x + w - 14., y + 1., 14., 14.), if hover || wet { accent } else { MUTED });
        let gx = x + 3.;
        let gy = y + 15.;
        let gw = w - 6.;
        let gh = h - 18.;
        let mid = gy + gh * 0.5;
        d.line(gx, mid, gx + gw, mid, tint(LINE, 0.85), 1.);
        let response = EqResponse::new(row, f.rate);
        let pts: [_; 33] = std::array::from_fn(|i| {
            let t = i as f32 / 32.;
            let gain = response.magnitude(25. * 720f32.powf(t), row[5] * if enabled { row[POWER] } else { 1. });
            (
                gx + gw * t,
                (mid - (gh * 0.44) * gain.max(1e-5).log10().clamp(-1., 1.)).clamp(gy + 1., gy + gh - 1.),
            )
        });
        d.poly(&pts, ink, if wet { 1.5 } else { 1.1 });
    }

    fn draw_pre_eq_row(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        bus: EqBus,
        title: &str,
        accent: Ink,
    ) {
        let row = insert_row(EQ_ROW);
        let (_, top, _, _) = row;
        let y = top + 7.;
        let base = eq_base(bus);
        let key_pow = base + POWER;
        let power = f.values[key_pow];
        let dimmed = d.dimmed;
        d.dimmed = dimmed || power <= 0.001;
        let wet = power * f.values[base + 5] > 1e-6;
        let c = if d.dimmed { TEXT } else { accent };
        let power_rect = insert_control_in(top, true, POWER);
        let ink = if power > 0.001 || d.is_hovered(power_rect) {
            c
        } else {
            TEXT
        };
        d.panel_fill(row, PANEL);
        let source = self.source();
        let ring = source.map_or(ink, |s| SOURCE[s]);
        let mod_pulse = 0.5 + 0.5 * (self.started.elapsed().as_secs_f32() * 3.8).sin();
        if let Some(s) = source {
            let prev_dim = d.dimmed;
            d.dimmed = dimmed;
            d.outline_rounded(
                power_rect.0 + 0.5,
                power_rect.1 + 0.5,
                power_rect.2 - 1.,
                power_rect.3 - 1.,
                4.,
                tint(SOURCE[s], 0.45 + 0.48 * mod_pulse),
                1.1 + 0.5 * mod_pulse,
            );
            d.dimmed = prev_dim;
            d.text_centered(
                power_rect.0 + power_rect.2 * 0.5,
                y + 33.,
                &format!("{:+.0}", 100. * p.depth[s][key_pow]),
                11.,
                ring,
            );
        } else {
            if d.is_hovered(power_rect) {
                d.outline(power_rect, tint(ring, 0.68));
            }
            let pcx = power_rect.0 + power_rect.2 * 0.5;
            let cy = y + 29.;
            d.circle(pcx, cy, 10., tint(ink, 0.12 + 0.11 * power), true);
            let arc: [_; 25] = std::array::from_fn(|i| {
                let a = TAU * (0.84 + 0.82 * i as f32 / 24.);
                (pcx + a.cos() * 7., cy + a.sin() * 7.)
            });
            d.poly(&arc, ink, 1.6);
            d.line(pcx, cy - 9., pcx, cy, ink, 1.8);
            if let Some(s) = p.depth.iter().position(|r| r[key_pow].abs() > 1e-5) {
                d.circle(pcx + 10., cy - 11., 2., SOURCE[s], true);
            }
        }
        self.title(
            d,
            76.,
            y + 24.,
            title,
            13.5,
            if wet || d.dimmed { TEXT } else { MUTED },
        );
        d.with_label_font(|d| d.text(76., y + 43., "Wet input EQ", 11., accent));
        let divider = insert_control_in(top, true, 5).0 - 9.;
        d.line(divider, y + 6., divider, y + 52., LINE, 1.);
        for (i, name) in EQ_LABELS.iter().enumerate() {
            let key = base + i;
            let r = insert_control_in(top, true, i);
            let (x, ry, w, h) = r;
            let n = p.knobs[key];
            let (value, pos, col) = if let Some(s) = source {
                let depth = p.depth[s][key];
                let prev_dim = d.dimmed;
                d.dimmed = dimmed;
                d.outline_rounded(
                    r.0 + 0.5,
                    r.1 + 0.5,
                    r.2 - 1.,
                    r.3 - 1.,
                    4.,
                    tint(
                        SOURCE[s],
                        if d.is_hovered(r) {
                            0.92
                        } else {
                            0.30 + 0.38 * mod_pulse
                        },
                    ),
                    if d.is_hovered(r) {
                        1.4
                    } else {
                        1.0 + 0.4 * mod_pulse
                    },
                );
                d.dimmed = prev_dim;
                (
                    format!("{:+.0}%", depth * 100.),
                    0.5 + depth * 0.5,
                    SOURCE[s],
                )
            } else {
                (
                    crate::effects::eq_readout(i, n),
                    n,
                    if wet || i == 5 || d.is_hovered(r) {
                        c
                    } else {
                        tint(c, if d.dimmed { 0.82 } else { 0.68 })
                    },
                )
            };
            let center = x + w * 0.5;
            if d.is_hovered(r) {
                d.panel_fill(r, tint(col, 0.09));
            }
            let text = if d.is_hovered(r) {
                c
            } else if d.dimmed || wet || i == 5 {
                TEXT
            } else {
                MUTED
            };
            d.with_label_font(|d| d.text_centered(center, ry + 14., name, 12.5, text));
            d.text_centered(center, ry + h - 6., &value, 12., col);
            let left = x + 6.;
            let span = w - 12.;
            let start = if source.is_some() || bipolar(key) {
                center
            } else {
                left
            };
            let end = left + span * pos;
            let cy = ry + 26.;
            tracks::draw(d, EQ_TRACKS[i], (left, cy, span), start, end, col);
            if source.is_none() {
                if (f.values[key] - n).abs() > 0.002 {
                    let px = left + span * f.values[key];
                    d.line(px, cy - 5., px, cy + 5., TEXT, 1.7);
                }
                let mut dot = left;
                for (s, &route_ink) in SOURCE.iter().enumerate() {
                    if p.depth[s][key].abs() > 1e-5 {
                        d.circle(dot, cy + 7., 1.6, route_ink, true);
                        dot += span / SOURCE.len() as f32;
                    }
                }
            }
        }
        d.dimmed = dimmed;
    }

    pub(super) fn effects(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let design = self.controls.view_design();
        let mut order = design.order;
        let open_flags = self.effective_rack_open();
        let dimmed = d.dimmed;
        let bypassed = |u| dimmed || f.values[effect(u) + POWER] <= 0.001;
        let vocoder_open = self.rack_detail == Some(RackDetail::Vocoder);
        let shaper_open = self.rack_detail == Some(RackDetail::Shaper);
        let pre_eq_open = self.pre_eq_expanded();
        d.dimmed = bypassed(VOCODER);
        button(
            d,
            VOC_TOGGLE,
            if vocoder_open { "Close Voc" } else { "Vocoder" },
            COLORS[VOCODER],
            vocoder_open,
        );
        d.dimmed = dimmed;
        if let Some(bus) = pre_eq_open {
            let (label, accent) = match bus {
                EqBus::DelayPre => ("Close Delay Pre EQ", COLORS[DELAY]),
                _ => ("Close Reverb Pre EQ", COLORS[REVERB]),
            };
            button(d, PRE_EQ_CLOSE_BTN, label, accent, true);
        }

        let base_layout = RackLayout::build(order, open_flags);
        let scroll = base_layout.clamp_scroll(self.rack_scroll);
        let mut dragged = None;
        let mut pointer_y = 0.;
        if let Some(Drag::Insert {
            slot: from,
            grab,
            moved: true,
            ..
        }) = self.drag
        {
            if let Some((x, y)) = self.hover {
                let to = base_layout.drop_slot(scroll, x, y).unwrap_or(from);
                dragged = Some(order.ids()[from]);
                let drag_h = base_layout.entries[from].h;
                pointer_y = (y - grab - RACK_TRACK.1 + scroll)
                    .clamp(0., (base_layout.total_height - drag_h).max(0.));
                order.move_to(from, to);
            }
        }
        let layout = RackLayout::build(order, open_flags);

        let now = std::time::Instant::now();
        let mut motion = self
            .rack_motion
            .get()
            .unwrap_or_else(|| RackMotion::new(&layout, now));
        let amount = 1. - (-24. * (now - motion.time).as_secs_f32().min(0.05)).exp();
        motion.time = now;
        let mut moving = false;
        for e in &layout.entries {
            let target = e.y;
            let dy = target - motion.y[e.unit];
            if dragged == Some(e.unit) {
                motion.y[e.unit] = pointer_y;
            } else if dy.abs() < 0.3 {
                motion.y[e.unit] = target;
            } else {
                motion.y[e.unit] += dy * amount;
                moving = true;
            }
        }
        d.dimmed = dimmed;
        if moving {
            self.animating.set(true);
        }
        self.rack_motion
            .set((moving || dragged.is_some()).then_some(motion));
        let (origin, hover) = (d.oy, d.hover);
        if dragged.is_some() || moving {
            d.hover = None;
        }
        let alpha = d.alpha_mul;
        if let Some(start) = self.eq_transition {
            let t = start.elapsed().as_secs_f32() / 0.14;
            if t < 1. {
                d.alpha_mul *= 1. - 0.7 * (1. - t).powi(2);
                self.animating.set(true);
            }
        }
        if let Some(bus) = pre_eq_open {
            let (title, accent) = match bus {
                EqBus::DelayPre => ("Delay Pre EQ", COLORS[DELAY]),
                _ => ("Reverb Pre EQ", COLORS[REVERB]),
            };
            let base = eq_base(bus);
            d.dimmed = dimmed || f.values[base + POWER] <= 0.001;
            if d.dimmed {
                self.draw_eq_graph(d, f, bus, Some((16., 104., 840., 466.)), EQ_GRAPH, accent, false);
            } else {
                self.knob_state(base).draw(d, |d| {
                    self.draw_eq_graph(
                        d,
                        f,
                        bus,
                        Some((16., 104., 840., 466.)),
                        EQ_GRAPH,
                        accent,
                        false,
                    )
                });
            }
            d.dimmed = dimmed;
            self.draw_pre_eq_row(d, p, f, bus, title, accent);
            d.oy = origin;
            d.hover = hover;
            d.alpha_mul = alpha;
            return;
        } else if vocoder_open {
            self.vocoder_graph(d, f, &design.input, design.eco);
        } else if shaper_open {
            self.transfer_curve(d, p, f);
        } else {
            scroll::List::Rack.draw(
                d,
                scroll.round() as usize,
                layout.total_height.ceil() as usize,
                RACK_TRACK.3.round() as usize,
            );
        }

        let expanded = self.rack_expanded();
        if !expanded {
            d.scissor(14., RACK_TRACK.1 - 2., 844., RACK_TRACK.3 + 4.);
            if let Some(drag_u) = dragged {
                if let Some(e) = layout.entries.iter().find(|e| e.unit == drag_u) {
                    let drop_rect = layout.row_rect(e.slot, scroll);
                    d.dimmed = bypassed(drag_u);
                    d.panel_fill(drop_rect, tint(COLORS[drag_u], 0.065));
                    d.dimmed = dimmed;
                }
            }
        }

        // Paint lifted card last so its grab point stays cleanly on top while others slide.
        for slot in (0..UNITS)
            .filter(|&i| Some(layout.entries[i].unit) != dragged)
            .chain((0..UNITS).filter(|&i| Some(layout.entries[i].unit) == dragged))
        {
            let entry = layout.entries[slot];
            let u = entry.unit;
            if shaper_open && u != SHAPER {
                continue;
            }
            if vocoder_open && u != VOCODER {
                continue;
            }

            let row = if expanded {
                insert_row(EQ_ROW)
            } else {
                layout.row_rect(slot, scroll)
            };
            let lifted = dragged == Some(u);
            let dy_anim = if expanded {
                0.
            } else {
                motion.offset(u, entry.y)
            };
            if !expanded {
                let vis_top = row.1 + dy_anim;
                if !lifted
                    && (vis_top + row.3 < RACK_TRACK.1 - 12.
                        || vis_top > RACK_TRACK.1 + RACK_TRACK.3 + 12.)
                {
                    continue;
                }
                d.oy = origin + dy_anim * d.s;
            }

            let (_, top, _, h) = row;
            let base = effect(u);
            d.dimmed = bypassed(u);
            let power = f.values[base + POWER];
            let wet = power * f.values[base + 5] > 1e-6;
            let modulated = Self::rack_unit_modulated(p, &design, u);
            let can_expand = self.rack_unit_can_expand(p, &design, u);
            let c = if d.dimmed { TEXT } else { COLORS[u] };
            let power_rect = insert_control_in(top, expanded || entry.open, POWER);
            let ink = if power > 0.001 || d.is_hovered(power_rect) {
                c
            } else {
                TEXT
            };

            if lifted {
                for (offset, opacity) in [(7., 0.10), (4., 0.16), (2., 0.21)] {
                    d.panel_fill(
                        (row.0 + 1., top + offset, row.2 - 2., h),
                        tint(rgb(0, 0, 0), opacity),
                    );
                }
            }
            // Show row backgrounds only when enabled (or expanded/lifted) so bypassed rows
            // stay transparent and clutter-free against the effects backdrop.
            if !d.dimmed || lifted || expanded || entry.open {
                d.panel_fill(row, PANEL);
            }
            if lifted {
                d.panel_fill(row, tint(c, 0.105));
            }

            let key_pow = base + POWER;
            let source = self.source();
            let ring = source.map_or(ink, |s| SOURCE[s]);
            let mod_pulse = 0.5 + 0.5 * (self.started.elapsed().as_secs_f32() * 3.8).sin();

            // Collapsed thin row (28 px)
            if !expanded && !entry.open {
                let hover_row = d.is_hovered(row);
                if hover_row && can_expand && !lifted {
                    d.panel_fill(row, tint(COLORS[u], 0.05));
                }
                thin_grip(
                    d,
                    22.,
                    top + 10.5,
                    if lifted || hover_row { c } else { MUTED },
                );
                let r = power_rect;
                if let Some(s) = source {
                    let prev_dim = d.dimmed;
                    d.dimmed = dimmed;
                    d.outline_rounded(
                        r.0 + 0.5,
                        r.1 + 0.5,
                        r.2 - 1.,
                        r.3 - 1.,
                        4.,
                        tint(SOURCE[s], 0.45 + 0.48 * mod_pulse),
                        1.1 + 0.5 * mod_pulse,
                    );
                    d.dimmed = prev_dim;
                } else if d.is_hovered(r) {
                    d.outline(r, tint(ring, 0.68));
                }
                let pcx = r.0 + r.2 * 0.5;
                let pcy = top + h * 0.5;
                if let Some(s) = source {
                    d.text_centered(
                        pcx,
                        pcy + 4.,
                        &format!("{:+.0}", 100. * p.depth[s][key_pow]),
                        10.5,
                        ring,
                    );
                } else {
                    d.circle(pcx, pcy, 8., tint(ink, 0.12 + 0.12 * power), true);
                    let arc: [_; 25] = std::array::from_fn(|i| {
                        let a = TAU * (0.84 + 0.82 * i as f32 / 24.);
                        (pcx + a.cos() * 5.6, pcy + a.sin() * 5.6)
                    });
                    d.poly(&arc, ink, 1.5);
                    d.line(pcx, pcy - 7., pcx, pcy, ink, 1.6);
                    if let Some(s) = p.depth.iter().position(|row| row[key_pow].abs() > 1e-5) {
                        d.circle(pcx + 8.5, pcy - 7.5, 1.8, SOURCE[s], true);
                    }
                }
                let tog_r = rack_toggle_in(top, false);
                if can_expand {
                    let tog_ink = if d.is_hovered(tog_r) || hover_row {
                        COLORS[u]
                    } else {
                        MUTED
                    };
                    disclosure_chevron(d, tog_r, false, tog_ink);
                }
                self.title(
                    d,
                    91.,
                    top + 18.5,
                    TITLES[u],
                    12.5,
                    if wet || !d.dimmed { TEXT } else { MUTED },
                );

                // Quick graph / Pre EQ button on thin Vocoder / Waveshaper / Delay / Reverb rows
                if matches!(u, VOCODER | SHAPER | DELAY | REVERB) {
                    let gb = rack_thin_graph_btn(top);
                    let prev_dim = d.dimmed;
                    d.dimmed = dimmed;
                    let pre_on = match u {
                        DELAY => {
                            f.values[DELAY_PRE_EQ + POWER] > 0.001
                                && f.values[DELAY_PRE_EQ + 5] > 0.001
                        }
                        REVERB => {
                            f.values[REVERB_PRE_EQ + POWER] > 0.001
                                && f.values[REVERB_PRE_EQ + 5] > 0.001
                        }
                        _ => false,
                    };
                    button_sized(
                        d,
                        gb,
                        match u {
                            VOCODER => "Bands",
                            SHAPER => "Curve",
                            _ => "Pre EQ",
                        },
                        COLORS[u],
                        pre_on,
                        10.5,
                    );
                    d.dimmed = prev_dim;
                }

                // Compact live preview for active collapsed units
                if !d.dimmed {
                    display(
                        d,
                        (260., top + 4., 96., 20.),
                        u,
                        f,
                        &design.input,
                        design.chorus_mode,
                        if wet { c } else { tint(c, 0.54) },
                    );
                }

                // Show colored modulation route dots across parameters if modulated
                if modulated {
                    let prev_dim = d.dimmed;
                    d.dimmed = dimmed;
                    let mut dx = if !d.dimmed { 368. } else { 264. };
                    let mut shown = 0usize;
                    for s in 0..SOURCES.len() {
                        let has = (0..STRIDE).any(|col| {
                            p.depth[s][base + col].abs() > 1e-5
                                && (design.modifiers.get(s, base + col) & crate::modulation::MUTE)
                                    == 0
                        }) || (u == SHAPER
                            && (SHAPE..SHAPE + 9).any(|k| {
                                p.depth[s][k].abs() > 1e-5
                                    && (design.modifiers.get(s, k) & crate::modulation::MUTE) == 0
                            }));
                        if has && shown < 10 {
                            d.circle(dx, top + h * 0.5, 2.4, SOURCE[s], true);
                            dx += 7.;
                            shown += 1;
                        }
                    }
                    d.dimmed = prev_dim;
                }

                // Right-side compact status readout (Mix % when active, quiet Mod tag when bypassed & modulated).
                let status_x = 844.;
                if !d.dimmed {
                    let mix_val = p.knobs[base + 5];
                    let mix_txt = crate::effects::readout(base + 5, mix_val);
                    d.with_label_font(|d| {
                        d.text_right(
                            status_x,
                            top + 18.,
                            &format!("Mix {mix_txt}"),
                            11.,
                            if wet { c } else { MUTED },
                        );
                    });
                } else if modulated {
                    let prev_dim = d.dimmed;
                    d.dimmed = dimmed;
                    d.with_label_font(|d| {
                        d.text_right(status_x, top + 18., "Mod", 11., GOLD);
                    });
                    d.dimmed = prev_dim;
                }
                continue;
            }

            // Expanded full card (73 px)
            let y = top + 7.;
            if !expanded {
                grip(
                    d,
                    22.,
                    y + 25.,
                    if lifted || d.is_hovered((16., top, 270., h)) {
                        c
                    } else {
                        MUTED
                    },
                );
            }
            let r = power_rect;
            if let Some(s) = source {
                let prev_dim = d.dimmed;
                d.dimmed = dimmed;
                d.outline_rounded(
                    r.0 + 0.5,
                    r.1 + 0.5,
                    r.2 - 1.,
                    r.3 - 1.,
                    4.,
                    tint(SOURCE[s], 0.45 + 0.48 * mod_pulse),
                    1.1 + 0.5 * mod_pulse,
                );
                d.dimmed = prev_dim;
            } else if d.is_hovered(r) {
                d.outline(r, tint(ring, 0.68));
            }
            let pcx = r.0 + r.2 * 0.5;
            if let Some(s) = source {
                d.text_centered(
                    pcx,
                    y + 33.,
                    &format!("{:+.0}", 100. * p.depth[s][key_pow]),
                    11.,
                    ring,
                );
            } else {
                let cy = y + 29.;
                d.circle(pcx, cy, 10., tint(ink, 0.12 + 0.11 * power), true);
                let arc: [_; 25] = std::array::from_fn(|i| {
                    let a = TAU * (0.84 + 0.82 * i as f32 / 24.);
                    (pcx + a.cos() * 7., cy + a.sin() * 7.)
                });
                d.poly(&arc, ink, 1.6);
                d.line(pcx, cy - 9., pcx, cy, ink, 1.8);
                if let Some(s) = p.depth.iter().position(|row| row[key_pow].abs() > 1e-5) {
                    d.circle(pcx + 10., cy - 11., 2., SOURCE[s], true);
                }
            }
            if !expanded {
                let tog_r = rack_toggle_in(top, true);
                let tog_ink = if d.is_hovered(tog_r) { COLORS[u] } else { MUTED };
                disclosure_chevron(d, tog_r, true, tog_ink);
            }
            let has_routing = matches!(u, SC_COMP | SPECTRAL);
            let is_chorus = u == CHORUS;
            let pre_eq_bus = match u {
                DELAY => Some(EqBus::DelayPre),
                REVERB => Some(EqBus::ReverbPre),
                _ => None,
            };
            let title_x = if expanded { 76. } else { 90. };
            let title_max = if pre_eq_bus.is_some() {
                60.
            } else if has_routing {
                80.
            } else {
                78.
            };
            let title_size = if expanded { 14. } else { 13. };
            let fitted_title = {
                let prev_font = d.font;
                d.font = self.bold.get();
                let s = d.fit_text(TITLES[u], title_max, title_size).into_owned();
                d.font = prev_font;
                s
            };
            self.title(
                d,
                title_x,
                y + if has_routing || is_chorus { 17. } else { 34. },
                &fitted_title,
                title_size,
                if wet || d.dimmed { TEXT } else { MUTED },
            );
            let preview = if has_routing {
                (173., top + 7., 101., 24.)
            } else if pre_eq_bus.is_some() {
                insert_preview_with_pre_eq_in(top)
            } else {
                insert_preview_in(top)
            };
            display(
                d,
                preview,
                u,
                f,
                &design.input,
                design.chorus_mode,
                if d.dimmed {
                    MUTED
                } else if wet {
                    c
                } else {
                    tint(c, 0.54)
                },
            );
            if !expanded && matches!(u, VOCODER | SHAPER) {
                if d.is_hovered(eq_link_in(top)) {
                    d.outline(preview, c);
                }
                chevron(d, (preview.0 + preview.2 - 18., preview.1, 18., 16.), ink);
            }
            if !expanded {
                if let Some(bus) = pre_eq_bus {
                    let prev_dim = d.dimmed;
                    d.dimmed = dimmed;
                    self.draw_pre_eq_mini_btn(d, rack_pre_eq_btn_in(top), bus, f, COLORS[u]);
                    d.dimmed = prev_dim;
                }
            }
            if is_chorus {
                let prev_dim = d.dimmed;
                d.dimmed = dimmed;
                choices::select(
                    d,
                    rack_chorus_chip_in(top),
                    design.chorus_mode.label(),
                    COLORS[CHORUS],
                    design.chorus_mode != ChorusMode::Modern,
                );
                d.dimmed = prev_dim;
            }
            if has_routing {
                let previous = d.dimmed;
                d.dimmed = dimmed;
                choices::select(
                    d,
                    rack_mode_chip_in(top),
                    if u == SC_COMP {
                        design.input.sc_source.label()
                    } else {
                        design.input.spectral_mode.label()
                    },
                    COLORS[u],
                    false,
                );
                if u == SC_COMP {
                    let listening = matches!(self.drag, Some(Drag::ScListen));
                    button(
                        d,
                        rack_listen_in(top),
                        if listening { "Listening" } else { "Listen" },
                        GOLD,
                        listening,
                    );
                } else {
                    let aux = design.input.spectral_source == 0;
                    choices::select(
                        d,
                        rack_source_in(top),
                        if aux { "Aux In" } else { "Main In" },
                        SOURCE[if aux { AUX_MOD } else { MAIN_MOD }],
                        true,
                    );
                }
                d.dimmed = previous;
            }
            let divider = insert_control_in(top, true, 5).0 - 9.;
            d.line(divider, y + 6., divider, y + 52., LINE, 1.);
            for i in 0..6 {
                let name = unit_label(u, i, design.chorus_mode);
                let key = base + i;
                let r = insert_control_in(top, true, i);
                let (x, y, w, h) = r;
                let n = p.knobs[key];
                let (value, pos, col) = if let Some(s) = source {
                    let depth = p.depth[s][key];
                    let prev_dim = d.dimmed;
                    d.dimmed = dimmed;
                    d.outline_rounded(
                        r.0 + 0.5,
                        r.1 + 0.5,
                        r.2 - 1.,
                        r.3 - 1.,
                        4.,
                        tint(
                            SOURCE[s],
                            if d.is_hovered(r) {
                                0.92
                            } else {
                                0.30 + 0.38 * mod_pulse
                            },
                        ),
                        if d.is_hovered(r) { 1.4 } else { 1.0 + 0.4 * mod_pulse },
                    );
                    d.dimmed = prev_dim;
                    (
                        format!("{:+.0}%", depth * 100.),
                        0.5 + depth * 0.5,
                        SOURCE[s],
                    )
                } else {
                    (
                        crate::effects::readout_with_mode(key, n, design.chorus_mode),
                        n,
                        if wet || i == 5 || d.is_hovered(r) {
                            c
                        } else {
                            tint(c, if d.dimmed { 0.82 } else { 0.68 })
                        },
                    )
                };
                let center = x + w * 0.5;
                if d.is_hovered(r) {
                    d.panel_fill(r, tint(col, 0.09));
                }
                let text = if d.is_hovered(r) {
                    c
                } else if d.dimmed || wet || i == 5 {
                    TEXT
                } else {
                    MUTED
                };
                d.with_label_font(|d| d.text_centered(center, y + 14., name, 12.5, text));
                d.text_centered(center, y + h - 6., &value, 12., col);
                let left = x + 6.;
                let span = w - 12.;
                let start = if source.is_some()
                    || bipolar(key)
                    || matches!((u, i), (VOCODER, 0) | (SPECTRAL, 1) | (SHAPER, 1 | 4))
                {
                    center
                } else {
                    left
                };
                let end = left + span * pos;
                let cy = y + 26.;
                let style = if u == CHORUS && design.chorus_mode != ChorusMode::Modern {
                    ANALOG_CHORUS_TRACKS[i]
                } else {
                    TRACKS[u][i]
                };
                let animated = matches!(style, tracks::Track::Stereo | tracks::Track::Phase);
                let live = source.is_none() && (f.values[key] - n).abs() > 0.002;
                let position = if animated && live && f.voices > 0 && !d.is_hovered(r) {
                    left + span * f.values[key]
                } else {
                    end
                };
                tracks::draw(d, style, (left, cy, span), start, position, col);
                if source.is_none() {
                    if live && !animated {
                        let px = left + span * f.values[key];
                        d.line(px, cy - 5., px, cy + 5., TEXT, 1.7);
                    }
                    let mut dot = left;
                    for (s, &accent) in SOURCE.iter().enumerate() {
                        if p.depth[s][key].abs() > 1e-5 {
                            d.circle(dot, cy + 7., 1.6, accent, true);
                            dot += span / SOURCE.len() as f32;
                        }
                    }
                }
            }
        }
        if !expanded {
            d.reset_scissor();
        }
        d.dimmed = dimmed;
        d.oy = origin;
        d.hover = hover;
        d.alpha_mul = alpha;
    }
}

const EQ_TRACKS: [tracks::Track; 6] = {
    use tracks::Track::*;
    [Level, Frequency, Level, Q, Level, Mix]
};

const ANALOG_CHORUS_TRACKS: [tracks::Track; 6] = {
    use tracks::Track::*;
    [Rate, Depth, Frequency, Stereo, Level, Mix]
};

// Match the parameter order in effects::LABELS. Moving an insert never
// changes its controls, and related parameters share the same visual scale.
const TRACKS: [[tracks::Track; 6]; UNITS] = {
    use tracks::Track::*;
    [
        [Rate, Depth, Time, Stereo, Feedback, Mix],
        [Rate, Depth, Frequency, Phase, Feedback, Mix],
        [Rate, Depth, Time, Phase, Feedback, Mix],
        [Time, Feedback, PingPong, CutLow, CutHigh, Mix],
        [Depth, Decay, CutHigh, Stereo, Time, Mix],
        [Level, Ratio, Attack, Decay, Level, Mix],
        [Level, Ratio, Attack, Decay, Frequency, Mix],
        [Frequency, Attack, Decay, Depth, Depth, Mix],
        [Depth, Level, Attack, Decay, Depth, Mix],
        [Level, Level, Depth, Depth, Level, Mix],
        [Time, CutLow, Stereo, Stereo, CutHigh, Mix],
        [Depth, Stereo, Depth, SpectralTilt, Stereo, Mix],
        [Depth, Depth, Level, Rate, CutHigh, Mix],
        [Depth, Depth, CutHigh, Feedback, Stereo, Mix],
        [Level, Depth, Decay, Level, CutHigh, Mix],
    ]
};

fn missing_bus(u: usize, f: &Frame, input: &crate::input::InputDesign) -> Option<&'static str> {
    use crate::input::ScSource;
    let main = (!f.has_main_input).then_some("No Main In");
    let aux = (!f.has_aux_input).then_some("No Aux In");
    match u {
        SC_COMP => match input.sc_source {
            ScSource::Main => main,
            ScSource::Aux => aux,
            ScSource::Both if main.is_some() && aux.is_some() => Some("No buses"),
            _ => None,
        },
        VOCODER => match input.vocoder_routing.sources(None, main, aux) {
            [Some(_), Some(_)] => Some("No buses"),
            [carrier, modulator] => carrier.or(modulator),
        },
        SPECTRAL if input.spectral_source == 0 => aux,
        SPECTRAL => main,
        _ => None,
    }
}

fn display(
    d: &mut Draw,
    r: Rect,
    u: usize,
    f: &Frame,
    input: &crate::input::InputDesign,
    chorus_mode: ChorusMode,
    c: Ink,
) {
    let (x, y, w, h) = r;
    let k = &f.values[effect(u)..];
    let mid = y + h / 2.;
    if let Some(status) = missing_bus(u, f, input) {
        d.panel_fill(r, BG);
        d.with_label_font(|d| d.text_centered(x + 0.5 * w, mid + 4., status, 11., MUTED));
        return;
    }
    plots::grid(d, r, 4);
    match u {
        SHAPER => {
            let points: [_; 9] = std::array::from_fn(|i| {
                (
                    x + i as f32 * w / 8.,
                    y + 3. + (h - 6.) * (1. - f.values[SHAPE + i]),
                )
            });
            d.poly(&points, c, 1.6);
        }
        PHASER | FLANGER => {
            // Notch positions sweep logarithmically for the phaser and at
            // equal frequency intervals for the short modulated delay.
            for side in [1., 0.] {
                let lfo = (TAU * (f.effects.phases[u] + side * k[3] * 0.5)).sin();
                let pts: [_; 101] = std::array::from_fn(|i| {
                    let t = i as f32 / 100.;
                    let a = if u == PHASER {
                        let centre = scale(u, 2, k[2]) * (3. * k[1] * lfo).exp2();
                        6. * ((30. * 500f32.powf(t)) / centre).atan()
                    } else {
                        let delay = scale(u, 2, k[2]) * (1. + 0.94 * k[1] * lfo);
                        std::f32::consts::PI * delay * t
                    };
                    (
                        x + 3. + t * (w - 6.),
                        mid + (0.5 - a.cos().abs()) * (h - 10.),
                    )
                });
                d.poly(&pts, tint(c, 1. - side * 0.6), 1.5);
            }
        }
        STEREOIZER => {
            let delay_pos = k[0];
            let hp = k[1];
            let spread = k[2];
            let width = scale(u, 3, k[3]) * 0.5;
            let tone = k[4];
            let cx = x + w * 0.5;
            let reach = (w * 0.42) * (0.18 + 0.82 * spread * width.clamp(0., 1.2));
            let offset = (0.15 + 0.85 * delay_pos) * reach;
            let lobe_h = (h * 0.36) * (0.3 + 0.7 * tone);
            d.line(cx, y + 6., cx, y + h - 6., tint(c, 0.3 + 0.4 * hp), 1.4);
            for sign in [-1f32, 1.] {
                let pts: [_; 25] = std::array::from_fn(|i| {
                    let t = i as f32 / 24.;
                    let px = cx + sign * (t * offset);
                    let env = (std::f32::consts::PI * t).sin();
                    let py = mid - sign * env * lobe_h;
                    (px, py)
                });
                d.poly(&pts, tint(c, if sign < 0. { 1. } else { 0.58 }), 1.6);
                d.circle(cx + sign * offset, mid, 2.2, c, true);
            }
        }
        PAD_HALO => {
            let bw = k[0];
            let spread = k[1];
            let diff = k[2];
            let phase = f.effects.coupling.halo_phase;
            for side in [0, 1] {
                let ink = if side == 0 { AQUA } else { IRIS };
                let pts: [_; 36] = std::array::from_fn(|i| {
                    let t = i as f32 / 35.;
                    let px = x + 4. + (w - 8.) * t;
                    let env = (std::f32::consts::PI * t).sin();
                    let shimmer = (TAU * (t * (1.5 + 2.5 * bw) + phase + side as f32 * 0.35)).sin();
                    let py = mid - env * shimmer * (h * 0.34) * (0.25 + 0.75 * diff);
                    (px, py)
                });
                d.poly(&pts, tint(ink, 0.45 + 0.45 * spread), 1.5);
            }
        }
        VINTAGE => {
            let drift = k[0];
            let warm = k[2];
            let age = k[4];
            let shift = f.effects.coupling.vintage_drift * 5. * (0.3 + 0.7 * drift);
            let pts: [_; 36] = std::array::from_fn(|i| {
                let t = i as f32 / 35.;
                let px = x + 4. + (w - 8.) * t;
                let s = ((t * 2. - 1.) * (1.4 + 2.2 * warm)).tanh();
                let hf = (1. - 0.55 * age) * (TAU * t * 3. + shift * 0.3).sin() * 0.08;
                (px, mid - (s + hf) * (h * 0.34))
            });
            d.poly(&pts, tint(c, 0.85), 1.6);
            d.circle(x + w * 0.5 + shift, mid, 2.4, c, true);
        }
        SYMPATHY => {
            let couple = k[0];
            let pulse = f.effects.coupling.sympathy_pulse;
            let cx = x + w * 0.5;
            for ring in 0..4 {
                let frac = (ring as f32 + 1.) / 4.;
                let r = (h * 0.44) * frac * (0.7 + 0.3 * couple) + pulse * 3.;
                d.circle(cx, mid, r.min(h * 0.46), tint(c, 0.82 - frac * 0.45), false);
            }
            d.circle(cx, mid, 2.4 + pulse * 1.6, c, true);
        }
        SUSTAINER => {
            let drive = k[0];
            let harm = k[1];
            let bloom = f.effects.coupling.sustainer_bloom;
            let pts: [_; 36] = std::array::from_fn(|i| {
                let t = i as f32 / 35.;
                let px = x + 4. + (w - 8.) * t;
                let grow = (t * (1.2 + 2. * drive)).min(1.);
                let over = 1. + harm * 0.45 * (TAU * t * 4.).sin();
                let py = mid - grow * over * (h * 0.32) * (0.4 + 0.6 * bloom.max(0.25));
                (px, py)
            });
            d.poly(&pts, tint(c, 0.9), 1.6);
            d.circle(pts[35].0, pts[35].1, 2.3 + bloom * 1.5, c, true);
        }
        CHORUS => {
            if let Some(mode) = chorus_mode.analog_index() {
                let depth = scale_analog_chorus(1, k[1]);
                let cycles = [1., 1.68, 3.][mode];
                for side in [1, 0] {
                    let points: [_; 81] = std::array::from_fn(|i| {
                        let t = i as f32 / 80.;
                        let delays =
                            analog_chorus_sweep(mode, f.effects.analog_chorus_phase + cycles * t, depth);
                        let avg = 0.5 * (delays[0] + delays[1]);
                        let v = avg + k[3] * (delays[side] - avg);
                        let span = if mode == 2 { 1. } else { 7.5 };
                        (x + 3. + (w - 6.) * t, mid - v * h / span)
                    });
                    d.poly(&points, tint(c, if side == 0 { 1. } else { 0.5 }), 1.55);
                    d.circle(points[0].0, points[0].1, 2., c, true);
                }
            } else {
                for side in [1., 0.] {
                    let pts: [_; 51] = std::array::from_fn(|i| {
                        let t = i as f32 / 50.;
                        let a = TAU * (t + f.effects.phases[u] + side * k[3] * 0.5);
                        (x + 3. + (w - 6.) * t, mid - a.sin() * k[1] * (h * 0.42))
                    });
                    d.poly(&pts, tint(c, 1. - side * 0.53), 1.6);
                    d.circle(pts[0].0, pts[0].1, 2.2, c, true);
                }
            }
        }
        DELAY => {
            let gap = 5. + k[0] * 20.;
            for i in 0..20 {
                let px = x + 6. + i as f32 * gap;
                if px > x + w - 4. {
                    break;
                }
                let v = (h * 0.41) * (0.93 * k[1]).powi(i);
                let pan = if i % 2 == 0 { k[2] } else { -k[2] };
                d.line(
                    px,
                    mid - v * (1. + pan) * 0.5,
                    px,
                    mid + v * (1. - pan) * 0.5,
                    c,
                    2.6,
                );
            }
        }
        REVERB => {
            for i in 0..45 {
                let t = i as f32 / 45.;
                let px = x + 3. + (w - 6.) * (k[4] * 0.2 + t * (1. - k[4] * 0.2));
                let v = 0.45 * h * (-t * (5. - 4. * k[1])).exp();
                let a = 0.67 + 0.3 * (i as f32 * 4.3).sin();
                d.line(
                    px,
                    mid - v * a,
                    px,
                    mid + v * (1.24 - a),
                    tint(c, 0.88),
                    1.3,
                );
            }
        }
        COMP | SC_COMP => {
            let reduction = if u == SC_COMP {
                let key = (w - 6.) * f.effects.sc_key.clamp(0., 1.);
                if key >= 0.5 {
                    d.rect(x + 3., y + h - 5., key, 3., AQUA);
                }
                f.effects.sc_reduction
            } else {
                f.effects.reduction
            };
            let width = (w - 6.) * (reduction / 24.).min(1.);
            if width >= 0.5 {
                d.rect(x + 3., y + 2., width, 3., ROSE);
            }
            let th = k[0];
            let top = th + (1. - th) / 20f32.powf(k[1]);
            let point =
                |t: f32, level: f32| (x + 3. + t * (w - 6.), y + h - 6. - level * (h - 12.));
            d.poly(&[point(0., 0.), point(th, th), point(1., top)], c, 1.4);
        }
        VOCODER | SPECTRAL => {
            let (bands, color) = if u == VOCODER {
                (&f.effects.vocoder_bands, c)
            } else {
                (&f.effects.spectral_bands, tint(c, 0.8))
            };
            let bw = (w - 6.) / BANDS as f32;
            for (b, value) in bands.iter().enumerate() {
                let bh = (h - 6.) * value.clamp(0., 1.);
                if bh >= 0.5 {
                    let top = if u == VOCODER {
                        y + h - 3. - bh
                    } else {
                        y + 3.
                    };
                    d.rect(x + 3. + b as f32 * bw, top, (bw - 1.).max(1.), bh, color);
                }
            }
        }
        _ => unreachable!(),
    }
}

impl Surface {
    fn vocoder_graph(&self, d: &mut Draw, f: &Frame, input: &crate::input::InputDesign, eco: bool) {
        d.panel((16., 104., 840., 466.), PANEL, LINE);
        let c = COLORS[VOCODER];
        choices::select(d, VOC_ROUTING_BTN, input.vocoder_routing.label(), c, true);
        button(
            d,
            VOC_STEREO_BTN,
            if input.vocoder_stereo {
                "Stereo mod"
            } else {
                "Mono mod"
            },
            c,
            input.vocoder_stereo,
        );
        let peak = |[l, r]: [f32; 2]| l.max(r);
        // With no active insert the rack is skipped, so its input and
        // output are identical. External meters remain live in bypass.
        let synth = if f.effects.tail {
            f.effects.vocoder_input
        } else {
            peak(f.peak)
        };
        let sources = input.vocoder_routing.sources(
            (
                "Synth",
                SKY,
                if synth > 1e-5 { "Signal" } else { "Silent" },
                synth,
            ),
            (
                "Main In",
                SOURCE[MAIN_MOD],
                self.bus_status(f, 0),
                peak(f.input_peaks[0]),
            ),
            (
                "Aux In",
                SOURCE[AUX_MOD],
                self.bus_status(f, 1),
                peak(f.input_peaks[1]),
            ),
        );
        for (i, (name, ink, status, level)) in sources.into_iter().enumerate() {
            let x = 338. + i as f32 * 256.;
            let role = ["Carrier", "Modulator"][i];
            self.title(d, x, 130., role, 12., TEXT);
            d.with_label_font(|d| d.text(x + 78., 130., name, 12., ink));
            d.rect(x, 141., 244., 7., BG);
            if status == "Signal" {
                let db = 20. * level.log10();
                d.text_right(x + 244., 130., &format!("{db:.1} dBFS"), 11., TEXT);
                d.rect(x, 141., 244. * (1. + db / 100.).clamp(0., 1.), 7., ink);
            } else {
                d.text_right(x + 244., 130., status, 11., MUTED);
            }
        }
        let (x, y, w, h) = (34., 166., 804., 362.);
        plots::grid(d, (x, y, w, h), 12);
        let bands = if eco { 12 } else { BANDS };
        let bw = w / bands as f32;
        for b in 0..bands {
            let index = b * BANDS / bands;
            let live = f.effects.vocoder_bands[index].clamp(0., 1.);
            let frz = f.effects.vocoder_frozen[index].clamp(0., 1.);
            let bx = x + b as f32 * bw + 2.;
            let bar_w = (bw - 4.).max(2.);
            let lh = h * live;
            if lh >= 0.5 {
                d.rect(bx, y + h - lh, bar_w, lh, tint(c, 0.72));
            }
            if h * frz >= 0.5 {
                let fy = y + h - h * frz;
                d.line(bx, fy, bx + bar_w, fy, GOLD, 2.);
            }
        }
        d.rect(x, 544., 12., 8., c);
        d.line(x + 135., 548., x + 149., 548., GOLD, 2.);
        d.with_label_font(|d| {
            d.text(x + 20., 552., "Live envelope", 11.5, TEXT);
            d.text(x + 157., 552., "Frozen envelope", 11.5, TEXT);
        });
        let status = if f.values[effect(VOCODER) + POWER] <= 0.001 {
            String::new()
        } else if f.values[effect(VOCODER) + 5] <= 0.001 {
            "Mix 0%".into()
        } else {
            format!("{bands} bands")
        };
        d.text_right(x + w, 552., &status, 11.5, MUTED);
    }
}

#[cfg(test)]
#[path = "rack_tests.rs"]
mod tests;
