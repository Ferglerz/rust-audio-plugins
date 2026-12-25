use super::{Draw, READABLE_LABEL_SIZE};
use crate::layout::Rect;
use crate::theme::{
    with_alpha, DANGER, GOLD, KNOB_CAP, KNOB_RING, LINE, MUTED, PANEL, RADII, TEXT, TYPOGRAPHY,
};
use nih_plug_vizia::vizia::vg::Color;

/// Shared geometry for knob drawing, captions, and editable readouts.
pub struct KnobLayout {
    pub cx: f32,
    pub cy: f32,
    pub radius: f32,
    pub label_y: f32,
    pub value_y: f32,
    pub label_size: f32,
    pub value_size: f32,
    bottom: f32,
}

impl KnobLayout {
    pub fn new(r: (f32, f32, f32, f32)) -> Self {
        // Widget bounds can pick up subpixel rounding at fractional editor scales.
        let compact = r.2 <= 64.5 && r.3 <= 96.5;
        let (cy, radius, label_y, value_y, label_size, value_size) = if compact {
            (r.1 + 45.0, 17.0, r.1 + 22.0, r.1 + 75.0, 9.2, 11.0)
        } else {
            let label_y = r.1 + 16.0;
            let value_y = r.1 + r.3 - 12.0;
            let cy = (label_y + value_y) * 0.5;
            let radius = ((cy - label_y - 8.0).min(r.2 * 0.38)).clamp(18.0, 42.0);
            (cy, radius, label_y, value_y, 11.0, 13.0)
        };
        Self {
            cx: r.0 + r.2 * 0.5,
            cy,
            radius,
            // Match the breathing room of Damian's taller knob slots.
            label_y: label_y.min(cy - radius - 14.0),
            value_y,
            label_size,
            value_size,
            bottom: r.1 + r.3,
        }
        .with_text_sizes(label_size, value_size)
    }

    pub fn with_text_sizes(mut self, label_size: f32, value_size: f32) -> Self {
        self.label_size = label_size;
        self.value_size = value_size;
        // Baselines must leave room for the full readout above them.
        self.value_y = self
            .value_y
            .max(self.cy + self.radius + value_size + 4.0)
            .min(self.bottom - crate::value_edit::VALUE_UNDERLINE_OFFSET - 1.0);
        self.radius = self.radius.min(self.value_y - self.cy - value_size - 4.0);
        self
    }

    pub fn value_rect(&self, x: f32, width: f32) -> (f32, f32, f32, f32) {
        (
            x,
            self.value_y - self.value_size - 3.0,
            width,
            self.value_size + 9.0,
        )
    }
}

/// Points along a knob arc, on the stack: arcs need at most 25 points and
/// allocating a `Vec` per knob per frame shows up in redraw-heavy editors.
fn arc_points(
    cx: f32,
    cy: f32,
    rad: f32,
    start: f32,
    sweep: f32,
    steps: usize,
) -> ([(f32, f32); 25], usize) {
    let steps = steps.clamp(1, 24);
    let mut points = [(0.0, 0.0); 25];
    let (mut sin, mut cos) = start.sin_cos();
    let (step_sin, step_cos) = (sweep / steps as f32).sin_cos();
    for point in &mut points[..=steps] {
        *point = (cx + rad * cos, cy + rad * sin);
        (sin, cos) = (sin * step_cos + cos * step_sin, cos * step_cos - sin * step_sin);
    }
    (points, steps + 1)
}

