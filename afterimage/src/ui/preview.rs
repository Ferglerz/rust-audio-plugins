use super::*;
use crate::{
    engine::{Engine, Settings},
    tests::phrase_input,
};
use std::f32::consts::TAU;

fn preview_params(
    bloom: f32,
    melody: f32,
    motion: f32,
    clear: f32,
    mix: f32,
) -> Arc<AfterimageParams> {
    let percent = |name, value| {
        FloatParam::new(name, value, FloatRange::Linear { min: 0., max: 100. })
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_rounded(1))
    };
    Arc::new(AfterimageParams {
        melody: percent("Melody", melody),
        motion: percent("Motion", motion),
        clear: percent("Clear", clear),
        bloom: percent("Bloom", bloom),
        mix: percent("Mix", mix),
        ..AfterimageParams::default()
    })
}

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

#[test]
#[ignore = "Offscreen macOS Bloom low vs high comparison render"]
fn render_bloom_comparison() {
    let folder = std::env::temp_dir().join("afterimage-preview");
    std::fs::create_dir_all(&folder).unwrap();
    let mut gl = pleasant_ui::preview::OffscreenGl::new();

    for (tag, bloom_pct, link_peer) in [("LowBloom", 0.0_f32, false), ("HighBloom", 88.0_f32, true)] {
        let params = preview_params(bloom_pct, 55.0, 60.0, 45.0, 48.0);

        let shared = Arc::new(History::new(ROWS));
        let mut engine = Engine::new(48000., shared.clone());
        let mut peer = Engine::new(48000., Arc::new(History::new(ROWS)));
        if link_peer {
            peer.link();
            engine.link();
            peer.set_metering(false);
        }
        let view = AfterimageView::new(params, shared);
        let settings = Settings {
            decay: 16.,
            melody: 0.55,
            motion: 0.60,
            clear: 0.45,
            bloom: bloom_pct * 0.01,
            mix: 0.48,
        };
        let peer_settings = Settings {
            bloom: 0.,
            melody: 0.,
            motion: 0.,
            mix: 0.5,
            ..Settings::default()
        };
        for i in 0..48000 * 5 {
            let t = i as f32 / 48000.;
            if link_peer {
                let p = 0.24 * (TAU * 587.33 * t).sin() + 0.16 * (TAU * 880.0 * t).sin();
                peer.tick([p; 2], peer_settings);
            }
            engine.tick(phrase_input(t), settings);
            // Drain frames periodically so history + activity smoother step realistically.
            if i % 1600 == 0 {
                view.gather();
            }
        }
        // Step activity smoother a few times for steady-state knob glow.
        for (light, theme) in [(false, "Dark"), (true, "Light")] {
            gl.render_ppm(
                SIZE.0 as u32,
                SIZE.1 as u32,
                folder.join(format!("Afterimage-{tag}-{theme}.ppm")),
                |canvas| {
                    for _ in 0..6 {
                        view.paint(
                            canvas,
                            (0., 0., SIZE.0, SIZE.1),
                            light,
                            &theme.to_uppercase(),
                        );
                    }
                },
            );
        }
    }
    println!("{}", folder.display());
}
