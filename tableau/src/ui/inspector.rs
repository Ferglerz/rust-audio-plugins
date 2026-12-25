//! The inspector uses the same Value and Hit paths as the routing matrix.
//! Never write the instantaneous, scene-modulated depth back to the preset.
use super::*;
use crate::{
    modulation::{via, MUTE},
    timing,
};
use paint::{quiet, AQUA, ROSE, SCENE, SOURCE};
use pleasant_ui::{LINE, MUTED, TEXT};

pub(super) const LIST: Rect = (MOD_STRIP.0, 241., MOD_STRIP.2, 405.);
pub(super) const TRACK: Rect = (MOD_STRIP.0 + MOD_STRIP.2 - 11., 248., 11., 390.);
pub(super) const ROWS: usize = 4;
const X: f32 = MOD_STRIP.0 + 9.;
const WIDTH: f32 = MOD_STRIP.2 - 18.;
const RIGHT: f32 = X + WIDTH;
pub(super) const BACK: Rect = (X, 103., 49., 26.);
const PIN: Rect = (X + 63., 204., 36., 28.);
pub(super) const PARAM: Rect = (X, 103., WIDTH, 67.);
pub(super) const TIMING: Rect = (X + 100., 204., WIDTH - 100., 28.);
pub(super) fn axis_button(axis: usize) -> Rect {
    (RIGHT - 51. + axis as f32 * 26., 104., 25., 25.)
}

fn axes(target: Value) -> Option<[usize; 2]> {
    let Value::Knob(i) = target else { return None };
    STAGES
        .iter()
        .map(|&drive| [drive + 1, curve_y(drive)])
        .chain((0..FILTERS).map(core_axes))
        .chain([[BLEND_X, BLEND_Y]])
        .find(|pair| pair.contains(&i))
}
fn chip(i: usize) -> Rect {
    (X + 27. * i as f32, 175., 23., 24.)
}
pub(super) fn row(n: usize, key: Value, timing: bool) -> [(Rect, Hit); 5] {
    let y = 249. + n as f32 * 99.;
    let width = TRACK.0 - X - 1.;
    let half = (width - 4.) * 0.5;
    [
        (
            (X, y + 25., width, 27.),
            if timing {
                Hit::TimingValue(key, 0)
            } else {
                Hit::Value(key)
            },
        ),
        (
            (X, y + 55., half, 28.),
            if timing {
                Hit::TimingValue(key, 1)
            } else {
                Hit::Via(key)
            },
        ),
        (
            (X + half + 4., y + 55., half, 28.),
            if timing {
                Hit::TimingValue(key, 2)
            } else {
                Hit::Response(key)
            },
        ),
        ((X + width - 77., y - 3., 42., 27.), Hit::Silence(key)),
        ((X + width - 23., y - 3., 23., 27.), Hit::Delete(key)),
    ]
}

pub(super) struct Inspector {
    previous: Option<(Value, usize, bool)>,
    pub open: bool,
    pub slide: Option<std::time::Instant>,
    pub target: Value,
    pub pinned: bool,
    pub first: usize,
    pub timing: bool,
}
impl Default for Inspector {
    fn default() -> Self {
        Self {
            previous: None,
            open: false,
            slide: None,
            target: Value::Knob(CUTOFF),
            pinned: false,
            first: 0,
            timing: false,
        }
    }
}
impl Inspector {
    pub fn show(&mut self, open: bool) {
        if self.open != open {
            self.open = open;
            self.slide = Some(std::time::Instant::now());
        }
    }
    pub fn set(&mut self, key: Value) {
        if self.target != key {
            self.previous = None;
            self.first = 0;
            self.target = key;
        }
    }
    pub fn inspect_scene(&mut self, i: usize) {
        self.previous = Some((self.target, self.first, self.pinned));
        self.pinned = true;
        self.first = 0;
        self.target = Value::Morph(i);
    }
    pub fn back(&mut self) {
        if let Some((key, first, pinned)) = self.previous.take() {
            self.target = key;
            self.first = first;
            self.pinned = pinned;
        }
    }
    fn keys(&self, ui: &Surface, p: &Patch, f: &Frame) -> Vec<Value> {
        let mut list = Vec::new();
        match self.target {
            Value::Knob(i) => {
                for s in 0..SOURCES.len() {
                    if p.depth[s][i].abs() > 1e-5
                        || (f.voices > 0 && f.moving && f.depth[s][i].abs() > 1e-5)
                    {
                        list.push(Value::Depth(s, i));
                    }
                }
            }
            Value::Morph(i) if ui.controls.bank.read().slots[i].is_some() => {
                for s in 0..SOURCES.len() {
                    if ui.controls.connections[connection(s, i)].depth.value() != 0. {
                        list.push(Value::SceneDepth(s, i));
                    }
                }
            }
            _ => (),
        }
        list
    }
}

