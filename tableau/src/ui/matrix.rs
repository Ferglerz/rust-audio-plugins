//! Scene morphs and sound destinations share one viewport. Only display rows
//! are offset. Grouped rows resolve to DSP keys before editing a destination.
use super::*;
use crate::modulation::MUTE;
use paint::{button, chevron, AQUA, ROSE, SCENE, SOURCE};
use pleasant_ui::{with_alpha as tint, BG, GOLD, LINE, MUTED, PANEL, TEXT};

pub(super) struct State {
    first: usize,
    selected: Value,
    sound_return: (usize, Value),
}

impl Default for State {
    fn default() -> Self {
        let first = SLOTS.len();
        let selected = Value::Depth(0, POS_A);
        Self {
            first,
            selected,
            sound_return: (first, selected),
        }
    }
}

impl State {
    pub fn first(&self) -> usize {
        self.first
    }

    pub fn selected(&self) -> Value {
        self.selected
    }

    pub fn group(&self) -> usize {
        let top = self.first.saturating_sub(SLOTS.len());
        // Short destination groups share a viewport at the bottom. Use the selection
        // to distinguish them when both groups start on this screen.
        if self.first == MATRIX_TOTAL - MATRIX_ROWS {
            if let Value::Depth(_, key) = self.selected {
                if matrix_index(key) >= top {
                    return sound_group(matrix_index(key));
                }
            }
        }
        sound_group(top)
    }

    pub fn scroll(&mut self, first: usize) {
        if self.first >= SLOTS.len() && first < SLOTS.len() {
            self.sound_return = (self.first, self.selected);
        }
        self.first = first.min(MATRIX_TOTAL - MATRIX_ROWS);
    }

    pub fn jump_group(&mut self, group: usize) {
        let i = GROUPS[group].0;
        self.scroll(SLOTS.len() + i);
        self.selected = Value::Depth(routing::parts(self.selected).0, MATRIX_KEYS[i]);
    }

    pub fn jump_morphs(&mut self, first_slot: Option<usize>) {
        if self.first == 0 {
            (self.first, self.selected) = self.sound_return;
        } else {
            self.scroll(0);
            if let (Some(i), Value::Depth(s, _)) = (first_slot, self.selected) {
                self.selected = Value::SceneDepth(s, i);
            }
        }
    }

    pub fn cell(&self, row: usize, source: usize) -> Value {
        let index = self.first + row;
        if index < SLOTS.len() {
            Value::SceneDepth(source, index)
        } else {
            Value::Depth(source, MATRIX_KEYS[index - SLOTS.len()])
        }
    }

    pub fn set_source(&mut self, s: usize) {
        let (_, i, scene) = routing::parts(self.selected);
        self.selected = if scene {
            Value::SceneDepth(s, i)
        } else {
            Value::Depth(s, i)
        };
    }

    // Following a route in Active, Inspector or the sound editor should put
    // it in view on return. Scrolling alone never changes the edited route.
    pub fn select(&mut self, key: Value) {
        let (_, i, scene) = routing::parts(key);
        let i = if scene { i } else { matrix_index(i) };
        let row = if scene { i } else { SLOTS.len() + i };
        if !(self.first..self.first + MATRIX_ROWS).contains(&row) {
            self.scroll(if scene {
                0
            } else {
                SLOTS.len()
                    + GROUPS[sound_group(i)]
                        .0
                        .max((i + 1).saturating_sub(MATRIX_ROWS))
            });
        }
        self.selected = key;
    }
}

