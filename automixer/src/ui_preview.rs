//! Offscreen render of the actual editor artwork; no DAW or UI automation.
use super::*;
use crate::Automixer;
use nih_plug_vizia::vizia::vg::{ImageFlags, PixelFormat, RenderTarget};
use pleasant_ui::preview::OffscreenGl;

#[test]
#[ignore = "Manual offscreen UI check; writes /tmp/automixer-{dark,light}.png"]
fn render_editor_preview() {
    render_previews(false);
}

#[test]
#[ignore = "Manual offscreen UI check; writes steady and transient spectral pull previews to /tmp"]
fn render_spectral_pull_preview() {
    render_previews(true);
}

fn render_previews(pulls_only: bool) {
    let mut gl = OffscreenGl::new();
    let canvas = gl.canvas_mut();
    for (mode_name, spectral, setup) in [
        ("gain", false, false),
        ("gain-link-hover", false, false),
        ("gain-group-menu", false, false),
        ("gain-midi", false, false),
        ("gain-setup", false, true),
        ("spectral", true, false),
        ("spectral-audition", true, false),
        ("spectral-pull-steady", true, false),
        ("spectral-pull-transient", true, false),
        ("spectral-page2", true, false),
        ("spectral-stale", true, false),
        ("spectral-setup", true, true),
    ] {
        if mode_name.starts_with("spectral-pull") != pulls_only {
            continue;
        }
        let mut network = Network::default();
        Arc::get_mut(&mut network.params).unwrap().spectral_bypass =
            BoolParam::new("Bypass spectral", !spectral).non_automatable();
        Arc::get_mut(&mut network.params).unwrap().mics[6].group =
            EnumParam::new("Group", MicGroup::Other);
        Arc::get_mut(&mut network.params).unwrap().mics[7].group =
            EnumParam::new("Group", MicGroup::Drums);
        {
            let params = Arc::get_mut(&mut network.params).unwrap();
            params.mics[0].spectral_weight =
                crate::params::float("Spectral weight", -12.0, -12.0, 12.0, " dB");
            params.mics[1].spectral_weight =
                crate::params::float("Spectral weight", 12.0, -12.0, 12.0, " dB");
            params.mics[0].eq_blend = crate::params::float("EQ blend", -100.0, -100.0, 100.0, " %");
            params.mics[1].eq_blend = crate::params::float("EQ blend", 100.0, -100.0, 100.0, " %");
        }
        let network = Arc::new(network);
        let mut instances: Vec<_> = (0..9).map(|_| Automixer::new(&network)).collect();
        let second_page = AutomixerView::new(
            instances[8].params.clone(),
            network.clone(),
            instances[8].registration.index,
        );
        assert_eq!(second_page.page, 1);
        let host_bypassed = &mut instances[5];
        let mut params = AutomixerParams::new(
            network.params.clone(),
            host_bypassed.registration.slot().cloned(),
            host_bypassed.registration.token,
        );
        params.set_test_bypass(true);
        host_bypassed.params = Arc::new(params);
        host_bypassed
            .registration
            .slot()
            .unwrap()
            .bind_editor_params(host_bypassed.registration.token, &host_bypassed.params);
        instances[3].params.toggle_strip_bypass();
        if mode_name == "spectral-audition" {
            instances[0].params.request_group("Monitor Mix");
            network
                .params
                .spectral_audition
                .store(true, Ordering::Relaxed);
        }
        let reductions = [1.5_f32, 5.2, 9.8, 0.0, 16.5, 0.0, 18.0, 18.0];
        for (i, name) in [
            "HOST", "ALICE", "BOB", "CHOIR L", "CHOIR R", "ENSEMBLE", "GUEST", "SPARE",
        ]
        .into_iter()
        .enumerate()
        {
            *network.params.mics[i].name.lock().unwrap() = name.into();
            let slot = &network.slots[i];
            slot.labels.lock().unwrap().input = Some(nih_plug::context::track::HardwareInput {
                first_channel: i,
                label: format!("Input {}", i + 1),
            });
            let input = [-21.0, -26.0, -31.0, -23.0, -43.0, -36.0, -57.0, -60.0][i];
            let reduction = reductions[i];
            slot.input_db.store(input, Ordering::Relaxed);
            slot.output_db.store(input - reduction, Ordering::Relaxed);
            slot.reduction_db.store(reduction, Ordering::Relaxed);
            slot.state.store(
                if i < 3 {
                    network::MIXING
                } else if i == 7 {
                    network::WAITING
                } else {
                    network::QUIET
                },
                Ordering::Relaxed,
            );
            slot.active.store(i < 3, Ordering::Relaxed);
            if !instances[i].params.bypassed() && i < 7 {
                slot.publish(0.1, i < 3, true);
            }
            slot.updated_ms.store(network.now_ms(), Ordering::Relaxed);
        }
        network.params.midi(0, 21, 92.0 / 127.0);
        let show_pull = mode_name.starts_with("spectral-pull");
        if spectral {
            let engine_count = if show_pull { 2 } else { 8 };
            let mut engines: Vec<_> = (0..engine_count)
                .map(|_| crate::spectral::Spectral::new(48000.0, 512))
                .collect();
            let frames = 8192;
            for n in 0..frames {
                for (i, engine) in engines.iter_mut().enumerate() {
                    let bin = if show_pull && i < 2 { 84 } else { 5 + i * 37 };
                    let attack =
                        if i == 1 && n >= frames - 512 && mode_name == "spectral-pull-transient" {
                            5.5
                        } else {
                            1.0
                        };
                    let sample = (std::f32::consts::TAU * bin as f32 * n as f32 / 2048.0).sin()
                        * 0.1
                        * attack;
                    engine.process(
                        [sample; 2],
                        &network,
                        Some(&network.slots[i]),
                        i,
                        instances[i].params.bypassed(),
                        crate::spectral::Settings {
                            gain: 10.0_f32.powf(-reductions[i] / 20.0),
                            ..crate::spectral::Settings::from_params(&network.params, i)
                        },
                    );
                }
            }
        }
        let mut view = AutomixerView::new(
            instances[0].params.clone(),
            network,
            instances[0].registration.index,
        );
        let (font, label_font) = view.fonts.load(canvas);
        if mode_name == "spectral-page2" {
            view.page = 1;
        }
        if show_pull {
            let graph = StripLayout::new(view.page_strips().first().unwrap().1).spectrum();
            view.hover = Some((graph.0 + graph.2 * 0.5, graph.1 + graph.3 * 0.5));
        }
        view.setup_open = setup;
        view.spectral_setup = spectral;
        if mode_name == "gain-link-hover" {
            view.hover = Some((LINK_GROUP.0 + LINK_GROUP.2 * 0.5, LINK_GROUP.1 + LINK_GROUP.3 * 0.5));
        } else if mode_name == "gain-group-menu" {
            view.open_group_menu(0);
            if let Some(body) = view.group_menu_body() {
                let row = AutomixerView::group_menu_row(body, 2);
                view.hover = Some((row.0 + 10.0, row.1 + 10.0));
            }
        } else if mode_name == "gain-midi" {
            view.open_midi_menu(7);
        }
        for (light, name, scale) in [
            (false, "dark", 1.0),
            (true, "light", if show_pull { 0.75 } else { 1.5 }),
        ] {
            // This fixture stays frozen while the offscreen renderer draws and reads back.
            for slot in &view.network.slots {
                slot.updated_ms.store(u64::MAX, Ordering::Relaxed);
            }
            if mode_name == "spectral-stale" {
                view.network.slots[0].updated_ms.store(0, Ordering::Relaxed);
            }
            let width = (SIZE.0 * scale) as u32;
            let height = (SIZE.1 * scale) as u32;
            canvas.set_size(width, height, 1.0);
            let target = canvas
                .create_image_empty(
                    width as usize,
                    height as usize,
                    PixelFormat::Rgba8,
                    ImageFlags::empty(),
                )
                .unwrap();
            canvas.set_render_target(RenderTarget::Image(target));
            canvas.clear_rect(
                0,
                0,
                width,
                height,
                nih_plug_vizia::vizia::vg::Color::black(),
            );
            let mut draw = Draw::new_fitted(
                canvas,
                light,
                (0.0, 0.0, width as f32, height as f32),
                SIZE,
                font,
            )
            .unwrap();
            draw.label_font = label_font;
            if show_pull {
                view.pull_motion.set(PullMotion::default());
                let now = Instant::now();
                view.paint_at(&mut draw, now);
                let mut draw = Draw::new_fitted(
                    draw.c,
                    light,
                    (0.0, 0.0, width as f32, height as f32),
                    SIZE,
                    font,
                )
                .unwrap();
                draw.label_font = label_font;
                view.paint_at(&mut draw, now + Duration::from_millis(95));
            } else {
                view.paint(&mut draw);
            }
            canvas.flush();
            let pixels = canvas.screenshot().unwrap();
            let bytes: Vec<u8> = pixels
                .buf()
                .iter()
                .flat_map(|p| [p.r, p.g, p.b, p.a])
                .collect();
            image::save_buffer(
                format!("/tmp/automixer-{mode_name}-{name}.png"),
                &bytes,
                width,
                height,
                image::ColorType::Rgba8,
            )
            .unwrap();
            canvas.delete_image(target);
        }

        if mode_name == "spectral-page2" {
            continue;
        }
        view.setup_open = false;
        let strip = view.visible()[2].1;
        let bypass = StripLayout::new(strip).bypass;
        let point = (bypass.0 + bypass.2 * 0.5, bypass.1 + bypass.3 * 0.5);
        assert!(view.toggle_bypass_at(point));
        assert!(instances[2].params.strip_bypassed());
        assert!(!instances[0].params.strip_bypassed());
        drop(instances.remove(2));
        let replacement = Automixer::new(&view.network);
        assert!(view.toggle_bypass_at(point));
        assert!(
            !replacement.params.strip_bypassed(),
            "a click on the old strip must not hit its replacement"
        );
    }
}
