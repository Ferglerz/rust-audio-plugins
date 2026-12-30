//! The inspector uses the same Value and Hit paths as the routing matrix.
//! Never write the instantaneous, scene-modulated depth back to the preset.
use super::*;
use crate::{
    modulation::{via, MUTE},
    timing,
};
use paint::{quiet, AQUA, ROSE, SCENE, SOURCE};
use pleasant_ui::{with_alpha as tint, LINE, MUTED, TEXT};

pub(super) const LIST: Rect = (MOD_STRIP.0, 241., MOD_STRIP.2, 405.);
pub(super) const TRACK: Rect = (MOD_STRIP.0 + MOD_STRIP.2 - 11., 248., 11., 390.);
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
        .chain((0..3).map(|j| [WAVE_X[j], WAVE_Y[j]]))
        .chain([[BLEND_X, BLEND_Y], [196, 197]])
        .find(|pair| pair.contains(&i))
}
fn chip(i: usize) -> Rect {
    (X + 27. * i as f32, 175., 23., 24.)
}

pub(super) fn parameter(hit: Hit) -> Option<Value> {
    match hit {
        Hit::Value(value @ (Value::Macro(_) | Value::Fade)) => Some(value),
        Hit::Value(Value::Morph(i) | Value::SceneDepth(_, i)) => Some(Value::Morph(i)),
        Hit::Cue(c) if c >= FIRST => Some(Value::Morph(c - FIRST)),
        Hit::EnvPoint(k, node) => Some(Value::Knob(k + [0, 1, 3][node])),
        Hit::OrbitPad => Some(Value::Knob(196)),
        Hit::InspectAxis(i) => Some(Value::Knob(i)),
        Hit::Via(k)
        | Hit::Response(k)
        | Hit::Silence(k)
        | Hit::Delete(k)
        | Hit::TimingValue(k, _) => {
            let (_, i, scene) = routing::parts(k);
            Some(if scene { Value::Morph(i) } else { Value::Knob(i) })
        }
        _ => events::destination(Some(hit)).map(Value::Knob),
    }
}

pub(super) fn has_readout(hit: Hit) -> bool {
    matches!(hit, Hit::Speed(_) | Hit::Offset(..) | Hit::Engine(_) | Hit::OscRate(_))
}
pub(super) fn row(n: usize, key: Value, timing: bool) -> [(Rect, Hit); 5] {
    let y = 246. + n as f32 * if timing { 99. } else { 57. };
    let width = TRACK.0 - X - 1.;
    let right = X + width;
    let power = ((X, y, 19., 21.), Hit::Silence(key));
    let remove = ((right - 16., y, 16., 21.), Hit::Delete(key));
    if timing {
        let half = (width - 4.) * 0.5;
        return [
            ((X, y + 26., width, 27.), Hit::TimingValue(key, 0)),
            ((X, y + 56., half, 28.), Hit::TimingValue(key, 1)),
            ((right - half, y + 56., half, 28.), Hit::TimingValue(key, 2)),
            power,
            remove,
        ];
    }
    [
        ((X, y + 23., width, 23.), Hit::Value(key)),
        ((right - 94., y, 46., 21.), Hit::Via(key)),
        ((right - 44., y, 27., 21.), Hit::Response(key)),
        power,
        remove,
    ]
}

fn source_name(s: usize) -> &'static str {
    match s {
        MOD_WHEEL => "Mod",
        PITCH_WHEEL => "Pitch",
        GLIDE_VELOCITY => "Glide",
        CHORD_SIZE => "Size",
        CHORD_SPAN => "Span",
        GAIN_REDUCTION => "GR",
        ORBIT_SPEED => "OSpd",
        ORBIT_ACCEL => "OAcc",
        ORBIT_DIR_X => "ODirX",
        ORBIT_DIR_Y => "ODirY",
        ORBIT_CURVATURE => "OCrv",
        ORBIT_PROXIMITY => "OProx",
        7 => "Hold",
        MAIN_MOD => "Main",
        AUX_MOD => "Aux",
        _ => SOURCES[s],
    }
}

pub(super) fn dragged_depth(ui: &Surface, target: Value) -> Option<f32> {
    match ui.drag {
        Some(events::Drag::Adjust { key, n, .. }) if key == target => Some(2. * n - 1.),
        _ => None,
    }
}