impl Draw<'_> {
    /// Shared small-radius button face and bottom accent bar.
    /// Animation amounts are in 0..=1.
    pub fn button_surface(
        &mut self,
        r: (f32, f32, f32, f32),
        color: Color,
        selected: f32,
        hover: f32,
        press: f32,
    ) {
        let selected = selected.clamp(0.0, 1.0);
        self.rounded_rect(r.0, r.1, r.2, r.3, RADII.control, PANEL);
        let mut face = LINE;
        face.a = 0.35;
        self.rounded_rect(r.0, r.1, r.2, r.3, RADII.control, face);
        let mut tint = TEXT;
        tint.a = (hover.clamp(0.0, 1.0) + press.clamp(0.0, 1.0)).clamp(0.0, 1.0)
            * if self.light { 0.10 } else { 0.05 };
        if tint.a > 0.0 {
            self.rounded_rect(r.0, r.1, r.2, r.3, RADII.control, tint);
        }
        if selected > 0.05 {
            let mut accent = color;
            accent.a *= selected;
            self.rounded_rect(r.0 + 4.0, r.1 + r.3 - 2.0, r.2 - 8.0, 2.0, 1.0, accent);
        }
    }

    pub fn button(&mut self, r: (f32, f32, f32, f32), label: &str, on: bool, color: Color) {
        self.button_aligned(r, label, on, color, true);
    }

    /// Labeled on/off switch for a module header, with the Open Wurli pill and state readout.
    pub fn toggle_switch(&mut self, r: (f32, f32, f32, f32), label: &str, on: bool, color: Color) {
        let (x, y, w, h) = r;
        let cy = y + h * 0.5;
        let track_x = x + w - 56.0;
        let accent_text = if self.light { TEXT } else { color };
        self.text_middle(x, cy, label, 11.0, accent_text);
        self.rounded_rect(
            track_x,
            cy - 6.5,
            28.0,
            13.0,
            6.5,
            if on { color } else { LINE },
        );
        self.circle(track_x + if on { 21.5 } else { 6.5 }, cy, 4.5, TEXT, true);
        self.text_middle(
            track_x + 35.0,
            cy,
            if on { "ON" } else { "OFF" },
            11.0,
            if on { accent_text } else { MUTED },
        );
        if self.is_hovered(r) {
            self.line(x, y + h - 1.0, x + w, y + h - 1.0, color, 1.0);
        }
    }

    pub fn appearance_button(&mut self, r: (f32, f32, f32, f32), label: &str) {
        self.with_label_font(|d| d.draw_appearance_button(r, label));
    }

    fn draw_appearance_button(&mut self, r: (f32, f32, f32, f32), label: &str) {
        let text_size = READABLE_LABEL_SIZE;
        const ICON_WIDTH: f32 = 14.0;
        const GAP: f32 = 6.0;
        let text_width = self.text_width(label, text_size);
        let left = r.0 + (r.2 - ICON_WIDTH - GAP - text_width) * 0.5;
        let center_y = r.1 + r.3 * 0.5;
        self.button_surface(r, MUTED, 0.0, self.is_hovered(r) as u8 as f32, 0.0);
        self.palette_icon(left + ICON_WIDTH * 0.5, center_y, MUTED);
        self.text_middle(left + ICON_WIDTH + GAP, center_y, label, text_size, MUTED);
    }

    fn button_aligned(
        &mut self,
        r: (f32, f32, f32, f32),
        label: &str,
        on: bool,
        color: Color,
        centered: bool,
    ) {
        let hovered = self.is_hovered(r);
        self.button_surface(
            r,
            if !on && color == MUTED { TEXT } else { color },
            on as u8 as f32,
            hovered as u8 as f32,
            0.0,
        );
        self.draw_button_label(r, label, on, color, centered);
    }

    pub fn button_tinted(&mut self, r: (f32, f32, f32, f32), label: &str, on: bool, color: Color) {
        self.button_tinted_aligned(r, label, on, color, true);
    }

    fn button_tinted_aligned(
        &mut self,
        r: (f32, f32, f32, f32),
        label: &str,
        on: bool,
        color: Color,
        centered: bool,
    ) {
        self.button_surface(
            r,
            color,
            on as u8 as f32,
            self.is_hovered(r) as u8 as f32,
            0.0,
        );
        self.draw_button_label(r, label, on, color, centered);
    }

    fn draw_button_label(
        &mut self,
        r: (f32, f32, f32, f32),
        label: &str,
        on: bool,
        _color: Color,
        centered: bool,
    ) {
        let size = READABLE_LABEL_SIZE;
        let label_color = if on { TEXT } else { MUTED };
        self.with_label_font(|d| {
            let y = r.1 + r.3 * 0.5 + 4.0;
            if centered {
                d.text_centered(r.0 + r.2 * 0.5, y, label, size, label_color);
            } else {
                d.text(r.0 + 10.0, y, label, size, label_color);
            }
        });
    }

    pub fn tab_button(&mut self, r: (f32, f32, f32, f32), label: &str, on: bool, color: Color) {
        self.button_aligned(r, label, on, color, true);
    }

    pub fn vertical_meter(
        &mut self,
        rect: (f32, f32, f32, f32),
        normalized: f32,
        from_top: bool,
        track_color: Color,
        fill_color: Color,
    ) {
        let (x, y, w, h) = rect;
        self.rect(x, y, w, h, track_color);
        let fill_h = h * normalized.clamp(0.0, 1.0);
        if fill_h > 0.5 {
            let fy = if from_top { y } else { y + h - fill_h };
            self.rect(x, fy, w, fill_h, fill_color);
        }
    }

    pub fn bypass_button(
        &mut self,
        r: (f32, f32, f32, f32),
        bypassed: bool,
        color: Color,
        hovered: bool,
        click_amt: f32,
    ) {
        let base_color = if bypassed { MUTED } else { color };
        let pulse = if hovered {
            let now_sec = (std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
                % 100_000) as f32
                * 0.001;
            (now_sec * 4.5).sin() * 0.5 + 0.5
        } else {
            0.0
        };

        // Background panel
        self.rect(r.0, r.1, r.2, r.3, PANEL);

        // Subtle hover / click interior tint
        if hovered || click_amt > 0.01 {
            let mut tint = base_color;
            tint.a = (0.04 + 0.06 * pulse + click_amt * 0.2).clamp(0.0, 1.0);
            self.rounded_rect(r.0, r.1, r.2, r.3, 5.0, tint);
        }

        // Hover outer halo
        if hovered || click_amt > 0.01 {
            let halo_expand = 1.5 + pulse * 2.0 + click_amt * 4.0;
            let mut halo_col = base_color;
            halo_col.a = (0.10 + 0.15 * pulse + click_amt * 0.35).clamp(0.0, 1.0);
            self.outline_rounded(
                r.0 - halo_expand,
                r.1 - halo_expand,
                r.2 + 2.0 * halo_expand,
                r.3 + 2.0 * halo_expand,
                5.0 + halo_expand * 0.5,
                halo_col,
                1.0,
            );
        }

        // Click burst ripple ring
        if click_amt > 0.05 {
            let rip_progress = 1.0 - click_amt;
            let rip_expand = 1.0 + rip_progress * 8.0;
            let mut rip_col = base_color;
            rip_col.a = (click_amt * 0.6).clamp(0.0, 1.0);
            self.outline_rounded(
                r.0 - rip_expand,
                r.1 - rip_expand,
                r.2 + 2.0 * rip_expand,
                r.3 + 2.0 * rip_expand,
                5.0 + rip_expand * 0.5,
                rip_col,
                1.2,
            );
        }

        // Main outline
        let mut border_col = if bypassed {
            if hovered {
                TEXT
            } else {
                LINE
            }
        } else {
            color
        };
        if hovered && !bypassed {
            border_col.a = (0.8 + 0.2 * pulse).clamp(0.0, 1.0);
        }
        self.outline(r, border_col);

        // Power icon with click pop
        let icon_col = if bypassed {
            if hovered {
                TEXT
            } else {
                MUTED
            }
        } else {
            color
        };
        if click_amt > 0.01 {
            let scale = 1.0 + click_amt * 0.15;
            let line_width = 1.4 + click_amt * 0.4;
            self.power_icon_scaled(
                r.0 + r.2 * 0.5,
                r.1 + r.3 * 0.5,
                icon_col,
                scale,
                line_width,
            );
        } else {
            self.power_icon(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5, icon_col);
        }
    }

    pub fn bypass_button_static(&mut self, r: (f32, f32, f32, f32), bypassed: bool, color: Color) {
        self.bypass_button(r, bypassed, color, false, 0.0);
    }

    pub fn knob(
        &mut self,
        r: (f32, f32, f32, f32),
        label: &str,
        value: &str,
        n: f32,
        color: Color,
        bypassed: bool,
    ) {
        let layout = KnobLayout::new(r);
        self.knob_with_layout(&layout, label, value, n, color, bypassed);
    }

    pub fn knob_with_layout(
        &mut self,
        layout: &KnobLayout,
        label: &str,
        value: &str,
        n: f32,
        color: Color,
        bypassed: bool,
    ) {
        self.draw_knob_with_layout::<false>(layout, label, value, n, color, bypassed);
    }

    pub fn knob_with_layout_bipolar(
        &mut self,
        layout: &KnobLayout,
        label: &str,
        value: &str,
        n: f32,
        color: Color,
        bypassed: bool,
    ) {
        self.draw_knob_with_layout::<true>(layout, label, value, n, color, bypassed);
    }

    fn draw_knob_with_layout<const BIPOLAR: bool>(
        &mut self,
        layout: &KnobLayout,
        label: &str,
        value: &str,
        n: f32,
        color: Color,
        bypassed: bool,
    ) {
        let KnobLayout {
            cx,
            cy,
            radius: rad,
            label_y,
            value_y,
            label_size,
            value_size,
            ..
        } = *layout;
        let scale = rad / 17.0;

        self.with_label_font(|d| {
            d.text_centered(
                cx,
                label_y,
                label,
                label_size,
                if bypassed { MUTED } else { TEXT },
            );
        });

        let start_angle = 135.0_f32.to_radians();
        let total_sweep = 270.0_f32.to_radians();
        let cur_angle = start_angle + total_sweep * n.clamp(0.0, 1.0);

        let (bg_pts, bg_len) = arc_points(cx, cy, rad, start_angle, total_sweep, 24);
        self.poly(&bg_pts[..bg_len], LINE, 2.5 * scale);

        let value_start = if BIPOLAR {
            start_angle + total_sweep * 0.5
        } else {
            start_angle
        };
        let value_sweep = cur_angle - value_start;
        let draw_value = if BIPOLAR {
            value_sweep.abs() > 0.001
        } else {
            n > 0.005
        };
        if !bypassed && draw_value {
            let extent = if BIPOLAR {
                value_sweep.abs() / total_sweep
            } else {
                n
            };
            let steps = ((24.0 * extent).ceil() as usize).max(2);
            let (val_pts, val_len) = arc_points(cx, cy, rad, value_start, value_sweep, steps);
            self.poly(&val_pts[..val_len], color, 2.5 * scale);
        }

        self.circle(cx, cy, 13.0 * scale, KNOB_CAP, true);
        self.circle(
            cx,
            cy,
            13.0 * scale,
            if bypassed {
                LINE
            } else {
                Color {
                    r: (KNOB_RING.r + color.r * 0.25).min(1.0),
                    g: (KNOB_RING.g + color.g * 0.25).min(1.0),
                    b: (KNOB_RING.b + color.b * 0.25).min(1.0),
                    a: 1.0,
                }
            },
            false,
        );

        let ind_color = if bypassed { MUTED } else { color };
        let nx = cx + 11.5 * scale * cur_angle.cos();
        let ny = cy + 11.5 * scale * cur_angle.sin();
        let n_inner_x = cx + 5.0 * scale * cur_angle.cos();
        let n_inner_y = cy + 5.0 * scale * cur_angle.sin();
        self.line(n_inner_x, n_inner_y, nx, ny, ind_color, 2.0 * scale);

        self.text_centered(
            cx,
            value_y,
            value,
            value_size,
            if bypassed {
                MUTED
            } else if self.light {
                TEXT
            } else {
                color
            },
        );
    }

    pub fn knob_bipolar(
        &mut self,
        r: (f32, f32, f32, f32),
        label: &str,
        value: &str,
        n: f32,
        color: Color,
        bypassed: bool,
    ) {
        self.knob_with_layout_bipolar(&KnobLayout::new(r), label, value, n, color, bypassed);
    }

    pub fn control(
        &mut self,
        r: (f32, f32, f32, f32),
        label: &str,
        value: &str,
        n: f32,
        color: Color,
    ) {
        self.draw_control(r, label, value, n, color, false);
    }

    pub fn control_bipolar(
        &mut self,
        r: (f32, f32, f32, f32),
        label: &str,
        value: &str,
        n: f32,
        color: Color,
    ) {
        self.draw_control(r, label, value, n, color, true);
    }

    fn draw_control(
        &mut self,
        r: (f32, f32, f32, f32),
        label: &str,
        value: &str,
        n: f32,
        color: Color,
        bipolar: bool,
    ) {
        self.rect(r.0, r.1, r.2, r.3, with_alpha(PANEL, 225.0 / 255.0));
        self.outline(
            r,
            Color {
                r: (LINE.r + color.r * 0.3).min(1.0),
                g: (LINE.g + color.g * 0.3).min(1.0),
                b: (LINE.b + color.b * 0.3).min(1.0),
                a: 1.0,
            },
        );
        self.text(r.0 + 12.0, r.1 + 18.0, label, 9.5, MUTED);
        let width = self.text_width(value, 11.0);
        self.text(r.0 + r.2 - 12.0 - width, r.1 + 18.0, value, 11.0, TEXT);
        let y = r.1 + 28.0 + crate::value_edit::SLIDER_SPACING_EXTRA;
        let bx = r.0 + 12.0;
        let bw = r.2 - 24.0;
        let bh = 16.0;
        self.rect(bx, y, bw, bh, LINE);
        let n = n.clamp(0.0, 1.0);
        if bipolar {
            let center = bx + bw * 0.5;
            let pos = bx + bw * n;
            if (n - 0.5).abs() > 0.002 {
                let (fx, fw) = if n >= 0.5 {
                    (center, pos - center)
                } else {
                    (pos, center - pos)
                };
                self.rect(fx, y, fw.max(1.0), bh, color);
            }
            self.rect(center - 0.5, y, 1.0, bh, MUTED);
        } else {
            self.rect(bx, y, bw * n, bh, color);
        }
    }

    /// Position from the text baseline, independently of the click/edit bounds.
    pub fn value_underline(&mut self, r: (f32, f32, f32, f32), baseline: f32, color: Color) {
        self.line(
            r.0 + 4.0,
            crate::value_edit::value_underline_y(baseline),
            r.0 + r.2 - 4.0,
            crate::value_edit::value_underline_y(baseline),
            color,
            1.0,
        );
    }

    pub fn value_edit<T>(&mut self, edit: &crate::value_edit::ValueEdit<T>, accent: Color) {
        let r = edit.rect;
        self.rect(r.0, r.1, r.2, r.3, PANEL);
        self.outline(r, if edit.invalid { DANGER } else { accent });
        let visible = edit.visible_range();
        let (start, end) = (visible.start, visible.end);
        let selection = edit.selection();
        let left = selection.start.max(start).min(end);
        let right = selection.end.min(end).max(left);
        self.rect(
            r.0 + 4.0 + edit.text[start..left].chars().count() as f32 * 6.6,
            r.1 + 2.0,
            edit.text[left..right].chars().count() as f32 * 6.6,
            r.3 - 4.0,
            Color { a: 0.25, ..accent },
        );
        self.text(
            r.0 + 4.0,
            r.1 + r.3 * 0.5 + 4.0,
            &edit.text[start..end],
            11.0,
            TEXT,
        );
        let caret_x = r.0 + 4.0 + edit.text[start..edit.cursor].chars().count() as f32 * 6.6;
        self.line(caret_x, r.1 + 3.0, caret_x, r.1 + r.3 - 3.0, accent, 1.0);
    }

    /// Full-bleed square editor header band with title and optional 1 px bottom divider.
    pub fn editor_header(
        &mut self,
        width: f32,
        height: f32,
        title: &str,
        title_x: f32,
        divider: bool,
    ) {
        self.square_rect(0.0, 0.0, width, height, PANEL);
        if divider {
            self.line(0.0, height, width, height, LINE, 1.0);
        }
        self.text_middle(title_x, height * 0.5, title, TYPOGRAPHY.title, GOLD);
    }

    /// Standard module card surface (`RADII.panel`) with an accent header label.
    pub fn module_card(&mut self, r: Rect, title: &str, accent: Color) {
        self.panel(r, PANEL, LINE);
        self.with_label_font(|d| {
            d.text(
                r.0 + 14.0,
                r.1 + 22.0,
                title,
                TYPOGRAPHY.module_title,
                accent,
            );
        });
    }

    /// Compact horizontal slider row with top label, right-aligned readout, track, and thumb.
    pub fn horizontal_slider(
        &mut self,
        r: Rect,
        label: &str,
        value: &str,
        norm: f32,
        accent: Color,
    ) {
        let (x, y, w, h) = r;
        let norm = norm.clamp(0.0, 1.0);
        let pad = 6.0;
        let track_y = y + (h * 0.68).clamp(24.0, (h - 9.0).max(24.0));
        let thumb_h = (h * 0.34).clamp(14.0, 18.0);
        self.with_label_font(|d| {
            d.text(x + pad, y + 11.0, label, TYPOGRAPHY.axis, accent);
        });
        self.text_right(x + w - pad, y + 11.0, value, TYPOGRAPHY.axis, TEXT);
        self.line(x + pad, track_y, x + w - pad, track_y, LINE, 4.0);
        let cx = x + pad + (w - pad * 2.0) * norm;
        self.panel(
            (cx - 3.0, track_y - thumb_h * 0.5, 6.0, thumb_h),
            accent,
            LINE,
        );
    }

    /// Shared dropdown popover container + item rows. Returns the currently hovered row index.
    pub fn dropdown_menu(
        &mut self,
        r: Rect,
        items: &[&str],
        selected: Option<usize>,
        accent: Color,
    ) -> Option<usize> {
        self.rounded_rect(r.0, r.1, r.2, r.3, RADII.control, PANEL);
        self.outline_rounded(r.0, r.1, r.2, r.3, RADII.control, LINE, 1.0);
        if items.is_empty() {
            return None;
        }
        let pad = 4.0;
        let row_h = ((r.3 - pad * 2.0) / items.len() as f32).max(1.0);
        let mut hovered_row = None;
        for (i, label) in items.iter().enumerate() {
            let row = (r.0 + pad, r.1 + pad + i as f32 * row_h, r.2 - pad * 2.0, row_h);
            let is_selected = selected == Some(i);
            let is_hovered = self.is_hovered(row);
            if is_hovered {
                hovered_row = Some(i);
            }
            if is_hovered || is_selected {
                self.rounded_rect(
                    row.0,
                    row.1,
                    row.2,
                    row.3,
                    RADII.control,
                    if is_hovered { LINE } else { with_alpha(LINE, 0.55) },
                );
            }
            self.with_label_font(|d| {
                d.text_middle(
                    row.0 + 8.0,
                    row.1 + row.3 * 0.5,
                    label,
                    TYPOGRAPHY.label,
                    if is_selected { accent } else { TEXT },
                );
            });
        }
        hovered_row
    }
}