impl Surface {
    pub(super) fn matrix_hit(&self, x: f32, y: f32) -> Option<Hit> {
        let over = |r| point_in_rect(x, y, r);
        if over(GROUP_MENU) {
            return Some(Hit::GroupMenu);
        }
        if over(MORPH_JUMP) {
            return Some(Hit::MorphJump);
        }
        let key = self.matrix.selected();
        if let Value::SceneDepth(_, i) = key {
            if self.controls.bank.read().slots[i].is_some() {
                for (opt, r) in OPTIONS {
                    if over(r) {
                        return Some(Hit::RouteOption(opt));
                    }
                }
            } else if over(MAPPING) {
                return None;
            }
        }
        if over(MAPPING) {
            return Some(Hit::Response(key));
        }
        let row = (0..MATRIX_ROWS).find(|&i| {
            let (_, top, _, h) = matrix_link(i);
            y >= top && y < top + h
        })?;
        let dest = self.matrix.first() + row;
        if dest < SLOTS.len() && self.controls.bank.read().slots[dest].is_none() {
            return None;
        }
        if over(matrix_link(row)) {
            if let Some(events::Drag::Route(s)) = self.drag {
                return Some(Hit::Value(self.matrix.cell(row, s)));
            }
            return Some(Hit::Reveal(self.matrix.cell(row, routing::parts(key).0)));
        }
        (0..SOURCES.len())
            .find(|&s| over(matrix(row, s)))
            .map(|s| Hit::Value(self.matrix.cell(row, s)))
    }

