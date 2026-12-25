//! Offscreen visual check of the Flattery v0.2 editor.
use super::*;
use pleasant_ui::preview::OffscreenGl;

#[test]
#[ignore = "Manual macOS OpenGL check; saves Flattery preview frames to the temporary directory"]
fn render_frequency_probe_preview() {
    let mut gl = OffscreenGl::new();
    let params = Arc::new(FlatteryParams::default());
    let shared = Arc::new(Shared::new());
    let fft_size = params.quality.value().fft_size();
    let sample_rate = f64::from(shared.sample_rate.load(Ordering::Relaxed));
    let bump = |freq: f64, center: f64, width: f64| (-(freq / center).ln().powi(2) / width).exp();
    *shared.spectrum_in_db.write().unwrap() = (0..fft_size / 2)
        .map(|i| {
            let freq = (i + 1) as f64 * sample_rate / fft_size as f64;
            (-64.0
                + 24.0 * bump(freq, 260.0, 0.5)
                + 38.0 * bump(freq, 1075.0, 0.25)
                + 20.0 * bump(freq, 4200.0, 0.7)) as f32
        })
        .collect();
    *shared.spectrum_out_db.write().unwrap() = (0..fft_size / 2)
        .map(|i| {
            let freq = (i + 1) as f64 * sample_rate / fft_size as f64;
            (-64.0
                + 20.0 * bump(freq, 260.0, 0.5)
                + 28.0 * bump(freq, 1075.0, 0.35)
                + 19.0 * bump(freq, 4200.0, 0.7)) as f32
        })
        .collect();
    *shared.spectral_gain_db.write().unwrap() = (0..fft_size / 2)
        .map(|i| {
            let freq = (i + 1) as f64 * sample_rate / fft_size as f64;
            (3.0 * bump(freq, 410.0, 0.24) - 8.5 * bump(freq, 1100.0, 0.20)) as f32
        })
        .collect();
    shared.gr_db.store(3.4, Ordering::Relaxed);
    shared.out_peak_db.store(-1.2, Ordering::Relaxed);

    let mut view = FlatteryView::new(params, shared);
    view.create_node(view.layout.freq_to_x(350.0), view.layout.amount_to_y(-45.0));
    view.create_node(view.layout.freq_to_x(3200.0), view.layout.amount_to_y(30.0));
    view.drag = None;
    view.hover = Some((view.layout.freq_to_x(1100.0), GRAPH_Y + 120.0));

    for (light, theme) in [(false, "dark"), (true, "light")] {
        for (scale, size) in [(1.0, 100), (0.75, 75)] {
            let width = (WINDOW_W * scale).round() as u32;
            let height = (WINDOW_H * scale).round() as u32;
            let path = std::env::temp_dir().join(format!("flattery-v2-{theme}-{size}.ppm"));
            gl.render_ppm(width, height, path, |canvas| {
                view.paint_editor(
                    canvas,
                    BoundingBox::from_min_max(0.0, 0.0, width as f32, height as f32),
                    light,
                    if light { "Light" } else { "Dark" },
                );
            });
        }
    }
}
