//! Lists share one row offset for drawing, hit testing and dragging the thumb.
use super::*;
use pleasant_ui::{LINE, MUTED, TEXT};

#[derive(Copy, Clone, PartialEq)]
pub(super) enum List {
    Presets,
    OrbitPresets(bool),
    Active,
    Matrix,
    Inspector,
    Rack,
}

#[derive(Default)]
pub(super) struct State {
    drag: Option<(List, f32)>,
    wheel: Option<(List, f32)>,
}

impl List {
    fn track(self) -> Rect {
        match self {
            Self::Presets => PRESET_TRACK,
            Self::OrbitPresets(load_parts) => orbit_preset_track(load_parts),
            Self::Active => (854., 142., 16., 492.),
            Self::Matrix => (856., 135., 15., 444.),
            Self::Inspector => inspector::TRACK,
            Self::Rack => RACK_TRACK,
        }
    }
    pub fn draw(self, d: &mut Draw, first: usize, total: usize, visible: usize) {
        if total <= visible {
            return;
        }
        let r = self.track();
        let (y, h) = self.thumb(first, total, visible);
        let mid = r.0 + r.2 / 2.;
        d.rounded_rect(mid - 1.5, r.1, 3., r.3, 1.5, LINE);
        d.rounded_rect(
            mid - 2.5,
            y,
            5.,
            h,
            2.5,
            if d.is_hovered(r) { TEXT } else { MUTED },
        );
    }
    fn thumb(self, first: usize, total: usize, visible: usize) -> (f32, f32) {
        let (_, y, _, h) = self.track();
        let height = (h * visible as f32 / total as f32).max(24.);
        (
            y + (h - height) * first.min(total - visible) as f32 / (total - visible) as f32,
            height,
        )
    }
}

impl Surface {
    fn list_at(&self, x: f32, y: f32) -> Option<List> {
        if self.orbit_expanded {
            let lp = self.orbit_panels.load_parts;
            let top = orbit_preset_list_top(lp);
            if self.orbit_panels.presets
                && point_in_rect(
                    x,
                    y,
                    (
                        ORBIT_PRESET_DRAWER.0,
                        top,
                        ORBIT_PRESET_DRAWER.2,
                        ORBIT_PRESET_DRAWER.1 + ORBIT_PRESET_DRAWER.3 - top,
                    ),
                )
            {
                return Some(List::OrbitPresets(lp));
            }
            return None;
        }
        if self.page != Page::Library && self.inspector.open && point_in_rect(x, y, inspector::LIST) {
            return Some(List::Inspector);
        }
        match self.page {
            Page::Library if point_in_rect(x, y, (PRESET_PANEL.0, 148., PRESET_PANEL.2, 460.)) => {
                Some(List::Presets)
            }
            Page::Active if point_in_rect(x, y, (16., 102., 858., 550.)) => Some(List::Active),
            Page::Matrix if point_in_rect(x, y, (16., 102., 858., 486.)) => Some(List::Matrix),
            Page::Effects
                if !self.rack_expanded()
                    && point_in_rect(x, y, (16., RACK_TRACK.1, 860., RACK_TRACK.3)) =>
            {
                Some(List::Rack)
            }
            _ => None,
        }
    }
    fn metrics(&self, list: List) -> (usize, usize, usize) {
        match list {
            List::Presets => (self.browser.first, self.browser.entries.len(), PRESET_ROWS),
            List::OrbitPresets(lp) => (
                self.browser.first,
                self.browser.entries.len(),
                orbit_preset_rows(lp),
            ),
            List::Active => (
                self.active_first,
                self.active_keys(&self.sound()).len(),
                routing::ROWS,
            ),
            List::Matrix => (self.matrix.first(), MATRIX_TOTAL, MATRIX_ROWS),
            List::Inspector => (
                self.inspector.first,
                self.inspector_keys().len(),
                self.inspector.rows(),
            ),
            List::Rack => {
                let layout = self.rack_layout();
                let scroll = layout.clamp_scroll(self.rack_scroll).round() as usize;
                let total = layout.total_height.ceil() as usize;
                let visible = RACK_TRACK.3.round() as usize;
                (scroll, total, visible)
            }
        }
    }
    fn set_first(&mut self, list: List, first: usize) {
        match list {
            List::Presets | List::OrbitPresets(_) => self.browser.first = first,
            List::Active => self.active_first = first,
            List::Matrix => self.matrix.scroll(first),
            List::Inspector => self.inspector.first = first,
            List::Rack => {
                let layout = self.rack_layout();
                let next = layout.clamp_scroll(first as f32);
                if (self.rack_scroll - next).abs() > 0.5 {
                    self.highlight = None;
                    self.rack_motion.set(None);
                    self.rack_scroll = next;
                }
            }
        }
    }
    pub(super) fn scroll_event(
        &mut self,
        cx: &mut EventContext,
        e: &WindowEvent,
        x: f32,
        y: f32,
    ) -> bool {
        if self.drag.is_some() {
            return false;
        }
        if let Some((list, offset)) = self.scroll.drag {
            match e {
                WindowEvent::MouseMove(..) => {
                    let (first, total, visible) = self.metrics(list);
                    if total > visible {
                        let track = list.track();
                        let (_, h) = list.thumb(first, total, visible);
                        let n = ((y - track.1 - offset) / (track.3 - h)).clamp(0., 1.);
                        self.set_first(list, (n * (total - visible) as f32).round() as usize);
                    }
                }
                WindowEvent::MouseUp(_)
                | WindowEvent::FocusOut
                | WindowEvent::KeyDown(Code::Escape, _) => {
                    self.scroll.drag = None;
                    cx.release();
                }
                _ => (),
            }
            return true;
        }
        let Some(list) = self.list_at(x, y) else {
            return false;
        };
        match *e {
            WindowEvent::MouseScroll(_, dy) => {
                let (first, total, visible) = self.metrics(list);
                let limit = total.saturating_sub(visible);
                let scale = if list == List::Rack { 36. } else { 1. };
                let carry = self
                    .scroll
                    .wheel
                    .filter(|(last, _)| *last == list)
                    .map_or(0., |(_, n)| n);
                let n = carry - dy * scale;
                self.scroll.wheel = Some((list, n.fract()));
                self.set_first(
                    list,
                    first
                        .min(limit)
                        .saturating_add_signed(n as isize)
                        .min(limit),
                );
                true
            }
            WindowEvent::MouseDown(MouseButton::Left) if point_in_rect(x, y, list.track()) => {
                let (first, total, visible) = self.metrics(list);
                if total > visible {
                    let (top, h) = list.thumb(first, total, visible);
                    let offset = if (top..=top + h).contains(&y) {
                        y - top
                    } else {
                        let t = list.track();
                        let n = ((y - t.1 - h / 2.) / (t.3 - h)).clamp(0., 1.);
                        self.set_first(list, (n * (total - visible) as f32).round() as usize);
                        h / 2.
                    };
                    self.scroll.drag = Some((list, offset));
                    cx.capture();
                }
                true
            }
            _ => false,
        }
    }
}