    pub(super) fn draw_matrix(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let first = self.matrix.first();
        let top = first == 0;
        button(
            d,
            MORPH_JUMP,
            if top { "Back to sound" } else { "Scene morphs" },
            AQUA,
            top,
        );
        choices::select(
            d,
            GROUP_MENU,
            if first < SLOTS.len() {
                "Sound groups"
            } else {
                GROUPS[self.matrix.group()].1
            },
            AQUA,
            self.group_menu,
        );
        d.text_right(
            590.,
            83.,
            &format!("{}–{} of {MATRIX_TOTAL}", first + 1, first + MATRIX_ROWS),
            12.,
            MUTED,
        );
        d.panel((16., 102., 858., 550.), PANEL, LINE);
        scroll::List::Matrix.draw(d, first, MATRIX_TOTAL, MATRIX_ROWS);
        self.title(d, 29., 125., "Destination", 13., TEXT);
        for (s, name) in SHORT.iter().enumerate() {
            let (x, _, w, _) = matrix(0, s);
            d.with_label_font(|d| {
                let size = 9.5 * ((w - 2.) / d.text_width(name, 9.5)).min(1.);
                d.text_centered(x + w * 0.5, 125., name, size, SOURCE[s]);
            });
        }
        let bank = self.controls.bank.read();
        let design = self.controls.design.read();
        let preview = self.preview();
        for row in 0..MATRIX_ROWS {
            let (_, i, scene) = routing::parts(self.matrix.cell(row, 0));
            let link = matrix_link(row);
            let y = link.1;
            let available = !scene || bank.slots[i].is_some();
            let state = self.state(Hit::Value(self.matrix.cell(row, 0)));
            let blocked = state.blocked();
            let color = if scene { SCENE[i] } else { AQUA };
            let ink = if !available || blocked {
                MUTED
            } else if d.is_hovered(link) {
                color
            } else {
                TEXT
            };
            if available && !blocked && d.is_hovered((24., y, 830., 28.)) {
                d.rect(24., y, 830., 28., tint(color, 0.085));
            } else if i % 2 == 0 {
                d.rect(24., y, 830., 28., tint(BG, 0.5));
            }
            if scene {
                let name = bank.slots[i]
                    .as_ref()
                    .map_or("Empty", |slot| slot.name.as_str());
                self.title(
                    d,
                    29.,
                    y + 18.,
                    SLOTS[i],
                    13.,
                    if available { color } else { MUTED },
                );
                d.with_label_font(|d| {
                    let name = d.fit_text(name, 90., 12.);
                    d.text(45., y + 18., &name, 12., ink);
                });
                if available && f.modulating && f.voices > 0 && f.weights[i] > 0. {
                    d.rect(45., y + 23., 90. * f.weights[i], 2., color);
                }
            } else {
                if i == 0 && row > 0 {
                    d.line(24., y - 2., 854., y - 2., LINE, 1.);
                }
                d.with_label_font(|d| {
                    let name = d.fit_text(self.destination_name(i), 106., 12.);
                    d.text(29., y + 18., &name, 12., ink);
                });
            }
            if !available {
                continue;
            }
            chevron(d, link, if d.is_hovered(link) { color } else { MUTED });
            for (s, &source_color) in SOURCE.iter().enumerate() {
                let r = matrix(row, s);
                let (x, y, w, h) = r;
                let (depth, muted, bipolar, mode) = if scene {
                    let route = self.controls.scene_route(s, i, preview);
                    let label = if route.bypass {
                        "OFF"
                    } else if route.per_note {
                        "NOTE"
                    } else {
                        "ALL"
                    };
                    (route.depth, route.bypass, route.bipolar, Some(label))
                } else {
                    let muted = design.modifiers.get(s, i) & MUTE != 0;
                    (p.depth[s][i], muted, false, muted.then_some("OFF"))
                };
                let c = if muted || blocked {
                    MUTED
                } else {
                    source_color
                };
                let mode = if blocked { Some("PAUSE") } else { mode };
                let mid = x + w * 0.5;
                let on = depth.abs() > 1e-5;
                if on || !blocked && self.source() == Some(s) {
                    d.rect(x, y, w, h, tint(c, 0.13));
                } else if !blocked && d.is_hovered((x, 110., w, 474.)) {
                    d.rect(x, y, w, h, tint(c, 0.07));
                } else {
                    d.line(x - 1., y, x - 1., y + h, tint(LINE, 0.6), 1.);
                }
                if on {
                    let length = depth * (w * 0.5 - 2.);
                    d.line(
                        if bipolar { mid - length } else { mid },
                        y + h - 2.,
                        mid + length,
                        y + h - 2.,
                        c,
                        2.,
                    );
                    let value = format!("{:+.0}", 100. * depth);
                    let size = 9.5 * ((w - 1.) / d.text_width(&value, 9.5)).min(1.);
                    if let Some(label) = mode {
                        d.text_centered(mid, y + 11., &value, size, c);
                        let label_size = 8.5 * ((w - 1.) / d.text_width(label, 8.5)).min(1.);
                        d.text_centered(mid, y + 22., label, label_size, c);
                    } else {
                        d.text_centered(mid, y + 18., &value, size, c);
                    }
                }
                if !blocked
                    && (d.is_hovered(r) || self.matrix.selected() == self.matrix.cell(row, s))
                {
                    d.outline(r, source_color);
                }
            }
        }
        d.line(30., 588., 855., 588., LINE, 1.);
        let (s, i, scene) = routing::parts(self.matrix.selected());
        let label = if scene {
            format!("{}  →  Gravity {}", SOURCES[s], SLOTS[i])
        } else {
            format!("{}  →  {}", SOURCES[s], self.destination_name(i))
        };
        let state = self.state(Hit::Value(self.matrix.selected()));
        let c = if state.blocked() { MUTED } else { SOURCE[s] };
        let label = d.fit_text(&label, 180., 13.);
        self.title(d, 30., 621., &label, 13., c);
        if scene && bank.slots[i].is_none() {
            d.text_right(274., 621., "Empty", 12., MUTED);
            return;
        }
        let (depth, mode) = if scene {
            let route = self.controls.scene_route(s, i, preview);
            for (opt, r) in OPTIONS {
                let (label, on, color) = match opt {
                    OptionKey::Scope => (
                        if route.per_note { "Per note" } else { "Global" },
                        route.per_note,
                        c,
                    ),
                    OptionKey::Polarity => (
                        if route.bipolar { "Bipolar" } else { "Unipolar" },
                        route.bipolar,
                        c,
                    ),
                    OptionKey::Bypass => ("Bypass", route.bypass, GOLD),
                    OptionKey::Remove => ("Remove", false, ROSE),
                };
                self.state(Hit::RouteOption(opt))
                    .draw(d, |d| button(d, r, label, color, on));
            }
            (route.depth, design.scene[s][i])
        } else {
            let mode = design.map(s, i);
            let points: [_; 101] = std::array::from_fn(|i| {
                let t = i as f32 / 100.;
                (418. + 430. * t, 632. - 33. * design.responses.map(mode, t))
            });
            d.line(418., 632., 848., 599., LINE, 1.);
            d.poly(&points, c, 1.7);
            (p.depth[s][i], mode)
        };
        d.text_right(274., 621., &format!("{:+.1}%", depth * 100.), 12., c);
        state.draw(d, |d| {
            choices::select(
                d,
                MAPPING,
                MAPS.get(mode as usize).copied().unwrap_or("Custom"),
                c,
                mode != 0,
            );
        });
    }
}
