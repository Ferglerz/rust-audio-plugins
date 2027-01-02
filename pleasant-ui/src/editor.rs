//! Editor scaffolding shared by every plugin editor.

use std::{cell::Cell, time::Duration};

use nih_plug_vizia::vizia::{
    prelude::{Canvas, Context, EventContext, Timer, TimerAction},
    vg::FontId,
};

#[cfg(target_os = "macos")]
pub const FULLSCREEN_HELP: &str = "Toggle full screen. Press Escape to return to the window.";
#[cfg(not(target_os = "macos"))]
pub const FULLSCREEN_HELP: &str = "Fit to the screen. Press Escape to restore the previous size.";

/// Frame interval used by all editor redraw timers (about 60 fps).
pub const FRAME_INTERVAL: Duration = Duration::from_millis(16);

/// Create a frame timer that runs `on_tick` on each tick. Not started yet;
/// call `cx.start_timer(timer)` when the timer should run. Some editors
/// store the timer and start it on demand.
pub fn frame_timer(
    cx: &mut Context,
    interval: Duration,
    on_tick: impl Fn(&mut EventContext) + 'static,
) -> Timer {
    cx.add_timer(interval, None, move |cx, action| {
        if let TimerAction::Tick(_) = action {
            on_tick(cx);
        }
    })
}

/// Create and start a frame timer. See [`frame_timer`].
pub fn start_frame_timer(
    cx: &mut Context,
    interval: Duration,
    on_tick: impl Fn(&mut EventContext) + 'static,
) {
    let timer = frame_timer(cx, interval, on_tick);
    cx.start_timer(timer);
}

/// Load a font into `slot` on first use and return the cached id afterwards.
///
/// Returns `None` if the font bytes fail to load; the next call retries.
pub fn load_font_once(
    canvas: &mut Canvas,
    slot: &Cell<Option<FontId>>,
    bytes: &[u8],
) -> Option<FontId> {
    if let Some(font) = slot.get() {
        return Some(font);
    }
    let font = canvas.add_font_mem(bytes).ok();
    slot.set(font);
    font
}

/// Cached mono + sans font pair shared by plugin editors.
#[derive(Default)]
pub struct UiFonts {
    mono: Cell<Option<FontId>>,
    sans: Cell<Option<FontId>>,
}

impl UiFonts {
    /// Load JetBrains Mono (data/values) and Noto Sans Regular (labels) on first draw.
    pub fn load(&self, canvas: &mut Canvas) -> (Option<FontId>, Option<FontId>) {
        let mono = load_font_once(canvas, &self.mono, crate::FONT_JETBRAINS_MONO);
        let sans = load_font_once(
            canvas,
            &self.sans,
            nih_plug_vizia::assets::fonts::NOTO_SANS_REGULAR,
        );
        (mono, sans)
    }
}

#[test]
fn editor_viewport_fits_width_and_height_independently() {
    use nih_plug_vizia::{create_vizia_editor, ViziaState, ViziaTheming};

    let state = ViziaState::new(|| (1436, 764));
    let editor = create_vizia_editor(state.clone(), ViziaTheming::None, |_, _| {}).unwrap();
    for bounds in [(718, 764), (1436, 382), (718, 382)] {
        assert_eq!(editor.constrain_size(bounds.0, bounds.1), (718, 382));
    }
    let original = editor.size();
    state.toggle_fullscreen();
    assert!(state.is_fullscreen());
    state.toggle_fullscreen();
    assert_eq!(editor.size(), original);
}
