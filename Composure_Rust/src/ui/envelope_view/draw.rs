use super::*;
use crate::ui::display::ProgramFocus;
use nih_plug_vizia::vizia::vg::Color as VgColor;
use std::sync::atomic::Ordering;

fn dashed_line(
    d: &mut pleasant_ui::Draw<'_>,
    x: f32,
    top: f32,
    bottom: f32,
    color: VgColor,
) {
    let mut y = top;
    while y < bottom {
        d.line(x, y, x, (y + 4.0).min(bottom), color, 1.0);
        y += 8.0;
    }
}

fn release_curve_points(
    laid: &EnvelopeLayout,
    release_curve: f32,
    speed_octaves: f32,
) -> [(f32, f32); 25] {
    let start_x = laid.hold_end.0;
    let width = laid.release_end.0 - start_x;
    let hold_y = laid.hold_y;
    let span_y = laid.rest_y - hold_y;
    std::array::from_fn(|i| {
        let t = i as f32 / 24.0;
        let t_eff = if speed_octaves > 0.0 {
            let scale = 1.0 + speed_octaves.min(3.0) * 0.75;
            (t * scale).min(1.0)
        } else if speed_octaves < 0.0 {
            let scale = 1.0 + (-speed_octaves).min(3.0) * 0.65;
            t / scale
        } else {
            t
        };
        (start_x + width * t, hold_y + span_y * ease(t_eff, release_curve))
    })
}

fn draw_release_band(
    d: &mut pleasant_ui::Draw<'_>,
    base: &[(f32, f32); 25],
    bound: &[(f32, f32); 25],
    color: VgColor,
    fill_alpha: f32,
    stroke_alpha: f32,
) {
    let mut poly = [(0.0, 0.0); 50];
    poly[..25].copy_from_slice(base);
    for i in 0..25 {
        poly[25 + i] = bound[24 - i];
    }
    d.fill_poly(&poly, VgColor { a: fill_alpha, ..color });
    d.stroke_dashed_poly(
        bound,
        2,
        2,
        VgColor {
            a: stroke_alpha,
            ..color
        },
        1.25,
    );
}

fn draw_stage_wash(
    d: &mut pleasant_ui::Draw<'_>,
    stage: &[(f32, f32)],
    rest_y: f32,
    color: VgColor,
    alpha: f32,
) {
    if stage.len() < 2 || alpha < 0.004 {
        return;
    }
    let mut poly = Vec::with_capacity(stage.len() + 2);
    poly.extend_from_slice(stage);
    if let (Some(&first), Some(&last)) = (stage.first(), stage.last()) {
        poly.push((last.0, rest_y));
        poly.push((first.0, rest_y));
        d.fill_poly(&poly, VgColor { a: alpha, ..color });
    }
}

