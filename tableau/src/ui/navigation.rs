//! Links resolve to the same bounds used for drawing and hit testing.
//! Location is transient editor state. No navigation writes a parameter.
use super::*;
use pleasant_ui::with_alpha as tint;

impl Surface {
    pub(super) fn set_eq_expanded(&mut self, expanded: bool) {
        if self.eq_expanded != expanded {
            self.eq_transition = (self.page == Page::Effects).then(std::time::Instant::now);
            self.eq_expanded = expanded;
            self.rack_motion.set(None);
            self.highlight = None;
        }
    }

    pub(super) fn focus_rack_slot(&mut self, slot: usize) {
        let eq = self.controls.view_design().order.ids()[slot] == crate::effects::EQ;
        self.set_eq_expanded(eq);
        if eq {
            self.open_page(Page::Effects);
        } else {
            self.focus_control(Page::Effects, insert_row(slot));
        }
    }

    pub(super) fn focus_control(&mut self, page: Page, rect: Rect) {
        self.open_page(page);
        self.highlight = Some((rect, std::time::Instant::now()));
        self.animating.set(true);
    }

    pub(super) fn draw_highlight(&self, d: &mut Draw) {
        let Some((r, start)) = self.highlight else {
            return;
        };
        let left = (1.45 - start.elapsed().as_secs_f32()).clamp(0., 1.);
        if left > 0. {
            self.animating.set(true);
            d.panel_fill(r, tint(paint::AQUA, 0.07 * left));
            d.outline(r, tint(paint::AQUA, 0.92 * left));
        }
    }

    pub(super) fn edit_source(&mut self, s: usize) {
        self.selected = None;
        self.last_source = s;
        self.open_page(Page::Motion(s));
    }

    pub(super) fn reveal(&mut self, k: Value) {
        let target = match k {
            Value::SceneDepth(_, slot) => {
                self.matrix.select(k);
                self.inspector.set(Value::Morph(slot));
                self.inspector.pinned = true;
                self.inspector.show(true);
                self.focus_control(self.page, morph(slot));
                return;
            }
            Value::Depth(_, i) => {
                self.selected = None;
                self.matrix.select(k);
                Value::Knob(i)
            }
            Value::Knob(_) => k,
            _ => return,
        };
        let Value::Knob(i) = target else { return };
        if let Some((page, r)) = self.locate(i) {
            if (FX..GLIDE).contains(&i) {
                self.set_eq_expanded((i - FX) / STRIDE == crate::effects::EQ);
            }
            if (NETWORK..MATRIX_MIX).contains(&i) {
                self.network = (i - NETWORK) / 9;
            }
            if (RANDOM..RANDOM + 2).contains(&i) {
                self.inspector.show(false);
            }
            self.inspector.set(target);
            self.inspector.pinned = true;
            let bounds = if matches!(k, Value::Knob(196 | 197)) && self.source().is_none() {
                ORBIT_HIT
            } else {
                r
            };
            self.focus_control(page, bounds);
            self.orbit_menu = ORBIT_OPTIONS.contains(&i);
            if let Value::Depth(source, 196 | 197) = k {
                self.select_source(source);
            }
            if let Page::Sources(j) = page {
                let kind = self.kind_for(i, j);
                if kind != self.controls.library.read().engines[j] {
                    self.assets.inspect = Some((j, kind))
                }
            }
        }
    }

    fn kind_for(&self, i: usize, j: usize) -> Kind {
        let active = self.controls.library.read().engines[j];
        match engine_control(i) {
            Some((_, 0..=13)) => {
                if active.player() {
                    active
                } else {
                    Kind::Sample
                }
            }
            Some((_, 14..=20)) => Kind::Additive,
            Some(_) => Kind::Resynthesis,
            _ => Kind::Table,
        }
    }
    pub(super) fn locate(&self, i: usize) -> Option<(Page, Rect)> {
        // Both saved voice-count parameters share the Voices knob.
        if let Some(j) = (0..3).find(|&j| cross(j) + 3 == i) {
            return self.locate(stack(j));
        }
        let mut engines = self.controls.library.read().engines;
        for j in 0..3 {
            if primary(j, engines[j]).is_some_and(|(key, _)| key == i) {
                return Some((Page::Oscillators, osc_position(j)));
            }
            if i == POSITIONS[j] {
                return Some((Page::Sources(j), FRAME_POSITION));
            }
        }
        match i {
            OUT => return Some((self.page, OUTPUT)),
            GLIDE => return Some((Page::Settings, GLIDE_BAR)),
            RATE_1..=20 => return Some((Page::Motion((i - RATE_1) / 2), motion_bar(i))),
            ORBIT..GRAIN if !retired(i) => return Some((self.page, orbit_control(i))),
            RANDOM..=41 => return Some((self.page, motion_bar(i))),
            FX..GLIDE => {
                let unit = (i - FX) / STRIDE;
                let param = (i - FX) % STRIDE;
                let row = if unit == crate::effects::EQ {
                    EQ_ROW
                } else {
                    self.controls
                        .view_design()
                        .order
                        .ids()
                        .iter()
                        .position(|&v| v == unit)?
                };
                return Some((Page::Effects, insert_control(row, param)));
            }
            BLEND_X | BLEND_Y => return Some((Page::Filters, FILTER_BLEND)),
            SHAPE..=288 => {
                let (x, y, w, h) = TRANSFER;
                return Some((
                    Page::Oscillators,
                    (x + w * (i - SHAPE) as f32 / 8. - 12., y, 24., h),
                ));
            }
            NETWORK..=MATRIX_MIX => return Some((Page::Paths, network_cell(i))),
            _ => (),
        }
        for j in 0..FILTERS {
            if let Some(n) = core_corners(j).iter().position(|&k| k == i) {
                return Some((Page::Filters, core_rect(j, n)));
            }
            if core_axes(j).contains(&i) {
                return Some((Page::Filters, core_pad(j)));
            }
        }
        let mut found = None;
        path_controls(|k, r| {
            if k == i {
                found = Some((Page::Paths, r))
            }
        });
        filter_bars(|k, r, _| {
            if k == i {
                found = Some((Page::Filters, r))
            }
        });
        if found.is_some() {
            return found;
        }
        // The Y host parameter is the second axis of the same physical pad.
        let key = STAGES
            .iter()
            .find(|&&drive| curve_y(drive) == i)
            .map_or(i, |&drive| drive + 1);
        for page in [
            Page::Oscillators,
            Page::Motion(5),
            Page::Motion(6),
            Page::Sources(0),
            Page::Sources(1),
            Page::Sources(2),
            Page::Filters,
            Page::Paths,
            Page::Body,
            Page::Unison(0),
            Page::Unison(1),
            Page::Unison(2),
            Page::Motion(9),
            Page::Motion(10),
        ] {
            if let Page::Sources(j) = page {
                engines[j] = self.kind_for(i, j)
            }
            knobs_for(page, engines, |k, r, _| {
                if k == key {
                    found = Some((page, r))
                }
            });
            if found.is_some() {
                return found;
            }
        }
        None
    }
}
