use super::*;
use crate::{
    engine::{Engine, Settings},
    tests::phrase_input,
};

#[test]
#[ignore = "Offscreen macOS editor and audio render"]
fn render_phrase() {
    let shared = Arc::new(History::new(ROWS));
    let mut engine = Engine::new(48000., shared.clone());
    let view = AfterimageView::new(Arc::default(), shared);
    let folder = std::env::temp_dir().join("afterimage-preview");
    std::fs::create_dir_all(&folder).unwrap();
    let mut file = hound::WavWriter::create(
        folder.join("Afterimage.wav"),
        hound::WavSpec {
            channels: 2,
            sample_rate: 48000,
            bits_per_sample: 24,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .unwrap();
    let mut gl = pleasant_ui::preview::OffscreenGl::new();
    for i in 0..48000 * 19 {
        let y = engine.tick(phrase_input(i as f32 / 48000.), Settings::default());
        for s in y {
            file.write_sample((s.clamp(-1., 1.) * 8388607.).round() as i32)
                .unwrap();
        }
        if i == 48000 * 5 {
            for (light, label) in [(false, "Dark"), (true, "Light")] {
                gl.render_ppm(
                    SIZE.0 as u32,
                    SIZE.1 as u32,
                    folder.join(format!("Afterimage-{label}.ppm")),
                    |canvas| {
                        view.paint(
                            canvas,
                            (0., 0., SIZE.0, SIZE.1),
                            light,
                            &label.to_uppercase(),
                        );
                    },
                );
            }
        }
    }
    file.finalize().unwrap();
    println!("{}", folder.display());
}
