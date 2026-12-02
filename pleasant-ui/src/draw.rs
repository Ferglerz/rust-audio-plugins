mod controls;
mod handles;
mod icons;
mod primitives;
mod text;

pub use controls::{dropdown_menu_hit, KnobLayout};
pub use primitives::TRACE_REST_PX;
pub const READABLE_LABEL_SIZE: f32 = 12.0;
/// Reserved below the last module: 16 px above 12 px text, with 12 px below its baseline.
pub const TOOLTIP_HEIGHT: f32 = 40.0;
pub const TOOLTIP_BASELINE_INSET: f32 = 12.0;
pub const READABLE_AXIS_SIZE: f32 = 11.0;

use crate::theme;
use nih_plug_vizia::vizia::{
    prelude::*,
    vg::{Color, FontId},
};

/// Fits fixed-size editor artwork inside the host's current bounds. Rendering
/// and pointer handling must use the same transform, including the margins.
#[derive(Clone, Copy, Debug)]
pub struct EditorViewport {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}

impl EditorViewport {
    pub fn fit(bounds: (f32, f32, f32, f32), artwork: (f32, f32)) -> Option<Self> {
        let (x, y, w, h) = bounds;
        let (aw, ah) = artwork;
        if ![x, y, w, h, aw, ah].iter().all(|v| v.is_finite())
            || w <= 0.0
            || h <= 0.0
            || aw <= 0.0
            || ah <= 0.0
        {
            return None;
        }
        let scale = (w / aw).min(h / ah);
        Some(Self {
            scale,
            x: x + (w - aw * scale) * 0.5,
            y: y + (h - ah * scale) * 0.5,
        })
    }

    pub fn to_local(self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.x) / self.scale, (y - self.y) / self.scale)
    }
}

#[derive(Debug, Default)]
pub struct ButtonAnim {
    click: std::cell::Cell<f32>,
}

impl ButtonAnim {
    pub const fn new() -> Self {
        Self {
            click: std::cell::Cell::new(0.0),
        }
    }

    pub fn trigger_click(&self) {
        self.click.set(1.0);
    }

    pub fn step(&self) -> f32 {
        let val = self.click.get();
        if val > 0.005 {
            self.click.set((val - 0.08).max(0.0));
        }
        val
    }
}

pub struct Draw<'a> {
    pub light: bool,
    pub c: &'a mut Canvas,
    pub s: f32,
    pub ox: f32,
    pub oy: f32,
    pub font: Option<FontId>,
    /// Optional symbol font, after the primary text face.
    pub fallback_font: Option<FontId>,
    /// Optional UI icon font, independent of text and music symbols.
    pub icon_font: Option<FontId>,
    pub offset_x: f32,
    pub alpha_mul: f32,
    /// Render colors in grayscale with less contrast against the panel.
    pub dimmed: bool,
    /// Fade disabled content into its background in either theme.
    pub disabled: bool,
    /// Proportional label font used inside [`with_label_font`](Self::with_label_font).
    pub label_font: Option<FontId>,
    pub hover: Option<(f32, f32)>,
    raw_colors: bool,
}

impl<'a> Draw<'a> {
    /// Paints an opaque, square background across all host bounds, then fits
    /// artwork to both axes. Other controls keep their existing rounded faces.
    pub fn new_fitted(
        c: &'a mut Canvas,
        light: bool,
        bounds: (f32, f32, f32, f32),
        artwork: (f32, f32),
        font: Option<FontId>,
    ) -> Option<Self> {
        let viewport = EditorViewport::fit(bounds, artwork)?;
        let draw = Self::new(c, light, viewport.scale, viewport.x, viewport.y, font);
        let mut background = nih_plug_vizia::vizia::vg::Path::new();
        background.rect(bounds.0, bounds.1, bounds.2, bounds.3);
        let paint = nih_plug_vizia::vizia::vg::Paint::color(draw.color(theme::BG));
        draw.c.fill_path(&background, &paint);
        Some(draw)
    }

    pub fn new(
        c: &'a mut Canvas,
        light: bool,
        s: f32,
        ox: f32,
        oy: f32,
        font: Option<FontId>,
    ) -> Self {
        Self {
            light,
            c,
            s,
            ox,
            oy,
            font,
            fallback_font: None,
            icon_font: None,
            offset_x: 0.0,
            alpha_mul: 1.0,
            dimmed: false,
            disabled: false,
            label_font: None,
            hover: None,
            raw_colors: false,
        }
    }

    /// Paint theme-invariant or already theme-adapted colors without applying
    /// `transform_color` a second time. Still honors `dimmed`, `disabled`, and `alpha_mul`.
    pub fn with_raw_colors<R>(&mut self, draw: impl FnOnce(&mut Self) -> R) -> R {
        let previous = self.raw_colors;
        self.raw_colors = true;
        let result = draw(self);
        self.raw_colors = previous;
        result
    }

