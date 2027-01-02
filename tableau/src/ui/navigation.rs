//! Links resolve to the same bounds used for drawing and hit testing.
//! Location is transient editor state. No navigation writes a parameter.
use super::*;
use pleasant_ui::with_alpha as tint;

impl Surface {
    pub(super) fn set_rack_detail(&mut self, detail: Option<RackDetail>) {
        if self.rack_detail != detail {
            self.eq_transition = (self.page == Page::Effects).then(std::time::Instant::now);
            self.rack_detail = detail;
            self.rack_motion.set(None);
            self.highlight = None;
        }
    }

    pub(super) fn set_rack_view(&mut self, unit: Option<usize>) {
        let detail = match unit {
            Some(crate::effects::VOCODER) => Some(RackDetail::Vocoder),
            Some(crate::effects::SHAPER) => Some(RackDetail::Shaper),
            _ => None,
        };
        self.set_rack_detail(detail);
    }

    fn show_insert(&mut self, slot: usize, unit: usize) {
        self.set_rack_view(Some(unit));
        if !self.rack_expanded() {
            let p = self.sound();
            let design = self.controls.view_design();
            if self.rack_unit_can_expand(&p, &design, unit) {
                self.rack_open[unit] = true;
            }
            let layout = self.rack_layout();
            self.rack_scroll = layout.ensure_visible(self.rack_scroll, slot);
        }
    }

    pub(super) fn focus_rack_slot(&mut self, slot: usize) {
        let unit = self.controls.view_design().order.ids()[slot];
        self.show_insert(slot, unit);
        if self.rack_detail == Some(RackDetail::Vocoder) {
            self.focus_control(Page::Effects, VOC_ROUTING_BTN);
        } else if self.rack_detail.is_some() {
            self.open_page(Page::Effects);
        } else {
            let layout = self.rack_layout();
            let scroll = layout.clamp_scroll(self.rack_scroll);
            let row = layout.row_rect(slot, scroll);
            let open = layout.entries[slot].open;
            let target = match unit {
                crate::effects::SC_COMP if open && self.page.inputs() => rack_mode_chip_in(row.1),
                crate::effects::SPECTRAL if open && self.page.inputs() => rack_source_in(row.1),
                _ => row,
            };
            self.focus_control(Page::Effects, target);
        }
    }

    pub(super) fn focus_control(&mut self, page: Page, rect: Rect) {
        if self.page != page {
            self.open_page(page);
        }
        if page.inputs() {
            for bus in 0..2 {
                if rect == audio_bus_rate(bus) {
                    self.input_pages[bus] = None;
                }
            }
        }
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
        if let Some(g) = ModGroup::for_source(s) {
            self.last_group_source[g as usize] = s;
        }
        self.open_page(Page::Motion(s));
    }

    pub(super) fn edit_group(&mut self, group: ModGroup) {
        let s = self.last_group_source[group as usize];
        self.edit_source(s);
    }