impl EnvelopeView {
    pub(super) fn draw_view(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let mut d = appearance::painter(cx, canvas, WIDTH);
        let params = super::super::EditorData::params.get(cx);
        let values = self.values();
        let laid = layout(Viewport::from_tuple(GRAPH), values);
        let points = path(&laid, values);
        let hover =
            pleasant_ui::idle_hover(self.hover, self.drag.is_some() || self.press.is_some());
        let active = self
            .drag
            .as_ref()
            .map(|drag| drag.hit)
            .or_else(|| self.press.as_ref().map(|press| press.press.target))
            .or_else(|| self.edit.as_ref().map(|edit| edit.target))
            .or_else(|| {
                hover.and_then(|(x, y)| {
                    self.interactive_hit(&laid, (x, y))
                        .or_else(|| Self::label_hit((x, y)))
                })
            });

        let pd_focus = self.display.program_focus();
        let pd_focused = params.program_on.value() && pd_focus != ProgramFocus::None;
        let pd_active = params.program_on.value()
            && (params.input_dependence.value().abs() > 0.0
                || params.gr_dependence.value().abs() > 0.0
                || params.input_rate_amount.value().abs() > 0.0);

        let lookahead_ms = self.lookahead.unmodulated_plain_value();
        let lookahead_x = lookahead_marker_x(lookahead_ms, &laid, values);
        let total = values.attack_ms + values.hold_ms + values.release_ms;
        let exceeds = lookahead_ms > total;
        let marker_color = GOLD;
        d.rect(GRAPH.0, GRAPH.1, GRAPH.2, GRAPH.3, PANEL);
        if let Some(hit) = active {
            let rect = Self::zone_rect(&laid, hit);
            let mut highlight = TEAL;
            highlight.a = 0.10;
            d.rect(rect.0, rect.1, rect.2, rect.3, highlight);
        } else if pd_focused {
            let rect = Self::zone_rect(&laid, EnvelopeHit::ReleaseLength);
            d.rect(rect.0, rect.1, rect.2, rect.3, VgColor { a: 0.07, ..TEAL });
        }
        let mut anticipation = marker_color;
        anticipation.a = 0.10;
        d.rect(
            GRAPH.0,
            GRAPH.1,
            lookahead_x - GRAPH.0,
            GRAPH.3,
            anticipation,
        );
        let attack_live = self
            .display
            .attack_stage_activity
            .load(Ordering::Relaxed)
            .clamp(0.0, 1.0);
        let hold_live = self
            .display
            .hold_stage_activity
            .load(Ordering::Relaxed)
            .clamp(0.0, 1.0);
        let release_live = self
            .display
            .release_stage_activity
            .load(Ordering::Relaxed)
            .clamp(0.0, 1.0);
        let live_oct = if pd_active {
            self.display.release_speed_activity.load(Ordering::Relaxed)
        } else {
            0.0
        };
        let has_live_pd_trace = pd_active && live_oct.abs() > 0.02;
        let live_pd_col = if live_oct > 0.0 { TEAL } else { GOLD };

        let stage_points = |left: f32, right: f32| -> Vec<(f32, f32)> {
            points
                .iter()
                .copied()
                .filter(|p| p.0 >= left && p.0 <= right)
                .collect()
        };
        let attack_pts = stage_points(laid.start.0, laid.attack_end.0);
        let hold_pts = stage_points(laid.attack_end.0, laid.hold_end.0);
        let release_pts = stage_points(laid.hold_end.0, laid.release_end.0);

        for x in [
            laid.start.0,
            laid.attack_end.0,
            laid.hold_end.0,
            laid.release_end.0,
        ] {
            d.line(x, GRAPH.1, x, GRAPH.1 + GRAPH.3, LINE, 1.0);
        }

        // Subtle live stage under-curve washes (fading to invisible when idle).
        if attack_live > 0.01 {
            draw_stage_wash(&mut d, &attack_pts, laid.rest_y, TEAL, 0.14 * attack_live);
        }
        if hold_live > 0.01 {
            draw_stage_wash(&mut d, &hold_pts, laid.rest_y, GOLD, 0.14 * hold_live);
        }
        if release_live > 0.01 {
            if has_live_pd_trace {
                let live_pts = release_curve_points(&laid, values.release_curve, live_oct);
                draw_stage_wash(
                    &mut d,
                    &live_pts,
                    laid.rest_y,
                    live_pd_col,
                    0.14 * release_live,
                );
            } else {
                draw_stage_wash(
                    &mut d,
                    &release_pts,
                    laid.rest_y,
                    TEAL,
                    0.14 * release_live,
                );
            }
        }

        // DSP-faithful Program Dependence release spread and live operating-point overlay.
        if pd_active {
            let (fast_ratio, slow_ratio) = crate::dsp::envelope::release_speed_bounds(
                params.release.value() as f64,
                params.input_dependence.value() as f64,
                params.gr_dependence.value() as f64,
                params.input_rate_amount.value() as f64,
            );
            let base_rel = release_curve_points(&laid, values.release_curve, 0.0);
            let fill_a = if pd_focused { 0.22 } else { 0.12 };
            let stroke_a = if pd_focused { 0.85 } else { 0.55 };
            if fast_ratio > 1.03 {
                let fast_oct = (fast_ratio as f32).log2();
                let fast_pts = release_curve_points(&laid, values.release_curve, fast_oct);
                draw_release_band(&mut d, &base_rel, &fast_pts, TEAL, fill_a, stroke_a);
            }
            if slow_ratio < 0.97 {
                let slow_oct = (slow_ratio as f32).log2();
                let slow_pts = release_curve_points(&laid, values.release_curve, slow_oct);
                draw_release_band(&mut d, &base_rel, &slow_pts, GOLD, fill_a, stroke_a);
            }
            if has_live_pd_trace {
                let live_alpha = (live_oct.abs() / 0.18).clamp(0.0, 1.0);
                let live_pts = release_curve_points(&laid, values.release_curve, live_oct);
                let halo_strength = live_alpha * release_live.max(0.5);
                d.poly(
                    &live_pts,
                    VgColor {
                        a: 0.26 * halo_strength,
                        ..live_pd_col
                    },
                    5.0,
                );
                d.poly(
                    &live_pts,
                    VgColor {
                        a: 0.90 * live_alpha,
                        ..live_pd_col
                    },
                    2.2,
                );
            }
        }

        d.outline(GRAPH, LINE);
        let attack_active = matches!(
            active,
            Some(EnvelopeHit::AttackLength | EnvelopeHit::AttackCurve)
        );
        let release_active = matches!(
            active,
            Some(EnvelopeHit::ReleaseLength | EnvelopeHit::ReleaseCurve)
        );
        // Draw stage paths separately so the active or live-illuminated stage can brighten independently.
        for (stage, stage_active, live, live_col, suppress_base_glow) in [
            (&attack_pts, attack_active, attack_live, TEAL, false),
            (
                &hold_pts,
                active == Some(EnvelopeHit::HoldLength),
                hold_live,
                GOLD,
                false,
            ),
            (
                &release_pts,
                release_active,
                release_live,
                TEAL,
                has_live_pd_trace,
            ),
        ] {
            if live > 0.01 && !suppress_base_glow {
                let glow_col = if stage_active { GOLD } else { live_col };
                d.poly(
                    stage,
                    VgColor {
                        a: 0.28 * live,
                        ..glow_col
                    },
                    5.0,
                );
            }
            let base_col = if stage_active {
                GOLD
            } else if live > 0.01 && !suppress_base_glow {
                live_col
            } else {
                TEAL
            };
            d.poly(
                stage,
                base_col,
                if stage_active {
                    3.0
                } else if live > 0.01 && !suppress_base_glow {
                    2.0 + 0.6 * live
                } else {
                    2.0
                },
            );
            if live > 0.01 && !suppress_base_glow {
                d.poly(
                    stage,
                    VgColor {
                        a: 0.45 * live,
                        ..TEXT
                    },
                    1.15,
                );
            }
        }
        for (hit, point) in [
            (EnvelopeHit::AttackCurve, laid.attack_curve),
            (EnvelopeHit::ReleaseCurve, laid.release_curve),
        ] {
            d.eq_node(
                point.0,
                point.1,
                if active == Some(hit) { GOLD } else { TEAL },
                active == Some(hit),
            );
        }
        // Show duration proportions along the bottom edge of the preview.
        let mut x = GRAPH.0;
        for (ms, color, live) in [
            (values.attack_ms, TEAL, attack_live),
            (values.hold_ms, GOLD, hold_live),
            (values.release_ms, if has_live_pd_trace { live_pd_col } else { TEAL }, release_live),
        ] {
            let width = GRAPH.2 * ms / total;
            let extra = if live > 0.01 { 1.5 * live } else { 0.0 };
            d.rect(
                x,
                GRAPH.1 + GRAPH.3 - 5.0 - extra,
                width,
                3.0 + extra,
                color,
            );
            if live > 0.01 && width > 1.0 {
                d.rect(
                    x,
                    GRAPH.1 + GRAPH.3 - 5.0 - extra,
                    width,
                    1.0,
                    VgColor {
                        a: 0.50 * live,
                        ..TEXT
                    },
                );
            }
            x += width;
        }
        dashed_line(
            &mut d,
            lookahead_x,
            GRAPH.1,
            GRAPH.1 + GRAPH.3 - 8.0,
            marker_color,
        );
        let line_active = self
            .drag
            .as_ref()
            .is_some_and(|drag| drag.lookahead_on_graph)
            || hover.is_some_and(|point| {
                lookahead_line_hit(&laid, point, lookahead_x)
                    && self.interactive_hit(&laid, point) == Some(EnvelopeHit::Lookahead)
            });
        if line_active {
            let mut guide = GOLD;
            guide.a = 0.65;
            for x in [lookahead_x - 4.0, lookahead_x + 4.0] {
                d.line(x, GRAPH.1, x, GRAPH.1 + GRAPH.3 - 8.0, guide, 1.0);
            }
        }
        if exceeds {
            d.text_right(GRAPH.0 + GRAPH.2 - 5.0, GRAPH.1 + 14.0, ">>>", 10.0, MUTED);
        }
        let slider_active = active == Some(EnvelopeHit::Lookahead);
        d.rect(LOOK_BAR.0, LOOK_BAR.1, LOOK_BAR.2, LOOK_BAR.3, PANEL);
        let mut slider_highlight = GOLD;
        slider_highlight.a = if slider_active { 0.12 } else { 0.04 };
        d.rect(
            LOOK_BAR.0,
            LOOK_BAR.1,
            LOOK_BAR.2,
            LOOK_BAR.3,
            slider_highlight,
        );
        let mut slider_fill = GOLD;
        slider_fill.a = if slider_active { 0.28 } else { 0.18 };
        let bar_x = lookahead_bar_x(lookahead_ms);
        d.rect(
            LOOK_BAR.0,
            LOOK_BAR.1,
            bar_x - LOOK_BAR.0,
            LOOK_BAR.3,
            slider_fill,
        );
        for (ms, color) in [
            (values.attack_ms, MUTED),
            (values.attack_ms + values.hold_ms, MUTED),
            (total, MUTED),
        ] {
            if ms <= 2000.0 {
                dashed_line(
                    &mut d,
                    lookahead_bar_x(ms),
                    LOOK_BAR.1,
                    LOOK_BAR.1 + LOOK_BAR.3,
                    color,
                );
            }
        }
        let mut slider_border = GOLD;
        slider_border.a = if slider_active { 0.8 } else { 0.35 };
        d.outline(LOOK_BAR, slider_border);
        let thumb_x = bar_x.clamp(LOOK_BAR.0 + 3.0, LOOK_BAR.0 + LOOK_BAR.2 - 3.0);
        d.rect(thumb_x - 3.0, LOOK_BAR.1 + 4.0, 6.0, LOOK_BAR.3 - 8.0, GOLD);
        let text = format!(
            "LOOKAHEAD {}",
            self.lookahead
                .normalized_value_to_string(self.lookahead.unmodulated_normalized_value(), true)
        );
        d.text_centered(
            LOOK_BAR.0 + LOOK_BAR.2 * 0.5,
            LOOK_BAR.1 + 20.0,
            &text,
            11.0,
            GOLD,
        );

        // Prominent direct-drag Attack / Hold / Release slider rows.
        for (hit, name) in [
            (EnvelopeHit::AttackLength, "ATTACK"),
            (EnvelopeHit::HoldLength, "HOLD"),
            (EnvelopeHit::ReleaseLength, "RELEASE"),
        ] {
            let param = self.param(hit);
            let row = Self::label_rect(hit).unwrap_or((10.0, SLIDERS_Y, WIDTH - 20.0, SLIDER_ROW_H));
            let track = Self::timing_track(hit);
            let value_rect = Self::timing_value_rect(hit);
            let value =
                param.normalized_value_to_string(param.unmodulated_normalized_value(), true);
            let is_active = active == Some(hit);
            let accent = if is_active { GOLD } else { TEAL };
            let mut fill = accent;
            fill.a = if is_active { 0.34 } else { 0.24 };
            let thumb_x = Self::timing_thumb(hit, timing_slider_norm(hit, values));
            let mid_y = row.1 + row.3 * 0.5;

            d.with_label_font(|d| {
                d.text_middle(
                    row.0 + 2.0,
                    mid_y,
                    name,
                    12.0,
                    if is_active { TEXT } else { MUTED },
                );
            });

            d.rect(track.0, track.1, track.2, track.3, PANEL);
            d.rect(track.0, track.1, thumb_x - track.0, track.3, fill);
            let border = if is_active {
                VgColor { a: 0.75, ..accent }
            } else {
                LINE
            };
            d.outline(track, border);
            d.rect(
                thumb_x - THUMB_HALF_W,
                track.1 + 3.0,
                THUMB_HALF_W * 2.0,
                track.3 - 6.0,
                accent,
            );

            if self.edit.as_ref().is_some_and(|edit| edit.target == hit) {
                continue;
            }
            let baseline = mid_y + 4.5;
            d.text_right(value_rect.0 + value_rect.2, baseline, &value, 13.0, TEXT);
            if hover.is_some_and(|p| Viewport::from_tuple(value_rect).contains(p.0, p.1)) {
                d.value_underline(value_rect, baseline, GOLD);
            }
        }
        if let Some(edit) = &self.edit {
            d.value_edit(edit, GOLD);
        }
    }
}
