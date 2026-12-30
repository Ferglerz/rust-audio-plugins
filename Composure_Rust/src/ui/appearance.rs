//! Shared appearance store, painter construction, and compatibility re-exports.
pub use super::controls_paint::{button, draw_control, value_rect, Control};
pub(super) use super::controls_paint::{
    draw_knob_activity, draw_knob_guide, draw_program_knob_cues, harmonic_control_inactive,
    program_control_inactive, program_focus_for_name,
};
pub use super::layout::*;
pub use super::render::{
    build_harmonics_bypass, build_program_bypass, build_selector, Background,
};

use super::EditorData;
use nih_plug_vizia::vizia::prelude::*;
use pleasant_ui::Draw;

pleasant_ui::appearance_store!("Composure");

pub(super) fn store() -> &'static pleasant_ui::AppearanceStore {
    prefs()
}

pub struct ToggleAppearance;
pub struct RefreshAppearance;

pub(super) fn painter<'a>(cx: &DrawContext, canvas: &'a mut Canvas, width: f32) -> Draw<'a> {
    let b = cx.bounds();
    let cache = EditorData::font.get(cx);
    let font = cache.get().copied().or_else(|| {
        let font = canvas.add_font_mem(pleasant_ui::FONT_JETBRAINS_MONO).ok()?;
        let _ = cache.set(font);
        Some(font)
    });
    let label_cache = EditorData::label_font.get(cx);
    let label_font = label_cache.get().copied().or_else(|| {
        let font = canvas
            .add_font_mem(nih_plug_vizia::assets::fonts::NOTO_SANS_REGULAR)
            .ok()?;
        let _ = label_cache.set(font);
        Some(font)
    });
    let s = b.w / width;
    let mut d = Draw::new(canvas, prefs().light(), s, b.x, b.y, font);
    d.label_font = label_font;
    let mx = cx.mouse().cursorx;
    let my = cx.mouse().cursory;
    if mx >= b.x && mx <= b.x + b.w && my >= b.y && my <= b.y + b.h {
        d.hover = Some(((mx - b.x) / s, (my - b.y) / s));
    }
    d.alpha_mul = cx.opacity();
    d
}