    pub(super) fn reveal(&mut self, k: Value) {
        let target = match k {
            Value::SceneDepth(_, slot) => {
                self.matrix.select(k);
                self.inspector.set(Value::Morph(slot));
                self.inspector.pinned = true;
                self.inspector.show(true);
                self.focus_control(self.page, row(slot));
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
        if (SHAPE..SHAPE + 9).contains(&i) {
            self.set_rack_view(Some(crate::effects::SHAPER));
        }
        if let Some((slot, _)) = eq_parameter(i) {
            match slot {
                EqBus::DelayPre => self.set_rack_detail(Some(RackDetail::DelayPreEq)),
                EqBus::ReverbPre => self.set_rack_detail(Some(RackDetail::ReverbPreEq)),
                EqBus::PreFx | EqBus::PostFx => (),
            }
        }
        if let Some((unit, _)) = crate::effects::parameter(i) {
            let order = self.controls.view_design().order;
            self.show_insert(order.slot(unit), unit);
        }
        if (170..=173).contains(&i) {
            self.filter_loop_open = Some(true);
        }
        if let Some(j) = Self::filter_owner(i) {
            self.expanded_filter = j;
        }
        if let Some((page, r)) = self.locate(i) {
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
            if let Page::Oscillators(j) = page {
                if !point_in_rect(r.0, r.1, ENGINE_PANEL) {
                    return;
                }
                let kind = self.kind_for(i, j);
                if kind != self.controls.library.read().engines[j] {
                    self.assets.inspect = Some((j, kind))
                }
            }
        }
    }

    fn filter_owner(i: usize) -> Option<usize> {
        (0..FILTERS).find(|&j| {
            let cut = FILTER_KEYS[j];
            let t = FILTER_TONES[j];
            (cut..=cut + 2).contains(&i)
                || i == FILTER_MODE_Y[j]
                || i == FILTER_TRACKS[j]
                || i == FILTER_MIX[j]
                || i == FILTER_SPREAD[j]
                || (t..=t + 6).contains(&i)
                || core_corners(j).contains(&i)
                || core_axes(j).contains(&i)
        })
    }

    fn kind_for(&self, i: usize, j: usize) -> Kind {
        let active = self.controls.library.read().engines[j];
        if i == POSITIONS[j] && matches!(active, Kind::Basic | Kind::Noise | Kind::Dsf) {
            return active;
        }
        if i == WAVE_X[j] || i == WAVE_Y[j] {
            return Kind::Basic;
        }
        match engine_control(i) {
            Some((_, 4..=13)) if active == Kind::LiveCloud => active,
            Some((_, 0..=13)) => Kind::Sample,
            Some((_, 14..=20)) => Kind::Additive,
            Some(_) => Kind::Resynthesis,
            _ if matches!(active, Kind::Dsf | Kind::Noise)
                && (stack(j) + 3..=stack(j) + 4).contains(&i) =>
            {
                active
            }
            _ => Kind::Table,
        }
    }
    pub(super) fn locate(&self, i: usize) -> Option<(Page, Rect)> {
        let engines = self.controls.library.read().engines;
        let selected = self.page.overview_osc().unwrap_or(self.last_osc);
        let overview = Page::Oscillators(selected);
        let modulation = Page::OscMod(selected);
        for j in 0..3 {
            if i == WAVE_X[j] || i == WAVE_Y[j] {
                return Some((Page::Oscillators(j), WAVE_PAD));
            }
            if i == POSITIONS[j] {
                return Some((Page::Oscillators(j), position_slider(engines[j])));
            }
        }
        match i {
            OUT => return Some((self.page, OUTPUT)),
            AMP_LINK => return Some((Page::Motion(2), ENV_PAGE_LINK)),
            LINK_ADSR..N => return self.locate(ATTACK + i - LINK_ADSR),
            GLIDE => return Some((Page::Library, GLIDE_BAR)),
            AUDIO..TONE => return Some((Page::Motion(i - AUDIO), motion_bar(i))),
            RATE_1..=20 => return Some((Page::Motion((i - RATE_1) / 2), motion_bar(i))),
            ORBIT..GRAIN if !retired(i) => return Some((self.page, self.orbit_field(i))),
            RANDOM..=41 => return Some((self.page, motion_bar(i))),
            EQ_BASE..EQ_END => {
                let (bus, col) = eq_parameter(i)?;
                return Some(match bus {
                    EqBus::PreFx => (
                        Page::Paths,
                        if col == crate::effects::POWER {
                            flow_eq_power(0)
                        } else {
                            flow_eq_knob(0, col)
                        },
                    ),
                    EqBus::PostFx => (
                        Page::Paths,
                        if col == crate::effects::POWER {
                            flow_eq_power(1)
                        } else {
                            flow_eq_knob(1, col)
                        },
                    ),
                    EqBus::DelayPre | EqBus::ReverbPre => {
                        (Page::Effects, insert_control(EQ_ROW, col))
                    }
                });
            }
            FX..GLIDE | FX_EXT..FX_END => {
                let (unit, param) = crate::effects::parameter(i)?;
                if matches!(unit, crate::effects::VOCODER | crate::effects::SHAPER) {
                    return Some((Page::Effects, insert_control(EQ_ROW, param)));
                }
                let slot = self.controls.view_design().order.slot(unit);
                let layout = self.rack_layout();
                let scroll = layout.clamp_scroll(self.rack_scroll);
                let entry = layout.entries[slot];
                let top = RACK_TRACK.1 + entry.y - scroll;
                let rect = if entry.open || param == crate::effects::POWER {
                    insert_control_in(top, entry.open, param)
                } else {
                    layout.row_rect(slot, scroll)
                };
                return Some((Page::Effects, rect));
            }
            IN_MAIN_GAIN => return Some((Page::Motion(MAIN_MOD), audio_bus_gain(0))),
            IN_MAIN_WIDTH => return Some((Page::Motion(MAIN_MOD), audio_bus_width(0))),
            IN_AUX_GAIN => return Some((Page::Motion(AUX_MOD), audio_bus_gain(1))),
            IN_AUX_WIDTH => return Some((Page::Motion(AUX_MOD), audio_bus_width(1))),
            IN_THRU_LEVEL => return Some((Page::Motion(MAIN_MOD), AUDIO_THRU_BAR)),
            IN_GATE_THRESH => {
                // Never open the gate just to show a route. With the trigger
                // disabled, reveal its selector instead of a hidden slider.
                let input = self.controls.design.read().input;
                let r = if input.thru == crate::input::ThruMode::AudioGate {
                    AUDIO_GATE_BAR
                } else {
                    audio_trigger(2)
                };
                return Some((
                    Page::Motion(MAIN_MOD + usize::from(input.gate_source != 0)),
                    r,
                ));
            }
            BODY_EXT_EXCITE => return Some((Page::Motion(MAIN_MOD), AUDIO_BODY_EXCITE_BAR)),
            AUDIO_EXT_MAIN => return Some((Page::Motion(MAIN_MOD), audio_bus_rate(0))),
            AUDIO_EXT_AUX => return Some((Page::Motion(AUX_MOD), audio_bus_rate(1))),
            AUX => return Some((Page::Noise(selected), NOISE_LEVEL)),
            BLEND_X | BLEND_Y => return Some((Page::Filters, FILTER_BLEND)),
            SHAPE..=288 => {
                let (x, y, w, h) = TRANSFER;
                return Some((
                    Page::Effects,
                    (x + w * (i - SHAPE) as f32 / 8. - 12., y, 24., h),
                ));
            }
            NETWORK..=MATRIX_MIX | NOISE_PM..NOISE_END => {
                return Some((modulation, network_cell(i)))
            }
            _ => (),
        }
        for j in 0..FILTERS {
            let cut = FILTER_KEYS[j];
            if i == cut || i == cut + 1 {
                return Some((Page::Filters, filter_plot(j, j)));
            }
            if i == cut + 2 || i == FILTER_MODE_Y[j] {
                return Some((Page::Filters, filter_response_pad(j)));
            }
            if let Some(n) = core_corners(j).iter().position(|&k| k == i) {
                return Some((Page::Filters, core_rect(j, n, j)));
            }
            if core_axes(j).contains(&i) {
                return Some((Page::Filters, core_pad(j, j)));
            }
        }
        let mut found = None;
        path_controls(|k, r| {
            if k == i {
                found = Some((modulation, r))
            }
        });
        let exp = Self::filter_owner(i).unwrap_or(self.expanded_filter);
        filter_bars_view(exp, |k, r, _| {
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
        let mut cloud = self.view_state().cloud;
        if let Some((osc, 4..=13)) = engine_control(i) {
            cloud[osc] = true;
        }
        let full_view = ViewState {
            expanded_filter: exp,
            loop_open: true,
            cloud,
        };
        // Follow a visible shortcut without disturbing the selected engine.
        knobs_for_view(overview, engines, full_view, |k, r, _| {
            if k == key {
                found = Some((overview, r));
            }
        });
        if found.is_some() {
            return found;
        }
        for page in [
            Page::OscMod(selected),
            Page::Noise(selected),
            Page::Unison(0),
            Page::Unison(1),
            Page::Unison(2),
            Page::Motion(2),
            Page::Oscillators(0),
            Page::Oscillators(1),
            Page::Oscillators(2),
            Page::Filters,
            Page::Paths,
            Page::Resonance(selected),
            Page::Effects,
            Page::Motion(9),
            Page::Motion(10),
        ] {
            let mut shown = engines;
            if let Page::Oscillators(j) = page {
                shown[j] = self.kind_for(i, j);
            }
            knobs_for_view(page, shown, full_view, |k, r, _| {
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
