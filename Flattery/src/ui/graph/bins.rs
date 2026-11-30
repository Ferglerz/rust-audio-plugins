use super::GraphLayout;
use pleasant_ui::{
    theme::{rgb, with_alpha, BG, PANEL},
    Draw,
};

/// Bin widths shrink on a log axis. Fade narrow stripes before they alias,
/// and keep the bin boundaries cached between analyzer frames.
#[derive(Default)]
pub(crate) struct BinStripes {
    grid: Option<(GraphLayout, usize, f64)>,
    even_bins: Vec<(f32, f32)>,
}

impl BinStripes {
    fn update(&mut self, layout: GraphLayout, count: usize, bin_hz: f64) {
        let grid = (layout, count, bin_hz);
        if self.grid == Some(grid) {
            return;
        }
        self.grid = Some(grid);
        self.even_bins.clear();
        for bin in (0..count).step_by(2) {
            let hz = bin as f64 * bin_hz;
            if hz >= layout.max_freq {
                break;
            }
            if hz + bin_hz <= layout.min_freq {
                continue;
            }
            let x = layout.freq_to_x(hz);
            let width = layout.freq_to_x(hz + bin_hz) - x;
            self.even_bins.push((x, width));
        }
    }

    pub(crate) fn draw(&mut self, d: &mut Draw, layout: GraphLayout, count: usize, bin_hz: f64) {
        self.update(layout, count, bin_hz);
        let (base, stripe) = if d.light {
            (PANEL, BG)
        } else {
            (rgb(34, 40, 48), rgb(23, 27, 33))
        };
        d.rect(layout.gx, layout.gy, layout.gw, layout.gh, BG);
        let end = layout.freq_to_x(count as f64 * bin_hz);
        d.rect(layout.gx, layout.gy, end - layout.gx, layout.gh, base);
        for &(x, width) in &self.even_bins {
            let pixels = width * d.s;
            if pixels >= 0.5 {
                let contrast = (pixels * 0.25).min(1.0);
                d.rect(x, layout.gy, width, layout.gh, with_alpha(stripe, contrast));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stripes_cover_even_bins_on_the_displayed_fft_grid() {
        let layout = GraphLayout::default();
        let mut stripes = BinStripes::default();
        for (fft, rate) in [
            (512, 44100.0),
            (1024, 44100.0),
            (1024, 96000.0),
            (8192, 32000.0),
        ] {
            let hz = rate / fft as f64;
            stripes.update(layout, fft / 2, hz);
            let contains = |freq| {
                let x = layout.freq_to_x(freq);
                stripes
                    .even_bins
                    .iter()
                    .any(|&(left, width)| x >= left && x < left + width)
            };
            assert_eq!(
                contains(layout.min_freq),
                (layout.min_freq / hz) as usize % 2 == 0
            );
            for k in 0..fft / 2 {
                let center = (k as f64 + 0.5) * hz;
                if (layout.min_freq..layout.max_freq).contains(&center) {
                    assert_eq!(contains(center), k % 2 == 0);
                }
            }
        }
    }
}
