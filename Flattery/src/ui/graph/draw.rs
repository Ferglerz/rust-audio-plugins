use super::*;
use nih_plug_vizia::vizia::vg::{Align, Baseline, Color, Paint};
use pleasant_ui::{
    draw::READABLE_AXIS_SIZE,
    theme::{EQ_COLORS, GOLD, LINE, MUTED, TEAL},
    Draw,
};

pub(crate) fn band_color(id: u64) -> Color {
    EQ_COLORS[id.saturating_sub(1) as usize % EQ_COLORS.len()]
}

#[derive(Default)]
pub(crate) struct CurveCache {
    nodes: Vec<StrengthNode>,
    key: Option<(GraphLayout, Option<u64>, f64)>,
    response: pleasant_eq::ResponseCache,
    band: Vec<(f32, f32)>,
    sum: Vec<(f32, f32)>,
}

impl CurveCache {
    pub(crate) fn update(
        &mut self,
        layout: GraphLayout,
        nodes: &[StrengthNode],
        selected: Option<u64>,
        overall_pct: f64,
    ) {
        let key = (layout, selected, overall_pct);
        if self.key == Some(key) && self.nodes == nodes {
            return;
        }
        self.key = Some(key);
        self.nodes.clear();
        self.nodes.extend_from_slice(nodes);
        let enabled: Vec<_> = nodes.iter().filter(|n| n.enabled).collect();
        let coefficients: Vec<_> = enabled.iter().map(|n| n.coefficients()).collect();
        let mut freqs: Vec<_> = (0..=380)
            .map(|i| layout.x_to_freq(layout.gx + layout.gw * i as f32 / 380.0))
            .collect();
        freqs.extend(enabled.iter().map(|n| n.freq));
        freqs.sort_unstable_by(f64::total_cmp);
        self.response
            .update(&coefficients, &freqs, crate::strength::CURVE_RATE);
        let points = |out: &mut Vec<(f32, f32)>, values: &[f64], offset_pct: f64| {
            out.clear();
            out.extend(freqs.iter().zip(values).map(|(&hz, &db)| {
                let pct = (db / 0.24 + offset_pct).clamp(-AMOUNT_RANGE_PCT, AMOUNT_RANGE_PCT);
                (layout.freq_to_x(hz), layout.amount_to_y(pct))
            }));
        };
        self.band.clear();
        if let Some(i) = enabled.iter().position(|n| Some(n.id) == selected) {
            points(&mut self.band, self.response.band(i), overall_pct);
        }
        points(&mut self.sum, self.response.sum(), overall_pct);
    }

    pub(crate) fn nodes(&self) -> &[StrengthNode] {
        &self.nodes
    }
}

impl GraphLayout {
    pub fn draw_grid(&self, d: &mut Draw) {
        let bg = if d.light {
            pleasant_ui::theme::PANEL
        } else {
            pleasant_ui::theme::rgb(24, 28, 34)
        };
        d.rect(self.gx, self.gy, self.gw, self.gh, bg);

        for pct in [-50.0, 50.0] {
            let y = self.amount_to_y(pct);
            d.line(
                self.gx,
                y,
                self.gx + self.gw,
                y,
                pleasant_ui::theme::with_alpha(LINE, 0.45),
                1.0,
            );
        }
        d.line(
            self.gx,
            self.center_y(),
            self.gx + self.gw,
            self.center_y(),
            LINE,
            1.2,
        );
        d.log_freq_grid(
            (self.gx, self.gy, self.gw, self.gh),
            LogFrequencyAxis {
                minimum_hz: self.min_freq,
                maximum_hz: self.max_freq,
            },
            Some(self.gy + self.gh + 19.0),
            LINE,
            MUTED,
            READABLE_AXIS_SIZE,
        );
    }

    pub(crate) fn draw_direction_labels(&self, d: &mut Draw) {
        let x = self.gx - 22.0;
        let size = pleasant_ui::draw::READABLE_LABEL_SIZE;
        d.with_label_font(|d| {
            let mut paint = Paint::color(d.color(MUTED));
            if let Some(font) = d.font {
                paint.set_font(&[font]);
            }
            paint.set_font_size(size * d.s);
            paint.set_text_align(Align::Center);
            paint.set_text_baseline(Baseline::Middle);
            for (label, direction) in [("Emphasize", -1.0), ("Flatten", 1.0)] {
                let y = self.center_y() + direction * self.gh * 0.25;
                let text_y = y - direction * 13.0;
                let start = text_y + direction * (d.text_width(label, size) * 0.5 + 7.0);
                let tip = start + direction * 19.0;
                d.line(x, start, x, tip, MUTED, 1.4);
                d.poly(
                    &[
                        (x - 3.5, tip - direction * 5.0),
                        (x, tip),
                        (x + 3.5, tip - direction * 5.0),
                    ],
                    MUTED,
                    1.4,
                );
                d.c.save();
                d.c.translate(d.ox + (x + d.offset_x) * d.s, d.oy + text_y * d.s);
                d.c.rotate(-std::f32::consts::FRAC_PI_2);
                let _ = d.c.fill_text(0.0, 0.0, label, &paint);
                d.c.restore();
            }
        });
    }

