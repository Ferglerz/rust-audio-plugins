use super::paint::{bar, button, quiet, AQUA, IRIS, SOURCE};
use super::*;
use crate::modulation::MUTE;

use pleasant_ui::{with_alpha as tint, LINE, MUTED, PANEL, TEXT};

use crate::timing::{self, Setting};
const TIMING: Rect = (423., 64., 128., 30.);
const FILTER_BUTTON: Rect = (262., 64., 149., 30.);
pub(super) const ROWS: usize = 11;
fn destination_link(row: usize) -> Rect {
    (153., 145. + row as f32 * 45., 171., 34.)
}
pub(super) fn columns(row: usize, key: Value) -> [(Rect, Hit); 5] {
    let y = 145. + row as f32 * 45.;
    [
        ((334., y, 113., 34.), Hit::Value(key)),
        ((455., y, 101., 34.), Hit::Via(key)),
        ((564., y, 96., 34.), Hit::Response(key)),
        ((668., y, 82., 34.), Hit::Silence(key)),
        ((758., y, 92., 34.), Hit::Delete(key)),
    ]
}
pub(super) fn parts(key: Value) -> (usize, usize, bool) {
    match key {
        Value::SceneDepth(s, i) => (s, i, true),
        Value::Depth(s, i) => (s, i, false),
        _ => unreachable!(),
    }
}
impl Surface {
    pub(super) fn curves(&self, d: &mut Draw, f: &Frame, j: usize) {
        let design = self.controls.view_design();
        let env = j >= 4;
        let s = j + 13;
        let l = &design.curves.shapes[j - 2];
        let (x, y, w, h) = curve(j);
        let c = SOURCE[s];
        for (k, r) in shape_buttons(j) {
            let (name, on) = match k {
                LfoButton::Mode => (
                    if env {
                        ["Sustain", "Loop", "Once"][l.mode.min(2)]
                    } else {
                        ["Retrig", "Free", "Once"][l.mode.min(2)]
                    },
                    l.mode != 0,
                ),
                LfoButton::Division => (DIVISIONS[l.division.min(8)], l.division != 0),
                LfoButton::Key => ("Key track", l.keytrack),
                _ => ("Reset", false),
            };
            if matches!(k, LfoButton::Division | LfoButton::Mode) {
                choices::select(d, r, name, c, on)
            } else {
                button(d, r, name, c, on);
            }
        }
        plots::editor(d, j, l, f, self.global(s), c);
        if env && l.mode != 2 {
            let nodes = l.nodes();
            let (start, hold) = design.curves.bounds(j - 2);
            choices::select(d, marker(j, false), &format!("Hold {}", hold + 1), c, true);
            if l.mode == 1 {
                choices::select(d, marker(j, true), &format!("From {}", start + 1), c, true);
            }
            for idx in [start, hold] {
                if idx == start && l.mode == 0 {
                    continue;
                }
                let xx = x + w * nodes[idx].x;
                d.line(xx, y - 5., xx, y + h + 5., tint(c, 0.48), 1.);
            }
        }
        let n = design.curves.rates[j - 2];
        let label = if l.division != 0 {
            DIVISIONS[l.division.min(8)].to_string()
        } else if env {
            time_label(1000. / rate(n))
        } else {
            format!("{:.2} Hz", rate(n))
        };
        self.state(Hit::Speed(j)).draw(d, |d| {
            bar(
                d,
                speed_bar(j),
                if env { "Duration" } else { "Rate" },
                &label,
                if env { 1. - n } else { n },
                if l.division == 0 { c } else { MUTED },
            );
        });
    }

