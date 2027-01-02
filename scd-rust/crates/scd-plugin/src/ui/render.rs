//! Composition of the SCD editor at its current window scale.
use super::*;

impl ScdEditorView {
    pub(super) fn draw_content(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let bounds = cx.bounds();
        let Some(viewport) = editor_viewport(bounds) else {
            return;
        };
        // Backdrop images must be recaptured after a host resize.
        if self.last_draw_size.replace((bounds.w, bounds.h)) != (bounds.w, bounds.h) {
            self.blur_dirty.set(true);
        }
        let font = pleasant_ui::load_font_once(
            canvas,
            &self.font,
            nih_plug_vizia::assets::fonts::NOTO_SANS_REGULAR,
        );
        ensure_img(&self.bg_img, canvas, BG_PNG);
        ensure_img(&self.logo_img, canvas, LOGO_PNG);
        ensure_img(&self.stone_img, canvas, STONE_PNG);

        for (slot, bytes) in self.icons.iter().zip(ICONS) {
            if let Some(bytes) = bytes {
                ensure_img(slot, canvas, bytes);
            }
        }

        canvas.save();
        canvas.reset_transform();
        let mut bg = Path::new();
        bg.rect(bounds.x, bounds.y, bounds.w, bounds.h);
        canvas.fill_path(&bg, &Paint::color(HEADER));
        let mut draw = Draw::new(canvas, false, viewport.scale, viewport.x, viewport.y, font);

        let new_peaks = self.params.vu.read_and_clear();
        let mut vu = self.vu_display.get();
        for (display, peak) in vu.iter_mut().zip(new_peaks) {
            *display = display.max(peak_to_meter(peak));
        }
        let new_kit = self.params.vu.read_and_clear_kit();
        let mut kit_vu = self.kit_vu.get();
        for (display, peak) in kit_vu.iter_mut().zip(new_kit) {
            *display = display.max(peak_to_meter(peak));
        }

        if let Some(id) = self.bg_img.get() {
            blit(&mut draw, id, 0.0, 0.0, WINDOW_W, CONTENT_H);
        } else {
            draw.square_rect(0.0, 0.0, WINDOW_W, WINDOW_H, HEADER);
        }

        draw.square_rect(0.0, 0.0, WINDOW_W, HEADER_H, HEADER);

        self.draw_preset_header(&mut draw);
        self.draw_mapping_header(&mut draw);

        let (vu_x, vu_y, vu_w, vu_h) = MASTER_VU;
        let master_l = vu[12].clamp(0.0, 1.0);
        let master_r = vu[13].clamp(0.0, 1.0);
        if master_l > 0.002 {
            draw.rect(vu_x, vu_y, vu_w * master_l, vu_h * 0.5 - 1.0, VU_FILL);
        }
        if master_r > 0.002 {
            draw.rect(
                vu_x,
                vu_y + vu_h * 0.5 + 1.0,
                vu_w * master_r,
                vu_h * 0.5 - 1.0,
                VU_FILL,
            );
        }

        self.draw_cc_header(&mut draw);
        draw.hover = Some(self.mouse);
        draw.fullscreen_button(FULLSCREEN, &self.params.editor_state);
        draw.hover = None;

        self.draw_mixer(&mut draw, &kit_vu);

        self.draw_sub_kick(&mut draw, &kit_vu);

        self.draw_velocity_map(&mut draw, &kit_vu);

        self.draw_preset_menu(&mut draw);

        self.draw_mapping_menu(&mut draw);

        self.draw_cc_menu(&mut draw);

        self.draw_add_preset(&mut draw, &kit_vu);

        draw.square_rect(0.0, CONTENT_H, WINDOW_W, pleasant_ui::draw::TOOLTIP_HEIGHT, HEADER);
        draw.bottom_tooltip(
            (24.0, CONTENT_H, WINDOW_W - 48.0, pleasant_ui::draw::TOOLTIP_HEIGHT),
            self.tooltip(),
            THEME,
        );


        for v in vu.iter_mut() {
            *v *= VU_DECAY;
        }
        self.vu_display.set(vu);
        for v in kit_vu.iter_mut() {
            *v *= VU_DECAY;
        }
        self.kit_vu.set(kit_vu);
        draw.c.restore();
    }
}