    /// Apply only `dimmed`, `disabled`, and `alpha_mul` to `c`, skipping light-mode transform.
    pub fn raw_color(&self, c: Color) -> Color {
        self.finalize_color(c)
    }

    /// Scope a proportional label font to an editor or panel (numeric values stay in mono).
    pub fn with_readable_style<R>(
        &mut self,
        label_font: Option<FontId>,
        draw: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let previous = self.label_font;
        self.label_font = label_font;
        let result = draw(self);
        self.label_font = previous;
        result
    }

    /// Draw or measure a label with the proportional label font, leaving numeric runs in mono.
    pub fn with_label_font<R>(&mut self, draw: impl FnOnce(&mut Self) -> R) -> R {
        let previous = self.font;
        self.font = self.label_font.or(previous);
        let result = draw(self);
        self.font = previous;
        result
    }

    pub fn with_hover(mut self, hover: Option<(f32, f32)>) -> Self {
        self.hover = hover;
        self
    }

    pub fn is_hovered(&self, r: (f32, f32, f32, f32)) -> bool {
        Self::is_hovered_rect(self.hover, self.offset_x, r)
    }

    pub fn is_hovered_rect(
        hover: Option<(f32, f32)>,
        offset_x: f32,
        r: (f32, f32, f32, f32),
    ) -> bool {
        hover.is_some_and(|(hx, hy)| {
            let rx = r.0 + offset_x;
            hx >= rx && hx <= rx + r.2 && hy >= r.1 && hy <= r.1 + r.3
        })
    }

    pub fn color(&self, c: Color) -> Color {
        let col = if self.raw_colors {
            c
        } else {
            theme::transform_color(c, self.light)
        };
        self.finalize_color(col)
    }

    fn finalize_color(&self, mut col: Color) -> Color {
        if self.dimmed {
            let panel = theme::transform_color(theme::PANEL, self.light);
            let gray = luma(panel) * 0.35 + luma(col) * 0.65;
            col.r = gray;
            col.g = gray;
            col.b = gray;
        }
        if self.disabled {
            col.a *= 0.4;
        }
        col.a = (col.a * self.alpha_mul).clamp(0.0, 1.0);
        col
    }

    pub fn scissor(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.c.scissor(
            self.ox + x * self.s,
            self.oy + y * self.s,
            w * self.s,
            h * self.s,
        );
    }

    pub fn reset_scissor(&mut self) {
        self.c.reset_scissor();
    }
}

fn luma(color: Color) -> f32 {
    0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_viewport_fits_short_and_narrow_hosts_and_maps_pointer_positions() {
        for artwork in [(720.0, 550.0), (812.0, 473.0)] {
            for (w, h) in [artwork, (720.0, 340.0), (812.0, 380.0), (300.0, 900.0)] {
                let bounds = (17.0, 23.0, w, h);
                let viewport = EditorViewport::fit(bounds, artwork).unwrap();
                let right = viewport.x + artwork.0 * viewport.scale;
                let bottom = viewport.y + artwork.1 * viewport.scale;
                assert!(viewport.x >= bounds.0 - 1e-3);
                assert!(viewport.y >= bounds.1 - 1e-3);
                assert!(right <= bounds.0 + w + 1e-3, "right edge clipped");
                assert!(bottom <= bounds.1 + h + 1e-3, "bottom edge clipped");
                for (x, y) in [(0.0, 0.0), (artwork.0 * 0.75, artwork.1 * 0.95)] {
                    let local = viewport.to_local(
                        viewport.x + x * viewport.scale,
                        viewport.y + y * viewport.scale,
                    );
                    assert!((local.0 - x).abs() < 1e-3);
                    assert!((local.1 - y).abs() < 1e-3);
                }
            }
        }
        for bounds in [(0.0, 0.0, 0.0, 100.0), (0.0, 0.0, 100.0, f32::NAN)] {
            assert!(EditorViewport::fit(bounds, (720.0, 550.0)).is_none());
        }
    }

    #[test]
    fn test_button_anim_trigger_and_decay() {
        let anim = ButtonAnim::new();
        assert_eq!(anim.step(), 0.0);

        anim.trigger_click();
        let val1 = anim.step();
        assert!((val1 - 1.0).abs() < 1e-6);

        let val2 = anim.step();
        assert!((val2 - 0.92).abs() < 1e-6);

        // Step until fully decayed
        for _ in 0..20 {
            anim.step();
        }
        assert_eq!(anim.step(), 0.0);
    }

    #[test]
    fn test_is_hovered() {
        let r = (10.0, 10.0, 50.0, 20.0);
        assert!(!Draw::is_hovered_rect(None, 0.0, r));

        assert!(Draw::is_hovered_rect(Some((20.0, 15.0)), 0.0, r));
        assert!(!Draw::is_hovered_rect(Some((70.0, 15.0)), 0.0, r));

        assert!(!Draw::is_hovered_rect(Some((20.0, 15.0)), 30.0, r));
        assert!(Draw::is_hovered_rect(Some((50.0, 15.0)), 30.0, r));
    }
}
