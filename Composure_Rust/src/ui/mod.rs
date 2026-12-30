//! Vizia UI — single production page (1449×764). No multi-page nav.

mod appearance;
#[path = "controls/controls.rs"]
mod controls;
#[path = "controls/paint.rs"]
mod controls_paint;
mod debug_view;
mod detector_eq_view;
mod display;
mod draw_helpers;
mod envelope_view;
mod gr_meter_view;
#[path = "graph/graph_chrome.rs"]
mod graph_chrome;
#[path = "graph/graph_display.rs"]
pub mod graph_display;
#[path = "graph/graph_hit.rs"]
mod graph_hit;
mod graph_pages;
#[path = "graph/graph_view.rs"]
mod graph_view;
#[path = "graph/graph_view_draw.rs"]
mod graph_view_draw;
#[path = "controls/image_knob.rs"]
mod image_knob;
#[path = "controls/image_switch.rs"]
mod image_switch;
mod layout;
#[path = "controls/param_widget_ext.rs"]
mod param_widget_ext;
mod render;
#[path = "controls/step_points.rs"]
mod step_points;
mod theme;
mod tooltip;
#[path = "graph/threshold_lines.rs"]
mod threshold_lines;

use std::sync::atomic::Ordering;
use std::sync::Arc;

use nih_plug::prelude::*;
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::widgets::ResizeHandle;
use nih_plug_vizia::{create_vizia_editor, ViziaState, ViziaTheming};

use crate::params::ComposureParams;

pub use appearance::{
    PLEASANT_EDITOR_HEIGHT as EDITOR_HEIGHT, PLEASANT_EDITOR_WIDTH as EDITOR_WIDTH,
};
pub use display::UiDisplay;

#[derive(Lens, Clone)]
pub struct EditorData {
    pub params: Arc<ComposureParams>,
    pub display: Arc<UiDisplay>,
    pub appearance: u8,
    pub font: Arc<std::sync::OnceLock<nih_plug_vizia::vizia::vg::FontId>>,
    pub label_font: Arc<std::sync::OnceLock<nih_plug_vizia::vizia::vg::FontId>>,
}

impl Model for EditorData {
    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|_: &appearance::ToggleAppearance, _| {
            appearance::store().toggle();
            self.appearance = u8::from(appearance::store().light());
            self.params
                .editor_width
                .store(appearance::editor_width(), Ordering::Relaxed);
            cx.emit(nih_plug_vizia::widgets::GuiContextEvent::Resize);
            cx.needs_redraw();
        });
        event.map(|_: &appearance::RefreshAppearance, _| {
            let resolved = u8::from(appearance::store().light());
            if self.appearance != resolved {
                self.appearance = resolved;
                cx.needs_redraw();
            }
        });
    }
}

fn place_gr_meter<L, R, P, X>(
    cx: &mut Context,
    x: X,
    gr_db: L,
    range_db: R,
    params: P,
    display: Arc<UiDisplay>,
) where
    L: Lens<Target = f32> + Clone,
    R: Lens<Target = f32> + Clone,
    P: Lens<Target = Arc<ComposureParams>> + Clone + 'static,
    X: Lens<Target = Units>,
{
    gr_meter_view::GrMeterView::new(cx, gr_db, range_db, params, display)
        .position_type(PositionType::SelfDirected)
        .left(x)
        .top(Pixels(appearance::graph_y()))
        .width(Pixels(appearance::PLEASANT_METERS_W))
        .height(Pixels(appearance::PLEASANT_METER_HEIGHT));
}

pub fn preferred_editor_width() -> u32 {
    appearance::editor_width()
}

pub fn default_editor_state(width: Arc<std::sync::atomic::AtomicU32>) -> Arc<ViziaState> {
    ViziaState::new_screen_sized("Composure", move || {
        let width = width.load(Ordering::Relaxed);
        (width, EDITOR_HEIGHT)
    })
}

pub fn create(params: Arc<ComposureParams>, display: Arc<UiDisplay>) -> Option<Box<dyn Editor>> {
    params
        .editor_width
        .store(preferred_editor_width(), Ordering::Relaxed);
    let editor_state = params.editor_state.clone();
    create_vizia_editor(editor_state, ViziaTheming::Custom, move |cx, _| {
        build_editor_contents(cx, params.clone(), display.clone());
    })
}