    pub(super) fn active_keys(&self, p: &Patch) -> Vec<Value> {
        let mut keys = vec![];
        let bank = self.controls.bank.read();
        for (s, row) in p.depth.iter().enumerate() {
            if self.filtered && s != self.last_source {
                continue;
            }
            for (i, slot) in bank.slots.iter().enumerate() {
                if slot.is_some() && self.controls.connections[connection(s, i)].depth.value() != 0.
                {
                    keys.push(Value::SceneDepth(s, i));
                }
            }
            for (i, n) in row.iter().enumerate() {
                if !retired(i) && n.abs() > 1e-5 {
                    keys.push(Value::Depth(s, i));
                }
            }
        }
        keys
    }
    fn first_active(&self, len: usize) -> usize {
        self.active_first.min(len.saturating_sub(ROWS))
    }
    pub(super) fn active_hit(&self, x: f32, y: f32) -> Option<Hit> {
        for (r, h) in [(FILTER_BUTTON, Hit::ActiveFilter), (TIMING, Hit::Timing)] {
            if point_in_rect(x, y, r) {
                return Some(h);
            }
        }
        let keys = self.active_keys(&self.sound());
        for (row, &k) in keys
            .iter()
            .skip(self.first_active(keys.len()))
            .take(ROWS)
            .enumerate()
        {
            if point_in_rect(x, y, destination_link(row)) {
                return Some(Hit::Reveal(k));
            }
            for (r, h) in columns(row, k) {
                if point_in_rect(x, y, r) {
                    return Some(match h {
                        Hit::Value(k) if self.timing => Hit::TimingValue(k, 0),
                        Hit::Via(k) if self.timing => Hit::TimingValue(k, 1),
                        Hit::Response(k) if self.timing => Hit::TimingValue(k, 2),
                        _ => h,
                    });
                }
            }
        }
        None
    }
    pub(super) fn set_via(&self, cx: &mut EventContext, key: Value, source: Option<usize>) {
        let (s, i, scene) = parts(key);
        let mut design = self.controls.design.write();
        let code = if scene {
            &mut design.scene_via[s][i]
        } else {
            design.modifiers.get_mut(s, i)
        };
        let new = source.map_or(0, |v| v as u8 + 1);
        *code = (*code & MUTE) | new;
        drop(design);
        self.bank_edited(cx);
    }
    pub(super) fn set_timing(&self, cx: &mut EventContext, k: Value, field: u8, value: usize) {
        let (s, i, scene) = parts(k);
        let key = timing::id(s, if scene { N + i } else { i });
        let mut d = self.controls.design.write();
        let opts = &mut d.timing;
        let mut opt = opts.get(key).map_or(
            Setting {
                key,
                ..Default::default()
            },
            |n| opts.0[n],
        );
        match field {
            0 => opt.time = value as u8,
            1 => opt.fall = value as u8,
            _ => opt.steps = value as u8,
        }
        let ok = opts.set(opt);
        drop(d);
        if ok {
            self.bank_edited(cx);
        }
    }
    pub(super) fn active_action(&mut self, cx: &mut EventContext, h: Hit) {
        match h {
            Hit::Timing => self.timing = !self.timing,
            Hit::ActiveFilter => {
                self.filtered = !self.filtered;
                self.active_first = 0;
            }
            Hit::Silence(k) => {
                let (s, i, scene) = parts(k);
                if scene {
                    let b = &self.controls.connections[connection(s, i)].bypass;
                    self.dirty.set(true);
                    pleasant_ui::param::set_normalized_once(
                        cx,
                        b.as_ptr(),
                        1. - b.unmodulated_normalized_value(),
                    );
                } else {
                    *self.controls.design.write().modifiers.get_mut(s, i) ^= MUTE;
                    self.bank_edited(cx);
                }
            }
            Hit::Delete(Value::SceneDepth(s, i)) => self.remove_route(cx, s, i),
            Hit::Delete(k @ Value::Depth(s, i)) => {
                self.controls.design.write().timing.set(Setting {
                    key: timing::id(s, i),
                    ..Default::default()
                });
                k.once(self, cx, 0.5);
            }
            _ => (),
        }
    }
    pub(super) fn active_routes(&self, d: &mut Draw, p: &Patch) {
        let keys = self.active_keys(p);
        let first = self.first_active(keys.len());
        d.panel((16., 102., 858., 550.), PANEL, LINE);
        button(
            d,
            FILTER_BUTTON,
            if self.filtered {
                SOURCES[self.last_source]
            } else {
                "All sources"
            },
            AQUA,
            self.filtered,
        );
        d.text_right(
            854.,
            83.,
            &format!("{} assignments", keys.len()),
            12.,
            MUTED,
        );
        scroll::List::Active.draw(d, first, keys.len(), ROWS);
        let count = self
            .controls
            .design
            .read()
            .timing
            .0
            .iter()
            .filter(|v| v.key != 0)
            .count();
        button(d, TIMING, &format!("Timing  {count}/32"), IRIS, self.timing);
        for (x, name) in [
            (35., "Source"),
            (162., "Destination"),
            (340., if self.timing { "Smooth" } else { "Depth" }),
            (462., if self.timing { "Levels" } else { "Via" }),
            (571., "Response"),
            (675., "State"),
        ] {
            d.text(x, 133., name, 12., MUTED);
        }
        if keys.is_empty() {
            d.text_centered(445., 300., "No assignments", 15., MUTED);
        }
        let design = self.controls.design.read();
        for (row, &k) in keys.iter().skip(first).take(ROWS).enumerate() {
            let (s, i, scene) = parts(k);
            let [(depth, _), (via, _), (response, _), (mute, _), (clear, _)] = columns(row, k);
            let (n, name, code, silent) = if scene {
                let r = self.route(s, i);
                (
                    r.depth,
                    format!("Gravity {}", SLOTS[i]),
                    design.scene_via[s][i],
                    r.bypass,
                )
            } else {
                let code = design.modifiers.get(s, i);
                (
                    p.depth[s][i],
                    self.destination_name(i).into(),
                    code,
                    code & MUTE != 0,
                )
            };
            let state = self.state(Hit::Value(k));
            let blocked = state.blocked();
            let c = if silent || blocked { MUTED } else { SOURCE[s] };
            let y = depth.1;
            if row != 0 {
                d.line(30., y - 5., 850., y - 5., LINE, 1.);
            }
            if d.is_hovered((27., y, 826., 34.)) {
                d.panel_fill((27., y, 826., 34.), tint(c, 0.045));
            }
            self.title(d, 35., y + 22., SOURCES[s], 13., c);
            d.text(139., y + 21., "→", 13., MUTED);
            let link = destination_link(row);
            let name = d.fit_text(&name, 141., 12.).into_owned();
            let ink = if d.is_hovered(link) { c } else { TEXT };
            d.text(162., y + 21., &name, 12., ink);
            paint::chevron(d, link, if d.is_hovered(link) { c } else { MUTED });
            let key = timing::id(s, if scene { N + i } else { i });
            let opt = design
                .timing
                .get(key)
                .map_or(Setting::default(), |a| design.timing.0[a]);
            let timing = if self.timing {
                self.state(Hit::TimingValue(k, 0))
            } else {
                state
            };
            timing.draw(d, |d| {
                if self.timing {
                    let ms = opt.ms();
                    let fall = opt.fall;
                    let steps = opt.levels();
                    let time = if ms == 0 {
                        "Rise Off".to_string()
                    } else {
                        format!("Rise {ms}ms")
                    };
                    let persist = if fall == 0 {
                        "Match".to_string()
                    } else {
                        format!("{} ms", opt.fall_ms())
                    };
                    let levels = if steps == 0 {
                        "Continuous".to_string()
                    } else {
                        format!("{steps} levels")
                    };
                    choices::select(d, depth, &time, c, ms > 0);
                    choices::select(d, via, &persist, c, fall > 0);
                    choices::select(d, response, &levels, c, steps > 0);
                } else {
                    let mid = depth.0 + depth.2 * 0.5;
                    d.text_centered(mid, y + 15., &format!("{:+.1}%", 100. * n), 12., c);
                    let radius = depth.2 * 0.5 - 5.;
                    d.line(mid - radius, y + 26., mid + radius, y + 26., LINE, 3.);
                    d.line(mid, y + 26., mid + n * radius, y + 26., c, 3.);
                    if d.is_hovered(depth) {
                        d.outline(depth, c);
                    }
                    let via_id = (code & !MUTE) as usize;
                    let src = via_id.checked_sub(1).filter(|&s| s < SOURCES.len());
                    choices::select(
                        d,
                        via,
                        src.map_or("Direct", |s| SOURCES[s]),
                        src.map_or(MUTED, |s| SOURCE[s]),
                        src.is_some(),
                    );
                }
            });
            let mode = if scene {
                design.scene[s][i]
            } else {
                design.map(s, i)
            };
            state.draw(d, |d| {
                if !self.timing {
                    choices::select(
                        d,
                        response,
                        MAPS.get(mode as usize).copied().unwrap_or("Custom"),
                        c,
                        mode != 0,
                    );
                }
                quiet(
                    d,
                    mute,
                    if blocked {
                        "Paused"
                    } else if silent {
                        "Muted"
                    } else {
                        "On"
                    },
                    c,
                    silent,
                );
                d.circle(mute.0 + 16., y + 17., 3., c, !silent);
            });
            self.state(Hit::Delete(k))
                .draw(d, |d| quiet(d, clear, "Remove", super::paint::ROSE, false));
        }
    }
}