impl Surface {
    pub(super) fn follow_parameter(&mut self, e: &WindowEvent, x: f32, hit: Option<Hit>) {
        if (self.inspector.open && x < MOD_STRIP.0 + MOD_STRIP.2)
            || self.drag.is_some() && !matches!(self.drag, Some(events::Drag::Route(_)))
        {
            return;
        }
        let click = matches!(e, WindowEvent::MouseDown(MouseButton::Left));
        let drop = matches!(e, WindowEvent::MouseUp(MouseButton::Left))
            && matches!(self.drag, Some(events::Drag::Route(_)));
        if !click
            && !drop
            && (self.inspector.pinned
                || !matches!(e, WindowEvent::MouseMove(..) | WindowEvent::MouseScroll(..)))
        {
            return;
        }
        let target = match hit {
            Some(Hit::Value(Value::Morph(i) | Value::SceneDepth(_, i))) => Value::Morph(i),
            Some(Hit::Cue(c)) if c >= FIRST => Value::Morph(c - FIRST),
            Some(Hit::EnvPoint(k, node)) => Value::Knob(k + [0, 1, 3][node]),
            Some(Hit::Via(k) | Hit::Silence(k) | Hit::Delete(k) | Hit::TimingValue(k, _)) => {
                let (_, i, scene) = routing::parts(k);
                if scene {
                    Value::Morph(i)
                } else {
                    Value::Knob(i)
                }
            }
            _ => {
                if let Some(i) = events::destination(hit) {
                    Value::Knob(i)
                } else {
                    return;
                }
            }
        };
        self.inspector.set(target);
        if click || drop {
            self.inspector.pinned = true;
        }
    }
    pub(super) fn inspector_keys(&self) -> Vec<Value> {
        let p = self.sound();
        self.inspector.keys(self, &p, &self.monitor.frame.read())
    }
    fn inspector_scenes(&self) -> [bool; SLOTS.len()] {
        let Value::Knob(k) = self.inspector.target else {
            return [false; SLOTS.len()];
        };
        let bank = self.controls.bank.read();
        std::array::from_fn(|i| {
            bank.slots[i].as_ref().is_some_and(|slot| {
                slot.edits.knobs[k].is_some() || slot.edits.depth.iter().any(|r| r[k].is_some())
            })
        })
    }
    pub(super) fn inspector_hit(&self, x: f32, y: f32) -> Option<Hit> {
        if self.inspector.previous.is_some() && point_in_rect(x, y, BACK) && self.drag.is_none() {
            return Some(Hit::InspectBack);
        }
        if point_in_rect(x, y, PIN) {
            return Some(Hit::Pin);
        }
        if point_in_rect(x, y, TIMING) {
            return Some(Hit::InspectorTiming);
        }
        if let Some(pair) = axes(self.inspector.target) {
            for (n, key) in pair.into_iter().enumerate() {
                if point_in_rect(x, y, axis_button(n)) {
                    return Some(if matches!(self.drag, Some(events::Drag::Route(_))) {
                        Hit::Value(Value::Knob(key))
                    } else {
                        Hit::InspectAxis(key)
                    });
                }
            }
        }
        if point_in_rect(x, y, PARAM) && matches!(self.drag, Some(events::Drag::Route(_))) {
            return Some(Hit::Value(self.inspector.target));
        }
        if point_in_rect(x, y, LIST) {
            let keys = self.inspector_keys();
            let first = self.inspector.first.min(keys.len().saturating_sub(ROWS));
            for (n, &key) in keys.iter().skip(first).take(ROWS).enumerate() {
                for (r, h) in row(n, key, self.inspector.timing) {
                    if point_in_rect(x, y, r) {
                        if let Value::Depth(s, i) = key {
                            if self.sound().depth[s][i].abs() < 1e-5
                                && matches!(h, Hit::Value(_) | Hit::Delete(_))
                            {
                                return None;
                            }
                        }
                        return Some(h);
                    }
                }
            }
        } else if let Value::Knob(_) = self.inspector.target {
            for (i, edited) in self.inspector_scenes().into_iter().enumerate() {
                if edited && point_in_rect(x, y, chip(i)) {
                    return Some(Hit::InspectScene(i));
                }
            }
        }
        None
    }
    pub(super) fn draw_inspector(&self, d: &mut Draw, f: &Frame) {
        let inspector = &self.inspector;
        let patch = self.sound();
        let keys = inspector.keys(self, &patch, f);
        let mut weight = self.controls.weights();
        let solo = self.controls.solo();
        if solo.is_some() {
            weight = [0.; 6];
        } else if f.modulating && f.voices > 0 {
            weight = f.weights;
        }
        quiet(d, PIN, "Pin", AQUA, inspector.pinned);
        let (title, manual, current, ink) = match inspector.target {
            Value::Knob(i) => (
                self.destination_name(i).to_string(),
                patch.knobs[i],
                f.values[i],
                paint::color(i),
            ),
            Value::Morph(i) => {
                let bank = self.controls.bank.read();
                let name = bank.slots[i].as_ref().map_or("Empty", |v| v.name.as_str());
                (
                    format!("Morph {} · {name}", SLOTS[i]),
                    self.controls.morph[i].amount.value(),
                    weight[i],
                    SCENE[i],
                )
            }
            _ => unreachable!(),
        };
        let state = self.state(Hit::Value(inspector.target));
        let ink = match state {
            ControlState::Active => ink,
            ControlState::Quiet(_) => pleasant_ui::with_alpha(ink, 0.72),
            ControlState::Blocked(_) => MUTED,
        };
        let available = if let Some(pair) = axes(inspector.target) {
            for (n, key) in pair.into_iter().enumerate() {
                quiet(
                    d,
                    axis_button(n),
                    ["X", "Y"][n],
                    ink,
                    inspector.target == Value::Knob(key),
                );
            }
            WIDTH - 56.
        } else {
            WIDTH - 4.
        };
        let offset = if inspector.previous.is_some() {
            quiet(d, BACK, "‹ Back", AQUA, false);
            51.
        } else {
            0.
        };
        let old_font = d.font;
        d.font = self.bold.get();
        let name = d.fit_text(&title, available - offset, 13.5).into_owned();
        d.text(X + offset, 122., &name, 13.5, ink);
        d.font = old_font;
        let label = |n: f32| match inspector.target {
            Value::Knob(i) => self.display_value(i, n.clamp(0., 1.)),
            _ => format!("{:.0}%", 100. * n),
        };
        let a = d.fit_text(&label(manual), 70., 11.).into_owned();
        let b = d.fit_text(&label(current), 70., 11.).into_owned();
        d.text(X, 146., &a, 11., TEXT);
        d.text_centered(X + WIDTH * 0.5, 146., "→", 11., MUTED);
        d.text_right(RIGHT, 146., &b, 11., ink);
        d.rounded_rect(X, 159., WIDTH, 3., 1.5, LINE);
        d.rounded_rect(X, 159., WIDTH * current.clamp(0., 1.), 3., 1.5, ink);
        d.line(
            X + WIDTH * manual,
            156.,
            X + WIDTH * manual,
            165.,
            TEXT,
            1.6,
        );
        if !state.blocked() && matches!(self.drag, Some(events::Drag::Route(_))) {
            d.outline(PARAM, ink);
        }
        let design = self.controls.view_design();
        match inspector.target {
            Value::Knob(_) => {
                for (i, edited) in self.inspector_scenes().into_iter().enumerate() {
                    let r = chip(i);
                    let active = solo == Some(i)
                        || solo.is_none() && (weight[i] > 0.001 || self.cue() == FIRST + i);
                    if edited {
                        quiet(d, r, SLOTS[i], SCENE[i], active);
                        if !active {
                            d.circle(r.0 + 19., r.1 + 6., 1.7, SCENE[i], true);
                        }
                    } else {
                        d.text_centered(r.0 + r.2 * 0.5, r.1 + 16., "–", 11., MUTED);
                    }
                }
            }
            Value::Morph(i) => {
                let midi = design.midi[i + 4];
                let status = if solo.is_some() {
                    "Paused in Solo".into()
                } else if midi != 0 {
                    format!("MIDI CC {}", midi - 1)
                } else if f.values[202] > 0. {
                    "Orbit".into()
                } else {
                    "Manual".into()
                };
                d.text(X, 191., &status, 12., MUTED);
            }
            _ => (),
        }
        self.title(d, X, 222., &format!("Inputs {}", keys.len()), 12., TEXT);
        quiet(
            d,
            TIMING,
            if inspector.timing { "Depth" } else { "Timing" },
            AQUA,
            inspector.timing,
        );
        d.line(X, 238., RIGHT, 238., LINE, 1.);
        if keys.is_empty() {
            d.text_centered(X + WIDTH * 0.5, 290., "No assignments", 13., MUTED);
        }
        let first = inspector.first.min(keys.len().saturating_sub(ROWS));
        scroll::List::Inspector.draw(d, first, keys.len(), ROWS);
        for (j, &k) in keys.iter().skip(first).take(ROWS).enumerate() {
            let (s, i, scene) = routing::parts(k);
            let [(depth, _), (via_rect, _), (map, _), (mute, _), (remove, _)] =
                row(j, k, inspector.timing);
            let y = mute.1;
            let (amount, code, silent, mode, signal, editable) = if scene {
                let r = self.controls.connections[connection(s, i)].value();
                let feed = if r.per_note {
                    f.timing.feed(&f.sources)
                } else {
                    f.shared_timing.feed(&f.shared)
                };
                let code = design.scene_via[s][i];
                let mode = design.scene[s][i];
                let v =
                    r.offset(s, feed.at(s, N + i), mode, &design.responses) * via(code, feed.raw);
                (
                    r.depth,
                    code,
                    r.bypass,
                    mode,
                    if solo.is_some() { 0. } else { v },
                    true,
                )
            } else {
                let code = design.modifiers.get(s, i);
                let manual = patch.depth[s][i];
                let live = if f.moving && f.voices > 0 {
                    f.depth[s][i]
                } else {
                    manual
                };
                let v = design.contribution(s, i, f.timing.feed(&f.sources), live);
                (
                    if manual.abs() < 1e-5 { live } else { manual },
                    code,
                    code & MUTE != 0,
                    design.map(s, i),
                    v,
                    manual.abs() >= 1e-5,
                )
            };
            let state = self.state(Hit::Value(k));
            let blocked = state.blocked();
            let c = if silent || blocked { MUTED } else { SOURCE[s] };
            if j > 0 {
                d.line(X, y - 7., RIGHT, y - 7., LINE, 1.)
            }
            self.title(d, X, y + 18., SOURCES[s], 12., c);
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
            if editable {
                self.state(Hit::Delete(k))
                    .draw(d, |d| quiet(d, remove, "×", ROSE, false));
            } else {
                d.text_right(X + depth.2, y + 17., "Scene", 10., MUTED);
            }
            let timing = if inspector.timing {
                self.state(Hit::TimingValue(k, 0))
            } else {
                state
            };
            timing.draw(d, |d| {
                if inspector.timing {
                    let id = timing::id(s, if scene { N + i } else { i });
                    let opt = design
                        .timing
                        .get(id)
                        .map(|n| design.timing.0[n])
                        .unwrap_or_default();
                    let time = if opt.ms() == 0 {
                        "Rise off".into()
                    } else {
                        format!("Rise   {} ms", opt.ms())
                    };
                    let persist = if opt.fall == 0 {
                        "Match".into()
                    } else {
                        format!("{} ms", opt.fall_ms())
                    };
                    let levels = if opt.levels() == 0 {
                        "Cont.".into()
                    } else {
                        format!("{} lvl", opt.levels())
                    };
                    choices::select(d, depth, &time, c, opt.ms() != 0);
                    choices::select(d, via_rect, &persist, c, opt.fall != 0);
                    choices::select(d, map, &levels, c, opt.levels() != 0);
                } else {
                    let span = (depth.2 - 57.) / 2.;
                    let mid = X + span;
                    d.line(X, y + 42., X + span * 2., y + 42., LINE, 3.);
                    d.line(mid, y + 42., mid + span * amount, y + 42., c, 3.);
                    d.circle(mid + span * amount, y + 42., 3.3, c, true);
                    if f.voices > 0 && !silent && !blocked {
                        d.line(
                            mid + span * signal,
                            y + 36.,
                            mid + span * signal,
                            y + 48.,
                            TEXT,
                            1.7,
                        );
                    }
                    d.text_right(
                        X + depth.2,
                        y + 46.,
                        &format!("{:+.1}%", amount * 100.),
                        11.,
                        c,
                    );
                    if d.is_hovered(depth) && editable {
                        d.outline(depth, c);
                    }
                    let src = (code & !MUTE)
                        .checked_sub(1)
                        .map(usize::from)
                        .filter(|&v| v < SOURCES.len());
                    choices::select(
                        d,
                        via_rect,
                        src.map_or("Direct", |v| match v {
                            2 => "Amp",
                            4 => "Wheel",
                            7 => "Hold",
                            _ => SOURCES[v],
                        }),
                        src.map_or(MUTED, |v| SOURCE[v]),
                        src.is_some(),
                    );
                }
            });
            if !inspector.timing {
                state.draw(d, |d| {
                    choices::select(
                        d,
                        map,
                        MAPS.get(mode as usize).copied().unwrap_or("Custom"),
                        c,
                        mode != 0,
                    );
                });
            }
        }
    }
}