/// Matching hit test for [`Draw::dropdown_menu`].
pub fn dropdown_menu_hit(r: Rect, count: usize, x: f32, y: f32) -> Option<usize> {
    if count == 0 || !crate::point_in_rect(x, y, r) {
        return None;
    }
    let pad = 4.0;
    let inner_h = r.3 - pad * 2.0;
    if inner_h <= 0.0 || y < r.1 + pad || y >= r.1 + r.3 - pad {
        return None;
    }
    let idx = (((y - (r.1 + pad)) / inner_h) * count as f32) as usize;
    Some(idx.min(count - 1))
}

#[cfg(test)]
mod knob_layout_tests {
    use super::KnobLayout;

    #[test]
    fn knob_captions_clear_arcs_and_stay_inside_slots() {
        for (w, h) in [
            (64.0, 96.0),
            (64.00001, 96.00001),
            (108.0, 108.0),
            (109.0, 109.0),
            (120.0, 180.0),
        ] {
            for (label_size, value_size) in [(9.2, 11.0), (13.0, 15.0)] {
                let layout =
                    KnobLayout::new((0.0, 0.0, w, h)).with_text_sizes(label_size, value_size);
                assert!(layout.label_y <= layout.cy - layout.radius - 14.0);
                assert!(layout.value_y - value_size >= layout.cy + layout.radius + 4.0);
                let rect = layout.value_rect(0.0, w);
                assert!(rect.1 + rect.3 <= h);
                assert!(crate::value_edit::value_underline_y(layout.value_y) + 0.5 < h);
            }
        }
        assert_eq!(KnobLayout::new((0.0, 0.0, 64.00001, 96.00001)).cy, 45.0);
    }
}