pub(super) struct Inspector {
    previous: Option<(Value, usize, bool)>,
    readout: Option<Hit>,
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
            readout: None,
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
    pub fn rows(&self) -> usize {
        if self.timing {
            4
        } else {
            7
        }
    }

    pub fn show(&mut self, open: bool) {
        if self.open != open {
            self.open = open;
            self.slide = Some(std::time::Instant::now());
        }
    }
    pub fn set(&mut self, key: Value) {
        let had_readout = self.readout.take().is_some();
        if self.target != key || had_readout {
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
        if self.readout.is_some() {
            return list;
        }
        match self.target {
            Value::Knob(i) => {
                for s in 0..SOURCES.len() {
                    if p.depth[s][i].abs() > 1e-5
                        || dragged_depth(ui, Value::Depth(s, i)).is_some()
                        || (f.voices > 0 && f.moving && f.depth[s][i].abs() > 1e-5)
                    {
                        list.push(Value::Depth(s, i));
                    }
                }
            }
            Value::Morph(i) if ui.controls.bank.read().slots[i].is_some() => {
                for s in 0..SOURCES.len() {
                    if ui.controls.connections[connection(s, i)].depth.value() != 0.
                        || dragged_depth(ui, Value::SceneDepth(s, i)).is_some()
                    {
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
    pub(super) fn inspect_parameter(&mut self, hit: Hit) -> bool {
        if let Some(target) = parameter(hit) {
            self.inspector.set(target);
        } else if has_readout(hit) {
            self.inspector.readout = Some(hit);
            self.inspector.previous = None;
            self.inspector.first = 0;
        } else {
            return false;
        }
        // The preset filters own the rail while the browser is open.
        if self.page == Page::Library {
            self.open_page(Page::Library);
        }
        self.inspector.pinned = true;
        self.inspector.show(true);
        true
    }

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
        let Some(target) = hit.and_then(parameter) else {
            return;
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
        if ORBIT_CONTROLS.contains(&k) {
            return [false; SLOTS.len()];
        }
        let bank = self.controls.bank.read();
        let live = &self.controls.live[CHANNEL[k]];
        std::array::from_fn(|i| {
            bank.slots[i].as_ref().is_some_and(|slot| {
                slot.sound.knobs[k] != live.knob.value()
                    || slot
                        .sound
                        .depth
                        .iter()
                        .zip(&live.routes)
                        .any(|(row, route)| row[k] != route.amount.value())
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
        if self.inspector.readout.is_some() {
            return None;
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
            let rows = self.inspector.rows();
            let first = self.inspector.first.min(keys.len().saturating_sub(rows));
            for (n, &key) in keys.iter().skip(first).take(rows).enumerate() {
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
        let weight = self.scene_weights(&self.controls.bank.read(), &patch, f);
        let solo = self.controls.solo();
        quiet(d, PIN, "Pin", AQUA, inspector.pinned);
        if let Some(hit) = inspector.readout {
            let (title, value) = match hit {
                Hit::Speed(j) => {
                    let design = self.controls.view_design();
                    let lfo = &design.curves.shapes[j - 2];
                    let hz = rate(design.curves.rates[j - 2]);
                    let value = if lfo.division != 0 {
                        DIVISIONS[lfo.division.min(8)].to_owned()
                    } else if j >= 4 {
                        time_label(1000. / hz)
                    } else {
                        format!("{hz:.2} Hz")
                    };
                    let label = if j >= 4 { "duration" } else { "rate" };
                    (format!("{} {label}", SOURCES[j + 13]), value)
                }
                Hit::Offset(target, voice) => {
                    let n = self.controls.view_design().offsets.coeff(target, voice);
                    let (name, slot) = match target {
                        crate::unison::SpreadRow::Osc { row, stack, .. } => (
                            SPREAD_LABELS[row],
                            if stack { "lane" } else { "voice" },
                        ),
                        crate::unison::SpreadRow::AmpTiming => ("Amp timing", "voice"),
                        crate::unison::SpreadRow::FilterCutoff(j) => (
                            ["F1 cutoff", "F2 cutoff", "F3 cutoff"][j],
                            "voice",
                        ),
                    };
                    (
                        format!("{name} · {slot} {}", voice + 1),
                        format!("{:+.1}% of spread", 100. * n),
                    )
                }
                Hit::Engine(j) => (
                    format!("Osc {} engine", OSC_NAMES[j]),
                    match self.engines()[j] {
                        Kind::Dsf => choices::DSF_NAME,
                        kind => kind.label(),
                    }
                    .into(),
                ),
                Hit::OscRate(j) => {
                    let rate = self.controls.library.read().rates[j] as usize;
                    (
                        format!("Osc {} rate", OSC_NAMES[j]),
                        crate::assets::OscRate::LABELS[rate].into(),
                    )
                }
                _ => unreachable!(),
            };
            self.title(d, X, 122., &title, 13.5, AQUA);
            d.text(X, 146., &value, 12., TEXT);
            return;
        }
        let design = self.controls.view_design();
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
                    format!("Gravity {} · {name}", SLOTS[i]),
                    self.controls
                        .scene_weights(&bank, &patch, f.orbit, f.note as u8)[i],
                    weight[i],
                    SCENE[i],
                )
            }
            value @ Value::Macro(i) => {
                let manual = value.value(self);
                let current = if i >= 2 && design.generators[i - 2].mode != 0 {
                    f.shared[9 + i]
                } else {
                    manual
                };
                (format!("Macro {}", i + 1), manual, current, SOURCE[9 + i])
            }
            value @ Value::Fade => {
                let duration = value.value(self);
                ("Cue fade".into(), duration, duration, AQUA)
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
        let name = d.fit_text(&title, available - offset, 15.).into_owned();
        d.text(X + offset, 122., &name, 15., ink);
        d.font = old_font;
        let label = |n: f32| match inspector.target {
            Value::Knob(i) => self.display_value(i, n.clamp(0., 1.)),
            _ => format!("{:.0}%", 100. * n),
        };
        let (manual_text, current_text) = match inspector.target {
            Value::Macro(i @ 2..) if design.generators[i - 2].mode != 0 => (
                availability::macro_rate(design.generators[i - 2].sync, manual),
                label(current),
            ),
            Value::Fade => (time_label(fade_ms(manual)), time_label(fade_ms(current))),
            _ => (label(manual), label(current)),
        };
        let a = d.fit_text(&manual_text, 105., 13.).into_owned();
        let b = d.fit_text(&current_text, 105., 13.).into_owned();
        d.text(X, 146., &a, 13., TEXT);
        d.text_centered(X + WIDTH * 0.5, 146., "→", 11., MUTED);
        d.text_right(RIGHT, 146., &b, 13., ink);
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
                } else if design.pad.active(&patch) {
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
        let rows = inspector.rows();
        let first = inspector.first.min(keys.len().saturating_sub(rows));
        scroll::List::Inspector.draw(d, first, keys.len(), rows);
        for (j, &k) in keys.iter().skip(first).take(rows).enumerate() {
            let (s, i, scene) = routing::parts(k);
            let [(depth, _), (via_rect, _), (map, _), (mute, _), (remove, _)] =
                row(j, k, inspector.timing);
            let y = mute.1;
            let (amount, code, silent, mode, signal, via_gain, editable) = if scene {
                let r = self.controls.connections[connection(s, i)].value();
                let feed = if r.per_note && f.voices > 0 {
                    f.timing.feed(&f.sources)
                } else {
                    f.shared_timing.feed(&f.shared)
                };
                let code = design.scene_via[s][i];
                let mode = design.scene[s][i];
                let vg = via(code, feed.raw);
                let v = r.offset(s, feed.at(s, N + i), mode, &design.responses) * vg;
                (
                    r.depth,
                    code,
                    r.bypass,
                    mode,
                    if solo.is_some() { 0. } else { v },
                    vg,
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
                let feed = if f.voices > 0 {
                    f.timing.feed(&f.sources)
                } else {
                    f.shared_timing.feed(&f.shared)
                };
                let vg = via(code, feed.raw);
                let v = design.contribution(s, i, feed, live, f.knobs[i]);
                (
                    if manual.abs() < 1e-5 { live } else { manual },
                    code,
                    code & MUTE != 0,
                    design.map(s, i),
                    v,
                    vg,
                    manual.abs() >= 1e-5,
                )
            };
            let state = self.state(Hit::Value(k));
            let blocked = state.blocked();
            let c = if silent || blocked { MUTED } else { SOURCE[s] };
            if j > 0 {
                d.line(X, y - 7., RIGHT, y - 7., LINE, 1.)
            }
            let drag = dragged_depth(self, k);
            let amount = drag.unwrap_or(amount);
            let editable = editable || drag.is_some();
            state.draw(d, |d| {
                d.bypass_button(mute, silent || blocked, SOURCE[s], d.is_hovered(mute), 0.);
            });
            let left = mute.0 + mute.2 + 4.;
            if drag.is_some() && !inspector.timing {
                d.text(left, y + 14.5, &format!("{:+.1}%", 100. * amount), 10., c);
            } else {
                let (label, right) = if inspector.timing {
                    (SOURCES[s], remove.0)
                } else {
                    (source_name(s), via_rect.0)
                };
                let font = d.font;
                d.font = self.bold.get();
                let width = right - left - 3.;
                let label = paint::pressure_label(d, label, width, 12.5);
                let size = 12.5 * (width / d.text_width(label, 12.5)).min(1.);
                d.text(left, y + if editable { 14.5 } else { 9. }, label, size, c);
                d.font = font;
            }
            if editable {
                self.state(Hit::Delete(k))
                    .draw(d, |d| quiet(d, remove, "×", ROSE, false));
            } else {
                d.text(left, y + 21., "Scene", 9., MUTED);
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
                    let (x, top, w, h) = depth;
                    let cy = top + h * 0.5;
                    let src = (code & !MUTE)
                        .checked_sub(1)
                        .map(usize::from)
                        .filter(|&v| v < SOURCES.len());
                    let via_ink = src.map_or(TEXT, |v| SOURCE[v]);
                    let live_source = matches!(
                        s,
                        0 | 1
                            | 4
                            | 7..=12
                            | 15
                            | 16
                            | PITCH_WHEEL
                            | CHORD_SIZE
                            | CHORD_SPAN
                            | GAIN_REDUCTION
                            | MAIN_MOD
                            | AUX_MOD
                    );
                    if src.is_some() && !silent && !blocked {
                        // Show configured max depth dimmed and VIA-scaled effective depth bright.
                        paint::slider_fill(
                            d,
                            (x, cy, w),
                            7.,
                            0.5,
                            0.5 + amount * 0.5,
                            tint(c, 0.28),
                        );
                        let effective = (amount * via_gain).clamp(-1., 1.);
                        paint::slider_fill(d, (x, cy, w), 7., 0.5, 0.5 + effective * 0.5, c);
                        let cap = x + w * (0.5 + 0.5 * effective);
                        d.line(cap, cy - 5., cap, cy + 5., via_ink, 1.6);
                    } else {
                        paint::slider_fill(d, (x, cy, w), 7., 0.5, 0.5 + amount * 0.5, c);
                    }
                    if !silent && !blocked && (f.voices > 0 || live_source) {
                        let marker = x + w * (0.5 + 0.5 * signal.clamp(-1., 1.));
                        d.line(marker, cy - 6., marker, cy + 6., TEXT, 1.7);
                    }
                    if d.is_hovered(depth) && editable {
                        d.outline(depth, c);
                    }
                    let chip = |d: &mut Draw, r, ink, on| {
                        if d.is_hovered(r) {
                            d.panel_fill(r, tint(ink, 0.19));
                        } else if on {
                            d.panel_fill(r, tint(ink, 0.12));
                        }
                    };
                    chip(d, via_rect, via_ink, src.is_some());
                    if src.is_some() && !silent && !blocked {
                        d.rect(
                            via_rect.0 + 2.,
                            via_rect.1 + via_rect.3 - 2.,
                            (via_rect.2 - 4.) * via_gain.clamp(0., 1.),
                            2.,
                            via_ink,
                        );
                    }
                    d.with_label_font(|d| {
                        d.text_centered(
                            via_rect.0 + via_rect.2 * 0.5,
                            y + 14.5,
                            src.map_or("Direct", |v| SHORT[v]),
                            12.,
                            via_ink,
                        );
                    });
                    chip(d, map, c, mode != 0);
                    menu_icons::Icons::Response.draw(
                        d,
                        (map.0 + (map.2 - 22.) * 0.5, y + map.3 * 0.5),
                        if mode == 0 && !d.is_hovered(map) {
                            TEXT
                        } else {
                            c
                        },
                        (mode as usize).min(MAPS.len()),
                        &patch.knobs,
                    );
                }
            });
        }
    }
}