    fn spectrum_points(&self, spectrum: &[f32], bin_hz: f64) -> Vec<(f32, f32)> {
        let right_hz = self.max_freq.min(spectrum.len() as f64 * bin_hz);
        if spectrum.is_empty() || !bin_hz.is_finite() || right_hz <= self.min_freq {
            return Vec::new();
        }
        let edge = |hz: f64| {
            let bin = (hz / bin_hz - 1.0).clamp(0.0, (spectrum.len() - 1) as f64);
            let left = spectrum[bin.floor() as usize] as f64;
            let right = spectrum[bin.ceil() as usize] as f64;
            (
                self.freq_to_x(hz),
                self.mag_to_y(left + (right - left) * bin.fract()),
            )
        };
        let mut points = Vec::with_capacity(spectrum.len() + 2);
        points.push(edge(self.min_freq));
        for (k, &db) in spectrum.iter().enumerate() {
            let hz = (k + 1) as f64 * bin_hz;
            if hz > self.min_freq && hz < right_hz {
                points.push((self.freq_to_x(hz), self.mag_to_y(db as f64)));
            }
        }
        points.push(edge(right_hz));
        points
    }

    pub fn draw_analysis(
        &self,
        d: &mut Draw,
        spec_in: &[f32],
        spec_out: &[f32],
        gain_db: &[f32],
        bin_hz: f64,
        bypassed: bool,
    ) {
        let bottom = self.gy + self.gh;
        let in_pts = self.spectrum_points(spec_in, bin_hz);
        if !in_pts.is_empty() {
            d.area(&in_pts, bottom, Color::rgba(80, 145, 220, 42));
            d.poly_above(&in_pts, bottom, Color::rgba(110, 165, 235, 95), 1.0);
        }

        if !bypassed {
            let out_pts = self.spectrum_points(spec_out, bin_hz);
            if !out_pts.is_empty() {
                d.poly_above(&out_pts, bottom, Color::rgba(145, 210, 255, 195), 1.5);
            }
            self.draw_gain_ribbons(d, gain_db, bin_hz);
        }
    }

    fn draw_gain_ribbons(&self, d: &mut Draw, gain_db: &[f32], bin_hz: f64) {
        if gain_db.is_empty() || !bin_hz.is_finite() || bin_hz <= 0.0 {
            return;
        }
        let cy = self.center_y();
        let mut neg_pts = Vec::with_capacity(gain_db.len() + 2);
        let mut pos_pts = Vec::with_capacity(gain_db.len() + 2);
        neg_pts.push((self.gx, cy));
        pos_pts.push((self.gx, cy));

        let right_hz = self.max_freq.min(gain_db.len() as f64 * bin_hz);
        for (k, &db) in gain_db.iter().enumerate() {
            let hz = (k + 1) as f64 * bin_hz;
            if hz < self.min_freq || hz > right_hz {
                continue;
            }
            let x = self.freq_to_x(hz);
            let neg_y = self.gain_db_to_y(f64::from(db.min(0.0)));
            let pos_y = self.gain_db_to_y(f64::from(db.max(0.0)));
            neg_pts.push((x, neg_y));
            pos_pts.push((x, pos_y));
        }
        let end_x = self.freq_to_x(right_hz);
        neg_pts.push((end_x, cy));
        pos_pts.push((end_x, cy));

        if neg_pts.len() > 2 {
            let mut fill = TEAL;
            fill.a = 0.24;
            d.area(&neg_pts, cy, fill);
            let mut stroke = TEAL;
            stroke.a = 0.85;
            d.poly(&neg_pts, stroke, 1.4);
        }
        if pos_pts.len() > 2 {
            let mut fill = GOLD;
            fill.a = 0.24;
            d.area(&pos_pts, cy, fill);
            let mut stroke = GOLD;
            stroke.a = 0.85;
            d.poly(&pos_pts, stroke, 1.4);
        }
    }

    pub(crate) fn draw_curve(
        &self,
        d: &mut Draw,
        selected: Option<u64>,
        overall_pct: f64,
        bypassed: bool,
        cache: &CurveCache,
    ) {
        if let Some(id) = selected.filter(|_| !cache.band.is_empty()) {
            let color = if bypassed { MUTED } else { band_color(id) };
            let mut fill = color;
            fill.a = 0.08;
            d.area(&cache.band, self.amount_to_y(overall_pct), fill);
            d.poly(&cache.band, color, 1.2);
        }
        d.poly(&cache.sum, if bypassed { MUTED } else { GOLD }, 2.2);
        for n in &cache.nodes {
            let color = if n.enabled && !bypassed {
                band_color(n.id)
            } else {
                MUTED
            };
            d.eq_node(
                self.freq_to_x(n.freq),
                self.node_y(n, overall_pct),
                color,
                Some(n.id) == selected,
            );
        }
    }
}
