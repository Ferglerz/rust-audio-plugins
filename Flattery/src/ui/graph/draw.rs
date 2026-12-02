use super::*;
use nih_plug_vizia::vizia::vg::{Align, Baseline, Color, Paint};
use pleasant_ui::{
    draw::READABLE_AXIS_SIZE,
    theme::{EQ_COLORS, GOLD, LINE, MUTED},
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
        overall: f64,
    ) {
        let key = (layout, selected, overall);
        if self.key == Some(key) && self.nodes == nodes {
            return;
        }
        self.key = Some(key);
        self.nodes.clear();
        self.nodes.extend_from_slice(nodes);
        let enabled: Vec<_> = nodes.iter().filter(|n| n.enabled).collect();
        let coefficients: Vec<_> = enabled.iter().map(|n| n.coefficients()).collect();
        let mut freqs: Vec<_> = (0..=410)
            .map(|i| layout.x_to_freq(layout.gx + layout.gw * i as f32 / 410.0))
            .collect();
        freqs.extend(enabled.iter().map(|n| n.freq));
        freqs.sort_unstable_by(f64::total_cmp);
        self.response
            .update(&coefficients, &freqs, crate::strength::CURVE_RATE);
        let points = |out: &mut Vec<(f32, f32)>, values: &[f64], offset| {
            out.clear();
            out.extend(
                freqs
                    .iter()
                    .zip(values)
                    .map(|(&hz, &db)| (layout.freq_to_x(hz), layout.db_to_y(db + offset))),
            );
        };
        self.band.clear();
        if let Some(i) = enabled.iter().position(|n| Some(n.id) == selected) {
            points(&mut self.band, self.response.band(i), overall);
        }
        points(&mut self.sum, self.response.sum(), overall);
    }

    pub(crate) fn nodes(&self) -> &[StrengthNode] {
        &self.nodes
    }
}

impl GraphLayout {
    pub fn draw_grid(&self, d: &mut Draw) {
        d.line(
            self.gx,
            self.center_y(),
            self.gx + self.gw,
            self.center_y(),
            LINE,
            1.0,
        );
        for (freq, label) in [
            (20., "20"),
            (50., "50"),
            (100., "100"),
            (200., "200"),
            (500., "500"),
            (1000., "1k"),
            (2000., "2k"),
            (5000., "5k"),
            (10000., "10k"),
            (20000., "20k"),
        ] {
            let x = self.freq_to_x(freq);
            d.line(x, self.gy, x, self.gy + self.gh, LINE, 1.0);
            d.text_centered(
                x,
                self.gy + self.gh + 19.0,
                label,
                READABLE_AXIS_SIZE,
                MUTED,
            );
        }
    }

    pub(crate) fn draw_direction_labels(&self, d: &mut Draw) {
        let x = self.gx - 24.0;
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

    pub fn draw_operate_window(&self, d: &mut Draw, min_db: f64, max_db: f64) {
        let bottom = self.gy + self.gh;
        let lo = self.mag_to_y(min_db);
        let hi = self.mag_to_y(max_db);
        let shade = Color::rgba(8, 10, 14, 75);
        d.rect(self.gx, lo, self.gw, bottom - lo, shade);
        d.rect(
            self.gx,
            self.center_y(),
            self.gw,
            hi - self.center_y(),
            shade,
        );
        for y in [lo, hi] {
            d.line(self.gx - 13.0, y, self.gx, y, MUTED, 2.0);
        }
    }

    /// Sample both viewport edges as well as the interior FFT bin centers.
    /// The first and last bins each cover half a bin beyond their center.
    fn spectrum_points(&self, spectrum: &[f32], bin_hz: f64) -> Vec<(f32, f32)> {
        let right_hz = self.max_freq.min(spectrum.len() as f64 * bin_hz);
        if spectrum.is_empty() || !bin_hz.is_finite() || right_hz <= self.min_freq {
            return Vec::new();
        }
        let edge = |hz: f64| {
            let bin = (hz / bin_hz - 0.5).clamp(0.0, (spectrum.len() - 1) as f64);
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
            let hz = (k as f64 + 0.5) * bin_hz;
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
        spectrum: &[f32],
        filters: &[(f32, f32)],
        bin_hz: f64,
    ) {
        let points = self.spectrum_points(spectrum, bin_hz);
        d.area(&points, self.gy + self.gh, Color::rgba(65, 140, 240, 45));
        d.poly_above(
            &points,
            self.gy + self.gh,
            Color::rgba(90, 160, 255, 165),
            1.4,
        );
        for &(hz, db) in filters {
            if db.abs() < 0.1
                || (hz as f64 + bin_hz * 0.5) <= self.min_freq
                || (hz as f64 - bin_hz * 0.5) >= self.max_freq
            {
                continue;
            }
            let x = self.freq_to_x(hz as f64 - bin_hz * 0.5);
            let w = self.freq_to_x(hz as f64 + bin_hz * 0.5) - x;
            let y = self.db_to_y(db as f64);
            d.rect(
                x,
                y.min(self.zero_y()),
                (w - 1.0).max(1.0),
                (y - self.zero_y()).abs(),
                Color::rgba(150, 167, 175, 92),
            );
        }
    }

    pub(crate) fn draw_curve(
        &self,
        d: &mut Draw,
        selected: Option<u64>,
        overall: f64,
        bypassed: bool,
        cache: &CurveCache,
    ) {
        if let Some(id) = selected.filter(|_| !cache.band.is_empty()) {
            let color = if bypassed { MUTED } else { band_color(id) };
            let mut fill = color;
            fill.a = 0.07;
            d.area(&cache.band, self.db_to_y(overall), fill);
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
                self.node_y(n, overall),
                color,
                Some(n.id) == selected,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spectrum_covers_the_visible_part_of_the_outer_bins() {
        let layout = GraphLayout::default();
        for fft in [128, 256, 512, 1024, 2048, 4096, 8192] {
            for rate in [32_000.0, 44_100.0, 96_000.0] {
                let bin_hz = rate / fft as f64;
                let spectrum: Vec<_> = (0..fft / 2).map(|k| -90.0 + (k % 60) as f32).collect();
                let points = layout.spectrum_points(&spectrum, bin_hz);
                let bin_at_left = (layout.min_freq / bin_hz - 0.5).max(0.0);
                assert_eq!(points[0], (layout.gx, layout.mag_to_y(-90.0 + bin_at_left)));
                assert_eq!(
                    points.last().unwrap().0,
                    layout.freq_to_x((rate * 0.5).min(layout.max_freq))
                );
                assert!(points.windows(2).all(|w| w[0].0 <= w[1].0));
            }
        }
        assert!(layout.spectrum_points(&[], 100.0).is_empty());
    }
}
