//! JSFX debug toggle (invisible 30×30 top-left) + runtime telemetry panel.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use nih_plug_vizia::vizia::prelude::*;
use pleasant_ui::{with_alpha, GOLD, LINE, PANEL, TEXT};

use super::display::UiDisplay;

const TOGGLE_SIZE: f32 = 30.0;
const PANEL_W: f32 = 200.0;
const PANEL_H: f32 = 108.0;

pub fn build<D>(cx: &mut Context, display: D)
where
    D: Lens<Target = Arc<UiDisplay>> + Clone + 'static,
{
    DebugToggle::new(cx, display.clone())
        .position_type(PositionType::SelfDirected)
        .left(Pixels(0.0))
        .top(Pixels(0.0))
        .width(Pixels(TOGGLE_SIZE))
        .height(Pixels(TOGGLE_SIZE));

    // Telemetry is visual only; otherwise its invisible bounds cover Lookahead/RMS.
    DebugPanel::new(cx, display)
        .hoverable(false)
        .position_type(PositionType::SelfDirected)
        .left(Pixels(8.0))
        .top(Pixels(390.0))
        .width(Pixels(PANEL_W))
        .height(Pixels(PANEL_H));
}

struct DebugToggle<D> {
    display: D,
}

impl DebugToggle<()> {
    fn new<D>(cx: &mut Context, display: D) -> Handle<'_, DebugToggle<D>>
    where
        D: Lens<Target = Arc<UiDisplay>> + Clone + 'static,
    {
        DebugToggle { display }.build(cx, |_| {})
    }
}

impl<D> View for DebugToggle<D>
where
    D: Lens<Target = Arc<UiDisplay>> + Clone,
{
    fn element(&self) -> Option<&'static str> {
        Some("debug-toggle")
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let display = self.display.get(cx);
        if !display.is_debug_enabled() {
            return;
        }
        let mut d = super::appearance::painter(cx, canvas, TOGGLE_SIZE);
        d.outline((0.0, 0.0, TOGGLE_SIZE, TOGGLE_SIZE), with_alpha(GOLD, 0.4));
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window_event, meta| match window_event {
            WindowEvent::MouseDown(MouseButton::Left) => {
                self.display.get(cx).toggle_debug();
                cx.needs_redraw();
                meta.consume();
            }
            _ => {}
        });
    }
}

struct DebugPanel<D> {
    display: D,
}

impl DebugPanel<()> {
    fn new<D>(cx: &mut Context, display: D) -> Handle<'_, DebugPanel<D>>
    where
        D: Lens<Target = Arc<UiDisplay>> + Clone + 'static,
    {
        DebugPanel { display }.build(cx, |_| {})
    }
}

impl<D> View for DebugPanel<D>
where
    D: Lens<Target = Arc<UiDisplay>> + Clone,
{
    fn element(&self) -> Option<&'static str> {
        Some("debug-panel-root")
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let display = self.display.get(cx);
        if !display.is_debug_enabled() {
            return;
        }
        let _v = display.debug_revision();
        let det = display.detector_db.load(Ordering::Relaxed);
        let gr = display.gr_db.load(Ordering::Relaxed);
        let text = display.debug_overlay_text(det, gr);
        let mut d = super::appearance::painter(cx, canvas, PANEL_W);
        d.panel(
            (0.0, 0.0, PANEL_W, PANEL_H),
            with_alpha(PANEL, 0.9),
            LINE,
        );
        for (i, line) in text.lines().enumerate() {
            d.text(8.0, 16.0 + i as f32 * 13.5, line, 11.0, TEXT);
        }
    }
}