fn build_editor_contents(cx: &mut Context, params: Arc<ComposureParams>, display: Arc<UiDisplay>) {
    EditorData {
        params: params.clone(),
        display: display.clone(),
        appearance: u8::from(appearance::store().light()),
        font: Arc::new(std::sync::OnceLock::new()),
        label_font: Arc::new(std::sync::OnceLock::new()),
    }
    .build(cx);
    graph_pages::build_model(cx);

    ZStack::new(cx, |cx| {
        appearance::Background::new(cx)
            .position_type(PositionType::SelfDirected)
            .width(Stretch(1.0))
            .height(Stretch(1.0));

        ZStack::new(cx, |cx| {
            controls::build_positioned_controls(cx, EditorData::params, display.clone());
            appearance::build_harmonics_bypass(cx);
            appearance::build_program_bypass(cx);
            debug_view::build(cx, EditorData::display);

            let initial_points = params.graph_store.load().graph.num_points;
            display.sync_graph_points(initial_points);

            let gr_lens = EditorData::display.map(|d| d.gr_db.load(Ordering::Relaxed));
            let range_lens =
                EditorData::params.map(|p| p.graph_range_mode.value().range_db() as f32);
            graph_pages::build(cx, params.clone(), display.clone());

            place_gr_meter(
                cx,
                EditorData::appearance.map(|_| Pixels(appearance::meter_x().0)),
                gr_lens.clone(),
                range_lens.clone(),
                EditorData::params,
                display.clone(),
            );
        })
        .position_type(PositionType::SelfDirected)
        .top(Pixels(appearance::content_offset()))
        .width(Pixels(appearance::editor_width() as f32))
        .height(Pixels(appearance::editor_height() as f32));

        appearance::build_selector(cx);
        tooltip::build(cx);
    })
    .id("root")
    .overflow(Overflow::Hidden)
    .child_space(Pixels(0.0))
    .width(Stretch(1.0))
    .height(Stretch(1.0));

    ResizeHandle::new(cx)
        .color(Color::transparent())
        .background_color(Color::transparent())
        .border_width(Pixels(0.0))
        .position_type(PositionType::SelfDirected)
        .right(Pixels(0.0))
        .bottom(Pixels(0.0))
        .width(Pixels(16.0))
        .height(Pixels(16.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_construction_finishes_without_hanging() {
        let (finished, result) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            let mut cx = Context::new(WindowSize::new(EDITOR_WIDTH, EDITOR_HEIGHT), 1.0);
            build_editor_contents(
                &mut cx,
                Arc::new(ComposureParams::default()),
                Arc::new(UiDisplay::default()),
            );
            finished.send(()).unwrap();
        });

        result
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("Composure editor construction must finish within five seconds");
        worker.join().unwrap();
    }

    #[test]
    #[ignore = "Offscreen macOS OpenGL visual preview of Composure editor"]
    fn render_editor_preview() {
        use nih_plug_vizia::vizia::backend::BackendContext;
        use nih_plug_vizia::vizia::vg::{
            renderer::OpenGl, Canvas as VgCanvas, Color as VgColor, ImageFlags, PixelFormat,
            RenderTarget,
        };
        use std::ffi::{c_char, c_void};
        use std::io::{BufWriter, Write};

        #[link(name = "OpenGL", kind = "framework")]
        extern "C" {
            fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
            fn glReadPixels(
                x: i32,
                y: i32,
                width: i32,
                height: i32,
                format: u32,
                ty: u32,
                data: *mut u8,
            );
        }

        let out_dir = std::env::var("COMPOSURE_PREVIEW_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir().join("composure-preview"));
        std::fs::create_dir_all(&out_dir).unwrap();

        let _gl = pleasant_ui::preview::OffscreenGl::new();

        let render_scene = |name: &str,
                            light: bool,
                            params: Arc<ComposureParams>,
                            display: Arc<UiDisplay>,
                            cursor: (f32, f32)| {
            // Force theme without mutating user prefs on disk by setting EditorData::appearance
            // through appearance::store() temporarily? No — use a fresh renderer canvas.
            let renderer = unsafe {
                OpenGl::new_from_function_cstr(|sym| {
                    dlsym(-2_isize as *mut c_void, sym.as_ptr()).cast()
                })
            }
            .expect("create OpenGL renderer");
            let mut canvas = VgCanvas::new(renderer).expect("create femtovg canvas");
            canvas.set_size(EDITOR_WIDTH, EDITOR_HEIGHT, 1.0);
            let target = canvas
                .create_image_empty(
                    EDITOR_WIDTH as usize,
                    EDITOR_HEIGHT as usize,
                    PixelFormat::Rgba8,
                    ImageFlags::empty(),
                )
                .expect("create offscreen render target");
            canvas.set_render_target(RenderTarget::Image(target));
            canvas.clear_rect(0, 0, EDITOR_WIDTH, EDITOR_HEIGHT, VgColor::black());

            // Sync appearance store light state for this render.
            while appearance::store().light() != light {
                appearance::store().toggle();
            }

            let mut cx = Context::new(WindowSize::new(EDITOR_WIDTH, EDITOR_HEIGHT), 1.0);
            let win_desc = Default::default();
            {
                let mut bcx = BackendContext::new(&mut cx);
                bcx.add_main_window(&win_desc, canvas, 1.0);
                bcx.set_window_size(EDITOR_WIDTH as f32, EDITOR_HEIGHT as f32);
            }
            cx.remove_user_themes();
            build_editor_contents(&mut cx, params, display);

            {
                let mut bcx = BackendContext::new_with_event_manager(&mut cx);
                bcx.process_events();
                bcx.process_data_updates();
                bcx.process_style_updates();
                bcx.process_visual_updates();
                bcx.send_event(Event::new(WindowEvent::MouseMove(cursor.0, cursor.1)));
                bcx.process_events();
                bcx.process_data_updates();
                bcx.process_style_updates();
                bcx.process_animations();
                bcx.process_visual_updates();
                bcx.draw();
            }

            // Read back the offscreen FBO (still bound as the canvas's render target).
            let mut rgba = vec![0u8; (EDITOR_WIDTH * EDITOR_HEIGHT * 4) as usize];
            unsafe {
                // GL_RGBA = 0x1908, GL_UNSIGNED_BYTE = 0x1401
                glReadPixels(
                    0,
                    0,
                    EDITOR_WIDTH as i32,
                    EDITOR_HEIGHT as i32,
                    0x1908,
                    0x1401,
                    rgba.as_mut_ptr(),
                );
            }
            let ppm_path = out_dir.join(format!("{name}.ppm"));
            let mut file = BufWriter::new(std::fs::File::create(&ppm_path).unwrap());
            writeln!(file, "P6\n{EDITOR_WIDTH} {EDITOR_HEIGHT}\n255").unwrap();
            let row_bytes = (EDITOR_WIDTH * 4) as usize;
            let mut rgb_row = Vec::with_capacity((EDITOR_WIDTH * 3) as usize);
            // OpenGL readback origin is bottom-left; flip vertically for PPM top-down.
            for row in (0..EDITOR_HEIGHT as usize).rev() {
                rgb_row.clear();
                let start = row * row_bytes;
                for px in rgba[start..start + row_bytes].chunks_exact(4) {
                    rgb_row.extend_from_slice(&px[..3]);
                }
                file.write_all(&rgb_row).unwrap();
            }
            file.flush().unwrap();
            println!("Wrote {}", ppm_path.display());
        };

        let original_light = appearance::store().light();

        // 1. Dark: active Program Dependence (+67% Input Thresh, +60% Gain Thresh, +2.0x Slew) + live stage & release modulation
        let active_params = Arc::new(ComposureParams {
            hold_ms: FloatParam::new(
                "Hold",
                65.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 1000.0,
                },
            )
            .with_unit(" ms")
            .with_step_size(1.0),
            input_dependence: FloatParam::new(
                "Input Threshold",
                67.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 100.0,
                },
            )
            .with_unit("%")
            .with_step_size(1.0),
            gr_dependence: FloatParam::new(
                "Gain Threshold",
                60.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 100.0,
                },
            )
            .with_unit("%")
            .with_step_size(1.0),
            input_rate_amount: FloatParam::new(
                "Input Slew Rate",
                2.0,
                FloatRange::Linear {
                    min: -5.0,
                    max: 5.0,
                },
            )
            .with_unit("x")
            .with_step_size(0.1),
            ..ComposureParams::default()
        });
        let active_display = Arc::new(UiDisplay::default());
        active_display.input_meter_db.store(-18.0, Ordering::Relaxed);
        active_display.gr_db.store(-8.5, Ordering::Relaxed);
        active_display
            .input_dependence_activity
            .store(0.85, Ordering::Relaxed);
        active_display
            .gr_dependence_activity
            .store(-0.6, Ordering::Relaxed);
        active_display
            .release_speed_activity
            .store(0.75, Ordering::Relaxed);
        active_display
            .attack_stage_activity
            .store(0.45, Ordering::Relaxed);
        active_display
            .hold_stage_activity
            .store(0.90, Ordering::Relaxed);
        active_display
            .release_stage_activity
            .store(0.75, Ordering::Relaxed);
        active_display.set_program_focus(display::ProgramFocus::InputThresh);

        let input_knob_cursor = (
            layout::ENV_X + 14.0 + 54.0,
            layout::HEADER_H + layout::PROG_KNOB_Y + 54.0,
        );
        render_scene(
            "composure-dark-active-pos",
            false,
            active_params.clone(),
            active_display.clone(),
            input_knob_cursor,
        );

        // 2. Dark: inverted Program Dependence (-45% Input Thresh, -50% Gain Thresh, -2.5x Slew)
        let inv_params = Arc::new(ComposureParams {
            hold_ms: FloatParam::new(
                "Hold",
                40.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 1000.0,
                },
            )
            .with_unit(" ms")
            .with_step_size(1.0),
            input_dependence: FloatParam::new(
                "Input Threshold",
                -45.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 100.0,
                },
            )
            .with_unit("%")
            .with_step_size(1.0),
            gr_dependence: FloatParam::new(
                "Gain Threshold",
                -50.0,
                FloatRange::Linear {
                    min: -100.0,
                    max: 100.0,
                },
            )
            .with_unit("%")
            .with_step_size(1.0),
            input_rate_amount: FloatParam::new(
                "Input Slew Rate",
                -2.5,
                FloatRange::Linear {
                    min: -5.0,
                    max: 5.0,
                },
            )
            .with_unit("x")
            .with_step_size(0.1),
            ..ComposureParams::default()
        });
        let inv_display = Arc::new(UiDisplay::default());
        inv_display.input_meter_db.store(-14.0, Ordering::Relaxed);
        inv_display.gr_db.store(-10.0, Ordering::Relaxed);
        inv_display
            .release_speed_activity
            .store(-0.85, Ordering::Relaxed);
        inv_display
            .release_stage_activity
            .store(0.95, Ordering::Relaxed);
        inv_display.set_program_focus(display::ProgramFocus::GainThresh);
        let gain_knob_cursor = (
            layout::ENV_X + 136.0 + 54.0,
            layout::HEADER_H + layout::PROG_KNOB_Y + 54.0,
        );
        render_scene(
            "composure-dark-active-neg",
            false,
            inv_params,
            inv_display,
            gain_knob_cursor,
        );

        // 3. Light: active state showing flipped Input Thresh, INPUT knee zone & live stage glow
        render_scene(
            "composure-light-active",
            true,
            active_params,
            active_display,
            input_knob_cursor,
        );

        // 4. Light: default idle state (confirming stage glow fades cleanly to invisible when idle)
        let idle_display = Arc::new(UiDisplay::default());
        idle_display.set_program_focus(display::ProgramFocus::InputThresh);
        render_scene(
            "composure-light-default",
            true,
            Arc::new(ComposureParams::default()),
            idle_display,
            input_knob_cursor,
        );

        while appearance::store().light() != original_light {
            appearance::store().toggle();
        }
    }
}
